-- P0.45 Public profile (R70, R74): what everyone signed in sees of someone: photo, titles,
-- level, member since and the contacts they made public. Stars (phase 8), projects and
-- achievements (phase 6) join this when they exist. A closed account isn't shown (W-404).

create function public.public_profile(target uuid)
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
  if me is null then
    raise exception 'Signed in only' using errcode = '42501';
  end if;
  select * into p from public.profiles where id = target and closed_at is null;
  if not found then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', p.id,
    'full_name', p.full_name,
    'username', p.username,
    'photo', p.photo is not null,
    'titles', coalesce((
      select jsonb_agg(jsonb_build_object('name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
      from public.title_holders h join public.titles t on t.id = h.title
      where h.person = p.id and h.event is null), '[]'::jsonb),
    'level', (
      select a.value #>> '{}' from public.profile_answers a
      join public.profile_questions q on q.id = a.question
      where a.person = p.id and q.key = 'level'),
    -- Joined the club when an admin filled it in, else the account's day (as People).
    'since', coalesce((
      select (a.value #>> '{}') || '-01'
      from public.admin_answers a join public.admin_fields f on f.id = a.field
      where a.person = p.id and f.key = 'joined'),
      to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')),
    -- Only what they made public; phone and email values come from the account.
    'contacts', coalesce((
      select jsonb_agg(jsonb_build_object('kind', c.kind, 'value',
          case c.kind
            when 'phone' then p.phone
            when 'email' then (select u.email from auth.users u where u.id = p.id)
            else c.value end)
        order by array_position(array['email','phone','linkedin','instagram','telegram','github'], c.kind))
      from public.contacts c
      where c.person = p.id and c.public
        and coalesce(case c.kind when 'phone' then p.phone
          when 'email' then (select u.email from auth.users u where u.id = p.id)
          else c.value end, '') <> ''), '[]'::jsonb),
    -- The people power (view) opens the admin view (P0.31) from here.
    'admin_view', app.holds(me, 'people', false, null)
  ));
end;
$$;
comment on function public.public_profile(uuid) is 'P0.45: someone''s public profile, for everyone signed in.';
revoke all on function public.public_profile(uuid) from public;
grant execute on function public.public_profile(uuid) to authenticated;

-- The photo server: everyone signed in sees the photo of an open account (the public
-- profile shows it); the people power sees anyone's, closed ones included.
create function public.sees_photo(viewer uuid, person uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select viewer = person
    or exists (select 1 from public.profiles p where p.id = person and p.closed_at is null)
    or app.holds(viewer, 'people', false, null)
$$;
revoke all on function public.sees_photo(uuid, uuid) from public, anon, authenticated;
grant execute on function public.sees_photo(uuid, uuid) to service_role;
