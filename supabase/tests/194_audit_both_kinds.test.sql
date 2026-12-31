-- pgTAP tests: a long run of attendance by hand doesn't push a ban out of the audit log.
begin;
create extension if not exists pgtap with schema extensions;
select plan(4);

insert into app.audit_log (at, action, subject, row_id, new) values (now() - interval '9 days', 'insert', 'suspensions', 'ban194', '{"banned": true, "reason": "Old ban 194"}');
insert into app.audit_log (at, action, subject, row_id, new)
select now() - interval '8 days' + n * interval '1 minute', 'insert', 'item_events', 'w' || n, jsonb_build_object('n', 1, 'note', 'Off 194 ' || n) from generate_series(1, 1200) n;
-- Scans at the door aren't shown, and don't use up the places.
insert into app.audit_log (at, action, subject, row_id, new)
select now() - interval '1 day' + n * interval '1 second', 'insert', 'workshop_attendance', gen_random_uuid()::text, '{"how": "scan", "status": "present"}' from generate_series(1, 700) n;

create temp table log194 as select x from jsonb_array_elements(app.audit_json(null)) x;
select is((select count(*)::int from log194 where x ->> 'reason' = 'Old ban 194'), 1, 'the ban is still there');
select is((select count(*)::int from log194 where x ->> 'kind' = 'written_off'), 500, 'with the newest 500 of the others');
select is((select x ->> 'reason' from log194 where x ->> 'kind' = 'written_off' limit 1), 'Off 194 1200', 'the newest first');
select is((select count(*)::int from log194 where x ->> 'kind' like 'marked%'), 0, 'and no scan');
select * from finish();
rollback;
