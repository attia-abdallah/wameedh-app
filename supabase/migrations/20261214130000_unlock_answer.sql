-- P0.42 Unlock an answer (PC 35:5410, phone 456:16658): from a person's page, an admin
-- with the people power (edit) lets one locked answer be changed once, with a reason
-- kept in the audit log (vision 6.1: "an admin can unlock it for one person").
--
-- * The answer's `unlocked` is set; the person changes it once and it locks again
--   (app.keep_locked_answers, migration profile_questions).
-- * The log gets one entry with the question's words and the reason; the Audit log
--   (P0.39) shows it as "Unlocked Amina Belkacem's answer to “…”".

create function public.unlock_answer(target uuid, question_key text, reason text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  me uuid := (select auth.uid());
  q public.profile_questions;
begin
  if me is null or not app.holds(me, 'people', true, null) then
    raise exception 'Unlocking needs the people power (edit)' using errcode = '42501';
  end if;
  if nullif(btrim(coalesce(reason, '')), '') is null then
    raise exception 'Write a reason' using errcode = '22023', hint = 'reason';
  end if;
  select * into q from public.profile_questions where key = question_key and locks;
  if not found then
    raise exception 'No such locked question' using errcode = 'P0002';
  end if;
  update public.profile_answers set unlocked = true
    where person = target and question = q.id and not unlocked;
  if not found then
    raise exception 'No locked answer to unlock' using errcode = 'P0002';
  end if;
  insert into app.audit_log (actor, action, subject, row_id, person, old, new)
  values (me, 'unlock', 'profile_answers', q.key, target, null,
          jsonb_build_object('question', q.label, 'reason', btrim(reason)));
end;
$$;
comment on function public.unlock_answer(uuid, text, text) is 'P0.42: lets one locked answer be changed once, with a reason in the audit log.';
revoke all on function public.unlock_answer(uuid, text, text) from public, anon;
grant execute on function public.unlock_answer(uuid, text, text) to authenticated;

-- The Audit log shows unlocks (kind answer_unlocked, with the question's words).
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
  return coalesce((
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
        'old_view', (l.old ->> 'can_view')::boolean,
        'old_edit', (l.old ->> 'can_edit')::boolean,
        'view', (l.new ->> 'can_view')::boolean,
        'edit', (l.new ->> 'can_edit')::boolean,
        'until', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'until' end,
        'reason', case when l.subject = 'suspensions' then coalesce(l.new, l.old) ->> 'reason'
                       when l.subject = 'profile_answers' then l.new ->> 'reason'
                       when l.subject = 'profiles' then l.new ->> 'closed_reason' end,
        'year', (l.new ->> 'start_year')::int,
        'question', case when l.subject = 'profile_answers' then l.new -> 'question' end)) as e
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
      end as kind) k
      -- Reading a suspension's message (seen_at) and other quiet updates aren't shown.
      where k.kind is not null
      order by l.id desc
      limit 500) x), '[]'::jsonb);
end;
$$;
