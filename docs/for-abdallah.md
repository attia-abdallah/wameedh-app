# For abdallah (12 Dec 2026)

Everything that waits for you, and every decision taken while you were away. Each decision also sits in its decision note; this page only gathers them. Strike a line when it's done.

## Steps only you can do

1. ~~Make an account the app admin~~: done 12 Dec, the club account wameedhapp@gmail.com is the app admin (migration `app_admin`).
2. **Urgent: sign-up emails don't send (found 12 Dec).** Gmail refuses Supabase's login: "534 Application-specific password required". Nobody can create an account or reset a password until this is fixed.
   - Google Account of wameedhapp@gmail.com → Security → turn on 2-Step Verification (needed for app passwords) → App passwords → make one named "Supabase".
   - Supabase → Authentication → Emails → SMTP Settings: Username `wameedhapp@gmail.com`, Password = that 16-letter app password (no spaces), host `smtp.gmail.com`, port `465`. Save.
   - The same app password can go in Vercel for step 3.
3. **Email copy after deleting an account (P0.21).**
   - In Google Account (wameedhapp@gmail.com) → Security → 2-Step Verification → App passwords, make one.
   - In Vercel → the project → Settings → Environment Variables, add `SMTP_USER` = wameedhapp@gmail.com and `SMTP_PASSWORD` = that app password.
   - Until then the deleted screen leaves out "A copy of this goes to your email".
4. **GitHub linking (P0.19).**
   - GitHub → Settings → Developer settings → OAuth Apps → New. Callback URL: `https://vnpvsfdzkzgkonntennu.supabase.co/auth/v1/callback`.
   - Paste its client ID and secret in Supabase → Authentication → Providers → GitHub.
   - Turn on Authentication → Settings → "Allow manual linking".
   - Add `https://app.wameedh.tech` to Authentication → URL Configuration → Redirect URLs.
5. **Supabase email template "Change email address"** must show `{{ .Token }}`, the 6-digit code the P0.12 screen asks for.
6. **Leaked-password protection** (a Supabase advisor warning) is a paid Supabase feature, so it stays off. Nothing to do; noted so the warning doesn't worry you.

## Questions for you

- **Email change:** it reuses the P0.12 Verify screen with the new address. Keep that, or draw its own frames?
- **Group:** Me and People show "L3, group 2", but no profile question asks for the group yet (level exists). Add a "Group" question to the default profile questions (P0.40, admin-editable)? My recommendation: yes, after Level.

## Decisions agents took (overrule any)

| Where | Picked | Other options |
|---|---|---|
| P4.12 Feedback answers | Direction A (by workshop) with a "By workshop / By person" switch | B and C stay on the Directions page in Figma |
| P0.21 Delete account, no username | Type your email instead ("Type your email to confirm") | full name; choose a username first; a fixed word |

## Calls I made (overrule any)

- **Powers model** (`docs/decisions/2026-12-12-powers-model.md`):
  - The catalogue is the 9 powers Figma draws.
  - The right to grant powers is "Titles and powers, edit", which only the app admin gives.
- **Settings:**
  - The version row shows the build's real version (0.0.1 now), not Figma's sample 2.0.0.
  - Notification switches are kept on the device until push exists (phase 2).
  - The PC Log out sheet says "on this computer".
  - PC confirms use the 480 dialog from P0.21.
- **Delete account:** "Close the app" quits the desktop and Android app. On the web it returns to Me.
- **Session:** without a connection, the app now keeps the session instead of signing out.
- **Figma slips fixed first** (standing yes):
  - the Delete account row under Log out (the note said it, no frame drew it);
  - "verify page" in the English sheet;
  - "Wed 9 Dec 2026" (Figma said Tue, but 9 Dec is a Wednesday).
- **Figma's raw black scrim** behind the P0.21 dialog is replaced by the token backdrop every sheet uses (the design rules ban raw colours).

## Waiting on later phases

- People's "Inactive" filter needs attendance (phase 1).
- PDF export needs the PDF server function (Typst spike); CSV comes first.
- The phone's Manage hub (P1.10) is phase 1. Until then the phone reaches People from Manage directly.
