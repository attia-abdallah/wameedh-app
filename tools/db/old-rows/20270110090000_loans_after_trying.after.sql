begin;
create extension if not exists pgtap with schema extensions;
select plan(8);
select is((select loans from public.before_121), 25::bigint, 'twenty-five loans before');
select is((select lines from public.before_121), 122::bigint, 'and 122 lines');
select is(
  (select row(count(*), md5(string_agg(l::text, '|' order by l.id))) from public.loans l),
  (select row(loans, rows) from public.before_121), 'every loan is as it was');
select is(
  (select row(count(*), sum(lent), sum(back), md5(string_agg(li::text, '|' order by li.id))) from public.loan_items li),
  (select row(lines, lent, back, line_rows) from public.before_121), 'every line and count too');
select is((select sum(total) from public.items), (select total from public.before_121), 'nothing left the stock');
select is((select md5(string_agg(concat_ws('/', e.id, e.item, e.kind, e.n, e.who, e.note, e.at, e.move, e.loan), '|' order by e.id)) from public.item_events e),
  (select events from public.before_121), 'nor the history');
select is((select count(*)::int from public.item_events where made <> at or corrects is not null), 0, 'written down when it happened');
set local role authenticated;
select set_config('request.jwt.claims', '{"sub": "00000000-0000-7000-8000-000000012101", "role": "authenticated"}', true);
select ok((select public.loan_correct('00000000-0000-7000-8000-000000012199', (h ->> 'move')::uuid, jsonb_build_array(jsonb_build_object('item', h -> 'items' -> 0 -> 'item', 'n', 0)))
  from jsonb_array_elements(public.loans_history()) h where h ->> 'kind' = 'back' limit 1) ? 'loan', 'an old take back can be corrected');
select * from finish();
rollback;
