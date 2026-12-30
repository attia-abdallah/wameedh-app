-- P4.05, the reveal: the first time someone opens a certificate of theirs, once.
-- Apart from the certificate: opening one is no change to it, and nothing for the audit log.
create table app.certificates_opened (
  certificate uuid primary key references public.certificates (id) on delete cascade,
  opened_at timestamptz not null default now()
);
alter table app.certificates_opened enable row level security;
revoke all on app.certificates_opened from public, anon, authenticated;
comment on table app.certificates_opened is 'P4.05: the certificates their person has seen revealed.';

-- As it was (20270109160000), with which ones are still to be revealed.
create or replace function public.my_certificates()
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
             'updated', to_char(c.again_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
             'new', case when o.certificate is null then true end))
           order by c.month desc, c.decided_at desc, c.id)
      from public.certificates c left join app.certificates_opened o on o.certificate = c.id
     where c.person = me and c.state = 'confirmed'), '[]'::jsonb);
end;
$$;

create function public.open_certificate(certificate uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if (select auth.uid()) is null then raise exception 'Signed in only' using errcode = '42501'; end if;
  insert into app.certificates_opened (certificate)
  select c.id from public.certificates c
   where c.id = open_certificate.certificate and c.person = (select auth.uid()) and c.state = 'confirmed'
  on conflict do nothing;
end;
$$;
revoke all on function public.open_certificate(uuid) from public, anon, authenticated;
grant execute on function public.open_certificate(uuid) to authenticated;
comment on function public.open_certificate(uuid) is 'P4.05: my certificate was revealed; it is not again.';
