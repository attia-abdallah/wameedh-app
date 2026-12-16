-- P0.49 Give stars (abdallah, 16 Dec): "when i open it i can decide how many stars to
-- give, not locked at one", and "the answer to what it's for is for the log, not to be
-- shown to anyone else".
--
-- * One giving carries 1 to 10 stars and one reason.
-- * The Points and stars tab lists each giving as how many, who and when: no reason. The
--   reason is in the audit log only (the row's insert keeps it), for the audit log power.
-- * Taking back takes back that giving, all its stars.
-- * The public profile counts every star: a giving of 3 is 3 stars on its day.

alter table public.stars add column count integer not null default 1 check (count between 1 and 10);
comment on table public.stars is 'P0.49: stars given 1 to 10 at a time with a reason that only the log shows (R151, 16 Dec).';

create or replace function public.person_stars(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  sees_stars boolean := app.holds(me, 'badges', false, null) or app.holds(me, 'badges', true, null);
  sees_points boolean := app.holds(me, 'points', false, null) or app.holds(me, 'points', true, null);
begin
  if me is null or not (sees_stars or sees_points) then
    raise exception 'Points and stars need the points or the stars and badges power' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = target) then
    raise exception 'No such account' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'points', case when sees_points then jsonb_build_object(
      'checkins', 0, 'checkin_points', 0, 'tickets', 0, 'ticket_points', 0,
      'volunteering', 0, 'volunteering_points', 0) end,
    'stars', case when sees_stars then coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', s.id, 'count', s.count, 'by', g.full_name,
        'at', to_char(s.given_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')))
        order by s.given_at desc)
      from public.stars s left join public.profiles g on g.id = s.given_by
      where s.person = target and s.taken_back_at is null), '[]'::jsonb) end,
    'gives', app.holds(me, 'badges', true, null)));
end;
$$;

drop function public.give_star(uuid, text);
create function public.give_star(target uuid, reason text, count integer default 1)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  id uuid;
begin
  if me is null or not app.holds(me, 'badges', true, null) then
    raise exception 'Giving stars needs the stars and badges power' using errcode = '42501';
  end if;
  if target = me then
    raise exception 'Nobody gives themselves a star' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = target and p.closed_at is null) then
    raise exception 'No such open account' using errcode = 'P0002';
  end if;
  if length(btrim(coalesce(reason, ''))) not between 1 and 200 then
    raise exception 'What it''s for, in 1 to 200 characters' using errcode = '22023';
  end if;
  if count is null or count not between 1 and 10 then
    raise exception '1 to 10 stars at a time' using errcode = '22023';
  end if;
  insert into public.stars (person, reason, given_by, count) values (target, btrim(reason), me, give_star.count)
  returning stars.id into id;
  insert into public.inbox_notes (person, kind, data)
  values (target, 'star_given', jsonb_build_object('by', me, 'count', give_star.count,
    'by_name', (select p.full_name from public.profiles p where p.id = me)));
  return id;
end;
$$;
comment on function public.give_star(uuid, text, integer) is 'P0.49: 1 to 10 stars with what they''re for (the log only); the person gets a note without the reason.';
revoke all on function public.give_star(uuid, text, integer) from public, anon;
grant execute on function public.give_star(uuid, text, integer) to authenticated;

create or replace function app.star_days(target uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(to_char(s.given_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') order by s.given_at desc)
  from public.stars s cross join lateral generate_series(1, s.count)
  where s.person = target and s.taken_back_at is null
$$;
