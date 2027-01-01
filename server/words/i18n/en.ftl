# What a note says, English: read in Inbox (P2.14) and sent to a phone or browser (P2.15).
# The app adds these to its own texts.

## Notes
inbox-says = { $name }: { $what }
inbox-title = You’re now { $titles }
inbox-title-in = You’re now { $titles } in { $workshop }
inbox-powers = You have new powers
inbox-powers-in = You have new powers in { $workshop }
inbox-powers-body = What they open is under Manage.
inbox-stars = { $n ->
    [one] You got a star
   *[other] You got { $n } stars
}
inbox-stars-body = Everyone sees them on your public profile.
badge-came = Came to a workshop
badge-regular = Regular
badge-certified = Certified
badge-helping = Helping hand
inbox-badge = New badge: { $badge }
badge-why-check_in = { $n ->
    [one] Your first check-in.
   *[other] { $n } check-ins.
}
badge-why-check_in-year = { $n ->
    [one] A check-in this year.
   *[other] { $n } check-ins this year.
}
badge-why-certificate = { $n ->
    [one] Your first certificate.
   *[other] { $n } certificates.
}
badge-why-certificate-year = { $n ->
    [one] A certificate this year.
   *[other] { $n } certificates this year.
}
badge-why-helped = { $n ->
    [one] You helped at a workshop.
   *[other] You helped at { $n } workshops.
}
badge-why-helped-year = { $n ->
    [one] You helped at a workshop this year.
   *[other] You helped at { $n } workshops this year.
}
badge-why-ticket = { $n ->
    [one] Your first ticket done.
   *[other] { $n } tickets done.
}
badge-why-ticket-year = { $n ->
    [one] A ticket done this year.
   *[other] { $n } tickets done this year.
}
badge-why-handed_in = { $n ->
    [one] Your first task handed in.
   *[other] { $n } tasks handed in.
}
badge-why-handed_in-year = { $n ->
    [one] A task handed in this year.
   *[other] { $n } tasks handed in this year.
}
inbox-ticket = Your ticket for { $workshop }
inbox-certificate = Your certificate for { $workshop } is ready
inbox-certificate-body = Open it, download the PDF, or share the link that checks it.
inbox-certificate-again = Your certificate for { $workshop } was updated
inbox-certificate-again-body = Download it again for the new version.
inbox-certificate-withdrawn = Your certificate for { $workshop } was withdrawn
inbox-certificate-withdrawn-body = It is no longer valid. Questions: wameedh.sc@gmail.com
inbox-handover = Handover { $year }
inbox-handover-on = Handover on { $day }
inbox-handover-body = Titles and their powers move to the new people that day.
inbox-handover-cancelled = The handover is cancelled
inbox-handover-cancelled-body = Everyone keeps their titles for now.
inbox-handover-done = The { $year } board has started
inbox-handover-done-body = Titles and their powers are with the new people.
inbox-unknown = A note this version can’t show
inbox-unknown-body = Update the app to read it.
inbox-reminder = Reminder: { $what }
inbox-seat-freed = Your seat in { $workshop } was freed
inbox-session-gone = Cancelled: { $what }
inbox-session-was = It was on { $when }
inbox-group-moved = { $workshop }: you’re now in { $group }
inbox-group-room = Room: { $room }
inbox-group-none = { $workshop }: no more groups
inbox-group-none-body = Come at the times on the workshop’s page.
inbox-task-n = Task { $n }. { $title }
inbox-task-new = New task: { $task }
inbox-task-due = Due { $when }
inbox-task-reopened = Reopened for you: { $task }
inbox-task-until = Until { $when }
inbox-task-done = Done: { $task }
inbox-team-job = Your team’s job: { $title }
inbox-tkt-new = { $name } opened a ticket for you
inbox-tkt-reply = { $name } replied on { $title }
inbox-tkt-took = { $name } took { $title }
inbox-tkt-offer = { $name } offers to help on { $title }
inbox-tkt-done = { $title } is done
inbox-tkt-added = { $name } added you to { $title }
inbox-tkt-app = Wameedh
inbox-mee-invited = { $name } invited you to a meeting
inbox-mee-moved = { $title } was moved
inbox-mee-added = { $name } added to { $title }
inbox-mee-cancelled = { $title } is cancelled

## Titles
title-app-admin = App admin
title-president = President
title-vice-president = Vice president
title-secretary = Secretary
title-head-of-projects = Head of projects
title-project-head = Project head
title-head-of-media = Head of media
title-media-team = Media team
title-head-of-logistics = Head of logistics
title-logistics = Logistics
title-external-relations = External relations
title-sponsoring = Sponsoring
title-events = Events department
title-learning = Learning department
title-board-member = Board member
title-mentor = Mentor
title-teacher = Teacher
title-chairman = Chairman
title-member = Member

## Parts of a workshop, and a session's name
wm-missing-basics = Basics missing
wm-missing-artwork = Artwork missing
wm-missing-audience = Audience missing
wm-missing-sessions = Sessions missing
wm-missing-seats = Seats missing
wm-missing-form = Application form missing
wm-missing-content = Session content missing
wm-missing-instructors = Instructors missing
tk-row = { $name }, session { $n }

## The two answers to a reminder
rm-coming = I’ll be there
rm-cant = I can’t come

inbox-tagged = { $n ->
    [one] You’re in a picture
   *[other] You’re in { $n } pictures
}
inbox-tagged-videos = { $n ->
    [one] You’re in a video
   *[other] You’re in { $n } videos
}
inbox-tagged-both = You’re in { $n } pictures and videos
inbox-recap = Your year at Wameedh is ready
inbox-recap-body = { $years }, on one trace.

## Projects (P6.06 to P6.08)
inbox-prj-asked = { $name } asks to join { $project }
inbox-prj-asked-n = { $n ->
    [one] One person asks to join { $project }
   *[other] { $n } people ask to join { $project }
}
inbox-prj-accepted = You’re on { $project }
inbox-prj-refused = Not this time for { $project }
inbox-prj-mentor = You mentor { $project }
inbox-prj-mentor-body = Its team, its tasks and its requests are yours.
inbox-prj-gone = { $project } was deleted

## The project space (P6.19)
inbox-prj-task = New task: { $task }
inbox-prj-due = By { $when }
inbox-prj-handed = { $name } handed in { $task }
inbox-prj-validated = { $task } is validated
inbox-prj-reopened = { $task } is open again
inbox-prj-left = { $name } left { $project }
inbox-prj-off = You’re off the team of { $project }
inbox-prj-added = You’re on { $project }
