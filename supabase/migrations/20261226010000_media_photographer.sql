-- P5.02 (abdallah, 23 Dec): the photographer can be any member, not only the media team, and
-- a name typed before is offered again. Members are found with find_people; the names come
-- with the form, the last used first.
do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.media_upload_form()', '''pictures_limit'', app.upload_limit(''pictures'')',
     '''names'', (select jsonb_agg(n.name order by n.last desc, n.name)
                from (select (array_agg(i.photographer_name order by i.created_at desc))[1] as name, max(i.created_at) as last
                        from public.media_items i where i.photographer_name is not null
                       group by app.plain(i.photographer_name) order by 2 desc limit 300) n),
    ''pictures_limit'', app.upload_limit(''pictures'')'),
    ('public.media_add(uuid, jsonb)', '-- Only someone of the media team, or the uploader, is credited by their account.',
     '-- Any member is credited by their account, a closed one no more.'),
    ('public.media_add(uuid, jsonb)', 'took <> viewer and not app.holds(took, ''pictures'', true, null)',
     'not exists (select 1 from public.profiles x where x.id = took and x.closed_at is null)'),
    ('public.media_add(uuid, jsonb)', 'Not on the media team', 'Not a member')) v (fn, old, new)
  loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if now_is = was then raise exception '% is not the one expected', f.fn; end if;
    execute now_is;
  end loop;
end;
$do$;
