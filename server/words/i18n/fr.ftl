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
