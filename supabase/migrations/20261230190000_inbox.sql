-- P2.14 Inbox: the notes public.inbox_notes has held since 14 Dec, read by the person they
-- are for and nobody else.
--
-- * public.my_inbox(before): the newest 50 notes, or the 50 before one of them, with the
--   day and time in Algiers, who it is from and the workshop's name where the note only
--   has their ids; and how many are unread in all.
-- * public.read_note(note): marks one read; answers how many are left unread.
-- * public.inbox_unread(): the bell's count.
--
-- What a note says is written by the app in the reader's language from its kind and data;
-- what someone wrote (a notification, a result) travels as its title and body.

create function public.inbox_unread()
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select count(*)::int from public.inbox_notes n
   where n.person = (select auth.uid()) and n.read_at is null
$$;
comment on function public.inbox_unread() is 'P2.14: how many of my notes are unread, for the bell.';

create function public.my_inbox(before uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  first public.inbox_notes;
  notes jsonb;
begin
  if me is null then
    raise exception 'Inbox needs an account' using errcode = '42501';
  end if;
  if before is not null then
    select * into first from public.inbox_notes n where n.id = before and n.person = me;
    if not found then
      raise exception 'No such note' using errcode = 'P0002';
    end if;
  end if;
  -- One more than a page, to know whether there are older ones.
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', n.id, 'kind', n.kind, 'read', n.read_at is not null,
      'day', to_char(n.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
      'time', to_char(n.created_at at time zone 'Africa/Algiers', 'HH24:MI'),
      'data', (n.data - '{batch,by_email,emailed}'::text[]) || jsonb_strip_nulls(jsonb_build_object(
        'by_name', coalesce(n.data ->> 'by_name', n.data ->> 'from_name',
          (select p.full_name from public.profiles p where p.id::text = n.data ->> 'by')),
        'workshop', coalesce(n.data -> 'workshop', n.data -> 'event'),
        'workshop_name', coalesce(n.data ->> 'name',
          (select w.name from public.workshops w where w.id::text = coalesce(n.data ->> 'workshop', n.data ->> 'event')))
      ))) order by n.created_at desc, n.id desc), '[]'::jsonb)
    into notes
    from (select * from public.inbox_notes x
           where x.person = me and (before is null or (x.created_at, x.id) < (first.created_at, first.id))
           order by x.created_at desc, x.id desc limit 51) n;
  return jsonb_build_object(
    'unread', public.inbox_unread(),
    'older', jsonb_array_length(notes) > 50,
    'notes', case when jsonb_array_length(notes) > 50 then notes - 50 else notes end);
end;
$$;
comment on function public.my_inbox(uuid) is 'P2.14: my notes, newest first, 50 at a time.';

create function public.read_note(note uuid)
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Inbox needs an account' using errcode = '42501';
  end if;
  update public.inbox_notes n set read_at = coalesce(n.read_at, now()) where n.id = note and n.person = me;
  if not found then
    raise exception 'No such note' using errcode = 'P0002';
  end if;
  return public.inbox_unread();
end;
$$;
comment on function public.read_note(uuid) is 'P2.14: I opened this note; answers how many are left unread.';

revoke all on function public.inbox_unread(), public.my_inbox(uuid), public.read_note(uuid) from public, anon, service_role;
grant execute on function public.inbox_unread(), public.my_inbox(uuid), public.read_note(uuid) to authenticated;
