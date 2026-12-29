-- P4.02 to P4.06, P4.09: the certificates (vision 9; R42 to R46, R52).
--
-- * Made by themselves when a workshop's last session is over, for everyone accepted or let in
--   at the door and for everyone with a part in running it. Nobody sees theirs until someone
--   with the "certificates" power confirms it. No rule decides who gets one: the page shows
--   what each person did and the person with the power decides.
-- * Confirming keeps a copy of what the person was given (`given`). A fix made after that is
--   theirs only once it is sent again.
-- * Withdrawing one is the app admin's alone; its check page then says so.
-- * Certificates are in English (R52). `line` is what one says under the name; null is what its
--   design says for an attendee, and what they did for whoever ran the workshop.
create table app.certificate_numbers (
  year int primary key,
  last int not null
);
comment on table app.certificate_numbers is 'The last certificate number given each year.';
alter table app.certificate_numbers enable row level security;
revoke all on app.certificate_numbers from public, anon, authenticated;

create table public.certificates (
  id uuid primary key default app.uuid_v7(),
  -- Printed under the QR: W-2026-0142.
  code text not null unique,
  -- A certificate outlives its workshop and its person's account.
  workshop uuid references public.workshops (id) on delete set null,
  person uuid references public.profiles (id) on delete set null,
  side text not null check (side in ('attendee', 'organiser')),
  -- attendee, instructor, teacher, mentor, organiser, volunteer, speaker, or their own words.
  role text not null check (length(btrim(role)) between 1 and 60),
  -- Made by the app, not added by hand: one a person and side.
  auto boolean not null default false,
  name text not null check (length(btrim(name)) between 1 and 160),
  -- For someone without an account; from the profile otherwise.
  student_id text check (student_id ~ '^[0-9]{12}$'),
  email text check (length(email) <= 254 and email ~ '^[^@[:space:]]+@[^@[:space:]]+\.[^@[:space:]]+$'),
  about text not null,
  month date not null,
  line text check (length(btrim(line)) between 1 and 300),
  -- Its own zones, and the design they are on (null: the standard one). Without zones of its
  -- own it follows the workshop's design.
  design uuid references public.certificate_designs (id) on delete set null,
  layout jsonb check (layout is null or app.is_certificate_layout(layout)),
  state text not null default 'to_confirm' check (state in ('to_confirm', 'held', 'confirmed', 'withdrawn')),
  given jsonb,
  reason text check (length(reason) <= 300),
  made_by uuid references public.profiles (id) on delete set null,
  made_at timestamptz not null default now(),
  decided_by uuid references public.profiles (id) on delete set null,
  decided_at timestamptz,
  -- The corrected version was given then.
  again_at timestamptz,
  updated_at timestamptz not null default now(),
  check (design is null or layout is not null)
);
create unique index certificates_once on public.certificates (workshop, person, side) where auto;
create index certificates_workshop on public.certificates (workshop);
create index certificates_person on public.certificates (person);
create index certificates_design on public.certificates (design);
create index certificates_made_by on public.certificates (made_by);
create index certificates_decided_by on public.certificates (decided_by);
comment on table public.certificates is 'P4.02: every certificate, hidden from its person until confirmed; read and written by the functions only.';
alter table public.certificates enable row level security;
revoke all on public.certificates from public, anon, authenticated, service_role;
create trigger certificates_touch before update on public.certificates
  for each row execute function app.touch_updated_at();
-- Those the app makes are not somebody's doing: the log starts when a person decides.
create trigger certificates_audit after update or delete on public.certificates
  for each row execute function app.audit();
create trigger certificates_audit_added after insert on public.certificates
  for each row when (not new.auto) execute function app.audit();

create function app.next_certificate(y int)
returns text
language sql
volatile
security definer
set search_path = ''
as $$
  insert into app.certificate_numbers as n (year, last) values (y, 1)
  on conflict (year) do update set last = n.last + 1
  returning 'W-' || year || '-' || lpad(last::text, greatest(4, length(last::text)), '0');
$$;
revoke all on function app.next_certificate(int) from public, anon, authenticated;

-- What one says under the name when nobody wrote it.
create function app.certificate_line(role text, about text, month date)
returns text
language sql
immutable
set search_path = ''
as $$
  select case role
      when 'attendee' then 'took part in ' || about
      when 'instructor' then 'taught ' || about
      when 'teacher' then 'taught ' || about
      when 'mentor' then 'mentored a team in ' || about
      when 'organiser' then 'helped organise ' || about
      when 'volunteer' then 'volunteered at ' || about
      when 'speaker' then 'gave a talk at ' || about
      else 'helped run ' || about end
    || ', ' || (array['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September',
                      'October', 'November', 'December'])[extract(month from month)::int]
    || ' ' || extract(year from month)::int;
$$;
revoke all on function app.certificate_line(text, text, date) from public, anon, authenticated;

create function app.student_id(person uuid)
returns text
language sql
stable
security definer
set search_path = ''
as $$
  select nullif(btrim(a.value #>> '{}'), '')
    from public.profile_answers a join public.profile_questions q on q.id = a.question
   where a.person = student_id.person and q.key = 'student_id';
$$;
revoke all on function app.student_id(uuid) from public, anon, authenticated;

-- Certificates for everyone of a workshop whose last session is over; again, only for those
-- who came since. One still to confirm goes away with the person's place in the workshop.
create function app.make_certificates(w uuid)
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  place public.workshops;
  ended date := app.last_day(w);
  done boolean;
  x record;
  made int := 0;
begin
  select * into place from public.workshops s where s.id = make_certificates.w and s.published_at is not null for update;
  if not found or ended is null then return 0; end if;
  -- Over at the hour the last session ends, not the day after.
  select ended < (now() at time zone 'Africa/Algiers')::date
      or (ended = (now() at time zone 'Africa/Algiers')::date and coalesce(max(s.ends), '23:59') <= (now() at time zone 'Africa/Algiers')::time)
    into done
    from public.workshop_sessions s where s.workshop = place.id and coalesce(s.ends_day, s.day) = ended;
  if not coalesce(done, false) then return 0; end if;

  create temporary table if not exists certificate_people (person uuid, side text, role text, name text) on commit drop;
  truncate pg_temp.certificate_people;
  insert into pg_temp.certificate_people
    select p.id, 'attendee', 'attendee', p.full_name
      from public.profiles p
     where p.closed_at is null
       and (exists (select 1 from public.workshop_applications a where a.workshop = place.id and a.person = p.id and a.status = 'accepted')
            or exists (select 1 from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
                        where s.workshop = place.id and t.person = p.id and t.status = 'present' and t.let_in))
    union all
    select p.id, 'organiser', coalesce(m.role, case when m.lead then 'organiser' else 'mentor' end), p.full_name
      from public.profiles p
      left join public.workshop_team m on m.workshop = place.id and m.person = p.id
     where p.closed_at is null
       and (m.role is not null or m.lead
            or exists (select 1 from public.workshop_teams t where t.workshop = place.id and t.mentor = p.id));

  delete from public.certificates c
   where c.workshop = place.id and c.auto and c.state = 'to_confirm'
     and not exists (select 1 from pg_temp.certificate_people y where y.person = c.person and y.side = c.side);
  -- What nobody confirmed yet follows what the workshop is called and what they are in it.
  update public.certificates c
     set about = place.name, month = date_trunc('month', ended)::date, role = y.role
    from pg_temp.certificate_people y
   where c.workshop = place.id and c.auto and c.state = 'to_confirm' and y.person = c.person and y.side = c.side
     and (c.about, c.month, c.role) is distinct from (place.name, date_trunc('month', ended)::date, y.role);
  for x in
    select y.* from pg_temp.certificate_people y
     where not exists (select 1 from public.certificates c
                        where c.workshop = place.id and c.auto and c.person = y.person and c.side = y.side)
     order by y.side, lower(y.name), y.person
  loop
    insert into public.certificates (code, workshop, person, side, role, auto, name, about, month)
    values (app.next_certificate(extract(year from ended)::int), place.id, x.person, x.side, x.role, true,
            x.name, place.name, date_trunc('month', ended)::date);
    made := made + 1;
  end loop;
  return made;
end;
$$;
revoke all on function app.make_certificates(uuid) from public, anon, authenticated;

create function app.make_due_certificates()
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  w uuid;
begin
  -- A fortnight: whoever was accepted or marked late still gets one without anyone asking.
  for w in select x.id from public.workshops x
            where x.published_at is not null
              and app.last_day(x.id) between (now() at time zone 'Africa/Algiers')::date - 14 and (now() at time zone 'Africa/Algiers')::date
  loop
    perform app.make_certificates(w);
  end loop;
end;
$$;
revoke all on function app.make_due_certificates() from public, anon, authenticated;
select cron.schedule('certificates', '10 * * * *', 'select app.make_due_certificates()');

-- What a certificate shows now: what the person has once confirmed is `given`, the same thing kept.
create function app.certificate_now(c public.certificates)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'name', c.name,
    'line', coalesce(c.line, case when c.role <> 'attendee' then app.certificate_line(c.role, c.about, c.month) end),
    'about', c.about, 'month', to_char(c.month, 'YYYY-MM'), 'role', c.role,
    'design', case when c.layout is not null then c.design
      else (select u.design from public.workshop_certificate_designs u where u.workshop = c.workshop) end,
    'layout', coalesce(c.layout, (select d.layout from public.workshop_certificate_designs u
                                    join public.certificate_designs d on d.id = u.design where u.workshop = c.workshop)),
    'president', (select p.full_name from public.title_holders h
                    join public.titles t on t.id = h.title and t.builtin = 'president'
                    join public.profiles p on p.id = h.person
                   where h.event is null order by h.since desc, p.id limit 1)));
$$;
revoke all on function app.certificate_now(public.certificates) from public, anon, authenticated;

create function app.confirms(person uuid, edit boolean, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select confirms.person is not null and (coalesce(app.holds(confirms.person, 'certificates', true, confirms.w), false)
    or (not confirms.edit and coalesce(app.holds(confirms.person, 'certificates', false, confirms.w), false)));
$$;
revoke all on function app.confirms(uuid, boolean, uuid) from public, anon, authenticated;

-- The certificates of a workshop, with what each person did there.
-- Errors: 42501 (without the certificates power), P0002.
create function public.workshop_certificates(workshop uuid)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  w public.workshops;
begin
  select * into w from public.workshops x where x.id = workshop_certificates.workshop;
  if not found then raise exception 'No such workshop' using errcode = 'P0002'; end if;
  if not app.confirms(me, false, w.id) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  perform app.make_certificates(w.id);
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'may_edit', app.confirms(me, true, w.id), 'may_withdraw', app.is_app_admin(me),
    'ends', app.last_day(w.id),
    'made', (select to_char(min(c.made_at) at time zone 'Africa/Algiers', 'YYYY-MM-DD') from public.certificates c where c.workshop = w.id and c.auto),
    'sessions', coalesce((select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', s.id, 'title', s.title, 'day', s.day)) order by s.position)
                            from public.workshop_sessions s where s.workshop = w.id), '[]'::jsonb),
    'certificates', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
               'id', c.id, 'code', c.code, 'person', c.person, 'side', c.side, 'role', c.role, 'state', c.state, 'auto', c.auto,
               'student_id', coalesce(c.student_id, app.student_id(c.person)), 'email', c.email, 'reason', c.reason,
               'own_layout', c.layout is not null, 'own_line', c.line,
               'now', app.certificate_now(c),
               -- They still have the version before.
               'changed', nullif(c.state = 'confirmed' and c.given - 'president' is distinct from app.certificate_now(c) - 'president', false),
               'made', to_char(c.made_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
               'made_by', (select p.full_name from public.profiles p where p.id = c.made_by),
               'profile_name', (select p.full_name from public.profiles p where p.id = c.person),
               'decided', to_char(c.decided_at at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI'),
               'decided_by', (select p.full_name from public.profiles p where p.id = c.decided_by),
               'attendance', case when c.person is not null then (
                 select jsonb_object_agg(t.session, jsonb_strip_nulls(jsonb_build_object('status', t.status, 'reason', t.reason,
                          'time', to_char(t.at at time zone 'Africa/Algiers', 'HH24:MI'))))
                   from public.workshop_attendance t join public.workshop_sessions s on s.id = t.session
                  where s.workshop = w.id and t.person = c.person) end))
             order by lower(c.name), c.id)
        from public.certificates c where c.workshop = w.id), '[]'::jsonb)));
end;
$$;
comment on function public.workshop_certificates(uuid) is 'P4.02, P4.04: a workshop''s certificates and what each person did; makes those due.';

-- Confirms, holds, or puts back among those to confirm. All or none. Answers how many changed.
create function public.decide_certificates(certificates uuid[], outcome text)
returns int
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  n int;
begin
  if outcome not in ('confirmed', 'held', 'to_confirm') or cardinality(certificates) not between 1 and 500 then
    raise exception 'Not a decision' using errcode = '22023';
  end if;
  perform 1 from public.certificates c where c.id = any (certificates) order by c.id for update;
  if (select count(*) from public.certificates c where c.id = any (certificates)) <> (select count(distinct x) from unnest(certificates) x) then
    raise exception 'No such certificate' using errcode = 'P0002';
  end if;
  if exists (select 1 from public.certificates c where c.id = any (certificates) and not app.confirms(me, true, c.workshop)) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  -- One given is only ever withdrawn.
  if outcome <> 'confirmed' and exists (select 1 from public.certificates c where c.id = any (certificates) and c.state in ('confirmed', 'withdrawn')) then
    raise exception 'Already given' using errcode = '23505';
  end if;
  with changed as (
    update public.certificates c
       set state = outcome, decided_by = me, decided_at = now(),
           given = case when outcome = 'confirmed' then app.certificate_now(c) end
     where c.id = any (certificates) and c.state in ('to_confirm', 'held') and c.state <> outcome
    returning c.id, c.person, c.workshop, c.about
  ), told as (
    insert into public.inbox_notes (person, kind, data)
    select x.person, 'certificate', jsonb_strip_nulls(jsonb_build_object('certificate', x.id, 'workshop', x.workshop, 'name', x.about))
      from changed x where outcome = 'confirmed' and x.person is not null
    returning 1
  )
  select count(*) into n from changed;
  return n;
end;
$$;
comment on function public.decide_certificates(uuid[], text) is 'P4.02: confirms or holds certificates; those confirmed reach their people.';

-- Its name, its line and its zones. Null zones: those of the workshop's design.
create function public.save_certificate(certificate uuid, name text, line text default null, design uuid default null, layout jsonb default null)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  c public.certificates;
begin
  select * into c from public.certificates x where x.id = save_certificate.certificate for update;
  if not found then raise exception 'No such certificate' using errcode = 'P0002'; end if;
  if not app.confirms(me, true, c.workshop) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  if c.state = 'withdrawn' then raise exception 'It was withdrawn' using errcode = '23505'; end if;
  if coalesce(length(btrim(save_certificate.name)), 0) not between 1 and 160 or length(btrim(save_certificate.line)) > 300
     or (save_certificate.layout is not null and not app.is_certificate_layout(save_certificate.layout))
     or (save_certificate.design is not null and (save_certificate.layout is null
         or not exists (select 1 from public.certificate_designs d where d.id = save_certificate.design))) then
    raise exception 'Not a certificate' using errcode = '22023';
  end if;
  update public.certificates x
     set name = btrim(save_certificate.name), line = nullif(btrim(save_certificate.line), ''),
         design = save_certificate.design, layout = save_certificate.layout
   where x.id = c.id;
end;
$$;
comment on function public.save_certificate(uuid, text, text, uuid, jsonb) is 'P4.03, P4.09: one certificate''s name, line and zones.';

-- After a fix, the person's becomes the new version.
create function public.send_certificate_again(certificate uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  c public.certificates;
begin
  select * into c from public.certificates x where x.id = send_certificate_again.certificate for update;
  if not found or c.state <> 'confirmed' then raise exception 'No such certificate' using errcode = 'P0002'; end if;
  if not app.confirms(me, true, c.workshop) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  -- Pressed twice, it is told once.
  if c.given = app.certificate_now(c) then return; end if;
  update public.certificates x set given = app.certificate_now(x), again_at = now() where x.id = c.id;
  if c.person is not null then
    insert into public.inbox_notes (person, kind, data)
    values (c.person, 'certificate_again', jsonb_strip_nulls(jsonb_build_object('certificate', c.id, 'workshop', c.workshop, 'name', c.about)));
  end if;
end;
$$;
comment on function public.send_certificate_again(uuid) is 'P4.02: gives the person the corrected version.';

create function public.withdraw_certificate(certificate uuid, reason text, tell boolean default false)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  c public.certificates;
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Only the app admin withdraws a certificate' using errcode = '42501';
  end if;
  select * into c from public.certificates x where x.id = withdraw_certificate.certificate for update;
  if not found or c.state <> 'confirmed' then raise exception 'No such certificate' using errcode = 'P0002'; end if;
  if coalesce(length(btrim(withdraw_certificate.reason)), 0) not between 1 and 300 then
    raise exception 'A reason is needed' using errcode = '22023';
  end if;
  update public.certificates x
     set state = 'withdrawn', reason = btrim(withdraw_certificate.reason), decided_by = me, decided_at = now()
   where x.id = c.id;
  if tell and c.person is not null then
    insert into public.inbox_notes (person, kind, data)
    values (c.person, 'certificate_withdrawn', jsonb_strip_nulls(jsonb_build_object('workshop', c.workshop, 'name', c.about)));
  end if;
end;
$$;
comment on function public.withdraw_certificate(uuid, text, boolean) is 'P4.02: takes a certificate back; the app admin''s alone.';

-- One added by hand, for someone with or without an account. The reason is for the log.
create function public.add_certificate(workshop uuid, role text, line text, reason text,
  person uuid default null, name text default null, student_id text default null, email text default null)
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
  ended date;
  made uuid;
begin
  select * into w from public.workshops x where x.id = add_certificate.workshop;
  if not found then raise exception 'No such workshop' using errcode = 'P0002'; end if;
  if not app.confirms(me, true, w.id) then
    raise exception 'This needs the certificates power' using errcode = '42501';
  end if;
  if add_certificate.person is not null then
    select * into who from public.profiles p where p.id = add_certificate.person and p.closed_at is null;
    if not found then raise exception 'Nobody is there' using errcode = 'P0002'; end if;
  elsif coalesce(btrim(add_certificate.name), '') = '' then
    raise exception 'Whose certificate' using errcode = '22023';
  end if;
  if coalesce(btrim(add_certificate.role), '') = '' or coalesce(length(btrim(add_certificate.reason)), 0) not between 1 and 300 then
    raise exception 'What they did is needed' using errcode = '22023';
  end if;
  ended := coalesce(app.last_day(w.id), (now() at time zone 'Africa/Algiers')::date);
  insert into public.certificates (code, workshop, person, side, role, name, student_id, email, about, month, line, reason, made_by)
  values (app.next_certificate(extract(year from ended)::int), w.id, who.id,
          case when btrim(add_certificate.role) = 'attendee' then 'attendee' else 'organiser' end, btrim(add_certificate.role),
          coalesce(who.full_name, btrim(add_certificate.name)),
          case when who.id is null then nullif(btrim(add_certificate.student_id), '') end,
          case when who.id is null then nullif(btrim(add_certificate.email), '') end,
          w.name, date_trunc('month', ended)::date, nullif(btrim(add_certificate.line), ''), btrim(add_certificate.reason), me)
  returning id into made;
  return made;
exception
  when check_violation then raise exception 'Not a certificate' using errcode = '22023';
end;
$$;
comment on function public.add_certificate(uuid, text, text, text, uuid, text, text, text) is 'P4.02: a certificate added by hand.';

-- Mine, as they were given to me.
create function public.my_certificates()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then raise exception 'Signed in only' using errcode = '42501'; end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'id', c.id, 'code', c.code, 'workshop', c.workshop, 'now', c.given,
             'on', to_char(c.decided_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
             'updated', to_char(c.again_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')))
           order by c.month desc, c.decided_at desc, c.id)
      from public.certificates c where c.person = me and c.state = 'confirmed'), '[]'::jsonb);
end;
$$;
comment on function public.my_certificates() is 'P4.06: my confirmed certificates.';

-- The check page (P4.07), for anyone: by the id its QR opens or the code typed. One not
-- confirmed doesn't exist for them. Never an email or a phone (vision 9.6).
create function public.check_certificate(which text)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select case when c.state = 'withdrawn' then jsonb_build_object('code', c.code, 'withdrawn', true)
    else jsonb_strip_nulls(jsonb_build_object('code', c.code, 'id', c.id, 'name', c.given ->> 'name',
      'student_id', coalesce(c.student_id, app.student_id(c.person)),
      'about', c.given ->> 'about', 'month', c.given ->> 'month', 'line', c.given ->> 'line', 'role', c.role,
      -- On the club's own page the check page can draw it; another design is a file of the club's.
      'president', c.given ->> 'president', 'plain', c.given ->> 'design' is null and c.given ->> 'layout' is null)) end
    from public.certificates c
   where c.state in ('confirmed', 'withdrawn')
     and (c.id::text = lower(btrim(which)) or c.code = upper(btrim(which)));
$$;
comment on function public.check_certificate(text) is 'P4.07: whether a certificate is from Wameedh, and whose it is.';

-- The server's: what it draws. The person's own is what they were given.
create function public.certificate_to_draw(viewer uuid, certificate uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object('id', c.id, 'code', c.code, 'shown', x.shown,
      'page', (select jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'fitted', d.fitted, 'paper', d.paper)
                 from public.certificate_designs d join public.files f on f.id = d.file where d.id::text = x.shown ->> 'design'),
      'fonts', coalesce((select jsonb_agg(jsonb_build_object('id', t.id, 'file', f.drive_id))
                 from public.certificate_fonts t join public.files f on f.id = t.file
                -- Every style of a family it names: bold and italic are files of their own.
                where t.family in (select o.family from public.certificate_fonts o
                                    where o.id::text in (select y #>> '{}' from jsonb_path_query(x.shown, '$.layout.zones[*].**.font') y))), '[]'::jsonb),
      'images', coalesce((select jsonb_agg(jsonb_build_object('id', f.id, 'file', f.drive_id, 'mime', f.mime))
                 from public.files f where f.purpose = 'certificate_image'
                  and f.id::text in (select y #>> '{}' from jsonb_path_query(x.shown, '$.layout.zones[*].file') y)), '[]'::jsonb))
    from public.certificates c
    cross join lateral (select case when app.confirms(viewer, false, c.workshop) then app.certificate_now(c) else c.given end as shown) x
   where c.id = certificate_to_draw.certificate and viewer is not null
     and (app.confirms(viewer, false, c.workshop) or (c.person = viewer and c.state = 'confirmed'));
$$;
comment on function public.certificate_to_draw(uuid, uuid) is 'P4.02, P4.06: what a certificate''s PDF is drawn from; the server asks.';

revoke all on function public.workshop_certificates(uuid), public.decide_certificates(uuid[], text),
  public.save_certificate(uuid, text, text, uuid, jsonb), public.send_certificate_again(uuid), public.withdraw_certificate(uuid, text, boolean),
  public.add_certificate(uuid, text, text, text, uuid, text, text, text), public.my_certificates(), public.check_certificate(text),
  public.certificate_to_draw(uuid, uuid) from public, anon, authenticated, service_role;
grant execute on function public.workshop_certificates(uuid), public.decide_certificates(uuid[], text),
  public.save_certificate(uuid, text, text, uuid, jsonb), public.send_certificate_again(uuid), public.withdraw_certificate(uuid, text, boolean),
  public.add_certificate(uuid, text, text, text, uuid, text, text, text), public.my_certificates() to authenticated;
grant execute on function public.check_certificate(text) to anon, authenticated;
grant execute on function public.certificate_to_draw(uuid, uuid) to service_role;
