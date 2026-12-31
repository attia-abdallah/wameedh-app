-- P9.07 "Write a reminder" (337:39140), hidden until the Inbox existed: whoever lends writes to
-- the person who has a loan, or to everyone with an account in the group that has it. It is a
-- note like P0.46's, so the server emails whoever gets no notification on a device (R93).
create function public.loan_remind(loan uuid, tone text, title text, body jsonb)
returns jsonb
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := app.needs_inventory();
  batch uuid := gen_random_uuid();
  b public.borrowers;
  sender text;
  n int;
begin
  if tone is null or tone not in ('note', 'warning') or length(trim(coalesce(title, ''))) not between 1 and 160 or not app.valid_pieces(body) then
    raise exception 'Not a reminder' using errcode = '22023';
  end if;
  select x.* into b from public.borrowers x join public.loans l on l.borrower = x.id
   where l.id = loan_remind.loan
     and exists (select 1 from public.loan_items li where li.loan = l.id and li.back < li.lent);
  if not found then
    raise exception 'Nothing of it is out' using errcode = 'P0002';
  end if;
  select full_name into sender from public.profiles where id = me;
  insert into public.inbox_notes (person, kind, data)
  select p.id, 'message', jsonb_build_object(
    'batch', batch, 'tone', tone, 'title', trim(title), 'body', body,
    'from', me, 'from_name', sender, 'by_email', true)
  from public.profiles p
  where p.closed_at is null
    and (p.id = b.person
      or b.grouped and p.id in (select (m ->> 'person')::uuid from jsonb_array_elements(app.group_members(b)) m));
  get diagnostics n = row_count;
  if n = 0 then
    raise exception 'Nobody to send it to' using errcode = 'P0002';
  end if;
  return jsonb_build_object('batch', batch, 'sent', n);
end;
$$;
comment on function public.loan_remind(uuid, text, text, jsonb) is 'P9.07: a reminder into the Inbox of whoever has a loan.';
revoke all on function public.loan_remind(uuid, text, text, jsonb) from public, anon;
grant execute on function public.loan_remind(uuid, text, text, jsonb) to authenticated;
