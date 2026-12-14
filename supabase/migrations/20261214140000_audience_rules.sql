-- P0.43 Audience rule editor (PC 35:5524, phone 457:7710): who can see something and who
-- can apply to it (vision 6.1, 7.1, D7). Reused by every audience field (P1.14 workshops,
-- posts, pages, groups), which store the rule next to what they limit.
--
-- A rule is jsonb:
--   { "see":   { "mode": "anyone" | "accounts" | "members" | "conditions", "groups": [...] },
--     "apply": { "mode": "same" | "members" | "conditions", "groups": [...] } }
-- groups is a list of groups joined by "or"; a group is a list of conditions joined by
-- "and". A condition is one of
--   { "on": "question", "key": "<profile question key>", "op": "is" | "is_not" | "one_of"
--     | "at_least" | "at_most", "value": <answer, or a list for one_of> }
--   { "on": "title", "op": "is" | "is_not", "value": "<title id>" }
--   { "on": "power", "op": "view" | "edit", "value": "<power key>" }
-- A condition with no value is unfinished: it is left out until it is finished.

-- Whether a condition is finished (has what it needs to be checked).
create function app.condition_ready(c jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select c ->> 'on' in ('question', 'title', 'power')
     and coalesce(c ->> 'op', '') <> ''
     and c -> 'value' is not null and c -> 'value' <> 'null'::jsonb
     and c -> 'value' <> '[]'::jsonb and c -> 'value' <> '""'::jsonb
     and (c ->> 'on' <> 'question' or coalesce(c ->> 'key', '') <> '');
$$;

-- One condition for one person. An unanswered question matches nothing.
create function app.condition_matches(person uuid, c jsonb)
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
  else
    return false;
  end case;
end;
$$;
revoke all on function app.condition_matches(uuid, jsonb) from public;

-- Groups joined by "or", conditions in a group by "and"; unfinished conditions are left
-- out, and no finished condition at all lets everyone through.
create function app.groups_match(person uuid, groups jsonb)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select not exists (
           select 1 from jsonb_array_elements(coalesce(groups, '[]'::jsonb)) g,
                         jsonb_array_elements(g.value) c
           where app.condition_ready(c.value))
      or exists (
           select 1 from jsonb_array_elements(coalesce(groups, '[]'::jsonb)) g
           where exists (select 1 from jsonb_array_elements(g.value) c where app.condition_ready(c.value))
             and not exists (
               select 1 from jsonb_array_elements(g.value) c
               where app.condition_ready(c.value) and not app.condition_matches(person, c.value)));
$$;
revoke all on function app.groups_match(uuid, jsonb) from public;

-- Whether a person (an account) passes one part of a rule. Anyone and accounts let every
-- account through; "same" is decided by the caller.
create function app.audience_allows(person uuid, part jsonb)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case coalesce(part ->> 'mode', 'accounts')
    when 'anyone' then true
    when 'accounts' then true
    when 'members' then exists (
      select 1 from public.title_holders h join public.titles t on t.id = h.title
      where h.person = audience_allows.person and h.event is null and t.builtin = 'member')
    when 'conditions' then app.groups_match(person, part -> 'groups')
    else false end;
$$;
revoke all on function app.audience_allows(uuid, jsonb) from public;

-- Whether a person can see, and can apply to, something with this rule (null: no account).
create function app.audience_can(person uuid, rule jsonb, applying boolean)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case
    when person is null then not applying and rule -> 'see' ->> 'mode' = 'anyone'
    when not app.audience_allows(person, rule -> 'see') then false
    when not applying then true
    when coalesce(rule -> 'apply' ->> 'mode', 'same') = 'same' then true
    else app.audience_allows(person, rule -> 'apply') end;
$$;
revoke all on function app.audience_can(uuid, jsonb, boolean) from public;

-- P0.43 "Matches today": how many open accounts can see it and how many can apply, and
-- the condition that keeps the most accounts from seeing it.
create function public.audience_count(rule jsonb)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  seen int;
  applying int;
  worst jsonb;
begin
  if me is null or not exists (select 1 from public.powers p where app.holds(me, p.key, true, null)) then
    raise exception 'Audiences are set by people with an edit power' using errcode = '42501';
  end if;
  select count(*) filter (where app.audience_can(p.id, rule, false)),
         count(*) filter (where app.audience_can(p.id, rule, true))
    into seen, applying
    from public.profiles p where p.closed_at is null;
  if rule -> 'see' ->> 'mode' = 'conditions' then
    select jsonb_build_object('key', c.value ->> 'key', 'op', c.value ->> 'op', 'value', c.value -> 'value',
             'failed', x.failed, 'unanswered', x.unanswered)
      into worst
      from jsonb_array_elements(coalesce(rule -> 'see' -> 'groups', '[]'::jsonb)) g,
           jsonb_array_elements(g.value) c,
           lateral (
             select count(*) filter (where a.person is not null and not app.condition_matches(p.id, c.value)) as failed,
                    count(*) filter (where a.person is null) as unanswered
             from public.profiles p
             left join public.profile_answers a
               on a.person = p.id
              and a.question = (select q.id from public.profile_questions q where q.key = c.value ->> 'key')
             where p.closed_at is null and not app.audience_can(p.id, rule, false)) x
      where c.value ->> 'on' = 'question' and app.condition_ready(c.value)
        and x.failed + x.unanswered > 0
      order by x.failed + x.unanswered desc
      limit 1;
  end if;
  return jsonb_strip_nulls(jsonb_build_object('see', seen, 'apply', applying, 'worst', worst));
end;
$$;
comment on function public.audience_count(jsonb) is 'P0.43: how many accounts can see and apply with this rule, and the condition that keeps the most out.';
revoke all on function public.audience_count(jsonb) from public, anon;
grant execute on function public.audience_count(jsonb) to authenticated;

-- What a condition can be about: the profile questions with answers to compare, and the
-- club-wide titles. Powers come from the catalogue the app already has.
create function public.audience_subjects()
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
      from public.titles t), '[]'::jsonb));
end;
$$;
comment on function public.audience_subjects() is 'P0.43: the questions and titles an audience condition can be about.';
revoke all on function public.audience_subjects() from public, anon;
grant execute on function public.audience_subjects() to authenticated;
