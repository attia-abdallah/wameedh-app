-- P7.02, P7.03: what tickets left out. Formatted text in a ticket (R82: "the same elements as
-- the form builder"), an album of Media in a reply, and people found with their title.

alter table public.tasks add column said jsonb;
comment on column public.tasks.said is 'Its text, formatted; body has the same words, plain.';
-- An album deleted later leaves the reply without it.
alter table public.task_entries add column album uuid references public.media_albums (id) on delete set null;
create index task_entries_album on public.task_entries (album) where album is not null;

-- Formatted text without pictures: in a ticket they are parts and files.
create function app.valid_words(body jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select case when app.valid_blocks(body) then
    not exists (select 1 from jsonb_array_elements(body) b where b ->> 'k' in ('picture', 'video')) else false end;
$$;
comment on function app.valid_words(jsonb) is 'Formatted text the app knows, with no picture nor video in it.';

-- The words of a formatted text, a line for each paragraph, item and row.
create function app.blocks_text(body jsonb)
returns text
language sql
immutable
set search_path = ''
as $$
  select nullif(btrim(string_agg(l.line, E'\n' order by l.n, l.m), E' \n'), '') from (
    select b.n, 0::bigint as m,
           case when b.v ->> 'k' = 'code' then b.v ->> 't'
                else (select string_agg(c.v ->> 't', '' order by c.n) from jsonb_array_elements(b.v -> 'c') with ordinality c (v, n)) end as line
      from jsonb_array_elements(body) with ordinality b (v, n) where b.v ->> 'k' in ('p', 'code')
    union all
    select b.n, i.n, (select string_agg(c.v ->> 't', '' order by c.n) from jsonb_array_elements(i.v) with ordinality c (v, n))
      from jsonb_array_elements(body) with ordinality b (v, n), jsonb_array_elements(b.v -> 'items') with ordinality i (v, n)
    union all
    select b.n, r.n, (select string_agg((select string_agg(c.v ->> 't', '' order by c.n) from jsonb_array_elements(d.v) with ordinality c (v, n)), ', ' order by d.n)
                        from jsonb_array_elements(r.v) with ordinality d (v, n))
      from jsonb_array_elements(body) with ordinality b (v, n), jsonb_array_elements(b.v -> 'rows') with ordinality r (v, n)) l;
$$;
comment on function app.blocks_text(jsonb) is 'The plain words of a formatted text.';

create function app.album_name(album uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(w.name, a.name) from public.media_albums a left join public.workshops w on w.id = a.workshop where a.id = album_name.album;
$$;

-- Whoever sees pictures there, or one of its pictures.
create function app.sees_album(person uuid, album uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.media_albums a where a.id = sees_album.album
                  and (app.holds(sees_album.person, 'pictures', false, a.workshop)
                    or exists (select 1 from public.media_items i where i.album = a.id and app.sees_media(sees_album.person, i))));
$$;
revoke all on function app.valid_words(jsonb), app.blocks_text(jsonb), app.album_name(uuid), app.sees_album(uuid, uuid)
  from public, anon, authenticated;

create or replace function app.valid_task_part(x jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select jsonb_typeof(x) = 'object' and coalesce(length(x ->> 'id') between 1 and 40, false)
     and length(coalesce(x ->> 'label', '')) <= 200 and pg_column_size(x) <= case when x ->> 'kind' = 'text' then 60000 else 20000 end
     and case x ->> 'kind'
       when 'text' then length(coalesce(x ->> 'text', '')) <= 4000 and (not x ? 'said' or app.valid_words(x -> 'said'))
       when 'date' then coalesce(x ->> 'day', '') ~ '^([0-9]{4}-[0-9]{2}-[0-9]{2})?$'
       when 'link' then coalesce(x ->> 'url', '') ~* '^https?://[^\s]{3,}$' and length(x ->> 'url') <= 1000
       when 'person' then coalesce(x ->> 'person', '') ~ '^[0-9a-f-]{36}$'
       when 'pictures' then coalesce(x ->> 'album', '') ~ '^[0-9a-f-]{36}$'
       when 'file' then coalesce(x ->> 'file', '') ~ '^[0-9a-f-]{36}$'
       when 'checklist' then jsonb_typeof(x -> 'items') = 'array' and jsonb_array_length(x -> 'items') between 1 and 100
         and not exists (select 1 from jsonb_array_elements(case when jsonb_typeof(x -> 'items') = 'array' then x -> 'items' else '[]' end) i
                          where coalesce(length(btrim(i ->> 'text')), 0) not between 1 and 300)
       when 'choices' then jsonb_typeof(x -> 'items') = 'array' and jsonb_array_length(x -> 'items') between 1 and 50
         and not exists (select 1 from jsonb_array_elements(case when jsonb_typeof(x -> 'items') = 'array' then x -> 'items' else '[]' end) i
                          where coalesce(length(btrim(i ->> 'text')), 0) not between 1 and 300)
       else false end;
$$;

create or replace function app.task_row(viewer uuid, t public.tasks)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', t.id, 'title', t.title, 'status', t.status,
    'by', app.task_who(t.opened_by), 'from', t.letter ->> 'name', 'organisation', t.letter ->> 'organisation',
    'to', app.task_to_list(t.id),
    'due', to_char(t.due_on, 'YYYY-MM-DD'), 'due_time', to_char(t.due_at, 'HH24:MI'),
    'day', app.at_day(t.moved_at), 'time', app.at_time(t.moved_at),
    'done', app.at_day(t.done_at),
    'last', (select jsonb_strip_nulls(jsonb_build_object('kind', e.kind, 'by', app.task_who(e.author),
                      'person', app.task_who(e.person), 'status', e.status, 'body', left(e.body, 200),
                      'album', case when e.album is not null then jsonb_build_object('id', e.album, 'name', app.album_name(e.album)) end,
                      'files', (select jsonb_agg(app.task_file(x.file) order by x.position) from public.task_files x where x.entry = e.id and not x.dropped)))
               from public.task_entries e where e.task = t.id order by e.created_at desc, e.id desc limit 1),
    'new', (select nullif(count(*), 0) from public.task_entries e
             where e.task = t.id and e.kind = 'reply' and e.author is distinct from task_row.viewer
               and e.created_at > coalesce((select p.seen_at from public.task_people p where p.task = t.id and p.person = task_row.viewer), t.created_at)),
    -- Not opened yet by one it is to.
    'unseen', case when t.opened_by is distinct from task_row.viewer and not exists (
                select 1 from public.task_people p where p.task = t.id and p.person = task_row.viewer and p.seen_at is not null) then true end));
$$;

create or replace function public.task_page(task uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.tasks;
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  select * into t from public.tasks x where x.id = task_page.task;
  if not found or not app.task_seen_by(me, t.id) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  return app.task_row(me, t) || jsonb_strip_nulls(jsonb_build_object(
    'body', t.body, 'said', t.said,
    -- A file with its name and size; one whose file is gone isn't shown.
    -- An album with how many of its pictures the reader sees.
    'parts', (select coalesce(jsonb_agg(p.v || case p.v ->> 'kind'
                       when 'file' then jsonb_build_object('of', app.task_file((p.v ->> 'file')::uuid))
                       when 'pictures' then jsonb_build_object('pictures', (select count(*) from public.media_items i
                         where i.album::text = p.v ->> 'album' and i.kind = 'picture' and not i.hidden and app.sees_media(me, i)))
                       else '{}'::jsonb end order by p.n), '[]'::jsonb)
                from jsonb_array_elements(t.parts) with ordinality as p (v, n)
               where p.v ->> 'kind' <> 'file' or app.task_file((p.v ->> 'file')::uuid) is not null),
    -- A contact is named to everyone on it; `closed` when the reader can't open it.
    'about', t.about || case when t.about ->> 'kind' = 'contact' and not exists (
                select 1 from app.contacts_seen(me) c (id) where c.id::text = t.about ->> 'id') then '{"closed": true}'::jsonb else '{}'::jsonb end,
    'shown', t.shown, 'letter', t.letter,
    'opened_on', app.at_day(t.created_at),
    'on', app.task_on(me, t.id), 'runs', app.task_run_by(me, t.id), 'follows', app.task_follows(me, t.id),
    'offered', (select p.offered from public.task_people p where p.task = t.id and p.person = me and p.offered),
    -- Taking it is for the people of a title it is to.
    'may_take', exists (select 1 from public.task_to x where x.task = t.id and x.title is not null) and app.task_on(me, t.id),
    'taken', (select coalesce(jsonb_agg(app.task_who(p.person)), '[]'::jsonb) from public.task_people p where p.task = t.id and p.took),
    'people', (select coalesce(jsonb_agg(app.task_who(u.id) order by u.first, u.id), '[]'::jsonb) from (
                 select x.id, min(x.first) as first from (
                   select t.opened_by as id, 0 as first where t.opened_by is not null
                   union all select o.person, 1 from public.task_to o where o.task = t.id and o.person is not null
                   union all select p.person, 2 from public.task_people p where p.task = t.id and (p.added or p.took)) x group by x.id) u),
    'offers', case when app.task_run_by(me, t.id) then
                (select jsonb_agg(app.task_who(p.person)) from public.task_people p where p.task = t.id and p.offered) end,
    'entries', (select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', e.id, 'kind', e.kind, 'by', app.task_who(e.author),
                          'person', app.task_who(e.person), 'status', e.status, 'body', e.body,
                          'album', case when e.album is not null then jsonb_build_object('id', e.album, 'name', app.album_name(e.album),
                            'pictures', (select count(*) from public.media_items i
                              where i.album = e.album and i.kind = 'picture' and not i.hidden and app.sees_media(me, i))) end,
                          'files', (select jsonb_agg(app.task_file(x.file) order by x.position) from public.task_files x where x.entry = e.id and not x.dropped),
                          'day', app.at_day(e.created_at), 'time', app.at_time(e.created_at))) order by e.created_at, e.id), '[]'::jsonb)
                  from public.task_entries e where e.task = t.id)));
end;
$$;

create or replace function public.save_task(entry jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  it uuid := nullif(entry ->> 'id', '')::uuid;
  fresh boolean := nullif(entry ->> 'id', '') is null;
  the_title text := btrim(coalesce(entry ->> 'title', ''));
  the_said jsonb := case when jsonb_typeof(entry -> 'said') = 'array' and entry -> 'said' <> '[]' then entry -> 'said' end;
  the_body text := nullif(btrim(coalesce(entry ->> 'body', '')), '');
  the_parts jsonb := coalesce(entry -> 'parts', '[]');
  the_about jsonb := nullif(entry -> 'about', 'null');
  day date := nullif(entry ->> 'due', '')::date;
  note boolean;
  x record;
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  if not fresh and not app.task_seen_by(me, it) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not fresh and not app.task_run_by(me, it) then
    raise exception 'Changing a ticket is for who opened it' using errcode = '42501';
  end if;
  if the_said is not null then
    if not app.valid_words(the_said) then
      raise exception 'The ticket isn''t complete' using errcode = '22023';
    end if;
    -- Its plain words, for the lists, the notes and an app that isn't up to date.
    the_body := left(app.blocks_text(the_said), 8000);
  elsif not fresh and not entry ? 'said' then
    -- Saved by an app that doesn't know formatted text: kept while its words are the same.
    the_said := (select t.said from public.tasks t where t.id = it and t.body is not distinct from the_body);
  end if;
  if length(the_title) not between 1 and 200 or length(coalesce(the_body, '')) > 8000
     or jsonb_typeof(the_parts) <> 'array' or jsonb_array_length(the_parts) > 40
     or exists (select 1 from jsonb_array_elements(the_parts) p where not app.valid_task_part(p))
     or (the_about is not null and (jsonb_typeof(the_about) <> 'object' or (the_about ->> 'kind') is null
         or the_about ->> 'kind' not in ('workshop', 'album', 'contact') or length(coalesce(the_about ->> 'name', '')) > 200))
     or (fresh and coalesce(jsonb_array_length(entry -> 'to'), 0) = 0)
     or coalesce(jsonb_array_length(entry -> 'to'), 0) > 500 then
    raise exception 'The ticket isn''t complete' using errcode = '22023';
  end if;
  if entry ? 'to' then
    for x in select nullif(k ->> 'person', '')::uuid as person, nullif(k ->> 'title', '')::uuid as title
               from jsonb_array_elements(entry -> 'to') k loop
      continue when not fresh and exists (select 1 from public.task_to o where o.task = it
                                           and o.person is not distinct from x.person and o.title is not distinct from x.title);
      if num_nonnulls(x.person, x.title) <> 1 then
        raise exception 'The ticket isn''t complete' using errcode = '22023';
      end if;
      if x.person is distinct from me and not app.may_open_to(me, x.title) then
        raise exception 'You can''t open a ticket to them' using errcode = '42501';
      end if;
      if x.person is not null and x.person <> me
         and not exists (select 1 from public.profiles p where p.id = x.person and p.closed_at is null) then
        raise exception 'No such open account' using errcode = 'P0002';
      end if;
    end loop;
    note := not exists (select 1 from jsonb_array_elements(entry -> 'to') k where k ->> 'person' is distinct from me::text);
  else
    note := not exists (select 1 from public.task_to o where o.task = it and o.person is distinct from me);
  end if;

  if fresh then
    insert into public.tasks (title, body, said, parts, due_on, due_at, about, shown, opened_by)
    values (the_title, the_body, the_said, the_parts, day, case when day is not null then nullif(entry ->> 'due_time', '')::time end,
            the_about, coalesce((entry ->> 'shown')::boolean, false) and not note, me)
    returning id into it;
    insert into public.task_people (task, person, follows, seen_at)
    values (it, me, note or coalesce((entry ->> 'follow')::boolean, false), clock_timestamp());
  else
    update public.tasks t set title = the_title, body = the_body, said = the_said, parts = the_parts, due_on = day,
           due_at = case when day is not null then nullif(entry ->> 'due_time', '')::time end, about = the_about,
           shown = coalesce((entry ->> 'shown')::boolean, t.shown) and not note
     where t.id = it;
  end if;
  if entry ? 'to' then
    delete from public.task_to o where o.task = it and not exists (
      select 1 from jsonb_array_elements(entry -> 'to') k
       where (k ->> 'person')::uuid is not distinct from o.person and (k ->> 'title')::uuid is not distinct from o.title);
    insert into public.task_to (task, person, title, position)
    select it, nullif(k.v ->> 'person', '')::uuid, nullif(k.v ->> 'title', '')::uuid, k.n
      from jsonb_array_elements(entry -> 'to') with ordinality as k (v, n)
    on conflict on constraint task_to_once do update set position = excluded.position;
  end if;
  -- Its files: those of the parts it has now, sent by whoever saves it.
  update public.task_files f set task = null, dropped = true
   where f.task = it and f.entry is null
     and not exists (select 1 from jsonb_array_elements(the_parts) p where p ->> 'file' = f.file::text);
  update public.task_files f set task = it, position = p.n
    from public.files o, jsonb_array_elements(the_parts) with ordinality as p (v, n)
   where o.id = f.file and p.v ->> 'file' = f.file::text and f.task is null and not f.dropped and o.owner = me;
  if fresh and not note then
    perform app.task_tell(it, app.task_everyone(it), 'new', me, the_body);
  end if;
  return it;
end;
$$;

-- The same reply, with an album of Media too.
drop function public.task_reply(uuid, text, uuid[]);
create function public.task_reply(task uuid, body text, files uuid[] default '{}', album uuid default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  said text := btrim(coalesce(body, ''));
  mine uuid[] := array(select f.file from public.task_files f join public.files o on o.id = f.file
                        where f.file = any (coalesce(files, '{}')) and f.task is null and not f.dropped and o.owner = (select auth.uid()));
  made uuid;
begin
  if me is null or not app.task_seen_by(me, task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not app.task_on(me, task) then
    raise exception 'Join the conversation to reply' using errcode = '42501';
  end if;
  if length(said) > 8000 or cardinality(mine) > 20 or (said = '' and cardinality(mine) = 0 and album is null) then
    raise exception 'Nothing to send' using errcode = '22023';
  end if;
  if album is not null and not app.sees_album(me, album) then
    raise exception 'No such album' using errcode = 'P0002';
  end if;
  insert into public.task_entries (task, kind, author, body, album) values (task, 'reply', me, nullif(said, ''), album) returning id into made;
  update public.task_files f set task = task_reply.task, entry = made, position = array_position(files, f.file) where f.file = any (mine);
  perform app.task_moved(task, me);
  perform app.task_tell(task, (select coalesce(array_agg(p), '{}') from unnest(app.task_everyone(task)) p where app.task_follows(p, task)),
    'reply', me, coalesce(nullif(said, ''), (select o.name from public.files o where o.id = mine[1]), app.album_name(album)));
  return public.task_page(task);
end;
$$;
comment on function public.task_reply(uuid, text, uuid[], uuid) is 'P7.03: replies in a ticket''s conversation.';
revoke all on function public.task_reply(uuid, text, uuid[], uuid) from public, anon;
grant execute on function public.task_reply(uuid, text, uuid[], uuid) to authenticated;

-- P7.03 draws who is found with their title under the name.
create or replace function public.find_people(words text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  -- Finding someone from a part of their email, phone or student ID.
  parts boolean := app.holds(me, 'people', true, null) or app.holds(me, 'pictures', true, null);
  -- "@meriem.k" is the username meriem.k.
  w text := ltrim(btrim(coalesce(words, '')), '@');
  q text := app.plain(ltrim(btrim(coalesce(words, '')), '@'));
  digits text := regexp_replace(coalesce(words, ''), '[^0-9]', '', 'g');
begin
  if me is null then
    raise exception 'This needs an account' using errcode = '42501';
  end if;
  if w ~ '^[0-9 +]*$' then
    if length(digits) < 4 then
      return '[]'::jsonb;
    end if;
  elsif length(w) < 3 then
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', x.id, 'name', x.full_name, 'username', x.username,
             'title', x.title ->> 'name', 'builtin', x.title ->> 'builtin'))
             order by x.rank, lower(x.full_name), x.id)
      from (
        select p.id, p.full_name, p.username,
               -- Their first title in the club: what tells two of the same name apart.
               (select jsonb_build_object('name', t.name, 'builtin', t.builtin)
                  from public.title_holders h join public.titles t on t.id = h.title
                 where h.person = p.id and h.event is null order by t.sort, t.name limit 1) as title,
               case when app.plain(p.full_name) like q || '%' or lower(coalesce(p.username, '')) like q || '%' then 0 else 1 end as rank
          from public.profiles p
         where p.closed_at is null
           and (position(q in app.plain(p.full_name)) > 0
             or position(q in lower(coalesce(p.username, ''))) > 0
             or (position('@' in w) > 0 and exists (
                   select 1 from auth.users u where u.id = p.id
                     and case when parts then position(lower(w) in lower(u.email)) > 0 else lower(u.email) = lower(w) end))
             or (length(digits) >= 4 and case when parts then
                   position(regexp_replace(digits, '^0', '') in coalesce(p.phone, '')) > 0
                 else length(digits) >= 9 and regexp_replace(digits, '^(213)?0?', '') = regexp_replace(coalesce(p.phone, ''), '^\+213', '') end)
             or (length(digits) >= 4 and exists (
                   select 1 from public.profile_answers a join public.profile_questions qq on qq.id = a.question
                    where a.person = p.id and qq.key = 'student_id'
                      and case when parts then position(digits in regexp_replace(a.value #>> '{}', '[^0-9]', '', 'g')) > 0
                               else digits = regexp_replace(a.value #>> '{}', '[^0-9]', '', 'g') end)))
         order by rank, lower(p.full_name), p.id
         limit 8) x), '[]'::jsonb);
end;
$$;
