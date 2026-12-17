-- pgTAP tests for sessions over several days and the month (P1.01, P1.15, 17 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(9);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
values ('00000000-0000-7000-8000-000000004901', '00000000-0000-0000-0000-000000000000', 'authenticated',
  'authenticated', 'boss49@example.com', '', now(), '{"full_name": "Boss"}');
insert into public.title_holders (person, title)
select '00000000-0000-7000-8000-000000004901', id from public.titles where builtin = 'app_admin';

set local role authenticated;
set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000004901", "role": "authenticated"}';
select isnt(set_config('t.w', public.create_workshop('Robotics Days 49')::text, true), null, 'a draft');

-- 2030-01-06 is a Sunday: the session runs Sunday 09:00 to Tuesday 17:00.
select lives_ok(format($$select public.save_workshop_sessions(%L, 'Hall A',
  '[{"title": "Days", "day": "2030-01-06", "ends_day": "2030-01-08", "starts": "17:00", "ends": "12:00"}]')$$,
  current_setting('t.w')::uuid), 'over several days the end may be before the start');
select is(public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions' -> 0 ->> 'ends_day', '2030-01-08',
  'the last day is kept');
select lives_ok(format($$select public.save_workshop_sessions(%L, 'Hall A', %L::jsonb)$$, current_setting('t.w')::uuid,
  jsonb_build_array((public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions' -> 0)
    || '{"ends_day": "2030-01-06", "starts": "09:00", "ends": "17:00"}')), 'a last day on the first day');
select is(public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions' -> 0 ->> 'ends_day', null,
  'is one day');
select lives_ok(format($$select public.save_workshop_sessions(%L, 'Hall A', %L::jsonb)$$, current_setting('t.w')::uuid,
  jsonb_build_array((public.workshop_editor(current_setting('t.w')::uuid) -> 'sessions' -> 0)
    || '{"ends_day": "2030-01-08"}')), 'over three days again');

reset role;
update public.workshops set published_at = now(), audience = '{"see": {"mode": "anyone"}}', closes = 'date',
  closes_at = now() + interval '30 days' where id = current_setting('t.w')::uuid;
set local role authenticated;
-- The week of Saturday 12 Jan doesn't hold it; the week of 5 Jan does, from Sunday.
select is(jsonb_array_length(public.workshops_week('2030-01-12') -> 'items'), 0, 'not in a later week');
select is(public.workshops_week('2030-01-10') -> 'items' -> 0 ->> 'ends_day', '2030-01-08',
  'in its week, with its last day');
-- January 2030 starts on a Tuesday: the month shows Saturday 29 Dec to Friday 1 Feb.
select is(public.workshops_month('2030-01-20') - 'items' - 'today',
  '{"month": "2030-01-01", "first": "2029-12-29", "last": "2030-02-01"}'::jsonb, 'the weeks of the month');

select * from finish();
rollback;
