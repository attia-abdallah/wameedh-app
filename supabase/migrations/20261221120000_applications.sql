-- P1.04 Apply (Figma 56:2224, one tap 56:2183), vision 7.1, 7.4 to 7.6.
-- * One application per person and workshop. Its answers are kept by question id, so
--   reordering or rewording the form never mixes them up.
-- * Every application is reviewed; nobody is accepted by arriving first (7.1). Past the
--   closing, or once "when seats fill" has filled, people join the waiting list.
-- * The auto-flag rule is worked out here and never told to the applicant.
-- * An answer by question type: text for short, paragraph, number, phone, email, date
--   (2026-12-08), time (14:00), choice, dropdown, yes_no ("yes", "no") and scale ("4"); a
--   list of values for checkboxes; a list per row of picked columns for the grids
--   ([["0"], ["2"]]); a list of file ids for files, each uploaded by the applicant.

alter table public.files drop constraint files_purpose_check;
alter table public.files add constraint files_purpose_check
  check (purpose in ('profile_photo', 'font', 'application_file'));

create table public.workshop_applications (
  id uuid primary key default app.uuid_v7(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  status text not null default 'sent' check (status in ('sent', 'waiting', 'accepted', 'declined', 'withdrawn')),
  answers jsonb not null default '{}'::jsonb check (jsonb_typeof(answers) = 'object'),
  flagged boolean not null default false,
  sent_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (workshop, person)
);
create index workshop_applications_person on public.workshop_applications (person);
comment on table public.workshop_applications is 'P1.04: who applied to what, with their answers; read and written by the functions only.';
alter table public.workshop_applications enable row level security;
revoke all on public.workshop_applications from anon, authenticated;

-- Whether a workshop that closes when its seats fill has filled.
create function app.workshop_full(w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.closes = 'seats' and w.seats is not null and w.seats <= (
    select count(*) from public.workshop_applications a
     where a.workshop = w.id and a.status in ('sent', 'accepted'));
$$;
revoke all on function app.workshop_full(public.workshops) from public, anon, authenticated;

-- "When seats fill" closes once that many have applied (7.5); the waiting list doesn't count.
create or replace function app.workshop_open(w public.workshops)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case w.closes
    when 'date' then now() < w.closes_at
    when 'by_hand' then w.closed_by_hand_at is null
    when 'before_first' then coalesce(now() < (
      select min((s.day + coalesce(s.starts, '00:00')) at time zone 'Africa/Algiers')
        - make_interval(hours => w.closes_hours)
      from public.workshop_sessions s where s.workshop = w.id and s.day is not null), true)
    when 'last' then coalesce(now() < (
      select max((coalesce(s.ends_day, s.day) + coalesce(s.starts, '00:00')) at time zone 'Africa/Algiers')
      from public.workshop_sessions s where s.workshop = w.id and s.day is not null), true)
    when 'seats' then w.closed_by_hand_at is null and not app.workshop_full(w)
    else w.closed_by_hand_at is null end;
$$;

-- Whether an answer says nothing.
create function app.answer_empty(v jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select case jsonb_typeof(v)
    when 'string' then length(btrim(v #>> '{}')) = 0
    when 'array' then not exists (
      select 1 from jsonb_array_elements(v) e
       where not (jsonb_typeof(e.value) = 'array' and jsonb_array_length(e.value) = 0))
    when 'number' then false
    when 'boolean' then false
    else true end;
$$;
revoke all on function app.answer_empty(jsonb) from public, anon, authenticated;

-- The published workshop this person may apply to, or an error: P0002 (not there, or not
-- for them to see), 42501 (they see it but can't apply).
create function app.may_apply(me uuid, workshop uuid)
returns public.workshops
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshops;
begin
  select * into w from public.workshops x where x.id = may_apply.workshop and x.published_at is not null;
  if not found or me is null or (w.audience is not null and not app.audience_can(me, w.audience, false)) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not exists (select 1 from public.profiles p where p.id = me and p.closed_at is null)
     or (w.audience is not null and not app.audience_can(me, w.audience, true)) then
    raise exception 'This one is for other people' using errcode = '42501';
  end if;
  return w;
end;
$$;
revoke all on function app.may_apply(uuid, uuid) from public, anon, authenticated;

-- What Apply shows: the questions as applicants see them (no auto-flag rule, no hint
-- for reviewers).
create function public.application_form(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshops := app.may_apply((select auth.uid()), application_form.workshop);
begin
  return jsonb_build_object(
    'questions', case when w.no_questions then '[]'::jsonb else coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', q.id, 'kind', q.kind, 'label', q.label, 'help', q.help, 'required', q.required,
        'settings', q.settings - 'machine')) order by q.position)
      from public.workshop_questions q where q.workshop = w.id), '[]'::jsonb) end);
end;
$$;
comment on function public.application_form(uuid) is 'P1.04: the questions an applicant answers.';
revoke all on function public.application_form(uuid) from public, anon;
grant execute on function public.application_form(uuid) to authenticated;

-- Sends an application, or joins the waiting list. Answers {"status"} ("sent" or
-- "waiting"), or {"closed": "18:00"} when it closed meanwhile and nothing was sent.
-- Errors: P0002, 42501 (as above), 23505 (already applied), 22023 (a required answer is
-- missing, or a file isn't the applicant's).
create function public.send_application(workshop uuid, answers jsonb, waiting boolean default false)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops := app.may_apply(me, send_application.workshop);
  q public.workshop_questions;
  v jsonb;
  kept jsonb := '{}'::jsonb;
  flags boolean := false;
  is_open boolean;
  last_day date;
  became text;
begin
  -- One at a time per workshop, so the last seat isn't taken twice.
  perform 1 from public.workshops x where x.id = w.id for update;
  select max(coalesce(s.ends_day, s.day)) into last_day from public.workshop_sessions s where s.workshop = w.id;
  is_open := app.workshop_open(w)
    and not (last_day is not null and last_day < (now() at time zone 'Africa/Algiers')::date);
  if not is_open and (not coalesce(waiting, false)
                      or (last_day is not null and last_day < (now() at time zone 'Africa/Algiers')::date)) then
    return jsonb_build_object('closed', to_char(
      coalesce(w.closed_by_hand_at, case when w.closes = 'date' then w.closes_at end, now())
        at time zone 'Africa/Algiers', 'HH24:MI'));
  end if;
  if not w.no_questions then
    for q in select * from public.workshop_questions x
              where x.workshop = w.id and x.kind <> 'picture' order by x.position loop
      v := send_application.answers -> q.id::text;
      if v is null or app.answer_empty(v) then
        if q.required then
          raise exception 'A required answer is missing' using errcode = '22023';
        end if;
        continue;
      end if;
      if length(v::text) > 20000 then
        raise exception 'This answer is too long' using errcode = '22023';
      end if;
      if q.kind = 'file' and (jsonb_typeof(v) <> 'array' or exists (
           select 1 from jsonb_array_elements_text(v) f
            where not exists (select 1 from public.files x
                               where x.id::text = f.value and x.owner = me and x.purpose = 'application_file'))) then
        raise exception 'This file isn''t yours' using errcode = '22023';
      end if;
      kept := kept || jsonb_build_object(q.id::text, v);
      if q.flag ->> 'answer' is not null and (v = q.flag -> 'answer'
           or (jsonb_typeof(v) = 'array' and v ? (q.flag ->> 'answer'))) then
        flags := true;
      end if;
    end loop;
  end if;
  became := case when is_open then 'sent' else 'waiting' end;
  insert into public.workshop_applications as a (workshop, person, status, answers, flagged)
  values (w.id, me, became, kept, flags)
  on conflict on constraint workshop_applications_workshop_person_key do update
     set status = excluded.status, answers = excluded.answers, flagged = excluded.flagged,
         sent_at = now(), updated_at = now()
   where a.status = 'withdrawn';
  if not found then
    raise exception 'You already applied' using errcode = '23505';
  end if;
  return jsonb_build_object('status', became);
end;
$$;
comment on function public.send_application(uuid, jsonb, boolean) is 'P1.04: sends the applicant''s answers, or joins the waiting list.';
revoke all on function public.send_application(uuid, jsonb, boolean) from public, anon;
grant execute on function public.send_application(uuid, jsonb, boolean) to authenticated;

-- For the server functions: the file question this person may answer now, with its limits
-- and the names its Drive file needs; null when they may not.
create function public.application_upload(viewer uuid, question uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  q public.workshop_questions;
  w public.workshops;
begin
  select * into q from public.workshop_questions x where x.id = application_upload.question and x.kind = 'file';
  if not found then
    return null;
  end if;
  begin
    w := app.may_apply(viewer, q.workshop);
  exception when others then
    return null;
  end;
  return jsonb_build_object('workshop', w.id, 'workshop_name', w.name,
    'person_name', (select p.full_name from public.profiles p where p.id = viewer),
    'question', q.label ->> 'en',
    'formats', coalesce(q.settings -> 'formats', '[]'::jsonb),
    'size_mb', coalesce((q.settings ->> 'size_mb')::int, 10));
end;
$$;
revoke all on function public.application_upload(uuid, uuid) from public, anon, authenticated;
grant execute on function public.application_upload(uuid, uuid) to service_role;

-- P1.03 with where the reader's own application stands ("Applied Fri 4 Dec", 55:2279), and
-- "All 24 seats taken. 4 on the waiting list" (55:2467; the numbers only when seats show).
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
    -- An acceptance or a decline shows only once the organisers send the answers (P2).
    'applied', case when mine.id is not null then case when mine.status = 'waiting' then 'waiting' else 'sent' end end,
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
        case when w.audience -> 'apply' ->> 'mode' = 'members' then 'members' else 'chosen' end
      when w.closed_by_hand_at is null and app.workshop_full(w) then 'full'
      when not app.workshop_open(w) then 'closed'
      when w.closes = 'date' and (w.closes_at at time zone 'Africa/Algiers')::date = today then 'tonight'
      else 'open' end));
end;
$$;
