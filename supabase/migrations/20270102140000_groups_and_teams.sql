-- P2.05, Groups and teams (R28, R29; abdallah, 16 Dec): who is in which group of a workshop,
-- and teams inside a group (or in the workshop itself when it has no groups), each with a
-- mentor and a number of people.
-- * Seats and people per team are what Shuffle fills up to, never a refusal: a move by hand
--   can go past them.
-- * Shuffle deals again everyone who isn't locked. Moving by hand doesn't lock.
-- * Only accepted people have a place; one who stops being accepted leaves it.
-- * A team without a name is shown by its number, in the reader's language.
-- Errors: P0002 (no such workshop, group, team or accepted person), 42501, 22023.

create table public.workshop_teams (
  id uuid primary key default app.uuid_v7(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  grp uuid references public.workshop_groups (id) on delete cascade,
  position int not null,
  name text check (name is null or length(btrim(name)) between 1 and 60),
  mentor uuid references public.profiles (id) on delete set null,
  people int not null default 5 check (people between 1 and 500)
);
create index workshop_teams_workshop on public.workshop_teams (workshop, grp, position);
create index workshop_teams_grp on public.workshop_teams (grp);
create index workshop_teams_mentor on public.workshop_teams (mentor);
comment on table public.workshop_teams is 'P2.05: the teams of a workshop or of one of its groups; read and written by the functions only.';
alter table public.workshop_teams enable row level security;
revoke all on public.workshop_teams from anon, authenticated;

create table public.workshop_places (
  application uuid primary key references public.workshop_applications (id) on delete cascade,
  grp uuid references public.workshop_groups (id) on delete set null,
  grp_locked boolean not null default false,
  team uuid references public.workshop_teams (id) on delete set null,
  team_locked boolean not null default false
);
create index workshop_places_grp on public.workshop_places (grp);
create index workshop_places_team on public.workshop_places (team);
comment on table public.workshop_places is 'P2.05: the group and the team of each accepted person; read and written by the functions only.';
alter table public.workshop_places enable row level security;
revoke all on public.workshop_places from anon, authenticated;

create function app.leaves_place()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  delete from public.workshop_places p where p.application = new.id;
  return null;
end;
$$;
revoke all on function app.leaves_place() from public, anon, authenticated;
create trigger workshop_applications_leaves_place after update of status on public.workshop_applications
  for each row when (old.status = 'accepted' and new.status <> 'accepted') execute function app.leaves_place();

create function public.workshop_people(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshops;
begin
  perform app.must_review(workshop_people.workshop, false);
  select * into w from public.workshops x where x.id = workshop_people.workshop;
  return jsonb_build_object(
    'id', w.id, 'name', w.name, 'may_edit', app.edits_workshop((select auth.uid()), w.id),
    'groups', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', g.id, 'name', g.name, 'room', g.room, 'seats', g.seats)) order by g.position)
        from public.workshop_groups g where g.workshop = w.id), '[]'::jsonb),
    'teams', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'grp', t.grp, 'name', t.name, 'people', t.people,
               'mentor', (select jsonb_build_object('id', m.id, 'name', m.full_name) from public.profiles m where m.id = t.mentor)))
             order by t.position)
        from public.workshop_teams t where t.workshop = w.id), '[]'::jsonb),
    'people', coalesce((
      with info as (
        select a.person, q.key, a.value #>> '{}' as value
          from public.profile_answers a join public.profile_questions q on q.id = a.question
         where q.key in ('level', 'group'))
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', a.id, 'person', p.id, 'name', p.full_name,
               'level', (select i.value from info i where i.person = p.id and i.key = 'level'),
               'class', (select i.value from info i where i.person = p.id and i.key = 'group'),
               'grp', l.grp, 'grp_locked', nullif(l.grp_locked and l.grp is not null, false),
               'team', l.team, 'team_locked', nullif(l.team_locked and l.team is not null, false)))
             order by p.full_name, a.id)
        from public.workshop_applications a
        join public.profiles p on p.id = a.person
        left join public.workshop_places l on l.application = a.id
       where a.workshop = w.id and a.status = 'accepted'), '[]'::jsonb));
end;
$$;
comment on function public.workshop_people(uuid) is 'P2.05: the groups, the teams and the accepted people of a workshop, each with their place.';

-- Puts each person exactly where it says: [{"id", "grp", "grp_locked", "team", "team_locked"}].
-- One call for putting in, moving, locking, taking out, and undoing any of them.
create function public.place_people(workshop uuid, places jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  n int;
begin
  perform app.must_review(place_people.workshop, true);
  if place_people.places is null or jsonb_typeof(place_people.places) <> 'array'
     or jsonb_array_length(place_people.places) not between 1 and 5000 then
    raise exception 'Not places' using errcode = '22023';
  end if;
  -- Accepted people of this workshop only, and they stay so while this runs.
  perform 1 from public.workshop_applications a
    where a.workshop = place_people.workshop and a.status = 'accepted'
      and a.id in (select (x ->> 'id')::uuid from jsonb_array_elements(place_people.places) x)
    order by a.id for share;
  get diagnostics n = row_count;
  if n <> jsonb_array_length(place_people.places) then
    raise exception 'Someone isn''t accepted any more' using errcode = 'P0002';
  end if;
  if exists (
    select 1 from jsonb_to_recordset(place_people.places) as x (id uuid, grp uuid, team uuid)
     where (x.grp is not null and not exists (
              select 1 from public.workshop_groups g where g.id = x.grp and g.workshop = place_people.workshop))
        or (x.team is not null and not exists (
              select 1 from public.workshop_teams t where t.id = x.team and t.workshop = place_people.workshop
                 and t.grp is not distinct from x.grp))) then
    raise exception 'No such group or team' using errcode = 'P0002';
  end if;
  insert into public.workshop_places (application, grp, grp_locked, team, team_locked)
  select x.id, x.grp, x.grp is not null and coalesce(x.grp_locked, false),
         x.team, x.team is not null and coalesce(x.team_locked, false)
    from jsonb_to_recordset(place_people.places) as x (id uuid, grp uuid, grp_locked boolean, team uuid, team_locked boolean)
  on conflict (application) do update
     set grp = excluded.grp, grp_locked = excluded.grp_locked, team = excluded.team, team_locked = excluded.team_locked;
end;
$$;
comment on function public.place_people(uuid, jsonb) is 'P2.05: puts accepted people in a group and a team, locks them there, or takes them out.';

-- Deals everyone who isn't locked again: into the groups, or with "teams" into the teams of
-- one group (null: of the workshop). Each goes where the fewest are among those with room
-- left, so nobody is put past the seats; who doesn't fit stays out. Answers how many did.
create function public.shuffle_people(workshop uuid, teams boolean default false, grp uuid default null)
returns int
language plpgsql
security definer
set search_path = ''
as $$
declare
  who uuid;
  spot uuid;
  out_n int := 0;
begin
  perform app.must_review(shuffle_people.workshop, true);
  -- Two shuffles at once take turns.
  perform 1 from public.workshops w where w.id = shuffle_people.workshop for update;
  if shuffle_people.teams and shuffle_people.grp is not null and not exists (
      select 1 from public.workshop_groups g where g.id = shuffle_people.grp and g.workshop = shuffle_people.workshop) then
    raise exception 'No such group' using errcode = 'P0002';
  end if;
  insert into public.workshop_places (application)
  select a.id from public.workshop_applications a
   where a.workshop = shuffle_people.workshop and a.status = 'accepted'
  on conflict (application) do nothing;

  if shuffle_people.teams then
    update public.workshop_places l set team = null
      from public.workshop_applications a
     where a.id = l.application and a.workshop = shuffle_people.workshop
       and l.grp is not distinct from shuffle_people.grp and not l.team_locked;
    for who in
      select l.application from public.workshop_places l join public.workshop_applications a on a.id = l.application
       where a.workshop = shuffle_people.workshop and l.grp is not distinct from shuffle_people.grp and l.team is null
       order by random()
    loop
      select t.id into spot
        from public.workshop_teams t
        left join lateral (select count(*) as n from public.workshop_places l where l.team = t.id) c on true
       where t.workshop = shuffle_people.workshop and t.grp is not distinct from shuffle_people.grp and c.n < t.people
       order by c.n, random() limit 1;
      if spot is null then out_n := out_n + 1; end if;
      update public.workshop_places l set team = spot, team_locked = false where l.application = who;
    end loop;
  else
    -- A new group means leaving the team of the old one.
    update public.workshop_places l set grp = null, team = null, team_locked = false
      from public.workshop_applications a
     where a.id = l.application and a.workshop = shuffle_people.workshop and not l.grp_locked and l.grp is not null;
    for who in
      select l.application from public.workshop_places l join public.workshop_applications a on a.id = l.application
       where a.workshop = shuffle_people.workshop and l.grp is null
       order by random()
    loop
      select g.id into spot
        from public.workshop_groups g
        left join lateral (select count(*) as n from public.workshop_places l where l.grp = g.id) c on true
       where g.workshop = shuffle_people.workshop and (g.seats is null or c.n < g.seats)
       order by c.n, random() limit 1;
      if spot is null then
        out_n := out_n + 1;
      else
        update public.workshop_places l set grp = spot, grp_locked = false, team = null, team_locked = false where l.application = who;
      end if;
    end loop;
  end if;
  return out_n;
end;
$$;
comment on function public.shuffle_people(uuid, boolean, uuid) is 'P2.05: deals the people who aren''t locked into the groups or the teams at random.';

-- One team: its name (null: its number), its mentor and its number of people. Without an id
-- it is a new one, last; a new one without a number takes that of the team before it.
create function public.save_workshop_team(
  workshop uuid, team uuid default null, grp uuid default null, name text default null,
  mentor uuid default null, people int default null)
returns uuid
language plpgsql
security definer
set search_path = ''
as $$
declare
  known uuid;
begin
  perform app.must_review(save_workshop_team.workshop, true);
  if length(btrim(save_workshop_team.name)) > 60 or save_workshop_team.people not between 1 and 500 then
    raise exception 'Not a team' using errcode = '22023';
  end if;
  if save_workshop_team.mentor is not null and not exists (
      select 1 from public.profiles p where p.id = save_workshop_team.mentor) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  if save_workshop_team.team is not null then
    update public.workshop_teams t
       set name = nullif(btrim(save_workshop_team.name), ''), mentor = save_workshop_team.mentor,
           people = coalesce(save_workshop_team.people, t.people)
     where t.id = save_workshop_team.team and t.workshop = save_workshop_team.workshop
    returning t.id into known;
  else
    perform 1 from public.workshops w where w.id = save_workshop_team.workshop for update;
    if save_workshop_team.grp is not null and not exists (
        select 1 from public.workshop_groups g where g.id = save_workshop_team.grp and g.workshop = save_workshop_team.workshop) then
      raise exception 'No such group' using errcode = 'P0002';
    end if;
    insert into public.workshop_teams (workshop, grp, position, name, mentor, people)
    select save_workshop_team.workshop, save_workshop_team.grp, coalesce(max(t.position) + 1, 0),
           nullif(btrim(save_workshop_team.name), ''), save_workshop_team.mentor,
           coalesce(save_workshop_team.people, (array_agg(t.people order by t.position desc))[1], 5)
      from public.workshop_teams t
     where t.workshop = save_workshop_team.workshop and t.grp is not distinct from save_workshop_team.grp
    returning id into known;
  end if;
  if known is null then
    raise exception 'No such team' using errcode = 'P0002';
  end if;
  return known;
end;
$$;
comment on function public.save_workshop_team(uuid, uuid, uuid, text, uuid, int) is 'P2.05: makes or changes a team.';

-- As many teams of that many people as it takes for everyone there, then deals them.
create function public.make_workshop_teams(workshop uuid, grp uuid default null, people int default 5)
returns int
language plpgsql
security definer
set search_path = ''
as $$
declare
  n int;
begin
  perform app.must_review(make_workshop_teams.workshop, true);
  if make_workshop_teams.people is null or make_workshop_teams.people not between 1 and 500 then
    raise exception 'Not a number of people' using errcode = '22023';
  end if;
  perform 1 from public.workshops w where w.id = make_workshop_teams.workshop for update;
  if make_workshop_teams.grp is not null and not exists (
      select 1 from public.workshop_groups g where g.id = make_workshop_teams.grp and g.workshop = make_workshop_teams.workshop) then
    raise exception 'No such group' using errcode = 'P0002';
  end if;
  if exists (select 1 from public.workshop_teams t
              where t.workshop = make_workshop_teams.workshop and t.grp is not distinct from make_workshop_teams.grp) then
    raise exception 'It has teams already' using errcode = '23505';
  end if;
  select ceil(count(*)::numeric / make_workshop_teams.people) into n
    from public.workshop_applications a left join public.workshop_places l on l.application = a.id
   where a.workshop = make_workshop_teams.workshop and a.status = 'accepted'
     and l.grp is not distinct from make_workshop_teams.grp;
  insert into public.workshop_teams (workshop, grp, position, people)
  select make_workshop_teams.workshop, make_workshop_teams.grp, i, make_workshop_teams.people
    from generate_series(0, greatest(n, 1) - 1) i;
  perform public.shuffle_people(make_workshop_teams.workshop, true, make_workshop_teams.grp);
  return greatest(n, 1);
end;
$$;
comment on function public.make_workshop_teams(uuid, uuid, int) is 'P2.05: splits a group, or a workshop without groups, into teams.';

-- Removes one team, or all those of a group (null: of the workshop). The people stay.
create function public.remove_workshop_teams(workshop uuid, team uuid default null, grp uuid default null)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_review(remove_workshop_teams.workshop, true);
  update public.workshop_places l set team = null, team_locked = false
    from public.workshop_teams t
   where t.id = l.team and t.workshop = remove_workshop_teams.workshop
     and (t.id = remove_workshop_teams.team
          or (remove_workshop_teams.team is null and t.grp is not distinct from remove_workshop_teams.grp));
  delete from public.workshop_teams t
   where t.workshop = remove_workshop_teams.workshop
     and (t.id = remove_workshop_teams.team
          or (remove_workshop_teams.team is null and t.grp is not distinct from remove_workshop_teams.grp));
end;
$$;
comment on function public.remove_workshop_teams(uuid, uuid, uuid) is 'P2.05: removes teams; their people stay in the group.';

revoke all on function public.workshop_people(uuid) from public, anon;
revoke all on function public.place_people(uuid, jsonb) from public, anon;
revoke all on function public.shuffle_people(uuid, boolean, uuid) from public, anon;
revoke all on function public.save_workshop_team(uuid, uuid, uuid, text, uuid, int) from public, anon;
revoke all on function public.make_workshop_teams(uuid, uuid, int) from public, anon;
revoke all on function public.remove_workshop_teams(uuid, uuid, uuid) from public, anon;
grant execute on function public.workshop_people(uuid) to authenticated;
grant execute on function public.place_people(uuid, jsonb) to authenticated;
grant execute on function public.shuffle_people(uuid, boolean, uuid) to authenticated;
grant execute on function public.save_workshop_team(uuid, uuid, uuid, text, uuid, int) to authenticated;
grant execute on function public.make_workshop_teams(uuid, uuid, int) to authenticated;
grant execute on function public.remove_workshop_teams(uuid, uuid, uuid) to authenticated;
