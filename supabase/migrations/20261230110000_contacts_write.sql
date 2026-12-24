-- P7.05 and P7.06 (R78, R117, R118): adding a contact, changing it, its notes, who it is
-- shared with. Deleting it comes with its files (20261230120000_contacts_files.sql).

-- A typed value without the spaces around it; empty is nothing.
create function app.typed(raw text)
returns text
language sql
immutable
set search_path = ''
as $$ select nullif(btrim(coalesce(raw, ''), E' \t\r\n'), ''); $$;
revoke all on function app.typed(text) from public, anon, authenticated;

-- Sets who reads an entry besides its groups. Those already there keep their date.
create function app.share_contact(entry uuid, people uuid[], by_person uuid)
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
end;
$$;
revoke all on function app.share_contact(uuid, uuid[], uuid) from public, anon, authenticated;

-- Adds a contact (no id) or changes one. `entry` holds what the form says: kind, name,
-- groups, the details, parts and years; what it leaves out is emptied. `notes` holds the
-- writer's own notes on it, [{"id", "body"}]: one without an id is new, one of theirs that
-- isn't there is deleted; others' notes are never touched. `people`: who it is shared with.
--
-- Someone who adds a contact they could already change (the same name, with the same phone
-- or email for a person) completes that one instead of making it twice (vision 5.3): what
-- they wrote wins, what they left empty stays.
--
-- A part that is a file names one this person just sent, or one it already has; any
-- other is left out, as one someone else took off meanwhile. One taken off waits for the
-- server to send it to the Drive's trash.
--
-- Errors: 42501 (may not write, or not in that group), P0002 (gone, or not theirs to
-- change), 22023 (no name, no group, or a wrong email or year).
create function public.save_contact(entry jsonb, notes jsonb default '[]'::jsonb, people uuid[] default '{}')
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
  end if;
  perform app.share_contact(e_id, readers, me);

  -- People whose organisation was only a name are in it now that it has an entry.
  if k = 'organisation' then
    update public.contact_entries c set organisation = e_id
     where c.kind = 'person' and c.organisation is null and app.plain(c.organisation_name) = app.plain(e_name);
  end if;
  return e_id;
end;
$$;
comment on function public.save_contact(jsonb, jsonb, uuid[]) is 'P7.06: adds a contact or changes it, with its groups, years, the writer''s notes and who it is shared with; answers its id.';
revoke all on function public.save_contact(jsonb, jsonb, uuid[]) from public, anon;
grant execute on function public.save_contact(jsonb, jsonb, uuid[]) to authenticated;

-- P7.05 Add a note: signed and dated by the database.
-- Errors: P0002 (gone, or not theirs to change), 22023 (nothing written).
create function public.add_contact_note(entry uuid, body text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
begin
  if not exists (select 1 from app.contacts_changed(me) c (id) where c.id = add_contact_note.entry) then
    raise exception 'No such contact' using errcode = 'P0002';
  end if;
  if app.typed(add_contact_note.body) is null then
    raise exception 'Write the note' using errcode = '22023';
  end if;
  insert into public.contact_notes (entry, author, body)
  values (add_contact_note.entry, me, app.typed(add_contact_note.body));
end;
$$;
comment on function public.add_contact_note(uuid, text) is 'P7.05: a note on a contact, signed by who writes it.';
revoke all on function public.add_contact_note(uuid, text) from public, anon;
grant execute on function public.add_contact_note(uuid, text) to authenticated;

-- P7.05 Shared with: the whole list, as ticked. Errors: P0002.
create function public.share_contact(id uuid, people uuid[])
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
  perform app.share_contact(share_contact.id, coalesce(share_contact.people, '{}'), me);
end;
$$;
comment on function public.share_contact(uuid, uuid[]) is 'P7.05: who reads a contact besides its groups.';
revoke all on function public.share_contact(uuid, uuid[]) from public, anon;
grant execute on function public.share_contact(uuid, uuid[]) to authenticated;
