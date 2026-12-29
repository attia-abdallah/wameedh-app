-- pgTAP tests for the list of all certificates, one made by hand and one edited alone (P4.03, P4.09, P4.10).
begin;
create extension if not exists pgtap with schema extensions;
select plan(29);

-- 1 has the power for the whole club, 2 for one workshop, 3 only looks at everything, 4 has nothing, 5 gets one.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000168' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '168@example.com', '', now(), jsonb_build_object('full_name', 'Guest ' || n)
  from generate_series(1, 5) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000168' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
create function pg_temp.w(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000168a' || n)::uuid $$;
insert into public.workshops (id, name, slug, published_at) values
  (pg_temp.w(1), 'Arduino 168', 'arduino-168', now()), (pg_temp.w(2), 'Robots 168', 'robots-168', now());
insert into public.workshop_sessions (workshop, position, day, starts, ends) values
  (pg_temp.w(1), 1, '2026-02-01', '14:00', '16:00'), (pg_temp.w(2), 1, '2026-03-01', '14:00', '16:00');
insert into public.files (id, drive_id, name, mime, size, purpose, owner) values
  ('00000000-0000-7000-8000-0000000168f1', 'drive168', 'page.png', 'image/png', 10, 'certificate_design', pg_temp.p(1));
insert into public.certificate_designs (id, name, file, width, height, layout) values
  ('00000000-0000-7000-8000-0000000168d1', 'Contest', '00000000-0000-7000-8000-0000000168f1', 842, 595,
   '{"zones": [{"id": "name", "kind": "name", "x": 10, "y": 10, "w": 300, "h": 60}]}');
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'certificates', null, true, true), (pg_temp.p(2), 'certificates', pg_temp.w(1), true, true),
  (pg_temp.p(3), 'certificates', null, true, false);

set local role authenticated;
select pg_temp.me(4);
select throws_ok($$select public.all_certificates()$$, '42501', null, 'the list needs the power');
select throws_ok($$select public.create_certificate('won', 'won')$$, '42501', null, 'so does making one');
select pg_temp.me(2);
select throws_ok($$select public.create_certificate('won', 'won', person => pg_temp.p(5))$$, '42501', null, 'one workshop''s power makes none here');
select is(public.all_certificates() -> 'may_create', 'false'::jsonb, 'and the page knows it');
select pg_temp.me(3);
select throws_ok($$select public.create_certificate('won', 'won', person => pg_temp.p(5))$$, '42501', null, 'nor does looking');

select pg_temp.me(1);
select throws_ok($$select public.create_certificate('won', '  ', person => pg_temp.p(5))$$, '22023', null, 'a reason is needed');
select throws_ok($$select public.create_certificate(' ', 'won', person => pg_temp.p(5))$$, '22023', null, 'and what it says');
select throws_ok($$select public.create_certificate('won', 'won')$$, '22023', null, 'and whose it is');
select throws_ok($$select public.create_certificate('won', 'won', person => gen_random_uuid())$$, 'P0002', null, 'nobody there');
select throws_ok($$select public.create_certificate('won', 'won', gen_random_uuid(), person => pg_temp.p(5))$$, 'P0002', null, 'no such workshop');
select throws_ok($$select public.create_certificate('won', 'won', design => gen_random_uuid(), person => pg_temp.p(5))$$, 'P0002', null, 'no such design');
select throws_ok($$select public.create_certificate('won', 'won', name => 'Team Ohm', email => 'nothing')$$, '22023', null, 'an email that is none');

select lives_ok($$select public.create_certificate('placed second at the Challenge', 'Went to Oran', design => '00000000-0000-7000-8000-0000000168d1', person => pg_temp.p(5))$$, 'one for no event');
select lives_ok($$select public.create_certificate('exhibited at the show', 'Showed a robot', pg_temp.w(1), name => 'Team Ohm')$$, 'one for a workshop, without an account');
create function pg_temp.c(who text) returns jsonb language sql as $$
  select jsonb_path_query_first(public.all_certificates(), '$.certificates[*] ? (@.now.name == $n)', jsonb_build_object('n', who)) $$;
select is(pg_temp.c('Guest 5') ->> 'state', 'confirmed', 'for no event it is given at once');
select is(pg_temp.c('Guest 5') #>> '{now,about}', 'placed second at the Challenge', 'and called by what it says');
select is(pg_temp.c('Guest 5') #>> '{now,design}', '00000000-0000-7000-8000-0000000168d1', 'on the design chosen');
select is(pg_temp.c('Team Ohm') ->> 'state', 'to_confirm', 'for a workshop it waits with the others');
select is(pg_temp.c('Team Ohm') #>> '{now,month}', '2026-02', 'dated as the workshop');
select ok(public.workshop_certificates(pg_temp.w(1)) -> 'certificates' @> '[{"now": {"name": "Team Ohm"}}]', 'and shows on its page');
select is(jsonb_array_length(public.all_certificates() -> 'workshops') >= 2, true, 'the workshops to choose from');

select is(public.certificate_one((pg_temp.c('Guest 5') ->> 'id')::uuid) #>> '{design,name}', 'Contest', 'the editor opens its design');
select is(public.certificate_one((pg_temp.c('Guest 5') ->> 'id')::uuid) #>> '{certificate,now,name}', 'Guest 5', 'and its name');
select throws_ok($$select public.certificate_one(gen_random_uuid())$$, 'P0002', null, 'no such certificate');

select set_config('t.other', pg_temp.c('Guest 5') ->> 'id', true);
select pg_temp.me(2);
select is(pg_temp.c('Guest 5'), null, 'one workshop''s power sees that workshop''s only');
select isnt(pg_temp.c('Team Ohm'), null, 'which it does');
select throws_ok($$select public.certificate_one(current_setting('t.other')::uuid)$$, '42501', null, 'and opens no other');
select pg_temp.me(5);
select is(public.my_certificates() #>> '{0,now,line}', 'placed second at the Challenge', 'its person has it');
reset role;
select is((select array[public.certificate_part(pg_temp.p(2), 'design', '00000000-0000-7000-8000-0000000168d1') is not null,
                        public.certificate_part(pg_temp.p(4), 'design', '00000000-0000-7000-8000-0000000168d1') is not null]),
          array[true, false], 'whoever confirms gets the page under it, nobody else does');
select * from finish();
rollback;
