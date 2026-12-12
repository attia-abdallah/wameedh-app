-- Powers name themselves (abdallah, 12 Dec): every list of powers in the app reads the
-- catalogue, so a power's name lives next to it, in English, French and Arabic, with a
-- short description, and its group has a name too. A new power then shows up in the
-- app with its words and no new code. Names follow Figma P0.32 and P0.33; the
-- description is not drawn yet, so the app doesn't show it until Figma does.
-- Splitting powers into finer ones later is a migration that copies every grant to the
-- new parts, so nobody loses access.

create table public.power_groups (
  key text primary key check (key ~ '^[a-z_]+$'),
  sort int not null,
  name jsonb not null check (name ?& array['en', 'fr', 'ar'])
);
comment on table public.power_groups is 'P0.32, P0.33: the headings powers are listed under.';
alter table public.power_groups enable row level security;
create policy "power groups: everyone signed in reads them" on public.power_groups
  for select to authenticated using (true);
revoke insert, update, delete on public.power_groups from anon, authenticated;

-- Figma P0.32 groups: Workshops, People, Media (pictures and club page posts),
-- Operations; Club holds the club's other pages.
insert into public.power_groups (key, sort, name) values
  ('workshops', 10, '{"en": "Workshops", "fr": "Ateliers", "ar": "الورشات"}'),
  ('people', 20, '{"en": "People", "fr": "Personnes", "ar": "الأشخاص"}'),
  ('media', 30, '{"en": "Media", "fr": "Médias", "ar": "الإعلام"}'),
  ('club', 40, '{"en": "Club", "fr": "Club", "ar": "النادي"}'),
  ('operations', 50, '{"en": "Operations", "fr": "Opérations", "ar": "العمليات"}');

alter table public.powers drop constraint powers_grp_check;
update public.powers set grp = 'media' where key = 'club_posts';
alter table public.powers alter column grp drop default;
alter table public.powers add constraint powers_grp_fkey foreign key (grp) references public.power_groups (key);
alter table public.powers add column name jsonb, add column description jsonb;

update public.powers p set name = v.name::jsonb, description = v.description::jsonb
from (values
  ('workshops', '{"en": "Workshops and applicants", "fr": "Ateliers et candidats", "ar": "الورشات والمترشحون"}',
    '{"en": "Workshops and events, their applications and their team.", "fr": "Les ateliers et événements, leurs candidatures et leur équipe.", "ar": "الورشات والفعاليات وترشحاتها وفريقها."}'),
  ('attendance', '{"en": "Attendance", "fr": "Présences", "ar": "الحضور"}',
    '{"en": "Scanning tickets and marking who came.", "fr": "Scanner les tickets et noter qui est venu.", "ar": "مسح التذاكر وتسجيل من حضر."}'),
  ('certificates', '{"en": "Certificates", "fr": "Certificats", "ar": "الشهادات"}',
    '{"en": "Making, fixing, holding and confirming certificates.", "fr": "Créer, corriger, retenir et confirmer les certificats.", "ar": "إنشاء الشهادات وتصحيحها وتعليقها وتأكيدها."}'),
  ('feedback', '{"en": "Feedback", "fr": "Avis", "ar": "التقييمات"}',
    '{"en": "The feedback asked before a certificate, and its answers.", "fr": "Les avis demandés avant un certificat, et leurs réponses.", "ar": "التقييم المطلوب قبل الشهادة وإجاباته."}'),
  ('people', '{"en": "People and profile answers", "fr": "Personnes et réponses au profil", "ar": "الأشخاص وإجابات الملفات"}',
    '{"en": "Everyone''s profile, contacts and answers.", "fr": "Le profil, les contacts et les réponses de chacun.", "ar": "ملف كل شخص ووسائل تواصله وإجاباته."}'),
  ('change_email', '{"en": "Change an account''s email", "fr": "Changer l’e-mail d’un compte", "ar": "تغيير بريد حساب"}',
    '{"en": "For someone who lost their email and comes to the admins.", "fr": "Pour quelqu’un qui a perdu son e-mail et vient voir les admins.", "ar": "لمن فقد بريده وجاء إلى المشرفين."}'),
  ('titles', '{"en": "Titles and powers", "fr": "Titres et pouvoirs", "ar": "الألقاب والصلاحيات"}',
    '{"en": "Who holds which title and which powers.", "fr": "Qui a quel titre et quels pouvoirs.", "ar": "من يحمل أي لقب وأي صلاحيات."}'),
  ('points', '{"en": "Points", "fr": "Points", "ar": "النقاط"}',
    '{"en": "Points given by hand and the year recap.", "fr": "Les points donnés à la main et le bilan de l’année.", "ar": "النقاط الممنوحة يدويًا وحصاد السنة."}'),
  ('badges', '{"en": "Stars and badges", "fr": "Étoiles et badges", "ar": "النجوم والشارات"}',
    '{"en": "Giving stars and confirming badges.", "fr": "Donner des étoiles et confirmer les badges.", "ar": "منح النجوم وتأكيد الشارات."}'),
  ('schedules', '{"en": "Timetables", "fr": "Emplois du temps", "ar": "جداول التوقيت"}',
    '{"en": "Group timetables and when people are free.", "fr": "Les emplois du temps des groupes et les disponibilités.", "ar": "جداول الأفواج ومتى يكون الأشخاص متاحين."}'),
  ('pictures', '{"en": "Pictures and tags", "fr": "Photos et identifications", "ar": "الصور والإشارات"}',
    '{"en": "Uploading, hiding and tagging pictures.", "fr": "Ajouter, masquer et identifier des photos.", "ar": "رفع الصور وإخفاؤها والإشارة فيها."}'),
  ('certificate_designs', '{"en": "Certificate designs", "fr": "Modèles de certificats", "ar": "تصاميم الشهادات"}',
    '{"en": "Uploading and arranging certificate designs.", "fr": "Ajouter et mettre en page les modèles de certificats.", "ar": "رفع تصاميم الشهادات وترتيبها."}'),
  ('club_posts', '{"en": "Club page posts", "fr": "Publications de la page du club", "ar": "منشورات صفحة النادي"}',
    '{"en": "News and achievements on the club page.", "fr": "Les actualités et réalisations de la page du club.", "ar": "الأخبار والإنجازات في صفحة النادي."}'),
  ('projects', '{"en": "Projects and applications", "fr": "Projets et candidatures", "ar": "المشاريع والترشحات"}',
    '{"en": "The club''s projects and who joins them.", "fr": "Les projets du club et qui les rejoint.", "ar": "مشاريع النادي ومن ينضم إليها."}'),
  ('opportunities', '{"en": "Opportunities", "fr": "Opportunités", "ar": "الفرص"}',
    '{"en": "Internships, competitions and calls posted for members.", "fr": "Stages, compétitions et appels publiés pour les membres.", "ar": "التربصات والمسابقات والإعلانات المنشورة للأعضاء."}'),
  ('club_pages', '{"en": "About and sponsor pages", "fr": "Pages À propos et sponsors", "ar": "صفحتا من نحن والرعاة"}',
    '{"en": "The public pages about the club and its sponsors.", "fr": "Les pages publiques sur le club et ses sponsors.", "ar": "الصفحات العامة عن النادي ورعاته."}'),
  ('inventory', '{"en": "Inventory", "fr": "Inventaire", "ar": "المخزون"}',
    '{"en": "Components, loans and stock.", "fr": "Composants, prêts et stock.", "ar": "المكونات والإعارات والمخزون."}'),
  ('pardon_loan', '{"en": "Pardon a loan", "fr": "Annuler un prêt", "ar": "العفو عن إعارة"}',
    '{"en": "Closing a loan that won''t come back.", "fr": "Clore un prêt qui ne reviendra pas.", "ar": "إغلاق إعارة لن تُرجع."}'),
  ('tickets', '{"en": "Club tickets", "fr": "Tickets du club", "ar": "تذاكر النادي"}',
    '{"en": "Requests between departments, and answering them.", "fr": "Les demandes entre départements, et y répondre.", "ar": "الطلبات بين الأقسام والرد عليها."}'),
  ('contacts', '{"en": "Contacts", "fr": "Contacts", "ar": "جهات الاتصال"}',
    '{"en": "Companies, clubs and institutions, with notes.", "fr": "Entreprises, clubs et institutions, avec des notes.", "ar": "الشركات والنوادي والمؤسسات مع الملاحظات."}'),
  ('archive', '{"en": "Official papers", "fr": "Documents officiels", "ar": "الوثائق الرسمية"}',
    '{"en": "Official papers and where they stand.", "fr": "Les documents officiels et leur état.", "ar": "الوثائق الرسمية وحالتها."}'),
  ('audit_log', '{"en": "Audit log", "fr": "Journal d’audit", "ar": "سجل التدقيق"}',
    '{"en": "Every change to powers, attendance and certificates.", "fr": "Chaque changement de pouvoirs, de présences et de certificats.", "ar": "كل تغيير في الصلاحيات والحضور والشهادات."}')
) as v (key, name, description)
where p.key = v.key;

alter table public.powers alter column name set not null;
alter table public.powers add constraint powers_name_langs check (name ?& array['en', 'fr', 'ar']);
comment on column public.powers.name is 'What the app calls the power, in en, fr and ar (Figma P0.32, P0.33).';
comment on column public.powers.description is 'One line on what it covers, in en, fr and ar; not drawn in Figma yet.';
