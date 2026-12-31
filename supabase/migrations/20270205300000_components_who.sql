-- P9.11 who sees the public components (abdallah, 29 Dec: "a way of chosing who can see public
-- components, maybe everyone or titles or ppl specefic, or ppl in workshops"): the same audience
-- rule as a workshop's, for the whole list; one component can have its own instead. A rule can
-- also be about a workshop: "Accepted in a workshop is one of". People making a project join it
-- with phase 6.

create or replace function app.condition_ready(c jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select c ->> 'on' in ('question', 'title', 'power', 'person', 'workshop')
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
  when 'workshop' then
    -- "Accepted in": any workshop, or one of these; once they were told.
    return jsonb_typeof(want) = 'array' and exists (
      select 1 from public.workshop_applications x
      where x.person = condition_matches.person and x.status = 'accepted' and x.answered_at is not null
        and (want ? 'any' or want ? x.workshop::text));
  else
    return false;
  end case;
end;
$$;

-- For "Accepted in a workshop is one of": the posted ones, the newest first.
do $do$
declare
  was text := replace(pg_get_functiondef('public.audience_subjects()'::regprocedure), E'\r', '');
  now_is text := replace(was, 'from public.profiles p where p.closed_at is null), ''[]''::jsonb));',
    'from public.profiles p where p.closed_at is null), ''[]''::jsonb),
    ''workshops'', coalesce((
      select jsonb_agg(jsonb_build_object(''id'', w.id, ''name'', w.name) order by w.published_at desc, w.id)
      from public.workshops w where w.published_at is not null), ''[]''::jsonb));');
begin
  if now_is = was then
    raise exception 'audience_subjects has changed';
  end if;
  execute now_is;
end;
$do$;

create table app.components_who (
  one boolean primary key default true check (one),
  -- Null: every account.
  rule jsonb
);
insert into app.components_who default values;
comment on table app.components_who is 'P9.11: who sees the public list.';
revoke all on app.components_who from public, anon, authenticated;

alter table public.components add column audience jsonb;
comment on column public.components.audience is 'Who sees this one; null: whoever sees the list.';

-- Whoever has the power sees them all; the others what the list's rule, or its own, lets them.
create function app.sees_component(person uuid, component uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(person, 'components', false, null), false)
      or coalesce(app.holds(person, 'components', true, null), false)
      or coalesce((
           select case when r.rule is null then true else app.audience_can(sees_component.person, r.rule, false) end
             from (select coalesce((select c.audience from public.components c
                                     where c.item = sees_component.component or c.id = sees_component.component limit 1),
                                   (select w.rule from app.components_who w)) as rule) r), false);
$$;
comment on function app.sees_component(uuid, uuid) is 'P9.11: whether this person sees this component, by its rule or the list''s.';
revoke all on function app.sees_component(uuid, uuid) from public, anon, authenticated;

-- `managing`: with the hidden ones, each item's own name, and who sees what.
create or replace function public.public_components(managing boolean default false)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  counts boolean;
  every boolean;
  by_list boolean;
begin
  if me is null then
    raise exception 'Sign in first' using errcode = '42501';
  end if;
  if managing then
    perform app.needs_components();
  end if;
  counts := coalesce(app.holds(me, 'components', false, null), false);
  every := managing or counts or coalesce(app.holds(me, 'components', true, null), false);
  -- The list's rule once, not once per component.
  by_list := every or coalesce((select case when w.rule is null then true else app.audience_can(me, w.rule, false) end
                                  from app.components_who w), true);
  return jsonb_strip_nulls(jsonb_build_object(
    'edits', coalesce(app.holds(me, 'components', true, null), false),
    'who', case when managing then (select w.rule from app.components_who w) end))
  || jsonb_build_object(
    'categories', coalesce((select jsonb_agg(jsonb_build_object('id', c.id, 'name', c.name) order by lower(c.name))
                              from public.item_categories c), '[]'::jsonb),
    'components', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', a.id, 'name', a.name, 'category', a.category, 'note', a.note, 'photo', a.photo,
          'n', case when counts then a.n end,
          'own_name', case when managing then a.own_name end,
          'who', case when managing then own.audience end,
          'hidden', case when a.hidden then true end)) order by lower(a.name), a.id)
        from app.all_components() a
        left join public.components own on own.item = a.id or own.id = a.id
       where managing
          or (not a.hidden
              and case when every or own.audience is null then by_list else app.audience_can(me, own.audience, false) end)), '[]'::jsonb));
end;
$$;

-- Whether there is anything for this person: Me shows the way in only then.
create function public.sees_components()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null
     and exists (select 1 from app.all_components() a
                  where not a.hidden and app.sees_component((select auth.uid()), a.id));
$$;
comment on function public.sees_components() is 'P9.11: whether the public list has something for whoever asks.';
revoke all on function public.sees_components() from public, anon;
grant execute on function public.sees_components() to authenticated;

-- `component` null: the whole list. `rule` null: every account, or for one, like the list.
create function public.components_who_save(component uuid, rule jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_components();
  new_rule jsonb := nullif(components_who_save.rule, 'null'::jsonb);
  was jsonb;
begin
  if new_rule is not null and coalesce(new_rule -> 'see' ->> 'mode', '') not in ('accounts', 'members', 'conditions') then
    raise exception 'Not an audience rule' using errcode = '22023';
  end if;
  if component is null then
    select w.rule into was from app.components_who w for update;
    update app.components_who w set rule = new_rule where w.one;
    if was is distinct from new_rule then
      insert into app.audit_log (actor, action, subject, row_id, old, new)
      values (me, 'update', 'components', 'who', jsonb_build_object('rule', was), jsonb_build_object('rule', new_rule));
    end if;
    return;
  end if;
  select c.audience into was from public.components c where c.item = component or (c.id = component and c.item is null) limit 1;
  if exists (select 1 from public.items i where i.id = component and i.removed_at is null) then
    insert into public.components as c (item, audience, created_by) values (component, new_rule, me)
    on conflict (item) do update set audience = excluded.audience;
  else
    update public.components c set audience = new_rule where c.id = component and c.item is null and c.removed_at is null;
    if not found then
      raise exception 'No such component' using errcode = 'P0002';
    end if;
  end if;
  if was is distinct from new_rule then
    insert into app.audit_log (actor, action, subject, row_id, old, new)
    values (me, 'update', 'components', component::text, jsonb_build_object('rule', was),
            jsonb_build_object('rule', new_rule, 'name', coalesce((select i.name from public.items i where i.id = component),
                                                                  (select c.name from public.components c where c.id = component))));
  end if;
end;
$$;
comment on function public.components_who_save(uuid, jsonb) is 'P9.11: who sees the public list, or one component of it.';
revoke all on function public.components_who_save(uuid, jsonb) from public, anon;
grant execute on function public.components_who_save(uuid, jsonb) to authenticated;

-- A photo is seen by whoever sees its component.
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
                      where li.item = i.id and li.back < li.lent
                        and (b.person = item_photo_file.viewer
                             or b.id in (select g.id from app.groups_of(item_photo_file.viewer) g)))
          or (i.removed_at is null and i.total > 0
              and exists (select 1 from public.profiles p where p.id = item_photo_file.viewer)
              and (app.holds(item_photo_file.viewer, 'components', true, null)
                   or (not exists (select 1 from public.components c where c.item = i.id and c.hidden)
                       and app.sees_component(item_photo_file.viewer, i.id)))))
  union all
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'name', f.name))
    from public.components c join public.files f on f.id = c.photo
   where c.id = item_photo_file.item and c.item is null and c.removed_at is null
     and exists (select 1 from public.profiles p where p.id = item_photo_file.viewer)
     and (app.holds(item_photo_file.viewer, 'components', true, null)
          or (not c.hidden and app.sees_component(item_photo_file.viewer, c.id)));
$$;

-- The audit log's page says it: the list, or which component.
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('''place'', case l.subject', '''place'', case l.subject when ''components'' then l.new ->> ''name'''),
    ('when l.subject = ''star_rules'' then ''star_rules_changed''',
     'when l.subject = ''star_rules'' then ''star_rules_changed''
        when l.subject = ''components'' and l.new ? ''rule'' then ''components_who''')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
