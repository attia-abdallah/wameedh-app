-- Titles and powers (docs/decisions/2026-12-12-powers-model.md): the catalogue,
-- titles with the powers they come with, who holds what (club-wide or for one event),
-- extra powers for one person, the checks every later policy uses, and the
-- append-only audit log written by triggers (vision 17.4).

-- Catalogue ----------------------------------------------------------------------------
create table public.powers (
  key text primary key check (key ~ '^[a-z_]+$'),
  sort int not null,
  -- Can also be given for one workshop or event (P0.33 "Per event").
  per_event boolean not null default false
);
comment on table public.powers is 'P0.33: every power; each has a view part and an edit part. The app names them from the key.';

insert into public.powers (key, sort, per_event) values
  ('workshops', 10, true),
  ('attendance', 20, true),
  ('people', 30, false),
  ('titles', 40, false),
  ('pictures', 50, true),
  ('club_posts', 60, false),
  ('inventory', 70, false),
  ('pardon_loan', 80, false),
  ('points', 90, false);

alter table public.powers enable row level security;
create policy "powers: everyone signed in reads the catalogue" on public.powers
  for select to authenticated using (true);
revoke insert, update, delete on public.powers from anon, authenticated;

-- Titles -------------------------------------------------------------------------------
create table public.titles (
  id uuid primary key default gen_random_uuid(),
  -- Built-in titles carry a key the app translates; custom ones have none (R78).
  builtin text unique check (builtin ~ '^[a-z_]+$'),
  name text not null check (length(btrim(name)) between 1 and 80),
  on_board boolean not null default false,
  all_powers boolean not null default false,
  per_workshop boolean not null default false,
  sort int not null default 1000,
  created_at timestamptz not null default now()
);
comment on table public.titles is 'Vision 5.1: titles a person holds; built-in ones have a key, admins add custom ones. on_board: shown in About and Past boards (R76).';
create unique index titles_name_key on public.titles (lower(name));

insert into public.titles (builtin, name, on_board, all_powers, per_workshop, sort) values
  ('app_admin', 'App admin', false, true, false, 10),
  ('president', 'President', true, true, false, 20),
  ('vice_president', 'Vice president', true, false, false, 30),
  ('secretary', 'Secretary', false, false, false, 40),
  ('head_of_projects', 'Head of projects', true, false, false, 50),
  ('project_head', 'Project head', false, false, false, 60),
  ('head_of_media', 'Head of media', true, false, false, 70),
  ('media_team', 'Media team', false, false, false, 80),
  ('head_of_logistics', 'Head of logistics', true, false, false, 90),
  ('logistics', 'Logistics', false, false, false, 100),
  ('external_relations', 'External relations', true, false, false, 110),
  ('sponsoring', 'Sponsoring', true, false, false, 120),
  ('events', 'Events department', true, false, false, 130),
  ('learning', 'Learning department', false, false, false, 140),
  ('board_member', 'Board member', false, false, false, 150),
  ('mentor', 'Mentor', false, false, true, 160),
  ('teacher', 'Teacher', false, false, false, 170),
  ('chairman', 'Chairman', false, false, false, 180),
  ('member', 'Member', false, false, false, 190);

create table public.title_powers (
  title uuid not null references public.titles (id) on delete cascade,
  power text not null references public.powers (key) on delete cascade,
  can_view boolean not null default false,
  can_edit boolean not null default false,
  primary key (title, power),
  check (can_view or can_edit)
);
comment on table public.title_powers is 'R73: the powers a title comes with; holders have them while they hold it.';

-- P0.34: Media team comes with pictures and club posts, and sees workshops.
insert into public.title_powers (title, power, can_view, can_edit)
select t.id, p.power, p.can_view, p.can_edit
from public.titles t,
  (values ('pictures', true, true), ('club_posts', true, true), ('workshops', true, false))
    as p (power, can_view, can_edit)
where t.builtin = 'media_team';

create table public.title_holders (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  title uuid not null references public.titles (id) on delete cascade,
  -- One workshop or event only (a Mentor of one workshop); null is club-wide. Gets its
  -- foreign key when phase 1 creates events.
  event uuid,
  since timestamptz not null default now(),
  granted_by uuid references public.profiles (id) on delete set null
);
create unique index title_holders_once on public.title_holders (person, title, coalesce(event, '00000000-0000-0000-0000-000000000000'));
create index title_holders_title on public.title_holders (title);
comment on table public.title_holders is 'Who holds which title, club-wide or for one event (P0.32).';

create table public.person_powers (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  power text not null references public.powers (key) on delete cascade,
  event uuid,
  can_view boolean not null default false,
  can_edit boolean not null default false,
  granted_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  check (can_view or can_edit)
);
create unique index person_powers_once on public.person_powers (person, power, coalesce(event, '00000000-0000-0000-0000-000000000000'));
comment on table public.person_powers is 'Extra powers for one person on top of their titles, club-wide or for one event (vision 5.1).';

-- Checks -------------------------------------------------------------------------------
create function app.is_app_admin(person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.title_holders h join public.titles t on t.id = h.title
    where h.person = is_app_admin.person and t.builtin = 'app_admin' and h.event is null);
$$;

-- Does `person` hold the view part (or with `edit`, the edit part) of `power`,
-- club-wide or for `event`? View and edit are separate: edit does not imply view.
create function app.holds(person uuid, power text, edit boolean, event uuid)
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
    or exists (
      select 1 from public.title_holders h join public.title_powers tp on tp.title = h.title
      where h.person = holds.person and tp.power = holds.power
        and (h.event is null or h.event = holds.event)
        and case when holds.edit then tp.can_edit else tp.can_view end)
    or exists (
      select 1 from public.person_powers pp
      where pp.person = holds.person and pp.power = holds.power
        and (pp.event is null or pp.event = holds.event)
        and case when holds.edit then pp.can_edit else pp.can_view end);
$$;

-- The signed-in person's check, for policies and the app.
create function public.has_power(power text, edit boolean default false, event uuid default null)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds((select auth.uid()), has_power.power, has_power.edit, has_power.event), false);
$$;
comment on function public.has_power(text, boolean, uuid) is 'Whether the signed-in person holds the view part (or the edit part) of a power, club-wide or for one event.';
revoke all on function public.has_power(text, boolean, uuid) from public;
grant execute on function public.has_power(text, boolean, uuid) to authenticated;

-- May the signed-in person change the titles and powers of `target`? The app admin
-- always; someone holding "Titles and powers, edit" (the right to grant, P0.35) too,
-- but never for the app admin or another holder of that right (vision 5.2).
create function app.may_grant_to(target uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.is_app_admin((select auth.uid()))
    or (app.holds((select auth.uid()), 'titles', true, null)
        and target is distinct from (select auth.uid())
        and not app.is_app_admin(target)
        and not app.holds(target, 'titles', true, null));
$$;

-- What the app shows and hides for the signed-in person: club-wide view and edit per
-- power, and whether they are the app admin.
create function public.my_powers()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'app_admin', app.is_app_admin((select auth.uid())),
    'powers', coalesce(jsonb_object_agg(p.key, jsonb_build_object(
      'view', app.holds((select auth.uid()), p.key, false, null),
      'edit', app.holds((select auth.uid()), p.key, true, null))), '{}'::jsonb))
  from public.powers p;
$$;
comment on function public.my_powers() is 'The signed-in person''s club-wide powers, to show or hide what the app offers.';
revoke all on function public.my_powers() from public;
grant execute on function public.my_powers() to authenticated;

-- Row-level security -------------------------------------------------------------------
alter table public.titles enable row level security;
alter table public.title_powers enable row level security;
alter table public.title_holders enable row level security;
alter table public.person_powers enable row level security;
revoke all on public.titles, public.title_powers, public.title_holders, public.person_powers from anon;

-- Titles show on profiles and the board, so everyone signed in reads them.
create policy "titles: read" on public.titles for select to authenticated using (true);
create policy "title powers: read" on public.title_powers for select to authenticated using (true);
-- Titles themselves (P0.34) are the app admin's.
create policy "titles: the app admin writes" on public.titles for all to authenticated
  using (app.is_app_admin((select auth.uid()))) with check (app.is_app_admin((select auth.uid())));
create policy "title powers: the app admin writes" on public.title_powers for all to authenticated
  using (app.is_app_admin((select auth.uid()))) with check (app.is_app_admin((select auth.uid())));

-- Who holds what: everyone signed in sees titles (they are public on profiles); extra
-- powers only the person, and those who can see titles and powers.
create policy "title holders: read" on public.title_holders for select to authenticated using (true);
create policy "title holders: grant" on public.title_holders for insert to authenticated
  with check (app.may_grant_to(person)
    and (app.is_app_admin((select auth.uid()))
         or not exists (select 1 from public.titles t where t.id = title and (t.builtin = 'app_admin' or t.all_powers))));
create policy "title holders: take back" on public.title_holders for delete to authenticated
  using (app.may_grant_to(person));

create policy "person powers: read" on public.person_powers for select to authenticated
  using (person = (select auth.uid()) or public.has_power('titles'));
create policy "person powers: grant" on public.person_powers for insert to authenticated
  with check (app.may_grant_to(person)
    -- Only the app admin gives the right to grant (P0.35).
    and (power <> 'titles' or not can_edit or app.is_app_admin((select auth.uid()))));
create policy "person powers: change" on public.person_powers for update to authenticated
  using (app.may_grant_to(person))
  with check (app.may_grant_to(person)
    and (power <> 'titles' or not can_edit or app.is_app_admin((select auth.uid()))));
create policy "person powers: take back" on public.person_powers for delete to authenticated
  using (app.may_grant_to(person));

grant select on public.titles, public.title_powers to authenticated;
grant select, insert, delete on public.title_holders to authenticated;
grant select, insert, update, delete on public.person_powers to authenticated;
grant insert, update, delete on public.titles, public.title_powers to authenticated;

-- Audit log (vision 17.4) --------------------------------------------------------------
create table app.audit_log (
  id bigint generated always as identity primary key,
  at timestamptz not null default now(),
  actor uuid,
  action text not null,
  subject text not null,
  row_id text,
  person uuid,
  old jsonb,
  new jsonb
);
comment on table app.audit_log is 'Vision 17.4: every sensitive change, written by triggers in the same transaction; nobody edits or deletes an entry.';
create index audit_log_at on app.audit_log (at desc);
create index audit_log_person on app.audit_log (person, at desc);
alter table app.audit_log enable row level security;
revoke all on app.audit_log from public, anon, authenticated;

create function app.audit()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  o jsonb := case when tg_op in ('UPDATE', 'DELETE') then to_jsonb(old) end;
  n jsonb := case when tg_op in ('INSERT', 'UPDATE') then to_jsonb(new) end;
  r jsonb := coalesce(n, o);
begin
  if tg_op = 'UPDATE' and o = n then
    return null;
  end if;
  insert into app.audit_log (actor, action, subject, row_id, person, old, new)
  values ((select auth.uid()), lower(tg_op), tg_table_name,
          coalesce(r ->> 'id', r ->> 'key', concat_ws('/', r ->> 'title', r ->> 'power')),
          coalesce((r ->> 'person')::uuid, case when tg_table_name = 'profiles' then (r ->> 'id')::uuid end),
          o, n);
  return null;
end;
$$;

create function app.audit_never_changes()
returns trigger
language plpgsql
as $$
begin
  raise exception 'the audit log is append-only' using errcode = '42501';
end;
$$;
create trigger audit_log_append_only before update or delete on app.audit_log
  for each row execute function app.audit_never_changes();

create trigger titles_audit after insert or update or delete on public.titles
  for each row execute function app.audit();
create trigger title_powers_audit after insert or update or delete on public.title_powers
  for each row execute function app.audit();
create trigger title_holders_audit after insert or update or delete on public.title_holders
  for each row execute function app.audit();
create trigger person_powers_audit after insert or update or delete on public.person_powers
  for each row execute function app.audit();
create trigger suspensions_audit after insert or update or delete on public.suspensions
  for each row execute function app.audit();
create trigger profiles_closed_audit after update of closed_at, closed_other on public.profiles
  for each row execute function app.audit();
