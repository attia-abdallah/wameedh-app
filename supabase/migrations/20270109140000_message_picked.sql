-- P2.09 from P2.02: a message to the applicants ticked in the applications, into their Inbox.
-- Whoever applied and didn't withdraw, whatever was decided: the words are the sender's, and
-- the decision isn't in them.

alter table public.workshop_messages drop constraint workshop_messages_audience_check;
alter table public.workshop_messages add constraint workshop_messages_audience_check
  check (audience in ('accepted', 'present', 'not_yet', 'person', 'picked'));

create function public.message_picked(workshop uuid, people uuid[], body text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  w public.workshops;
  words text := btrim(coalesce(message_picked.body, ''));
  sent_as uuid := gen_random_uuid();
  n int;
begin
  perform app.must_message(message_picked.workshop, true);
  if length(words) not between 1 and 2000 or coalesce(cardinality(message_picked.people), 0) not between 1 and 1000 then
    raise exception 'Not a message' using errcode = '22023';
  end if;
  select * into w from public.workshops x where x.id = message_picked.workshop;
  insert into public.inbox_notes (person, kind, data)
  select p.id, 'workshop_message', jsonb_build_object('workshop', w.id, 'message', sent_as,
      'title', w.name, 'body', jsonb_build_array(jsonb_build_object('t', words)),
      'from', me, 'from_name', (select x.full_name from public.profiles x where x.id = me))
    from public.workshop_applications a join public.profiles p on p.id = a.person and p.closed_at is null
   where a.workshop = w.id and a.status <> 'withdrawn' and a.person = any (message_picked.people);
  get diagnostics n = row_count;
  if n = 0 then
    raise exception 'Nobody to send it to' using errcode = 'P0002';
  end if;
  insert into public.workshop_messages (id, workshop, audience, body, reached, sender)
  values (sent_as, w.id, 'picked', words, n, me);
  insert into app.audit_log (actor, action, subject, row_id, new)
  values (me, 'insert', 'workshop_messages', sent_as::text,
          jsonb_build_object('workshop', w.id, 'audience', 'picked', 'reached', n));
  return jsonb_build_object('sent', n);
end;
$$;
comment on function public.message_picked(uuid, uuid[], text) is 'P2.09: a message into the Inbox of the applicants ticked in the applications.';
revoke all on function public.message_picked(uuid, uuid[], text) from public, anon;
grant execute on function public.message_picked(uuid, uuid[], text) to authenticated;

-- The applications say whether the reader may write to people, so that the button shows only then.
do $change$
declare
  body text := pg_get_functiondef('public.workshop_applications_list(uuid)'::regprocedure);
  changed text;
begin
  changed := replace(body, '''may_decide'', app.edits_workshop(me, w.id)',
    '''may_decide'', app.edits_workshop(me, w.id),
    ''may_message'', app.holds(me, ''messages'', true, w.id) or coalesce(w.created_by = me, false)');
  if changed = body then raise exception 'workshop_applications_list has changed'; end if;
  execute changed;
end;
$change$;
