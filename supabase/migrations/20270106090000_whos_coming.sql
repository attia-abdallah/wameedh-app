-- P2.12 Who's coming: the answers to a session's reminder, a seat that is freed, and the
-- waiting list.
--
-- * Freeing a seat takes the person's place in the whole workshop. They are told.
-- * The seat stays free until an organiser lets someone in from the waiting list, whoever
--   they choose (abdallah, 25 Dec). That person is accepted and told right away, in their
--   Inbox and by email, even when the workshop's results are held.
-- * The waiting list here is who knows they are on it (P2.19).
-- Errors: P0002, 42501, 22023.

alter table public.workshop_applications add column freed_at timestamptz;
comment on column public.workshop_applications.freed_at is 'P2.12: their seat went to someone else because they couldn''t come.';

create function app.on_waiting_list(a public.workshop_applications)
returns boolean
language sql
immutable
set search_path = ''
as $$ select a.status = 'waiting' and (a.decided_at is null or a.answered_at is not null) $$;
revoke all on function app.on_waiting_list(public.workshop_applications) from public, anon, authenticated;

create function app.seat_note(who uuid, w uuid, what text)
returns void
language sql
set search_path = ''
as $$
  insert into public.inbox_notes (person, kind, data)
  select who, 'seat', jsonb_build_object('workshop', x.id, 'title', x.name, 'what', what)
    from public.workshops x where x.id = w
$$;
revoke all on function app.seat_note(uuid, uuid, text) from public, anon, authenticated;

create function public.workshop_answers(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  s uuid;
begin
  perform app.must_review(workshop_answers.workshop, false);
  select * into w from public.workshops x where x.id = workshop_answers.workshop;
  s := app.next_session(w.id);
  return jsonb_strip_nulls(jsonb_build_object(
    'id', w.id, 'name', w.name, 'seats', w.seats, 'today', (now() at time zone 'Africa/Algiers')::date,
    'may_edit', app.edits_workshop(me, w.id),
    'sessions', (select count(*) from public.workshop_sessions x where x.workshop = w.id),
    'accepted', (select count(*) from public.workshop_applications a where a.workshop = w.id and a.status = 'accepted'),
    'session', (
      select jsonb_build_object('id', x.id, 'n', x.n, 'day', x.day, 'starts', to_char(x.starts, 'HH24:MI'),
               'reminded', exists (select 1 from public.session_reminders r where r.session = x.id)
                 or exists (select 1 from public.inbox_notes i where i.kind = 'reminder' and i.data ->> 'session' = x.id::text),
               -- When the next one goes out.
               'reminds_at', (select to_char(min(k.at) at time zone 'Africa/Algiers', 'YYYY-MM-DD"T"HH24:MI')
                  from (values (w.remind_day, app.starts_at(x.day, x.starts) - interval '1 day'),
                               (w.remind_hour and x.starts is not null, app.starts_at(x.day, x.starts) - interval '1 hour')) k (wanted, at)
                 where k.wanted and k.at > now()))
        from (select y.*, row_number() over (order by y.position) as n
                from public.workshop_sessions y where y.workshop = w.id) x where x.id = s))) || jsonb_build_object(
    'coming', (select count(*) from app.expected_people(w.id) e join public.session_answers a on a.session = s and a.person = e.person
                where e.session = s and a.coming),
    'silent', (select count(*) from app.expected_people(w.id) e
                where e.session = s and not exists (select 1 from public.session_answers a where a.session = s and a.person = e.person)),
    'cant', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('application', x.id, 'name', p.full_name, 'note', a.note)) order by a.answered_at, x.id)
        from app.expected_people(w.id) e
        join public.session_answers a on a.session = s and a.person = e.person and not a.coming
        join public.workshop_applications x on x.workshop = w.id and x.person = e.person
        join public.profiles p on p.id = e.person
       where e.session = s), '[]'::jsonb),
    'waiting', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('application', x.id, 'name', p.full_name, 'place', app.waiting_place(x))) order by x.sent_at, x.id)
        from public.workshop_applications x join public.profiles p on p.id = x.person and p.closed_at is null
       where x.workshop = w.id and app.on_waiting_list(x)), '[]'::jsonb));
end;
$$;
comment on function public.workshop_answers(uuid) is 'P2.12: who comes to the next session, who can''t, and the waiting list.';
revoke all on function public.workshop_answers(uuid) from public, anon;
grant execute on function public.workshop_answers(uuid) to authenticated;

create function public.free_seat(workshop uuid, application uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  who uuid;
begin
  perform app.must_review(free_seat.workshop, true);
  update public.workshop_applications a
     set status = 'declined', freed_at = now(), decided_by = me, decided_at = now(), answered_at = now(), message = null, updated_at = now()
   where a.id = free_seat.application and a.workshop = free_seat.workshop and a.status = 'accepted' and a.answered_at is not null
  returning a.person into who;
  if not found then
    raise exception 'No seat to free' using errcode = 'P0002';
  end if;
  delete from public.workshop_places l where l.application = free_seat.application;
  perform app.seat_note(who, free_seat.workshop, 'freed');
  insert into app.audit_log (actor, action, subject, row_id, person, new)
  values (me, 'update', 'workshop_applications', free_seat.application::text, who,
          jsonb_build_object('workshop', free_seat.workshop, 'status', 'declined', 'seat', 'seat_freed'));
  return jsonb_build_object(
    'waiting', exists (select 1 from public.workshop_applications a where a.workshop = free_seat.workshop and app.on_waiting_list(a)));
end;
$$;
comment on function public.free_seat(uuid, uuid) is 'P2.12: someone who can''t come loses their place; the seat stays free.';
revoke all on function public.free_seat(uuid, uuid) from public, anon;
grant execute on function public.free_seat(uuid, uuid) to authenticated;

-- `message` is what the app says to accepted people of this workshop: {subject, body}, as
-- send_results takes it. Their own message from before spoke of another result.
create function public.let_in(workshop uuid, application uuid, message jsonb, lang text default 'en')
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  who uuid;
  sent jsonb;
begin
  perform app.must_review(let_in.workshop, true);
  update public.workshop_applications a
     set status = 'accepted', decided_by = me, decided_at = now(), answered_at = null, message = null, freed_at = null, updated_at = now()
   where a.id = let_in.application and a.workshop = let_in.workshop and app.on_waiting_list(a)
  returning a.person into who;
  if not found then
    raise exception 'Not on the waiting list' using errcode = 'P0002';
  end if;
  delete from public.own_results o where o.application = let_in.application;
  insert into app.audit_log (actor, action, subject, row_id, person, new)
  values (me, 'update', 'workshop_applications', let_in.application::text, who,
          jsonb_build_object('workshop', let_in.workshop, 'status', 'accepted', 'seat', 'let_in'));
  sent := public.send_results(let_in.workshop, jsonb_build_object('accepted', let_in.message), 'accepted', array[let_in.application], let_in.lang);
  return jsonb_strip_nulls(jsonb_build_object(
    'accepted', (select count(*) from public.workshop_applications a where a.workshop = let_in.workshop and a.status = 'accepted'),
    'seats', (select w.seats from public.workshops w where w.id = let_in.workshop),
    'emails', sent -> 'emails'));
end;
$$;
comment on function public.let_in(uuid, uuid, jsonb, text) is 'P2.12: someone from the waiting list is accepted, and told right away.';
revoke all on function public.let_in(uuid, uuid, jsonb, text) from public, anon;
grant execute on function public.let_in(uuid, uuid, jsonb, text) to authenticated;

-- My application says so too; a new decision forgets that the seat was freed; the activity
-- names these.
do $change$
declare
  body text;
  changed text;
begin
  body := pg_get_functiondef('public.my_application(uuid)'::regprocedure);
  changed := replace(body, '''open'', app.workshop_open(w),', '''freed'', case when a.freed_at is not null and a.status = ''declined'' then true end,
    ''open'', app.workshop_open(w),');
  if changed = body then raise exception 'my_application has changed'; end if;
  execute changed;
  body := pg_get_functiondef('public.decide_applications(uuid,uuid[],text,text,text)'::regprocedure);
  changed := replace(body, 'answered_at = null, updated_at = now()', 'answered_at = null, freed_at = null, updated_at = now()');
  if changed = body then raise exception 'decide_applications has changed'; end if;
  execute changed;
  body := pg_get_functiondef('public.withdraw_application(uuid)'::regprocedure);
  changed := replace(body, 'decided_by = null, message = null', 'decided_by = null, message = null, freed_at = null');
  if changed = body then raise exception 'withdraw_application has changed'; end if;
  execute changed;
  body := pg_get_functiondef('public.workshop_activity(uuid,timestamptz)'::regprocedure);
  changed := replace(body, 'when l.subject = ''workshop_applications'' and l.new ? ''told''',
    'when l.subject = ''workshop_applications'' and l.new ? ''seat'' then l.new ->> ''seat''
          when l.subject = ''workshop_applications'' and l.new ? ''told''');
  if changed = body then raise exception 'workshop_activity has changed'; end if;
  body := changed;
  -- Letting someone in tells them too: one line, not two.
  changed := replace(body, 'where r.kind <> ''team_powers''', 'where not (r.kind = ''results_sent'' and exists (select 1 from raw t where t.at = r.at and t.row_id = r.row_id and t.kind = ''let_in''))
         and (r.kind <> ''team_powers''');
  changed := replace(changed, '''team_leads'', ''team_led'', ''team_changed''))', '''team_leads'', ''team_led'', ''team_changed'')))');
  if changed = body then raise exception 'workshop_activity has changed'; end if;
  execute changed;
  body := pg_get_functiondef('public.workshop_manage(uuid)'::regprocedure);
  changed := replace(body, '''reminders'', case when', '''answers'', app.holds(me, ''workshops'', false, w.id) or coalesce(w.created_by = me, false),
    ''reminders'', case when');
  if changed = body then raise exception 'workshop_manage has changed'; end if;
  execute changed;
end;
$change$;
