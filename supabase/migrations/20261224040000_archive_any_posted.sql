-- abdallah, 23 Dec: Archive is in a posted workshop's options at any time, not only once it
-- is over. It only tidies Workshop management: everybody still sees the workshop.

-- The last day it had when it was archived: a later session brings it back to the list.
alter table public.workshops add column archived_until date;
comment on column public.workshops.archived_until is 'Archived by hand: the last day it had then. A later session brings it back.';
update public.workshops w set archived_until = app.last_day(w.id) where w.archived;

create or replace function app.is_archived(w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.published_at is not null and case
    when w.archived then case when app.last_day(w.id) is null then true
                              else coalesce(app.last_day(w.id) <= w.archived_until, false) end
    when w.archived is null then coalesce(app.last_day(w.id) + 30 < (now() at time zone 'Africa/Algiers')::date, false)
    else false end;
$$;

-- Errors: 42501 (doesn't edit it), P0002 (no such published workshop), 22023 (yes or no).
create or replace function public.archive_workshop(workshop uuid, archived boolean)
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
  update public.workshops w
     set archived = archive_workshop.archived,
         archived_until = case when archive_workshop.archived then app.last_day(w.id) end
   where w.id = archive_workshop.workshop and w.published_at is not null;
  if not found then
    raise exception 'No such published workshop' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.archive_workshop(uuid, boolean) is 'P1.22: archives a posted workshop, or brings it back.';

-- Archived with sessions ahead, it is not over: only what is over can be hidden from Past.
create or replace function app.still_shows(person uuid, w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.published_at is not null and (
    w.in_past
    or not ((app.is_archived(w) and app.is_done(w.id))
            or coalesce(app.last_day(w.id) < (now() at time zone 'Africa/Algiers')::date, false))
    or exists (select 1 from public.workshop_applications a
                where a.workshop = w.id and a.person = still_shows.person and a.status <> 'withdrawn'));
$$;

do $do$
declare
  was text := pg_get_functiondef('public.workshop_page(text)'::regprocedure);
  now_is text := replace(was, 'when app.is_archived(w) or (', 'when (app.is_archived(w) and app.is_done(w.id)) or (');
begin
  if now_is = was then raise exception 'workshop_page is not the one expected'; end if;
  execute now_is;
end;
$do$;
