-- pgTAP tests for the Person page's Log tab, notes on log entries (R17) and the posts switch.
begin;
create extension if not exists pgtap with schema extensions;

select plan(11);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000036' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'admin', 'Club Admin'), ('02', 'amina', 'Amina Belkacem'), ('03', 'rania', 'Rania Saidi'),
             ('04', 'sami', 'Sami Account')) as u (n, name, full_name);
insert into public.title_holders (person, title, event, lasts)
select '00000000-0000-7000-8000-000000003601', t.id, null, 'always' from public.titles t where t.builtin = 'app_admin';
insert into public.person_powers (person, power, can_view, can_edit)
values ('00000000-0000-7000-8000-000000003601', 'audit_log', true, false),
       ('00000000-0000-7000-8000-000000003603', 'pictures', true, true),
       ('00000000-0000-7000-8000-000000003603', 'audit_log', true, false);

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003604", "role": "authenticated"}';
select throws_ok($$select public.person_log('00000000-0000-7000-8000-000000003602')$$, '42501', null,
  'a person''s log needs the audit log power');
select throws_ok($$select public.set_no_posts('00000000-0000-7000-8000-000000003602', true, 'x')$$, '42501', null,
  'the posts switch needs the people or pictures power');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003603", "role": "authenticated"}';
select throws_ok($$select public.set_no_posts('00000000-0000-7000-8000-000000003602', true, ' ')$$, '22023', null,
  'switching it on says why');
select public.set_no_posts('00000000-0000-7000-8000-000000003602', true, 'Told the media team during session 2');
select is(public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'kind', 'posts_on',
  'the media team switches it on, and the log has it');
select is(public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'reason', 'Told the media team during session 2',
  'with the reason');
select throws_ok($$select public.set_log_note((public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'id')::bigint, 'x')$$,
  '42501', null, 'only the app admin writes notes');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003601", "role": "authenticated"}';
select public.set_log_note((public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'id')::bigint, 'She agreed');
select is(public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'note', 'She agreed', 'the app admin reads the note');
select is(jsonb_array_length(public.person_log('00000000-0000-7000-8000-000000003604')), 0, 'other people''s entries stay out');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003603", "role": "authenticated"}';
select is(public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'note', null, 'nobody else reads it');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000003603", "role": "authenticated"}';
select public.set_no_posts('00000000-0000-7000-8000-000000003602', false, null);
select is(public.person_log('00000000-0000-7000-8000-000000003602') -> 0 ->> 'kind', 'posts_off', 'switching it off is logged too');

reset role;
select is((select reason from public.admin_answers a join public.admin_fields f on f.id = a.field
           where a.person = '00000000-0000-7000-8000-000000003602' and f.key = 'no_posts'), null,
  'off clears the reason');

select * from finish();
rollback;
