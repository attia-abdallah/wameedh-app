-- P0.31b Close the account (PC 415:93345 to 415:94078, phone 415:94326): the app admin
-- closes someone's account (R138). They can't sign in anymore (banned_until, which
-- check_login answers as closed, P0.22); every session ends at once; the history stays
-- and isn't moved; the other account with the same student ID, if any, isn't touched.
-- It can be opened again. Who closed it and why go in the log.

alter table public.profiles
  add column closed_by uuid references public.profiles (id) on delete set null,
  add column closed_reason text check (closed_reason is null or length(closed_reason) <= 500);
comment on column public.profiles.closed_by is 'Who closed the account (P0.31b).';
comment on column public.profiles.closed_reason is 'Why, for the log (P0.31b); never shown to the person.';

drop trigger profiles_closed_audit on public.profiles;
create trigger profiles_closed_audit after update of closed_at, closed_other, closed_by, closed_reason on public.profiles
  for each row execute function app.audit();

-- The open account holding the same student ID as this one, if any.
create function app.same_student_id(target uuid)
returns uuid
language sql
stable
security definer
set search_path = ''
as $$
  with ids as (
    select a.person, a.value #>> '{}' as sid
    from public.profile_answers a join public.profile_questions q on q.id = a.question
    where q.key = 'student_id' and coalesce(a.value #>> '{}', '') <> '')
  select o.person from ids t join ids o on o.sid = t.sid and o.person <> t.person
  join public.profiles p on p.id = o.person and p.closed_at is null
  where t.person = target
  order by p.created_at limit 1;
$$;

create function app.may_close(target uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null
    and app.is_app_admin((select auth.uid()))
    and target is distinct from (select auth.uid())
    and not app.is_app_admin(target);
$$;

create function public.close_account(target uuid, reason text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not app.may_close(target) then
    raise exception 'Only the app admin closes an account' using errcode = '42501';
  end if;
  update public.profiles p
  set closed_at = now(), closed_other = app.same_student_id(target),
      closed_by = (select auth.uid()), closed_reason = nullif(btrim(coalesce(reason, '')), '')
  where p.id = target and p.closed_at is null;
  if not found then
    raise exception 'No open account to close' using errcode = 'P0002';
  end if;
  update auth.users set banned_until = 'infinity' where id = target;
  delete from auth.sessions where user_id = target;
  delete from auth.refresh_tokens where user_id = target::text;
end;
$$;
comment on function public.close_account(uuid, text) is 'P0.31b: the app admin closes an account; signing in is refused and every session ends.';
revoke all on function public.close_account(uuid, text) from public;
grant execute on function public.close_account(uuid, text) to authenticated;

create function public.reopen_account(target uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not app.may_close(target) then
    raise exception 'Only the app admin opens an account again' using errcode = '42501';
  end if;
  update public.profiles p
  set closed_at = null, closed_other = null, closed_by = null, closed_reason = null
  where p.id = target;
  -- A running ban (P0.36) still keeps them out.
  update auth.users u set banned_until = null
  where u.id = target and not exists (
    select 1 from public.suspensions s where s.person = target and s.banned and s.ended_at is null);
end;
$$;
comment on function public.reopen_account(uuid) is 'P0.31b "Open it again": the account can sign in again.';
revoke all on function public.reopen_account(uuid) from public;
grant execute on function public.reopen_account(uuid) to authenticated;

-- What the dialog says: may I close it, the other account's username, and once closed,
-- when, by whom and why.
create function public.account_closing(target uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select case when not app.may_close(target) then jsonb_build_object('may', false)
  else (
    select jsonb_strip_nulls(jsonb_build_object(
      'may', true,
      'other', (select o.username from public.profiles o
                where o.id = coalesce(p.closed_other, app.same_student_id(target))),
      'closed_on', to_char(p.closed_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
      'closed_by', (select b.full_name from public.profiles b where b.id = p.closed_by),
      'reason', p.closed_reason))
    from public.profiles p where p.id = target) end;
$$;
comment on function public.account_closing(uuid) is 'P0.31b: may I close this account, the other one with the same student ID, and when, by whom and why it was closed.';
revoke all on function public.account_closing(uuid) from public;
grant execute on function public.account_closing(uuid) to authenticated;
