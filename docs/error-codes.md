# Error codes (draft)

The app shows one standard error page with a short code (decision R4, 7 Dec 2026). Each code's meaning lives here; when building starts, this file moves to the app's GitHub repo, where the app admin keeps it.

A code is a letter for the area and three digits. People read it to us; we look it up.

| Code | Area | Meaning | What the admin checks |
|---|---|---|---|
| W-404 | Web | Page or link doesn't exist (also the terms link for now) | The link that was shared |
| A-401 | Accounts | Session expired | Nothing: the person logs in again |
| A-429 | Accounts | Too many wrong passwords or codes; locked for 15 minutes | Nothing, unless it keeps happening (someone guessing) |
| A-403 | Accounts | Opened a link into a section without the power | The person's powers |
| A-410 | Accounts | Signing in to an account an admin closed (R138) | The log entry with the reason |
| G-409 | Linked accounts (GitHub, Discord) | That GitHub or Discord account is linked to another Wameedh account (R138, R144) | Which account holds it (People) |
| G-502 | Linked accounts (GitHub, Discord) | GitHub or Discord didn't answer: linking, adding to a repository, joining a server or channel (R138, R144) | That service's status, the app's GitHub token or Discord bot |
| T-403 | Telegram | The bot isn't an admin of a linked group anymore | The group's admins in Telegram |
| D-500 | Database | Supabase answered with an error | Supabase logs |
| D-409 | Database | That name is already taken (a workshop draft, 16 Dec); shown beside the field, not as an error page | Nothing: pick another name |
| D-503 | Database | Supabase paused or unreachable (free plan pauses after a week idle) | The keep-awake ping |
| F-413 | Files | Upload larger than the limit (Media: the limit the app admin set for pictures or for videos, P5.14, R130; none if off) | The question's file limit |
| F-415 | Files | File type not accepted (certificate designs: PDF, PNG, JPG, SVG; stock sheets: CSV, XLSX, or a .zip of them with photos) | The file's real type |
| F-400 | Files | Stock sheet without a Name column, or its first row isn't the column names (P9.10, R112) | The sheet against the template |
| F-404 | Files | No photo at the link a stock sheet gives: it is gone, private, or didn't answer (P9.10) | The link, opened in a private window |
| F-422 | Files | Certificate design isn't A4 | The design's size in pixels |
| F-406 | Files | A video uploaded but can't be played in the app (damaged, or a format the player can't read); it can still be downloaded (R127) | The file in Drive |
| F-500 | Files | Upload stopped before the end | Connection, then retry |
| F-502 | Files | Google Drive refused the upload | Drive account quota and sharing |
| C-404 | Certificates | No certificate has this code (verify page) | Typo in the code, or a deleted test certificate |
| N-500 | Notifications | Push or email not sent (also a bounced address when sending results, P2.19) | FCM and Gmail daily limit |
| Q-400 | QR | Scanned code isn't a Wameedh member QR | Nothing |
| Q-503 | QR | No camera found, or the camera is used by another app (PC scanner) | Nothing: connect a webcam or check in by hand |
| Q-401 | QR | Member QR signature doesn't match | Whether the card was regenerated |
