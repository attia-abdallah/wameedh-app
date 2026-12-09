# Ayoub's logistics app: what it is today

Read on 6 Dec 2026 from abdallah's PC (now `local/material_managment/`, never pushed; migrated into Supabase when building starts, R149). The code itself is not in this pack. Its database login is **not** included here on purpose, and must never be copied into the Wameedh app.

## Stack
- Flutter app, v1.2.0, released for Android, Windows and Linux through GitHub Actions.
- It talks straight to a **Neon Postgres** database (US East) with the database owner's login, bundled in the app. Accepted for now by abdallah (only the logistics team has the app and already knows the password). The Wameedh app never ships a database password; the Neon password is reset once the import is done.
- Also in the folder, not used by the club: a small Go REST API over the same tables, an old PyQt prototype on SQLite, and a C++ delivery-time demo.

## Data (3 tables)
- `categories (name)`: Sensors, Microcontrollers, Resistors & Capacitors, Motors, power, Communication, Output & Display, Input & Control, Converters & Interfaces, others.
- `inventory (id, name, quantity, category, date, image_data, description)`: photos stored as base64 text in the row.
- `borrowers (id, person_name, email, phone, inventory_id, item_taken, topic, quantity_taken, date, borrower_type individual|team, team_name, team_members)`: team members are comma-separated text; a return deletes or shrinks the row, so there's no loan history.
- About 82 items in the 26 Oct export (`ayoub-inventory-2026-10-26.csv` in this folder).

## Features to keep
Categories (add, rename, merge); item photo, description and stock; loans to a person or a team (one deduction per team); partial returns; "who holds this item"; grouped receipts per borrower; search and filters; CSV and PDF export; phone and PC layouts.

## What changes inside the Wameedh app
- Borrowers become real accounts (or teams of accounts).
- Loans become a history table (loaned, returned, by whom, when).
- Photos move to the club Google Drive.
- Access goes through powers and row level security.
- Design follows the identity guide and design-rules.md (today's app uses emoji and orange and green pills, which the rules ban).
- Public components list separate from logistics data, counts hidden from anyone without the power, a Sync button (your-vision.md 13.3).

## Migration
One-time import from Neon into Supabase (categories, items, open loans matched to accounts by email or phone), after Ayoub checks the counts. The logistics team keeps the old app until then.
