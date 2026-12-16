-- P0.49 Give a star (R72, R87, R151; drawn in the Person page, 242:112581 to 242:113496):
-- the Stars and badges power gives someone one star at a time, with what it's for.
--
-- * R151 (abdallah, 16 Dec): the reason is for the log, not the public profile. The admin
--   side (the Person page's Points and stars tab) lists each star with its reason, who gave
--   it and when; the public profile shows how many stars, without reasons. In public, the
--   badges carry reasons (phase 8).
-- * Taking a star back hides it everywhere; the row stays, and the log keeps both.
-- * The person gets a note in Inbox ("a star from Nour Hamidi"), without the reason.
-- * Points (QR check-ins, tickets done, volunteering) come with their phases; until then
--   the tab shows them at 0.

create table public.stars (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  reason text not null check (length(btrim(reason)) between 1 and 200),
  given_by uuid references public.profiles (id) on delete set null,
  given_at timestamptz not null default now(),
  taken_back_at timestamptz,
  taken_back_by uuid references public.profiles (id) on delete set null
);
comment on table public.stars is 'P0.49: stars given one at a time with a reason; the reason stays on the admin side and in the log (R151).';
create index stars_person on public.stars (person, given_at desc);
alter table public.stars enable row level security;
revoke all on public.stars from anon, authenticated;
create trigger stars_audit after insert or update or delete on public.stars
  for each row execute function app.audit();

-- The Points and stars tab: the stars with their reasons (the badges power, view), and the
-- points (the points power, view).
create function public.person_stars(target uuid)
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
        'id', s.id, 'reason', s.reason, 'by', g.full_name,
        'at', to_char(s.given_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')))
        order by s.given_at desc)
      from public.stars s left join public.profiles g on g.id = s.given_by
      where s.person = target and s.taken_back_at is null), '[]'::jsonb) end,
    'gives', app.holds(me, 'badges', true, null)));
end;
$$;
comment on function public.person_stars(uuid) is 'P0.49: the Points and stars tab of one person.';
revoke all on function public.person_stars(uuid) from public, anon;
grant execute on function public.person_stars(uuid) to authenticated;

create function public.give_star(target uuid, reason text)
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
    raise exception 'Giving a star needs the stars and badges power' using errcode = '42501';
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
  insert into public.stars (person, reason, given_by) values (target, btrim(reason), me)
  returning stars.id into id;
  insert into public.inbox_notes (person, kind, data)
  values (target, 'star_given', jsonb_build_object('by', me,
    'by_name', (select p.full_name from public.profiles p where p.id = me)));
  return id;
end;
$$;
comment on function public.give_star(uuid, text) is 'P0.49: one star with what it''s for; the person gets a note without the reason.';
revoke all on function public.give_star(uuid, text) from public, anon;
grant execute on function public.give_star(uuid, text) to authenticated;

create function public.take_back_star(star uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'badges', true, null) then
    raise exception 'Taking a star back needs the stars and badges power' using errcode = '42501';
  end if;
  update public.stars s set taken_back_at = now(), taken_back_by = me
  where s.id = star and s.taken_back_at is null;
  if not found then
    raise exception 'No such star' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.take_back_star(uuid) is 'P0.49: the star leaves the profile; the log keeps it.';
revoke all on function public.take_back_star(uuid) from public, anon;
grant execute on function public.take_back_star(uuid) to authenticated;

-- The public profile shows each star's day, newest first, never what it was for (R151).
create or replace function app.star_days(target uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(to_char(s.given_at at time zone 'Africa/Algiers', 'YYYY-MM-DD') order by s.given_at desc)
  from public.stars s where s.person = target and s.taken_back_at is null
$$;

create or replace function public.public_profile(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  p public.profiles;
begin
  if me is null then
    raise exception 'Signed in only' using errcode = '42501';
  end if;
  select * into p from public.profiles where id = target and closed_at is null;
  if not found then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', p.id,
    'full_name', p.full_name,
    'username', p.username,
    'photo', p.photo is not null,
    'titles', coalesce((
      select jsonb_agg(jsonb_build_object('name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
      from public.title_holders h join public.titles t on t.id = h.title
      where h.person = p.id and h.event is null), '[]'::jsonb),
    'level', (
      select a.value #>> '{}' from public.profile_answers a
      join public.profile_questions q on q.id = a.question
      where a.person = p.id and q.key = 'level'),
    -- Joined the club when an admin filled it in, else the account's day (as People).
    'since', coalesce((
      select (a.value #>> '{}') || '-01'
      from public.admin_answers a join public.admin_fields f on f.id = a.field
      where a.person = p.id and f.key = 'joined'),
      to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')),
    -- Only what they made public; phone and email values come from the account.
    'contacts', coalesce((
      select jsonb_agg(jsonb_build_object('kind', c.kind, 'value',
          case c.kind
            when 'phone' then p.phone
            when 'email' then (select u.email from auth.users u where u.id = p.id)
            else c.value end)
        order by array_position(array['email','phone','linkedin','instagram','telegram','github'], c.kind))
      from public.contacts c
      where c.person = p.id and c.public
        and coalesce(case c.kind when 'phone' then p.phone
          when 'email' then (select u.email from auth.users u where u.id = p.id)
          else c.value end, '') <> ''), '[]'::jsonb),
    -- Each star's day, never what it was for (R151); none shows nothing.
    'stars', app.star_days(p.id),
    -- The people power (view) opens the admin view (P0.31) from here.
    'admin_view', app.holds(me, 'people', false, null)
  ));
end;
$$;
