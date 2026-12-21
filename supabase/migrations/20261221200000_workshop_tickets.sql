-- P1.12 "Send as a ticket" and P1.22's tickets (abdallah, 16 Dec: sent by hand). A missing
-- part goes to one, some or everyone holding the power that fills it: the pictures power
-- for the artwork, the workshops power for the rest. A ticket shows while its part is
-- missing, so it closes by itself when the part is filled.

create table public.workshop_tickets (
  workshop uuid not null references public.workshops (id) on delete cascade,
  part text not null check (part in ('basics', 'artwork', 'audience', 'sessions', 'seats', 'form', 'content', 'instructors')),
  person uuid not null references public.profiles (id) on delete cascade,
  sent_by uuid references public.profiles (id) on delete set null,
  sent_at timestamptz not null default now(),
  primary key (workshop, part, person)
);
comment on table public.workshop_tickets is 'P1.12, P1.22: who was asked to fill a workshop''s missing part.';
create index workshop_tickets_person on public.workshop_tickets (person);
create index workshop_tickets_sent_by on public.workshop_tickets (sent_by);
alter table public.workshop_tickets enable row level security;
revoke all on public.workshop_tickets from anon, authenticated;

create function app.fills_part(person uuid, part text, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.holds(fills_part.person, case when fills_part.part = 'artwork' then 'pictures' else 'workshops' end, true, fills_part.w);
$$;
revoke all on function app.fills_part(uuid, text, uuid) from public, anon, authenticated;

-- For whoever edits the workshop: each missing part, who can fill it, who has its ticket.
create function public.workshop_tickets(workshop uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
begin
  perform app.must_edit_workshop(workshop_tickets.workshop);
  select * into w from public.workshops x where x.id = workshop_tickets.workshop;
  return coalesce((
    select jsonb_agg(jsonb_build_object(
      'part', m.part,
      'people', coalesce((
        select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
          'id', p.id, 'name', p.full_name, 'title', t.name, 'builtin', t.builtin)) order by p.full_name, p.id)
        from public.profiles p
        left join lateral (
          select x.name, x.builtin from public.title_holders h join public.titles x on x.id = h.title
           where h.person = p.id and (h.event is null or h.event = w.id)
           order by x.sort, x.name limit 1) t on true
        where p.closed_at is null and p.id <> me and app.fills_part(p.id, m.part, w.id)), '[]'::jsonb),
      'sent', coalesce((
        select jsonb_agg(jsonb_build_object(
          'id', p.id, 'name', p.full_name,
          'at', to_char(k.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')) order by p.full_name, p.id)
        from public.workshop_tickets k join public.profiles p on p.id = k.person
        where k.workshop = w.id and k.part = m.part and p.closed_at is null), '[]'::jsonb)) order by m.n)
    from unnest(app.workshop_missing(w)) with ordinality m(part, n)), '[]'::jsonb);
end;
$$;
comment on function public.workshop_tickets(uuid) is 'P1.12: the missing parts, who can fill each and who has its ticket.';
revoke all on function public.workshop_tickets(uuid) from public, anon;
grant execute on function public.workshop_tickets(uuid) to authenticated;

-- Sends parts as tickets: [{"part": "artwork", "people": [ids]}]. The people given replace
-- those who had the part (Change who); each gets a note. 22023: a part that isn't missing,
-- nobody chosen, or someone who can't fill it.
create function public.send_workshop_tickets(workshop uuid, tickets jsonb)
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
      or (select count(*) from public.profiles p
           where p.id = any (who) and p.closed_at is null and app.fills_part(p.id, k ->> 'part', w.id))
         <> cardinality(who) then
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
comment on function public.send_workshop_tickets(uuid, jsonb) is 'P1.12: sends missing parts as tickets to people who can fill them.';
revoke all on function public.send_workshop_tickets(uuid, jsonb) from public, anon;
grant execute on function public.send_workshop_tickets(uuid, jsonb) to authenticated;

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
      select jsonb_agg(jsonb_build_object('id', w.id, 'name', w.name, 'missing', app.workshop_missing(w))
                       order by w.updated_at desc)
        from public.workshops w
       where w.published_at is null and app.works_on(me, w.id)), '[]'::jsonb),
    'tickets', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'workshop', w.id, 'name', w.name, 'part', k.part, 'by', p.full_name,
        'at', to_char(k.sent_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        'starts', (select min(s.day) from public.workshop_sessions s where s.workshop = w.id)))
        order by k.sent_at desc, w.name, k.part)
        from public.workshop_tickets k
        join public.workshops w on w.id = k.workshop
        left join public.profiles p on p.id = k.sent_by
       where k.person = me and k.part = any (app.workshop_missing(w))
         and app.fills_part(me, k.part, w.id)), '[]'::jsonb));
end;
$$;
