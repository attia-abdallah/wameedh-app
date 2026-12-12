-- P0.30 People: the list behind the People tool. Whoever can see people (the people
-- power, view) or give titles and powers (Titles and powers, view or edit) opens it;
-- email, phone and the student ID come back only with the people power (view), as
-- the screen says. Two accounts with one student ID are marked (R138).

create function public.people_list()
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
      'since', to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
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
comment on function public.people_list() is 'P0.30: everyone, for those who can see people or give titles; contacts and student IDs only with the people power (view).';
revoke all on function public.people_list() from public;
grant execute on function public.people_list() to authenticated;
