-- P0.31 Person: the Log tab (73:14156) and "Doesn't want to appear in posts" with its
-- reason (174:79936 to 174:80783).
--
-- * The Log tab lists the audit log entries about one person, newest first, for whoever
--   reads the audit log (the audit log power, view). Each says what happened from that
--   person's side ("Media power given, club-wide"), who did it and when.
-- * R17: the app admin writes a private note on any log entry. The log itself never
--   changes, so notes sit beside it, one per entry, and only the app admin reads them.
-- * "Doesn't want to appear in posts" (vision 341): switching it on asks for a reason
--   ("Reason, kept in the log"); the Person tab shows since when, why and who set it.
--   The people power (edit) or the pictures power (edit: the media team) sets it.
-- * Stars (P0.49) and the posts switch join the Audit log's kinds.

alter table public.admin_answers
  add column reason text check (reason is null or length(btrim(reason)) between 1 and 300),
  add column set_by uuid references public.profiles (id) on delete set null;
grant insert (reason), update (reason) on public.admin_answers to authenticated;

create table app.log_notes (
  entry bigint primary key references app.audit_log (id),
  note text not null check (length(btrim(note)) between 1 and 300),
  written_by uuid references public.profiles (id) on delete set null,
  written_at timestamptz not null default now()
);
comment on table app.log_notes is 'R17: the app admin''s private note on one audit log entry.';
alter table app.log_notes enable row level security;
revoke all on app.log_notes from public, anon, authenticated;

-- Every entry the Audit log and the Log tab show, as kinds and names; `target` keeps
-- one person's entries. Notes only for the app admin.
create function app.audit_json(target uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce((
    select jsonb_agg(e order by (e ->> 'id')::bigint desc)
    from (
      select jsonb_strip_nulls(jsonb_build_object(
        'id', l.id,
        'at', to_char(l.at at time zone 'Africa/Algiers', 'YYYY-MM-DD HH24:MI'),
        'by', (select a.full_name from public.profiles a where a.id = l.actor),
        'person', (select p.full_name from public.profiles p where p.id = l.person),
        'kind', k.kind,
        'title', case when l.subject in ('title_holders', 'title_powers') then
                   (select t.name from public.titles t where t.id = (coalesce(l.new, l.old) ->> 'title')::uuid)
                 when l.subject = 'titles' then coalesce(l.new, l.old) ->> 'name' end,
        'builtin', case when l.subject in ('title_holders', 'title_powers') then
                   (select t.builtin from public.titles t where t.id = (coalesce(l.new, l.old) ->> 'title')::uuid)
                 when l.subject = 'titles' then coalesce(l.new, l.old) ->> 'builtin' end,
        'old_title', case when l.subject = 'titles' and l.action = 'update'
                       and l.old ->> 'name' is distinct from l.new ->> 'name' then l.old ->> 'name' end,
        'power', coalesce(l.new, l.old) ->> 'power',
        'event', case when l.subject = 'person_powers' then (coalesce(l.new, l.old) ->> 'event') is not null end,
        'old_view', (l.old ->> 'can_view')::boolean,
        'old_edit', (l.old ->> 'can_edit')::boolean,
        'view', (l.new ->> 'can_view')::boolean,
        'edit', (l.new ->> 'can_edit')::boolean,
        'until', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'until' end,
        'reason', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'reason'
                       when l.subject = 'profile_answers' then l.new ->> 'reason'
                       when l.subject = 'profiles' then l.new ->> 'closed_reason'
                       when l.subject = 'admin_answers' then l.new ->> 'reason'
                       when l.subject = 'stars' then coalesce(l.new, l.old) ->> 'reason' end,
        'year', (l.new ->> 'start_year')::int,
        'question', case when l.subject = 'profile_answers' then l.new -> 'question' end,
        'note', case when app.is_app_admin((select auth.uid())) then
                  (select n.note from app.log_notes n where n.entry = l.id) end)) as e
      from app.audit_log l
      cross join lateral (select case
        when l.subject = 'title_holders' and l.action = 'insert' then 'title_given'
        when l.subject = 'title_holders' and l.action = 'delete' then 'title_taken'
        when l.subject = 'person_powers' and l.action = 'insert' then 'power_given'
        when l.subject = 'person_powers' and l.action = 'update' then 'power_changed'
        when l.subject = 'person_powers' and l.action = 'delete' then 'power_taken'
        when l.subject = 'titles' and l.action = 'insert' then 'title_created'
        when l.subject = 'titles' and l.action = 'update' then 'title_edited'
        when l.subject = 'titles' and l.action = 'delete' then 'title_deleted'
        when l.subject = 'title_powers' then 'title_powers'
        when l.subject = 'suspensions' and l.action = 'insert' and (l.new ->> 'banned')::boolean then 'banned'
        when l.subject = 'suspensions' and l.action = 'insert' then 'suspended'
        when l.subject = 'suspensions' and l.action = 'update'
             and l.old ->> 'ended_at' is null and l.new ->> 'ended_at' is not null then 'suspension_ended'
        when l.subject = 'profiles' and l.old ->> 'closed_at' is null and l.new ->> 'closed_at' is not null then 'account_closed'
        when l.subject = 'profiles' and l.old ->> 'closed_at' is not null and l.new ->> 'closed_at' is null then 'account_reopened'
        when l.subject = 'past_mandates' and l.action = 'insert' then 'board_saved'
        when l.subject = 'profile_answers' and l.action = 'unlock' then 'answer_unlocked'
        when l.subject = 'stars' and l.action = 'insert' then 'star_given'
        when l.subject = 'stars' and l.action = 'update'
             and l.old ->> 'taken_back_at' is null and l.new ->> 'taken_back_at' is not null then 'star_taken_back'
        when l.subject = 'admin_answers' and l.action in ('insert', 'update')
             and (l.old -> 'value') is distinct from (l.new -> 'value')
             and (select f.key from public.admin_fields f where f.id = (l.new ->> 'field')::uuid) = 'no_posts'
          then case when (l.new ->> 'value')::boolean then 'posts_on' else 'posts_off' end
      end as kind) k
      -- Reading a suspension's message (seen_at) and other quiet updates aren't shown.
      where k.kind is not null and (target is null or l.person = target)
      order by l.id desc
      limit 500) x), '[]'::jsonb);
$$;
revoke all on function app.audit_json(uuid) from public, anon, authenticated;

create or replace function public.audit_entries()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'audit_log', false, null) then
    raise exception 'The audit log needs the audit log power' using errcode = '42501';
  end if;
  return app.audit_json(null);
end;
$$;

create function public.person_log(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'audit_log', false, null) then
    raise exception 'A person''s log needs the audit log power' using errcode = '42501';
  end if;
  return app.audit_json(target);
end;
$$;
comment on function public.person_log(uuid) is 'P0.31 Log tab: the audit log entries about one person, for the audit log power (view).';
revoke all on function public.person_log(uuid) from public, anon;
grant execute on function public.person_log(uuid) to authenticated;

create function public.set_log_note(entry bigint, note text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Notes on log entries are for the app admin' using errcode = '42501';
  end if;
  if set_log_note.note is null or length(btrim(set_log_note.note)) = 0 then
    delete from app.log_notes n where n.entry = set_log_note.entry;
    return;
  end if;
  insert into app.log_notes (entry, note, written_by)
  values (set_log_note.entry, btrim(set_log_note.note), me)
  on conflict on constraint log_notes_pkey
    do update set note = excluded.note, written_by = excluded.written_by, written_at = now();
end;
$$;
comment on function public.set_log_note(bigint, text) is 'R17: the app admin''s note on a log entry; an empty note removes it.';
revoke all on function public.set_log_note(bigint, text) from public, anon;
grant execute on function public.set_log_note(bigint, text) to authenticated;

-- "Doesn't want to appear in posts": on needs a reason; off clears it.
create function public.set_no_posts(target uuid, turn_on boolean, why text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  f uuid := (select id from public.admin_fields where key = 'no_posts');
begin
  if me is null or not (app.holds(me, 'people', true, null) or app.holds(me, 'pictures', true, null)) then
    raise exception 'This needs the people or pictures power' using errcode = '42501';
  end if;
  if turn_on and (why is null or length(btrim(why)) = 0) then
    raise exception 'Say why, for the log' using errcode = '22023';
  end if;
  insert into public.admin_answers (person, field, value, reason, set_by)
  values (target, f, to_jsonb(turn_on), case when turn_on then btrim(why) end, me)
  on conflict (person, field) do update
    set value = excluded.value, reason = excluded.reason, set_by = excluded.set_by;
end;
$$;
comment on function public.set_no_posts(uuid, boolean, text) is 'P0.31: switches "Doesn''t want to appear in posts", with a reason when on.';
revoke all on function public.set_no_posts(uuid, boolean, text) from public, anon;
grant execute on function public.set_no_posts(uuid, boolean, text) to authenticated;

-- The Person tab shows since when, why and who set an admin answer.
create or replace function public.person_page(target uuid)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  p public.profiles;
begin
  if me is null or not app.holds(me, 'people', false, null) then
    raise exception 'A person''s page needs the people power' using errcode = '42501';
  end if;
  select * into p from public.profiles where id = target;
  if not found then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', p.id,
    'full_name', p.full_name,
    'username', p.username,
    'phone', p.phone,
    'email', (select u.email from auth.users u where u.id = p.id),
    'photo', p.photo is not null,
    'account_since', to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'closed', p.closed_at is not null,
    'answers', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', q.key, 'kind', q.kind, 'label', q.label, 'options', q.options, 'follows', q.follows,
        'value', a.value, 'locks', q.locks, 'unlocked', a.unlocked)) order by q.position)
      from public.profile_questions q
      join public.profile_answers a on a.question = q.id and a.person = target
      where q.active and q.kind not in ('photo', 'username', 'phone')), '[]'::jsonb),
    'admin', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', f.key, 'kind', f.kind, 'label', f.label, 'options', f.options, 'value', a.value,
        'reason', a.reason,
        'set_by', (select s.full_name from public.profiles s where s.id = a.set_by),
        -- "Set by Rania Saidi from Media": set through the pictures power, not the people one.
        'via_media', case when a.set_by is not null and not app.holds(a.set_by, 'people', true, null)
                           and app.holds(a.set_by, 'pictures', true, null) then true end,
        'since', to_char(a.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')))
        order by f.position)
      from public.admin_fields f
      left join public.admin_answers a on a.field = f.id and a.person = target
      where f.active), '[]'::jsonb),
    'notes', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', n.id, 'body', n.body, 'author', w.full_name,
        'at', to_char(n.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'))) order by n.created_at desc)
      from public.person_notes n left join public.profiles w on w.id = n.author
      where n.person = target), '[]'::jsonb),
    'contacts', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('kind', c.kind, 'value', c.value, 'public', c.public))
        order by array_position(array['phone','email','linkedin','instagram','telegram','github'], c.kind))
      from public.contacts c where c.person = target), '[]'::jsonb)
  ));
end;
$$;
