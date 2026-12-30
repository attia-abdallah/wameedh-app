-- P0.31 Filled by admins (747:487): a field that takes a file, "Files wait for uploads"
-- until now. One file, sent as a ticket's is (task_files); the answer keeps its id, name,
-- type and size. Who opens it: whoever reads the person's page, whoever may fill the field,
-- and the person when the field says they see it. Changed or taken off, it goes to the trash.
alter table public.task_files
  add column admin_person uuid references public.profiles (id) on delete set null,
  add column admin_field uuid references public.admin_fields (id) on delete set null;
create index task_files_admin_person on public.task_files (admin_person) where admin_person is not null;
create index task_files_admin_field on public.task_files (admin_field) where admin_field is not null;
drop index public.task_files_loose;
create index task_files_loose on public.task_files (sent_at) where task is null and meeting_added is null and admin_person is null;
comment on table public.task_files is 'P7.02, P7.03, P7.14, P0.31: the files of tickets, their replies, meetings and the fields admins fill in.';

-- A person or a field that goes takes its files along (the server empties the trash).
create function app.admin_file_left()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  if new.admin_person is null or new.admin_field is null then
    new.dropped := true;
    new.admin_person := null;
    new.admin_field := null;
  end if;
  return new;
end;
$$;
revoke all on function app.admin_file_left() from public, anon, authenticated;
create trigger admin_file_left before update of admin_person, admin_field on public.task_files
  for each row when (old.admin_person is not null) execute function app.admin_file_left();

create function app.admin_file_seen_by(viewer uuid, person uuid, field uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.holds(admin_file_seen_by.viewer, 'people', false, null)
      or exists (select 1 from public.admin_fields f where f.id = admin_file_seen_by.field and (
           (f.changed_by = 'people_media' and app.holds(admin_file_seen_by.viewer, 'pictures', true, null))
           or (f.person_sees and admin_file_seen_by.viewer = admin_file_seen_by.person)));
$$;
revoke all on function app.admin_file_seen_by(uuid, uuid, uuid) from public, anon, authenticated;

do $do$
declare
  was text;
  now_is text;
begin
  was := replace(pg_get_functiondef('app.admin_answer_fits()'::regprocedure), E'\r', '');
  now_is := was;
  if (length(now_is) - length(replace(now_is, 'when ''long_text'' then', ''))) / length('when ''long_text'' then') <> 1 then raise exception 'app.admin_answer_fits() has changed'; end if;
  now_is := replace(now_is, 'when ''long_text'' then', 'when ''file'' then new.value ->> ''id'' is not null and new.value ->> ''name'' is not null' || E'\n' || '      when ''long_text'' then');
  execute now_is;
  was := replace(pg_get_functiondef('app.task_file(uuid)'::regprocedure), E'\r', '');
  now_is := was;
  if (length(now_is) - length(replace(now_is, 'x.meeting_added is not null)', ''))) / length('x.meeting_added is not null)') <> 1 then raise exception 'app.task_file(uuid) has changed'; end if;
  now_is := replace(now_is, 'x.meeting_added is not null)', 'x.meeting_added is not null or x.admin_person is not null)');
  execute now_is;
  was := replace(pg_get_functiondef('public.task_file_opens(uuid,uuid)'::regprocedure), E'\r', '');
  now_is := was;
  if (length(now_is) - length(replace(now_is, 'else f.owner = task_file_opens.viewer end', ''))) / length('else f.owner = task_file_opens.viewer end') <> 1 then raise exception 'public.task_file_opens(uuid,uuid) has changed'; end if;
  now_is := replace(now_is, 'else f.owner = task_file_opens.viewer end', 'when x.admin_person is not null then app.admin_file_seen_by(task_file_opens.viewer, x.admin_person, x.admin_field)' || E'\n' || '                             else f.owner = task_file_opens.viewer end');
  execute now_is;
  was := replace(pg_get_functiondef('public.task_files_unused(uuid,uuid[],boolean)'::regprocedure), E'\r', '');
  now_is := was;
  if (length(now_is) - length(replace(now_is, 's.meeting_added is null', ''))) / length('s.meeting_added is null') <> 2 then raise exception 'public.task_files_unused(uuid,uuid[],boolean) has changed'; end if;
  now_is := replace(now_is, 's.meeting_added is null', 's.meeting_added is null and (s.admin_person is null or s.dropped)');
  execute now_is;
end;
$do$;

create or replace function public.set_admin_answer(target uuid, field_key text, answer jsonb, why text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  f public.admin_fields;
  empty boolean := answer is null or jsonb_typeof(answer) = 'null'
    or (jsonb_typeof(answer) = 'string' and btrim(answer #>> '{}') = '')
    or (jsonb_typeof(answer) = 'array' and jsonb_array_length(answer) = 0);
  mine uuid;
begin
  select * into f from public.admin_fields where key = field_key and active;
  if not found then
    raise exception 'No such field' using errcode = 'P0002';
  end if;
  if me is null or not (app.holds(me, 'people', true, null)
      or (f.changed_by = 'people_media' and app.holds(me, 'pictures', true, null))) then
    raise exception 'This needs the people power' using errcode = '42501';
  end if;
  if f.asks_reason and (why is null or length(btrim(why)) = 0) then
    raise exception 'Say why, for the log' using errcode = '22023', hint = 'reason';
  end if;
  if f.kind = 'file' and not empty then
    -- The file it has already, or one this person just sent.
    select x.file into mine from public.task_files x join public.files o on o.id = x.file
     where x.file::text = answer #>> '{}' and not x.dropped
       and ((x.admin_person = target and x.admin_field = f.id)
            or (o.owner = me and x.task is null and x.meeting_added is null and x.admin_person is null))
       for update of x;
    if mine is null then
      raise exception 'No such file' using errcode = '22023', hint = f.key;
    end if;
    update public.task_files x set admin_person = target, admin_field = f.id where x.file = mine;
    answer := app.task_file(mine);
  end if;
  if f.kind = 'file' then
    update public.task_files x set dropped = true
     where x.admin_person = target and x.admin_field = f.id and x.file is distinct from mine;
  end if;
  if empty then
    delete from public.admin_answers where person = target and field = f.id;
    return;
  end if;
  insert into public.admin_answers (person, field, value, reason, set_by)
  values (target, f.id, case when jsonb_typeof(answer) = 'string' then to_jsonb(btrim(answer #>> '{}')) else answer end,
          nullif(btrim(coalesce(why, '')), ''), me)
  on conflict (person, field) do update
    set value = excluded.value, reason = excluded.reason, set_by = excluded.set_by;
end;
$$;
