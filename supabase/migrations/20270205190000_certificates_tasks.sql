-- P4.02 (Figma 106:774): beside the sessions, the tasks that count for the certificate and who
-- signed each person off. The learning space keeps both since 20270124090000.

do $do$
declare
  was text := pg_get_functiondef('public.workshop_certificates(uuid)'::regprocedure);
  top text := $a$'may_withdraw', app.is_app_admin(me),$a$;
  each_one text := $a$'attendance', case when c.person is not null then ($a$;
  now_is text := replace(replace(was, top, top || $b$
    'tasks', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', t.id, 'title', t.title, 'number', app.task_number(t))) order by t.position, t.id)
                from public.workshop_tasks t where t.workshop = w.id and t.counts),
    'signs', nullif(exists (select 1 from public.workshop_teams m where m.workshop = w.id and m.mentor is not null)
                    or exists (select 1 from public.workshop_sign_offs o where o.workshop = w.id), false),$b$),
    each_one, $b$'tasks', case when c.person is not null and c.side = 'attendee' then (
                 select jsonb_object_agg(k.task, jsonb_strip_nulls(jsonb_build_object('state', k.state,
                          'team', case when t.scope = 'teams' then (select m.name from public.workshop_teams m where m.id = k.team) end)))
                   from app.task_standing(w.id, null, c.person) k join public.workshop_tasks t on t.id = k.task and t.counts) end,
               'signed', case when c.side = 'attendee' then (
                 select jsonb_strip_nulls(jsonb_build_object('by', (select p.full_name from public.profiles p where p.id = o.by),
                          'mentor', nullif(exists (select 1 from public.workshop_teams m where m.workshop = w.id and m.mentor = o.by), false)))
                   from public.workshop_sign_offs o where o.workshop = w.id and o.person = c.person) end,
               $b$ || each_one);
begin
  if now_is not like '%''signs'', %' or now_is not like '%''signed'', %' then
    raise exception 'workshop_certificates isn''t as expected';
  end if;
  execute now_is;
end;
$do$;
