-- The kinds a field of somebody's own can have (abdallah, 24 Dec: "does not allow me to
-- decide its type"): text, number, date, link, yes or no, one choice. The same check for
-- papers, contacts and items; what is saved before stays as it is.
create function app.own_field(field jsonb)
returns jsonb
language plpgsql
immutable
set search_path = ''
as $$
declare
  kind text := coalesce(field ->> 'kind', 'text');
  said text := nullif(btrim(coalesce(field ->> 'value', '')), '');
  choices jsonb;
begin
  if kind not in ('text', 'number', 'date', 'link', 'yesno', 'choice') then
    raise exception 'Not a kind of field' using errcode = '22023';
  end if;
  if said is not null then
    if kind = 'number' and said !~ '^-?[0-9][0-9 .,]*$' then
      raise exception 'Not a number' using errcode = '22023';
    elsif kind = 'yesno' and said not in ('yes', 'no') then
      raise exception 'Yes or no' using errcode = '22023';
    elsif kind = 'date' then
      if said !~ '^\d{4}-\d{2}-\d{2}$' then
        raise exception 'Not a day' using errcode = '22023';
      end if;
      perform make_date(substr(said, 1, 4)::integer, substr(said, 6, 2)::integer, substr(said, 9, 2)::integer);
    end if;
  end if;
  if kind = 'choice' then
    if jsonb_typeof(coalesce(field -> 'choices', '[]'::jsonb)) <> 'array' then
      raise exception 'Not a list of choices' using errcode = '22023';
    end if;
    select coalesce(jsonb_agg(c.v order by c.at), '[]'::jsonb) into choices
      from (select btrim(x.v) as v, min(x.at) as at
              from jsonb_array_elements_text(coalesce(field -> 'choices', '[]'::jsonb)) with ordinality x (v, at)
             where btrim(x.v) <> '' group by btrim(x.v)) c;
    if jsonb_array_length(choices) > 30 or exists (select 1 from jsonb_array_elements_text(choices) x (v) where char_length(x.v) > 100) then
      raise exception 'At most 30 choices of 100 letters' using errcode = '22023';
    end if;
    if said is not null and not choices ? said then
      raise exception 'The answer is one of the choices' using errcode = '22023';
    end if;
  end if;
  -- Text is what a field was before: it isn't written.
  return jsonb_strip_nulls(jsonb_build_object('kind', nullif(kind, 'text'), 'choices', nullif(choices, '[]'::jsonb)));
exception when datetime_field_overflow then
  raise exception 'Not a day' using errcode = '22023';
end;
$$;
revoke all on function app.own_field(jsonb) from public, anon, authenticated;

-- An item's own rows, with their kinds.
create or replace function app.item_fields(fields jsonb)
returns jsonb
language plpgsql
immutable
set search_path = ''
as $$
begin
  if fields is null then
    return '[]'::jsonb;
  end if;
  if jsonb_typeof(fields) <> 'array' then
    raise exception 'Not a list of fields' using errcode = '22023';
  end if;
  if jsonb_array_length(fields) > 20 or exists (
    select 1 from jsonb_array_elements(fields) f
     where char_length(btrim(coalesce(f ->> 'name', ''))) > 60 or char_length(btrim(coalesce(f ->> 'value', ''))) > 500
        or (btrim(coalesce(f ->> 'name', '')) = '' and btrim(coalesce(f ->> 'value', '')) <> '')) then
    raise exception 'A field needs a name, and at most 500 letters' using errcode = '22023';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('name', btrim(f.x ->> 'name'), 'value', btrim(coalesce(f.x ->> 'value', '')))
             || app.own_field(f.x) order by f.at)
      from jsonb_array_elements(fields) with ordinality f (x, at)
     where btrim(coalesce(f.x ->> 'name', '')) <> ''), '[]'::jsonb);
end;
$$;


-- A paper, with the kinds of its own fields.
create or replace function public.save_paper(paper jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  x jsonb := save_paper.paper;
  p_id uuid := app.typed(x ->> 'id')::uuid;
  p_title text := app.typed(x ->> 'title');
  p_to text := app.typed(x ->> 'recipient');
  p_followed boolean := coalesce((x ->> 'followed')::boolean, true);
  p_day date := coalesce(app.typed(x ->> 'day')::date, (now() at time zone 'Africa/Algiers')::date);
  own_parts jsonb;
  asked uuid[] := array(select jsonb_array_elements_text(coalesce(x -> 'scans', '[]'::jsonb))::uuid);
begin
  if me is null or not coalesce(app.holds(me, 'archive', true, null), false) then
    raise exception 'Changing official papers needs the archive power' using errcode = '42501';
  end if;
  if p_id is not null and not app.changes_paper(me, p_id) then
    raise exception 'No such paper' using errcode = 'P0002';
  end if;
  if p_title is null or length(p_title) > 200 then
    raise exception 'Give the paper a title' using errcode = '22023';
  end if;
  if length(p_to) > 200 then
    raise exception 'Who it went to is too long' using errcode = '22023';
  end if;
  select coalesce(jsonb_agg(jsonb_build_object('kind', p.v ->> 'kind', 'label', coalesce(app.typed(p.v ->> 'label'), ''),
             'value', app.typed(p.v ->> 'value')) || app.own_field(p.v) order by p.n), '[]'::jsonb)
    into own_parts
    from jsonb_array_elements(coalesce(x -> 'parts', '[]'::jsonb)) with ordinality p (v, n)
   where app.typed(p.v ->> 'value') is not null and p.v ->> 'kind' in ('text', 'number', 'date', 'link', 'yesno', 'choice');

  if p_id is null then
    insert into public.papers (title, followed, recipient, day, status, parts, added_by, added_as)
    values (p_title, p_followed, case when p_followed then p_to end, p_day, case when p_followed then 'waiting' end, own_parts, me,
            (select h.title from public.title_holders h join public.titles t on t.id = h.title
              where h.person = me and h.event is null order by t.sort, t.name limit 1))
    returning id into p_id;
  else
    update public.papers p set
      title = p_title, followed = p_followed, recipient = case when p_followed then p_to end, day = p_day,
      status = case when p_followed then coalesce(p.status, 'waiting') end, parts = own_parts
     where p.id = p_id;
  end if;

  update public.paper_scans s set paper = null, dropped = true
   where s.paper = p_id and s.step is null and not s.file = any (asked);
  update public.paper_scans s set paper = p_id, position = array_position(asked, s.file)
    from public.files f
   where f.id = s.file and s.file = any (asked) and not s.dropped and s.step is null
     and (s.paper = p_id or (s.paper is null and f.owner = me));
  return p_id;
end;
$$;


-- A contact, with the kinds of its own fields.
create or replace function public.save_contact(entry jsonb, notes jsonb default '[]'::jsonb, people uuid[] default '{}', titles uuid[] default null)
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
           || case when f.id is null then app.own_field(p.v) else jsonb_build_object('file', f.id, 'size', f.size) end order by p.n), '[]'::jsonb)
    into own_parts
    from jsonb_array_elements(coalesce(x -> 'parts', '[]'::jsonb)) with ordinality p (v, n)
    left join public.files f on p.v ->> 'kind' = 'file' and f.id::text = p.v ->> 'file' and f.id = any (used)
   where f.id is not null or (app.typed(p.v ->> 'value') is not null and p.v ->> 'kind' in ('text', 'number', 'date', 'link', 'yesno', 'choice'));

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

