-- pgTAP tests for the foundation migration. Run on GitHub Actions with
-- `supabase test db` against a fresh local database.
begin;
create extension if not exists pgtap with schema extensions;

select plan(4);

select has_function('app', 'uuid_v7', 'app.uuid_v7() exists');

select is(
  substr(app.uuid_v7()::text, 15, 1),
  '7',
  'the version digit is 7'
);

select ok(
  substr(app.uuid_v7()::text, 20, 1) in ('8', '9', 'a', 'b'),
  'the variant is RFC 9562'
);

-- Ids made later sort later (millisecond prefix).
select ok(
  (select a < b from (select app.uuid_v7() as a, pg_sleep(0.002), app.uuid_v7() as b) t),
  'ids sort by time'
);

select * from finish();
rollback;
