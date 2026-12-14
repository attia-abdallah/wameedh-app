-- P0.35 Right to grant powers (PC 34:4502 to 134:23274, phone 455:18639 to 455:19708):
-- who can give titles and powers. The right is "Titles and powers, edit" (decided
-- 12 Dec, docs/decisions/2026-12-12-powers-model.md) given one by one; only the app
-- admin gives it and takes it back. Taking it back leaves what they already gave.

create function public.grant_right_list()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Only the app admin sees who can give titles and powers' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_strip_nulls(x.row) order by x.admin desc, x.since, lower(x.full_name))
    from (
      select true as admin, p.full_name, h.since,
        jsonb_build_object('id', p.id, 'full_name', p.full_name, 'app_admin', true) as row
      from public.title_holders h join public.titles t on t.id = h.title
      join public.profiles p on p.id = h.person
      where t.builtin = 'app_admin' and h.event is null
      union all
      select false, p.full_name, pp.created_at,
        jsonb_build_object('id', p.id, 'full_name', p.full_name,
          'since', to_char(pp.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
          'gender', (select a.value #>> '{}' from public.admin_answers a
                     join public.admin_fields f on f.id = a.field
                     where a.person = p.id and f.key = 'gender'))
      from public.person_powers pp join public.profiles p on p.id = pp.person and p.closed_at is null
      where pp.power = 'titles' and pp.can_edit and pp.event is null
        and not app.is_app_admin(p.id)
    ) x), '[]'::jsonb);
end;
$$;
comment on function public.grant_right_list() is 'P0.35: the app admin, then everyone given the right to grant, since when.';
revoke all on function public.grant_right_list() from public;
grant execute on function public.grant_right_list() to authenticated;

create function public.give_grant_right(person uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
#variable_conflict use_column
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Only the app admin gives the right to grant' using errcode = '42501';
  end if;
  if not exists (select 1 from public.profiles p where p.id = give_grant_right.person and p.closed_at is null) then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  insert into public.person_powers (person, power, event, can_view, can_edit, granted_by)
  values (give_grant_right.person, 'titles', null, true, true, (select auth.uid()))
  on conflict (person, power, coalesce(event, '00000000-0000-0000-0000-000000000000'))
  do update set can_view = true, can_edit = true, granted_by = excluded.granted_by;
end;
$$;
comment on function public.give_grant_right(uuid) is 'P0.35: let someone give titles and powers (Titles and powers, view and edit).';
revoke all on function public.give_grant_right(uuid) from public;
grant execute on function public.give_grant_right(uuid) to authenticated;

create function public.take_grant_right(person uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Only the app admin takes the right to grant back' using errcode = '42501';
  end if;
  -- Titles and powers they already gave stay; they can't give new ones.
  delete from public.person_powers pp
  where pp.person = take_grant_right.person and pp.power = 'titles' and pp.event is null;
end;
$$;
comment on function public.take_grant_right(uuid) is 'P0.35: take the right to grant back; what they gave stays.';
revoke all on function public.take_grant_right(uuid) from public;
grant execute on function public.take_grant_right(uuid) to authenticated;
