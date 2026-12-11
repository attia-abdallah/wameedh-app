-- Profile questions and answers (vision 4 and 6.1, P0.13; the admin's editor is P0.40).
--
-- * The questions are rows, not code: the app admin adds, removes, reorders and words
--   them from the app (decided 7 Dec, D6). Each has a kind (the form-builder field
--   types), its words in the three languages, required or optional, and whether the
--   answer locks once saved.
-- * Username and phone are questions too, but their answers live on the profile row
--   (unique, people log in with them). The photo's answer comes with the Drive upload.
-- * A locked answer can't be changed by its owner. The database refuses it, so no
--   screen can get it wrong; only an admin's unlock (P0.31, later) lets one change
--   through, once.
-- * Which answers lock (abdallah, 11 Dec): only facts that never change. Student ID,
--   IGEE student, where you heard about the app and what you knew about Wameedh lock;
--   photo, username, phone and level stay editable in Edit profile (P0.19).

create table public.profile_questions (
  id uuid primary key default gen_random_uuid(),
  -- A stable name; the built-in ones (username, phone, photo) tie to the profile row.
  key text not null unique check (key ~ '^[a-z][a-z0-9_]{1,39}$'),
  kind text not null check (kind in (
    'photo', 'username', 'phone', 'short_text', 'long_text', 'number', 'email',
    'choice', 'multi_choice', 'dropdown', 'yes_no', 'date', 'file'
  )),
  -- {"en": "...", "fr": "...", "ar": "..."}
  label jsonb not null check (jsonb_typeof(label) = 'object' and label ? 'en'),
  hint jsonb check (hint is null or jsonb_typeof(hint) = 'object'),
  -- For choice, multi_choice and dropdown: [{"value": "L1", "en": "L1", "fr": ..., "ar": ...}]
  options jsonb check (options is null or jsonb_typeof(options) = 'array'),
  -- A check on the typed answer, as a regular expression (the student ID's format).
  pattern text,
  required boolean not null default false,
  locks boolean not null default false,
  position integer not null,
  active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
comment on table public.profile_questions is 'The profile questions the app admin edits (P0.40); P0.13 and P0.19 show them in order.';

create trigger profile_questions_touch before update on public.profile_questions
  for each row execute function app.touch_updated_at();

alter table public.profile_questions enable row level security;
create policy "questions: signed-in people read the active ones" on public.profile_questions
  for select to authenticated using (active);
revoke all on public.profile_questions from anon, authenticated;
grant select on public.profile_questions to authenticated;

create table public.profile_answers (
  person uuid not null references public.profiles (id) on delete cascade,
  question uuid not null references public.profile_questions (id) on delete cascade,
  value jsonb not null,
  -- Set by an admin to let one change of a locked answer through.
  unlocked boolean not null default false,
  answered_at timestamptz not null default now(),
  primary key (person, question)
);
comment on table public.profile_answers is 'Each person''s answers to the profile questions (not username, phone or photo, which live on the profile).';

alter table public.profile_answers enable row level security;
create policy "own answers: read" on public.profile_answers
  for select to authenticated using (person = (select auth.uid()));
create policy "own answers: add" on public.profile_answers
  for insert to authenticated with check (person = (select auth.uid()));
create policy "own answers: change" on public.profile_answers
  for update to authenticated using (person = (select auth.uid())) with check (person = (select auth.uid()));
-- Removing an answer is allowed only where changing it is: deleting a locked answer
-- and writing a new one would get round the lock.
create policy "own answers: remove unlocked" on public.profile_answers
  for delete to authenticated using (
    person = (select auth.uid())
    and (unlocked or not exists (
      select 1 from public.profile_questions q where q.id = question and q.locks
    ))
  );
revoke all on public.profile_answers from anon, authenticated;
grant select, insert (person, question, value), update (value), delete on public.profile_answers to authenticated;

create or replace function app.keep_locked_answers()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  if new.value is distinct from old.value then
    if (select locks from public.profile_questions where id = old.question) and not old.unlocked then
      raise exception 'This answer is locked.' using errcode = 'P0423', hint = 'locked';
    end if;
    new.unlocked := false;
    new.answered_at := now();
  end if;
  return new;
end;
$$;
comment on function app.keep_locked_answers() is 'A locked answer changes only after an admin unlocks it, and locks again after that one change.';

create trigger profile_answers_lock before update on public.profile_answers
  for each row execute function app.keep_locked_answers();

-- Saving -----------------------------------------------------------------------------

-- Row-level security shows each person only their own profile, so whether a username or
-- phone is someone else's is asked here, as the owner, and only yes or no comes back.
create or replace function app.taken_by_other(what text, val text, me uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.profiles p
    where p.id <> me
      and case what
            when 'username' then lower(p.username) = lower(val)
            when 'phone' then p.phone = val
          end
  );
$$;
comment on function app.taken_by_other(text, text, uuid) is 'Whether another account uses this username or phone (yes or no only).';
revoke all on function app.taken_by_other(text, text, uuid) from public;
grant execute on function app.taken_by_other(text, text, uuid) to authenticated;

create or replace function app.username_suggestions(wanted text, full_name text)
returns text[]
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  base text := lower(regexp_replace(coalesce(wanted, ''), '[^A-Za-z0-9._]', '', 'g'));
  words text[] := regexp_split_to_array(lower(btrim(coalesce(full_name, ''))), '\s+');
  tries text[] := array[]::text[];
  found text[] := array[]::text[];
  t text;
  i int;
begin
  if length(base) < 3 then
    base := coalesce(nullif(regexp_replace(words[1], '[^a-z0-9]', '', 'g'), ''), 'member');
  end if;
  -- First the name's way: amina.bk from Amina Benkhaled; then numbers.
  if array_length(words, 1) > 1 then
    tries := tries || (base || '.' || left(regexp_replace(words[array_length(words, 1)], '[^a-z0-9]', '', 'g'), 2));
  end if;
  for i in 1..8 loop
    tries := tries || (base || (1000 + floor(random() * 9000))::int::text);
  end loop;
  foreach t in array tries loop
    if t ~ '^[a-z0-9._]{3,30}$'
       and not exists (select 1 from public.profiles where lower(username) = t)
       and not (t = any (found)) then
      found := found || t;
    end if;
    exit when array_length(found, 1) = 2;
  end loop;
  return found;
end;
$$;
comment on function app.username_suggestions(text, text) is 'Two free usernames near the one wanted, for the P0.13 "taken" message.';
revoke all on function app.username_suggestions(text, text) from public;
grant execute on function app.username_suggestions(text, text) to authenticated;

create or replace function public.save_profile(answers jsonb)
returns jsonb
language plpgsql
volatile
security invoker
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  q public.profile_questions%rowtype;
  v jsonb;
  wanted text;
  new_phone text;
  my_name text;
begin
  if me is null then
    raise exception 'Not signed in.' using errcode = '42501';
  end if;
  if jsonb_typeof(answers) is distinct from 'object' then
    raise exception 'Answers must be an object keyed by question.' using errcode = '22023';
  end if;

  -- The answers that live on the profile are checked first, so a refusal saves nothing.
  for q in select * from public.profile_questions where active and kind in ('username', 'phone') loop
    v := answers -> q.key;
    continue when v is null;
    if q.kind = 'username' then
      wanted := nullif(btrim(ltrim(btrim(v #>> '{}'), '@')), '');
      if wanted is not null and wanted !~ '^[A-Za-z0-9._]{3,30}$' then
        return jsonb_build_object('status', 'invalid', 'key', q.key);
      end if;
      if wanted is not null and app.taken_by_other('username', wanted, me) then
        select full_name into my_name from public.profiles where id = me;
        return jsonb_build_object('status', 'taken', 'key', q.key,
          'suggestions', to_jsonb(app.username_suggestions(wanted, my_name)));
      end if;
      update public.profiles set username = wanted where id = me;
    else
      new_phone := app.normalize_phone(v #>> '{}');
      if new_phone is not null and new_phone !~ '^\+[0-9]{8,15}$' then
        return jsonb_build_object('status', 'invalid', 'key', q.key);
      end if;
      if new_phone is not null and app.taken_by_other('phone', new_phone, me) then
        return jsonb_build_object('status', 'taken', 'key', q.key, 'suggestions', '[]'::jsonb);
      end if;
      update public.profiles p set phone = new_phone where p.id = me;
    end if;
  end loop;

  for q in select * from public.profile_questions
           where active and kind not in ('username', 'phone', 'photo') loop
    v := answers -> q.key;
    continue when v is null;
    if v = 'null'::jsonb or v = '""'::jsonb or v = '[]'::jsonb then
      -- An emptied answer is removed, unless it is locked.
      delete from public.profile_answers a
        where a.person = me and a.question = q.id and not (q.locks and not a.unlocked);
      continue;
    end if;
    if q.pattern is not null and (v #>> '{}') !~ q.pattern then
      return jsonb_build_object('status', 'invalid', 'key', q.key);
    end if;
    insert into public.profile_answers as a (person, question, value)
    values (me, q.id, v)
    on conflict (person, question) do update set value = excluded.value
      where a.value is distinct from excluded.value;
  end loop;

  return jsonb_build_object('status', 'ok');
exception
  when sqlstate 'P0423' then
    return jsonb_build_object('status', 'locked');
  when unique_violation then
    -- Someone took it between the check and the save.
    return jsonb_build_object('status', 'taken',
      'key', case when sqlerrm like '%phone%' then 'phone' else 'username' end,
      'suggestions', case when sqlerrm like '%phone%' then '[]'::jsonb
        else to_jsonb(app.username_suggestions(wanted, my_name)) end);
end;
$$;
comment on function public.save_profile(jsonb) is
  'P0.13 and P0.19: saves the answers given (keyed by question key). Answers: ok; taken (username or phone, with two free usernames); invalid (a format); locked.';

revoke all on function public.save_profile(jsonb) from public;
grant execute on function public.save_profile(jsonb) to authenticated;

-- The default questions (7 Dec, D6), in the order of the P0.13 frames. ---------------

insert into public.profile_questions (key, kind, label, hint, options, pattern, required, locks, position) values
  ('photo', 'photo',
    '{"en": "Photo", "fr": "Photo", "ar": "الصورة"}', null, null, null, false, false, 10),
  ('username', 'username',
    '{"en": "Username", "fr": "Nom d’utilisateur", "ar": "اسم المستخدم"}', null, null, null, true, false, 20),
  ('phone', 'phone',
    '{"en": "Phone", "fr": "Téléphone", "ar": "الهاتف"}', null, null, null, true, false, 30),
  ('student_id', 'short_text',
    '{"en": "Student ID", "fr": "Matricule", "ar": "رقم الطالب"}',
    '{"en": "Bac year and bac number, like 202431211504", "fr": "Année et numéro du bac, par exemple 202431211504", "ar": "سنة البكالوريا ورقمها، مثل 202431211504"}',
    null, '^(19|20)[0-9]{2}[0-9]{8}$', true, true, 40),
  ('igee_student', 'yes_no',
    '{"en": "Are you an IGEE student?", "fr": "Es-tu étudiant à l’IGEE ?", "ar": "هل أنت طالب في IGEE؟"}', null, null, null, true, true, 50),
  ('level', 'dropdown',
    '{"en": "Level", "fr": "Niveau", "ar": "المستوى"}', null,
    '[{"value": "L1", "en": "L1", "fr": "L1", "ar": "L1"}, {"value": "L2", "en": "L2", "fr": "L2", "ar": "L2"}, {"value": "L3", "en": "L3", "fr": "L3", "ar": "L3"}, {"value": "M1", "en": "M1", "fr": "M1", "ar": "M1"}, {"value": "M2", "en": "M2", "fr": "M2", "ar": "M2"}]',
    null, true, false, 60),
  ('heard_from', 'short_text',
    '{"en": "Where did you hear about the app?", "fr": "Où as-tu entendu parler de l’app ?", "ar": "أين سمعت عن التطبيق؟"}', null, null, null, true, true, 70),
  ('knew_wameedh', 'long_text',
    '{"en": "What did you know about Wameedh before?", "fr": "Que savais-tu de Wameedh avant ?", "ar": "ماذا كنت تعرف عن وميض من قبل؟"}', null, null, null, true, true, 80);
