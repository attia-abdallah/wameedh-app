-- P0.18 Member card (73:26282) and P0.17 Me full (32:3992 / 32:4414): what Me needs
-- beyond the profile: the card number, since when, whether the card shows, and the
-- titles for Me's line ("@amina.bk. L3, group 2. Media team").
--
-- * The card shows to anyone holding a club-wide title other than App admin: Member,
--   and the board and team titles (who may not hold Member itself).
-- * The number is the member_card admin field (R21: W-0142), given to every account.
-- * Since: Joined the club when an admin filled it in, else the account's day (as the
--   public profile and People).
-- * The QR holds the card number until the scanner (phase 2) brings the signed token.

create function public.my_card()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  p public.profiles;
begin
  if me is null then
    raise exception 'Signed in only' using errcode = '42501';
  end if;
  select * into p from public.profiles where id = me;
  if not found then
    raise exception 'No such account' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'member', exists (
      select 1 from public.title_holders h join public.titles t on t.id = h.title
      where h.person = me and h.event is null and t.builtin is distinct from 'app_admin'),
    'card', (
      select a.value #>> '{}' from public.admin_answers a join public.admin_fields f on f.id = a.field
      where a.person = me and f.key = 'member_card'),
    'since', coalesce((
      select (a.value #>> '{}') || '-01'
      from public.admin_answers a join public.admin_fields f on f.id = a.field
      where a.person = me and f.key = 'joined'),
      to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD')),
    -- Me's line: the titles held club-wide, not Member or App admin.
    'titles', coalesce((
      select jsonb_agg(jsonb_build_object('name', t.name, 'builtin', t.builtin) order by t.sort, t.name)
      from public.title_holders h join public.titles t on t.id = h.title
      where h.person = me and h.event is null
        and t.builtin is distinct from 'member' and t.builtin is distinct from 'app_admin'), '[]'::jsonb)));
end;
$$;
comment on function public.my_card() is 'P0.18: my member card and the titles on Me''s line.';
revoke all on function public.my_card() from public, anon;
grant execute on function public.my_card() to authenticated;
