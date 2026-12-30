-- Feedback before the certificate (P4.11 setup, P4.12 answers, P4.05 "0 feedback"; vision 7.9,
-- docs/decisions/2026-12-12-feedback.md).
-- * Off by default. Whoever edits the workshop, or holds the feedback power (edit), turns it
--   on, says who is asked (everyone who gets a certificate, or chosen people) and writes the
--   questions with the application form's builder: the same shapes, no auto-flag.
-- * The form shows once, before the certificate is revealed. Send or Skip, both are kept, so
--   nobody is asked twice; a certificate opens either way.
-- * The answers are read with the feedback power (view), club-wide or for one workshop.
-- * "Asked": who has a confirmed certificate, is among those asked, and either said something,
--   skipped, or has yet to open it. Who opened theirs before it was turned on never was.

alter table public.workshops
  add column feedback boolean not null default false,
  add column feedback_chosen boolean not null default false;

create table public.feedback_questions (
  id uuid primary key default gen_random_uuid(),
  workshop uuid not null references public.workshops (id) on delete cascade,
  position int not null,
  kind text not null check (kind in ('short', 'paragraph', 'number', 'phone', 'email', 'choice',
    'checkboxes', 'dropdown', 'yes_no', 'scale', 'rating', 'choice_grid', 'checkbox_grid', 'date',
    'time', 'file', 'picture')),
  label jsonb check (label is null or (jsonb_typeof(label) = 'object' and length(label ->> 'en') between 1 and 300)),
  help jsonb check (help is null or (jsonb_typeof(help) = 'object' and length(help ->> 'en') between 1 and 1000)),
  required boolean not null default false,
  settings jsonb not null default '{}'::jsonb,
  check (kind = 'picture' or label is not null)
);
create index feedback_questions_workshop on public.feedback_questions (workshop, position);
comment on table public.feedback_questions is 'P4.11: what a workshop asks before its certificates open, in order.';

create table public.feedback_people (
  workshop uuid not null references public.workshops (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  primary key (workshop, person)
);
create index feedback_people_person on public.feedback_people (person);
comment on table public.feedback_people is 'P4.11: the chosen people, when not everyone is asked.';

create table public.feedback_answers (
  workshop uuid not null references public.workshops (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  skipped boolean not null default false,
  answers jsonb not null default '{}'::jsonb check (jsonb_typeof(answers) = 'object'),
  sent_at timestamptz not null default now(),
  primary key (workshop, person)
);
create index feedback_answers_person on public.feedback_answers (person);
comment on table public.feedback_answers is 'P4.05, P4.12: what each person answered, or that they skipped it.';

alter table public.feedback_questions enable row level security;
alter table public.feedback_people enable row level security;
alter table public.feedback_answers enable row level security;
revoke all on public.feedback_questions, public.feedback_people, public.feedback_answers from public, anon, authenticated;

create function app.sets_feedback(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select sets_feedback.person is not null and coalesce(app.edits_workshop(sets_feedback.person, sets_feedback.w)
      or app.holds(sets_feedback.person, 'feedback', true, sets_feedback.w), false);
$$;

-- Whether this workshop asks this person, certificate or not.
create function app.asks_feedback(w public.workshops, person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select w.feedback
     and exists (select 1 from public.feedback_questions q where q.workshop = w.id and q.kind <> 'picture')
     and (not w.feedback_chosen
          or exists (select 1 from public.feedback_people p where p.workshop = w.id and p.person = asks_feedback.person));
$$;

create function app.feedback_questions_json(w uuid, pictures boolean)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
           'id', q.id, 'kind', q.kind, 'label', q.label, 'help', q.help, 'required', q.required,
           'settings', q.settings - 'machine')) order by q.position), '[]'::jsonb)
    from public.feedback_questions q
   where q.workshop = feedback_questions_json.w and (feedback_questions_json.pictures or q.kind <> 'picture');
$$;

create function app.must_set_feedback(w uuid)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from public.workshops x where x.id = must_set_feedback.w) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not app.sets_feedback((select auth.uid()), must_set_feedback.w) then
    raise exception 'This needs the workshops power or the feedback power' using errcode = '42501';
  end if;
end;
$$;

-- Turns it on or off and says who is asked: `people` null is everyone who gets a certificate.
create function public.save_feedback(workshop uuid, ask boolean, people uuid[] default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
begin
  perform app.must_set_feedback(save_feedback.workshop);
  update public.workshops w
     set feedback = coalesce(save_feedback.ask, false), feedback_chosen = save_feedback.people is not null, updated_at = now()
   where w.id = save_feedback.workshop;
  -- Those chosen stay when it goes back to everyone, for the next time.
  if save_feedback.people is not null then
    delete from public.feedback_people p where p.workshop = save_feedback.workshop and p.person <> all (save_feedback.people);
    insert into public.feedback_people (workshop, person)
    select save_feedback.workshop, p.id from public.profiles p where p.id = any (save_feedback.people)
    on conflict do nothing;
  end if;
end;
$$;
comment on function public.save_feedback(uuid, boolean, uuid[]) is 'P4.11: whether a workshop asks for feedback, and whom.';

-- Saves the questions whole and gives back their ids in order, as save_workshop_form does.
-- Errors: 22023 (a question without its English words, a choice question without two choices).
create function public.save_feedback_questions(workshop uuid, questions jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  q jsonb;
  i int := 0;
  keep uuid[] := '{}';
  qid uuid;
  k text;
  lbl jsonb;
  hlp jsonb;
begin
  perform app.must_set_feedback(save_feedback_questions.workshop);
  for q in select value from jsonb_array_elements(coalesce(questions, '[]'::jsonb)) loop
    i := i + 1;
    k := q ->> 'kind';
    lbl := nullif(app.clean_words(q -> 'label'), '{}'::jsonb);
    hlp := nullif(app.clean_words(q -> 'help'), '{}'::jsonb);
    if (lbl is null and k <> 'picture') or (lbl is not null and not lbl ? 'en') then
      raise exception 'A question needs its English words' using errcode = '22023';
    end if;
    if hlp is not null and not hlp ? 'en' then hlp := null; end if;
    if k in ('choice', 'checkboxes', 'dropdown')
       and (select count(*) from jsonb_array_elements(coalesce(q -> 'settings' -> 'choices', '[]'::jsonb)) c
            where app.clean_words(c.value) ? 'en') < 2 then
      raise exception 'Add at least two choices' using errcode = '22023';
    end if;
    qid := nullif(q ->> 'id', '')::uuid;
    if qid is not null and exists (select 1 from public.feedback_questions x
                                   where x.id = qid and x.workshop = save_feedback_questions.workshop) then
      update public.feedback_questions x set position = i, kind = k, label = lbl, help = hlp,
        required = coalesce((q ->> 'required')::boolean, false), settings = coalesce(q -> 'settings', '{}'::jsonb)
      where x.id = qid;
    else
      insert into public.feedback_questions (workshop, position, kind, label, help, required, settings)
      values (save_feedback_questions.workshop, i, k, lbl, hlp,
              coalesce((q ->> 'required')::boolean, false), coalesce(q -> 'settings', '{}'::jsonb))
      returning id into qid;
    end if;
    keep := keep || qid;
  end loop;
  delete from public.feedback_questions x
   where x.workshop = save_feedback_questions.workshop and not (x.id = any (keep));
  return to_jsonb(keep);
end;
$$;
comment on function public.save_feedback_questions(uuid, jsonb) is 'P4.11: saves the feedback questions whole.';

-- Who there is to choose from: who was accepted or let in, the team, and whoever has a
-- certificate of it already.
create function public.feedback_candidates(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  w uuid := feedback_candidates.workshop;
begin
  perform app.must_set_feedback(w);
  return jsonb_build_object(
    'sessions', (select count(*) from public.workshop_sessions s where s.workshop = w),
    'people', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', p.id, 'name', p.full_name, 'came', a.came, 'justified', a.justified, 'absent', a.absent,
               'role', case when not x.attendee then coalesce(m.role, case when m.lead then 'organiser' else 'mentor' end) end))
             order by not x.attendee, lower(p.full_name), p.id)
        from (select y.person, bool_or(y.attendee) as attendee from (
                select b.person, true as attendee from public.workshop_applications b where b.workshop = w and b.status = 'accepted'
                union all
                select t.person, true from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
                 where s.workshop = w and t.status = 'present' and t.let_in
                union all
                select o.person, false from public.workshop_team o where o.workshop = w and (o.role is not null or o.lead)
                union all
                select t.mentor, false from public.workshop_teams t where t.workshop = w and t.mentor is not null
                union all
                select k.person, c.side <> 'organiser' from public.certificates c cross join lateral app.certificate_people(c) k
                 where c.workshop = w and c.state <> 'withdrawn') y
               group by y.person) x
        join public.profiles p on p.id = x.person and p.closed_at is null
        left join public.workshop_team m on m.workshop = w and m.person = p.id
        cross join lateral (
          select count(*) filter (where t.status = 'present') as came, count(*) filter (where t.status = 'justified') as justified,
                 count(*) filter (where t.status = 'absent') as absent
            from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
           where s.workshop = w and t.person = p.id) a), '[]'::jsonb));
end;
$$;
comment on function public.feedback_candidates(uuid) is 'P4.11: the people of a workshop, to choose who is asked.';

-- Sends the answers, or says it was skipped. Errors: P0002 (not asked, or no certificate of
-- it), 23505 (already), 22023 (a required answer is missing, or a file isn't theirs).
create function public.send_feedback(workshop uuid, answers jsonb default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  q public.feedback_questions;
  v jsonb;
  kept jsonb := '{}'::jsonb;
begin
  select * into w from public.workshops x where x.id = send_feedback.workshop;
  if not found or me is null or not app.asks_feedback(w, me)
     or not exists (select 1 from public.certificates c where c.workshop = w.id and c.state = 'confirmed' and app.has_certificate(me, c)) then
    raise exception 'Nothing is asked' using errcode = 'P0002';
  end if;
  if send_feedback.answers is not null then
    for q in select * from public.feedback_questions x where x.workshop = w.id and x.kind <> 'picture' order by x.position loop
      v := send_feedback.answers -> q.id::text;
      if v is null or app.answer_empty(v) then
        if q.required then raise exception 'A required answer is missing' using errcode = '22023'; end if;
        continue;
      end if;
      if length(v::text) > 20000 then raise exception 'This answer is too long' using errcode = '22023'; end if;
      if q.kind = 'file' and (jsonb_typeof(v) <> 'array' or exists (
           select 1 from jsonb_array_elements_text(v) f
            where not exists (select 1 from public.files x
                               where x.id::text = f.value and x.owner = me and x.purpose = 'application_file'))) then
        raise exception 'This file isn''t yours' using errcode = '22023';
      end if;
      kept := kept || jsonb_build_object(q.id::text, v);
    end loop;
  end if;
  -- Nothing written in any box is the same as skipping.
  insert into public.feedback_answers (workshop, person, skipped, answers) values (w.id, me, kept = '{}'::jsonb, kept);
end;
$$;
comment on function public.send_feedback(uuid, jsonb) is 'P4.05: the feedback before a certificate; without answers it was skipped.';

-- Every answer the reader may see, by workshop; the app turns it round by person.
create function public.all_feedback()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  wide boolean := me is not null and coalesce(app.holds(me, 'feedback', false, null), false);
  mine uuid[];
begin
  if me is null then raise exception 'This needs the feedback power' using errcode = '42501'; end if;
  if not wide then
    select array_agg(w.id) into mine from public.workshops w where app.holds(me, 'feedback', false, w.id);
    if mine is null then raise exception 'This needs the feedback power' using errcode = '42501'; end if;
  end if;
  return (
    with shown as (
      select w.* from public.workshops w
       where (wide or w.id = any (mine))
         and (exists (select 1 from public.feedback_answers a where a.workshop = w.id)
              or (w.feedback and exists (select 1 from public.certificates c where c.workshop = w.id and c.state = 'confirmed')))
    ), asked as (
      select w.id as workshop, k.person
        from shown w join public.certificates c on c.workshop = w.id and c.state = 'confirmed'
        cross join lateral app.certificate_people(c) k
       where app.asks_feedback(w, k.person)
       group by w.id, k.person
      having not bool_or(exists (select 1 from app.certificates_opened o where o.certificate = c.id and o.person = k.person))
      union
      select a.workshop, a.person from public.feedback_answers a join shown w on w.id = a.workshop
    )
    select jsonb_build_object(
      'workshops', coalesce((
        select jsonb_agg(jsonb_build_object(
                 'id', w.id, 'name', w.name, 'everyone', not w.feedback_chosen,
                 'month', to_char(coalesce(app.last_day(w.id), w.created_at::date), 'YYYY-MM'),
                 'questions', app.feedback_questions_json(w.id, false),
                 'asked', coalesce((select jsonb_agg(x.person) from asked x where x.workshop = w.id), '[]'::jsonb),
                 'answers', coalesce((
                   select jsonb_agg(jsonb_build_object('person', a.person, 'answers', a.answers,
                            'sent', to_char(a.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')) order by a.sent_at desc, a.person)
                     from public.feedback_answers a where a.workshop = w.id and not a.skipped), '[]'::jsonb))
               order by coalesce(app.last_day(w.id), w.created_at::date) desc, w.id)
          from shown w), '[]'::jsonb),
      'people', coalesce((
        select jsonb_object_agg(p.id, p.full_name) from public.profiles p
         where exists (select 1 from asked x where x.person = p.id)), '{}'::jsonb),
      'files', coalesce((
        select jsonb_object_agg(f.id, f.name)
          from public.feedback_answers a join shown w on w.id = a.workshop
          join public.files f on f.owner = a.person and f.purpose = 'application_file' and a.answers::text like '%' || f.id || '%'), '{}'::jsonb)));
end;
$$;
comment on function public.all_feedback() is 'P4.12: the feedback answers the reader may see.';

-- What other functions gain. Each line is the only thing that changes in it.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    -- The editor: its part, always filled since off is an answer.
    ('public.workshop_editor(uuid)', $a$'no_questions', w.no_questions,$a$,
     $b$'feedback', jsonb_build_object('on', w.feedback, 'everyone', not w.feedback_chosen,
      'people', coalesce((select jsonb_agg(p.person) from public.feedback_people p where p.workshop = w.id), '[]'::jsonb),
      'questions', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', q.id, 'kind', q.kind, 'label', q.label, 'help', q.help, 'required', q.required, 'settings', q.settings,
          'answered', (select count(*) from public.feedback_answers a where a.workshop = w.id and a.answers ? q.id::text))) order by q.position)
        from public.feedback_questions q where q.workshop = w.id), '[]'::jsonb),
      'may_edit', app.sets_feedback(me, w.id)),
    'no_questions', w.no_questions,$b$),
    ('public.workshop_editor(uuid)', $a$'filled', jsonb_build_object($a$, $b$'filled', jsonb_build_object('feedback', true, $b$),
    -- My certificates: what to answer before the first look at one.
    ('public.my_certificates()', $a$'workshop', c.workshop,$a$,
     $b$'workshop', c.workshop,
             'questions', case when o.certificate is null and exists (
                 select 1 from public.workshops w where w.id = c.workshop and app.asks_feedback(w, me)
                    and not exists (select 1 from public.feedback_answers a where a.workshop = w.id and a.person = me))
               then app.feedback_questions_json(c.workshop, true) end,$b$),
    -- Pictures between the questions, and files answered.
    ('app.question_shows(uuid, uuid)', 'select exists (select 1 from public.workshop_questions q',
     $b$select exists (select 1 from public.feedback_questions q
                  where q.workshop = question_shows.workshop and q.kind = 'picture'
                    and q.settings ->> 'picture' = question_shows.picture::text)
      or exists (select 1 from public.workshop_questions q$b$),
    ('public.question_picture_place(uuid, uuid)', $a$and app.edits_part(question_picture_place.viewer, 'form', w.id)$a$,
     $b$and (app.edits_part(question_picture_place.viewer, 'form', w.id) or app.sets_feedback(question_picture_place.viewer, w.id))$b$),
    ('public.question_picture_file(uuid, uuid)', $a$and (coalesce(app.edits_part(question_picture_file.viewer, 'form', w.id), false)$a$,
     $b$and (coalesce(app.edits_part(question_picture_file.viewer, 'form', w.id), false)
          or app.sets_feedback(question_picture_file.viewer, w.id)
          or (app.question_shows(p.file, w.id) and exists (
                select 1 from public.certificates c
                 where c.workshop = w.id and c.state = 'confirmed' and app.has_certificate(question_picture_file.viewer, c)))$b$),
    ('public.application_file_opens(uuid, uuid)', 'select exists (',
     $b$select exists (
    select 1 from public.files f join public.feedback_answers a on a.person = f.owner and a.answers::text like '%' || f.id || '%'
     where f.id = application_file_opens.file and f.purpose = 'application_file'
       and (f.owner = application_file_opens.viewer or app.holds(application_file_opens.viewer, 'feedback', false, a.workshop)))
  or exists ($b$),
    ('public.workshop_delete(uuid, uuid, boolean)', 'select 1 from public.workshop_applications a',
     $b$select 1 from (select x.workshop, x.person, x.answers from public.workshop_applications x
                           union all select x.workshop, x.person, x.answers from public.feedback_answers x) a$b$)
  ) v (fn, old, new) loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if length(was) - length(replace(was, f.old, '')) <> length(f.old) then
      raise exception '% isn''t as expected: %', f.fn, f.old;
    end if;
    execute now_is;
  end loop;
end;
$do$;

-- A file answered to a feedback question goes up the same way as an application's.
create or replace function public.application_upload(viewer uuid, question uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  w public.workshops;
  label jsonb;
  settings jsonb;
begin
  select x.label, x.settings into label, settings from public.workshop_questions x
   where x.id = application_upload.question and x.kind = 'file';
  if found then
    begin
      w := app.may_apply(viewer, (select x.workshop from public.workshop_questions x where x.id = application_upload.question));
    exception when others then
      return null;
    end;
  else
    select x.label, x.settings into label, settings from public.feedback_questions x
     where x.id = application_upload.question and x.kind = 'file';
    if not found then return null; end if;
    select o.* into w from public.workshops o join public.feedback_questions x on x.workshop = o.id
     where x.id = application_upload.question;
    if viewer is null or not app.asks_feedback(w, viewer) or not exists (
         select 1 from public.certificates c where c.workshop = w.id and c.state = 'confirmed' and app.has_certificate(viewer, c)) then
      return null;
    end if;
  end if;
  return jsonb_build_object('workshop', w.id, 'workshop_name', w.name,
    'person_name', (select p.full_name from public.profiles p where p.id = viewer),
    'question', label ->> 'en',
    'formats', coalesce(settings -> 'formats', '[]'::jsonb),
    'size_mb', coalesce((settings ->> 'size_mb')::int, 10));
end;
$$;

revoke all on function app.sets_feedback(uuid, uuid), app.asks_feedback(public.workshops, uuid), app.feedback_questions_json(uuid, boolean),
  app.must_set_feedback(uuid) from public, anon, authenticated, service_role;
revoke all on function public.save_feedback(uuid, boolean, uuid[]), public.save_feedback_questions(uuid, jsonb), public.feedback_candidates(uuid),
  public.send_feedback(uuid, jsonb), public.all_feedback() from public, anon, authenticated;
grant execute on function public.save_feedback(uuid, boolean, uuid[]), public.save_feedback_questions(uuid, jsonb), public.feedback_candidates(uuid),
  public.send_feedback(uuid, jsonb), public.all_feedback() to authenticated;
