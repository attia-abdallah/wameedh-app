-- P1.12, P2.13: the Instructors part of a draft opens the workshop's team. Whoever was sent
-- that part's ticket names people there too, as a ticket lets them fill any other part
-- (abdallah, 23 Dec); giving powers and choosing the lead stay with who may give them.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.workshop_team(uuid)', 'if me is null or not (app.helps_run(me, w.id)) then',
     'if me is null or not (app.helps_run(me, w.id) or app.ticket_gives(me, ''instructors'', w.id)) then'),
    ('public.workshop_team(uuid)', '''may_edit'', app.edits_workshop(me, w.id)',
     '''may_edit'', app.edits_part(me, ''instructors'', w.id)'),
    ('public.save_team_member(uuid, uuid, text, uuid[], uuid[], boolean, jsonb)', 'app.edits_workshop(me, w.id)',
     'app.edits_part(me, ''instructors'', w.id)'),
    ('public.remove_team_member(uuid, uuid)', 'app.edits_workshop(me, remove_team_member.workshop)',
     'app.edits_part(me, ''instructors'', remove_team_member.workshop)')) v (fn, line, new_line)
  loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.line, f.new_line);
    if now_is = was then
      raise exception '% has changed', f.fn;
    end if;
    execute now_is;
  end loop;
end;
$do$;
