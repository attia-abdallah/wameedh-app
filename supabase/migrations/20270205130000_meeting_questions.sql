-- P7.14 (407:50555), Add to it: "A question for everyone". One question of a form, asked in
-- the meeting; whoever was invited or called it answers, changes or takes back their answer,
-- and everyone who reads the meeting sees who answered what.
alter table public.meeting_added add column question jsonb;
comment on column public.meeting_added.question is 'P7.14: a question of a form, as its editor makes it, for the people of the meeting.';

create table public.meeting_answers (
  added uuid not null references public.meeting_added (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  answer jsonb not null,
  at timestamptz not null default now(),
  primary key (added, person)
);
create index meeting_answers_person on public.meeting_answers (person);
comment on table public.meeting_answers is 'P7.14: what each one answered to a question of a meeting.';
alter table public.meeting_answers enable row level security;
revoke all on public.meeting_answers from public, anon, authenticated, service_role;

-- Errors: P0002 (no such meeting for them), 42501 (not invited), 22023 (no English words, not
-- two choices, or a kind that isn't asked in a meeting).
create function public.meeting_ask(meeting uuid, question jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  k text := question ->> 'kind';
  lbl jsonb := app.clean_words(question -> 'label');
  hlp jsonb := app.clean_words(question -> 'help');
  settings jsonb := coalesce(question -> 'settings', '{}'::jsonb);
begin
  if me is null or not app.meeting_seen_by(me, meeting) then
    raise exception 'No such meeting' using errcode = 'P0002';
  end if;
  if not (app.meeting_invited(me, meeting) or app.meeting_run_by(me, meeting)) then
    raise exception 'The people invited add to it' using errcode = '42501';
  end if;
  if k is null or k not in ('short', 'paragraph', 'number', 'phone', 'email', 'choice', 'checkboxes', 'dropdown', 'yes_no',
                            'scale', 'choice_grid', 'checkbox_grid', 'date', 'time') then
    raise exception 'Not a kind of question for a meeting' using errcode = '22023';
  end if;
  if not coalesce(lbl ? 'en', false) then
    raise exception 'A question needs its English words' using errcode = '22023';
  end if;
  if k in ('choice', 'checkboxes', 'dropdown')
     and (select count(*) from jsonb_array_elements(coalesce(settings -> 'choices', '[]'::jsonb)) c
           where app.clean_words(c.value) ? 'en') < 2 then
    raise exception 'Add at least two choices' using errcode = '22023';
  end if;
  if length(question::text) > 20000 then
    raise exception 'This question is too long' using errcode = '22023';
  end if;
  insert into public.meeting_added (meeting, author, question)
  values (meeting, me, jsonb_strip_nulls(jsonb_build_object('kind', k, 'label', lbl,
    'help', case when hlp ? 'en' then hlp end, 'settings', settings - 'machine')));
  perform app.meeting_tell(meeting, array(select p.person from public.meeting_people p where p.meeting = meeting_ask.meeting
    union select m.called_by from public.meetings m where m.id = meeting_ask.meeting and m.called_by is not null), 'added', me);
  return public.meeting_page(meeting);
end;
$$;
comment on function public.meeting_ask(uuid, jsonb) is 'P7.14: asks everyone in a meeting something.';

-- An empty answer takes it back. Errors: P0002, 42501, 22023 (too long).
create function public.meeting_answer(added uuid, answer jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  a public.meeting_added;
begin
  select * into a from public.meeting_added x where x.id = added;
  if a.question is null or me is null or not app.meeting_seen_by(me, a.meeting) then
    raise exception 'No such question' using errcode = 'P0002';
  end if;
  if not (app.meeting_invited(me, a.meeting) or app.meeting_run_by(me, a.meeting)) then
    raise exception 'The people invited answer' using errcode = '42501';
  end if;
  if length(answer::text) > 20000 then
    raise exception 'This answer is too long' using errcode = '22023';
  end if;
  if answer is null or app.answer_empty(answer) then
    delete from public.meeting_answers x where x.added = a.id and x.person = me;
  else
    insert into public.meeting_answers as x (added, person, answer) values (a.id, me, answer)
    on conflict on constraint meeting_answers_pkey do update set answer = excluded.answer, at = now();
  end if;
  return public.meeting_page(a.meeting);
end;
$$;
comment on function public.meeting_answer(uuid, jsonb) is 'P7.14: my answer to a question of a meeting.';
revoke all on function public.meeting_ask(uuid, jsonb), public.meeting_answer(uuid, jsonb) from public, anon;
grant execute on function public.meeting_ask(uuid, jsonb), public.meeting_answer(uuid, jsonb) to authenticated;

do $do$
declare
  was text := replace(pg_get_functiondef('public.meeting_page(uuid)'::regprocedure), E'\r', '');
  now_is text := replace(was, '''mine'', case when a.author = me or runs then true end,',
    '''mine'', case when a.author = me or runs then true end,
                       ''question'', a.question || jsonb_build_object(''id'', a.id),
                       ''my'', (select x.answer from public.meeting_answers x where x.added = a.id and x.person = me),
                       ''answers'', (select jsonb_agg(jsonb_build_object(''name'', p.full_name, ''answer'', x.answer) order by x.at, p.id)
                                     from public.meeting_answers x join public.profiles p on p.id = x.person where x.added = a.id),');
begin
  if now_is = was then
    raise exception 'meeting_page has changed';
  end if;
  execute now_is;
end;
$do$;
