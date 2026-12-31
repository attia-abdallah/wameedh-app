-- pgTAP tests for "6 of 24 seats left" on the workshop page (P1.03, 31 Dec).
begin;
create extension if not exists pgtap with schema extensions;

select plan(8);

insert into auth.users (id, instance_id, aud, role, email, encrypted_password, email_confirmed_at, raw_user_meta_data)
select ('00000000-0000-7000-8000-00000019000' || n)::uuid, '00000000-0000-0000-0000-000000000000', 'authenticated',
       'authenticated', 'p' || n || '@190.example.com', '', now(), jsonb_build_object('full_name', 'Person ' || n)
  from generate_series(1, 5) n;
insert into public.workshops (id, name, slug, published_at, seats, seats_public, closes) values
  ('00000000-0000-7000-8000-0000001900a1', 'Seats 190', 'seats-190', now(), 4, true, 'by_hand');
insert into public.workshop_applications (workshop, person, status, answered_at) values
  ('00000000-0000-7000-8000-0000001900a1', '00000000-0000-7000-8000-000000190001', 'accepted', now()),
  ('00000000-0000-7000-8000-0000001900a1', '00000000-0000-7000-8000-000000190002', 'accepted', null),
  ('00000000-0000-7000-8000-0000001900a1', '00000000-0000-7000-8000-000000190003', 'sent', null),
  ('00000000-0000-7000-8000-0000001900a1', '00000000-0000-7000-8000-000000190004', 'waiting', null);

create function pg_temp.page() returns jsonb language plpgsql as $$
declare r jsonb;
begin
  set local role authenticated;
  set local request.jwt.claims = '{"sub": "00000000-0000-7000-8000-000000190005", "role": "authenticated"}';
  r := public.workshop_page('seats-190');
  reset role;
  return r;
end;
$$;

select is(pg_temp.page() ->> 'left', '3', 'an answer not sent yet doesn''t show in the seats');
update public.workshops set closes = 'seats' where slug = 'seats-190';
select is(pg_temp.page() ->> 'left', '1', 'closing as seats fill: whoever applied holds one, the waiting list doesn''t');
select is(pg_temp.page() ->> 'status', 'open', 'still open');
update public.workshops set seats = 2 where slug = 'seats-190';
select is(pg_temp.page() ->> 'left', '0', 'never under zero');
select is(pg_temp.page() ->> 'status', 'full', 'and the page says it is full at the same moment');
update public.workshops set seats_public = false where slug = 'seats-190';
select is(pg_temp.page() ? 'left', false, 'nothing said when the organisers keep the seats to themselves');
update public.workshops set seats_public = true, seats = null where slug = 'seats-190';
select is(pg_temp.page() ? 'left', false, 'nor when there is no number');
select ok(not has_function_privilege('authenticated', 'app.seats_left(public.workshops)', 'execute'), 'only the page counts them');

select * from finish();
rollback;
