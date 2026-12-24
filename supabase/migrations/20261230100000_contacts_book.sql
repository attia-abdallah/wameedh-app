-- P7.04 Contacts (R117, R118): one book shared by Sponsoring and External relations. The
-- people the club meets and the organisations that help, each in one or more groups. Read
-- and write are separate for each group, and titles hold them. The club-wide "contacts"
-- power still reads (view) or writes (edit) every group. Someone who writes without reading
-- sees what they added and what was shared with them.
--
-- `public.contacts` is something else: how a member can be reached (P0.19).

create table public.contact_groups (
  id uuid primary key default app.uuid_v7(),
  -- The groups the app comes with carry a key it translates; the admin's own have none.
  builtin text unique check (builtin ~ '^[a-z_]+$'),
  name text not null check (length(btrim(name)) between 1 and 80),
  -- Whoever writes in another group writes in this one too (Speakers).
  write_all boolean not null default false,
  sort int not null default 1000,
  created_at timestamptz not null default now()
);
create unique index contact_groups_name_key on public.contact_groups (lower(name));
comment on table public.contact_groups is 'P7.04, R118: the groups of the contacts book; the app admin makes them and says which titles read and write each.';

create table public.contact_group_titles (
  "group" uuid not null references public.contact_groups (id) on delete cascade,
  title uuid not null references public.titles (id) on delete cascade,
  can_read boolean not null default false,
  can_write boolean not null default false,
  primary key ("group", title),
  check (can_read or can_write)
);
create index contact_group_titles_title on public.contact_group_titles (title);
comment on table public.contact_group_titles is 'R118: which titles read or write a group of contacts.';

create table public.contact_entries (
  id uuid primary key default app.uuid_v7(),
  kind text not null check (kind in ('person', 'organisation')),
  name text not null check (length(btrim(name)) between 1 and 200),
  -- A person: where they work, as an entry of its own or only written.
  organisation uuid references public.contact_entries (id) on delete set null,
  organisation_name text check (length(organisation_name) <= 200),
  role text check (length(role) <= 200),
  phone text check (length(phone) <= 40),
  email text check (length(email) <= 320),
  met text check (length(met) <= 500),
  speciality text check (length(speciality) <= 500),
  interests text check (length(interests) <= 500),
  -- An organisation: what they do, and how they said yes or who to ask.
  about text check (length(about) <= 2000),
  how text check (length(how) <= 4000),
  -- Parts of the writer's own (R78): [{"kind", "label", "value"}]; kind is text, link, date or
  -- file (with "file" and "size" too).
  parts jsonb not null default '[]'::jsonb check (jsonb_typeof(parts) = 'array'),
  added_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check (kind = 'person' or (organisation is null and organisation_name is null))
);
create index contact_entries_added_by on public.contact_entries (added_by);
create index contact_entries_organisation on public.contact_entries (organisation);
comment on table public.contact_entries is 'P7.04: the people the club meets and the organisations that help.';
create trigger contact_entries_touch before update on public.contact_entries
  for each row execute function app.touch_updated_at();

create table public.contact_entry_groups (
  entry uuid not null references public.contact_entries (id) on delete cascade,
  "group" uuid not null references public.contact_groups (id) on delete cascade,
  primary key (entry, "group")
);
create index contact_entry_groups_group on public.contact_entry_groups ("group");

create table public.contact_notes (
  id uuid primary key default app.uuid_v7(),
  entry uuid not null references public.contact_entries (id) on delete cascade,
  author uuid references public.profiles (id) on delete set null,
  body text not null check (length(btrim(body)) between 1 and 4000),
  created_at timestamptz not null default now()
);
create index contact_notes_entry on public.contact_notes (entry, created_at);
comment on table public.contact_notes is 'P7.04: what someone wrote about a contact, with who and when.';

create table public.contact_years (
  id uuid primary key default app.uuid_v7(),
  entry uuid not null references public.contact_entries (id) on delete cascade,
  year int not null check (year between 1990 and 2100),
  what text not null check (length(btrim(what)) between 1 and 500)
);
create index contact_years_entry on public.contact_years (entry, year desc);
comment on table public.contact_years is 'P7.04: what an organisation gave, or what we did together, year by year.';

create table public.contact_shares (
  entry uuid not null references public.contact_entries (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  shared_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  primary key (entry, person)
);
create index contact_shares_person on public.contact_shares (person);
comment on table public.contact_shares is 'P7.04: who else reads this contact, whatever their groups.';

-- Nobody reads or writes the tables themselves: the functions below decide.
alter table public.contact_groups enable row level security;
alter table public.contact_group_titles enable row level security;
alter table public.contact_entries enable row level security;
alter table public.contact_entry_groups enable row level security;
alter table public.contact_notes enable row level security;
alter table public.contact_years enable row level security;
alter table public.contact_shares enable row level security;
revoke all on public.contact_groups, public.contact_group_titles, public.contact_entries,
  public.contact_entry_groups, public.contact_notes, public.contact_years, public.contact_shares
  from public, anon, authenticated;

create trigger contact_groups_audit after insert or update or delete on public.contact_groups
  for each row execute function app.audit();
create trigger contact_group_titles_audit after insert or update or delete on public.contact_group_titles
  for each row execute function app.audit();
create trigger contact_entries_audit after insert or update or delete on public.contact_entries
  for each row execute function app.audit();
create trigger contact_shares_audit after insert or delete on public.contact_shares
  for each row execute function app.audit();

-- The groups drawn in P7.04 (361:79257); the app admin changes them in the app.
insert into public.contact_groups (builtin, name, write_all, sort) values
  ('sponsoring', 'Sponsoring', false, 10),
  ('external_relations', 'External relations', false, 20),
  ('speakers', 'Speakers', true, 30),
  ('engineers', 'Engineers', false, 40);
insert into public.contact_group_titles ("group", title, can_read, can_write)
select g.id, t.id, d.r, d.w
from (values
  ('sponsoring', 'sponsoring', true, true),
  ('external_relations', 'external_relations', true, true),
  ('speakers', 'learning', true, false),
  ('engineers', 'head_of_projects', true, false)
) as d (grp, title, r, w)
join public.contact_groups g on g.builtin = d.grp
join public.titles t on t.builtin = d.title;

-- These two titles had the club-wide power by default (16 Dec), before groups existed: with
-- it each would read the other's group. They have their own group instead.
delete from public.title_powers tp using public.titles t
 where t.id = tp.title and t.builtin in ('sponsoring', 'external_relations') and tp.power = 'contacts';

-- Who may do what ----------------------------------------------------------------------

-- What a person reads and writes, group by group.
create function app.contact_access(person uuid)
returns table ("group" uuid, can_read boolean, can_write boolean)
language sql
stable
security definer
set search_path = ''
as $$
  with club as (
    select coalesce(app.holds(contact_access.person, 'contacts', false, null), false) as r,
           coalesce(app.holds(contact_access.person, 'contacts', true, null), false) as w),
  held as (
    select gt."group", bool_or(gt.can_read) as r, bool_or(gt.can_write) as w
      from public.contact_group_titles gt
      join public.title_holders h on h.title = gt.title
     where h.person = contact_access.person and h.event is null
     group by gt."group"),
  writes as (select club.w or exists (select 1 from held where held.w) as somewhere from club)
  select g.id,
         club.r or coalesce(held.r, false),
         club.w or coalesce(held.w, false) or (g.write_all and writes.somewhere)
    from public.contact_groups g
    cross join club
    cross join writes
    left join held on held."group" = g.id;
$$;
revoke all on function app.contact_access(uuid) from public, anon, authenticated;

-- Contacts shows for whoever reads or writes a group, holds the club-wide power, or was
-- shared one.
create function app.opens_contacts(person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(opens_contacts.person, 'contacts', false, null), false)
      or coalesce(app.holds(opens_contacts.person, 'contacts', true, null), false)
      or exists (select 1 from app.contact_access(opens_contacts.person) a where a.can_read or a.can_write)
      or exists (select 1 from public.contact_shares s where s.person = opens_contacts.person);
$$;
revoke all on function app.opens_contacts(uuid) from public, anon, authenticated;

-- The entries a person sees.
create function app.contacts_seen(person uuid)
returns setof uuid
language sql
stable
security definer
set search_path = ''
as $$
  with club as (
    select coalesce(app.holds(contacts_seen.person, 'contacts', false, null), false) as r,
           coalesce(app.holds(contacts_seen.person, 'contacts', true, null), false) as w),
  access as materialized (select * from app.contact_access(contacts_seen.person)),
  writes as (select club.w or exists (select 1 from access a where a.can_write) as somewhere from club)
  select e.id
    from public.contact_entries e cross join club cross join writes
   where club.r
      or (writes.somewhere and e.added_by = contacts_seen.person)
      or exists (select 1 from public.contact_shares s where s.entry = e.id and s.person = contacts_seen.person)
      or exists (select 1 from public.contact_entry_groups eg join access a on a."group" = eg."group"
                  where eg.entry = e.id and a.can_read);
$$;
revoke all on function app.contacts_seen(uuid) from public, anon, authenticated;

-- The entries a person may change: the ones they added, and those they read and write
-- through a group (R4: writing alone doesn't open what others added).
create function app.contacts_changed(person uuid)
returns setof uuid
language sql
stable
security definer
set search_path = ''
as $$
  with club as (
    select coalesce(app.holds(contacts_changed.person, 'contacts', false, null), false) as r,
           coalesce(app.holds(contacts_changed.person, 'contacts', true, null), false) as w),
  access as materialized (select * from app.contact_access(contacts_changed.person)),
  writes as (select club.w or exists (select 1 from access a where a.can_write) as somewhere from club),
  of_entry as (
    select eg.entry, bool_or(a.can_read) as r, bool_or(a.can_write) as w
      from public.contact_entry_groups eg join access a on a."group" = eg."group"
     group by eg.entry)
  select e.id
    from public.contact_entries e cross join club cross join writes
    left join of_entry o on o.entry = e.id
   where (writes.somewhere and e.added_by = contacts_changed.person)
      or ((club.r or coalesce(o.r, false)) and (club.w or coalesce(o.w, false)));
$$;
revoke all on function app.contacts_changed(uuid) from public, anon, authenticated;

-- What the app asks --------------------------------------------------------------------

-- As before, and whether Contacts shows (a group is not a power of the catalogue).
create or replace function public.my_powers()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'app_admin', app.is_app_admin((select auth.uid())),
    'asked', app.ticket_gives((select auth.uid()), null, null),
    'contacts', app.opens_contacts((select auth.uid())),
    'powers', coalesce(jsonb_object_agg(p.key, jsonb_build_object(
      'view', app.holds((select auth.uid()), p.key, false, null),
      'edit', app.holds((select auth.uid()), p.key, true, null))), '{}'::jsonb))
  from public.powers p;
$$;

-- The whole book as this person sees it: the list, and what the pane beside it shows.
-- Errors: 42501 (reads and writes nothing here).
create function public.contacts_book()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  admin boolean;
  seen uuid[];
  mine uuid[];
begin
  if me is null or not app.opens_contacts(me) then
    raise exception 'Contacts needs a group, or the contacts power' using errcode = '42501';
  end if;
  admin := app.is_app_admin(me);
  seen := array(select app.contacts_seen(me));
  mine := array(select app.contacts_changed(me));
  return jsonb_strip_nulls(jsonb_build_object(
    -- Reads no group: only what they added and what was shared.
    'limited', not coalesce(app.holds(me, 'contacts', false, null), false)
               and not exists (select 1 from app.contact_access(me) a where a.can_read),
    'groups', coalesce((
      select jsonb_agg(jsonb_build_object(
               'id', g.id, 'name', g.name, 'builtin', g.builtin,
               'read', a.can_read, 'write', a.can_write,
               -- Their own department's: a new contact starts there.
               'own', exists (select 1 from public.contact_group_titles gt
                                join public.title_holders h on h.title = gt.title
                               where gt."group" = g.id and gt.can_write and h.person = me and h.event is null))
               order by g.sort, g.created_at, g.id)
        from public.contact_groups g join app.contact_access(me) a on a."group" = g.id
       where a.can_read or a.can_write
          or exists (select 1 from public.contact_entry_groups eg
                      where eg."group" = g.id and eg.entry = any (seen))), '[]'::jsonb),
    'entries', coalesce((
      select jsonb_agg(jsonb_build_object(
        'id', e.id, 'kind', e.kind, 'name', e.name, 'role', e.role,
        'edit', e.id = any (mine), 'mine', coalesce(e.added_by = me, false),
        -- An organisation they can't open is still named.
        'organisation', case when e.organisation = any (seen) then e.organisation end,
        'organisation_name', coalesce((select o.name from public.contact_entries o where o.id = e.organisation),
                                      e.organisation_name),
        'phone', e.phone, 'email', e.email, 'met', e.met, 'speciality', e.speciality,
        'interests', e.interests, 'about', e.about, 'how', e.how,
        'parts', case when e.parts <> '[]'::jsonb then e.parts end,
        'added_by', (select p.full_name from public.profiles p where p.id = e.added_by),
        'added_on', to_char(e.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        'groups', (select jsonb_agg(eg."group" order by g.sort, g.created_at, g.id)
                     from public.contact_entry_groups eg join public.contact_groups g on g.id = eg."group"
                    where eg.entry = e.id),
        'years', (select jsonb_agg(jsonb_build_object('year', y.year, 'what', y.what) order by y.year desc, y.id)
                    from public.contact_years y where y.entry = e.id),
        'notes', (select jsonb_agg(jsonb_build_object(
                           'id', n.id, 'mine', coalesce(n.author = me, false),
                           'by', (select p.full_name from public.profiles p where p.id = n.author),
                           'on', to_char(n.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
                           'body', n.body) order by n.created_at, n.id)
                    from public.contact_notes n where n.entry = e.id),
        'shared', (select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name,
                            'title', tt.name, 'builtin', tt.builtin) order by s.created_at, p.full_name)
                     from public.contact_shares s join public.profiles p on p.id = s.person
                     left join lateral (
                       select t.name, t.builtin from public.title_holders h join public.titles t on t.id = h.title
                        where h.person = p.id and h.event is null order by t.sort, t.name limit 1) tt on true
                    where s.entry = e.id))
        order by e.created_at desc, e.id desc)
        from public.contact_entries e where e.id = any (seen)), '[]'::jsonb),
    -- Groups are powers given to titles, so only the app admin manages them.
    'manage', case when admin then jsonb_build_object(
      'groups', coalesce((
        select jsonb_agg(jsonb_build_object(
                 'id', g.id, 'name', g.name, 'builtin', g.builtin, 'write_all', g.write_all,
                 'read', coalesce((select jsonb_agg(gt.title order by t.sort, t.name)
                                     from public.contact_group_titles gt join public.titles t on t.id = gt.title
                                    where gt."group" = g.id and gt.can_read), '[]'::jsonb),
                 'write', coalesce((select jsonb_agg(gt.title order by t.sort, t.name)
                                      from public.contact_group_titles gt join public.titles t on t.id = gt.title
                                     where gt."group" = g.id and gt.can_write), '[]'::jsonb))
               order by g.sort, g.created_at, g.id)
          from public.contact_groups g), '[]'::jsonb),
      -- Titles with every power already read and write everything.
      'titles', coalesce((
        select jsonb_agg(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin)
                         order by t.sort, t.name)
          from public.titles t where not t.all_powers), '[]'::jsonb)) end));
end;
$$;
comment on function public.contacts_book() is 'P7.04: the contacts this person sees, their groups, and for the app admin how groups are managed.';
revoke all on function public.contacts_book() from public, anon;
grant execute on function public.contacts_book() to authenticated;

-- Errors: 42501 (not the app admin), 22023 (no name, or an unknown title), P0002 (no such
-- group), 23505 (another group has this name).
create function public.save_contact_group(id uuid, name text, reads uuid[], writes uuid[], write_all boolean default false)
returns uuid
language plpgsql
security definer
set search_path = ''
as $$
declare
  g_id uuid := save_contact_group.id;
  r uuid[] := coalesce(save_contact_group.reads, '{}');
  w uuid[] := coalesce(save_contact_group.writes, '{}');
begin
  if not coalesce(app.is_app_admin((select auth.uid())), false) then
    raise exception 'Groups of contacts are the app admin''s' using errcode = '42501';
  end if;
  if length(btrim(coalesce(save_contact_group.name, ''))) not between 1 and 80 then
    raise exception 'Give the group a name' using errcode = '22023';
  end if;
  if exists (select 1 from unnest(r || w) as x (title)
              where not exists (select 1 from public.titles t where t.id = x.title and not t.all_powers)) then
    raise exception 'No such title' using errcode = '22023';
  end if;
  if g_id is null then
    insert into public.contact_groups (name, write_all)
    values (btrim(save_contact_group.name), coalesce(save_contact_group.write_all, false))
    returning public.contact_groups.id into g_id;
  else
    update public.contact_groups g
       set name = btrim(save_contact_group.name), write_all = coalesce(save_contact_group.write_all, false)
     where g.id = g_id;
    if not found then
      raise exception 'No such group' using errcode = 'P0002';
    end if;
  end if;
  delete from public.contact_group_titles gt where gt."group" = g_id and not gt.title = any (r || w);
  insert into public.contact_group_titles as gt ("group", title, can_read, can_write)
  select distinct g_id, x.title, x.title = any (r), x.title = any (w) from unnest(r || w) as x (title)
  on conflict ("group", title) do update set can_read = excluded.can_read, can_write = excluded.can_write;
  return g_id;
end;
$$;
comment on function public.save_contact_group(uuid, text, uuid[], uuid[], boolean) is 'P7.04 Groups: makes a group of contacts or changes it, with the titles that read and write it.';
revoke all on function public.save_contact_group(uuid, text, uuid[], uuid[], boolean) from public, anon;
grant execute on function public.save_contact_group(uuid, text, uuid[], uuid[], boolean) to authenticated;

-- Its contacts stay in the book, in their other groups or in none.
-- Errors: 42501 (not the app admin), P0002 (no such group).
create function public.delete_contact_group(id uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not coalesce(app.is_app_admin((select auth.uid())), false) then
    raise exception 'Groups of contacts are the app admin''s' using errcode = '42501';
  end if;
  delete from public.contact_groups g where g.id = delete_contact_group.id;
  if not found then
    raise exception 'No such group' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.delete_contact_group(uuid) is 'P7.04 Groups: deletes a group; its contacts stay in the book.';
revoke all on function public.delete_contact_group(uuid) from public, anon;
grant execute on function public.delete_contact_group(uuid) to authenticated;
