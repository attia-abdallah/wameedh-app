-- P1.20 "a picture or GIF": the picture shown between an application form's questions
-- (Figma 406:67175, 406:67443). Whoever edits the form (the workshops power, or its ticket)
-- sends it through the server; the question keeps its id in settings.picture. One that no
-- question of the form shows any more goes to the Drive's trash.
do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''question_picture''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create table public.question_pictures (
  file uuid primary key references public.files (id) on delete cascade,
  workshop uuid not null references public.workshops (id) on delete cascade,
  sent_at timestamptz not null default now()
);
create index question_pictures_workshop on public.question_pictures (workshop);
comment on table public.question_pictures is 'P1.20: the pictures sent for a workshop''s application form.';
alter table public.question_pictures enable row level security;
revoke all on public.question_pictures from public, anon, authenticated, service_role;

-- Whether a question of its own workshop's form shows it.
create function app.question_shows(picture uuid, workshop uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.workshop_questions q
                  where q.workshop = question_shows.workshop and q.kind = 'picture'
                    and q.settings ->> 'picture' = question_shows.picture::text);
$$;
revoke all on function app.question_shows(uuid, uuid) from public, anon, authenticated;

-- The functions below are the server's: it says who is asking.

-- The workshop's name, when this person may change its form; else null.
create function public.question_picture_place(viewer uuid, workshop uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select w.name from public.workshops w
   where w.id = question_picture_place.workshop
     and app.edits_part(question_picture_place.viewer, 'form', w.id);
$$;
comment on function public.question_picture_place(uuid, uuid) is 'P1.20: the workshop''s name for who may change its form; the server asks.';
revoke all on function public.question_picture_place(uuid, uuid) from public, anon, authenticated;
grant execute on function public.question_picture_place(uuid, uuid) to service_role;

-- A picture the Drive has: its id here, or null when this person may not add one.
create function public.question_picture_add(viewer uuid, workshop uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if public.question_picture_place(viewer, question_picture_add.workshop) is null then
    return null;
  end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
  values (question_picture_add.file ->> 'drive_id', question_picture_add.file ->> 'thumb',
          question_picture_add.file ->> 'name', question_picture_add.file ->> 'mime',
          (question_picture_add.file ->> 'size')::bigint, 'question_picture', viewer)
  returning id into made;
  insert into public.question_pictures (file, workshop) values (made, question_picture_add.workshop);
  return made;
end;
$$;
comment on function public.question_picture_add(uuid, uuid, jsonb) is 'P1.20: records a picture sent for a form; the server asks.';
revoke all on function public.question_picture_add(uuid, uuid, jsonb) from public, anon, authenticated;
grant execute on function public.question_picture_add(uuid, uuid, jsonb) to service_role;

-- Where a picture is on the Drive, for who works on the form, and once the workshop is posted
-- for whoever sees it when a question shows it. The form needs an account, so does this.
create function public.question_picture_file(viewer uuid, picture uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'mime', f.mime)
    from public.question_pictures p
    join public.files f on f.id = p.file
    join public.workshops w on w.id = p.workshop
   where p.file = question_picture_file.picture and question_picture_file.viewer is not null
     and (coalesce(app.edits_part(question_picture_file.viewer, 'form', w.id), false)
          or (app.question_shows(p.file, w.id)
              and (coalesce(app.works_on(question_picture_file.viewer, w.id), false)
                   or (w.published_at is not null
                       and (w.audience is null
                            or coalesce(app.audience_can(question_picture_file.viewer, w.audience, false), false))))));
$$;
comment on function public.question_picture_file(uuid, uuid) is 'P1.20: where a question''s picture is, for who may see it; the server asks.';
revoke all on function public.question_picture_file(uuid, uuid) from public, anon, authenticated;
grant execute on function public.question_picture_file(uuid, uuid) to service_role;

-- The pictures of a workshop no question shows, for the trash: those of `pictures`, and any
-- sent a week ago. `gone`: the Drive has them in its trash, and the app forgets them. One a
-- question shows never is, whatever is asked. Null: not theirs to change.
create function public.question_pictures_unused(viewer uuid, workshop uuid, pictures uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  asked uuid[] := coalesce(question_pictures_unused.pictures, '{}');
  found_them jsonb;
begin
  if public.question_picture_place(viewer, question_pictures_unused.workshop) is null then
    return null;
  end if;
  if question_pictures_unused.gone then
    delete from public.files f using public.question_pictures p
     where p.file = f.id and p.workshop = question_pictures_unused.workshop
       and f.id = any (asked) and not app.question_shows(f.id, p.workshop);
    return '[]'::jsonb;
  end if;
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', u.id, 'file', u.drive_id, 'thumb', u.thumb_drive_id))), '[]'::jsonb)
    into found_them
    from (select f.id, f.drive_id, f.thumb_drive_id
            from public.question_pictures p join public.files f on f.id = p.file
           where p.workshop = question_pictures_unused.workshop
             and (f.id = any (asked) or p.sent_at < now() - interval '7 days')
             and not app.question_shows(f.id, p.workshop)
           order by p.sent_at limit 50) u;
  return found_them;
end;
$$;
comment on function public.question_pictures_unused(uuid, uuid, uuid[], boolean) is 'P1.20: a form''s pictures that go to the Drive''s trash; the server asks.';
revoke all on function public.question_pictures_unused(uuid, uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.question_pictures_unused(uuid, uuid, uuid[], boolean) to service_role;

-- Deleting a workshop (P1.12) sends its form's pictures to the trash too. Only that line of
-- the function changes.
do $do$
declare
  was text := pg_get_functiondef('public.workshop_delete(uuid, uuid, boolean)'::regprocedure);
  now_is text := replace(was, 'where f.id in (w.cover, w.artwork)',
    E'where f.id in (w.cover, w.artwork)\n      or f.id in (select p.file from public.question_pictures p where p.workshop = w.id)');
begin
  if now_is = was then raise exception 'workshop_delete doesn''t list its files as expected'; end if;
  execute now_is;
end;
$do$;
