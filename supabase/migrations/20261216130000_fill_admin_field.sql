-- P0.31 fill a field (abdallah, 16 Dec: "why can't i fill it? although i am with the app
-- admin account"). A click on a field admins fill in opens "Gender for Amina Belkacem" with
-- the answer to pick or type, then Save (Figma 747:487).
-- * Who: the people power (edit), or the pictures power (edit) when the field says the media
--   team may change it too.
-- * A field that asks for a reason needs one; it stays in the log, never shown elsewhere.
-- * An emptied answer is cleared.
-- * Every answer type fits now: the fit check knew only the first four.

create or replace function app.admin_answer_fits()
returns trigger
language plpgsql
set search_path = ''
as $$
declare
  f public.admin_fields;
  fits boolean;
  s text := case when jsonb_typeof(new.value) = 'string' then new.value #>> '{}' end;
begin
  select * into f from public.admin_fields where id = new.field;
  fits := case f.kind
      when 'switch' then jsonb_typeof(new.value) = 'boolean'
      when 'month' then s ~ '^[0-9]{4}-(0[1-9]|1[0-2])$'
      when 'choice' then exists (select 1 from jsonb_array_elements(f.options) o where o ->> 'value' = s)
      when 'multi_choice' then jsonb_typeof(new.value) = 'array' and jsonb_array_length(new.value) > 0
        and not exists (select 1 from jsonb_array_elements_text(new.value) v
                        where not exists (select 1 from jsonb_array_elements(f.options) o where o ->> 'value' = v))
      when 'number' then s ~ '^-?[0-9]+([.,][0-9]+)?$'
      when 'email' then s ~ '^[^@\s]+@[^@\s]+\.[^@\s]+$' and length(s) <= 200
      when 'long_text' then length(btrim(s)) between 1 and 2000
      else length(btrim(s)) between 1 and 200
        and (f.pattern is null or s ~ f.pattern)
    end;
  if not coalesce(fits, false) then
    raise exception 'This answer doesn''t fit the field.' using errcode = '22023', hint = f.key;
  end if;
  return new;
end;
$$;

create function public.set_admin_answer(target uuid, field_key text, answer jsonb, why text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := (select auth.uid());
  f public.admin_fields;
  empty boolean := answer is null or jsonb_typeof(answer) = 'null'
    or (jsonb_typeof(answer) = 'string' and btrim(answer #>> '{}') = '')
    or (jsonb_typeof(answer) = 'array' and jsonb_array_length(answer) = 0);
begin
  select * into f from public.admin_fields where key = field_key and active;
  if not found then
    raise exception 'No such field' using errcode = 'P0002';
  end if;
  if me is null or not (app.holds(me, 'people', true, null)
      or (f.changed_by = 'people_media' and app.holds(me, 'pictures', true, null))) then
    raise exception 'This needs the people power' using errcode = '42501';
  end if;
  if f.asks_reason and (why is null or length(btrim(why)) = 0) then
    raise exception 'Say why, for the log' using errcode = '22023', hint = 'reason';
  end if;
  if empty then
    delete from public.admin_answers where person = target and field = f.id;
    return;
  end if;
  insert into public.admin_answers (person, field, value, reason, set_by)
  values (target, f.id, case when jsonb_typeof(answer) = 'string' then to_jsonb(btrim(answer #>> '{}')) else answer end,
          nullif(btrim(coalesce(why, '')), ''), me)
  on conflict (person, field) do update
    set value = excluded.value, reason = excluded.reason, set_by = excluded.set_by;
end;
$$;
comment on function public.set_admin_answer(uuid, text, jsonb, text) is
  'P0.31: fills, changes or clears a field admins fill in for a person, with a reason when the field asks.';
revoke all on function public.set_admin_answer(uuid, text, jsonb, text) from public, anon;
grant execute on function public.set_admin_answer(uuid, text, jsonb, text) to authenticated;

create or replace function public.person_page(target uuid)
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
  if me is null or not app.holds(me, 'people', false, null) then
    raise exception 'A person''s page needs the people power' using errcode = '42501';
  end if;
  select * into p from public.profiles where id = target;
  if not found then
    raise exception 'No such person' using errcode = 'P0002';
  end if;
  return jsonb_strip_nulls(jsonb_build_object(
    'id', p.id,
    'full_name', p.full_name,
    'username', p.username,
    'phone', p.phone,
    'email', (select u.email from auth.users u where u.id = p.id),
    'photo', p.photo is not null,
    'account_since', to_char(p.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
    'closed', p.closed_at is not null,
    'answers', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', q.key, 'kind', q.kind, 'label', q.label, 'options', q.options, 'follows', q.follows,
        'value', a.value, 'locks', q.locks, 'unlocked', a.unlocked)) order by q.position)
      from public.profile_questions q
      join public.profile_answers a on a.question = q.id and a.person = target
      where q.active and q.kind not in ('photo', 'username', 'phone')), '[]'::jsonb),
    'admin', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'key', f.key, 'kind', f.kind, 'label', f.label, 'options', f.options, 'value', a.value,
        'reason', a.reason,
        'set_by', (select s.full_name from public.profiles s where s.id = a.set_by),
        -- "Set by Rania Saidi from Media": set through the pictures power, not the people one.
        'via_media', case when a.set_by is not null and not app.holds(a.set_by, 'people', true, null)
                           and app.holds(a.set_by, 'pictures', true, null) then true end,
        'since', to_char(a.updated_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'),
        -- P0.31 fill a field: whether changing it asks why, and who may change it.
        'asks_reason', case when f.asks_reason then true end,
        'changed_by', f.changed_by))
        order by f.position)
      from public.admin_fields f
      left join public.admin_answers a on a.field = f.id and a.person = target
      where f.active), '[]'::jsonb),
    'notes', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object(
        'id', n.id, 'body', n.body, 'author', w.full_name,
        'at', to_char(n.created_at at time zone 'Africa/Algiers', 'YYYY-MM-DD'))) order by n.created_at desc)
      from public.person_notes n left join public.profiles w on w.id = n.author
      where n.person = target), '[]'::jsonb),
    'contacts', coalesce((
      select jsonb_agg(jsonb_strip_nulls(jsonb_build_object('kind', c.kind, 'value', c.value, 'public', c.public))
        order by array_position(array['phone','email','linkedin','instagram','telegram','github'], c.kind))
      from public.contacts c where c.person = target), '[]'::jsonb)
  ));
end;
$$;
