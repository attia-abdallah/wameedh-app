-- P0.41 "Who sees the answer: Everyone" was kept and read by nothing: the public profile
-- (P0.45) now shows those answers, under Contact, and leaves the level out when it is for
-- admins. Photo, username and phone have their own places there; the group isn't drawn.
do $do$
declare
  k record;
  was text;
begin
  for k in select * from (values
      ('public.public_profile(uuid)', 'where a.person = p.id and q.key = ''level''),',
       'where a.person = p.id and q.key = ''level'' and q.active and q.seen_by = ''everyone''),
    ''answers'', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        ''key'', q.key, ''kind'', q.kind, ''label'', q.label, ''options'', q.options, ''value'', a.value)) order by q.position)
      from public.profile_answers a join public.profile_questions q on q.id = a.question
      where a.person = p.id and q.active and q.seen_by = ''everyone''
        and q.kind not in (''photo'', ''username'', ''phone'') and q.key not in (''level'', ''group'')), ''[]''::jsonb),'),
      ('public.task_file_opens(uuid,uuid)', 'or app.holds(task_file_opens.viewer, ''people'', false, null)' || E'\n',
       'or app.holds(task_file_opens.viewer, ''people'', false, null)
                               or exists (select 1 from public.profile_questions q join public.profiles o on o.id = x.answer_person
                                           where q.id = x.answer_question and q.active and q.seen_by = ''everyone'' and o.closed_at is null
                                             and task_file_opens.viewer is not null)' || E'\n')) v (f, a, b)
  loop
    was := replace(pg_get_functiondef(k.f::regprocedure), E'\r', '');
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception '% has changed', k.f; end if;
    execute replace(was, k.a, k.b);
  end loop;
end;
$do$;
comment on function public.public_profile(uuid) is 'P0.45: someone''s public profile, for everyone signed in, with the answers everyone may see.';
