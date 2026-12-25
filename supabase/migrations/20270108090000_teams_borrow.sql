-- P9.04 with P2.05: the teams of the workshops are found in Lend by themselves, with the
-- accepted people who are in them now. A team nobody is in can't borrow; one that borrowed and
-- is gone or empty since keeps who was in it (app.group_members). Without a name it is
-- "Team 3", its number among those of its group.
create or replace function app.loan_groups()
returns table (source text, id uuid, name text, about text, members jsonb)
language sql
stable
security definer
set search_path = ''
as $$
  select 'team', t.id, coalesce(t.name, 'Team ' || t.nth), concat_ws(', ', w.name, g.name), m.members
    from (select x.id, x.workshop, x.grp, nullif(btrim(x.name), '') as name,
                 row_number() over (partition by x.workshop, x.grp order by x.position, x.id) as nth
            from public.workshop_teams x) t
    join public.workshops w on w.id = t.workshop
    left join public.workshop_groups g on g.id = t.grp
    cross join lateral (
      select jsonb_agg(jsonb_build_object('person', p.id, 'name', p.full_name) order by p.full_name, p.id) as members
        from public.workshop_places l
        join public.workshop_applications a on a.id = l.application and a.status = 'accepted'
        join public.profiles p on p.id = a.person
       where l.team = t.id) m
   where m.members is not null;
$$;
comment on function app.loan_groups() is 'The teams of the workshops that can borrow (P9.04). Phase 6 adds its projects here.';
revoke all on function app.loan_groups() from public, anon, authenticated;
