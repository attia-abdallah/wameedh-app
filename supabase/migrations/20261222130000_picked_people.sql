-- P0.43 picked people (Figma 851:162790, 22 Dec): a condition { "on": "person", "op": "one_of",
-- "value": [<account ids>] } picks accounts by hand, joined with the others by "and" and "or".
-- P1.03 set list (55:1989): when who can apply is only picked people, the page says how many.

create or replace function app.condition_ready(c jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select c ->> 'on' in ('question', 'title', 'power', 'person')
     and coalesce(c ->> 'op', '') <> ''
     and c -> 'value' is not null and c -> 'value' <> 'null'::jsonb
     and c -> 'value' <> '[]'::jsonb and c -> 'value' <> '""'::jsonb
     and (c ->> 'on' <> 'question' or coalesce(c ->> 'key', '') <> '');
$$;

create or replace function app.condition_matches(person uuid, c jsonb)
returns boolean
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  a jsonb;
  want jsonb := c -> 'value';
begin
  case c ->> 'on'
  when 'question' then
    select pa.value into a
      from public.profile_answers pa
      join public.profile_questions q on q.id = pa.question
      where pa.person = condition_matches.person and q.key = c ->> 'key';
    if a is null or a = 'null'::jsonb then
      return false;
    end if;
    return case c ->> 'op'
      when 'is' then a = want or (jsonb_typeof(a) = 'array' and a @> jsonb_build_array(want))
      when 'is_not' then not (a = want or (jsonb_typeof(a) = 'array' and a @> jsonb_build_array(want)))
      when 'one_of' then exists (
        select 1 from jsonb_array_elements(case when jsonb_typeof(want) = 'array' then want else jsonb_build_array(want) end) w
        where a = w.value or (jsonb_typeof(a) = 'array' and a @> jsonb_build_array(w.value)))
      when 'at_least' then jsonb_typeof(a) = 'number' and a::numeric >= (want #>> '{}')::numeric
      when 'at_most' then jsonb_typeof(a) = 'number' and a::numeric <= (want #>> '{}')::numeric
      else false end;
  when 'title' then
    return (c ->> 'op' = 'is_not') <> exists (
      select 1 from public.title_holders h
      where h.person = condition_matches.person and h.event is null and h.title::text = want #>> '{}');
  when 'power' then
    return app.holds(person, want #>> '{}', c ->> 'op' = 'edit', null);
  when 'person' then
    -- "Person is one of": the accounts picked by hand (a set list).
    return jsonb_typeof(want) = 'array' and want ? person::text;
  else
    return false;
  end case;
end;
$$;

create or replace function public.audience_subjects()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not exists (select 1 from public.powers p where app.holds(me, p.key, true, null)) then
    raise exception 'Audiences are set by people with an edit power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'questions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', q.key, 'kind', q.kind, 'label', q.label, 'options', q.options)) order by q.position, q.key)
      from public.profile_questions q
      where q.active and q.kind in ('yes_no', 'choice', 'multi_choice', 'dropdown', 'number')), '[]'::jsonb),
    'titles', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin))
               order by t.sort, t.name)
      from public.titles t), '[]'::jsonb),
    -- For "Person is one of": open accounts by name and username (email, phone and
    -- student ID stay with the people power).
    'people', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', p.id, 'name', p.full_name, 'username', p.username))
               order by lower(p.full_name), p.id)
      from public.profiles p where p.closed_at is null), '[]'::jsonb));
end;
$$;

-- How many people a rule picked by hand, when who can apply is only "Person is one of"
-- conditions (a set list); null otherwise.
create function app.picked_only(rule jsonb)
returns int
language sql
immutable
set search_path = ''
as $$
  with part as (
    select case when coalesce(rule -> 'apply' ->> 'mode', 'same') = 'same' then rule -> 'see' else rule -> 'apply' end as p
  ), conds as (
    select c.value as c
      from part, jsonb_array_elements(coalesce(part.p -> 'groups', '[]'::jsonb)) g, jsonb_array_elements(g.value) c
     where part.p ->> 'mode' = 'conditions' and app.condition_ready(c.value)
  )
  select case when exists (select 1 from conds) and not exists (select 1 from conds where c ->> 'on' <> 'person')
    then (select count(distinct x) from conds, jsonb_array_elements_text(c -> 'value') x)::int end;
$$;
revoke all on function app.picked_only(jsonb) from public, anon, authenticated;

create or replace function public.workshop_page(workshop text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  mine public.workshop_applications;
  today date := (now() at time zone 'Africa/Algiers')::date;
  last_day date;
  first_day date;
begin
  select * into w from public.workshops x
   where x.published_at is not null
     and (x.slug = workshop_page.workshop or x.id::text = workshop_page.workshop);
  if not found or not (case when w.audience is null then me is not null
                            else app.audience_can(me, w.audience, false) end) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  select * into mine from public.workshop_applications a
   where a.workshop = w.id and a.person = me and a.status <> 'withdrawn';
  select min(s.day), max(coalesce(s.ends_day, s.day)) into first_day, last_day
    from public.workshop_sessions s where s.workshop = w.id;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id,
    'name', w.name,
    'slug', w.slug,
    'summary', w.summary,
    'description', w.description,
    'room', w.default_room,
    'seats', case when w.seats_public then w.seats end,
    'waiting', case when w.seats_public then (
      select count(*) from public.workshop_applications a where a.workshop = w.id and a.status = 'waiting') end,
    'closes', w.closes,
    'closes_at', to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'closes_hours', w.closes_hours,
    'closed_on', to_char(coalesce(w.closed_by_hand_at, case when w.closes = 'date' then w.closes_at end)
                         at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'first_day', first_day,
    'last_day', last_day,
    'today', today,
    'picked', app.picked_only(w.audience),
    -- An acceptance or a decline shows only once the organisers send the answers (P2).
    'applied', case when mine.id is not null then case
      when mine.status = 'waiting' then 'waiting'
      when mine.status = 'accepted' and mine.answered_at is not null then 'accepted'
      else 'sent' end end,
    'applied_on', to_char(mine.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'day', s.day, 'ends_day', s.ends_day, 'starts', to_char(s.starts, 'HH24:MI'),
        'title', s.title, 'room', s.room)) order by s.position)
      from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'status', case
      when last_day is not null and last_day < today then 'past'
      when mine.id is null and me is not null and w.audience is not null
           and not app.audience_can(me, w.audience, true) and (app.workshop_open(w) or app.workshop_full(w)) then
        case when w.audience -> 'apply' ->> 'mode' = 'members' then 'members'
             when app.picked_only(w.audience) is not null then 'set'
             else 'chosen' end
      when w.closed_by_hand_at is null and app.workshop_full(w) then 'full'
      when not app.workshop_open(w) then 'closed'
      when w.closes = 'date' and (w.closes_at at time zone 'Africa/Algiers')::date = today then 'tonight'
      else 'open' end));
end;
$$;
