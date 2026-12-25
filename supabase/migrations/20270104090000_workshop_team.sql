-- P2.13 Workshop team (80:1035, 457:37716; vision 7.9): who runs a workshop, what each one is
-- in it (lead, instructor of a group, teacher of some sessions, organiser, or words of their
-- own), and their powers for this workshop only.
--
-- Naming someone takes the right to edit the workshop. Giving powers, or making someone lead,
-- stays with who may grant (the app admin, and whoever holds that right) and with the
-- workshop's lead, who has every workshop power there (vision 7.9, answered 7 Dec).

create table public.workshop_team (
  workshop uuid not null references public.workshops (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  lead boolean not null default false,
  -- instructor, teacher, organiser and volunteer are the app's words, in its three languages;
  -- anything else shows as written.
  role text check (role is null or length(btrim(role)) between 1 and 60),
  added_by uuid references public.profiles (id) on delete set null,
  added_at timestamptz not null default now(),
  primary key (workshop, person)
);
create index workshop_team_person on public.workshop_team (person);
create index workshop_team_added_by on public.workshop_team (added_by);
comment on table public.workshop_team is 'P2.13: who runs a workshop and what each one is in it; read and written by the functions only.';

create table public.workshop_team_groups (
  workshop uuid not null,
  person uuid not null,
  grp uuid not null references public.workshop_groups (id) on delete cascade,
  primary key (person, grp),
  foreign key (workshop, person) references public.workshop_team (workshop, person) on delete cascade
);
create index workshop_team_groups_member on public.workshop_team_groups (workshop, person);
create index workshop_team_groups_grp on public.workshop_team_groups (grp);
comment on table public.workshop_team_groups is 'P2.13: the groups someone of the team teaches; none is all of them.';

create table public.workshop_team_sessions (
  workshop uuid not null,
  person uuid not null,
  session uuid not null references public.workshop_sessions (id) on delete cascade,
  primary key (person, session),
  foreign key (workshop, person) references public.workshop_team (workshop, person) on delete cascade
);
create index workshop_team_sessions_member on public.workshop_team_sessions (workshop, person);
create index workshop_team_sessions_session on public.workshop_team_sessions (session);
comment on table public.workshop_team_sessions is 'P2.13: the sessions someone of the team takes; none is all of them.';

alter table public.workshop_team enable row level security;
alter table public.workshop_team_groups enable row level security;
alter table public.workshop_team_sessions enable row level security;
revoke all on public.workshop_team, public.workshop_team_groups, public.workshop_team_sessions from anon, authenticated;

create function app.leads(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w is not null and exists (
    select 1 from public.workshop_team m where m.workshop = leads.w and m.person = leads.person and m.lead);
$$;
revoke all on function app.leads(uuid, uuid) from public, anon, authenticated;

-- The lead of a workshop holds every power that can be given for one workshop, there.
create or replace function app.holds(person uuid, power text, edit boolean, event uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.is_app_admin(holds.person)
    or exists (
      select 1 from public.title_holders h join public.titles t on t.id = h.title
      where h.person = holds.person and t.all_powers
        and (h.event is null or h.event = holds.event))
    or app.title_gives(holds.person, holds.power, holds.edit, holds.event)
    or exists (
      select 1 from public.person_powers pp
      where pp.person = holds.person and pp.power = holds.power
        and (pp.event is null or pp.event = holds.event)
        and case when holds.edit then pp.can_edit else pp.can_view end)
    or (app.leads(holds.person, holds.event)
        and exists (select 1 from public.powers k where k.key = holds.power and k.per_event));
$$;

-- Whether someone has anything to do in a workshop's management: works on it, is on its team,
-- or holds a power for it alone.
create function app.helps_run(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.works_on(helps_run.person, helps_run.w), false)
    or exists (select 1 from public.workshop_team m where m.workshop = helps_run.w and m.person = helps_run.person)
    or exists (select 1 from public.person_powers pp where pp.event = helps_run.w and pp.person = helps_run.person)
    or exists (select 1 from public.title_holders h where h.event = helps_run.w and h.person = helps_run.person);
$$;
revoke all on function app.helps_run(uuid, uuid) from public, anon, authenticated;

-- May the signed-in person give powers for this workshop to `target`?
create function app.may_empower(w uuid, target uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.may_grant_to(may_empower.target), false)
    or (app.leads((select auth.uid()), may_empower.w)
        and may_empower.target is distinct from (select auth.uid())
        and not app.is_app_admin(may_empower.target));
$$;
revoke all on function app.may_empower(uuid, uuid) from public, anon, authenticated;

create function public.workshop_team(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
begin
  select * into w from public.workshops x where x.id = workshop_team.workshop;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if me is null or not (app.helps_run(me, w.id)) then
    raise exception 'The team is for who runs the workshop' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'id', w.id, 'name', w.name,
    'may_edit', app.edits_workshop(me, w.id),
    -- May make someone lead and give powers: each person says it for themselves too.
    'may_empower', app.leads(me, w.id) or app.is_app_admin(me) or app.holds(me, 'titles', true, null),
    'groups', coalesce((
      select jsonb_agg(jsonb_build_object('id', g.id, 'name', g.name) order by g.position)
        from public.workshop_groups g where g.workshop = w.id), '[]'::jsonb),
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', s.id, 'title', s.title)) order by s.position)
        from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'powers', (select jsonb_agg(jsonb_build_object('key', p.key, 'name', p.name) order by p.sort) from public.powers p where p.per_event),
    'people', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.full_name, 'username', p.username,
               'me', nullif(p.id = me, false),
               'lead', nullif(coalesce(m.lead, false), false),
               'role', m.role,
               'groups', (select jsonb_agg(g.grp) from public.workshop_team_groups g where g.workshop = w.id and g.person = p.id),
               'sessions', (select jsonb_agg(s.session) from public.workshop_team_sessions s where s.workshop = w.id and s.person = p.id),
               'mentors', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('name', t.name, 'n', t.position, 'grp', t.grp)) order by t.position)
                             from public.workshop_teams t where t.workshop = w.id and t.mentor = p.id),
               'powers', (select jsonb_object_agg(pp.power, jsonb_build_object('view', pp.can_view, 'edit', pp.can_edit))
                            from public.person_powers pp where pp.event = w.id and pp.person = p.id),
               'empower', nullif(app.may_empower(w.id, p.id), false)))
             order by coalesce(m.lead, false) desc, m.added_at nulls last, lower(p.full_name))
        from (select x.person from public.workshop_team x where x.workshop = w.id
              union select pp.person from public.person_powers pp where pp.event = w.id
              union select t.mentor from public.workshop_teams t where t.workshop = w.id and t.mentor is not null) who
        join public.profiles p on p.id = who.person and p.closed_at is null
        left join public.workshop_team m on m.workshop = w.id and m.person = p.id), '[]'::jsonb));
end;
$$;
comment on function public.workshop_team(uuid) is 'P2.13: who runs a workshop, what each one is in it and their powers for it.';
revoke all on function public.workshop_team(uuid) from public, anon;
grant execute on function public.workshop_team(uuid) to authenticated;

-- Adds someone, or changes what they are. `lead` and `powers` null leave them as they were;
-- powers is {"attendance": {"view": true, "edit": true}}, and what it leaves out is taken away.
create function public.save_team_member(
  workshop uuid, person uuid, role text, groups uuid[], sessions uuid[],
  lead boolean default null, powers jsonb default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  w public.workshops;
  leads_now boolean;
begin
  select * into w from public.workshops x where x.id = save_team_member.workshop for update;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not coalesce(app.edits_workshop(me, w.id), false) then
    raise exception 'The team needs the workshops power' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = save_team_member.person and p.closed_at is null) then
    raise exception 'Nobody is there' using errcode = 'P0002';
  end if;
  leads_now := app.leads(save_team_member.person, w.id);
  if (save_team_member.powers is not null or coalesce(save_team_member.lead, leads_now) <> leads_now)
     and not app.may_empower(w.id, save_team_member.person) then
    raise exception 'Only the lead, or who may give powers, gives them' using errcode = '42501';
  end if;
  if exists (select 1 from unnest(save_team_member.groups) g
              where not exists (select 1 from public.workshop_groups x where x.id = g and x.workshop = w.id))
     or exists (select 1 from unnest(save_team_member.sessions) s
              where not exists (select 1 from public.workshop_sessions x where x.id = s and x.workshop = w.id)) then
    raise exception 'Not a group or session of this workshop' using errcode = '22023';
  end if;
  if save_team_member.powers is not null and (
      jsonb_typeof(save_team_member.powers) <> 'object'
      or exists (select 1 from jsonb_object_keys(save_team_member.powers) k
                  where not exists (select 1 from public.powers p where p.key = k and p.per_event))) then
    raise exception 'Not a power for one workshop' using errcode = '22023';
  end if;

  insert into public.workshop_team as m (workshop, person, lead, role, added_by)
  values (w.id, save_team_member.person, coalesce(save_team_member.lead, false), nullif(btrim(save_team_member.role), ''), me)
  on conflict on constraint workshop_team_pkey do update
     set lead = coalesce(save_team_member.lead, m.lead), role = excluded.role;
  delete from public.workshop_team_groups g where g.workshop = w.id and g.person = save_team_member.person;
  insert into public.workshop_team_groups (workshop, person, grp)
    select distinct w.id, save_team_member.person, g from unnest(save_team_member.groups) g;
  delete from public.workshop_team_sessions s where s.workshop = w.id and s.person = save_team_member.person;
  insert into public.workshop_team_sessions (workshop, person, session)
    select distinct w.id, save_team_member.person, s from unnest(save_team_member.sessions) s;

  if save_team_member.powers is not null then
    delete from public.person_powers pp
     where pp.event = w.id and pp.person = save_team_member.person
       and not coalesce((save_team_member.powers -> pp.power ->> 'view')::boolean
                     or (save_team_member.powers -> pp.power ->> 'edit')::boolean, false);
    insert into public.person_powers as pp (person, power, event, can_view, can_edit, granted_by)
      select save_team_member.person, k.key, w.id,
             coalesce((k.value ->> 'view')::boolean, false), coalesce((k.value ->> 'edit')::boolean, false), me
        from jsonb_each(save_team_member.powers) k
       where coalesce((k.value ->> 'view')::boolean, false) or coalesce((k.value ->> 'edit')::boolean, false)
    on conflict (person, power, coalesce(event, '00000000-0000-0000-0000-000000000000')) do update
       set can_view = excluded.can_view, can_edit = excluded.can_edit, granted_by = me
     where (pp.can_view, pp.can_edit) is distinct from (excluded.can_view, excluded.can_edit);
  end if;
end;
$$;
comment on function public.save_team_member(uuid, uuid, text, uuid[], uuid[], boolean, jsonb) is 'P2.13: adds someone to a workshop''s team, or changes what they are and may do.';
revoke all on function public.save_team_member(uuid, uuid, text, uuid[], uuid[], boolean, jsonb) from public, anon;
grant execute on function public.save_team_member(uuid, uuid, text, uuid[], uuid[], boolean, jsonb) to authenticated;

-- They lose their powers for the workshop; a team they mentored waits for another mentor.
create function public.remove_team_member(workshop uuid, person uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  perform 1 from public.workshops x where x.id = remove_team_member.workshop for update;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not coalesce(app.edits_workshop(me, remove_team_member.workshop), false) then
    raise exception 'The team needs the workshops power' using errcode = '42501';
  end if;
  -- Taking powers away is as much a grant as giving them; leaving by oneself is not.
  if remove_team_member.person is distinct from me
     and (app.leads(remove_team_member.person, remove_team_member.workshop)
          or exists (select 1 from public.person_powers pp
                      where pp.event = remove_team_member.workshop and pp.person = remove_team_member.person))
     and not app.may_empower(remove_team_member.workshop, remove_team_member.person) then
    raise exception 'Only the lead, or who may give powers, takes them away' using errcode = '42501';
  end if;
  delete from public.person_powers pp where pp.event = remove_team_member.workshop and pp.person = remove_team_member.person;
  update public.workshop_teams t set mentor = null
   where t.workshop = remove_team_member.workshop and t.mentor = remove_team_member.person;
  delete from public.workshop_team m where m.workshop = remove_team_member.workshop and m.person = remove_team_member.person;
end;
$$;
comment on function public.remove_team_member(uuid, uuid) is 'P2.13: takes someone off a workshop''s team, with their powers for it.';
revoke all on function public.remove_team_member(uuid, uuid) from public, anon;
grant execute on function public.remove_team_member(uuid, uuid) to authenticated;

create trigger workshop_team_audit after insert or update or delete on public.workshop_team
  for each row execute function app.audit();

-- Instructors are there once someone teaches.
create or replace function app.workshop_missing(w public.workshops)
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
    case when not w.no_questions
              and not exists (select 1 from public.workshop_questions q where q.workshop = w.id) then 'form' end,
    'content',
    case when not exists (select 1 from public.workshop_team m
                           where m.workshop = w.id and m.role in ('instructor', 'teacher')) then 'instructors' end
  ], null);
$$;

-- Workshop management lists what someone helps run, not only what they edit.
do $do$
declare
  body text := pg_get_functiondef('app.published_workshops(uuid, boolean)'::regprocedure);
  changed text := replace(body, 'app.works_on(published_workshops.person, w.id)', 'app.helps_run(published_workshops.person, w.id)');
begin
  if changed = body then
    raise exception 'published_workshops has changed';
  end if;
  execute changed;
end;
$do$;

-- What can be opened because of one workshop: the powers held for some workshop only, and
-- being on a team.
create or replace function public.my_powers()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'app_admin', app.is_app_admin((select auth.uid())),
    'asked', app.ticket_gives((select auth.uid()), null, null)
             or exists (select 1 from public.workshop_team m where m.person = (select auth.uid())),
    'contacts', app.opens_contacts((select auth.uid())),
    'some', coalesce((
      select jsonb_agg(p.key order by p.sort) from public.powers p
       where p.per_event and (
         exists (select 1 from public.person_powers pp
                  where pp.person = (select auth.uid()) and pp.event is not null and pp.power = p.key)
         or exists (select 1 from app.title_powers_of((select auth.uid())) x
                     where x.event is not null and x.power = p.key and (x.can_view or x.can_edit))
         or exists (select 1 from public.workshop_team m where m.person = (select auth.uid()) and m.lead))), '[]'::jsonb),
    'powers', coalesce(jsonb_object_agg(p.key, jsonb_build_object(
      'view', app.holds((select auth.uid()), p.key, false, null),
      'edit', app.holds((select auth.uid()), p.key, true, null))), '{}'::jsonb))
  from public.powers p;
$$;

-- Manage opens for everyone who helps run it, and shows the team.
do $do$
declare
  body text := pg_get_functiondef('public.workshop_manage(uuid)'::regprocedure);
  changed text := replace(replace(body,
    'if not app.works_on(me, w.id) and not app.holds(me, ''attendance'', false, w.id)', 'if not app.helps_run(me, w.id) and not app.holds(me, ''attendance'', false, w.id)'),
    '''messages'', app.holds(me',
    '''team'', (select count(distinct x.person) from (
        select m.person from public.workshop_team m where m.workshop = w.id
        union select pp.person from public.person_powers pp where pp.event = w.id
        union select t.mentor from public.workshop_teams t where t.workshop = w.id) x
       join public.profiles p on p.id = x.person and p.closed_at is null),
    ''edits'', app.edits_workshop(me, w.id),
    ''messages'', app.holds(me');
begin
  if position('helps_run' in changed) = 0 or position('''team''' in changed) = 0 then
    raise exception 'workshop_manage has changed';
  end if;
  execute changed;
end;
$do$;
