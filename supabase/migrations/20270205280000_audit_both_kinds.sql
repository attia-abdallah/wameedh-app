-- The audit log gives its newest 500 entries. Attendance by hand, certificates and write-offs
-- come by the hundred, so they have 500 of their own: they never push a ban or a power out.
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('and (g.last is null or g.last = l.id)',
     'and (g.last is null or g.last = l.id)
        and (target is not null or l.subject not in (''workshop_attendance'', ''certificates'', ''item_events'')
             or l.id >= coalesce((select min(m.id) from (select b.id from app.audit_log b
                  where b.subject in (''workshop_attendance'', ''certificates'', ''item_events'')
                    and (b.new ->> ''how'') is distinct from ''scan'' order by b.id desc limit 500) m), 0))'),
    ('limit 500)' || ' x', 'limit 1000) x')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
