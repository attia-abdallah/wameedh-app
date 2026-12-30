-- P8.01 Badges and stars (R87, R94, R101, R151; vision 6.2, 7.7).
-- * A badge has a rule, or is given by hand. A rule suggests: someone confirms each one, unless
--   the badge shows without approval.
-- * What counts is a list of deeds (app.deeds). What phase 6 brings (an event, a competition
--   team, a project) joins that list and the kinds of app.badge_whens, nothing else changes.
-- * Points are the same deeds, each worth what the star rules say. They only suggest stars, or
--   give them on their own when the rules say so.
-- * Not now: a badge comes back with the next club year; a star waits for the next hundred.
-- * What people did before a badge exists counts, without a note for each of them.
-- Errors: 42501, 22023, P0002, 23505, 55000.

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''badge_mark''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

-- The kinds a rule can ask for.
create function app.badge_whens()
returns text[]
language sql
immutable
set search_path = ''
as $$ select array['scan', 'check_in', 'certificate', 'helped', 'ticket', 'handed_in'] $$;

-- [{"when", "at": "any" | "workshop" | a workshop's id, "times", "year"}], all of them met.
create function app.valid_badge_rules(rules jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select coalesce(jsonb_typeof(rules) = 'array' and jsonb_array_length(rules) <= 5 and not exists (
    select 1 from jsonb_array_elements(case when jsonb_typeof(rules) = 'array' then rules else '[]' end) r
     where jsonb_typeof(r) <> 'object'
        or not coalesce(r ->> 'when' = any (app.badge_whens()), false)
        or not coalesce(r ->> 'at' ~ '^(any|workshop|[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12})$', false)
        or not coalesce(r ->> 'times' ~ '^[1-9][0-9]{0,2}$', false)
        or not coalesce(jsonb_typeof(r -> 'year') = 'boolean', false)), false);
$$;

create table public.badges (
  id uuid primary key default app.uuid_v7(),
  name text not null check (length(btrim(name)) between 1 and 60),
  -- One the app came with, said in three languages until its name or text is changed.
  builtin text unique,
  icon text not null default 'bulb'
    check (icon in ('bulb', 'check', 'certificate', 'people', 'trophy', 'projects', 'star', 'clock')),
  picture uuid references public.files (id) on delete set null,
  about text check (length(btrim(about)) between 1 and 300),
  -- In Still to get before someone has it.
  early boolean not null default false,
  by_hand boolean not null default false,
  rules jsonb not null default '[]' check (app.valid_badge_rules(rules)),
  -- Shows without approval.
  silent boolean not null default false,
  active boolean not null default true,
  sort int not null default 0,
  made_by uuid references public.profiles (id) on delete set null,
  made_at timestamptz not null default now(),
  check (by_hand or jsonb_array_length(rules) > 0)
);
create index badges_picture on public.badges (picture);
create index badges_made_by on public.badges (made_by);
comment on table public.badges is 'P8.01: the club''s badges and how people get them; read and written by the functions only.';

create table public.badge_holders (
  badge uuid not null references public.badges (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  state text not null check (state in ('waiting', 'given', 'passed')),
  -- The day they met it, or were given it.
  at timestamptz not null default now(),
  -- What met it: {kind, n, year, place}. None: given by hand.
  why jsonb,
  by uuid references public.profiles (id) on delete set null,
  decided_at timestamptz,
  -- What was decided in one go, for Undo, and what it was before.
  batch uuid,
  was text,
  primary key (badge, person)
);
create index badge_holders_person on public.badge_holders (person);
create index badge_holders_by on public.badge_holders (by);
create index badge_holders_batch on public.badge_holders (batch);
comment on table public.badge_holders is 'P8.01: who has a badge, and whose waits to be confirmed; read and written by the functions only.';

create table app.star_rules (
  one boolean primary key default true check (one),
  mode text not null default 'suggest' check (mode in ('decide', 'suggest', 'give')),
  every int not null default 100 check (every between 1 and 10000),
  most int not null default 3 check (most between 1 and 20),
  -- What each is worth; 0 doesn't count.
  check_in int not null default 5 check (check_in between 0 and 1000),
  ticket int not null default 15 check (ticket between 0 and 1000),
  helped int not null default 15 check (helped between 0 and 1000),
  -- Added ones: a star when their conditions are met, [{"id", "rules"}].
  more jsonb not null default '[]' check (jsonb_typeof(more) = 'array' and jsonb_array_length(more) <= 10)
);
comment on table app.star_rules is 'P8.01: when a star is suggested, or given on its own.';
insert into app.star_rules default values;

create table public.star_steps (
  person uuid not null references public.profiles (id) on delete cascade,
  -- points:200, or rule:<id>.
  step text not null,
  -- None: not now.
  star uuid references public.stars (id) on delete cascade,
  at timestamptz not null default now(),
  by uuid references public.profiles (id) on delete set null,
  primary key (person, step)
);
create index star_steps_star on public.star_steps (star);
create index star_steps_by on public.star_steps (by);
comment on table public.star_steps is 'P8.01: the stars a rule suggested and what was decided; read and written by the functions only.';

alter table public.badges enable row level security;
alter table public.badge_holders enable row level security;
alter table public.star_steps enable row level security;
alter table app.star_rules enable row level security;
revoke all on public.badges, public.badge_holders, public.star_steps, app.star_rules
  from public, anon, authenticated, service_role;
create trigger badges_audit after insert or update or delete on public.badges
  for each row execute function app.audit();
-- What a rule finds by itself is not somebody's doing: the log starts when a person decides.
create trigger badge_holders_audit after update on public.badge_holders
  for each row when (new.by is not null or old.state = 'given') execute function app.audit();
create trigger badge_holders_audit_given after insert on public.badge_holders
  for each row when (new.by is not null) execute function app.audit();
create trigger badge_holders_audit_taken after delete on public.badge_holders
  for each row when (old.state = 'given') execute function app.audit();

create function app.club_year(at timestamptz)
returns int
language sql
stable
set search_path = ''
as $$ select extract(year from (club_year.at at time zone 'Africa/Algiers') - interval '8 months')::int $$;

-- What someone did, each once. Helping: a workshop they were on the team of, once it is over.
create function app.deeds(person uuid)
returns table (kind text, at timestamptz, workshop uuid, place text, scanned boolean)
language sql
stable
security definer
set search_path = ''
as $$
  select 'check_in', coalesce(t.at, (s.day + coalesce(s.starts, time '12:00')) at time zone 'Africa/Algiers'), w.id, w.name, t.how is not distinct from 'scan'
    from public.workshop_attendance t
    join public.workshop_sessions s on s.id = t.session
    join public.workshops w on w.id = s.workshop
   where t.person = deeds.person and t.status = 'present' and (t.at is not null or s.day is not null)
  union all
  select 'certificate', coalesce(c.decided_at, c.made_at), c.workshop, c.about, false
    from public.certificates c
   where c.person = deeds.person and c.state = 'confirmed'
  union all
  select 'helped', o.ended, w.id, w.name, false
    from public.workshop_team m
    join public.workshops w on w.id = m.workshop and w.published_at is not null
    join lateral (
      select max((s.day + coalesce(s.starts, time '12:00')) at time zone 'Africa/Algiers') as ended
        from public.workshop_sessions s where s.workshop = w.id) o on o.ended < now()
   where m.person = deeds.person
  union all
  select 'handed_in', k.handed_at, w.id, w.name, false
    from public.task_work k
    join public.workshop_tasks j on j.id = k.task
    join public.workshops w on w.id = j.workshop
   where (k.person = deeds.person or k.people @> array[deeds.person]) and k.handed_at is not null
  union all
  -- A note to oneself is nobody else's ticket.
  select 'ticket', c.done_at, null, null, false
    from public.tasks c
   where c.done_at is not null and c.status = 'done' and c.opened_by is distinct from deeds.person
     and (exists (select 1 from public.task_people p where p.task = c.id and p.person = deeds.person and p.took)
       or exists (select 1 from public.task_to o where o.task = c.id and o.person = deeds.person));
$$;

-- When someone met every condition, and what met the last of them; no row when they didn't.
create function app.met(person uuid, rules jsonb)
returns table (at timestamptz, why jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  with asked as (
    select r.value as rule, r.ordinality as n from jsonb_array_elements(met.rules) with ordinality r
  ),
  done as materialized (select * from app.deeds(met.person)),
  hits as (
    select a.n, a.rule, d.*,
           row_number() over (partition by a.n, case when (a.rule ->> 'year')::boolean then app.club_year(d.at) end order by d.at, d.workshop) as nth
      from asked a join done d
        on case when a.rule ->> 'when' = 'scan' then d.kind = 'check_in' and d.scanned else d.kind = a.rule ->> 'when' end
       and case a.rule ->> 'at' when 'any' then true when 'workshop' then d.workshop is not null
                else d.workshop::text = a.rule ->> 'at' end
  ),
  first as (
    select distinct on (h.n) h.n, h.at, jsonb_strip_nulls(jsonb_build_object(
             'kind', h.rule ->> 'when', 'n', h.nth, 'year', nullif((h.rule ->> 'year')::boolean, false), 'place', h.place)) as why
      from hits h where h.nth = (h.rule ->> 'times')::int
     order by h.n, h.at
  )
  select f.at, f.why from first f
   where (select count(*) from first) = (select count(*) from asked) and exists (select 1 from asked)
   order by f.at desc, f.n limit 1;
$$;

create function app.badge_note(b uuid, who uuid, giver uuid)
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  insert into public.inbox_notes (person, kind, data)
  select badge_note.who, 'badge', jsonb_strip_nulls(jsonb_build_object(
           'badge', g.id, 'name', g.name, 'builtin', g.builtin, 'why', h.why, 'by', badge_note.giver,
           'about', case when h.why is null then g.about end,
           'on_day', left(app.clock(h.at), 10)))
    from public.badges g join public.badge_holders h on h.badge = g.id and h.person = badge_note.who
   where g.id = badge_note.b;
$$;

-- What each step of the rules gave someone and nobody decided yet, the oldest first.
create function app.star_due(person uuid)
returns table (step text, points int, line int, at timestamptz, why jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  with r as (select * from app.star_rules),
  worth as (
    select d.at, case d.kind when 'check_in' then r.check_in when 'ticket' then r.ticket when 'helped' then r.helped end as n
      from app.deeds(star_due.person) d cross join r where d.kind in ('check_in', 'ticket', 'helped')
  ),
  sums as (
    select w.at, (sum(w.n) over (order by w.at rows unbounded preceding))::int as upto from worth w where w.n > 0
  ),
  total as (select coalesce(max(s.upto), 0) as n from sums s),
  steps as (
    select 'points:' || k.line as step, k.line, (select min(s.at) from sums s where s.upto >= k.line) as at, null::jsonb as why
      from r cross join total cross join lateral (
        select x * r.every as line from generate_series(1, least(total.n / r.every, 200)) x) k
    union all
    select 'rule:' || (m ->> 'id'), null, g.at, g.why
      from r cross join jsonb_array_elements(r.more) m cross join lateral app.met(star_due.person, m -> 'rules') g
  )
  select s.step, total.n, s.line, s.at, s.why
    from steps s cross join total
   where not exists (select 1 from public.star_steps o where o.person = star_due.person and o.step = s.step)
     and (select count(*) from public.star_steps o join public.stars g on g.id = o.star
           where o.person = star_due.person and g.taken_back_at is null and app.club_year(g.given_at) = app.mandate_now())
         < (select r.most from r)
   order by s.at, s.line nulls first;
$$;

create function app.star_reason(line int, why jsonb)
returns text
language sql
immutable
set search_path = ''
as $$ select case when star_reason.line is not null then star_reason.line || ' points' else 'A rule: ' || coalesce(star_reason.why ->> 'n', '1') || ' ' || coalesce(star_reason.why ->> 'kind', '') end $$;

-- What someone has earned now: suggested, or given when nobody has to say so. `quiet`: no note.
create function app.earn(who uuid, quiet boolean default false, only_badge uuid default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  b public.badges;
  m record;
  h public.badge_holders;
  d record;
  this uuid;
begin
  if not exists (select 1 from public.profiles p where p.id = who and p.closed_at is null) then return; end if;
  for b in select * from public.badges x where x.active and not x.by_hand and (only_badge is null or x.id = only_badge) loop
    select * into h from public.badge_holders x where x.badge = b.id and x.person = who;
    continue when h.state = 'given' or (h.state = 'passed' and app.club_year(h.decided_at) >= app.mandate_now());
    select * into m from app.met(who, b.rules);
    if m.at is null then
      -- An attendance that was corrected takes its suggestion away.
      delete from public.badge_holders x where x.badge = b.id and x.person = who and x.state = 'waiting';
      continue;
    end if;
    insert into public.badge_holders as x (badge, person, state, at, why)
    values (b.id, who, case when b.silent then 'given' else 'waiting' end, m.at, m.why)
    on conflict (badge, person) do update
       set state = excluded.state, at = excluded.at, why = excluded.why, by = null, decided_at = null, batch = null, was = null;
    if b.silent and not quiet then perform app.badge_note(b.id, who, null); end if;
  end loop;
  if only_badge is null and (select r.mode = 'give' from app.star_rules r) then
    loop
      select * into d from app.star_due(who) limit 1;
      exit when not found;
      insert into public.stars (person, reason) values (who, app.star_reason(d.line, d.why)) returning id into this;
      insert into public.star_steps (person, step, star) values (who, d.step, this);
      if not quiet then
        insert into public.inbox_notes (person, kind, data) values (who, 'star_given', jsonb_build_object('count', 1));
      end if;
    end loop;
  end if;
end;
$$;

create function app.earn_all(quiet boolean default false, only_badge uuid default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  p uuid;
begin
  for p in select x.id from public.profiles x where x.closed_at is null loop
    perform app.earn(p, quiet, only_badge);
  end loop;
end;
$$;

-- A check-in, a certificate, a task: their badge comes with it. It never stops what was being saved.
create function app.earn_after()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  o jsonb := case when tg_op in ('UPDATE', 'DELETE') then to_jsonb(old) end;
  n jsonb := case when tg_op in ('INSERT', 'UPDATE') then to_jsonb(new) end;
  r jsonb := coalesce(n, o);
  p uuid;
begin
  begin
    if tg_table_name = 'tasks' then
      for p in select x.person from public.task_people x where x.task = (r ->> 'id')::uuid and x.took
               union select y.person from public.task_to y where y.task = (r ->> 'id')::uuid and y.person is not null loop
        perform app.earn(p);
      end loop;
    elsif tg_table_name = 'task_work' then
      for p in select (r ->> 'person')::uuid where r ->> 'person' is not null
               union select e::uuid from jsonb_array_elements_text(r -> 'people') e loop
        perform app.earn(p);
      end loop;
    elsif r ->> 'person' is not null then
      perform app.earn((r ->> 'person')::uuid);
    end if;
  exception when others then
    raise warning 'badges: %', sqlerrm;
  end;
  return null;
end;
$$;
create trigger workshop_attendance_earn after insert or update of status, how, at or delete on public.workshop_attendance
  for each row execute function app.earn_after();
create trigger certificates_earn after insert or update of state on public.certificates
  for each row when (new.state = 'confirmed') execute function app.earn_after();
create trigger tasks_earn after update of status on public.tasks
  for each row when (new.status = 'done') execute function app.earn_after();
create trigger task_work_earn after insert or update of handed_at on public.task_work
  for each row when (new.handed_at is not null) execute function app.earn_after();
-- A workshop that ended, a new club year: once a night.
select cron.schedule('badges', '20 2 * * *', 'select app.earn_all()');

create function app.reads_badges(edit boolean)
returns uuid
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.holds(me, 'badges', true, null) or (not edit and app.holds(me, 'badges', false, null))) then
    raise exception 'This needs the stars and badges power' using errcode = '42501';
  end if;
  return me;
end;
$$;

create function app.titles_of(who uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('name', t.name, 'builtin', t.builtin)) order by t.sort, t.name)
    from public.title_holders h join public.titles t on t.id = h.title
   where h.person = titles_of.who and h.event is null and coalesce(t.builtin, '') <> 'member';
$$;

create function public.badges_admin()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(false);
begin
  return jsonb_build_object(
    'may', app.holds(me, 'badges', true, null),
    'badges', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', b.id, 'name', b.name, 'builtin', b.builtin, 'icon', b.icon, 'picture', b.picture,
               'file', (select f.name from public.files f where f.id = b.picture), 'about', b.about,
               'early', b.early, 'by_hand', b.by_hand, 'rules', b.rules, 'silent', b.silent, 'active', b.active,
               'people', (select count(*) from public.badge_holders h join public.profiles p on p.id = h.person and p.closed_at is null
                           where h.badge = b.id and h.state = 'given')))
             order by b.sort, b.made_at, b.id) from public.badges b), '[]'::jsonb),
    'waiting', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'badge', b.id, 'name', b.name, 'builtin', b.builtin,
               'person', p.id, 'who', p.full_name, 'photo', nullif(p.photo is not null, false),
               'why', h.why, 'day', left(app.clock(h.at), 10)))
             order by h.at desc, lower(p.full_name), b.sort)
        from public.badge_holders h join public.badges b on b.id = h.badge and b.active
        join public.profiles p on p.id = h.person and p.closed_at is null
       where h.state = 'waiting'), '[]'::jsonb),
    'stars', (select jsonb_build_object('mode', r.mode, 'every', r.every, 'most', r.most, 'check_in', r.check_in,
                       'ticket', r.ticket, 'helped', r.helped, 'more', r.more) from app.star_rules r),
    'due', case when (select r.mode from app.star_rules r) <> 'suggest' then '[]'::jsonb else coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'person', p.id, 'who', p.full_name, 'photo', nullif(p.photo is not null, false), 'titles', app.titles_of(p.id),
               'step', d.step, 'points', d.points, 'line', d.line, 'why', d.why, 'day', left(app.clock(d.at), 10)))
             order by d.at desc, lower(p.full_name))
        from public.profiles p cross join lateral (select * from app.star_due(p.id) limit 1) d
       where p.closed_at is null and p.id <> me), '[]'::jsonb) end,
    'workshops', coalesce((
      select jsonb_agg(jsonb_build_object('id', w.id, 'name', w.name) order by w.published_at desc)
        from public.workshops w where w.published_at is not null), '[]'::jsonb));
end;
$$;
comment on function public.badges_admin() is 'P8.01: the badges, what waits to be confirmed, the star rules and the stars to give.';

-- {id?, name, icon, picture?, about?, early, by_hand, rules, silent}
create function public.badge_save(badge jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
  this uuid := (badge ->> 'id')::uuid;
  old public.badges;
  hand boolean := coalesce((badge ->> 'by_hand')::boolean, false);
  asked jsonb := case when hand then '[]'::jsonb else coalesce(badge -> 'rules', '[]') end;
  shown uuid := (badge ->> 'picture')::uuid;
  says text := nullif(btrim(coalesce(badge ->> 'about', '')), '');
begin
  if length(btrim(coalesce(badge ->> 'name', ''))) not between 1 and 60 or length(coalesce(says, '')) > 300 then
    raise exception 'A name of 1 to 60 characters, a text of 300 at most' using errcode = '22023';
  end if;
  if not hand and (not app.valid_badge_rules(asked) or jsonb_array_length(asked) = 0) then
    raise exception 'Not a rule' using errcode = '22023';
  end if;
  if this is not null then
    select * into old from public.badges b where b.id = this for update;
    if not found then raise exception 'No such badge' using errcode = 'P0002'; end if;
  end if;
  if shown is not null and shown is distinct from old.picture and not exists (
       select 1 from public.files f where f.id = shown and f.purpose = 'badge_mark' and f.owner = me) then
    raise exception 'Not a picture sent for a badge' using errcode = '42501';
  end if;
  if this is null then
    insert into public.badges (name, icon, picture, about, early, by_hand, rules, silent, sort, made_by)
    values (btrim(badge ->> 'name'), coalesce(badge ->> 'icon', 'bulb'), shown, says, coalesce((badge ->> 'early')::boolean, false),
            hand, asked, not hand and coalesce((badge ->> 'silent')::boolean, false),
            (select coalesce(max(b.sort), 0) + 1 from public.badges b), me)
    returning id into this;
  else
    update public.badges b
       set name = btrim(badge ->> 'name'), icon = coalesce(badge ->> 'icon', b.icon), picture = shown, about = says,
           early = coalesce((badge ->> 'early')::boolean, false), by_hand = hand, rules = asked,
           silent = not hand and coalesce((badge ->> 'silent')::boolean, false),
           builtin = case when b.name = btrim(badge ->> 'name') and b.about is not distinct from says then b.builtin end
     where b.id = this;
    -- What only the old rule suggested goes; whoever has it keeps it.
    if hand or old.rules is distinct from asked then
      delete from public.badge_holders h where h.badge = this and h.state = 'waiting';
    end if;
  end if;
  if not hand then perform app.earn_all(true, this); end if;
  return this;
end;
$$;
comment on function public.badge_save(jsonb) is 'P8.01: a new badge, or one changed; whoever has it keeps it.';

create function public.badge_active(badge uuid, active boolean)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_badges(true);
  update public.badges b set active = coalesce(badge_active.active, false) where b.id = badge_active.badge;
  if not found then raise exception 'No such badge' using errcode = 'P0002'; end if;
  if badge_active.active then perform app.earn_all(true, badge_active.badge); end if;
end;
$$;
comment on function public.badge_active(uuid, boolean) is 'P8.01: off, nobody gets it any more; whoever has it keeps it.';

create function public.badge_delete(badge uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_badges(true);
  if exists (select 1 from public.badge_holders h where h.badge = badge_delete.badge and h.state = 'given') then
    raise exception 'Someone has it: turn it off instead' using errcode = '55000';
  end if;
  delete from public.badges b where b.id = badge_delete.badge;
  if not found then raise exception 'No such badge' using errcode = 'P0002'; end if;
end;
$$;
comment on function public.badge_delete(uuid) is 'P8.01: deletes a badge nobody has.';

-- picks: [{"badge", "person"}]. Gives what Undo needs.
create function public.badges_decide(picks jsonb, give boolean)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
  this uuid := app.uuid_v7();
  x record;
begin
  if picks is null or jsonb_typeof(picks) <> 'array' or jsonb_array_length(picks) not between 1 and 1000 or give is null then
    raise exception 'Nothing chosen' using errcode = '22023';
  end if;
  for x in select distinct (e ->> 'badge')::uuid as badge, (e ->> 'person')::uuid as person from jsonb_array_elements(picks) e loop
    update public.badge_holders h
       set state = case when give then 'given' else 'passed' end, by = me, decided_at = now(), batch = this, was = h.state
     where h.badge = x.badge and h.person = x.person and h.state = 'waiting';
    -- Someone else was faster.
    if not found then raise exception 'No longer waiting' using errcode = 'P0002'; end if;
    if give then perform app.badge_note(x.badge, x.person, me); end if;
  end loop;
  return this;
end;
$$;
comment on function public.badges_decide(jsonb, boolean) is 'P8.01: confirms what the rules suggested, or not now.';

create function public.badge_give(badge uuid, people uuid[])
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
  this uuid := app.uuid_v7();
  who uuid;
begin
  if not exists (select 1 from public.badges b where b.id = badge_give.badge) then
    raise exception 'No such badge' using errcode = 'P0002';
  end if;
  if coalesce(cardinality(people), 0) not between 1 and 500 then
    raise exception 'Nobody chosen' using errcode = '22023';
  end if;
  if me = any (people) then
    raise exception 'Nobody gives themselves a badge' using errcode = '42501';
  end if;
  if exists (select 1 from unnest(people) u where not exists (select 1 from public.profiles p where p.id = u and p.closed_at is null)) then
    raise exception 'No such open account' using errcode = 'P0002';
  end if;
  for who in select distinct u from unnest(people) u loop
    continue when exists (select 1 from public.badge_holders h where h.badge = badge_give.badge and h.person = who and h.state = 'given');
    insert into public.badge_holders as h (badge, person, state, by, decided_at, batch)
    values (badge_give.badge, who, 'given', me, now(), this)
    on conflict on constraint badge_holders_pkey do update
       set state = 'given', by = me, decided_at = now(), batch = this, was = h.state;
    perform app.badge_note(badge_give.badge, who, me);
  end loop;
  return this;
end;
$$;
comment on function public.badge_give(uuid, uuid[]) is 'P8.01: gives a badge by hand.';

-- As it was, the note too.
create function public.badges_undo(batch uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
begin
  if not exists (select 1 from public.badge_holders h where h.batch = badges_undo.batch and h.by = me) then
    raise exception 'Nothing to undo' using errcode = 'P0002';
  end if;
  delete from public.inbox_notes n using public.badge_holders h
   where h.batch = badges_undo.batch and h.state = 'given' and n.person = h.person and n.kind = 'badge'
     and n.data ->> 'badge' = h.badge::text and n.data ->> 'by' = me::text;
  delete from public.badge_holders h where h.batch = badges_undo.batch and h.was is null;
  update public.badge_holders h set state = h.was, was = null, batch = null,
         by = case when h.was = 'passed' then h.by end, decided_at = case when h.was = 'passed' then h.decided_at end
   where h.batch = badges_undo.batch;
end;
$$;
comment on function public.badges_undo(uuid) is 'P8.01: takes back what was just decided or given.';

create function public.badge_people(badge uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform app.reads_badges(false);
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name, 'photo', nullif(p.photo is not null, false),
             'day', left(app.clock(coalesce(h.decided_at, h.at)), 10), 'by', g.full_name)) order by coalesce(h.decided_at, h.at) desc, lower(p.full_name))
      from public.badge_holders h join public.profiles p on p.id = h.person and p.closed_at is null
      left join public.profiles g on g.id = h.by
     where h.badge = badge_people.badge and h.state = 'given'), '[]'::jsonb);
end;
$$;
comment on function public.badge_people(uuid) is 'P8.01: who has a badge.';

-- Taken back: its rule doesn't give it again this year.
create function public.badge_take(badge uuid, person uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
begin
  update public.badge_holders h
     set state = 'passed', by = me, decided_at = now(), batch = null, was = null
   where h.badge = badge_take.badge and h.person = badge_take.person and h.state = 'given';
  if not found then raise exception 'They don''t have it' using errcode = 'P0002'; end if;
end;
$$;
comment on function public.badge_take(uuid, uuid) is 'P8.01: takes a badge back; the log keeps it.';

-- {mode, every, most, check_in, ticket, helped, more}
create function public.star_rules_save(rules jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
  was jsonb := (select to_jsonb(r) - 'one' from app.star_rules r);
  added jsonb := coalesce(rules -> 'more', '[]');
begin
  if exists (select 1 from jsonb_array_elements(case when jsonb_typeof(added) = 'array' then added else '[0]' end) m
              where jsonb_typeof(m) <> 'object' or coalesce(m ->> 'id', '') !~ '^[a-z0-9-]{1,40}$'
                 or not app.valid_badge_rules(m -> 'rules') or jsonb_array_length(m -> 'rules') = 0) then
    raise exception 'Not a rule' using errcode = '22023';
  end if;
  begin
    update app.star_rules r
       set mode = coalesce(rules ->> 'mode', r.mode), every = coalesce((rules ->> 'every')::int, r.every),
           most = coalesce((rules ->> 'most')::int, r.most), check_in = coalesce((rules ->> 'check_in')::int, r.check_in),
           ticket = coalesce((rules ->> 'ticket')::int, r.ticket), helped = coalesce((rules ->> 'helped')::int, r.helped), more = added
     where r.one;
  exception when check_violation then
    raise exception 'Not a value the rules take' using errcode = '22023';
  end;
  insert into app.audit_log (actor, action, subject, row_id, old, new)
  select me, 'update', 'star_rules', 'one', was, to_jsonb(r) - 'one' from app.star_rules r where to_jsonb(r) - 'one' <> was;
  if (select r.mode from app.star_rules r) = 'give' then perform app.earn_all(true, null); end if;
end;
$$;
comment on function public.star_rules_save(jsonb) is 'P8.01: when a star is suggested or given on its own.';

create function public.star_decide(person uuid, step text, give boolean)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
  d record;
  this uuid;
begin
  if star_decide.person = me then
    raise exception 'Nobody gives themselves a star' using errcode = '42501';
  end if;
  select * into d from app.star_due(star_decide.person) x where x.step = star_decide.step;
  if not found then raise exception 'No longer to give' using errcode = 'P0002'; end if;
  if give then this := public.give_star(star_decide.person, app.star_reason(d.line, d.why), 1); end if;
  insert into public.star_steps (person, step, star, by) values (star_decide.person, star_decide.step, this, me);
end;
$$;
comment on function public.star_decide(uuid, text, boolean) is 'P8.01: gives the star a rule suggested, or not now.';

create function public.star_undo(person uuid, step text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_badges(true);
  gone uuid;
begin
  delete from public.star_steps s where s.person = star_undo.person and s.step = star_undo.step and s.by = me returning s.star into gone;
  if not found then raise exception 'Nothing to undo' using errcode = 'P0002'; end if;
  if gone is not null then
    update public.stars s set taken_back_at = now(), taken_back_by = me where s.id = gone and s.taken_back_at is null;
    delete from public.inbox_notes n where n.id = (
      select i.id from public.inbox_notes i where i.person = star_undo.person and i.kind = 'star_given' and i.data ->> 'by' = me::text
       order by i.id desc limit 1);
  end if;
end;
$$;
comment on function public.star_undo(uuid, text) is 'P8.01: takes back what was just decided.';

-- What everyone sees of someone's badges: when, never which rule.
create function app.badges_of(who uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', b.id, 'name', b.name, 'builtin', b.builtin, 'icon', b.icon, 'picture', b.picture, 'about', b.about,
           'day', left(app.clock(h.at), 10), 'by', case when h.why is null then g.full_name end))
         order by h.at, b.sort)
    from public.badge_holders h join public.badges b on b.id = h.badge
    left join public.profiles g on g.id = h.by
   where h.person = badges_of.who and h.state = 'given';
$$;

create function public.my_badges()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then raise exception 'Signed in only' using errcode = '42501'; end if;
  return jsonb_build_object(
    'stars', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                 'count', s.count, 'day', left(app.clock(s.given_at), 10), 'by', g.full_name)) order by s.given_at desc)
               from public.stars s left join public.profiles g on g.id = s.given_by
              where s.person = me and s.taken_back_at is null), '[]'::jsonb),
    'badges', coalesce((select jsonb_agg(x || jsonb_build_object('people', (
                 select count(*) from public.badge_holders h join public.profiles p on p.id = h.person and p.closed_at is null
                  where h.badge = (x ->> 'id')::uuid and h.state = 'given')) order by n)
               from jsonb_array_elements(app.badges_of(me)) with ordinality as e (x, n)), '[]'::jsonb),
    'get', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                 'id', b.id, 'name', b.name, 'builtin', b.builtin, 'icon', b.icon, 'picture', b.picture, 'about', b.about,
                 'rules', case when not b.by_hand then (
                    select jsonb_agg(r || jsonb_strip_nulls(jsonb_build_object('place', (
                      select w.name from public.workshops w where w.id::text = r ->> 'at'))) order by n)
                      from jsonb_array_elements(b.rules) with ordinality as e (r, n)) end)) order by b.sort, b.made_at)
               from public.badges b
              where b.active and b.early and not exists (
                select 1 from public.badge_holders h where h.badge = b.id and h.person = me and h.state = 'given')), '[]'::jsonb));
end;
$$;
comment on function public.my_badges() is 'P8.01: my stars, my badges and those still to get.';

-- P0.49: the points are counted now.
create or replace function public.person_stars(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  sees_stars boolean := app.holds(me, 'badges', false, null) or app.holds(me, 'badges', true, null);
  sees_points boolean := app.holds(me, 'points', false, null) or app.holds(me, 'points', true, null);
begin
  if me is null or not (sees_stars or sees_points) then
    raise exception 'Points and stars need the points or the stars and badges power' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = target) then
    raise exception 'No such account' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'points', case when sees_points then (
      select jsonb_build_object(
               'checkins', count(*) filter (where d.kind = 'check_in'), 'checkin_points', count(*) filter (where d.kind = 'check_in') * max(r.check_in),
               'tickets', count(*) filter (where d.kind = 'ticket'), 'ticket_points', count(*) filter (where d.kind = 'ticket') * max(r.ticket),
               'volunteering', count(*) filter (where d.kind = 'helped'), 'volunteering_points', count(*) filter (where d.kind = 'helped') * max(r.helped))
        from app.star_rules r left join app.deeds(target) d on true) end,
    'stars', case when sees_stars then coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', s.id, 'count', s.count, 'by', g.full_name,
        'at', to_char(s.given_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')))
        order by s.given_at desc)
      from public.stars s left join public.profiles g on g.id = s.given_by
      where s.person = target and s.taken_back_at is null), '[]'::jsonb) end,
    'gives', app.holds(me, 'badges', true, null)));
end;
$$;

-- The server's: a badge's own mark.
create function public.badge_mark_place(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$ select viewer is not null and app.holds(viewer, 'badges', true, null) $$;
comment on function public.badge_mark_place(uuid) is 'P8.01: whether they may send a badge''s mark; the server asks.';

create function public.badge_mark_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not coalesce(public.badge_mark_place(viewer), false) then return null; end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
  values (file ->> 'drive_id', file ->> 'thumb', file ->> 'name', file ->> 'mime', (file ->> 'size')::bigint, 'badge_mark', viewer)
  returning id into made;
  return made;
end;
$$;
comment on function public.badge_mark_add(uuid, jsonb) is 'P8.01: records a mark that was sent; the server asks.';

create function public.badge_mark_file(viewer uuid, picture uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('thumb', f.thumb_drive_id, 'file', f.drive_id, 'mime', f.mime)
    from public.files f
   where f.id = badge_mark_file.picture and f.purpose = 'badge_mark' and badge_mark_file.viewer is not null
     and (f.owner = badge_mark_file.viewer or exists (select 1 from public.badges b where b.picture = f.id));
$$;
comment on function public.badge_mark_file(uuid, uuid) is 'P8.01: where a mark is, for whoever is signed in; the server asks.';

-- Marks no badge has: replaced, or sent a day ago and never saved.
create function public.badge_marks_unused(viewer uuid, gone uuid[] default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if not coalesce(public.badge_mark_place(viewer), false) then return null; end if;
  if gone is not null then
    delete from public.files f where f.id = any (gone) and f.purpose = 'badge_mark'
       and not exists (select 1 from public.badges b where b.picture = f.id);
    return '[]'::jsonb;
  end if;
  return coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', f.id, 'file', f.drive_id, 'thumb', f.thumb_drive_id)))
    from (select * from public.files x where x.purpose = 'badge_mark' and x.created_at < now() - interval '1 day'
             and not exists (select 1 from public.badges b where b.picture = x.id) order by x.created_at limit 50) f), '[]'::jsonb);
end;
$$;
comment on function public.badge_marks_unused(uuid, uuid[]) is 'P8.01: marks that go to the Drive''s trash; the server asks.';

create or replace function public.public_profile(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  p public.profiles;
begin
  if me is null then
    raise exception 'Signed in only' using errcode = '42501';
  end if;
  select * into p from public.profiles where id = target and closed_at is null;
  if not found then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', p.id,
    'full_name', p.full_name,
    'username', p.username,
    'photo', p.photo is not null,
    'titles', coalesce((
      select jsonb_agg(jsonb_build_object('name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
      from public.title_holders h join public.titles t on t.id = h.title
      where h.person = p.id and h.event is null), '[]'::jsonb),
    'level', (
      select a.value #>> '{}' from public.profile_answers a
      join public.profile_questions q on q.id = a.question
      where a.person = p.id and q.key = 'level'),
    -- Joined the club when an admin filled it in, else the account's day (as People).
    'since', coalesce((
      select (a.value #>> '{}') || '-01'
      from public.admin_answers a join public.admin_fields f on f.id = a.field
      where a.person = p.id and f.key = 'joined'),
      to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')),
    -- Only what they made public; phone and email values come from the account.
    'contacts', coalesce((
      select jsonb_agg(jsonb_build_object('kind', c.kind, 'value',
          case c.kind
            when 'phone' then p.phone
            when 'email' then (select u.email from auth.users u where u.id = p.id)
            else c.value end)
        order by array_position(array['email','phone','linkedin','instagram','telegram','github'], c.kind))
      from public.contacts c
      where c.person = p.id and c.public
        and coalesce(case c.kind when 'phone' then p.phone
          when 'email' then (select u.email from auth.users u where u.id = p.id)
          else c.value end, '') <> ''), '[]'::jsonb),
    -- Each star's day, never what it was for (R151); none shows nothing.
    'stars', app.star_days(p.id),
    -- In public, the badges carry the reason (R151); none shows nothing.
    'badges', app.badges_of(p.id),
    -- The people power (view) opens the admin view (P0.31) from here.
    'admin_view', app.holds(me, 'people', false, null)
  ));
end;
$$;

-- What the club starts with. On a team and Builder join with phase 6, which has those.
insert into public.badges (name, builtin, icon, about, early, rules, silent, sort) values
  ('Came to a workshop', 'came', 'bulb', 'Came to a Wameedh workshop and checked in.', true,
   '[{"when": "scan", "at": "workshop", "times": 1, "year": false}]', true, 1),
  ('Regular', 'regular', 'check', null, true, '[{"when": "check_in", "at": "any", "times": 10, "year": true}]', false, 2),
  ('Certified', 'certified', 'certificate', null, true, '[{"when": "certificate", "at": "any", "times": 1, "year": false}]', false, 3),
  ('Helping hand', 'helping', 'people', null, true, '[{"when": "helped", "at": "any", "times": 1, "year": false}]', false, 4);
select app.earn_all(true);

do $do$
declare
  f regprocedure;
begin
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where (n.nspname = 'app' and p.proname in ('badge_whens', 'valid_badge_rules', 'club_year', 'deeds', 'met', 'badge_note',
                     'star_due', 'star_reason', 'earn', 'earn_all', 'earn_after', 'reads_badges', 'titles_of', 'badges_of'))
               or (n.nspname = 'public' and p.proname in ('badges_admin', 'badge_save', 'badge_active', 'badge_delete', 'badges_decide',
                     'badge_give', 'badges_undo', 'badge_people', 'badge_take', 'star_rules_save', 'star_decide', 'star_undo', 'my_badges',
                     'badge_mark_place', 'badge_mark_add', 'badge_mark_file', 'badge_marks_unused')) loop
    execute format('revoke all on function %s from public, anon, authenticated', f);
    if f::text ~ 'badge_mark' then
      execute format('grant execute on function %s to service_role', f);
    elsif f::text !~ '^app\.' then
      execute format('grant execute on function %s to authenticated', f);
    end if;
  end loop;
end;
$do$;

-- The audit log and a person's log say what happened to badges (as in 20261216050000, with them).
create or replace function app.audit_json(target uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce((
    select jsonb_agg(e order by (e ->> 'id')::bigint desc)
    from (
      select jsonb_strip_nulls(jsonb_build_object(
        'id', l.id,
        'at', to_char(l.at at time zone 'Africa/Algiers', 'YYYY-MM-DD HH24:MI'),
        'by', (select a.full_name from public.profiles a where a.id = l.actor),
        'person', (select p.full_name from public.profiles p where p.id = l.person),
        'kind', k.kind,
        'title', case when l.subject in ('title_holders', 'title_powers') then
                   (select t.name from public.titles t where t.id = (coalesce(l.new, l.old) ->> 'title')::uuid)
                 when l.subject = 'badge_holders' then coalesce(
                   (select b.name from public.badges b where b.id = (coalesce(l.new, l.old) ->> 'badge')::uuid),
                   (select d.old ->> 'name' from app.audit_log d where d.subject = 'badges' and d.action = 'delete'
                       and d.old ->> 'id' = coalesce(l.new, l.old) ->> 'badge' limit 1))
                 when l.subject in ('titles', 'badges') then coalesce(l.new, l.old) ->> 'name' end,
        'builtin', case when l.subject in ('title_holders', 'title_powers') then
                   (select t.builtin from public.titles t where t.id = (coalesce(l.new, l.old) ->> 'title')::uuid)
                 when l.subject = 'badge_holders' then
                   (select b.builtin from public.badges b where b.id = (coalesce(l.new, l.old) ->> 'badge')::uuid)
                 when l.subject in ('titles', 'badges') then coalesce(l.new, l.old) ->> 'builtin' end,
        'old_title', case when l.subject = 'titles' and l.action = 'update'
                       and l.old ->> 'name' is distinct from l.new ->> 'name' then l.old ->> 'name' end,
        'power', coalesce(l.new, l.old) ->> 'power',
        'event', case when l.subject = 'person_powers' then (coalesce(l.new, l.old) ->> 'event') is not null end,
        'old_view', (l.old ->> 'can_view')::boolean,
        'old_edit', (l.old ->> 'can_edit')::boolean,
        'view', (l.new ->> 'can_view')::boolean,
        'edit', (l.new ->> 'can_edit')::boolean,
        'until', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'until' end,
        'reason', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'reason'
                       when l.subject = 'profile_answers' then l.new ->> 'reason'
                       when l.subject = 'profiles' then l.new ->> 'closed_reason'
                       when l.subject = 'admin_answers' then l.new ->> 'reason'
                       when l.subject = 'stars' then coalesce(l.new, l.old) ->> 'reason' end,
        'year', (l.new ->> 'start_year')::int,
        'question', case when l.subject = 'profile_answers' then l.new -> 'question' end,
        'note', case when app.is_app_admin((select auth.uid())) then
                  (select n.note from app.log_notes n where n.entry = l.id) end)) as e
      from app.audit_log l
      cross join lateral (select case
        when l.subject = 'title_holders' and l.action = 'insert' then 'title_given'
        when l.subject = 'title_holders' and l.action = 'delete' then 'title_taken'
        when l.subject = 'person_powers' and l.action = 'insert' then 'power_given'
        when l.subject = 'person_powers' and l.action = 'update' then 'power_changed'
        when l.subject = 'person_powers' and l.action = 'delete' then 'power_taken'
        when l.subject = 'titles' and l.action = 'insert' then 'title_created'
        when l.subject = 'titles' and l.action = 'update' then 'title_edited'
        when l.subject = 'titles' and l.action = 'delete' then 'title_deleted'
        when l.subject = 'title_powers' then 'title_powers'
        when l.subject = 'suspensions' and l.action = 'insert' and (l.new ->> 'banned')::boolean then 'banned'
        when l.subject = 'suspensions' and l.action = 'insert' then 'suspended'
        when l.subject = 'suspensions' and l.action = 'update'
             and l.old ->> 'ended_at' is null and l.new ->> 'ended_at' is not null then 'suspension_ended'
        when l.subject = 'profiles' and l.old ->> 'closed_at' is null and l.new ->> 'closed_at' is not null then 'account_closed'
        when l.subject = 'profiles' and l.old ->> 'closed_at' is not null and l.new ->> 'closed_at' is null then 'account_reopened'
        when l.subject = 'past_mandates' and l.action = 'insert' then 'board_saved'
        when l.subject = 'profile_answers' and l.action = 'unlock' then 'answer_unlocked'
        when l.subject = 'stars' and l.action = 'insert' then 'star_given'
        when l.subject = 'stars' and l.action = 'update'
             and l.old ->> 'taken_back_at' is null and l.new ->> 'taken_back_at' is not null then 'star_taken_back'
        when l.subject = 'badge_holders' and l.new ->> 'state' = 'given' and l.old ->> 'state' is distinct from 'given' then 'badge_given'
        when l.subject = 'badge_holders' and l.old ->> 'state' = 'given' and l.new ->> 'state' is distinct from 'given' then 'badge_taken'
        when l.subject = 'badges' and l.action = 'insert' then 'badge_created'
        when l.subject = 'badges' and l.action = 'update' then 'badge_edited'
        when l.subject = 'badges' and l.action = 'delete' then 'badge_deleted'
        when l.subject = 'star_rules' then 'star_rules_changed'
        when l.subject = 'admin_answers' and l.action in ('insert', 'update')
             and (l.old -> 'value') is distinct from (l.new -> 'value')
             and (select f.key from public.admin_fields f where f.id = (l.new ->> 'field')::uuid) = 'no_posts'
          then case when (l.new ->> 'value')::boolean then 'posts_on' else 'posts_off' end
      end as kind) k
      -- Reading a suspension's message (seen_at) and other quiet updates aren't shown.
      where k.kind is not null and (target is null or l.person = target)
      order by l.id desc
      limit 500) x), '[]'::jsonb);
$$;
