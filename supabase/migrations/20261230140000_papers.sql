-- P7.07 Official papers (vision 13.2, R107): what the club hands to the administration,
-- followed until it is answered, and papers only kept for the next boards. The "archive"
-- power opens them: view reads every paper, edit adds and changes. Someone who edits without
-- viewing sees only the papers they added.
--
-- The scans and the writer's own parts come with the paper's page (P7.08), which writes them.

create table public.papers (
  id uuid primary key default app.uuid_v7(),
  title text not null check (length(btrim(title)) between 1 and 200),
  -- Its answer is followed, or it is only kept.
  followed boolean not null default true,
  -- Who it was handed to, as written: "The head of security".
  recipient text check (length(recipient) <= 200),
  -- The day it was handed in, or kept. The waiting days and the year count from it.
  day date not null default (now() at time zone 'Africa/Algiers')::date,
  status text check (status in ('waiting', 'accepted', 'refused')),
  -- Who handed it in or kept it, and the title they held then: the next boards read it.
  added_by uuid references public.profiles (id) on delete set null,
  added_as uuid references public.titles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check (followed = (status is not null))
);
create index papers_day on public.papers (day desc, created_at desc);
create index papers_added_by on public.papers (added_by);
create index papers_added_as on public.papers (added_as);
comment on table public.papers is 'P7.07: the club''s official papers, followed until answered or only kept.';
create trigger papers_touch before update on public.papers
  for each row execute function app.touch_updated_at();

create table public.paper_updates (
  id uuid primary key default app.uuid_v7(),
  paper uuid not null references public.papers (id) on delete cascade,
  author uuid references public.profiles (id) on delete set null,
  -- What the status became, when it changed.
  status text check (status in ('waiting', 'accepted', 'refused')),
  body text check (length(btrim(body)) between 1 and 4000),
  created_at timestamptz not null default now(),
  check (status is not null or body is not null)
);
create index paper_updates_paper on public.paper_updates (paper, created_at);
create index paper_updates_author on public.paper_updates (author);
comment on table public.paper_updates is 'P7.07: what happened to a paper, with who wrote it and when.';

-- Nobody reads or writes the tables themselves: the functions decide.
alter table public.papers enable row level security;
alter table public.paper_updates enable row level security;
revoke all on public.papers, public.paper_updates from public, anon, authenticated, service_role;

create trigger papers_audit after insert or update or delete on public.papers
  for each row execute function app.audit();
create trigger paper_updates_audit after insert or update or delete on public.paper_updates
  for each row execute function app.audit();

-- Every paper this person sees, the latest day first.
-- Errors: 42501 (without the power).
create function public.papers_book()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  reads boolean;
  edits boolean;
begin
  reads := me is not null and coalesce(app.holds(me, 'archive', false, null), false);
  edits := me is not null and coalesce(app.holds(me, 'archive', true, null), false);
  if not (reads or edits) then
    raise exception 'Official papers need the archive power' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'edit', edits,
    -- Sees only what they added.
    'limited', not reads,
    'papers', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', p.id, 'title', p.title, 'followed', p.followed, 'recipient', p.recipient,
        'day', to_char(p.day, 'YYYY-MM-DD'), 'status', p.status,
        'by', (select r.full_name from public.profiles r where r.id = p.added_by),
        'title_name', t.name, 'title_builtin', t.builtin,
        'updates', (select jsonb_agg(jsonb_build_object(
                             'by', (select r.full_name from public.profiles r where r.id = u.author),
                             'on', to_char(u.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
                             'at', to_char(u.created_at at time zone 'Africa/Algiers', 'HH24:MI'),
                             'status', u.status, 'body', u.body) order by u.created_at, u.id)
                      from public.paper_updates u where u.paper = p.id)))
        order by p.day desc, p.created_at desc, p.id desc)
        from public.papers p left join public.titles t on t.id = p.added_as
       where reads or p.added_by = me), '[]'::jsonb));
end;
$$;
comment on function public.papers_book() is 'P7.07: the official papers the signed-in person sees, with what happened to each.';
revoke all on function public.papers_book() from public, anon, service_role;
grant execute on function public.papers_book() to authenticated;

-- The section and its power are called Secretary (abdallah, 24 Dec); the papers stay official
-- papers. The key stays, so nobody's power changes.
update public.powers set name = '{"en": "Secretary", "fr": "Secrétariat", "ar": "الأمانة العامة"}' where key = 'archive';
