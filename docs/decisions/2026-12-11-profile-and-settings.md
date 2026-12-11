# Profile questions and Settings display (11 Dec 2026)

Decided with abdallah while building P0.13; Figma changed first each time.

| Decision | Why |
|---|---|
| **Which profile answers lock once saved (abdallah):** only facts that never change. Student ID, IGEE student, where you heard about the app and what you knew about Wameedh lock; photo, username, phone and level stay editable in Edit profile (P0.19). The admin still sets "locks" per question (P0.40). | Phones and levels change every year and usernames are a taste; making members email the club for those would be noise. The database refuses a change to a locked answer, so no screen can get it wrong. |
| P0.13's top line says which: "Answers with a lock can't be changed once saved", with a small lock after the label of each locking question. The Text field component got a **Locks** option for it. | One sentence instead of a note under every field (R7). |
| The photo is picked, checked (5 MB, JPG or PNG: F-413, F-415) and shown in P0.13 now; saving it to Drive is switched on with the Drive function, the next setup step (abdallah: "Build P0.13 now, Drive soon"). | Keeps the plan's order; Drive needs abdallah's Google Cloud key. |
| Default questions are rows in `public.profile_questions` (migration `profile_questions`), in the order of the P0.13 frames: photo, username, phone, student ID, IGEE student, level (L1 to M2), where you heard about the app, what you knew about Wameedh. | Admin-editable without code (D6); "Where did you hear about the app?" is in the 7 Dec defaults though no frame shows it, so it renders as a short text like the others. |
| **Language and theme in Settings (abdallah, from 3 directions):** B, chosen in place. The Display card holds three language buttons, each language written in itself, and two theme tiles that preview the real colours; one tap applies. Directions on the Figma Directions page, section "P0.20 Language and theme, 3 directions". | No extra screen for a two- or three-way choice; the tile is the preview. |
| Night and Frostlight only, no "same as my device" (abdallah). | Night is the identity's default; the app looks like Wameedh everywhere. |
| Theme names: Night / Frostlight, Nuit / Givre, ليل / صقيع. | Night was already translated in the frames; Frostlight's French and Arabic follow its meaning (frost). abdallah can rename them. |
| Figma slips fixed: French "No" → "Non" in P0.13; the Arabic count is "3 من 8 مُجابة" everywhere; PC "username taken" uses the phone wording with two suggestions; P0.20 Frostlight frames showed "Theme: Night". | One wording per thing. |
