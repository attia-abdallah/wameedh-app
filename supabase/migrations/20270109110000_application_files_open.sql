-- P2.03: whoever reviews a workshop's applications opens the files sent with them.
create function public.application_file_opens(viewer uuid, file uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1
      from public.files f
      join public.workshop_applications a on a.person = f.owner and a.answers::text like '%' || f.id || '%'
      join public.workshops w on w.id = a.workshop
     where f.id = application_file_opens.file and f.purpose = 'application_file'
       and (f.owner = application_file_opens.viewer
            -- The same people, for the same applications, as `workshop_applications_list`.
            or (a.status <> 'withdrawn' and w.published_at is not null
                and (w.created_by = application_file_opens.viewer
                     or app.holds(application_file_opens.viewer, 'workshops', false, w.id)))));
$$;
comment on function public.application_file_opens(uuid, uuid) is 'P2.03: whether this person may open a file sent with an application; the server asks.';
revoke all on function public.application_file_opens(uuid, uuid) from public, anon, authenticated;
grant execute on function public.application_file_opens(uuid, uuid) to service_role;
