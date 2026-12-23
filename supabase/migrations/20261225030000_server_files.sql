-- abdallah, 23 Dec: "when i delete something it does not get deleted from the google drive".
--
-- The server functions were never given these tables: Supabase no longer opens new ones to
-- service_role by itself. So a new profile photo reached the Drive and then couldn't be
-- recorded, and the one before stayed there; fonts, applicants' files, Download in Media and
-- Delete account were refused the same way. Each gets what it uses, nothing more.
-- Some databases (the one the online tests start) give it everything by default: taken back
-- first, so every one of them ends the same.
revoke all on public.files, public.profiles, public.fonts, public.media_items from service_role;
grant select, insert, delete on public.files to service_role;
grant select (id, username, photo), update (photo) on public.profiles to service_role;
grant select, insert on public.fonts to service_role;
grant select (id, file) on public.media_items to service_role;
