-- P0.13, P0.19, P0.41: a profile question whose answer is a file ("File, saved to Drive").
-- Sent as a ticket's is (task_files); the answer keeps its id, name, type and size. The
-- person opens it, and whoever reads the people's pages. Changed or taken off, it goes to
-- the trash.
alter table public.task_files
  add column answer_person uuid references public.profiles (id) on delete set null,
  add column answer_question uuid references public.profile_questions (id) on delete set null;
create index task_files_answer_person on public.task_files (answer_person) where answer_person is not null;
create index task_files_answer_question on public.task_files (answer_question) where answer_question is not null;
drop index public.task_files_loose;
create index task_files_loose on public.task_files (sent_at)
  where task is null and meeting_added is null and admin_person is null and answer_person is null;
comment on table public.task_files is 'P7.02, P7.03, P7.14, P0.31, P0.13: the files of tickets, their replies, meetings, the fields admins fill in and the profile answers.';

do $do$
declare
  k record;
  was text;
begin
  for k in select * from (values
      ('app.task_file(uuid)', 'or x.admin_person is not null)', 'or x.admin_person is not null or x.answer_person is not null)', 1),
      ('public.task_file_opens(uuid,uuid)', 'when x.admin_person is not null then',
       'when x.answer_person is not null then x.answer_person = task_file_opens.viewer or app.holds(task_file_opens.viewer, ''people'', false, null)'
         || E'\n                             when x.admin_person is not null then', 1),
      ('public.task_files_unused(uuid,uuid[],boolean)', 'and (s.admin_person is null or s.dropped)',
       'and (s.admin_person is null or s.dropped) and (s.answer_person is null or s.dropped)', 2),
      ('public.set_admin_answer(uuid,text,jsonb,text)', 'and x.admin_person is null)',
       'and x.admin_person is null and x.answer_person is null)', 1)) v (f, a, b, times)
  loop
    was := replace(pg_get_functiondef(k.f::regprocedure), E'\r', '');
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> k.times then raise exception '% has changed', k.f; end if;
    execute replace(was, k.a, k.b);
  end loop;
end;
$do$;

-- An answer or its question that goes takes the file along (the server empties the trash).
create function app.answer_file_left()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  if new.answer_person is null or new.answer_question is null then
    new.dropped := true;
    new.answer_person := null;
    new.answer_question := null;
  end if;
  return new;
end;
$$;
revoke all on function app.answer_file_left() from public, anon, authenticated;
create trigger answer_file_left before update of answer_person, answer_question on public.task_files
  for each row when (old.answer_person is not null) execute function app.answer_file_left();

-- Before the lock's own trigger (by name): a locked answer that is refused puts all this back.
create function app.answer_file()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  asked text := case jsonb_typeof(new.value) when 'object' then new.value ->> 'id' else new.value #>> '{}' end;
  mine uuid;
begin
  if not exists (select 1 from public.profile_questions q where q.id = new.question and q.kind = 'file') then
    return new;
  end if;
  -- The file it has already, or one this person just sent.
  select x.file into mine from public.task_files x join public.files o on o.id = x.file
   where x.file::text = asked and not x.dropped
     and ((x.answer_person = new.person and x.answer_question = new.question)
          or (o.owner = new.person and x.task is null and x.meeting_added is null
              and x.admin_person is null and x.answer_person is null))
     for update of x;
  if mine is null then
    raise exception 'No such file' using errcode = '22023';
  end if;
  update public.task_files x set answer_person = new.person, answer_question = new.question where x.file = mine;
  update public.task_files x set dropped = true
   where x.answer_person = new.person and x.answer_question = new.question and x.file <> mine;
  new.value := app.task_file(mine);
  return new;
end;
$$;
revoke all on function app.answer_file() from public, anon, authenticated;
create trigger profile_answers_file before insert or update of value on public.profile_answers
  for each row execute function app.answer_file();

create function app.answer_file_gone()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  update public.task_files x set dropped = true
   where x.answer_person = old.person and x.answer_question = old.question;
  return null;
end;
$$;
revoke all on function app.answer_file_gone() from public, anon, authenticated;
create trigger profile_answers_file_gone after delete on public.profile_answers
  for each row execute function app.answer_file_gone();
