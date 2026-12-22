-- P5.11 Don't want to appear in posts (Figma 175:101215, PC 175:101613): the people with
-- that field on, for the media power, and the people search they add someone with.
-- P5.06's search, shared: one field for a name, username, student ID, email or phone;
-- nothing under 3 characters (4 digits); results carry the name and username only.

-- The list, newest first, with the reason and since when.
create function public.no_posts_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not (app.holds(me, 'people', true, null) or app.holds(me, 'pictures', true, null)) then
    raise exception 'This needs the people or pictures power' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
             'id', p.id, 'name', p.full_name, 'username', p.username, 'reason', a.reason,
             'set_by', (select s.full_name from public.profiles s where s.id = a.set_by),
             'since', to_char(a.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')))
           order by a.updated_at desc, p.id)
      from public.admin_answers a
      join public.admin_fields f on f.id = a.field and f.key = 'no_posts'
      join public.profiles p on p.id = a.person
     where a.value = 'true'::jsonb and p.closed_at is null), '[]'::jsonb);
end;
$$;
comment on function public.no_posts_list() is 'P5.11: who doesn''t want to appear in posts, why and since when.';
revoke all on function public.no_posts_list() from public, anon;
grant execute on function public.no_posts_list() to authenticated;

-- Up to 8 open accounts for what was typed. Names and usernames match anywhere, accents
-- and capitals ignored; an email, phone or student ID matches the part typed. A phone
-- typed the local way, 0555..., finds the +213555... it is kept as.
create function public.find_people(words text)
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  -- "@meriem.k" is the username meriem.k.
  w text := ltrim(btrim(coalesce(words, '')), '@');
  q text := app.plain(ltrim(btrim(coalesce(words, '')), '@'));
  digits text := regexp_replace(coalesce(words, ''), '[^0-9]', '', 'g');
begin
  if me is null or not (app.holds(me, 'people', true, null) or app.holds(me, 'pictures', true, null)) then
    raise exception 'This needs the people or pictures power' using errcode = '42501';
  end if;
  if w ~ '^[0-9 +]*$' then
    if length(digits) < 4 then
      return '[]'::jsonb;
    end if;
  elsif length(w) < 3 then
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', x.id, 'name', x.full_name, 'username', x.username))
             order by x.rank, lower(x.full_name), x.id)
      from (
        select p.id, p.full_name, p.username,
               case when app.plain(p.full_name) like q || '%' or lower(coalesce(p.username, '')) like q || '%' then 0 else 1 end as rank
          from public.profiles p
         where p.closed_at is null
           and (position(q in app.plain(p.full_name)) > 0
             or position(q in lower(coalesce(p.username, ''))) > 0
             or (position('@' in w) > 0 and position(lower(w) in lower(coalesce(
                   (select u.email from auth.users u where u.id = p.id), ''))) > 0)
             or (length(digits) >= 4 and (position(regexp_replace(digits, '^0', '') in coalesce(p.phone, '')) > 0
                   or exists (select 1 from public.profile_answers a join public.profile_questions qq on qq.id = a.question
                               where a.person = p.id and qq.key = 'student_id'
                                 and position(digits in regexp_replace(a.value #>> '{}', '[^0-9]', '', 'g')) > 0))))
         order by 4, lower(p.full_name), p.id
         limit 8) x), '[]'::jsonb);
end;
$$;
comment on function public.find_people(text) is 'P5.06, P5.11: people by name, username, student ID, email or phone; names and usernames only.';
revoke all on function public.find_people(text) from public, anon;
grant execute on function public.find_people(text) to authenticated;
