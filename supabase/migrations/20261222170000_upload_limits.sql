-- P5.14 Upload limits (R130; phone 381:33505, PC 381:33745): Settings, Media, Upload
-- limits. One limit for pictures and one for videos, each off or a size in MB or GB. Off:
-- members never see a size. A limit only applies to new uploads. For the app admin and
-- whoever they give the new "Media settings" power.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('media_settings', 52, false, 'media',
    '{"en": "Media settings", "fr": "Réglages des médias", "ar": "إعدادات الوسائط"}',
    '{"en": "Set the largest picture and video people can upload.", "fr": "Fixer la taille maximale des photos et vidéos envoyées.", "ar": "تحديد أكبر حجم للصور والفيديوهات المرفوعة."}');

create table public.upload_limits (
  key text primary key check (key in ('pictures', 'videos')),
  -- Off keeps the size, so turning it on again shows the last one.
  limited boolean not null default false,
  size numeric(8, 2) check (size > 0),
  unit text not null check (unit in ('MB', 'GB')),
  check (not limited or size is not null)
);
comment on table public.upload_limits is 'P5.14: the largest picture and video people can upload; limited false is no limit.';
alter table public.upload_limits enable row level security;
revoke all on public.upload_limits from anon, authenticated;
insert into public.upload_limits (key, unit) values ('pictures', 'MB'), ('videos', 'GB');

create trigger upload_limits_audit after update on public.upload_limits
  for each row execute function app.audit();

create function public.upload_limits()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'media_settings', false, null) then
    raise exception 'This needs the media settings power' using errcode = '42501';
  end if;
  return (select jsonb_object_agg(l.key, jsonb_strip_nulls(jsonb_build_object(
            'limited', l.limited, 'size', trim_scale(l.size), 'unit', l.unit)))
          from public.upload_limits l);
end;
$$;
comment on function public.upload_limits() is 'P5.14: the two limits, for the media settings power.';
revoke all on function public.upload_limits() from public, anon;
grant execute on function public.upload_limits() to authenticated;

-- limits: {"pictures": {"limited", "size", "unit"}, "videos": {...}}. A size left empty
-- with the limit off keeps the last one.
create function public.save_upload_limits(limits jsonb)
returns void
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  k text;
  l jsonb;
begin
  if me is null or not app.holds(me, 'media_settings', true, null) then
    raise exception 'This needs the media settings power' using errcode = '42501';
  end if;
  foreach k in array array['pictures', 'videos'] loop
    l := limits -> k;
    if l is null or jsonb_typeof(l -> 'limited') is distinct from 'boolean'
       or coalesce(l ->> 'unit', '') not in ('MB', 'GB')
       or ((l ->> 'limited')::boolean and jsonb_typeof(l -> 'size') is distinct from 'number')
       or (jsonb_typeof(l -> 'size') = 'number'
           and ((l ->> 'size')::numeric < 0.01 or (l ->> 'size')::numeric > 99999)) then
      raise exception 'Not a size' using errcode = '22023';
    end if;
    update public.upload_limits u
       set limited = (l ->> 'limited')::boolean,
           size = coalesce((l ->> 'size')::numeric, u.size),
           unit = l ->> 'unit'
     where u.key = k;
  end loop;
end;
$$;
comment on function public.save_upload_limits(jsonb) is 'P5.14 Save: the limits for new uploads.';
revoke all on function public.save_upload_limits(jsonb) from public, anon;
grant execute on function public.save_upload_limits(jsonb) to authenticated;

-- For the server functions: whether this person may see how full the club Drive is.
create function public.sees_media_settings(viewer uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select app.holds(viewer, 'media_settings', false, null)
$$;
comment on function public.sees_media_settings(uuid) is 'P5.14: the server asks before reading the club Drive''s used space.';
revoke all on function public.sees_media_settings(uuid) from public, anon, authenticated;
grant execute on function public.sees_media_settings(uuid) to service_role;
