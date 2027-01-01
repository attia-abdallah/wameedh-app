-- P6.23 News (R133, R136): a front page for the club. Whoever has the club's posts writes: a title,
-- formatted text, a picture on top, and who sees it, the members or everyone (and wameedh.tech).

create table public.news (
  id uuid primary key default app.uuid_v7(),
  title text not null check (length(btrim(title)) between 1 and 120),
  body jsonb not null default '[]' check (app.valid_blocks(body)),
  picture uuid references public.files (id) on delete set null,
  see text not null default 'anyone' check (see in ('members', 'anyone')),
  posted_at timestamptz not null default now(),
  posted_by uuid references public.profiles (id) on delete set null,
  updated_at timestamptz not null default now()
);
create index news_posted on public.news (posted_at desc);
create index news_picture on public.news (picture);
create index news_posted_by on public.news (posted_by);
create trigger news_touch before update on public.news for each row execute function app.touch_updated_at();
comment on table public.news is 'P6.23: what the club posts, the latest on top.';

-- No foreign key to the post: a file is sent before a new one is posted.
create table public.news_files (
  file uuid primary key references public.files (id) on delete cascade,
  news uuid not null,
  sent_at timestamptz not null default now()
);
create index news_files_news on public.news_files (news);
comment on table public.news_files is 'P6.23: the pictures and videos sent for a post.';
alter table public.news enable row level security;
alter table public.news_files enable row level security;
revoke all on public.news, public.news_files from public, anon, authenticated, service_role;

do $do$
declare
  was text := (select pg_get_constraintdef(c.oid) from pg_constraint c
                where c.conname = 'files_purpose_check' and c.conrelid = 'public.files'::regclass);
  now_is text := replace(was, '''achievement_file''::text', '''achievement_file''::text, ''news_file''::text');
begin
  if was is null or now_is = was then raise exception 'files_purpose_check is not the one expected'; end if;
  alter table public.files drop constraint files_purpose_check;
  execute 'alter table public.files add constraint files_purpose_check ' || now_is;
end;
$do$;

create function app.sees_news(person uuid, n public.news)
returns boolean language sql stable security definer set search_path = ''
as $$
  select n.see = 'anyone' or (sees_news.person is not null and (app.in_club(sees_news.person) or app.posts_for_club(sees_news.person)
    or coalesce(app.holds(sees_news.person, 'club_posts', false, null), false)));
$$;
revoke all on function app.sees_news(uuid, public.news) from public, anon, authenticated;

-- {edits, limits, posts: [{id, title, day, body, picture, see}]}, the latest first.
create function public.news_page()
returns jsonb language plpgsql stable security definer set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  edits boolean := app.posts_for_club(me);
begin
  return case when edits then jsonb_build_object('edits', true,
      'limits', jsonb_strip_nulls(jsonb_build_object('pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos'))))
    else '{}'::jsonb end || jsonb_build_object('posts', coalesce((
    select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('id', n.id, 'title', n.title, 'day', to_char(n.posted_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
             'body', n.body, 'picture', n.picture, 'see', case when edits then n.see end)) order by n.posted_at desc, n.id desc)
      from (select * from public.news x where app.sees_news(me, x) order by x.posted_at desc, x.id desc limit 300) n), '[]'::jsonb));
end;
$$;
comment on function public.news_page() is 'P6.23: the posts somebody sees, a visitor too.';

-- A new one's id is made on the device: sent twice, it is posted once. {id, title, body, picture,
-- see}. Changed, it keeps its day. Errors: 42501, 22023.
create function public.save_news(entry jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
#variable_conflict use_variable
declare
  me uuid := (select auth.uid());
  it uuid := (entry ->> 'id')::uuid;
  the_title text := btrim(coalesce(entry ->> 'title', ''));
  the_body jsonb := coalesce(nullif(entry -> 'body', 'null'), '[]');
  the_picture uuid := (entry ->> 'picture')::uuid;
begin
  if not app.posts_for_club(me) then
    raise exception 'Not yours to write' using errcode = '42501';
  end if;
  if it is null or length(the_title) not between 1 and 120 or not coalesce(app.valid_blocks(the_body), false)
     or coalesce(entry ->> 'see', '') not in ('members', 'anyone') then
    raise exception 'A post needs its title' using errcode = '22023';
  end if;
  if exists (select 1 from (select b ->> 'file' as f from jsonb_array_elements(the_body) b where b ? 'file'
                            union all select the_picture::text where the_picture is not null) s
              where not exists (select 1 from public.news_files x where x.news = it and x.file::text = s.f)) then
    raise exception 'Not files sent for it' using errcode = '22023';
  end if;
  if the_picture is not null and not exists (select 1 from public.files f where f.id = the_picture and f.mime like 'image/%') then
    raise exception 'The one on top is a picture' using errcode = '22023';
  end if;
  insert into public.news as n (id, title, body, picture, see, posted_by) values (it, the_title, the_body, the_picture, entry ->> 'see', me)
  on conflict (id) do update set title = excluded.title, body = excluded.body, picture = excluded.picture, see = excluded.see;
  return it;
end;
$$;
comment on function public.save_news(jsonb) is 'P6.23: posts, or changes a post.';
revoke all on function public.news_page(), public.save_news(jsonb) from public, anon;
grant execute on function public.news_page() to anon, authenticated;
grant execute on function public.save_news(jsonb) to authenticated;

-- The functions below are the server's: it says who is asking ------------------------------

create function public.news_file_place(viewer uuid, news uuid, task uuid default null)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_build_object('name', coalesce((select n.title from public.news n where n.id = news_file_place.news), 'New post'),
           'pictures', app.upload_limit('pictures'), 'videos', app.upload_limit('videos'))
   where app.posts_for_club(news_file_place.viewer);
$$;
comment on function public.news_file_place(uuid, uuid, uuid) is 'P6.23: where a file goes and how big it may be; the server asks.';

create function public.news_file_add(viewer uuid, news uuid, task uuid, file jsonb)
returns uuid language plpgsql volatile security definer set search_path = ''
as $$
declare
  made uuid;
begin
  if not app.posts_for_club(viewer) then
    return null;
  end if;
  insert into public.files (drive_id, name, mime, size, purpose, owner)
  values (news_file_add.file ->> 'drive_id', news_file_add.file ->> 'name', news_file_add.file ->> 'mime',
          (news_file_add.file ->> 'size')::bigint, 'news_file', viewer)
  returning id into made;
  insert into public.news_files (file, news) values (made, news_file_add.news);
  return made;
end;
$$;
comment on function public.news_file_add(uuid, uuid, uuid, jsonb) is 'P6.23: records a file that was sent; the server asks.';

create function app.news_file_kept(file uuid, news uuid)
returns boolean language sql stable security definer set search_path = ''
as $$
  select exists (select 1 from public.news n where n.id = news_file_kept.news
                  and (n.picture = news_file_kept.file or n.body @> jsonb_build_array(jsonb_build_object('file', news_file_kept.file))));
$$;
revoke all on function app.news_file_kept(uuid, uuid) from public, anon, authenticated;

-- What a post has, for whoever sees it, a visitor included; before that, for who writes.
create function public.news_file_opens(viewer uuid, file uuid)
returns jsonb language sql stable security definer set search_path = ''
as $$
  select jsonb_strip_nulls(jsonb_build_object('file', f.drive_id, 'mime', f.mime, 'name', f.name))
    from public.news_files x join public.files f on f.id = x.file
   where x.file = news_file_opens.file
     and (app.posts_for_club(news_file_opens.viewer)
       or (app.news_file_kept(x.file, x.news) and exists (
             select 1 from public.news n where n.id = x.news and app.sees_news(news_file_opens.viewer, n))));
$$;
comment on function public.news_file_opens(uuid, uuid) is 'P6.23: where a file is, for who may open it; the server asks.';

create function public.news_files_unused(viewer uuid, news uuid, files uuid[] default '{}', gone boolean default false)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  asked uuid[] := coalesce(news_files_unused.files, '{}');
begin
  if not app.posts_for_club(viewer) then
    return null;
  end if;
  if news_files_unused.gone then
    delete from public.files f using public.news_files x
     where x.file = f.id and f.id = any (asked) and not app.news_file_kept(f.id, x.news);
    return '[]'::jsonb;
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('id', u.id, 'file', u.drive_id))
      from (select f.id, f.drive_id from public.news_files x join public.files f on f.id = x.file
             where ((x.news = news_files_unused.news and f.id = any (asked)) or x.sent_at < now() - interval '7 days')
               and not app.news_file_kept(f.id, x.news)
             order by x.sent_at limit 50) u), '[]'::jsonb);
end;
$$;
comment on function public.news_files_unused(uuid, uuid, uuid[], boolean) is 'P6.23: files that go to the Drive''s trash; the server asks.';

-- Its files first, then `gone`: the post.
create function public.news_delete(viewer uuid, task uuid, gone boolean default false)
returns jsonb language plpgsql volatile security definer set search_path = ''
as $$
declare
  sent uuid[];
begin
  if not app.posts_for_club(viewer) then
    return null;
  end if;
  perform 1 from public.news n where n.id = news_delete.task for update;
  select coalesce(array_agg(x.file), '{}') into sent from public.news_files x where x.news = news_delete.task;
  if not news_delete.gone then
    return coalesce((select jsonb_agg(jsonb_build_object('file', f.drive_id)) from public.files f where f.id = any (sent)), '[]'::jsonb);
  end if;
  perform set_config('request.jwt.claims', jsonb_build_object('sub', viewer, 'role', 'service_role')::text, true);
  delete from public.news n where n.id = news_delete.task;
  delete from public.files f where f.id = any (sent);
  return '[]'::jsonb;
end;
$$;
comment on function public.news_delete(uuid, uuid, boolean) is 'P6.23: deletes a post once its files are in the Drive''s trash; the server asks.';

revoke all on function public.news_file_place(uuid, uuid, uuid), public.news_file_add(uuid, uuid, uuid, jsonb), public.news_file_opens(uuid, uuid),
  public.news_files_unused(uuid, uuid, uuid[], boolean), public.news_delete(uuid, uuid, boolean) from public, anon, authenticated;
grant execute on function public.news_file_place(uuid, uuid, uuid), public.news_file_add(uuid, uuid, uuid, jsonb), public.news_file_opens(uuid, uuid),
  public.news_files_unused(uuid, uuid, uuid[], boolean), public.news_delete(uuid, uuid, boolean) to service_role;

create trigger news_audit after insert or update or delete on public.news for each row execute function app.audit();
do $do$
declare
  k record;
  was text := replace(pg_get_functiondef('app.audit_json(uuid)'::regprocedure), E'\r', '');
begin
  for k in select * from (values
    ('''place'', case l.subject when ''achievements'' then', '''place'', case l.subject when ''news'' then coalesce(l.new, l.old) ->> ''title'' when ''achievements'' then'),
    ('when l.subject = ''achievements'' and coalesce(l.new, l.old) ->> ''work'' is not null then case l.action',
     'when l.subject = ''news'' then case l.action when ''insert'' then ''news_posted'' when ''delete'' then ''news_deleted''
          else case when l.old - ''updated_at'' <> l.new - ''updated_at'' then ''news_changed'' end end
        when l.subject = ''achievements'' and coalesce(l.new, l.old) ->> ''work'' is not null then case l.action')) v (a, b)
  loop
    if (length(was) - length(replace(was, k.a, ''))) / length(k.a) <> 1 then raise exception 'audit_json has changed: %', left(k.a, 60); end if;
    was := replace(was, k.a, k.b);
  end loop;
  execute was;
end;
$do$;
