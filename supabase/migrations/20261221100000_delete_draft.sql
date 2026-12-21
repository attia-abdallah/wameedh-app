-- Deleting a workshop that is still a draft (abdallah, 17 Dec: "when still for admin only I
-- should be able to delete"). Its sessions, groups, times and form go with it. Whoever edits
-- the draft can delete it (the workshops power, or who created it). A published workshop
-- isn't deleted here: people may have seen it or applied.
create function public.delete_draft(workshop uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform app.must_edit_workshop(delete_draft.workshop);
  delete from public.workshops w
   where w.id = delete_draft.workshop and w.published_at is null;
  if not found then
    raise exception 'It is published, not a draft' using errcode = 'P0002';
  end if;
  -- Titles and powers given for this workshop only mean nothing without it.
  delete from public.title_holders h where h.event = delete_draft.workshop;
  delete from public.person_powers p where p.event = delete_draft.workshop;
end;
$$;
comment on function public.delete_draft(uuid) is 'P1.12: deletes a draft and its parts; a published workshop stays.';
revoke all on function public.delete_draft(uuid) from public, anon;
grant execute on function public.delete_draft(uuid) to authenticated;
