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
