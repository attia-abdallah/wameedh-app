-- P0.31 Person (admin view), the Person tab (73:13663): the person's profile answers,
-- the fields admins fill in, internal notes and contacts.
--
-- * Filled by admins (R58, P0.40b): Gender, Member card, Joined the club, Doesn't want
--   to appear in posts. Each field has two settings the app admin changes later
--   (P0.40b): the person sees it or not, the person can change it or not. Answers are
--   in the audit log.
-- * Member card numbers (R21: W-0142 on the member card and every ticket) are given in
--   order to every account; an admin with the people power (edit) can change one.
-- * Joined the club: the month someone joined; "Member since" shows it, or the
--   account's month when it is empty (abdallah 14 Dec asked to change join dates).
-- * Internal notes (R14): the people power (view) reads them, the people power (edit)
--   adds them; nobody edits or deletes one (they are a record, like the log).
-- * public.person_page(target) reads it all at once, for the people power (view).

create table public.admin_fields (
  id uuid primary key default gen_random_uuid(),
  key text not null unique check (key ~ '^[a-z][a-z0-9_]{1,39}$'),
  kind text not null check (kind in ('short_text', 'choice', 'month', 'switch')),
  label jsonb not null check (jsonb_typeof(label) = 'object' and label ? 'en'),
  options jsonb check (options is null or jsonb_typeof(options) = 'array'),
  pattern text,
  person_sees boolean not null default false,
  person_changes boolean not null default false,
  position integer not null,
  active boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
comment on table public.admin_fields is 'R58, P0.40b: the fields admins fill in on a person''s page (P0.31), each seen and changed by the person or not.';
create trigger admin_fields_touch before update on public.admin_fields
  for each row execute function app.touch_updated_at();
alter table public.admin_fields enable row level security;
create policy "admin fields: signed-in people read the active ones" on public.admin_fields
  for select to authenticated using (active);
revoke all on public.admin_fields from anon, authenticated;
grant select on public.admin_fields to authenticated;
create trigger admin_fields_audit after insert or update or delete on public.admin_fields
  for each row execute function app.audit();

insert into public.admin_fields (key, kind, label, options, pattern, person_sees, person_changes, position) values
  ('gender', 'choice', '{"en":"Gender","fr":"Genre","ar":"الجنس"}',
   '[{"value":"female","en":"Female","fr":"Femme","ar":"أنثى"},{"value":"male","en":"Male","fr":"Homme","ar":"ذكر"}]',
   null, true, false, 10),
  ('member_card', 'short_text', '{"en":"Member card","fr":"Carte de membre","ar":"بطاقة العضو"}',
   null, '^W-[0-9]{4,}$', true, false, 20),
  ('joined', 'month', '{"en":"Joined the club","fr":"A rejoint le club","ar":"انضم إلى النادي"}',
   null, null, true, false, 30),
  ('no_posts', 'switch', '{"en":"Doesn’t want to appear in posts","fr":"Ne veut pas apparaître dans les publications","ar":"لا يريد الظهور في المنشورات"}',
   null, null, false, false, 40);

create table public.admin_answers (
  person uuid not null references public.profiles (id) on delete cascade,
  field uuid not null references public.admin_fields (id) on delete cascade,
  value jsonb not null,
  updated_at timestamptz not null default now(),
  primary key (person, field)
);
comment on table public.admin_answers is 'What admins filled in for a person (admin_fields).';
create trigger admin_answers_touch before update on public.admin_answers
  for each row execute function app.touch_updated_at();
alter table public.admin_answers enable row level security;
create policy "admin answers: the people power reads" on public.admin_answers
  for select to authenticated using (
    app.holds((select auth.uid()), 'people', false, null)
    or (person = (select auth.uid())
        and exists (select 1 from public.admin_fields f where f.id = field and f.person_sees)));
create policy "admin answers: the people power adds" on public.admin_answers
  for insert to authenticated with check (
    app.holds((select auth.uid()), 'people', true, null)
    or (person = (select auth.uid())
        and exists (select 1 from public.admin_fields f where f.id = field and f.person_changes)));
create policy "admin answers: the people power changes" on public.admin_answers
  for update to authenticated using (
    app.holds((select auth.uid()), 'people', true, null)
    or (person = (select auth.uid())
        and exists (select 1 from public.admin_fields f where f.id = field and f.person_changes)));
create policy "admin answers: the people power clears" on public.admin_answers
  for delete to authenticated using (
    app.holds((select auth.uid()), 'people', true, null)
    or (person = (select auth.uid())
        and exists (select 1 from public.admin_fields f where f.id = field and f.person_changes)));
revoke all on public.admin_answers from anon, authenticated;
grant select, insert (person, field, value), update (value), delete on public.admin_answers to authenticated;
create trigger admin_answers_audit after insert or update or delete on public.admin_answers
  for each row execute function app.audit();

-- An answer must fit its field.
create function app.admin_answer_fits()
returns trigger
language plpgsql
set search_path = ''
as $$
declare
  f public.admin_fields;
  fits boolean;
begin
  select * into f from public.admin_fields where id = new.field;
  -- PL/pgSQL reads an IF condition only up to its first THEN, so the CASE is worked out first.
  fits := case f.kind
      when 'switch' then jsonb_typeof(new.value) = 'boolean'
      when 'month' then jsonb_typeof(new.value) = 'string' and (new.value #>> '{}') ~ '^[0-9]{4}-(0[1-9]|1[0-2])$'
      when 'choice' then exists (select 1 from jsonb_array_elements(f.options) o where o ->> 'value' = new.value #>> '{}')
      else jsonb_typeof(new.value) = 'string'
        and length(new.value #>> '{}') between 1 and 200
        and (f.pattern is null or (new.value #>> '{}') ~ f.pattern)
    end;
  if not coalesce(fits, false) then
    raise exception 'This answer doesn''t fit the field.' using errcode = '22023', hint = f.key;
  end if;
  return new;
end;
$$;
create trigger admin_answers_fit before insert or update on public.admin_answers
  for each row execute function app.admin_answer_fits();

-- Member card numbers, in the order accounts were made.
create sequence app.member_card_seq;
grant usage on sequence app.member_card_seq to authenticated;

create function app.give_member_card()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  insert into public.admin_answers (person, field, value)
  select new.id, f.id, to_jsonb('W-' || lpad(nextval('app.member_card_seq')::text, 4, '0'))
  from public.admin_fields f where f.key = 'member_card'
  on conflict do nothing;
  return new;
end;
$$;
create trigger profiles_member_card after insert on public.profiles
  for each row execute function app.give_member_card();

insert into public.admin_answers (person, field, value)
select p.id, f.id, to_jsonb('W-' || lpad(nextval('app.member_card_seq')::text, 4, '0'))
from (select id from public.profiles order by created_at, id) p,
     public.admin_fields f
where f.key = 'member_card';

create table public.person_notes (
  id uuid primary key default gen_random_uuid(),
  person uuid not null references public.profiles (id) on delete cascade,
  author uuid default auth.uid() references public.profiles (id) on delete set null,
  body text not null check (length(btrim(body)) between 1 and 2000),
  created_at timestamptz not null default now()
);
comment on table public.person_notes is 'R14: internal notes about a person; the people power reads (view) and adds (edit); never edited or deleted.';
create index person_notes_person on public.person_notes (person, created_at desc);
alter table public.person_notes enable row level security;
create policy "notes: the people power reads" on public.person_notes
  for select to authenticated using (app.holds((select auth.uid()), 'people', false, null));
create policy "notes: the people power adds" on public.person_notes
  for insert to authenticated with check (
    author = (select auth.uid()) and app.holds((select auth.uid()), 'people', true, null));
revoke all on public.person_notes from anon, authenticated;
grant select, insert (person, body) on public.person_notes to authenticated;
create trigger person_notes_audit after insert on public.person_notes
  for each row execute function app.audit();

-- The whole Person tab at once.
create function public.person_page(target uuid)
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
        'key', f.key, 'kind', f.kind, 'label', f.label, 'options', f.options, 'value', a.value))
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
comment on function public.person_page(uuid) is 'P0.31: one person''s page (Person tab), for the people power (view).';
revoke all on function public.person_page(uuid) from public;
grant execute on function public.person_page(uuid) to authenticated;

-- The photo server lets the people power see anyone's photo (it runs as the service).
create function public.sees_people(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.holds(viewer, 'people', false, null)
$$;
revoke all on function public.sees_people(uuid) from public, anon, authenticated;
grant execute on function public.sees_people(uuid) to service_role;

-- People (P0.30): "Member since" follows Joined the club.
create or replace function public.people_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  contacts boolean := app.holds(me, 'people', false, null);
begin
  if me is null or not (contacts
      or app.holds(me, 'titles', false, null) or app.holds(me, 'titles', true, null)) then
    raise exception 'People needs the people power' using errcode = '42501';
  end if;
  return coalesce((
    with answers as (
      select a.person, q.key, a.value #>> '{}' as value
      from public.profile_answers a join public.profile_questions q on q.id = a.question
      where q.key in ('level', 'group', 'student_id')
    ),
    ids as (
      select person, value as student_id from answers where key = 'student_id' and value <> ''
    )
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
      'id', p.id,
      'full_name', p.full_name,
      'username', p.username,
      'titles', (
        select jsonb_agg(jsonb_build_object('name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
        from public.title_holders h join public.titles t on t.id = h.title
        where h.person = p.id and h.event is null),
      'level', (select value from answers where person = p.id and key = 'level'),
      'group', (select value from answers where person = p.id and key = 'group'),
      -- Joined the club when an admin filled it in, else the account's day.
      'since', coalesce((
        select (a.value #>> '{}') || '-01'
        from public.admin_answers a join public.admin_fields f on f.id = a.field
        where a.person = p.id and f.key = 'joined'),
        to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')),
      'closed', p.closed_at is not null,
      'email', case when contacts then (select u.email from auth.users u where u.id = p.id) end,
      'phone', case when contacts then p.phone end,
      'student_id', case when contacts then (select student_id from ids where person = p.id) end,
      -- R138: the other accounts with this student ID.
      'same_student_id', case when contacts then (
        select jsonb_agg(o.person) from ids o
        where o.student_id = (select student_id from ids where person = p.id) and o.person <> p.id) end
    )) order by lower(p.full_name))
    from public.profiles p), '[]'::jsonb);
end;
$$;
