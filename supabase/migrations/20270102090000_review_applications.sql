-- P2.01 to P2.04 (R24, R26, R134): the applications of a workshop, one applicant, and the
-- answers: accept, waiting list, decline.
--
-- * Seeing them: the workshops power (view), club-wide or for this workshop, or who made
--   the workshop. Deciding: the same power, edit.
-- * A decision reaches nobody by itself: answered_at stays empty until the results are
--   sent (P2.19), and until then the person reads "sent". Deciding again starts over.
-- * Seats are a recommendation (16 Dec): going over them is never refused here.
-- * Declining needs no reason: a note for the log and a message for the person are both
--   optional (R26).
-- * Each reviewer keeps one note per applicant; the other reviewers read it.

alter table public.workshop_applications
  add column decided_by uuid references public.profiles (id) on delete set null,
  add column decided_at timestamptz,
  add column message text check (message is null or length(btrim(message)) between 1 and 1000),
  add column added_by uuid references public.profiles (id) on delete set null,
  add column without_form boolean not null default false;
comment on column public.workshop_applications.added_by is 'The organiser who added this person (abdallah, 24 Dec); empty when they applied themselves.';
comment on column public.workshop_applications.message is 'What the organisers wrote to this person with a decline (R26); sent with the result.';

alter table public.workshops add column hold_results boolean not null default true;
comment on column public.workshops.hold_results is 'R134: decisions wait until the organisers send them (P2.19).';

create table public.application_notes (
  application uuid not null references public.workshop_applications (id) on delete cascade,
  author uuid not null references public.profiles (id) on delete cascade,
  body text not null check (length(btrim(body)) between 1 and 1000),
  updated_at timestamptz not null default now(),
  primary key (application, author)
);
comment on table public.application_notes is 'P2.03: a reviewer''s note about an applicant, for the other reviewers; read and written by the functions only.';
alter table public.application_notes enable row level security;
revoke all on public.application_notes from anon, authenticated;

create function app.must_review(w uuid, edit boolean)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if not exists (select 1 from public.workshops x where x.id = w and x.published_at is not null) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if me is null or not (app.holds(me, 'workshops', must_review.edit, w)
      or exists (select 1 from public.workshops x where x.id = w and x.created_by = me)) then
    raise exception 'Applications need the workshops power' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.must_review(uuid, boolean) from public, anon, authenticated;

-- Everything the review shows: the questions, and each applicant with their answers. The
-- flagged ones are last, then the oldest first. Withdrawn applications are left out.
create function public.workshop_applications_list(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
begin
  perform app.must_review(workshop_applications_list.workshop, false);
  select * into w from public.workshops x where x.id = workshop_applications_list.workshop;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'seats', w.seats,
    'open', app.workshop_open(w), 'hold', w.hold_results,
    'closes_at', case when w.closes = 'date' then to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI') end,
    'may_decide', app.edits_workshop(me, w.id))) || jsonb_build_object(
    'questions', case when w.no_questions then '[]'::jsonb else coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', q.id, 'kind', q.kind, 'label', q.label, 'help', q.help, 'required', q.required, 'settings', q.settings)) order by q.position)
        from public.workshop_questions q where q.workshop = w.id and q.kind <> 'picture'), '[]'::jsonb) end,
    'people', coalesce((
      with info as (
        select a.person, q.key, a.value #>> '{}' as value
          from public.profile_answers a join public.profile_questions q on q.id = a.question
         where q.key in ('level', 'group'))
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', a.id, 'person', p.id, 'name', p.full_name, 'username', p.username,
          'level', (select i.value from info i where i.person = p.id and i.key = 'level'),
          'group', (select i.value from info i where i.person = p.id and i.key = 'group'),
          'status', a.status, 'flagged', a.flagged, 'message', a.message,
          'sent_at', to_char(a.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
          'told', a.answered_at is not null,
          'added_by', (select b.full_name from public.profiles b where b.id = a.added_by),
          'without_form', case when a.without_form then true end,
          'before', (
            select jsonb_agg(b.name order by app.last_day(b.id) desc nulls last)
              from public.workshop_applications x join public.workshops b on b.id = x.workshop
             where x.person = a.person and x.workshop <> a.workshop and x.status = 'accepted' and app.is_done(b.id)),
          'files', (
            select jsonb_object_agg(f.id, f.name) from public.files f
             where f.owner = a.person and f.purpose = 'application_file' and a.answers::text like '%' || f.id || '%'),
          'notes', (
            select jsonb_agg(jsonb_build_object('by', n.full_name, 'mine', o.author = me, 'body', o.body,
                     'at', to_char(o.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')) order by o.updated_at)
              from public.application_notes o join public.profiles n on n.id = o.author where o.application = a.id)))
          || jsonb_build_object('answers', a.answers)
        order by a.flagged, a.sent_at, a.id)
        from public.workshop_applications a join public.profiles p on p.id = a.person
       where a.workshop = w.id and a.status <> 'withdrawn'), '[]'::jsonb));
end;
$$;
comment on function public.workshop_applications_list(uuid) is 'P2.02, P2.03: the applications of a workshop, for its reviewers.';
revoke all on function public.workshop_applications_list(uuid) from public, anon;
grant execute on function public.workshop_applications_list(uuid) to authenticated;

-- Decides for one person or several, all or nothing. The note goes to the log; the message
-- to the person, with a decline only. Answers {"changed": n}.
create function public.decide_applications(
  workshop uuid, applications uuid[], decision text, note text default null, message text default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  wanted int := coalesce(array_length(decide_applications.applications, 1), 0);
  words text := nullif(btrim(coalesce(decide_applications.message, '')), '');
  reason text := nullif(btrim(coalesce(decide_applications.note, '')), '');
  n int;
begin
  perform app.must_review(decide_applications.workshop, true);
  if decision is null or decision not in ('accepted', 'waiting', 'declined') or wanted not between 1 and 1000
     or (words is not null and (decision <> 'declined' or length(words) > 1000)) or length(reason) > 1000 then
    raise exception 'Not a decision' using errcode = '22023';
  end if;
  -- Someone may have withdrawn meanwhile: then nothing changes for anybody.
  perform 1 from public.workshop_applications a
    where a.workshop = decide_applications.workshop and a.id = any (decide_applications.applications)
    order by a.id for update;
  if (select count(*) from public.workshop_applications a
       where a.workshop = decide_applications.workshop and a.id = any (decide_applications.applications)
         and a.status <> 'withdrawn') <> (select count(distinct x) from unnest(decide_applications.applications) x) then
    raise exception 'An application is gone' using errcode = 'P0002';
  end if;
  with was as (
    select a.id, a.person, a.status, a.message from public.workshop_applications a
     where a.id = any (decide_applications.applications)
       and (a.status <> decision or a.message is distinct from words)
  ), done as (
    update public.workshop_applications a
       set status = decision, message = words, decided_by = me, decided_at = now(),
           answered_at = null, updated_at = now()
      from was where a.id = was.id
    returning a.id
  ), logged as (
    insert into app.audit_log (actor, action, subject, row_id, person, old, new)
    select me, 'update', 'workshop_applications', was.id::text, was.person,
           jsonb_build_object('workshop', decide_applications.workshop, 'status', was.status),
           jsonb_strip_nulls(jsonb_build_object('workshop', decide_applications.workshop, 'status', decision, 'reason', reason))
      from was join done on done.id = was.id
    returning 1
  )
  select count(*) into n from logged;
  return jsonb_build_object('changed', n);
end;
$$;
comment on function public.decide_applications(uuid, uuid[], text, text, text) is 'P2.04: accepts, puts on the waiting list or declines; nobody is told before the results are sent (P2.19).';
revoke all on function public.decide_applications(uuid, uuid[], text, text, text) from public, anon;
grant execute on function public.decide_applications(uuid, uuid[], text, text, text) to authenticated;

-- The reader's own note about an applicant; an empty one is removed.
create function public.save_application_note(application uuid, body text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w uuid;
  words text := nullif(btrim(coalesce(save_application_note.body, '')), '');
begin
  select a.workshop into w from public.workshop_applications a where a.id = save_application_note.application;
  if w is null then
    raise exception 'No such application' using errcode = 'P0002';
  end if;
  perform app.must_review(w, true);
  if length(words) > 1000 then
    raise exception 'This note is too long' using errcode = '22023';
  end if;
  if words is null then
    delete from public.application_notes n
     where n.application = save_application_note.application and n.author = me;
  else
    insert into public.application_notes as n (application, author, body)
    values (save_application_note.application, me, words)
    on conflict on constraint application_notes_pkey do update set body = excluded.body, updated_at = now();
  end if;
end;
$$;
comment on function public.save_application_note(uuid, text) is 'P2.03: the reviewer''s own note about an applicant, for the other reviewers.';
revoke all on function public.save_application_note(uuid, text) from public, anon;
grant execute on function public.save_application_note(uuid, text) to authenticated;
