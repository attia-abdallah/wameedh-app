-- P5.02, P5.03 and P5.04 (abdallah, 23 Dec): "Who can see it" can also be a list of people,
-- picked by name. Like the other answers, whoever runs Media sees the picture too, and it
-- shows to the people picked once it's reviewed.
alter table public.media_items drop constraint media_items_shared_with_check;
alter table public.media_items add constraint media_items_shared_with_check
  check (shared_with in ('album', 'board', 'media', 'admin', 'people'));

create table public.media_seen_by (
  id uuid primary key default app.uuid_v7(),
  item uuid not null references public.media_items (id) on delete cascade,
  person uuid not null references public.profiles (id) on delete cascade,
  added_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  unique (item, person)
);
create index media_seen_by_person on public.media_seen_by (person);
create index media_seen_by_added_by on public.media_seen_by (added_by);
comment on table public.media_seen_by is 'P5.04: the people who see a picture shared with specific people.';
alter table public.media_seen_by enable row level security;
revoke all on public.media_seen_by from anon, authenticated, service_role;

create function app.seen_by(item uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_agg(jsonb_build_object('id', p.id, 'name', p.full_name) order by s.created_at, s.id)
    from public.media_seen_by s join public.profiles p on p.id = s.person
   where s.item = seen_by.item;
$$;
comment on function app.seen_by(uuid) is 'The people a picture is shared with by name; null when it isn''t.';
revoke all on function app.seen_by(uuid) from public, anon, authenticated;

-- Once who sees them is written: keeps the list only for "specific people", never empty.
create function app.keep_seen_by(items uuid[], people jsonb, viewer uuid)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  who uuid[];
begin
  if exists (select 1 from public.media_items i where i.id = any (items) and i.shared_with = 'people') then
    select array_agg(p.id) into who from public.profiles p
     where p.id in (select (x ->> 'id')::uuid from jsonb_array_elements(coalesce(people, '[]'::jsonb)) x);
    if coalesce(cardinality(who), 0) not between 1 and 200 then
      raise exception 'Between 1 and 200 people' using errcode = '22023';
    end if;
  end if;
  delete from public.media_seen_by s where s.item = any (items) and s.person <> all (coalesce(who, '{}'));
  insert into public.media_seen_by (item, person, added_by)
    select i, p, viewer from unnest(items) i cross join unnest(who) p
    on conflict (item, person) do nothing;
end;
$$;
comment on function app.keep_seen_by(uuid[], jsonb, uuid) is 'P5.04: writes the people pictures are shared with by name.';
revoke all on function app.keep_seen_by(uuid[], jsonb, uuid) from public, anon, authenticated;

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('app.sees_media(uuid, public.media_items)', '    when item.shared_with = ''board'' then exists (',
     '    when item.shared_with = ''people'' then exists (
      select 1 from public.media_seen_by s where s.item = sees_media.item.id and s.person = sees_media.person)
    when item.shared_with = ''board'' then exists ('),
    ('public.media_item(uuid)', '''shared_with'', i.shared_with,', '''shared_with'', i.shared_with, ''seen_by'', app.seen_by(i.id),'),
    ('public.media_review(uuid, uuid)', '''shared_with'', i.shared_with,', '''shared_with'', i.shared_with, ''seen_by'', app.seen_by(i.id),'),
    ('public.media_mark(uuid[], jsonb)', '  if change ?| array[''comment'', ''say''] then',
     '  if change ? ''shared_with'' then
    perform app.keep_seen_by(items, change -> ''seen_by'', me);
  end if;
  if change ?| array[''comment'', ''say''] then'),
    ('public.media_add(uuid, jsonb)', '    returning id into made;',
     '    returning id into made;
  perform app.keep_seen_by(array[made], item -> ''seen_by'', viewer);')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
