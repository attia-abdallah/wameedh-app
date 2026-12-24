-- P7.05 and P7.06, "A file" of a contact. The file sits in Contacts on the club Drive. One
-- taken off a contact, never saved with one, or whose contact is deleted goes to the Drive's
-- trash too (abdallah, 23 Dec: "when i delete something it does not get deleted from the
-- google drive").
alter table public.files drop constraint files_purpose_check;
alter table public.files add constraint files_purpose_check
  check (purpose in ('profile_photo', 'font', 'application_file', 'media', 'workshop_artwork', 'contact_file'));

create table public.contact_files (
  file uuid primary key references public.files (id) on delete cascade,
  -- None: sent, and its contact isn't saved yet.
  entry uuid references public.contact_entries (id) on delete set null,
  -- Taken off its contact: the server sends it to the trash, then forgets it.
  dropped boolean not null default false,
  sent_at timestamptz not null default now()
);
create index contact_files_entry on public.contact_files (entry);
create index contact_files_loose on public.contact_files (sent_at) where entry is null;
comment on table public.contact_files is 'P7.06: the files of contacts, with the contact each belongs to.';
alter table public.contact_files enable row level security;
revoke all on public.contact_files from public, anon, authenticated, service_role;

-- The functions below are the server's: it says who is asking.

-- Whoever writes contacts may send a file for one.
create function app.writes_contacts(person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(writes_contacts.person, 'contacts', true, null), false)
      or exists (select 1 from app.contact_access(writes_contacts.person) a where a.can_write);
$$;
revoke all on function app.writes_contacts(uuid) from public, anon, authenticated;

create function public.contact_file_may(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$ select app.writes_contacts(contact_file_may.viewer); $$;
comment on function public.contact_file_may(uuid) is 'P7.06: whether this person may send a file for a contact; the server asks.';
revoke all on function public.contact_file_may(uuid) from public, anon, authenticated;
grant execute on function public.contact_file_may(uuid) to service_role;

-- A file the Drive has: its id here, or null when this person may not add one.
create function public.contact_file_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not app.writes_contacts(viewer) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (contact_file_add.file ->> 'drive_id', contact_file_add.file ->> 'name', contact_file_add.file ->> 'mime',
          (contact_file_add.file ->> 'size')::bigint, 'contact_file', viewer)
  returning id into made;
  insert into public.contact_files (file) values (made);
  return made;
end;
$$;
comment on function public.contact_file_add(uuid, jsonb) is 'P7.06: records a file sent for a contact; the server asks.';
revoke all on function public.contact_file_add(uuid, jsonb) from public, anon, authenticated;
grant execute on function public.contact_file_add(uuid, jsonb) to service_role;

-- Whether this person may open it: they see its contact, or just sent it.
create function public.contact_file_opens(viewer uuid, file uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.contact_files c join public.files f on f.id = c.file
     where c.file = contact_file_opens.file and not c.dropped
       and (c.entry in (select app.contacts_seen(contact_file_opens.viewer))
            or (c.entry is null and f.owner = contact_file_opens.viewer)));
$$;
comment on function public.contact_file_opens(uuid, uuid) is 'P7.05: whether this person may open a contact''s file; the server asks.';
revoke all on function public.contact_file_opens(uuid, uuid) from public, anon, authenticated;
grant execute on function public.contact_file_opens(uuid, uuid) to service_role;

-- The files no contact has any more, for the trash: those taken off one, those of `files`
-- this person sent and didn't save, and what was sent a week ago and never saved. `gone`:
-- the Drive has them in its trash, and the app forgets them; a file of a contact never is.
create function public.contact_files_unused(viewer uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  asked uuid[] := coalesce(contact_files_unused.files, '{}');
  out jsonb;
begin
  if contact_files_unused.gone then
    delete from public.files f using public.contact_files c
     where c.file = f.id and f.id = any (asked) and c.entry is null
       and (c.dropped or f.owner = contact_files_unused.viewer or c.sent_at < now() - interval '7 days');
    return '[]'::jsonb;
  end if;
  select coalesce(jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id)), '[]'::jsonb) into out
    from (select f.id, f.drive_id
            from public.contact_files c join public.files f on f.id = c.file
           where c.entry is null
             and (c.dropped or (f.id = any (asked) and f.owner = contact_files_unused.viewer)
                  or c.sent_at < now() - interval '7 days')
           order by c.sent_at limit 50) u;
  return out;
end;
$$;
comment on function public.contact_files_unused(uuid, uuid[], boolean) is 'P7.06: contacts'' files that go to the Drive''s trash; the server asks.';
revoke all on function public.contact_files_unused(uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.contact_files_unused(uuid, uuid[], boolean) to service_role;

-- P7.05 Delete: its files first (`trashed` null: which they are), then, with the ones the
-- Drive took, the contact with its notes, years and shares. The people of an organisation
-- stay, with its name. Null: gone, or not theirs to change.
create function public.contact_delete(viewer uuid, contact uuid, trashed uuid[] default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from app.contacts_changed(viewer) c (x) where c.x = contact) then
    return null;
  end if;
  if trashed is null then
    return coalesce((select jsonb_agg(jsonb_build_object('id', f.id, 'file', f.drive_id))
                       from public.contact_files c join public.files f on f.id = c.file
                      where c.entry = contact), '[]'::jsonb);
  end if;
  -- The log says who did it.
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer)::text, true);
  delete from public.files f using public.contact_files c
   where c.file = f.id and c.entry = contact and f.id = any (trashed);
  -- One added in between goes with the next that is sent to the trash.
  update public.contact_files c set entry = null, dropped = true where c.entry = contact;
  update public.contact_entries p set organisation_name = o.name, organisation = null
    from public.contact_entries o
   where o.id = contact and p.organisation = o.id;
  delete from public.contact_entries e where e.id = contact;
  return '[]'::jsonb;
end;
$$;
comment on function public.contact_delete(uuid, uuid, uuid[]) is 'P7.05: deletes a contact with its notes, once its files are in the Drive''s trash; the server asks.';
revoke all on function public.contact_delete(uuid, uuid, uuid[]) from public, anon, authenticated;
grant execute on function public.contact_delete(uuid, uuid, uuid[]) to service_role;
