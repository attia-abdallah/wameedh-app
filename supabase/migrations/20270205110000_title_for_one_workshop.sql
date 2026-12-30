-- P0.32, step 4 (455:1950, 134:20633): a title, or powers, for one workshop, until it ends.
-- * title_holders.lasts 'event' and person_powers.until_event: they go the day after the
--   workshop's last day. A workshop whose days aren't said yet keeps them.
-- * workshops_to_give_in(): the workshops one can be given for, those not over.
-- * The workshop's team shows who holds a title for it, and taking them off takes it too.
-- * person_card says which workshop.
alter table public.title_holders drop constraint title_holders_lasts_check;
alter table public.title_holders add constraint title_holders_lasts_check
  check (lasts in ('mandate', 'always') or (lasts = 'event' and event is not null));
alter table public.person_powers add column until_event boolean not null default false;
alter table public.person_powers add constraint person_powers_until_event check (not until_event or event is not null);

create function public.workshops_to_give_in()
returns jsonb
language plpgsql
stable
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
begin
  if me is null or not app.holds(me, 'titles', true, null) then
    raise exception 'Giving titles needs the titles power (edit)' using errcode = '42501';
  end if;
  return coalesce((
    select jsonb_agg(jsonb_build_object('id', w.id, 'name', btrim(w.name))
             order by app.last_day(w.id) nulls last, lower(w.name), w.id)
      from public.workshops w
     where btrim(coalesce(w.name, '')) <> '' and not app.is_archived(w)
       and coalesce(app.last_day(w.id) >= (now() at time zone 'Africa/Algiers')::date, true)), '[]'::jsonb);
end;
$$;
comment on function public.workshops_to_give_in() is 'P0.32 step 4: the workshops a title can be given for.';
revoke all on function public.workshops_to_give_in() from public, anon;
grant execute on function public.workshops_to_give_in() to authenticated;

create function app.end_event_titles()
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  today date := (now() at time zone 'Africa/Algiers')::date;
begin
  delete from public.title_holders h where h.lasts = 'event' and app.last_day(h.event) < today;
  delete from public.person_powers p where p.until_event and app.last_day(p.event) < today;
  -- What was unticked for a workshop means nothing once no title is held there.
  delete from public.person_power_cuts c
   where c.event is not null and app.last_day(c.event) < today
     and not exists (select 1 from public.title_holders h where h.person = c.person and h.event = c.event);
end;
$$;
revoke all on function app.end_event_titles() from public, anon, authenticated;
select cron.schedule('event-titles', '15 23 * * *', 'select app.end_event_titles()');

do $do$
declare
  f record;
  was text;
  now_is text;
begin
  for f in select * from (values
    ('public.give_titles(uuid, uuid[], jsonb, uuid, text, jsonb)',
     'if lasts not in (''mandate'', ''always'') then
    raise exception ''lasts is mandate or always'' using errcode = ''22023'';
  end if;',
     'if lasts not in (''mandate'', ''always'', ''event'') or lasts = ''event'' and give_titles.event is null
     or lasts = ''mandate'' and give_titles.event is not null then
    raise exception ''lasts is mandate or always, or event for one workshop'' using errcode = ''22023'';
  end if;
  if give_titles.event is not null then
    if not exists (select 1 from public.workshops w where w.id = give_titles.event) then
      raise exception ''No such workshop'' using errcode = ''P0002'';
    end if;
    if exists (select 1 from jsonb_array_elements(coalesce(extras, ''[]''::jsonb)) e
                where not exists (select 1 from public.powers p where p.key = e ->> ''key'' and p.per_event)) then
      raise exception ''Not a power for one workshop'' using errcode = ''22023'';
    end if;
  end if;'),
    ('public.give_titles(uuid, uuid[], jsonb, uuid, text, jsonb)',
     'insert into public.person_powers (person, power, event, can_view, can_edit, granted_by)',
     'insert into public.person_powers (person, power, event, until_event, can_view, can_edit, granted_by)'),
    ('public.give_titles(uuid, uuid[], jsonb, uuid, text, jsonb)',
     'values (target, x ->> ''key'', give_titles.event, coalesce((x ->> ''view'')::boolean, false),
            coalesce((x ->> ''edit'')::boolean, false), me)
    on conflict (person, power, coalesce(event, ''00000000-0000-0000-0000-000000000000''))
    do update set',
     'values (target, x ->> ''key'', give_titles.event, give_titles.lasts = ''event'', coalesce((x ->> ''view'')::boolean, false),
            coalesce((x ->> ''edit'')::boolean, false), me)
    on conflict (person, power, coalesce(event, ''00000000-0000-0000-0000-000000000000''))
    do update set until_event = public.person_powers.until_event and excluded.until_event,'),
    ('public.person_card(uuid)', '''event'', h.event)', '''event'', h.event,
        ''place'', (select btrim(w.name) from public.workshops w where w.id = h.event))'),
    ('public.person_card(uuid)', '''key'', x.power, ''event'', x.event,', '''key'', x.power, ''event'', x.event,
        ''place'', (select btrim(w.name) from public.workshops w where w.id = x.event),'),
    ('public.workshop_team(uuid)', '''role'', m.role,', '''role'', m.role,
               ''titles'', (select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(''name'', t.name, ''builtin'', t.builtin)) order by t.sort, t.name)
                            from public.title_holders h join public.titles t on t.id = h.title where h.event = w.id and h.person = p.id),'),
    ('public.workshop_team(uuid)', 'union select pp.person from public.person_powers pp where pp.event = w.id',
     'union select pp.person from public.person_powers pp where pp.event = w.id
              union select h.person from public.title_holders h where h.event = w.id'),
    ('public.workshop_manage(uuid)', 'union select pp.person from public.person_powers pp where pp.event = w.id',
     'union select pp.person from public.person_powers pp where pp.event = w.id
        union select h.person from public.title_holders h where h.event = w.id'),
    ('public.remove_team_member(uuid, uuid)', 'or exists (select 1 from public.person_powers pp',
     'or exists (select 1 from public.title_holders h
                      where h.event = remove_team_member.workshop and h.person = remove_team_member.person)
          or exists (select 1 from public.person_powers pp'),
    ('public.remove_team_member(uuid, uuid)', 'delete from public.person_powers pp where',
     'delete from public.title_holders h where h.event = remove_team_member.workshop and h.person = remove_team_member.person;
  delete from public.person_power_cuts c where c.event = remove_team_member.workshop and c.person = remove_team_member.person;
  delete from public.person_powers pp where')) v (fn, line, new_line)
  loop
    was := replace(pg_get_functiondef(f.fn::regprocedure), E'\r', '');
    now_is := replace(was, replace(f.line, E'\r', ''), replace(f.new_line, E'\r', ''));
    if now_is = was then
      raise exception '% has changed: %', f.fn, left(f.line, 60);
    end if;
    execute now_is;
  end loop;
end;
$do$;
