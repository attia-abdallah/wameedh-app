-- P8.05, P8.06, P8.09, P8.11 The year recap (R86, R103, R104, R122 to R127; vision 6.2).
-- * A template is a list of screens for some people: a batch, a title, chosen people, or
--   everyone else. Someone who fits two gets the one higher in the list.
-- * Preparing writes each person's numbers and moments down, so a recap stays what it was;
--   sending puts it in their inbox and in Me. Someone with nothing this year gets none.
-- * One person's screens can be changed on top, before or after sending (app.recap_edits).
-- * Pictures are never written down with a recap: each time it opens, only those the person may
--   see now are there. Someone who doesn't want to appear in posts gets no picture screens.
-- * What phase 6 brings (a project, a competition, a team) joins app.recap_moments,
--   app.recap_facts and the kinds of app.recap_fits; nothing else changes.
-- Errors: 42501, 22023, P0002, 55000.

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''badge_mark''::text', '''badge_mark''::text, ''recap_back''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

-- What a number can be. Projects join with phase 6.
create function app.recap_stats()
returns text[]
language sql
immutable
set search_path = ''
as $$ select array['evenings', 'workshops', 'hours', 'tasks', 'tickets', 'certificates', 'took', 'borrowed', 'streak', 'points', 'stars'] $$;

-- A screen: {id, kind, name?, back, file?, layers}. A layer: {id, kind, ...}. "say" is one of the
-- app's own sentences, in the reader's language, until someone writes a text of their own.
create function app.valid_recap(screens jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select coalesce(jsonb_typeof(screens) = 'array' and jsonb_array_length(screens) between 1 and 30
     and length(screens::text) <= 60000 and not exists (
    select 1 from jsonb_array_elements(case when jsonb_typeof(screens) = 'array' then screens else '[]' end) s
     where jsonb_typeof(s) <> 'object'
        or not coalesce(s ->> 'id' ~ '^[a-z0-9-]{1,40}$', false)
        or not coalesce(s ->> 'kind' in ('opening', 'year', 'numbers', 'stars', 'pictures', 'picture', 'took', 'light', 'own'), false)
        or not coalesce(s ->> 'back' in ('plain', 'trace', 'file'), false)
        or (s ? 'name' and length(btrim(s ->> 'name')) not between 1 and 60)
        or (s ? 'file' and not coalesce(s ->> 'file' ~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$', false))
        or (s ->> 'back' = 'file' and not s ? 'file')
        or jsonb_typeof(s -> 'layers') is distinct from 'array'
        or jsonb_array_length(case when jsonb_typeof(s -> 'layers') = 'array' then s -> 'layers' else '[]' end) > 12
        or exists (
          select 1 from jsonb_array_elements(case when jsonb_typeof(s -> 'layers') = 'array' then s -> 'layers' else '[]' end) l
           where jsonb_typeof(l) <> 'object'
              or not coalesce(l ->> 'id' ~ '^[a-z0-9-]{1,40}$', false)
              or not coalesce(l ->> 'kind' in ('text', 'number', 'pictures', 'trace', 'bulb', 'moments'), false)
              or (l ->> 'kind' = 'text' and not coalesce(l ->> 'say' ~ '^[a-z-]{1,30}$' or length(btrim(l ->> 'text')) between 1 and 400, false))
              or (l ->> 'kind' = 'number' and not coalesce(l ->> 'stat' = any (app.recap_stats()) and l ->> 'as' in ('number', 'stars'), false))
              or (l ->> 'kind' = 'number' and l ->> 'as' = 'stars' and l ->> 'stat' <> 'stars')
              or (l ->> 'kind' = 'pictures' and not coalesce(l ->> 'what' in ('in', 'one', 'took', 'chosen'), false))
              or (l ? 'items' and (jsonb_typeof(l -> 'items') <> 'array' or jsonb_array_length(case when jsonb_typeof(l -> 'items') = 'array' then l -> 'items' else '[]' end) > 12
                   or exists (select 1 from jsonb_array_elements_text(case when jsonb_typeof(l -> 'items') = 'array' then l -> 'items' else '[]' end) i
                               where i !~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$')))
              or (l ? 'count' and not coalesce(l ->> 'count' ~ '^([1-9]|1[0-2])$', false))
              or not coalesce(l ->> 'style' in ('display', 'title', 'heading', 'body', 'caption'), l -> 'style' is null)
              or not coalesce(l ->> 'colour' in ('ink', 'copy', 'muted', 'light'), l -> 'colour' is null)
              or not coalesce(l ->> 'anim' in ('rise', 'count', 'stars', 'fade', 'pile', 'none'), l -> 'anim' is null)
              or not coalesce(l ->> 'starts' in ('trace', 'after'), l -> 'starts' is null)
              or not coalesce(l ->> 'delay' in ('0', '2', '5', '10'), l -> 'delay' is null)
              or (l ? 'at' and not coalesce(jsonb_typeof(l -> 'at') = 'array' and jsonb_array_length(l -> 'at') = 3
                   and l #>> '{at,0}' ~ '^([0-9]{1,2}|100)$' and l #>> '{at,1}' ~ '^([0-9]{1,2}|100)$' and l #>> '{at,2}' ~ '^([1-9][0-9]|100)$', false)))
  ), false);
$$;

create table public.recap_years (
  year int primary key check (year between 2010 and 2100),
  state text not null default 'draft' check (state in ('draft', 'preparing', 'ready', 'sent')),
  send_on timestamptz,
  -- None: forever.
  visible_from date,
  visible_until date,
  total int not null default 0,
  done int not null default 0,
  prepared_at timestamptz,
  sent_at timestamptz,
  sent_to int,
  -- The last sending didn't go through.
  failed boolean not null default false,
  check (visible_from is null or visible_until is null or visible_until >= visible_from)
);
comment on table public.recap_years is 'P8.06: a year''s recaps, when they go out and how long they stay; read and written by the functions only.';

create table public.recap_templates (
  id uuid primary key default app.uuid_v7(),
  year int not null references public.recap_years (year) on delete cascade,
  -- None: everyone else, said in three languages.
  name text check (length(btrim(name)) between 1 and 60),
  who text not null check (who in ('batch', 'title', 'people', 'rest')),
  batch int check (batch between 1990 and 2100),
  title uuid references public.titles (id) on delete cascade,
  people uuid[],
  screens jsonb not null check (app.valid_recap(screens)),
  sort int not null default 0,
  changed_by uuid references public.profiles (id) on delete set null,
  changed_at timestamptz not null default now(),
  check ((who = 'batch') = (batch is not null) and (who = 'title') = (title is not null) and (who = 'people') = (people is not null)),
  check (who = 'rest' or name is not null)
);
create unique index recap_templates_rest on public.recap_templates (year) where who = 'rest';
create index recap_templates_year on public.recap_templates (year, sort);
create index recap_templates_title on public.recap_templates (title);
create index recap_templates_changed_by on public.recap_templates (changed_by);
comment on table public.recap_templates is 'P8.11: what a recap shows, for whom; read and written by the functions only.';

create table public.recaps (
  year int not null references public.recap_years (year) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  template uuid references public.recap_templates (id) on delete set null,
  -- None yet: waiting to be made.
  facts jsonb,
  primary key (year, person)
);
create index recaps_person on public.recaps (person);
create index recaps_template on public.recaps (template);
comment on table public.recaps is 'P8.06: who gets a recap and what they did that year; read and written by the functions only.';

create table public.recap_edits (
  year int not null references public.recap_years (year) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  screens jsonb not null check (app.valid_recap(screens)),
  changed_by uuid references public.profiles (id) on delete set null,
  changed_at timestamptz not null default now(),
  primary key (year, person)
);
create index recap_edits_person on public.recap_edits (person);
create index recap_edits_changed_by on public.recap_edits (changed_by);
comment on table public.recap_edits is 'P8.09: one person''s screens, changed on top of their template; read and written by the functions only.';

alter table public.recap_years enable row level security;
alter table public.recap_templates enable row level security;
alter table public.recaps enable row level security;
alter table public.recap_edits enable row level security;
revoke all on public.recap_years, public.recap_templates, public.recaps, public.recap_edits
  from public, anon, authenticated, service_role;
create trigger recap_templates_audit after insert or update or delete on public.recap_templates
  for each row execute function app.audit();
create trigger recap_edits_audit after insert or update or delete on public.recap_edits
  for each row execute function app.audit();

-- What the app starts a year with (305:44961 and on). The light is two steps: the bulb, then thank you.
create function app.recap_first()
returns jsonb
language sql
immutable
set search_path = ''
as $$
  select '[
    {"id": "opening", "kind": "opening", "back": "trace", "layers": [
      {"id": "title", "kind": "text", "say": "opening", "style": "display", "colour": "ink", "anim": "rise", "starts": "trace", "delay": 0},
      {"id": "line", "kind": "text", "say": "opening-line", "style": "body", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0}]},
    {"id": "year", "kind": "year", "back": "trace", "layers": [
      {"id": "moments", "kind": "moments", "anim": "rise", "starts": "trace", "delay": 0}]},
    {"id": "numbers", "kind": "numbers", "back": "trace", "layers": [
      {"id": "evenings", "kind": "number", "stat": "evenings", "as": "number", "anim": "count", "starts": "trace", "delay": 0},
      {"id": "hours", "kind": "number", "stat": "hours", "as": "number", "anim": "count", "starts": "trace", "delay": 0},
      {"id": "tasks", "kind": "number", "stat": "tasks", "as": "number", "anim": "count", "starts": "trace", "delay": 0}]},
    {"id": "stars", "kind": "stars", "back": "trace", "layers": [
      {"id": "stars", "kind": "number", "stat": "stars", "as": "stars", "anim": "stars", "starts": "trace", "delay": 0}]},
    {"id": "pictures", "kind": "pictures", "back": "trace", "layers": [
      {"id": "title", "kind": "text", "say": "pictures", "style": "title", "colour": "ink", "anim": "rise", "starts": "trace", "delay": 0},
      {"id": "sheet", "kind": "pictures", "what": "in", "count": 6, "anim": "rise", "starts": "after", "delay": 0}]},
    {"id": "picture", "kind": "picture", "back": "trace", "layers": [
      {"id": "one", "kind": "pictures", "what": "one", "count": 1, "anim": "rise", "starts": "trace", "delay": 0},
      {"id": "line", "kind": "text", "say": "picture", "style": "heading", "colour": "ink", "anim": "rise", "starts": "after", "delay": 0}]},
    {"id": "took", "kind": "took", "back": "trace", "layers": [
      {"id": "title", "kind": "text", "say": "took", "style": "title", "colour": "ink", "anim": "rise", "starts": "trace", "delay": 0},
      {"id": "sheet", "kind": "pictures", "what": "took", "count": 3, "anim": "rise", "starts": "after", "delay": 0},
      {"id": "line", "kind": "text", "say": "took-line", "style": "body", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0}]},
    {"id": "light", "kind": "light", "back": "trace", "layers": [
      {"id": "thanks", "kind": "text", "say": "thanks", "style": "display", "colour": "ink", "anim": "rise", "starts": "after", "delay": 0},
      {"id": "line", "kind": "text", "say": "thanks-line", "style": "heading", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0}]}
  ]'::jsonb;
$$;

create function app.reads_recap(edit boolean)
returns uuid
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.holds(me, 'points', true, null) or (not edit and app.holds(me, 'points', false, null))) then
    raise exception 'This needs the points power' using errcode = '42501';
  end if;
  return me;
end;
$$;

-- A year is there from the first time somebody opens it: with last year's templates, or the first one.
create function app.recap_open(y int)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if y is null or y not between 2010 and app.mandate_now() then
    raise exception 'Not a year of the club' using errcode = '22023';
  end if;
  insert into public.recap_years (year) values (y) on conflict do nothing;
  if not found then return; end if;
  insert into public.recap_templates (year, name, who, batch, title, people, screens, sort)
  select y, t.name, t.who, t.batch, t.title, t.people, t.screens, t.sort
    from public.recap_templates t
   where t.year = (select max(x.year) from public.recap_years x where x.year < y);
  if not found then
    insert into public.recap_templates (year, who, screens) values (y, 'rest', app.recap_first());
  end if;
end;
$$;

-- The year someone's bac is from: the start of their student ID.
create function app.batch_of(who uuid)
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select left(a.value #>> '{}', 4)::int
    from public.profile_answers a join public.profile_questions q on q.id = a.question and q.key = 'student_id'
   where a.person = batch_of.who and a.value #>> '{}' ~ '^(19|20)[0-9]{10}$';
$$;

create function app.recap_fits(t public.recap_templates, who uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case t.who
    when 'rest' then true
    when 'batch' then app.batch_of(recap_fits.who) is not distinct from t.batch
    when 'people' then recap_fits.who = any (t.people)
    when 'title' then exists (
      select 1 from public.title_holders h where h.person = recap_fits.who and h.title = t.title and h.event is null)
    end;
$$;

create function app.recap_template_of(y int, who uuid)
returns uuid
language sql
stable
security definer
set search_path = ''
as $$
  select t.id from public.recap_templates t
   where t.year = recap_template_of.y and app.recap_fits(t, recap_template_of.who)
   order by t.who = 'rest', t.sort, t.id limit 1;
$$;

create function app.no_posts(who uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$ select exists (select 1 from public.admin_answers a join public.admin_fields f on f.id = a.field
                      where a.person = no_posts.who and f.key = 'no_posts' and a.value = 'true'::jsonb) $$;

-- The year's pictures someone is on, or took, that they may see; the best first, one album
-- after the other, so that six of them tell the whole year.
create function app.recap_media(who uuid, y int, took boolean)
returns table (id uuid, kind text, seconds int, day date, album text, rank bigint)
language sql
stable
security definer
set search_path = ''
as $$
  with mine as materialized (
    select i.id, i.kind, i.seconds, i.album, i.rating, i.created_at, app.media_day(i) as day
      from public.media_items i
     where not i.hidden
       and case when took then i.photographer = recap_media.who
                else exists (select 1 from public.media_tags g where g.item = i.id and g.person = recap_media.who) end
       and app.sees_media(recap_media.who, i)
  ), year as (
    select m.*, row_number() over (partition by m.album order by m.rating nulls last, m.created_at, m.id) as nth
      from mine m where app.club_year((m.day + time '12:00') at time zone 'Africa/Algiers') = recap_media.y
  )
  select v.id, v.kind, v.seconds, v.day, coalesce(w.name, a.name),
         row_number() over (order by v.nth, v.rating nulls last, v.day, v.id)
    from year v join public.media_albums a on a.id = v.album left join public.workshops w on w.id = a.workshop;
$$;

-- What the year on the trace can say, each once: {kind, at, place, n, room}.
create function app.recap_moments(who uuid, y int)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with came as (
    select s.day, coalesce(t.at, (s.day + coalesce(s.starts, time '12:00')) at time zone 'Africa/Algiers') as at, w.name, s.room, w.id
      from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session join public.workshops w on w.id = s.workshop
     where t.person = recap_moments.who and t.status = 'present' and (t.at is not null or s.day is not null)
  ), this as (select * from came c where app.club_year(c.at) = recap_moments.y),
  days as (select count(distinct (c.at at time zone 'Africa/Algiers')::date) as n, min(c.at) as first, max(c.at) as last from this c),
  opens as (
    select 'first' as kind, c.at, c.name as place, null::bigint as n, c.room, c.id as workshop,
           not exists (select 1 from came x where x.at < (select d.first from days d)) as ever
      from this c order by c.at limit 1
  ), between_ as (
    select 'certificate' as kind, d.at, d.place, null::bigint as n, d.workshop, 1 as first_of from app.deeds(recap_moments.who) d
     where d.kind = 'certificate' and app.club_year(d.at) = recap_moments.y
    union all
    select 'helped', d.at, d.place,
           (select count(distinct s.day) from public.workshop_sessions s where s.workshop = d.workshop), d.workshop, 2
      from app.deeds(recap_moments.who) d where d.kind = 'helped' and app.club_year(d.at) = recap_moments.y
    union all
    select 'took', (min(m.day) + time '12:00') at time zone 'Africa/Algiers', m.album, count(*), null, 3
      from app.recap_media(recap_moments.who, recap_moments.y, true) m group by m.album
  ), once as (
    select distinct on (coalesce(b.workshop::text, b.place)) b.* from between_ b
     where b.place is not null order by coalesce(b.workshop::text, b.place), b.first_of, b.at
  ), few as (select * from once o order by o.first_of, o.n desc nulls last, o.at limit 3),
  every as (
    select o.kind, o.at, o.place, o.n, o.room, o.ever, 0 as pos from opens o
    union all select s.kind, s.at, s.place, s.n, null, null, 1 from few s
    union all select 'last', d.last, null, d.n, null, null, 2 from days d where d.n > 1
  )
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'kind', e.kind, 'day', left(app.clock(e.at), 10), 'place', e.place, 'n', e.n, 'room', e.room,
           'ever', nullif(e.ever, false))) order by e.pos, e.at), '[]'::jsonb) from every e;
$$;

-- Whether someone has anything to tell of a year.
create function app.recap_has(who uuid, y int)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from app.deeds(recap_has.who) d where app.club_year(d.at) = recap_has.y)
      or exists (select 1 from public.stars s where s.person = recap_has.who and s.taken_back_at is null and app.club_year(s.given_at) = recap_has.y)
      or exists (select 1 from public.loans l join public.borrowers b on b.id = l.borrower where b.person = recap_has.who and app.club_year(l.lent_at) = recap_has.y)
      or exists (select 1 from app.recap_media(recap_has.who, recap_has.y, true))
      or (not app.no_posts(recap_has.who) and exists (select 1 from app.recap_media(recap_has.who, recap_has.y, false)));
$$;

-- What someone did in a year; null when there is nothing at all.
create function app.recap_facts(who uuid, y int)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with d as materialized (select * from app.deeds(recap_facts.who) x where app.club_year(x.at) = recap_facts.y),
  came as materialized (
    select (coalesce(t.at, (s.day + coalesce(s.starts, time '12:00')) at time zone 'Africa/Algiers') at time zone 'Africa/Algiers')::date as day,
           coalesce(t.at, (s.day + coalesce(s.starts, time '12:00')) at time zone 'Africa/Algiers') as at,
           s.workshop, extract(epoch from (s.ends - s.starts)) / 3600 as hours
      from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
     where t.person = recap_facts.who and t.status = 'present' and (t.at is not null or s.day is not null)
  ), c as (select * from came x where app.club_year(x.at) = recap_facts.y),
  -- Weeks in a row with a check-in; a week starts on Saturday, as 2000-01-01 was.
  weeks as (select distinct (x.day - date '2000-01-01') / 7 as w from c x),
  runs as (select count(*) as n from (select w.w - row_number() over (order by w.w) as g from weeks w) r group by r.g),
  n as (
    select
      (select count(distinct x.day) from c x) as evenings,
      (select count(distinct x.workshop) from c x) as workshops,
      (select round(sum(x.hours)) from c x) as hours,
      (select count(*) from d where d.kind in ('ticket', 'handed_in')) as tasks,
      (select count(*) from d where d.kind = 'ticket') as tickets,
      (select count(*) from d where d.kind = 'certificate') as certificates,
      (select count(*) from app.recap_media(recap_facts.who, recap_facts.y, true)) as took,
      (select sum(i.lent) from public.loans l join public.borrowers b on b.id = l.borrower join public.loan_items i on i.loan = l.id
        where b.person = recap_facts.who and app.club_year(l.lent_at) = recap_facts.y) as borrowed,
      (select max(r.n) from runs r) as streak,
      (select sum(case d.kind when 'check_in' then r.check_in when 'ticket' then r.ticket when 'helped' then r.helped else 0 end)
         from d cross join app.star_rules r) as points,
      (select sum(s.count) from public.stars s
        where s.person = recap_facts.who and s.taken_back_at is null and app.club_year(s.given_at) = recap_facts.y) as stars
  )
  select jsonb_strip_nulls(jsonb_build_object(
           'numbers', (select jsonb_object_agg(e.key, e.value) from jsonb_each(to_jsonb(n)) e where e.value <> 'null'::jsonb and e.value <> '0'::jsonb),
           'moments', app.recap_moments(recap_facts.who, recap_facts.y),
           'first', (select min(x.day) from c x), 'last', (select max(x.day) from c x),
           'most', (select w.name from c x join public.workshops w on w.id = x.workshop group by w.id, w.name having count(*) > 1 order by count(*) desc, min(x.day) limit 1)))
    from n
   where app.recap_has(recap_facts.who, recap_facts.y);
$$;

-- One picture as a recap shows it: where, when, and who else is on it.
create function app.recap_item(who uuid, item uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
           'id', i.id, 'kind', i.kind, 'seconds', i.seconds, 'album', coalesce(w.name, a.name), 'day', app.media_day(i),
           'with', (select jsonb_agg(x.name order by x.at) from (
             select app.first_name(p.full_name) as name, g.created_at as at
               from public.media_tags g join public.profiles p on p.id = g.person and p.closed_at is null
              where g.item = i.id and g.person <> recap_item.who order by g.created_at limit 3) x)))
    from public.media_items i join public.media_albums a on a.id = i.album left join public.workshops w on w.id = a.workshop
   where i.id = recap_item.item;
$$;

-- What a recap shows: the screens, the facts and the pictures the person may see now.
create function app.recap_view(who uuid, y int, screens jsonb, facts jsonb, many int)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  with quiet as (select app.no_posts(recap_view.who) as yes),
  inside as materialized (select m.* from app.recap_media(recap_view.who, recap_view.y, false) m where not (select q.yes from quiet q)),
  took as materialized (select m.* from app.recap_media(recap_view.who, recap_view.y, true) m),
  -- Those somebody chose, still allowed.
  named as (
    select distinct i::uuid as id from jsonb_array_elements(recap_view.screens) s, jsonb_array_elements(s -> 'layers') l,
           jsonb_array_elements_text(coalesce(l -> 'items', '[]')) i
  ), chosen as (
    select n.id from named n join public.media_items i on i.id = n.id
     where not i.hidden and app.sees_media(recap_view.who, i)
       and (not (select q.yes from quiet q) or i.photographer = recap_view.who)
  )
  select jsonb_strip_nulls(jsonb_build_object(
    'year', recap_view.y, 'person', p.id, 'name', p.full_name, 'screens', recap_view.screens, 'facts', recap_view.facts,
    'no_posts', nullif((select q.yes from quiet q), false),
    'pictures', (select count(*) from inside x where x.kind = 'picture'),
    'videos', (select count(*) from inside x where x.kind = 'video'),
    'in', coalesce((select jsonb_agg(app.recap_item(recap_view.who, x.id) order by x.rank) from inside x where x.rank <= recap_view.many), '[]'::jsonb),
    'took', coalesce((select jsonb_agg(app.recap_item(recap_view.who, x.id) order by x.rank) from took x where x.rank <= recap_view.many), '[]'::jsonb),
    'most_took', (select x.album from took x group by x.album having count(*) > 1 order by count(*) desc, x.album limit 1),
    'chosen', coalesce((select jsonb_agg(app.recap_item(recap_view.who, c.id)) from chosen c), '[]'::jsonb),
    'files', (select jsonb_object_agg(f.id, jsonb_build_object('name', f.name, 'video', f.mime like 'video/%'))
                from public.files f where f.purpose = 'recap_back' and f.id::text in (
                  select s ->> 'file' from jsonb_array_elements(recap_view.screens) s))))
    from public.profiles p where p.id = recap_view.who;
$$;

create function public.recap_admin(y int default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_recap(false);
  this int := coalesce(y, app.mandate_now());
  r public.recap_years;
begin
  if y is not null or app.holds(me, 'points', true, null) then perform app.recap_open(this); end if;
  select * into r from public.recap_years x where x.year = this;
  return (
    with who as materialized (
      select p.id, app.recap_template_of(this, p.id) as template
        from public.profiles p where p.closed_at is null and app.recap_has(p.id, this)
    )
    select jsonb_strip_nulls(jsonb_build_object(
      'may', app.holds(me, 'points', true, null), 'year', this, 'now', app.mandate_now(),
      -- The years somebody came: those with a recap to make.
      'years', (select jsonb_agg(z.v order by z.v desc) from (
          select distinct app.club_year((s.day + time '12:00') at time zone 'Africa/Algiers') as v
            from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session where s.day is not null and s.day <= now()::date
          union select app.mandate_now() union select this) z where z.v <= app.mandate_now()),
      'state', coalesce(r.state, 'draft'), 'total', r.total, 'done', r.done, 'sent_to', r.sent_to, 'failed', nullif(r.failed, false),
      'send_on', app.clock(r.send_on), 'from', r.visible_from, 'until', r.visible_until, 'sent_at', app.clock(r.sent_at),
      'people', (select count(*) from who),
      'templates', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                 'id', t.id, 'name', t.name, 'who', t.who, 'batch', t.batch, 'title', t.title, 'picked', to_jsonb(t.people),
                 'title_name', (select x.name from public.titles x where x.id = t.title),
                 'title_builtin', (select x.builtin from public.titles x where x.id = t.title),
                 'people', (select count(*) from who w where w.template = t.id),
                 'screens', t.screens, 'changed', app.clock(t.changed_at))) order by t.who = 'rest', t.sort, t.id)
          from public.recap_templates t where t.year = this), '[]'::jsonb),
      'batches', coalesce((select jsonb_agg(jsonb_build_object('batch', b.b, 'people', b.n) order by b.b desc)
        from (select app.batch_of(p.id) as b, count(*) as n from public.profiles p where p.closed_at is null group by 1) b where b.b is not null), '[]'::jsonb),
      'titles', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin,
                 'people', (select count(*) from public.title_holders h join public.profiles p on p.id = h.person and p.closed_at is null
                             where h.title = t.id and h.event is null))) order by t.sort, t.name)
        from public.titles t where coalesce(t.builtin, '') <> 'member'), '[]'::jsonb),
      'folk', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name, 'photo', nullif(p.photo is not null, false),
                 'gets', nullif(exists (select 1 from who w where w.id = p.id), false))) order by lower(p.full_name), p.id)
        from public.profiles p where p.closed_at is null), '[]'::jsonb))));
end;
$$;
comment on function public.recap_admin(int) is 'P8.06, P8.11: a year''s recaps, their templates and who gets one.';

-- {year, send_on: "2027-06-28T10:00" | null, from, until}; both days null: forever.
create function public.recap_year_save(asked jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  y int := (asked ->> 'year')::int;
begin
  perform app.reads_recap(true);
  perform app.recap_open(y);
  if (asked ->> 'from')::date > (asked ->> 'until')::date or (asked ->> 'from' is null) <> (asked ->> 'until' is null) then
    raise exception 'Two days, the first one first' using errcode = '22023';
  end if;
  update public.recap_years r
     set send_on = case when r.state = 'sent' then r.send_on else (asked ->> 'send_on')::timestamp at time zone 'Africa/Algiers' end,
         visible_from = (asked ->> 'from')::date, visible_until = (asked ->> 'until')::date
   where r.year = y;
end;
$$;
comment on function public.recap_year_save(jsonb) is 'P8.06: when the recaps go out and how long they stay.';

-- Every uploaded background is one of those sent for a recap.
create function app.recap_files_ok(screens jsonb)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select not exists (
    select 1 from jsonb_array_elements(recap_files_ok.screens) s
     where s ? 'file' and not exists (select 1 from public.files f where f.id::text = s ->> 'file' and f.purpose = 'recap_back'));
$$;

-- {id?, year, name, who, batch?, title?, people?, from?: a template's id, screens?}
create function public.recap_template_save(template jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_recap(true);
  this uuid := (template ->> 'id')::uuid;
  y int := (template ->> 'year')::int;
  folk uuid[] := case when template ->> 'who' = 'people' then array(select distinct e::uuid from jsonb_array_elements_text(coalesce(template -> 'people', '[]')) e) end;
  shown jsonb := template -> 'screens';
begin
  if shown is not null and (not app.valid_recap(shown) or not app.recap_files_ok(shown)) then
    raise exception 'Not the screens of a recap' using errcode = '22023';
  end if;
  if this is not null then
    update public.recap_templates t
       set screens = coalesce(shown, t.screens),
           name = case when t.who = 'rest' then t.name else coalesce(nullif(btrim(template ->> 'name'), ''), t.name) end,
           changed_by = me, changed_at = now()
     where t.id = this;
    if not found then raise exception 'No such template' using errcode = 'P0002'; end if;
    return this;
  end if;
  perform app.recap_open(y);
  if length(btrim(coalesce(template ->> 'name', ''))) not between 1 and 60 or not coalesce(template ->> 'who' in ('batch', 'title', 'people'), false)
     or (folk is not null and cardinality(folk) not between 1 and 500) then
    raise exception 'A name, and who gets it' using errcode = '22023';
  end if;
  if shown is null then
    shown := coalesce((select t.screens from public.recap_templates t where t.id = (template ->> 'from')::uuid), app.recap_first());
  end if;
  begin
    insert into public.recap_templates (year, name, who, batch, title, people, screens, sort, changed_by)
    values (y, btrim(template ->> 'name'), template ->> 'who',
            case when template ->> 'who' = 'batch' then (template ->> 'batch')::int end,
            case when template ->> 'who' = 'title' then (template ->> 'title')::uuid end, folk, shown,
            (select coalesce(max(t.sort), 0) + 1 from public.recap_templates t where t.year = y), me)
    returning id into this;
  exception when check_violation or foreign_key_violation then
    raise exception 'A name, and who gets it' using errcode = '22023';
  end;
  return this;
end;
$$;
comment on function public.recap_template_save(jsonb) is 'P8.11: a new template, or one changed; its screens.';

create function public.recap_templates_order(y int, ids uuid[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_recap(true);
  update public.recap_templates t set sort = o.n from unnest(ids) with ordinality o (id, n)
   where t.id = o.id and t.year = y and t.who <> 'rest' and t.sort <> o.n;
end;
$$;
comment on function public.recap_templates_order(int, uuid[]) is 'P8.11: which template comes first for someone who fits two.';

create function public.recap_template_delete(template uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_recap(true);
  if exists (select 1 from public.recap_templates t where t.id = recap_template_delete.template and t.who = 'rest') then
    raise exception 'Everyone else needs one' using errcode = '55000';
  end if;
  -- A recap that was sent keeps what it showed.
  insert into public.recap_edits (year, person, screens)
  select r.year, r.person, t.screens from public.recaps r join public.recap_templates t on t.id = r.template
    join public.recap_years y on y.year = r.year and y.state = 'sent'
   where t.id = recap_template_delete.template on conflict do nothing;
  delete from public.recap_templates t where t.id = recap_template_delete.template;
  if not found then raise exception 'No such template' using errcode = 'P0002'; end if;
end;
$$;
comment on function public.recap_template_delete(uuid) is 'P8.11: deletes a template; who it was for gets the next one that fits.';

-- Makes some of the recaps that wait; true when none is left.
create function app.recap_some(y int, many int)
returns boolean
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  x record;
  did jsonb;
begin
  -- One at a time: the page and the clock may ask together.
  perform 1 from public.recap_years r where r.year = y and r.state = 'preparing' for update;
  if not found then return true; end if;
  for x in select r.person from public.recaps r where r.year = y and r.facts is null order by r.person limit many loop
    did := app.recap_facts(x.person, y);
    if did is null then delete from public.recaps r where r.year = y and r.person = x.person;
    else update public.recaps r set facts = did, template = app.recap_template_of(y, x.person) where r.year = y and r.person = x.person;
    end if;
  end loop;
  update public.recap_years r
     set done = (select count(*) from public.recaps c where c.year = y and c.facts is not null),
         total = (select count(*) from public.recaps c where c.year = y) where r.year = y;
  if exists (select 1 from public.recaps r where r.year = y and r.facts is null) then return false; end if;
  update public.recap_years r set state = 'ready', prepared_at = now() where r.year = y;
  return true;
end;
$$;

-- Starts making them, or goes on; the page asks again until the state is ready.
create function public.recap_prepare(y int)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_recap(true);
  perform app.recap_open(y);
  update public.recap_years r set state = 'preparing', done = 0, total = 0, failed = false where r.year = y and r.state = 'draft';
  if found then
    delete from public.recaps r where r.year = y;
    insert into public.recaps (year, person)
    select y, p.id from public.profiles p where p.closed_at is null and app.recap_has(p.id, y);
    update public.recap_years r set total = (select count(*) from public.recaps c where c.year = y) where r.year = y;
  else
    perform app.recap_some(y, 25);
  end if;
  return (select jsonb_build_object('state', r.state, 'done', r.done, 'total', r.total) from public.recap_years r where r.year = y);
end;
$$;
comment on function public.recap_prepare(int) is 'P8.06: makes the recaps, 25 at a time; the clock goes on when nobody asks.';

create function public.recap_again(y int)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_recap(true);
  update public.recap_years r set state = 'draft', done = 0, total = 0, failed = false where r.year = y and r.state in ('preparing', 'ready');
  if not found then raise exception 'Nothing to start again' using errcode = '55000'; end if;
  delete from public.recaps r where r.year = y;
end;
$$;
comment on function public.recap_again(int) is 'P8.06: back to the templates; what was changed for one person stays.';

create function app.recap_out(y int)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  n int;
begin
  perform 1 from public.recap_years r where r.year = y and r.state = 'ready' for update;
  if not found then return; end if;
  -- Closed since they were made.
  delete from public.recaps r using public.profiles p where r.year = y and p.id = r.person and p.closed_at is not null;
  insert into public.inbox_notes (person, kind, data)
  select r.person, 'recap', jsonb_build_object('year', y) from public.recaps r where r.year = y;
  get diagnostics n = row_count;
  update public.recap_years r set state = 'sent', sent_at = now(), sent_to = n, failed = false where r.year = y;
end;
$$;

create function public.recap_send(y int)
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  perform app.reads_recap(true);
  if not exists (select 1 from public.recap_years r where r.year = y and r.state = 'ready') then
    raise exception 'Not ready' using errcode = '55000';
  end if;
  perform app.recap_out(y);
  return (select r.sent_to from public.recap_years r where r.year = y);
end;
$$;
comment on function public.recap_send(int) is 'P8.06: sends the recaps now, in the inbox and as a notification.';

-- Every minute: what is being made goes on, what is due goes out.
create function app.run_recaps()
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  y record;
begin
  for y in select r.year, r.state from public.recap_years r where r.state = 'preparing' or (r.state = 'ready' and r.send_on <= now()) loop
    if y.state = 'preparing' then
      perform app.recap_some(y.year, 200);
    else
      begin
        perform app.recap_out(y.year);
      exception when others then
        raise warning 'recap: %', sqlerrm;
        update public.recap_years r set failed = true where r.year = y.year;
      end;
    end if;
  end loop;
end;
$$;
select cron.schedule('recaps', '* * * * *', 'select app.run_recaps()');

-- What one person gets, before or after it is sent; {"nothing": true} when there is nothing.
create function public.recap_of(person uuid, y int, template uuid default null)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  p public.profiles;
  r public.recaps;
  t public.recap_templates;
  e public.recap_edits;
  did jsonb;
begin
  perform app.reads_recap(false);
  select * into p from public.profiles x where x.id = recap_of.person;
  if not found then raise exception 'No such person' using errcode = 'P0002'; end if;
  select * into r from public.recaps x where x.person = p.id and x.year = y;
  select * into e from public.recap_edits x where x.person = p.id and x.year = y;
  did := coalesce(r.facts, app.recap_facts(p.id, y));
  if did is null then return jsonb_build_object('person', p.id, 'name', p.full_name, 'year', y, 'nothing', true); end if;
  select * into t from public.recap_templates x
   where x.id = coalesce(recap_of.template, r.template, app.recap_template_of(y, p.id));
  return app.recap_view(p.id, y, case when recap_of.template is null then coalesce(e.screens, t.screens, app.recap_first()) else t.screens end, did, 60)
      || jsonb_strip_nulls(jsonb_build_object('edited', nullif(e.screens is not null, false),
           'posted', (select left(app.clock(x.sent_at), 10) from public.recap_years x where x.year = y and r.person is not null)));
end;
$$;
comment on function public.recap_of(uuid, int, uuid) is 'P8.06, P8.09: one person''s recap as they see it, or with one template.';

-- None: back to their template.
create function public.recap_edit(person uuid, y int, screens jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.reads_recap(true);
begin
  if not exists (select 1 from public.profiles p where p.id = recap_edit.person and p.closed_at is null) then
    raise exception 'No such open account' using errcode = 'P0002';
  end if;
  perform app.recap_open(y);
  if recap_edit.screens is null then
    delete from public.recap_edits e where e.person = recap_edit.person and e.year = y;
    return;
  end if;
  if not app.valid_recap(recap_edit.screens) or not app.recap_files_ok(recap_edit.screens) then
    raise exception 'Not the screens of a recap' using errcode = '22023';
  end if;
  -- Only pictures this person may see.
  if exists (select 1 from jsonb_array_elements(recap_edit.screens) s, jsonb_array_elements(s -> 'layers') l, jsonb_array_elements_text(coalesce(l -> 'items', '[]')) i
              where not exists (select 1 from public.media_items m where m.id = i::uuid and not m.hidden and app.sees_media(recap_edit.person, m))
                and not exists (select 1 from public.recap_edits e where e.person = recap_edit.person and e.year = y and e.screens::text like '%' || i || '%')) then
    raise exception 'A picture they can''t see' using errcode = '22023';
  end if;
  insert into public.recap_edits (year, person, screens, changed_by) values (y, recap_edit.person, recap_edit.screens, me)
  on conflict on constraint recap_edits_pkey do update set screens = excluded.screens, changed_by = me, changed_at = now();
end;
$$;
comment on function public.recap_edit(uuid, int, jsonb) is 'P8.09: one person''s screens, before or after they are sent.';

-- Shown to the person: sent, and within its days.
create function app.recap_shows(y public.recap_years)
returns boolean
language sql
stable
set search_path = ''
as $$
  select y.state = 'sent' and (y.visible_from is null
      or (now() at time zone 'Africa/Algiers')::date between y.visible_from and y.visible_until);
$$;

create function public.my_recaps()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(jsonb_build_object('year', y.year, 'since', left(app.clock(greatest(y.sent_at, y.visible_from::timestamp at time zone 'Africa/Algiers')), 10)) order by y.year desc), '[]'::jsonb)
    from public.recaps r join public.recap_years y on y.year = r.year
   where r.person = (select auth.uid()) and r.facts is not null and app.recap_shows(y);
$$;
comment on function public.my_recaps() is 'P8.06: the recaps I have, for Me; none shows nothing (R103).';

create function public.my_recap(y int)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  r public.recaps;
  w public.recap_years;
begin
  if me is null then raise exception 'Signed in only' using errcode = '42501'; end if;
  select * into w from public.recap_years x where x.year = y;
  select * into r from public.recaps x where x.person = me and x.year = y and x.facts is not null;
  if w.year is null or not app.recap_shows(w) then
    -- Said only when a day is set: nobody is promised one they may not get.
    return jsonb_strip_nulls(jsonb_build_object('year', y, 'waits', true,
      'on', case when w.state is distinct from 'sent' and w.send_on > now() then left(app.clock(w.send_on), 10) end));
  end if;
  if r.person is null then raise exception 'No recap for you' using errcode = 'P0002'; end if;
  return app.recap_view(me, y, coalesce(
    (select e.screens from public.recap_edits e where e.person = me and e.year = y),
    (select t.screens from public.recap_templates t where t.id = r.template), app.recap_first()), r.facts, 12);
end;
$$;
comment on function public.my_recap(int) is 'P8.05: my recap of a year.';

-- The server's: an uploaded background.
create function public.recap_back_place(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$ select viewer is not null and app.holds(viewer, 'points', true, null) $$;
comment on function public.recap_back_place(uuid) is 'P8.11: whether they may send a background; the server asks.';

create function public.recap_back_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not coalesce(public.recap_back_place(viewer), false) then return null; end if;
  insert into public.files (drive_id, thumb_drive_id, name, mime, size, purpose, owner)
  values (file ->> 'drive_id', file ->> 'thumb', file ->> 'name', file ->> 'mime', (file ->> 'size')::bigint, 'recap_back', viewer)
  returning id into made;
  return made;
end;
$$;
comment on function public.recap_back_add(uuid, jsonb) is 'P8.11: records a background that was sent; the server asks.';

create function app.recap_back_used(f uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.recap_templates t, jsonb_array_elements(t.screens) s where s ->> 'file' = f::text)
      or exists (select 1 from public.recap_edits e, jsonb_array_elements(e.screens) s where s ->> 'file' = f::text);
$$;

create function public.recap_back_file(viewer uuid, picture uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('thumb', f.thumb_drive_id, 'file', f.drive_id, 'mime', f.mime)
    from public.files f
   where f.id = recap_back_file.picture and f.purpose = 'recap_back' and recap_back_file.viewer is not null
     and (app.holds(recap_back_file.viewer, 'points', false, null) or app.holds(recap_back_file.viewer, 'points', true, null)
       or exists (select 1 from public.recaps r join public.recap_years y on y.year = r.year
                   left join public.recap_templates t on t.id = r.template
                   left join public.recap_edits e on e.year = r.year and e.person = r.person
                  where r.person = recap_back_file.viewer and app.recap_shows(y)
                    and coalesce(e.screens, t.screens)::text like '%' || f.id || '%'));
$$;
comment on function public.recap_back_file(uuid, uuid) is 'P8.11: where a background is, for whoever has it in their recap; the server asks.';

create function public.recap_backs_unused(viewer uuid, gone uuid[] default null)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
begin
  if not coalesce(public.recap_back_place(viewer), false) then return null; end if;
  if gone is not null then
    delete from public.files f where f.id = any (gone) and f.purpose = 'recap_back' and not app.recap_back_used(f.id);
    return '[]'::jsonb;
  end if;
  return coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', f.id, 'file', f.drive_id, 'thumb', f.thumb_drive_id)))
    from (select * from public.files x where x.purpose = 'recap_back' and x.created_at < now() - interval '1 day'
             and not app.recap_back_used(x.id) order by x.created_at limit 50) f), '[]'::jsonb);
end;
$$;
comment on function public.recap_backs_unused(uuid, uuid[]) is 'P8.11: backgrounds that go to the Drive''s trash; the server asks.';

-- The log says what happened to them (as in 20270203090000, with the recaps).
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
                 when l.subject in ('titles', 'badges', 'recap_templates') then coalesce(l.new, l.old) ->> 'name' end,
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
        'year', case when l.subject in ('recap_templates', 'recap_edits') then (coalesce(l.new, l.old) ->> 'year')::int else (l.new ->> 'start_year')::int end,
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
        when l.subject = 'recap_templates' and l.action = 'insert' and l.new ->> 'who' <> 'rest' then 'recap_template_created'
        when l.subject = 'recap_templates' and l.action = 'delete' then 'recap_template_deleted'
        -- Not the order: nobody's screens changed.
        when l.subject = 'recap_templates' and l.action = 'update' and l.new -> 'screens' <> l.old -> 'screens' then 'recap_template_edited'
        when l.subject = 'recap_edits' then 'recap_edited'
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

do $do$
declare
  f regprocedure;
begin
  for f in select p.oid::regprocedure from pg_proc p join pg_namespace n on n.oid = p.pronamespace
            where (n.nspname = 'app' and (p.proname ~ '^recap_' or p.proname in ('valid_recap', 'reads_recap', 'run_recaps', 'batch_of', 'no_posts')))
               or (n.nspname = 'public' and (p.proname ~ '^recap_' or p.proname in ('my_recaps', 'my_recap'))) loop
    execute format('revoke all on function %s from public, anon, authenticated', f);
    if f::text ~ 'recap_back' then
      if f::text !~ '^app\.' then execute format('grant execute on function %s to service_role', f); end if;
    elsif f::text !~ '^app\.' then
      execute format('grant execute on function %s to authenticated', f);
    end if;
  end loop;
end;
$do$;
