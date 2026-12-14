-- P0.41 Profile question editor (PC 35:5193, phone 456:8712; admin field 174:81172 and
-- 174:81402): the app admin adds or edits a profile question or an admin field.
--
-- * A question: its words in three languages (English required, R78: only the name is
--   required), its answer type, required, locks once answered, fills application forms,
--   who sees the answer. Photo, username and phone keep their type (they live on the
--   profile row) and there is one of each, so new questions are never one of those.
-- * A field (P0.40b): its words, its type (short text, one choice, date, yes or no:
--   what a person's page shows), and its rules: ask for a reason (kept in the log), the
--   person sees it, the person can change it (only when they see it), a note on tagged
--   pictures (the media team sees it where the person is tagged), who can change it
--   (the people power, or the people power and the media team).
-- * A new one gets a key made from its English words and goes last.
-- * Options of choice questions are kept as they are: Figma draws no options editor yet.

alter table public.admin_fields
  add column asks_reason boolean not null default false,
  add column tag_note boolean not null default false,
  add column changed_by text not null default 'people' check (changed_by in ('people', 'people_media'));
comment on column public.admin_fields.asks_reason is 'P0.41: changing the answer asks for a reason, kept in the log.';
comment on column public.admin_fields.tag_note is 'P0.41: the media team sees the answer where the person is tagged in a picture.';
comment on column public.admin_fields.changed_by is 'P0.41: who changes the answer: the people power (edit), or that and the media team.';

update public.admin_fields set asks_reason = true, tag_note = true, changed_by = 'people_media'
  where key = 'no_posts';

-- A key from the English words: "Favourite department" gives favourite_department.
create function app.new_key(words text, tbl text)
returns text
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  base text := left(btrim(regexp_replace(lower(coalesce(words, '')), '[^a-z0-9]+', '_', 'g'), '_'), 30);
  k text;
  n int := 1;
begin
  if base !~ '^[a-z]' then
    base := 'q_' || base;
  end if;
  base := rtrim(left(base, 30), '_');
  if length(base) < 2 then
    base := 'question';
  end if;
  k := base;
  loop
    exit when not exists (select 1 from public.profile_questions where key = k)
          and not exists (select 1 from public.admin_fields where key = k);
    n := n + 1;
    k := base || '_' || n;
  end loop;
  return k;
end;
$$;
revoke all on function app.new_key(text, text) from public;

-- Words without empty languages; English required.
create function app.clean_words(w jsonb)
returns jsonb
language sql
immutable
set search_path = ''
as $$
  select coalesce(jsonb_object_agg(k, btrim(v)), '{}'::jsonb)
  from jsonb_each_text(case when jsonb_typeof(w) = 'object' then w else '{}'::jsonb end) as e (k, v)
  where k in ('en', 'fr', 'ar') and btrim(v) <> '';
$$;

create function public.save_profile_question(item jsonb)
returns text
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  words jsonb := app.clean_words(item -> 'label');
  k text := nullif(item ->> 'key', '');
  want text := item ->> 'kind';
  old public.profile_questions;
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Profile questions are the app admin''s' using errcode = '42501';
  end if;
  if not words ? 'en' then
    raise exception 'Write the question in English at least' using errcode = '22023', hint = 'label';
  end if;
  if length(words ->> 'en') > 200 then
    raise exception 'The question is too long' using errcode = '22023', hint = 'label';
  end if;
  if k is null then
    if want is null or want in ('photo', 'username', 'phone') then
      raise exception 'Pick an answer type' using errcode = '22023', hint = 'kind';
    end if;
    k := app.new_key(words ->> 'en', 'profile_questions');
    insert into public.profile_questions (key, kind, label, required, locks, seen_by, fills_applications, position)
    values (k, want, words, coalesce((item ->> 'required')::boolean, false),
            coalesce((item ->> 'locks')::boolean, false),
            coalesce(nullif(item ->> 'seen_by', ''), 'admins'),
            coalesce((item ->> 'fills_applications')::boolean, false),
            coalesce((select max(position) from public.profile_questions), 0) + 10);
    return k;
  end if;
  select * into old from public.profile_questions where key = k;
  if not found then
    raise exception 'No such question' using errcode = 'P0002';
  end if;
  if old.kind in ('photo', 'username', 'phone') then
    want := old.kind;
  elsif want is null or want in ('photo', 'username', 'phone') then
    want := old.kind;
  end if;
  update public.profile_questions set
    label = words,
    kind = want,
    required = coalesce((item ->> 'required')::boolean, required),
    locks = coalesce((item ->> 'locks')::boolean, locks),
    seen_by = coalesce(nullif(item ->> 'seen_by', ''), seen_by),
    fills_applications = coalesce((item ->> 'fills_applications')::boolean, fills_applications)
  where key = k;
  return k;
end;
$$;
comment on function public.save_profile_question(jsonb) is 'P0.41: the app admin adds or edits a profile question; gives back its key.';
revoke all on function public.save_profile_question(jsonb) from public, anon;
grant execute on function public.save_profile_question(jsonb) to authenticated;

create function public.save_admin_field(item jsonb)
returns text
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  words jsonb := app.clean_words(item -> 'label');
  k text := nullif(item ->> 'key', '');
  want text := item ->> 'kind';
  sees boolean := coalesce((item ->> 'person_sees')::boolean, false);
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Profile questions are the app admin''s' using errcode = '42501';
  end if;
  if not words ? 'en' then
    raise exception 'Write the field in English at least' using errcode = '22023', hint = 'label';
  end if;
  if want is not null and want not in ('short_text', 'choice', 'month', 'switch') then
    raise exception 'Pick an answer type' using errcode = '22023', hint = 'kind';
  end if;
  if k is null then
    k := app.new_key(words ->> 'en', 'admin_fields');
    insert into public.admin_fields (key, kind, label, person_sees, person_changes, asks_reason, tag_note, changed_by, position)
    values (k, coalesce(want, 'short_text'), words, sees,
            sees and coalesce((item ->> 'person_changes')::boolean, false),
            coalesce((item ->> 'asks_reason')::boolean, false),
            coalesce((item ->> 'tag_note')::boolean, false),
            coalesce(nullif(item ->> 'changed_by', ''), 'people'),
            coalesce((select max(position) from public.admin_fields), 0) + 10);
    return k;
  end if;
  update public.admin_fields set
    label = words,
    kind = coalesce(want, kind),
    person_sees = sees,
    person_changes = sees and coalesce((item ->> 'person_changes')::boolean, false),
    asks_reason = coalesce((item ->> 'asks_reason')::boolean, asks_reason),
    tag_note = coalesce((item ->> 'tag_note')::boolean, tag_note),
    changed_by = coalesce(nullif(item ->> 'changed_by', ''), changed_by)
  where key = k;
  if not found then
    raise exception 'No such field' using errcode = 'P0002';
  end if;
  return k;
end;
$$;
comment on function public.save_admin_field(jsonb) is 'P0.41: the app admin adds or edits a field admins fill in; gives back its key.';
revoke all on function public.save_admin_field(jsonb) from public, anon;
grant execute on function public.save_admin_field(jsonb) to authenticated;

-- The list now carries the fields' new rules.
create or replace function public.profile_questions_admin()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Profile questions are the app admin''s' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'questions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', q.key, 'kind', q.kind, 'label', q.label, 'hint', q.hint, 'options', q.options,
        'pattern', q.pattern, 'required', q.required, 'locks', q.locks, 'seen_by', q.seen_by,
        'fills_applications', q.fills_applications, 'follows', q.follows, 'shown_when', q.shown_when,
        'answered', case
          when q.kind = 'username' then (select count(*) from public.profiles p where p.username is not null)
          when q.kind = 'phone' then (select count(*) from public.profiles p where p.phone is not null)
          when q.kind = 'photo' then (select count(*) from public.profiles p where p.photo is not null)
          else (select count(*) from public.profile_answers a where a.question = q.id) end))
        order by q.position, q.key)
      from public.profile_questions q where q.active), '[]'::jsonb),
    'fields', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', f.key, 'kind', f.kind, 'label', f.label, 'options', f.options,
        'person_sees', f.person_sees, 'person_changes', f.person_changes,
        'asks_reason', f.asks_reason, 'tag_note', f.tag_note, 'changed_by', f.changed_by,
        'answered', (select count(*) from public.admin_answers a where a.field = f.id)))
        order by f.position, f.key)
      from public.admin_fields f where f.active), '[]'::jsonb));
end;
$$;
