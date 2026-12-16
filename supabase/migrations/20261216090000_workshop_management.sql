-- P1.22 Workshop management (Figma, redrawn 16 Dec): the drafts I work on, newest change
-- first, each with how many of its 8 parts are filled and which are missing; whether I
-- may create one (P1.11, the workshops power, edit). Preparation tickets join with
-- their own migration.

-- The editor's 8 parts, in P1.12's order. Application form, session content and
-- instructors come with their screens; until then they count as missing.
create function app.workshop_missing(w public.workshops)
returns text[]
language sql
stable
security definer
set search_path = ''
as $$
  select array_remove(array[
    case when w.summary is null or w.description is null then 'basics' end,
    case when w.artwork is null then 'artwork' end,
    case when w.audience is null then 'audience' end,
    case when not exists (select 1 from public.workshop_sessions s where s.workshop = w.id) then 'sessions' end,
    case when w.seats is null or w.closes is null then 'seats' end,
    'form',
    'content',
    'instructors'
  ], null);
$$;
revoke all on function app.workshop_missing(public.workshops) from public, anon, authenticated;

create function public.workshop_management()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Sign in first' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'can_create', app.holds(me, 'workshops', true, null),
    'drafts', coalesce((
      select jsonb_agg(jsonb_build_object('id', w.id, 'name', w.name, 'missing', app.workshop_missing(w))
                       order by w.updated_at desc)
        from public.workshops w
       where w.published_at is null and app.works_on(me, w.id)), '[]'::jsonb));
end;
$$;
comment on function public.workshop_management() is 'P1.22: the drafts I work on and whether I may create one.';
revoke all on function public.workshop_management() from public, anon;
grant execute on function public.workshop_management() to authenticated;
