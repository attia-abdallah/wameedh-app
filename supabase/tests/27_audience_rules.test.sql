-- pgTAP tests for the audience_rules migration (P0.43 Audience rule editor).
begin;
create extension if not exists pgtap with schema extensions;

select plan(12);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000008' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', name || '@example.com', '', now(), jsonb_build_object('full_name', full_name)
from (values ('01', 'boss', 'Boss'), ('02', 'igee_l2', 'Amina'), ('03', 'igee_l1', 'Yacine'),
             ('04', 'outside', 'Sara'), ('05', 'mentor', 'Karim'), ('06', 'quiet', 'Lina')) as u (n, name, full_name);
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000801', id from public.titles where builtin = 'app_admin';
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000000805', id from public.titles where builtin = 'mentor';
insert into public.title_holders (person, title)
select p::uuid, id from public.titles, (values ('00000000-0000-7000-8000-000000000802'), ('00000000-0000-7000-8000-000000000803')) v (p)
where builtin = 'member';
insert into public.profile_answers (person, question, value)
select p::uuid, q.id, v::jsonb from (values
  ('00000000-0000-7000-8000-000000000802', 'igee_student', 'true'), ('00000000-0000-7000-8000-000000000802', 'level', '"L2"'),
  ('00000000-0000-7000-8000-000000000803', 'igee_student', 'true'), ('00000000-0000-7000-8000-000000000803', 'level', '"L1"'),
  ('00000000-0000-7000-8000-000000000804', 'igee_student', 'false')) a (p, k, v)
join public.profile_questions q on q.key = a.k;

create temp table r (name text primary key, rule jsonb);
insert into r values
  ('igee', '{"see": {"mode": "conditions", "groups": [[{"on": "question", "key": "igee_student", "op": "is", "value": true}]]},
             "apply": {"mode": "same"}}'),
  ('igee_or_mentor', '{"see": {"mode": "conditions", "groups": [
                        [{"on": "question", "key": "igee_student", "op": "is", "value": true}],
                        [{"on": "title", "op": "is", "value": null}]]},
                       "apply": {"mode": "conditions", "groups": [[{"on": "question", "key": "level", "op": "one_of", "value": ["L2", "L3"]}]]}}'),
  ('members', '{"see": {"mode": "anyone"}, "apply": {"mode": "members"}}'),
  ('unfinished', '{"see": {"mode": "conditions", "groups": [[{"on": "question", "key": "igee_student", "op": "is", "value": null}]]}}');
update r set rule = jsonb_set(rule, '{see,groups,1,0,value}', to_jsonb((select id::text from public.titles where builtin = 'mentor')))
where name = 'igee_or_mentor';

select ok(app.audience_can('00000000-0000-7000-8000-000000000802', (select rule from r where name = 'igee'), false), 'an IGEE student sees it');
select ok(not app.audience_can('00000000-0000-7000-8000-000000000804', (select rule from r where name = 'igee'), false), 'someone who answered No doesn''t');
select ok(not app.audience_can('00000000-0000-7000-8000-000000000806', (select rule from r where name = 'igee'), false), 'someone who hasn''t answered doesn''t');
select ok(app.audience_can('00000000-0000-7000-8000-000000000805', (select rule from r where name = 'igee_or_mentor'), false), 'a mentor sees it through "or"');
select ok(app.audience_can('00000000-0000-7000-8000-000000000802', (select rule from r where name = 'igee_or_mentor'), true), 'L2 can apply');
select ok(not app.audience_can('00000000-0000-7000-8000-000000000803', (select rule from r where name = 'igee_or_mentor'), true), 'L1 sees it but can''t apply');
select ok(app.audience_can(null, (select rule from r where name = 'members'), false), 'anyone, even without an account, sees a public one');
select ok(not app.audience_can('00000000-0000-7000-8000-000000000804', (select rule from r where name = 'members'), true), 'only members apply');
select ok(app.audience_can('00000000-0000-7000-8000-000000000806', (select rule from r where name = 'unfinished'), false), 'an unfinished condition is left out');

-- The accounts that answered Yes, counted here where every row can be read.
insert into r values ('expected', to_jsonb((select count(*)::int from public.profiles p where p.closed_at is null
  and exists (select 1 from public.profile_answers a join public.profile_questions q on q.id = a.question
              where a.person = p.id and q.key = 'igee_student' and a.value = 'true'))));
grant select on r to authenticated;
set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000804", "role": "authenticated"}';
select throws_ok($$select public.audience_count('{}')$$, '42501', null, 'a member with no edit power can''t count');

set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000000801", "role": "authenticated"}';
select is((public.audience_count((select rule from r where name = 'igee')) ->> 'see')::int,
  (select (rule #>> '{}')::int from r where name = 'expected'),
  'the count is the accounts that answered Yes');
select ok((public.audience_count((select rule from r where name = 'igee')) -> 'worst' ->> 'failed')::int >= 1,
  'it says how many answered otherwise');
reset role;

select * from finish();
rollback;
