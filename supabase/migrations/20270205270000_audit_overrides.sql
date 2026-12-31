-- Vision 17.4: attendance written by hand, what is decided on certificates, and components
-- written off are in the audit log. The first two were kept and the page never gave them; its
-- filters for the three found nothing.

create trigger item_events_audit after insert on public.item_events
  for each row when (new.kind = 'written_off') execute function app.audit();

do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('''person'', (select p.full_name from public.profiles p where p.id = l.person),',
     '''person'', case when coalesce(g.n, 0) <= 1 then coalesce((select p.full_name from public.profiles p where p.id = l.person),
                    case when l.subject = ''certificates'' then coalesce(l.new, l.old) ->> ''name'' end) end,
        -- What was done to several people in one go is one line.
        ''count'', case when l.subject = ''item_events'' then (l.new ->> ''n'')::int when g.n > 1 then g.n end,
        ''place'', case l.subject
                   when ''certificates'' then coalesce(l.new, l.old) ->> ''about''
                   when ''workshop_attendance'' then (select w.name from public.workshops w where w.id = (coalesce(l.new, l.old) ->> ''workshop'')::uuid)
                   when ''item_events'' then (select i.name from public.items i where i.id = (l.new ->> ''item'')::uuid) end,
        ''session'', case when l.subject = ''workshop_attendance'' then
                     (select s.position from public.workshop_sessions s where s.id = l.row_id::uuid) end,
        ''was'', case when g.n > 1 then null when l.subject = ''workshop_attendance'' then l.old ->> ''status''
                    when k.kind = ''certificate_changed'' then nullif(l.old ->> ''name'', l.new ->> ''name'') end,
        ''now'', case when g.n > 1 then null when l.subject = ''workshop_attendance'' then l.new ->> ''status''
                    when k.kind = ''certificate_changed'' then nullif(l.new ->> ''name'', l.old ->> ''name'') end,'),
    ('when l.subject = ''stars'' then coalesce(l.new, l.old) ->> ''reason'' end,',
     'when l.subject = ''stars'' then coalesce(l.new, l.old) ->> ''reason''
                       when l.subject = ''workshop_attendance'' or k.kind in (''certificate_added'', ''certificate_withdrawn'') then l.new ->> ''reason''
                       when l.subject = ''item_events'' then l.new ->> ''note'' end,'),
    ('when l.subject = ''recap_edits'' then ''recap_edited''',
     'when l.subject = ''recap_edits'' then ''recap_edited''
        -- Not the QR at the door: that is no override.
        when l.subject = ''workshop_attendance'' and l.action = ''delete'' then ''checkin_undone''
        when l.subject = ''workshop_attendance'' and l.new ->> ''how'' = ''scan'' then null
        when l.subject = ''workshop_attendance'' then ''marked_'' || (l.new ->> ''status'')
        when l.subject = ''certificates'' and l.action = ''insert'' then ''certificate_added''
        when l.subject = ''certificates'' and l.new ->> ''state'' = ''confirmed'' and l.old ->> ''state'' <> ''confirmed'' then ''certificate_confirmed''
        when l.subject = ''certificates'' and l.new ->> ''state'' = ''withdrawn'' and l.old ->> ''state'' <> ''withdrawn'' then ''certificate_withdrawn''
        when l.subject = ''certificates'' and l.action = ''update'' and l.actor is not null
             and (l.old -> ''name'', l.old -> ''line'', l.old -> ''design'', l.old -> ''layout'')
                 is distinct from (l.new -> ''name'', l.new -> ''line'', l.new -> ''design'', l.new -> ''layout'') then ''certificate_changed''
        when l.subject = ''item_events'' then ''written_off'''),
    ('end as kind) k' || E'\n',
     'end as kind) k
      left join lateral (select count(*)::int as n, max(b.id) as last from app.audit_log b
         where target is null and l.subject in (''workshop_attendance'', ''certificates'') and k.kind <> ''certificate_changed''
           and b.at = l.at and b.actor is not distinct from l.actor and b.subject = l.subject and b.action = l.action
           and case when l.subject = ''certificates'' then b.new ->> ''about'' is not distinct from l.new ->> ''about''
                     and b.new ->> ''state'' is not distinct from l.new ->> ''state''
                    else b.row_id = l.row_id and b.new ->> ''status'' is not distinct from l.new ->> ''status''
                     and b.new ->> ''how'' is not distinct from l.new ->> ''how'' end) g on true' || E'\n'),
    ('where k.kind is not null and (target is null or l.person = target)',
     'where k.kind is not null and (target is null or l.person = target) and (g.last is null or g.last = l.id)')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;

-- A workshop's Activity (P2.17) says "decisions, attendance, team and certificates" when it is
-- empty, and had only the first three.
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('public.workshop_activity(uuid,timestamptz)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('when l.subject = ''workshop_certificate_designs'' then ''design''',
     'when l.subject = ''workshop_certificate_designs'' then ''design''
          when l.subject = ''certificates'' and l.action = ''insert'' then ''certificate_added''
          when l.subject = ''certificates'' and l.new ->> ''state'' = ''confirmed'' and l.old ->> ''state'' <> ''confirmed'' then ''certificate_confirmed''
          when l.subject = ''certificates'' and l.new ->> ''state'' = ''withdrawn'' and l.old ->> ''state'' <> ''withdrawn'' then ''certificate_withdrawn'''),
    -- Somebody without an account has a certificate too.
    ('count(distinct t.person) as people',
     'count(distinct coalesce(t.person::text, case when t.kind like ''certificate%'' then t.v ->> ''id'' end)) as people'),
    ('''person'', case when p.people = 1 then (select a.full_name from public.profiles a where a.id = p.person) end,',
     '''person'', case when p.people = 1 then coalesce((select a.full_name from public.profiles a where a.id = p.person),
                    case when p.kind like ''certificate%'' then p.v ->> ''name'' end) end,')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'workshop_activity has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
