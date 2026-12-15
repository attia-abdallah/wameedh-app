-- P0.47 Past years (R102, abdallah 9 Dec): the app admin fills in and corrects earlier
-- academic years: who held which title in 2022–2023 (the board, the teams, everyone
-- with a title), people without an account included, linked to their account later.
--
-- * past_mandates now holds every title of a year, not only the board's: on_board says
--   whether Past boards (P0.38) shows the row (the title's "Shown on the board", R76),
--   and title_id the catalogue title it came from (its translated name). Rows saved
--   before are board rows.
-- * Someone in a year is their account, or, without one, their name as written then.
-- * public.past_year(y): that year, one entry a someone with their titles.
-- * public.save_past_someone(...): replaces someone's titles in a year (none removes
--   them), renames them, links them to an account. Only past years: before the mandate
--   running now (September to August). The audit trigger logs every row.

alter table public.past_mandates
  add column on_board boolean not null default true,
  add column title_id uuid references public.titles (id) on delete set null;
comment on column public.past_mandates.on_board is 'Shown in Past boards (P0.38): the title was on the board (R76).';

create unique index past_mandates_once on public.past_mandates
  (start_year, coalesce(person::text, lower(btrim(full_name))), lower(btrim(title)));

-- Past boards shows the board only.
create or replace function public.past_boards()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select case when (select auth.uid()) is null then null else coalesce((
    select jsonb_agg(jsonb_build_object('start_year', y.start_year, 'people', y.people) order by y.start_year desc)
    from (
      select m.start_year, jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'person', m.person, 'full_name', m.full_name, 'title', m.title)) order by m.sort, m.full_name) as people
      from public.past_mandates m where m.on_board group by m.start_year) y), '[]'::jsonb) end;
$$;

-- The mandate running now starts this September, or last September before it.
create function app.mandate_now()
returns int
language sql
stable
set search_path = ''
as $$
  select case when extract(month from now() at time zone 'Africa/Algiers') >= 9
    then extract(year from now() at time zone 'Africa/Algiers')::int
    else extract(year from now() at time zone 'Africa/Algiers')::int - 1 end
$$;

create function public.past_year(y int)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Past years are the app admin''s' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'person', s.person, 'full_name', s.full_name, 'has_account', s.person is not null,
        'titles', s.titles)) order by s.first, s.full_name)
    from (
      select m.person, min(m.full_name) as full_name, min(m.sort) as first,
        jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'title', m.title, 'builtin', t.builtin, 'title_id', m.title_id, 'on_board', m.on_board,
          'member', t.builtin = 'member'))
          order by m.sort, m.title) as titles
      from public.past_mandates m left join public.titles t on t.id = m.title_id
      where m.start_year = y
      group by m.person, case when m.person is null then lower(btrim(m.full_name)) end) s), '[]'::jsonb);
end;
$$;
comment on function public.past_year(int) is 'P0.47: one past year, a someone at a time, with their titles.';
revoke all on function public.past_year(int) from public, anon;
grant execute on function public.past_year(int) to authenticated;

create function public.save_past_someone(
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
  if y < 2000 or y >= app.mandate_now() then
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
  -- Linking to an account: whatever that account already had that year stays, once.
  insert into public.past_mandates (start_year, person, full_name, title, sort, on_board, title_id)
  select y, person, new_name, t.name, t.sort, t.on_board, t.id
  from public.titles t
  where t.id = any (coalesce(titles, '{}'))
  on conflict do nothing;
end;
$$;
comment on function public.save_past_someone(int, uuid, text, text, uuid, uuid[]) is 'P0.47: someone''s titles in a past year; none removes them.';
revoke all on function public.save_past_someone(int, uuid, text, text, uuid, uuid[]) from public, anon;
grant execute on function public.save_past_someone(int, uuid, text, text, uuid, uuid[]) to authenticated;
