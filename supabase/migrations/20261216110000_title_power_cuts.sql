-- P0.32 Give a title, step 3 (abdallah, 16 Dec): every power shows; the ticked titles'
-- powers come ticked, and each can be unticked for this person, or others ticked on top.
-- Each title's default powers are the app admin's to change (P0.34 Titles editor); these
-- are starting defaults for the built-in titles, to be fixed from the app.
--
-- * person_power_cuts: a power (its view part, its edit part or both) a person's titles
--   would give them but that they were not given. Powers given to them alone
--   (person_powers) are not cut.
-- * app.holds, person_card and powers_list subtract the cuts.
-- * give_titles takes cuts: [{"key": "workshops", "view": false, "edit": true}] takes the
--   edit part off (true marks a part taken off). Giving again replaces this person's cuts
--   for the powers of the titles given.

create table public.person_power_cuts (
  person uuid not null references public.profiles (id) on delete cascade,
  power text not null references public.powers (key) on delete cascade,
  event uuid,
  no_view boolean not null default false,
  no_edit boolean not null default false,
  granted_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  check (no_view or no_edit)
);
create unique index person_power_cuts_once on public.person_power_cuts (person, power, coalesce(event, '00000000-0000-0000-0000-000000000000'));
comment on table public.person_power_cuts is 'P0.32: powers a person''s titles would give them but that were unticked for them (16 Dec).';
alter table public.person_power_cuts enable row level security;
revoke all on public.person_power_cuts from anon, authenticated;
create trigger person_power_cuts_audit after insert or update or delete on public.person_power_cuts
  for each row execute function app.audit();

-- Whether a person's titles give them this part of a power, after their cuts.
create function app.title_gives(person uuid, power text, edit boolean, event uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.title_holders h join public.title_powers tp on tp.title = h.title
    where h.person = title_gives.person and tp.power = title_gives.power
      and (h.event is null or h.event = title_gives.event)
      and case when title_gives.edit then tp.can_edit else tp.can_view end
      and not exists (
        select 1 from public.person_power_cuts c
        where c.person = h.person and c.power = tp.power
          and c.event is not distinct from h.event
          and case when title_gives.edit then c.no_edit else c.no_view end));
$$;
revoke all on function app.title_gives(uuid, text, boolean, uuid) from public, anon, authenticated;

create or replace function app.holds(person uuid, power text, edit boolean, event uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.is_app_admin(holds.person)
    or exists (
      select 1 from public.title_holders h join public.titles t on t.id = h.title
      where h.person = holds.person and t.all_powers
        and (h.event is null or h.event = holds.event))
    or app.title_gives(holds.person, holds.power, holds.edit, holds.event)
    or exists (
      select 1 from public.person_powers pp
      where pp.person = holds.person and pp.power = holds.power
        and (pp.event is null or pp.event = holds.event)
        and case when holds.edit then pp.can_edit else pp.can_view end);
$$;

-- A person's title powers after their cuts, one row per title and power.
create function app.title_powers_of(target uuid)
returns table (person uuid, power text, event uuid, can_view boolean, can_edit boolean)
language sql
stable
security definer
set search_path = ''
as $$
  select h.person, tp.power, h.event,
         tp.can_view and not coalesce(c.no_view, false),
         tp.can_edit and not coalesce(c.no_edit, false)
  from public.title_holders h join public.title_powers tp on tp.title = h.title
  left join public.person_power_cuts c
    on c.person = h.person and c.power = tp.power and c.event is not distinct from h.event
  where target is null or h.person = target;
$$;
revoke all on function app.title_powers_of(uuid) from public, anon, authenticated;

create or replace function public.person_card(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.holds(me, 'people', false, null)
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'People needs the people power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'titles', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'name', t.name, 'builtin', t.builtin,
        'since', to_char(h.since at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        'event', h.event)) order by t.sort, t.name)
      from public.title_holders h join public.titles t on t.id = h.title
      where h.person = target), '[]'::jsonb),
    'powers', coalesce((
      with held as (
        select p.key as power, null::uuid as event, true as can_view, true as can_edit
        from public.title_holders h join public.titles t on t.id = h.title, public.powers p
        where h.person = target and t.all_powers
        union all
        select x.power, x.event, x.can_view, x.can_edit
        from app.title_powers_of(target) x where x.can_view or x.can_edit
        union all
        select pp.power, pp.event, pp.can_view, pp.can_edit
        from public.person_powers pp where pp.person = target
      )
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', x.power, 'event', x.event, 'view', x.v, 'edit', x.e)) order by p.sort, x.event nulls first)
      from (select power, event, bool_or(can_view) as v, bool_or(can_edit) as e
            from held group by power, event) x
      join public.powers p on p.key = x.power
      where x.event is null or not exists (
        select 1 from held c where c.power = x.power and c.event is null
          and (c.can_edit or not x.e))), '[]'::jsonb));
end;
$$;

create or replace function public.powers_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.is_app_admin(me)
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'The powers list needs the titles power' using errcode = '42501';
  end if;
  return coalesce((
    with everything as (
      select h.person from public.title_holders h join public.titles t on t.id = h.title
      where t.builtin = 'app_admin' or t.all_powers
    ),
    held as (
      select x.person, x.power, x.event, x.can_view, x.can_edit
      from app.title_powers_of(null) x where x.can_view or x.can_edit
      union all
      select pp.person, pp.power, pp.event, pp.can_view, pp.can_edit from public.person_powers pp
    ),
    holders as (
      select held.person, held.power, held.event is null as club,
             bool_or(held.can_view) as can_view, bool_or(held.can_edit) as can_edit
      from held
      join public.profiles p on p.id = held.person and p.closed_at is null
      where held.person not in (select person from everything)
      group by held.person, held.power, held.event is null
    )
    select jsonb_agg(jsonb_build_object(
      'key', pw.key,
      'edit', coalesce((
        select jsonb_agg(p.full_name order by lower(p.full_name))
        from holders x join public.profiles p on p.id = x.person
        where x.power = pw.key and x.club and x.can_edit), '[]'::jsonb),
      'view', (select count(*) from holders x where x.power = pw.key and x.club and x.can_view),
      'events', coalesce((
        select jsonb_agg(distinct p.full_name)
        from holders x join public.profiles p on p.id = x.person
        where x.power = pw.key and not x.club), '[]'::jsonb)
    ) order by g.sort, pw.sort)
    from public.powers pw left join public.power_groups g on g.key = pw.grp), '[]'::jsonb);
end;
$$;

drop function public.give_titles(uuid, uuid[], jsonb, uuid, text);
-- extras: powers on top, [{"key": "attendance", "view": true, "edit": false}].
-- cuts: parts of the given titles' powers unticked, [{"key": "workshops", "view": false,
-- "edit": true}] takes the edit part off.
create function public.give_titles(target uuid, titles uuid[], extras jsonb, event uuid, lasts text,
  cuts jsonb default '[]'::jsonb)
returns void
language plpgsql
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  admin boolean := app.is_app_admin(me);
  x jsonb;
  names jsonb;
begin
  if me is null or not app.may_grant_to(target) then
    raise exception 'Giving this person a title needs the titles power (edit)' using errcode = '42501';
  end if;
  if lasts not in ('mandate', 'always') then
    raise exception 'lasts is mandate or always' using errcode = '22023';
  end if;
  if coalesce(cardinality(titles), 0) = 0 and coalesce(jsonb_array_length(extras), 0) = 0 then
    raise exception 'Nothing to give' using errcode = '22023';
  end if;
  if not admin and exists (
    select 1 from public.titles t where t.id = any (titles) and (t.builtin = 'app_admin' or t.all_powers)
  ) then
    raise exception 'Only the app admin gives a title with every power' using errcode = '42501';
  end if;
  insert into public.title_holders (person, title, event, granted_by, lasts)
  select target, t, give_titles.event, me, give_titles.lasts from unnest(titles) as t
  on conflict do nothing;
  -- This giving decides the cuts on the given titles' powers.
  delete from public.person_power_cuts c
  where c.person = target and c.event is not distinct from give_titles.event
    and c.power in (select tp.power from public.title_powers tp where tp.title = any (titles));
  for x in select * from jsonb_array_elements(coalesce(cuts, '[]'::jsonb)) loop
    if not coalesce((x ->> 'view')::boolean, false) and not coalesce((x ->> 'edit')::boolean, false) then
      continue;
    end if;
    insert into public.person_power_cuts (person, power, event, no_view, no_edit, granted_by)
    values (target, x ->> 'key', give_titles.event, coalesce((x ->> 'view')::boolean, false),
            coalesce((x ->> 'edit')::boolean, false), me);
  end loop;
  for x in select * from jsonb_array_elements(coalesce(extras, '[]'::jsonb)) loop
    if not coalesce((x ->> 'view')::boolean, false) and not coalesce((x ->> 'edit')::boolean, false) then
      continue;
    end if;
    if x ->> 'key' = 'titles' and coalesce((x ->> 'edit')::boolean, false) and not admin then
      raise exception 'Only the app admin gives the right to grant' using errcode = '42501';
    end if;
    insert into public.person_powers (person, power, event, can_view, can_edit, granted_by)
    values (target, x ->> 'key', give_titles.event, coalesce((x ->> 'view')::boolean, false),
            coalesce((x ->> 'edit')::boolean, false), me)
    on conflict (person, power, coalesce(event, '00000000-0000-0000-0000-000000000000'))
    do update set can_view = public.person_powers.can_view or excluded.can_view,
                  can_edit = public.person_powers.can_edit or excluded.can_edit,
                  granted_by = excluded.granted_by;
  end loop;
  select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('name', t.name, 'builtin', t.builtin)) order by t.sort)
    into names from public.titles t where t.id = any (titles);
  insert into public.inbox_notes (person, kind, data)
  values (target, case when names is null then 'powers_given' else 'title_given' end,
          jsonb_strip_nulls(jsonb_build_object('titles', names, 'by', me, 'event', give_titles.event)));
end;
$$;
comment on function public.give_titles(uuid, uuid[], jsonb, uuid, text, jsonb) is 'P0.32: give titles, the powers unticked from them and extra powers to one person at once; leaves a note in their Inbox.';
revoke all on function public.give_titles(uuid, uuid[], jsonb, uuid, text, jsonb) from public;
grant execute on function public.give_titles(uuid, uuid[], jsonb, uuid, text, jsonb) to authenticated;

-- Starting defaults for the built-in titles that have none yet (abdallah, 16 Dec: "make
-- logical ones pre-ticked; the app admin will fix them in the app"). App admin and
-- President hold every power already; Member holds none.
insert into public.title_powers (title, power, can_view, can_edit)
select t.id, d.power, d.v, d.e
from (values
  ('vice_president', 'workshops', true, true), ('vice_president', 'certificates', true, true),
  ('vice_president', 'feedback', true, true), ('vice_president', 'attendance', true, true),
  ('vice_president', 'people', true, true), ('vice_president', 'notify', true, true),
  ('vice_president', 'pictures', true, false), ('vice_president', 'club_posts', true, false),
  ('vice_president', 'projects', true, true), ('vice_president', 'opportunities', true, true),
  ('vice_president', 'club_pages', true, true), ('vice_president', 'inventory', true, false),
  ('vice_president', 'tickets', true, true), ('vice_president', 'contacts', true, true),
  ('vice_president', 'archive', true, false), ('vice_president', 'points', true, true),
  ('vice_president', 'badges', true, true), ('vice_president', 'schedules', true, true),
  ('vice_president', 'audit_log', true, false), ('vice_president', 'titles', true, false),
  ('secretary', 'people', true, true), ('secretary', 'notify', true, true),
  ('secretary', 'archive', true, true), ('secretary', 'contacts', true, true),
  ('secretary', 'schedules', true, true), ('secretary', 'attendance', true, false),
  ('secretary', 'workshops', true, false), ('secretary', 'tickets', true, false),
  ('head_of_projects', 'projects', true, true), ('head_of_projects', 'opportunities', true, true),
  ('head_of_projects', 'inventory', true, false), ('head_of_projects', 'tickets', true, true),
  ('head_of_projects', 'people', true, false),
  ('project_head', 'projects', true, false), ('project_head', 'tickets', true, false),
  ('head_of_media', 'pictures', true, true), ('head_of_media', 'club_posts', true, true),
  ('head_of_media', 'certificate_designs', true, true), ('head_of_media', 'workshops', true, false),
  ('head_of_media', 'notify', true, true), ('head_of_media', 'tickets', true, true),
  ('head_of_logistics', 'inventory', true, true), ('head_of_logistics', 'pardon_loan', true, true),
  ('head_of_logistics', 'tickets', true, true), ('head_of_logistics', 'workshops', true, false),
  ('logistics', 'inventory', true, true), ('logistics', 'tickets', true, false),
  ('external_relations', 'contacts', true, true), ('external_relations', 'club_pages', true, true),
  ('external_relations', 'opportunities', true, true), ('external_relations', 'archive', true, false),
  ('sponsoring', 'contacts', true, true), ('sponsoring', 'club_pages', true, true),
  ('events', 'workshops', true, true), ('events', 'attendance', true, true),
  ('events', 'certificates', true, true), ('events', 'feedback', true, true),
  ('events', 'notify', true, true),
  ('learning', 'workshops', true, true), ('learning', 'attendance', true, true),
  ('learning', 'certificates', true, true), ('learning', 'feedback', true, false),
  ('board_member', 'workshops', true, false), ('board_member', 'people', true, false),
  ('board_member', 'projects', true, false), ('board_member', 'tickets', true, false),
  ('mentor', 'workshops', true, false), ('mentor', 'attendance', true, true),
  ('mentor', 'feedback', true, false),
  ('teacher', 'workshops', true, false), ('teacher', 'attendance', true, true),
  ('chairman', 'people', true, false), ('chairman', 'audit_log', true, false),
  ('chairman', 'archive', true, false), ('chairman', 'workshops', true, false)
) as d (builtin, power, v, e)
join public.titles t on t.builtin = d.builtin
where not exists (select 1 from public.title_powers x where x.title = t.id)
on conflict do nothing;
