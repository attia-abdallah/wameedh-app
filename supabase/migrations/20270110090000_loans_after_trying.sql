-- What abdallah asked for after trying Loans (25 Dec): a loan that started on an earlier day, a
-- take back where something happened to an item, and one corrected later. No loan, line or count
-- changes here.

alter table public.item_events
  -- When it was written down; `at` is when it happened, earlier for a loan entered later.
  add column made timestamptz,
  -- For corrected: the take back it corrects, by its `move`.
  add column corrects uuid,
  drop constraint item_events_kind_check;
update public.item_events set made = at;
alter table public.item_events
  alter column made set not null,
  alter column made set default now(),
  add constraint item_events_kind_check
    check (kind in ('added', 'counted', 'written_off', 'lent', 'back', 'pardoned', 'undone', 'corrected')),
  add constraint item_events_corrects_check check ((kind = 'corrected') = (corrects is not null));
create index item_events_corrects on public.item_events (corrects) where corrects is not null;
comment on table public.item_events is 'An item''s history (P9.02): added, counted again, written off, lent, given back, pardoned, a take back corrected. Never deleted; only an Undo, right after, takes back what it undoes.';

-- P9.04, as before, and `lent_on`: the day it was lent, today when there is none. It is never
-- later than today, and the way back is never before it. How many there are is counted now.
drop function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text);
create function public.loan_lend(move uuid, borrower jsonb, lines jsonb, purpose text, workshop uuid, back_by date, note text, lent_on date default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  what_for text := nullif(btrim(regexp_replace(coalesce(loan_lend.purpose, ''), '\s+', ' ', 'g')), '');
  said text := nullif(btrim(coalesce(loan_lend.note, '')), '');
  today date := (now() at time zone 'Africa/Algiers')::date;
  day date := coalesce(loan_lend.lent_on, today);
  -- The end of an earlier day: after what happened on it.
  happened timestamptz := case when day = today then now() else (day + time '23:59:59') at time zone 'Africa/Algiers' end;
  b public.borrowers;
  l public.loans;
  short jsonb;
begin
  if loan_lend.move is null or char_length(what_for) > 200 or char_length(said) > 500
    or day > today or day < date '2000-01-01' or loan_lend.back_by < day then
    raise exception 'Not a loan' using errcode = '22023';
  end if;
  if loan_lend.workshop is not null and not exists (select 1 from public.workshops w where w.id = loan_lend.workshop) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  perform app.lock_items((select array_agg(x.item) from app.loan_lines(loan_lend.lines) x));
  select x.* into l from public.loans x
   where x.id = (select e.loan from public.item_events e where e.move = loan_lend.move and e.kind = 'lent' and e.by = me limit 1);
  if found then
    return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
  end if;
  select jsonb_agg(jsonb_build_object('item', i.id, 'n', i.total - app.is_out(i.id)) order by x.pos) into short
    from app.loan_lines(loan_lend.lines) x join public.items i on i.id = x.item
   where i.total - app.is_out(i.id) < x.n;
  if short is not null then
    return jsonb_build_object('short', short);
  end if;
  b := app.borrower_row(loan_lend.borrower);
  insert into public.loans (borrower, name, purpose, workshop, back_by, note, lent_by, lent_at)
  values (b.id, left(app.borrower_name(b), 120),
          what_for, loan_lend.workshop, loan_lend.back_by, said, me, happened)
  returning * into l;
  insert into public.loan_items (loan, item, lent, pos)
    select l.id, x.item, x.n, x.pos from app.loan_lines(loan_lend.lines) x order by x.pos;
  insert into public.item_events (item, kind, n, who, note, by, move, loan, at)
    select x.item, 'lent', x.n, l.name, what_for, me, loan_lend.move, l.id, happened from app.loan_lines(loan_lend.lines) x order by x.pos;
  return jsonb_build_object('loan', l.id, 'borrower', b.id);
end;
$$;
comment on function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text, date) is 'P9.04: lends items to one borrower, today or on an earlier day, or says how many there are.';
revoke all on function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text, date) from public, anon;
grant execute on function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text, date) to authenticated;

-- What happened to each item of a take back, once each: { "item", "n": how many came back,
-- "broken": how many of those are broken, "gone": how many won't come back, "why" }.
create function app.back_lines(lines jsonb)
returns table (item uuid, n integer, broken integer, gone integer, why text, pos integer)
language plpgsql
immutable
set search_path = ''
as $$
begin
  if jsonb_typeof(lines) is distinct from 'array' or jsonb_array_length(lines) not between 1 and 100 then
    raise exception 'Which items?' using errcode = '22023';
  end if;
  return query
    select (l.x ->> 'item')::uuid, coalesce((l.x ->> 'n')::integer, 0), coalesce((l.x ->> 'broken')::integer, 0),
           coalesce((l.x ->> 'gone')::integer, 0), nullif(btrim(l.x ->> 'why'), ''), l.at::integer
      from jsonb_array_elements(lines) with ordinality l (x, at);
  if exists (select 1 from jsonb_array_elements(lines) l
              cross join lateral (select coalesce((l ->> 'n')::integer, 0) as n, coalesce((l ->> 'broken')::integer, 0) as broken,
                                         coalesce((l ->> 'gone')::integer, 0) as gone) c
              where l ->> 'item' is null or c.n not between 0 and 1000000 or c.gone not between 0 and 1000000
                 or c.broken not between 0 and c.n or c.n + c.gone = 0 or char_length(btrim(l ->> 'why')) > 200)
    or (select count(distinct l ->> 'item') from jsonb_array_elements(lines) l) <> jsonb_array_length(lines) then
    raise exception 'Each item once, one at least' using errcode = '22023';
  end if;
end;
$$;
revoke all on function app.back_lines(jsonb) from public, anon, authenticated;

-- What leaves the borrower, in one go: back in the cabinet, broken (back, then out of the
-- stock) or pardoned (out of the stock). `why` goes with what happened to the item, else with
-- its take back; an item without one has the note.
drop function app.loan_ends(uuid, uuid, uuid, jsonb, text, text);
create function app.loan_ends(me uuid, move uuid, loan uuid, lines jsonb, note text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  said text := nullif(btrim(coalesce(loan_ends.note, '')), '');
  l public.loans;
  called text;
  short jsonb;
begin
  if loan_ends.move is null or char_length(said) > 200 then
    raise exception 'Not saved' using errcode = '22023';
  end if;
  select * into l from public.loans x where x.id = loan_ends.loan;
  if not found then
    raise exception 'No such loan' using errcode = 'P0002';
  end if;
  perform app.lock_items((select array_agg(x.item) from app.back_lines(loan_ends.lines) x));
  if exists (select 1 from public.item_events e
              where e.move = loan_ends.move and e.loan = l.id and e.kind in ('back', 'pardoned') and e.by = me) then
    return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
  end if;
  -- An Undo may have taken the whole loan back before the lock was had.
  if not exists (select 1 from public.loans x where x.id = l.id) then
    raise exception 'No such loan' using errcode = 'P0002';
  end if;
  select jsonb_agg(jsonb_build_object('item', x.item, 'n', coalesce(li.lent - li.back, 0)) order by x.pos) into short
    from app.back_lines(loan_ends.lines) x
    left join public.loan_items li on li.loan = l.id and li.item = x.item
   where coalesce(li.lent - li.back, 0) < x.n + x.gone;
  if short is not null then
    return jsonb_build_object('short', short);
  end if;
  update public.loan_items li set back = li.back + x.n + x.gone
    from app.back_lines(loan_ends.lines) x where li.loan = l.id and li.item = x.item;
  update public.items i set total = i.total - x.broken - x.gone
    from app.back_lines(loan_ends.lines) x where i.id = x.item and x.broken + x.gone > 0;
  select left(app.borrower_name(b), 120) into called from public.borrowers b where b.id = l.borrower;
  insert into public.item_events (item, kind, n, who, note, by, move, loan)
    select x.item, k.kind, k.n, called, k.note, me, loan_ends.move, l.id
      from app.back_lines(loan_ends.lines) x
     cross join lateral (values
       ('back', x.n, case when x.broken + x.gone = 0 then coalesce(x.why, said) else said end),
       ('written_off', x.broken, coalesce(x.why, said)),
       ('pardoned', x.gone, coalesce(x.why, said))) k (kind, n, note)
     where k.n > 0 order by x.pos;
  return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
end;
$$;
revoke all on function app.loan_ends(uuid, uuid, uuid, jsonb, text) from public, anon, authenticated;

-- P9.05: all of it or a part, with what happened to each item (app.back_lines). Answers
-- { "loan", "borrower" }, or { "short": [{ "item", "n" }] } when the borrower has fewer than
-- that left. Errors: 42501 (also when something is pardoned without that power), P0002, 22023.
create or replace function public.loan_take_back(move uuid, loan uuid, lines jsonb, note text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
begin
  if exists (select 1 from app.back_lines(loan_take_back.lines) x where x.gone > 0) then
    perform app.pardons();
  end if;
  return app.loan_ends(me, loan_take_back.move, loan_take_back.loan, loan_take_back.lines, loan_take_back.note);
end;
$$;

create or replace function public.loan_pardon(move uuid, loan uuid, lines jsonb, note text)
returns jsonb
language sql
volatile
security definer
set search_path = ''
as $$
  select app.loan_ends(app.pardons(), loan_pardon.move, loan_pardon.loan,
    (select jsonb_agg(jsonb_build_object('item', x.item, 'gone', x.n) order by x.pos) from app.loan_lines(loan_pardon.lines) x), loan_pardon.note);
$$;

-- P9.06: of what a take back marked, how many still count (`now`) and how many of those can go
-- back to the loan (`can`): never the ones written off with it, nor more than the cabinet has.
create function app.back_counts(back uuid)
returns table (item uuid, now integer, can integer)
language sql
stable
security definer
set search_path = ''
as $$
  select x.item, x.now, case when i.removed_at is null
           then greatest(0, least(x.now - x.broken, li.back, i.total - (select coalesce(sum(o.lent - o.back), 0) from public.loan_items o where o.item = i.id)))::integer
           else 0 end
    from (select e.item, (array_agg(e.loan))[1] as loan,
                 (coalesce(sum(e.n) filter (where e.kind = 'back'), 0) - coalesce(sum(e.n) filter (where e.kind = 'corrected'), 0))::integer as now,
                 coalesce(sum(e.n) filter (where e.kind = 'written_off'), 0) as broken
            from public.item_events e
           where (e.move = back_counts.back and e.kind in ('back', 'written_off')) or e.corrects = back_counts.back
           group by e.item having bool_or(e.kind = 'back')) x
    join public.items i on i.id = x.item
    join public.loan_items li on li.loan = x.loan and li.item = x.item;
$$;
revoke all on function app.back_counts(uuid) from public, anon, authenticated;

-- P9.06: fewer came back than was marked. `back` is the `move` of that take back, and each
-- line says how many really came back: [{ "item", "n" }], 0 to what counts now. The others are
-- the borrower's again, on the same loan, open or over. The first line of the history stays.
-- Answers { "loan", "borrower" }, or { "short": [{ "item", "n" }] } with how many can be
-- corrected when there are fewer. Errors: 42501, P0002, 22023.
create function public.loan_correct(move uuid, back uuid, lines jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  l public.loans;
  short jsonb;
begin
  if loan_correct.move is null or loan_correct.move = loan_correct.back
    or jsonb_typeof(loan_correct.lines) is distinct from 'array' or jsonb_array_length(loan_correct.lines) not between 1 and 100
    or exists (select 1 from jsonb_array_elements(loan_correct.lines) x where x ->> 'item' is null or x ->> 'n' is null or (x ->> 'n')::integer < 0)
    or (select count(distinct x ->> 'item') from jsonb_array_elements(loan_correct.lines) x) <> jsonb_array_length(loan_correct.lines) then
    raise exception 'Not a correction' using errcode = '22023';
  end if;
  -- In the order app.lock_items has. An item that left the inventory is no error here: none of it can be corrected.
  perform 1 from public.items i
   where i.id in (select (x ->> 'item')::uuid from jsonb_array_elements(loan_correct.lines) x) order by i.id for update;
  select x.* into l from public.loans x
   where x.id = (select e.loan from public.item_events e where e.move = loan_correct.back and e.kind = 'back' limit 1);
  if not found then
    raise exception 'No such take back' using errcode = 'P0002';
  end if;
  if exists (select 1 from public.item_events e where e.move = loan_correct.move and e.kind = 'corrected' and e.by = me) then
    return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
  end if;
  if exists (select 1 from jsonb_array_elements(loan_correct.lines) x
              left join app.back_counts(loan_correct.back) c on c.item = (x ->> 'item')::uuid
             where c.item is null or (x ->> 'n')::integer >= c.now) then
    raise exception 'Fewer than were marked' using errcode = '22023';
  end if;
  select jsonb_agg(jsonb_build_object('item', c.item, 'n', c.can)) into short
    from jsonb_array_elements(loan_correct.lines) x join app.back_counts(loan_correct.back) c on c.item = (x ->> 'item')::uuid
   where c.now - (x ->> 'n')::integer > c.can;
  if short is not null then
    return jsonb_build_object('short', short);
  end if;
  with less as (
    select c.item, c.now - (x ->> 'n')::integer as n
      from jsonb_array_elements(loan_correct.lines) x join app.back_counts(loan_correct.back) c on c.item = (x ->> 'item')::uuid),
  gone as (
    update public.loan_items li set back = li.back - less.n from less where li.loan = l.id and li.item = less.item)
  insert into public.item_events (item, kind, n, who, by, move, loan, corrects)
    select less.item, 'corrected', less.n, (select left(app.borrower_name(b), 120) from public.borrowers b where b.id = l.borrower),
           me, loan_correct.move, l.id, loan_correct.back from less;
  return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
end;
$$;
comment on function public.loan_correct(uuid, uuid, jsonb) is 'P9.06: lowers how many a take back marked.';
revoke all on function public.loan_correct(uuid, uuid, jsonb) from public, anon;
grant execute on function public.loan_correct(uuid, uuid, jsonb) to authenticated;

-- Undo, for who did it, within two minutes: as if it never was, all that one press did.
-- Errors: 42501, P0002 (nothing to undo any more), 22023 (something happened to it since).
create or replace function public.loan_undo(move uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.sees_inventory();
  kinds text[];
  of_loan uuid;
  b uuid;
begin
  perform app.lock_items((select array_agg(distinct e.item) from public.item_events e
                           where e.move = loan_undo.move and e.by = me and e.loan is not null
                             and e.made > now() - interval '2 minutes' having count(*) > 0));
  select array_agg(distinct e.kind), (array_agg(e.loan))[1] into kinds, of_loan from public.item_events e
   where e.move = loan_undo.move and e.by = me and e.loan is not null and e.made > now() - interval '2 minutes';
  if kinds is null then
    raise exception 'Nothing to undo' using errcode = 'P0002';
  end if;
  if 'pardoned' = any (kinds) then
    perform app.pardons();
  end if;
  if kinds <> array['pardoned'] then
    perform app.needs_inventory();
  end if;
  if 'lent' = any (kinds) then
    -- Nobody lends to them meanwhile.
    perform pg_advisory_xact_lock(hashtext('wameedh.borrowers'));
    if exists (select 1 from public.loan_items li where li.loan = of_loan and li.back > 0)
      or exists (select 1 from public.item_events e where e.loan = of_loan and e.move <> loan_undo.move) then
      raise exception 'Some came back already' using errcode = '22023';
    end if;
    delete from public.item_events e where e.move = loan_undo.move;
    delete from public.loans l where l.id = of_loan returning l.borrower into b;
    -- Someone written down for this loan alone isn't kept, nor their number.
    delete from public.borrowers x where x.id = b and not exists (select 1 from public.loans l where l.borrower = b);
    return;
  end if;
  if exists (select 1 from public.item_events e where e.corrects = loan_undo.move) then
    raise exception 'It was corrected since' using errcode = '22023';
  end if;
  -- What came back whole has to be in the cabinet still; what was corrected, still out.
  if exists (
    select 1 from public.item_events e
      join public.items i on i.id = e.item
      join public.loan_items li on li.loan = of_loan and li.item = e.item
     where e.move = loan_undo.move
     group by i.id, i.total, li.id, li.lent, li.back
    having i.total - app.is_out(i.id) < sum(case e.kind when 'back' then e.n when 'written_off' then -e.n else 0 end)
        or li.lent - li.back < sum(case when e.kind = 'corrected' then e.n else 0 end)) then
    raise exception 'They are not there any more' using errcode = '22023';
  end if;
  update public.items i set total = i.total + x.n
    from (select e.item, sum(e.n)::integer as n from public.item_events e
           where e.move = loan_undo.move and e.kind in ('pardoned', 'written_off') group by e.item) x where i.id = x.item;
  update public.loan_items li set back = li.back - x.n
    from (select e.item, sum(case e.kind when 'corrected' then -e.n when 'written_off' then 0 else e.n end)::integer as n
            from public.item_events e where e.move = loan_undo.move group by e.item) x
   where li.loan = of_loan and li.item = x.item;
  delete from public.item_events e where e.move = loan_undo.move;
end;
$$;

-- P9.06 History, the latest first; on one day, the last written first. Each item says whether it
-- can be opened (`removed`: it isn't in the inventory any more). A take back has its `move`, and
-- how many of each count now and can be corrected; a correction, the day `of` what it corrects.
create or replace function public.loans_history()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.sees_inventory();
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'kind', m.kind, 'on', (m.at at time zone 'Africa/Algiers')::date, 'items', m.items,
        'move', case when m.kind = 'back' and m.loan is not null then m.move end,
        'of', (select (max(c.at) at time zone 'Africa/Algiers')::date from public.item_events c where c.move = m.corrects),
        'borrower', l.borrower, 'who', coalesce(app.borrower_name(b), m.who),
        'note', case when m.kind = 'lent' then l.note else m.note end, 'by', by.full_name))
        order by m.at desc, m.made desc, m.move desc, m.kind, m.note nulls first)
      from (select e.move, e.kind, e.note, max(e.at) as at, max(e.made) as made, (array_agg(e.loan))[1] as loan, (array_agg(e.by))[1] as by,
                   (array_agg(e.corrects))[1] as corrects, min(e.who) as who,
                   jsonb_agg(jsonb_strip_nulls(jsonb_build_object('item', i.id, 'name', i.name, 'n', e.n,
                     'removed', case when i.removed_at is not null then true end, 'now', c.now, 'can', c.can)) order by li.pos, e.id) as items
              from public.item_events e
              join public.items i on i.id = e.item
              left join public.loan_items li on li.loan = e.loan and li.item = e.item
              left join lateral (select x.now, x.can from app.back_counts(e.move) x where x.item = e.item) c on e.kind = 'back'
             where e.kind in ('lent', 'back', 'pardoned', 'written_off', 'corrected')
             group by e.move, e.kind, e.note) m
      left join public.loans l on l.id = m.loan
      left join public.borrowers b on b.id = l.borrower
      left join public.profiles by on by.id = m.by), '[]'::jsonb);
end;
$$;

-- P9.07, as before: what came back is what still counts after a correction, and what came back
-- broken says so.
create or replace function public.borrower_page(borrower uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  b public.borrowers;
begin
  perform app.sees_inventory();
  select * into b from public.borrowers x where x.id = borrower_page.borrower;
  if not found then
    raise exception 'No such borrower' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', b.id, 'name', app.borrower_name(b), 'account', b.person is not null,
    'grouped', b.grouped, 'fixed', b.source is not null,
    'members', case when b.grouped then app.group_members(b) end,
    'teams', (select jsonb_agg(app.borrower_name(g) order by app.borrower_name(g)) from app.groups_of(b.person) g
               where exists (select 1 from public.loans l join public.loan_items li on li.loan = l.id
                              where l.borrower = g.id and li.back < li.lent)),
    'phone', case when b.person is null then b.phone end,
    'level', app.answer_of(b.person, 'level'), 'group', app.answer_of(b.person, 'group'),
    'loans', coalesce((
      select jsonb_agg(app.loan_card(l) order by l.lent_at, l.id) from public.loans l
       where l.borrower = b.id and exists (select 1 from public.loan_items li where li.loan = l.id and li.back < li.lent)), '[]'::jsonb),
    'closed', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', l.id, 'purpose', l.purpose,
               'since', (l.lent_at at time zone 'Africa/Algiers')::date))) from public.loans l
       where l.borrower = b.id and not exists (select 1 from public.loan_items li where li.loan = l.id and li.back < li.lent)), '[]'::jsonb),
    'back', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('loan', m.loan, 'kind', m.kind, 'note', m.note, 'items', m.items,
               'on', (m.at at time zone 'Africa/Algiers')::date)) order by m.at desc, m.made desc, m.move desc, m.kind, m.note nulls first)
        from (select e.move, e.loan, e.kind, e.note, max(e.at) as at, max(e.made) as made,
                     jsonb_agg(jsonb_strip_nulls(jsonb_build_object('item', i.id, 'name', i.name, 'n', c.n,
                       'removed', case when i.removed_at is not null then true end)) order by li.pos, e.id) as items
                from public.item_events e
                join public.items i on i.id = e.item
                join public.loans l on l.id = e.loan
                left join public.loan_items li on li.loan = e.loan and li.item = e.item
                cross join lateral (select e.n - case when e.kind = 'back' then coalesce((
                    select sum(x.n) from public.item_events x where x.corrects = e.move and x.item = e.item), 0) else 0 end as n) c
               where l.borrower = b.id and e.kind in ('back', 'pardoned', 'written_off') and c.n > 0
               group by e.move, e.loan, e.kind, e.note) m), '[]'::jsonb)));
end;
$$;

-- P9.02, as before, with corrections: the day `of` the take back they correct.
create or replace function public.item_history(item uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.sees_inventory();
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'kind', e.kind, 'n', e.n, 'was', e.was, 'who', e.who, 'note', e.note, 'by', p.full_name, 'file', e.file,
        'of', (select (max(c.at) at time zone 'Africa/Algiers')::date from public.item_events c where c.move = e.corrects),
        'on', (e.at at time zone 'Africa/Algiers')::date)) order by e.at desc, e.made desc, e.id desc)
      from public.item_events e
      left join public.profiles p on p.id = e.by
     where e.item = item_history.item), '[]'::jsonb);
end;
$$;
