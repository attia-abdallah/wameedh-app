-- P4.03, P4.09, P4.10: every certificate of the club in one list, one made by hand for
-- something that is no workshop of ours, and what the page that edits a single one opens.

-- A standard certificate can have zones of its own too, so its mark and its rule are zones like
-- the others, and what they keep to themselves (the space inside, following the name down) is
-- written with them.
do $do$
declare
  was text := pg_get_functiondef('app.is_certificate_layout(jsonb)'::regprocedure);
  now_is text := was;
  change record;
begin
  for change in
    select * from (values
      ($a$k not in ('name', 'text', 'qr', 'code', 'image')$a$, $b$k not in ('name', 'text', 'qr', 'code', 'image', 'mark', 'rule')$b$),
      ($a$('h', 8, 900, true)$a$, $b$('h', case when k = 'rule' then 0.5 else 8 end, 900, true), ('inset', 0, 100, false)$b$),
      ($a$or (z ? 'italic' and$a$, $b$or (z ? 'follows' and jsonb_typeof(z -> 'follows') <> 'boolean')
       or (z ? 'italic' and$b$)) v (old, new)
  loop
    if (length(now_is) - length(replace(now_is, change.old, ''))) <> length(change.old) then
      raise exception 'is_certificate_layout is not the one expected: %', change.old;
    end if;
    now_is := replace(now_is, change.old, change.new);
  end loop;
  execute now_is;
end;
$do$;

-- What the certificate editor opens for one person's: the design under it, its own name, line
-- and zones, and the designs it could have instead. The certificates power is enough: whoever
-- fits a name needn't be allowed to change the designs.
-- Errors: 42501, P0002.
create function public.certificate_one(certificate uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  c public.certificates;
  shown public.certificate_designs;
begin
  select * into c from public.certificates x where x.id = certificate_one.certificate;
  if not found then raise exception 'No such certificate' using errcode = 'P0002'; end if;
  if not app.confirms(me, false, c.workshop) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  select d.* into shown from public.certificate_designs d
   where d.id = case when c.layout is not null then c.design
                  else (select u.design from public.workshop_certificate_designs u where u.workshop = c.workshop) end;
  return jsonb_strip_nulls(jsonb_build_object(
    'may_edit', app.confirms(me, true, c.workshop) and c.state <> 'withdrawn',
    'workshop', case when c.workshop is not null then jsonb_build_object('id', c.workshop, 'name', c.about, 'month', to_char(c.month, 'YYYY-MM')) end,
    'design', case when shown.id is not null then app.certificate_design_json(shown) end,
    'certificate', jsonb_build_object('id', c.id, 'code', c.code, 'state', c.state, 'own_layout', c.layout is not null, 'own_line', c.line,
      'now', app.certificate_now(c)),
    -- What it would be with nothing of its own: Reset. One made by hand has only its own words.
    'usual', jsonb_build_object(
      'design', (select u.design from public.workshop_certificate_designs u where u.workshop = c.workshop),
      'line', case c.role when 'attendee' then null when 'special' then c.line else app.certificate_line(c.role, c.about, c.month) end),
    'designs', coalesce((select jsonb_agg(app.certificate_design_json(d) order by lower(d.name), d.id) from public.certificate_designs d), '[]'::jsonb),
    'president', app.certificate_now(c) ->> 'president',
    'fonts', app.certificate_fonts_json()));
end;
$$;
comment on function public.certificate_one(uuid) is 'P4.03, P4.09: one certificate, for the page that edits it alone.';

-- All of them, the latest first: the whole club's for a club-wide power, else those of the
-- workshops the reader has it for.
create function public.all_certificates()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  wide boolean := app.confirms(me, false, null);
  edits boolean := app.confirms(me, true, null);
  mine uuid[];
  edited uuid[];
begin
  if me is null then raise exception 'This needs the certificates power' using errcode = '42501'; end if;
  if not wide then
    select array_agg(w.id) into mine from public.workshops w where app.confirms(me, false, w.id);
    if mine is null then raise exception 'This needs the certificates power' using errcode = '42501'; end if;
  end if;
  -- Asked once a workshop, not once a certificate.
  select coalesce(array_agg(w.id), '{}') into edited from public.workshops w where edits or app.confirms(me, true, w.id);
  return jsonb_build_object(
    'may_create', edits, 'may_withdraw', app.is_app_admin(me),
    'certificates', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', c.id, 'code', c.code, 'person', c.person, 'side', c.side, 'role', c.role, 'state', c.state, 'auto', c.auto,
               'student_id', coalesce(c.student_id, app.student_id(c.person)), 'email', c.email, 'reason', c.reason,
               'own_layout', c.layout is not null, 'own_line', c.line,
               'workshop', c.workshop, 'may_edit', case when c.workshop is null then edits else c.workshop = any (edited) end,
               -- The zones stay behind, there can be hundreds of rows: only which version they are.
               'now', x.now - 'layout' || jsonb_build_object('drawn', md5(x.now ->> 'layout')),
               'changed', nullif(c.state = 'confirmed' and c.given - 'president' is distinct from x.now - 'president', false),
               'made', to_char(c.made_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
               'made_by', (select p.full_name from public.profiles p where p.id = c.made_by),
               'profile_name', (select p.full_name from public.profiles p where p.id = c.person),
               'decided', to_char(c.decided_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
               'decided_by', (select p.full_name from public.profiles p where p.id = c.decided_by)))
             order by c.month desc, c.made_at desc, lower(c.name), c.id)
        from public.certificates c cross join lateral (select app.certificate_now(c) as now) x
       where wide or c.workshop = any (mine)), '[]'::jsonb),
    -- What one can be made for.
    'workshops', case when edits then coalesce((
      select jsonb_agg(jsonb_build_object('id', w.id, 'name', w.name,
               'month', to_char(coalesce(app.last_day(w.id), (now() at time zone 'Africa/Algiers')::date), 'YYYY-MM'),
               'design', (select u.design from public.workshop_certificate_designs u where u.workshop = w.id)) order by app.last_day(w.id) desc nulls last, w.id)
        from public.workshops w where w.published_at is not null), '[]'::jsonb) else '[]'::jsonb end,
    'designs', case when edits then coalesce((
      select jsonb_agg(app.certificate_design_json(d) order by lower(d.name), d.id) from public.certificate_designs d), '[]'::jsonb) else '[]'::jsonb end,
    -- What the preview of a new one is written with, and who signs the standard one.
    'fonts', case when edits then app.certificate_fonts_json() else '[]'::jsonb end,
    'president', (select p.full_name from public.title_holders h
                    join public.titles t on t.id = h.title and t.builtin = 'president'
                    join public.profiles p on p.id = h.person
                   where h.event is null order by h.since desc, p.id limit 1));
end;
$$;
comment on function public.all_certificates() is 'P4.10: every certificate the reader may see, and what a new one can be made from.';

-- One made by hand. For a workshop it joins those to confirm there; for no event, nobody else
-- has a page to confirm it on, so it is given at once. `line` is what it says; a certificate
-- for no event is called by it (`about`), and its role says "special".
create function public.create_certificate(line text, reason text, workshop uuid default null, design uuid default null,
  person uuid default null, name text default null, student_id text default null, email text default null, layout jsonb default null)
returns uuid
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  w public.workshops;
  who public.profiles;
  zones jsonb;
  today date := (now() at time zone 'Africa/Algiers')::date;
  day date;
  made public.certificates;
begin
  if not app.confirms(me, true, null) then
    raise exception 'This needs the certificates power for the whole club' using errcode = '42501';
  end if;
  if create_certificate.workshop is not null then
    select * into w from public.workshops x where x.id = create_certificate.workshop;
    if not found then raise exception 'No such workshop' using errcode = 'P0002'; end if;
  end if;
  if create_certificate.person is not null then
    select * into who from public.profiles p where p.id = create_certificate.person and p.closed_at is null;
    if not found then raise exception 'Nobody is there' using errcode = 'P0002'; end if;
  elsif coalesce(btrim(create_certificate.name), '') = '' then
    raise exception 'Whose certificate' using errcode = '22023';
  end if;
  if coalesce(length(btrim(create_certificate.line)), 0) not between 1 and 300
     or coalesce(length(btrim(create_certificate.reason)), 0) not between 1 and 300 then
    raise exception 'What it is for is needed' using errcode = '22023';
  end if;
  if create_certificate.design is not null then
    select d.layout into zones from public.certificate_designs d where d.id = create_certificate.design;
    if not found then raise exception 'No such design' using errcode = 'P0002'; end if;
    -- The workshop's own design: it follows it, as the others do.
    if exists (select 1 from public.workshop_certificate_designs u where u.workshop = w.id and u.design = create_certificate.design) then
      zones := null;
    end if;
  elsif exists (select 1 from public.workshop_certificate_designs u where u.workshop = w.id) then
    -- The standard page, for one of a workshop that has its own: it has to be written.
    zones := create_certificate.layout;
    if zones is not null and not app.is_certificate_layout(zones) then
      raise exception 'Not a page' using errcode = '22023';
    end if;
  end if;
  day := coalesce(case when w.id is not null then app.last_day(w.id) end, today);
  insert into public.certificates (code, workshop, person, side, role, name, student_id, email, about, month, line, reason,
                                   design, layout, made_by)
  values (app.next_certificate(extract(year from day)::int), w.id, who.id, 'attendee', 'special',
          coalesce(who.full_name, btrim(create_certificate.name)),
          case when who.id is null then nullif(btrim(create_certificate.student_id), '') end,
          case when who.id is null then nullif(btrim(create_certificate.email), '') end,
          coalesce(w.name, btrim(create_certificate.line)), date_trunc('month', day)::date,
          btrim(create_certificate.line), btrim(create_certificate.reason),
          case when zones is not null then create_certificate.design end, zones, me)
  returning * into made;
  if w.id is null then
    update public.certificates c
       set state = 'confirmed', decided_by = me, decided_at = now(), given = app.certificate_now(made) where c.id = made.id;
    if who.id is not null then
      insert into public.inbox_notes (person, kind, data)
      values (who.id, 'certificate', jsonb_build_object('certificate', made.id, 'name', made.about));
    end if;
  end if;
  return made.id;
exception
  when check_violation then raise exception 'Not a certificate' using errcode = '22023';
end;
$$;
comment on function public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb) is 'P4.10: a certificate made by hand, for a workshop or for no event.';

-- The page, fonts and pictures under a certificate, for whoever confirms them too.
create or replace function public.certificate_part(viewer uuid, part text, id uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('file', f.drive_id, 'thumb', f.thumb_drive_id, 'mime', f.mime, 'name', f.name)
    from public.files f
   where certificate_part.viewer is not null
     and (coalesce(app.holds(certificate_part.viewer, 'certificate_designs', false, null), false)
          or coalesce(app.holds(certificate_part.viewer, 'certificate_designs', true, null), false)
          or app.confirms(certificate_part.viewer, false, null)
          or exists (select 1 from public.workshops w where app.confirms(certificate_part.viewer, false, w.id)))
     and f.id = case certificate_part.part
       when 'design' then (select d.file from public.certificate_designs d where d.id = certificate_part.id)
       when 'font' then (select t.file from public.certificate_fonts t where t.id = certificate_part.id)
       when 'image' then (select x.id from public.files x where x.id = certificate_part.id and x.purpose = 'certificate_image') end;
$$;

revoke all on function public.certificate_one(uuid), public.all_certificates(),
  public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb) from public, anon, authenticated, service_role;
grant execute on function public.certificate_one(uuid), public.all_certificates(),
  public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb) to authenticated;
