-- pgTAP tests: the kinds a field of somebody's own can have, on a paper, a contact and an item.
begin;
create extension if not exists pgtap with schema extensions;
select plan(24);

select is(app.own_field('{"value": "x"}'), '{}'::jsonb, 'a field without a kind is text, as before');
select is(app.own_field('{"kind": "number", "value": "3,5"}'), '{"kind": "number"}'::jsonb, 'a number');
select is(app.own_field('{"kind": "number", "value": "-12.5"}'), '{"kind": "number"}'::jsonb, 'under zero too');
select throws_ok($$ select app.own_field('{"kind": "number", "value": "five"}') $$, '22023', null, 'a word is not a number');
select is(app.own_field('{"kind": "date", "value": "2027-01-12"}'), '{"kind": "date"}'::jsonb, 'a day');
select throws_ok($$ select app.own_field('{"kind": "date", "value": "2027-02-30"}') $$, '22023', null, 'one that is in the calendar');
select throws_ok($$ select app.own_field('{"kind": "date", "value": "tomorrow"}') $$, '22023', null, 'and written as one');
select is(app.own_field('{"kind": "yesno", "value": "no"}'), '{"kind": "yesno"}'::jsonb, 'yes or no');
select throws_ok($$ select app.own_field('{"kind": "yesno", "value": "maybe"}') $$, '22023', null, 'nothing between');
select is(app.own_field('{"kind": "choice", "value": "Good", "choices": ["New", " Good ", "", "New"]}'),
  '{"kind": "choice", "choices": ["New", "Good"]}'::jsonb, 'a choice keeps what could be chosen, each once, in order');
select throws_ok($$ select app.own_field('{"kind": "choice", "value": "Old", "choices": ["New"]}') $$, '22023', null, 'the answer is one of them');
select is(app.own_field('{"kind": "choice", "choices": ["New"]}'), '{"kind": "choice", "choices": ["New"]}'::jsonb, 'it can wait for its answer');
select throws_ok($$ select app.own_field('{"kind": "choice", "choices": "New"}') $$, '22023', null, 'choices are a list');
select throws_ok($$ select app.own_field(jsonb_build_object('kind', 'choice', 'choices', (select jsonb_agg('c' || n) from generate_series(1, 31) n))) $$,
  '22023', null, 'of at most 30');
select throws_ok($$ select app.own_field('{"kind": "picture", "value": "x"}') $$, '22023', null, 'no other kind');
select ok(not has_function_privilege('authenticated', 'app.own_field(jsonb)', 'execute'), 'only the database uses it');

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000011801', '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated',
  'all118@example.com', '', now(), '{"full_name": "all118"}');
insert into public.person_powers (person, power, can_view, can_edit)
select '00000000-0000-7000-8000-000000011801', p, true, true from unnest(array['archive', 'inventory']) p;
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000011801', t.id from public.titles t where t.builtin = 'president';
create function pg_temp.parts() returns jsonb language sql as
$$ select '[{"kind": "choice", "label": "State", "value": "Good", "choices": ["New", "Good"]}, {"kind": "yesno", "label": "Signed", "value": "yes"},
            {"kind": "text", "label": "Said", "value": "Hello"}, {"kind": "number", "label": "Empty", "value": " "}]'::jsonb $$;

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000011801", "role": "authenticated"}';
select lives_ok($$ select public.save_paper(jsonb_build_object('title', 'Paper 118', 'parts', pg_temp.parts())) $$, 'a paper is saved with them');
select throws_ok($$ select public.save_paper('{"title": "Bad 118", "parts": [{"kind": "number", "label": "V", "value": "five"}]}') $$, '22023', null,
  'not with a wrong one');
select lives_ok($$ select public.item_save(null, 'Item 118', null, null, 1, null,
  '[{"name": "Voltage", "kind": "number", "value": "5"}, {"name": "State", "kind": "choice", "value": "Good", "choices": ["New", "Good"]}, {"name": "Bought", "value": "Algiers"}]') $$,
  'an item is saved with them');
select throws_ok($$ select public.item_save(null, 'Bad 118', null, null, 1, null, '[{"name": "V", "kind": "yesno", "value": "5"}]') $$, '22023', null,
  'not with a wrong one either');
select lives_ok($$ select public.save_contact(jsonb_build_object('kind', 'person', 'name', 'Samir 118', 'parts', pg_temp.parts(),
  'groups', (select coalesce(jsonb_agg(g), '[]') from (select x ->> 'id' as g from jsonb_array_elements(public.contacts_book() -> 'groups') x
              where (x ->> 'write')::boolean limit 1) y))) $$, 'a contact is saved with them');
reset role;
select is((select p.parts from public.papers p where p.title = 'Paper 118'),
  '[{"kind": "choice", "label": "State", "value": "Good", "choices": ["New", "Good"]}, {"kind": "yesno", "label": "Signed", "value": "yes"},
    {"kind": "text", "label": "Said", "value": "Hello"}]'::jsonb, 'the paper has what says something, with its choices');
select is((select i.fields from public.items i where i.name = 'Item 118'),
  '[{"name": "Voltage", "kind": "number", "value": "5"}, {"name": "State", "kind": "choice", "value": "Good", "choices": ["New", "Good"]},
    {"name": "Bought", "value": "Algiers"}]'::jsonb, 'the item too, its text as before');
select is((select c.parts from public.contact_entries c where c.name = 'Samir 118'), (select p.parts from public.papers p where p.title = 'Paper 118'),
  'and the contact');

select * from finish();
rollback;
