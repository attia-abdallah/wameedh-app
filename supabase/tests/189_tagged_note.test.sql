-- pgTAP tests: the note to whoever was tagged (flow map 4.5), and whose account a borrower's is, 31 Dec.
begin;
create extension if not exists pgtap with schema extensions;

select plan(16);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000001890' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'p189' || n || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'Media'), ('02', 'Tagged'), ('03', 'Other')) as u (n, name);
insert into public.person_powers (person, power, can_view, can_edit) values
  ('00000000-0000-7000-8000-000000189001', 'pictures', true, true),
  ('00000000-0000-7000-8000-000000189001', 'inventory', true, false);
insert into public.media_albums (id, kind, name, day) values
  ('00000000-0000-7000-8000-0000001890c1', 'trip', 'Trip 189', '2031-12-20'),
  ('00000000-0000-7000-8000-0000001890c2', 'trip', 'Second 189', '2031-12-21');
insert into public.files (id, drive_id, name, mime, size, purpose)
select ('00000000-0000-7000-8000-0000001890d' || n)::uuid, 'drive-189-' || n, n || '.jpg', 'image/jpeg', 1000, 'media'
from generate_series(1, 7) n;
-- 1 and 2 pictures, 3 a video, 4 not reviewed, 5 hidden, 6 for the media team, 7 in the second album.
insert into public.media_items (id, album, file, kind, seconds, hidden, rating, shared_with)
select ('00000000-0000-7000-8000-0000001890e' || n)::uuid, ('00000000-0000-7000-8000-0000001890' || al)::uuid,
  ('00000000-0000-7000-8000-0000001890d' || n)::uuid, k, sec, h, r, w
from (values (1, 'c1', 'picture', null::int, false, 'A', 'album'), (2, 'c1', 'picture', null, false, 'B', 'album'),
             (3, 'c1', 'video', 75, false, 'A', 'album'), (4, 'c1', 'picture', null, false, null, 'album'),
             (5, 'c1', 'picture', null, true, 'A', 'album'), (6, 'c1', 'picture', null, false, 'A', 'media'),
             (7, 'c2', 'picture', null, false, 'A', 'album')) as v (n, al, k, sec, h, r, w);

create function pg_temp.tag(n int, who text, by_ text default '01', ago interval default '1 hour') returns void language sql as $$
  insert into public.media_tags (item, person, tagged_by, created_at) values (
    ('00000000-0000-7000-8000-0000001890e' || n)::uuid, ('00000000-0000-7000-8000-0000001890' || who)::uuid,
    ('00000000-0000-7000-8000-0000001890' || by_)::uuid, now() - ago);
$$;
create function pg_temp.notes(who text) returns text language sql as $$
  select string_agg((data ->> 'name') || ' ' || (data ->> 'pictures') || '+' || (data ->> 'videos'), ', ' order by data ->> 'name')
    from public.inbox_notes where kind = 'tagged' and person = ('00000000-0000-7000-8000-0000001890' || who)::uuid;
$$;

select pg_temp.tag(n, '02') from generate_series(1, 6) n;
select pg_temp.tag(1, '03', '03');
select pg_temp.tag(2, '03', '01', '5 minutes');
select app.tell_tagged();
select is(pg_temp.notes('02'), 'Trip 189 2+1', 'one note for the album: what they can open, not the unreviewed, the hidden or the team''s');
select is(pg_temp.notes('03'), null, 'nothing for tagging yourself, nor in the first ten minutes');
select app.tell_tagged();
select is(pg_temp.notes('02'), 'Trip 189 2+1', 'said once');

update public.media_items set rating = 'B' where id = '00000000-0000-7000-8000-0000001890e4';
select app.tell_tagged();
select is(pg_temp.notes('02'), 'Trip 189 3+1', 'reviewed later: the unread note counts it too');
select is((select count(*)::int from public.inbox_notes where kind = 'tagged' and person = '00000000-0000-7000-8000-000000189002'), 1, 'still one note');
select pg_temp.tag(7, '02');
select app.tell_tagged();
select is(pg_temp.notes('02'), 'Second 189 1+0, Trip 189 3+1', 'another album has its own');
update public.inbox_notes set read_at = now() where kind = 'tagged';
update public.media_items set hidden = false where id = '00000000-0000-7000-8000-0000001890e5';
select app.tell_tagged();
select is((select count(*)::int from public.inbox_notes where kind = 'tagged' and data ->> 'name' = 'Trip 189'), 2, 'once read, a new one');
update public.media_tags set created_at = now() - interval '11 minutes' where person = '00000000-0000-7000-8000-000000189003';
select app.tell_tagged();
select is(pg_temp.notes('03'), 'Trip 189 1+0', 'ten minutes later it is said');
select is((select count(*)::int from public.media_tags where told_at is null and item = '00000000-0000-7000-8000-0000001890e6'), 1, 'what isn''t for them waits');
select is((select count(*)::int from app.audit_log where subject = 'media_tags' and action = 'update'), 0, 'telling isn''t in the log');

-- A name a guest typed: they are told once it is confirmed.
insert into public.media_tags (item, typed, created_at) values ('00000000-0000-7000-8000-0000001890e7', 'other', now() - interval '1 day');
select app.tell_tagged();
select is(pg_temp.notes('03'), 'Trip 189 1+0', 'a name waiting tells nobody');
update public.media_tags set person = '00000000-0000-7000-8000-000000189003', typed = null, tagged_by = '00000000-0000-7000-8000-000000189001'
 where typed = 'other';
select is((select count(*)::int from app.audit_log where subject = 'media_tags' and action = 'update'), 1, 'confirming one is in the log');
select app.tell_tagged();
select is(pg_temp.notes('03'), 'Second 189 1+0, Trip 189 1+0', 'confirmed: they are told');
select is((select count(*)::int from cron.job where jobname = 'tagged'), 1, 'it runs by itself');

insert into public.borrowers (id, person, name, phone, grouped) values
  ('00000000-0000-7000-8000-0000001890b1', '00000000-0000-7000-8000-000000189002', 'Tagged', null, false),
  ('00000000-0000-7000-8000-0000001890b2', null, 'No account', '0555 18 90 00', false);
set local role authenticated;
select set_config('request.jwt.claims', '{"sub": "00000000-0000-7000-8000-000000189001", "role": "authenticated"}', true);
select is(public.borrower_page('00000000-0000-7000-8000-0000001890b1') ->> 'person', '00000000-0000-7000-8000-000000189002', 'whose account it is');
select is(public.borrower_page('00000000-0000-7000-8000-0000001890b2') ->> 'person', null, 'nobody''s for someone without one');

select * from finish();
rollback;
