# For abdallah: signed off

What you clearly said yes to, or did yourself, moved here from `for-abdallah.md` word for word so that file stays short. Nothing here waits for you. Changed your mind? Say so and it goes back.

A thing being built, live or liked in passing is not enough to be here: only a clear yes.

# Steps you did (moved 29 Dec)

1. ~~Make an account the app admin~~: done 12 Dec, the club account wameedhapp@gmail.com is the app admin (migration `app_admin`).
2. **Urgent: sign-up emails don't send (found 12 Dec).** Gmail refuses Supabase's login: "534 Application-specific password required". Nobody can create an account or reset a password until this is fixed.
   - Google Account of wameedhapp@gmail.com → Security → turn on 2-Step Verification (needed for app passwords) → App passwords → make one named "Supabase".
   - Supabase → Authentication → Emails → SMTP Settings: Username `wameedhapp@gmail.com`, Password = that 16-letter app password (no spaces), host `smtp.gmail.com`, port `465`. Save.
   - The same app password can go in Vercel for step 3.
3. **Urgent (found 14 Dec): the server was never put online, so Forgot password, Delete account and photo uploads all fail with D-503.** app.wameedh.tech has no DNS record, the Vercel project has never received the server code (last deploy 11 Dec), and it lacks its keys. I did the parts with no secrets: attached app.wameedh.tech to the Vercel project, and added the public Supabase URL and publishable key to Vercel. Your part:
   - **DNS** (where wameedh.tech is registered, the .tech registrar's DNS panel; the nameservers are dns.host): add two records.
     - TXT, host `_vercel`, value `vc-domain-verify=app.wameedh.tech,e43b52b444ed42ccd86d`
     - CNAME, host `app`, value `68dd22715dc1fe7c.vercel-dns-017.com`
   - **Vercel** → project wameedh-app → Settings → Environment Variables, add as Sensitive, for Production and Preview:
     - `SUPABASE_SERVICE_KEY`: Supabase → Project Settings → API Keys → the secret key (sb_secret_…).
     - `SMTP_USER` = wameedhapp@gmail.com and `SMTP_PASSWORD` = the Gmail app password from step 2 (deleting an account needs it for its code).
   - **Vercel** → Account Settings → Tokens → Create (scope: the Wameedh team). Then **GitHub** → wameedh-app → Settings → Secrets and variables → Actions → New secret `VERCEL_TOKEN` with it.
   - Then tell me, and I deploy (Actions → Release → Run workflow with "Deploy the web app" ticked).
   - **14 Dec, live: the server works** (app.wameedh.tech verified, the reset code email went out). **Urgent fix left:** Supabase sends 8-digit codes and the app takes 6 (Figma draws 6). Supabase → Authentication → Sign In / Providers → Email → "Email OTP Length" = 6 → Save: https://supabase.com/dashboard/project/vnpvsfdzkzgkonntennu/auth/providers . Codes already sent stay 8 digits; ask for a new one after.
   - 14 Dec, later: all done and deployed (Vercel keys in, VERCEL_TOKEN in, the server deployed from Actions). ~~One fix left~~ (fixed by you 14 Dec): the TXT record read `app.wameedh.t ech` with a space, so Vercel can't verify the domain or give it a certificate, and the app still can't reach its server (D-503). Edit that TXT record so the value is exactly `vc-domain-verify=app.wameedh.tech,e43b52b444ed42ccd86d`, then tell me and I verify it.
   - 14 Dec: the two public GitHub secrets are in (WAMEEDH_SUPABASE_URL, WAMEEDH_SUPABASE_ANON_KEY). The Supabase dashboard shows "n is not a function" on every page for you, so the Supabase parts (the secret key for Vercel, and step 2's SMTP) wait until it opens again; try another browser or a private window later. Direct links: SMTP https://supabase.com/dashboard/project/vnpvsfdzkzgkonntennu/auth/smtp , keys https://supabase.com/dashboard/project/vnpvsfdzkzgkonntennu/settings/api-keys

# Ways of working you said yes to (moved 29 Dec)

- **The database tests run on your PC** (you said yes, 23 Dec): 902 tests in about 20 seconds, before each push. PostgreSQL sits in the folder `wameedh-database` in your user folder; nothing is installed, and deleting the folder removes it all. The online tests stay.
- **How screens are checked against Figma, changed 15 Dec (your friend's prompt, with my two changes, you said yes):**
  - English: every state on PC; on phone the main state and every state with its own phone layout (a sheet, a bottom bar, a banner that moves). That last part is my change: otherwise a phone-only layout could break unseen.
  - Arabic: the main state on PC and phone, and every sheet or bottom bar on phone.
  - French once per phase (for text that's too long), Frostlight once per phase.
  - My other change: the rule is written in CLAUDE.md and the build plan too, not only the ledger and my memory, so the next session and Antigravity don't read two rules that disagree.
