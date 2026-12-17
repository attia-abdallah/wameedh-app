-- P1.23 Publish (Figma 59:4298, 59:4414, 140:14662, 140:14786), vision 7: the missing-info
-- check never blocks; publishing anyway is always possible. A workshop gets its web address
-- (wameedh.tech/w/<slug>) the first time it's published, from its name; it keeps it after.
-- * Publishing needs the right to edit the workshop (the workshops power, or its creator).
-- * Answers the address and how many accounts can see it now. A workshop published without
--   an audience is seen by every account (decided 17 Dec, recorded in for-abdallah).
-- The audit log (vision 22) records publishing once the log exists.

alter table public.workshops add column slug text unique
  check (slug is null or slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$');

-- "Embedded Systems" → "embedded-systems"; a name without Latin letters or digits (an
-- Arabic name) becomes "workshop"; a taken one gets -2, -3, …
create function app.workshop_slug(name text, w uuid)
returns text
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  base text := btrim(regexp_replace(translate(lower(name), 'àâäáãåçéèêëíìîïñóòôöõúùûüýÿ', 'aaaaaaceeeeiiiinooooouuuuyy'), '[^a-z0-9]+', '-', 'g'), '-');
  s text;
  n int := 1;
begin
  if base = '' then
    base := 'workshop';
  end if;
  base := btrim(left(base, 60), '-');
  s := base;
  while exists (select 1 from public.workshops x where x.slug = s and x.id <> w) loop
    n := n + 1;
    s := base || '-' || n;
  end loop;
  return s;
end;
$$;
revoke all on function app.workshop_slug(text, uuid) from public, anon, authenticated;

create function public.publish_workshop(workshop uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  w public.workshops;
  seen int;
begin
  perform app.must_edit_workshop(publish_workshop.workshop);
  update public.workshops x
     set published_at = coalesce(x.published_at, now()),
         slug = coalesce(x.slug, app.workshop_slug(x.name, x.id)),
         updated_at = now()
   where x.id = publish_workshop.workshop
  returning * into w;
  if w.audience is null then
    select count(*) into seen from public.profiles p where p.closed_at is null;
  else
    select count(*) into seen from public.profiles p
     where p.closed_at is null and app.audience_can(p.id, w.audience, false);
  end if;
  return jsonb_build_object('slug', w.slug, 'see', seen);
end;
$$;
comment on function public.publish_workshop(uuid) is 'P1.23: publishes a draft; gives back its address and how many can see it.';
revoke all on function public.publish_workshop(uuid) from public, anon;
grant execute on function public.publish_workshop(uuid) to authenticated;
