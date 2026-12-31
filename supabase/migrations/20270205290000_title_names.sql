-- A title's name in French and in Arabic (abdallah, 24 Dec). `name` is the English one and the
-- only one needed: where another is empty, people read the English. The app reads these once
-- (every signed-in person may read public.titles) and finds them by name, which is unique, so
-- what already answers a title's name stays as it is.
alter table public.titles
  add column name_fr text check (length(btrim(name_fr)) between 1 and 80),
  add column name_ar text check (length(btrim(name_ar)) between 1 and 80);
comment on column public.titles.name_fr is 'In French; null: the English name, or the app''s own translation of a built-in title.';
comment on column public.titles.name_ar is 'In Arabic; null: the English name, or the app''s own translation of a built-in title.';

-- An app that isn't updated yet doesn't send the two names: null leaves them, '' takes them off.
drop function public.save_title(uuid, text, boolean, jsonb);
create function public.save_title(id uuid, name text, on_board boolean, powers jsonb, fr text default null, ar text default null)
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
    insert into public.titles (name, on_board, name_fr, name_ar)
    values (btrim(save_title.name), save_title.on_board, nullif(btrim(save_title.fr), ''), nullif(btrim(save_title.ar), ''))
    returning public.titles.id into t_id;
    every := false;
  else
    update public.titles t set name = btrim(save_title.name), on_board = save_title.on_board,
      name_fr = case when save_title.fr is null then t.name_fr else nullif(btrim(save_title.fr), '') end,
      name_ar = case when save_title.ar is null then t.name_ar else nullif(btrim(save_title.ar), '') end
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
comment on function public.save_title(uuid, text, boolean, jsonb, text, text) is 'P0.34: create or change a title, its names and the powers it comes with, at once.';
revoke all on function public.save_title(uuid, text, boolean, jsonb, text, text) from public, anon;
grant execute on function public.save_title(uuid, text, boolean, jsonb, text, text) to authenticated;
