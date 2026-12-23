-- abdallah, 23 Dec: "deleting an acc should not delete what this acc did or what he uploaded
-- or anything, everything should stay".
--
-- P0.21 deletes the login (auth.users). The profile used to go with it, and with the profile
-- everything that points at it: applications, stars, titles, answers. Now the profile stays,
-- closed for good: hidden from members and from every list of people to choose, as an account
-- closed by an admin already is (P0.31b), with all that person did and uploaded still theirs.
alter table public.profiles drop constraint profiles_id_fkey;
alter table public.profiles add column deleted_at timestamptz;
comment on column public.profiles.deleted_at is 'When the person deleted their account (P0.21): the login is gone, the profile and all they did stay.';

create function app.keep_deleted_account()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  -- The log says the person did it.
  perform set_config('request.jwt.claims', jsonb_build_object('sub', old.id)::text, true);
  update public.profiles p
     set deleted_at = now(), closed_at = coalesce(p.closed_at, now())
   where p.id = old.id;
  return old;
end;
$$;
comment on function app.keep_deleted_account() is 'Trigger on auth.users: a deleted login leaves its profile, closed.';
revoke all on function app.keep_deleted_account() from public, anon, authenticated;
create trigger on_auth_user_deleted after delete on auth.users
  for each row execute function app.keep_deleted_account();

-- There is no login to open again.
create or replace function app.may_close(target uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null
    and app.is_app_admin((select auth.uid()))
    and target is distinct from (select auth.uid())
    and not app.is_app_admin(target)
    and not exists (select 1 from public.profiles p where p.id = target and p.deleted_at is not null);
$$;
