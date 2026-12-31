-- P0.36: "Her applications are withdrawn; certificates and history stay". Suspending or banning
-- someone said so and didn't do it. As when they withdraw themselves (P1.05), in every
-- workshop that isn't over; those that are over keep what they were. The landmark is code: the
-- real database's older functions have no comments.
do $do$
declare
  was text := pg_get_functiondef('public.suspend_person(uuid, date, text)'::regprocedure);
  now_is text := replace(was, '  delete from auth.sessions', $b$  update public.workshop_applications a
     set status = 'withdrawn', updated_at = now(), answered_at = null,
         decided_at = null, decided_by = null, message = null, freed_at = null
   where a.person = target
     and (a.status in ('sent', 'waiting', 'accepted') or (a.status = 'declined' and a.answered_at is null))
     and coalesce(app.last_day(a.workshop) >= today, true);
  delete from auth.sessions$b$);
begin
  if now_is = was then raise exception 'suspend_person is not the one expected'; end if;
  execute now_is;
end;
$do$;
