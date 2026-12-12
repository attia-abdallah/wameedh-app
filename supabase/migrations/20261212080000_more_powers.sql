-- More powers (abdallah, 12 Dec: "if something is about powers that don't exist yet and
-- should exist, create them, integrate them and give them to the app admin"). The first
-- catalogue held the 9 powers P0.33 draws; these come from the vision (5.3) and the
-- screen map's Manage list, so every Manage tool has its power. Each still has a view
-- part and an edit part. The app admin holds every power through app.holds, new ones
-- included, with nothing to grant.
--
-- A group for each power, so P0.33 can list them under headings and People can hold
-- several elements (abdallah, 12 Dec: changing an account's email is an element under
-- People that can be given to some and not others).

alter table public.powers add column grp text not null default 'workshops'
  check (grp in ('workshops', 'people', 'media', 'club', 'operations'));
comment on column public.powers.grp is 'The heading P0.33 lists the power under.';

update public.powers set grp = case key
  when 'workshops' then 'workshops'
  when 'attendance' then 'workshops'
  when 'people' then 'people'
  when 'titles' then 'people'
  when 'points' then 'people'
  when 'pictures' then 'media'
  when 'club_posts' then 'club'
  when 'inventory' then 'operations'
  when 'pardon_loan' then 'operations'
end;

insert into public.powers (key, sort, per_event, grp) values
  -- Manage, Certificates (phase 4): make, edit, confirm and hold certificates
  -- (P4.02, P4.09, P4.10); designs (P4.01, the media team); feedback answers (P4.12).
  ('certificates', 15, true, 'workshops'),
  ('feedback', 16, true, 'workshops'),
  ('certificate_designs', 55, false, 'media'),
  -- People: change the email of an account (P0.31, someone who lost their email comes
  -- to the admins), give stars and confirm badges (vision 6.2), timetables and
  -- availability (P7.09).
  ('change_email', 35, false, 'people'),
  ('badges', 92, false, 'people'),
  ('schedules', 94, false, 'people'),
  -- Club: projects and their applications, opportunities, the About and sponsor pages.
  ('projects', 62, false, 'club'),
  ('opportunities', 64, false, 'club'),
  ('club_pages', 66, false, 'club'),
  -- Operations: club tickets (P7.12), contacts (P7.04), official papers (P7.07), and the
  -- audit log (P0.39).
  ('tickets', 72, false, 'operations'),
  ('contacts', 74, false, 'operations'),
  ('archive', 76, false, 'operations'),
  ('audit_log', 98, false, 'operations');
