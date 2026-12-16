-- P0.41 (abdallah, 16 Dec): "we defined answer type as one choice, why can't i add the
-- choices?". The editor sends a question's or a field's choices, each in English (needed),
-- French and Arabic, in order (Figma 742:228771, 743:210, 744:793, 744:255).
-- * A choice that already existed keeps its value, so answers given before still match;
--   a new one gets a value made from its English.
-- * One choice, several choices (and Level's dropdown) need at least two: "Add at least
--   two choices" (22023, hint options).
-- * A question that follows another (Group follows Level) keeps its choices as they
--   are: each belongs to an answer of the other question, which this editor doesn't draw.

create function app.clean_choices(given jsonb)
returns jsonb
language plpgsql
immutable
set search_path = ''
as $$
declare
  out jsonb := '[]'::jsonb;
  c jsonb;
  w jsonb;
  v text;
  base text;
  n int;
begin
  for c in select e from jsonb_array_elements(case when jsonb_typeof(given) = 'array' then given else '[]'::jsonb end) as a (e) loop
    w := app.clean_words(c);
    continue when not w ? 'en';
    v := nullif(btrim(c ->> 'value'), '');
    if v is null then
      base := coalesce(nullif(btrim(regexp_replace(lower(w ->> 'en'), '[^a-z0-9]+', '_', 'g'), '_'), ''), 'choice');
      v := left(base, 40);
      n := 2;
      while exists (select 1 from jsonb_array_elements(out) o where o ->> 'value' = v) loop
        v := left(base, 36) || '_' || n;
        n := n + 1;
      end loop;
    elsif exists (select 1 from jsonb_array_elements(out) o where o ->> 'value' = v) then
      continue;
    end if;
    out := out || jsonb_build_array(jsonb_build_object('value', v) || w);
  end loop;
  return out;
end;
$$;
comment on function app.clean_choices(jsonb) is
  'P0.41: the choices as the editor sent them, cleaned: English needed, a value kept or made from the English.';

-- Both save functions stay as they were and the choices are set right after, in the same
-- call: a wrapper keeps the earlier rules in one place.
alter function public.save_profile_question(jsonb) rename to save_profile_question_words;
alter function public.save_admin_field(jsonb) rename to save_admin_field_words;
revoke all on function public.save_profile_question_words(jsonb) from public, anon, authenticated;
revoke all on function public.save_admin_field_words(jsonb) from public, anon, authenticated;

create function public.save_profile_question(item jsonb)
returns text
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  k text;
  q public.profile_questions;
  choices jsonb := app.clean_choices(item -> 'options');
begin
  if item ? 'options' and item ->> 'kind' in ('choice', 'multi_choice', 'dropdown')
     and jsonb_array_length(choices) < 2 then
    if (select auth.uid()) is null or not app.is_app_admin((select auth.uid())) then
      raise exception 'Profile questions are the app admin''s' using errcode = '42501';
    end if;
    raise exception 'Add at least two choices' using errcode = '22023', hint = 'options';
  end if;
  k := public.save_profile_question_words(item);
  select * into q from public.profile_questions where key = k;
  if item ? 'options' and q.follows is null and q.kind in ('choice', 'multi_choice', 'dropdown') then
    update public.profile_questions set options = choices where key = k;
  end if;
  return k;
end;
$$;
comment on function public.save_profile_question(jsonb) is
  'P0.41: the app admin adds or edits a profile question, its choices included; gives back its key.';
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
  k text;
  f public.admin_fields;
  choices jsonb := app.clean_choices(item -> 'options');
begin
  if item ? 'options' and item ->> 'kind' in ('choice', 'multi_choice')
     and jsonb_array_length(choices) < 2 then
    if (select auth.uid()) is null or not app.is_app_admin((select auth.uid())) then
      raise exception 'Profile questions are the app admin''s' using errcode = '42501';
    end if;
    raise exception 'Add at least two choices' using errcode = '22023', hint = 'options';
  end if;
  k := public.save_admin_field_words(item);
  select * into f from public.admin_fields where key = k;
  if item ? 'options' and f.kind in ('choice', 'multi_choice') then
    update public.admin_fields set options = choices where key = k;
  end if;
  return k;
end;
$$;
comment on function public.save_admin_field(jsonb) is
  'P0.41: the app admin adds or edits a field admins fill in, its choices included; gives back its key.';
revoke all on function public.save_admin_field(jsonb) from public, anon;
grant execute on function public.save_admin_field(jsonb) to authenticated;
