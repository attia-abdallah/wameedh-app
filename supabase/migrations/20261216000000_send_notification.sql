-- P0.46 Send a notification (R71, R93): to one person or a selection, a note or a
-- warning with a title and formatted text, into their Inbox (inbox_notes, kind
-- 'message'); with "Also by email" on, the server emails it too (POST /api/notify-email).
--
-- * The power "Send notifications" (notify), under People: the screen map's "Notify
--   people". The app admin holds it like every power, through app.holds.
-- * The text is kept as pieces, never as HTML: [{ "t": "One more", "b": true }, ...],
--   with b (bold), i (italic), u (underline) and href (a link, https or mailto only).
--   The app and the email draw each piece; nothing a sender types becomes markup.
-- * public.send_notification(...): writes one note for each open account it is sent to
--   and answers { batch, sent }. The batch ties the notes together for the email.
-- * public.notify_emails(batch, sender): for the server only (service_role): the emails
--   of a batch the sender asked to email, once (it marks them emailed), within 15
--   minutes of sending.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('notify', 37, false, 'people',
    '{"en": "Send notifications", "fr": "Envoyer des notifications", "ar": "إرسال الإشعارات"}',
    '{"en": "Notes and warnings to one person or a selection, in their Inbox and by email.", "fr": "Des notes et des avertissements à une personne ou à une sélection, dans leur boîte et par e-mail.", "ar": "ملاحظات وتنبيهات لشخص أو لمجموعة، في صندوق الوارد وبالبريد."}');

-- Pieces of formatted text: an array of { t, b?, i?, u?, href? }; it may be empty (a
-- title alone is a notification: Figma asks only for the title).
create function app.valid_pieces(body jsonb)
returns boolean
language sql
immutable
set search_path = ''
as $$
  select jsonb_typeof(body) = 'array'
    and jsonb_array_length(body) <= 300
    and not exists (
      select 1 from jsonb_array_elements(body) e
      where jsonb_typeof(e) <> 'object'
        or jsonb_typeof(e -> 't') is distinct from 'string'
        or (e ? 'href' and (jsonb_typeof(e -> 'href') <> 'string'
          or (e ->> 'href') !~ '^(https?://|mailto:)[^\s"<>]+$'))
        or exists (select 1 from jsonb_object_keys(e) k where k not in ('t', 'b', 'i', 'u', 'href')))
    and (select coalesce(sum(length(e ->> 't')), 0) from jsonb_array_elements(body) e) <= 4000
$$;

create function public.send_notification(
  people uuid[], tone text, title text, body jsonb, by_email boolean)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  batch uuid := gen_random_uuid();
  sender text;
  n int;
begin
  if me is null or not app.holds(me, 'notify', true, null) then
    raise exception 'Sending notifications needs the notify power' using errcode = '42501';
  end if;
  if tone not in ('note', 'warning') or length(trim(coalesce(title, ''))) not between 1 and 160
    or not app.valid_pieces(body) or coalesce(array_length(people, 1), 0) not between 1 and 1000 then
    raise exception 'Not a notification' using errcode = '22023';
  end if;
  select full_name into sender from public.profiles where id = me;
  insert into public.inbox_notes (person, kind, data)
  select p.id, 'message', jsonb_build_object(
    'batch', batch, 'tone', tone, 'title', trim(title), 'body', body,
    'from', me, 'from_name', sender, 'by_email', coalesce(by_email, false))
  from public.profiles p
  where p.id = any (people) and p.closed_at is null;
  get diagnostics n = row_count;
  if n = 0 then
    raise exception 'Nobody to send it to' using errcode = 'P0002';
  end if;
  return jsonb_build_object('batch', batch, 'sent', n);
end;
$$;
comment on function public.send_notification(uuid[], text, text, jsonb, boolean) is 'P0.46: a note or a warning into the Inbox of each open account given.';
revoke all on function public.send_notification(uuid[], text, text, jsonb, boolean) from public;
grant execute on function public.send_notification(uuid[], text, text, jsonb, boolean) to authenticated;

create function public.notify_emails(batch uuid, sender uuid)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  emails jsonb;
begin
  with mine as (
    update public.inbox_notes n
    set data = n.data || '{"emailed": true}'::jsonb
    where n.kind = 'message' and n.data ->> 'batch' = batch::text
      and n.data ->> 'from' = sender::text and (n.data ->> 'by_email')::boolean
      and not n.data ? 'emailed' and n.created_at > now() - interval '15 minutes'
    returning n.person, n.data
  )
  select coalesce(jsonb_agg(jsonb_build_object(
      'email', u.email, 'tone', m.data ->> 'tone', 'title', m.data ->> 'title',
      'body', m.data -> 'body', 'from_name', m.data ->> 'from_name')), '[]'::jsonb)
  into emails
  from mine m join auth.users u on u.id = m.person
  where coalesce(u.email, '') <> '';
  return emails;
end;
$$;
comment on function public.notify_emails(uuid, uuid) is 'P0.46, for the server: the emails of a batch, once.';
revoke all on function public.notify_emails(uuid, uuid) from public, anon, authenticated;
grant execute on function public.notify_emails(uuid, uuid) to service_role;
