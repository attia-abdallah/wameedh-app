-- abdallah, 23 Dec: Workshops opens on all of them, each a box with its picture, its name,
-- its next session and where applying stands; Week and Month stay a press away (P1.01). And
-- a posted workshop can be deleted, like a draft (P1.12).

-- Every workshop the reader can see, as its page has it (P1.03) without the description:
-- what comes next first, then those with no day yet, then what is over, latest first.
create function public.workshops_all()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(p.page - 'description'
           order by p.page ->> 'status' = 'past', p.next nulls last,
                    case when p.page ->> 'status' = 'past' then p.page ->> 'last_day' end desc, p.page ->> 'name'), '[]'::jsonb)
    from (
      select public.workshop_page(w.id::text) as page,
             (select min(s.day + coalesce(s.starts, '00:00')) from public.workshop_sessions s
               where s.workshop = w.id
                 and coalesce(s.ends_day, s.day) >= (now() at time zone 'Africa/Algiers')::date) as next
        from public.workshops w
       where app.still_shows((select auth.uid()), w)
         and case when w.audience is null then (select auth.uid()) is not null
                  else app.audience_can((select auth.uid()), w.audience, false) end) p;
$$;
comment on function public.workshops_all() is 'P1.01 All: every published workshop the reader can see.';
revoke all on function public.workshops_all() from public;
grant execute on function public.workshops_all() to anon, authenticated;

-- The editor says how many applied and how many pictures there are, for the question before
-- deleting.
do $do$
declare
  was text := pg_get_functiondef('public.workshop_editor(uuid)'::regprocedure);
  now_is text := replace(was, '''published'', w.published_at is not null,',
    '''published'', w.published_at is not null,
    ''applied'', (select count(*) from public.workshop_applications a where a.workshop = w.id and a.status <> ''withdrawn''),
    ''pictures'', (select count(*) from public.media_items i join public.media_albums a on a.id = i.album where a.workshop = w.id),');
begin
  if now_is = was then raise exception 'workshop_editor doesn''t say if it is published'; end if;
  execute now_is;
end;
$do$;

-- For the server, in two steps like pictures (P5.17): which files go to the Drive's trash
-- (its cover and artwork, and what applicants sent), then the deletion. Null: not allowed.
-- One already gone answers no files. Its pictures stay in Media, as an album of its name.
create function public.workshop_delete(viewer uuid, workshop uuid, gone boolean)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  w public.workshops;
  sent uuid[];
begin
  select * into w from public.workshops x where x.id = workshop_delete.workshop for update;
  if not found then
    return '[]'::jsonb;
  end if;
  if not app.edits_workshop(viewer, w.id) then
    return null;
  end if;
  -- An answer names its files; only the applicant's own count.
  select array_agg(f.id) into sent
    from public.files f
   where f.id in (w.cover, w.artwork)
      or (f.purpose = 'application_file' and exists (
            select 1 from public.workshop_applications a
             where a.workshop = w.id and a.person = f.owner
               and jsonb_path_exists(a.answers, '$.*[*] ? (@ == $id)', jsonb_build_object('id', f.id))));
  if not gone then
    return coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id)))
        from public.files f where f.id = any (sent)), '[]'::jsonb);
  end if;
  -- The audit log says who, though the server is the one asking.
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer, 'role', 'service_role')::text, true);
  if exists (select 1 from public.media_items i join public.media_albums a on a.id = i.album where a.workshop = w.id) then
    -- On its own the album is open to every account: what only some could see stays with
    -- the media team.
    if w.audience is not null or w.published_at is null then
      update public.media_items i set shared_with = 'media'
        from public.media_albums a
       where a.id = i.album and a.workshop = w.id and i.shared_with = 'album';
    end if;
    update public.media_albums a
       set kind = 'event', workshop = null, name = btrim(w.name), day = coalesce(app.last_day(w.id), w.created_at::date)
     where a.workshop = w.id;
  end if;
  delete from public.workshops x where x.id = w.id;
  delete from public.files f where f.id = any (sent);
  -- Titles and powers given for this workshop only mean nothing without it.
  delete from public.title_holders h where h.event = w.id;
  delete from public.person_powers p where p.event = w.id;
  return '[]'::jsonb;
end;
$$;
comment on function public.workshop_delete(uuid, uuid, boolean) is 'P1.12: the files of a workshop to delete, then its deletion once the Drive has them in its trash.';
revoke all on function public.workshop_delete(uuid, uuid, boolean) from public, anon, authenticated;
grant execute on function public.workshop_delete(uuid, uuid, boolean) to service_role;

-- abdallah, 23 Dec: an archived workshop keeps its page for anyone it was meant for, whether
-- or not they took part; it says when it took place. It stays out of the week, the month,
-- the search and All, except for who applied and who works on it.
do $do$
declare
  was text := pg_get_functiondef('public.workshop_page(text)'::regprocedure);
  now_is text := replace(was, 'where app.still_shows(me, x)', 'where x.published_at is not null');
  then_is text := replace(now_is, 'when last_day is not null and last_day < today then ''past''',
    'when app.is_archived(w) or (last_day is not null and last_day < today) then ''past''');
begin
  if now_is = was or then_is = now_is then raise exception 'workshop_page is not the one expected'; end if;
  execute then_is;
end;
$do$;

-- abdallah, 23 Dec: a ticket already sent can go to one more person. Only they are told; the
-- others keep theirs, and its day. Sent again to those who have it, all are told again.
do $do$
declare
  was text := pg_get_functiondef('public.send_workshop_tickets(uuid, jsonb)'::regprocedure);
  now_is text := was;
  f record;
begin
  for f in select * from (values
    ('  who uuid[];', E'  who uuid[];\n  fresh uuid[];'),
    ('    delete from public.workshop_tickets t',
     E'    select array_agg(p) into fresh from unnest(who) p\n     where not exists (select 1 from public.workshop_tickets t\n                        where t.workshop = w.id and t.part = k ->> ''part'' and t.person = p);\n    fresh := coalesce(fresh, who);\n    delete from public.workshop_tickets t'),
    ('select w.id, k ->> ''part'', p, me from unnest(who) p', 'select w.id, k ->> ''part'', p, me from unnest(fresh) p'),
    ('    from unnest(who) p;', '    from unnest(fresh) p;')) v (old, new)
  loop
    if position(f.old in now_is) = 0 then raise exception 'send_workshop_tickets has no %', f.old; end if;
    now_is := replace(now_is, f.old, f.new);
  end loop;
  execute now_is;
end;
$do$;
