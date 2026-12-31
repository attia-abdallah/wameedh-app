# Drive layout (12 Dec 2026)

Every upload goes to the Drive of wameedhapp@gmail.com (decided 6 and 10 Dec). The app
sees only what it created there (`drive.file`), so everything lives under one top folder
the server makes on first use. Files are named by the server, never by the uploader.

```
Wameedh app/
  Members/
    Photos/            {person id}.jpg|png (as uploaded) and {person id}-256.jpg (shown)
  Workshops/                                   (phase 1, added 16 Dec)
    {workshop name}/                           renamed with the workshop
      Cover.{ext}                              P1.13 cover (the one shown)
      Artwork.{ext}, Artwork-1280.jpg          P1.13 its picture and the copy the app shows (23 Dec)
      Form/{question}.{ext}                    P1.20 a Picture or GIF shown in the form
      Sessions/Session {n}/{file name}         P1.15 session files, the uploader's name kept
      In a text-1600.jpg                       P1.15 the copy shown of a picture in a session's text
      Applications/{person} - {question}.{ext} P1.04 files answered in the form
  Contacts/{file name}                         P7.06 files added to a contact, the uploader's name kept (24 Dec)
```

**Deleted files (abdallah, 29 Dec; built 31 Dec): wherever this file says a file goes to
the trash, it goes to `Deleted media/{section}/{year-month}`**, at the top of the Drive,
beside "Wameedh app", with its name, and stays until abdallah deletes it there. Everything
goes there, also a file replaced, refused, or sent and never saved. Only the small copies the
app makes itself go to the Drive's own trash (Google empties it after 30 days): what they were
made from is kept. A deleted file loses its `appProperties` and carries only `deleted`, so no
search of the app finds it again. It counts in the Drive's 15 GB until it is deleted there.
All of it is `Drive::trash` in `server/src/drive.rs`; a new kind of file gets its section there
(a test fails without it).

Workshop folders carry `appProperties` (`workshop`); the server finds a folder by that
id, never by its name, so renaming a workshop only renames its folder. Session files keep
the name they were uploaded with (people look for "Datasheet STM32.pdf"); two may share
one, the app tells them apart by their ids. One taken off its session, or sent and never
saved with one, goes to the trash (26 Dec). Application files are named by the server; only the workshop's
team and whoever holds the workshops power open them, through the app.

Each file carries `appProperties` (`person`, `purpose`), which the server checks before
recording an upload, so a file can't be claimed by someone else. Replaced files go to
Drive's trash (kept 30 days), and so do deleted pictures and videos with their small copy
(23 Dec): the trash first, then the app forgets them. A new profile photo trashes every
earlier one of that person, and an upload that can't be recorded is trashed at once. Deleting
an account trashes nothing (abdallah, 23 Dec). Deleting a workshop
(23 Dec) sends its cover, its artwork and the files applicants sent the same way; its pictures
stay. A contact's file (24 Dec) goes to the trash when it is taken off, when its contact is
deleted (the files first; if the Drive refuses one, the contact stays, to try again), or
when it was sent and its contact never saved: at Cancel, else a week later.
Logistics (P9.01) holds
each item's photo, named by its code (MCU-001.jpg), and in Small copies the copy the lists
show, named by the id of the photo it is a copy of; both are found by their id, so changing a
code doesn't rename them. A photo sent for an item that isn't added yet (P9.03) keeps
the name "New item.jpg" on the Drive; the app shows it by the item's code. One that is
refused, or left by closing the form, goes to the trash. The rest of the tree
(Media, Certificates, Teams; plan of 10 Dec) is added here as each part is built.

Why a root `vercel.json` with Git deploys off: the Vercel project is linked to the repo,
and without it every push published the raw files. Deploys go through `release.yml`
(by hand, abdallah's yes), from `server/`, with the web build in `server/public`.

## Moving accounts later (abdallah, 11 Dec)
In about 3 months the app moves to a new Supabase project and a new Vercel account; the
repo stays on abdallah's GitHub, and Drive (wameedhapp) does not move. What keeps it easy:
the database is only `supabase/migrations/` (replayed on the new project, then the data
and accounts copied over), the server is `server/` (env vars pasted again, the two ids in
`release.yml` changed), and the app calls app.wameedh.tech, never a vercel.app address,
so moving that domain moves the server. The Supabase address is built into installed
apps: publish an update pointing at the new project just before switching.

No Cloudflare proxy in front of Vercel (Vercel stops attacks itself and advises against a
second proxy); Cloudflare as plain DNS is fine.
