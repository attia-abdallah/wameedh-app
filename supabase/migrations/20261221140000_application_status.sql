-- P1.05 Application status (Figma 56:2500): where a person's own application stands, and
-- withdrawing it. An acceptance or a decline shows only once the organisers send the
-- answers (answered_at, phase 2); until then it reads as sent.

alter table public.workshop_applications add column answered_at timestamptz;
comment on column public.workshop_applications.answered_at is 'When the organisers sent this person the answer; before that it stays hidden from them.';

create function public.my_application(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  a public.workshop_applications;
  w public.workshops;
begin
  select * into a from public.workshop_applications x
   where x.workshop = my_application.workshop and x.person = me;
  if not found then
    raise exception 'No application here' using errcode = 'P0002';
  end if;
  select * into w from public.workshops x where x.id = a.workshop;
  return jsonb_strip_nulls(jsonb_build_object(
    'status', case when a.status in ('accepted', 'declined') and a.answered_at is null then 'sent' else a.status end,
    'sent_at', to_char(a.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'answered_at', to_char(a.answered_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'withdrawn_at', case when a.status = 'withdrawn' then
      to_char(a.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI') end,
    'place', case when a.status = 'waiting' then (
      select count(*) from public.workshop_applications o
       where o.workshop = a.workshop and o.status = 'waiting' and (o.sent_at, o.id) <= (a.sent_at, a.id)) end,
    'open', app.workshop_open(w),
    'closes_on', case when w.closes = 'date' then to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') end));
end;
$$;
comment on function public.my_application(uuid) is 'P1.05: the reader''s own application and where it stands.';
revoke all on function public.my_application(uuid) from public, anon;
grant execute on function public.my_application(uuid) to authenticated;

-- Withdraws the reader's application; they can apply again while it's open. P0002 when
-- there is nothing to withdraw (none, already withdrawn, or declined and told so).
create function public.withdraw_application(workshop uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
begin
  update public.workshop_applications a
     set status = 'withdrawn', updated_at = now(), answered_at = null
   where a.workshop = withdraw_application.workshop and a.person = (select auth.uid())
     and (a.status in ('sent', 'waiting', 'accepted') or (a.status = 'declined' and a.answered_at is null));
  if not found then
    raise exception 'Nothing to withdraw' using errcode = 'P0002';
  end if;
  return public.my_application(withdraw_application.workshop);
end;
$$;
comment on function public.withdraw_application(uuid) is 'P1.05: withdraws the reader''s own application.';
revoke all on function public.withdraw_application(uuid) from public, anon;
grant execute on function public.withdraw_application(uuid) to authenticated;
