-- P7.05, P7.06 (abdallah, 24 Dec). Two things in the contacts book:
-- 1. A contact is shared with titles as well as with people: whoever holds the title for the
--    whole club reads it, from the day they get it to the day they lose it. Reading only, as
--    with a person. A title held for one event doesn't count.
-- 2. The app admin writes a new group's name in the Groups box of the form, and it is made
--    with the contact, or not at all. It starts with no titles.

create table public.contact_title_shares (
  entry uuid not null references public.contact_entries (id) on delete cascade,
  title uuid not null references public.titles (id) on delete cascade,
  shared_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  primary key (entry, title)
);
create index contact_title_shares_title on public.contact_title_shares (title);
comment on table public.contact_title_shares is 'P7.05: the titles whose holders read this contact, whatever their groups.';
alter table public.contact_title_shares enable row level security;
revoke all on public.contact_title_shares from public, anon, authenticated, service_role;
create trigger contact_title_shares_audit after insert or delete on public.contact_title_shares
  for each row execute function app.audit();

-- The entries shared with this person: by name, or through a title they hold club-wide.
create function app.contacts_shared(person uuid)
returns setof uuid
language sql
stable
security definer
set search_path = ''
as $$
  select s.entry from public.contact_shares s where s.person = contacts_shared.person
  union
  select s.entry from public.contact_title_shares s join public.title_holders h on h.title = s.title
   where h.person = contacts_shared.person and h.event is null;
$$;
revoke all on function app.contacts_shared(uuid) from public, anon, authenticated;

-- As before, with those shared through a title.
create or replace function app.opens_contacts(person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(opens_contacts.person, 'contacts', false, null), false)
      or coalesce(app.holds(opens_contacts.person, 'contacts', true, null), false)
      or exists (select 1 from app.contact_access(opens_contacts.person) a where a.can_read or a.can_write)
      or exists (select 1 from app.contacts_shared(opens_contacts.person));
$$;

create or replace function app.contacts_seen(person uuid)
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
      or e.id in (select app.contacts_shared(contacts_seen.person))
      or exists (select 1 from public.contact_entry_groups eg join access a on a."group" = eg."group"
                  where eg.entry = e.id and a.can_read);
$$;

-- As before, with the titles each contact is shared with, and those it can be.
create or replace function public.contacts_book()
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
                    where s.entry = e.id),
        'shared_titles', (select jsonb_agg(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin)
                                           order by s.created_at, t.sort, t.name)
                            from public.contact_title_shares s join public.titles t on t.id = s.title
                           where s.entry = e.id))
        order by e.created_at desc, e.id desc)
        from public.contact_entries e where e.id = any (seen)), '[]'::jsonb),
    -- The titles a contact can be shared with, for whoever may change one. Those with every
    -- power already read them all; those of one workshop aren't held club-wide.
    'titles', case when cardinality(mine) > 0 or app.writes_contacts(me) then (
      select jsonb_agg(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
        from public.titles t where not t.all_powers and not t.per_workshop) end,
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

-- Sharing and saving take titles too, last. An app from before today doesn't send them:
-- null leaves the titles as they are.
drop function app.share_contact(uuid, uuid[], uuid);
drop function public.share_contact(uuid, uuid[]);
drop function public.save_contact(jsonb, jsonb, uuid[]);

-- Sets who reads an entry besides its groups. Those already there keep their date.
create function app.share_contact(entry uuid, people uuid[], titles uuid[], by_person uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
begin
  delete from public.contact_shares s
   where s.entry = share_contact.entry and not s.person = any (share_contact.people);
  insert into public.contact_shares (entry, person, shared_by)
  select share_contact.entry, p.id, share_contact.by_person from public.profiles p
   where p.id = any (share_contact.people) and p.closed_at is null
  on conflict do nothing;
  if share_contact.titles is null then
    return;
  end if;
  delete from public.contact_title_shares s
   where s.entry = share_contact.entry and not s.title = any (share_contact.titles);
  insert into public.contact_title_shares (entry, title, shared_by)
  select share_contact.entry, t.id, share_contact.by_person from public.titles t
   where t.id = any (share_contact.titles) and not t.all_powers and not t.per_workshop
  on conflict do nothing;
end;
$$;
revoke all on function app.share_contact(uuid, uuid[], uuid[], uuid) from public, anon, authenticated;

-- P7.05 Shared with: the whole list, as ticked. Errors: P0002.
create function public.share_contact(id uuid, people uuid[], titles uuid[] default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not exists (select 1 from app.contacts_changed(me) c (x) where c.x = share_contact.id) then
    raise exception 'No such contact' using errcode = 'P0002';
  end if;
  perform app.share_contact(share_contact.id, coalesce(share_contact.people, '{}'), share_contact.titles, me);
end;
$$;
comment on function public.share_contact(uuid, uuid[], uuid[]) is 'P7.05: who reads a contact besides its groups: people, and holders of titles.';
revoke all on function public.share_contact(uuid, uuid[], uuid[]) from public, anon;
grant execute on function public.share_contact(uuid, uuid[], uuid[]) to authenticated;

-- As before (20261230110000), and:
-- `titles`: the titles it is shared with; null leaves them as they are.
-- `entry.new_groups`: names of groups to make with it, for the app admin. A name some group
-- has already (whatever its capitals) is that group.
-- Errors: 42501 (may not write, not in that group, or a new group and not the app admin),
-- P0002 (gone, or not theirs to change), 22023 (no name, no group, a wrong email or year, or
-- a group's name that is empty or over 80 letters).
create function public.save_contact(entry jsonb, notes jsonb default '[]'::jsonb, people uuid[] default '{}', titles uuid[] default null)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  x jsonb := save_contact.entry;
  written jsonb := coalesce(save_contact.notes, '[]'::jsonb);
  readers uuid[] := coalesce(save_contact.people, '{}');
  e_id uuid := app.typed(x ->> 'id')::uuid;
  k text := x ->> 'kind';
  e_name text := app.typed(x ->> 'name');
  e_org text := app.typed(x ->> 'organisation_name');
  e_mail text := app.typed(x ->> 'email');
  e_phone text := app.typed(x ->> 'phone');
  org uuid;
  own_parts jsonb;
  asked uuid[] := array(select jsonb_array_elements_text(coalesce(x -> 'groups', '[]'::jsonb))::uuid);
  writable uuid[] := array(select a."group" from app.contact_access((select auth.uid())) a where a.can_write);
  kept uuid[] := '{}';
  joins boolean := false;
  used uuid[] := '{}';
  readers_of uuid[] := save_contact.titles;
  new_groups text[] := array(select btrim(jsonb_array_elements_text(coalesce(x -> 'new_groups', '[]'::jsonb))));
  made uuid[];
begin
  if me is null or (cardinality(writable) = 0 and not coalesce(app.holds(me, 'contacts', true, null), false)) then
    raise exception 'Adding a contact needs a group to write in' using errcode = '42501';
  end if;
  if e_id is not null then
    select c.kind into k from public.contact_entries c
     where c.id = e_id and c.id in (select app.contacts_changed(me)) for update;
    if not found then
      raise exception 'No such contact' using errcode = 'P0002';
    end if;
  end if;
  if k is null or k not in ('person', 'organisation') then
    raise exception 'A person or an organisation' using errcode = '22023';
  end if;
  if e_name is null or length(e_name) > 200 then
    raise exception 'Give the contact a name' using errcode = '22023';
  end if;
  if e_mail is not null and e_mail !~ '^[^@[:space:]]+@[^@[:space:]]+\.[^@[:space:].]{2,}$' then
    raise exception 'This email isn''t whole' using errcode = '22023';
  end if;
  if exists (select 1 from jsonb_array_elements(coalesce(x -> 'years', '[]'::jsonb)) y
              where not coalesce((y ->> 'year')::int between 1990 and 2100, false)
                 or app.typed(y ->> 'what') is null) then
    raise exception 'A year needs its number and what it was' using errcode = '22023';
  end if;

  if cardinality(new_groups) > 0 then
    if not coalesce(app.is_app_admin(me), false) then
      raise exception 'Groups of contacts are the app admin''s' using errcode = '42501';
    end if;
    if exists (select 1 from unnest(new_groups) n (name) where length(n.name) not between 1 and 80) then
      raise exception 'Give the group a name' using errcode = '22023';
    end if;
    insert into public.contact_groups (name) select n.name from unnest(new_groups) n (name)
    on conflict (lower(name)) do nothing;
    made := array(select g.id from public.contact_groups g
                   where lower(g.name) in (select lower(n.name) from unnest(new_groups) n (name)));
    asked := asked || made;
    writable := writable || made;
  end if;

  if e_id is null then
    select c.id into e_id from public.contact_entries c
     where c.kind = k and app.plain(c.name) = app.plain(e_name)
       and c.id in (select app.contacts_changed(me))
       and (k = 'organisation' or app.normalize_phone(c.phone) = app.normalize_phone(e_phone)
            or lower(c.email) = lower(e_mail))
     order by c.created_at limit 1 for update;
    joins := e_id is not null;
  end if;

  -- Groups: the ones they write in, and those it is already in, which they can't take away
  -- when they don't write there.
  if e_id is not null then
    kept := array(select eg."group" from public.contact_entry_groups eg
                   where eg.entry = e_id and (joins or not eg."group" = any (writable)));
  end if;
  if exists (select 1 from unnest(asked) g (id) where not g.id = any (writable || kept)) then
    raise exception 'Not a group they write in' using errcode = '42501';
  end if;
  if cardinality(asked || kept) = 0 and cardinality(writable) > 0 then
    raise exception 'Choose a group' using errcode = '22023';
  end if;

  -- A person's organisation is its entry when the book has one they see, else its name.
  if k = 'person' and e_org is not null then
    select c.id into org from public.contact_entries c
     where c.kind = 'organisation' and app.plain(c.name) = app.plain(e_org)
       and c.id in (select app.contacts_seen(me))
     order by c.created_at limit 1;
    -- Unchanged, and one they don't see: it stays linked.
    if org is null and e_id is not null then
      select o.id into org
        from public.contact_entries c join public.contact_entries o on o.id = c.organisation
       where c.id = e_id and app.plain(o.name) = app.plain(e_org);
    end if;
  end if;

  used := array(select cf.file from public.contact_files cf join public.files f on f.id = cf.file
                 where not cf.dropped and (cf.entry = e_id or (cf.entry is null and f.owner = me))
                   and cf.file::text in (select p.v ->> 'file' from jsonb_array_elements(coalesce(x -> 'parts', '[]'::jsonb)) p (v)
                                          where p.v ->> 'kind' = 'file'));
  -- A file's name and size are the ones the server read, not what the form says.
  select coalesce(jsonb_agg(jsonb_build_object('kind', p.v ->> 'kind', 'label', coalesce(app.typed(p.v ->> 'label'), ''),
             'value', coalesce(f.name, app.typed(p.v ->> 'value')))
           || case when f.id is null then '{}'::jsonb else jsonb_build_object('file', f.id, 'size', f.size) end order by p.n), '[]'::jsonb)
    into own_parts
    from jsonb_array_elements(coalesce(x -> 'parts', '[]'::jsonb)) with ordinality p (v, n)
    left join public.files f on p.v ->> 'kind' = 'file' and f.id::text = p.v ->> 'file' and f.id = any (used)
   where f.id is not null or (app.typed(p.v ->> 'value') is not null and p.v ->> 'kind' in ('text', 'link', 'date'));

  if e_id is null then
    insert into public.contact_entries (kind, name, organisation, organisation_name, role, phone, email, met,
        speciality, interests, about, how, parts, added_by)
    values (k, e_name, org, case when k = 'person' then e_org end, app.typed(x ->> 'role'), e_phone, e_mail,
        app.typed(x ->> 'met'), app.typed(x ->> 'speciality'), app.typed(x ->> 'interests'),
        app.typed(x ->> 'about'), app.typed(x ->> 'how'), own_parts, me)
    returning id into e_id;
  elsif joins then
    update public.contact_entries c set
      organisation = case when e_org is null then c.organisation else org end,
      organisation_name = case when k = 'person' then coalesce(e_org, c.organisation_name) end,
      role = coalesce(app.typed(x ->> 'role'), c.role),
      phone = coalesce(e_phone, c.phone), email = coalesce(e_mail, c.email),
      met = coalesce(app.typed(x ->> 'met'), c.met),
      speciality = coalesce(app.typed(x ->> 'speciality'), c.speciality),
      interests = coalesce(app.typed(x ->> 'interests'), c.interests),
      about = coalesce(app.typed(x ->> 'about'), c.about),
      how = coalesce(app.typed(x ->> 'how'), c.how),
      parts = c.parts || (select coalesce(jsonb_agg(p.v), '[]'::jsonb) from jsonb_array_elements(own_parts) p (v)
                           where not c.parts @> jsonb_build_array(p.v))
     where c.id = e_id;
  else
    update public.contact_entries c set
      name = e_name, organisation = org, organisation_name = case when k = 'person' then e_org end,
      role = app.typed(x ->> 'role'), phone = e_phone, email = e_mail, met = app.typed(x ->> 'met'),
      speciality = app.typed(x ->> 'speciality'), interests = app.typed(x ->> 'interests'),
      about = app.typed(x ->> 'about'), how = app.typed(x ->> 'how'), parts = own_parts
     where c.id = e_id;
  end if;

  if not joins then
    update public.contact_files cf set entry = null, dropped = true
     where cf.entry = e_id and not cf.file = any (used);
  end if;
  update public.contact_files cf set entry = e_id where cf.file = any (used) and cf.entry is null;

  delete from public.contact_entry_groups eg where eg.entry = e_id and not eg."group" = any (asked || kept);
  insert into public.contact_entry_groups (entry, "group")
  select distinct e_id, g.id from unnest(asked || kept) g (id)
  on conflict do nothing;

  if not joins then
    delete from public.contact_years y where y.entry = e_id;
  end if;
  insert into public.contact_years (entry, year, what)
  select e_id, (y.v ->> 'year')::int, app.typed(y.v ->> 'what')
    from jsonb_array_elements(coalesce(x -> 'years', '[]'::jsonb)) with ordinality y (v, n)
   where k = 'organisation' and not exists (
           select 1 from public.contact_years h
            where h.entry = e_id and h.year = (y.v ->> 'year')::int and h.what = app.typed(y.v ->> 'what'))
   order by y.n;

  if not joins then
    delete from public.contact_notes n
     where n.entry = e_id and n.author = me
       and not exists (select 1 from jsonb_array_elements(written) w
                        where w ->> 'id' = n.id::text and app.typed(w ->> 'body') is not null);
    update public.contact_notes n set body = app.typed(w.v ->> 'body')
      from jsonb_array_elements(written) w (v)
     where n.entry = e_id and n.author = me and w.v ->> 'id' = n.id::text
       and n.body is distinct from app.typed(w.v ->> 'body');
  end if;
  insert into public.contact_notes (entry, author, body)
  select e_id, me, app.typed(w ->> 'body') from jsonb_array_elements(written) w
   where w ->> 'id' is null and app.typed(w ->> 'body') is not null;

  if joins then
    readers := readers || array(select s.person from public.contact_shares s where s.entry = e_id);
    readers_of := readers_of || array(select s.title from public.contact_title_shares s where s.entry = e_id);
  end if;
  perform app.share_contact(e_id, readers, readers_of, me);

  -- People whose organisation was only a name are in it now that it has an entry.
  if k = 'organisation' then
    update public.contact_entries c set organisation = e_id
     where c.kind = 'person' and c.organisation is null and app.plain(c.organisation_name) = app.plain(e_name);
  end if;
  return e_id;
end;
$$;
comment on function public.save_contact(jsonb, jsonb, uuid[], uuid[]) is 'P7.06: adds a contact or changes it, with its groups, years, the writer''s notes and who it is shared with; answers its id.';
revoke all on function public.save_contact(jsonb, jsonb, uuid[], uuid[]) from public, anon;
grant execute on function public.save_contact(jsonb, jsonb, uuid[], uuid[]) to authenticated;
