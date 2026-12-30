-- R46: certificates have four separate powers. `certificates` sees them and edits them,
-- `certificates_create` makes one by hand, `certificates_confirm` confirms, holds and sends
-- again; designs were apart already. Nothing changes for whoever held them: they get the two
-- new ones, and the app admin parts them in the app. Withdrawing stays the app admin's alone.

insert into public.powers (key, sort, per_event, grp, name, description) values
  ('certificates_create', 15, true, 'workshops',
    '{"en": "Create certificates", "fr": "Créer des certificats", "ar": "إنشاء الشهادات"}',
    '{"en": "Making a certificate by hand, for a person or a team.", "fr": "Créer un certificat à la main, pour une personne ou une équipe.", "ar": "إنشاء شهادة يدويا لشخص أو لفريق."}'),
  ('certificates_confirm', 15, true, 'workshops',
    '{"en": "Confirm certificates", "fr": "Confirmer les certificats", "ar": "تأكيد الشهادات"}',
    '{"en": "Confirming and holding certificates, and sending a corrected one again.", "fr": "Confirmer et retenir les certificats, et renvoyer un certificat corrigé.", "ar": "تأكيد الشهادات وتعليقها وإعادة إرسال المصححة منها."}');
update public.powers set
  name = '{"en": "See and edit certificates", "fr": "Voir et modifier les certificats", "ar": "عرض الشهادات وتعديلها"}',
  description = '{"en": "Seeing them, fixing a name, and what the check page shows.", "fr": "Les voir, corriger un nom, et ce que montre la page de vérification.", "ar": "عرضها وتصحيح اسم وما تعرضه صفحة التحقق."}'
 where key = 'certificates';

insert into public.title_powers (title, power, can_view, can_edit)
select tp.title, k.key, true, true from public.title_powers tp, (values ('certificates_create'), ('certificates_confirm')) k (key)
 where tp.power = 'certificates' and tp.can_edit
on conflict do nothing;
insert into public.person_powers (person, power, event, can_view, can_edit, granted_by)
select pp.person, k.key, pp.event, true, true, pp.granted_by
  from public.person_powers pp, (values ('certificates_create'), ('certificates_confirm')) k (key)
 where pp.power = 'certificates' and pp.can_edit
on conflict do nothing;
-- Editing was unticked from their title: so are these.
insert into public.person_power_cuts (person, power, event, no_view, no_edit, granted_by)
select c.person, k.key, c.event, true, true, c.granted_by
  from public.person_power_cuts c, (values ('certificates_create'), ('certificates_confirm')) k (key)
 where c.power = 'certificates' and c.no_edit
on conflict do nothing;

create function app.creates_certificates(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select creates_certificates.person is not null
     and coalesce(app.holds(creates_certificates.person, 'certificates_create', true, creates_certificates.w), false);
$$;

create function app.decides_certificates(person uuid, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select decides_certificates.person is not null
     and coalesce(app.holds(decides_certificates.person, 'certificates_confirm', true, decides_certificates.w), false);
$$;

-- Whoever makes or confirms them sees them.
create or replace function app.confirms(person uuid, edit boolean, w uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select confirms.person is not null and (coalesce(app.holds(confirms.person, 'certificates', true, confirms.w), false)
    or (not confirms.edit and (coalesce(app.holds(confirms.person, 'certificates', false, confirms.w), false)
      or app.creates_certificates(confirms.person, confirms.w) or app.decides_certificates(confirms.person, confirms.w))));
$$;

-- A picture on one certificate, or on the page of a new one, is design work: only pictures
-- that were there already, or are on a design, go without that power.
create function app.may_place_images(person uuid, layout jsonb, had jsonb)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(app.holds(may_place_images.person, 'certificate_designs', true, null), false)
    or not exists (
      select 1 from jsonb_path_query(may_place_images.layout, '$.zones[*] ? (@.kind == "image")') z
       where not jsonb_path_exists(coalesce(may_place_images.had, '{}'), '$.zones[*].file ? (@ == $f)', jsonb_build_object('f', z -> 'file'))
         and not exists (select 1 from public.certificate_designs d
                          where jsonb_path_exists(d.layout, '$.zones[*].file ? (@ == $f)', jsonb_build_object('f', z -> 'file'))));
$$;

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.decide_certificates(uuid[], text)', 'app.confirms(me, true, c.workshop)', 'app.decides_certificates(me, c.workshop)'),
    ('public.send_certificate_again(uuid)', 'app.confirms(me, true, c.workshop)', 'app.decides_certificates(me, c.workshop)'),
    ('public.add_certificate(uuid, text, text, text, uuid, text, text, text)', 'app.confirms(me, true, w.id)', 'app.creates_certificates(me, w.id)'),
    ('public.add_team_certificates(uuid)', 'coalesce(app.confirms(me, true, add_team_certificates.workshop), false)', 'app.creates_certificates(me, add_team_certificates.workshop)'),
    ('public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb, jsonb, jsonb)', 'app.confirms(me, true, null)', 'app.creates_certificates(me, null)'),
    ('public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb, jsonb, jsonb)', 'if zones is not null and not app.is_certificate_layout(zones) then',
     $b$if zones is not null and not app.may_place_images(me, zones, null) then
      raise exception 'Pictures need the designs power' using errcode = '42501';
    end if;
    if zones is not null and not app.is_certificate_layout(zones) then$b$),
    -- For no event it is given at once by whoever may confirm too; otherwise it waits.
    ('public.create_certificate(text, text, uuid, uuid, uuid, text, text, text, jsonb, jsonb, jsonb)', 'if w.id is null then', 'if w.id is null and app.decides_certificates(me, null) then'),
    ('public.save_certificate(uuid, text, text, uuid, jsonb)', 'if c.state = ''withdrawn'' then',
     $b$if save_certificate.layout is not null and not app.may_place_images(me, save_certificate.layout, app.certificate_now(c) -> 'layout') then
    raise exception 'Pictures need the designs power' using errcode = '42501';
  end if;
  if c.state = 'withdrawn' then$b$),
    ('public.workshop_certificates(uuid)', $a$'may_withdraw', app.is_app_admin(me),$a$,
     $b$'may_withdraw', app.is_app_admin(me), 'may_create', app.creates_certificates(me, w.id), 'may_confirm', app.decides_certificates(me, w.id),$b$),
    ('public.all_certificates()', $a$'may_create', edits,$a$, $b$'may_create', creates, 'may_confirm', confirms_all,$b$),
    ('public.all_certificates()', $a$'workshops', case when edits then$a$, $b$'workshops', case when creates then$b$),
    ('public.all_certificates()', $a$'designs', case when edits then$a$, $b$'designs', case when creates then$b$),
    ('public.all_certificates()', $a$'fonts', case when edits then$a$, $b$'fonts', case when creates then$b$),
    ('public.all_certificates()', E'  edited uuid[];\n', E'  edited uuid[];\n  decided uuid[];\n  creates boolean := app.creates_certificates(me, null);\n  confirms_all boolean := app.decides_certificates(me, null);\n'),
    ('public.all_certificates()', '  return jsonb_build_object(',
     E'  select coalesce(array_agg(w.id), ''{}'') into decided from public.workshops w where confirms_all or app.decides_certificates(me, w.id);\n  return jsonb_build_object('),
    ('public.all_certificates()', 'then edits else c.workshop = any (edited) end,',
     $b$then edits else c.workshop = any (edited) end,
               'may_confirm', case when c.workshop is null then confirms_all else c.workshop = any (decided) end,$b$),
    -- What is sent while making one.
    ('public.check_page_file_place(uuid, uuid)', 'app.confirms(viewer, true, check_page_file_place.workshop)',
     '(app.confirms(viewer, true, check_page_file_place.workshop) or app.creates_certificates(viewer, check_page_file_place.workshop))'),
    ('public.check_page_files_unused(uuid, uuid, uuid[], boolean)', 'app.confirms(viewer, true, check_page_files_unused.workshop)',
     '(app.confirms(viewer, true, check_page_files_unused.workshop) or app.creates_certificates(viewer, check_page_files_unused.workshop))')
  ) v (fn, old, new) loop
    was := pg_get_functiondef(f.fn::regprocedure);
    now_is := replace(was, f.old, f.new);
    if length(was) - length(replace(was, f.old, '')) <> length(f.old) then
      raise exception '% isn''t as expected: %', f.fn, f.old;
    end if;
    execute now_is;
  end loop;
end;
$do$;

revoke all on function app.creates_certificates(uuid, uuid), app.decides_certificates(uuid, uuid), app.may_place_images(uuid, jsonb, jsonb)
  from public, anon, authenticated, service_role;
