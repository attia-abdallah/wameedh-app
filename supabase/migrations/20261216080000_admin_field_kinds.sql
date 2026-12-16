-- P0.40b Filled by admins (abdallah, 16 Dec): "why we only have 4 types, we should have
-- all types that exist in form". A field admins fill in takes the answer types members'
-- questions take: short text, long text, number, email, one choice, several choices,
-- yes or no (the switch), date (the month field) and file.

alter table public.admin_fields drop constraint admin_fields_kind_check;
alter table public.admin_fields add constraint admin_fields_kind_check check (kind in (
  'short_text', 'long_text', 'number', 'email', 'choice', 'multi_choice', 'switch', 'month', 'file'));

create or replace function public.save_admin_field(item jsonb)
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
  if want is not null and want not in ('short_text', 'long_text', 'number', 'email', 'choice', 'multi_choice', 'switch', 'month', 'file') then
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
