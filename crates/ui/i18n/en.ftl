# Interface text, English. Every id here exists in fr.ftl and ar.ftl too (tested).

app-name = Wameedh

## P0.02 First opening
first-title = Workshops, projects and the people who make them, at IGEE.
first-body = Browse without an account. You only need one when you sign up for something.
first-language = Language
first-agree = I agree to the{" "}
first-terms = terms and conditions
first-continue = Continue

## P0.03 404
not-found-title = This page has a cold solder joint
not-found-body = This page doesn’t exist.
## Shared
# Before an error code: "Error W-404".
error-word = Error
go-back = Go back

## P0.04 Phone shell
tab-workshops = Workshops
tab-projects = Projects
tab-club = Club
tab-manage = Manage
tab-me = Me
inbox = Inbox
search = Search
offline-line = Offline. Your tickets still open.
## Section headers
this-week = This week
see-all = See all

## P0.05 PC shell
home = Home
jump = Search or jump to
settings = Settings
tool-people = People
tool-workshops = Workshop management
tool-checkin = Check-in
tool-media = Media
tool-certificates = Certificates
tool-logistics = Logistics
tool-tickets = Tickets
tool-contacts = Contacts
tool-papers = Secretary
tool-timetables = Timetables
tool-audit = Audit log
offline-pc = You’re offline. Your tickets and the workshops you opened still show
offline-web = You’re offline. This page shows what was loaded before; it updates when you’re back
homescreen-title = Get reminders on this iPhone
homescreen-body = Safari sends notifications only to apps on the Home Screen. Tap Share, then Add to Home Screen, then open Wameedh from there.
pick-workshop = Pick a workshop to see it here
search-workshops = Search workshops
clear-search = Clear
sidebar-collapse = Collapse the sidebar
sidebar-open = Open the sidebar
palette-placeholder = Type a workshop, a person, a room or an action
palette-recent = Recent
palette-actions = Actions
palette-offline = You’re offline. Only pages and workshops saved on this PC show
palette-none = Nothing matches “{ $query }”
palette-none-hint = Try a workshop name, a person or a room.
palette-did-you-mean = Did you mean { $suggestion }?

# P0.10 Log in
login-title = Log in
login-sub = Use your username, email or phone number.
login-ident = Username, email or phone
login-password = Password
login-forgot = Forgot password?
login-no-account = No account yet?
login-create = Create one
login-wrong = That password doesn’t match this account. Try again, or reset it below.
login-wrong-field = Wrong password, { $n } of { $max } tries
login-unknown = No account uses this. Check it, or create an account
login-locked = Too many wrong passwords. Wait 15 minutes, or reset your password. Error A-429
login-offline = You’re offline

# P0.11 Create an account
signup-title = Create an account
signup-sub = Three things now. The rest comes after, only what the club needs.
signup-name = Full name
signup-name-hint = As on your student card, so certificates are right
signup-email = Email
signup-email-hint = We send a code here
signup-password = Password
signup-password-hint = At least 8 characters
signup-taken = An account already uses this email. Log in instead, or reset the password.
signup-offline = You’re offline. Connect to the internet to continue
signup-note = An account keeps your tickets and certificates. It doesn’t make you a member and doesn’t commit you to anything.
signup-button = Create account
signup-have-one = Already have one?

# P0.17 Me (visitor and account, not a member)
me-visitor-lead = Log in to see your tickets, certificates and member card.
me-about = About Wameedh
me-yours = Yours
me-tickets = My tickets
me-certificates = Certificates
me-none-yet = None yet
me-account = Account
me-edit-profile = Edit profile
me-level-group = { $level }, group { $group }
me-group = Group { $group }
me-left = { $n ->
    [one] Your profile has 1 question left.
   *[other] Your profile has { $n } questions left.
} Some workshops need them to apply.
me-finish = Finish
me-offline = You’re offline. Your member card and tickets still open
me-error-title = Your tickets and certificates didn’t load
me-error-body = The server answered with an error. Try again in a moment. Error { $code }
me-retry = Try again

# P0.12 Verify your email
verify-title = Check your email
verify-sub = We sent a 6-digit code to { $email }.
verify-code = 6-digit code
verify-hint = It works for 10 minutes. Check spam if it isn’t there.
verify-wrong = That code doesn’t match. Check the latest email.
verify-expired = This code expired after 10 minutes. Send a new one.
verify-many = Too many wrong codes. Send a new code to try again. Error A-429
verify-resent = A new code is on its way to your email. The old one no longer works
verify-send-new = Send a new code
verify-send-in = Send again in { $time }
verify-change = Change email
verify-button = Verify

## P0.13 Complete your profile (Figma 30:2578)
profile-later = Later
profile-cancel = Cancel
profile-title = Complete your profile
profile-sub = Answers with an open lock can’t be changed once saved.
profile-apply-title = A few answers before you apply
profile-apply-sub = { $workshop } needs these. Answers with an open lock can’t be changed once saved.
profile-progress = { $done } of { $total } answered
profile-photo = Photo
profile-photo-add = Add a photo
profile-photo-change = Change
profile-username-hint = Others find you with { $name }
profile-taken = Taken. Try { $a } or { $b }
profile-taken-one = Taken. Try { $a }
profile-taken-phone = Another account uses this number.
profile-username-format = 3 to 30 letters, digits, dots or underscores.
profile-phone-format = Type it like 0550 41 27 93.
profile-yes = Yes
profile-no = No
profile-needs-look = { $n ->
    [one] 1 answer needs a look before saving.
   *[other] { $n } answers need a look before saving.
}
profile-not-saved = Your answers didn’t save. They’re still here. Try again. Error D-500
profile-offline = You’re offline. Your answers stay here and save when you’re back
profile-photo-big = { $name } is { $size } MB. The limit is 5 MB. Error F-413
profile-photo-type = { $name } can’t be used. JPG or PNG only. Error F-415
profile-photo-failed = { $name } didn’t upload. Try again. Error { $code }
profile-mistake = Made a mistake? Email wameedh.sc@gmail.com
profile-save = Save
profile-apply-save = Save and continue to apply

## P0.14 Forgot password
reset-title = Reset your password
reset-sub = Your username, email or phone. We send a code to the email on the account.
reset-unknown = No account uses this. Check the spelling, or create one.
reset-offline = You’re offline. Connect to the internet to reset your password
reset-send = Send code
reset-hint = It works for 10 minutes.
reset-continue = Continue
reset-new-title = New password
reset-new-sub = At least 8 characters. Other devices get logged out.
reset-new-label = New password
reset-save = Save and log in

## P0.15 Sign-in-needed sheet: one title per action that needs an account
signin-apply = Log in to apply

# P0.19 Edit profile
edit-title = Edit profile
edit-name = Full name
edit-email = Email
edit-email-hint = Changing it sends a code to the new email
edit-phone-hint = Not public. Only the club’s admins see your number, to reach you about workshops.
edit-contact = Contact
edit-public = Public
edit-on-profile = On your profile
edit-admins-only = Only admins see this
contact-phone = Phone
contact-email = Email
contact-linkedin = LinkedIn
contact-instagram = Instagram
contact-telegram = Telegram
contact-github = GitHub
edit-add = Add
edit-link = Link
edit-locked = Locked. Ask an admin to change this.
edit-from-club = From the club
edit-change = Change
edit-club-ask = Ask an admin to change these.
edit-club-ask-others = Ask an admin to change the others.
edit-club-failed = Your change didn’t save. Try again. Error { $code }
edit-save = Save
edit-saved = Saved
edit-not-saved = Your changes didn’t save. Nothing was lost on this screen. Try again. Error D-500
edit-offline = You’re offline. Your changes stay here and save when you’re back
edit-github-linked = GitHub linked.
edit-github-linked-repo = GitHub linked. You’re in the { $repo } repository
edit-github-refused = GitHub didn’t link your account. Try again. Error { $code }
edit-add-title = Add { $what }
edit-change-title = Change { $what }
edit-instagram-label = Instagram link or username
edit-linkedin-label = LinkedIn link
edit-linkedin-bad = Paste the link to your profile, like linkedin.com/in/your-name
edit-instagram-bad = Type your username, like @your.name
edit-cancel = Cancel

## P0.20 Settings
settings-display = Display
settings-language = Language
settings-theme = Theme
settings-night = Night
settings-frostlight = Frostlight
settings-notifications = Notifications
settings-applied = Workshops you applied to
settings-new = New workshops for you
settings-news = Club news
settings-not-saved = That wasn’t saved. Try again. Error { $code }
settings-link = Link your account
settings-discord-join = Join the club’s server
lg-why = Link GitHub to be added to your project’s repository on your own.
lg-link = Link GitHub
lg-link-another = Link another account
lg-try-again = Try again
lg-waiting = GitHub opened in your browser. Come back here once you’ve allowed it.
lg-used = This GitHub account is linked to another Wameedh account. Unlink it there, or ask an admin. Error G-409
lg-cancelled = Linking stopped in GitHub. Nothing changed.
lg-failed = GitHub didn’t answer. Try again in a minute. Error { $code }
lg-not-unlinked = GitHub is still linked. Try again. Error { $code }
lg-error = Your GitHub account didn’t load
lg-offline = You’re offline. Linking waits for the connection
lg-account = Account
lg-linked = Linked
lg-unlink = Unlink
lg-unlink-title = Unlink GitHub?
lg-unlink-body = You stay in the repositories you’re in. New projects won’t add you until you link again.
settings-the-app = The app
settings-about = About
settings-privacy = Privacy questions
settings-terms = Terms and conditions
settings-app = About the app
settings-version = Version { $v }
settings-log-out = Log out
settings-offline = You’re offline. Theme and language change now; the rest saves when you’re back
settings-logged-out = You’re logged out.
settings-undo = Undo
settings-delete = Delete account

## P0.21 Delete account
delete-title = Delete your account
delete-cant-undo = This can’t be undone.
delete-removed = Removed
delete-removed-profile = Your login, and your profile for other members
delete-kept = Kept
delete-kept-work = What you did and uploaded, and your certificates
delete-confirm-username = Type your username to confirm
delete-confirm-email = Type your email to confirm
delete-send-code = Email me a code
delete-code-sent = We sent it to { $email }. It works for 10 minutes.
delete-expired = This code expired after 10 minutes. Go back to send a new one.
delete-many = Too many wrong codes. Go back to send a new one. Error A-429
delete-keep = Keep my account
delete-for-good = Delete for good
delete-error = Your account wasn’t deleted. Nothing changed. Try again, or email wameedh.sc@gmail.com. Error { $code }
delete-done-title = Your account is deleted
delete-done-body = A copy of this goes to your email. You can create a new account at any time.
delete-done-body-no-email = You can create a new account at any time.
delete-close = Close the app

## P0.22 Session ended or suspended
standing-suspended-title = Applying is paused for you
standing-since-until = Since { $since }, until { $until }.
standing-since = Since { $since }.
standing-from = From { $name }, { $title }: “{ $message }”
standing-from-untitled = From { $name }: “{ $message }”
standing-questions = Questions: wameedh.sc@gmail.com
standing-understood = Understood
standing-ended-title = You were logged out
standing-ended-body = Your password changed on another device. Log in again to continue.
standing-log-in = Log in
standing-closed-title = This account is closed
standing-closed-who = { $who }, closed { $on }.
standing-closed-other = Another account has your student ID: sign in with that one instead.
standing-closed-button = Sign in with another account

# The server failed above a form (P0.10 to P0.14, 12 Dec).
server-error = The server answered with an error. Try again in a moment. Error { $code }
signup-not-sent = We couldn’t send the code to your email, so the account wasn’t created. Try again in a moment. Error N-500
reset-not-sent = We couldn’t send the code to your email. Try again in a moment. Error N-500

# P0.30 People
people-search = Name or username
choice-all = All
search-clear = Clear
people-export = Export
people-give-title = Give a title
people-filter-title = Title
people-filter-level = Level
people-filter-group = Group
people-filter-inactive = Inactive
people-filter-same = Same student ID
people-inactive-only = Inactive only
people-inactive-hide = Active only
people-same-only = Only accounts that share one
people-col-name = Name
people-col-username = Username
people-col-title = Title
people-col-level = Level
people-col-since = Since
people-col-email = Email
people-col-phone = Phone
people-col-student-id = Student ID
people-count = { $shown } of { $total } people.
people-count-limited = { $shown } of { $total } people. Searching by email, phone or student ID needs the people power (view).
people-level-group = { $level }, group { $group }
people-member-since = Member since { $since }
people-account-since = Account since { $since }
people-same-caption = Same student ID, { $id }. { $n } accounts
people-same-caption-short = Same student ID. { $n } accounts
people-same-message = Another account has the same student ID: { $who }, since { $since }.
people-same-message-member = Another account has the same student ID: { $who }, Member since { $since }.
people-open = Open
people-open-other = Open { $who }
people-close-account = Close this account
people-nothing = No titles, no applications, no tickets.
people-links = Titles and powers
people-titles = Titles
people-powers = Powers
people-title-since = Since { $since }, club-wide
people-title-since-event = Since { $since }, one workshop only
people-title-since-place = Since { $since }, { $place } only
people-power-view = View
people-power-edit = Edit
people-power-view-edit = View and edit
people-power-club = { $what }, club-wide
people-power-event = { $what }, one workshop only
people-power-place = { $what }, { $place } only
people-no-match = No one matches “{ $q }”
people-no-match-body = Try a name, username or student ID.
people-no-match-body-limited = Try a name or username.
people-error = People didn’t load
people-blocked = People isn’t yours
people-blocked-body = Ask the app admin if you need it. Error A-403
people-offline = You’re offline. This list is from { $time } today. Changes wait until you’re back

# Built-in titles (P0.32); titles the admin adds keep their own name.

## P0.31 Person
person-tab-person = Person
person-tab-titles = Titles
person-tab-powers = Powers
person-tab-points = Points and stars
person-tab-attendance = Attendance
person-tab-log = Log
person-give-star = Give stars
person-notify = Send a notification
person-suspend = Suspend
person-answers = Profile answers
person-admin-fields = Filled by admins
person-add-field = Add a field
person-notes = Internal notes
person-add-note = Add a note
person-note-by = { $who }, { $day }
person-contact = Contact
person-public = Public
person-q-username = Username
person-q-phone = Phone
person-q-student-id = Student ID
person-q-igee-student = IGEE student
person-q-level-group = Level and group
person-q-heard-from = Heard about the app from
person-q-knew-wameedh = { $gender ->
    [female] What she knew about Wameedh
    [male] What he knew about Wameedh
   *[other] What they knew about Wameedh
}
person-locked-unlock = Locked. Unlock
person-no-titles = No titles.
person-card-failed = Titles and powers didn’t load. Error D-500
person-where-club = Club-wide
person-where-event = One workshop
person-give-powers = Give powers
person-col-power = Power
person-col-where = Where
person-error = { $name }’s profile didn’t load
person-error-body = The server answered with an error. Try again in a moment. Error { $code }

## P1.10 Manage (phone)
tool-people-line = Accounts, titles and powers
tool-workshops-line = Create, edit, publish
tool-checkin-line = Scan tickets
tool-media-line = Pictures and videos
tool-certificates-line = Confirm, designs, feedback
tool-logistics-line = Stock and loans
tool-tickets-line = The club’s open tickets
tool-contacts-line = Companies, clubs, institutions
tool-papers-line = Waiting, accepted, refused
tool-timetables-line = Groups’ timetables and the year
tool-audit-line = Every change, who and when
manage-your-tools = Your tools

## P0.32 Give a title
give-title = Give a title
give-title-to = Give { $name } a title
give-title-the = Give { $name } the { $title } title
give-title-many = Give { $name } { $n } titles
give-title-done-one = { $first } has the { $title } title
give-title-done-many = { $first } has { $n } new titles
give-steps = Steps
give-step-person = Person
give-step-titles = Titles
give-step-powers = Powers
give-step-where = Where
give-step-review = Review
give-who = Who
give-who-helper = Search by name or username. Email, phone and student ID need the people power
give-titles-lead = { $first } has: { $titles }. Tick the titles to add.
give-titles-lead-none = Tick the titles to add.
title-line-media-team = Pictures, tags, certificate designs
title-line-mentor = Leads a team inside a workshop
title-line-teacher = Teaches a group
title-line-head-of-logistics = Inventory and lending
give-powers-lead = { $title }’s powers come ticked. Untick any { $first } shouldn’t have; anything you add is for { $first } only.
give-powers-lead-many = These titles’ powers come ticked. Untick any { $first } shouldn’t have; anything you add is for { $first } only.
give-powers-lead-none = Tick the powers to give { $first }.
give-view-of = View: { $power }
give-edit-of = Edit: { $power }
give-select-all = Select all
give-clear-all = Clear all
give-where-lead = Where these powers apply.
give-where-club = The whole club
give-where-one = One workshop or event
give-place = Workshop or event
give-until = Until
give-until-mandate = End of the { $years } mandate
give-until-place = When { $name } ends
give-until-always = No end
give-where-club-mandate = The whole club, until the end of the { $years } mandate
give-where-club-always = The whole club, with no end
give-where-place = { $name }, until it ends
give-where-place-always = { $name }, with no end
give-view-edit = View and edit
give-row-person = Person
give-row-title = Title
give-row-titles = Titles
give-row-where = Where
give-note = { $first } gets a note in Inbox. If the title is taken away, the powers it came with go too.
give-note-powers = { $first } gets a note in Inbox.
give-failed = { $n ->
    [0] The powers weren’t given
    [one] The title wasn’t given
   *[other] The titles weren’t given
}. Nothing changed for { $first }. Try again. Error { $code }
give-done-banner = Given just now. { $gender ->
    [female] She
    [male] He
   *[other] They
} got a note in Inbox
give-open-profile = Open { $first }’s profile
give-another = Give another title
give-cancel = Cancel
give-back = Back
give-next = Next
give-the-title = Give the title
give-the-titles = Give the titles
give-the-powers = Give the powers

## P0.33 Powers list
powers-title = Powers
powers-lead = Each power comes in two parts. View lets someone see; edit lets them change. They are given separately.
powers-can-edit = Can edit
powers-can-view = Can view
powers-per-event = Per event
powers-guests-waiting = { $n ->
    [one] 1 guest waiting
   *[other] { $n } guests waiting
  }
powers-error = Powers didn’t load

## P0.34 Titles
titles-title = Titles
titles-new = New title
titles-line-all = { $n ->
    [one] 1 person
   *[other] { $n } people
}, all powers
titles-line-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
titles-line-workshop = { $n ->
    [one] 1 person
   *[other] { $n } people
}, per workshop
titles-name = Name (English)
titles-name-fr = Name (French)
titles-name-ar = Name (Arabic)
titles-name-needed = Write the name in English at least
titles-on-board = Shown on the board
titles-powers-lead = Powers that come with this title. Everyone holding it has them; they go when the title is taken away.
titles-save = Save
titles-delete = Delete title
titles-saved = Saved. { $n ->
    [one] 1 person with this title keeps
   *[other] { $n } people with this title keep
} the powers they already have
titles-saved-none = Saved.
titles-failed = The title didn’t save. Your changes are still here. Try again. Error { $code }
titles-delete-title = Delete the { $title } title?
titles-delete-body = { $n ->
    [one] 1 person has it
   *[other] { $n } people have it
}. They lose the title; the powers it gave them go too, unless they were given one by one. The log keeps who had it.
titles-delete-body-none = Nobody has it. The log keeps that it existed.
titles-delete-confirm = Delete the title
titles-error = Titles didn’t load

## P0.35 Right to grant powers
grant-title = Who can give titles and powers
grant-lead = Only you, the app admin, can by default. People you add here can give any title and power they hold themselves, never more.
grant-col-person = Person
grant-col-since = Since
grant-app-admin = { $name } (app admin)
grant-always = Always
grant-take = Take back
grant-add = Add someone
grant-add-title = Let someone give titles and powers
grant-add-body = They can give any title and power they hold themselves, never more.
grant-who-helper = Search by name or username
grant-add-who = Add { $name }
grant-take-title = Take back from { $name }?
grant-take-body = Titles and powers { $gender ->
    [female] she already gave stay. She can’t
    [male] he already gave stay. He can’t
   *[other] already given stay. They can’t
} give new ones.
grant-failed = That didn’t save. Nothing changed. Try again. Error { $code }
grant-error = This list didn’t load

## P0.36 Suspend or ban
suspend-title = Suspend { $name }
suspend-ban-title = Ban { $name }
suspend-kind = Suspend or ban
suspend-until-date = Suspend until a date
suspend-ban = Ban
suspend-do = Suspend
suspend-until = Until
suspend-reason = Reason, shown to { $gender ->
    [female] her
    [male] him
   *[other] them
}
suspend-reason-needed = Write the reason
suspend-happens = What happens
suspend-happens-logout = { $gender ->
    [female] She is
    [male] He is
   *[other] They are
} logged out on every device
suspend-happens-chats = Removed from the Telegram group and the Discord server
suspend-happens-applications = { $gender ->
    [female] Her
    [male] His
   *[other] Their
} applications are withdrawn; certificates and history stay
suspend-failed = The suspension didn’t go through. Nothing changed. Try again. Error { $code }
suspend-ban-failed = The ban didn’t go through. Nothing changed. Try again. Error { $code }
suspend-done = { $first } is suspended until { $until }. { $gender ->
    [female] She was
    [male] He was
   *[other] They were
} logged out
suspend-done-chats = { $first } is suspended until { $until }. { $gender ->
    [female] She was
    [male] He was
   *[other] They were
} logged out and removed from Telegram and Discord
suspend-banned = { $first } is banned. { $gender ->
    [female] She was
    [male] He was
   *[other] They were
} logged out and can’t sign in
suspend-banned-chats = { $first } is banned. { $gender ->
    [female] She was
    [male] He was
   *[other] They were
} logged out and removed from Telegram and Discord
suspend-end = End the suspension now
suspend-end-ban = End the ban now

## P0.31b Close the account
close-title = Close { $who }?
close-closed-title = { $who } is closed
close-body = { $first } can’t sign in to this account anymore. Its history stays. You can open it again later.
close-body-other = { $first } can’t sign in to this account anymore. Its history stays and isn’t moved; { $other } isn’t touched. You can open it again later.
close-reason = Reason, for the log
close-do = Close the account
close-closing = Signing { $first } out of this account everywhere.
close-closed-by = Closed { $on } by { $by }.
close-closed-on = Closed { $on }.
close-closed-reason = Reason: { $reason }
close-in-log = It’s in the log.
close-reopen = Open it again
close-done = Done
close-try-again = Try again
close-failed = Not closed: the club’s server didn’t answer. Nothing changed; try again. Error { $code }
person-close-account = Close the account

## P0.38 Past boards
boards-title = Past boards
boards-empty = No past boards yet
boards-empty-body = The first one appears when you end the { $years } mandate.
boards-error = Past boards didn’t load

## P0.39 Audit log
audit-title = Audit log
audit-filter-powers = Powers
audit-filter-attendance = Attendance overrides
audit-filter-certificates = Certificates
audit-filter-writeoffs = Write-offs
audit-filter-bans = Bans
audit-opt-titles = Titles given or taken back
audit-opt-powers = Powers given or taken back
audit-opt-editor = Titles edited
audit-opt-present = Marked present by hand
audit-opt-absent = Marked absent by hand
audit-opt-undone = Check-ins undone
audit-opt-cert-confirmed = Certificates confirmed
audit-opt-cert-changed = Certificates changed
audit-opt-written = Components written off
audit-opt-suspended = Suspensions
audit-opt-banned = Bans
audit-opt-closed = Accounts closed
audit-col-when = When
audit-col-who = Who
audit-col-what = What
audit-when = { $day }, { $time }
audit-phone-line = { $by }: { $what }. { $when }
audit-note = Entries can’t be edited or deleted, by anyone.
audit-error = The audit log didn’t load
audit-empty = Nothing in the log yet
audit-empty-body = Titles, powers, suspensions and bans appear here as they happen.
audit-empty-filter = No entries match these filters
audit-empty-filter-body = Nothing like this happened yet.
audit-clear = Clear the filters
audit-by = By
audit-for = For
audit-when-label = When
audit-reason = Reason
audit-old = Old value
audit-new = New value
audit-view-edit = View and edit
audit-view = View
audit-edit = Edit
audit-nothing = nothing
audit-reason-tail = Reason: { $reason }
audit-val-suspended = Suspended until { $until }
audit-val-banned = Banned
audit-val-ended = Ended
audit-val-open = Open
audit-val-closed = Closed
audit-what-title_given = Gave { $person } { $title }
audit-what-title_taken = Took { $title } back from { $person }
audit-what-power_given = Gave { $person } { $power }: { $parts }
audit-what-power_changed = Changed { $person }’s { $power } to { $parts }
audit-what-power_taken = Took { $power } back from { $person }
audit-what-title_created = Made the title { $title }
audit-what-title_edited = Edited the title { $title }
audit-what-title_renamed = Renamed the title { $old } to { $title }
audit-what-title_deleted = Deleted the title { $title }
audit-what-title_powers = { $title } now comes with { $power }: { $parts }
audit-what-title_powers_removed = { $title } no longer comes with { $power }
audit-what-suspended = Suspended { $person } until { $until }
audit-what-banned = Banned { $person }
audit-what-suspension_ended = Ended { $person }’s suspension
audit-what-account_closed = Closed { $person }’s account
audit-what-account_reopened = Opened { $person }’s account again
audit-what-board_saved = Saved { $person } on the { $years } board
audit-at-session = { $place }, session { $n }
audit-at-none = something deleted since
audit-what-marked_present = Marked { $who } present at { $where }
audit-what-marked_absent = Marked { $who } absent at { $where }
audit-what-marked_justified = Marked { $who } absent with a reason at { $where }
audit-what-checkin_undone = Cleared the attendance of { $who } at { $where }
audit-what-certificate_confirmed = Confirmed the certificate of { $who }: { $where }
audit-what-certificate_confirmed_many = Confirmed { $count } certificates: { $where }
audit-what-certificate_changed = Changed the certificate of { $who }: { $where }
audit-what-certificate_added = Added a certificate for { $who }: { $where }
audit-what-certificate_added_many = Added { $count } certificates: { $where }
audit-what-certificate_withdrawn = Withdrew the certificate of { $who }: { $where }
audit-what-written_off = Wrote off { $where }: { $count }
audit-kind-attendance = Attendance changed
audit-kind-checkin_undone = Check-in undone
audit-kind-certificate_confirmed = Certificate confirmed
audit-kind-certificate_changed = Certificate changed
audit-kind-certificate_added = Certificate added
audit-kind-certificate_withdrawn = Certificate withdrawn
audit-kind-written_off = Components written off
audit-what-other = Changed something
audit-kind-title_given = Title given
audit-kind-title_taken = Title taken back
audit-kind-power_given = Power given
audit-kind-power_changed = Power changed
audit-kind-power_taken = Power taken back
audit-kind-title_created = Title made
audit-kind-title_edited = Title edited
audit-kind-title_deleted = Title deleted
audit-kind-title_powers = Title’s powers changed
audit-kind-suspended = Suspended
audit-kind-banned = Banned
audit-kind-suspension_ended = Suspension ended
audit-kind-account_closed = Account closed
audit-kind-account_reopened = Account opened again
audit-kind-board_saved = Board saved
audit-kind-other = Change

## P0.40 Profile questions
pq-title = Profile questions
pq-preview = Preview
pq-add = Add question
pq-add-field = Add a field
pq-members = Asked of members
pq-admins = Filled by admins
pq-members-lead = Asked right after someone opens an account, in this order. Drag to reorder. Changes apply at once, no update needed.
pq-admins-lead = Admins fill these in on a person’s page. Each field says if the person sees it.
pq-kind-photo = Photo
pq-kind-short = Short text
pq-kind-long = Long text
pq-kind-number = Number
pq-kind-phone = Phone
pq-kind-email = Email
pq-kind-choice = One choice
pq-kind-multi = Several choices
pq-kind-yes-no = Yes or no
pq-kind-date = Date
pq-kind-file = File, saved to Drive
pq-digits = { $n } digits
pq-required = Required
pq-optional = Optional
pq-unique = Unique
pq-locks = Locks once answered
pq-seen-everyone = Everyone sees it
pq-seen-admins = Admins see it
pq-fills = Fills applications
pq-field-shown = Shown to the person
pq-field-hidden = Hidden from the person
pq-field-locked = Locked
pq-more = More for { $name }
pq-move-up = Move up
pq-move-down = Move down
pq-delete = Delete
pq-delete-title = Delete “{ $name }”
pq-delete-body = { $count } people answered it. Their answers stay in the log and in exports made before today; they’re gone from profiles.
pq-delete-none = Nobody answered it yet.
pq-delete-question = Delete the question
pq-delete-field = Delete the field
pq-order-failed = The new order didn’t save. The list is back as it was. Try again. Error { $code }
pq-delete-failed = The question wasn’t deleted. Try again. Error { $code }
pq-error = The profile questions didn’t load
pq-empty = No profile questions
pq-empty-body = New accounts go straight in after the email code. Add a question to ask them something first.
pq-admins-empty = No fields for admins
pq-admins-empty-body = Add a field to keep something about each person that admins fill in.
pq-preview-note = As people see it
pq-preview-page = On a person’s page

## P0.41 Profile question editor
pq-edit = Edit
qe-new-question = New question
qe-new-field = New field
qe-en = Question (English)
qe-fr = Question (French)
qe-ar = Question (Arabic)
qe-field-en = Field (English)
qe-field-fr = Field (French)
qe-field-ar = Field (Arabic)
qe-en-question = Write the question in English at least
qe-en-field = Write the field in English at least
qe-type = Answer type
qe-rules = Rules
qe-required = Required
qe-locks = Locks once answered
qe-locks-caption = Only an admin can unlock it
qe-fills = Fills application forms
qe-fills-caption = When a workshop asks the same question
qe-seen-by = Who sees the answer
qe-seen-everyone = Everyone
qe-seen-admins = Admins with the people power (view)
qe-asks-reason = Ask for a reason
qe-asks-reason-caption = Kept in the log
qe-sees = The person sees it
qe-sees-caption = On their profile, under From the club
qe-changes = The person can change it
qe-tag-note = Note on tagged pictures
qe-tag-note-caption = The media team sees it where the person is tagged
qe-changed-by = Who can change it
qe-changed-people = People power (edit)
qe-changed-media = People power (edit) and the media team
qe-save = Save
qe-saving = Saving
qe-remove = Remove question
qe-remove-field = Remove field
qe-saved = Saved. People see it the next time they open their profile
qe-saved-field = Saved. Admins see it on each person’s page
qe-failed = The question didn’t save. Your changes are still here. Try again. Error { $code }
qe-failed-field = The field didn’t save. Your changes are still here. Try again. Error { $code }
qe-types = Answer types
qe-types-note = The same ones as the application form builder.
qe-choices = Choices
qe-choices-en = English
qe-choices-fr = French
qe-choices-ar = Arabic
qe-choices-order = English, then French, then Arabic
qe-choices-add = Add a choice
qe-choices-remove = Remove this choice
qe-choices-two = Add at least two choices

## P0.42 Unlock an answer
unlock-title = Unlock one answer
unlock-body = “{ $question }” { $name } can change it once, then it locks again.
unlock-reason = Reason, kept in the audit log
unlock-do = Unlock
unlock-doing = Unlocking
unlock-failed = The answer is still locked. Try again. Error { $code }
unlock-done = Unlocked. { $name } can change this answer once; it locks again when { $gender ->
    [female] she saves
    [male] he saves
   *[other] they save
}
audit-what-answer_unlocked = Unlocked { $person }’s answer to “{ $question }”
audit-kind-answer_unlocked = Answer unlocked

## P0.43 Audience rule editor
aud-title-page = Who can see and apply
aud-see = Who can see it
aud-apply = Who can apply
aud-anyone = Anyone, no account
aud-accounts = Accounts
aud-members = Members
aud-conditions = Conditions
aud-same = Same as who can see
aud-see-where = Show to people where
aud-apply-where = Let people apply where
aud-and = and
aud-or = or
aud-about = What it is about
aud-compare = Comparison
aud-answer = Answer
aud-title = Title
aud-power = Power
aud-yes = Yes
aud-no = No
aud-op-is = is
aud-op-is-not = is not
aud-op-one-of = is one of
aud-op-at-least = is at least
aud-op-at-most = is at most
aud-op-edit = can edit
aud-op-view = can view
aud-remove = Remove the condition
aud-add-condition = Add condition
aud-add-group = Add group
aud-today = Matches today
aud-count-see = { $n ->
    [one] 1 person can see it
   *[other] { $n } people can see it
}
aud-count-anyone = Anyone can see it, even without an account
aud-count-nobody = Nobody can see it
aud-count-apply = { $n } of them can apply
aud-count-apply-accounts = { $n ->
    [one] 1 account can apply
   *[other] { $n } accounts can apply
}
aud-count-nobody-apply = Nobody can apply
aud-why-answered = { $n ->
    [one] 1 account doesn’t see it because it answered { $answer } to “{ $question }”.
   *[other] { $n } accounts don’t see it because they answered { $answer } to “{ $question }”.
}
aud-why-answer = { $n ->
    [one] 1 account doesn’t see it because of its answer to “{ $question }”.
   *[other] { $n } accounts don’t see it because of their answer to “{ $question }”.
}
aud-why-unanswered = { $n ->
    [one] 1 hasn’t answered yet; it sees it once it does.
   *[other] { $n } haven’t answered yet; they see it once they do.
}
aud-why-unanswered-only = { $n ->
    [one] 1 account hasn’t answered “{ $question }” yet.
   *[other] { $n } accounts haven’t answered “{ $question }” yet.
}
aud-why-nobody = No account matches these conditions. Check them, or join them with “or”.
# P1.14 Audience in the workshop editor (453:198)
aud-pane-count = { $see ->
    [one] 1 person can see it
   *[other] { $see } people can see it
}, { $apply } can apply
aud-pane-counted = Counted now from profile answers
aud-unfinished = The { $nth } condition has no answer picked. Pick one, or remove the condition
aud-failed = The audience didn’t save. Your conditions are still here. Try again. Error { $code }
aud-nth-1 = first
aud-nth-2 = second
aud-nth-3 = third
aud-nth-4 = fourth
aud-nth-5 = fifth
aud-nth-6 = sixth
aud-nth-7 = seventh
aud-nth-8 = eighth
aud-nth-9 = ninth
aud-nth-10 = tenth
aud-nth-other = number { $n }

# P0.44 Fonts
fonts-title = Fonts
fonts-lead = One font per kind of text. Changes reach everyone the next time the app opens.
fonts-col-kind = Kind of text
fonts-col-preview = Preview
fonts-latin = Latin
fonts-arabic = Arabic
fonts-kind-club_name = Club name, next to the bulb
fonts-kind-large_titles = Large titles
fonts-kind-headings = Headings
fonts-kind-body = Body text
fonts-kind-buttons = Buttons
fonts-kind-labels = Labels
fonts-kind-codes = Numbers and codes
fonts-preview-large_titles = Embedded Systems
fonts-preview-headings = Open to apply
fonts-preview-body = Program an STM32 from blinking an LED.
fonts-preview-buttons = Apply
fonts-preview-labels = Closes tonight at 23:59
fonts-wordmark = Drawn wordmark
fonts-wordmark-note = The logo's own letters, the default
fonts-bundled = Bundled, the default
fonts-uploaded-on = Uploaded { $day }
fonts-menu-title = { $kind }, { $script }
fonts-all = Use for all texts
fonts-all-latin = Every kind of Latin text but the club name
fonts-all-arabic = Every kind of Arabic text but the club name
fonts-all-set = { $family } is set for every kind of Latin text. Apply to show it to everyone.
fonts-all-set-arabic = { $family } is set for every kind of Arabic text. Apply to show it to everyone.
fonts-upload = Upload a font file
fonts-apply = Apply
fonts-reset = Reset all
fonts-uploading = Uploading { $name }, { $sent } of { $total } MB
fonts-wrong = { $name } can't be used. Upload a TTF, OTF or WOFF file. Error { $code }
fonts-too-big = { $name } is bigger than 10 MB. Error { $code }
fonts-upload-failed = { $name } didn't upload. Try again. Error { $code }
fonts-added = { $family } is added. Pick it in the texts you ticked, then Apply
fonts-applied = Applied. Everyone gets the new fonts the next time the app opens
fonts-apply-failed = The fonts weren't applied. Try again. Error { $code }
fonts-reset-title = Go back to IBM Plex everywhere?
fonts-reset-body = Uploaded fonts stay in the list, so you can pick them again.
## P0.45 Public profile
pp-line = { $level }, member since { $since }
pp-line-no-level = Member since { $since }
pp-stars = { $n ->
    [one] 1 star
   *[other] { $n } stars
}
pp-about = About
pp-contact = Contact
pp-admin-view = Admin view
pp-share = Share this profile
pp-not-found = This profile isn’t here
pp-not-found-body = The account was deleted, or the link is wrong. Error W-404
pp-error = This profile didn’t load
pp-error-body = Check your connection and try again. Error { $code }
## P0.46 Send a notification
notify-title = Send a notification
notify-to = To
notify-kind = Kind
notify-note = Note
notify-warning = Warning
notify-title-field = Title
notify-title-missing = Give it a title
notify-text = Text
notify-bold = Bold
notify-italic = Italic
notify-underline = Underline
notify-link = Link: select an address in the text
notify-email = Also by email
notify-email-caption = { $n ->
    [0] Everyone gets the notification
    [one] Their notifications are off
   *[other] To the { $n } of them with notifications off
}
notify-cancel = Cancel
notify-send = { $n ->
    [one] Send
   *[other] Send to { $n }
}
notify-sent = { $n ->
    [one] Sent. It’s in their Inbox
   *[other] Sent to { $n } people. Inbox
}
notify-sent-push = { $n ->
    [one] Sent. Inbox and a push
   *[other] Sent to { $n } people. Inbox and a push
}
notify-sent-email = { $n ->
    [one] Sent. Inbox and an email
   *[other] Sent to { $n } people. Inbox and an email
}
notify-not-sent = It didn’t send. Your text is kept. Error { $code }
notify-email-not-sent = In the Inbox of { $n } people, but the emails didn’t go. Error { $code }
note-from = Note, from { $name }
note-from-warning = Warning, from { $name }
## P0.47 Past years
past-title = Past years
past-add = Add someone
past-year = Academic year
past-board = Board
past-teams = Teams
past-everyone = Everyone with a title
past-has-account = Has an account
past-no-account = No account
past-more = More for { $name }
past-error = This year didn’t load
past-empty = Nothing for { $years } yet
past-empty-body = Add who was on the board that year.
past-add-to = Add someone to { $years }
past-find = Name, username or student ID
past-add-without = Add { $name } without an account
past-add-without-note = Name only, for the history
past-edit-title = { $name } in { $years }
past-name = Name *
past-name-missing = Write their name
past-titles-that-year = Titles that year
past-add-title = Add a title
past-link = Link to an account
past-link-note = Optional. If { $name } signs up later, link the history to the account.
past-link-unknown = No account has this username or student ID
past-remove = Remove from { $years }
past-save = Save
past-saved = Saved. { $name } shows as { $titles } in { $years }.
past-removed = Removed. { $name } isn’t in { $years } any more.
past-not-saved = Not saved. Try again. Error { $code }
past-undo = Undo
past-col-name = Name
past-col-account = Account
past-col-titles = Titles
## P0.48 Handover
handover-menu = Handover
handover-title = Handover { $year }
handover-lead = Titles and their powers move on { $day }. { $n } of { $all } chosen
handover-handed = Handed over on { $day }.
handover-to = { $now } to { $next }
handover-new = New: { $next }
handover-nobody = Nobody this year
handover-and = { $first } and { $last }
handover-choose = Choose who
handover-next-year = { $title } next year
handover-now = Now: { $names }
handover-find = Name or username
handover-on = Hand over on { $day }
handover-confirm = Hand over on { $day }?
handover-confirm-body = On that day { $n } titles and their powers move to the new people. The { $out } outgoing people become members, and Past years keeps who held what. You can change names until then.
handover-not-now = Not now
handover-cancel = Cancel the handover
handover-open-past = Open Past years
handover-set = Set for { $day }, 00:00. The { $n } people concerned were told.
handover-cancelled = Cancelled. The choices are kept; hand over again when you’re ready.
handover-done = The new board has its titles and powers. { $year } is in Past years.
handover-left = { $name } left the club on { $day }. Choose another { $title }.
handover-not-set-503 = Not set: the club’s server didn’t answer. Your choices are kept; try again. Error { $code }
handover-not-set = Not set. Your choices are kept; try again. Error { $code }
handover-not-saved = Not saved. Try again. Error { $code }
handover-error = The handover didn’t load
## P0.49 Give a star
stars-points = Points
stars-only-admins = Only admins see these
stars-checkins = QR check-ins, { $n }
stars-tickets = Tickets done, { $n }
stars-volunteering = Volunteering, { $n }
stars-stars = Stars
stars-more = More: { $when }
stars-note = Stars show on { $first }’s public profile. What each was for stays in the log.
stars-error = Points and stars didn’t load
stars-give-title = Stars for { $name }
stars-reason = What it’s for
stars-reason-log = Only the log keeps this
stars-how-many = How many
stars-count = { $n ->
    [one] 1 star
   *[other] { $n } stars
}
stars-reason-missing = Say what it’s for
stars-give = { $n ->
    [one] Give 1 star
   *[other] Give { $n } stars
}
stars-given = { $n ->
    [one] Star given
   *[other] { $n } stars given
}. { $first } gets a note in Inbox
stars-take-back-title = { $n ->
    [one] Take back this star?
   *[other] Take back these { $n } stars?
}
stars-take-back-body = { $first }’s public profile shows { $n ->
    [one] one star less. The log keeps what it was for.
   *[other] { $n } fewer stars. The log keeps what they were for.
}
stars-take-back = Take back
stars-taken-back = { $n ->
    [one] Star taken back
   *[other] { $n } stars taken back
}. The log keeps it.
stars-not-saved = Not saved. Try again. Error { $code }
notify-dialog-title = Send { $name } a notification
notify-sent-to = Sent to { $first }. It’s in their Inbox
notify-sent-to-push = Sent to { $first }. Inbox and a push

## P0.18 Member card
card-member = Member
card-since = Since { $month }
card-door = Show at the door
card-offline = You’re offline. The card still scans
card-qr-open = Show the QR full screen
card-close = Close
card-turn = Turn the card over
card-turn-back = Turn the card back
band-black = Black
band-brown = Brown
band-red = Red
band-orange = Orange
band-yellow = Yellow
band-green = Green
band-blue = Blue
band-violet = Violet
band-grey = Grey
band-white = White
panel-close = Close
me-card = Member card
me-attended = Workshops attended
# P0.31 Person, Log tab (73:14156) and "Doesn't want to appear in posts" (174:79936)
plog-title_given = { $title } title given
plog-title_taken = { $title } title taken away
plog-power_given = { $power } power given, club-wide
plog-power_given_event = { $power } power given, for one event
plog-power_changed = { $power } power changed: { $parts }
plog-power_taken = { $power } power taken away
plog-suspended = Applying paused until { $until }
plog-banned = Banned
plog-suspension_ended = Pause ended
plog-account_closed = Account closed
plog-account_reopened = Account opened again
plog-answer_unlocked = Answer unlocked: { $question }
plog-star_given = Star given
plog-star_taken_back = Star taken back
plog-posts_on = Marked as not wanting to appear in posts
plog-posts_off = Marked as fine to appear in posts again
plog-other = Changed
plog-reason = Reason: { $reason }
plog-error = The log didn’t load
plog-empty = Nothing in the log yet.
plog-add-note = Add a note
plog-change-note = Change the note
plog-note = Note, only you see it
plog-save = Save
plog-only-admin = Notes on log entries: app admin only.
posts-title = { $first } doesn’t want to appear in posts
posts-reason = Reason, kept in the log
posts-reason-missing = Say why, for the log
posts-since = Since { $day }.
posts-set-by = Set by { $who }
posts-set-by-media = Set by { $who } from Media
posts-not-saved = It didn’t save. Try again. Error { $code }
# P0.31 fill a field (747:487)
fill-title = { $field } for { $name }
fill-other-file = Choose another
fill-open-file = Open it
audit-what-star_given = Gave { $person } a star
audit-what-star_taken_back = Took back a star from { $person }
audit-what-posts_on = Marked { $person } as not wanting to appear in posts
audit-what-posts_off = Marked { $person } as fine to appear in posts again
audit-kind-star_given = Star given
audit-kind-star_taken_back = Star taken back
audit-kind-posts_on = Not in posts
audit-kind-posts_off = Back in posts
fonts-up-body = Tick what it is for. It’s added to those lists; nothing changes until you pick it and Apply.
fonts-up-langs = Languages it covers
fonts-up-latin = Latin, for English and French
fonts-up-arabic = Arabic
fonts-up-kinds = Kinds of text
fonts-up-choose = Choose the file
fonts-up-none = Tick at least one language and one kind of text.
# P1.22 Workshop management, P1.11 New workshop
wm-new = New workshop
wm-prep = In preparation
wm-draft-line = Draft. { $filled } of 9 parts filled
wm-empty = Nothing in preparation
wm-empty-body = Drafts and the preparation tickets your powers cover show here.
wm-error = Workshop management didn’t load
nw-name = Name
nw-body = It starts as a draft only you and people with the workshops power can see. Everything else can be filled in later, by you or by the teams it’s handed to.
nw-create = Create draft
nw-no-name = Give the workshop a name
nw-taken = A draft is already called this. Open it, or pick another name
nw-failed = The draft wasn’t created. Try again. Error { $code }
## P1.12 Workshop editor, P1.13 Basics
we-part-basics = Basics
we-part-artwork = Artwork
we-part-audience = Audience
we-part-sessions = Sessions and rooms
we-part-seats = Seats and closing
we-part-form = Application form
we-part-feedback = Feedback
we-part-content = Session content
we-part-instructors = Instructors
we-line = Draft. { $filled } of 9 parts filled. Seen by: workshops power, media team
we-line-all = Draft. All 9 parts filled. Seen by: workshops power, media team
we-basics-line = Name, summary, description
we-missing = Missing
we-filled = Filled
we-sessions = { $n ->
    [one] 1 session
   *[other] { $n } sessions
}
we-seats = { $n ->
    [one] 1 seat
   *[other] { $n } seats
}
we-seats-line = { $seats }, { $closes }
we-closes-date = closes { $day } at { $time }
we-closes-before = closes { $h } hours before session 1
we-closes-seats = closes when seats fill
we-closes-hand = closes when an organiser closes it
we-closes-last = closes when the last session starts
sc-seats = Seats
sc-no-seats = At least 1 seat
sc-fewer = { $n } people are already accepted
sc-public = Show the seat count publicly
sc-public-off = Off: people see “Open”, not “6 of 24 left”
sc-close = Applications close
sc-way-date = On a date
sc-way-seats = When seats fill (first come)
sc-way-before_first = A set time before session 1
sc-way-by_hand = When an organiser closes them
sc-way-last = When the last session starts
sc-at = { $day } at { $time }
sc-time-title = Closing time
sc-time = Time
sc-hours-title = Before session 1
sc-hours = Hours
sc-hours-range = Between 1 and { $max } hours
we-questions = { $n ->
    [one] 1 question
   *[other] { $n } questions
}
fb-title = Application form
fb-none = No questions, one-tap apply
fb-none-caption = Organisers pick by order and level only
fb-fills = Profile answers fill these automatically when they match: name, student ID, level.
fb-empty = No questions
fb-empty-body = People apply in one tap, with their profile answers.
fb-add = Add question
fb-preview = Preview as applicant
fb-question = Question { $n }
fb-more = More for { $name }
fb-move = Move to…
fb-move-top = To the top
fb-move-after = After “{ $name }”
fb-duplicate = Duplicate
fb-required = Required
fb-delete = Delete
fb-delete-title = Delete “{ $name }”?
fb-delete-none = Nobody answered it yet.
fb-delete-body = { $count ->
    [one] 1 person already answered it.
   *[other] { $count } people already answered it.
} Their answers stay in their applications.
fb-delete-files = { $count ->
    [one] 1 person already answered it.
   *[other] { $count } people already answered it.
} Their files stay in Drive and in their applications.
fb-delete-question = Delete the question
fb-failed = The form didn’t save. Your changes are still here. Try again. Error { $code }
fb-kind-short = Short text
fb-kind-paragraph = Long text
fb-kind-number = Number
fb-kind-phone = Phone
fb-kind-email = Email
fb-kind-choice = One choice
fb-kind-checkboxes = Several choices
fb-kind-dropdown = Dropdown
fb-kind-yes_no = Yes or no
fb-kind-scale = Linear scale
fb-kind-choice_grid = One choice per row
fb-kind-checkbox_grid = Several choices per row
fb-kind-date = Date
fb-kind-time = Time
fb-kind-file = File
fb-kind-picture = Picture or GIF
fb-req = required
fb-opt = optional
fb-flag = auto-flag “{ $answer }”
fb-size = { $n } MB
fb-files = { $n ->
    [one] 1 file
   *[other] { $n } files
}
fb-or = { $a } or { $b }
fb-format-pdf = PDF
fb-format-image = image
fb-format-doc = Word file
fb-format-sheet = spreadsheet
fb-format-slides = slides
fb-format-zip = ZIP
fb-format-video = video
fb-format-audio = audio
fb-english-only = English only
fb-languages = { $count ->
    [one] 1 question isn’t in all three languages yet. Where one is missing, people see the English.
   *[other] { $count } questions aren’t in all three languages yet. Where one is missing, people see the English.
}
fq-help-en = Help text (English)
fq-help-fr = Help text (French)
fq-help-ar = Help text (Arabic)
fq-cap-en = Caption (English)
fq-cap-fr = Caption (French)
fq-cap-ar = Caption (Arabic)
fq-type = Type
fq-types = { $n } types
fq-type-picture = Picture or GIF
fq-type-short = Short answer
fq-type-paragraph = Paragraph
fq-type-number = Number
fq-type-phone = Phone
fq-type-email = Email
fq-type-choice = Multiple choice
fq-type-checkboxes = Checkboxes
fq-type-dropdown = Dropdown
fq-type-yes_no = Yes or no
fq-type-scale = Linear scale
fq-type-choice_grid = Multiple choice grid
fq-type-checkbox_grid = Checkbox grid
fq-type-date = Date
fq-type-time = Time
fq-type-file = File upload, saved to Drive
fq-limits = File limits
fq-formats = Formats
fq-size = Max size
fq-files = Files
fq-no-types = Pick at least one file type
fq-from = From
fq-to = To
fq-ends = Words at the ends
fq-rows = Rows
fq-columns = Columns
fq-add-row = Add a row
fq-add-column = Add a column
fq-grid-empty = Add at least one row and one column
fq-flag = Auto-flag
fq-flag-caption = Sends the application to the bottom of the list with a mark; it is never declined
fq-flag-when = Flag when the answer is
fq-yes = Yes
fq-no = No
fq-machine = Flag answers that look machine-written
fq-machine-caption = A hint for reviewers, never a decision
fq-picture-note = JPG, PNG, WebP or GIF. Shown between the questions; nothing to answer.
fq-picture-kinds = JPG, PNG, WebP or GIF
fq-picture-choose = Choose a picture or GIF
fq-picture-missing = Choose a picture or GIF first
af-picture-failed = The picture didn’t load. Open the form again to see it
fq-delete = Delete question
fq-saved = Saved. Applicants see it now
fq-failed = The question didn’t save. Your changes are still here. Try again. Error { $code }
af-title = Apply to { $name }
af-preview = Preview. Nothing is sent; this is how applicants see the form.
af-back = Back to the builder
af-choose = Choose a file
af-remove = Remove
af-limits = { $kinds }, up to { $n } MB
we-line-published = Published. { $filled } of 9 parts filled
we-line-published-all = Published. All 9 parts filled
we-preview = Preview
we-publish = Publish
we-delete = Delete the draft
we-delete-posted = Delete the workshop
we-delete-title = Delete { $name }?
we-delete-applied = { $n ->
    [one] 1 person applied: their application is deleted too, and they aren’t told.
   *[other] { $n } people applied: their applications are deleted too, and nobody is told.
}
we-delete-pictures = { $n ->
    [one] Its picture stays in Media.
   *[other] Its { $n } pictures and videos stay in Media.
}
wm-deleted = { $name } deleted.
wm-delete-failed = { $name } wasn’t deleted. Try again. Error { $code }
wp-missing = { $n ->
    [one] 1 part is missing
   *[other] { $n } parts are missing
}
wp-without-basics = The page shows the name only
wp-without-artwork = The page starts at the title without it
wp-without-audience = Every account can see it and apply
wp-without-sessions = No dates show until sessions are added
wp-without-seats = No seat limit; applications stay open
wp-without-form = People apply in one tap
wp-without-content = Slides can be added after publishing
wp-without-instructors = Instructors can be added after publishing
wp-body = You can publish now; the teams keep their tickets and fill these later.
wp-not-yet = Not yet
wp-anyway = Publish anyway
wp-failed = The workshop wasn’t published. It’s still a draft. Try again. Error { $code }
wp-published = { $name } is published
wp-see = { $n ->
    [one] 1 person can see it now.
   *[other] { $n } people can see it now.
}
wp-closes-date = Applications close { $day } at { $time }.
wp-closes-before = Applications close { $h } hours before session 1.
wp-closes-seats = Applications close when seats fill.
wp-closes-hand = Applications close when an organiser closes them.
wp-closes-last = Applications close when the last session starts.
wp-share = Share
wp-back = Back to the workshop
up-uploading = Uploading to the club’s Drive, { $p }%
up-saved = Saved
up-remove = Remove
up-retry = Retry
up-too-large = Too large. The limit is { $n } MB
up-then = ;{" "}
up-instead-link = share a Drive link in the text answer instead
up-wrong-type = Not { $article } { $kinds }.
up-export-pdf = {" "}Export it as PDF
up-stopped = Upload stopped when the connection dropped. Try again
up-title = Upload states
wh-title = Workshops
wh-week = Week of { $day }
wh-previous = Previous week
wh-next-week = Next week
wh-today = , today
wh-nothing = Nothing
wh-session = { $name }, session { $n }
wh-in = you’re in
wh-open = open to apply
wh-tonight = closes tonight
wh-members = members
wh-chosen = chosen people
wh-closed = applications closed
wh-nothing-on = Nothing on { $day }
wh-see-past = See past workshops
wh-next = Next: { $day }, { $name } at { $time }.
wh-offline = You’re offline. This week is from { $time } today. Your tickets still open
wh-error = This week’s workshops didn’t load
wh-show-all = All
wh-none = No workshops yet
wh-error-all = The workshops didn’t load
wh-offline-all = You’re offline. The workshops are from { $time } today. Your tickets still open
wh-show-week = Week
wh-show-month = Month
wh-previous-month = Previous month
wh-next-month = Next month
wh-span = { $from } to { $to }
wh-days = Days
wh-more = { $n } more
wh-offline-month = You’re offline. This month is from { $time } today. Your tickets still open
wh-error-month = This month’s workshops didn’t load
ws-last-day = Last day
wh-today-short = today
wpg-kind = { $n ->
    [0] Workshop
    [one] Workshop, 1 session
   *[other] Workshop, { $n } sessions
}
wpg-pictures = Pictures
wpg-all-pictures = All { $n }
wpg-sessions = { $n ->
    [1] One session
    [2] Two sessions
    [3] Three sessions
    [4] Four sessions
    [5] Five sessions
    [6] Six sessions
    [7] Seven sessions
    [8] Eight sessions
    [9] Nine sessions
   *[other] { $n } sessions
}
wpg-note-members = Members only.
wpg-note-chosen = Only the people the organisers chose can apply.
wpg-note-igee = For IGEE students. Your profile says you aren’t one; if that’s wrong, edit your profile.
wpg-note-igee-none = For IGEE students. Your profile doesn’t say if you are one; add it there.
wpg-for-igee = For IGEE students
wpg-want = { $question }: { $want }
wpg-want-not = not { $x }
wpg-want-least = { $x } or more
wpg-want-most = { $x } or less
wpg-note-rule = For people whose profile says “{ $asked }”. Yours says { $mine }; if that’s wrong, edit your profile.
wpg-note-rule-none = For people whose profile says “{ $asked }”. Yours doesn’t say; add it there.
wpg-for-members = For club members
wpg-for-chosen = For chosen people
wpg-closed-on = Applications closed on { $day }
wpg-closed = Applications closed
wpg-took-place = Took place { $from } to { $to }
wpg-took-place-on = Took place on { $day }
wpg-past = Took place
wpg-came = { $n } attended
wpg-closes-tonight = Closes tonight at { $time }
wpg-closes-date = Closes { $day } at { $time }
wpg-closes-before = Closes { $h } hours before session 1
wpg-closes-last = Open until the last session
wpg-instructors = { $n ->
    [one] Instructor: { $names }
   *[other] Instructors: { $names }
 }
wpg-seats = { $n } seats
wpg-seats-left = { $left } of { $n } seats left
wpg-certificate = Certificate
wpg-certificate-after = { $n ->
    [one] After the session, with your name
   *[other] After all { $n } sessions, with your name
}
wpg-apply = Apply
wpg-applied-on = Applied { $day }
wpg-waiting-since = On the waiting list since { $day }
wpg-full = All seats taken
wpg-full-seats = { $n ->
    [one] The only seat is taken
   *[other] All { $n } seats taken
}
wpg-waiting = { $n } on the waiting list
wpg-join-waiting = Join the waiting list
# P1.04 Apply (56:2224, 56:2183)
ap-profile = From your profile: name, student ID and level. Change them in your profile.
ap-required = Required
ap-write = Write a sentence or two
ap-look = { $n ->
    [one] 1 answer needs a look before sending.
   *[other] { $n } answers need a look before sending.
}
ap-missing = { $n ->
    [one] 1 answer is missing. It’s marked below
   *[other] { $n } answers are missing. They’re marked below
}
ap-send = Send application
ap-offline = You’re offline. Your answers stay here; send them when you’re back
ap-closed = Applications closed at { $time }, while you were filling this in. Your answers weren’t sent. Join the waiting list instead
ap-not-sent = It didn’t send. Your answers are still here. Try again. Error { $code }
ap-file-failed = It didn’t upload. Pick it again. Error { $code }
ap-error = The questions didn’t load
ap-sent = Application sent
ap-sent-body = The organisers read every application. You get a note in Inbox and by email when they answer.
ap-waiting = You’re on the waiting list
ap-waiting-body = If you get a seat, you get a note in Inbox and by email.
ap-see = See my application
ap-one-tap = No questions for this one. The organisers read every application.
ap-sessions = Sessions
ap-room = Room
ap-and = { $a } and { $b }
# P1.05 Application status (56:2500)
wpg-see-status = See status
st-yours = Your application
st-applied = Applied
st-to-review = Waiting for the organisers to review it
st-reviewed = Reviewed
st-answer = Answer
st-answer-body = You get a note in Inbox and by email
st-accepted = Accepted
st-accepted-body = Your ticket is ready
st-waiting = Waiting list
st-waiting-place = Waiting list, { $place }
st-declined = Not this time
st-declined-body = { $seats ->
    [one] 1 seat for { $n } applications.
   *[other] { $seats } seats for { $n } applications.
}
st-withdrawn = Withdrawn
st-withdraw = Withdraw my application
st-withdraw-title = Withdraw your application?
st-withdraw-body = You lose your place. You can apply again while applications are open.
st-withdraw-yes = Withdraw
st-withdraw-failed = It didn’t withdraw. Your application is still in. Error { $code }
st-withdrawn-until = Withdrawn. You can apply again until { $day }
st-withdrawn-open = Withdrawn. You can apply again while applications are open
st-withdrawn-closed = Withdrawn
st-offline = You’re offline. This is your status from { $time } today
st-error = Your application didn’t load
wpg-error = This workshop didn’t load
wpg-gone = This workshop isn’t here anymore
wpg-gone-body = It may have been removed, or the link is mistyped. Error W-404
wpg-see-week = See the workshops
wh-day-0 = Monday
wh-day-1 = Tuesday
wh-day-2 = Wednesday
wh-day-3 = Thursday
wh-day-4 = Friday
wh-day-5 = Saturday
wh-day-6 = Sunday
we-aud-same-anyone = Anyone can see and apply
we-aud-same-accounts = Accounts can see and apply
we-aud-same-members = Members can see and apply
we-aud-same-conditions = Chosen people can see and apply
we-aud-see-anyone = Anyone can see
we-aud-see-accounts = Accounts can see
we-aud-see-members = Members can see
we-aud-see-conditions = Chosen people can see
we-aud-apply-members = members can apply
we-aud-apply-conditions = chosen people can apply
we-aud-two = { $see }; { $apply }
we-error = The draft didn’t load
wb-summary = One-line summary
wb-description = Description
wb-summary-help = Shown in lists. { $max } characters max, { $n } used
wb-summary-long = { $n } of { $max } characters. Shorten it; the description has room for the rest
wb-save = Save
wb-saved = Saved. The draft shows the new text
wk-art-change = Change
wk-art-choose = Choose a picture
wk-art-kinds = JPG or PNG
wk-art-limits = JPG or PNG, 10 MB at most. A wide one fits best.
wk-art-removed = Picture removed.
wk-art-not-removed = The picture is still there: removing it didn’t work. Try again. Error { $code }
wk-art-offline = You’re offline. The picture can be changed once you’re connected
wk-art-media = The media team adds the picture.
wb-failed = Your changes didn’t save. They’re still here. Try again. Error { $code }
wb-taken = Another workshop has this name. Choose another one
# P1.15 Sessions and rooms (453:10131), session editor (453:10378), P1.16 date and time (453:20620)
ws-title = Sessions and rooms
ws-default-room = Default room
ws-count = { $n ->
    [one] 1 session
   *[other] { $n } sessions
}
ws-sessions = Sessions
ws-add = Add
ws-empty = No sessions yet
ws-empty-body = Add the first one. Each session gets a date, a time and a room.
ws-add-first = Add a session
ws-session-n = Session { $n }
ws-row = { $n }. { $title }
ws-from-to = { $from } to { $to }
ws-room-changed = { $room } (room changed)
ws-title-field = Title
ws-date = Date
ws-start = Start
ws-end = End
ws-room = Room
ws-room-instead = { $room }, instead of { $default }
ws-room-other = Another room
ws-room-name = Room name
ws-prepare = Things to prepare
ws-delete = Delete the session
ws-delete-title = Delete session { $n }?
ws-delete-body = Its task and files are deleted too.
ws-delete-told = { $n ->
    [one] The accepted person gets a note in Inbox.
   *[other] The { $n } accepted people get a note in Inbox.
}
ws-keep = Keep it
ws-taken = { $room } is taken on { $day } from { $from } to { $to } by { $by }. Pick another room or time
ws-end-before = The end is before the start. Pick an end after { $start }
dt-end-before = Ends before it starts. Pick an end after { $start }
dt-done = Done
dt-prev = Previous month
dt-next = Next month
dt-prev-year = Previous year
dt-next-year = Next year
dt-start-title = Start time
dt-end-title = End time
dt-hours = { $h ->
    [one] 1 hour
   *[other] { $h } hours
}
dt-minutes = { $m } minutes
dt-hours-minutes = { $h ->
    [one] 1 hour
   *[other] { $h } hours
} { $m } minutes
we-groups = { $n ->
    [one] 1 group
   *[other] { $n } groups
}
wg-group = Group
wg-group-n = Group { $letter }
wg-split = Split into groups
wg-count = { $n ->
    [one] 1 group
   *[other] { $n } groups
}
wg-seats-n = { $n ->
    [one] 1 seat
   *[other] { $n } seats
}
wg-own-times-line = its own times
wg-name = Name
wg-seats = Seats
wg-times = Times
wg-same-times = Same times as the sessions
wg-own-times = Its own times
wg-delete = Delete the group
wg-delete-title = Delete { $name }?
wg-delete-body = Its own times go with it.
wg-delete-moves = { $n ->
    [one] Its 1 person moves to { $group }.
   *[other] Its { $n } people move to { $group }.
}
wg-delete-alone = Its people keep their seats, without a group.
wg-delete-note = They get a note with the new room.
wg-delete-note-alone = They get a note in Inbox.
wg-session-title = { $group }, session { $n }
wg-the-session = The session: { $line }
wg-back-to-session = Use the session's time and room

# P1.06 My tickets, P1.07 Ticket
st-open-ticket = Open ticket
tk-session-of = Session { $n } of { $of }
tk-ticket = Ticket
tk-team-in = team { $name }
tk-door = At the door, tap the code
tk-offline = No connection. This ticket still scans.
tk-list-offline = You’re offline. Your tickets still open and scan
tk-checked = Checked in at { $time }
tk-code-open = Make the code larger
tk-code-close = Make the code smaller
tk-error = Your tickets didn’t load
tk-empty = No tickets yet
tk-empty-body = When a workshop accepts you, its ticket shows here and works offline.
tk-upcoming = Upcoming
tk-past = Past
tk-came = Checked in { $n } of { $of }
tk-came-certificate = Checked in { $n } of { $of }, certificate

# P1.12 Send as a ticket, P1.22 the tickets
wt-send-as = Send as a ticket
wt-title = Send { $part } as a ticket
wt-ticket-of = The { $part } ticket
wt-has = { $n ->
    [one] Missing. { $who } has the ticket since { $day }
   *[other] Missing. { $who } have the ticket since { $day }
}
wt-two = { $name } and { $other }
wt-more = { $name } and { $n } others
wt-again-or-change = Send again or change who
wt-body = It shows in their Workshop management and closes by itself when the part is filled.
wt-closes = It closes by itself when the part is filled.
wt-someone = Someone else
wt-else = Send to someone else
wt-part-only = This part only
wt-only = { $n ->
    [one] { $who } can edit this part of this workshop and nothing else.
   *[other] { $who } can edit this part of this workshop and nothing else.
}
wt-parts-title = Tickets for { $name }
wt-not-sent = Not sent
wt-done = Done
wm-published = Published
wm-published-none = No workshop is published right now.
wm-next = Next session { $day }
wm-ended = Ended { $day }
wm-no-days = No session has a day yet
wm-applied = { $n ->
    [one] 1 person applied
   *[other] { $n } people applied
}
wm-do-archive = Archive
wm-bring-back = Bring back
wm-archive = Archive
wm-archive-n = Archive { $n }
wm-archive-empty = Nothing archived
wm-archive-empty-body = A workshop comes here 30 days after its last session, or as soon as you archive it.
wm-archived = { $name } archived.
wm-back = { $name } is back in Published.
wm-archive-failed = { $name } wasn’t archived. Try again. Error { $code }
wm-back-failed = { $name } wasn’t brought back. Try again. Error { $code }
wm-send = Send tickets
wm-in-past = Show in Past
wm-hidden = Hidden from Past
wm-past-shown = { $name } shows in Past.
wm-past-hidden = { $name } is hidden from Past.
wm-past-not-shown = { $name } still doesn’t show in Past. Try again. Error { $code }
wm-past-not-hidden = { $name } still shows in Past. Try again. Error { $code }
wt-sent = Sent { $day }
wt-change = Change who
wt-again = Send again
wt-send = Send
wt-all = Send all tickets
wt-all-title = Send { $n } tickets
wt-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
wt-all-body = { $n ->
    [one] Each goes to everyone who can fill it, 1 person in all.
   *[other] Each goes to everyone who can fill it, { $n } people in all.
}
wt-failed = It wasn’t sent. Try again. Error { $code }
wm-tickets = Tickets for you
wm-ticket = { $name }: { $part }
wm-asked-by = Asked by { $by }, { $day }
wm-asked = Asked { $day }
wm-starts = Starts { $day }

# P1.02 Search
se-hint = Workshop, instructor or room
se-when = When
se-when-week = This week
se-when-month = This month
se-when-past = Past
se-open = Open to apply
se-past = Past
se-past-came = Past, { $n } attended
se-applied = Applied
se-waiting = On the waiting list
se-in = You’re in
se-tonight = Closes tonight
se-members = Members apply
se-chosen = Chosen people apply
se-closed = Applications closed
se-searching = Searching
se-error = Search didn’t work
se-none = No workshops here
se-none-body = Try one word, or clear the filters. Past workshops are under Past.
se-none-past = Try one word, or clear the filters.
se-see-past = See past workshops
se-clear = Clear the filters
se-offline = You’re offline. Search looks only at workshops saved on this phone
se-offline-pc = You’re offline. Search looks only at workshops saved on this PC

# P1.10 Manage
mg-coming = Coming up
mg-prep = In preparation for you
mg-nothing = Nothing waits for you. Tickets show up here when a workshop needs your part.
mg-error = Your tools didn’t load
mg-offline = You’re offline. This is from { $time } today. Changes wait until you’re back
mg-today = Today
mg-tomorrow = Tomorrow
mg-applied = { $n } applied
mg-accepted = { $n } accepted
mg-closes-tonight = Applications close tonight
mg-asked-by = Asked by { $by }
mg-loading = Loading

# P1.03 accepted and offline
wpg-in = You’re in
wpg-in-today = today
wpg-in-tomorrow = tomorrow
wpg-in-next-at = You’re in. Session { $n } is { $when } at { $time }
wpg-in-next = You’re in. Session { $n } is { $when }
wpg-in-one-at = You’re in. It’s { $when } at { $time }
wpg-in-one = You’re in. It’s { $when }
wpg-offline = Offline. This page is from { $time }; Apply needs a connection.
wb-offline = You’re offline. Your changes stay here and save when you’re back

# P0.43 picked people, P1.03 set list
aud-person = Person
aud-workshop = Accepted in
aud-any-workshop = Any workshop
aud-like-list = Like the whole list
aud-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
aud-search-people = Search by name or username
aud-picked = { $n } picked
wpg-note-set = This one is for the { $n } people the organisers picked. You’re not on the list.
wpg-for-set = Open to a set list

# P5.11 Don’t want to appear in posts
np-title = Don’t want to appear in posts
np-add = Add a person
np-person = Person
np-find-help = Name, username, student ID, email or phone
np-reason = Reason, kept in the log
np-save = Save
np-since = Since { $day }
np-set-by = Set by { $who }, { $day }
np-added = { $name } added
np-failed = It didn’t save. Try again. Error { $code }
np-nobody = Nobody yet
np-error = The list didn’t load
np-switch = Doesn’t want to appear in posts
np-open-page = Open { $name }’s page

# P5.14 Upload limits
ul-title = Upload limits
ul-drive = Club Drive: { $used } of { $total } GB used
ul-drive-used = Club Drive: { $used } GB used
ul-pictures = Limit picture size
ul-videos = Limit video size
ul-largest = Largest file
ul-unit = Unit
ul-mb = MB
ul-gb = GB
ul-no-size = Enter a size, or turn the limit off.
ul-saved = Saved. New uploads follow these limits.
ul-error = The limits didn’t load

# P5.01 Media and its albums
md-title = Media
md-upload = Upload
md-upload-pictures = Upload pictures
md-search = Workshop, session, date or person
md-more = More in Media
md-tags = Tags to confirm
md-albums = Albums
md-to-review = To review
md-to-review-n = To review { $n }
md-hidden = Hidden
md-hidden-n = Hidden { $n }
md-review = Review
md-review-n = Review { $n }
md-export = Export
md-filter = Filter
md-all = All
md-all-media = All
md-session = Session { $n }
md-workshop = Workshop
md-event = Event
md-competition = Competition
md-trip = Trip
md-folder = Folder
md-pictures = { $n ->
    [one] 1 picture
   *[other] { $n } pictures
  }
md-videos = { $n ->
    [one] 1 video
   *[other] { $n } videos
  }
md-both = { $pictures } and { $videos }
md-in-sessions = { $n ->
    [one] { $what } in 1 session
   *[other] { $what } in { $n } sessions
  }
md-line = { $kind }, { $month }. { $what }
md-line-empty = { $kind }, { $month }
md-empty = No pictures yet
md-empty-body = Upload the first ones from a session, an event, a competition or a trip.
md-error = Media didn’t load
md-album-error = This album didn’t load
md-session-empty = No pictures from session { $n } yet
md-session-is = Session { $n } is on { $day }.
md-session-was = Session { $n } was on { $day }.
md-offline = You’re offline. Albums you opened still show; uploads wait until you’re back
md-album-offline = You’re offline. Pictures you opened still show
md-loading = Loading
md-picture = Picture
md-video = Video, { $length }

# P5.15 Folders
fd-title = Folders
fd-new = New folder
fd-edit = Edit folder
fd-delete = Delete folder
fd-more = More about this folder
fd-name = Name
fd-description = Description, optional
fd-people = People
fd-taken = There is already a folder called { $name } here
fd-long = Up to { $n } characters
fd-folders = { $n ->
    [one] 1 folder
   *[other] { $n } folders
  }
fd-comma = { $folders }, { $media }
fd-and = { $folders } and { $media }
fd-line = { $what }. { $says }
fd-in = In { $name }
fd-name-in = { $name }, in { $folder }
fd-with-1 = With { $a }
fd-with-2 = With { $a } and { $b }
fd-with-3 = With { $a }, { $b } and { $c }
fd-with-more = With { $a }, { $b } and { $n } others
fd-empty = No folders yet
fd-empty-body = For pictures and videos that belong to no workshop, event, competition or trip.
fd-error = Folders didn’t load
fd-one-error = This folder didn’t load
fd-offline = You’re offline. Folders you opened still show
fd-deleted = { $name } deleted
fd-not-deleted = { $name } wasn’t deleted. Try again. Error { $code }

# P5.02 Upload pictures
mu-title = Upload pictures
mu-step-1 = 1 of 3. Where
mu-step-2 = 2 of 3. Check
mu-step-3 = 3 of 3. Upload
mu-done = Done
mu-album = Album
mu-album-is = { $name }, { $kind }
mu-workshop = workshop
mu-event = event
mu-competition = competition
mu-trip = trip
mu-folder = folder
mu-folder-is = { $name }, folder in { $folder }
mu-no-album = Choose an album
mu-session = Session
mu-session-day = Session { $n }, { $day }
mu-no-session = No session
mu-who = Who can see them
mu-see-workshop = Everyone who sees this workshop’s media
mu-see-album = Everyone who sees this album
mu-see-board = The board
mu-see-media = The media team
mu-see-admin = Only the app admin
mu-see-people = Specific people
mu-photographer = Photographer
mu-you = { $name } (you)
mu-other = Other
mu-other-name = Name, if you know it
mu-choose = Choose pictures
mu-choose-files = Choose files
mu-drop = Drop pictures and videos here
mu-drop-n = { $n ->
    [one] Drop to add 1 file
   *[other] Drop to add { $n } files
  }
mu-place = { $name }, session { $n }
mu-chosen-pictures = { $n ->
    [one] 1 picture, { $size }
   *[other] { $n } pictures, { $size }
  }
mu-chosen-files = { $n ->
    [one] 1 file, { $size }
   *[other] { $n } files, { $size }
  }
mu-more = Add more
mu-send = Upload { $n }
mu-wrong = { $name } can’t be added. Pictures and videos only: JPG, PNG, HEIC, MP4, MOV. Error F-415
mu-big-video = { $name } is { $size }. Videos can be up to { $limit }. Error F-413
mu-big-picture = { $name } is { $size }. Pictures can be up to { $limit }. Error F-413
mu-going = Uploading { $n } of { $total }
mu-leave = { $sent } of { $all }. You can leave this screen; the upload goes on.
mu-waiting = Waiting
mu-waiting-tile = waiting
mu-failed = Not uploaded
mu-stop = Stop the upload
mu-waiting-net = Waiting for the internet
mu-offline-phone = { $n ->
    [one] You’re offline. The last one stays on this phone and uploads when you’re back.
   *[other] You’re offline. The { $n } left stay on this phone and upload when you’re back.
  }
mu-offline-pc = { $n ->
    [one] You’re offline. The last one stays on this computer and uploads when you’re back.
   *[other] You’re offline. The { $n } left stay on this computer and upload when you’re back.
  }
mu-part-pictures = { $n } of { $total } uploaded
mu-part-files = { $n } of { $total } uploaded
mu-stopped = { $n ->
    [one] 1 stopped before the end. Check your connection and try it again. Error F-500
   *[other] { $n } stopped before the end. Check your connection and try them again. Error F-500
  }
mu-drive = { $n ->
    [one] Google Drive refused the last one. Try again later; it stays here. Error F-502
   *[other] Google Drive refused the rest. Try again later; the { $n } left stay here. Error F-502
  }
mu-leave-out = Leave them out
mu-try = { $n ->
    [one] Try it again
   *[other] Try the { $n } again
  }
mu-added-pictures = { $n ->
    [one] 1 picture added
   *[other] { $n } pictures added
  }
mu-added-files = { $n ->
    [one] 1 file added
   *[other] { $n } files added
  }
mu-added-team = { $place }. They’re in Drive and waiting for review.
mu-added-members = { $place }. Members see them once they’re reviewed and shared.
mu-again = Upload more
mu-review = Review them
mu-error = The albums didn’t load

# P5.03 Review
rv-title = Review
rv-at = { $n } of { $total }
rv-said = { $at }. Rated { $rating }, opening the next
rv-open = Not rated
rv-open-tab = Not rated { $n }
rv-open-n = { $n } not rated
rv-rated-n = { $n } rated
rv-one = One by one
rv-grid = Grid
rv-a = keep, cover-worthy
rv-b = keep
rv-c = weak
rv-f = bad
rv-hide = hide
rv-unhide = show again
rv-hide-button = Hide
rv-undo = Undo
rv-next-button = Next
rv-previous = Previous picture
rv-next = Next picture
rv-k-arrows = ← →
rv-k-rate = A B C F
rv-k-hide = H
rv-k-comment = M
rv-k-esc = Esc
rv-k-click = Click, Shift
rv-k-space = Space
rv-h-arrows = previous, next
rv-h-rate = rate and go on
rv-h-comment = comment
rv-h-leave = leave
rv-h-select = select
rv-h-rate-all = rate the selection
rv-h-open = open one
rv-by = By { $name }, { $at }
rv-who = Who can see it
rv-comment = Comment
rv-hid = Hidden. It shows only under Hidden now. Ctrl+Z puts it back
rv-hid-phone = Hidden. It shows only under Hidden now
rv-all-rated = { $n ->
    [one] The only one is rated
   *[other] All { $n } are rated
  }
rv-hidden-n = { $n } hidden.
rv-comma = {", "}
rv-nothing = Nothing to review
rv-back = Back to the album
rv-back-media = Back to Media
rv-none-hidden = Nothing hidden in this album
rv-not-saved = { $n ->
    [one] The last change didn’t save. It’s kept here and sent again. Error { $code }
   *[other] The last { $n } ratings didn’t save. They’re kept here and sent again. Error { $code }
  }
rv-offline = You’re offline. Ratings are kept and sent when you’re back
rv-selected = { $n } selected
rv-tip = Touch and hold to select, then rate them together
rv-error = The pictures didn’t load

# P5.04 Picture, and a video's player
pi-by = By { $name }
pi-rated = Rated { $rating }
pi-rate = Rate
pi-rating = Rating
pi-show = Show again
pi-download = Download
pi-comments = Comments
pi-add = Add a comment
pi-hidden = Hidden. It shows only under Hidden
pi-seen-admin = Saved. Only the app admin sees it now
pi-seen-people = Saved. Only these people and the media team see it now
pi-seen-media = Saved. Only the media team sees it now
pi-seen-board = Saved. Only the board sees it now
pi-seen-album = Saved. Everyone who sees the album sees it now
pi-not-saved = The change didn’t save. Try again. Error { $code }
pi-not-downloaded = The download didn’t start. Try again. Error { $code }
pi-offline = You’re offline. Changes wait until you’re back
pi-gone = This picture isn’t here
pi-gone-why = It was removed, or it isn’t shared with you. Error { $code }
pi-error = This picture didn’t load
pi-h-back = back to the album
vd-play = Play
vd-pause = Pause
vd-position = Position
vd-full = Full screen
vd-lost = This video didn’t load. Check your connection and try again. Error { $code }
vd-bad = { $name } can’t be played in the app. Download it to watch it. Error { $code }

# P5.05 Hidden, P5.06 Tag people and P5.09 Tags to confirm
md-select = Select
md-select-stop = Cancel
md-select-all = Select all
md-deleted = { $n } deleted.
md-not-deleted = { $n ->
    [one] 1 wasn’t deleted
   *[other] { $n } weren’t deleted
  }. Try again. Error { $code }
md-hidden-none = Nothing hidden
md-hidden-why = Hidden pictures show only here. Members don’t see them.
md-hidden-error = The hidden pictures didn’t load
tg-more = { $names } and { $n } more
tg-no-posts = { $name } doesn’t want to appear in posts
tg-on = On the picture
tg-title = Tag people
tg-people = People on the picture
tg-field = People on this picture
tg-none = No one matches
tg-guest-help = An admin will confirm this name before it shows on the picture.
tg-add = Add
tg-done = Done
tg-added = { $name } added
tg-waits = Added. The media team checks the name before it shows
tg-failed = The tag didn’t save. Try again. Error { $code }
tg-off-this = Take off this picture
tg-remove = Take { $name } off the picture
gn-count = { $n ->
    [one] 1 name typed by guests
   *[other] { $n } names typed by guests
  }
gn-typed = “{ $typed }”
gn-from = Typed by a guest on { $album }, { $day }
gn-who = Who it is
gn-choose = Choose a person
gn-drop = Drop
gn-confirm = Confirm
gn-none = No tags waiting
gn-on = { $name } is now on the picture

# P5.12 Filter pictures
mf-filter-n = Filter { $n }
mf-order = Order
mf-newest = Newest first
mf-oldest = Oldest first
mf-by-rating = Rating, A first
mf-longest = Longest first
mf-largest = Largest first
mf-session = Session
mf-all-sessions = All sessions
mf-type = Type
mf-pictures = Pictures
mf-videos = Videos
mf-length = Length
mf-any = Any
mf-under-1 = Under 1 min
mf-over-1 = Over 1 min
mf-1-to-5 = 1 to 5 min
mf-over-5 = Over 5 min
mf-size = Size
mf-under-10 = Under 10 MB
mf-10-to-100 = 10 to 100 MB
mf-over-100 = Over 100 MB
mf-none = Not rated
mf-photographer = Photographer
mf-anyone = Anyone
mf-show = Show { $n }
mf-clear = Clear
mf-and = { $a } and { $b }
mf-w-rating = rating { $list }
mf-w-with = with { $names }
mf-w-from = from { $names }
mf-w-by = by { $name }
mf-line = { $words }. { $n } of { $total }
mf-line-order = { $words }. { $what }
mf-group = { $rating }, { $what }
mf-no-match = No pictures match
mf-without = Without { $name }

# P5.13 Search pictures
ms-title = Search
ms-people = People
ms-sessions = Sessions
ms-dates = Dates
ms-nothing = Nothing found
ms-error = The search didn’t work
ms-all = All of them
ms-any = Any of them
ms-none-all = No pictures with all of these
ms-show-any = Show any of them

# P5.10 Export an album
mx-title = Export { $name }
mx-file = File name and album
mx-rating = Rating, hidden or not
mx-people = People on the picture
mx-comments = Comments and description
mx-by = Photographer and date
mx-pictures = The pictures too, as a ZIP of { $size }
mx-drive = A big album downloads faster from Drive.
mx-preparing = Preparing the ZIP, { $done } of { $total }. You can keep working; it downloads when it’s ready
mx-stop = Stop
mx-ready = { $n ->
    [one] { $last } is in your Downloads
   *[other] { $first } and { $last } are in your Downloads
  }
mx-zip-failed = The ZIP stopped before the end. Try again. Error F-500
mx-list-failed = The list wasn’t made. Try again. Error { $code }
mx-h-file = File
mx-h-album = Album
mx-h-session = Session
mx-h-rating = Rating
mx-h-hidden = Hidden
mx-h-people = People
mx-h-comments = Comments
mx-h-by = Photographer
mx-h-date = Date

# P7.04 Contacts
ct-loading = Contacts are loading
ct-options = Options for Contacts
ct-people = People
ct-organisations = Organisations
ct-add = Add
ct-search = Search
ct-group = Group
ct-groups = Groups
ct-limited = You see the people you added and the ones shared with you.
ct-none = Nobody matches “{ $q }”
ct-none-group = Nobody in this group yet
ct-empty = Nobody here yet
ct-empty-body = Add the people you meet and the companies that help, for the next boards.
ct-error = Contacts didn’t load
ct-blocked = Contacts isn’t yours
ct-call = Call
ct-email = Email
ct-edit = Edit
ct-phone = Phone
ct-met = Where we met
ct-speciality = Speciality
ct-interests = Interests
ct-notes = Notes
ct-organisation = Organisation
ct-role = Role
ct-tickets = Tickets
ct-added-by = Added by
ct-shared = Shared with
ct-gave = What they gave
ct-yes = How they said yes
ct-together = What we did together
ct-ask = Who to ask
ct-there = People there
ct-not-yet = Not yet
ct-h-about = About
ct-h-years = Year by year
ct-h-how = How they said yes, or who to ask
ct-h-added-on = Added on
ct-group-sponsoring = Sponsoring
ct-group-external-relations = External relations
ct-group-speakers = Speakers
ct-group-engineers = Engineers
ct-has-both = Read and write: { $read }
ct-has-each = Read: { $read }. Write: { $write }
ct-has-read = Read: { $read }
ct-has-write = Write: { $write }
ct-has-anyone = Write: anyone who writes contacts
ct-has-read-anyone = Read: { $read }. Write: anyone who writes contacts
ct-add-group = Add a group
ct-name = Name
ct-can-read = Who can read
ct-can-write = Who can write
ct-anyone = Anyone who writes contacts
ct-delete-group = Delete the group
ct-group-no-name = Write a name
ct-group-taken = There’s already a group called { $name }
ct-group-failed = The group didn’t save. What you wrote is still here. Try again. Error { $code }
ct-group-deleted = { $name } deleted.
ct-group-not-deleted = The group wasn’t deleted. Try again. Error { $code }

# P7.05 A contact, P7.06 Add an entry
ct-saved = Saved
ct-add-note = Add a note
ct-share-with = Share with
ct-share-someone = Share with someone
ct-delete = Delete
ct-keep = Keep
ct-readers = They can read this entry. Only { $name } and people who write in its groups can change it.
ct-readers-you = They can read this entry. Only you and people who write in its groups can change it.
ct-readers-group = They can read this entry. Only people who write in its groups can change it.
ct-note-empty = Write the note
ct-delete-title = Delete { $name }?
ct-delete-body = The notes go too, for everyone. This can’t be undone.
ct-delete-only = It goes for everyone. This can’t be undone.
ct-delete-files = The files go too, for everyone. This can’t be undone.
ct-delete-all = The notes and files go too, for everyone. This can’t be undone.
ct-not-deleted = Not deleted. Try again. Error { $code }
ct-not-shared = Not saved. Try again. Error { $code }
ct-gone = This entry isn’t here
ct-gone-body = It was deleted, or it isn’t shared with you. Error W-404
ct-back = Back
ct-add-entry = Add an entry
ct-edit-entry = Edit { $name }
ct-a-person = A person
ct-an-organisation = An organisation
ct-name-must = Name *
ct-no-group = Choose a group
ct-about = What they do
ct-add-part = Add a part
ct-a-link = A link
ct-a-file = A file
ct-a-date = A date
ct-own-field = Your own field
ct-what-it-is = What it is
ct-link = Link
ct-file = File
ct-file-limit = Up to { $n } MB
ct-file-wait = It’s still uploading. Save once it’s there
ct-file-not-opened = The file didn’t open. Try again. Error { $code }
ct-date = Date
ct-own-value = What it says
ct-year = Year
ct-what = What
ct-add-year = Add a year
ct-year-wrong = Write the year, like 2026
ct-year-what = Write what it was
ct-email-ending = This email is missing its ending, like .dz
ct-email-whole = Write the whole email, like name@site.dz
ct-a-note = A note
ct-your-note = Your note, { $day }
ct-remove = Remove { $name }
ct-nobody = Nobody
ct-find-reader = Name, username, student ID or title
ct-find-person = Name, username or student ID
ct-everyone = Everyone with this title
ct-find-group = Find or add a group
ct-new-group = Add “{ $name }”
ct-new-group-who = Who reads it is chosen in Groups
ct-form-offline = You’re offline. What you write stays here; save it when you’re back
ct-not-saved = Not saved. Everything you wrote is still here. Try again. Error { $code }

# P8.10 Your pictures and videos
mp-title = Your pictures and videos
mp-days = { $from } to { $to }
mp-error-offline = Your pictures didn’t load. Check your connection and try again. Error { $code }
mp-error = Your pictures didn’t load. Try again in a moment. Error { $code }
mp-none = You aren’t on any picture yet

# Secretary: official papers (P7.07)
of-loading = The papers are loading
of-options = Options for Secretary
of-followed = Followed
of-kept = Kept
of-year = Year
of-sent-line = Sent { $day }
of-kept-line = Kept { $day }
of-waiting = Waiting
of-waiting-days = { $n ->
    [one] Waiting 1 day
   *[other] Waiting { $n } days
}
of-accepted = Accepted
of-refused = Refused
of-limited = You see the papers you added.
of-none = No papers this year yet
of-none-body = Scan a request when you hand it in, and follow its answer here.
of-none-kept = Nothing kept this year yet
of-none-kept-body = Keep here what the next boards will need, like the material you ask for at the start of the year.
of-error = The papers didn’t load
of-blocked = Secretary isn’t open to you
of-gone = This paper isn’t here
of-gone-body = It was deleted, or you can’t see the archive. Error W-404
of-remind = Write a reminder
of-update = Update the status
of-to = To
of-sent-by = Sent by
of-sent = Sent
of-status = Status
of-happened = What happened
of-kept-by = Kept by
of-kept-on = Kept on
of-h-title = Paper
of-add = Add a paper
of-edit = Edit the paper
of-title-must = Title *
of-no-title = Give it a title
of-scan = Scan with the camera
of-upload = Upload
of-follow = Follow its answer
of-only-keep = Only keep it
of-said = What they said
of-answer-scan = Add the answer’s scan
of-kinds = picture or PDF
of-too-big = { $name } is { $size } MB, the limit is { $n } MB. Error F-413
of-too-big-phone = { $name } is { $size } MB, the limit is { $n } MB. The camera scan makes smaller files. Error F-413
of-not-sent = Not uploaded. Try again. Error { $code }
of-uploading = { $n ->
    [one] Uploading 1 page to the club Drive
   *[other] Uploading { $n } pages to the club Drive
}
of-not-saved = Not saved. Your scans and text are still here. Try again. Error { $code }
of-camera-opening = Opening the camera
of-camera-page = Page { $n }. Fit the paper in the frame
of-camera-take = Take
of-camera-done = { $n ->
    [one] Done, 1 page
   *[other] Done, { $n } pages
}
of-camera-blocked = The camera is blocked for Wameedh
of-camera-blocked-body = Allow it in your phone’s settings, then try again. Or upload a picture of the paper.
of-camera-none = No camera found
of-camera-none-body = Another app may be using it. Try again, or upload a picture of the paper. Error Q-503
of-camera-again = Try again
of-page-of = Page { $i } of { $n }
of-page-before = Previous page
of-page-after = Next page
of-closer = See it closer
of-pdf = Save as PDF
of-pdf-going = Making the PDF
of-pdf-failed = The PDF wasn’t made. Try again. Error { $code }
of-delete-ask = Delete this paper?
of-delete-all = Its scans and what happened to it go too, for everyone. This can’t be undone.
of-delete-scans = Its scans go too, for everyone. This can’t be undone.
of-delete-happened = What happened to it goes too, for everyone. This can’t be undone.
of-delete-only = It goes for everyone. This can’t be undone.
of-reminder-label = Reminder
of-copy = Copy
of-copied = Copied
of-mail = Open in your mail app
of-club = Wameedh Scientific Club
of-reminder =
    Hello,
    On { $day } we handed in this request: { $title }. We haven’t had an answer yet. Could you tell us where it stands?
    Thank you,
    { $name }


# Phase 9, Logistics
# P9.01 Inventory
inv-logistics = Logistics
inv-title = Inventory
inv-loans = Loans
inv-loans-out = Loans, { $n } out
inv-categories = Categories
inv-add = Add an item
inv-more = More
inv-from-file = Add from a file
inv-template = Download the template
inv-list = List
inv-grid = Grid
inv-search = Search
inv-category = Category
inv-all = All
inv-stock = Stock
inv-any = Any
inv-low = 1 or fewer
inv-stock-none = None in the cabinet
inv-lent = Lent
inv-lent-out = Lent out
inv-lent-in = Nothing lent
inv-code = Code
inv-name = Name
inv-cabinet = In the cabinet
inv-how-many = How many
inv-description = Description
inv-photo = Photo
inv-here = { $n } in the cabinet
inv-lent-n = { $n } lent
inv-count = { $n ->
    [one] 1 item
   *[other] { $n } items
  }
inv-item = Item
inv-of = { $here } of { $total }
inv-lent-none = None
inv-who = Who has it
inv-holder = { $name }, { $n }
inv-since = Since { $day }
inv-lend = Lend
inv-open = Open
inv-edit = Edit
inv-photo-options = Photo options
inv-photo-save = Save the photo
inv-photo-change = Change the photo
inv-photo-remove = Remove the photo
inv-photo-removed = Photo removed
inv-photo-not-removed = The photo wasn’t removed. Try again. Error { $code }
inv-photo-not-saved = The photo wasn’t saved. Try again. Error { $code }
inv-photo-kinds = JPG, PNG or HEIC
inv-nothing = No item called { $q }
inv-nothing-add = Check the spelling, or add it.
inv-nothing-body = Check the spelling, or search by its code.
inv-no-match = No items match
inv-no-match-body = The filters leave nothing to show.
inv-clear = Clear the filters
inv-error-title = The inventory didn’t load
inv-error = Check your connection and try again. Error { $code }
inv-offline = Offline. This is the inventory from { $at }. Lending and editing wait for the connection.
inv-none = No items yet
inv-none-body = Add them one at a time, or many at once from a spreadsheet.
inv-none-here = What the club has will be listed here.

# P9.02 Item
it-history = History
it-write-off = Write off
it-write-off-name = Write off { $name }
it-write-off-n = Write off { $n }
it-how-many = How many
it-why = Why *
it-why-missing = Say why, for the history
it-left-after = { $n } left in the cabinet after this. It stays in the history.
it-written-off = { $n } written off. { $left } left in the cabinet.
it-not-written-off = Not written off. Try again. Error { $code }
it-write-off-what = Takes them out of the stock for good: broken, lost or used up.
it-add-more = Add more
it-add-n = Add { $n }
it-after-adding = { $n } in the cabinet after this.
it-added-more = { $n } added. { $here } in the cabinet.
it-not-added = Not added. Try again. Error { $code }
it-ev-added = Added, { $n }
it-ev-counted = Counted again, { $n }
it-ev-written-off = Written off, { $n }
it-ev-lent = Lent { $n } to { $who }
it-ev-lent-alone = Lent, { $n }
it-ev-back = { $who } gave back { $n }
it-ev-back-alone = Given back, { $n }
it-ev-pardoned = { $n } pardoned to { $who }
it-ev-pardoned-alone = Pardoned, { $n }
it-ev-corrected = Corrected: { $who } still has { $n }
it-ev-corrected-alone = Corrected, { $n } still out
it-ev-of = Take back of { $day }
it-ev-undone = Taken out again with its file, { $n }
it-ev-was = There were { $n }
it-ev-file = From the file { $file }
it-ev-by = { $day }, by { $by }
it-ev-to = { $day }, to { $by }
it-history-error = The history didn’t load
it-gone = This item isn’t in the inventory any more
it-gone-body = Someone may have removed it.
it-to-inventory = Open the inventory

# P9.03 New or edit item
itf-edit = Edit { $name }
itf-photo-add = Add a photo
itf-photo-take = Take a photo
itf-photo-choose = Choose one
itf-photo-change = Change
itf-photo-remove = Remove
itf-photo-big = This photo is { $mb } MB. Photos up to { $n } MB. Error F-413
itf-photo-kind = Pick a JPG, PNG or HEIC photo. Error F-415
itf-photo-stopped = The photo didn’t get there. Add it again. Error { $code }
itf-name = Name *
itf-no-category = None
itf-field-add = Add a field
itf-field-name = Field name
itf-field-value = What it says
itf-field-remove = Remove { $name }
itf-field-remove-new = Remove the field
itf-field-no-name = Give the field a name
itf-field-names = Names used on other items
itf-field-move = Move { $name }
itf-field-move-new = Move the field
itf-cat-taken = { $name } already exists. Pick it under Category.
itf-add = Add
itf-add-to = Add to { $name }
itf-save = Save
itf-remove = Remove the item
itf-no-name = Give it a name
itf-too-long = At most { $n } letters
itf-name-taken = { $name } is already in the inventory. Open it, or change its count there.
itf-code-taken = { $name } uses { $code }.
itf-same-code = { $code } is already { $other }. Adding puts these { $n } into { $other } and drops the name { $name }.
itf-same-code-bare = { $code } is already { $other }. Adding puts these { $n } into { $other }.
itf-not-a-number = Only a number
itf-fewer = { $n ->
    [one] 1 is lent
   *[other] { $n } are lent
  }
itf-failed = Not saved. Try again. Error { $code }
itf-added-to = { $n } added to { $name }, { $code }. The name { $dropped } was not kept.
itf-added-to-bare = { $n } added to { $name }, { $code }.
itf-without-photo = { $name } is saved, without its photo. Add it again from Edit. Error { $code }
itf-remove-title = Remove { $name }?
itf-remove-lent = { $n ->
    [one] 1 is lent. Take it back first, or write it off.
   *[other] { $n } are lent. Take them back first, or write them off.
  }
itf-open-loans = Open the loans
itf-removed = { $name } removed.
itf-not-removed = { $name } wasn’t removed. Try again. Error { $code }

# P9.08 Categories
cat-add = Add a category
cat-new = New category
cat-name = Name
cat-rename = Rename
cat-rename-name = Rename { $name }
cat-merge = Merge
cat-merge-name = Merge { $name }
cat-into = Into
cat-merge-body = { $n ->
    [one] Its item moves to { $into }, and { $name } goes away.
   *[other] Its { $n } items move to { $into }, and { $name } goes away.
  }
cat-merged = Merged. { $name } has { $n ->
    [one] 1 item
   *[other] { $n } items
  }.
cat-not-merged = { $name } wasn’t merged. Try again. Error { $code }
cat-remove = Remove
cat-removed = { $name } removed.
cat-empty = No items
cat-no-name = Give it a name
cat-name-taken = { $name } already exists. Merge into it instead?
cat-code-taken = { $name } uses { $code }.
cat-code-wrong = 2 to 4 letters
cat-none = No categories yet
cat-none-body = A category groups items, and its letters start their codes, like SEN-001 for Sensors.
cat-none-here = The groups the club sorts its items into will be listed here.
cat-offline = Offline. These are the categories from { $at }. Changing them waits for the connection.

# P2.02 to P2.04 Reviewing applications
apl-title = Applications
apl-count = { $n } applied
apl-seats = { $n ->
    [one] { $n } seat
   *[other] { $n } seats
}
apl-accepted = { $n } accepted
apl-applied = Applied { $at }
apl-standing = Everyone
apl-is-sent = To review
apl-is-waiting = Waiting list
apl-is-accepted = Accepted
apl-is-declined = Declined
apl-level = Level
apl-sort = Sort
apl-sort-oldest = Oldest first
apl-sort-newest = Newest first
apl-sort-name = By name
apl-machine = Looks machine-written
apl-flagged = One of the answers was flagged by the form
apl-several = Select several
apl-selected = { $n } selected
apl-accept = Accept
apl-accept-n = Accept { $n }
apl-waiting = Waiting list
apl-decline = Decline
apl-over = Accepting { $n } makes { $total } for { $seats } seats.
apl-decline-one = Decline { $name }
apl-decline-many = Decline { $n } people
apl-log-note = Note for the log
apl-add-message = Add a message for them
apl-message = Message they see
apl-before = Workshops before
apl-free-on = Free on { $day }
apl-free-all = Free for the { $n } sessions
apl-free-yes = Yes, no class then
apl-class-until = { $alone ->
    [yes] No, class until { $until }
   *[other] { $day }: class until { $until }
 }
apl-away-until = { $alone ->
    [yes] No, away until { $until }
   *[other] { $day }: away until { $until }
 }
apl-note = Note for the other reviewers
apl-note-save = Save note
apl-note-failed = The note didn’t save. Error { $code }
apl-told = They know
apl-not-told = They don’t know yet
apl-done-accepted = { $n ->
    [one] { $n } person accepted. They hear nothing yet: their result waits in Results to send.
   *[other] { $n } people accepted. They hear nothing yet: their results wait in Results to send.
}
apl-done-waiting = { $n ->
    [one] { $n } person on the waiting list. They hear nothing yet: their result waits in Results to send.
   *[other] { $n } people on the waiting list. They hear nothing yet: their results wait in Results to send.
}
apl-done-declined = { $n ->
    [one] { $n } person declined. They hear nothing yet: their result waits in Results to send.
   *[other] { $n } people declined. They hear nothing yet: their results wait in Results to send.
}
apl-nobody-accepted = Nobody was accepted. Nothing changed. Try again. Error { $code }
apl-not-saved = It didn’t save. Nothing changed. Try again. Error { $code }
apl-error = Applications didn’t load
apl-none = No applications yet
apl-closes = Applications close { $day } at { $time }. The first ones show here as they come.
apl-come-here = The first ones show here as they come.
apl-closed = Applications are closed.
apl-none-here = Nobody matches these filters
apl-offline = You’re offline. This list is from { $time } today. Decisions wait until you’re back
apl-offline-now = You’re offline. Decisions wait until you’re back
apl-add = Add someone
apl-add-who = Who
apl-add-other = Someone else
apl-add-for = The form, for { $name }
apl-add-fill = Fill in the form
apl-add-skip = Add without the form
apl-add-yes = Add
apl-add-already = { $name } is in the list already.
apl-add-failed = { $name } wasn’t added. Try again. Error { $code }
apl-added = { $name } is in the list, as if they had applied.
apl-by = Added by { $name }
apl-by-without = Added by { $name }, without the form
mw-next = Session { $n } { $day }
mw-accepted = { $accepted } accepted of { $all }
mw-applications = Applications
mw-n-groups = { $n ->
    [one] 1 group
   *[other] { $n } groups
}
mw-n-instructors = { $n ->
    [one] 1 instructor
   *[other] { $n } instructors
}
mw-applied = { $n }
mw-n-accepted = { $n } accepted
mw-n-waiting = { $n } on the waiting list
mw-nobody = Nobody yet
mw-edit = Edit the workshop
mw-error = This workshop didn’t load
apl-op-has = contains
apl-where = Show where
apl-question = Question
apl-name = Name
apl-applied-on = Applied
apl-match = { $n } of { $all } match
apl-show = Show { $n } of { $all }
apl-filter-sort = Filter and sort
apl-sort-by = Sort by
apl-by-oldest = Applied, oldest first
apl-by-newest = Applied, newest first
apl-by-name = Name
apl-by-answers = { $n ->
    [0] By answers
   *[other] By answers ({ $n })
 }
apl-table = Table
apl-one-by-one = One by one
apl-none-match = Nobody matches these conditions.
apl-pick = Select
apl-done-told = { $n ->
    [one] { $n } person decided. The result is in their Inbox, and goes by email.
   *[other] { $n } people decided. The results are in their Inbox, and go by email.
 }

# P2.19 Results to send
rs-title = Results to send
rs-hold = Hold results until we send them
rs-accepted = Accepted, { $n }
rs-waiting = Waiting list, { $n }
rs-declined = Not accepted, { $n }
rs-accepted-short = Accepted, { $n }
rs-waiting-short = Waiting, { $n }
rs-declined-short = Not, { $n }
rs-to-accepted = Message to accepted
rs-to-waiting = Message to waiting list
rs-to-declined = Message to not accepted
rs-only-accepted = Send only accepted
rs-only-waiting = Send only waiting list
rs-only-declined = Send only not accepted
rs-line = Sent to their Inbox and by email. {"{"}first name{"}"} and the other fields fill in for each person.
rs-line-short = Sent to their Inbox and by email.
rs-ones = { $name }’s message
rs-ones-line = Only { $name } gets this one. Sent to their Inbox and by email.
rs-own = Own message
rs-place = { $n } on the waiting list
rs-subject = Subject
rs-message = Message
rs-insert = Insert a field
rs-field-first-name = first name
rs-field-full-name = full name
rs-field-place = place
rs-name-first-name = First name
rs-name-full-name = Full name
rs-name-place = Place on the waiting list
rs-preview = Preview for { $name }
rs-preview-short = Preview
rs-write = Back to writing
rs-use-group = Use the group message
rs-save = Save
rs-none-sent = { $n } decided, none sent yet
rs-to-send = { $n } to send
apl-to-send = { $n ->
    [one] 1 result to send
   *[other] { $n } results to send
 }
rs-sending = Sending { $n } of { $all }; you can leave this screen
rs-nothing-left = Nothing left to send
rs-emails-again = { $n ->
    [one] 1 email to send again
   *[other] { $n } emails to send again
 }
rs-emails-later = { $n } emails sent, { $later } tomorrow
rs-emails-left = { $n ->
    [one] 1 email left to send
   *[other] { $n } emails left to send
 }
rs-send = { $n ->
    [one] Send 1 result
   *[other] Send { $n } results
 }
rs-send-again = Send the { $n } again
rs-send-rest = { $n ->
    [one] Send the last email
   *[other] Send the { $n } emails left
 }
rs-sent = { $n ->
    [one] 1 result sent to Inbox and by email.
   *[other] { $n } results sent to Inbox and by email.
 }
rs-not-emailed = { $n ->
    [one] 1 email wasn’t sent. Everyone got the result in Inbox. Error N-500
   *[other] { $n } emails weren’t sent. Everyone got the result in Inbox. Error N-500
 }
rs-limit = Gmail sends up to 500 emails a day. The last { $n } go out in the morning; everyone already has the result in Inbox.
rs-not-sent = The results weren’t sent. Nobody was told. Error { $code }
rs-emails-stopped = Some emails haven’t gone yet. Everyone got the result in Inbox. Error { $code }
rs-not-saved = This wasn’t saved. Error { $code }
rs-error = The results didn’t load
rs-empty = Nothing to send yet
rs-empty-body = Decisions made in Applications wait here.
rs-none-here = Nobody in this group.
rs-hello = Hello {"{"}first name{"}"},
rs-room = room { $room }
rs-the-team = The Wameedh workshops team
rs-see-you = See you there,
    The Wameedh workshops team
rs-accepted-subject = You’re in: { $name }
rs-accepted-words = You’re accepted to { $name }. Your ticket is in the app; show it at the door on { $first }.
rs-accepted-words-soon = You’re accepted to { $name }. Your ticket is in the app; show it at the door.
rs-waiting-subject = { $name }: you’re on the waiting list
rs-waiting-words = The seats are full for now. You’re number {"{"}place{"}"} on the waiting list; if a seat opens for you, we tell you right away.
rs-declined-subject = { $name }
rs-declined-words = We had { $applied } applications for { $seats } seats, so we couldn’t take you this time. The next workshops appear in the app as they open.
rs-declined-words-few = We couldn’t take you this time. The next workshops appear in the app as they open.
apl-add-condition = Add a condition

# P2.05 Groups and teams
gr-title = Groups and instructors
gr-teams = Teams
gr-teams-of = Group { $name }, teams
gr-group = Group { $name }
gr-group-in = group { $name }
gr-team = Team { $name }
gr-class = group { $name }
gr-line = { $name }. { $n } accepted
gr-line-left = { $name }. { $n } accepted, { $left } not in a group
gr-team-line = { $n ->
    [one] 1 person
   *[other] { $n } people
 }
gr-team-line-left = { $n ->
    [one] 1 person
   *[other] { $n } people
 }, { $left } not in a team
gr-of = { $n } of { $all }
gr-mentor-is = Mentor: { $name }
gr-no-mentor = No mentor yet
gr-shuffle = Shuffle
gr-add-group = Add a group
gr-add-team = Add a team
gr-remove-teams = Remove teams
gr-remove-all = Remove all these teams?
gr-remove-all-body = Their names and mentors go with them. The people stay.
gr-remove-team = Remove this team
gr-none = Not in a group
gr-none-team = Not in a team
gr-tap = Click a name to put them in { $name }
gr-tap-phone = Tap a name to put them in { $name }
gr-choose = Click a group, then the names that go into it
gr-choose-team = Click a team, then the names that go into it
gr-choose-phone = Choose a group above, then tap the names that go into it
gr-choose-team-phone = Choose a team above, then tap the names that go into it
gr-into = Putting people in
gr-more = { $n } more
gr-split = Split into teams
gr-open-teams = Teams
gr-lock = Lock in { $name }
gr-unlock = Unlock from { $name }
gr-move = Move to { $name }
gr-put = Put in { $name }
gr-out = Take out of the group
gr-out-team = Take out of the team
gr-locked = Locked: Shuffle leaves them here
gr-menu = Options for { $name }
gr-moved = Done.
gr-left-out = { $n ->
    [one] 1 person has no place left: every group or team is full.
   *[other] { $n } people have no place left: every group or team is full.
 }
gr-not-saved = That didn’t save. Nothing changed. Try again. Error { $code }
gr-error = The groups didn’t load
gr-nobody = Nobody is accepted yet
gr-nobody-body = Groups fill once you accept people in Applications.
gr-open-applications = Open applications
gr-no-teams = No teams
gr-no-teams-body = Teams are optional. Make them for competitions or team projects, each with a mentor.
gr-make-teams = Make teams
gr-per-team = People in each team
gr-name = Name
gr-mentor = Mentor
gr-other-mentor = Someone else
gr-people = People
gr-people-help = Shuffle fills it up to this number.

## P4.01 Certificate design
cd-title = Certificate design
cd-standard = Standard
cd-own = Our own design
cd-save = Save
cd-preview = Preview with
cd-longest = The longest name
cd-arabic = In Arabic
cd-picture = A certificate for { $name }
cd-replace = Replace
cd-keep = Keep the one there
cd-a4 = A4
cd-mb = { $n } MB
cd-kb = { $n } KB
cd-name = Name field
cd-text = Text zone
cd-image = Image zone
cd-mark = Logo
cd-rule = Line
cd-code = Code
cd-workshop-line = Workshop line
cd-line-1 = Line 1
cd-line-2 = Line 2, only when long
cd-font = Font
cd-font-style = Style
cd-upload-font = Upload a font
cd-upload-font-line = TTF, OTF or WOFF. Saved for every certificate
cd-bundled = Bundled
cd-font-by = Uploaded by { $by }, { $n ->
    [one] 1 style
   *[other] { $n } styles
}
cd-font-styles = { $n ->
    [one] 1 style
   *[other] { $n } styles
}
cd-size = Size
cd-colour = Colour
cd-type-size = Type a size
cd-type-percent = Type a number
cd-align = Where the words stand
cd-start = Start
cd-centre = Centre
cd-end = End
cd-long = When the name is too long
cd-long-two = Line 2
cd-long-shrink = Shrink
cd-long-both = Line 2, then shrink
cd-between-lines = Space between lines
cd-smallest = Smallest size
cd-others = Other zones
cd-add-text = Add a text zone
cd-add-image = Add an image zone
cd-remove = Remove this zone
cd-zones = Zones
cd-add-name = Add the name
cd-add-qr = Add the QR
cd-add-code = Add the code
cd-no-check = Without the QR and the code, nothing on the paper leads to its check page
cd-qr-near = Too close to the page behind it: phones may not scan it
cf-used = On this design
cf-light = Light and dark
cf-take = Take a colour from the page
cf-pick = Pick a colour
cf-done = Done
cd-new-text = Your text
cd-text-label = Text
cd-insert = Insert a field
cd-fields = Fields: {"{first name}, {name}, {workshop}, {month}, {role}, {team}, {president}"}. Select words to style them
cd-field-first-name = First name
cd-field-name = Name
cd-field-workshop = Workshop
cd-field-month = Month
cd-field-role = Role
cd-field-team = Team
cd-field-president = President
cd-spacing = Letter spacing
cd-spacing-short = Spacing
cd-line-height = Line height
cd-style = Style of the words
cd-bold = Bold
cd-italic = Italic
cd-underline = Underline
cd-drop = Drop the design here
cd-drop-line = PDF, PNG, JPG or SVG, A4, up to 20 MB
cd-choose = Choose a file
cd-uploading = Uploading { $name }
cd-of = { $done } of { $all }
cd-wrong-kind = { $name } can’t be used. Export it as PDF, PNG, JPG or SVG. Error F-415
cd-too-large = This file is { $size }. The limit is 20 MB. Error F-413
cd-not-a4 = This design is { $w } × { $h }, not A4. It would be stretched. Error F-422
cd-stopped = The upload stopped. Check your connection and try again. Error F-500
cd-fit = Fit it inside A4
cd-upload-another = Upload another
cd-place = Place the name and QR
cd-landscape = A4 landscape, { $w } × { $h } px, { $size }
cd-inside-a4 = Whole inside A4, { $w } × { $h } px, { $size }
cd-not-saved = That didn’t work. Your changes are still here. Error { $code }
cd-error = The certificate design didn’t load
cd-none = No design yet
cd-none-line = This workshop’s own design hasn’t been uploaded.
cd-p-name = Name
cd-p-file = Design file
cd-p-long = Long names
cd-p-two = Two lines
cd-p-both = Two lines, then shrink
cd-p-zones = Zones
cd-before = Use one uploaded before
cd-also = Also used by { $what }. What changes here changes there too
cd-on-pc = Edit on a computer

## P4.10 Certificates, designs
cs-upload = Upload a design
cs-new = New design
cs-name = Name of the design
cs-by = Uploaded by { $by }, { $day }
cs-uploaded = Uploaded { $day }
cs-used-one = Used by { $what }
cs-used = Used by { $n ->
    [one] 1 workshop
   *[other] { $n } workshops
}
cs-error = The designs didn’t load

## P2.06 Scanner, P2.07 Check in by hand, P2.08 Attendance
dr-head = { $name }, session { $n }. { $in } of { $all } in
dr-of = { $n } of { $seats }
dr-accepted = Accepted
dr-not-accepted = Not accepted
dr-in = Checked in, { $time }
dr-already = Already checked in at { $time }
dr-not-in-workshop = Not accepted to this workshop.
dr-place = They’re { $place } on the waiting list.
dr-other-group = In { $group }, not this one.
dr-saved = Saved on this phone. { $n ->
    [one] 1 check-in
   *[other] { $n } check-ins
} waiting to send.
dr-saved-pc = Saved on this computer. { $n ->
    [one] 1 check-in
   *[other] { $n } check-ins
} waiting to send.
dr-unknown = Not a Wameedh member QR
dr-unknown-body = Error Q-400
dr-member = A Wameedh member
dr-not-listed = Not on the accepted list this device has. Without a connection, their name can’t be checked.
dr-not-listed-at = Not on the accepted list saved at { $time }. Without a connection, their name can’t be checked.
dr-anyway = Let them in anyway
dr-here-today = Check in here, for today
dr-move = Move to group { $name }
dr-point = Point at a member QR
dr-hold = Hold a member QR up to the camera
dr-or-type = You can also type a code or pick from the list.
dr-or-hand = Or check in by hand.
dr-blocked-phone = Allow it in your phone’s settings, then try again. Or type a code, or pick from the list.
dr-blocked-pc = Allow it in this computer’s camera settings, then try again. Or check in by hand.
dr-missing-phone = Another app may be using it. Type a code, or pick from the list. Error Q-503
dr-missing-pc = Connect a webcam, or check in by hand. Error Q-503
dr-type = Type a code
dr-list = Accepted list
dr-by-hand = Check in by hand
dr-scan-title = Scan with the camera
dr-scan-pc = Scan with this computer’s camera
dr-options = More for check-in
dr-number = Member number
dr-number-help = On their card, under the QR: W-0142
dr-check-in = Check in
dr-check-in-who = Check in { $name }
dr-reason = Reason, optional
dr-reason-sample = Phone battery dead
dr-done = { $name } is checked in, { $time }
dr-search = Name, member number, student ID or phone
dr-no-match = No one matches “{ $words }”
dr-no-match-body = Check the spelling, or search by student ID or phone.
dr-no-match-offline = Check the spelling. Offline, only the accepted list is searched, by name, username or member number.
dr-offline-at = You’re offline. Searching the accepted list saved at { $time }. Check-ins sync when you’re back
dr-offline = You’re offline. Searching the accepted list. Check-ins sync when you’re back
dr-nobody = Nobody is accepted yet
dr-nobody-body = The people you accept in Applications show here.
dr-loading = Reading the accepted list
dr-error = The accepted list didn’t load
dr-no-session = No session yet
dr-no-session-body = Add one in Edit the workshop, then check people in here.
dr-which-group = Which group are you at the door of?
dr-any-group = Everyone
dr-any-group-body = One door for all the groups
dr-change-group = Change the group
dr-to-sync = { $n ->
    [one] 1 change waiting to sync. It sends
   *[other] { $n } changes waiting to sync. They send
} when you’re back online.
dr-not-sent = { $n ->
    [one] 1 change isn’t saved yet. It’s
   *[other] { $n } changes aren’t saved yet. They’re
} kept on this device. Error { $code }
dr-attendance = Attendance
dr-attendance-error = Attendance didn’t load
dr-session = Session { $n }
dr-sessions = Sessions
dr-present = Present
dr-absent = Absent
dr-justified = Justified
dr-justified-absence = Justified absence
dr-awaited = Not in yet
dr-let-in = Let in at the door
dr-because = { $what }: { $reason }
dr-clear = Take back what’s marked
dr-n-present = { $n } present
dr-n-absent = { $n } absent
dr-n-justified = { $n } justified
dr-n-awaited = { $n } not in yet
dr-starts-at = Session { $n } starts { $day } at { $time }
dr-starts = Session { $n } is on { $day }
dr-starts-body = Attendance fills in from check-ins as people arrive.
dr-export = Export PDF or CSV
dr-col-name = Name
dr-col-group = Group
dr-today = today
dr-tomorrow = tomorrow
dr-list-error = Check-in didn’t load
dr-list-none = No workshop to check people in to
dr-list-none-body = A posted workshop with a date shows here.
mw-came = Session { $n }: { $present } present
mw-came-none = Nothing yet

# P2.09 Message to the people of a workshop
wms-title = Message
wms-row = Message the participants
wms-to = To
wms-accepted = All accepted ({ $n })
wms-present = Checked in ({ $n })
wms-not-yet = Accepted, not checked in yet ({ $n })
wms-person = One person
wms-picked = { $n ->
    [one] The one you selected
   *[other] The { $n } you selected
 }
wms-who = Who
wms-find = Name
wms-body = Message
wms-write = Write the message
wms-send = Send
wms-send-n = { $n ->
    [one] Send to 1 person
   *[other] Send to { $n } people
}
wms-sent-n = { $n ->
    [one] Sent to 1 person, in their Inbox
   *[other] Sent to { $n } people, in their Inbox
}
wms-not-sent = The message wasn’t sent. It’s still here. Try again. Error { $code }
wms-nobody = Nobody is in this group right now. Pick another
wms-untold = { $n ->
    [one] 1 accepted person isn’t counted: their result wasn’t sent yet
   *[other] { $n } accepted people aren’t counted: their results weren’t sent yet
}
wms-sent = Sent
wms-none = No message was sent yet.
wms-to-accepted = To all accepted
wms-to-present = To those checked in
wms-to-not-yet = To those not checked in yet
wms-to-one = To { $name }
wms-to-picked = To those selected
wms-to-gone = To one person
wms-reached = { $n ->
    [one] Reached 1 person
   *[other] Reached { $n } people
}
wms-by = Sent by { $name }
wms-error = The messages didn’t load

rm-title = Reminders
rm-day = A day before each session
rm-hour = An hour before each session
rm-line-both = A day and an hour before each session
rm-line-day = A day before each session
rm-line-hour = An hour before each session
rm-line-none = None by itself
rm-next = Next
rm-both = { $first } and { $second }
rm-none = No reminder left before it
rm-now = Send a reminder now
rm-over = No session is left.
rm-nobody = Nobody is expected at this session yet.
rm-sent = { $n ->
    [one] Reminder sent to 1 person for session { $session }
   *[other] Reminder sent to { $n } people for session { $session }
}
rm-not-sent = The reminder wasn’t sent. Try again. Error { $code }
rm-not-changed = That wasn’t saved. Try again. Error { $code }
rm-error = The reminders didn’t load
rm-sheet = Reminder
rm-sheet-error = The reminder didn’t load
rm-title-at = { $name }, { $day } at { $time }
rm-in = Session { $n } in { $room }.
rm-note = Note for the organisers, optional
rm-thanks = Thanks. The organisers see you’re coming.
rm-sorry = Thanks. The organisers see you can’t come.
rm-change = Change my answer
rm-waits = You’re offline. Your answer sends when you’re back
rm-not-saved = Your answer wasn’t saved. Try again. Error { $code }
rm-too-late = This session has started.

tm-title = Workshop team
tm-count = { $n ->
    [0] Nobody yet
    [one] 1 person
   *[other] { $n } people
}
tm-lead-in = { $name }. Add by username, email or phone.
tm-lead-in-view = { $name }
tm-row = { $name }. { $part }
tm-and = { $first } and { $last }
tm-lead = Lead
tm-lead-line = Has every power of this workshop, and gives them to the others
tm-instructor = Instructor
tm-instructor-in = instructor
tm-instructor-of = { $n ->
    [one] Instructor of group { $groups }
   *[other] Instructor of groups { $groups }
}
tm-instructor-of-in = { $n ->
    [one] instructor of group { $groups }
   *[other] instructor of groups { $groups }
}
tm-teacher = Teacher
tm-teacher-in = teacher
tm-organiser = Organiser
tm-organiser-in = organiser
tm-volunteer = Volunteer
tm-volunteer-in = volunteer
tm-sessions = { $n ->
    [one] session { $sessions }
   *[other] sessions { $sessions }
}
tm-mentor = { $n ->
    [one] Mentor of team { $teams }
   *[other] Mentor of teams { $teams }
}
tm-mentor-in = { $n ->
    [one] mentor of team { $teams }
   *[other] mentor of teams { $teams }
}
tm-all-powers = All workshop powers
tm-view-only = { $power } (view only)
tm-add = Add someone
tm-add-yes = Add
tm-who = Username, email or phone
tm-part = What they are
tm-no-part = Nothing in particular
tm-own = Something else
tm-own-words = In your words
tm-groups = Groups
tm-all-groups = All the groups
tm-all-sessions = All the sessions
tm-powers = Powers for this workshop
tm-no-empower = Their powers are given by the workshop’s lead or the app admin.
tm-remove = Remove from the team
tm-remove-ask = Remove { $name } from the team?
tm-remove-body = { $name } loses their powers for { $workshop }.
tm-remove-mentor = { $name } loses their powers for { $workshop }. The team they mentor has no mentor until you pick someone.
tm-remove-yes = Remove
tm-not-saved = That didn’t save. Nothing changed. Try again. Error { $code }
tm-error = The team didn’t load
tm-none = Nobody is on the team yet
tm-none-body = Add who teaches, organises or helps at the door.

act-title = Activity
act-none = Nothing yet
act-none-body = Changes to this workshop show here: decisions, attendance, team and certificates.
act-error = Activity didn’t load
act-older = Show older
act-older-error = The older ones didn’t load. Try again. Error { $code }
act-app = The app
act-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
act-published = { $by } published the workshop
act-archived = { $by } archived the workshop
act-unarchived = { $by } brought the workshop back from the archive
act-changed = { $by } changed { $parts }
act-part-name = the name
act-part-words = the description
act-part-picture = the picture
act-part-audience = the audience
act-part-room = the usual room
act-part-seats = the seats
act-part-closing = when applications close
act-part-reminders = the reminders
act-part-other = the workshop
act-session-added = { $by } added session { $n }
act-session-removed = { $by } removed session { $n }
act-session-moved = { $by } moved session { $n } to { $place }
act-session-changed = { $by } changed session { $n }
act-accepted = { $by } accepted { $who }
act-waiting = { $by } put { $who } on the waiting list
act-declined = { $by } declined { $who }
act-applicant-added = { $by } added { $who } to the applications
act-results-sent = { $by } sent the results to { $who }
act-present = { $by } marked { $who } present in session { $n }
act-absent = { $by } marked { $who } absent in session { $n }
act-justified = { $by } marked { $who } absent with a reason in session { $n }
act-unmarked = { $by } cleared the attendance of { $who } in session { $n }
act-message = { $by } sent a message to { $who }
act-reminder = { $by } sent a reminder of session { $n } to { $who }
act-design = { $by } changed the certificate design
act-certificate-added = { $by } added a certificate for { $who }
act-certificate-confirmed = { $by } confirmed the certificate of { $who }
act-certificate-withdrawn = { $by } withdrew the certificate of { $who }
act-team-added = { $by } added { $who } to the team
act-team-removed = { $by } removed { $who } from the team
act-team-leads = { $by } made { $who } the lead
act-team-led = { $by } took the lead from { $who }
act-team-changed = { $by } changed what { $who } does in the team
act-team-powers = { $by } changed the powers of { $who }
act-email = { $by } sent an email to { $who }

em-title = Email
em-from = From
em-by-filter = By filter: { $filter } ({ $n })
em-selected = { $n } selected in Applications
em-selected-names = { $n } selected in Applications: { $names }
em-first-name = Start with each person’s first name
em-first-name-line = “Hello Amina,” instead of “Hello,”
em-no-subject = Write a subject
em-nobody = Nobody is selected. Pick people or a filter in the list first
em-send = Send
em-send-n = { $n ->
    [one] Send 1 email
   *[other] Send { $n } emails
}
em-sent-n = { $n ->
    [one] Sent to 1 person.
   *[other] Sent to { $n } people, one email each.
}
em-going = Sending: { $n } of { $all }. Leaving this page doesn’t stop them
em-to-line = To: { $to }
em-refused = { $n ->
    [one] 1 email wasn’t sent. Error N-500
   *[other] { $n } emails weren’t sent. Error N-500
}
em-later = { $n ->
    [one] Gmail’s daily limit is reached. 1 email is waiting and goes out in the morning. Error N-500
   *[other] Gmail’s daily limit is reached. { $n } emails are waiting and go out in the morning. Error N-500
}
em-waiting = { $n ->
    [one] 1 email left to send
   *[other] { $n } emails left to send
}
em-again = Send them again
em-not-sent = The emails weren’t sent. Try again. Error { $code }
em-stopped = Some emails haven’t gone yet. They go out in the morning. Error { $code }
em-error = What was sent didn’t load
em-these = Email these { $n }
em-attach = Attach a file
em-file-wait = The file is still uploading. Send once it’s there
em-with-file = File: { $name }
# P2.12 Who's coming
wc-title = Who’s coming
wc-cant = Can’t come
wc-waiting = Waiting list
wc-free = Free the seat
wc-let-in = Let in
wc-n-coming = { $n } coming
wc-n-cant = { $n } can’t
wc-n-silent = { $n } didn’t answer
wc-goes-today = Reminders go out at { $time } today
wc-goes = Reminders go out { $day } at { $time }
wc-no-reminder = No reminder is left before the next session
wc-none = No answers yet
wc-none-body = They come in after the reminder, one day before.
wc-none-any = They come in after a reminder.
wc-free-title = Free the seat of { $name }?
wc-free-body = { $n ->
    [one] They lose their place in the workshop, and get a note in Inbox.
   *[other] They lose their place in all { $n } sessions, and get a note in Inbox.
}
wc-free-next = You choose who gets it from the waiting list.
wc-free-nobody = Nobody is on the waiting list.
wc-freed = Seat freed. Choose who gets it from the waiting list
wc-freeing = The seat of { $name } is free.
wc-letting = { $name } gets a seat.
wc-seats-free = { $n ->
    [one] 1 seat is free
   *[other] { $n } seats are free
}
wc-freed-nobody = Seat freed. Nobody is on the waiting list
wc-in = { $name } is in, and got a note in Inbox and an email
wc-in-over = { $name } is in, and got a note in Inbox and an email. { $accepted } are accepted for { $seats } seats
wc-not-freed = The seat of { $name } wasn’t freed. Try again. Error { $code }
wc-not-in = { $name } wasn’t let in. Try again. Error { $code }
wc-error = The answers didn’t load
st-freed = Your seat was freed
st-freed-body = You couldn’t come, so it’s open to someone else.
act-seat-freed = { $by } freed the seat of { $who }
act-let-in = { $by } let { $who } in from the waiting list
apl-past-came = { $name }: came to { $came } of { $held }
apl-past-absent = { $name }: accepted, absent
apl-past-justified = { $name }: accepted, absent with a reason
apl-never-came = { $n ->
    [one] Accepted once in { $year }, didn’t come
    [2] Accepted twice in { $year }, came to neither
   *[other] Accepted { $n } times in { $year }, came to none
}

# P7.09 Timetables and the year calendar
tt-calendar = Year calendar
tt-week = Week
tt-sheet = Sheet
tt-options = Options
tt-loading = The timetables are loading
tt-error = The timetables didn’t load
tt-blocked = Timetables aren’t yours
tt-not-yet = Not added yet
tt-no-groups = No levels yet
tt-no-groups-body = Timetables follow the levels and groups in People, Profile questions.
tt-none = No timetable for { $name }
tt-none-body = Add its sessions, or copy another group’s and change what differs.
tt-none-first = Add its first session.
tt-none-day = Nothing this day
tt-about-week = The default week. Each person changes their own in My schedule; this doesn’t follow weekly changes.
tt-add = Add a session
tt-change = Change the session
tt-subject = Subject
tt-subject-must = Subject *
tt-no-subject = Write the subject
tt-day = Day
tt-from = From
tt-to = To
tt-kind = Kind
tt-lecture = Lecture
tt-tutorial = Tutorial
tt-lab = Lab
tt-room = Room
tt-weeks = Weeks
tt-every-week = Every week
tt-odd-weeks = Odd weeks
tt-even-weeks = Even weeks
tt-in-odd = odd weeks
tt-in-even = even weeks
tt-odd-short = Odd
tt-even-short = Even
tt-copy = Copy from another group
tt-copy-into = Copy a timetable into { $name }
tt-copy-body = It replaces what { $name } has now. People’s own changes stay.
tt-copy-go = Copy
tt-delete = Delete the timetable
tt-deleted = { $name } deleted.
tt-week-deleted = The timetable of { $name } is deleted.
tt-not-saved = Not saved. Your changes are still here. Try again. Error { $code }
tt-still-here = Not saved. Your changes are still here.
tt-again = Try again
tt-code = Error { $code }
tt-new = New session
tt-add-row = Add a row
tt-take-off = Delete this row
tt-typing = Tab moves to the next cell, Enter adds a row.
tt-row-day = Write a day, like Sun
tt-row-time = Write a time, like 08:00
tt-row-kind = The kind is Lecture, Tutorial or Lab
tt-row-weeks = Weeks are Odd or Even; every week stays empty
tt-add-period = Add a period
tt-change-period = Change the period
tt-name = Name
tt-name-must = Name *
tt-no-name = Write its name
tt-may-move = The dates may still move
tt-what = What it does to classes
tt-no-classes = No classes
tt-exams = Exams or tests
tt-mark = Only a mark
tt-who = Who
tt-everyone = Everyone
tt-from-to = { $from } to { $to }
tt-about = About { $from } to { $to }
tt-about-day = About { $day }
tt-no-dates = No dates for { $years } yet
tt-no-dates-body = Add the holidays, the exams and Ramadan.
tt-odd-even = Odd and even weeks
tt-now-odd = This week is odd
tt-now-even = This week is even
tt-this-week = This week is
tt-odd = Odd
tt-even = Even
tt-counted = The other weeks are counted from it.
tt-level-none = No groups yet
tt-level-none-body = Everyone in { $level } has the same timetable. Once it has groups, people say which one is theirs in their profile.
tt-level-none-read = Everyone in { $level } has the same timetable.
tt-level-filled = 
    { $all ->
        [one] { $n } of 1 group filled
       *[other] { $n } of { $all } groups filled
    }
tt-group-n = Group { $group }
tt-everyone-in = Everyone in { $level }
tt-sessions = 
    { $n ->
        [one] { $n } session
       *[other] { $n } sessions
    }
tt-people = 
    { $n ->
        [0] nobody yet
        [one] { $n } person
       *[other] { $n } people
    }
tt-no-sessions = no sessions
tt-edit-groups = Edit the groups
tt-add-groups = Add groups
tt-groups-of = Groups of { $level }
tt-groups-same = People choose from the same list in their profile.
tt-add-group = Add a group
tt-group-new = New
tt-group-name = Name the group
tt-name-taken = Another group has this name
tt-name-long = 40 letters at most
tt-remove-group = Remove { $name }
tt-remove-people = { $people } in { $name }. They will be asked for their group again.
tt-remove-sessions = The timetable of { $name } goes with it, { $sessions }.
tt-remove-both = { $people } in { $name }, and { $sessions }. They will be asked for their group again, and its timetable goes.
tt-remove-it = Remove it
tt-keep-it = Keep it
tt-groups-moved = The groups changed meanwhile, or people joined one you remove. Close this and open it again.
tt-groups-leave = Leave without saving the groups?
tt-groups-stay = Keep editing
tt-who-changes = Who can change it
tt-who-group = Only the timetable of { $name }, for people without the power.
tt-who-level = Every group of { $level }, for people without the power.
tt-who-inherited = Already for all of { $level }: { $names }.
tt-who-failed = Who can change it didn’t load. Try again. Error { $code }

# P7.10 My schedule
sch-title = My schedule
sch-change = Change
sch-day = Day
sch-week = Week
sch-now-week = This week
sch-week-of = Week of { $day }
sch-drag = Drag on an empty time to add one of yours.
sch-away = Not available
sch-in-class = In class
sch-free = Free
sch-your-every = Every week, your change
sch-your-week = This week, your change
sch-now-until = Now, until { $to }
sch-now = Now
sch-next = Next, { $from } to { $to }
sch-next-from = Next, from { $from }
sch-rest = Nothing else today
sch-at-club = { $name } at the club at { $time }
sch-dashed = Dashed: your own times.
sch-until = { $name }, until { $day }
sch-not-yet = The timetable of { $name } isn’t in the app yet
sch-no-group = We don’t know your group yet
sch-no-group-body = Add your level and group to your profile and your class timetable appears here. You can also add your own times.
sch-add-group = Add my group
sch-you-are = You are
sch-label = What it is, only you see it
sch-this-week = Only this week
sch-remove = Remove
sch-removed = { $name } removed.
sch-not-saved = Not saved.
sch-again = Try again
sch-loading = Your schedule is loading
sch-error = Your schedule didn’t load
sch-my-time = A time of mine
sch-add-subject = A subject from another group
sch-add-subject-body = For a subject you repeat, or take with another group. Only your week changes.
sch-changed = What I changed
sch-level = Level
sch-group = Group
sch-meets = At the same time as { $names }
sch-all-added = Every subject of { $name } is in your week
sch-with = With { $name }
sch-take-for-good = Take { $name } out for good
sch-taken = { $name } is out of your week.
sch-is-out = Taken out of your week
sch-is-from = From { $name }
sch-put-back = Put back
sch-take-out = Take out
sch-not-changed = Not changed. Try again. Error { $code }
sch-subjects-loading = The subjects are loading
sch-subjects-error = The subjects didn’t load

# P7.11 Who’s free
free-title = Who’s free
free-time = A time
free-person = A person
free-find = Find a time
free-week = The week
free-week-field = Week
free-now = Now
free-who = Who
free-everyone = Everyone with a title
free-free = Free, { $n }
free-in-class = In class, { $n }
free-away = Not available, { $n }
free-unknown = No timetable, { $n }
free-until = Until { $to }
free-in-a-class = In class
free-not-available = not available
free-exams = { $name }. Exam times aren’t in the timetables.
free-exams-away = { $name }. Most people marked themselves not available.
free-nobody = Nobody has a title yet.
free-name = Name, username or student ID
free-pick-person = Find someone to see their week
free-no-group = Their profile has no group yet, so there is no timetable to show.
free-add = Add people or a team
free-pick-people = Add people to find when they are all free
free-remove = Remove { $name }
free-long = How long
free-long-30 = 30 minutes
free-long-60 = 1 hour
free-long-90 = 1 hour 30
free-long-120 = 2 hours
free-long-180 = 3 hours
free-long-240 = 4 hours
free-between = Between
free-and = { $from } and { $to }
free-when = { $day }, { $from } to { $to }
free-all-when = { $n ->
    [2] When both are free
   *[other] When all { $n } are free
}
free-all-none = { $n ->
    [2] No time when both are free
   *[other] No time when all { $n } are free
}
free-one-when = When { $name } is free
free-one-none = No time when { $name } is free
free-closest = The closest times, with who can’t come and why.
free-all = { $n ->
    [2] Both
   *[other] All { $n }
}
free-some = { $k } of { $n }
free-reason = { $name }: { $why }
free-others = { $n ->
    [one] 1 other
   *[other] { $n } others
}
free-show-all = Show all the times
free-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
free-who-count = { $who }, { $people }
free-number = Number of people free. Select an hour for the names.
free-uncounted = { $n ->
    [one] 1 person without a timetable isn’t counted.
   *[other] { $n } people without a timetable aren’t counted.
}
free-loading = Schedules are loading
free-error = Schedules didn’t load

# P2.14 Inbox
inbox-unread = Unread: { $note }
inbox-loading = Your notes are loading
inbox-empty = Nothing here yet
inbox-empty-body = Decisions, reminders and messages from workshops land here.
inbox-error = Inbox didn’t load
inbox-offline = You’re offline. These are the notes from { $time } today
inbox-log-in = Log in to read your notes
inbox-older = Show older notes
inbox-older-error = The older notes didn’t load. Try again. Error { $code }
inbox-yesterday = Yesterday
inbox-from = From { $name }
inbox-open-workshop = Open the workshop
inbox-open-status = See your application
inbox-open-answer = Say if you’re coming

# P9.04 to P9.07 and P9.09: loans.
ln-lend-n = Lend { $n }
ln-to = To
ln-once = Counted once for the team.
ln-people = { $n ->
    [one] { $n } person
   *[other] { $n } people
  }
ln-items = Items
ln-only-here = Only { $n } in the cabinet
ln-only-lent = Only { $n } lent
ln-take-off = Take { $name } off the loan
ln-for = For
ln-for-none = Nothing said
ln-for-search = Search or write
ln-for-own = For “{ $what }”
ln-back-by = Back by
ln-no-date = No date
ln-note = Note
ln-who-missing = Choose who takes it
ln-without = Lend to { $name } without an account
ln-without-line = Name and phone, for the history
ln-without-title = Lend to someone without an account
ln-name = Name *
ln-name-missing = Write their name
ln-phone = Phone
ln-later = If { $name } makes an account later, link the loan to it from the borrower page.
ln-later-they = If they make an account later, link the loan to it from the borrower page.
ln-back = Back
ln-continue = Continue
ln-lent = { $n ->
    [one] Lent { $n } item to { $who }. Receipt in their loans.
   *[other] Lent { $n } items to { $who }. Receipt in their loans.
  }
ln-not-lent = Not lent. Try again. Error { $code }
ln-take-back = Take back
ln-take-back-n = Take back { $n }
ln-take-back-from = Take back from { $who }
ln-lent-on = Lent { $day }
ln-lent-on-for = Lent { $day } for { $what }
ln-n-lent = { $n ->
   *[other] { $n } lent
  }
ln-stay = { $n ->
    [one] { $items } stays with { $who }.
   *[other] { $items } stay with { $who }.
  }
ln-and = { $before } and { $last }
ln-fewer-now = Some came back meanwhile. These are the numbers now.
ln-took-back = Took back { $n } from { $who }. { $left } still with them.
ln-took-back-all = Took back { $n } from { $who }. Nothing left with them.
ln-not-saved = Not saved. Try again. Error { $code }
ln-pardon = Pardon
ln-pardon-n = Pardon { $n }
ln-pardon-title = Pardon part of { $who }’s loan
ln-pardon-body = Pick how many of each won’t come back. They leave the stock; the rest stays lent.
ln-why = Why, for the history
ln-goes = { $name } goes from { $from } to { $to } in all
ln-goes-next = { $name } from { $from } to { $to }
ln-rest-stays = Everything else stays with { $who }.
ln-all-stays = Everything stays with { $who }.
ln-pardoned-said = { $n ->
   *[other] Pardoned { $n } for { $who }.
  }
ln-told = { $n ->
   *[other] Pardoned { $n } for { $who }, { $day }
  }
ln-told-why = { $what }: { $why }
ln-told-back = { $n ->
   *[other] { $n } taken back.
  }
ln-not-undone = Not undone. Error { $code }
ln-show = Show
ln-out-now = Out now
ln-history = History
ln-count = { $n ->
    [one] { $n } loan
   *[other] { $n } loans
  }
ln-moves = { $n ->
    [one] { $n } line
   *[other] { $n } lines
  }
ln-n-late = { $n ->
   *[other] { $n } late
  }
ln-count-with = { $n ->
    [one] { $n } loan with { $item }
   *[other] { $n } loans with { $item }
  }
ln-when = When
ln-what = What
ln-who = Who
ln-by = By
ln-since = Since { $day }
ln-back-by-day = Back by { $day }
ln-late = { $n ->
    [one] { $n } day late
   *[other] { $n } days late
  }
ln-lent-by = Lent by { $by }
ln-from = From { $by }
ln-moved-lent = Lent { $items }
ln-moved-back = Took back { $items }
ln-moved-pardoned = Pardoned { $items }
ln-moved-written-off = Wrote off { $items }
ln-pardoned = Pardoned
ln-days = { $from } to { $to }
ln-none = Everything is in the cabinet
ln-none-body = Lend something from the inventory or here.
ln-none-here = What the club lends will be listed here.
ln-no-match = Nothing lent for { $q }
ln-no-match-body = Check the spelling, or look in the history.
ln-no-moves = Nothing in the history for { $q }
ln-no-moves-body = Check the spelling.
ln-never = Nothing lent yet
ln-never-body = What is lent and given back will be listed here.
ln-error = The loans didn’t load
ln-history-error = The history didn’t load
ln-offline = Offline. These are the loans from { $at }. Lending and taking back wait for the connection.
ln-no-account = No account
ln-group = group { $group }
ln-also-in = Also in { $teams }
ln-receipt-pdf = Receipt (PDF)
ln-receipt = Receipt
ln-reminder = Write a reminder
ln-reminder-title = What the club lent you is due back
ln-reminder-text = { $items }. It was due back { $day }. If you need more time, tell us.
ln-ticket = Open a ticket
ln-ticket-title = Give back what the club lent you
ln-ticket-text = { $items }. It was due back { $day }.
ln-reminded = Reminder sent to { $who }
ln-given-back = Given back
ln-nothing-held = Nothing lent to them now
ln-borrower-error = This page didn’t load
ln-link = Link to an account
ln-link-find = Name or username
ln-link-body = These loans go to { $who }’s account, and the phone number written here is removed.
ln-link-go = Link
ln-link-nobody = No account called { $q }
ln-linked = Linked. These loans are in { $who }’s account now.
ln-r-title = Loan receipt
ln-r-since = Since
ln-r-by = Lent by
ln-r-by-name = By { $by }
ln-r-signed = Signed by the borrower
ln-close = Close
ln-print = Print
ln-download = Download the PDF
ln-r-failed = The receipt wasn’t made. Try again. Error { $code }
ln-mine = My loans
ln-with = With { $team }
ln-mine-none = Nothing borrowed
ln-mine-none-body = What you borrow from the club shows here.
ln-happened = Something happened
ln-fine-of = Came back fine, out of { $n }
ln-broken-back = Came back broken
ln-gone = Won’t come back
ln-what-happened = What happened
ln-take-back-item = Take back { $name }
ln-take-back-pardon = Take back { $n }, pardon { $gone }
ln-wrote-off-too = Wrote off { $n }.
ln-moved-broken = Broken: { $items }
ln-moved-corrected = Corrected the take back of { $day }. Still out: { $items }
ln-correct = Correct
ln-correct-title = How many really came back?
ln-marked-by = Marked by { $by }
ln-marked = { $n } marked as back
ln-cant-correct = Not in the cabinet any more: lent again or written off. This can’t be corrected.
ln-only-correct = Only { $n } can be corrected. The rest isn’t in the cabinet any more.
ln-with-again = { $n ->
    [one] { $items } is with { $who } again.
   *[other] { $items } are with { $who } again.
  }
ln-corrected-said = Corrected. { $n } with { $who } again.
ln-lent-day = Lent on
ln-today = Today
ln-back-early = Can’t be before the day lent
ln-add-items = Add items
ln-find-item = Name or code
ln-none-in = none in the cabinet
ln-r-item = Item
ln-lend-something = Lend from the inventory

# New group, and Export to PDF
ln-gr-name = Team or project *
ln-gr-name-missing = Write the name of the team or project
ln-gr-lead = Lead
ln-gr-phone = Lead’s phone
ln-gr-members = Members
ln-gr-add = Add a member
ln-gr-own = Add { $name } without an account
ln-gr-own-line = Only the name
ln-gr-title = New group
ln-gr-new = New group: { $name }
ln-gr-new-line = A team or a project, its lead and its members
ln-gr-edit = Edit the group
ln-gr-save = Save
ln-gr-saved = Group saved.
inv-x-no-category = No category

# P9.10 Add from a file
sf-what = Only adds: nothing already in the inventory is changed or removed.
sf-not-read = { $file } can’t be read. Use a CSV or Excel sheet. F-415
sf-no-name = { $file } has no Name column. Its first row should be the column names, as in the template. F-400
sf-too-many = { $file } has more than { $n } rows. Cut it into smaller sheets.
sf-drop = Drop the sheet here, with its photos or as a .zip
sf-kinds = CSV or Excel
sf-kinds-phone = CSV, Excel, or a .zip with photos
sf-choose = Choose the file
sf-columns = Columns
sf-c-code = SEN-001. Left empty, the next code of the category. The same code adds to the same item, whatever its name.
sf-c-name = Needed.
sf-c-category = Its name. A new name makes a new category.
sf-c-many = Needed. Added to what is already there.
sf-c-photo = A link, or the name of a photo file chosen with the sheet. A photo named after the code (SEN-001.jpg) is found without it.
sf-p-code = Left empty, the next code of the category
sf-p-needed = Needed
sf-p-photo = A link, or the name of a photo file
sf-template-file = inventory-template
sf-rows = { $n ->
    [one] 1 row
   *[other] { $n } rows
  }
sf-photos = { $n ->
    [one] 1 photo
   *[other] { $n } photos
  }
sf-and = { $a } and { $b }
sf-reading = Reading { $what }
sf-reading-file = Reading the file
sf-until = Nothing is added until you press Add.
sf-new = New, { $n }
sf-to = Added to items you have, { $n }
sf-to-phone = Added to, { $n }
sf-out = Not added, { $n }
sf-in-file = In the file
sf-adds-to = Adds to
sf-row = Row
sf-why = Why
sf-note = Note
sf-n-category = New category, code { $code }
sf-n-no-photo = No photo file named { $file }. Added without a photo.
sf-n-name = Another name in the file; { $name } is kept
sf-n-description = Its empty description is filled from the file
sf-n-photo = Its missing photo is filled from the file
sf-n-both = Its empty description and photo are filled from the file
sf-n-with-row = Counted with row { $row }, the same item
sf-n-new-code = Gets the code { $code }
sf-adds = { $code }, adds { $n } to { $name }
sf-same = No code. Same name as { $code } { $name }
sf-add-to-it = Add to it
sf-a-new = A new item
sf-add = { $n ->
    [one] Add 1 row
   *[other] Add { $n } rows
  }
sf-adding = Adding
sf-w-name = No name
sf-w-many = How many is empty
sf-w-number = How many isn’t a whole number
sf-w-nothing = 0, and nothing empty to fill
sf-w-long = { $column } is too long, at most { $n } letters
sf-none-new = No new items in this file
sf-none-to = Nothing goes to items you have
sf-none-out = Every row is added
sf-more = { $n ->
    [one] Show 1 more row
   *[other] Show { $n } more rows
  }
sf-get-these = { $n ->
    [one] Download this row
   *[other] Download these { $n } rows
  }
sf-get-out = { $n ->
    [one] Download the row not added
   *[other] Download the { $n } rows not added
  }
sf-out-file = { $file }, not added
sf-added = { $n ->
    [one] 1 row added.
   *[other] { $n } rows added.
  }
sf-added-of = { $made ->
    [one] 1 new item
   *[other] { $made } new items
  }, { $to } added to items you have.
sf-r-new = New items
sf-r-to = Added to items you have
sf-r-categories = New categories
sf-r-out = Not added
sf-r-photos = Photos
sf-photos-of = { $n } of { $total }
sf-photos-failed = { $n ->
    [one] The photo of { $names } wasn’t sent. Error { $code }
   *[other] { $n } photos weren’t sent: { $names }. Error { $code }
  }
sf-open = Open Inventory
sf-undo = Undo this file
sf-undo-do = Undo
sf-undo-title = Undo { $file }?
sf-undo-made = { $n ->
    [one] the new item
   *[other] the { $n } new items
  }
sf-undo-to = { $n ->
    [one] the count added to 1 item
   *[other] the counts added to { $n } items
  }
sf-undo-what = Takes back { $what }.
sf-undo-categories = { $n ->
    [one] The new category { $names } goes if it is empty.
   *[other] The new categories { $names } go if they are empty.
  }
sf-stuck = Can’t undo this file
sf-stuck-lent = { $n ->
    [one] 1 of the items it added is lent
   *[other] { $n } of the items it added are lent
  }: { $names }. Undo is possible once they are back.
sf-stuck-gone = { $n ->
    [one] 1 of the items it added isn’t in the cabinet any more
   *[other] { $n } of the items it added aren’t in the cabinet any more
  }: { $names }. Undo is possible once they are there again.
sf-ok = OK
sf-undone = { $file } is undone.
sf-was-undone = This file was undone. What it added was taken back.
sf-not-added = Nothing was added. Try again. Error { $code }
sf-changed = The inventory changed while you were checking. Nothing was added; look again, then press Add.
sf-page-error = This file didn’t load

# The window a list exports from
xp-export = Export
xp-file = File
xp-pdf = PDF
xp-csv = CSV
xp-what = What appears
xp-which = Which rows
xp-filters = Filters
xp-chosen = { $n } of { $all } chosen
xp-all = Select all
xp-none = None
xp-nothing = Nothing found
xp-failed = The PDF wasn’t made. Try again
xp-leave = Leave without exporting?
xp-stay = Keep choosing
# How many rows the exports have
xp-people = { $n ->
    [one] 1 person
   *[other] { $n } people
  }
xp-orgs = { $n ->
    [one] 1 organisation
   *[other] { $n } organisations
  }
xp-papers = { $n ->
    [one] 1 paper
   *[other] { $n } papers
  }
xp-classes = { $n ->
    [one] 1 class
   *[other] { $n } classes
  }
xp-periods = { $n ->
    [one] 1 period
   *[other] { $n } periods
  }
xp-answers = Their answers
leave-leave = Leave

# P9.11 Public components
cp-title = Components
cp-manage-title = Public components
cp-says = What the club has for your projects. Ask logistics to borrow.
cp-count = { $n } in the club
cp-hidden = Hidden from the public list
cp-manage = Manage
cp-add = Add one the club doesn’t have
cp-add-it = Add
cp-shown = Shown on the public list
cp-name = Public name
cp-own-choice = Its own choice
cp-note = Public note
cp-nothing = No component called { $q }
cp-nothing-body = Ask logistics, the club may still get one.
cp-spelling = Check the spelling.
cp-no-match = No components match
cp-error-title = The components didn’t load
cp-none = No components yet
cp-none-body = What the club has for projects will be listed here.
cp-none-manage = Items in the inventory show here by themselves.
cp-offline = Offline. This is the list from { $at }.
cp-not-saved = Not saved. Everything you wrote is still here. Try again. Error { $code }

# A field somebody adds: its kind, and what it says
own-add = Add a field
own-kinds = Kinds of field
own-change = { $kind }, change the kind
own-text = Text
own-number = Number
own-date = Date
own-link = Link
own-yesno = Yes or no
own-choice = One choice
own-day = Day
own-answer = Answer
own-choices = Choices
own-choice-n = Choice { $n }
own-choice-add = Add a choice

# P4.02, P4.04: a workshop's certificates to confirm
cc-title = Certificates to confirm
cc-organisers-title = Organiser certificates
cc-organisers = Organisers
cc-made = { $n } made on { $day }
cc-came = { $n } of { $all }
cc-n-justified = { $n } justified
cc-n-absent = { $n } absent
cc-line-sessions = { $n } of { $all } { $all ->
    [one] session
   *[other] sessions
}
cc-line-tasks = { $n } of { $all } { $all ->
    [one] task
   *[other] tasks
}
cc-no-sign-off = No mentor sign-off yet
cc-day-justified = { $day } justified
cc-day-justified-why = { $day } justified: { $reason }
cc-day-absent = { $day } absent
cc-day-not-marked = { $day } not marked
cc-tasks-missing = { $tasks } not handed in
cc-tasks-handed = { $tasks } handed in
cc-tasks = Tasks
cc-sign-off = Sign-off
cc-signed = Signed
cc-sign-waiting = Waiting
cc-sign-none = None
cc-mentor = Mentor
cc-signed-mentor = Signed off by the mentor
cc-signed-by = Signed off by { $name }
cc-not-signed = Not signed off yet
cc-is-to-confirm = To confirm
cc-is-held = Held
cc-is-confirmed = Confirmed
cc-is-withdrawn = Withdrawn
cc-justified-why = Justified: { $reason }
cc-not-marked = Not marked
cc-made-auto = Made by the app
cc-added = Added by hand
cc-added-by = Added by { $name }
cc-name-checked = Name
cc-name-matches = Same as the profile
cc-name-differs = The profile says { $name }
cc-confirmed = Confirmed
cc-confirmed-by = Confirmed by { $name }
cc-held = Held
cc-held-by = Held by { $name }
cc-withdrawn = Withdrawn
cc-withdrawn-by = Withdrawn by { $name }
cc-put-back = Put back to confirm
cc-put-back-by = Put back by { $name }
cc-reason = Reason, for the log
cc-name = Name
cc-student-id = Student ID
cc-state = State
cc-sessions = Sessions
cc-as = As
cc-code = Code
cc-email = Email
cc-account = Wameedh account
cc-export-title = Certificates
cc-export = Export
cc-offline = Confirming waits until you’re back
cc-making-pdfs = { $n } of { $all } PDFs ready
cc-all-pdfs = Download all PDFs
cc-view-to-confirm = To confirm { $n }
cc-view-held = Held { $n }
cc-view-confirmed = Confirmed { $n }
cc-view-organisers = Organisers { $n }
cc-n-certificates = { $n ->
    [one] { $n } certificate
   *[other] { $n } certificates
}
cc-no-organisers = No organiser certificates yet
cc-no-organisers-body = They are made for the workshop’s team when its last session ends.
cc-none-here = Nobody here
cc-none = No certificates yet
cc-none-until = They are made when the last session ends, on { $day }.
cc-none-no-session = They are made when the last session ends. This workshop has no session with a date.
cc-error = The certificates didn’t load
cc-two-lines = Name on two lines
cc-tick-all = Select everyone
cc-confirm-n = Confirm { $n }
cc-hold = Hold
cc-confirm = Confirm
cc-select = Select
cc-pdf = Download PDF
cc-changed = Changed since it was given. They still have the old version.
cc-send-yourself = No account. Download the PDF and give it to them.
cc-send-yourself-to = No account. Download the PDF and send it to { $email }.
cc-withdraw = Withdraw
cc-again = Send again
cc-history = History
cc-of = Certificate of { $name }
cc-picture-failed = This certificate didn’t load. Error { $code }
cc-has-account = Has an account
cc-without-account = No account
cc-full-name = Full name
cc-needs-name = Write their name
cc-needs-person = Choose someone
cc-needs-role = Say what they did
cc-needs-reason = Write a reason
cc-bad-number = A student ID has 12 digits
cc-bad-email = This email isn’t complete
cc-own-role = What they did
cc-line = Text on the certificate
cc-line-help = Starts as the reason. Editing it leaves the reason as it is
cc-already = { $name } already has a certificate for { $workshop }, as { $role }. Adding makes a second one.
cc-not-added = { $name } wasn’t added. Try again. Error { $code }
cc-withdraw-title = Withdraw { $name }’s certificate?
cc-withdraw-line = The check page will say it is no longer valid. It can’t be given back.
cc-tell = Tell them in Inbox
cc-not-withdrawn = It wasn’t withdrawn. Try again. Error { $code }
cc-done-confirmed = { $n ->
    [one] { $n } certificate confirmed. Its person got a note in Inbox and can open it now.
   *[other] { $n } certificates confirmed. Each person got a note in Inbox and can open theirs now.
}
cc-done-organisers = { $n ->
    [one] { $n } organiser certificate confirmed. Its person got a note in Inbox and can open it now.
   *[other] { $n } organiser certificates confirmed. Each person got a note in Inbox and can open theirs now.
}
cc-done-held = { $n ->
    [one] { $n } certificate held. Nobody sees it until it is confirmed.
   *[other] { $n } certificates held. Nobody sees them until they are confirmed.
}
cc-done-again = Sent again. { $name } has the new version.
cc-done-withdrawn = { $name }’s certificate is withdrawn.
cc-done-added = { $name } is in To confirm.
cc-done-added-organisers = { $name } is in Organisers, to confirm.
cc-not-confirmed = No certificate was confirmed. Nothing changed. Try again. Error { $code }
cc-not-saved = That wasn’t saved. Nothing changed. Try again. Error { $code }
cc-not-sent = It wasn’t sent again. They still have the old version. Error { $code }
cc-pdf-failed = The PDF didn’t download. Try again. Error { $code }
cc-pdfs-failed = The PDFs didn’t download. Try again. Error { $code }
cc-role-attendee = Attendee
cc-role-instructor = Instructor
cc-role-teacher = Teacher
cc-role-mentor = Mentor
cc-role-organiser = Organiser
cc-role-volunteer = Volunteer
cc-role-speaker = Speaker
cc-role-other = Something else

# P4.06 My certificates, P4.07 The check page
inbox-open-certificate = Open the certificate
mc-yours = Your certificate
mc-share-link = Share the link
mc-copy = Copy the check link
mc-copied = Link copied. Whoever opens it sees that the certificate is from Wameedh.
mc-share = Share the check link
mc-shows = The check page shows
mc-shows-what = Your name and student ID, the workshop
mc-shows-project = Your name and student ID, the workshop, your final project
mc-offline = You’re offline. The PDF you downloaded still opens.
mc-updated = Updated { $day }. Download it again for the new version.
mc-error = Your certificates didn’t load
mc-none = No certificates yet
mc-none-body = You get one when a workshop you took part in ends.
chk-title = Check a certificate
chk-code = Code on the certificate
chk-check = Check
chk-from = Certificate { $code } is from Wameedh
chk-workshop = Workshop
chk-issued = Issued
chk-unknown = No certificate has the code { $code }
chk-unknown-body = Check the code on the paper, or email { $email }. Error C-404
chk-withdrawn = Certificate { $code } was withdrawn
chk-withdrawn-body = It is no longer valid. Questions: { $email }
chk-error = The check page didn’t load

# The formatted text editor, and a session's text and files
rt-bullets = Bulleted list
rt-numbers = Numbered list
rt-picture = Picture
rt-video = Video
rt-table = Table
rt-code = Code
rt-add = Add
rt-add-row = Add a row
rt-add-column = Add a column
rt-remove-table = Remove the table
rt-remove-picture = Remove the picture
rt-remove-video = Remove the video
rt-caption = Caption
rt-add-picture = Add a picture
rt-picture-kinds = JPG, PNG, WebP or GIF. A GIF keeps moving.
rt-from-phone = From your phone
rt-from-pc = From your PC
rt-from-media = From Media
fm-none = No pictures in Media yet
fm-not-loaded = The pictures didn’t load
rt-from-link = From a link
rt-add-table = Add a table
rt-rows = Rows
rt-columns = Columns
rt-sending = Sending, { $n }%
rt-this-picture = This picture
rt-not-read = { $name } couldn’t be read. Use JPG, PNG, WebP or GIF. Error F-415
rt-too-big = { $name } is { $size }. The limit is { $limit }. Share a Drive link instead. Error F-413
rt-picture-big = { $name } is too big. Use a smaller one. Error F-413
rt-no-picture = There is no picture at this link. Error F-404
rt-not-sent = { $name } wasn’t added. Check your connection and add it again. Error { $code }
rt-link-wrong = Write a web address or an email
rt-picture-lost = This picture didn’t load
rt-newer = Written with a newer version of the app. Update yours to change it.
sf-attach = Attach a file or a GitHub link
sf-file-kind = { $kind } file
sf-not-sent = { $name } wasn’t sent. Check your connection and attach it again. Error { $code }
sf-row-not-sent = Not sent
sf-take-off = Remove { $name }
sf-pages = { $n ->
    [one] 1 page
   *[other] { $n } pages
}

# Tasks and tickets (P7.01 to P7.03, P7.12)
tkt-title = Tasks and tickets
tkt-add = New
tkt-mine = For me
tkt-opened-view = Opened by me
tkt-due = Due
tkt-club = Club tickets
tkt-club-open = { $n } open
tkt-new = { $n } new
tkt-late = Late
tkt-this-week = This week
tkt-next-week = Next week
tkt-later = Later
tkt-was-due = Late, was due { $day }
tkt-due-on = Due { $day }
tkt-opened-stay = Tickets you opened stay here even when you don’t follow them.
tkt-none = Nothing for you right now
tkt-none-body = Tasks and tickets for you, your teams and the ones you follow show up here.
tkt-none-opened = You haven’t opened any
tkt-none-due = Nothing due
tkt-none-due-body = Open ones with a due date are listed here, the soonest first.
tkt-loading = Your tickets are loading
tkt-error = Your tickets didn’t load
tkt-choose = Choose a ticket to read it here.
tkt-club-loading = Club tickets are loading
tkt-club-error = Club tickets didn’t load
tkt-club-none = No open tickets in the club
tkt-club-none-body = When someone opens one and shows it here, it appears.
tkt-club-none-done = No done tickets in the club
tkt-club-none-done-body = Those shown here stay once they are done.
tkt-open = Open
tkt-open-n = Open, { $n }
tkt-team = Team
tkt-every-team = Every team
tkt-board = Board
tkt-note = Note to yourself
tkt-note-on = Note to yourself. { $day }
tkt-from-to = { $name } { $to }. Opened { $day }
tkt-letter-to = From the sponsor page { $to }. { $day }
tkt-letter-line = From the sponsor page. { $name }
tkt-to = to { $name }
tkt-to-app-admin = to the App admin
tkt-to-president = to the President
tkt-to-vice-president = to the Vice president
tkt-to-secretary = to the Secretary
tkt-to-head-of-projects = to the Head of projects
tkt-to-project-head = to the Project heads
tkt-to-head-of-media = to the Head of media
tkt-to-media-team = to the Media team
tkt-to-head-of-logistics = to the Head of logistics
tkt-to-logistics = to Logistics
tkt-to-external-relations = to External relations
tkt-to-sponsoring = to Sponsoring
tkt-to-events = to the Events department
tkt-to-learning = to the Learning department
tkt-to-board-member = to the Board
tkt-to-mentor = to the Mentors
tkt-to-teacher = to the Teachers
tkt-to-chairman = to the Chairman
tkt-to-member = to the Members
tkt-someone = Someone
tkt-you = You
tkt-you-object = you
tkt-says = { $name }: { $what }
tkt-opened = { $name } opened it.
tkt-opened-you = You opened it.
tkt-opened-app = The app opened it.
tkt-took = { $name } took it
tkt-took-you = You took it
tkt-left = { $name } gave it back
tkt-left-you = You gave it back
tkt-joined = { $name } joined the conversation
tkt-joined-you = You joined the conversation
tkt-offered = { $name } offered to help
tkt-offered-you = You offered to help
tkt-added = { $name } added { $person }
tkt-added-you = You added { $person }
tkt-did = { $name } marked it done
tkt-did-you = You marked it done
tkt-started = { $name } set it to In progress
tkt-started-you = You set it to In progress
tkt-reopened = { $name } set it to To do
tkt-reopened-you = You set it to To do
tkt-status = Status
tkt-todo = To do
tkt-doing = In progress
tkt-done = Done
tkt-done-on = Done. { $day }
tkt-done-closes = Done closes it for everyone. Anyone on it can open it again.
tkt-mark = Mark done
tkt-again = Open it again
tkt-taken = Taken by
tkt-nobody = Nobody yet
tkt-take = I’ll take it
tkt-leave = Give it back
tkt-following = Following
tkt-follow = Follow
tkt-unfollow = Unfollow
tkt-shown = Shown in Club tickets
tkt-people = People on it
tkt-offers = Offered to help
tkt-add-people = Add people
tkt-about = About
tkt-about-search = Name of the workshop, album or contact
free-ticket = Open a ticket for it
tkt-from = From
tkt-email = Email
tkt-answer = Answer { $name } by email
tkt-no-account = { $name } has no account, so replies here stay inside the club.
tkt-private = Private. Only the people on it see it.
tkt-conversation = Conversation
tkt-album = Album in Media
tkt-kb = { $n } KB
tkt-mb = { $n } MB
tkt-too-big = { $name } is { $size } MB. A file can be up to { $n } MB here; put bigger ones on Drive and add a link. Error F-413
tkt-add-file = Add a file
tkt-reply = Reply
tkt-send = Send
tkt-reply-waits = You’re offline. Your reply sends when you’re back.
tkt-reply-failed = Not sent. Your reply is still here. Error { $code }
tkt-not-done = That didn’t work. Try again. Error { $code }
tkt-file-failed = The file didn’t open. Try again. Error { $code }
tkt-offered-line = You offered to help. { $name } adds you if they need you.
tkt-offered-app = You offered to help.
tkt-withdraw = Take back the offer
tkt-join = Join the conversation
tkt-offer = Offer to help
tkt-delete-ask = Delete this ticket?
tkt-delete-body = The conversation and its files go for everyone on it. This can’t be undone.
tkt-gone = This ticket isn’t here
tkt-gone-body = It was deleted, or it’s private and you’re not on it. Error W-404
tkt-gone-back = Back to your tickets
tkt-one-loading = The ticket is loading
tkt-one-error = The ticket didn’t load
tkt-form-new = New task or ticket
tkt-form-edit = Edit the ticket
tkt-form-to = To
tkt-form-to-must = To *
tkt-form-title-must = Title *
tkt-form-no-title = Give it a title
tkt-form-no-to = Choose who it is for
tkt-form-text = Text
tkt-form-add-part = Add a part
tkt-part-text = Text
tkt-part-checklist = Checklist
tkt-part-choices = Choices
tkt-part-date = A date
tkt-part-file = A file
tkt-part-link = A link
tkt-part-person = A person
tkt-part-pictures = Pictures from Media
tkt-head-date = Date
tkt-head-file = File
tkt-head-link = Link
tkt-head-person = Person
tkt-who-edits = Edit and Delete are for whoever opened it, and the board.
tkt-part-name = Name of this part
tkt-part-item = Item { $n }
tkt-part-add-item = Add an item
tkt-part-remove-item = Remove item { $n }
tkt-part-url = Address, starting with https://
tkt-part-bad-url = Write the whole address, with https://
tkt-part-move = Move { $kind } with the arrow keys
tkt-form-due = Due date
tkt-form-time = Time
tkt-form-no-time = No time
tkt-form-nothing = Nothing
tkt-form-follow = Follow it
tkt-form-search = Search a name, a title or a team
tkt-form-yourself = Yourself
tkt-form-titles = Teams and titles
tkt-form-people = People
tkt-people-n = { $n ->
    [one] { $n } person
   *[other] { $n } people
}
tkt-form-failed = It wasn’t sent. Everything you wrote is still here. Try again. Error { $code }
tkt-form-not-saved = Not saved. Your changes are still here. Try again. Error { $code }
tkt-form-waits = You’re offline. It sends when you’re back.
tkr-title = Who can open tickets to whom
tkr-always = Everyone can always write a note to themselves and answer tickets they’re on.
tkr-opens = Who opens
tkr-everyone = Everyone with an account
tkr-members = Members
tkr-board = Board members
tkr-nobody = Nobody
tkr-more = { $names } and { $n } more
tkr-can-open = { $name } can open tickets to
tkr-cell = { $opener }, to { $target }
tkr-yes = Yes
tkr-no = No
tkr-add-title = Add a title
tkr-add-target = Add who tickets go to
tkr-undo = Undo
tkr-saved = Saved
tkr-not-saved = Not saved. Your changes are still here. Try again. Error { $code }
tkr-loading = Loading who can open tickets
tkr-error = This didn’t load
inbox-open-ticket = Open the ticket

# P1.03, P3.01 to P3.07: a workshop's learning space, tasks and hand-ins
wpg-learning = Learning space
wpg-task-due = { $task } is due { $when }
inbox-open-task = Open the task
inbox-open-team = Open your team
ls-mentor = Mentor: { $name }
ls-you-mentor = You’re the mentor
ls-task-n = Task { $n }
ls-task-title = Task { $n }. { $title }
ls-session-n = Session { $n }
ls-due = Due { $when }
ls-was-due = Was due { $when }
ls-no-end = No end date
ls-open = Open
ls-done = Done
ls-done-at = Done, { $when }
ls-handed = Handed in
ls-handed-at = Handed in { $when }
ls-late-at = Handed in late, { $when }
ls-not-handed = Not handed in
ls-closed = Closed
ls-closed-at = Closed { $when }
ls-closed-by = Closed by { $name }, { $when }
ls-reopened = Reopened
ls-reopened-you = Reopened for you
ls-reopened-by = { $name } reopened this for you
ls-reopened-until = Reopened until { $when }
ls-error = The learning space didn’t load
ls-none = No sessions yet
ls-none-body = They show here with their files and tasks, once the organisers add them.
ls-offline = You’re offline
ls-offline-pc = You’re offline. Sessions and files you opened still show. Hand in when you’re back
ls-github = Open on GitHub
ls-task-files = Files for this task
ls-your-work = Your work
ls-team-work = Your team’s work
ls-add = Add a file, photo or link
ls-add-title = Add to your work
ls-take-photo = Take a photo
ls-choose-photo = Choose a photo
ls-choose-file = Choose a file
ls-add-link = Add a link
ls-link-wrong = Paste the whole address. It starts with https://
ls-note = Note
ls-hand-in = Hand in
ls-once = You can hand in once
ls-once-late = You can hand in once. It will say handed in late
ls-once-team = One hand-in for the whole team
ls-by = By { $name }
ls-ask = Hand in now?
ls-ask-body = You can hand in once. After that, only an organiser can open it again for you.
ls-not-yet = Not yet
ls-hand-failed = Your work wasn’t handed in. It’s still here. Try again. Error { $code }
ls-not-changed = That didn’t save. Try again. Error { $code }
ls-stopped = { $name } stopped uploading. Check your connection and try again. Error { $code }
ls-uploading = Uploading { $name }, { $far }
ls-so-far = { $at } of { $size } MB
ls-so-far-kb = { $at } of { $size } KB
ls-too-big = { $name } is over { $limit } MB. Share a Drive link instead. Error F-413
ls-task-offline = You’re offline. Your files stay here; hand in when you’re back
ls-task-error = This task didn’t load
ls-session-error = This session didn’t load
ls-session-offline = You’re offline. The text shows; files open once they’re saved on this phone
ls-session-offline-pc = You’re offline. The text shows; files open when you’re back
ls-team-files = Files for your team
ls-with = With { $names }
ls-and = { $names } and { $last }
ls-no-job = No team job yet
ls-no-job-by = { $name }, your mentor, writes it. You get a note when it’s there.
ls-no-job-body = Your mentor writes it. You get a note when it’s there.
ls-team-error = Your team didn’t load
ls-code = Error { $code }
ls-missed = missed session { $n }
ls-missed-more = missed sessions { $names } and { $last }
ls-n-of-tasks = { $n } of { $of } tasks
hi-title = Hand-ins
hi-tab-check = To check
hi-tab-done = Done
hi-tab-missing = Missing
hi-n-of = { $n } of { $of } handed in
hi-n-of-teams = { $n } of { $of } teams handed in
hi-closes = Closes { $when }
hi-task = Task
hi-team-in = Team { $n }
hi-late = Handed in late
hi-by = By { $name }, { $when }
hi-late-by = By { $name }, late, { $when }
hi-email = Email
hi-email-n = Email the { $n }
hi-edit = Edit the task
hi-open-again = Open hand-ins again
hi-reopen-some = Reopen for some people
hi-select = Select people
hi-n-selected = { $n } selected
hi-close = Close hand-ins now?
hi-close-left = { $n ->
    [one] 1 person hasn’t handed in yet.
   *[other] { $n } people haven’t handed in yet.
}
hi-close-body = They see that it’s closed. You can open it again.
hi-close-now = Close now
hi-close-failed = Hand-ins didn’t close. Try again. Error { $code }
hi-comment-for = Comment for { $who }
hi-reopen = Reopen
hi-reopen-for = Reopen for { $who }
hi-reopen-title = Reopen hand-ins for
hi-everyone = Everyone
hi-choose = Choose people
hi-reopen-all = Reopen for everyone
hi-until = Until *
hi-reopen-failed = It didn’t reopen. Try again. Error { $code }
hi-none = Nothing handed in yet
hi-none-body = { $task } is due { $day } at { $time }.
hi-none-left = Nothing left to check
hi-none-left-body = New hand-ins show here.
hi-none-done = Nothing done yet
hi-none-missing = Nobody is missing
hi-done-failed = Done didn’t save. Your comment is still here. Try again. Error { $code }
hi-file-gone = { $name } didn’t open. It may be gone from the Drive. Try again. Error { $code }
hi-file-not = { $name } didn’t open. Try again. Error { $code }
hi-offline = You’re offline. What you opened still shows. Check work when you’re back
hi-error = The hand-ins didn’t load
hi-one-error = This hand-in didn’t load
hi-who = Name
hi-how = State
hi-handed-on = Handed in
hi-done-on = Done
te-title = Tasks
te-new = New task
te-task = Task
te-all = Everyone accepted
te-everyone = Everyone
te-groups = Groups
te-teams = Teams
te-choose = Choose people
te-specific = Specific people
te-add-people = Add people
te-search = Search by name
te-take-off = Take { $name } off
te-every-team = Every team
te-n-done = { $n } of { $of } done
te-n-of = { $n } of { $of }
te-closed-n = Closed, { $n } handed in
te-by = by { $name }
te-name = Title *
te-for = For
te-for-must = For *
te-which-groups = Which groups *
te-which-teams = Which teams *
te-one = Hand-ins
te-one-team = One for the team
te-one-each = One each
te-session = Session
te-no-session = No session
te-text = Instructions
te-close = Hand-ins close
te-no-end = No end date
te-pick-end = Choose a date
te-counts = Counts for the certificate
te-late = Accept late hand-ins
te-close-now = Close hand-ins now
te-reopen = Reopen hand-ins
te-delete = Delete the task
te-order = Change the order
te-order-failed = The order didn’t save. Try again. Error { $code }
te-no-title = Give the task a title
te-no-groups = Choose at least one group
te-no-teams = Choose at least one team
te-no-people = Choose at least one person
te-failed = Your changes didn’t save. They’re still here. Try again. Error { $code }
te-leave = Leave without saving?
te-leave-body = Your changes to { $task } will be lost.
te-leave-new = The new task will be lost.
te-stay = Keep editing
te-delete-n = Delete task { $n }?
te-delete-title = Delete { $title }?
te-delete-people = { $n ->
    [one] 1 person already handed it in.
   *[other] { $n } people already handed it in.
}
te-delete-teams = { $n ->
    [one] 1 team already handed it in.
   *[other] { $n } teams already handed it in.
}
te-delete-body = Their files go to Deleted media on the Drive, and the task and its marks go too.
te-delete-none = Nobody handed it in yet.
te-delete-failed = The task wasn’t deleted. Try again. Error { $code }
te-keep = Keep it
te-none = No tasks yet
te-none-body = Tasks are optional. Add one to ask for a hand-in after a session.
te-error = Tasks didn’t load
mt-group-tasks = Tasks for your group
mt-team-tasks = Tasks for your team
mt-people = People
mt-nobody = Nobody yet
mt-for = For the certificates
mt-sign-team = Sign off the team
mt-sign-group = Sign off the group
mt-signed-off = Signed off
mt-by = By { $name }, { $when }
mt-signed = { $name } signed off
mt-signed-by = Signed off by { $name }, { $when }
mt-sign = Sign off { $name }
mt-take-back = Take back the sign-off
mt-sign-failed = The sign-off didn’t save. Try again. Error { $code }
mt-email-team = Email the team
mt-email-group = Email the group
mt-job = { $name }’s job
mt-does = What the team does
mt-add = Add
mt-edit = Edit the team’s job
mt-no-job = No team job yet
mt-no-title = Give the job a title
mt-job-failed = The team’s job didn’t save. What you wrote is still here. Try again. Error { $code }
mt-none = You don’t mentor a team yet
mt-none-body = The workshop lead assigns mentors in Groups and teams.
mt-person-error = This person’s work didn’t load
mt-offline = You’re offline. Sign off when you’re back
mw-my-team = My team
mw-my-group = My group
mw-n-check = { $n ->
    [one] 1 hand-in to check
   *[other] { $n } hand-ins to check
}
mw-n-people = { $n ->
    [one] 1 person
   *[other] { $n } people
}
mw-n-tasks = { $n ->
    [one] 1 task
   *[other] { $n } tasks
}

## P4.03 Fit the name, P4.09 Edit one certificate

ce-fit = Fit the name
ce-edit = Edit this certificate
ce-title = { $name }’s certificate
ce-only = Only this certificate changes
ce-name-on = Name on the certificate
ce-smaller = Smaller
ce-bigger = Bigger
ce-two = On two lines
ce-shrink = Shrink to fit
ce-two-long = Two lines when long
ce-shrink-zone = Shrink to fit the zone
ce-drag-name = Drag the name to move it. Only this certificate changes.
ce-drag = Drag a zone to move it
ce-reset = Reset
ce-for = For { $name } only
ce-another = Use another design
ce-by = Uploaded by { $by }
ce-saved = Saved
ce-saved-name = Saved. The log keeps the old and the new name
ce-old-version = Its owner still has the version from before. To give them this one, press Send again beside it
ce-not-saved = Your changes didn’t save. They’re still here. Try again. Error { $code }
ce-error = The certificate didn’t load

## P4.10 Every certificate, and Create

ca-tabs = What to show
ca-tab-all = Certificates
ca-tab-designs = Designs
ca-pdfs = Download PDFs
ca-create = Create a certificate
ca-create-yes = Create
ca-from-label = Workshop or event
ca-search = Search workshops and events
ca-kind = Kind
ca-all = All
ca-attendees = Attendees
ca-created-kind = Created by hand
ca-certificate = Certificate
ca-from = From
ca-date = Date
ca-no-event = No event
ca-no-event-line = Created on their own
ca-workshop-in = Workshop, { $month }
ca-none-body = They’re made for everyone when a workshop’s last session ends.
ca-none-create = They’re made for everyone when a workshop’s last session ends. You can also create one.
ca-no-match = No certificates match these filters
ca-no-match-body = { $what } has { $state ->
    [to-confirm] no certificates to confirm.
    [held] no held certificates.
    [confirmed] no confirmed certificates yet.
    [withdrawn] no withdrawn certificates.
   *[other] no certificates.
}
ca-clear = Clear the filters
ca-error = Certificates didn’t load
ca-design = Design
ca-needs-line = Write the text
ca-preview = Preview
ca-back-to-form = Back to the form
ca-created = Created. { $name } got a note in Inbox; the check page is live
ca-created-alone = Created. The check page is live. Download the PDF and give it to { $name }
ca-not-created = The certificate wasn’t created. Your answers are still here. Try again. Error { $code }

# P4.08 What the check page shows
ckp-title = What the check page shows
ckp-whole = Whole workshop
ckp-only = Only for { $name }
ckp-always = Always: name, student ID, workshop and month
ckp-always-own = Always: name, student ID and month
ckp-covered = What the workshop covered
ckp-github = The workshop’s GitHub
ckp-project = Final project
ckp-text-all = Text for everyone
ckp-hand-ins = Their hand-in files
ckp-repos = Their GitHub repo, if they gave one
ckp-everyone = For everyone, { $what }
ckp-add-file = Add a file
ckp-tasks = Tasks
ckp-their-project = { $name }’s final project
ckp-text = Text
ckp-repo = GitHub repo
ckp-hide = Leave a part empty to hide it
ckp-repo-wrong = Use the address of a repository, like github.com/wameedh/embedded-systems
ckp-saved-all = Saved. The workshop’s check pages show this now
ckp-saved = Saved. { $name }’s check page shows this now
ckp-preview = Preview
ckp-error = What the check page shows didn’t load
ckp-theirs = Their hand-in, { $what }
ckp-their-repo = Their GitHub repo

# One certificate for a whole team (P4.04, P4.10)
cc-each-person = Each person
cc-one-per-team = One per team
cc-n-members = { $n ->
    [one] { $n } member
   *[other] { $n } members
}
cc-team-line = { $state }. { $who }
cc-members = Members, shown on the check page
cc-make-teams = { $n ->
    [one] Make { $n } team certificate
   *[other] Make { $n } team certificates
}
cc-no-teams = No team certificates yet
cc-no-teams-body = Each one has the team’s name on it, and every member gets it.
cc-done-teams = { $n ->
    [one] { $n } team certificate confirmed. Its members got a note in Inbox and can open it now.
   *[other] { $n } team certificates confirmed. The members got a note in Inbox and can open theirs now.
}
cc-done-teams-made = { $n ->
    [one] { $n } team certificate is ready to confirm.
   *[other] { $n } team certificates are ready to confirm.
}
cc-teams-not-made = The team certificates weren’t made. Try again. Error { $code }
ca-whose = Who it is for
ca-one-person = One person
ca-a-team = A team
ca-team-name = Team name
ca-members = Members
ca-no-account = { $name }, no account
ca-add-member = Add a member
ca-needs-team = Write the team’s name
ca-needs-member = Add at least one member
ca-team-shows = The check page shows the team name and its members with their student IDs
ca-created-team = Created. The members of { $name } got a note in Inbox; the check page is live
ca-created-team-some = Created. The check page is live. Members with an account got a note in Inbox; give the PDF to the others of { $name }
ckp-always-team = Always: the team’s name, its members with their student IDs, and the month

# P4.11 Feedback before the certificate, P4.12 its answers, P4.05 its form
fd-ask = Ask for feedback before the certificate
fd-who = Who is asked
fd-everyone = Everyone who gets a certificate
fd-chosen = Chosen people
fd-search = Search people
fd-came-all = { $n } of { $all } sessions
fd-nobody = Nobody is in it yet
fd-no-match = Nobody by that name
fd-people-error = The people didn’t load
fd-questions = Questions
fd-edit-questions = Edit questions
fd-off = Off
fd-on = On. { $questions }, { $who }
fd-on-none = On. No questions yet
fd-everyone-line = everyone who gets a certificate
fd-people-n = { $n ->
    [one] 1 person
   *[other] { $n } people
}
fd-questions-title = Feedback questions
fd-picture = Picture or GIF, nothing to answer
fd-scale = { $kind } { $from } to { $to }
fd-preview = Preview as a member
fd-preview-note = Preview. Nothing is sent; this is how members see it.
fd-delete-body = { $count ->
    [one] 1 person already answered it.
   *[other] { $count } people already answered it.
} Their answers to it stop showing.
fa-by = Show feedback
fa-by-workshop = By workshop
fa-by-person = By person
fa-answered = { $n } of { $all } answered
fa-asked-everyone = Asked: everyone who gets a certificate
fa-asked-chosen = Asked: chosen people
fa-last = { $n ->
    [one] 1 feedback, { $month }
   *[other] { $n } feedbacks, last { $month }
}
fa-since = { $n ->
    [one] 1 feedback, { $month }
   *[other] { $n } feedbacks since { $month }
}
fa-asked-times = { $n ->
    [one] Asked once
   *[other] Asked { $n } times
}
fa-nobody = Nobody answered yet
fa-none-said = No answers to this one
fa-none = No feedback yet
fa-none-body = Answers appear here once a workshop or event asks for feedback and certificates are opened.
fa-error = Feedback didn’t load
fa-person = Person
fa-workshop = Workshop
fa-question = Question
fa-answer = Answer
fa-sent = Sent
fa-export-title = Feedback
fa-n-answers = { $n ->
    [one] 1 answer
   *[other] { $n } answers
}
ff-title = Your certificate is ready
ff-intro = { $name }. { $n ->
    [1] One question from the organisers first, or skip it.
    [2] Two questions from the organisers first, or skip them.
    [3] Three questions from the organisers first, or skip them.
    [4] Four questions from the organisers first, or skip them.
    [5] Five questions from the organisers first, or skip them.
   *[other] { $n } questions from the organisers first, or skip them.
}
ff-skip = Skip
ff-send = Send
ff-unsent = Not sent. Try again, or skip. Error { $code }

# P7.14 Meetings
mee-meetings = Meetings
mee-upcoming = Upcoming
mee-upcoming-n = Upcoming, { $n }
mee-history = History
mee-new = New meeting
mee-edit = Change the meeting
mee-n-invited = { $n } invited
mee-n = { $n ->
    [one] 1 meeting
   *[other] { $n } meetings
}
mee-none = No meetings coming up.
mee-none-past = No meetings yet.
mee-choose = Choose a meeting to read it here.
mee-loading = Meetings loading
mee-error = Meetings didn’t load
mee-one-loading = Meeting loading
mee-one-error = The meeting didn’t load
mee-gone = This meeting isn’t there
mee-gone-body = It was cancelled, or it isn’t open to you.
mee-gone-back = Back to the meetings
mee-search = Title, person or word in a report
mee-no-match = No meeting matches
mee-report-by = Report by { $name }
mee-no-report = No report yet
mee-row-closed = Closed to everyone
mee-csv = CSV
mee-pdf = PDF
mee-title = Title
mee-day = Day
mee-time = Time
mee-place = Place
mee-people = People
mee-people-none = Nobody yet
mee-programme = Programme
mee-invite = { $n ->
    [one] Invite 1 person
   *[other] Invite { $n } people
}
mee-invite-none = Invite
mee-save = Save
mee-again = Invite again
mee-no-title = Write a title.
mee-no-day = Choose its day.
mee-no-time = Choose its time.
mee-no-place = Write where it happens.
mee-no-people = Choose who is invited.
mee-not-sent = Invitations not sent. What you wrote is kept; try again. Error { $code }
mee-not-saved = Not saved. What you wrote is still here; try again. Error { $code }
mee-offline-form = Offline. What you write is kept until you are back.
mee-search-people = Name, title or team
mee-chosen = Chosen, { $n }
mee-by-title = { $n ->
    [one] 1 person, by title
   *[other] { $n } people, by title
}
mee-remove = Remove { $name }
mee-titles = Titles and teams
mee-done = Done
mee-when = When
mee-where = Where
mee-invited = Invited
mee-came = Came
mee-came-of = { $n } of { $of }
mee-by = By
mee-added = { $name } added
mee-someone = Someone
mee-add = Add to it
mee-write = Write the report
mee-edit-report = Edit the report
mee-see = Who can see it
mee-see-invited = The invited people
mee-see-board = The board
mee-see-members = All members
mee-see-nobody = Nobody
mee-see-nobody-body = Kept in the history, closed to everyone, also to the people who came. Only you or the app admin can open it again.
mee-cancel = Cancel the meeting
mee-cancel-ask = Cancel this meeting?
mee-keep = Keep it
mee-cancel-body = Everyone invited is told, and what was added to it goes.
mee-add-title = Add to the meeting
mee-text = Text
mee-text-body = Lists, tables and links
mee-picture = Picture or GIF
mee-file = File
mee-question = A question for everyone
mee-question-body = Any form element: a choice, a date, a short answer
mee-ask-it = Ask everyone
mee-answer-send = Send my answer
mee-answer-change = Change my answer
mee-not-added = Not added. Try again. Error { $code }
mee-report = Report
mee-said = What was said and decided
mee-who-came = Who came
mee-nobody-ticked = Nobody ticked yet
mee-no-words = Write what was said first.
mee-save-report = Save the report
mee-report-not-saved = The report isn’t saved. It is still here; try again. Error { $code }
mee-saved = { $n ->
    [one] Report saved. The person invited can read it.
   *[other] Report saved. The { $n } invited people can read it.
}
mee-written-by = Written by { $name }, { $when }
mee-closed = Nobody can see this meeting. { $name } closed it on { $day }.
mee-closed-nobody = Nobody can see this meeting.
mee-open-again = Open it again
mee-no-pdf = The PDF wasn’t made. Try again. Error { $code }
inbox-open-meeting = Open the meeting

## P8.02 Inactive members, P8.03 Active again
ina-title = Inactive members
ina-tab-inactive = Inactive, { $n }
ina-tab-inactive-bare = Inactive
ina-tab-again = Active again, { $n }
ina-again = Active again
ina-rule-3 = No check-in and no task done for three months. Nothing happens on its own: you decide.
ina-rule-6 = No check-in and no task done for one semester. Nothing happens on its own: you decide.
ina-rule-12 = No check-in and no task done for one year. Nothing happens on its own: you decide.
ina-after = Inactive after
ina-after-3 = Three months
ina-after-6 = One semester
ina-after-12 = One year
ina-checked = Last check-in { $day }
ina-never-checked = Never checked in
ina-task = Last task { $day }
ina-no-task = No task done
ina-remove = Remove their titles
ina-remove-one = Remove { $name }’s titles?
ina-remove-n = { $n ->
    [one] Remove the titles of 1 person?
   *[other] Remove the titles of { $n } people?
}
ina-remove-body = Their powers go with the titles. Certificates, stars and history stay. They can get them back from Active again.
ina-then = After: { $titles }
ina-then-none = After: an account with no title
ina-remove-do = Remove
ina-removed-one = Titles removed for { $a }.
ina-removed-two = Titles removed for { $a } and { $b }.
ina-removed-n = { $n ->
    [one] Titles removed for 1 person.
   *[other] Titles removed for { $n } people.
}
ina-failed = Nothing changed. Try again. Error { $code }
ina-none = Nobody is inactive
ina-none-3 = Everyone checked in or finished a task in the last three months.
ina-none-6 = Everyone checked in or finished a task this semester.
ina-none-12 = Everyone checked in or finished a task in the last year.
ina-error = The list didn’t load
ina-again-lead = People whose titles were removed and who came back. Titles don’t come back on their own.
ina-again-none = Nobody came back yet
ina-again-none-body = When someone inactive checks in or finishes a task, they show here.
ina-did-checked = Checked in { $day }
ina-did-handed = Handed in a task { $day }
ina-did-task = Finished a task { $day }
ina-was = Was { $titles }. Titles removed { $day }
ina-give = Give titles back
ina-give-to = Give titles back to { $name }
ina-powers-too = Their powers come back with them.
ina-not-now = Not now
ina-give-do = Give back
ina-given = { $name } is { $titles } again.
ina-and = { $a } and { $b }
ina-col-titles = Titles
ina-col-checked = Last check-in
ina-col-task = Last task done
ina-col-was = Titles removed
ina-col-removed = Removed on
ina-col-back = Came back on
ina-col-place = Workshop

## P8.04 Attendance of one person
pat-of = { $name }’s attendance
pat-year = This year
pat-events = Events
pat-n-accepted = Accepted
pat-n-came = Came
pat-n-justified = Didn’t come, justified
pat-n-absent = Didn’t come, no word
pat-n-late = Checked in more than 15 minutes late
pat-came = Came
pat-came-at = Came, checked in { $time }
pat-justified = Didn’t come, justified
pat-justified-why = Didn’t come. Justified: { $reason }
pat-absent = Didn’t come, no word
pat-is-justified = Justified
pat-not-marked = Attendance wasn’t taken
pat-why = Why
pat-none = No events yet
pat-none-body = Each workshop and event { $name } is accepted to shows here, and whether { $gender ->
    [female] she
    [male] he
   *[other] they
} came.
pat-error = The record didn’t load

# P8.01 Badges and stars.
bdg-title = Badges and stars
bdg-tab-badges = Badges
bdg-tab-waiting = To confirm, { $n }
bdg-tab-waiting-none = To confirm
bdg-tab-rules = Star rules
bdg-tab-due = Stars to give, { $n }
bdg-tab-due-none = Stars to give
bdg-new = New badge
bdg-by-rule-silent = By a rule, shows without approval. { $rule }
bdg-by-rule-confirm = By a rule, you confirm each one. { $rule }
bdg-by-hand-line = By hand
bdg-by-hand-about = By hand. { $about }
bdg-people = { $n ->
    [one] { $n } person
   *[other] { $n } people
}
bdg-on = { $badge }: people can get it
bdg-rule-scan = { $n ->
    [one] Scan the QR code
   *[other] Scan the QR code { $n } times
}
bdg-rule-scan-workshop = { $n ->
    [one] Scan the QR code at a workshop
   *[other] Scan the QR code at workshops { $n } times
}
bdg-rule-check_in = { $n ->
    [one] Check in once
   *[other] { $n } check-ins
}
bdg-rule-check_in-workshop = { $n ->
    [one] Check in at a workshop
   *[other] { $n } check-ins at workshops
}
bdg-rule-certificate = { $n ->
    [one] Get your first certificate
   *[other] Get { $n } certificates
}
bdg-rule-helped = { $n ->
    [one] Help at a club event
   *[other] Help at { $n } club events
}
bdg-rule-helped-workshop = { $n ->
    [one] Help at a workshop
   *[other] Help at { $n } workshops
}
bdg-rule-ticket = { $n ->
    [one] Finish a ticket
   *[other] Finish { $n } tickets
}
bdg-rule-handed_in = { $n ->
    [one] Hand in a task
   *[other] Hand in { $n } tasks
}
bdg-rule-year = { $rule } in a year
bdg-rule-place = { $rule }, { $place }
bdg-nth = { $n ->
    [1] 1st
    [2] 2nd
    [3] 3rd
   *[other] { $n }th
}
bdg-met-check_in = { $n ->
    [1] First check-in
   *[other] { $nth } check-in
}
bdg-met-certificate = { $n ->
    [1] First certificate confirmed
   *[other] { $nth } certificate confirmed
}
bdg-met-helped = { $n ->
    [1] Helped for the first time
   *[other] Helped for the { $nth } time
}
bdg-met-ticket = { $n ->
    [1] First ticket done
   *[other] { $nth } ticket done
}
bdg-met-handed_in = { $n ->
    [1] First task handed in
   *[other] { $nth } task handed in
}
bdg-met-day = { $what } { $day }
bdg-waiting-lead = Suggested by your badge rules. Members see a badge only once you confirm it.
bdg-not-now = Not now
bdg-confirm = Confirm
bdg-confirm-n = Confirm { $n }
bdg-confirmed-one = Badge confirmed for { $a }. They see it now.
bdg-confirmed-two = Badges confirmed for { $a } and { $b }. They see them now.
bdg-confirmed-n = { $n ->
    [one] { $n } badge confirmed. They see it now.
   *[other] { $n } badges confirmed. They see them now.
}
bdg-passed = { $n ->
    [one] Not given for now.
   *[other] { $n } not given for now.
}
bdg-waiting-none = Nothing to confirm
bdg-waiting-none-body = When someone meets a badge rule, they show here.
bdg-pick = Select { $name }
bdg-rules-lead = Stars show on the public profile. You give them from the points you see here and from knowing the person.
bdg-mode = How stars are given
bdg-mode-decide = I decide
bdg-mode-suggest = Suggest to me
bdg-mode-give = Give on their own
bdg-every = A star every
bdg-points = { $n ->
    [one] { $n } point
   *[other] { $n } points
}
bdg-most = At most
bdg-most-n = { $n ->
    [one] { $n } star a year
   *[other] { $n } stars a year
}
bdg-most-label = Stars a year
bdg-from = Points come from
bdg-from-check_in = Check-ins
bdg-from-ticket = Tickets done
bdg-from-helped = Helping at events
bdg-from-low-ticket = tickets done
bdg-from-low-helped = helping at events
bdg-from-none = Nothing counts
bdg-from-body = Points for each one. 0 doesn’t count.
bdg-points-label = Points
bdg-number = A number from { $from } to { $to }
bdg-add-rule = Add a rule
bdg-add-rule-title = A star when someone
bdg-remove-rule = Remove this rule
bdg-star-when = A star for this
bdg-due-lead = Suggested by your rule: a star every { $points }.
bdg-due-lead-more = Suggested by your star rules.
bdg-due-line = { $points }, crossed { $line } on { $day }
bdg-give-star = Give a star
bdg-star-given = Star given to { $name }. It shows on { $name }’s profile now.
bdg-star-passed = No star for { $name } for now.
bdg-due-none = No stars to give
bdg-due-none-body = Nobody crossed a rule since you last looked.
bdg-due-decide-body = You decide by yourself: nobody is suggested. Change it in Star rules.
bdg-due-give-body = Stars are given on their own. Change it in Star rules.
bdg-name = Name *
bdg-name-none = Give it a name
bdg-mark = Mark
bdg-mark-icon = Pick an icon
bdg-mark-image = Upload an image
bdg-icon-bulb = Bulb
bdg-icon-check = Tick
bdg-icon-certificate = Certificate
bdg-icon-people = People
bdg-icon-trophy = Trophy
bdg-icon-projects = Chip
bdg-icon-star = Star
bdg-icon-clock = Clock
bdg-image-kinds = Square, PNG, JPG or SVG, up to 2 MB
bdg-image-big = Too big. Up to 2 MB. Error F-413
bdg-image-wrong = Not a PNG, JPG or SVG. Error F-415
bdg-image-failed = Not sent. Try again. Error { $code }
bdg-image-sending = Sending, { $n }%
bdg-image-size = { $name }, { $size }
bdg-image-none = Choose an image
bdg-choose = Choose
bdg-replace = Replace
bdg-about = Text on hover
bdg-about-help = Optional. Empty shows only the name and the date.
bdg-early = Show before it’s earned
bdg-early-body = In Still to get on everyone’s profile
bdg-how = How people get it
bdg-by-rule = By a rule
bdg-by-hand = By hand
bdg-when = When
bdg-when-scan = Scans the QR code
bdg-when-check_in = Checks in
bdg-when-certificate = Gets a certificate
bdg-when-helped = Helps
bdg-when-ticket = Finishes a ticket
bdg-when-handed_in = Hands in a task
bdg-at = At
bdg-at-any = Anything at the club
bdg-at-workshop = Any workshop session
bdg-least = At least
bdg-times = { $n ->
    [one] Once
   *[other] { $n } times
}
bdg-times-year = { $n ->
    [one] Once in a year
   *[other] { $n } times in a year
}
bdg-add-condition = Add a condition
bdg-remove-condition = Remove this condition
bdg-silent = Shows without approval
bdg-silent-body = Off: each one waits in To confirm
bdg-delete = Delete this badge
bdg-delete-ask = Delete { $badge }?
bdg-delete-body = Nobody has it. It can’t be brought back.
bdg-delete-do = Delete
bdg-give = Give { $badge }
bdg-give-this = Give it to people
bdg-find = Name, username or student ID
bdg-give-n = Give to { $n }
bdg-give-none = Give
bdg-nobody = Nobody found
bdg-have = Who has it
bdg-take = Take back from { $name }
bdg-given-one = Badge given to { $a }. They see it now.
bdg-given-n = { $n ->
    [one] Badge given to { $n } person. They see it now.
   *[other] Badge given to { $n } people. They see it now.
}
bdg-taken = Taken back from { $name }.
bdg-from-by = { $day }, from { $by }
bdg-undone = Undone.
bdg-failed = Nothing changed. Try again. Error { $code }
bdg-saved = Saved.
bdg-error = Badges didn’t load
bdg-stars = Stars
bdg-stars-from = { $n }, from { $who }
bdg-and = { $a } and { $b }
bdg-yours = Your badges, { $n }
bdg-get = Still to get
bdg-given-by = Given by { $by }, { $day }.
bdg-have-n = { $n ->
    [one] { $n } person has it.
   *[other] { $n } people have it.
}
bdg-none = No badges yet
bdg-none-body = Your first one comes with your first workshop.
bdg-me-line = { $n ->
    [one] { $n } badge
   *[other] { $n } badges
}
badge-came-about = Came to a Wameedh workshop and checked in.
inbox-open-badges = Open your badges
plog-badge_given = Badge { $title } given
plog-badge_taken = Badge { $title } taken back
audit-what-badge_given = Gave { $person } the badge { $title }
audit-what-badge_taken = Took back the badge { $title } from { $person }
audit-what-badge_created = Made the badge { $title }
audit-what-badge_edited = Edited the badge { $title }
audit-what-badge_deleted = Deleted the badge { $title }
audit-what-star_rules_changed = Changed the star rules
audit-kind-badge_given = Badge given
audit-kind-badge_taken = Badge taken back
audit-kind-badge_created = Badge made
audit-kind-badge_edited = Badge edited
audit-kind-badge_deleted = Badge deleted
audit-kind-star_rules_changed = Star rules changed
audit-what-components_who = Changed who sees the public components
audit-what-component_who = Changed who sees { $where } in the public components
audit-kind-components_who = Who sees the components

# P8.05 Year recap
rcp-your-year = Your year, { $years }
rcp-since = Ready since { $day }
rcp-opening = { $name }’s year at Wameedh
rcp-opening-line = From the first workshop in { $first } to the last check-in in { $last }.
rcp-in-pictures = You’re in { $what }
rcp-of-them = { $n } of them here
rcp-with = { $place }. With { $names }.
rcp-two = { $a } and { $b }
rcp-and = { $a }, and { $b }
rcp-took-and = And { $n } you took
rcp-took = { $n ->
    [one] 1 picture you took
   *[other] { $n } pictures you took
  }
rcp-took-line = Most of them at { $album }.
rcp-thanks = Thank you, { $name }.
rcp-thanks-took = { $n ->
    [one] 1 picture for everyone else to remember the year
   *[other] { $n } pictures for everyone else to remember the year
  }
rcp-save = Save as a picture
rcp-saved = Saved to your pictures
rcp-not-saved = The picture wasn’t saved. Allow the app to save pictures in your phone settings. Error { $code }
rcp-tap = Tap the light
rcp-step = Screen { $n } of { $of }
rcp-before = Screen before
rcp-next = Next screen
rcp-a-video = Video
rcp-comes = Your recap comes at the end of the year
rcp-ready-on = It’s ready on { $day }. We’ll tell you in Inbox.
rcp-ready-later = We’ll tell you in Inbox.
rcp-none = No recap for this year
rcp-none-body = There is one for each year you came, helped or took pictures.
rcp-not-loaded = Your recap didn’t load
rcp-lost = Check your connection and try again. Error { $code }
rcp-failed = The server answered with an error. Try again in a moment. Error { $code }
rcp-stars-year = { $n ->
    [one] 1 star this year
   *[other] { $n } stars this year
  }
rcp-m-first-ever = Your first workshop
rcp-m-first = First workshop of the year
rcp-m-certificate = Certificate
rcp-m-helped = { $n ->
    [one] You helped 1 evening
   *[other] You helped { $n } evenings
  }
rcp-m-took = { $n ->
    [one] You took 1 picture
   *[other] You took { $n } pictures
  }
rcp-m-last = Your last check-in, { $day }
rcp-n-evenings = { $n ->
    [one] 1 evening at the club
   *[other] { $n } evenings at the club
  }
rcp-n-hours = { $n ->
    [one] 1 hour in workshops
   *[other] { $n } hours in workshops
  }
rcp-n-tasks = { $n ->
    [one] 1 task done
   *[other] { $n } tasks done
  }
rcp-n-workshops = { $n ->
    [one] 1 workshop
   *[other] { $n } workshops
  }
rcp-n-certificates = { $n ->
    [one] 1 certificate
   *[other] { $n } certificates
  }
rcp-n-tickets = { $n ->
    [one] 1 ticket solved
   *[other] { $n } tickets solved
  }
rcp-n-took = { $n ->
    [one] 1 picture taken
   *[other] { $n } pictures taken
  }
rcp-n-borrowed = { $n ->
    [one] 1 thing borrowed
   *[other] { $n } things borrowed
  }
rcp-n-streak = { $n ->
    [one] 1 week in a row
   *[other] { $n } weeks in a row
  }
rcp-n-points = { $n ->
    [one] 1 point
   *[other] { $n } points
  }
rcp-n-stars = { $n ->
    [one] 1 star
   *[other] { $n } stars
  }
rcp-l-evenings = { $n ->
    [one] evening at the club
   *[other] evenings at the club
  }
rcp-l-hours = { $n ->
    [one] hour in workshops
   *[other] hours in workshops
  }
rcp-l-tasks = { $n ->
    [one] task done
   *[other] tasks done
  }
rcp-l-workshops = { $n ->
    [one] workshop
   *[other] workshops
  }
rcp-l-certificates = { $n ->
    [one] certificate
   *[other] certificates
  }
rcp-l-tickets = { $n ->
    [one] ticket solved
   *[other] tickets solved
  }
rcp-l-took = { $n ->
    [one] picture taken
   *[other] pictures taken
  }
rcp-l-borrowed = { $n ->
    [one] thing borrowed
   *[other] things borrowed
  }
rcp-l-streak = { $n ->
    [one] week in a row
   *[other] weeks in a row
  }
rcp-l-points = { $n ->
    [one] point
   *[other] points
  }
rcp-l-stars = { $n ->
    [one] star
   *[other] stars
  }

inbox-open-recap = Open your year
inbox-open-pictures = Open your pictures

rca-heading = Year recap
rca-year = Year
rca-templates = Templates
rca-templates-of = Recap templates, { $years }
rca-list = Order and list
rca-rest = Everyone else
rca-batch = Batch { $year }
rca-title = Title { $title }
rca-by-title = Title
rca-chosen = Chosen people
rca-anyone = A check-in this year
rca-add = Add a template
rca-add-it = Add
rca-cancel = Cancel
rca-send-on = Send on
rca-no-day = No day yet
rca-visible = Visible
rca-ever = Forever
rca-days = Between two dates
rca-from = From
rca-until = Until
rca-prepare = Prepare the recaps
rca-recaps = { $n ->
    [one] 1 recap
   *[other] { $n } recaps
}
rca-making = Making { $n }. { $done } done. You can leave this page.
rca-ready = { $n ->
    [one] 1 recap is ready.
   *[other] { $n } recaps are ready.
}
rca-go-out = They go out { $day }.
rca-sent = { $n ->
    [one] Sent to 1 person, in Inbox and as a notification.
   *[other] Sent to { $n } people, in Inbox and as a notification.
}
rca-not-sent = The recaps weren’t sent. Try again. Error { $code }
rca-not-saved = Your change wasn’t saved. Try again. Error { $code }
rca-not-made = The recaps weren’t made. Try again. Error { $code }
rca-send = Send now
rca-again = Start again
rca-preview = Preview as
rca-find = Name
rca-edit = Edit { $name }’s recap
rca-nothing = Nothing for { $name } this year
rca-nothing-body = No check-in, no task, no picture. { $name } doesn’t get a recap.
rca-not-loaded = The year recap didn’t load
rca-theirs-not-loaded = This recap didn’t load
rca-order = Someone who fits two templates gets the one higher in the list. Drag to change the order.
rca-template = Template
rca-who = Who gets it
rca-screens = Screens
rca-screens-n = { $n ->
    [one] 1 screen
   *[other] { $n } screens
}
rca-changed = Changed
rca-today = Today
rca-name = Name
rca-no-name = Give it a name
rca-pick = Choose who gets it
rca-a-batch = A batch
rca-a-title = A title
rca-a-people = Chosen people
rca-which-batch = Which batch
rca-which-title = Which title
rca-which-people = Which people
rca-start = Start from
rca-remove = Remove { $name }
rca-remove-ask = Remove { $name }?
rca-remove-body = Whoever it was for gets the next template that fits. A recap already sent stays as it is.
rca-remove-it = Remove

rcp-s-opening = Opening
rcp-s-year = The year on the trace
rcp-s-numbers = Your numbers
rcp-s-stars = Your stars
rcp-s-pictures = Pictures and videos
rcp-s-picture = One picture
rcp-s-took = The ones you took
rcp-s-light = The light and thank you
rcp-s-own = Your own screen
rcp-s-own-line = Background and layers you choose
rcp-say-opening = {"{"}name{"}"}’s year at Wameedh
rcp-say-opening-line = From the first workshop in {"{"}first{"}"} to the last check-in in {"{"}last{"}"}.
rcp-say-pictures = You’re in {"{"}pictures{"}"}
rcp-say-picture = {"{"}story{"}"}
rcp-say-took = And {"{"}took{"}"} you took
rcp-say-took-line = Most of them at {"{"}album{"}"}.
rcp-say-thanks = Thank you, {"{"}name{"}"}.
rcp-say-thanks-line = {"{"}evenings{"}"} evenings at the club, {"{"}stars{"}"} stars, and {"{"}took{"}"} pictures for everyone else to remember the year.
rce-template-info = { $who }. Edits here change every recap made from this template.
rce-of = { $name }’s recap
rce-posted = Posted { $day }. Your changes show the next time { $name } opens it.
rce-not-posted = Not sent yet. Your changes stay when the recaps are made.
rce-added = Screen added after { $screen }. Save to keep it.
rce-added-for = Screen added after { $screen }. Save to show it to { $name }.
rce-saved = Saved
rce-not-saved = Not saved. Try again. Error { $code }
rce-save = Save
rce-saving = Saving
rce-preview = Preview
rce-reset = Back to the template
rce-reset-ask = Undo every change for { $name }?
rce-reset-body = This recap shows its template’s screens again.
rce-leave = Leave without saving?
rce-stay = Keep editing
rce-lost = Your changes to these screens will be lost.
rce-without = { $name } doesn’t get this screen: there is nothing to put in it.
rce-add-screen = Add a screen
rce-remove-screen = Remove this screen
rce-s-in = Pictures and videos they’re in
rce-s-took = Pictures they took
rce-p-text = A text
rce-p-text-line = A sentence in big type
rce-p-picture = A picture
rce-p-picture-line = One picture with its story
rce-p-pictures = Pictures
rce-p-pictures-line = A sheet of pictures
rce-p-number = A number
rce-p-number-line = One figure and what it means
rce-background = Background
rce-back-plain = Plain
rce-back-trace = The trace
rce-back-file = Uploaded
rce-choose-file = Choose a file
rce-replace = Replace
rce-remove = Remove
rce-choose = Choose a picture
rce-sending = Sending, { $n }%
rce-file-415 = { $name } couldn’t be read. Use a JPG, PNG, WebP or MP4. Error { $code }
rce-file-413 = { $name } is over 20 MB. Choose a smaller file. Error { $code }
rce-file-failed = { $name } wasn’t sent. Try again. Error { $code }
rce-layers = Layers
rce-add-layer = Add a layer
rce-remove-layer = Remove this layer
rce-l-text = Text
rce-l-text-line = With blanks filled for each person
rce-l-number = A number or stars
rce-l-pictures = Pictures or videos
rce-l-trace = The trace
rce-l-trace-line = Along the start edge
rce-l-bulb = The bulb
rce-l-moments = The points of the year
rce-text = Text
rce-title = Title
rce-empty = Write something, or remove this screen
rce-blank = Add a blank
rce-blank-pick = Choose what fills it
rce-blank-name = Name
rce-blank-year = The club year
rce-blank-first_day = Their first day at the club
rce-blank-last_day = Their last day at the club
rce-blank-workshop = The workshop they came to most
rce-style = Style
rce-style-display = Very big
rce-style-title = Title
rce-style-heading = Heading
rce-style-body = Text
rce-style-caption = Small
rce-colour = Colour
rce-colour-ink = Ink
rce-colour-copy = Soft
rce-colour-muted = Faint
rce-colour-light = Light
rce-anim = Animation
rce-a-rise = Rises in
rce-a-count = Counts up
rce-a-stars = Stars light one by one
rce-a-fade = Fades in
rce-a-pile = Picture pile
rce-a-none = None
rce-starts = Starts
rce-starts-trace = When the trace reaches it
rce-starts-after = After the layer before
rce-delay = Delay
rce-delay-0 = None
rce-delay-2 = 0.2 s
rce-delay-5 = 0.5 s
rce-delay-10 = 1 s
rce-number = Number
rce-shown-as = Shown as
rce-as-number = A number
rce-as-stars = Stars
rce-stat-evenings = Evenings at the club
rce-stat-hours = Hours in workshops
rce-stat-tasks = Tasks done
rce-stat-workshops = Workshops
rce-stat-certificates = Certificates
rce-stat-tickets = Tickets answered
rce-stat-took = Pictures taken
rce-stat-borrowed = Components borrowed
rce-stat-streak = Weeks in a row
rce-stat-points = Points
rce-stat-stars = Stars
rce-no-stars = Someone with no stars doesn’t get this screen.
rce-no-other = Someone with none doesn’t see this number.
rce-which = Which ones
rce-what-in = The ones they’re in
rce-what-one = One picture
rce-what-took = The ones they took
rce-what-chosen = Chosen ones
rce-how-many = How many
rce-count-1 = 1
rce-count-3 = 3
rce-count-6 = 6
rce-count-9 = 9
rce-count-12 = 12
rce-pictures-n = Pictures, { $n } shown
rce-add-pictures = Add pictures
rce-use = Use
rce-removed = Removed: { $picture }.
rce-no-pictures = There are no pictures of { $name } this year.

audit-what-recap_template_created = Made the recap template { $title }
audit-what-recap_template_edited = Edited a recap template
audit-what-recap_template_deleted = Removed the recap template { $title }
audit-what-recap_edited = Changed the year recap of { $person }
audit-kind-recap_template_created = Recap template made
audit-kind-recap_template_edited = Recap template edited
audit-kind-recap_template_deleted = Recap template removed
audit-kind-recap_edited = Year recap changed

alumni-name = Alumni
alumni-title = We’re working on it
alumni-body = Alumni: a place for the people who studied here and built things with Wameedh.

rce-saved-for = Saved. It shows the next time { $name } opens the recap.

# P6.06 Projects (235:81038 to 235:83017)
prj-yours = Your project
prj-you-mentor = You mentor it
prj-mentor-name = Mentor { $name }
prj-no-mentor = No mentor yet
prj-looking-for = Looking for { $what }
prj-n-places = { $n ->
    [one] 1 place
   *[other] { $n } places
}
prj-none-left = No place left
prj-hidden-since = Hidden since { $day }
prj-open = Open to join
prj-to-join = Projects to join
prj-n-open = { $n } open
prj-n-waiting = { $n } waiting
prj-requests = Applications
prj-requests-n = Applications { $n }
prj-shown-n = Shown { $n }
prj-hidden-n = Hidden { $n }
prj-new = New project
prj-more = What to do with { $name }
prj-loading = Loading the projects
prj-error = Projects didn’t load
prj-one-error = The project didn’t load
prj-none = No projects open right now
prj-none-hidden = Nothing is hidden
prj-edit = Edit
prj-mentor = Mentor
prj-shown = Shown in Projects
prj-show-team = Show the team
prj-delete = Delete the project
prj-delete-title = Delete { $name }?
prj-delete-leaves = It leaves Projects.
prj-delete-told = { $n ->
    [one] The person on the team gets a note in Inbox.
   *[other] The { $n } people on the team get a note in Inbox.
}
prj-mentor-for = Mentor for { $name }
prj-find-mentor = Name, username or student ID
prj-mentor-gets = { $name } gets the mentor power for this project: its team, tasks and requests.
prj-make-mentor = Make mentor
prj-not-saved = It didn’t save. Try again. Error { $code }
prj-name = Name
prj-objective = Objective
prj-who-for = Who you’re looking for
prj-choose = Choose someone
prj-who-sees = Who sees it
prj-no-name = Give the project a name

# P6.07 A project (237:79885)
prj-looking = Looking for
prj-places = Places
prj-left-of = { $left } of { $all } left
prj-none-left-short = None left
prj-team = The team
prj-ask = Ask to join
prj-ask-again = Ask again
prj-ask-name = Ask to join { $name }
prj-part = The part you’d take
prj-part-search = Find a part, or write yours
prj-part-own = Take “{ $part }”
prj-why = Why this project
prj-send = Send
prj-not-sent = It didn’t send. Try again. Error { $code }
prj-asked = You asked on { $day }. The answer comes in Inbox.
prj-withdraw = Withdraw
prj-not-this-time = Not this time
prj-refused-word = Not this time. { $name }: “{ $word }”
prj-refused-said = Not this time. “{ $word }”
prj-full = No places left.
prj-elsewhere = You’re on { $name }. Leave it first, or ask its mentor.
prj-not-open = You can’t ask to join this one.
prj-gone = This project isn’t here
prj-gone-body = It was removed or hidden. Error W-404
prj-all = All projects
prj-log-in = Log in to ask to join

# P6.08 Applications (237:81763)
prj-requests-loading = Loading the applications
prj-requests-error = Applications didn’t load
prj-no-requests = No requests waiting
prj-quote = “{ $words }”
prj-profile = Profile
prj-accept = Accept
prj-accepted-me = Accepted by you, { $day }
prj-accepted-by = Accepted by { $name }, { $day }
prj-accepted = Accepted { $day }
prj-on-team = { $name } is on the team
prj-not-for = Not this time for { $name }
prj-word-for = A word for { $name } (optional)
prj-answered-already = Someone answered it already, or the last place is gone. Error { $code }
audit-what-project_made = Made the project { $where }
audit-what-project_changed = Changed the project { $where }
audit-what-project_hidden = Hid the project { $where }
audit-what-project_shown = Showed the project { $where }
audit-what-project_deleted = Deleted the project { $where }
audit-what-project_joined = Added { $person } to the project { $where }
audit-what-project_left = Took { $person } off the project { $where }
audit-kind-project_made = Project made
audit-kind-project_changed = Project changed
audit-kind-project_hidden = Project hidden
audit-kind-project_shown = Project shown
audit-kind-project_deleted = Project deleted
audit-kind-project_joined = Joined a project
audit-kind-project_left = Left a project
inbox-open-project = Open the project
inbox-open-requests = Open the applications

## The project space (P6.19)
psp-tasks = Tasks
psp-team = Team
psp-about = About
psp-open = Open the project space
psp-to-do = To do
psp-handed = Handed in
psp-validated = Validated
psp-everyone = Everyone
psp-by = By { $when }
psp-by-in = by { $when }
psp-handed-on = Handed in { $when }
psp-validated-on = Validated { $when }
psp-next = Next: { $task }
psp-you = { $name } (you)
psp-new-task = New task
psp-to-check = Hand-ins to check
psp-waiting = Waiting for you
psp-none = No tasks yet
psp-none-body = { $name } adds them here.
psp-loading = Loading the project
psp-error = The tasks didn’t load
psp-repository = Repository
psp-started = Started
psp-leave = Leave the project
psp-leave-title = Leave { $project }?
psp-leave-told = { $name } gets a note.
psp-leave-repository = You lose access to the repository; your hand-ins stay.
psp-leave-stays = Your hand-ins stay.
psp-leave-do = Leave
psp-not-in = You’re not on a project yet
psp-see = See projects to join
psp-add = Add someone
psp-add-to = Add someone to { $project }
psp-add-do = Add
psp-part = Their part
psp-take-off = Take off the team
psp-take-off-title = Take { $name } off { $project }?
psp-take-off-body = They get a note. What they handed in stays.
psp-no-place = No place left, or they’re on a project already. Error { $code }
psp-ask-body = You can hand in once. After that, only the mentor can open it again for you.
psp-their-work = { $name }’s work
psp-team-work = The team’s work
psp-word-team = A word for the team (optional)
psp-validate = Validate
psp-reopen = Reopen
psp-all = Everyone on the team
psp-due = Due
psp-no-date = No date
psp-delete-handed = What was handed in goes too. Its files go to Deleted media on the Drive.
audit-what-project_task_made = Made a task in the project { $where }
audit-what-project_task_deleted = Deleted a task of the project { $where }
audit-kind-project_task_made = Project task made
audit-kind-project_task_deleted = Project task deleted

# P6.01 Club, P6.02 About Wameedh, P6.17 First-year guide. Between stars: bold.
clb-about = About Wameedh
clb-guide = First-year guide
clb-guide-who = For students who just arrived at IGEE.
clb-loading = Loading
clb-not-loaded = This page didn’t load
clb-guide-not-loaded = The guide didn’t load
clb-edit = Edit
clb-light-on = Turn on the light
clb-light-off = Turn off the light
clb-about-text = The scientific club of IGEE, ex INELEC, at the University of Boumerdès. Students teach students electronics, embedded systems, programming and robotics, through workshops, national competitions and projects.
clb-board = The board, { $from } to { $to }
clb-contact = Contact
clb-email = Email
clb-what = What a club is
clb-what-line = Students running things for students
clb-what-1 = A club is a group of students who run things for other students: workshops, competitions, trips and projects. *Nobody grades you.* You learn by building things with people a year or two ahead of you.
clb-what-2 = IGEE has several clubs. Each one has its own subject; Wameedh’s is electronics, embedded systems, programming and robotics. You can be in more than one.
clb-why = Why join one
clb-why-line = What you get that classes don’t give
clb-why-1 = In a club you *make* what classes only explain: a board you soldered, a robot that races, code that runs on a chip.
clb-why-2 = You meet the students who know which teacher explains well and how a TP report should look, and later, people who hire.
clb-when = When to join
clb-when-line = Earlier than you think
clb-when-1 = Your *first semester* is the best time. Wameedh’s first workshops open in October and need no experience.
clb-when-2 = Watch for the call on Telegram and on the Workshops tab. Joining later is fine too; each semester starts new workshops.
clb-videos = Wameedh, in videos
clb-videos-line = The club, the way to the room, what we do
clb-no-videos = No video yet
clb-no-title = Write a title
clb-pictures = Pictures
clb-pictures-who = Everyone sees them, visitors too.
clb-add-pictures = Add a picture
clip-play = Play { $name }
clip-lost = The video didn’t load
clip-lost-body = { $site } didn’t answer. Try again. Error G-502
rt-add-video = Add a video
rt-clip-link = YouTube or Drive link
rt-clip-wrong = Use a YouTube or Google Drive link
audit-what-about_changed = Changed About Wameedh
audit-what-guide_changed = Changed the first-year guide
audit-kind-about_changed = About Wameedh changed
audit-kind-guide_changed = First-year guide changed

# Achievements (P6.03 to P6.05)
ach-title = Achievements
ach-latest = Latest result
ach-new = New result
ach-present = Present
ach-draft = Draft
ach-none = No results yet
ach-not-loaded = Achievements didn’t load
ach-one-not-loaded = This result didn’t load
ach-gone = This result isn’t here
ach-gone-body = It was removed, or the link is wrong. Error W-404
ach-about = About this competition
ach-ours = Wameedh’s results
ach-in-year = { $result } in { $year }
ach-full = Full screen
ach-full-exit = Exit full screen
ach-copied = Link copied
ach-draft-who = A draft. Only people who can edit see it.
ach-asked = You asked the Media team for pictures on { $day }. Only people who can edit see this.
ach-asked-them = The Media team was asked for pictures on { $day }. Only people who can edit see this.
ach-asked-open = Open the ticket
ach-story = The story
ach-moments = Moments
ach-moments-n = Moments, { $n }
ach-all = All { $n }
ach-team = The team
ach-project = The project
ach-files = Files
ach-link = Link
ach-picture = Picture
ach-a-video = Video
ach-video-long = Video, { $length }
ach-photo-by = Photo by { $name }
ach-video-by = Video by { $name }
ach-n-of = { $n } of { $of }
ach-previous = Previous
ach-next = Next
ach-keys-move = previous, next
ach-keys-esc = Esc
ach-keys-leave = leave
ach-present-close = Leave the presentation
ach-save-draft = Save draft
ach-publish = Publish
ach-published = Published. It’s on Achievements now
ach-saved = Saved
ach-not-published = It didn’t publish. Your changes are kept. Error { $code }
ach-no-event = Give the competition or event a name
ach-result = Result
ach-event = Competition or event *
ach-date = Date
ach-choose-day = Choose a date
ach-place = Place
ach-where = Where
ach-strong = What made it strong
ach-fact-name = Name
ach-fact-value = Value
ach-text-title = Title
ach-add-part = Add a part
ach-only-event = Only the competition is needed. Anything left empty doesn’t show.
ach-part-text = Text
ach-part-fact = A fact, like a prize
ach-part-link = A link
ach-part-file = A file
ach-part-person = A person
ach-part-pictures = Pictures
ach-part-video = A video
ach-layout = Layout
ach-standard = Standard
ach-custom = Custom artwork
ach-cover-photo = Cover photo
ach-cover-pick = Pick one from an album
ach-from-album = From the { $album } album
ach-choose = Choose
ach-change = Change
ach-poster-up = Upload the poster
ach-poster-what = PNG, JPG or PDF, up to 50 MB. It replaces the cover and the title.
ach-choose-file = Choose a file
ach-poster-kind = { $name } can’t be used. PNG, JPG or PDF only. Error F-415
ach-poster-big = { $name } is { $size }. The limit is { $limit }. Error F-413
ach-poster-going = Uploading { $name }, { $sent } of { $of }
ach-poster-stopped = The upload stopped before the end. Try again. Error { $code }
ach-shot-kind = { $name } isn’t a picture or a video. Error F-415
ach-media = Media
ach-covers-hint = Cover, up to 3. People swipe between them
ach-move-cover = Move this cover
ach-choose-media = Choose from Media
ach-add-media = Add from Media
ach-upload = Upload
ach-caption = Caption
ach-done = Done
ach-album = Album
ach-rated-hint = Only pictures rated A or B show here first. Filter for the rest.
ach-show-all = Show all
ach-only-rated = Only A and B
ach-none-rated = No picture rated A or B in this album
ach-add = Add
ach-add-n = Add { $n }
ach-not-ready = Pictures not ready yet?
ach-ask-media = Ask Media for pictures
ach-ask-title = Pictures of { $name }
ach-need = What you need
ach-by = By
ach-no-day = No date
ach-ask-hint = The Media team gets a ticket. You can publish without waiting.
ach-ask = Ask
ach-not-asked = It wasn’t sent. Try again. Error { $code }
ach-asked-form = Asked the Media team on { $day }. You can publish now; their pictures show up when they add them.
ach-add-person = Add a person
ach-person-hint = Name, username, student ID, email or phone. Someone from another university: type the name
ach-add-name = Add { $name }
ach-add-name-who = The name alone, without an account
ach-did = What they did
ach-team-of = { $n } people
ach-project-files = The project and files
ach-project-name = Project name
ach-github = GitHub link
ach-add-files = Add files
ach-who-sees = Who sees it
ach-audience = Audience
ach-as-seen = As people see it
ach-delete = Delete this result
ach-delete-sure = Delete { $name }?
ach-delete-what = It leaves Achievements. Pictures from Media stay in their albums; what was uploaded for it is deleted.
ach-delete-yes = Delete
ach-deleted = { $name } deleted.
ach-not-deleted = It wasn’t deleted. Try again. Error { $code }
audit-what-result_written = Wrote the result { $name }
audit-what-result_published = Published the result { $name }
audit-what-result_changed = Changed the result { $name }
audit-what-result_deleted = Deleted the result { $name }
audit-kind-result_written = Result written
audit-kind-result_published = Result published
audit-kind-result_changed = Result changed
audit-kind-result_deleted = Result deleted

# Our members’ projects (P6.20, P6.21)
mwk-title = Our members’ projects
mwk-profile = Projects
mwk-not-loaded = This page didn’t load
mwk-one-not-loaded = This project didn’t load
mwk-none = Nothing here yet
mwk-gone = This project isn’t here
mwk-and-team = { $name } and team
mwk-bachelor = Bachelor project
mwk-master = Master’s project
mwk-club = Club project
mwk-personal = Personal project
mwk-hidden = Hidden. Only people who can edit see it.
mwk-add = Add
mwk-shown = Show { $name }
mwk-not-changed = The list wasn’t saved. Try again. Error { $code }
mwk-name = Title
mwk-no-title = Give the project a title
mwk-member = Member
mwk-choose-member = Choose who made it
mwk-person-hint = Name, username, student ID, email or phone
mwk-kind = Kind
mwk-kind-search = Search, or type another kind
mwk-year = Year
mwk-files = Files and links
mwk-none-added = None
mwk-add-file = Add a file or a link
mwk-cover = The one the list shows
mwk-delete = Delete this project
mwk-delete-sure = Delete this project?
mwk-delete-what = It leaves Our members’ projects. Pictures from Media stay in their albums; what was uploaded for it is deleted.
audit-what-work_added = Added the member’s project { $name }
audit-what-work_shown = Showed the member’s project { $name }
audit-what-work_hidden = Hid the member’s project { $name }
audit-what-work_changed = Changed the member’s project { $name }
audit-what-work_deleted = Deleted the member’s project { $name }
audit-kind-work_added = Member’s project added
audit-kind-work_shown = Member’s project shown
audit-kind-work_hidden = Member’s project hidden
audit-kind-work_changed = Member’s project changed
audit-kind-work_deleted = Member’s project deleted

# Members (P6.22)
mbr-title = Members
mbr-search = Name, team or skill
mbr-teams = Teams
mbr-a-to-z = A to Z
mbr-many-teams = { $n ->
    [one] 1 member
   *[other] { $n } members
} in { $teams ->
    [one] 1 team
   *[other] { $teams } teams
}
mbr-many = { $n ->
    [one] 1 member
   *[other] { $n } members
}
mbr-all = { $n ->
    [one] Open the team
   *[other] All { $n }
}
mbr-all-of = { $team }, all { $n }
mbr-team-n = { $team }, { $n }
mbr-know = { $n ->
    [one] 1 member knows { $skill }
   *[other] { $n } members know { $skill }
}
mbr-none = No member matches “{ $asked }”.
mbr-offline = You’re offline. This is the list from { $when }.
mbr-not-loaded = Members didn’t load
mbr-not-yours = This list is for the club’s members.
mbr-given = Workshops given
mbr-since = Member since
mbr-ticket = Open a ticket
mbr-profile = Full profile
mbr-only = Only the fields { $name } chose to show.
mbr-team-board = Board
mbr-team-media = Media
mbr-team-projects = Projects
mbr-team-logistics = Logistics
mbr-team-sponsoring = Sponsoring
mbr-team-external = External relations
mbr-team-learning = Learning
mbr-team-events = Events
titles-team = Team
titles-no-team = None
titles-team-search = Search, or type a new team
titles-add-team = Add the team { $team }

# News (P6.23)
news-title = News
news-none = Nothing posted yet.
news-not-loaded = News didn’t load
news-offline = You’re offline. These are the posts from { $day }.
news-older = Older
news-write = Write a post
news-new = New post
news-edit = Edit the post
news-delete = Delete
news-picture = Picture on top
news-picture-change = Change or remove
news-picture-add = Add a picture on top
news-picture-not-sent = The picture wasn’t added. Try again. Error { $code }
news-see = Who sees it
news-see-all = Everyone, also on wameedh.tech
news-see-members = Members only
news-post = Post
news-post-again = Post again
news-posted-all = Posted. It’s on top of News and on wameedh.tech.
news-posted = Posted. It’s on top of News.
news-not-posted-server = Not posted: the club’s server didn’t answer. Your text is kept; try again. Error { $code }
news-not-posted = Not posted. Your text is kept; try again. Error { $code }
audit-what-news_posted = Posted { $name } in News
audit-what-news_changed = Changed the post { $name }
audit-what-news_deleted = Deleted the post { $name }
audit-kind-news_posted = News posted
audit-kind-news_changed = News changed
audit-kind-news_deleted = News deleted

# The club's calendar (P6.24)
cal-title = Calendar
cal-everything = Everything
cal-mine = Mine
cal-pdf = PDF
cal-today = Today, { $day }
cal-from-to = { $from } to { $to }
cal-until = { $name } until { $day }
cal-session = { $name }, session { $n }
cal-you-in = You’re in it
cal-you-give = You give it
cal-you-invited = You’re invited
cal-your-task = Your task
cal-university = University
cal-paused = The club pauses workshops
cal-may-move = The dates may still move
cal-none = Nothing in the next weeks.
cal-none-mine = Nothing of yours in the next weeks.
cal-not-loaded = The calendar didn’t load
cal-meeting-not-loaded = The meeting didn’t load
cal-offline = You’re offline. This is the calendar from { $when }.
cal-open-workshop = Open the workshop
cal-open-meeting = Open the meeting
cal-open-task = Open the task
cal-col-day = Day
cal-col-time = Time
cal-col-what = What
cal-col-where = Where, and who
cal-count = { $n ->
    [one] 1 date
   *[other] { $n } dates
}
