-- The app admin is the club's app account, wameedhapp@gmail.com (abdallah, 12 Dec):
-- it sees everything and does everything. It holds the App admin title now, and gets
-- it again if the account is ever made anew.

create function app.club_account_is_admin()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  if exists (select 1 from auth.users u where u.id = new.id and lower(u.email) = 'wameedhapp@gmail.com') then
    insert into public.title_holders (person, title)
    select new.id, t.id from public.titles t where t.builtin = 'app_admin'
    on conflict do nothing;
  end if;
  return new;
end;
$$;

create trigger profiles_club_account_admin after insert on public.profiles
  for each row execute function app.club_account_is_admin();

insert into public.title_holders (person, title)
select p.id, t.id
from public.profiles p join auth.users u on u.id = p.id, public.titles t
where lower(u.email) = 'wameedhapp@gmail.com' and t.builtin = 'app_admin'
on conflict do nothing;
