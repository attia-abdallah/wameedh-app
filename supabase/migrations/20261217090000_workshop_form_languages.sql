-- The application form in three languages (abdallah, 16 Dec: "we will have to give em in
-- the right language to be professional"; Figma 816:501, 816:1435, 817:928, 817:1311,
-- 817:1725, 818:203). A question, its help text, and every word of its settings (choices,
-- a scale's ends, grid rows and columns, a picture's caption) are {en, fr, ar}; English is
-- needed, French and Arabic fall back to it. A choice keeps a value that doesn't change when
-- its words do, so an auto-flag rule and earlier answers still point at it.
-- The table was empty when this was written (P1.19 went live the day before).

alter table public.workshop_questions
  drop constraint if exists workshop_questions_label_check,
  drop constraint if exists workshop_questions_help_check;

alter table public.workshop_questions
  alter column label type jsonb using case when label is null then null else jsonb_build_object('en', label) end,
  alter column help type jsonb using case when help is null then null else jsonb_build_object('en', help) end;

alter table public.workshop_questions
  add constraint workshop_questions_label_words check (
    label is null or (jsonb_typeof(label) = 'object' and length(label ->> 'en') between 1 and 300)),
  add constraint workshop_questions_help_words check (
    help is null or (jsonb_typeof(help) = 'object' and length(help ->> 'en') between 1 and 1000));

-- Saves the whole form and gives back the questions' ids in order. Errors: 22023 (a
-- question without its English words, a choice question without two choices).
create or replace function public.save_workshop_form(workshop uuid, no_questions boolean, questions jsonb)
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
  lbl jsonb;
  hlp jsonb;
begin
  perform app.must_edit_workshop(save_workshop_form.workshop);
  for q in select value from jsonb_array_elements(coalesce(questions, '[]'::jsonb)) loop
    i := i + 1;
    k := q ->> 'kind';
    lbl := nullif(app.clean_words(q -> 'label'), '{}'::jsonb);
    hlp := nullif(app.clean_words(q -> 'help'), '{}'::jsonb);
    if lbl is not null and not lbl ? 'en' then
      raise exception 'A question needs its English words' using errcode = '22023';
    end if;
    if hlp is not null and not hlp ? 'en' then
      hlp := null;
    end if;
    if k <> 'picture' and lbl is null then
      raise exception 'A question needs its words' using errcode = '22023';
    end if;
    if k in ('choice', 'checkboxes', 'dropdown')
       and (select count(*) from jsonb_array_elements(coalesce(q -> 'settings' -> 'choices', '[]'::jsonb)) c
            where app.clean_words(c.value) ? 'en') < 2 then
      raise exception 'Add at least two choices' using errcode = '22023';
    end if;
    qid := nullif(q ->> 'id', '')::uuid;
    if qid is not null and exists (select 1 from public.workshop_questions x
                                   where x.id = qid and x.workshop = save_workshop_form.workshop) then
      update public.workshop_questions x set position = i, kind = k, label = lbl, help = hlp,
        required = coalesce((q ->> 'required')::boolean, false), flag = q -> 'flag',
        settings = coalesce(q -> 'settings', '{}'::jsonb)
      where x.id = qid;
    else
      insert into public.workshop_questions (workshop, position, kind, label, help, required, flag, settings)
      values (save_workshop_form.workshop, i, k, lbl, hlp,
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
