-- P6.20 and P6.21 Our members' projects (R67): chosen work of the best members. Each is written
-- like a result (P6.05), with the same pictures, files and parts: `event` is its title, `day` its
-- year, `work` its kind. The same power, `club_posts`, adds, orders, shows and hides them.

alter table public.achievements
  -- Null: a result. Otherwise a member's project: its kind, 'bachelor' or words of their own, or ''.
  add column work text check (length(work) <= 60),
  add column place int;
create index achievements_work on public.achievements (place) where work is not null;
comment on column public.achievements.work is 'P6.21: a member''s project and its kind; null for a result.';

do $do$
declare
  k record;
  was text;
begin
  for k in select * from (values
    (1, 'app.achievement_row(public.achievements)', $a$'project', a.project,$a$, $b$'project', a.project, 'work', a.work,$b$),
    -- The results, and the projects in the order they were put in.
    (2, 'public.achievements_home()', $a$from public.achievements a where app.sees_achievement(me, a)), '[]'::jsonb)$a$,
      $b$from public.achievements a where a.work is null and app.sees_achievement(me, a)), '[]'::jsonb), 'works', coalesce((
    select jsonb_agg(app.achievement_row(a) order by a.place, a.created_at desc, a.id)
      from public.achievements a where a.work is not null and app.sees_achievement(me, a)), '[]'::jsonb)$b$),
    (3, 'public.achievement_page(uuid)', 'where o.day is not null and o.result is not null',
      'where a.work is null and o.work is null and o.day is not null and o.result is not null'),
    (4, 'public.public_profile(uuid)', $a$'part', x.part)$a$, $b$'part', x.part, 'work', r.work)$b$),
    -- A new project stands first.
    (5, 'public.save_achievement(jsonb)', $a$or not app.valid_attached(the_files)$a$,
      $b$or not app.valid_attached(the_files) or length(btrim(coalesce(entry ->> 'work', ''))) > 60$b$),
    (6, 'public.save_achievement(jsonb)', 'audience, published_at, created_by)', 'audience, published_at, created_by, work, place)'),
    (7, 'public.save_achievement(jsonb)', $a$case when (entry ->> 'publish')::boolean then now() end, me)$a$,
      $b$case when (entry ->> 'publish')::boolean then now() end, me, btrim(entry ->> 'work'),
      case when entry ->> 'work' is not null then (select coalesce(min(o.place), 1) - 1 from public.achievements o where o.work is not null) end)$b$),
    (8, 'public.save_achievement(jsonb)', 'audience = excluded.audience,', 'audience = excluded.audience, work = coalesce(excluded.work, a.work),'),
    -- The log says it is a project. Its place in the list isn't a change of it.
    (9, 'app.audit_json(uuid)', $a$when l.subject = 'achievements' then case l.action$a$,
      $b$when l.subject = 'achievements' and coalesce(l.new, l.old) ->> 'work' is not null then case l.action
          when 'insert' then 'work_added'
          when 'delete' then 'work_deleted'
          else case when l.old ->> 'published_at' is null and l.new ->> 'published_at' is not null then 'work_shown'
                    when l.old ->> 'published_at' is not null and l.new ->> 'published_at' is null then 'work_hidden'
                    when l.old - 'updated_at' - 'place' <> l.new - 'updated_at' - 'place' then 'work_changed' end end
        when l.subject = 'achievements' then case l.action$b$)) v (n, f, a, b) order by n
  loop
    was := replace(pg_get_functiondef(k.f::regprocedure), E'\r', '');
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception '% has changed: %', k.f, left(k.a, 60); end if;
    execute replace(was, k.a, k.b);
  end loop;
end;
$do$;

create function public.show_member_work(work uuid, shown boolean)
returns void language plpgsql volatile security definer set search_path = ''
as $$
begin
  if not app.posts_for_club((select auth.uid())) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  update public.achievements a set published_at = case when show_member_work.shown then coalesce(a.published_at, now()) end
   where a.id = show_member_work.work and a.work is not null;
  if not found then
    raise exception 'No such project' using errcode = 'P0002';
  end if;
end;
$$;
comment on function public.show_member_work(uuid, boolean) is 'P6.21: shows a member''s project, or hides it.';

-- One added meanwhile by somebody else stays above those named.
create function public.order_member_works(works uuid[])
returns void language plpgsql volatile security definer set search_path = ''
as $$
begin
  if not app.posts_for_club((select auth.uid())) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  with n as (
    select a.id, row_number() over (order by array_position(order_member_works.works, a.id) nulls first, a.place, a.created_at desc, a.id) as at
      from public.achievements a where a.work is not null)
  update public.achievements a set place = n.at from n where n.id = a.id and a.place is distinct from n.at;
end;
$$;
comment on function public.order_member_works(uuid[]) is 'P6.21: the order of the members'' projects.';
revoke all on function public.show_member_work(uuid, boolean), public.order_member_works(uuid[]) from public, anon;
grant execute on function public.show_member_work(uuid, boolean), public.order_member_works(uuid[]) to authenticated;
