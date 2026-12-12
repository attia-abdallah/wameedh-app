-- Contact methods and Edit profile (P0.19; vision 6, R70).
--
-- * Six contact methods: phone, email, LinkedIn, Instagram, Telegram, GitHub. Each has
--   Public on or off, off by default (R70). Phone and email show the account's own
--   (profiles.phone, the Auth email), so their rows keep only the Public switch.
-- * LinkedIn and Instagram are typed in Edit profile. Telegram is linked by the bot
--   (phase 2) and GitHub by signing in to GitHub (Supabase identity linking): nobody types
--   them, so a person can't claim someone else's account. GitHub's username is copied
--   from the linked identity by public.sync_github.
-- * A person reads and edits their own rows; any signed-in person reads the public ones
--   (the public profile, P0.45). Admins changing them (R70) comes with the powers.
-- * save_profile also saves the full name now (Edit profile).

create table public.contacts (
  person uuid not null default (select auth.uid()) references public.profiles (id) on delete cascade,
  kind text not null check (kind in ('phone', 'email', 'linkedin', 'instagram', 'telegram', 'github')),
  value text check (
    value is null or case kind
      when 'linkedin' then value ~* '^linkedin\.com/in/[A-Za-z0-9_%-]{2,100}/?$'
      when 'instagram' then value ~ '^[A-Za-z0-9._]{1,30}$'
      when 'telegram' then value ~ '^[A-Za-z0-9_]{5,32}$'
      when 'github' then value ~ '^[A-Za-z0-9-]{1,39}$'
      else false
    end),
  public boolean not null default false,
  updated_at timestamptz not null default now(),
  primary key (person, kind)
);
comment on table public.contacts is 'P0.19: a person''s contact methods, each public or not (off by default, R70). Phone and email values come from the account.';

create trigger contacts_touch before update on public.contacts
  for each row execute function app.touch_updated_at();

-- Telegram and GitHub are linked, never typed.
create or replace function app.contacts_linked_only()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  if new.kind in ('telegram', 'github')
     and new.value is distinct from (case when tg_op = 'UPDATE' then old.value end)
     and coalesce(current_setting('app.linking', true), '') <> 'on'
     and current_user in ('authenticated', 'anon') then
    raise exception 'Telegram and GitHub are linked, not typed.' using errcode = '42501';
  end if;
  return new;
end;
$$;
create trigger contacts_linked_only before insert or update on public.contacts
  for each row execute function app.contacts_linked_only();

alter table public.contacts enable row level security;

create policy "own contacts: read" on public.contacts
  for select to authenticated using (person = (select auth.uid()));
create policy "public contacts: read" on public.contacts
  for select to authenticated using (public);
create policy "own contacts: add" on public.contacts
  for insert to authenticated with check (person = (select auth.uid()));
create policy "own contacts: edit" on public.contacts
  for update to authenticated using (person = (select auth.uid())) with check (person = (select auth.uid()));
create policy "own contacts: remove" on public.contacts
  for delete to authenticated using (person = (select auth.uid()));

revoke all on public.contacts from anon, authenticated;
grant select, delete on public.contacts to authenticated;
grant insert (kind, value, public), update (value, public) on public.contacts to authenticated;

-- GitHub: after linking, the app calls this to copy the GitHub username.
create or replace function public.sync_github()
returns text
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  login text;
begin
  if me is null then
    raise exception 'Not signed in.' using errcode = '42501';
  end if;
  select coalesce(i.identity_data ->> 'user_name', i.identity_data ->> 'preferred_username')
    into login
    from auth.identities i
    where i.user_id = me and i.provider = 'github'
    limit 1;
  perform set_config('app.linking', 'on', true);
  if login is null then
    delete from public.contacts where person = me and kind = 'github';
  else
    insert into public.contacts (person, kind, value) values (me, 'github', login)
    on conflict (person, kind) do update set value = excluded.value;
  end if;
  perform set_config('app.linking', 'off', true);
  return login;
end;
$$;
comment on function public.sync_github() is 'P0.19: copies the GitHub username from the linked GitHub identity into contacts (or removes it when unlinked). Returns the username or null.';
revoke all on function public.sync_github() from public;
grant execute on function public.sync_github() to authenticated;

-- save_profile, now with the full name. -------------------------------------------------

create or replace function public.save_profile(answers jsonb)
returns jsonb
language plpgsql
volatile
security invoker
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  q public.profile_questions%rowtype;
  v jsonb;
  wanted text;
  new_phone text;
  new_name text;
  my_name text;
begin
  if me is null then
    raise exception 'Not signed in.' using errcode = '42501';
  end if;
  if jsonb_typeof(answers) is distinct from 'object' then
    raise exception 'Answers must be an object keyed by question.' using errcode = '22023';
  end if;

  -- The full name (P0.19 Edit profile) lives on the profile too.
  if answers ? 'full_name' then
    new_name := btrim(answers ->> 'full_name');
    if new_name is null or length(new_name) not between 1 and 200 then
      return jsonb_build_object('status', 'invalid', 'key', 'full_name');
    end if;
  end if;

  -- The answers that live on the profile are checked first, so a refusal saves nothing.
  for q in select * from public.profile_questions where active and kind in ('username', 'phone') loop
    v := answers -> q.key;
    continue when v is null;
    if q.kind = 'username' then
      wanted := nullif(btrim(ltrim(btrim(v #>> '{}'), '@')), '');
      if wanted is not null and wanted !~ '^[A-Za-z0-9._]{3,30}$' then
        return jsonb_build_object('status', 'invalid', 'key', q.key);
      end if;
      if wanted is not null and app.taken_by_other('username', wanted, me) then
        select full_name into my_name from public.profiles where id = me;
        return jsonb_build_object('status', 'taken', 'key', q.key,
          'suggestions', to_jsonb(app.username_suggestions(wanted, my_name)));
      end if;
      update public.profiles set username = wanted where id = me;
    else
      new_phone := app.normalize_phone(v #>> '{}');
      if new_phone is not null and new_phone !~ '^\+[0-9]{8,15}$' then
        return jsonb_build_object('status', 'invalid', 'key', q.key);
      end if;
      if new_phone is not null and app.taken_by_other('phone', new_phone, me) then
        return jsonb_build_object('status', 'taken', 'key', q.key, 'suggestions', '[]'::jsonb);
      end if;
      update public.profiles p set phone = new_phone where p.id = me;
    end if;
  end loop;

  if new_name is not null then
    update public.profiles set full_name = new_name where id = me;
  end if;

  for q in select * from public.profile_questions
           where active and kind not in ('username', 'phone', 'photo') loop
    v := answers -> q.key;
    continue when v is null;
    if v = 'null'::jsonb or v = '""'::jsonb or v = '[]'::jsonb then
      -- An emptied answer is removed, unless it is locked.
      delete from public.profile_answers a
        where a.person = me and a.question = q.id and not (q.locks and not a.unlocked);
      continue;
    end if;
    if q.pattern is not null and (v #>> '{}') !~ q.pattern then
      return jsonb_build_object('status', 'invalid', 'key', q.key);
    end if;
    insert into public.profile_answers as a (person, question, value)
    values (me, q.id, v)
    on conflict (person, question) do update set value = excluded.value
      where a.value is distinct from excluded.value;
  end loop;

  return jsonb_build_object('status', 'ok');
exception
  when sqlstate 'P0423' then
    return jsonb_build_object('status', 'locked');
  when unique_violation then
    -- Someone took it between the check and the save.
    return jsonb_build_object('status', 'taken',
      'key', case when sqlerrm like '%phone%' then 'phone' else 'username' end,
      'suggestions', case when sqlerrm like '%phone%' then '[]'::jsonb
        else to_jsonb(app.username_suggestions(wanted, my_name)) end);
end;
$$;
comment on function public.save_profile(jsonb) is
  'P0.13 and P0.19: saves the answers given (keyed by question key, plus full_name from Edit profile). Answers: ok; taken (username or phone, with two free usernames); invalid (a format); locked.';

revoke all on function public.save_profile(jsonb) from public;
grant execute on function public.save_profile(jsonb) to authenticated;
