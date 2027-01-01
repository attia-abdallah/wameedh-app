# What a note says, French: read in Inbox (P2.14) and sent to a phone or browser (P2.15).
# The app adds these to its own texts.

## Notes
inbox-says = { $name } : { $what }
inbox-title = Ton nouveau titre : { $titles }
inbox-title-in = Ton nouveau titre dans { $workshop } : { $titles }
inbox-powers = Tu as de nouveaux pouvoirs
inbox-powers-in = Tu as de nouveaux pouvoirs dans { $workshop }
inbox-powers-body = Ce qu’ils ouvrent est sous Gérer.
inbox-stars = { $n ->
    [one] Tu as reçu une étoile
   *[other] Tu as reçu { $n } étoiles
}
inbox-stars-body = Tout le monde les voit sur ton profil public.
badge-came = Venu à un atelier
badge-regular = Habitué
badge-certified = Certifié
badge-helping = Coup de main
inbox-badge = Nouveau badge : { $badge }
badge-why-check_in = { $n ->
    [one] Ton premier pointage.
   *[other] { $n } pointages.
}
badge-why-check_in-year = { $n ->
    [one] Un pointage cette année.
   *[other] { $n } pointages cette année.
}
badge-why-certificate = { $n ->
    [one] Ton premier certificat.
   *[other] { $n } certificats.
}
badge-why-certificate-year = { $n ->
    [one] Un certificat cette année.
   *[other] { $n } certificats cette année.
}
badge-why-helped = { $n ->
    [one] Tu as aidé à un atelier.
   *[other] Tu as aidé à { $n } ateliers.
}
badge-why-helped-year = { $n ->
    [one] Tu as aidé à un atelier cette année.
   *[other] Tu as aidé à { $n } ateliers cette année.
}
badge-why-ticket = { $n ->
    [one] Ton premier ticket terminé.
   *[other] { $n } tickets terminés.
}
badge-why-ticket-year = { $n ->
    [one] Un ticket terminé cette année.
   *[other] { $n } tickets terminés cette année.
}
badge-why-handed_in = { $n ->
    [one] Ta première tâche rendue.
   *[other] { $n } tâches rendues.
}
badge-why-handed_in-year = { $n ->
    [one] Une tâche rendue cette année.
   *[other] { $n } tâches rendues cette année.
}
inbox-ticket = Ton ticket pour { $workshop }
inbox-certificate = Ton certificat pour { $workshop } est prêt
inbox-certificate-body = Ouvre-le, télécharge le PDF ou partage le lien qui le vérifie.
inbox-certificate-again = Ton certificat pour { $workshop } a été mis à jour
inbox-certificate-again-body = Télécharge-le à nouveau pour avoir la nouvelle version.
inbox-certificate-withdrawn = Ton certificat pour { $workshop } a été retiré
inbox-certificate-withdrawn-body = Il n’est plus valide. Des questions : wameedh.sc@gmail.com
inbox-handover = Passation { $year }
inbox-handover-on = Passation le { $day }
inbox-handover-body = Les titres et leurs pouvoirs passent aux nouvelles personnes ce jour-là.
inbox-handover-cancelled = La passation est annulée
inbox-handover-cancelled-body = Chacun garde ses titres pour l’instant.
inbox-handover-done = Le bureau { $year } a commencé
inbox-handover-done-body = Les titres et leurs pouvoirs sont aux nouvelles personnes.
inbox-unknown = Cette version ne peut pas afficher cette note
inbox-unknown-body = Mets l’application à jour pour la lire.
inbox-reminder = Rappel : { $what }
inbox-seat-freed = Ta place dans { $workshop } a été libérée
inbox-session-gone = Annulée : { $what }
inbox-session-was = Elle était prévue le { $when }
inbox-group-moved = { $workshop } : tu es maintenant dans { $group }
inbox-group-room = Salle : { $room }
inbox-group-none = { $workshop } : plus de groupes
inbox-group-none-body = Viens aux horaires de la page de l’atelier.
inbox-task-n = Tâche { $n }. { $title }
inbox-task-new = Nouvelle tâche : { $task }
inbox-task-due = À rendre { $when }
inbox-task-reopened = Rouverte pour toi : { $task }
inbox-task-until = Jusqu’à { $when }
inbox-task-done = Validée : { $task }
inbox-team-job = Le travail de ton équipe : { $title }
inbox-tkt-new = { $name } t’a ouvert un ticket
inbox-tkt-reply = { $name } a répondu sur { $title }
inbox-tkt-took = { $name } s’occupe de { $title }
inbox-tkt-offer = { $name } propose son aide sur { $title }
inbox-tkt-done = { $title } est terminé
inbox-tkt-added = { $name } t’a ajouté à { $title }
inbox-tkt-app = Wameedh
inbox-mee-invited = { $name } t’invite à une réunion
inbox-mee-moved = { $title } a changé de date ou de lieu
inbox-mee-added = { $name } a ajouté quelque chose à { $title }
inbox-mee-cancelled = { $title } est annulée

## Titles
title-app-admin = Admin de l’app
title-president = Président
title-vice-president = Vice-président
title-secretary = Secrétaire
title-head-of-projects = Responsable des projets
title-project-head = Chef de projet
title-head-of-media = Responsable médias
title-media-team = Équipe médias
title-head-of-logistics = Responsable logistique
title-logistics = Logistique
title-external-relations = Relations extérieures
title-sponsoring = Sponsoring
title-events = Département événements
title-learning = Département formation
title-board-member = Membre du bureau
title-mentor = Mentor
title-teacher = Enseignant
title-chairman = Président du conseil
title-member = Membre

## Parts of a workshop, and a session's name
wm-missing-basics = L’essentiel manquant
wm-missing-artwork = Visuel manquant
wm-missing-audience = Public manquant
wm-missing-sessions = Séances manquantes
wm-missing-seats = Places manquantes
wm-missing-form = Formulaire de candidature manquant
wm-missing-content = Contenu des séances manquant
wm-missing-instructors = Formateurs manquants
tk-row = { $name }, séance { $n }

## The two answers to a reminder
rm-coming = Je serai là
rm-cant = Je ne peux pas venir

inbox-tagged = { $n ->
    [one] Tu es sur une photo
   *[other] Tu es sur { $n } photos
}
inbox-tagged-videos = { $n ->
    [one] Tu es dans une vidéo
   *[other] Tu es dans { $n } vidéos
}
inbox-tagged-both = Tu es sur { $n } photos et vidéos
inbox-recap = Ton année à Wameedh est prête
inbox-recap-body = { $years }, sur une seule piste.

## Projects (P6.06 to P6.08)
inbox-prj-asked = { $name } demande à rejoindre { $project }
inbox-prj-asked-n = { $n ->
    [one] Une personne demande à rejoindre { $project }
   *[other] { $n } personnes demandent à rejoindre { $project }
}
inbox-prj-accepted = Tu es dans { $project }
inbox-prj-refused = Pas cette fois pour { $project }
inbox-prj-mentor = Tu es mentor de { $project }
inbox-prj-mentor-body = Son équipe, ses tâches et ses demandes sont à toi.
inbox-prj-gone = { $project } a été supprimé

## The project space (P6.19)
inbox-prj-task = Nouvelle tâche : { $task }
inbox-prj-due = D’ici le { $when }
inbox-prj-handed = { $name } a rendu { $task }
inbox-prj-validated = { $task } : c’est validé
inbox-prj-reopened = { $task } est rouvert
inbox-prj-left = { $name } a quitté { $project }
inbox-prj-off = Tu n’es plus dans l’équipe de { $project }
inbox-prj-added = Tu es dans { $project }
