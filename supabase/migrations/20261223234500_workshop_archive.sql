-- abdallah, 23 Dec: a published workshop stays in Workshop management, and once it's done it
-- can be archived, so neither the list nor the members' app fills up.
--
-- * It's done when its last session is over (or when it never had a day).
-- * Archived: by hand once it's done, or by itself 30 days after its last session.
--   Brought back, it stays until someone archives it. A new session ahead brings it back too.
-- * Then it leaves the week, the month, the search and its page, except for who applied and
--   who works on it. Its album stays in Media.

alter table public.workshops add column archived boolean;
comment on column public.workshops.archived is 'Archived by hand (true) or brought back (false); null: by itself, 30 days after the last session.';

create function app.last_day(w uuid)
returns date
language sql
stable
security definer
set search_path = ''
as $$
  select greatest(
    (select max(coalesce(s.ends_day, s.day)) from public.workshop_sessions s where s.workshop = last_day.w),
    (select max(t.day) from public.workshop_group_times t join public.workshop_groups g on g.id = t.grp
      where g.workshop = last_day.w));
$$;
revoke all on function app.last_day(uuid) from public, anon, authenticated;

create function app.is_done(w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.last_day(is_done.w) < (now() at time zone 'Africa/Algiers')::date, true);
$$;
revoke all on function app.is_done(uuid) from public, anon, authenticated;

create function app.is_archived(w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.published_at is not null and w.archived is distinct from false and app.is_done(w.id)
     and (coalesce(w.archived, false)
          or coalesce(app.last_day(w.id) + 30 < (now() at time zone 'Africa/Algiers')::date, false));
$$;
revoke all on function app.is_archived(public.workshops) from public, anon, authenticated;

-- Whether the members' app still shows a published workshop to this person.
create function app.still_shows(person uuid, w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.published_at is not null and (
    not app.is_archived(w)
    or exists (select 1 from public.workshop_applications a
                where a.workshop = w.id and a.person = still_shows.person and a.status <> 'withdrawn')
    or coalesce(app.works_on(still_shows.person, w.id), false));
$$;
revoke all on function app.still_shows(uuid, public.workshops) from public, anon, authenticated;

-- P1.22: the published workshops this person works on. First what comes next, then what is
-- done, latest first.
create function app.published_workshops(person uuid, archive boolean)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', w.id, 'name', w.name, 'done', app.is_done(w.id), 'last', app.last_day(w.id),
           'next', n.day, 'starts', to_char(n.starts, 'HH24:MI'),
           'applied', (select count(*) from public.workshop_applications a
                        where a.workshop = w.id and a.status <> 'withdrawn'),
           'can_archive', app.edits_workshop(published_workshops.person, w.id)))
         order by n.day nulls last, n.starts nulls last, app.last_day(w.id) desc nulls last, w.name), '[]'::jsonb)
    from public.workshops w
    left join lateral (
      select s.day, s.starts from public.workshop_sessions s
       where s.workshop = w.id and coalesce(s.ends_day, s.day) >= (now() at time zone 'Africa/Algiers')::date
       order by s.day, s.starts nulls last limit 1) n on true
   where w.published_at is not null
     and app.is_archived(w) = published_workshops.archive
     and app.works_on(published_workshops.person, w.id);
$$;
revoke all on function app.published_workshops(uuid, boolean) from public, anon, authenticated;

-- What members read asks it; only that line of each changes.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('app.workshop_items(uuid, date, date)', 'where w.published_at is not null', 'where app.still_shows(me, w)'),
    ('public.workshops_week(date)', 'where w.published_at is not null and', 'where app.still_shows(me, w) and'),
    ('public.search_workshops(text, text, boolean)', 'where w.published_at is not null', 'where app.still_shows(me, w)'),
    ('public.workshop_page(text)', 'where x.published_at is not null', 'where app.still_shows(me, x)')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then
      raise exception '% doesn''t ask if it is published', f.fn;
    end if;
    execute now_is;
  end loop;

  was := pg_get_functiondef('public.workshop_management()'::regprocedure);
  now_is := replace(was, '''tickets'', coalesce((',
    '''published'', app.published_workshops(me, false), ''archive'', app.published_workshops(me, true),
    ''tickets'', coalesce((');
  if now_is = was then raise exception 'workshop_management has no tickets'; end if;

  execute now_is;
end;
$do$;

-- Errors: 42501 (doesn't edit it), P0002 (no such published workshop), 22023 (it still has
-- sessions ahead).
create function public.archive_workshop(workshop uuid, archived boolean)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(archive_workshop.workshop);
  if archive_workshop.archived is null then
    raise exception 'Archive it, or bring it back' using errcode = '22023';
  end if;
  if archive_workshop.archived and not app.is_done(archive_workshop.workshop) then
    raise exception 'It still has sessions ahead' using errcode = '22023';
  end if;
  update public.workshops w set archived = archive_workshop.archived
   where w.id = archive_workshop.workshop and w.published_at is not null;
  if not found then
    raise exception 'No such published workshop' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.archive_workshop(uuid, boolean) is 'P1.22: archives a workshop that is done, or brings it back.';
revoke all on function public.archive_workshop(uuid, boolean) from public, anon;
grant execute on function public.archive_workshop(uuid, boolean) to authenticated;
