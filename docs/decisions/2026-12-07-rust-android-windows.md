# Decision of 7 Dec 2026: Rust, for Android, Windows and Linux

| # | Decision | Reason |
|---|---|---|
| D11 | **The app is built in Rust for Android, Windows and Linux.** It replaces Flutter (decided 6 Dec). | abdallah's choice of stack ("make the app in rust for windows and android", then "rust for linux too"). |
| D12 | **iOS is skipped for now.** There is no iPhone build and nothing goes to the App Store. | abdallah: "for now we will skip ios ppl". |

## Decided the same day (D13): Tauri 2 + Leptos

abdallah, 7 Dec: "we do what u recommended as a decision for web app and iphone users; for native ios it's not our problem, to be done in the future". This settles vision questions 19 and 20.

- **Leptos** writes the interface in Rust and compiles it to WebAssembly.
- **Tauri 2** packages that interface as the Android, Windows and Linux apps. Native work stays in Rust: QR camera, push, files and offline tickets.
- **The web version is the same interface** served as static files at app.wameedh.tech, on Vercel's free plan.
  - It has the same screens and the same code, so there is no second app to keep in sync.
  - It is how iPhone users reach the app while iOS is skipped: Safari, then add to home screen for push.
- **The browser engine draws the text everywhere**, so Arabic shaping and right to left work fully. That is the hardest part of this app for pure-Rust UI toolkits.
- **Alternatives:**
  - Dioxus: also one Rust codebase for web, desktop and mobile. Younger, with a smaller ecosystem.
  - Slint: fully native, but right to left is still limited, which is risky for Arabic.
  - egui: no real Arabic support.

## What changes

**Design (Figma):**
- Phone frames become Android first: status bar, gesture bar, Material back and predictive back, at the S24+ size of 384 × 832.
- PC frames keep both Windows and GNOME (Linux).
- The web shell (P0.07) stays, with its iPhone Safari "Add to Home Screen" card.

**Build (later):**
- The token generator gets a Rust or CSS output instead of Dart.
- Supabase has no official Rust client: use the community `postgrest-rs`, or call its REST API directly.
- Push needs Firebase Cloud Messaging on Android through a Tauri plugin, and Web Push for the web version.
- The live workshops app stays Flutter until the new app replaces it.

**Not changed:**
- Design comes first.
- The Supabase free plan.
- The Astro website.
- The identity.
- Every screen in the screen map.

## Where this was applied

- `CLAUDE.md`
- `docs/your-vision.md`, sections 1, 14, 17, 20 and 23
- `docs/screen-map.md`
- `docs/design-rules.md`
- `identity/wameedh-identity-guide.md`
