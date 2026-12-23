-- abdallah, 23 Dec: a workshop that is over stays in Workshops under Past, archived or not,
-- with its pictures; Workshop management says, one by one, whether it shows there.
-- Archiving now only tidies Workshop management.

alter table public.workshops add column in_past boolean not null default true;
comment on column public.workshops.in_past is 'Once it is over: whether it still shows in Workshops (All, under Past), the week, the month and the search.';

-- Hidden, it leaves them for everybody but who applied: it stays part of their year. Its
-- page still opens from its link. A new session ahead shows it again.
create or replace function app.still_shows(person uuid, w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.published_at is not null and (
    w.in_past
    or not (app.is_archived(w)
            or coalesce(app.last_day(w.id) < (now() at time zone 'Africa/Algiers')::date, false))
    or exists (select 1 from public.workshop_applications a
                where a.workshop = w.id and a.person = still_shows.person and a.status <> 'withdrawn'));
$$;

-- Errors: 42501 (doesn't edit it), P0002 (no such published workshop), 22023 (yes or no).
create function public.show_in_past(workshop uuid, shown boolean)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(show_in_past.workshop);
  if show_in_past.shown is null then
    raise exception 'Show it, or hide it' using errcode = '22023';
  end if;
  update public.workshops w set in_past = show_in_past.shown
   where w.id = show_in_past.workshop and w.published_at is not null;
  if not found then
    raise exception 'No such published workshop' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.show_in_past(uuid, boolean) is 'P1.22: whether a workshop that is over still shows in Workshops, under Past.';
revoke all on function public.show_in_past(uuid, boolean) from public, anon;
grant execute on function public.show_in_past(uuid, boolean) to authenticated;

-- What the options of a workshop need: in the list, and on its own page in the editor.
-- And P1.03: the pictures of the workshop this reader may see, how many and the six newest.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('app.published_workshops(uuid, boolean)', '''can_archive'',',
     '''hidden_from_past'', case when not w.in_past then true end,
           ''pictures'', (select count(*) from public.media_items i join public.media_albums a on a.id = i.album where a.workshop = w.id),
           ''can_archive'','),
    ('public.workshop_editor(uuid)', '''published'', w.published_at is not null,',
     '''published'', w.published_at is not null,
    ''done'', w.published_at is not null and app.is_done(w.id), ''archived'', app.is_archived(w), ''hidden_from_past'', not w.in_past,'),
    ('public.workshop_management()', '''can_send'', app.edits_workshop(me, w.id)',
     '''can_send'', app.edits_workshop(me, w.id), ''pictures'', (select count(*) from public.media_items i join public.media_albums a on a.id = i.album where a.workshop = w.id)'),
    ('public.workshop_page(text)', '''today'', today,',
     '''today'', today,
    ''pictures'', (select jsonb_build_object(''n'', count(*), ''videos'', count(*) filter (where p.kind = ''video''), ''strip'', jsonb_agg(p.tile order by p.at desc, p.id desc) filter (where p.row <= 6))
                   from (select i.id, i.kind, i.created_at as at, row_number() over (order by i.created_at desc, i.id desc) as row,
                                jsonb_strip_nulls(jsonb_build_object(''id'', i.id, ''kind'', i.kind, ''seconds'', i.seconds)) as tile
                           from public.media_items i join public.media_albums a on a.id = i.album
                          where a.workshop = w.id and not i.hidden and app.sees_media(me, i)) p
                 having count(*) > 0),')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
