-- P4.04 and P4.10: one certificate for a whole team (R45, R47). It carries the team's name,
-- belongs to each of its members, and the check page lists them with their student IDs.
-- Also what Create writes for the check page, given with the certificate.

create function app.is_members(members jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select case when jsonb_typeof(members) is distinct from 'array' then false else
    jsonb_array_length(members) between 1 and 30
    and not exists (
      select 1 from jsonb_array_elements(members) m
       where case when jsonb_typeof(m) <> 'object' then true else
         exists (select 1 from jsonb_object_keys(m) k where k not in ('person', 'name', 'student_id'))
         or coalesce(length(btrim(m ->> 'name')), 0) not between 1 and 160
         or (m ? 'person' and coalesce(m ->> 'person', '') !~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$')
         or (m ? 'student_id' and coalesce(m ->> 'student_id', '') !~ '^[0-9]{12}$') end) end;
$$;

alter table public.certificates
  add column members jsonb check (members is null or app.is_members(members)),
  -- The workshop's team it is for, so none is made twice.
  add column team uuid references public.workshop_teams (id) on delete set null,
  add check (members is null or person is null);
create unique index certificates_team on public.certificates (team) where team is not null;
create index certificates_members on public.certificates using gin (members jsonb_path_ops) where members is not null;
comment on column public.certificates.members is 'P4.04: who is in the team it is for; none is one person''s.';

-- Those with an account it belongs to.
create function app.certificate_people(c public.certificates)
returns table (person uuid)
language sql
stable
security definer
set search_path = ''
as $$
  select c.person where c.person is not null
  union
  select p.id from jsonb_array_elements(coalesce(c.members, '[]'::jsonb)) m
    join public.profiles p on p.id = (m ->> 'person')::uuid and p.closed_at is null;
$$;

create function app.has_certificate(viewer uuid, c public.certificates)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select viewer is not null and coalesce(c.person = viewer
    or c.members @> jsonb_build_array(jsonb_build_object('person', viewer)), false);
$$;

-- What was handed in for it: a person's, or for a team only what was one for the team.
create function app.certificate_work(c public.certificates)
returns table (task uuid, n int, item jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  select h.* from app.handed_in(c.workshop, c.person) h where c.members is null
  union all
  select h.* from (select x.person from app.certificate_people(c) x order by x.person limit 1) one
    cross join lateral app.handed_in(c.workshop, one.person) h
    join public.workshop_tasks t on t.id = h.task and app.for_team(t)
   where c.members is not null;
$$;

-- Each member is shown it once.
alter table app.certificates_opened add column person uuid references public.profiles (id) on delete cascade;
update app.certificates_opened o set person = c.person from public.certificates c where c.id = o.certificate;
delete from app.certificates_opened where person is null;
alter table app.certificates_opened drop constraint certificates_opened_pkey, alter column person set not null,
  add primary key (certificate, person);
create index certificates_opened_person on app.certificates_opened (person);

create or replace function public.open_certificate(certificate uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if (select auth.uid()) is null then raise exception 'Signed in only' using errcode = '42501'; end if;
  insert into app.certificates_opened (certificate, person)
  select c.id, (select auth.uid()) from public.certificates c
   where c.id = open_certificate.certificate and app.has_certificate((select auth.uid()), c) and c.state = 'confirmed'
  on conflict do nothing;
end;
$$;

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('app.certificate_now(public.certificates)', $a$'about', c.about, 'month'$a$,
     $b$'members', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('name', btrim(m ->> 'name'),
                 'student_id', coalesce(m ->> 'student_id', app.student_id((m ->> 'person')::uuid)))) order by n)
                 from jsonb_array_elements(c.members) with ordinality x (m, n)),
    'about', c.about, 'month'$b$),
    ('app.certificate_now(public.certificates)', $a$c.role <> 'attendee'$a$, $b$c.role not in ('attendee', 'team')$b$),
    ('public.certificate_one(uuid)', $a$case c.role when 'attendee' then null$a$, $b$case c.role when 'attendee' then null when 'team' then null$b$),
    ('public.my_certificates()', 'on o.certificate = c.id', 'on o.certificate = c.id and o.person = me'),
    ('public.my_certificates()', 'c.person = me', 'app.has_certificate(me, c)'),
    ('public.certificate_to_draw(uuid, uuid)', 'c.person = viewer', 'app.has_certificate(viewer, c)'),
    ('public.check_certificate(text)', $a$'about', c.given ->> 'about'$a$, $b$'members', c.given -> 'members', 'about', c.given ->> 'about'$b$),
    ('app.check_page(public.certificates)', 'app.handed_in(c.workshop, c.person)', 'app.certificate_work(c)'),
    ('public.check_page_setup(uuid, uuid)', 'app.handed_in(c.workshop, c.person)', 'app.certificate_work(c)'),
    ('public.check_page_setup(uuid, uuid)', $a$'person', c.person, 'about'$a$, $b$'person', c.person, 'members', app.certificate_now(c) -> 'members', 'about'$b$),
    ('public.save_certificate_check(uuid, jsonb)', 'app.handed_in(c.workshop, c.person)', 'app.certificate_work(c)'),
    ('public.decide_certificates(uuid[], text)', 'select x.person, ''certificate''', 'select p.person, ''certificate'''),
    ('public.decide_certificates(uuid[], text)', 'from changed x where outcome = ''confirmed'' and x.person is not null',
     'from changed x join public.certificates k on k.id = x.id cross join lateral app.certificate_people(k) p where outcome = ''confirmed'''),
    ('public.send_certificate_again(uuid)', 'if c.person is not null then', 'if true then'),
    ('public.send_certificate_again(uuid)', $a$values (c.person, 'certificate_again', jsonb_strip_nulls(jsonb_build_object('certificate', c.id, 'workshop', c.workshop, 'name', c.about)))$a$,
     $b$select p.person, 'certificate_again', jsonb_strip_nulls(jsonb_build_object('certificate', c.id, 'workshop', c.workshop, 'name', c.about))
      from app.certificate_people(c) p$b$),
    ('public.withdraw_certificate(uuid, text, boolean)', 'if tell and c.person is not null then', 'if tell then'),
    ('public.withdraw_certificate(uuid, text, boolean)', $a$values (c.person, 'certificate_withdrawn', jsonb_strip_nulls(jsonb_build_object('workshop', c.workshop, 'name', c.about)))$a$,
     $b$select p.person, 'certificate_withdrawn', jsonb_strip_nulls(jsonb_build_object('workshop', c.workshop, 'name', c.about))
      from app.certificate_people(c) p$b$)
  ) v (fn, old, new) loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% isn''t as expected: %', f.fn, f.old; end if;
    execute now_is;
  end loop;
end;
$do$;

-- A new one can be for a team, and says what its check page shows: `page` is its text and its files.
do $do$
declare
  was text := pg_get_functiondef('public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb)'::regprocedure);
  now_is text := was;
  change record;
begin
  for change in select * from (values
    ('layout jsonb DEFAULT NULL::jsonb)', 'layout jsonb DEFAULT NULL::jsonb, members jsonb DEFAULT NULL::jsonb, page jsonb DEFAULT NULL::jsonb)'),
    ('made public.certificates;', E'made public.certificates;\n  team jsonb;\n  files jsonb := create_certificate.page -> ''files'';'),
    ('if create_certificate.person is not null then', $b$if create_certificate.members is not null then
    if not app.is_members(create_certificate.members) or create_certificate.person is not null then
      raise exception 'Not a team' using errcode = '22023';
    end if;
    if exists (select 1 from jsonb_array_elements(create_certificate.members) m where m ? 'person'
                 and not exists (select 1 from public.profiles p where p.id = (m ->> 'person')::uuid and p.closed_at is null)) then
      raise exception 'Nobody is there' using errcode = 'P0002';
    end if;
    -- An account's name is the profile's, and its student ID stays there.
    select jsonb_agg(case when p.id is not null then jsonb_build_object('person', p.id, 'name', p.full_name) else x.m - 'person' end order by x.n)
      into team from jsonb_array_elements(create_certificate.members) with ordinality x (m, n)
      left join public.profiles p on p.id = (x.m ->> 'person')::uuid;
  end if;
  if create_certificate.person is not null then$b$),
    ('design, layout, made_by)', 'design, layout, made_by, members)'),
    ('zones, me)', 'zones, me, team)'),
    ('returning * into made;', $b$returning * into made;
  if create_certificate.page is not null then
    if files is not null and exists (select 1 from public.check_page_files f
         where f.file::text in (select x ->> 'file' from jsonb_array_elements(files) x) and f.workshop is null) then
      update public.check_page_files f set workshop = w.id
       where f.workshop is null and f.file::text in (select x ->> 'file' from jsonb_array_elements(files) x);
    end if;
    insert into public.certificate_check_pages (certificate, body, files)
    values (made.id, nullif(btrim(create_certificate.page ->> 'text'), ''), app.check_page_attached(w.id, files, null));
  end if;$b$),
    ($a$if who.id is not null then
      insert into public.inbox_notes (person, kind, data)
      values (who.id, 'certificate', jsonb_build_object('certificate', made.id, 'name', made.about));
    end if;$a$, $b$insert into public.inbox_notes (person, kind, data)
    select p.person, 'certificate', jsonb_build_object('certificate', made.id, 'name', made.about) from app.certificate_people(made) p;$b$)
  ) v (old, new) loop
    if (length(now_is) - length(replace(now_is, change.old, ''))) <> length(change.old) then
      raise exception 'create_certificate is not the one expected: %', change.old;
    end if;
    now_is := replace(now_is, change.old, change.new);
  end loop;
  drop function public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb);
  execute now_is;
end;
$do$;
comment on function public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb, jsonb, jsonb) is
  'P4.10: a certificate made by hand, for a person or a team, for a workshop or for no event.';

-- P4.04, One per team: one for each of the workshop's teams that has none, to confirm like the others.
-- Answers how many. Errors: 42501, P0002.
create function public.add_team_certificates(workshop uuid)
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  w public.workshops;
  ended date;
  t record;
  n int := 0;
begin
  if not coalesce(app.confirms(me, true, add_team_certificates.workshop), false) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  select * into w from public.workshops x where x.id = add_team_certificates.workshop for update;
  if not found then raise exception 'No such workshop' using errcode = 'P0002'; end if;
  ended := coalesce(app.last_day(w.id), (now() at time zone 'Africa/Algiers')::date);
  for t in
    select m.id, coalesce(nullif(btrim(m.name), ''), concat_ws(', ', 'Team ' || (app.team_words(m.id) ->> 'n'), app.team_words(m.id) ->> 'grp')) as name,
           jsonb_agg(jsonb_build_object('person', p.id, 'name', p.full_name) order by lower(p.full_name), p.id) as people
      from public.workshop_teams m
      join public.workshop_places l on l.team = m.id
      join public.workshop_applications a on a.id = l.application and a.status = 'accepted'
      join public.profiles p on p.id = a.person and p.closed_at is null
     where m.workshop = w.id and not exists (select 1 from public.certificates c where c.team = m.id)
     group by m.id order by m.position, m.id
  loop
    insert into public.certificates (code, workshop, side, role, name, about, month, made_by, members, team)
    values (app.next_certificate(extract(year from ended)::int), w.id, 'attendee', 'team', t.name, w.name,
            date_trunc('month', ended)::date, me, t.people, t.id);
    n := n + 1;
  end loop;
  return n;
end;
$$;
comment on function public.add_team_certificates(uuid) is 'P4.04: one certificate for each team that has none yet.';

-- The list says whether there are teams to make some for.
do $do$
declare
  was text := pg_get_functiondef('public.workshop_certificates(uuid)'::regprocedure);
  old text := $a$'may_withdraw', app.is_app_admin(me),$a$;
  now_is text := replace(was, old, old || $b$
    'teams', (select count(*) from public.workshop_teams m where m.workshop = w.id
                and not exists (select 1 from public.certificates c where c.team = m.id)
                and exists (select 1 from public.workshop_places l join public.workshop_applications a on a.id = l.application
                             where l.team = m.id and a.status = 'accepted')),$b$);
begin
  if now_is = was then raise exception 'workshop_certificates isn''t as expected'; end if;
  execute now_is;
end;
$do$;

revoke all on function app.is_members(jsonb), app.certificate_people(public.certificates), app.has_certificate(uuid, public.certificates),
  app.certificate_work(public.certificates) from public, anon, authenticated, service_role;
revoke all on function public.add_team_certificates(uuid),
  public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb, jsonb, jsonb) from public, anon, authenticated, service_role;
grant execute on function public.add_team_certificates(uuid),
  public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb, jsonb, jsonb) to authenticated;
