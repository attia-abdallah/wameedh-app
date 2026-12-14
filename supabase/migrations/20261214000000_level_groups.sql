-- Level has Other, and a Group question follows it (abdallah 12 and 14 Dec, Figma P0.13).
--
-- * Level offers L1, L2, L3, M1, M2 and Other.
-- * Group is a dropdown whose options belong to a level: each option carries "for", the
--   level it belongs to, so admins keep one list of groups for each level (P0.41).
--   Choosing a level with no groups (Other) hides the question.
-- * Group is asked only of IGEE students (abdallah 14 Dec: "if he is not from igee we
--   don't care abt his group"): shown_when {"igee_student": true}.
-- * An answer that no longer fits (the level changed, or the person said they aren't
--   at IGEE) is removed when the change is saved, so a stale group never shows.
-- * The student ID is any 12 digits (abdallah 14 Dec): the bac year is not always 19xx
--   or 20xx, people with two bacs have IDs starting 2424 or 2423.
-- * No groups are filled in yet: abdallah gives the lists (for-abdallah), and until then
--   the Group question stays hidden.

alter table public.profile_questions
  add column follows text references public.profile_questions (key) on update cascade,
  add column shown_when jsonb check (shown_when is null or jsonb_typeof(shown_when) = 'object');
comment on column public.profile_questions.follows is
  'The question whose answer picks this one''s options: each option has "for", the answer it belongs to. No option for the answer hides the question.';
comment on column public.profile_questions.shown_when is
  'Asked only when each listed question has the listed answer, like {"igee_student": true}.';

update public.profile_questions
  set options = options || '[{"value": "Other", "en": "Other", "fr": "Autre", "ar": "أخرى"}]'::jsonb
  where key = 'level' and not options @> '[{"value": "Other"}]';

update public.profile_questions set pattern = '^[0-9]{12}$' where key = 'student_id';

insert into public.profile_questions (key, kind, label, options, required, locks, position, follows, shown_when)
values ('group', 'dropdown', '{"en": "Group", "fr": "Groupe", "ar": "الفوج"}', '[]', true, false, 65,
  'level', '{"igee_student": true}')
on conflict (key) do nothing;

-- Whether a person's answer to a question still fits the answers it depends on.
create function app.answer_fits(who uuid, q public.profile_questions, val jsonb)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select
    not exists (
      select 1 from jsonb_each(coalesce(q.shown_when, '{}')) w
      where (select a.value from public.profile_answers a
               join public.profile_questions p on p.id = a.question
             where a.person = who and p.key = w.key) is distinct from w.value)
    and (q.follows is null or exists (
      select 1
      from jsonb_array_elements(coalesce(q.options, '[]')) o,
           public.profile_answers a join public.profile_questions p on p.id = a.question
      where a.person = who and p.key = q.follows
        and o ->> 'for' = a.value #>> '{}' and o ->> 'value' = val #>> '{}'));
$$;
comment on function app.answer_fits(uuid, public.profile_questions, jsonb) is
  'Whether an answer still fits: its question is shown (shown_when) and the value is one of the options for the followed answer.';
revoke all on function app.answer_fits(uuid, public.profile_questions, jsonb) from public;

-- At the end of each save, answers that no longer fit are removed (locked ones stay).
create function app.tidy_answers()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  who uuid := coalesce(new.person, old.person);
begin
  delete from public.profile_answers a
  using public.profile_questions q
  where a.person = who and q.id = a.question and not q.locks
    and (q.follows is not null or q.shown_when is not null)
    and not app.answer_fits(who, q, a.value);
  return null;
end;
$$;
comment on function app.tidy_answers() is 'Removes answers that no longer fit the answers they depend on (a group after the level changed).';
revoke all on function app.tidy_answers() from public;

-- Deferred, so it runs once the whole save is written, whatever order the answers came in.
create constraint trigger profile_answers_tidy
  after insert or update or delete on public.profile_answers
  deferrable initially deferred
  for each row execute function app.tidy_answers();
