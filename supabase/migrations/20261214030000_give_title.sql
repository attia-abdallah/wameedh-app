-- P0.32 Give a title (134:19832 to 134:21745): pick a person, tick titles, tick powers
-- (each title's own come pre-ticked; anything else is extra, for that person only),
-- club-wide or one workshop or event, until when, review, give.
--
-- * title_holders.lasts: 'mandate' (the default, "End of the 2026–2027 mandate": the
--   Handover, P0.48, takes it away) or 'always' (stays across mandates, like Member).
--   A title held for one event ends with the event (phase 1).
-- * public.inbox_notes: what someone finds in Inbox. Giving a title leaves one ("Amina
--   gets a note in Inbox"); the Inbox screen reads them when it is built.
-- * public.titles_to_give(): the titles with the powers each comes with, and whether I
--   may give it (titles with every power only the app admin gives).
-- * public.give_titles(...): everything at once, in one transaction, written to the log
--   by the tables' own audit triggers.
-- * people_list() also returns Gender to the people power, so "She got a note" can say
--   she or he; without it the words stay neutral.

alter table public.title_holders
  add column lasts text not null default 'mandate' check (lasts in ('mandate', 'always'));

create table public.inbox_notes (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  kind text not null check (kind ~ '^[a-z_]+$'),
  data jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now(),
  read_at timestamptz
);
comment on table public.inbox_notes is 'Inbox (vision 12): notes left for a person by what happens in the app; the person reads them and marks them read.';
create index inbox_notes_person on public.inbox_notes (person, created_at desc);
alter table public.inbox_notes enable row level security;
create policy "inbox: my notes" on public.inbox_notes
  for select to authenticated using (person = (select auth.uid()));
create policy "inbox: I mark mine read" on public.inbox_notes
  for update to authenticated using (person = (select auth.uid())) with check (person = (select auth.uid()));
revoke all on public.inbox_notes from anon, authenticated;
grant select, update (read_at) on public.inbox_notes to authenticated;

create function public.titles_to_give()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  admin boolean := app.is_app_admin(me);
begin
  if me is null or not (admin or app.holds(me, 'titles', true, null)) then
    raise exception 'Giving titles needs the titles power (edit)' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
      'id', t.id, 'builtin', t.builtin, 'name', t.name, 'per_workshop', t.per_workshop,
      'all_powers', t.all_powers,
      'allowed', admin or not (t.builtin = 'app_admin' or t.all_powers),
      'powers', coalesce((
        select jsonb_agg(jsonb_build_object('key', tp.power, 'view', tp.can_view, 'edit', tp.can_edit)
          order by p.sort)
        from public.title_powers tp join public.powers p on p.key = tp.power
        where tp.title = t.id), '[]'::jsonb)))
      order by t.sort, t.name)
    from public.titles t), '[]'::jsonb);
end;
$$;
comment on function public.titles_to_give() is 'P0.32 step 2: the titles, the powers each comes with, and which I may give.';
revoke all on function public.titles_to_give() from public;
grant execute on function public.titles_to_give() to authenticated;

-- extras: [{"key": "attendance", "view": true, "edit": false}, ...]
create function public.give_titles(target uuid, titles uuid[], extras jsonb, event uuid, lasts text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
-- ON CONFLICT names the column event; the parameter is give_titles.event wherever both fit.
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
  for x in select * from jsonb_array_elements(coalesce(extras, '[]'::jsonb)) loop
    if not coalesce((x ->> 'view')::boolean, false) and not coalesce((x ->> 'edit')::boolean, false) then
      continue;
    end if;
    -- Only the app admin gives the right to grant (P0.35).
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
comment on function public.give_titles(uuid, uuid[], jsonb, uuid, text) is 'P0.32: give titles and extra powers to one person at once; leaves a note in their Inbox.';
revoke all on function public.give_titles(uuid, uuid[], jsonb, uuid, text) from public;
grant execute on function public.give_titles(uuid, uuid[], jsonb, uuid, text) to authenticated;

-- People (P0.30): Gender for the people power (P0.32's "She got a note").
create or replace function public.people_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  contacts boolean := app.holds(me, 'people', false, null);
begin
  if me is null or not (contacts
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'People needs the people power' using errcode = '42501';
  end if;
  return coalesce((
    with answers as (
      select a.person, q.key, a.value #>> '{}' as value
      from public.profile_answers a join public.profile_questions q on q.id = a.question
      where q.key in ('level', 'group', 'student_id')
    ),
    ids as (
      select person, value as student_id from answers where key = 'student_id' and value <> ''
    )
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
      'id', p.id,
      'full_name', p.full_name,
      'username', p.username,
      'titles', (
        select jsonb_agg(jsonb_build_object('name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
        from public.title_holders h join public.titles t on t.id = h.title
        where h.person = p.id and h.event is null),
      'level', (select value from answers where person = p.id and key = 'level'),
      'group', (select value from answers where person = p.id and key = 'group'),
      -- Joined the club when an admin filled it in, else the account's day.
      'since', coalesce((
        select (a.value #>> '{}') || '-01'
        from public.admin_answers a join public.admin_fields f on f.id = a.field
        where a.person = p.id and f.key = 'joined'),
        to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')),
      'closed', p.closed_at is not null,
      'gender', case when contacts then (
        select a.value #>> '{}'
        from public.admin_answers a join public.admin_fields f on f.id = a.field
        where a.person = p.id and f.key = 'gender') end,
      'email', case when contacts then (select u.email from auth.users u where u.id = p.id) end,
      'phone', case when contacts then p.phone end,
      'student_id', case when contacts then (select student_id from ids where person = p.id) end,
      -- R138: the other accounts with this student ID.
      'same_student_id', case when contacts then (
        select jsonb_agg(o.person) from ids o
        where o.student_id = (select student_id from ids where person = p.id) and o.person <> p.id) end
    )) order by lower(p.full_name))
    from public.profiles p), '[]'::jsonb);
end;
$$;
