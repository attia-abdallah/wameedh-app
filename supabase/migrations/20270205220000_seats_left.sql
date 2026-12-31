-- P1.03 (55:1796): "6 of 24 seats left", when the organisers show the seats. When applying
-- closes as seats fill, whoever applied holds one, as app.workshop_full counts; otherwise only
-- people accepted and told do, so the number never gives away an answer that wasn't sent.
create function app.seats_left(w public.workshops)
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select case when w.seats is not null then greatest(0, w.seats - (
    select count(*) from public.workshop_applications a
     where a.workshop = w.id
       and case when w.closes = 'seats' then a.status in ('sent', 'accepted')
                else a.status = 'accepted' and a.answered_at is not null end))::int end;
$$;
revoke all on function app.seats_left(public.workshops) from public, anon, authenticated;

do $do$
declare
  was text := pg_get_functiondef('public.workshop_page(text)'::regprocedure);
  now_is text := replace(was, '''seats'', case when w.seats_public then w.seats end,',
    '''seats'', case when w.seats_public then w.seats end,' || E'\n    '
    || '''left'', case when w.seats_public then app.seats_left(w) end,');
begin
  if now_is = was then raise exception 'workshop_page doesn''t give the seats'; end if;
  execute now_is;
end;
$do$;
