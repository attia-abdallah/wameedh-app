-- Files on the club Google Drive (decided 6 and 10 Dec: every upload goes to the Drive of
-- wameedhapp@gmail.com; the database keeps only what is needed to find and show it).
--
-- * Only the server functions write here (`/api/drive/*`, with the service key): the
--   app cannot point a row at a Drive file of its choosing, so nobody can borrow
--   another person's file by its id.
-- * People never get raw Drive links; files are shown through the server, which checks
--   who is asking (vision 17, "Viewing files").
-- * The first use is the profile photo (P0.13, P0.19): the picture as uploaded, and a
--   256 px copy the app shows.

create table public.files (
  id uuid primary key default app.uuid_v7(),
  drive_id text not null unique,
  -- The small copy shown in lists and on profiles, when there is one.
  thumb_drive_id text unique,
  name text not null,
  mime text not null,
  size bigint not null check (size >= 0),
  purpose text not null check (purpose in ('profile_photo')),
  owner uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now()
);
comment on table public.files is 'Files on the club Drive: id, name, size and type only. Written by the server functions alone.';

alter table public.files enable row level security;
-- No policies: the app reaches files only through the server functions.
revoke all on public.files from anon, authenticated;

alter table public.profiles add column photo uuid references public.files (id) on delete set null;
comment on column public.profiles.photo is 'The profile photo (P0.13); set only by /api/drive/complete.';
-- `photo` is not in the update grant of profiles, so a person can read it but not set it.
