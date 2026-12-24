-- P2.02 Add someone (abdallah, 24 Dec): whoever decides on a workshop's applications adds a
-- person to them, with the form filled in for them or without it. For that person it is as
-- if they had applied. It works once applications closed, and for people the workshop's
-- audience leaves out: the organisers decide.

-- What was answered, question by question: {"kept": the answers, "flags": one met the
-- form's auto-flag rule}. With `for_them`, files are left out: they are the person's to send.
-- Errors: 22023 (a required answer is missing, one is too long, or a file isn't the owner's).
create function app.answers_kept(w public.workshops, owner uuid, answers jsonb, for_them boolean)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  q public.workshop_questions;
  v jsonb;
  kept jsonb := '{}'::jsonb;
  flags boolean := false;
begin
  if not w.no_questions then
    for q in select * from public.workshop_questions x
              where x.workshop = w.id and x.kind <> 'picture' and not (for_them and x.kind = 'file')
              order by x.position loop
      v := answers -> q.id::text;
      if v is null or app.answer_empty(v) then
        if q.required then
          raise exception 'A required answer is missing' using errcode = '22023';
        end if;
        continue;
      end if;
      if length(v::text) > 20000 then
        raise exception 'This answer is too long' using errcode = '22023';
      end if;
      if q.kind = 'file' and (jsonb_typeof(v) <> 'array' or exists (
           select 1 from jsonb_array_elements_text(v) f
            where not exists (select 1 from public.files x
                               where x.id::text = f.value and x.owner = answers_kept.owner and x.purpose = 'application_file'))) then
        raise exception 'This file isn''t yours' using errcode = '22023';
      end if;
      kept := kept || jsonb_build_object(q.id::text, v);
      if q.flag ->> 'answer' is not null and (v = q.flag -> 'answer'
           or (jsonb_typeof(v) = 'array' and v ? (q.flag ->> 'answer'))) then
        flags := true;
      end if;
    end loop;
  end if;
  return jsonb_build_object('kept', kept, 'flags', flags);
end;
$$;
revoke all on function app.answers_kept(public.workshops, uuid, jsonb, boolean) from public, anon, authenticated;

-- As before; applying again after being added starts over as one's own.
create or replace function public.send_application(workshop uuid, answers jsonb, waiting boolean default false)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops := app.may_apply(me, send_application.workshop);
  said jsonb;
  is_open boolean;
  last_day date;
  became text;
begin
  -- One at a time per workshop, so the last seat isn't taken twice.
  perform 1 from public.workshops x where x.id = w.id for update;
  select max(coalesce(s.ends_day, s.day)) into last_day from public.workshop_sessions s where s.workshop = w.id;
  is_open := app.workshop_open(w)
    and not (last_day is not null and last_day < (now() at time zone 'Africa/Algiers')::date);
  if not is_open and (not coalesce(waiting, false)
                      or (last_day is not null and last_day < (now() at time zone 'Africa/Algiers')::date)) then
    return jsonb_build_object('closed', to_char(
      coalesce(w.closed_by_hand_at, case when w.closes = 'date' then w.closes_at end, now())
        at time zone 'Africa/Algiers', 'HH24:MI'));
  end if;
  said := app.answers_kept(w, me, send_application.answers, false);
  became := case when is_open then 'sent' else 'waiting' end;
  insert into public.workshop_applications as a (workshop, person, status, answers, flagged)
  values (w.id, me, became, said -> 'kept', (said -> 'flags')::boolean)
  on conflict on constraint workshop_applications_workshop_person_key do update
     set status = excluded.status, answers = excluded.answers, flagged = excluded.flagged,
         added_by = null, without_form = false, sent_at = now(), updated_at = now()
   where a.status = 'withdrawn';
  if not found then
    raise exception 'You already applied' using errcode = '23505';
  end if;
  return jsonb_build_object('status', became);
end;
$$;

-- Answers the new application's id. Without `answers`, the form is skipped and the other
-- reviewers read so. Errors: 42501, P0002 (the workshop or the person is gone), 23505 (they
-- are in the list already), 22023.
create function public.add_applicant(workshop uuid, person uuid, answers jsonb default null)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  said jsonb := '{"kept": {}, "flags": false}';
  made uuid;
begin
  perform app.must_review(add_applicant.workshop, true);
  select * into w from public.workshops x where x.id = add_applicant.workshop for update;
  if not exists (select 1 from public.profiles p where p.id = add_applicant.person and p.closed_at is null) then
    raise exception 'Nobody is there' using errcode = 'P0002';
  end if;
  if add_applicant.answers is not null then
    said := app.answers_kept(w, add_applicant.person, add_applicant.answers, true);
  end if;
  insert into public.workshop_applications as a (workshop, person, status, answers, flagged, added_by, without_form)
  values (w.id, add_applicant.person, 'sent', said -> 'kept', (said -> 'flags')::boolean, me,
          add_applicant.answers is null and not w.no_questions)
  on conflict on constraint workshop_applications_workshop_person_key do update
     set status = 'sent', answers = excluded.answers, flagged = excluded.flagged, added_by = me,
         without_form = excluded.without_form, sent_at = now(), updated_at = now()
   where a.status = 'withdrawn'
  returning a.id into made;
  if made is null then
    raise exception 'They applied already' using errcode = '23505';
  end if;
  insert into app.audit_log (actor, action, subject, row_id, person, new)
  values (me, 'insert', 'workshop_applications', made::text, add_applicant.person,
          jsonb_build_object('workshop', w.id, 'status', 'sent', 'added', true));
  return made;
end;
$$;
comment on function public.add_applicant(uuid, uuid, jsonb) is 'P2.02: adds a person to a workshop''s applications, with the form or without it.';
revoke all on function public.add_applicant(uuid, uuid, jsonb) from public, anon;
grant execute on function public.add_applicant(uuid, uuid, jsonb) to authenticated;
