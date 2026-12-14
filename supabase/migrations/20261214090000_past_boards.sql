-- P0.38 Past boards (PC 34:4920, phone 135:23980): each ended mandate's board, by year,
-- newest first. The Handover (P0.48) writes the snapshot when a mandate ends (vision
-- 5.4, past_mandates: who held which title, and the powers it gave); only titles
-- "Shown on the board" go in (R76). Nobody edits a snapshot afterwards. Everyone signed
-- in reads it; the website's public part comes later.

create table public.past_mandates (
  id uuid primary key default gen_random_uuid(),
  -- The mandate's first year: 2025 is 2025–2026 (September to August).
  start_year int not null check (start_year between 2000 and 2200),
  person uuid references public.profiles (id) on delete set null,
  -- As they were named then.
  full_name text not null check (length(btrim(full_name)) between 1 and 200),
  title text not null check (length(btrim(title)) between 1 and 80),
  -- The title's place on the board (its sort), so President comes first.
  sort int not null default 1000,
  powers jsonb not null default '[]'::jsonb,
  created_at timestamptz not null default now()
);
comment on table public.past_mandates is 'Vision 5.4: the outgoing board saved when a mandate ends (P0.48 Handover); shown in Past boards (P0.38) and About.';
create index past_mandates_year on public.past_mandates (start_year desc, sort);

alter table public.past_mandates enable row level security;
revoke all on public.past_mandates from anon, authenticated;
create trigger past_mandates_audit after insert or update or delete on public.past_mandates
  for each row execute function app.audit();

create function public.past_boards()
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
      from public.past_mandates m group by m.start_year) y), '[]'::jsonb) end;
$$;
comment on function public.past_boards() is 'P0.38: every past board, newest first, each in board order.';
revoke all on function public.past_boards() from public, anon;
grant execute on function public.past_boards() to authenticated;
