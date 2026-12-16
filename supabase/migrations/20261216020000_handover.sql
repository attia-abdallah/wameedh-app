-- P0.48 Handover (R136 direction A, R138; 408:177283 to 408:177774): the board titles down
-- the trace, next year's holder for each, handed over on a date. At 00:00 that day the
-- titles and their powers move: the year is saved in Past years, the mandate's titles end,
-- the new board gets theirs, the outgoing people become members. Change names or cancel
-- until then.
--
-- * The year is the one the handover happens in: Handover 2027 ends 2026–2027. It runs on
--   1 July (Figma's "Wed 1 Jul"), or tomorrow if 1 July has passed.
-- * public.handovers: one row a year (set_at once "Hand over" is pressed, done_at once it
--   ran). public.handover_picks: the next holder of each board title, saved as chosen;
--   outgoing keeps who held it, once it ran.
-- * The power "Handover" (handover), under People; the app admin holds it like every
--   power. A title with every power (President) is handed over by the app admin only.
-- * public.handover(): this year's handover for the screen. choose_handover(title,
--   person), set_handover(), cancel_handover(): the screen's actions; the people concerned
--   (who holds a board title now and who comes next) get a note in Inbox.
-- * app.run_handovers(): what happens at 00:00, run every night by pg_cron (23:00 UTC is
--   00:00 in Algiers, which has no summer time).
-- * save_past_someone: the year just handed over can be corrected at once, not only from
--   September.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('handover', 38, false, 'people',
    '{"en": "Handover", "fr": "Passation", "ar": "تسليم المهام"}',
    '{"en": "Choose next year''s board and the day titles and powers move to it.", "fr": "Choisir le bureau de l''année suivante et le jour où titres et pouvoirs lui passent.", "ar": "اختيار مكتب السنة القادمة واليوم الذي تنتقل فيه الألقاب والصلاحيات."}');

create table public.handovers (
  year int primary key check (year between 2000 and 2200),
  on_day date not null,
  set_at timestamptz,
  set_by uuid references public.profiles (id) on delete set null,
  done_at timestamptz
);
comment on table public.handovers is 'P0.48: the handover of a year (2027 ends 2026–2027), set once Hand over is pressed, done once it ran.';

create table public.handover_picks (
  year int not null references public.handovers (year) on delete cascade,
  title uuid not null references public.titles (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  -- Who held the title when it ran: [{ id, full_name }].
  outgoing jsonb,
  primary key (year, title)
);
comment on table public.handover_picks is 'P0.48: next year''s holder of each board title.';

alter table public.handovers enable row level security;
alter table public.handover_picks enable row level security;
revoke all on public.handovers, public.handover_picks from anon, authenticated;

create trigger handovers_audit after insert or update or delete on public.handovers
  for each row execute function app.audit();
create trigger handover_picks_audit after insert or update or delete on public.handover_picks
  for each row execute function app.audit();

-- The year the coming handover happens in, and its day.
create function app.handover_year()
returns int
language sql
stable
set search_path = ''
as $$
  select app.mandate_now() + 1
$$;

create function app.handover_day(y int)
returns date
language sql
stable
set search_path = ''
as $$
  select greatest(make_date(y, 7, 1), (now() at time zone 'Africa/Algiers')::date + 1)
$$;

-- The titles a handover passes on: those shown on the board.
create function app.board_titles()
returns setof public.titles
language sql
stable
security definer
set search_path = ''
as $$
  select * from public.titles t where t.on_board and t.builtin is distinct from 'app_admin'
$$;

-- Who holds a board title now and who comes next: the people a handover concerns.
create function app.handover_concerned(y int)
returns setof uuid
language sql
stable
security definer
set search_path = ''
as $$
  select h.person from public.title_holders h join app.board_titles() t on t.id = h.title
  where h.event is null
  union
  select k.person from public.handover_picks k where k.year = y
$$;

create function app.handover_note(people uuid[], kind text, y int)
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  n int;
begin
  insert into public.inbox_notes (person, kind, data)
  select p.id, kind, jsonb_build_object('year', y,
    'on_day', (select h.on_day from public.handovers h where h.year = y))
  from public.profiles p
  where p.id = any (people) and p.closed_at is null;
  get diagnostics n = row_count;
  return n;
end;
$$;

create function app.may_hand_over()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null and app.holds((select auth.uid()), 'handover', true, null)
$$;

create function public.handover()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  y int := app.handover_year();
  h public.handovers;
begin
  if not app.may_hand_over() then
    raise exception 'Handover needs the handover power' using errcode = '42501';
  end if;
  select * into h from public.handovers where year = y;
  return jsonb_strip_nulls(jsonb_build_object(
    'year', y,
    'on_day', coalesce(h.on_day, app.handover_day(y)),
    'set', h.set_at is not null,
    'done_at', h.done_at,
    'titles', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'title', t.id, 'name', t.name, 'builtin', t.builtin, 'all_powers', t.all_powers,
        'now', case when h.done_at is not null then k.outgoing else (
          select jsonb_agg(jsonb_build_object('id', p.id, 'full_name', p.full_name) order by p.full_name)
          from public.title_holders th join public.profiles p on p.id = th.person
          where th.title = t.id and th.event is null) end,
        'next', case when k.person is not null then jsonb_strip_nulls(jsonb_build_object(
          'id', np.id, 'full_name', np.full_name,
          'left_on', (np.closed_at at time zone 'Africa/Algiers')::date)) end))
        order by t.sort, t.name)
      from app.board_titles() t
      left join public.handover_picks k on k.year = y and k.title = t.id
      left join public.profiles np on np.id = k.person), '[]'::jsonb)));
end;
$$;
comment on function public.handover() is 'P0.48: this year''s handover, a board title at a time.';
revoke all on function public.handover() from public, anon;
grant execute on function public.handover() to authenticated;

create function public.choose_handover(title uuid, person uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  y int := app.handover_year();
  h public.handovers;
  before uuid;
begin
  if not app.may_hand_over() then
    raise exception 'Handover needs the handover power' using errcode = '42501';
  end if;
  if not exists (select 1 from app.board_titles() t where t.id = choose_handover.title) then
    raise exception 'Only board titles are handed over' using errcode = '22023';
  end if;
  if not app.is_app_admin(me)
    and (select t.all_powers from public.titles t where t.id = choose_handover.title) then
    raise exception 'Only the app admin hands over a title with every power' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = person and p.closed_at is null) then
    raise exception 'No such open account' using errcode = 'P0002';
  end if;
  insert into public.handovers (year, on_day) values (y, app.handover_day(y))
  on conflict (year) do nothing;
  select * into h from public.handovers where year = y;
  if h.done_at is not null then
    raise exception 'This year''s handover already happened' using errcode = '22023';
  end if;
  select k.person into before from public.handover_picks k
  where k.year = y and k.title = choose_handover.title;
  insert into public.handover_picks (year, title, person)
  values (y, choose_handover.title, choose_handover.person)
  on conflict (year, title) do update set person = excluded.person;
  -- Once set, a change is news for the one coming in and the one no longer coming.
  if h.set_at is not null and before is distinct from person then
    perform app.handover_note(array[person], 'handover_set', y);
    if before is not null and not exists (
      select 1 from public.handover_picks k where k.year = y and k.person = before) then
      perform app.handover_note(array[before], 'handover_cancelled', y);
    end if;
  end if;
end;
$$;
comment on function public.choose_handover(uuid, uuid) is 'P0.48: next year''s holder of one board title, saved as chosen.';
revoke all on function public.choose_handover(uuid, uuid) from public, anon;
grant execute on function public.choose_handover(uuid, uuid) to authenticated;

create function public.set_handover()
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  y int := app.handover_year();
  told int;
begin
  if not app.may_hand_over() then
    raise exception 'Handover needs the handover power' using errcode = '42501';
  end if;
  if exists (
    select 1 from app.board_titles() t
    left join public.handover_picks k on k.year = y and k.title = t.id
    left join public.profiles p on p.id = k.person
    where p.id is null or p.closed_at is not null) then
    raise exception 'Every board title needs its next holder' using errcode = '22023';
  end if;
  update public.handovers set set_at = now(), set_by = me, on_day = app.handover_day(y)
  where year = y and done_at is null;
  if not found then
    raise exception 'This year''s handover already happened' using errcode = '22023';
  end if;
  told := app.handover_note(array(select app.handover_concerned(y)), 'handover_set', y);
  return jsonb_build_object('on_day', (select on_day from public.handovers where year = y), 'told', told);
end;
$$;
comment on function public.set_handover() is 'P0.48: hands over on the day; tells the people concerned.';
revoke all on function public.set_handover() from public, anon;
grant execute on function public.set_handover() to authenticated;

create function public.cancel_handover()
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  y int := app.handover_year();
begin
  if not app.may_hand_over() then
    raise exception 'Handover needs the handover power' using errcode = '42501';
  end if;
  update public.handovers set set_at = null, set_by = null
  where year = y and set_at is not null and done_at is null;
  if found then
    perform app.handover_note(array(select app.handover_concerned(y)), 'handover_cancelled', y);
  end if;
end;
$$;
comment on function public.cancel_handover() is 'P0.48: not on that day after all; the choices stay.';
revoke all on function public.cancel_handover() from public, anon;
grant execute on function public.cancel_handover() to authenticated;

-- 00:00 on the day. The year that ends is saved whole in Past years (every title, the
-- board's marked on_board); the mandate's club-wide titles end, except Member; the new
-- board gets its titles (for the mandate); whoever is left with no club-wide title becomes
-- a member. Extra powers given to one person stay theirs.
create function app.run_handovers()
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  h public.handovers;
  leaving uuid[];
  member uuid := (select t.id from public.titles t where t.builtin = 'member');
  ran int := 0;
begin
  for h in select * from public.handovers
    where set_at is not null and done_at is null
      and on_day <= (now() at time zone 'Africa/Algiers')::date
    order by year
  loop
    insert into public.past_mandates (start_year, person, full_name, title, sort, on_board, title_id)
    select h.year - 1, th.person, p.full_name, t.name, t.sort, t.on_board, t.id
    from public.title_holders th
    join public.titles t on t.id = th.title
    join public.profiles p on p.id = th.person
    where th.event is null and t.builtin is distinct from 'app_admin'
      and (th.lasts = 'mandate' or t.builtin = 'member')
    on conflict do nothing;

    update public.handover_picks k set outgoing = coalesce((
      select jsonb_agg(jsonb_build_object('id', p.id, 'full_name', p.full_name) order by p.full_name)
      from public.title_holders th join public.profiles p on p.id = th.person
      where th.title = k.title and th.event is null), '[]'::jsonb)
    where k.year = h.year;

    leaving := array(
      select distinct th.person from public.title_holders th join public.titles t on t.id = th.title
      where th.event is null and th.lasts = 'mandate'
        and t.builtin is distinct from 'app_admin' and t.builtin is distinct from 'member');

    delete from public.title_holders th using public.titles t
    where t.id = th.title and th.event is null and th.lasts = 'mandate'
      and t.builtin is distinct from 'app_admin' and t.builtin is distinct from 'member';

    insert into public.title_holders (person, title, event, granted_by, lasts)
    select k.person, k.title, null, h.set_by, 'mandate'
    from public.handover_picks k join public.profiles p on p.id = k.person
    where k.year = h.year and p.closed_at is null
    on conflict do nothing;

    if member is not null then
      insert into public.title_holders (person, title, event, granted_by, lasts)
      select o, member, null, h.set_by, 'always'
      from unnest(leaving) o join public.profiles p on p.id = o
      where p.closed_at is null
        and not exists (select 1 from public.title_holders th where th.person = o and th.event is null)
      on conflict do nothing;
    end if;

    perform app.handover_note(
      array(select unnest(leaving) union select k.person from public.handover_picks k where k.year = h.year),
      'handover_done', h.year);
    update public.handovers set done_at = now() where year = h.year;
    ran := ran + 1;
  end loop;
  return ran;
end;
$$;
comment on function app.run_handovers() is 'P0.48: runs the handovers whose day has come; pg_cron calls it at 00:00 Algiers time.';
revoke all on function app.run_handovers() from public, anon, authenticated;

-- The year just handed over is a past year at once.
create or replace function public.save_past_someone(
  y int, old_person uuid, old_name text, full_name text, person uuid, titles uuid[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  new_name text := btrim(coalesce(full_name, ''));
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Past years are the app admin''s' using errcode = '42501';
  end if;
  if y < 2000 or (y >= app.mandate_now() and not exists (
      select 1 from public.handovers h where h.year = y + 1 and h.done_at is not null)) then
    raise exception 'Only years before the mandate running now' using errcode = '22023';
  end if;
  if person is not null then
    if not exists (select 1 from public.profiles p where p.id = person) then
      raise exception 'No such account' using errcode = 'P0002';
    end if;
    if new_name = '' then
      select p.full_name into new_name from public.profiles p where p.id = person;
    end if;
  end if;
  if length(new_name) not between 1 and 200 then
    raise exception 'A name is needed' using errcode = '22023';
  end if;
  delete from public.past_mandates m
  where m.start_year = y
    and ((old_person is not null and m.person = old_person)
      or (old_person is null and old_name is not null and m.person is null
        and lower(btrim(m.full_name)) = lower(btrim(old_name))));
  insert into public.past_mandates (start_year, person, full_name, title, sort, on_board, title_id)
  select y, person, new_name, t.name, t.sort, t.on_board, t.id
  from public.titles t
  where t.id = any (coalesce(titles, '{}'))
  on conflict do nothing;
end;
$$;

-- Every night at 23:00 UTC, 00:00 in Algiers.
create extension if not exists pg_cron;
select cron.schedule('handover', '0 23 * * *', 'select app.run_handovers()');
