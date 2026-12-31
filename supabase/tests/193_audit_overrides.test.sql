-- pgTAP tests: attendance by hand, certificates and write-offs in the audit log (vision 17.4).
begin;
create extension if not exists pgtap with schema extensions;
select plan(21);

-- 1 the app admin, 2 and 3 come to a workshop.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-0000000193' || lpad(n::text, 2, '0'))::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '193@example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 3) n;
create function pg_temp.p(n int) returns uuid language sql as $$ select ('00000000-0000-7000-8000-0000000193' || lpad(n::text, 2, '0'))::uuid $$;
create function pg_temp.me(n int) returns void language sql as $$
  select set_config('request.jwt.claims', json_build_object('sub', pg_temp.p(n), 'role', 'authenticated')::text, true) $$;
insert into public.title_holders (person, title, event, lasts) select pg_temp.p(1), t.id, null, 'always' from public.titles t where t.builtin = 'app_admin';
insert into public.workshops (id, name, created_by, published_at) values ('00000000-0000-7000-8000-000000019390', 'Sensors 193', pg_temp.p(1), now());
insert into public.workshop_sessions (id, workshop, position, day, starts, ends) values
  ('00000000-0000-7000-8000-000000019391', '00000000-0000-7000-8000-000000019390', 2, current_date - 1, '14:00', '16:00');
insert into public.workshop_applications (workshop, person, status, answers) values
  ('00000000-0000-7000-8000-000000019390', pg_temp.p(2), 'accepted', '{}'), ('00000000-0000-7000-8000-000000019390', pg_temp.p(3), 'accepted', '{}');
create function pg_temp.newest() returns jsonb language sql as $$ select app.audit_json(null) -> 0 $$;

select pg_temp.me(1);
-- Each is its own moment, as it is when somebody presses.
create function pg_temp.apart() returns void language sql as $$
  alter table app.audit_log disable trigger audit_log_append_only;
  update app.audit_log set at = at - interval '1 minute';
  alter table app.audit_log enable trigger audit_log_append_only $$;

do $$ begin perform public.mark_attendance('00000000-0000-7000-8000-000000019391', array[pg_temp.p(2), pg_temp.p(3)], 'present'); end $$;
select is(pg_temp.newest() ->> 'kind', 'marked_present', 'present by hand is in the log');
select is((pg_temp.newest() ->> 'count')::int, 2, 'two people in one go are one line');
select is(pg_temp.newest() ->> 'person', null, 'which names nobody');
select is(pg_temp.newest() ->> 'place', 'Sensors 193', 'where');
select is((pg_temp.newest() ->> 'session')::int, 2, 'and in which session');
select is(app.audit_json(pg_temp.p(2)) -> 0 ->> 'person', 'Person 2', 'on somebody''s own log it is about them');
do $$ begin perform pg_temp.apart(); perform public.mark_attendance('00000000-0000-7000-8000-000000019391', array[pg_temp.p(2)], 'justified', 'Ill'); end $$;
select is(pg_temp.newest() ->> 'kind', 'marked_justified', 'a justified absence too');
select is(pg_temp.newest() ->> 'person', 'Person 2', 'for one person, by name');
select is((pg_temp.newest() ->> 'was') || ', ' || (pg_temp.newest() ->> 'now') || ', ' || (pg_temp.newest() ->> 'reason'), 'present, justified, Ill', 'from what to what, and why');
do $$ begin perform pg_temp.apart(); perform public.mark_attendance('00000000-0000-7000-8000-000000019391', array[pg_temp.p(2)]); end $$;
select is(pg_temp.newest() ->> 'kind', 'checkin_undone', 'and taking it back');

do $$ begin perform pg_temp.apart(); end $$;
insert into public.certificates (id, code, workshop, person, side, role, auto, name, about, month) values
  ('00000000-0000-7000-8000-000000019395', 'W-2026-9193', '00000000-0000-7000-8000-000000019390', pg_temp.p(3), 'attendee', 'attendee', true, 'Person 3', 'Sensors 193', '2026-12-01');
select is(pg_temp.newest() ->> 'kind', 'checkin_undone', 'a certificate the app makes is nobody''s doing');
do $$ begin perform public.save_certificate('00000000-0000-7000-8000-000000019395', 'Person Three'); end $$;
select is(pg_temp.newest() ->> 'kind', 'certificate_changed', 'a name corrected');
select is((pg_temp.newest() ->> 'was') || ', ' || (pg_temp.newest() ->> 'now'), 'Person 3, Person Three', 'from what to what');
do $$ begin perform pg_temp.apart(); perform public.decide_certificates(array['00000000-0000-7000-8000-000000019395'::uuid], 'confirmed'); end $$;
select is(pg_temp.newest() ->> 'kind', 'certificate_confirmed', 'a certificate confirmed');
do $$ begin perform pg_temp.apart(); perform public.withdraw_certificate('00000000-0000-7000-8000-000000019395', 'Wrong person'); end $$;
select is((pg_temp.newest() ->> 'kind') || ': ' || (pg_temp.newest() ->> 'reason'), 'certificate_withdrawn: Wrong person', 'withdrawn, with why');

select is((select array_agg(x ->> 'kind') from jsonb_array_elements(public.workshop_activity('00000000-0000-7000-8000-000000019390') -> 'entries') x where x ->> 'kind' like 'cert%'),
  array['certificate_withdrawn', 'certificate_confirmed'], 'the workshop''s activity has them too');
do $$ begin perform pg_temp.apart(); end $$;
insert into public.certificates (code, workshop, side, role, name, about, month) values
  ('W-2026-9194', '00000000-0000-7000-8000-000000019390', 'attendee', 'speaker', 'Guest One', 'Sensors 193', '2026-12-01');
select is(public.workshop_activity('00000000-0000-7000-8000-000000019390') #>> '{entries,0,person}', 'Guest One', 'somebody without an account by the name on it');
insert into public.certificates (code, workshop, side, role, name, about, month) values
  ('W-2026-9195', '00000000-0000-7000-8000-000000019390', 'attendee', 'speaker', 'Guest Two', 'Sensors 193', '2026-12-01');
select is((public.workshop_activity('00000000-0000-7000-8000-000000019390') #>> '{entries,0,people}')::int, 2, 'and two are counted');

insert into public.items (id, code, name, total, category) select '00000000-0000-7000-8000-000000019396', 'IT-193', 'Uno board 193', 5, c.id from public.item_categories c limit 1;
do $$ begin perform pg_temp.apart(); perform public.item_write_off('00000000-0000-7000-8000-000000019396', 2, 'Damaged'); end $$;
select is(pg_temp.newest() ->> 'kind', 'written_off', 'a component written off');
select is((pg_temp.newest() ->> 'count') || ' ' || (pg_temp.newest() ->> 'place') || ', ' || (pg_temp.newest() ->> 'reason'), '2 Uno board 193, Damaged', 'how many of what, and why');
insert into public.item_events (item, kind, n, by) values ('00000000-0000-7000-8000-000000019396', 'counted', 3, pg_temp.p(1));
select is(pg_temp.newest() ->> 'kind', 'written_off', 'counting again isn''t in this log');
select * from finish();
rollback;
