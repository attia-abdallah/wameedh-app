-- pgTAP tests: the picture between an application form's questions (P1.20, P1.21).
begin;
create extension if not exists pgtap with schema extensions;

select plan(29);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000102' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', name)
from (values ('01', 'maker102'), ('02', 'ticket102'), ('03', 'other102'), ('04', 'artwork102')) as u (n, name);
insert into public.workshops (id, name, created_by, published_at) values
  ('00000000-0000-7000-8000-0000000102a1', 'Draft 102', '00000000-0000-7000-8000-000000010201', null),
  ('00000000-0000-7000-8000-0000000102a2', 'Other 102', '00000000-0000-7000-8000-000000010201', now());
insert into public.workshop_tickets (workshop, part, person, sent_by) values
  ('00000000-0000-7000-8000-0000000102a1', 'form', '00000000-0000-7000-8000-000000010202', '00000000-0000-7000-8000-000000010201'),
  ('00000000-0000-7000-8000-0000000102a1', 'artwork', '00000000-0000-7000-8000-000000010204', '00000000-0000-7000-8000-000000010201');

create function pg_temp.pic(d text) returns uuid language sql stable security definer as
$$ select f.id from public.files f where f.drive_id = d $$;
create function pg_temp.sends(who text, d text, mime text default 'image/png', w text default 'a1') returns uuid language sql volatile as
$$ select public.question_picture_add(('00000000-0000-7000-8000-0000000102' || who)::uuid, ('00000000-0000-7000-8000-0000000102' || w)::uuid,
     jsonb_build_object('drive_id', d, 'thumb', 't-' || d, 'name', d || '.png', 'mime', mime, 'size', 5)) $$;
create function pg_temp.sees(who text, d text) returns text language sql stable as
$$ select public.question_picture_file(('00000000-0000-7000-8000-0000000102' || who)::uuid, pg_temp.pic(d)) ->> 'file' $$;
create function pg_temp.unused(who text, variadic d text[]) returns jsonb language sql volatile as
$$ select public.question_pictures_unused(('00000000-0000-7000-8000-0000000102' || who)::uuid, '00000000-0000-7000-8000-0000000102a1',
     (select array_agg(pg_temp.pic(x)) from unnest(d) x)) $$;
-- The form saved with these pictures, as the app sends it.
create function pg_temp.saves(w text, variadic d text[]) returns jsonb language sql volatile as
$$ select public.save_workshop_form(('00000000-0000-7000-8000-0000000102' || w)::uuid, false,
     (select coalesce(jsonb_agg(jsonb_build_object('kind', 'picture', 'settings', jsonb_build_object('picture', pg_temp.pic(x)))), '[]') from unnest(d) x)) $$;

set local role service_role;
select throws_ok('select * from public.question_pictures', '42501', null, 'the server reads the table only through its functions');
select is(public.question_picture_place('00000000-0000-7000-8000-000000010202', '00000000-0000-7000-8000-0000000102a1'), 'Draft 102', 'the form''s ticket may add one');
select is(public.question_picture_place('00000000-0000-7000-8000-000000010204', '00000000-0000-7000-8000-0000000102a1'), null, 'another part''s ticket may not');
select is(public.question_picture_place('00000000-0000-7000-8000-000000010202', '00000000-0000-7000-8000-0000000102a2'), null, 'nor on another workshop');
select is(pg_temp.sends('03', 'no102'), null, 'without it nothing is recorded');
select ok(pg_temp.sends('02', 'a102') is not null, 'the first is recorded');
select ok(pg_temp.sends('01', 'b102', 'image/gif') is not null, 'and a second');
select ok(pg_temp.sends('01', 'c102', 'image/png', 'a2') is not null, 'and one of another workshop');
select is(pg_temp.sees('01', 'a102'), 'a102', 'who edits the form sees it before it is saved');
select is(pg_temp.sees('04', 'a102'), null, 'who has another part doesn''t yet');
select is(pg_temp.sees('03', 'a102'), null, 'nor anybody else');
select is(pg_temp.unused('01', variadic '{}'), '[]'::jsonb, 'one just sent isn''t thrown away');

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010202", "role": "authenticated"}';
select lives_ok($$ select pg_temp.saves('a1', 'a102', 'b102') $$, 'the form is saved with both');
select throws_ok('select public.question_picture_file(null, null)', '42501', null, 'the app can''t ask as the server');
select throws_ok('select public.question_pictures_unused(null, null)', '42501', null, 'nor throw away as it');

set local role service_role;
select is(pg_temp.unused('01', 'a102', 'b102'), '[]'::jsonb, 'those a question shows are never unused');
select is(pg_temp.sees('03', 'a102'), null, 'a draft''s picture isn''t for everybody');
reset role;
update public.workshops set published_at = now() where id = '00000000-0000-7000-8000-0000000102a1';
set local role service_role;
select is(pg_temp.sees('03', 'a102'), 'a102', 'once posted, whoever sees the workshop sees it');
select is(public.question_picture_file(null, pg_temp.pic('a102')), null, 'not a visitor: applying needs an account');

-- The ticket closed with the form filled: whoever has the workshops power goes on.
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000010201", "role": "authenticated"}';
select lives_ok($$ select pg_temp.saves('a1', 'b102', 'c102') $$, 'the first is taken off; another workshop''s is named');
set local role service_role;
select is(pg_temp.sees('03', 'a102'), null, 'taken off, it is no longer shown');
select is(pg_temp.sees('03', 'c102'), null, 'naming another workshop''s picture doesn''t show it');
select is(pg_temp.unused('03', 'a102'), null, 'nobody else throws it away');
select is(pg_temp.unused('01', 'a102', 'b102', 'c102') #>> '{0,file}', 'a102', 'it goes to the trash');
select is(jsonb_array_length(pg_temp.unused('01', 'a102', 'b102', 'c102')), 1, 'alone');
select is(public.question_pictures_unused('00000000-0000-7000-8000-000000010201', '00000000-0000-7000-8000-0000000102a1',
  array[pg_temp.pic('a102'), pg_temp.pic('b102'), pg_temp.pic('c102')], true), '[]'::jsonb, 'then it is forgotten');
select is((select string_agg(f.drive_id, ' ' order by f.drive_id) from public.files f where f.drive_id in ('a102', 'b102', 'c102')), 'b102 c102', 'only it');
select is(public.workshop_delete('00000000-0000-7000-8000-000000010201', '00000000-0000-7000-8000-0000000102a1', false),
  '[{"file": "b102", "thumb": "t-b102"}]'::jsonb, 'deleting the workshop takes its form''s pictures');
select public.workshop_delete('00000000-0000-7000-8000-000000010201', '00000000-0000-7000-8000-0000000102a1', true);
select is(pg_temp.pic('b102'), null, 'and forgets them');

select * from finish();
rollback;
