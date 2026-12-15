-- The powers catalogue (powers, power_groups) was meant to be read by everyone signed in
-- (its policies say so), but the migrations only took away writing and counted on the
-- platform's default read grant, which this project doesn't give. The app got an error
-- and showed no powers: Give a title step 3 was empty (abdallah, 15 Dec).
grant select on public.powers, public.power_groups to authenticated;
