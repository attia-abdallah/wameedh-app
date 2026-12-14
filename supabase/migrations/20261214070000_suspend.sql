-- P0.36 Suspend or ban (PC 34:4627 to 134:23825, phone 455:21567 to 456:364).
-- Never automatic (R12): the president or the app admin suspends someone until a date,
-- or bans them. The reason is shown to the person (P0.22 reads it once) and stays in the
-- log. Both end every session at once; a ban also stops signing in (Supabase Auth
-- banned_until, which check_login answers as closed). Certificates and history stay.
-- Removal from Telegram and Discord comes with those links (phase 2).

alter table public.suspensions
  add column banned boolean not null default false,
  add column ended_at timestamptz;
comment on column public.suspensions.banned is 'A ban: no end date, and signing in is refused.';
comment on column public.suspensions.ended_at is 'Ended early ("End the suspension now"); the row stays for the log.';

create or replace function public.my_suspension()
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object(
    'id', s.id, 'since', s.since, 'until', s.until, 'message', s.message,
    'from_name', s.from_name, 'from_title', s.from_title))
  from public.suspensions s
  where s.person = (select auth.uid())
    and s.seen_at is null and s.ended_at is null
    and (s.until is null or s.until >= (now() at time zone 'Africa/Algiers')::date)
  order by s.created_at desc
  limit 1;
$$;

-- The president (a title with every power) or the app admin, never on themselves or
-- on the app admin.
create function app.may_suspend(target uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select (select auth.uid()) is not null
    and target is distinct from (select auth.uid())
    and not app.is_app_admin(target)
    and (app.is_app_admin((select auth.uid()))
         or exists (select 1 from public.title_holders h join public.titles t on t.id = h.title
                    where h.person = (select auth.uid()) and t.all_powers and h.event is null));
$$;

-- until null: a ban.
create function public.suspend_person(target uuid, until date, reason text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  if not app.may_suspend(target) then
    raise exception 'Only the president or the app admin suspends someone' using errcode = '42501';
  end if;
  if reason is null or btrim(reason) = '' then
    raise exception 'Write the reason' using errcode = '22023';
  end if;
  if until is not null and until <= today then
    raise exception 'The end date is after today' using errcode = '22023';
  end if;
  -- One at a time: a new one replaces what was running.
  update public.suspensions s set ended_at = now()
  where s.person = target and s.ended_at is null;
  insert into public.suspensions (person, since, until, message, from_name, from_title, reason, created_by, banned)
  select target, today, until, btrim(reason), p.full_name,
         (select t.name from public.title_holders h join public.titles t on t.id = h.title
          where h.person = me and h.event is null and t.builtin is distinct from 'member'
          order by t.sort limit 1),
         btrim(reason), me, until is null
  from public.profiles p where p.id = me;
  -- Logged out on every device: no session can be refreshed.
  delete from auth.sessions where user_id = target;
  delete from auth.refresh_tokens where user_id = target::text;
  if until is null then
    update auth.users set banned_until = 'infinity' where id = target;
  end if;
end;
$$;
comment on function public.suspend_person(uuid, date, text) is 'P0.36: suspend until a date, or ban (until null); ends every session.';
revoke all on function public.suspend_person(uuid, date, text) from public;
grant execute on function public.suspend_person(uuid, date, text) to authenticated;

create function public.end_suspension(target uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not app.may_suspend(target) then
    raise exception 'Only the president or the app admin ends a suspension' using errcode = '42501';
  end if;
  update public.suspensions s set ended_at = now() where s.person = target and s.ended_at is null;
  -- A closed account stays closed.
  update auth.users u set banned_until = null
  where u.id = target and not exists (select 1 from public.profiles p where p.id = target and p.closed_at is not null);
end;
$$;
comment on function public.end_suspension(uuid) is 'P0.36: end a suspension or a ban now.';
revoke all on function public.end_suspension(uuid) from public;
grant execute on function public.end_suspension(uuid) to authenticated;

-- What the person's page says: whether I may suspend them, and whether they are
-- suspended (until when) or banned. Only who may suspend learns the second part.
create function public.standing_of(target uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select case when not app.may_suspend(target) then jsonb_build_object('may', false)
  else jsonb_build_object('may', true) || coalesce((
    select jsonb_strip_nulls(jsonb_build_object('until', s.until, 'banned', s.banned))
    from public.suspensions s
    where s.person = target and s.ended_at is null
      and (s.until is null or s.until >= (now() at time zone 'Africa/Algiers')::date)
    order by s.created_at desc limit 1), '{}'::jsonb) end;
$$;
comment on function public.standing_of(uuid) is 'P0.36: may I suspend this person, and are they suspended (until when) or banned.';
revoke all on function public.standing_of(uuid) from public;
grant execute on function public.standing_of(uuid) to authenticated;
