-- P7.01 to P7.03, P7.12, P7.13 Tasks and tickets (R82 to R85, R97): one thing, a
-- conversation, usable anywhere in the club.
--
-- Who reads one: whoever opened it, the people and the holders of the titles it is to, and
-- those added to it. One shown in Club tickets is also read by who sees Club tickets (the
-- tickets power, view). Who opened it and, for one shown there, who has that power's edit
-- change and delete it. A private one is only its people's: not even the app admin's list
-- has it.
--
-- Nobody reads or writes the tables themselves: the functions below decide.

-- Who can open to whom ------------------------------------------------------------------

-- The titles a ticket can go to, in the order shown.
create table public.ticket_targets (
  title uuid primary key references public.titles (id) on delete cascade
);
comment on table public.ticket_targets is 'P7.13: the titles a ticket can be opened to; for board_member, everyone on the board.';

create table public.ticket_rules (
  -- None: everyone with an account.
  opener uuid references public.titles (id) on delete cascade,
  -- None: any one person who holds a title in the club.
  target uuid references public.ticket_targets (title) on delete cascade,
  constraint ticket_rules_once unique nulls not distinct (opener, target)
);
create index ticket_rules_target on public.ticket_rules (target);
comment on table public.ticket_rules is 'P7.13: who can open tickets to whom.';

insert into public.ticket_targets (title)
select t.id from public.titles t
 where t.builtin in ('board_member', 'president', 'media_team', 'head_of_media', 'head_of_projects', 'logistics', 'external_relations', 'sponsoring');

-- As drawn (290:35566), and Sponsoring as External relations, which it was part of (R117).
insert into public.ticket_rules (opener, target)
select o.id, t.id
  from (values
    (null, array['board_member', 'external_relations', 'sponsoring']),
    ('member', array['', 'board_member', 'media_team', 'head_of_projects', 'logistics', 'external_relations', 'sponsoring']),
    ('board_member', array['', 'board_member', 'president', 'media_team', 'head_of_media', 'head_of_projects', 'logistics', 'external_relations', 'sponsoring']),
    ('media_team', array['', 'board_member', 'media_team', 'head_of_media', 'head_of_projects', 'logistics']),
    ('external_relations', array['', 'board_member', 'president', 'media_team', 'head_of_media', 'head_of_projects', 'logistics', 'external_relations', 'sponsoring']),
    ('sponsoring', array['', 'board_member', 'president', 'media_team', 'head_of_media', 'head_of_projects', 'logistics', 'external_relations', 'sponsoring']),
    ('chairman', array['board_member', 'president', 'head_of_projects', 'external_relations'])
  ) as r (opener, targets)
  left join public.titles o on o.builtin = r.opener
  cross join lateral unnest(r.targets) as k (key)
  left join public.titles t on t.builtin = k.key
 where (r.opener is null or o.id is not null) and (k.key = '' or t.id is not null);

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('ticket_rules', 73, false, 'operations',
    '{"en": "Who opens tickets to whom", "fr": "Qui ouvre des tickets à qui", "ar": "من يفتح التذاكر لمن"}',
    '{"en": "Choose which titles can open tickets, and to whom.", "fr": "Choisir quels titres peuvent ouvrir des tickets, et à qui.", "ar": "اختيار الألقاب التي تفتح التذاكر ولمن."}');

-- Holds this title in the whole club; for board_member, any title of the board.
create function app.has_title(person uuid, title uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.title_holders h join public.titles t on t.id = h.title
     where h.person = has_title.person and h.event is null
       and (h.title = has_title.title
            or t.on_board and exists (select 1 from public.titles b where b.id = has_title.title and b.builtin = 'board_member')));
$$;
revoke all on function app.has_title(uuid, uuid) from public, anon, authenticated;

-- This person may open a ticket to this title; without one, to any one person of the club.
create function app.may_open_to(person uuid, target uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.is_app_admin(may_open_to.person)
      or exists (select 1 from public.ticket_rules r
                  where r.target is not distinct from may_open_to.target
                    and (r.opener is null or app.has_title(may_open_to.person, r.opener)));
$$;
revoke all on function app.may_open_to(uuid, uuid) from public, anon, authenticated;

-- Tickets --------------------------------------------------------------------------------

create table public.tasks (
  id uuid primary key default app.uuid_v7(),
  title text not null check (length(btrim(title)) between 1 and 200),
  body text check (length(body) <= 8000),
  -- The parts added to it, in order: {id, kind, label?, ...}. Kinds: text, checklist, choices,
  -- date, file, link, person, pictures.
  parts jsonb not null default '[]' check (jsonb_typeof(parts) = 'array' and jsonb_array_length(parts) <= 40),
  due_on date,
  due_at time,
  -- What it is about: {kind: workshop, album or contact, id, name}.
  about jsonb check (jsonb_typeof(about) = 'object'),
  status text not null default 'todo' check (status in ('todo', 'doing', 'done')),
  done_at timestamptz,
  -- In Club tickets; otherwise only its people see it.
  shown boolean not null default false,
  -- None: the app opened it, or the account is gone.
  opened_by uuid references public.profiles (id) on delete set null,
  -- A letter from the sponsor page: {name, organisation, email}.
  letter jsonb check (jsonb_typeof(letter) = 'object'),
  created_at timestamptz not null default now(),
  -- When something last happened in it.
  moved_at timestamptz not null default now(),
  check (due_at is null or due_on is not null),
  check ((status = 'done') = (done_at is not null))
);
create index tasks_opened_by on public.tasks (opened_by, moved_at desc);
create index tasks_shown on public.tasks (moved_at desc) where shown;
comment on table public.tasks is 'P7.01: tasks and tickets, one thing (R82).';

-- Who it is to: people, and titles.
create table public.task_to (
  task uuid not null references public.tasks (id) on delete cascade,
  person uuid references public.profiles (id) on delete cascade,
  title uuid references public.titles (id) on delete cascade,
  position int not null default 0,
  check (num_nonnulls(person, title) = 1),
  constraint task_to_once unique nulls not distinct (task, person, title)
);
create index task_to_person on public.task_to (person);
create index task_to_title on public.task_to (title);
comment on table public.task_to is 'P7.02: who a task is to; a title is everyone who holds it, whenever they do.';

-- What a person is to a task, once they did something with it.
create table public.task_people (
  task uuid not null references public.tasks (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  -- Added to it, or joined from Club tickets.
  added boolean not null default false,
  offered boolean not null default false,
  took boolean not null default false,
  -- None: as it is without asking (its people follow it, whoever opened it doesn't: R85, R97).
  follows boolean,
  seen_at timestamptz,
  primary key (task, person)
);
create index task_people_person on public.task_people (person);
comment on table public.task_people is 'P7.03: who was added to a task, took it, follows it, and what they have read.';

create table public.task_entries (
  id uuid primary key default app.uuid_v7(),
  task uuid not null references public.tasks (id) on delete cascade,
  kind text not null check (kind in ('reply', 'took', 'left', 'added', 'joined', 'offered', 'status')),
  author uuid references public.profiles (id) on delete set null,
  -- Who was added.
  person uuid references public.profiles (id) on delete set null,
  status text check (status in ('todo', 'doing', 'done')),
  body text check (length(body) <= 8000),
  created_at timestamptz not null default clock_timestamp()
);
create index task_entries_task on public.task_entries (task, created_at);
create index task_entries_author on public.task_entries (author);
create index task_entries_person on public.task_entries (person);
-- Files of a ticket's parts and of its replies, in Tickets on the club Drive: up to 25 MB.
do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''profile_photo''::text', '''profile_photo''::text, ''task_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;
create table public.task_files (
  file uuid primary key references public.files (id) on delete cascade,
  -- None: sent, and its ticket or reply isn't yet.
  task uuid references public.tasks (id) on delete set null,
  -- The reply it came with; none for a part of the ticket.
  entry uuid references public.task_entries (id) on delete set null,
  position int not null default 0,
  -- Its ticket is gone, or it was taken off: the server sends it to the trash, then forgets it.
  dropped boolean not null default false,
  sent_at timestamptz not null default now()
);
create index task_files_task on public.task_files (task, position);
create index task_files_entry on public.task_files (entry);
create index task_files_loose on public.task_files (sent_at) where task is null;
comment on table public.task_files is 'P7.02, P7.03: the files of tickets and their replies.';
alter table public.task_files enable row level security;
revoke all on public.task_files from public, anon, authenticated, service_role;
comment on table public.task_entries is 'P7.03: a task''s conversation, replies and what happened.';

alter table public.ticket_targets enable row level security;
alter table public.ticket_rules enable row level security;
alter table public.tasks enable row level security;
alter table public.task_to enable row level security;
alter table public.task_people enable row level security;
alter table public.task_entries enable row level security;
revoke all on public.ticket_targets, public.ticket_rules, public.tasks, public.task_to, public.task_people, public.task_entries
  from public, anon, authenticated, service_role;
create trigger ticket_rules_audit after insert or update or delete on public.ticket_rules
  for each row execute function app.audit();

-- It is to them, by name or by a title they hold.
create function app.task_is_to(person uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.task_to x
                  where x.task = task_is_to.task
                    and (x.person = task_is_to.person or x.title is not null and app.has_title(task_is_to.person, x.title)));
$$;

create function app.task_on(person uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.tasks t where t.id = task_on.task and t.opened_by = task_on.person)
      or exists (select 1 from public.task_people p where p.task = task_on.task and p.person = task_on.person and (p.added or p.took))
      or app.task_is_to(task_on.person, task_on.task);
$$;

create function app.task_seen_by(person uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.task_on(task_seen_by.person, task_seen_by.task)
      or exists (select 1 from public.tasks t where t.id = task_seen_by.task and t.shown)
         and coalesce(app.holds(task_seen_by.person, 'tickets', false, null), false);
$$;

create function app.task_run_by(person uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.tasks t where t.id = task_run_by.task
                  and (t.opened_by = task_run_by.person
                       or (t.shown or app.task_on(task_run_by.person, t.id))
                          and coalesce(app.holds(task_run_by.person, 'tickets', true, null), false)));
$$;

create function app.task_follows(person uuid, task uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(
    (select p.follows from public.task_people p where p.task = task_follows.task and p.person = task_follows.person),
    exists (select 1 from public.task_people p where p.task = task_follows.task and p.person = task_follows.person and (p.added or p.took))
      or app.task_is_to(task_follows.person, task_follows.task));
$$;
revoke all on function app.task_is_to(uuid, uuid), app.task_on(uuid, uuid), app.task_seen_by(uuid, uuid),
  app.task_run_by(uuid, uuid), app.task_follows(uuid, uuid) from public, anon, authenticated;

-- Reading --------------------------------------------------------------------------------

create function app.task_file(file uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('id', f.id, 'name', f.name, 'mime', f.mime, 'size', f.size)
    from public.files f join public.task_files x on x.file = f.id
   where f.id = task_file.file and x.task is not null and not x.dropped;
$$;
revoke all on function app.task_file(uuid) from public, anon, authenticated;

create function app.at_day(at timestamptz)
returns text
language sql
stable
set search_path = ''
as $$ select to_char(at_day.at at time zone 'Africa/Algiers', 'YYYY-MM-DD') $$;
create function app.at_time(at timestamptz)
returns text
language sql
stable
set search_path = ''
as $$ select to_char(at_time.at at time zone 'Africa/Algiers', 'HH24:MI') $$;

create function app.task_who(person uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$ select jsonb_build_object('id', p.id, 'name', p.full_name) from public.profiles p where p.id = task_who.person $$;

-- Who it is to: {id, name} for a person, {title, name, builtin} for a title.
create function app.task_to_list(task uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(case when x.person is not null then app.task_who(x.person)
           else jsonb_strip_nulls(jsonb_build_object('title', t.id, 'name', t.name, 'builtin', t.builtin)) end order by x.position, x.person, x.title), '[]'::jsonb)
    from public.task_to x left join public.titles t on t.id = x.title
   where x.task = task_to_list.task;
$$;

-- One row of a list, as `viewer` sees it.
create function app.task_row(viewer uuid, t public.tasks)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', t.id, 'title', t.title, 'status', t.status,
    'by', app.task_who(t.opened_by), 'from', t.letter ->> 'name', 'organisation', t.letter ->> 'organisation',
    'to', app.task_to_list(t.id),
    'due', to_char(t.due_on, 'YYYY-MM-DD'), 'due_time', to_char(t.due_at, 'HH24:MI'),
    'day', app.at_day(t.moved_at), 'time', app.at_time(t.moved_at),
    'done', app.at_day(t.done_at),
    'last', (select jsonb_strip_nulls(jsonb_build_object('kind', e.kind, 'by', app.task_who(e.author),
                      'person', app.task_who(e.person), 'status', e.status, 'body', left(e.body, 200),
                      'files', (select jsonb_agg(app.task_file(x.file) order by x.position) from public.task_files x where x.entry = e.id and not x.dropped)))
               from public.task_entries e where e.task = t.id order by e.created_at desc, e.id desc limit 1),
    'new', (select nullif(count(*), 0) from public.task_entries e
             where e.task = t.id and e.kind = 'reply' and e.author is distinct from task_row.viewer
               and e.created_at > coalesce((select p.seen_at from public.task_people p where p.task = t.id and p.person = task_row.viewer), t.created_at)),
    -- Not opened yet by one it is to.
    'unseen', case when t.opened_by is distinct from task_row.viewer and not exists (
                select 1 from public.task_people p where p.task = t.id and p.person = task_row.viewer and p.seen_at is not null) then true end));
$$;
revoke all on function app.at_day(timestamptz), app.at_time(timestamptz), app.task_who(uuid), app.task_to_list(uuid),
  app.task_row(uuid, public.tasks) from public, anon, authenticated;

-- Tasks and tickets (P7.01): `mine`, for the reader or what they follow, not done; `opened`,
-- everything they opened, done or not, the latest 200. A row can be in both. `parts`: the parts
-- of workshops sent to them (P1.12), while the draft still misses them. `club`: how many are
-- open in Club tickets, for who sees it.
create function public.tasks_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  board boolean;
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  board := coalesce(app.holds(me, 'tickets', false, null), false);
  return jsonb_strip_nulls(jsonb_build_object(
    'mine', (select coalesce(jsonb_agg(app.task_row(me, t) order by t.moved_at desc, t.id), '[]'::jsonb)
               from public.tasks t
              where t.status <> 'done'
                and (t.id in (select x.task from public.task_to x
                               where x.person = me
                                  or x.title in (select b.id from public.titles b where app.has_title(me, b.id))
                              union select p.task from public.task_people p where p.person = me)
                     or t.opened_by = me)
                and case when t.opened_by = me and not app.task_is_to(me, t.id) then app.task_follows(me, t.id)
                         when app.task_on(me, t.id) then coalesce((select p.follows from public.task_people p where p.task = t.id and p.person = me), true)
                              or app.task_is_to(me, t.id)
                         else t.shown and board and app.task_follows(me, t.id) end),
    'opened', (select coalesce(jsonb_agg(app.task_row(me, t) order by t.moved_at desc, t.id), '[]'::jsonb)
                 from (select * from public.tasks o where o.opened_by = me order by o.moved_at desc, o.id limit 200) t),
    'parts', (select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('workshop', w.id, 'name', w.name, 'part', k.part,
                       'by', app.task_who(k.sent_by), 'day', app.at_day(k.sent_at), 'time', app.at_time(k.sent_at))) order by k.sent_at desc, k.part), '[]'::jsonb)
                from public.workshop_tickets k join public.workshops w on w.id = k.workshop
               where k.person = me and k.part = any (app.workshop_missing(w))),
    'club', case when board then (select count(*) from public.tasks t where t.shown and t.status <> 'done') end));
end;
$$;
comment on function public.tasks_list() is 'P7.01: my tasks and tickets, those I opened, and how many are open in the club.';

-- Club tickets (P7.12): every one shown there, open or done (the latest 200 done).
create function public.club_tickets(done boolean default false)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not coalesce(app.holds(me, 'tickets', false, null), false) then
    raise exception 'Club tickets need the tickets power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(app.task_row(me, t) order by t.moved_at desc, t.id)
      from (select * from public.tasks o
             where o.shown and (o.status = 'done') = coalesce(club_tickets.done, false)
             order by o.moved_at desc, o.id limit case when club_tickets.done then 200 end) t), '[]'::jsonb);
end;
$$;
comment on function public.club_tickets(boolean) is 'P7.12: the tickets shown in Club tickets.';

-- One of them, whole (P7.03). W-404 (P0002) when it isn't there or isn't theirs to see: the
-- two aren't told apart.
create function public.task_page(task uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  t public.tasks;
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  select * into t from public.tasks x where x.id = task_page.task;
  if not found or not app.task_seen_by(me, t.id) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  return app.task_row(me, t) || jsonb_strip_nulls(jsonb_build_object(
    'body', t.body,
    -- A file with its name and size; one whose file is gone isn't shown.
    -- An album with how many of its pictures the reader sees.
    'parts', (select coalesce(jsonb_agg(p.v || case p.v ->> 'kind'
                       when 'file' then jsonb_build_object('of', app.task_file((p.v ->> 'file')::uuid))
                       when 'pictures' then jsonb_build_object('pictures', (select count(*) from public.media_items i
                         where i.album::text = p.v ->> 'album' and i.kind = 'picture' and not i.hidden and app.sees_media(me, i)))
                       else '{}'::jsonb end order by p.n), '[]'::jsonb)
                from jsonb_array_elements(t.parts) with ordinality as p (v, n)
               where p.v ->> 'kind' <> 'file' or app.task_file((p.v ->> 'file')::uuid) is not null),
    -- A contact is named to everyone on it; `closed` when the reader can't open it.
    'about', t.about || case when t.about ->> 'kind' = 'contact' and not exists (
                select 1 from app.contacts_seen(me) c (id) where c.id::text = t.about ->> 'id') then '{"closed": true}'::jsonb else '{}'::jsonb end,
    'shown', t.shown, 'letter', t.letter,
    'opened_on', app.at_day(t.created_at),
    'on', app.task_on(me, t.id), 'runs', app.task_run_by(me, t.id), 'follows', app.task_follows(me, t.id),
    'offered', (select p.offered from public.task_people p where p.task = t.id and p.person = me and p.offered),
    -- Taking it is for the people of a title it is to.
    'may_take', exists (select 1 from public.task_to x where x.task = t.id and x.title is not null) and app.task_on(me, t.id),
    'taken', (select coalesce(jsonb_agg(app.task_who(p.person)), '[]'::jsonb) from public.task_people p where p.task = t.id and p.took),
    'people', (select coalesce(jsonb_agg(app.task_who(u.id) order by u.first, u.id), '[]'::jsonb) from (
                 select x.id, min(x.first) as first from (
                   select t.opened_by as id, 0 as first where t.opened_by is not null
                   union all select o.person, 1 from public.task_to o where o.task = t.id and o.person is not null
                   union all select p.person, 2 from public.task_people p where p.task = t.id and (p.added or p.took)) x group by x.id) u),
    'offers', case when app.task_run_by(me, t.id) then
                (select jsonb_agg(app.task_who(p.person)) from public.task_people p where p.task = t.id and p.offered) end,
    'entries', (select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', e.id, 'kind', e.kind, 'by', app.task_who(e.author),
                          'person', app.task_who(e.person), 'status', e.status, 'body', e.body,
                          'files', (select jsonb_agg(app.task_file(x.file) order by x.position) from public.task_files x where x.entry = e.id and not x.dropped),
                          'day', app.at_day(e.created_at), 'time', app.at_time(e.created_at))) order by e.created_at, e.id), '[]'::jsonb)
                  from public.task_entries e where e.task = t.id)));
end;
$$;
comment on function public.task_page(uuid) is 'P7.03: a task or ticket with its conversation.';

-- The tickets about a contact (P7.05), an album or a workshop, among those the reader sees,
-- the newest reply first.
create function public.tickets_about(kind text, about uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  return (select coalesce(jsonb_agg(jsonb_build_object('id', x.id, 'title', x.title) order by x.moved_at desc, x.id), '[]'::jsonb)
            from (select t.id, t.title, t.moved_at from public.tasks t
                   where t.about ->> 'kind' = tickets_about.kind and t.about ->> 'id' = tickets_about.about::text
                     and app.task_seen_by(me, t.id)
                   order by t.moved_at desc, t.id limit 50) x);
end;
$$;
comment on function public.tickets_about(text, uuid) is 'P7.05: the tickets about a contact that I see.';

-- Who the reader can open a ticket to (P7.02): `person`, any one person; and the titles, with
-- how many hold each and who, when it is only one.
create function public.ticket_targets()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'person', app.may_open_to(me, null),
    'titles', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin,
               'people', h.n, 'only', case when h.n = 1 then h.name end)) order by t.sort, t.name)
        from public.ticket_targets g join public.titles t on t.id = g.title
        cross join lateral (select count(*) as n, min(p.full_name) as name from public.profiles p
                             where p.closed_at is null and app.has_title(p.id, t.id)) h
       where h.n > 0 and app.may_open_to(me, t.id)), '[]'::jsonb));
end;
$$;
comment on function public.ticket_targets() is 'P7.02: who I can open a ticket to.';

revoke all on function public.tasks_list(), public.club_tickets(boolean), public.task_page(uuid), public.ticket_targets(), public.tickets_about(text, uuid)
  from public, anon, service_role;
grant execute on function public.tasks_list(), public.club_tickets(boolean), public.task_page(uuid), public.ticket_targets(), public.tickets_about(text, uuid)
  to authenticated;

-- Writing --------------------------------------------------------------------------------

-- What happened, for the Inbox of `people`; one unread note a ticket, the latest thing in it.
create function app.task_tell(task uuid, people uuid[], what text, by uuid, line text default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  t public.tasks;
  said jsonb;
begin
  select * into t from public.tasks x where x.id = task_tell.task;
  said := jsonb_strip_nulls(jsonb_build_object('task', t.id, 'title', t.title, 'what', task_tell.what, 'by', task_tell.by,
    'by_name', (select p.full_name from public.profiles p where p.id = task_tell.by), 'line', left(btrim(task_tell.line), 200)));
  delete from public.inbox_notes n
   where n.kind = 'ticket' and n.read_at is null and n.data ->> 'task' = t.id::text and n.person = any (task_tell.people)
     -- That it is new, or that they were added, says more than a reply.
     and (n.data ->> 'what' = 'reply' or task_tell.what <> 'reply');
  insert into public.inbox_notes (person, kind, data)
  select p.id, 'ticket', said from public.profiles p
   where p.id = any (task_tell.people) and p.closed_at is null and p.id is distinct from task_tell.by
     and not exists (select 1 from public.inbox_notes n
                      where n.person = p.id and n.kind = 'ticket' and n.read_at is null and n.data ->> 'task' = t.id::text);
end;
$$;

-- Everyone it is to, added to it, and who opened it.
create function app.task_everyone(task uuid)
returns uuid[]
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(array_agg(distinct x.id), '{}') from (
    select t.opened_by as id from public.tasks t where t.id = task_everyone.task and t.opened_by is not null
    union select o.person from public.task_to o where o.task = task_everyone.task and o.person is not null
    union select p.id from public.task_to o join public.profiles p on app.has_title(p.id, o.title)
           where o.task = task_everyone.task and o.title is not null and p.closed_at is null
    union select p.person from public.task_people p where p.task = task_everyone.task and (p.added or p.took or p.follows)) x;
$$;
revoke all on function app.task_tell(uuid, uuid[], text, uuid, text), app.task_everyone(uuid) from public, anon, authenticated;

-- Something happened: it goes to the top of the lists, and its author has read it.
create function app.task_moved(task uuid, by uuid)
returns void
language sql
volatile
security definer
set search_path = ''
as $$
  update public.tasks t set moved_at = clock_timestamp() where t.id = task_moved.task;
  insert into public.task_people as p (task, person, seen_at) values (task_moved.task, task_moved.by, clock_timestamp())
  on conflict on constraint task_people_pkey do update set seen_at = excluded.seen_at;
$$;
revoke all on function app.task_moved(uuid, uuid) from public, anon, authenticated;

-- A part as the app may write it: known, whole, and not too long.
create function app.valid_task_part(x jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select jsonb_typeof(x) = 'object' and coalesce(length(x ->> 'id') between 1 and 40, false)
     and length(coalesce(x ->> 'label', '')) <= 200 and pg_column_size(x) <= 20000
     and case x ->> 'kind'
       when 'text' then length(coalesce(x ->> 'text', '')) <= 4000
       when 'date' then coalesce(x ->> 'day', '') ~ '^([0-9]{4}-[0-9]{2}-[0-9]{2})?$'
       when 'link' then coalesce(x ->> 'url', '') ~* '^https?://[^\s]{3,}$' and length(x ->> 'url') <= 1000
       when 'person' then coalesce(x ->> 'person', '') ~ '^[0-9a-f-]{36}$'
       when 'pictures' then coalesce(x ->> 'album', '') ~ '^[0-9a-f-]{36}$'
       when 'file' then coalesce(x ->> 'file', '') ~ '^[0-9a-f-]{36}$'
       when 'checklist' then jsonb_typeof(x -> 'items') = 'array' and jsonb_array_length(x -> 'items') between 1 and 100
         and not exists (select 1 from jsonb_array_elements(case when jsonb_typeof(x -> 'items') = 'array' then x -> 'items' else '[]' end) i
                          where coalesce(length(btrim(i ->> 'text')), 0) not between 1 and 300)
       when 'choices' then jsonb_typeof(x -> 'items') = 'array' and jsonb_array_length(x -> 'items') between 1 and 50
         and not exists (select 1 from jsonb_array_elements(case when jsonb_typeof(x -> 'items') = 'array' then x -> 'items' else '[]' end) i
                          where coalesce(length(btrim(i ->> 'text')), 0) not between 1 and 300)
       else false end;
$$;
revoke all on function app.valid_task_part(jsonb) from public, anon, authenticated;

-- Opens one, or changes it with its `id` (P7.02), and answers its id. `entry`:
--   {id?, title, body?, parts, due?, due_time?, about?, shown, follow, to: [{person} or {title}]}
-- To oneself alone it is a note: never in Club tickets. Changing one keeps who it is to unless
-- `to` says otherwise, and only what is new in `to` is checked.
-- Errors: 42501, P0002, 22023.
create function public.save_task(entry jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  it uuid := nullif(entry ->> 'id', '')::uuid;
  fresh boolean := nullif(entry ->> 'id', '') is null;
  the_title text := btrim(coalesce(entry ->> 'title', ''));
  the_body text := nullif(btrim(coalesce(entry ->> 'body', '')), '');
  the_parts jsonb := coalesce(entry -> 'parts', '[]');
  the_about jsonb := nullif(entry -> 'about', 'null');
  day date := nullif(entry ->> 'due', '')::date;
  note boolean;
  x record;
begin
  if me is null then
    raise exception 'Tasks need an account' using errcode = '42501';
  end if;
  if not fresh and not app.task_seen_by(me, it) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not fresh and not app.task_run_by(me, it) then
    raise exception 'Changing a ticket is for who opened it' using errcode = '42501';
  end if;
  if length(the_title) not between 1 and 200 or length(coalesce(the_body, '')) > 8000
     or jsonb_typeof(the_parts) <> 'array' or jsonb_array_length(the_parts) > 40
     or exists (select 1 from jsonb_array_elements(the_parts) p where not app.valid_task_part(p))
     or (the_about is not null and (jsonb_typeof(the_about) <> 'object' or (the_about ->> 'kind') is null
         or the_about ->> 'kind' not in ('workshop', 'album', 'contact') or length(coalesce(the_about ->> 'name', '')) > 200))
     or (fresh and coalesce(jsonb_array_length(entry -> 'to'), 0) = 0)
     or coalesce(jsonb_array_length(entry -> 'to'), 0) > 500 then
    raise exception 'The ticket isn''t complete' using errcode = '22023';
  end if;
  if entry ? 'to' then
    for x in select nullif(k ->> 'person', '')::uuid as person, nullif(k ->> 'title', '')::uuid as title
               from jsonb_array_elements(entry -> 'to') k loop
      continue when not fresh and exists (select 1 from public.task_to o where o.task = it
                                           and o.person is not distinct from x.person and o.title is not distinct from x.title);
      if num_nonnulls(x.person, x.title) <> 1 then
        raise exception 'The ticket isn''t complete' using errcode = '22023';
      end if;
      if x.person is distinct from me and not app.may_open_to(me, x.title) then
        raise exception 'You can''t open a ticket to them' using errcode = '42501';
      end if;
      if x.person is not null and x.person <> me
         and not exists (select 1 from public.profiles p where p.id = x.person and p.closed_at is null) then
        raise exception 'No such open account' using errcode = 'P0002';
      end if;
    end loop;
    note := not exists (select 1 from jsonb_array_elements(entry -> 'to') k where k ->> 'person' is distinct from me::text);
  else
    note := not exists (select 1 from public.task_to o where o.task = it and o.person is distinct from me);
  end if;

  if fresh then
    insert into public.tasks (title, body, parts, due_on, due_at, about, shown, opened_by)
    values (the_title, the_body, the_parts, day, case when day is not null then nullif(entry ->> 'due_time', '')::time end,
            the_about, coalesce((entry ->> 'shown')::boolean, false) and not note, me)
    returning id into it;
    insert into public.task_people (task, person, follows, seen_at)
    values (it, me, note or coalesce((entry ->> 'follow')::boolean, false), clock_timestamp());
  else
    update public.tasks t set title = the_title, body = the_body, parts = the_parts, due_on = day,
           due_at = case when day is not null then nullif(entry ->> 'due_time', '')::time end, about = the_about,
           shown = coalesce((entry ->> 'shown')::boolean, t.shown) and not note
     where t.id = it;
  end if;
  if entry ? 'to' then
    delete from public.task_to o where o.task = it and not exists (
      select 1 from jsonb_array_elements(entry -> 'to') k
       where (k ->> 'person')::uuid is not distinct from o.person and (k ->> 'title')::uuid is not distinct from o.title);
    insert into public.task_to (task, person, title, position)
    select it, nullif(k.v ->> 'person', '')::uuid, nullif(k.v ->> 'title', '')::uuid, k.n
      from jsonb_array_elements(entry -> 'to') with ordinality as k (v, n)
    on conflict on constraint task_to_once do update set position = excluded.position;
  end if;
  -- Its files: those of the parts it has now, sent by whoever saves it.
  update public.task_files f set task = null, dropped = true
   where f.task = it and f.entry is null
     and not exists (select 1 from jsonb_array_elements(the_parts) p where p ->> 'file' = f.file::text);
  update public.task_files f set task = it, position = p.n
    from public.files o, jsonb_array_elements(the_parts) with ordinality as p (v, n)
   where o.id = f.file and p.v ->> 'file' = f.file::text and f.task is null and not f.dropped and o.owner = me;
  if fresh and not note then
    perform app.task_tell(it, app.task_everyone(it), 'new', me, the_body);
  end if;
  return it;
end;
$$;
comment on function public.save_task(jsonb) is 'P7.02: opens a task or ticket, or changes one.';

-- A reply (P7.03), from anyone on it, with the files they sent for it. Answers the page again.
create function public.task_reply(task uuid, body text, files uuid[] default '{}')
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  said text := btrim(coalesce(body, ''));
  mine uuid[] := array(select f.file from public.task_files f join public.files o on o.id = f.file
                        where f.file = any (coalesce(files, '{}')) and f.task is null and not f.dropped and o.owner = (select auth.uid()));
  made uuid;
begin
  if me is null or not app.task_seen_by(me, task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not app.task_on(me, task) then
    raise exception 'Join the conversation to reply' using errcode = '42501';
  end if;
  if length(said) > 8000 or cardinality(mine) > 20 or (said = '' and cardinality(mine) = 0) then
    raise exception 'Nothing to send' using errcode = '22023';
  end if;
  insert into public.task_entries (task, kind, author, body) values (task, 'reply', me, nullif(said, '')) returning id into made;
  update public.task_files f set task = task_reply.task, entry = made, position = array_position(files, f.file) where f.file = any (mine);
  perform app.task_moved(task, me);
  perform app.task_tell(task, (select coalesce(array_agg(p), '{}') from unnest(app.task_everyone(task)) p where app.task_follows(p, task)),
    'reply', me, coalesce(nullif(said, ''), (select o.name from public.files o where o.id = mine[1])));
  return public.task_page(task);
end;
$$;
comment on function public.task_reply(uuid, text, uuid[]) is 'P7.03: replies in a ticket''s conversation.';

-- What someone does on a ticket: take, leave, follow, unfollow, join, offer, withdraw (the
-- offer), show or hide it in Club tickets. Answers the page again.
create function public.task_do(task uuid, what text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  t public.tasks;
  mine public.task_people;
  is_on boolean;
begin
  select * into t from public.tasks x where x.id = task for update;
  if me is null or not found or not app.task_seen_by(me, task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  is_on := app.task_on(me, task);
  insert into public.task_people (task, person) values (task, me) on conflict on constraint task_people_pkey do nothing;
  select * into mine from public.task_people p where p.task = task_do.task and p.person = me;
  case what
    when 'follow' then update public.task_people p set follows = true where p.task = t.id and p.person = me;
    when 'unfollow' then update public.task_people p set follows = false where p.task = t.id and p.person = me;
    when 'take' then
      if not is_on then raise exception 'Join the conversation first' using errcode = '42501'; end if;
      if not mine.took then
        update public.task_people p set took = true, follows = true where p.task = t.id and p.person = me;
        update public.tasks x set status = 'doing' where x.id = t.id and x.status = 'todo';
        insert into public.task_entries (task, kind, author) values (t.id, 'took', me);
        perform app.task_moved(t.id, me);
        if app.task_follows(t.opened_by, t.id) then
          perform app.task_tell(t.id, array[t.opened_by], 'took', me);
        end if;
      end if;
    when 'leave' then
      if mine.took then
        update public.task_people p set took = false where p.task = t.id and p.person = me;
        insert into public.task_entries (task, kind, author) values (t.id, 'left', me);
        perform app.task_moved(t.id, me);
      end if;
    when 'join' then
      if not is_on then
        update public.task_people p set added = true, follows = true, offered = false where p.task = t.id and p.person = me;
        insert into public.task_entries (task, kind, author) values (t.id, 'joined', me);
        perform app.task_moved(t.id, me);
      end if;
    when 'offer' then
      if not is_on and not mine.offered then
        update public.task_people p set offered = true where p.task = t.id and p.person = me;
        insert into public.task_entries (task, kind, author) values (t.id, 'offered', me);
        perform app.task_moved(t.id, me);
        perform app.task_tell(t.id, array[t.opened_by], 'offer', me);
      end if;
    when 'withdraw' then
      update public.task_people p set offered = false where p.task = t.id and p.person = me;
      delete from public.task_entries e where e.task = t.id and e.kind = 'offered' and e.author = me;
    when 'show', 'hide' then
      if not app.task_run_by(me, t.id) then
        raise exception 'Changing a ticket is for who opened it' using errcode = '42501';
      end if;
      update public.tasks x set shown = what = 'show'
        and exists (select 1 from public.task_to o where o.task = x.id and o.person is distinct from x.opened_by)
       where x.id = t.id;
    else raise exception 'Not something a ticket does' using errcode = '22023';
  end case;
  return public.task_page(t.id);
end;
$$;
comment on function public.task_do(uuid, text) is 'P7.03, P7.12: takes a ticket, follows it, joins it, offers help, shows it in Club tickets.';

-- To do, In progress or Done (P7.03): anyone on it. Done tells who follows it.
create function public.task_status(task uuid, status text)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  t public.tasks;
begin
  select * into t from public.tasks x where x.id = task for update;
  if me is null or not found or not app.task_seen_by(me, task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not app.task_on(me, task) then
    raise exception 'Only its people change its status' using errcode = '42501';
  end if;
  if status is null or status not in ('todo', 'doing', 'done') then
    raise exception 'Not a status' using errcode = '22023';
  end if;
  if t.status <> status then
    update public.tasks x set status = task_status.status, done_at = case when task_status.status = 'done' then now() end where x.id = t.id;
    insert into public.task_entries (task, kind, author, status) values (t.id, 'status', me, status);
    perform app.task_moved(t.id, me);
    if status = 'done' then
      perform app.task_tell(t.id, (select coalesce(array_agg(p), '{}') from unnest(app.task_everyone(t.id)) p where app.task_follows(p, t.id)), 'done', me);
    end if;
  end if;
  return public.task_page(t.id);
end;
$$;
comment on function public.task_status(uuid, text) is 'P7.03: changes where a ticket stands.';

-- Adds people to it: anyone on it, or who runs it.
create function public.task_add_people(task uuid, people uuid[])
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  who uuid;
  put uuid[] := '{}';
begin
  if me is null or not app.task_seen_by(me, task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not (app.task_on(me, task) or app.task_run_by(me, task)) then
    raise exception 'Only its people add others' using errcode = '42501';
  end if;
  if coalesce(cardinality(people), 0) not between 1 and 50 then
    raise exception 'Nobody to add' using errcode = '22023';
  end if;
  for who in select distinct p.id from public.profiles p where p.id = any (people) and p.closed_at is null and not app.task_on(p.id, task) loop
    insert into public.task_people as p (task, person, added, follows) values (task, who, true, true)
    on conflict on constraint task_people_pkey do update set added = true, follows = true, offered = false;
    insert into public.task_entries (task, kind, author, person) values (task, 'added', me, who);
    put := put || who;
  end loop;
  if cardinality(put) > 0 then
    perform app.task_moved(task, me);
    perform app.task_tell(task, put, 'added', me);
  end if;
  return public.task_page(task);
end;
$$;
comment on function public.task_add_people(uuid, uuid[]) is 'P7.03: adds people to a ticket.';

-- I have read it up to now.
create function public.task_seen(task uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.task_seen_by(me, task_seen.task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  insert into public.task_people as p (task, person, seen_at) values (task_seen.task, me, clock_timestamp())
  on conflict on constraint task_people_pkey do update set seen_at = excluded.seen_at;
  -- Its note in the Inbox has said what it had to.
  update public.inbox_notes n set read_at = now()
   where n.person = me and n.kind = 'ticket' and n.read_at is null and n.data ->> 'task' = task_seen.task::text;
end;
$$;
comment on function public.task_seen(uuid) is 'P7.03: I opened this ticket.';

-- Ticks an item of a checklist, or picks a choice (which unpicks the others): anyone on it.
create function public.task_tick(task uuid, part text, item int, ticked boolean)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  t public.tasks;
  k int;
  p jsonb;
begin
  select * into t from public.tasks x where x.id = task for update;
  if me is null or not found or not app.task_seen_by(me, task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not app.task_on(me, task) then
    raise exception 'Join the conversation first' using errcode = '42501';
  end if;
  select e.n - 1, e.v into k, p from jsonb_array_elements(t.parts) with ordinality as e (v, n) where e.v ->> 'id' = part limit 1;
  if p is null or p ->> 'kind' not in ('checklist', 'choices') or item is null or p -> 'items' -> item is null or item < 0 then
    raise exception 'No such item' using errcode = '22023';
  end if;
  p := jsonb_set(p, '{items}', (
    select jsonb_agg(case when i.n - 1 = item then i.v || jsonb_build_object('on', coalesce(ticked, false))
                          when p ->> 'kind' = 'choices' and coalesce(ticked, false) then i.v || '{"on": false}'
                          else i.v end order by i.n)
      from jsonb_array_elements(p -> 'items') with ordinality as i (v, n)));
  update public.tasks x set parts = jsonb_set(x.parts, array[k::text], p) where x.id = t.id;
  return public.task_page(t.id);
end;
$$;
comment on function public.task_tick(uuid, text, int, boolean) is 'P7.03: ticks an item of a ticket''s checklist.';

-- Deletes it with its conversation and the notes about it: who opened it, and who runs
-- Club tickets.
create function public.delete_task(task uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.task_seen_by(me, delete_task.task) then
    raise exception 'No such ticket' using errcode = 'P0002';
  end if;
  if not app.task_run_by(me, delete_task.task) then
    raise exception 'Deleting a ticket is for who opened it' using errcode = '42501';
  end if;
  delete from public.inbox_notes n where n.kind = 'ticket' and n.data ->> 'task' = delete_task.task::text;
  -- The server sends its files to the trash the next time it is asked.
  update public.task_files f set task = null, entry = null, dropped = true where f.task = delete_task.task;
  delete from public.tasks t where t.id = delete_task.task;
end;
$$;
comment on function public.delete_task(uuid) is 'P7.03: deletes a ticket.';

-- Who can open tickets to whom (P7.13) ----------------------------------------------------

create function public.ticket_rules()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not coalesce(app.holds(me, 'ticket_rules', false, null), false) then
    raise exception 'This needs the power to choose who opens tickets' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'edit', coalesce(app.holds(me, 'ticket_rules', true, null), false),
    'titles', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'name', t.name, 'builtin', t.builtin)) order by t.sort, t.name)
                 from public.titles t where t.builtin is distinct from 'app_admin'),
    'targets', coalesce((select jsonb_agg(g.title order by t.sort, t.name) from public.ticket_targets g join public.titles t on t.id = g.title), '[]'::jsonb),
    'rules', coalesce((select jsonb_agg(jsonb_build_object('opener', r.opener, 'target', r.target)) from public.ticket_rules r), '[]'::jsonb));
end;
$$;
comment on function public.ticket_rules() is 'P7.13: who can open tickets to whom.';

create function public.save_ticket_rules(targets uuid[], rules jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
begin
  if me is null or not coalesce(app.holds(me, 'ticket_rules', true, null), false) then
    raise exception 'This needs the power to choose who opens tickets' using errcode = '42501';
  end if;
  if jsonb_typeof(rules) is distinct from 'array' or jsonb_array_length(rules) > 5000
     or exists (select 1 from jsonb_array_elements(rules) r
                 where nullif(r ->> 'target', '') is not null and not (r ->> 'target')::uuid = any (coalesce(targets, '{}'))) then
    raise exception 'The rules aren''t complete' using errcode = '22023';
  end if;
  -- Only what changed, so the log says what did.
  delete from public.ticket_rules r where not exists (
    select 1 from jsonb_array_elements(rules) x
     where nullif(x ->> 'opener', '')::uuid is not distinct from r.opener and nullif(x ->> 'target', '')::uuid is not distinct from r.target);
  delete from public.ticket_targets g where not g.title = any (coalesce(targets, '{}'));
  insert into public.ticket_targets (title) select t.id from public.titles t where t.id = any (targets) on conflict do nothing;
  insert into public.ticket_rules (opener, target)
  select nullif(x ->> 'opener', '')::uuid, nullif(x ->> 'target', '')::uuid from jsonb_array_elements(rules) x
   where nullif(x ->> 'target', '') is null or exists (select 1 from public.ticket_targets g where g.title = (x ->> 'target')::uuid)
  on conflict do nothing;
end;
$$;
comment on function public.save_ticket_rules(uuid[], jsonb) is 'P7.13: sets who can open tickets to whom.';

revoke all on function public.save_task(jsonb), public.task_reply(uuid, text, uuid[]), public.task_do(uuid, text), public.task_status(uuid, text),
  public.task_add_people(uuid, uuid[]), public.task_seen(uuid), public.delete_task(uuid), public.task_tick(uuid, text, int, boolean),
  public.ticket_rules(), public.save_ticket_rules(uuid[], jsonb) from public, anon, service_role;
grant execute on function public.save_task(jsonb), public.task_reply(uuid, text, uuid[]), public.task_do(uuid, text), public.task_status(uuid, text),
  public.task_add_people(uuid, uuid[]), public.task_seen(uuid), public.delete_task(uuid), public.task_tick(uuid, text, int, boolean),
  public.ticket_rules(), public.save_ticket_rules(uuid[], jsonb) to authenticated;

-- The functions below are the server's: it says who is asking -----------------------------

-- A file the Drive has, sent by someone with an account: its id here.
create function public.task_file_add(viewer uuid, file jsonb)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  made uuid;
begin
  if not public.task_file_may(viewer) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (task_file_add.file ->> 'drive_id', task_file_add.file ->> 'name', task_file_add.file ->> 'mime',
          (task_file_add.file ->> 'size')::bigint, 'task_file', viewer)
  returning id into made;
  insert into public.task_files (file) values (made);
  return made;
end;
$$;
comment on function public.task_file_add(uuid, jsonb) is 'P7.02: records a file sent for a ticket; the server asks.';

-- Anyone with an open account, 50 a day at most: everyone can open a ticket or write a note.
create function public.task_file_may(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.profiles p where p.id = task_file_may.viewer and p.closed_at is null)
     and (select count(*) from public.files f where f.owner = task_file_may.viewer and f.purpose = 'task_file'
           and f.created_at > now() - interval '1 day') < 50;
$$;
comment on function public.task_file_may(uuid) is 'P7.02: whether this person may send a file for a ticket; the server asks.';

-- Whoever reads the ticket opens its files; one just sent, who sent it.
create function public.task_file_opens(viewer uuid, file uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.task_files x join public.files f on f.id = x.file
                  where x.file = task_file_opens.file and not x.dropped
                    and case when x.task is null then f.owner = task_file_opens.viewer
                             else app.task_seen_by(task_file_opens.viewer, x.task) end);
$$;
comment on function public.task_file_opens(uuid, uuid) is 'P7.03: whether this person may open a ticket''s file; the server asks.';

-- The files no ticket has any more, for the trash: as papers' scans (paper_scans_unused).
create function public.task_files_unused(viewer uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  asked uuid[] := coalesce(task_files_unused.files, '{}');
begin
  if task_files_unused.gone then
    delete from public.files f using public.task_files s
     where s.file = f.id and f.id = any (asked) and s.task is null
       and (s.dropped or f.owner = task_files_unused.viewer or s.sent_at < now() - interval '7 days');
    return '[]'::jsonb;
  end if;
  return (select coalesce(jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id)), '[]'::jsonb)
    from (select f.id, f.drive_id
            from public.task_files s join public.files f on f.id = s.file
           where s.task is null
             and (s.dropped or (f.id = any (asked) and f.owner = task_files_unused.viewer)
                  or s.sent_at < now() - interval '7 days')
           order by s.sent_at limit 50) u);
end;
$$;
comment on function public.task_files_unused(uuid, uuid[], boolean) is 'P7.03: tickets'' files that go to the Drive''s trash; the server asks.';
revoke all on function public.task_file_add(uuid, jsonb), public.task_file_may(uuid), public.task_file_opens(uuid, uuid),
  public.task_files_unused(uuid, uuid[], boolean) from public, anon, authenticated;
grant execute on function public.task_file_add(uuid, jsonb), public.task_file_may(uuid), public.task_file_opens(uuid, uuid),
  public.task_files_unused(uuid, uuid[], boolean) to service_role;
