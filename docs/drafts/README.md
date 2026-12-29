# Drafts: written, not live

Nothing here is applied to the database nor used by the app. Each file goes back to its place, with a new date after the last migration's, when its screens are built.

| Draft | Goes to | What is missing |
|---|---|---|
| `certificates_all.sql` | `supabase/migrations/<date>_certificates_all.sql` | Every certificate, one made by hand, one edited alone (P4.03, P4.09, P4.10). Before its screens: `app.is_certificate_layout` accepts `mark` and `rule`, `inset` and `follows`; `all_certificates` says who may edit and withdraw each row, what is its own, and the fonts. See `docs/status.md` |
| `certificates_all.test.sql` | `supabase/tests/168_certificates_all.test.sql` | its count, raised with the above |
| `meetings.sql` | `supabase/migrations/<date>_meetings.sql` | Meetings (P7.14), after tickets. No screen yet: `docs/handover-phase-7.md` |
| `meetings.test.sql` | `supabase/tests/142_meetings.test.sql` | the count of powers in `07_powers.test.sql` is one more with it |
