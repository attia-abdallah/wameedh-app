-- P0.34 Titles (PC 34:4293 to 134:23122, phone 455:11340 to 455:12684): the titles with
-- who holds them, and an editor: name, shown on the board, the powers it comes with.
-- Titles are the app admin's (the policies of 20261212040000_powers); these functions
-- check it again and do each change in one transaction, written to the log by the
-- tables' audit triggers.
--
-- * The App admin title is not listed: it is the club account's, never edited.
-- * Titles with every power (President) list "all powers"; their powers aren't edited.
-- * App admin, President and Member can't be deleted: the app relies on them.
-- * Holders count every open account holding it, club-wide or for one event.

create function public.titles_overview()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Titles are the app admin''s' using errcode = '42501';
  end if;
  return coalesce((
    with holders as (
      select distinct h.title, h.person, p.full_name
      from public.title_holders h join public.profiles p on p.id = h.person and p.closed_at is null
    )
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
      'id', t.id, 'builtin', t.builtin, 'name', t.name, 'on_board', t.on_board,
      'all_powers', t.all_powers, 'per_workshop', t.per_workshop,
      'protected', t.builtin in ('president', 'member'),
      'holders', (select count(*) from holders x where x.title = t.id),
      'holder', (select min(x.full_name) from holders x where x.title = t.id
                 having count(*) = 1),
      'powers', coalesce((
        select jsonb_agg(jsonb_build_object('key', tp.power, 'view', tp.can_view, 'edit', tp.can_edit)
          order by p.sort)
        from public.title_powers tp join public.powers p on p.key = tp.power
        where tp.title = t.id), '[]'::jsonb)))
      order by t.sort, lower(t.name))
    from public.titles t
    where t.builtin is distinct from 'app_admin'), '[]'::jsonb);
end;
$$;
comment on function public.titles_overview() is 'P0.34: every title but App admin, with its holders and powers.';
revoke all on function public.titles_overview() from public;
grant execute on function public.titles_overview() to authenticated;

-- Creates (id null) or changes a title. powers: [{"key": "pictures", "view": true, "edit": true}, ...]
-- Returns the title's id and how many hold it.
create function public.save_title(id uuid, name text, on_board boolean, powers jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
#variable_conflict use_column
declare
  t_id uuid := save_title.id;
  every boolean;
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Titles are the app admin''s' using errcode = '42501';
  end if;
  if save_title.name is null or btrim(save_title.name) = '' then
    raise exception 'Give the title a name' using errcode = '22023';
  end if;
  if t_id is null then
    insert into public.titles (name, on_board) values (btrim(save_title.name), save_title.on_board)
    returning public.titles.id into t_id;
    every := false;
  else
    update public.titles t set name = btrim(save_title.name), on_board = save_title.on_board
    where t.id = t_id and t.builtin is distinct from 'app_admin'
    returning t.all_powers into every;
    if not found then
      raise exception 'No such title' using errcode = 'P0002';
    end if;
  end if;
  -- A title with every power has no list to change.
  if not every then
    delete from public.title_powers tp where tp.title = t_id;
    insert into public.title_powers (title, power, can_view, can_edit)
    select t_id, x ->> 'key', coalesce((x ->> 'view')::boolean, false), coalesce((x ->> 'edit')::boolean, false)
    from jsonb_array_elements(coalesce(save_title.powers, '[]'::jsonb)) as x
    where coalesce((x ->> 'view')::boolean, false) or coalesce((x ->> 'edit')::boolean, false);
  end if;
  return jsonb_build_object('id', t_id, 'holders', (
    select count(distinct h.person) from public.title_holders h
    join public.profiles p on p.id = h.person and p.closed_at is null
    where h.title = t_id));
end;
$$;
comment on function public.save_title(uuid, text, boolean, jsonb) is 'P0.34: create or change a title and the powers it comes with, at once.';
revoke all on function public.save_title(uuid, text, boolean, jsonb) from public;
grant execute on function public.save_title(uuid, text, boolean, jsonb) to authenticated;

create function public.delete_title(id uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not app.is_app_admin((select auth.uid())) then
    raise exception 'Titles are the app admin''s' using errcode = '42501';
  end if;
  if exists (select 1 from public.titles t where t.id = delete_title.id
             and t.builtin in ('app_admin', 'president', 'member')) then
    raise exception 'This title can''t be deleted' using errcode = '42501';
  end if;
  -- Holders lose it and the powers it gave; powers given one by one stay.
  delete from public.titles t where t.id = delete_title.id;
end;
$$;
comment on function public.delete_title(uuid) is 'P0.34: delete a title; its holders lose it and the powers it gave.';
revoke all on function public.delete_title(uuid) from public;
grant execute on function public.delete_title(uuid) to authenticated;
