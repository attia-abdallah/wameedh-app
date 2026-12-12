# Titles and powers in the database (12 Dec 2026)

The data model under P0.30 People to P0.39 Audit log, built from vision section 5, R73, R76, and the signed-off Figma (P0.32 Give a title, P0.33 Powers list, P0.34 Titles, P0.35 Right to grant powers). I wrote it while abdallah was away; every choice follows from those sources. The one that needed a call is marked **(call)**, and abdallah can overrule it.

| Decision | Reason |
|---|---|
| **The catalogue is the one Figma draws:** Workshops and applicants, Attendance, People and profile answers, Titles and powers, Pictures and tags, Club page posts, Inventory, Pardon a loan, Points (`public.powers`, keys `workshops`, `attendance`, `people`, `titles`, `pictures`, `club_posts`, `inventory`, `pardon_loan`, `points`). Each power has a view part and an edit part. Workshops, attendance and pictures can also be given for one event. Later phases add rows for their own powers, for example Tickets, Contacts and Audit log. | The design is signed off; vision 5.3 calls its longer list "a first draft, to refine". |
| **Titles** (`public.titles`) are built in (with a key the app translates: `app_admin`, `president`, `member`, ...) or custom (only a name, R78). Each title has: "Shown on the board" (R76, defaults from the vision); "all powers" (App admin, President: "1 person, all powers" in P0.34); and "per workshop" (Mentor). | Vision 5.1, R76, P0.34. |
| **A title comes with powers** (`title_powers`, view and edit ticked separately). Holding it grants them, and removing it takes them away (R73). Extra powers for one person, club-wide or for one event, live in `person_powers`. Holding a title can also be for one event (`title_holders.event`). | Vision 5.1, R73. |
| **The app admin is whoever holds the built-in App admin title.** They hold every power and always may grant. **The app admin is the club account wameedhapp@gmail.com** (abdallah, 12 Dec: it "sees everything and does everything"); migration `app_admin` gives it the title, and gives it again if the account is ever made anew. | Only the app admin grants powers (decided 6 Dec). |
| **The right to grant powers is "Titles and powers, edit".** **(call)** P0.35 is the screen that gives and takes back that one power, and only the app admin may give it. Someone with it gives titles and powers (P0.32), but cannot change the powers of the app admin or of anyone else who holds the right. | P0.33 lists "Titles and powers" with an edit column holding only the admin; P0.35 is "delegate and take back"; vision 5.2: board members can't change each other's powers. |
| **View and edit stay separate** everywhere: `has_power(power, edit)` checks the edit part or the view part, and edit does not imply view. | Decided 7 Dec. |
| **Events have no table yet**, so `event` is a plain uuid for now. It gets its foreign key when Workshops (phase 1) creates the table. | One thing at a time. |
| **The audit log** (`app.audit_log`) is written by triggers in the same transaction: titles, title powers, title holders, person powers, suspensions and account closing. Nobody can change or delete an entry; who reads it comes with P0.39. | Vision 17.4. |


## 12 Dec, later: the catalogue drives the lists

abdallah: every power that exists in the database shows up in the app by itself (P0.33's power list, a title's defaults, a person's extra powers), named from its key and grouped by `grp`. 13 powers were added (migration `more_powers`, 22 in all). Dividing powers into finer sections and details, in Figma and in the app, is left for much later.

## 12 Dec, later still: powers name themselves

Migration `power_names`: `public.power_groups` (Workshops, People, Media, Club, Operations, each named in en, fr, ar) and, on every power, `name` and `description` in en, fr and ar (a power without its three names is refused). Names follow Figma P0.32 and P0.33. The description isn't drawn in Figma, so the app doesn't show it until Figma does. Club page posts sit under Media, as P0.32 draws them. The app reads it all with `Supa::power_catalogue`. Splitting a power later is a migration that copies every grant to the new parts. Powers come from features (migrations), never from a button in the app: a power nothing checks would do nothing.
