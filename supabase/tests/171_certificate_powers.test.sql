-- pgTAP tests for the four certificate powers (R46).
begin;
create extension if not exists pgtap with schema extensions;
select plan(27);

-- 1 edits, 2 creates, 3 confirms, 4 does the three for one workshop, 5 has nothing, 6 sees only.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000171' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '171@example.com', '', now(), jsonb_build_object('full_name', 'Holder ' || n)
  from generate_series(1, 6) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000171' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.workshops (id, name, slug, published_at) values (pg_temp.p(91), 'Robotics 171', 'robotics-171', now());
insert into public.person_powers (person, power, event, can_view, can_edit) values
  (pg_temp.p(1), 'certificates', null, true, true), (pg_temp.p(2), 'certificates_create', null, true, true),
  (pg_temp.p(3), 'certificates_confirm', null, true, true), (pg_temp.p(4), 'certificates_create', pg_temp.p(91), true, true),
  (pg_temp.p(4), 'certificates_confirm', pg_temp.p(91), true, true), (pg_temp.p(6), 'certificates', null, true, false);
create function pg_temp.first(k text) returns jsonb language sql as $$
  select jsonb_path_query_first(public.all_certificates(), '$.certificates[*] ? (@.now.name == "Someone")') -> k $$;

select is((select count(*)::int from public.title_powers a where a.power = 'certificates' and a.can_edit
             and not exists (select 1 from public.title_powers b where b.title = a.title and b.power = 'certificates_confirm' and b.can_edit)), 0,
  'a title that had them has the new ones');

set local role authenticated;
select pg_temp.me(1);
select throws_ok($$select public.add_certificate(pg_temp.p(91), 'speaker', 'gave a talk', 'Talk', name => 'Someone')$$, '42501', null, 'editing doesn''t add');
select throws_ok($$select public.create_certificate('won', 'Oran', name => 'Alone')$$, '42501', null, 'nor create');
select throws_ok($$select public.add_team_certificates(pg_temp.p(91))$$, '42501', null, 'nor make the teams''');
select is(public.all_certificates() -> 'may_create', 'false'::jsonb, 'and it is said');
select pg_temp.me(2);
select lives_ok($$select public.add_certificate(pg_temp.p(91), 'speaker', 'gave a talk', 'Talk', name => 'Someone')$$, 'creating adds');
select is(pg_temp.first('may_edit'), 'false'::jsonb, 'it sees them without editing');
select is(pg_temp.first('may_confirm'), 'false'::jsonb, 'or confirming');
select throws_ok($$select public.decide_certificates(array[(pg_temp.first('id') #>> '{}')::uuid], 'confirmed')$$, '42501', null, 'it doesn''t confirm');
select throws_ok($$select public.save_certificate((pg_temp.first('id') #>> '{}')::uuid, 'Other')$$, '42501', null, 'nor edit');
select lives_ok($$select public.create_certificate('won', 'Oran', person => pg_temp.p(5))$$, 'it creates one for no event');
select is(jsonb_path_query_first(public.all_certificates(), '$.certificates[*] ? (@.now.name == "Holder 5")') ->> 'state', 'to_confirm', 'which waits for whoever confirms');
select pg_temp.me(5);
select is(public.my_certificates(), '[]'::jsonb, 'so its person hasn''t it yet');
select throws_ok($$select public.all_certificates()$$, '42501', null, 'without a power there is no list');
select pg_temp.me(3);
select is(pg_temp.first('may_confirm'), 'true'::jsonb, 'confirming is said');
select is(public.workshop_certificates(pg_temp.p(91)) -> 'may_confirm', 'true'::jsonb, 'on the workshop''s page too');
select is(public.decide_certificates(array[(pg_temp.first('id') #>> '{}')::uuid], 'confirmed'), 1, 'it confirms');
select throws_ok($$select public.save_certificate((pg_temp.first('id') #>> '{}')::uuid, 'Other')$$, '42501', null, 'it doesn''t edit');
select pg_temp.me(4);
select is(public.workshop_certificates(pg_temp.p(91)) -> 'may_create', 'true'::jsonb, 'for one workshop');
select throws_ok($$select public.create_certificate('won', 'Oran', name => 'Alone')$$, '42501', null, 'not for the club');
select pg_temp.me(6);
select is(pg_temp.first('may_edit'), 'false'::jsonb, 'seeing is only seeing');
select throws_ok($$select public.send_certificate_again((pg_temp.first('id') #>> '{}')::uuid)$$, '42501', null, 'it doesn''t send again');

-- Pictures are the designers'.
reset role;
select ok(not app.may_place_images(pg_temp.p(1), '{"zones": [{"kind": "image", "file": "a"}]}', null), 'a new picture needs the designs power');
select ok(app.may_place_images(pg_temp.p(1), '{"zones": [{"kind": "image", "file": "a"}]}', '{"zones": [{"kind": "image", "file": "a"}]}'), 'one that was there stays');
select ok(app.may_place_images(pg_temp.p(1), '{"zones": [{"kind": "name"}]}', null), 'the rest is editing');
select ok(public.check_page_file_place(pg_temp.p(2), null) is not null, 'whoever creates sends a file for it');
select ok(public.check_page_file_place(pg_temp.p(3), null) is null, 'whoever only confirms doesn''t');
select * from finish();
rollback;
