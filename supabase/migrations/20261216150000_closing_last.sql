-- P1.18 Seats and closing (Figma 453:27772, sheets 796:586 and 796:739). Vision 7.5 lists five
-- ways applications close; "never" was not one of them and "when the last session starts"
-- was missing (agent decision, 16 Dec, for-abdallah). "last" replaces "never".

update public.workshops set closes = 'by_hand' where closes = 'never';
alter table public.workshops drop constraint workshops_closes_check;
alter table public.workshops
  add constraint workshops_closes_check check (closes in ('date', 'seats', 'before_first', 'by_hand', 'last'));

create or replace function public.save_workshop_seats(workshop uuid, seats int, seats_public boolean, closes text,
                                                      closes_at timestamptz, closes_hours int)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(save_workshop_seats.workshop);
  if save_workshop_seats.seats is null or save_workshop_seats.seats < 1 then
    raise exception 'A workshop needs at least one seat' using errcode = '22023';
  end if;
  if save_workshop_seats.closes is null
     or save_workshop_seats.closes not in ('date', 'seats', 'before_first', 'by_hand', 'last')
     or (save_workshop_seats.closes = 'date' and save_workshop_seats.closes_at is null)
     or (save_workshop_seats.closes = 'before_first' and save_workshop_seats.closes_hours is null) then
    raise exception 'Say when applications close' using errcode = '22023';
  end if;
  update public.workshops w set
    seats = save_workshop_seats.seats,
    seats_public = coalesce(save_workshop_seats.seats_public, false),
    closes = save_workshop_seats.closes,
    closes_at = case when save_workshop_seats.closes = 'date' then save_workshop_seats.closes_at end,
    closes_hours = case when save_workshop_seats.closes = 'before_first' then save_workshop_seats.closes_hours end,
    updated_at = now()
  where w.id = save_workshop_seats.workshop;
end;
$$;
