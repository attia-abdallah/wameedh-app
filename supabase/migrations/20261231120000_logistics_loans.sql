-- P9.04 to P9.07 and P9.09, Loans: lending, taking back, pardoning (R141, R143), who has what,
-- what a borrower holds and gave back, and what someone holds themselves.
--
-- How many are out only changes under a lock on the item's row, taken in the order of the
-- items' ids: item_save, item_write_off and item_remove count what is lent under the same one.

-- Whoever borrows: an account, or someone without one, until it is linked to theirs. A phone
-- number is only for the inventory power, so this table stays out of the audit log.
create table public.borrowers (
  id uuid primary key default app.uuid_v7(),
  person uuid unique references public.profiles (id) on delete set null,
  name text not null check (btrim(name) <> '' and char_length(name) <= 120),
  phone text check (btrim(phone) <> '' and char_length(phone) <= 40),
  created_at timestamptz not null default now()
);
comment on table public.borrowers is 'Who borrows from the club: an account, or a name and phone until there is one (P9.04).';
alter table public.borrowers enable row level security;
-- No policies: the functions below read it for the inventory power.
revoke all on public.borrowers from anon, authenticated, service_role;

alter table public.loans
  add column borrower uuid references public.borrowers (id) on delete restrict,
  -- The workshop it is for (R116); `purpose` keeps its name.
  add column workshop uuid references public.workshops (id) on delete set null,
  add column note text check (btrim(note) <> '' and char_length(note) <= 500);
insert into public.borrowers (person, name)
  select distinct on (l.person) l.person, l.name from public.loans l where l.person is not null order by l.person, l.lent_at desc;
insert into public.borrowers (name, phone)
  select distinct l.name, nullif(btrim(l.phone), '') from public.loans l where l.person is null;
update public.loans l set borrower = b.id from public.borrowers b
 where case when l.person is not null then b.person = l.person
            else b.person is null and b.name = l.name and b.phone is not distinct from nullif(btrim(l.phone), '') end;
alter table public.loans alter column borrower set not null, drop column person, drop column phone;
create index loans_borrower on public.loans (borrower);
create index loans_workshop on public.loans (workshop);
create index loans_lent_by on public.loans (lent_by);

-- In the order they were picked.
alter table public.loan_items add column pos smallint not null default 0;

alter table public.item_events
  -- What was done at once, in one press: one row of the history.
  add column move uuid not null default app.uuid_v7(),
  add column loan uuid references public.loans (id) on delete restrict;
create index item_events_move on public.item_events (move);
create index item_events_loan on public.item_events (loan);
comment on table public.item_events is 'An item''s history (P9.02): added, counted again, written off, lent, given back, pardoned. Never deleted; only an Undo, right after, takes back what it undoes.';

-- Its items are locked in the same order as a loan's.
create or replace function public.item_category_merge(category uuid, into_category uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.needs_inventory();
  if category = into_category then
    raise exception 'Into another one' using errcode = '22023';
  end if;
  perform 1 from public.item_categories c where c.id in (category, into_category) order by c.id for update;
  if (select count(*) from public.item_categories c where c.id in (category, into_category)) <> 2 then
    raise exception 'No such category' using errcode = 'P0002';
  end if;
  perform 1 from public.items i where i.category = item_category_merge.category order by i.id for update;
  update public.items i set category = into_category where i.category = item_category_merge.category;
  delete from public.item_categories c where c.id = item_category_merge.category;
end;
$$;

create function app.sees_inventory()
returns uuid
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not (coalesce(app.holds(me, 'inventory', false, null), false) or coalesce(app.holds(me, 'inventory', true, null), false)) then
    raise exception 'The inventory power is needed' using errcode = '42501';
  end if;
  return me;
end;
$$;
comment on function app.sees_inventory() is 'Who asks, when they may see the inventory; else 42501.';
revoke all on function app.sees_inventory() from public, anon, authenticated;

-- [{ "item": id, "n": 2 }], each item once, in the order they were picked.
create function app.loan_lines(lines jsonb)
returns table (item uuid, n integer, pos integer)
language plpgsql
immutable
set search_path = ''
as $$
begin
  if jsonb_typeof(lines) is distinct from 'array' or jsonb_array_length(lines) not between 1 and 100 then
    raise exception 'Which items?' using errcode = '22023';
  end if;
  return query select (l.x ->> 'item')::uuid, (l.x ->> 'n')::integer, l.at::integer
                 from jsonb_array_elements(lines) with ordinality l (x, at);
  if exists (select 1 from jsonb_array_elements(lines) l
              where l ->> 'item' is null or l ->> 'n' is null or (l ->> 'n')::integer not between 1 and 1000000)
    or (select count(distinct l ->> 'item') from jsonb_array_elements(lines) l) <> jsonb_array_length(lines) then
    raise exception 'Each item once, one at least' using errcode = '22023';
  end if;
end;
$$;
revoke all on function app.loan_lines(jsonb) from public, anon, authenticated;

-- Locks these items until the end of the transaction, always in the same order.
-- Errors: P0002 when one isn't in the inventory.
create function app.lock_items(ids uuid[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform 1 from public.items i where i.id = any (ids) order by i.id for update;
  if (select count(*) from public.items i where i.id = any (ids) and i.removed_at is null) <> cardinality(ids) then
    raise exception 'No such item' using errcode = 'P0002';
  end if;
end;
$$;
comment on function app.lock_items(uuid[]) is 'Before changing how many are out: no two can count at once.';
revoke all on function app.lock_items(uuid[]) from public, anon, authenticated;

create function app.is_out(item uuid)
returns integer
language sql
volatile
security definer
set search_path = ''
as $$
  select coalesce(sum(li.lent - li.back), 0)::integer from public.loan_items li where li.item = is_out.item;
$$;
revoke all on function app.is_out(uuid) from public, anon, authenticated;

-- The borrower's row: { "borrower": id }, { "person": id } or { "name", "phone" }.
-- Errors: P0002 (nobody), 22023.
create function app.borrower_row(who jsonb)
returns public.borrowers
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  b public.borrowers;
  p public.profiles;
  called text := btrim(regexp_replace(coalesce(who ->> 'name', ''), '\s+', ' ', 'g'));
  number text := nullif(btrim(coalesce(who ->> 'phone', '')), '');
begin
  -- One at a time, so nobody gets two rows, or is linked meanwhile.
  perform pg_advisory_xact_lock(hashtext('wameedh.borrowers'));
  if who ->> 'borrower' is not null then
    select * into b from public.borrowers x where x.id = (who ->> 'borrower')::uuid;
  elsif who ->> 'person' is not null then
    select * into p from public.profiles x where x.id = (who ->> 'person')::uuid and x.closed_at is null;
    if found then
      select * into b from public.borrowers x where x.person = p.id;
      if b.id is null then
        insert into public.borrowers (person, name)
        values (p.id, coalesce(nullif(left(btrim(p.full_name), 120), ''), p.username, 'Member')) returning * into b;
      end if;
    end if;
  else
    if called = '' or char_length(called) > 120 or char_length(number) > 40 then
      raise exception 'Who is it?' using errcode = '22023';
    end if;
    -- The same name and number is the same person.
    select * into b from public.borrowers x
     where x.person is null and app.plain(x.name) = app.plain(called)
       and regexp_replace(coalesce(x.phone, ''), '[^0-9]', '', 'g') = regexp_replace(coalesce(number, ''), '[^0-9]', '', 'g')
     order by x.id limit 1;
    if b.id is null then
      insert into public.borrowers (name, phone) values (called, number) returning * into b;
    end if;
  end if;
  if b.id is null then
    raise exception 'Nobody is there' using errcode = 'P0002';
  end if;
  return b;
end;
$$;
revoke all on function app.borrower_row(jsonb) from public, anon, authenticated;

-- P9.04. `move` is made by the app for each try: an answer lost on the way is asked for again
-- without lending twice, and Undo names it. Answers { "loan", "borrower" }, or
-- { "short": [{ "item", "n" }] } with how many are in the cabinet when there are fewer.
-- Errors: 42501, P0002 (an item, the borrower or the workshop is gone), 22023.
create function public.loan_lend(move uuid, borrower jsonb, lines jsonb, purpose text, workshop uuid, back_by date, note text)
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
  b public.borrowers;
  l public.loans;
  short jsonb;
begin
  if loan_lend.move is null or char_length(what_for) > 200 or char_length(said) > 500
    or loan_lend.back_by < (now() at time zone 'Africa/Algiers')::date then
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
  insert into public.loans (borrower, name, purpose, workshop, back_by, note, lent_by)
  values (b.id, coalesce((select nullif(left(btrim(p.full_name), 120), '') from public.profiles p where p.id = b.person), b.name),
          what_for, loan_lend.workshop, loan_lend.back_by, said, me)
  returning * into l;
  insert into public.loan_items (loan, item, lent, pos)
    select l.id, x.item, x.n, x.pos from app.loan_lines(loan_lend.lines) x order by x.pos;
  insert into public.item_events (item, kind, n, who, note, by, move, loan)
    select x.item, 'lent', x.n, l.name, what_for, me, loan_lend.move, l.id from app.loan_lines(loan_lend.lines) x order by x.pos;
  return jsonb_build_object('loan', l.id, 'borrower', b.id);
end;
$$;
comment on function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text) is 'P9.04: lends items to one borrower, or says how many there are.';
revoke all on function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text) from public, anon;
grant execute on function public.loan_lend(uuid, jsonb, jsonb, text, uuid, date, text) to authenticated;

-- What leaves the borrower: back in the cabinet, or out of the stock (pardoned).
create function app.loan_ends(me uuid, move uuid, loan uuid, lines jsonb, kind text, note text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  said text := nullif(btrim(coalesce(loan_ends.note, '')), '');
  l public.loans;
  short jsonb;
begin
  if loan_ends.move is null or char_length(said) > 200 then
    raise exception 'Not saved' using errcode = '22023';
  end if;
  select * into l from public.loans x where x.id = loan_ends.loan;
  if not found then
    raise exception 'No such loan' using errcode = 'P0002';
  end if;
  perform app.lock_items((select array_agg(x.item) from app.loan_lines(loan_ends.lines) x));
  if exists (select 1 from public.item_events e
              where e.move = loan_ends.move and e.loan = l.id and e.kind = loan_ends.kind and e.by = me) then
    return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
  end if;
  -- An Undo may have taken the whole loan back before the lock was had.
  if not exists (select 1 from public.loans x where x.id = l.id) then
    raise exception 'No such loan' using errcode = 'P0002';
  end if;
  select jsonb_agg(jsonb_build_object('item', x.item, 'n', coalesce(li.lent - li.back, 0)) order by x.pos) into short
    from app.loan_lines(loan_ends.lines) x
    left join public.loan_items li on li.loan = l.id and li.item = x.item
   where coalesce(li.lent - li.back, 0) < x.n;
  if short is not null then
    return jsonb_build_object('short', short);
  end if;
  update public.loan_items li set back = li.back + x.n
    from app.loan_lines(loan_ends.lines) x where li.loan = l.id and li.item = x.item;
  if loan_ends.kind = 'pardoned' then
    update public.items i set total = i.total - x.n
      from app.loan_lines(loan_ends.lines) x where i.id = x.item;
  end if;
  insert into public.item_events (item, kind, n, who, note, by, move, loan)
    select x.item, loan_ends.kind, x.n,
           coalesce((select nullif(left(btrim(p.full_name), 120), '') from public.borrowers b join public.profiles p on p.id = b.person
                      where b.id = l.borrower), l.name),
           said, me, loan_ends.move, l.id
      from app.loan_lines(loan_ends.lines) x order by x.pos;
  return jsonb_build_object('loan', l.id, 'borrower', l.borrower);
end;
$$;
revoke all on function app.loan_ends(uuid, uuid, uuid, jsonb, text, text) from public, anon, authenticated;

-- P9.05: all of it or a part, with the condition it came back in. Answers { "loan",
-- "borrower" }, or { "short": [{ "item", "n" }] } when the borrower has fewer than that left.
-- Errors: 42501, P0002, 22023.
create function public.loan_take_back(move uuid, loan uuid, lines jsonb, note text)
returns jsonb
language sql
volatile
security definer
set search_path = ''
as $$
  select app.loan_ends(app.needs_inventory(), loan_take_back.move, loan_take_back.loan, loan_take_back.lines, 'back', loan_take_back.note);
$$;
comment on function public.loan_take_back(uuid, uuid, jsonb, text) is 'P9.05: what came back of a loan, and how.';
revoke all on function public.loan_take_back(uuid, uuid, jsonb, text) from public, anon;
grant execute on function public.loan_take_back(uuid, uuid, jsonb, text) to authenticated;

create function app.pardons()
returns uuid
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := app.sees_inventory();
begin
  if not coalesce(app.holds(me, 'pardon_loan', true, null), false) then
    raise exception 'The power to pardon a loan is needed' using errcode = '42501';
  end if;
  return me;
end;
$$;
comment on function app.pardons() is 'Who asks, when they may pardon a loan (R141); else 42501.';
revoke all on function app.pardons() from public, anon, authenticated;

-- R141, R143: these won't come back. They leave the stock and the borrower, the rest stays
-- lent, and the reason goes to the history. Answers and errors as loan_take_back.
create function public.loan_pardon(move uuid, loan uuid, lines jsonb, note text)
returns jsonb
language sql
volatile
security definer
set search_path = ''
as $$
  select app.loan_ends(app.pardons(), loan_pardon.move, loan_pardon.loan, loan_pardon.lines, 'pardoned', loan_pardon.note);
$$;
comment on function public.loan_pardon(uuid, uuid, jsonb, text) is 'P9.05: pardons what won''t come back.';
revoke all on function public.loan_pardon(uuid, uuid, jsonb, text) from public, anon;
grant execute on function public.loan_pardon(uuid, uuid, jsonb, text) to authenticated;

-- Undo, for who did it, within two minutes: as if it never was.
-- Errors: 42501, P0002 (nothing to undo any more), 22023 (something happened to it since).
create function public.loan_undo(move uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.sees_inventory();
  what text;
  of_loan uuid;
  b uuid;
begin
  perform app.lock_items((select array_agg(e.item) from public.item_events e
                           where e.move = loan_undo.move and e.by = me and e.loan is not null
                             and e.at > now() - interval '2 minutes' having count(*) > 0));
  select e.kind, e.loan into what, of_loan from public.item_events e
   where e.move = loan_undo.move and e.by = me and e.loan is not null and e.at > now() - interval '2 minutes' limit 1;
  if what is null then
    raise exception 'Nothing to undo' using errcode = 'P0002';
  end if;
  if what = 'pardoned' then
    perform app.pardons();
  else
    perform app.needs_inventory();
  end if;
  if what = 'lent' then
    -- Nobody lends to them meanwhile.
    perform pg_advisory_xact_lock(hashtext('wameedh.borrowers'));
    if exists (select 1 from public.loan_items li where li.loan = of_loan and li.back > 0) then
      raise exception 'Some came back already' using errcode = '22023';
    end if;
    delete from public.item_events e where e.move = loan_undo.move;
    delete from public.loans l where l.id = of_loan returning l.borrower into b;
    -- Someone written down for this loan alone isn't kept, nor their number.
    delete from public.borrowers x where x.id = b and not exists (select 1 from public.loans l where l.borrower = b);
    return;
  end if;
  if what = 'back' and exists (
    select 1 from public.item_events e join public.items i on i.id = e.item
     where e.move = loan_undo.move and i.total - app.is_out(i.id) < e.n) then
    raise exception 'They are not in the cabinet any more' using errcode = '22023';
  end if;
  update public.loan_items li set back = li.back - e.n
    from public.item_events e where e.move = loan_undo.move and li.loan = of_loan and li.item = e.item;
  if what = 'pardoned' then
    update public.items i set total = i.total + e.n
      from public.item_events e where e.move = loan_undo.move and i.id = e.item;
  end if;
  delete from public.item_events e where e.move = loan_undo.move;
end;
$$;
comment on function public.loan_undo(uuid) is 'P9.04, P9.05: takes back what was just lent, given back or pardoned.';
revoke all on function public.loan_undo(uuid) from public, anon;
grant execute on function public.loan_undo(uuid) to authenticated;

-- A loan as the pages show it, with what is still out of it.
create function app.loan_card(l public.loans)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', l.id, 'borrower', l.borrower, 'name', coalesce(p.full_name, b.name),
    'purpose', l.purpose, 'note', l.note, 'back_by', l.back_by,
    'since', (l.lent_at at time zone 'Africa/Algiers')::date, 'lent_by', by.full_name,
    'items', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'item', i.id, 'code', i.code, 'name', i.name, 'photo', i.photo, 'n', li.lent - li.back,
          'back', nullif((select sum(e.n) from public.item_events e
                           where e.loan = l.id and e.item = i.id and e.kind = 'back'), 0))) order by li.pos, li.id)
        from public.loan_items li join public.items i on i.id = li.item
       where li.loan = l.id and li.back < li.lent), '[]'::jsonb)))
    from public.borrowers b
    left join public.profiles p on p.id = b.person
    left join public.profiles by on by.id = l.lent_by
   where b.id = l.borrower;
$$;
revoke all on function app.loan_card(public.loans) from public, anon, authenticated;

-- P9.06 Out now: every loan with something still out, late first, then the oldest.
-- Without phone numbers: the copy kept for offline has none. Errors: 42501.
create function public.logistics_loans()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := app.sees_inventory();
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  return jsonb_build_object(
    'edits', coalesce(app.holds(me, 'inventory', true, null), false),
    'pardons', coalesce(app.holds(me, 'pardon_loan', true, null), false),
    'loans', coalesce((
      select jsonb_agg(app.loan_card(l) order by case when l.back_by < today then l.back_by end nulls last, l.lent_at, l.id)
        from public.loans l
       where exists (select 1 from public.loan_items li where li.loan = l.id and li.back < li.lent)), '[]'::jsonb));
end;
$$;
comment on function public.logistics_loans() is 'P9.06: what is lent now, late first.';
revoke all on function public.logistics_loans() from public, anon;
grant execute on function public.logistics_loans() to authenticated;

-- P9.06 History: every lend, take back, pardon and write-off, the latest first. Errors: 42501.
create function public.loans_history()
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
        'borrower', l.borrower, 'who', coalesce(p.full_name, m.who),
        'note', case when m.kind = 'lent' then l.note else m.note end, 'by', by.full_name)) order by m.at desc, m.move desc)
      from (select e.move, e.kind, max(e.at) as at, (array_agg(e.loan))[1] as loan, (array_agg(e.by))[1] as by,
                   min(e.who) as who, min(e.note) as note,
                   jsonb_agg(jsonb_build_object('name', i.name, 'n', e.n) order by li.pos, e.id) as items
              from public.item_events e
              join public.items i on i.id = e.item
              left join public.loan_items li on li.loan = e.loan and li.item = e.item
             where e.kind in ('lent', 'back', 'pardoned', 'written_off')
             group by e.move, e.kind) m
      left join public.loans l on l.id = m.loan
      left join public.borrowers b on b.id = l.borrower
      left join public.profiles p on p.id = b.person
      left join public.profiles by on by.id = m.by), '[]'::jsonb);
end;
$$;
comment on function public.loans_history() is 'P9.06: everything lent, given back, pardoned and written off.';
revoke all on function public.loans_history() from public, anon;
grant execute on function public.loans_history() to authenticated;

create function app.answer_of(person uuid, question text)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select nullif(btrim(a.value #>> '{}'), '') from public.profile_answers a
    join public.profile_questions q on q.id = a.question
   where a.person = answer_of.person and q.key = answer_of.question limit 1;
$$;
revoke all on function app.answer_of(uuid, text) from public, anon, authenticated;

-- P9.07: what one borrower holds, the oldest first, and what they gave back: `closed` are the
-- loans that are over, `back` what came back or was pardoned, the latest first. The phone
-- number is that of someone without an account. Errors: 42501, P0002.
create function public.borrower_page(borrower uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  b public.borrowers;
  p public.profiles;
begin
  perform app.sees_inventory();
  select * into b from public.borrowers x where x.id = borrower_page.borrower;
  if not found then
    raise exception 'No such borrower' using errcode = 'P0002';
  end if;
  select * into p from public.profiles x where x.id = b.person;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', b.id, 'name', coalesce(p.full_name, b.name), 'account', b.person is not null,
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
               'on', (m.at at time zone 'Africa/Algiers')::date)) order by m.at desc, m.move desc)
        from (select e.move, e.loan, e.kind, max(e.at) as at, min(e.note) as note,
                     jsonb_agg(jsonb_build_object('name', i.name, 'n', e.n) order by li.pos, e.id) as items
                from public.item_events e
                join public.items i on i.id = e.item
                join public.loans l on l.id = e.loan
                left join public.loan_items li on li.loan = e.loan and li.item = e.item
               where l.borrower = b.id and e.kind in ('back', 'pardoned')
               group by e.move, e.loan, e.kind) m), '[]'::jsonb)));
end;
$$;
comment on function public.borrower_page(uuid) is 'P9.07: everything one borrower holds, and what they gave back.';
revoke all on function public.borrower_page(uuid) from public, anon;
grant execute on function public.borrower_page(uuid) to authenticated;

-- P9.04, choosing who: accounts by name or username, and those without one who borrowed
-- before. From two letters. Errors: 42501.
create function public.borrowers_find(words text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  q text := app.plain(ltrim(btrim(coalesce(words, '')), '@'));
begin
  perform app.needs_inventory();
  if char_length(q) < 2 then
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(f.found order by f.rank, f.name, f.id) from (
      select * from (
        select p.id, app.plain(p.full_name) as name,
               case when app.plain(p.full_name) like q || '%' or lower(p.username) like q || '%' then 0 else 1 end as rank,
               jsonb_strip_nulls(jsonb_build_object('person', p.id, 'name', p.full_name, 'username', p.username,
                 'level', app.answer_of(p.id, 'level'),
                 'title', (select jsonb_build_object('name', t.name, 'builtin', t.builtin)
                             from public.title_holders h join public.titles t on t.id = h.title
                            where h.person = p.id and h.event is null order by t.sort, t.name limit 1))) as found
          from public.profiles p
         where p.closed_at is null and btrim(coalesce(p.full_name, '')) <> ''
           and (position(q in app.plain(p.full_name)) > 0 or position(q in lower(coalesce(p.username, ''))) > 0)
        union all
        select b.id, app.plain(b.name), case when app.plain(b.name) like q || '%' then 0 else 1 end,
               jsonb_strip_nulls(jsonb_build_object('borrower', b.id, 'name', b.name, 'phone', b.phone))
          from public.borrowers b
         where b.person is null and position(q in app.plain(b.name)) > 0) x
       order by x.rank, x.name, x.id limit 8) f), '[]'::jsonb);
end;
$$;
comment on function public.borrowers_find(text) is 'P9.04: who to lend to, by name.';
revoke all on function public.borrowers_find(text) from public, anon;
grant execute on function public.borrowers_find(text) to authenticated;

-- P9.07: whoever had no account has one now. Their loans go to it, and the number that was
-- written down goes: the account has its own. Answers the borrower they are now.
-- Errors: 42501, P0002, 22023 (this borrower has an account already).
create function public.borrower_link(borrower uuid, person uuid)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  b public.borrowers;
  kept uuid;
begin
  perform app.needs_inventory();
  perform pg_advisory_xact_lock(hashtext('wameedh.borrowers'));
  select * into b from public.borrowers x where x.id = borrower_link.borrower for update;
  if not found or not exists (select 1 from public.profiles p where p.id = borrower_link.person and p.closed_at is null) then
    raise exception 'Nobody is there' using errcode = 'P0002';
  end if;
  if b.person is not null then
    raise exception 'It has an account already' using errcode = '22023';
  end if;
  select x.id into kept from public.borrowers x where x.person = borrower_link.person;
  if kept is null then
    update public.borrowers x set person = borrower_link.person, phone = null where x.id = b.id;
    return b.id;
  end if;
  update public.loans l set borrower = kept where l.borrower = b.id;
  delete from public.borrowers x where x.id = b.id;
  return kept;
end;
$$;
comment on function public.borrower_link(uuid, uuid) is 'P9.07: gives the loans of someone without an account to theirs.';
revoke all on function public.borrower_link(uuid, uuid) from public, anon;
grant execute on function public.borrower_link(uuid, uuid) to authenticated;

-- What a loan can be for (R116): the published workshops and events this person sees, the
-- next ones first, then those just over. Anything else is typed. Errors: 42501.
create function public.loan_purposes()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  return coalesce((
    select jsonb_agg(jsonb_build_object('id', x.id, 'name', x.name) order by x.last is not null and x.last < today, abs(coalesce(x.last, today) - today), x.name)
      from (select w.id, w.name, app.last_day(w.id) as last from public.workshops w
             where app.still_shows(me, w) and btrim(coalesce(w.name, '')) <> ''
               and (w.audience is null or app.audience_can(me, w.audience, false))) x), '[]'::jsonb);
end;
$$;
comment on function public.loan_purposes() is 'P9.04: the workshops a loan can be for.';
revoke all on function public.loan_purposes() from public, anon;
grant execute on function public.loan_purposes() to authenticated;

-- P9.09: what the person asking holds, late first, and whether they ever held anything: Me has
-- no row for who never did. For any account. Errors: 42501.
create function public.my_loans()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  mine uuid;
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  if me is null then
    raise exception 'This needs an account' using errcode = '42501';
  end if;
  select b.id into mine from public.borrowers b where b.person = me;
  return jsonb_build_object(
    'held', exists (select 1 from public.loans l where l.borrower = mine),
    -- The note is between those in logistics.
    'loans', coalesce((
      select jsonb_agg(app.loan_card(l) - 'note' order by case when l.back_by < today then l.back_by end nulls last, l.lent_at, l.id)
        from public.loans l
       where l.borrower = mine and exists (select 1 from public.loan_items li where li.loan = l.id and li.back < li.lent)), '[]'::jsonb));
end;
$$;
comment on function public.my_loans() is 'P9.09: what someone holds of the club''s.';
revoke all on function public.my_loans() from public, anon;
grant execute on function public.my_loans() to authenticated;

-- Whoever holds an item sees its photo too.
create or replace function public.item_photo_file(viewer uuid, item uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'name', f.name))
    from public.items i join public.files f on f.id = i.photo
   where i.id = item_photo_file.item
     and (app.holds(item_photo_file.viewer, 'inventory', false, null)
          or app.holds(item_photo_file.viewer, 'inventory', true, null)
          or exists (select 1 from public.loan_items li join public.loans l on l.id = li.loan
                       join public.borrowers b on b.id = l.borrower
                      where li.item = i.id and li.back < li.lent and b.person = item_photo_file.viewer));
$$;

-- The same as before, with whom each loan is to.
create or replace function public.logistics_inventory()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := app.sees_inventory();
begin
  return jsonb_build_object(
    'edits', coalesce(app.holds(me, 'inventory', true, null), false),
    -- How many loans still have something out.
    'out', (select count(distinct li.loan) from public.loan_items li where li.back < li.lent),
    'categories', coalesce((select jsonb_agg(jsonb_build_object('id', c.id, 'code', c.code, 'name', c.name) order by c.name)
                              from public.item_categories c), '[]'::jsonb),
    'items', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', i.id, 'code', i.code, 'name', i.name, 'category', i.category,
          'description', nullif(btrim(i.description), ''), 'total', i.total,
          'fields', nullif(i.fields, '[]'::jsonb),
          'photo', i.photo, 'photo_name', f.name,
          'lent', coalesce(o.n, 0), 'who', o.who)) order by upper(i.code))
        from public.items i
        left join public.files f on f.id = i.photo
        left join lateral (
          select sum(li.lent - li.back)::int as n,
                 jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                   'loan', l.id, 'borrower', l.borrower, 'name', coalesce(p.full_name, b.name), 'n', li.lent - li.back,
                   'purpose', nullif(btrim(l.purpose), ''),
                   'since', (l.lent_at at time zone 'Africa/Algiers')::date)) order by l.lent_at desc, l.id) as who
            from public.loan_items li
            join public.loans l on l.id = li.loan
            join public.borrowers b on b.id = l.borrower
            left join public.profiles p on p.id = b.person
           where li.item = i.id and li.back < li.lent) o on true
       where i.removed_at is null), '[]'::jsonb));
end;
$$;
