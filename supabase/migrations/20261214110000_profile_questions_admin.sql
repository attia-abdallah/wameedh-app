-- P0.40 Profile questions and P0.40b Filled by admins: the app admin's list (vision 6.1,
-- decided 7 Dec: "The app admin edits the profile questions from the app").
--
-- * Each question says who sees the answer (everyone, or admins with the people power)
--   and whether it fills the same question in application forms (P1.20, phase 1).
-- * Reordering sets every position at once; deleting removes the question and its
--   answers from profiles, and the answers stay in the audit log (Figma's delete dialog:
--   "Their answers stay in the log").
-- * Username and phone can't be deleted: people log in with them.
-- * A question that picks another's options (Group follows Level) stops following when
--   the one it follows is deleted.
-- * Only the app admin reads and changes these lists; the question editor is P0.41.

alter table public.profile_questions
  add column seen_by text not null default 'admins' check (seen_by in ('everyone', 'admins')),
  add column fills_applications boolean not null default false;
comment on column public.profile_questions.seen_by is 'Who sees the answer: everyone (the public profile, P0.45) or admins with the people power.';
comment on column public.profile_questions.fills_applications is 'Fills the same question in application forms (P1.20).';

update public.profile_questions set seen_by = 'everyone' where key in ('photo', 'username', 'level', 'group');
update public.profile_questions set fills_applications = true where key in ('student_id', 'level', 'group');

alter table public.profile_questions drop constraint profile_questions_follows_fkey;
alter table public.profile_questions add constraint profile_questions_follows_fkey
  foreign key (follows) references public.profile_questions (key) on update cascade on delete set null;

create trigger profile_questions_audit after insert or update or delete on public.profile_questions
  for each row execute function app.audit();
-- Answers are logged when they go, so a deleted question's answers stay in the log.
create trigger profile_answers_audit after delete on public.profile_answers
  for each row execute function app.audit();

create function public.profile_questions_admin()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Profile questions are the app admin''s' using errcode = '42501';
  end if;
  return jsonb_build_object(
    'questions', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', q.key, 'kind', q.kind, 'label', q.label, 'hint', q.hint, 'options', q.options,
        'pattern', q.pattern, 'required', q.required, 'locks', q.locks, 'seen_by', q.seen_by,
        'fills_applications', q.fills_applications, 'follows', q.follows,
        'answered', case
          when q.kind = 'username' then (select count(*) from public.profiles p where p.username is not null)
          when q.kind = 'phone' then (select count(*) from public.profiles p where p.phone is not null)
          when q.kind = 'photo' then (select count(*) from public.profiles p where p.photo is not null)
          else (select count(*) from public.profile_answers a where a.question = q.id) end))
        order by q.position, q.key)
      from public.profile_questions q where q.active), '[]'::jsonb),
    'fields', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', f.key, 'kind', f.kind, 'label', f.label, 'options', f.options,
        'person_sees', f.person_sees, 'person_changes', f.person_changes,
        'answered', (select count(*) from public.admin_answers a where a.field = f.id)))
        order by f.position, f.key)
      from public.admin_fields f where f.active), '[]'::jsonb));
end;
$$;
comment on function public.profile_questions_admin() is 'P0.40: the profile questions and the admin fields, in order, with how many people answered each.';
revoke all on function public.profile_questions_admin() from public, anon;
grant execute on function public.profile_questions_admin() to authenticated;

-- `list` is 'questions' or 'fields'; `keys` is the whole list in its new order.
create function public.reorder_profile(list text, keys text[])
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  have text[];
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Profile questions are the app admin''s' using errcode = '42501';
  end if;
  if list = 'questions' then
    select array_agg(key order by key) into have from public.profile_questions where active;
  elsif list = 'fields' then
    select array_agg(key order by key) into have from public.admin_fields where active;
  else
    raise exception 'No such list' using errcode = '22023';
  end if;
  if (select array_agg(k order by k) from unnest(keys) k) is distinct from have then
    raise exception 'The order must name every question once' using errcode = '22023';
  end if;
  if list = 'questions' then
    update public.profile_questions q set position = o.n * 10
      from unnest(keys) with ordinality as o (k, n)
      where q.key = o.k and q.position is distinct from o.n * 10;
  else
    update public.admin_fields f set position = o.n * 10
      from unnest(keys) with ordinality as o (k, n)
      where f.key = o.k and f.position is distinct from o.n * 10;
  end if;
end;
$$;
comment on function public.reorder_profile(text, text[]) is 'P0.40: the app admin puts the profile questions (or the admin fields) in a new order.';
revoke all on function public.reorder_profile(text, text[]) from public, anon;
grant execute on function public.reorder_profile(text, text[]) to authenticated;

create function public.delete_profile_item(list text, item text)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.is_app_admin(me) then
    raise exception 'Profile questions are the app admin''s' using errcode = '42501';
  end if;
  if list = 'questions' then
    if exists (select 1 from public.profile_questions where key = item and kind in ('username', 'phone')) then
      raise exception 'People log in with this one' using errcode = 'P0409', hint = 'login';
    end if;
    delete from public.profile_questions where key = item;
  elsif list = 'fields' then
    delete from public.admin_fields where key = item;
  else
    raise exception 'No such list' using errcode = '22023';
  end if;
  if not found then
    raise exception 'No such question' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.delete_profile_item(text, text) is 'P0.40: the app admin deletes a profile question (not username or phone) or an admin field, with its answers.';
revoke all on function public.delete_profile_item(text, text) from public, anon;
grant execute on function public.delete_profile_item(text, text) to authenticated;
