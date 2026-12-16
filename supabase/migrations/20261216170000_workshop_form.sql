-- P1.19 Application form (Figma 59:3762), P1.20 Question editor (59:3961), vision 7.6.
-- * "No questions, one-tap apply", or questions in order. Each: the question, help text,
--   a type, required or not, an auto-flag rule (an answer that sends the application to
--   the bottom of the list with a quiet marker, never declined), and its type's settings
--   (choices, scale, grid rows and columns, file limits, a picture's file and caption).
-- * The form is saved whole; a question keeps its id so answers (P1.25) stay attached.
-- * The part is filled once "no questions" is on, or there is at least one question.

alter table public.workshops add column no_questions boolean not null default false;

create table public.workshop_questions (
  id uuid primary key default gen_random_uuid(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  position int not null,
  kind text not null check (kind in ('short', 'paragraph', 'number', 'phone', 'email', 'choice',
    'checkboxes', 'dropdown', 'yes_no', 'scale', 'rating', 'choice_grid', 'checkbox_grid', 'date',
    'time', 'file', 'picture')),
  label text check (label is null or length(btrim(label)) between 1 and 300),
  help text check (help is null or length(btrim(help)) between 1 and 1000),
  required boolean not null default false,
  flag jsonb,
  settings jsonb not null default '{}'::jsonb,
  check (kind = 'picture' or label is not null)
);
create index workshop_questions_workshop on public.workshop_questions (workshop, position);
comment on table public.workshop_questions is 'P1.19: a workshop''s application form, in order.';
alter table public.workshop_questions enable row level security;

-- Saves the whole form and gives back the questions' ids in order, so a new question
-- keeps its id on the next save. Errors: 22023 (a question without its words, a choice
-- question without two choices).
create function public.save_workshop_form(workshop uuid, no_questions boolean, questions jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  q jsonb;
  i int := 0;
  keep uuid[] := '{}';
  qid uuid;
  k text;
begin
  perform app.must_edit_workshop(save_workshop_form.workshop);
  for q in select value from jsonb_array_elements(coalesce(questions, '[]'::jsonb)) loop
    i := i + 1;
    k := q ->> 'kind';
    if k <> 'picture' and length(btrim(coalesce(q ->> 'label', ''))) = 0 then
      raise exception 'A question needs its words' using errcode = '22023';
    end if;
    if k in ('choice', 'checkboxes', 'dropdown')
       and jsonb_array_length(coalesce(q -> 'settings' -> 'choices', '[]'::jsonb)) < 2 then
      raise exception 'Add at least two choices' using errcode = '22023';
    end if;
    qid := nullif(q ->> 'id', '')::uuid;
    if qid is not null and exists (select 1 from public.workshop_questions x
                                   where x.id = qid and x.workshop = save_workshop_form.workshop) then
      update public.workshop_questions x set position = i, kind = k,
        label = nullif(btrim(q ->> 'label'), ''), help = nullif(btrim(q ->> 'help'), ''),
        required = coalesce((q ->> 'required')::boolean, false), flag = q -> 'flag',
        settings = coalesce(q -> 'settings', '{}'::jsonb)
      where x.id = qid;
    else
      insert into public.workshop_questions (workshop, position, kind, label, help, required, flag, settings)
      values (save_workshop_form.workshop, i, k, nullif(btrim(q ->> 'label'), ''), nullif(btrim(q ->> 'help'), ''),
              coalesce((q ->> 'required')::boolean, false), q -> 'flag', coalesce(q -> 'settings', '{}'::jsonb))
      returning id into qid;
    end if;
    keep := keep || qid;
  end loop;
  delete from public.workshop_questions x
   where x.workshop = save_workshop_form.workshop and not (x.id = any (keep));
  update public.workshops w set no_questions = coalesce(save_workshop_form.no_questions, false), updated_at = now()
   where w.id = save_workshop_form.workshop;
  return to_jsonb(keep);
end;
$$;
comment on function public.save_workshop_form(uuid, boolean, jsonb) is 'P1.19: saves the application form whole.';
revoke all on function public.save_workshop_form(uuid, boolean, jsonb) from public, anon;
grant execute on function public.save_workshop_form(uuid, boolean, jsonb) to authenticated;

create or replace function app.workshop_missing(w public.workshops)
returns text[]
language sql
stable
security definer
set search_path = ''
as $$
  select array_remove(array[
    case when w.summary is null or w.description is null then 'basics' end,
    case when w.artwork is null then 'artwork' end,
    case when w.audience is null then 'audience' end,
    case when not exists (select 1 from public.workshop_sessions s where s.workshop = w.id) then 'sessions' end,
    case when w.seats is null or w.closes is null then 'seats' end,
    case when not w.no_questions
              and not exists (select 1 from public.workshop_questions q where q.workshop = w.id) then 'form' end,
    'content',
    'instructors'
  ], null);
$$;

create or replace function public.workshop_editor(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  n_sessions int;
  n_questions int;
begin
  select * into w from public.workshops x where x.id = workshop_editor.workshop;
  if not found then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.works_on(me, w.id) then
    raise exception 'This draft is for the workshops power' using errcode = '42501';
  end if;
  select count(*) into n_sessions from public.workshop_sessions s where s.workshop = w.id;
  select count(*) into n_questions from public.workshop_questions q where q.workshop = w.id;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id,
    'name', w.name,
    'summary', w.summary,
    'description', w.description,
    'cover', w.cover is not null,
    'artwork', w.artwork is not null,
    'audience', w.audience,
    'default_room', w.default_room,
    'seats', w.seats,
    'seats_public', w.seats_public,
    'closes', w.closes,
    'closes_at', to_char(w.closes_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
    'closes_hours', w.closes_hours,
    'published', w.published_at is not null,
    'can_edit', app.edits_workshop(me, w.id),
    'sessions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', s.id, 'title', s.title, 'day', s.day, 'starts', to_char(s.starts, 'HH24:MI'),
        'ends', to_char(s.ends, 'HH24:MI'), 'room', s.room, 'prepare', s.prepare)) order by s.position)
      from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'groups', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', g.id, 'name', g.name, 'seats', g.seats, 'room', g.room,
        'times', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
                    'session', t.session, 'day', t.day, 'starts', to_char(t.starts, 'HH24:MI'),
                    'ends', to_char(t.ends, 'HH24:MI'), 'room', t.room)))
                  from public.workshop_group_times t where t.grp = g.id))) order by g.position)
      from public.workshop_groups g where g.workshop = w.id), '[]'::jsonb),
    'no_questions', w.no_questions,
    'questions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', q.id, 'kind', q.kind, 'label', q.label, 'help', q.help, 'required', q.required,
        'flag', q.flag, 'settings', q.settings)) order by q.position)
      from public.workshop_questions q where q.workshop = w.id), '[]'::jsonb),
    'filled', jsonb_build_object(
      'basics', w.summary is not null and w.description is not null,
      'artwork', w.artwork is not null,
      'audience', w.audience is not null,
      'sessions', n_sessions > 0,
      'seats', w.seats is not null and w.closes is not null,
      'form', w.no_questions or n_questions > 0)));
end;
$$;
