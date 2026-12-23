-- abdallah, 23 Dec: a workshop's ticket can go to anyone with an account, even without the
-- power its part needs. The ticket then lets them edit that part of that workshop and
-- nothing else, for as long as they have it: until it goes to someone else, or until the
-- workshop is published with that part filled.

create function app.ticket_gives(person uuid, part text, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.workshop_tickets k join public.workshops x on x.id = k.workshop
     where k.person = ticket_gives.person
       and (ticket_gives.w is null or k.workshop = ticket_gives.w)
       and (ticket_gives.part is null or k.part = ticket_gives.part)
       and (x.published_at is null or k.part = any (app.workshop_missing(x))));
$$;
comment on function app.ticket_gives(uuid, text, uuid) is 'P1.12: whether a ticket lets this person edit this part of this workshop; null means any.';
revoke all on function app.ticket_gives(uuid, text, uuid) from public, anon, authenticated;

create function app.edits_part(person uuid, part text, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select case when edits_part.part = 'artwork' then app.holds(edits_part.person, 'pictures', true, edits_part.w)
              else app.edits_workshop(edits_part.person, edits_part.w) end
    or app.ticket_gives(edits_part.person, edits_part.part, edits_part.w);
$$;
revoke all on function app.edits_part(uuid, text, uuid) from public, anon, authenticated;

create function app.must_edit_part(w uuid, part text)
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from public.workshops x where x.id = w) then
    raise exception 'No such workshop' using errcode = 'P0002';
  end if;
  if not coalesce(app.edits_part((select auth.uid()), part, w), false) then
    raise exception 'This needs the workshops power, or this part''s ticket' using errcode = '42501';
  end if;
end;
$$;
revoke all on function app.must_edit_part(uuid, text) from public, anon, authenticated;

-- Each part's own functions ask for that part instead of the whole workshop. Only that line
-- of them changes, so the rest stays word for word what it was.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('save_workshop_basics', 'basics'), ('save_workshop_audience', 'audience'),
    ('save_workshop_sessions', 'sessions'), ('save_workshop_groups', 'sessions'),
    ('room_taken', 'sessions'), ('save_workshop_seats', 'seats'),
    ('save_workshop_form', 'form')) v (fn, part)
  loop
    select pg_get_functiondef(p.oid) into strict was
      from pg_proc p where p.pronamespace = 'public'::regnamespace and p.proname = f.fn;
    now_is := replace(was, format('app.must_edit_workshop(%s.workshop)', f.fn),
                      format('app.must_edit_part(%s.workshop, %L)', f.fn, f.part));
    if now_is = was then
      raise exception '% doesn''t check who edits', f.fn;
    end if;
    execute now_is;
  end loop;

  -- The editor opens for whoever has a ticket, and says which parts they may change.
  select pg_get_functiondef('public.workshop_editor(uuid)'::regprocedure) into was;
  now_is := replace(was, 'if not app.works_on(me, w.id) then',
                    'if not (app.works_on(me, w.id) or app.ticket_gives(me, null, w.id)) then');
  if now_is = was then raise exception 'workshop_editor doesn''t check who opens it'; end if;
  was := now_is;
  now_is := replace(was, '''can_edit'', app.edits_workshop(me, w.id),',
    '''can_edit'', app.edits_workshop(me, w.id),
    ''edits'', (select jsonb_agg(p) from unnest(array[''basics'', ''artwork'', ''audience'', ''sessions'', ''seats'', ''form'', ''content'', ''instructors'']) p
              where app.edits_part(me, p, w.id)),');
  if now_is = was then raise exception 'workshop_editor doesn''t say who edits'; end if;
  execute now_is;

  -- An audience's count and what it can be about, for whoever was asked to set one.
  for f in select * from (values ('public.audience_count(jsonb)'), ('public.audience_subjects()')) v (fn) loop
    select pg_get_functiondef(f.fn::regprocedure) into was;
    now_is := replace(was, 'if me is null or not exists (select 1 from public.powers p where app.holds(me, p.key, true, null)) then',
      'if me is null or not (app.ticket_gives(me, ''audience'', null) or exists (select 1 from public.powers p where app.holds(me, p.key, true, null))) then');
    if now_is = was then raise exception '% doesn''t check who asks', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;

create or replace function public.send_workshop_tickets(workshop uuid, tickets jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  k jsonb;
  who uuid[];
begin
  perform app.must_edit_workshop(send_workshop_tickets.workshop);
  select * into w from public.workshops x where x.id = send_workshop_tickets.workshop;
  if jsonb_typeof(tickets) is distinct from 'array' or jsonb_array_length(tickets) not between 1 and 8 then
    raise exception 'No tickets' using errcode = '22023';
  end if;
  for k in select * from jsonb_array_elements(tickets) loop
    select array_agg(distinct e::uuid) into who from jsonb_array_elements_text(k -> 'people') e;
    if who is null or not ((k ->> 'part') = any (app.workshop_missing(w)))
      or (k ->> 'part') is null
      or (select count(*) from public.profiles p where p.id = any (who) and p.closed_at is null) <> cardinality(who) then
      raise exception 'Not a ticket that can be sent' using errcode = '22023';
    end if;
    delete from public.workshop_tickets t
     where t.workshop = w.id and t.part = k ->> 'part' and not (t.person = any (who));
    insert into public.workshop_tickets as t (workshop, part, person, sent_by)
    select w.id, k ->> 'part', p, me from unnest(who) p
    on conflict on constraint workshop_tickets_pkey do update set sent_by = excluded.sent_by, sent_at = now();
    insert into public.inbox_notes (person, kind, data)
    select p, 'workshop_ticket', jsonb_build_object(
      'workshop', w.id, 'name', w.name, 'part', k ->> 'part', 'by', me,
      'by_name', (select x.full_name from public.profiles x where x.id = me))
    from unnest(who) p;
  end loop;
  return public.workshop_tickets(w.id);
end;
$$;
comment on function public.send_workshop_tickets(uuid, jsonb) is 'P1.12: sends missing parts as tickets; each one lets its people edit that part.';

-- The tickets I have; and once I've filled mine, the draft stays in the list so I can go back
-- to it until it's published.
create or replace function public.workshop_management()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null then
    raise exception 'Sign in first' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'can_create', app.holds(me, 'workshops', true, null),
    'drafts', coalesce((
      select jsonb_agg(jsonb_build_object('id', w.id, 'name', w.name, 'missing', app.workshop_missing(w),
                                          'can_send', app.edits_workshop(me, w.id))
                       order by w.updated_at desc)
        from public.workshops w
       where w.published_at is null
         and (app.works_on(me, w.id)
           or (app.ticket_gives(me, null, w.id) and not exists (
             select 1 from public.workshop_tickets k
              where k.workshop = w.id and k.person = me and k.part = any (app.workshop_missing(w)))))), '[]'::jsonb),
    'tickets', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'workshop', w.id, 'name', w.name, 'part', k.part, 'by', p.full_name,
        'at', to_char(k.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        'starts', (select min(s.day) from public.workshop_sessions s where s.workshop = w.id)))
        order by k.sent_at desc, w.name, k.part)
        from public.workshop_tickets k
        join public.workshops w on w.id = k.workshop
        left join public.profiles p on p.id = k.sent_by
       where k.person = me and k.part = any (app.workshop_missing(w))), '[]'::jsonb));
end;
$$;

-- "asked": someone with a ticket and no power finds Workshop management in Manage too.
create or replace function public.my_powers()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'app_admin', app.is_app_admin((select auth.uid())),
    'asked', app.ticket_gives((select auth.uid()), null, null),
    'powers', coalesce(jsonb_object_agg(p.key, jsonb_build_object(
      'view', app.holds((select auth.uid()), p.key, false, null),
      'edit', app.holds((select auth.uid()), p.key, true, null))), '{}'::jsonb))
  from public.powers p;
$$;
