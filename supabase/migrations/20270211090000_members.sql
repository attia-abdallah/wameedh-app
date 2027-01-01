-- P6.22 Members (R133, R136): the club's teams and who is in them, everyone from A to Z, and who
-- knows what. A team is made of titles: whoever holds one of them in the whole club is in it, and
-- the titles shown on the board lead it. The board is the titles shown on it, so it isn't kept.

create table public.teams (
  id uuid primary key default gen_random_uuid(),
  -- The app's own teams have a key it translates; the others show as written.
  builtin text unique check (builtin ~ '^[a-z_]+$'),
  name text not null check (length(btrim(name)) between 1 and 60),
  sort int not null default 1000,
  created_at timestamptz not null default now()
);
create unique index teams_name_key on public.teams (lower(btrim(name)));
comment on table public.teams is 'P6.22, P6.25: the club''s teams; their people come from the titles.';
alter table public.teams enable row level security;
revoke all on public.teams from public, anon, authenticated;
grant select on public.teams to authenticated;
create policy "teams: read" on public.teams for select to authenticated using (true);

insert into public.teams (builtin, name, sort) values
  ('media', 'Media', 10), ('projects', 'Projects', 20), ('logistics', 'Logistics', 30), ('sponsoring', 'Sponsoring', 40),
  ('external_relations', 'External relations', 50), ('learning', 'Learning', 60), ('events', 'Events', 70);

alter table public.titles add column team uuid references public.teams (id) on delete set null;
create index titles_team on public.titles (team);
comment on column public.titles.team is 'P0.34: the team its holders are in.';
update public.titles t set team = m.id
  from (values ('head_of_media', 'media'), ('media_team', 'media'), ('head_of_projects', 'projects'), ('project_head', 'projects'),
    ('head_of_logistics', 'logistics'), ('logistics', 'logistics'), ('sponsoring', 'sponsoring'),
    ('external_relations', 'external_relations'), ('learning', 'learning'), ('events', 'events')) v (title, team)
  join public.teams m on m.builtin = v.team
 where t.builtin = v.title;

-- Somebody of the club: a title of it, other than App admin alone.
create function app.in_club(person uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select exists (select 1 from public.title_holders h join public.titles t on t.id = h.title
                  where h.person = in_club.person and h.event is null and t.builtin is distinct from 'app_admin');
$$;
revoke all on function app.in_club(uuid) from public, anon, authenticated;

-- What they can do, for whoever wants to say it: nobody has to.
insert into public.profile_questions (key, kind, label, hint, required, locks, seen_by, position)
select 'skills', 'short_text', '{"en": "Skills", "fr": "Compétences", "ar": "المهارات"}',
  '{"en": "Members find you by them, like KiCad, soldering, STM32", "fr": "Les membres te trouvent grâce à elles, par exemple KiCad, soudure, STM32", "ar": "يجدك الأعضاء بها، مثل KiCad، اللحام، STM32"}',
  false, false, 'everyone', coalesce(max(position), 0) + 10 from public.profile_questions
on conflict (key) do nothing;

-- {teams: [{id, builtin, name, people: [{id, title, builtin}]}], people: [{id, name, username, level, title, builtin, skills}]}.
-- Null: not for who asks. People are in the order of their names; in a team, who leads it is first.
create function public.members_page()
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.in_club(me) or app.holds(me, 'people', false, null)) then
    return null;
  end if;
  return (
    with h as (
      select h.person, p.full_name, t.id as title, t.name, t.builtin, t.on_board, t.team, t.sort
        from public.title_holders h join public.titles t on t.id = h.title join public.profiles p on p.id = h.person
       where h.event is null and p.closed_at is null and t.builtin is distinct from 'app_admin'),
    their_first as (
      select distinct on (h.person) h.person, h.full_name, h.name, h.builtin from h order by h.person, (h.builtin is not distinct from 'member'), h.sort, h.name),
    answers as (
      select a.person, q.key, btrim(a.value #>> '{}') as said from public.profile_answers a join public.profile_questions q on q.id = a.question
       where q.key in ('level', 'skills') and q.active and q.seen_by = 'everyone' and btrim(coalesce(a.value #>> '{}', '')) <> ''),
    in_team as (
      select distinct on (x.team, x.person) x.* from (
        select h.team, h.person, h.full_name, h.name, h.builtin, h.on_board, h.sort from h where h.team is not null
        union all select null, h.person, h.full_name, h.name, h.builtin, h.on_board, h.sort from h where h.on_board) x
       order by x.team, x.person, x.on_board desc, x.sort, x.name)
    select jsonb_build_object(
      'teams', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', coalesce(m.id::text, 'board'), 'builtin', case when x.team is null then 'board' else m.builtin end,
                 'name', coalesce(m.name, 'Board'), 'people', x.people)) order by x.team is not null, m.sort, lower(m.name))
          from (select i.team, jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', i.person, 'title', i.name, 'builtin', i.builtin))
                         order by i.on_board desc, i.sort, lower(i.full_name), i.person) as people
                  from in_team i group by i.team) x
          left join public.teams m on m.id = x.team), '[]'::jsonb),
      'people', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', f.person, 'name', f.full_name, 'username', p.username, 'title', f.name, 'builtin', f.builtin,
                 'level', (select a.said from answers a where a.person = f.person and a.key = 'level'),
                 'skills', (select a.said from answers a where a.person = f.person and a.key = 'skills')))
               order by lower(f.full_name), f.person)
          from their_first f join public.profiles p on p.id = f.person), '[]'::jsonb)));
end;
$$;
comment on function public.members_page() is 'P6.22: the members, for the members: what each shows of their profile.';
revoke all on function public.members_page() from public, anon;
grant execute on function public.members_page() to authenticated;

-- On somebody's page: the workshops they gave, the latest first.
do $do$
declare
  was text := replace(pg_get_functiondef('public.public_profile(uuid)'::regprocedure), E'\r', '');
  a text := '''admin_view'', app.holds(me, ''people'', false, null)';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'public_profile has changed'; end if;
  execute replace(was, a, '''given'', (select jsonb_agg(jsonb_build_object(''name'', w.name, ''day'', app.last_day(w.id)) order by app.last_day(w.id) desc, w.id)
      from public.workshop_team g join public.workshops w on w.id = g.workshop
     where g.person = p.id and (g.lead or g.role in (''instructor'', ''teacher'')) and w.published_at is not null
       and app.is_done(w.id) and coalesce(app.audience_can(me, w.audience, false), true)),
    ' || a);
end;
$do$;

-- P0.34: a title's team. An app that isn't updated yet doesn't send it: null leaves it, '' takes it
-- off; a team's id, or the name of a new one. A team of one's own that no title is in any more goes.
drop function public.save_title(uuid, text, boolean, jsonb, text, text);
create function public.save_title(id uuid, name text, on_board boolean, powers jsonb, fr text default null, ar text default null, team text default null)
returns jsonb language plpgsql security definer set search_path = ''
as $$
#variable_conflict use_column
declare
  t_id uuid := save_title.id;
  every boolean;
  said text := btrim(save_title.team);
  its uuid;
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Titles are the app admin''s' using errcode = '42501';
  end if;
  if save_title.name is null or btrim(save_title.name) = '' then
    raise exception 'Give the title a name' using errcode = '22023';
  end if;
  if said <> '' then
    select m.id into its from public.teams m where m.id::text = said or lower(btrim(m.name)) = lower(said);
    if its is null then
      if length(said) > 60 then raise exception 'The team''s name is too long' using errcode = '22023'; end if;
      insert into public.teams (name) values (said) returning public.teams.id into its;
    end if;
  end if;
  if t_id is null then
    insert into public.titles (name, on_board, name_fr, name_ar, team)
    values (btrim(save_title.name), save_title.on_board, nullif(btrim(save_title.fr), ''), nullif(btrim(save_title.ar), ''), its)
    returning public.titles.id into t_id;
    every := false;
  else
    update public.titles t set name = btrim(save_title.name), on_board = save_title.on_board,
      name_fr = case when save_title.fr is null then t.name_fr else nullif(btrim(save_title.fr), '') end,
      name_ar = case when save_title.ar is null then t.name_ar else nullif(btrim(save_title.ar), '') end,
      team = case when said is null then t.team else its end
    where t.id = t_id and t.builtin is distinct from 'app_admin'
    returning t.all_powers into every;
    if not found then
      raise exception 'No such title' using errcode = 'P0002';
    end if;
  end if;
  delete from public.teams m where m.builtin is null and not exists (select 1 from public.titles t where t.team = m.id);
  -- A title with every power has no list to change.
  if not every then
    delete from public.title_powers tp where tp.title = t_id;
    insert into public.title_powers (title, power, can_view, can_edit)
    select t_id, x ->> 'key', coalesce((x ->> 'view')::boolean, false), coalesce((x ->> 'edit')::boolean, false)
    from jsonb_array_elements(coalesce(save_title.powers, '[]'::jsonb)) as x
    where coalesce((x ->> 'view')::boolean, false) or coalesce((x ->> 'edit')::boolean, false);
  end if;
  return jsonb_build_object('id', t_id, 'holders', (
    select count(distinct h.person) from public.title_holders h
    join public.profiles p on p.id = h.person and p.closed_at is null
    where h.title = t_id));
end;
$$;
comment on function public.save_title(uuid, text, boolean, jsonb, text, text, text) is 'P0.34: create or change a title, its names, its team and the powers it comes with, at once.';
revoke all on function public.save_title(uuid, text, boolean, jsonb, text, text, text) from public, anon;
grant execute on function public.save_title(uuid, text, boolean, jsonb, text, text, text) to authenticated;

do $do$
declare
  was text := replace(pg_get_functiondef('public.titles_overview()'::regprocedure), E'\r', '');
  a text := '''on_board'', t.on_board,';
begin
  if (length(was) - length(replace(was, a, ''))) / length(a) <> 1 then raise exception 'titles_overview has changed'; end if;
  execute replace(was, a, a || ' ''team'', t.team,');
end;
$do$;
