-- P0.39 Audit log (PC 34:5068, phone 135:24654; entry 135:24705): the newest entries of
-- the append-only log (vision 17.4), each turned into a kind and the names it needs, so
-- the app writes the sentence in the reader's language. Read with the audit_log power
-- (view; the board, 7 Dec) or by the app admin. Workshop leads get their workshop's part
-- with P2.17. Kept for the mandate plus one year (the clean-up comes with the Handover).

create function public.audit_entries()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'audit_log', false, null) then
    raise exception 'The audit log needs the audit log power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(e order by (e ->> 'id')::bigint desc)
    from (
      select jsonb_strip_nulls(jsonb_build_object(
        'id', l.id,
        'at', to_char(l.at at time zone 'Africa/Algiers', 'YYYY-MM-DD HH24:MI'),
        'by', (select a.full_name from public.profiles a where a.id = l.actor),
        'person', (select p.full_name from public.profiles p where p.id = l.person),
        'kind', k.kind,
        'title', case when l.subject in ('title_holders', 'title_powers') then
                   (select t.name from public.titles t where t.id = (coalesce(l.new, l.old) ->> 'title')::uuid)
                 when l.subject = 'titles' then coalesce(l.new, l.old) ->> 'name' end,
        'builtin', case when l.subject in ('title_holders', 'title_powers') then
                   (select t.builtin from public.titles t where t.id = (coalesce(l.new, l.old) ->> 'title')::uuid)
                 when l.subject = 'titles' then coalesce(l.new, l.old) ->> 'builtin' end,
        'old_title', case when l.subject = 'titles' and l.action = 'update'
                       and l.old ->> 'name' is distinct from l.new ->> 'name' then l.old ->> 'name' end,
        'power', coalesce(l.new, l.old) ->> 'power',
        'old_view', (l.old ->> 'can_view')::boolean,
        'old_edit', (l.old ->> 'can_edit')::boolean,
        'view', (l.new ->> 'can_view')::boolean,
        'edit', (l.new ->> 'can_edit')::boolean,
        'until', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'until' end,
        'reason', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'reason'
                       when l.subject = 'profiles' then l.new ->> 'closed_reason' end,
        'year', (l.new ->> 'start_year')::int)) as e
      from app.audit_log l
      cross join lateral (select case
        when l.subject = 'title_holders' and l.action = 'insert' then 'title_given'
        when l.subject = 'title_holders' and l.action = 'delete' then 'title_taken'
        when l.subject = 'person_powers' and l.action = 'insert' then 'power_given'
        when l.subject = 'person_powers' and l.action = 'update' then 'power_changed'
        when l.subject = 'person_powers' and l.action = 'delete' then 'power_taken'
        when l.subject = 'titles' and l.action = 'insert' then 'title_created'
        when l.subject = 'titles' and l.action = 'update' then 'title_edited'
        when l.subject = 'titles' and l.action = 'delete' then 'title_deleted'
        when l.subject = 'title_powers' then 'title_powers'
        when l.subject = 'suspensions' and l.action = 'insert' and (l.new ->> 'banned')::boolean then 'banned'
        when l.subject = 'suspensions' and l.action = 'insert' then 'suspended'
        when l.subject = 'suspensions' and l.action = 'update'
             and l.old ->> 'ended_at' is null and l.new ->> 'ended_at' is not null then 'suspension_ended'
        when l.subject = 'profiles' and l.old ->> 'closed_at' is null and l.new ->> 'closed_at' is not null then 'account_closed'
        when l.subject = 'profiles' and l.old ->> 'closed_at' is not null and l.new ->> 'closed_at' is null then 'account_reopened'
        when l.subject = 'past_mandates' and l.action = 'insert' then 'board_saved'
      end as kind) k
      -- Reading a suspension's message (seen_at) and other quiet updates aren't shown.
      where k.kind is not null
      order by l.id desc
      limit 500) x), '[]'::jsonb);
end;
$$;
comment on function public.audit_entries() is 'P0.39: the newest 500 entries of the audit log, as kinds and names, for the audit_log power.';
revoke all on function public.audit_entries() from public, anon;
grant execute on function public.audit_entries() to authenticated;
