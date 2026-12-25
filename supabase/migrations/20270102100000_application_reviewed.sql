-- P1.05 (abdallah, 24 Dec: "wdym reviewed by admin, u might think it has been done"): the
-- status says it waits for the review, and once the organisers decided, that it was reviewed
-- and when. What they decided stays hidden until the results are sent (P2.19): also the
-- waiting list, when it is their decision. Who joined the waiting list by themselves reads it.

create or replace function public.my_application(workshop uuid)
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
  held boolean;
begin
  select * into a from public.workshop_applications x
   where x.workshop = my_application.workshop and x.person = me;
  if not found then
    raise exception 'No application here' using errcode = 'P0002';
  end if;
  select * into w from public.workshops x where x.id = a.workshop;
  held := a.answered_at is null
    and (a.status in ('accepted', 'declined') or (a.status = 'waiting' and a.decided_at is not null));
  return jsonb_strip_nulls(jsonb_build_object(
    'status', case when held then 'sent' else a.status end,
    'sent_at', to_char(a.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    -- Reviewed, and the result not sent yet: the day, never the result.
    'reviewed_on', case when held then to_char(a.decided_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') end,
    'answered_at', to_char(a.answered_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'withdrawn_at', case when a.status = 'withdrawn' then
      to_char(a.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI') end,
    'place', case when a.status = 'waiting' and not held then (
      select count(*) from public.workshop_applications o
       where o.workshop = a.workshop and o.status = 'waiting' and (o.sent_at, o.id) <= (a.sent_at, a.id)) end,
    'open', app.workshop_open(w),
    'closes_on', case when w.closes = 'date' then to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') end));
end;
$$;

-- As before, and the decision goes with it: applying again starts over.
create or replace function public.withdraw_application(workshop uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
begin
  update public.workshop_applications a
     set status = 'withdrawn', updated_at = now(), answered_at = null,
         decided_at = null, decided_by = null, message = null
   where a.workshop = withdraw_application.workshop and a.person = (select auth.uid())
     and (a.status in ('sent', 'waiting', 'accepted') or (a.status = 'declined' and a.answered_at is null));
  if not found then
    raise exception 'Nothing to withdraw' using errcode = 'P0002';
  end if;
  return public.my_application(withdraw_application.workshop);
end;
$$;

-- The workshop's page and the search say "applied" until the result is sent, too.
do $do$
declare
  was text := pg_get_functiondef('public.workshop_page(text)'::regprocedure);
  now_is text := replace(was, 'when mine.status = ''waiting'' then ''waiting''',
    'when mine.status = ''waiting'' and (mine.decided_at is null or mine.answered_at is not null) then ''waiting''');
begin
  if now_is = was then raise exception 'workshop_page doesn''t say who waits'; end if;
  execute now_is;
  was := pg_get_functiondef('public.search_workshops(text, text, boolean)'::regprocedure);
  now_is := replace(was, 'when a.status = ''waiting'' then ''waiting''',
    'when a.status = ''waiting'' then case when a.decided_at is null or a.answered_at is not null then ''waiting'' else ''applied'' end');
  if now_is = was then raise exception 'search_workshops doesn''t say who waits'; end if;
  execute now_is;
end;
$do$;
