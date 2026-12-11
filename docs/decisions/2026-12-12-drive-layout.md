# Drive layout (12 Dec 2026)

Every upload goes to the Drive of wameedhapp@gmail.com (decided 6 and 10 Dec). The app
sees only what it created there (`drive.file`), so everything lives under one top folder
the server makes on first use. Files are named by the server, never by the uploader.

```
Wameedh app/
  Members/
    Photos/            {person id}.jpg|png (as uploaded) and {person id}-256.jpg (shown)
```

Each file carries `appProperties` (`person`, `purpose`), which the server checks before
recording an upload, so a file can't be claimed by someone else. Replaced files go to
Drive's trash (kept 30 days). The rest of the tree (Workshops, Media, Certificates,
Logistics, Teams; plan of 10 Dec) is added here as each part is built, before phase 1.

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
