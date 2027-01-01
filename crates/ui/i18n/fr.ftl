# Interface text, French. Same ids as en.ftl.

app-name = Wameedh

## P0.02 First opening
first-title = Des ateliers, des projets et les gens qui les font, à l’IGEE.
first-body = Parcours l’app sans compte. Il n’en faut un que pour t’inscrire à quelque chose.
first-language = Langue
first-agree = J’accepte les{" "}
first-terms = conditions générales
first-continue = Continuer

## P0.03 404
not-found-title = Cette page a une soudure froide
not-found-body = Cette page n’existe pas.
## Shared
error-word = Erreur
go-back = Revenir

## P0.04 Phone shell
tab-workshops = Ateliers
tab-projects = Projets
tab-club = Club
tab-manage = Gérer
tab-me = Moi
inbox = Boîte de réception
search = Rechercher
offline-line = Hors ligne. Tes tickets s’ouvrent quand même.
## Section headers
this-week = Cette semaine
see-all = Tout voir

## P0.05 PC shell
home = Accueil
jump = Rechercher
settings = Paramètres
tool-people = Personnes
tool-workshops = Gestion des ateliers
tool-checkin = Pointage
tool-media = Médias
tool-certificates = Certificats
tool-logistics = Logistique
tool-tickets = Tickets
tool-contacts = Contacts
tool-papers = Secrétariat
tool-timetables = Emplois du temps
tool-audit = Journal d’audit
offline-pc = Tu es hors ligne. Tes tickets et les ateliers déjà ouverts restent visibles
offline-web = Tu es hors ligne. Cette page montre ce qui était déjà chargé ; elle se met à jour à ton retour
homescreen-title = Recevoir les rappels sur cet iPhone
homescreen-body = Safari n’envoie de notifications qu’aux apps de l’écran d’accueil. Touche Partager, puis Sur l’écran d’accueil, puis ouvre Wameedh depuis là.
pick-workshop = Choisis un atelier pour l’afficher ici
search-workshops = Rechercher un atelier
clear-search = Effacer
sidebar-collapse = Réduire la barre latérale
sidebar-open = Ouvrir la barre latérale
palette-placeholder = Tape un atelier, une personne, une salle ou une action
palette-recent = Récents
palette-actions = Actions
palette-offline = Tu es hors ligne. Seuls les pages et ateliers enregistrés sur ce PC s’affichent
palette-none = Rien ne correspond à « { $query } »
palette-none-hint = Essaie un nom d’atelier, une personne ou une salle.
palette-did-you-mean = Tu voulais dire { $suggestion } ?

# P0.10 Log in
login-title = Se connecter
login-sub = Utilise ton nom d’utilisateur, ton e-mail ou ton numéro de téléphone.
login-ident = Nom d’utilisateur, e-mail ou téléphone
login-password = Mot de passe
login-forgot = Mot de passe oublié ?
login-no-account = Pas encore de compte ?
login-create = En créer un
login-wrong = Ce mot de passe ne correspond pas à ce compte. Réessaie, ou réinitialise-le plus bas.
login-wrong-field = Mot de passe erroné, essai { $n } sur { $max }
login-unknown = Aucun compte n’utilise cet identifiant. Vérifie-le, ou crée un compte
login-locked = Trop de mots de passe erronés. Attends 15 minutes, ou réinitialise ton mot de passe. Erreur A-429
login-offline = Tu es hors ligne

# P0.11 Create an account
signup-title = Créer un compte
signup-sub = Trois choses maintenant. Le reste vient après, seulement ce dont le club a besoin.
signup-name = Nom complet
signup-name-hint = Comme sur ta carte d’étudiant, pour que les certificats soient justes
signup-email = E-mail
signup-email-hint = Nous y envoyons un code
signup-password = Mot de passe
signup-password-hint = Au moins 8 caractères
signup-taken = Un compte utilise déjà cet e-mail. Connecte-toi plutôt, ou réinitialise le mot de passe.
signup-offline = Tu es hors ligne. Connecte-toi à Internet pour continuer
signup-note = Un compte garde tes tickets et tes certificats. Il ne fait pas de toi un membre et ne t’engage à rien.
signup-button = Créer le compte
signup-have-one = Déjà un compte ?

# P0.17 Me (visitor and account, not a member)
me-visitor-lead = Connecte-toi pour voir tes tickets, tes certificats et ta carte de membre.
me-about = À propos de Wameedh
me-yours = À toi
me-tickets = Mes tickets
me-certificates = Certificats
me-none-yet = Aucun pour l’instant
me-account = Compte
me-edit-profile = Modifier le profil
me-level-group = { $level }, groupe { $group }
me-group = Groupe { $group }
me-left = { $n ->
    [one] Il reste 1 question dans ton profil.
   *[other] Il reste { $n } questions dans ton profil.
} Certains ateliers en ont besoin pour candidater.
me-finish = Terminer
me-offline = Tu es hors ligne. Ta carte de membre et tes tickets s’ouvrent quand même
me-error-title = Tes tickets et certificats ne se sont pas chargés
me-error-body = Le serveur a répondu par une erreur. Réessaie dans un instant. Erreur { $code }
me-retry = Réessayer

# P0.12 Verify your email
verify-title = Regarde tes e-mails
verify-sub = Nous avons envoyé un code à 6 chiffres à { $email }.
verify-code = Code à 6 chiffres
verify-hint = Il est valable 10 minutes. Regarde dans les spams s’il n’y est pas.
verify-wrong = Ce code ne correspond pas. Regarde le dernier e-mail.
verify-expired = Ce code a expiré après 10 minutes. Demande-en un nouveau.
verify-many = Trop de codes erronés. Demande un nouveau code pour réessayer. Erreur A-429
verify-resent = Un nouveau code arrive dans ta boîte. L’ancien ne marche plus
verify-send-new = Envoyer un nouveau code
verify-send-in = Renvoyer dans { $time }
verify-change = Changer d’e-mail
verify-button = Vérifier

## P0.13 Complète ton profil (Figma 30:2578)
profile-later = Plus tard
profile-cancel = Annuler
profile-title = Complète ton profil
profile-sub = Les réponses avec un cadenas ouvert ne peuvent plus être modifiées une fois enregistrées.
profile-apply-title = Quelques réponses avant de candidater
profile-apply-sub = { $workshop } en a besoin. Les réponses avec un cadenas ouvert ne peuvent plus être modifiées une fois enregistrées.
profile-progress = { $done } réponses sur { $total }
profile-photo = Photo
profile-photo-add = Ajouter une photo
profile-photo-change = Changer
profile-username-hint = Les autres te trouvent avec { $name }
profile-taken = Déjà pris. Essaie { $a } ou { $b }
profile-taken-one = Déjà pris. Essaie { $a }
profile-taken-phone = Un autre compte utilise ce numéro.
profile-username-format = 3 à 30 lettres, chiffres, points ou tirets bas.
profile-phone-format = Écris-le comme 0550 41 27 93.
profile-yes = Oui
profile-no = Non
profile-needs-look = { $n ->
    [one] 1 réponse est à revoir avant d’enregistrer.
   *[other] { $n } réponses sont à revoir avant d’enregistrer.
}
profile-not-saved = Tes réponses n’ont pas été enregistrées. Elles sont toujours là. Réessaie. Erreur D-500
profile-offline = Tu es hors ligne. Tes réponses restent ici et s’enregistrent à ton retour
profile-photo-big = { $name } fait { $size } Mo. La limite est de 5 Mo. Erreur F-413
profile-photo-type = { $name } ne peut pas être utilisé. JPG ou PNG seulement. Erreur F-415
profile-photo-failed = { $name } n’a pas été envoyée. Réessaie. Erreur { $code }
profile-mistake = Une erreur ? Écris à wameedh.sc@gmail.com
profile-save = Enregistrer
profile-apply-save = Enregistrer et continuer la candidature

## P0.14 Mot de passe oublié
reset-title = Réinitialiser ton mot de passe
reset-sub = Ton nom d’utilisateur, ton e-mail ou ton téléphone. Nous envoyons un code à l’e-mail du compte.
reset-unknown = Aucun compte n’utilise cet identifiant. Vérifie l’orthographe, ou crée un compte.
reset-offline = Tu es hors ligne. Connecte-toi à Internet pour réinitialiser ton mot de passe
reset-send = Envoyer le code
reset-hint = Il est valable 10 minutes.
reset-continue = Continuer
reset-new-title = Nouveau mot de passe
reset-new-sub = Au moins 8 caractères. Les autres appareils sont déconnectés.
reset-new-label = Nouveau mot de passe
reset-save = Enregistrer et se connecter

## P0.15 Sign-in-needed sheet: one title per action that needs an account
signin-apply = Se connecter pour candidater

# P0.19 Modifier le profil
edit-title = Modifier le profil
edit-name = Nom complet
edit-email = E-mail
edit-email-hint = Le changer envoie un code au nouvel e-mail
edit-phone-hint = Pas public. Seuls les admins du club voient ton numéro, pour te joindre au sujet des ateliers.
edit-contact = Contact
edit-public = Public
edit-on-profile = Sur ton profil
edit-admins-only = Seuls les admins le voient
contact-phone = Téléphone
contact-email = E-mail
contact-linkedin = LinkedIn
contact-instagram = Instagram
contact-telegram = Telegram
contact-github = GitHub
edit-add = Ajouter
edit-link = Lier
edit-locked = Verrouillé. Demande à un admin de le changer.
edit-from-club = Du club
edit-change = Changer
edit-club-ask = Demande à un admin de les changer.
edit-club-ask-others = Demande à un admin de changer les autres.
edit-club-failed = Ta modification n’a pas été enregistrée. Réessaie. Erreur { $code }
edit-save = Enregistrer
edit-saved = Enregistré
edit-not-saved = Tes modifications n’ont pas été enregistrées. Rien n’est perdu sur cet écran. Réessaie. Erreur D-500
edit-offline = Tu es hors ligne. Tes modifications restent ici et s’enregistrent à ton retour
edit-github-linked = GitHub lié.
edit-github-linked-repo = GitHub lié. Tu es dans le dépôt { $repo }
edit-github-refused = GitHub n’a pas lié ton compte. Réessaie. Erreur { $code }
edit-add-title = Ajouter { $what }
edit-change-title = Changer { $what }
edit-instagram-label = Lien ou nom d’utilisateur Instagram
edit-linkedin-label = Lien LinkedIn
edit-linkedin-bad = Colle le lien de ton profil, par exemple linkedin.com/in/ton-nom
edit-instagram-bad = Tape ton nom d’utilisateur, par exemple @ton.nom
edit-cancel = Annuler

## P0.20 Settings
settings-display = Affichage
settings-language = Langue
settings-theme = Thème
settings-night = Nuit
settings-frostlight = Givre
settings-notifications = Notifications
settings-applied = Ateliers où tu as candidaté
settings-new = Nouveaux ateliers pour toi
settings-news = Actualités du club
settings-not-saved = Ce n’est pas enregistré. Réessaie. Erreur { $code }
settings-link = Lier ton compte
settings-discord-join = Rejoindre le serveur du club
lg-why = Lie GitHub pour être ajouté tout seul au dépôt de ton projet.
lg-link = Lier GitHub
lg-link-another = Lier un autre compte
lg-try-again = Réessayer
lg-waiting = GitHub s’est ouvert dans ton navigateur. Reviens ici une fois que tu as accepté.
lg-used = Ce compte GitHub est lié à un autre compte Wameedh. Délie-le là-bas, ou demande à un admin. Erreur G-409
lg-cancelled = La liaison s’est arrêtée dans GitHub. Rien n’a changé.
lg-failed = GitHub n’a pas répondu. Réessaie dans une minute. Erreur { $code }
lg-not-unlinked = GitHub est encore lié. Réessaie. Erreur { $code }
lg-error = Ton compte GitHub ne s’est pas chargé
lg-offline = Tu es hors ligne. La liaison attend la connexion
lg-account = Compte
lg-linked = Lié
lg-unlink = Délier
lg-unlink-title = Délier GitHub ?
lg-unlink-body = Tu restes dans les dépôts où tu es. Les nouveaux projets ne t’ajouteront pas tant que tu ne l’as pas lié à nouveau.
settings-the-app = L’application
settings-about = À propos
settings-privacy = Questions de confidentialité
settings-terms = Conditions générales
settings-app = À propos de l’app
settings-version = Version { $v }
settings-log-out = Se déconnecter
settings-offline = Tu es hors ligne. Le thème et la langue changent tout de suite ; le reste s’enregistre à ton retour
settings-logged-out = Tu es déconnecté.
settings-undo = Annuler
settings-delete = Supprimer le compte

## P0.21 Delete account
delete-title = Supprimer ton compte
delete-cant-undo = C’est irréversible.
delete-removed = Supprimé
delete-removed-profile = Ta connexion, et ton profil pour les autres membres
delete-kept = Conservé
delete-kept-work = Ce que tu as fait et envoyé, et tes certificats
delete-confirm-username = Tape ton nom d’utilisateur pour confirmer
delete-confirm-email = Tape ton e-mail pour confirmer
delete-send-code = M’envoyer un code
delete-code-sent = Envoyé à { $email }. Il marche 10 minutes.
delete-expired = Ce code a expiré après 10 minutes. Reviens en arrière pour en recevoir un nouveau.
delete-many = Trop de codes faux. Reviens en arrière pour en recevoir un nouveau. Erreur A-429
delete-keep = Garder mon compte
delete-for-good = Supprimer définitivement
delete-error = Ton compte n’a pas été supprimé. Rien n’a changé. Réessaie, ou écris à wameedh.sc@gmail.com. Erreur { $code }
delete-done-title = Ton compte est supprimé
delete-done-body = Une copie part à ton e-mail. Tu peux créer un nouveau compte à tout moment.
delete-done-body-no-email = Tu peux créer un nouveau compte à tout moment.
delete-close = Fermer l’app

## P0.22 Session ended or suspended
standing-suspended-title = Tes candidatures sont suspendues
standing-since-until = Depuis le { $since }, jusqu’au { $until }.
standing-since = Depuis le { $since }.
standing-from = De { $name }, { $title } : « { $message } »
standing-from-untitled = De { $name } : « { $message } »
standing-questions = Questions : wameedh.sc@gmail.com
standing-understood = Compris
standing-ended-title = Tu as été déconnecté
standing-ended-body = Ton mot de passe a changé sur un autre appareil. Reconnecte-toi pour continuer.
standing-log-in = Se connecter
standing-closed-title = Ce compte est fermé
standing-closed-who = { $who }, fermé le { $on }.
standing-closed-other = Un autre compte a ton matricule : connecte-toi plutôt avec celui-là.
standing-closed-button = Se connecter avec un autre compte

# The server failed above a form (P0.10 to P0.14, 12 Dec).
server-error = Le serveur a répondu par une erreur. Réessaie dans un instant. Erreur { $code }
signup-not-sent = Le code n’a pas pu être envoyé à ton e-mail, donc le compte n’a pas été créé. Réessaie dans un instant. Erreur N-500
reset-not-sent = Le code n’a pas pu être envoyé à ton e-mail. Réessaie dans un instant. Erreur N-500

# P0.30 Personnes
people-search = Nom ou nom d’utilisateur
choice-all = Tout
search-clear = Effacer
people-export = Exporter
people-give-title = Donner un titre
people-filter-title = Titre
people-filter-level = Niveau
people-filter-group = Groupe
people-filter-inactive = Inactifs
people-filter-same = Même matricule
people-inactive-only = Inactifs seulement
people-inactive-hide = Actifs seulement
people-same-only = Seulement les comptes qui en partagent un
people-col-name = Nom
people-col-username = Nom d’utilisateur
people-col-title = Titre
people-col-level = Niveau
people-col-since = Depuis
people-col-email = E-mail
people-col-phone = Téléphone
people-col-student-id = Matricule
people-count = { $shown } personnes sur { $total }.
people-count-limited = { $shown } personnes sur { $total }. Chercher par e-mail, téléphone ou matricule demande le pouvoir personnes (voir).
people-level-group = { $level }, groupe { $group }
people-member-since = Membre depuis { $since }
people-account-since = Compte depuis le { $since }
people-same-caption = Même matricule, { $id }. { $n } comptes
people-same-caption-short = Même matricule. { $n } comptes
people-same-message = Un autre compte a le même matricule : { $who }, depuis { $since }.
people-same-message-member = Un autre compte a le même matricule : { $who }, membre depuis { $since }.
people-open = Ouvrir
people-open-other = Ouvrir { $who }
people-close-account = Fermer ce compte
people-nothing = Aucun titre, aucune candidature, aucun ticket.
people-links = Titres et pouvoirs
people-titles = Titres
people-powers = Pouvoirs
people-title-since = Depuis le { $since }, tout le club
people-title-since-event = Depuis le { $since }, un seul atelier
people-title-since-place = Depuis le { $since }, { $place } seulement
people-power-view = Voir
people-power-edit = Modifier
people-power-view-edit = Voir et modifier
people-power-club = { $what }, tout le club
people-power-event = { $what }, un seul atelier
people-power-place = { $what }, { $place } seulement
people-no-match = Personne ne correspond à « { $q } »
people-no-match-body = Essaie un nom, un nom d’utilisateur ou un matricule.
people-no-match-body-limited = Essaie un nom ou un nom d’utilisateur.
people-error = Les personnes ne se sont pas chargées
people-blocked = Personnes n’est pas pour toi
people-blocked-body = Demande à l’admin de l’app si tu en as besoin. Erreur A-403
people-offline = Tu es hors ligne. Cette liste date de { $time } aujourd’hui. Les modifications attendent ton retour


## P0.31 Person
person-tab-person = Personne
person-tab-titles = Titres
person-tab-powers = Pouvoirs
person-tab-points = Points et étoiles
person-tab-attendance = Présence
person-tab-log = Journal
person-give-star = Donner des étoiles
person-notify = Envoyer une notification
person-suspend = Suspendre
person-answers = Réponses du profil
person-admin-fields = Rempli par les admins
person-add-field = Ajouter un champ
person-notes = Notes internes
person-add-note = Ajouter une note
person-note-by = { $who }, { $day }
person-contact = Contact
person-public = Public
person-q-username = Nom d’utilisateur
person-q-phone = Téléphone
person-q-student-id = Matricule
person-q-igee-student = À l’IGEE
person-q-level-group = Niveau et groupe
person-q-heard-from = A connu l’app par
person-q-knew-wameedh = { $gender ->
    [female] Ce qu’elle savait de Wameedh
   *[other] Ce qu’il savait de Wameedh
}
person-locked-unlock = Verrouillée. Déverrouiller
person-no-titles = Aucun titre.
person-card-failed = Les titres et pouvoirs n’ont pas chargé. Erreur D-500
person-where-club = Tout le club
person-where-event = Un atelier
person-give-powers = Donner des pouvoirs
person-col-power = Pouvoir
person-col-where = Où
person-error = Le profil de { $name } n’a pas chargé
person-error-body = Le serveur a répondu par une erreur. Réessaie dans un instant. Erreur { $code }

## P1.10 Manage (phone)
tool-people-line = Comptes, titres et pouvoirs
tool-workshops-line = Créer, modifier, publier
tool-checkin-line = Scanner les tickets
tool-media-line = Photos et vidéos
tool-certificates-line = Confirmer, modèles, avis
tool-logistics-line = Stock et prêts
tool-tickets-line = Les tickets ouverts du club
tool-contacts-line = Entreprises, clubs, institutions
tool-papers-line = En attente, acceptés, refusés
tool-timetables-line = Emplois du temps des groupes et l’année
tool-audit-line = Chaque changement, qui et quand
manage-your-tools = Tes outils

## P0.32 Give a title
give-title = Donner un titre
give-title-to = Donner un titre à { $name }
give-title-the = Donner à { $name } le titre { $title }
give-title-many = Donner { $n } titres à { $name }
give-title-done-one = { $first } a le titre { $title }
give-title-done-many = { $first } a { $n } nouveaux titres
give-steps = Étapes
give-step-person = Personne
give-step-titles = Titres
give-step-powers = Pouvoirs
give-step-where = Où
give-step-review = Vérifier
give-who = Qui
give-who-helper = Cherche par nom ou nom d’utilisateur. L’email, le téléphone et le matricule demandent le pouvoir Personnes
give-titles-lead = { $first } a : { $titles }. Coche les titres à ajouter.
give-titles-lead-none = Coche les titres à ajouter.
title-line-media-team = Photos, tags, modèles de certificats
title-line-mentor = Encadre une équipe dans un atelier
title-line-teacher = Enseigne à un groupe
title-line-head-of-logistics = Inventaire et prêts
give-powers-lead = Les pouvoirs de { $title } arrivent cochés. Décoche ceux que { $first } ne doit pas avoir ; ce que tu ajoutes est pour { $first } seulement.
give-powers-lead-many = Les pouvoirs de ces titres arrivent cochés. Décoche ceux que { $first } ne doit pas avoir ; ce que tu ajoutes est pour { $first } seulement.
give-powers-lead-none = Coche les pouvoirs à donner à { $first }.
give-view-of = Voir : { $power }
give-edit-of = Modifier : { $power }
give-select-all = Tout sélectionner
give-clear-all = Tout désélectionner
give-where-lead = Où ces pouvoirs s’appliquent.
give-where-club = Tout le club
give-where-one = Un atelier ou un événement
give-place = Atelier ou événement
give-until = Jusqu’à
give-until-mandate = Fin du mandat { $years }
give-until-place = À la fin de { $name }
give-until-always = Sans fin
give-where-club-mandate = Tout le club, jusqu’à la fin du mandat { $years }
give-where-club-always = Tout le club, sans fin
give-where-place = { $name }, jusqu’à sa fin
give-where-place-always = { $name }, sans fin
give-view-edit = Voir et modifier
give-row-person = Personne
give-row-title = Titre
give-row-titles = Titres
give-row-where = Où
give-note = { $first } reçoit une note dans la boîte de réception. Si le titre est retiré, ses pouvoirs partent avec.
give-note-powers = { $first } reçoit une note dans la boîte de réception.
give-failed = { $n ->
    [0] Les pouvoirs n’ont pas été donnés
    [one] Le titre n’a pas été donné
   *[other] Les titres n’ont pas été donnés
}. Rien n’a changé pour { $first }. Réessaie. Erreur { $code }
give-done-banner = Donné à l’instant. { $gender ->
    [female] Elle a
    [male] Il a
   *[other] { $first } a
} reçu une note dans la boîte de réception
give-open-profile = Ouvrir le profil de { $first }
give-another = Donner un autre titre
give-cancel = Annuler
give-back = Retour
give-next = Suivant
give-the-title = Donner le titre
give-the-titles = Donner les titres
give-the-powers = Donner les pouvoirs

## P0.33 Powers list
powers-title = Pouvoirs
powers-lead = Chaque pouvoir a deux parties. Voir permet de consulter ; modifier permet de changer. Elles sont données séparément.
powers-can-edit = Peut modifier
powers-can-view = Peut voir
powers-per-event = Par événement
powers-guests-waiting = { $n ->
    [one] 1 invité en attente
   *[other] { $n } invités en attente
  }
powers-error = Les pouvoirs ne se sont pas chargés

## P0.34 Titles
titles-title = Titres
titles-new = Nouveau titre
titles-line-all = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}, tous les pouvoirs
titles-line-people = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}
titles-line-workshop = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}, par atelier
titles-name = Nom (anglais)
titles-name-fr = Nom (français)
titles-name-ar = Nom (arabe)
titles-name-needed = Écris au moins le nom en anglais
titles-on-board = Affiché dans le bureau
titles-powers-lead = Les pouvoirs qui viennent avec ce titre. Tous ceux qui l’ont les ont ; ils partent quand le titre est retiré.
titles-save = Enregistrer
titles-delete = Supprimer le titre
titles-saved = Enregistré. { $n ->
    [one] La personne qui a ce titre garde
   *[other] Les { $n } personnes qui ont ce titre gardent
} les pouvoirs qu’elles ont déjà
titles-saved-none = Enregistré.
titles-failed = Le titre n’a pas été enregistré. Tes modifications sont toujours là. Réessaie. Erreur { $code }
titles-delete-title = Supprimer le titre { $title } ?
titles-delete-body = { $n ->
    [one] 1 personne l’a
   *[other] { $n } personnes l’ont
}. Elles perdent le titre ; les pouvoirs qu’il leur donnait partent aussi, sauf ceux donnés un par un. Le journal garde qui l’avait.
titles-delete-body-none = Personne ne l’a. Le journal garde qu’il a existé.
titles-delete-confirm = Supprimer le titre
titles-error = Les titres ne se sont pas chargés

## P0.35 Right to grant powers
grant-title = Qui peut donner des titres et des pouvoirs
grant-lead = Par défaut, toi seul, l’administrateur de l’app, le peux. Les personnes ajoutées ici peuvent donner tout titre et pouvoir qu’elles ont elles-mêmes, jamais plus.
grant-col-person = Personne
grant-col-since = Depuis
grant-app-admin = { $name } (administrateur de l’app)
grant-always = Toujours
grant-take = Retirer
grant-add = Ajouter quelqu’un
grant-add-title = Permettre à quelqu’un de donner titres et pouvoirs
grant-add-body = Cette personne peut donner tout titre et pouvoir qu’elle a, jamais plus.
grant-who-helper = Cherche par nom ou nom d’utilisateur
grant-add-who = Ajouter { $name }
grant-take-title = Retirer à { $name } ?
grant-take-body = Les titres et pouvoirs { $gender ->
    [female] qu’elle a déjà donnés restent. Elle ne peut plus
    [male] qu’il a déjà donnés restent. Il ne peut plus
   *[other] déjà donnés restent. Plus moyen
} en donner de nouveaux.
grant-failed = Ça n’a pas été enregistré. Rien n’a changé. Réessaie. Erreur { $code }
grant-error = Cette liste ne s’est pas chargée

## P0.36 Suspend or ban
suspend-title = Suspendre { $name }
suspend-ban-title = Bannir { $name }
suspend-kind = Suspendre ou bannir
suspend-until-date = Suspendre jusqu’à une date
suspend-ban = Bannir
suspend-do = Suspendre
suspend-until = Jusqu’au
suspend-reason = Raison, montrée { $gender ->
    [female] à elle
    [male] à lui
   *[other] à la personne
}
suspend-reason-needed = Écris la raison
suspend-happens = Ce qui se passe
suspend-happens-logout = { $gender ->
    [female] Elle est déconnectée
    [male] Il est déconnecté
   *[other] La personne est déconnectée
} sur tous ses appareils
suspend-happens-chats = Retiré du groupe Telegram et du serveur Discord
suspend-happens-applications = { $gender ->
    [female] Ses
    [male] Ses
   *[other] Ses
} candidatures sont retirées ; certificats et historique restent
suspend-failed = La suspension n’est pas passée. Rien n’a changé. Réessaie. Erreur { $code }
suspend-ban-failed = Le bannissement n’est pas passé. Rien n’a changé. Réessaie. Erreur { $code }
suspend-done = { $first } est suspendu·e jusqu’au { $until }. { $gender ->
    [female] Elle a été déconnectée
    [male] Il a été déconnecté
   *[other] La personne a été déconnectée
}
suspend-done-chats = { $first } est suspendu·e jusqu’au { $until }. { $gender ->
    [female] Elle a été déconnectée
    [male] Il a été déconnecté
   *[other] La personne a été déconnectée
} et retirée de Telegram et Discord
suspend-banned = { $first } est banni·e. { $gender ->
    [female] Elle a été déconnectée et ne peut plus se connecter
    [male] Il a été déconnecté et ne peut plus se connecter
   *[other] La personne a été déconnectée et ne peut plus se connecter
}
suspend-banned-chats = { $first } est banni·e. { $gender ->
    [female] Elle a été déconnectée
    [male] Il a été déconnecté
   *[other] La personne a été déconnectée
} et retirée de Telegram et Discord
suspend-end = Lever la suspension maintenant
suspend-end-ban = Lever le bannissement maintenant

## P0.31b Close the account
close-title = Fermer { $who } ?
close-closed-title = { $who } est fermé
close-body = { $first } ne peut plus se connecter à ce compte. Son historique reste. Tu peux le rouvrir plus tard.
close-body-other = { $first } ne peut plus se connecter à ce compte. Son historique reste et n’est pas déplacé ; { $other } n’est pas touché. Tu peux le rouvrir plus tard.
close-reason = Raison, pour le journal
close-do = Fermer le compte
close-closing = Déconnexion de { $first } de ce compte partout.
close-closed-by = Fermé le { $on } par { $by }.
close-closed-on = Fermé le { $on }.
close-closed-reason = Raison : { $reason }
close-in-log = C’est dans le journal.
close-reopen = Le rouvrir
close-done = Terminé
close-try-again = Réessayer
close-failed = Pas fermé : le serveur du club n’a pas répondu. Rien n’a changé ; réessaie. Erreur { $code }
person-close-account = Fermer le compte

## P0.38 Past boards
boards-title = Anciens bureaux
boards-empty = Pas encore d’ancien bureau
boards-empty-body = Le premier apparaît quand tu termines le mandat { $years }.
boards-error = Les anciens bureaux ne se sont pas chargés

## P0.39 Audit log
audit-title = Journal d’audit
audit-filter-powers = Pouvoirs
audit-filter-attendance = Présences modifiées
audit-filter-certificates = Certificats
audit-filter-writeoffs = Mises au rebut
audit-filter-bans = Exclusions
audit-opt-titles = Titres donnés ou retirés
audit-opt-powers = Pouvoirs donnés ou retirés
audit-opt-editor = Titres modifiés
audit-opt-present = Marqué présent à la main
audit-opt-absent = Marqué absent à la main
audit-opt-undone = Pointages annulés
audit-opt-cert-confirmed = Certificats confirmés
audit-opt-cert-changed = Certificats modifiés
audit-opt-written = Composants mis au rebut
audit-opt-suspended = Suspensions
audit-opt-banned = Exclusions
audit-opt-closed = Comptes fermés
audit-col-when = Quand
audit-col-who = Qui
audit-col-what = Quoi
audit-when = { $day }, { $time }
audit-phone-line = { $by } : { $what }. { $when }
audit-note = Personne ne peut modifier ni supprimer une entrée.
audit-error = Le journal d’audit ne s’est pas chargé
audit-empty = Rien dans le journal pour l’instant
audit-empty-body = Les titres, pouvoirs, suspensions et exclusions apparaissent ici au fur et à mesure.
audit-empty-filter = Aucune entrée ne correspond à ces filtres
audit-empty-filter-body = Rien de tel ne s’est encore produit.
audit-clear = Effacer les filtres
audit-by = Par
audit-for = Pour
audit-when-label = Quand
audit-reason = Raison
audit-old = Ancienne valeur
audit-new = Nouvelle valeur
audit-view-edit = Voir et modifier
audit-view = Voir
audit-edit = Modifier
audit-nothing = rien
audit-reason-tail = Raison : { $reason }
audit-val-suspended = Suspendu jusqu’au { $until }
audit-val-banned = Exclu
audit-val-ended = Terminé
audit-val-open = Ouvert
audit-val-closed = Fermé
audit-what-title_given = A donné { $title } à { $person }
audit-what-title_taken = A retiré { $title } à { $person }
audit-what-power_given = A donné à { $person } { $power } : { $parts }
audit-what-power_changed = A changé { $power } de { $person } en { $parts }
audit-what-power_taken = A retiré { $power } à { $person }
audit-what-title_created = A créé le titre { $title }
audit-what-title_edited = A modifié le titre { $title }
audit-what-title_renamed = A renommé le titre { $old } en { $title }
audit-what-title_deleted = A supprimé le titre { $title }
audit-what-title_powers = { $title } donne maintenant { $power } : { $parts }
audit-what-title_powers_removed = { $title } ne donne plus { $power }
audit-what-suspended = A suspendu { $person } jusqu’au { $until }
audit-what-banned = A exclu { $person }
audit-what-suspension_ended = A levé la suspension de { $person }
audit-what-account_closed = A fermé le compte de { $person }
audit-what-account_reopened = A rouvert le compte de { $person }
audit-what-board_saved = A enregistré { $person } dans le bureau { $years }
audit-at-session = { $place }, séance { $n }
audit-at-none = supprimé depuis
audit-what-marked_present = A noté la présence de { $who } : { $where }
audit-what-marked_absent = A noté l’absence de { $who } : { $where }
audit-what-marked_justified = A noté l’absence justifiée de { $who } : { $where }
audit-what-checkin_undone = A effacé la présence de { $who } : { $where }
audit-what-certificate_confirmed = A confirmé le certificat de { $who } : { $where }
audit-what-certificate_confirmed_many = A confirmé { $count } certificats : { $where }
audit-what-certificate_changed = A modifié le certificat de { $who } : { $where }
audit-what-certificate_added = A ajouté un certificat pour { $who } : { $where }
audit-what-certificate_added_many = A ajouté { $count } certificats : { $where }
audit-what-certificate_withdrawn = A retiré le certificat de { $who } : { $where }
audit-what-written_off = A mis au rebut { $where } : { $count }
audit-kind-attendance = Présence modifiée
audit-kind-checkin_undone = Pointage annulé
audit-kind-certificate_confirmed = Certificat confirmé
audit-kind-certificate_changed = Certificat modifié
audit-kind-certificate_added = Certificat ajouté
audit-kind-certificate_withdrawn = Certificat retiré
audit-kind-written_off = Composants mis au rebut
audit-what-other = A changé quelque chose
audit-kind-title_given = Titre donné
audit-kind-title_taken = Titre retiré
audit-kind-power_given = Pouvoir donné
audit-kind-power_changed = Pouvoir modifié
audit-kind-power_taken = Pouvoir retiré
audit-kind-title_created = Titre créé
audit-kind-title_edited = Titre modifié
audit-kind-title_deleted = Titre supprimé
audit-kind-title_powers = Pouvoirs d’un titre modifiés
audit-kind-suspended = Suspendu
audit-kind-banned = Exclu
audit-kind-suspension_ended = Suspension levée
audit-kind-account_closed = Compte fermé
audit-kind-account_reopened = Compte rouvert
audit-kind-board_saved = Bureau enregistré
audit-kind-other = Changement

## P0.40 Profile questions
pq-title = Questions du profil
pq-preview = Aperçu
pq-add = Ajouter une question
pq-add-field = Ajouter un champ
pq-members = Posées aux membres
pq-admins = Remplis par les admins
pq-members-lead = Posées juste après l’ouverture d’un compte, dans cet ordre. Fais glisser pour réordonner. Les changements s’appliquent tout de suite, sans mise à jour.
pq-admins-lead = Les admins les remplissent sur la page d’une personne. Chaque champ dit si la personne le voit.
pq-kind-photo = Photo
pq-kind-short = Texte court
pq-kind-long = Texte long
pq-kind-number = Nombre
pq-kind-phone = Téléphone
pq-kind-email = E-mail
pq-kind-choice = Un choix
pq-kind-multi = Plusieurs choix
pq-kind-yes-no = Oui ou non
pq-kind-date = Date
pq-kind-file = Fichier, enregistré sur Drive
pq-digits = { $n } chiffres
pq-required = Obligatoire
pq-optional = Facultatif
pq-unique = Unique
pq-locks = Verrouillé une fois répondu
pq-seen-everyone = Tout le monde le voit
pq-seen-admins = Les admins le voient
pq-fills = Remplit les candidatures
pq-field-shown = Visible par la personne
pq-field-hidden = Caché à la personne
pq-field-locked = Verrouillé
pq-more = Plus pour { $name }
pq-move-up = Monter
pq-move-down = Descendre
pq-delete = Supprimer
pq-delete-title = Supprimer « { $name } »
pq-delete-body = { $count } personnes y ont répondu. Leurs réponses restent dans le journal et dans les exports faits avant aujourd’hui ; elles disparaissent des profils.
pq-delete-none = Personne n’y a encore répondu.
pq-delete-question = Supprimer la question
pq-delete-field = Supprimer le champ
pq-order-failed = Le nouvel ordre n’a pas été enregistré. La liste est revenue comme avant. Réessaie. Erreur { $code }
pq-delete-failed = La question n’a pas été supprimée. Réessaie. Erreur { $code }
pq-error = Les questions du profil ne se sont pas chargées
pq-empty = Aucune question de profil
pq-empty-body = Les nouveaux comptes entrent directement après le code reçu par e-mail. Ajoute une question pour leur demander quelque chose avant.
pq-admins-empty = Aucun champ pour les admins
pq-admins-empty-body = Ajoute un champ pour garder une information sur chaque personne, remplie par les admins.
pq-preview-note = Comme les gens le voient
pq-preview-page = Sur la page d’une personne

## P0.41 Profile question editor
pq-edit = Modifier
qe-new-question = Nouvelle question
qe-new-field = Nouveau champ
qe-en = Question (anglais)
qe-fr = Question (français)
qe-ar = Question (arabe)
qe-field-en = Champ (anglais)
qe-field-fr = Champ (français)
qe-field-ar = Champ (arabe)
qe-en-question = Écris au moins la question en anglais
qe-en-field = Écris au moins le champ en anglais
qe-type = Type de réponse
qe-rules = Règles
qe-required = Obligatoire
qe-locks = Verrouillé une fois répondu
qe-locks-caption = Seul un admin peut le déverrouiller
qe-fills = Remplit les formulaires de candidature
qe-fills-caption = Quand un atelier pose la même question
qe-seen-by = Qui voit la réponse
qe-seen-everyone = Tout le monde
qe-seen-admins = Admins avec le pouvoir personnes (voir)
qe-asks-reason = Demander une raison
qe-asks-reason-caption = Gardée dans le journal
qe-sees = La personne le voit
qe-sees-caption = Sur son profil, sous Du club
qe-changes = La personne peut le changer
qe-tag-note = Note sur les photos identifiées
qe-tag-note-caption = L’équipe média le voit là où la personne est identifiée
qe-changed-by = Qui peut le changer
qe-changed-people = Pouvoir personnes (modifier)
qe-changed-media = Pouvoir personnes, équipe média
qe-save = Enregistrer
qe-saving = Enregistrement
qe-remove = Retirer la question
qe-remove-field = Retirer le champ
qe-saved = Enregistré. Les gens le verront la prochaine fois qu’ils ouvriront leur profil
qe-saved-field = Enregistré. Les admins le voient sur la page de chaque personne
qe-failed = La question n’a pas été enregistrée. Tes changements sont toujours là. Réessaie. Erreur { $code }
qe-failed-field = Le champ n’a pas été enregistré. Tes changements sont toujours là. Réessaie. Erreur { $code }
qe-types = Types de réponse
qe-types-note = Les mêmes que dans le créateur de formulaires de candidature.
qe-choices = Choix
qe-choices-en = Anglais
qe-choices-fr = Français
qe-choices-ar = Arabe
qe-choices-order = Anglais, puis français, puis arabe
qe-choices-add = Ajouter un choix
qe-choices-remove = Retirer ce choix
qe-choices-two = Ajoute au moins deux choix

## P0.42 Unlock an answer
unlock-title = Déverrouiller une réponse
unlock-body = « { $question } » { $name } peut la changer une fois, puis elle se verrouille à nouveau.
unlock-reason = Raison, gardée dans le journal d’audit
unlock-do = Déverrouiller
unlock-doing = Déverrouillage
unlock-failed = La réponse est toujours verrouillée. Réessaie. Erreur { $code }
unlock-done = Déverrouillée. { $name } peut changer cette réponse une fois ; elle se verrouille à nouveau dès { $gender ->
    [female] qu’elle enregistre
    [male] qu’il enregistre
   *[other] l’enregistrement
}
audit-what-answer_unlocked = A déverrouillé la réponse de { $person } à « { $question } »
audit-kind-answer_unlocked = Réponse déverrouillée

## P0.43 Audience rule editor
aud-title-page = Qui peut voir et postuler
aud-see = Qui peut le voir
aud-apply = Qui peut postuler
aud-anyone = Tout le monde, sans compte
aud-accounts = Comptes
aud-members = Membres
aud-conditions = Conditions
aud-same = Comme qui peut voir
aud-see-where = Montrer aux personnes dont
aud-apply-where = Laisser postuler les personnes dont
aud-and = et
aud-or = ou
aud-about = Sur quoi
aud-compare = Comparaison
aud-answer = Réponse
aud-title = Titre
aud-power = Pouvoir
aud-yes = Oui
aud-no = Non
aud-op-is = est
aud-op-is-not = n’est pas
aud-op-one-of = est parmi
aud-op-at-least = est au moins
aud-op-at-most = est au plus
aud-op-edit = peut modifier
aud-op-view = peut voir
aud-remove = Retirer la condition
aud-add-condition = Ajouter une condition
aud-add-group = Ajouter un groupe
aud-today = Correspondances aujourd’hui
aud-count-see = { $n ->
    [one] 1 personne peut le voir
   *[other] { $n } personnes peuvent le voir
}
aud-count-anyone = Tout le monde peut le voir, même sans compte
aud-count-nobody = Personne ne peut le voir
aud-count-apply = { $n } d’entre elles peuvent postuler
aud-count-apply-accounts = { $n ->
    [one] 1 compte peut postuler
   *[other] { $n } comptes peuvent postuler
}
aud-count-nobody-apply = Personne ne peut postuler
aud-why-answered = { $n ->
    [one] 1 compte ne le voit pas car il a répondu { $answer } à « { $question } ».
   *[other] { $n } comptes ne le voient pas car ils ont répondu { $answer } à « { $question } ».
}
aud-why-answer = { $n ->
    [one] 1 compte ne le voit pas à cause de sa réponse à « { $question } ».
   *[other] { $n } comptes ne le voient pas à cause de leur réponse à « { $question } ».
}
aud-why-unanswered = { $n ->
    [one] 1 n’a pas encore répondu ; il le verra une fois fait.
   *[other] { $n } n’ont pas encore répondu ; ils le verront une fois fait.
}
aud-why-unanswered-only = { $n ->
    [one] 1 compte n’a pas encore répondu à « { $question } ».
   *[other] { $n } comptes n’ont pas encore répondu à « { $question } ».
}
aud-why-nobody = Aucun compte ne remplit ces conditions. Vérifie-les, ou relie-les par « ou ».
# P1.14 Audience in the workshop editor (453:198)
aud-pane-count = { $see ->
    [one] 1 personne peut le voir
   *[other] { $see } personnes peuvent le voir
}, { $apply } peuvent candidater
aud-pane-counted = Compté maintenant à partir des réponses au profil
aud-unfinished = La { $nth } condition n’a pas de réponse choisie. Choisis-en une, ou retire la condition
aud-failed = L’audience n’a pas été enregistrée. Tes conditions sont toujours là. Réessaie. Erreur { $code }
aud-nth-1 = première
aud-nth-2 = deuxième
aud-nth-3 = troisième
aud-nth-4 = quatrième
aud-nth-5 = cinquième
aud-nth-6 = sixième
aud-nth-7 = septième
aud-nth-8 = huitième
aud-nth-9 = neuvième
aud-nth-10 = dixième
aud-nth-other = numéro { $n }

# P0.44 Fonts
fonts-title = Polices
fonts-lead = Une police par type de texte. Les changements arrivent chez tout le monde à la prochaine ouverture de l’app.
fonts-col-kind = Type de texte
fonts-col-preview = Aperçu
fonts-latin = Latin
fonts-arabic = Arabe
fonts-kind-club_name = Nom du club, à côté de l’ampoule
fonts-kind-large_titles = Grands titres
fonts-kind-headings = Titres
fonts-kind-body = Texte courant
fonts-kind-buttons = Boutons
fonts-kind-labels = Étiquettes
fonts-kind-codes = Nombres et codes
fonts-preview-large_titles = Systèmes embarqués
fonts-preview-headings = Ouvert aux candidatures
fonts-preview-body = Programmer un STM32 en commençant par faire clignoter une LED.
fonts-preview-buttons = Postuler
fonts-preview-labels = Ferme ce soir à 23:59
fonts-wordmark = Logo dessiné
fonts-wordmark-note = Les lettres du logo, par défaut
fonts-bundled = Incluse, par défaut
fonts-uploaded-on = Ajoutée { $day }
fonts-menu-title = { $kind }, { $script }
fonts-all = Utiliser pour tous les textes
fonts-all-latin = Tous les textes latins sauf le nom du club
fonts-all-arabic = Tous les textes arabes sauf le nom du club
fonts-all-set = { $family } est choisie pour tous les textes latins. Applique pour la montrer à tout le monde.
fonts-all-set-arabic = { $family } est choisie pour tous les textes arabes. Applique pour la montrer à tout le monde.
fonts-upload = Ajouter un fichier de police
fonts-apply = Appliquer
fonts-reset = Tout réinitialiser
fonts-uploading = Envoi de { $name }, { $sent } sur { $total } Mo
fonts-wrong = { $name } ne peut pas être utilisé. Ajoute un fichier TTF, OTF ou WOFF. Erreur { $code }
fonts-too-big = { $name } dépasse 10 Mo. Erreur { $code }
fonts-upload-failed = { $name } n’a pas été envoyé. Réessaie. Erreur { $code }
fonts-added = { $family } est ajoutée. Choisis-la pour les textes cochés, puis applique
fonts-applied = Appliqué. Tout le monde aura les nouvelles polices à la prochaine ouverture de l’app
fonts-apply-failed = Les polices n’ont pas été appliquées. Réessaie. Erreur { $code }
fonts-reset-title = Revenir à IBM Plex partout ?
fonts-reset-body = Les polices ajoutées restent dans la liste, tu peux les choisir à nouveau.
## P0.45 Public profile
pp-line = { $level }, membre depuis { $since }
pp-line-no-level = Membre depuis { $since }
pp-stars = { $n ->
    [one] 1 étoile
   *[other] { $n } étoiles
}
pp-about = À propos
pp-contact = Contact
pp-admin-view = Vue admin
pp-share = Partager ce profil
pp-not-found = Ce profil n’est pas là
pp-not-found-body = Le compte a été supprimé, ou le lien est faux. Erreur W-404
pp-error = Ce profil ne s’est pas chargé
pp-error-body = Vérifie ta connexion et réessaie. Erreur { $code }
## P0.46 Send a notification
notify-title = Envoyer une notification
notify-to = À
notify-kind = Type
notify-note = Note
notify-warning = Avertissement
notify-title-field = Titre
notify-title-missing = Donne-lui un titre
notify-text = Texte
notify-bold = Gras
notify-italic = Italique
notify-underline = Souligné
notify-link = Lien : sélectionne une adresse dans le texte
notify-email = Aussi par e-mail
notify-email-caption = { $n ->
    [0] Tout le monde reçoit la notification
    [one] Ses notifications sont désactivées
   *[other] Aux { $n } qui ont désactivé les notifications
}
notify-cancel = Annuler
notify-send = { $n ->
    [one] Envoyer
   *[other] Envoyer à { $n }
}
notify-sent = { $n ->
    [one] Envoyé. C’est dans sa boîte
   *[other] Envoyé à { $n } personnes. Boîte de réception
}
notify-sent-push = { $n ->
    [one] Envoyé. Boîte de réception et notification
   *[other] Envoyé à { $n } personnes. Boîte de réception et notification
}
notify-sent-email = { $n ->
    [one] Envoyé. Boîte de réception et un e-mail
   *[other] Envoyé à { $n } personnes. Boîte de réception et un e-mail
}
notify-not-sent = Rien n’est parti. Ton texte est gardé. Erreur { $code }
notify-email-not-sent = Dans la boîte de { $n } personnes, mais les e-mails ne sont pas partis. Erreur { $code }
note-from = Note, de { $name }
note-from-warning = Avertissement, de { $name }
## P0.47 Past years
past-title = Années passées
past-add = Ajouter quelqu’un
past-year = Année universitaire
past-board = Bureau
past-teams = Équipes
past-everyone = Tous ceux avec un titre
past-has-account = A un compte
past-no-account = Pas de compte
past-more = Plus pour { $name }
past-error = Cette année ne s’est pas chargée
past-empty = Rien pour { $years } pour l’instant
past-empty-body = Ajoute qui était au bureau cette année-{ "\u2060" }là.
past-add-to = Ajouter quelqu’un à { $years }
past-find = Nom, nom d’utilisateur ou matricule
past-add-without = Ajouter { $name } sans compte
past-add-without-note = Le nom seulement, pour l’historique
past-edit-title = { $name } en { $years }
past-name = Nom *
past-name-missing = Écris son nom
past-titles-that-year = Titres cette année-là
past-add-title = Ajouter un titre
past-link = Lier à un compte
past-link-note = Facultatif. Si { $name } s’inscrit plus tard, lie l’historique au compte.
past-link-unknown = Aucun compte n’a ce nom d’utilisateur ou ce matricule
past-remove = Retirer de { $years }
past-save = Enregistrer
past-saved = Enregistré. { $name } apparaît comme { $titles } en { $years }.
past-removed = Retiré. { $name } n’est plus dans { $years }.
past-not-saved = Pas enregistré. Réessaie. Erreur { $code }
past-undo = Annuler
past-col-name = Nom
past-col-account = Compte
past-col-titles = Titres
## P0.48 Handover
handover-menu = Passation
handover-title = Passation { $year }
handover-lead = Les titres et leurs pouvoirs passent le { $day }. { $n } sur { $all } choisis
handover-handed = Passation faite le { $day }.
handover-to = { $now } à { $next }
handover-new = Nouveau : { $next }
handover-nobody = Personne cette année
handover-and = { $first } et { $last }
handover-choose = Choisir qui
handover-next-year = { $title } l’an prochain
handover-now = Actuellement : { $names }
handover-find = Nom ou nom d’utilisateur
handover-on = Passer le { $day }
handover-confirm = Passation le { $day } ?
handover-confirm-body = Ce jour-là, { $n } titres et leurs pouvoirs passent aux nouvelles personnes. Les { $out } sortants deviennent membres, et Années passées garde qui tenait quoi. Tu peux changer les noms d’ici là.
handover-not-now = Pas maintenant
handover-cancel = Annuler la passation
handover-open-past = Ouvrir Années passées
handover-set = Prévue le { $day }, 00:00. Les { $n } personnes concernées ont été prévenues.
handover-cancelled = Annulée. Les choix sont gardés ; relance la passation quand tu es prêt.
handover-done = Le nouveau bureau a ses titres et ses pouvoirs. { $year } est dans Années passées.
handover-left = { $name } a quitté le club le { $day }. Choisis un autre titulaire : { $title }.
handover-not-set-503 = Pas prévue : le serveur du club n’a pas répondu. Tes choix sont gardés ; réessaie. Erreur { $code }
handover-not-set = Pas prévue. Tes choix sont gardés ; réessaie. Erreur { $code }
handover-not-saved = Pas enregistré. Réessaie. Erreur { $code }
handover-error = La passation ne s’est pas chargée
## P0.49 Give a star
stars-points = Points
stars-only-admins = Seuls les admins les voient
stars-checkins = Pointages QR, { $n }
stars-tickets = Tickets faits, { $n }
stars-volunteering = Bénévolat, { $n }
stars-stars = Étoiles
stars-more = Plus : { $when }
stars-note = Les étoiles apparaissent sur le profil public de { $first }. Leur raison reste dans le journal.
stars-error = Les points et les étoiles ne se sont pas chargés
stars-give-title = Des étoiles pour { $name }
stars-reason = Pour quoi
stars-reason-log = Seul le journal le garde
stars-how-many = Combien
stars-count = { $n ->
    [one] 1 étoile
   *[other] { $n } étoiles
}
stars-reason-missing = Dis pour quoi
stars-give = { $n ->
    [one] Donner 1 étoile
   *[other] Donner { $n } étoiles
}
stars-given = { $n ->
    [one] Étoile donnée
   *[other] { $n } étoiles données
}. { $first } reçoit une note dans sa boîte
stars-take-back-title = { $n ->
    [one] Reprendre cette étoile ?
   *[other] Reprendre ces { $n } étoiles ?
}
stars-take-back-body = Le profil public de { $first } affiche { $n ->
    [one] une étoile
   *[other] { $n } étoiles
} de moins. Le journal garde leur raison.
stars-take-back = Reprendre
stars-taken-back = { $n ->
    [one] Étoile reprise
   *[other] { $n } étoiles reprises
}. Le journal le garde.
stars-not-saved = Pas enregistré. Réessaie. Erreur { $code }
notify-dialog-title = Envoyer une notification à { $name }
notify-sent-to = Envoyée à { $first }. Dans sa boîte
notify-sent-to-push = Envoyée à { $first }. Dans sa boîte et sur son appareil

## P0.18 Member card
card-member = Membre
card-since = Depuis { $month }
card-door = À montrer à l’entrée
card-offline = Tu es hors ligne. La carte se scanne quand même
card-qr-open = Afficher le QR en plein écran
card-close = Fermer
card-turn = Retourner la carte
card-turn-back = Remettre la carte à l’endroit
band-black = Noir
band-brown = Marron
band-red = Rouge
band-orange = Orange
band-yellow = Jaune
band-green = Vert
band-blue = Bleu
band-violet = Violet
band-grey = Gris
band-white = Blanc
panel-close = Fermer
me-card = Carte de membre
me-attended = Ateliers suivis
# P0.31 Personne, onglet Journal (73:14156) et « Ne veut pas apparaître dans les publications » (174:79936)
plog-title_given = Titre { $title } donné
plog-title_taken = Titre { $title } retiré
plog-power_given = Pouvoir { $power } donné, pour tout le club
plog-power_given_event = Pouvoir { $power } donné, pour un événement
plog-power_changed = Pouvoir { $power } modifié : { $parts }
plog-power_taken = Pouvoir { $power } retiré
plog-suspended = Inscriptions suspendues jusqu’au { $until }
plog-banned = Banni
plog-suspension_ended = Suspension levée
plog-account_closed = Compte fermé
plog-account_reopened = Compte rouvert
plog-answer_unlocked = Réponse déverrouillée : { $question }
plog-star_given = Étoile donnée
plog-star_taken_back = Étoile reprise
plog-posts_on = Ne veut pas apparaître dans les publications
plog-posts_off = Peut de nouveau apparaître dans les publications
plog-other = Modifié
plog-reason = Raison : { $reason }
plog-error = Le journal n’a pas chargé
plog-empty = Rien dans le journal pour l’instant.
plog-add-note = Ajouter une note
plog-change-note = Modifier la note
plog-note = Note, toi seul la vois
plog-save = Enregistrer
plog-only-admin = Notes sur le journal : administrateur de l’app seulement.
posts-title = { $first } ne veut pas apparaître dans les publications
posts-reason = Raison, gardée dans le journal
posts-reason-missing = Dis pourquoi, pour le journal
posts-since = Depuis le { $day }.
posts-set-by = Activé par { $who }
posts-set-by-media = Activé par { $who } du Média
posts-not-saved = Pas enregistré. Réessaie. Erreur { $code }
# P0.31 fill a field (747:487)
fill-title = { $field } de { $name }
fill-other-file = En choisir un autre
fill-open-file = L’ouvrir
audit-what-star_given = A donné une étoile à { $person }
audit-what-star_taken_back = A repris une étoile à { $person }
audit-what-posts_on = A noté que { $person } ne veut pas apparaître dans les publications
audit-what-posts_off = A noté que { $person } peut de nouveau apparaître dans les publications
audit-kind-star_given = Étoile donnée
audit-kind-star_taken_back = Étoile reprise
audit-kind-posts_on = Hors des publications
audit-kind-posts_off = De retour dans les publications
fonts-up-body = Coche ce à quoi elle sert. Elle s’ajoute à ces listes ; rien ne change tant que tu ne la choisis pas et n’appliques pas.
fonts-up-langs = Langues couvertes
fonts-up-latin = Latin, pour l’anglais et le français
fonts-up-arabic = Arabe
fonts-up-kinds = Types de texte
fonts-up-choose = Choisir le fichier
fonts-up-none = Coche au moins une langue et un type de texte.
# P1.22 Gestion des ateliers, P1.11 Nouvel atelier
wm-new = Nouvel atelier
wm-prep = En préparation
wm-draft-line = Brouillon. { $filled } parties sur 9 remplies
wm-empty = Rien en préparation
wm-empty-body = Les brouillons et les tickets de préparation de tes pouvoirs s’affichent ici.
wm-error = La gestion des ateliers n’a pas chargé
nw-name = Nom
nw-body = Il commence en brouillon, visible seulement par toi et les personnes avec le pouvoir ateliers. Tout le reste peut être rempli plus tard, par toi ou par les équipes concernées.
nw-create = Créer le brouillon
nw-no-name = Donne un nom à l’atelier
nw-taken = Un brouillon porte déjà ce nom. Ouvre-le, ou choisis un autre nom
nw-failed = Le brouillon n’a pas été créé. Réessaie. Erreur { $code }
## P1.12 Workshop editor, P1.13 Basics
we-part-basics = L’essentiel
we-part-artwork = Visuel
we-part-audience = Public
we-part-sessions = Séances et salles
we-part-seats = Places et clôture
we-part-form = Formulaire de candidature
we-part-feedback = Avis
we-part-content = Contenu des séances
we-part-instructors = Formateurs
we-line = Brouillon. { $filled } parties sur 9 remplies. Visible par : pouvoir ateliers, équipe médias
we-line-all = Brouillon. Les 9 parties remplies. Visible par : pouvoir ateliers, équipe médias
we-basics-line = Nom, résumé, description
we-missing = Manquant
we-filled = Rempli
we-sessions = { $n ->
    [one] 1 séance
   *[other] { $n } séances
}
we-seats = { $n ->
    [one] 1 place
   *[other] { $n } places
}
we-seats-line = { $seats }, { $closes }
we-closes-date = clôture { $day } à { $time }
we-closes-before = clôture { $h } h avant la séance 1
we-closes-seats = clôture quand les places sont prises
we-closes-hand = clôture quand un organisateur la ferme
we-closes-last = clôture au début de la dernière séance
sc-seats = Places
sc-no-seats = Au moins 1 place
sc-fewer = { $n } personnes sont déjà acceptées
sc-public = Afficher le nombre de places publiquement
sc-public-off = Désactivé : les gens voient « Ouvert », pas « 6 sur 24 restantes »
sc-close = Clôture des candidatures
sc-way-date = À une date
sc-way-seats = Quand les places sont pleines (premiers arrivés)
sc-way-before_first = Un délai avant la séance 1
sc-way-by_hand = Quand un organisateur les ferme
sc-way-last = Quand la dernière séance commence
sc-at = { $day } à { $time }
sc-time-title = Heure de clôture
sc-time = Heure
sc-hours-title = Avant la séance 1
sc-hours = Heures
sc-hours-range = Entre 1 et { $max } heures
we-questions = { $n ->
    [one] 1 question
   *[other] { $n } questions
}
fb-title = Formulaire de candidature
fb-none = Sans questions, candidature en un geste
fb-none-caption = Les organisateurs choisissent selon l’ordre et le niveau seulement
fb-fills = Les réponses au profil remplissent automatiquement ce qui correspond : nom, matricule, niveau.
fb-empty = Aucune question
fb-empty-body = On candidate en un geste, avec les réponses de son profil.
fb-add = Ajouter une question
fb-preview = Voir comme un candidat
fb-question = Question { $n }
fb-more = Plus pour { $name }
fb-move = Déplacer vers…
fb-move-top = Tout en haut
fb-move-after = Après « { $name } »
fb-duplicate = Dupliquer
fb-required = Obligatoire
fb-delete = Supprimer
fb-delete-title = Supprimer « { $name } » ?
fb-delete-none = Personne n’y a encore répondu.
fb-delete-body = { $count ->
    [one] 1 personne y a déjà répondu.
   *[other] { $count } personnes y ont déjà répondu.
} Leurs réponses restent dans leurs candidatures.
fb-delete-files = { $count ->
    [one] 1 personne y a déjà répondu.
   *[other] { $count } personnes y ont déjà répondu.
} Leurs fichiers restent sur Drive et dans leurs candidatures.
fb-delete-question = Supprimer la question
fb-failed = Le formulaire n’a pas été enregistré. Tes modifications sont toujours là. Réessaie. Erreur { $code }
fb-kind-short = Texte court
fb-kind-paragraph = Texte long
fb-kind-number = Nombre
fb-kind-phone = Téléphone
fb-kind-email = E-mail
fb-kind-choice = Un choix
fb-kind-checkboxes = Plusieurs choix
fb-kind-dropdown = Liste déroulante
fb-kind-yes_no = Oui ou non
fb-kind-scale = Échelle linéaire
fb-kind-choice_grid = Un choix par ligne
fb-kind-checkbox_grid = Plusieurs choix par ligne
fb-kind-date = Date
fb-kind-time = Heure
fb-kind-file = Fichier
fb-kind-picture = Image ou GIF
fb-req = obligatoire
fb-opt = facultative
fb-flag = signalement auto « { $answer } »
fb-size = { $n } Mo
fb-files = { $n ->
    [one] 1 fichier
   *[other] { $n } fichiers
}
fb-or = { $a } ou { $b }
fb-format-pdf = PDF
fb-format-image = image
fb-format-doc = fichier Word
fb-format-sheet = tableur
fb-format-slides = diapositives
fb-format-zip = ZIP
fb-format-video = vidéo
fb-format-audio = audio
fb-english-only = en anglais seulement
fb-languages = { $count ->
    [one] 1 question n’est pas encore dans les trois langues. Là où une langue manque, on voit l’anglais.
   *[other] { $count } questions ne sont pas encore dans les trois langues. Là où une langue manque, on voit l’anglais.
}
fq-help-en = Texte d’aide (anglais)
fq-help-fr = Texte d’aide (français)
fq-help-ar = Texte d’aide (arabe)
fq-cap-en = Légende (anglais)
fq-cap-fr = Légende (français)
fq-cap-ar = Légende (arabe)
fq-type = Type
fq-types = { $n } types
fq-type-picture = Image ou GIF
fq-type-short = Réponse courte
fq-type-paragraph = Paragraphe
fq-type-number = Nombre
fq-type-phone = Téléphone
fq-type-email = E-mail
fq-type-choice = Choix unique
fq-type-checkboxes = Cases à cocher
fq-type-dropdown = Liste déroulante
fq-type-yes_no = Oui ou non
fq-type-scale = Échelle linéaire
fq-type-choice_grid = Grille à choix unique
fq-type-checkbox_grid = Grille de cases à cocher
fq-type-date = Date
fq-type-time = Heure
fq-type-file = Fichier, enregistré sur Drive
fq-limits = Limites du fichier
fq-formats = Formats
fq-size = Taille max
fq-files = Fichiers
fq-no-types = Choisis au moins un type de fichier
fq-from = De
fq-to = À
fq-ends = Mots aux extrémités
fq-rows = Lignes
fq-columns = Colonnes
fq-add-row = Ajouter une ligne
fq-add-column = Ajouter une colonne
fq-grid-empty = Ajoute au moins une ligne et une colonne
fq-flag = Signalement auto
fq-flag-caption = Envoie la candidature en bas de la liste avec une marque ; elle n’est jamais refusée
fq-flag-when = Signaler quand la réponse est
fq-yes = Oui
fq-no = Non
fq-machine = Signaler les réponses qui semblent écrites par une machine
fq-machine-caption = Un indice pour les relecteurs, jamais une décision
fq-picture-note = JPG, PNG, WebP ou GIF. Montrée entre les questions ; rien à répondre.
fq-picture-kinds = JPG, PNG, WebP ou GIF
fq-picture-choose = Choisir une image ou un GIF
fq-picture-missing = Choisis d’abord une image ou un GIF
af-picture-failed = L’image ne s’est pas chargée. Rouvre le formulaire pour la voir
fq-delete = Supprimer la question
fq-saved = Enregistré. Les candidats la voient maintenant
fq-failed = La question n’a pas été enregistrée. Tes modifications sont toujours là. Réessaie. Erreur { $code }
af-title = Candidater à { $name }
af-preview = Aperçu. Rien n’est envoyé ; c’est le formulaire tel que les candidats le voient.
af-back = Retour au formulaire
af-choose = Choisir un fichier
af-remove = Retirer
af-limits = { $kinds }, jusqu’à { $n } Mo
we-line-published = Publié. { $filled } parties sur 9 remplies
we-line-published-all = Publié. Les 9 parties sont remplies
we-preview = Aperçu
we-publish = Publier
we-delete = Supprimer le brouillon
we-delete-posted = Supprimer l’atelier
we-delete-title = Supprimer { $name } ?
we-delete-applied = { $n ->
    [one] 1 personne a candidaté : sa candidature est supprimée aussi, et elle n’est pas prévenue.
   *[other] { $n } personnes ont candidaté : leurs candidatures sont supprimées aussi, et personne n’est prévenu.
}
we-delete-pictures = { $n ->
    [one] Sa photo reste dans Médias.
   *[other] Ses { $n } photos et vidéos restent dans Médias.
}
wm-deleted = { $name } supprimé.
wm-delete-failed = { $name } n’a pas été supprimé. Réessaie. Erreur { $code }
wp-missing = { $n ->
    [one] 1 partie manque
   *[other] { $n } parties manquent
}
wp-without-basics = La page ne montre que le nom
wp-without-artwork = Sans elle, la page commence au titre
wp-without-audience = Tous les comptes le voient et peuvent candidater
wp-without-sessions = Aucune date tant que les séances manquent
wp-without-seats = Pas de limite de places ; les candidatures restent ouvertes
wp-without-form = On candidate en un geste
wp-without-content = Les supports peuvent être ajoutés après publication
wp-without-instructors = Les formateurs peuvent être ajoutés après publication
wp-body = Tu peux publier maintenant ; les équipes gardent leurs tickets et rempliront ces parties plus tard.
wp-not-yet = Pas encore
wp-anyway = Publier quand même
wp-failed = L’atelier n’a pas été publié. C’est toujours un brouillon. Réessaie. Erreur { $code }
wp-published = { $name } est publié
wp-see = { $n ->
    [one] 1 personne peut le voir maintenant.
   *[other] { $n } personnes peuvent le voir maintenant.
}
wp-closes-date = Les candidatures ferment { $day } à { $time }.
wp-closes-before = Les candidatures ferment { $h } h avant la séance 1.
wp-closes-seats = Les candidatures ferment quand les places sont prises.
wp-closes-hand = Les candidatures ferment quand un organisateur les ferme.
wp-closes-last = Les candidatures ferment au début de la dernière séance.
wp-share = Partager
wp-back = Retour à l’atelier
up-uploading = Envoi vers le Drive du club, { $p } %
up-saved = Enregistré
up-remove = Retirer
up-retry = Réessayer
up-too-large = Trop lourd. La limite est de { $n } Mo
up-then = ;{" "}
up-instead-link = partage plutôt un lien Drive dans la réponse écrite
up-wrong-type = Format non accepté : { $kinds } seulement.
up-export-pdf = {" "}Exporte-le en PDF
up-stopped = L’envoi s’est arrêté quand la connexion a coupé. Réessaie
up-title = États d’envoi
wh-title = Ateliers
wh-week = Semaine du { $day }
wh-previous = Semaine précédente
wh-next-week = Semaine suivante
wh-today = , aujourd’hui
wh-nothing = Rien
wh-session = { $name }, séance { $n }
wh-in = tu es inscrit
wh-open = candidatures ouvertes
wh-tonight = ferme ce soir
wh-members = membres
wh-chosen = sur critères
wh-closed = candidatures fermées
wh-nothing-on = Rien { $day }
wh-see-past = Voir les ateliers passés
wh-next = Ensuite : { $day }, { $name } à { $time }.
wh-offline = Tu es hors ligne. Cette semaine date de { $time } aujourd’hui. Tes tickets s’ouvrent toujours
wh-error = Les ateliers de la semaine n’ont pas chargé
wh-show-all = Tous
wh-none = Aucun atelier pour l’instant
wh-error-all = Les ateliers n’ont pas chargé
wh-offline-all = Tu es hors ligne. Les ateliers datent de { $time } aujourd’hui. Tes tickets s’ouvrent toujours
wh-show-week = Semaine
wh-show-month = Mois
wh-previous-month = Mois précédent
wh-next-month = Mois suivant
wh-span = { $from } au { $to }
wh-days = Jours
wh-more = { $n } de plus
wh-offline-month = Tu es hors ligne. Ce mois date de { $time } aujourd’hui. Tes tickets s’ouvrent toujours
wh-error-month = Les ateliers du mois n’ont pas chargé
ws-last-day = Dernier jour
wh-today-short = aujourd’hui
wpg-kind = { $n ->
    [0] Atelier
    [one] Atelier, 1 séance
   *[other] Atelier, { $n } séances
}
wpg-pictures = Photos
wpg-all-pictures = Toutes { $n }
wpg-sessions = { $n ->
    [1] Une séance
    [2] Deux séances
    [3] Trois séances
    [4] Quatre séances
    [5] Cinq séances
    [6] Six séances
    [7] Sept séances
    [8] Huit séances
    [9] Neuf séances
   *[other] { $n } séances
}
wpg-note-members = Réservé aux membres.
wpg-note-chosen = Seules les personnes choisies par les organisateurs peuvent postuler.
wpg-note-igee = Pour les étudiants de l’IGEE. Ton profil dit que tu n’en es pas un ; si c’est faux, modifie ton profil.
wpg-note-igee-none = Pour les étudiants de l’IGEE. Ton profil ne dit pas si tu en es un ; ajoute-le.
wpg-for-igee = Pour les étudiants de l’IGEE
wpg-want = { $question } : { $want }
wpg-want-not = pas { $x }
wpg-want-least = { $x } ou plus
wpg-want-most = { $x } ou moins
wpg-note-rule = Pour ceux dont le profil dit « { $asked } ». Le tien dit { $mine } ; si c’est faux, modifie ton profil.
wpg-note-rule-none = Pour ceux dont le profil dit « { $asked } ». Le tien ne le dit pas ; ajoute-le.
wpg-for-members = Pour les membres du club
wpg-for-chosen = Pour les personnes choisies
wpg-closed-on = Candidatures fermées le { $day }
wpg-closed = Candidatures fermées
wpg-took-place = A eu lieu du { $from } au { $to }
wpg-took-place-on = A eu lieu le { $day }
wpg-past = A eu lieu
wpg-came = { $n ->
    [one] { $n } présent
   *[other] { $n } présents
}
wpg-closes-tonight = Ferme ce soir à { $time }
wpg-closes-date = Ferme le { $day } à { $time }
wpg-closes-before = Ferme { $h } heures avant la séance 1
wpg-closes-last = Ouvert jusqu’à la dernière séance
wpg-instructors = Encadrement : { $names }
wpg-seats = { $n } places
wpg-seats-left = { $left ->
    [one] { $left } place sur { $n } restante
   *[other] { $left } places sur { $n } restantes
}
wpg-certificate = Certificat
wpg-certificate-after = { $n ->
    [one] Après la séance, à ton nom
   *[other] Après les { $n } séances, à ton nom
}
wpg-apply = Postuler
wpg-applied-on = Candidature envoyée le { $day }
wpg-waiting-since = Sur la liste d’attente depuis le { $day }
wpg-full = Toutes les places sont prises
wpg-full-seats = { $n ->
    [one] La seule place est prise
   *[other] Les { $n } places sont prises
}
wpg-waiting = { $n } sur la liste d’attente
wpg-join-waiting = Rejoindre la liste d’attente
# P1.04 Apply (56:2224, 56:2183)
ap-profile = De ton profil : nom, numéro d’étudiant et niveau. Tu peux les changer dans ton profil.
ap-required = Obligatoire
ap-write = Écris une phrase ou deux
ap-look = { $n ->
    [one] 1 réponse est à revoir avant l’envoi.
   *[other] { $n } réponses sont à revoir avant l’envoi.
}
ap-missing = { $n ->
    [one] Il manque 1 réponse. Elle est indiquée plus bas
   *[other] Il manque { $n } réponses. Elles sont indiquées plus bas
}
ap-send = Envoyer la candidature
ap-offline = Tu es hors ligne. Tes réponses restent ici ; envoie-les à ton retour
ap-closed = Les candidatures ont fermé à { $time }, pendant que tu remplissais. Tes réponses n’ont pas été envoyées. Rejoins plutôt la liste d’attente
ap-not-sent = Ça n’a pas été envoyé. Tes réponses sont toujours là. Réessaie. Erreur { $code }
ap-file-failed = Le fichier n’a pas été envoyé. Choisis-le à nouveau. Erreur { $code }
ap-error = Les questions n’ont pas chargé
ap-sent = Candidature envoyée
ap-sent-body = Les organisateurs lisent chaque candidature. Tu reçois un mot dans ta boîte de réception et par e-mail quand ils répondent.
ap-waiting = Tu es sur la liste d’attente
ap-waiting-body = Si tu obtiens une place, tu reçois un mot dans ta boîte de réception et par e-mail.
ap-see = Voir ma candidature
ap-one-tap = Pas de questions pour celui-ci. Les organisateurs lisent chaque candidature.
ap-sessions = Séances
ap-room = Salle
ap-and = { $a } et { $b }
# P1.05 Application status (56:2500)
wpg-see-status = Voir le statut
st-yours = Ta candidature
st-applied = Envoyée
st-to-review = En attente de lecture par les organisateurs
st-reviewed = Lue
st-answer = Réponse
st-answer-body = Tu reçois un mot dans ta boîte de réception et par e-mail
st-accepted = Acceptée
st-accepted-body = Ton ticket est prêt
st-waiting = Liste d’attente
st-waiting-place = Liste d’attente, { $place }
st-declined = Pas cette fois
st-declined-body = { $seats ->
    [one] 1 place pour { $n } candidatures.
   *[other] { $seats } places pour { $n } candidatures.
}
st-withdrawn = Retirée
st-withdraw = Retirer ma candidature
st-withdraw-title = Retirer ta candidature ?
st-withdraw-body = Tu perds ta place. Tu peux postuler à nouveau tant que les candidatures sont ouvertes.
st-withdraw-yes = Retirer
st-withdraw-failed = Elle n’a pas été retirée. Ta candidature est toujours là. Erreur { $code }
st-withdrawn-until = Retirée. Tu peux postuler à nouveau jusqu’au { $day }
st-withdrawn-open = Retirée. Tu peux postuler à nouveau tant que les candidatures sont ouvertes
st-withdrawn-closed = Retirée
st-offline = Tu es hors ligne. Voici ton statut de { $time } aujourd’hui
st-error = Ta candidature n’a pas chargé
wpg-error = Cet atelier n’a pas chargé
wpg-gone = Cet atelier n’est plus là
wpg-gone-body = Il a peut-être été retiré, ou le lien est mal saisi. Erreur W-404
wpg-see-week = Voir les ateliers
wh-day-0 = lundi
wh-day-1 = mardi
wh-day-2 = mercredi
wh-day-3 = jeudi
wh-day-4 = vendredi
wh-day-5 = samedi
wh-day-6 = dimanche
we-aud-same-anyone = Tout le monde voit et candidate
we-aud-same-accounts = Les comptes voient et candidatent
we-aud-same-members = Les membres voient et candidatent
we-aud-same-conditions = Des personnes choisies voient et candidatent
we-aud-see-anyone = Tout le monde voit
we-aud-see-accounts = Les comptes voient
we-aud-see-members = Les membres voient
we-aud-see-conditions = Des personnes choisies voient
we-aud-apply-members = les membres peuvent candidater
we-aud-apply-conditions = des personnes choisies peuvent candidater
we-aud-two = { $see } ; { $apply }
we-error = Le brouillon ne s’est pas chargé
wb-summary = Résumé en une ligne
wb-description = Description
wb-summary-help = Affiché dans les listes. { $max } caractères max., { $n } utilisés
wb-summary-long = { $n } caractères sur { $max }. Raccourcis-le ; la description a de la place pour le reste
wb-save = Enregistrer
wb-saved = Enregistré. Le brouillon montre le nouveau texte
wk-art-change = Changer
wk-art-choose = Choisir une image
wk-art-kinds = JPG ou PNG
wk-art-limits = JPG ou PNG, 10 Mo au plus. Une image large convient le mieux.
wk-art-removed = Image retirée.
wk-art-not-removed = L’image est toujours là : le retrait n’a pas marché. Réessaie. Erreur { $code }
wk-art-offline = Tu es hors ligne. L’image pourra être changée une fois connecté
wk-art-media = L’équipe média ajoute l’image.
wb-failed = Tes modifications n’ont pas été enregistrées. Elles sont toujours là. Réessaie. Erreur { $code }
wb-taken = Un autre atelier porte ce nom. Choisis-en un autre
# P1.15 Sessions and rooms (453:10131), session editor (453:10378), P1.16 date and time (453:20620)
ws-title = Séances et salles
ws-default-room = Salle par défaut
ws-count = { $n ->
    [one] 1 séance
   *[other] { $n } séances
}
ws-sessions = Séances
ws-add = Ajouter
ws-empty = Aucune séance pour l’instant
ws-empty-body = Ajoute la première. Chaque séance a une date, un horaire et une salle.
ws-add-first = Ajouter une séance
ws-session-n = Séance { $n }
ws-row = { $n }. { $title }
ws-from-to = { $from } à { $to }
ws-room-changed = { $room } (salle changée)
ws-title-field = Titre
ws-date = Date
ws-start = Début
ws-end = Fin
ws-room = Salle
ws-room-instead = { $room }, au lieu de { $default }
ws-room-other = Une autre salle
ws-room-name = Nom de la salle
ws-prepare = À préparer
ws-delete = Supprimer la séance
ws-delete-title = Supprimer la séance { $n } ?
ws-delete-body = Sa tâche et ses fichiers sont aussi supprimés.
ws-delete-told = { $n ->
    [one] La personne acceptée reçoit une note dans sa boîte.
   *[other] Les { $n } personnes acceptées reçoivent une note dans leur boîte.
}
ws-keep = La garder
ws-taken = { $room } est prise le { $day } de { $from } à { $to } par { $by }. Choisis une autre salle ou un autre horaire
ws-end-before = La fin est avant le début. Choisis une fin après { $start }
dt-end-before = Finit avant de commencer. Choisis une fin après { $start }
dt-done = Terminé
dt-prev = Mois précédent
dt-next = Mois suivant
dt-prev-year = Année précédente
dt-next-year = Année suivante
dt-start-title = Heure de début
dt-end-title = Heure de fin
dt-hours = { $h ->
    [one] 1 heure
   *[other] { $h } heures
}
dt-minutes = { $m } minutes
dt-hours-minutes = { $h ->
    [one] 1 heure
   *[other] { $h } heures
} { $m } minutes
we-groups = { $n ->
    [one] 1 groupe
   *[other] { $n } groupes
}
wg-group = Groupe
wg-group-n = Groupe { $letter }
wg-split = Diviser en groupes
wg-count = { $n ->
    [one] 1 groupe
   *[other] { $n } groupes
}
wg-seats-n = { $n ->
    [one] 1 place
   *[other] { $n } places
}
wg-own-times-line = ses propres horaires
wg-name = Nom
wg-seats = Places
wg-times = Horaires
wg-same-times = Les horaires des séances
wg-own-times = Ses propres horaires
wg-delete = Supprimer le groupe
wg-delete-title = Supprimer { $name } ?
wg-delete-body = Ses propres horaires partent avec lui.
wg-delete-moves = { $n ->
    [one] La personne qui y est passe dans { $group }.
   *[other] Ses { $n } personnes passent dans { $group }.
}
wg-delete-alone = Ses personnes gardent leur place, sans groupe.
wg-delete-note = Elles reçoivent une note avec la nouvelle salle.
wg-delete-note-alone = Elles reçoivent une note dans leur boîte.
wg-session-title = { $group }, séance { $n }
wg-the-session = La séance : { $line }
wg-back-to-session = Reprendre l'horaire et la salle de la séance

# P1.06 My tickets, P1.07 Ticket
st-open-ticket = Ouvrir le ticket
tk-session-of = Séance { $n } sur { $of }
tk-ticket = Ticket
tk-team-in = équipe { $name }
tk-door = À l’entrée, touche le code
tk-offline = Pas de connexion. Ce ticket se scanne quand même.
tk-list-offline = Tu es hors ligne. Tes tickets s’ouvrent et se scannent quand même
tk-checked = Pointé à { $time }
tk-code-open = Agrandir le code
tk-code-close = Réduire le code
tk-error = Tes tickets n’ont pas chargé
tk-empty = Pas encore de tickets
tk-empty-body = Quand un atelier t’accepte, son ticket apparaît ici et marche hors ligne.
tk-upcoming = À venir
tk-past = Passés
tk-came = Présence : { $n } sur { $of }
tk-came-certificate = Présence : { $n } sur { $of }, certificat

# P1.12 Send as a ticket, P1.22 the tickets
wt-send-as = Envoyer en ticket
wt-title = Envoyer en ticket : { $part }
wt-ticket-of = Le ticket : { $part }
wt-has = { $n ->
    [one] Manquant. { $who } a le ticket depuis { $day }
   *[other] Manquant. { $who } ont le ticket depuis { $day }
}
wt-two = { $name } et { $other }
wt-more = { $name } et { $n } autres
wt-again-or-change = Renvoyer ou changer de personne
wt-body = Il apparaît dans leur gestion des ateliers et se ferme tout seul quand la partie est remplie.
wt-closes = Il se ferme tout seul quand la partie est remplie.
wt-someone = Quelqu’un d’autre
wt-else = Envoyer à quelqu’un d’autre
wt-part-only = Cette partie seulement
wt-only = { $n ->
    [one] { $who } pourra modifier cette partie de cet atelier et rien d’autre.
   *[other] { $who } pourront modifier cette partie de cet atelier et rien d’autre.
}
wt-parts-title = Tickets de { $name }
wt-not-sent = Pas envoyé
wt-done = Terminé
wm-published = Publiés
wm-published-none = Aucun atelier n’est publié en ce moment.
wm-next = Prochaine séance { $day }
wm-ended = Terminé { $day }
wm-no-days = Aucune séance n’a encore de date
wm-applied = { $n ->
    [one] 1 candidature
   *[other] { $n } candidatures
}
wm-do-archive = Archiver
wm-bring-back = Remettre
wm-archive = Archives
wm-archive-n = Archives { $n }
wm-archive-empty = Rien dans les archives
wm-archive-empty-body = Un atelier arrive ici 30 jours après sa dernière séance, ou dès que tu l’archives.
wm-archived = { $name } archivé.
wm-back = { $name } est de nouveau dans Publiés.
wm-archive-failed = { $name } n’a pas été archivé. Réessaie. Erreur { $code }
wm-back-failed = { $name } n’a pas été remis. Réessaie. Erreur { $code }
wm-send = Envoyer des tickets
wm-in-past = Afficher dans Passé
wm-hidden = Masqué de Passé
wm-past-shown = { $name } s’affiche dans Passé.
wm-past-hidden = { $name } est masqué de Passé.
wm-past-not-shown = { $name } ne s’affiche toujours pas dans Passé. Réessaie. Erreur { $code }
wm-past-not-hidden = { $name } s’affiche encore dans Passé. Réessaie. Erreur { $code }
wt-sent = Envoyé { $day }
wt-change = Changer de personne
wt-again = Renvoyer
wt-send = Envoyer
wt-all = Envoyer tous les tickets
wt-all-title = Envoyer { $n } tickets
wt-people = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}
wt-all-body = { $n ->
    [one] Chacun va à tous ceux qui peuvent le remplir, 1 personne en tout.
   *[other] Chacun va à tous ceux qui peuvent le remplir, { $n } personnes en tout.
}
wt-failed = Il n’a pas été envoyé. Réessaie. Erreur { $code }
wm-tickets = Tickets pour toi
wm-ticket = { $name } : { $part }
wm-asked-by = Demandé par { $by }, { $day }
wm-asked = Demandé { $day }
wm-starts = Commence { $day }

# P1.02 Search
se-hint = Atelier, formateur ou salle
se-when = Quand
se-when-week = Cette semaine
se-when-month = Ce mois-ci
se-when-past = Passés
se-open = Inscriptions ouvertes
se-past = Passé
se-past-came = { $n ->
    [one] Passé, { $n } présent
   *[other] Passé, { $n } présents
}
se-applied = Candidature envoyée
se-waiting = Sur liste d’attente
se-in = Tu es pris
se-tonight = Ferme ce soir
se-members = Réservé aux membres
se-chosen = Réservé aux personnes choisies
se-closed = Inscriptions fermées
se-searching = Recherche en cours
se-error = La recherche n’a pas marché
se-none = Aucun atelier ici
se-none-body = Essaie un seul mot, ou enlève les filtres. Les anciens ateliers sont sous Passés.
se-none-past = Essaie un seul mot, ou enlève les filtres.
se-see-past = Voir les ateliers passés
se-clear = Enlever les filtres
se-offline = Tu es hors ligne. La recherche ne regarde que les ateliers gardés sur ce téléphone
se-offline-pc = Tu es hors ligne. La recherche ne regarde que les ateliers gardés sur ce PC

# P1.10 Manage
mg-coming = À venir
mg-prep = En préparation pour toi
mg-nothing = Rien ne t’attend. Les tickets apparaissent ici quand un atelier a besoin de ta partie.
mg-error = Tes outils n’ont pas chargé
mg-offline = Tu es hors ligne. Ceci date de { $time } aujourd’hui. Les modifications attendent ton retour
mg-today = Aujourd’hui
mg-tomorrow = Demain
mg-applied = { $n ->
    [one] 1 candidature
   *[other] { $n } candidatures
}
mg-accepted = { $n ->
    [one] 1 accepté
   *[other] { $n } acceptés
}
mg-closes-tonight = Les inscriptions ferment ce soir
mg-asked-by = Demandé par { $by }
mg-loading = Chargement

# P1.03 accepted and offline
wpg-in = Tu es pris
wpg-in-today = aujourd’hui
wpg-in-tomorrow = demain
wpg-in-next-at = Tu es pris. La séance { $n } est { $when } à { $time }
wpg-in-next = Tu es pris. La séance { $n } est { $when }
wpg-in-one-at = Tu es pris. C’est { $when } à { $time }
wpg-in-one = Tu es pris. C’est { $when }
wpg-offline = Hors ligne. Cette page date de { $time } ; postuler demande une connexion.
wb-offline = Tu es hors ligne. Tes modifications restent ici et s’enregistrent à ton retour

# P0.43 picked people, P1.03 set list
aud-person = Personne
aud-workshop = Pris dans
aud-any-workshop = N’importe quel atelier
aud-like-list = Comme toute la liste
aud-people = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}
aud-search-people = Chercher par nom ou nom d’utilisateur
aud-picked = { $n ->
    [one] 1 choisie
   *[other] { $n } choisies
}
wpg-note-set = Celui-ci est pour les { $n } personnes choisies par les organisateurs. Tu n’es pas sur la liste.
wpg-for-set = Ouvert à une liste fixée

# P5.11 Don’t want to appear in posts
np-title = Ne veulent pas apparaître dans les publications
np-add = Ajouter une personne
np-person = Personne
np-find-help = Nom, nom d’utilisateur, matricule, e-mail ou téléphone
np-reason = Raison, gardée dans le journal
np-save = Enregistrer
np-since = Depuis le { $day }
np-set-by = Indiqué par { $who }, { $day }
np-added = { $name } est sur la liste
np-failed = Ce n’est pas enregistré. Réessaie. Erreur { $code }
np-nobody = Personne pour l’instant
np-error = La liste ne s’est pas chargée
np-switch = Ne veut pas apparaître dans les publications
np-open-page = Ouvrir la page de { $name }

# P5.14 Upload limits
ul-title = Limites d’envoi
ul-drive = Drive du club : { $used } sur { $total } Go utilisés
ul-drive-used = Drive du club : { $used } Go utilisés
ul-pictures = Limiter la taille des photos
ul-videos = Limiter la taille des vidéos
ul-largest = Taille maximale
ul-unit = Unité
ul-mb = Mo
ul-gb = Go
ul-no-size = Indique une taille, ou désactive la limite.
ul-saved = Enregistré. Les nouveaux envois suivent ces limites.
ul-error = Les limites ne se sont pas chargées

# P5.01 Media and its albums
md-title = Médias
md-upload = Envoyer
md-upload-pictures = Envoyer des photos
md-search = Atelier, séance, date ou personne
md-more = Plus dans Médias
md-tags = Identifications à confirmer
md-albums = Albums
md-to-review = À trier
md-to-review-n = À trier { $n }
md-hidden = Cachées
md-hidden-n = Cachées { $n }
md-review = Trier
md-review-n = Trier { $n }
md-export = Exporter
md-filter = Filtrer
md-all = Toutes
md-all-media = Toutes
md-session = Séance { $n }
md-workshop = Atelier
md-event = Événement
md-competition = Compétition
md-trip = Sortie
md-folder = Dossier
md-pictures = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
  }
md-videos = { $n ->
    [one] { $n } vidéo
   *[other] { $n } vidéos
  }
md-both = { $pictures } et { $videos }
md-in-sessions = { $n ->
    [one] { $what } en 1 séance
   *[other] { $what } en { $n } séances
  }
md-line = { $kind }, { $month }. { $what }
md-line-empty = { $kind }, { $month }
md-empty = Pas encore de photos
md-empty-body = Envoie les premières d’une séance, d’un événement, d’une compétition ou d’une sortie.
md-error = Les médias n’ont pas chargé
md-album-error = Cet album n’a pas chargé
md-session-empty = Pas encore de photos de la séance { $n }
md-session-is = La séance { $n } a lieu { $day }.
md-session-was = La séance { $n } a eu lieu { $day }.
md-offline = Tu es hors ligne. Les albums déjà ouverts restent visibles ; les envois attendent ton retour
md-album-offline = Tu es hors ligne. Les photos déjà ouvertes restent visibles
md-loading = Chargement
md-picture = Photo
md-video = Vidéo, { $length }

# P5.15 Folders
fd-title = Dossiers
fd-new = Nouveau dossier
fd-edit = Modifier le dossier
fd-delete = Supprimer le dossier
fd-more = Plus sur ce dossier
fd-name = Nom
fd-description = Description, facultative
fd-people = Personnes
fd-taken = Il y a déjà un dossier { $name } ici
fd-long = { $n } caractères au plus
fd-folders = { $n ->
    [one] { $n } dossier
   *[other] { $n } dossiers
  }
fd-comma = { $folders }, { $media }
fd-and = { $folders } et { $media }
fd-line = { $what }. { $says }
fd-in = Dans { $name }
fd-name-in = { $name }, dans { $folder }
fd-with-1 = Avec { $a }
fd-with-2 = Avec { $a } et { $b }
fd-with-3 = Avec { $a }, { $b } et { $c }
fd-with-more = Avec { $a }, { $b } et { $n } autres
fd-empty = Aucun dossier pour l’instant
fd-empty-body = Pour les photos et vidéos qui ne viennent ni d’un atelier, ni d’un événement, ni d’une compétition, ni d’une sortie.
fd-error = Les dossiers n’ont pas chargé
fd-one-error = Ce dossier n’a pas chargé
fd-offline = Tu es hors ligne. Les dossiers déjà ouverts s’affichent encore
fd-deleted = { $name } supprimé
fd-not-deleted = { $name } n’a pas été supprimé. Réessaie. Erreur { $code }

# P5.02 Upload pictures
mu-title = Envoyer des photos
mu-step-1 = 1 sur 3. Où
mu-step-2 = 2 sur 3. Vérifier
mu-step-3 = 3 sur 3. Envoyer
mu-done = Terminé
mu-album = Album
mu-album-is = { $name }, { $kind }
mu-workshop = atelier
mu-event = événement
mu-competition = compétition
mu-trip = sortie
mu-folder = dossier
mu-folder-is = { $name }, dossier dans { $folder }
mu-no-album = Choisis un album
mu-session = Séance
mu-session-day = Séance { $n }, { $day }
mu-no-session = Aucune séance
mu-who = Qui peut les voir
mu-see-workshop = Tous ceux qui voient les médias de cet atelier
mu-see-album = Tous ceux qui voient cet album
mu-see-board = Le bureau
mu-see-media = L’équipe médias
mu-see-admin = Seulement l’admin de l’app
mu-see-people = Des personnes précises
mu-photographer = Photographe
mu-you = { $name } (toi)
mu-other = Autre
mu-other-name = Son nom, si tu le connais
mu-choose = Choisir des photos
mu-choose-files = Choisir des fichiers
mu-drop = Dépose photos et vidéos ici
mu-drop-n = { $n ->
    [one] Dépose pour ajouter { $n } fichier
   *[other] Dépose pour ajouter { $n } fichiers
  }
mu-place = { $name }, séance { $n }
mu-chosen-pictures = { $n ->
    [one] { $n } photo, { $size }
   *[other] { $n } photos, { $size }
  }
mu-chosen-files = { $n ->
    [one] { $n } fichier, { $size }
   *[other] { $n } fichiers, { $size }
  }
mu-more = En ajouter
mu-send = Envoyer { $n }
mu-wrong = { $name } ne peut pas être ajouté. Photos et vidéos seulement : JPG, PNG, HEIC, MP4, MOV. Erreur F-415
mu-big-video = { $name } fait { $size }. Les vidéos peuvent aller jusqu’à { $limit }. Erreur F-413
mu-big-picture = { $name } fait { $size }. Les photos peuvent aller jusqu’à { $limit }. Erreur F-413
mu-going = Envoi de { $n } sur { $total }
mu-leave = { $sent } sur { $all }. Tu peux quitter cet écran ; l’envoi continue.
mu-waiting = En attente
mu-waiting-tile = en attente
mu-failed = Échec
mu-stop = Arrêter l’envoi
mu-waiting-net = En attente d’Internet
mu-offline-phone = { $n ->
    [one] Tu es hors ligne. La dernière reste sur ce téléphone et s’envoie à ton retour.
   *[other] Tu es hors ligne. Les { $n } restantes restent sur ce téléphone et s’envoient à ton retour.
  }
mu-offline-pc = { $n ->
    [one] Tu es hors ligne. Le dernier reste sur cet ordinateur et s’envoie à ton retour.
   *[other] Tu es hors ligne. Les { $n } restants restent sur cet ordinateur et s’envoient à ton retour.
  }
mu-part-pictures = { $n } sur { $total } envoyées
mu-part-files = { $n } sur { $total } envoyés
mu-stopped = { $n ->
    [one] { $n } envoi s’est arrêté avant la fin. Vérifie ta connexion et réessaie. Erreur F-500
   *[other] { $n } envois se sont arrêtés avant la fin. Vérifie ta connexion et réessaie. Erreur F-500
  }
mu-drive = { $n ->
    [one] Google Drive a refusé le dernier envoi. Réessaie plus tard ; il reste ici. Erreur F-502
   *[other] Google Drive a refusé le reste. Réessaie plus tard ; les { $n } autres restent ici. Erreur F-502
  }
mu-leave-out = Les laisser
mu-try = { $n ->
    [one] Réessayer
   *[other] Réessayer les { $n }
  }
mu-added-pictures = { $n ->
    [one] { $n } photo ajoutée
   *[other] { $n } photos ajoutées
  }
mu-added-files = { $n ->
    [one] { $n } fichier ajouté
   *[other] { $n } fichiers ajoutés
  }
mu-added-team = { $place }. Tout est sur Drive, en attente de tri.
mu-added-members = { $place }. Les membres les voient après le tri et le partage.
mu-again = Envoyer d’autres
mu-review = Les trier
mu-error = Les albums n’ont pas chargé

# P5.03 Review
rv-title = Trier
rv-at = { $n } sur { $total }
rv-said = { $at }. Notée { $rating }, ouverture de la suivante
rv-open = Non notées
rv-open-tab = Non notées { $n }
rv-open-n = { $n ->
    [one] { $n } non notée
   *[other] { $n } non notées
  }
rv-rated-n = { $n ->
    [one] { $n } notée
   *[other] { $n } notées
  }
rv-one = Une par une
rv-grid = Grille
rv-a = garder, digne d’une couverture
rv-b = garder
rv-c = faible
rv-f = mauvaise
rv-hide = cacher
rv-unhide = remontrer
rv-hide-button = Cacher
rv-undo = Annuler
rv-next-button = Suivante
rv-previous = Photo précédente
rv-next = Photo suivante
rv-k-arrows = ← →
rv-k-rate = A B C F
rv-k-hide = H
rv-k-comment = M
rv-k-esc = Échap
rv-k-click = Clic, Maj
rv-k-space = Espace
rv-h-arrows = précédente, suivante
rv-h-rate = noter et continuer
rv-h-comment = commenter
rv-h-leave = quitter
rv-h-select = sélectionner
rv-h-rate-all = noter la sélection
rv-h-open = en ouvrir une
rv-by = Par { $name }, { $at }
rv-who = Qui peut la voir
rv-comment = Commentaire
rv-hid = Cachée. Elle n’apparaît plus que dans Cachées. Ctrl+Z la remet
rv-hid-phone = Cachée. Elle n’apparaît plus que dans Cachées
rv-all-rated = { $n ->
    [one] La seule est notée
   *[other] Les { $n } sont notées
  }
rv-hidden-n = { $n ->
    [one] { $n } cachée.
   *[other] { $n } cachées.
  }
rv-comma = {", "}
rv-nothing = Rien à trier
rv-back = Retour à l’album
rv-back-media = Retour aux médias
rv-none-hidden = Rien de caché dans cet album
rv-not-saved = { $n ->
    [one] Le dernier changement n’a pas été enregistré. Il est gardé ici et renvoyé. Erreur { $code }
   *[other] Les { $n } dernières notes n’ont pas été enregistrées. Elles sont gardées ici et renvoyées. Erreur { $code }
  }
rv-offline = Tu es hors ligne. Les notes sont gardées et envoyées à ton retour
rv-selected = { $n ->
    [one] { $n } choisie
   *[other] { $n } choisies
  }
rv-tip = Appuie longuement pour sélectionner, puis note-les ensemble
rv-error = Les photos n’ont pas chargé

# P5.04 Picture, and a video's player
pi-by = Par { $name }
pi-rated = Notée { $rating }
pi-rate = Noter
pi-rating = Note
pi-show = Remontrer
pi-download = Télécharger
pi-comments = Commentaires
pi-add = Ajouter un commentaire
pi-hidden = Cachée. Elle n’apparaît que dans Cachées
pi-seen-admin = Enregistré. Seul l’admin de l’app la voit maintenant
pi-seen-people = Enregistré. Seules ces personnes et l’équipe médias la voient maintenant
pi-seen-media = Enregistré. Seule l’équipe médias la voit maintenant
pi-seen-board = Enregistré. Seul le bureau la voit maintenant
pi-seen-album = Enregistré. Tous ceux qui voient l’album la voient maintenant
pi-not-saved = La modification n’a pas été enregistrée. Réessaie. Erreur { $code }
pi-not-downloaded = Le téléchargement n’a pas commencé. Réessaie. Erreur { $code }
pi-offline = Tu es hors ligne. Les modifications attendent ton retour
pi-gone = Cette photo n’est pas ici
pi-gone-why = Elle a été retirée, ou elle n’est pas partagée avec toi. Erreur { $code }
pi-error = Cette photo n’a pas chargé
pi-h-back = retour à l’album
vd-play = Lire
vd-pause = Pause
vd-position = Position
vd-full = Plein écran
vd-lost = Cette vidéo ne s’est pas chargée. Vérifie ta connexion et réessaie. Erreur { $code }
vd-bad = { $name } ne peut pas être lue dans l’app. Télécharge-la pour la regarder. Erreur { $code }

# P5.05 Hidden, P5.06 Tag people and P5.09 Tags to confirm
md-select = Sélectionner
md-select-stop = Annuler
md-select-all = Tout sélectionner
md-deleted = { $n ->
    [one] { $n } supprimée.
   *[other] { $n } supprimées.
  }
md-not-deleted = { $n ->
    [one] { $n } n’a pas été supprimée
   *[other] { $n } n’ont pas été supprimées
  }. Réessaie. Erreur { $code }
md-hidden-none = Rien de caché
md-hidden-why = Les photos cachées n’apparaissent qu’ici. Les membres ne les voient pas.
md-hidden-error = Les photos cachées ne se sont pas chargées
tg-more = { $names } et { $n } autres
tg-no-posts = { $name } ne veut pas apparaître dans les publications
tg-on = Sur la photo
tg-title = Identifier des personnes
tg-people = Personnes sur la photo
tg-field = Personnes sur cette photo
tg-none = Personne ne correspond
tg-guest-help = Un admin confirmera ce nom avant qu’il s’affiche sur la photo.
tg-add = Ajouter
tg-done = Terminé
tg-added = { $name } sur la photo
tg-waits = Ajouté. L’équipe médias vérifie le nom avant qu’il s’affiche
tg-failed = L’identification n’a pas été enregistrée. Réessaie. Erreur { $code }
tg-off-this = Retirer de cette photo
tg-remove = Retirer { $name } de la photo
gn-count = { $n ->
    [one] 1 nom tapé par des invités
   *[other] { $n } noms tapés par des invités
  }
gn-typed = « { $typed } »
gn-from = Tapé par un invité sur { $album }, { $day }
gn-who = Qui est-ce
gn-choose = Choisir une personne
gn-drop = Retirer
gn-confirm = Confirmer
gn-none = Aucune identification en attente
gn-on = { $name } est maintenant sur la photo

# P5.12 Filter pictures
mf-filter-n = Filtrer { $n }
mf-order = Ordre
mf-newest = Plus récentes
mf-oldest = Plus anciennes
mf-by-rating = Note, A d’abord
mf-longest = Plus longues
mf-largest = Plus lourdes
mf-session = Séance
mf-all-sessions = Toutes
mf-type = Type
mf-pictures = Photos
mf-videos = Vidéos
mf-length = Durée
mf-any = Toutes
mf-under-1 = Moins de 1 min
mf-over-1 = Plus de 1 min
mf-1-to-5 = 1 à 5 min
mf-over-5 = Plus de 5 min
mf-size = Taille
mf-under-10 = Moins de 10 Mo
mf-10-to-100 = 10 à 100 Mo
mf-over-100 = Plus de 100 Mo
mf-none = Non notées
mf-photographer = Photographe
mf-anyone = Tous
mf-show = Afficher { $n }
mf-clear = Effacer
mf-and = { $a } et { $b }
mf-w-rating = note { $list }
mf-w-with = avec { $names }
mf-w-from = de { $names }
mf-w-by = par { $name }
mf-line = { $words }. { $n } sur { $total }
mf-line-order = { $words }. { $what }
mf-group = { $rating }, { $what }
mf-no-match = Aucune photo ne correspond
mf-without = Sans { $name }

# P5.13 Search pictures
ms-title = Rechercher
ms-people = Personnes
ms-sessions = Séances
ms-dates = Dates
ms-nothing = Aucun résultat
ms-error = La recherche n’a pas marché
ms-all = Toutes
ms-any = N’importe laquelle
ms-none-all = Aucune photo avec tout cela
ms-show-any = Afficher n’importe laquelle

# P5.10 Export an album
mx-title = Exporter { $name }
mx-file = Nom de fichier et album
mx-rating = Note, cachée ou non
mx-people = Personnes sur la photo
mx-comments = Commentaires et description
mx-by = Photographe et date
mx-pictures = Les photos aussi, en ZIP de { $size }
mx-drive = Un gros album se télécharge plus vite depuis Drive.
mx-preparing = Préparation du ZIP, { $done } sur { $total }. Tu peux continuer ; il se télécharge quand il est prêt
mx-stop = Arrêter
mx-ready = { $n ->
    [1] { $last } est dans tes Téléchargements
   *[other] { $first } et { $last } sont dans tes Téléchargements
  }
mx-zip-failed = Le ZIP s’est arrêté avant la fin. Réessaie. Erreur F-500
mx-list-failed = La liste n’a pas été faite. Réessaie. Erreur { $code }
mx-h-file = Fichier
mx-h-album = Album
mx-h-session = Séance
mx-h-rating = Note
mx-h-hidden = Cachée
mx-h-people = Personnes
mx-h-comments = Commentaires
mx-h-by = Photographe
mx-h-date = Date

# P7.04 Contacts
ct-loading = Les contacts chargent
ct-options = Options des contacts
ct-people = Personnes
ct-organisations = Organisations
ct-add = Ajouter
ct-search = Rechercher
ct-group = Groupe
ct-groups = Groupes
ct-limited = Tu vois les personnes que tu as ajoutées et celles partagées avec toi.
ct-none = Personne ne correspond à « { $q } »
ct-none-group = Personne dans ce groupe pour l’instant
ct-empty = Personne ici pour l’instant
ct-empty-body = Ajoute les personnes que tu rencontres et les entreprises qui aident, pour les prochains bureaux.
ct-error = Les contacts n’ont pas chargé
ct-blocked = Contacts n’est pas pour toi
ct-call = Appeler
ct-email = E-mail
ct-edit = Modifier
ct-phone = Téléphone
ct-met = Où on s’est rencontrés
ct-speciality = Spécialité
ct-interests = Centres d’intérêt
ct-notes = Notes
ct-organisation = Organisation
ct-role = Rôle
ct-tickets = Tickets
ct-added-by = Ajouté par
ct-shared = Partagé avec
ct-gave = Ce qu’ils ont donné
ct-yes = Comment ils ont dit oui
ct-together = Ce que nous avons fait ensemble
ct-ask = À qui demander
ct-there = Contacts sur place
ct-not-yet = Pas encore
ct-h-about = À propos
ct-h-years = Année par année
ct-h-how = Comment ils ont dit oui, ou à qui demander
ct-h-added-on = Ajouté le
ct-group-sponsoring = Sponsoring
ct-group-external-relations = Relations extérieures
ct-group-speakers = Intervenants
ct-group-engineers = Ingénieurs
ct-has-both = Lire et écrire : { $read }
ct-has-each = Lire : { $read }. Écrire : { $write }
ct-has-read = Lire : { $read }
ct-has-write = Écrire : { $write }
ct-has-anyone = Écrire : toute personne qui écrit des contacts
ct-has-read-anyone = Lire : { $read }. Écrire : toute personne qui écrit des contacts
ct-add-group = Ajouter un groupe
ct-name = Nom
ct-can-read = Qui peut lire
ct-can-write = Qui peut écrire
ct-anyone = Toute personne qui écrit des contacts
ct-delete-group = Supprimer
ct-group-no-name = Écris un nom
ct-group-taken = Il y a déjà un groupe appelé { $name }
ct-group-failed = Le groupe n’est pas enregistré. Ce que tu as écrit est toujours là. Réessaie. Erreur { $code }
ct-group-deleted = { $name } supprimé.
ct-group-not-deleted = Le groupe n’est pas supprimé. Réessaie. Erreur { $code }

# P7.05 A contact, P7.06 Add an entry
ct-saved = Enregistré
ct-add-note = Ajouter une note
ct-share-with = Partager avec
ct-share-someone = Partager avec quelqu’un
ct-delete = Supprimer
ct-keep = Garder
ct-readers = Ces personnes peuvent lire cette fiche. Seuls { $name } et les personnes qui écrivent dans ses groupes peuvent la modifier.
ct-readers-you = Ces personnes peuvent lire cette fiche. Seuls toi et les personnes qui écrivent dans ses groupes peuvent la modifier.
ct-readers-group = Ces personnes peuvent lire cette fiche. Seules les personnes qui écrivent dans ses groupes peuvent la modifier.
ct-note-empty = Écris la note
ct-delete-title = Supprimer { $name } ?
ct-delete-body = Les notes partent aussi, pour tout le monde. C’est irréversible.
ct-delete-only = La fiche disparaît pour tout le monde. C’est irréversible.
ct-delete-files = Les fichiers partent aussi, pour tout le monde. C’est irréversible.
ct-delete-all = Les notes et les fichiers partent aussi, pour tout le monde. C’est irréversible.
ct-not-deleted = Pas supprimé. Réessaie. Erreur { $code }
ct-not-shared = Non enregistré. Réessaie. Erreur { $code }
ct-gone = Cette fiche n’est pas là
ct-gone-body = Elle a été supprimée, ou elle n’est pas partagée avec toi. Erreur W-404
ct-back = Retour
ct-add-entry = Ajouter une fiche
ct-edit-entry = Modifier { $name }
ct-a-person = Une personne
ct-an-organisation = Une organisation
ct-name-must = Nom *
ct-no-group = Choisis un groupe
ct-about = Ce qu’ils font
ct-add-part = Ajouter une partie
ct-a-link = Un lien
ct-a-file = Un fichier
ct-a-date = Une date
ct-own-field = Ton propre champ
ct-what-it-is = Ce que c’est
ct-link = Lien
ct-file = Fichier
ct-file-limit = Jusqu’à { $n } Mo
ct-file-wait = Il s’envoie encore. Enregistre quand il est là
ct-file-not-opened = Le fichier ne s’est pas ouvert. Réessaie. Erreur { $code }
ct-date = Date
ct-own-value = Ce qu’il dit
ct-year = Année
ct-what = Quoi
ct-add-year = Ajouter une année
ct-year-wrong = Écris l’année, comme 2026
ct-year-what = Écris ce que c’était
ct-email-ending = Il manque la fin de cet e-mail, comme .dz
ct-email-whole = Écris l’e-mail en entier, comme nom@site.dz
ct-a-note = Une note
ct-your-note = Ta note, { $day }
ct-remove = Retirer { $name }
ct-nobody = Personne
ct-find-reader = Nom, nom d’utilisateur, matricule ou titre
ct-find-person = Nom, nom d’utilisateur ou numéro d’étudiant
ct-everyone = Tous les titulaires
ct-find-group = Trouver ou ajouter un groupe
ct-new-group = Ajouter « { $name } »
ct-new-group-who = Qui peut le lire se choisit dans Groupes
ct-form-offline = Tu es hors ligne. Ce que tu écris reste ici ; enregistre à ton retour en ligne
ct-not-saved = Non enregistré. Tout ce que tu as écrit est toujours là. Réessaie. Erreur { $code }

# P8.10 Your pictures and videos
mp-title = Tes photos et vidéos
mp-days = du { $from } au { $to }
mp-error-offline = Tes photos ne se sont pas chargées. Vérifie ta connexion et réessaie. Erreur { $code }
mp-error = Tes photos ne se sont pas chargées. Réessaie dans un instant. Erreur { $code }
mp-none = Tu n’es encore sur aucune photo

# Secrétariat : documents officiels (P7.07)
of-loading = Les documents chargent
of-options = Options du secrétariat
of-followed = Suivis
of-kept = Conservés
of-year = Année
of-sent-line = Envoyé le { $day }
of-kept-line = Conservé le { $day }
of-waiting = En attente
of-waiting-days = { $n ->
    [one] En attente depuis 1 jour
   *[other] En attente depuis { $n } jours
}
of-accepted = Accepté
of-refused = Refusé
of-limited = Tu vois les documents que tu as ajoutés.
of-none = Aucun document cette année
of-none-body = Scanne une demande quand tu la déposes, et suis sa réponse ici.
of-none-kept = Rien de conservé cette année
of-none-kept-body = Garde ici ce qui servira aux prochains bureaux, comme le matériel demandé en début d’année.
of-error = Les documents n’ont pas chargé
of-blocked = Le secrétariat ne t’est pas ouvert
of-gone = Ce document n’est pas là
of-gone-body = Il a été supprimé, ou tu ne peux pas voir les archives. Erreur W-404
of-remind = Écrire un rappel
of-update = Mettre à jour le statut
of-to = À
of-sent-by = Envoyé par
of-sent = Envoyé le
of-status = Statut
of-happened = Ce qui s’est passé
of-kept-by = Conservé par
of-kept-on = Conservé le
of-h-title = Document
of-add = Ajouter un document
of-edit = Modifier le document
of-title-must = Titre *
of-no-title = Donne-lui un titre
of-scan = Scanner avec la caméra
of-upload = Envoyer
of-follow = Suivre sa réponse
of-only-keep = Seulement le conserver
of-said = Ce qu’ils ont dit
of-answer-scan = Ajouter le scan de la réponse
of-kinds = une image ou un PDF
of-too-big = { $name } fait { $size } Mo, la limite est de { $n } Mo. Erreur F-413
of-too-big-phone = { $name } fait { $size } Mo, la limite est de { $n } Mo. Le scan par la caméra fait des fichiers plus légers. Erreur F-413
of-not-sent = Non envoyé. Réessaie. Erreur { $code }
of-uploading = { $n ->
    [one] Envoi de 1 page sur le Drive du club
   *[other] Envoi de { $n } pages sur le Drive du club
}
of-not-saved = Non enregistré. Tes scans et ton texte sont toujours là. Réessaie. Erreur { $code }
of-camera-opening = La caméra s’ouvre
of-camera-page = Page { $n }. Cadre le document
of-camera-take = Prendre
of-camera-done = { $n ->
    [one] Terminé, 1 page
   *[other] Terminé, { $n } pages
}
of-camera-blocked = La caméra est bloquée pour Wameedh
of-camera-blocked-body = Autorise-la dans les réglages de ton téléphone, puis réessaie. Ou envoie une photo du document.
of-camera-none = Aucune caméra trouvée
of-camera-none-body = Une autre application l’utilise peut-être. Réessaie, ou envoie une photo du document. Erreur Q-503
of-camera-again = Réessayer
of-page-of = Page { $i } sur { $n }
of-page-before = Page précédente
of-page-after = Page suivante
of-closer = Voir de plus près
of-pdf = Enregistrer en PDF
of-pdf-going = Le PDF se prépare
of-pdf-failed = Le PDF n’a pas été créé. Réessaie. Erreur { $code }
of-delete-ask = Supprimer ce document ?
of-delete-all = Ses scans et ce qui s’est passé partent aussi, pour tout le monde. C’est irréversible.
of-delete-scans = Ses scans partent aussi, pour tout le monde. C’est irréversible.
of-delete-happened = Ce qui s’est passé part aussi, pour tout le monde. C’est irréversible.
of-delete-only = Il disparaît pour tout le monde. C’est irréversible.
of-reminder-label = Rappel
of-copy = Copier
of-copied = Copié
of-mail = Ouvrir dans ta messagerie
of-club = club scientifique Wameedh
of-reminder =
    Bonjour,
    Le { $day }, nous avons déposé cette demande : { $title }. Nous n’avons pas encore eu de réponse. Pourriez-vous nous dire où elle en est ?
    Merci,
    { $name }


# Phase 9, Logistics
# P9.01 Inventory
inv-logistics = Logistique
inv-title = Inventaire
inv-loans = Prêts
inv-loans-out = Prêts, { $n } en cours
inv-categories = Catégories
inv-add = Ajouter un article
inv-more = Plus
inv-from-file = Ajouter depuis un fichier
inv-template = Télécharger le modèle
inv-list = Liste
inv-grid = Grille
inv-search = Rechercher
inv-category = Catégorie
inv-all = Tous
inv-stock = Stock
inv-any = Tous
inv-low = 1 ou moins
inv-stock-none = Aucun dans l’armoire
inv-lent = Prêtés
inv-lent-out = Prêtés
inv-lent-in = Rien de prêté
inv-code = Code
inv-name = Nom
inv-cabinet = Dans l’armoire
inv-how-many = Quantité
inv-description = Description
inv-photo = Photo
inv-here = { $n } dans l’armoire
inv-lent-n = { $n ->
    [one] { $n } prêté
   *[other] { $n } prêtés
  }
inv-count = { $n ->
    [one] { $n } article
   *[other] { $n } articles
  }
inv-item = Article
inv-of = { $here } sur { $total }
inv-lent-none = Aucun
inv-who = Qui l’a
inv-holder = { $name }, { $n }
inv-since = Depuis { $day }
inv-lend = Prêter
inv-open = Ouvrir
inv-edit = Modifier
inv-photo-options = Options de la photo
inv-photo-save = Enregistrer la photo
inv-photo-change = Changer la photo
inv-photo-remove = Retirer la photo
inv-photo-removed = Photo retirée
inv-photo-not-removed = La photo n’a pas été retirée. Réessaie. Erreur { $code }
inv-photo-not-saved = La photo n’a pas été enregistrée. Réessaie. Erreur { $code }
inv-photo-kinds = JPG, PNG ou HEIC
inv-nothing = Aucun article appelé { $q }
inv-nothing-add = Vérifie l’orthographe, ou ajoute-le.
inv-nothing-body = Vérifie l’orthographe, ou cherche par son code.
inv-no-match = Aucun article ne correspond
inv-no-match-body = Les filtres ne laissent rien à afficher.
inv-clear = Effacer les filtres
inv-error-title = L’inventaire ne s’est pas chargé
inv-error = Vérifie ta connexion et réessaie. Erreur { $code }
inv-offline = Hors ligne. Voici l’inventaire de { $at }. Les prêts et modifications attendent la connexion.
inv-none = Pas encore d’articles
inv-none-body = Ajoute-les un par un, ou plusieurs d’un coup depuis un tableau.
inv-none-here = Ce que le club possède s’affichera ici.

# P9.02 Article
it-history = Historique
it-write-off = Mettre au rebut
it-write-off-name = Mettre au rebut { $name }
it-write-off-n = Mettre { $n } au rebut
it-how-many = Combien
it-why = Pourquoi *
it-why-missing = Dis pourquoi, pour l’historique
it-left-after = Il en restera { $n } dans l’armoire. Ça reste dans l’historique.
it-written-off = { $n } mis au rebut. { $left ->
    [one] { $left } reste
   *[other] { $left } restent
  } dans l’armoire.
it-not-written-off = Non mis au rebut. Réessaie. Erreur { $code }
it-write-off-what = Les sort du stock pour de bon : cassés, perdus ou épuisés.
it-add-more = En ajouter
it-add-n = Ajouter { $n }
it-after-adding = Il y en aura { $n } dans l’armoire.
it-added-more = { $n ->
    [one] { $n } ajouté
   *[other] { $n } ajoutés
  }. { $here } dans l’armoire.
it-not-added = Non ajouté. Réessaie. Erreur { $code }
it-ev-added = { $n ->
    [one] Ajouté, { $n }
   *[other] Ajoutés, { $n }
  }
it-ev-counted = Recomptés, { $n }
it-ev-written-off = Mis au rebut, { $n }
it-ev-lent = { $n ->
    [one] { $n } prêté à { $who }
   *[other] { $n } prêtés à { $who }
  }
it-ev-lent-alone = Prêtés, { $n }
it-ev-back = { $who } en a rendu { $n }
it-ev-back-alone = Rendus, { $n }
it-ev-pardoned = { $who } n’a plus à en rendre { $n }
it-ev-pardoned-alone = Excusés, { $n }
it-ev-corrected = Corrigé : { $who } en a encore { $n }
it-ev-corrected-alone = Corrigé, { $n } encore dehors
it-ev-of = Reprise du { $day }
it-ev-undone = Retirés avec leur fichier, { $n }
it-ev-was = Il y en avait { $n }
it-ev-file = Depuis le fichier { $file }
it-ev-by = { $day }, par { $by }
it-ev-to = { $day }, à { $by }
it-history-error = L’historique ne s’est pas chargé
it-gone = Cet article n’est plus dans l’inventaire
it-gone-body = Quelqu’un l’a peut-être retiré.
it-to-inventory = Ouvrir l’inventaire

# P9.03 Ajouter ou modifier un article
itf-edit = Modifier { $name }
itf-photo-add = Ajouter une photo
itf-photo-take = Prendre une photo
itf-photo-choose = En choisir une
itf-photo-change = Changer
itf-photo-remove = Retirer
itf-photo-big = Cette photo fait { $mb } Mo. Photos jusqu’à { $n } Mo. Erreur F-413
itf-photo-kind = Choisis une photo JPG, PNG ou HEIC. Erreur F-415
itf-photo-stopped = La photo n’est pas arrivée. Ajoute-la encore. Erreur { $code }
itf-name = Nom *
itf-no-category = Aucune
itf-field-add = Ajouter un champ
itf-field-name = Nom du champ
itf-field-value = Son contenu
itf-field-remove = Retirer { $name }
itf-field-remove-new = Retirer le champ
itf-field-no-name = Donne un nom au champ
itf-field-names = Noms utilisés sur d’autres articles
itf-field-move = Déplacer { $name }
itf-field-move-new = Déplacer le champ
itf-cat-taken = { $name } existe déjà. Choisis-la dans Catégorie.
itf-add = Ajouter
itf-add-to = Ajouter à { $name }
itf-save = Enregistrer
itf-remove = Retirer l’article
itf-no-name = Donne-lui un nom
itf-too-long = { $n } lettres au plus
itf-name-taken = { $name } est déjà dans l’inventaire. Ouvre-le, ou change sa quantité là-bas.
itf-code-taken = { $name } utilise { $code }.
itf-same-code = { $code } est déjà { $other }. Ajouter met ces { $n } dans { $other } et abandonne le nom { $name }.
itf-same-code-bare = { $code } est déjà { $other }. Ajouter met ces { $n } dans { $other }.
itf-not-a-number = Un nombre seulement
itf-fewer = { $n ->
    [one] { $n } est prêté
   *[other] { $n } sont prêtés
  }
itf-failed = Non enregistré. Réessaie. Erreur { $code }
itf-added-to = { $n ->
    [one] { $n } ajouté
   *[other] { $n } ajoutés
  } à { $name }, { $code }. Le nom { $dropped } n’a pas été gardé.
itf-added-to-bare = { $n ->
    [one] { $n } ajouté
   *[other] { $n } ajoutés
  } à { $name }, { $code }.
itf-without-photo = { $name } est enregistré, sans sa photo. Ajoute-la encore depuis Modifier. Erreur { $code }
itf-remove-title = Retirer { $name } ?
itf-remove-lent = { $n ->
    [one] { $n } est prêté. Reprends-le d’abord, ou mets-le au rebut.
   *[other] { $n } sont prêtés. Reprends-les d’abord, ou mets-les au rebut.
  }
itf-open-loans = Ouvrir les prêts
itf-removed = { $name } retiré.
itf-not-removed = { $name } n’a pas été retiré. Réessaie. Erreur { $code }

# P9.08 Catégories
cat-add = Ajouter une catégorie
cat-new = Nouvelle catégorie
cat-name = Nom
cat-rename = Renommer
cat-rename-name = Renommer { $name }
cat-merge = Fusionner
cat-merge-name = Fusionner { $name }
cat-into = Dans
cat-merge-body = { $n ->
    [one] Son article passe dans { $into }, et { $name } disparaît.
   *[other] Ses { $n } articles passent dans { $into }, et { $name } disparaît.
  }
cat-merged = Fusionné. { $name } a { $n ->
    [one] { $n } article
   *[other] { $n } articles
  }.
cat-not-merged = { $name } n’a pas été fusionnée. Réessaie. Erreur { $code }
cat-remove = Retirer
cat-removed = { $name } retirée.
cat-empty = Aucun article
cat-no-name = Donne-lui un nom
cat-name-taken = { $name } existe déjà. Fusionner dedans plutôt ?
cat-code-taken = { $name } utilise { $code }.
cat-code-wrong = 2 à 4 lettres
cat-none = Pas encore de catégories
cat-none-body = Une catégorie regroupe des articles, et ses lettres commencent leurs codes, comme SEN-001 pour Capteurs.
cat-none-here = Les groupes où le club range ses articles s’afficheront ici.
cat-offline = Hors ligne. Voici les catégories de { $at }. Les modifications attendent la connexion.

# P2.02 to P2.04 Reviewing applications
apl-title = Candidatures
apl-count = { $n ->
    [one] { $n } candidature
   *[other] { $n } candidatures
}
apl-seats = { $n ->
    [one] { $n } place
   *[other] { $n } places
}
apl-accepted = { $n ->
    [one] { $n } acceptée
   *[other] { $n } acceptées
}
apl-applied = Candidature { $at }
apl-standing = Tout le monde
apl-is-sent = À lire
apl-is-waiting = Liste d’attente
apl-is-accepted = Acceptées
apl-is-declined = Refusées
apl-level = Niveau
apl-sort = Tri
apl-sort-oldest = Les plus anciennes d’abord
apl-sort-newest = Les plus récentes d’abord
apl-sort-name = Par nom
apl-machine = Semble écrit par une machine
apl-flagged = Le formulaire a signalé une des réponses
apl-several = Plusieurs choix
apl-selected = { $n ->
    [one] { $n } sélectionnée
   *[other] { $n } sélectionnées
}
apl-accept = Accepter
apl-accept-n = Accepter { $n }
apl-waiting = Liste d’attente
apl-decline = Refuser
apl-over = En accepter { $n } fait { $total } pour { $seats } places.
apl-decline-one = Refuser { $name }
apl-decline-many = Refuser { $n } personnes
apl-log-note = Note pour le journal
apl-add-message = Ajouter un message pour la personne
apl-message = Message que la personne voit
apl-before = Ateliers précédents
apl-free-on = Libre le { $day }
apl-free-all = Libre pour les { $n } séances
apl-free-yes = Oui, pas de cours à ce moment
apl-class-until = { $alone ->
    [yes] Non, cours jusqu’à { $until }
   *[other] { $day } : cours jusqu’à { $until }
 }
apl-away-until = { $alone ->
    [yes] Non, pas disponible jusqu’à { $until }
   *[other] { $day } : pas disponible jusqu’à { $until }
 }
apl-note = Note pour les autres personnes qui lisent
apl-note-save = Enregistrer la note
apl-note-failed = La note n’est pas enregistrée. Erreur { $code }
apl-told = La personne est prévenue
apl-not-told = La personne ne le sait pas encore
apl-done-accepted = { $n ->
    [one] { $n } personne acceptée. Elle n’est pas encore prévenue : son résultat attend dans Résultats à envoyer.
   *[other] { $n } personnes acceptées. Elles ne sont pas encore prévenues : leurs résultats attendent dans Résultats à envoyer.
}
apl-done-waiting = { $n ->
    [one] { $n } personne en liste d’attente. Elle n’est pas encore prévenue : son résultat attend dans Résultats à envoyer.
   *[other] { $n } personnes en liste d’attente. Elles ne sont pas encore prévenues : leurs résultats attendent dans Résultats à envoyer.
}
apl-done-declined = { $n ->
    [one] { $n } personne refusée. Elle n’est pas encore prévenue : son résultat attend dans Résultats à envoyer.
   *[other] { $n } personnes refusées. Elles ne sont pas encore prévenues : leurs résultats attendent dans Résultats à envoyer.
}
apl-nobody-accepted = Personne n’a été accepté. Rien n’a changé. Réessaie. Erreur { $code }
apl-not-saved = Ce n’est pas enregistré. Rien n’a changé. Réessaie. Erreur { $code }
apl-error = Les candidatures n’ont pas chargé
apl-none = Pas encore de candidatures
apl-closes = Les candidatures ferment { $day } à { $time }. Les premières s’affichent ici dès leur arrivée.
apl-come-here = Les premières s’affichent ici dès leur arrivée.
apl-closed = Les candidatures sont fermées.
apl-none-here = Personne ne correspond à ces filtres
apl-offline = Tu es hors ligne. Cette liste date de { $time } aujourd’hui. Les décisions attendent ton retour
apl-offline-now = Tu es hors ligne. Les décisions attendent ton retour
apl-add = Ajouter quelqu’un
apl-add-who = Qui
apl-add-other = Quelqu’un d’autre
apl-add-for = Le formulaire, pour { $name }
apl-add-fill = Remplir le formulaire
apl-add-skip = Ajouter sans le formulaire
apl-add-yes = Ajouter
apl-add-already = { $name } est déjà dans la liste.
apl-add-failed = { $name } n’est pas dans la liste. Réessaie. Erreur { $code }
apl-added = { $name } est dans la liste, comme après une candidature.
apl-by = Dans la liste grâce à { $name }
apl-by-without = Dans la liste grâce à { $name }, sans le formulaire
mw-next = Séance { $n } { $day }
mw-accepted = { $accepted ->
    [one] { $accepted } admission sur { $all }
   *[other] { $accepted } admissions sur { $all }
 }
mw-applications = Candidatures
mw-n-groups = { $n ->
    [one] { $n } groupe
   *[other] { $n } groupes
}
mw-n-instructors = { $n } pour l’encadrement
mw-applied = { $n }
mw-n-accepted = { $n ->
    [one] { $n } admission
   *[other] { $n } admissions
 }
mw-n-waiting = { $n } sur la liste d’attente
mw-nobody = Personne pour l’instant
mw-edit = Modifier l’atelier
mw-error = Cet atelier n’a pas chargé
apl-op-has = contient
apl-where = Afficher si
apl-question = Question
apl-name = Nom
apl-applied-on = Candidature
apl-match = { $n } sur { $all } correspondent
apl-show = Afficher { $n } sur { $all }
apl-filter-sort = Filtrer et trier
apl-sort-by = Trier par
apl-by-oldest = Date, les plus anciennes d’abord
apl-by-newest = Date, les plus récentes d’abord
apl-by-name = Nom
apl-by-answers = { $n ->
    [0] Par réponses
   *[other] Par réponses ({ $n })
 }
apl-table = Tableau
apl-one-by-one = Une par une
apl-none-match = Personne ne correspond à ces conditions.
apl-pick = Sélectionner
apl-done-told = { $n ->
    [one] { $n } décision prise. Le résultat est dans sa boîte, et part par e-mail.
   *[other] { $n } décisions prises. Les résultats sont dans leurs boîtes, et partent par e-mail.
 }

# P2.19 Results to send
rs-title = Résultats à envoyer
rs-hold = Retenir les résultats jusqu’à l’envoi
rs-accepted = Acceptés, { $n }
rs-waiting = Liste d’attente, { $n }
rs-declined = Non acceptés, { $n }
rs-accepted-short = Acceptés, { $n }
rs-waiting-short = En attente, { $n }
rs-declined-short = Non, { $n }
rs-to-accepted = Message aux acceptés
rs-to-waiting = Message à la liste d’attente
rs-to-declined = Message aux non-acceptés
rs-only-accepted = Envoyer aux acceptés seulement
rs-only-waiting = Envoyer à la liste d’attente seulement
rs-only-declined = Envoyer aux non-acceptés seulement
rs-line = Envoyé dans leur boîte et par e-mail. {"{"}prénom{"}"} et les autres champs se remplissent pour chacun.
rs-line-short = Envoyé dans leur boîte et par e-mail.
rs-ones = Message pour { $name }
rs-ones-line = Ce message est pour { $name } uniquement. Envoyé dans sa boîte et par e-mail.
rs-own = Message personnel
rs-place = N° { $n } sur la liste d’attente
rs-subject = Objet
rs-message = Message
rs-insert = Insérer un champ
rs-field-first-name = prénom
rs-field-full-name = nom complet
rs-field-place = numéro
rs-name-first-name = Prénom
rs-name-full-name = Nom complet
rs-name-place = Numéro sur la liste d’attente
rs-preview = Aperçu pour { $name }
rs-preview-short = Aperçu
rs-write = Revenir au texte
rs-use-group = Utiliser le message du groupe
rs-save = Enregistrer
rs-none-sent = { $n } décidés, aucun envoyé
rs-to-send = { $n } à envoyer
apl-to-send = { $n ->
    [one] 1 résultat à envoyer
   *[other] { $n } résultats à envoyer
 }
rs-sending = Envoi de { $n } sur { $all } ; tu peux quitter cet écran
rs-nothing-left = Plus rien à envoyer
rs-emails-again = { $n ->
    [one] 1 e-mail à renvoyer
   *[other] { $n } e-mails à renvoyer
 }
rs-emails-later = { $n } e-mails envoyés, { $later } demain
rs-emails-left = { $n ->
    [one] 1 e-mail restant à envoyer
   *[other] { $n } e-mails restants à envoyer
 }
rs-send = { $n ->
    [one] Envoyer 1 résultat
   *[other] Envoyer { $n } résultats
 }
rs-send-again = { $n ->
    [one] Renvoyer l’e-mail
   *[other] Renvoyer les { $n }
 }
rs-send-rest = { $n ->
    [one] Envoyer le dernier e-mail
   *[other] Envoyer les { $n } e-mails restants
 }
rs-sent = { $n ->
    [one] 1 résultat envoyé dans la boîte et par e-mail.
   *[other] { $n } résultats envoyés dans les boîtes et par e-mail.
 }
rs-not-emailed = { $n ->
    [one] 1 e-mail n’est pas parti. Tout le monde a reçu le résultat dans sa boîte. Erreur N-500
   *[other] { $n } e-mails ne sont pas partis. Tout le monde a reçu le résultat dans sa boîte. Erreur N-500
 }
rs-limit = Gmail envoie jusqu’à 500 e-mails par jour. Les { $n } derniers partent dans la matinée ; tout le monde a déjà le résultat dans sa boîte.
rs-not-sent = Les résultats ne sont pas partis. Personne n’a été prévenu. Erreur { $code }
rs-emails-stopped = Certains e-mails ne sont pas encore partis. Tout le monde a reçu le résultat dans sa boîte. Erreur { $code }
rs-not-saved = Ce n’est pas enregistré. Erreur { $code }
rs-error = Les résultats n’ont pas chargé
rs-empty = Rien à envoyer pour l’instant
rs-empty-body = Les décisions prises dans Candidatures attendent ici.
rs-none-here = Personne dans ce groupe.
rs-hello = Bonjour {"{"}prénom{"}"},
rs-room = salle { $room }
rs-the-team = L’équipe ateliers de Wameedh
rs-see-you = À bientôt,
    L’équipe ateliers de Wameedh
rs-accepted-subject = Candidature acceptée : { $name }
rs-accepted-words = Ta candidature à { $name } est acceptée. Ton ticket est dans l’app ; montre-le à l’entrée le { $first }.
rs-accepted-words-soon = Ta candidature à { $name } est acceptée. Ton ticket est dans l’app ; montre-le à l’entrée.
rs-waiting-subject = { $name } : liste d’attente
rs-waiting-words = Les places sont pleines pour l’instant. Tu es numéro {"{"}numéro{"}"} sur la liste d’attente ; si une place se libère pour toi, on te prévient tout de suite.
rs-declined-subject = { $name }
rs-declined-words = Nous avions { $applied } candidatures pour { $seats } places, nous n’avons donc pas pu te prendre cette fois. Les prochains ateliers apparaissent dans l’app dès leur ouverture.
rs-declined-words-few = Nous n’avons pas pu te prendre cette fois. Les prochains ateliers apparaissent dans l’app dès leur ouverture.
apl-add-condition = Ajouter une condition

# P2.05 Groups and teams
gr-title = Groupes et encadrement
gr-teams = Équipes
gr-teams-of = Groupe { $name }, équipes
gr-group = Groupe { $name }
gr-group-in = groupe { $name }
gr-team = Équipe { $name }
gr-class = groupe { $name }
gr-line = { $name }. Acceptés : { $n }
gr-line-left = { $name }. Acceptés : { $n }, sans groupe : { $left }
gr-team-line = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
 }
gr-team-line-left = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
 }, sans équipe : { $left }
gr-of = { $n } sur { $all }
gr-mentor-is = Mentor : { $name }
gr-no-mentor = Pas encore de mentor
gr-shuffle = Mélanger
gr-add-group = Ajouter un groupe
gr-add-team = Ajouter une équipe
gr-remove-teams = Supprimer les équipes
gr-remove-all = Supprimer toutes ces équipes ?
gr-remove-all-body = Leurs noms et leurs mentors partent avec elles. Les personnes restent.
gr-remove-team = Supprimer cette équipe
gr-none = Sans groupe
gr-none-team = Sans équipe
gr-tap = Clique sur un nom pour le mettre dans : { $name }
gr-tap-phone = Touche un nom pour le mettre dans : { $name }
gr-choose = Clique sur un groupe, puis sur les noms à y mettre
gr-choose-team = Clique sur une équipe, puis sur les noms à y mettre
gr-choose-phone = Choisis un groupe ci-dessus, puis touche les noms à y mettre
gr-choose-team-phone = Choisis une équipe ci-dessus, puis touche les noms à y mettre
gr-into = Mettre des personnes dans
gr-more = { $n } de plus
gr-split = Diviser en équipes
gr-open-teams = Équipes
gr-lock = Verrouiller dans : { $name }
gr-unlock = Déverrouiller de : { $name }
gr-move = Déplacer vers : { $name }
gr-put = Mettre dans : { $name }
gr-out = Retirer du groupe
gr-out-team = Retirer de l’équipe
gr-locked = Verrouillé : Mélanger laisse cette personne ici
gr-menu = Options pour { $name }
gr-moved = C’est fait.
gr-left-out = { $n ->
    [one] { $n } personne n’a pas de place : tout est plein.
   *[other] { $n } personnes n’ont pas de place : tout est plein.
 }
gr-not-saved = Ce n’est pas enregistré. Rien n’a changé. Réessaie. Erreur { $code }
gr-error = Les groupes n’ont pas chargé
gr-nobody = Personne n’est encore accepté
gr-nobody-body = Les groupes se remplissent quand tu acceptes des personnes dans Candidatures.
gr-open-applications = Ouvrir les candidatures
gr-no-teams = Aucune équipe
gr-no-teams-body = Les équipes sont facultatives. Fais-en pour des compétitions ou des projets, chacune avec un mentor.
gr-make-teams = Créer des équipes
gr-per-team = Personnes par équipe
gr-name = Nom
gr-mentor = Mentor
gr-other-mentor = Quelqu’un d’autre
gr-people = Personnes
gr-people-help = Mélanger la remplit jusqu’à ce nombre.

## P4.01 Certificate design
cd-title = Modèle de certificat
cd-standard = Standard
cd-own = Notre modèle
cd-save = Enregistrer
cd-preview = Aperçu avec
cd-longest = Le nom le plus long
cd-arabic = En arabe
cd-picture = Un certificat pour { $name }
cd-replace = Remplacer
cd-keep = Garder l’actuel
cd-a4 = A4
cd-mb = { $n } Mo
cd-kb = { $n } Ko
cd-name = Champ du nom
cd-text = Zone de texte
cd-image = Zone d’image
cd-mark = Logo
cd-rule = Trait
cd-code = Code
cd-workshop-line = Ligne de l’atelier
cd-line-1 = Ligne 1
cd-line-2 = Ligne 2, si le nom est long
cd-font = Police
cd-font-style = Style
cd-upload-font = Importer une police
cd-upload-font-line = TTF, OTF ou WOFF. Gardée pour tous les certificats
cd-bundled = Incluse
cd-font-by = Importée par { $by }, { $n ->
    [one] 1 style
   *[other] { $n } styles
}
cd-font-styles = { $n ->
    [one] 1 style
   *[other] { $n } styles
}
cd-size = Taille
cd-colour = Couleur
cd-type-size = Écrire une taille
cd-type-percent = Écrire un nombre
cd-align = Place des mots
cd-start = Début
cd-centre = Centre
cd-end = Fin
cd-long = Quand le nom est trop long
cd-long-two = Ligne 2
cd-long-shrink = Réduire
cd-long-both = Ligne 2, puis réduire
cd-between-lines = Interligne
cd-smallest = Taille minimale
cd-others = Autres zones
cd-add-text = Ajouter un texte
cd-add-image = Ajouter une image
cd-remove = Retirer cette zone
cd-zones = Zones
cd-add-name = Ajouter le nom
cd-add-qr = Ajouter le QR
cd-add-code = Ajouter le code
cd-no-check = Sans le QR ni le code, rien sur le papier ne mène à sa page de vérification
cd-qr-near = Trop proche de la page derrière : les téléphones risquent de ne pas le lire
cf-used = Sur ce modèle
cf-light = Clair et foncé
cf-take = Prendre une couleur de la page
cf-pick = Choisir une couleur
cf-done = Terminé
cd-new-text = Ton texte
cd-text-label = Texte
cd-insert = Insérer un champ
cd-fields = Champs : {"{first name}, {name}, {workshop}, {month}, {role}, {team}, {president}"}. Sélectionne des mots pour changer leur style
cd-field-first-name = Prénom
cd-field-name = Nom
cd-field-workshop = Atelier
cd-field-month = Mois
cd-field-role = Rôle
cd-field-team = Équipe
cd-field-president = Présidence
cd-spacing = Espace des lettres
cd-spacing-short = Espacement
cd-line-height = Interligne
cd-style = Style des mots
cd-bold = Gras
cd-italic = Italique
cd-underline = Souligné
cd-drop = Dépose le modèle ici
cd-drop-line = PDF, PNG, JPG ou SVG, A4, 20 Mo au plus
cd-choose = Choisir un fichier
cd-uploading = Envoi de { $name }
cd-of = { $done } sur { $all }
cd-wrong-kind = { $name } ne convient pas. Exporte-le en PDF, PNG, JPG ou SVG. Erreur F-415
cd-too-large = Ce fichier fait { $size }. La limite est de 20 Mo. Erreur F-413
cd-not-a4 = Ce modèle fait { $w } × { $h }, pas A4. Il serait étiré. Erreur F-422
cd-stopped = L’envoi s’est arrêté. Vérifie ta connexion et réessaie. Erreur F-500
cd-fit = L’adapter à l’A4
cd-upload-another = En envoyer un autre
cd-place = Placer le nom et le QR
cd-landscape = A4 paysage, { $w } × { $h } px, { $size }
cd-inside-a4 = Entier dans l’A4, { $w } × { $h } px, { $size }
cd-not-saved = Cela n’a pas marché. Tes changements sont toujours là. Erreur { $code }
cd-error = Le modèle de certificat ne s’est pas chargé
cd-none = Pas encore de modèle
cd-none-line = Le modèle de cet atelier n’a pas été envoyé.
cd-p-name = Nom
cd-p-file = Fichier du modèle
cd-p-long = Noms longs
cd-p-two = Deux lignes
cd-p-both = Deux lignes, puis réduire
cd-p-zones = Zones
cd-before = Reprendre un modèle existant
cd-also = Aussi utilisé par { $what }. Ce qui change ici change là aussi
cd-on-pc = À modifier sur un ordinateur

## P4.10 Certificates, designs
cs-upload = Importer un modèle
cs-new = Nouveau modèle
cs-name = Nom du modèle
cs-by = Envoyé par { $by }, { $day }
cs-uploaded = Envoyé le { $day }
cs-used-one = Utilisé par { $what }
cs-used = Utilisé par { $n ->
    [one] 1 atelier
   *[other] { $n } ateliers
}
cs-error = Les modèles ne se sont pas chargés

## P2.06 Scanner, P2.07 Check in by hand, P2.08 Attendance
dr-head = { $name }, séance { $n }. { $in } sur { $all } présents
dr-of = { $n } sur { $seats }
dr-accepted = Candidature acceptée
dr-not-accepted = Candidature non acceptée
dr-in = Pointage fait, { $time }
dr-already = Pointage déjà fait à { $time }
dr-not-in-workshop = Pas de candidature acceptée à cet atelier.
dr-place = { $place } sur la liste d’attente.
dr-other-group = Dans { $group }, pas celui-ci.
dr-saved = Enregistré sur ce téléphone. { $n ->
    [one] 1 pointage
   *[other] { $n } pointages
} en attente d’envoi.
dr-saved-pc = Enregistré sur cet ordinateur. { $n ->
    [one] 1 pointage
   *[other] { $n } pointages
} en attente d’envoi.
dr-unknown = Ce n’est pas un QR de membre Wameedh
dr-unknown-body = Erreur Q-400
dr-member = Un membre Wameedh
dr-not-listed = Absent de la liste des acceptés de cet appareil. Sans connexion, impossible de vérifier le nom.
dr-not-listed-at = Absent de la liste des acceptés enregistrée à { $time }. Sans connexion, impossible de vérifier le nom.
dr-anyway = Laisser entrer quand même
dr-here-today = Pointer ici, pour aujourd’hui
dr-move = Déplacer vers le groupe { $name }
dr-point = Vise un QR de membre
dr-hold = Présente un QR de membre à la caméra
dr-or-type = Tu peux aussi taper un code ou choisir dans la liste.
dr-or-hand = Ou pointe à la main.
dr-blocked-phone = Autorise-la dans les réglages de ton téléphone, puis réessaie. Ou tape un code, ou choisis dans la liste.
dr-blocked-pc = Autorise-la dans les réglages de caméra de cet ordinateur, puis réessaie. Ou pointe à la main.
dr-missing-phone = Une autre application l’utilise peut-être. Tape un code, ou choisis dans la liste. Erreur Q-503
dr-missing-pc = Branche une webcam, ou pointe à la main. Erreur Q-503
dr-type = Taper un code
dr-list = Liste des acceptés
dr-by-hand = Pointer à la main
dr-scan-title = Scanner avec la caméra
dr-scan-pc = Scanner avec la caméra de cet ordinateur
dr-options = Plus pour le pointage
dr-number = Numéro de membre
dr-number-help = Sur sa carte, sous le QR : W-0142
dr-check-in = Pointer
dr-check-in-who = Pointer { $name }
dr-reason = Raison, facultative
dr-reason-sample = Téléphone déchargé
dr-done = { $name } : pointage fait, { $time }
dr-search = Nom, numéro, carte ou téléphone
dr-no-match = Personne ne correspond à « { $words } »
dr-no-match-body = Vérifie l’orthographe, ou cherche par carte d’étudiant ou téléphone.
dr-no-match-offline = Vérifie l’orthographe. Hors ligne, seule la liste des acceptés est cherchée, par nom, nom d’utilisateur ou numéro de membre.
dr-offline-at = Tu es hors ligne. Recherche dans la liste des acceptés enregistrée à { $time }. Les pointages se synchronisent à ton retour
dr-offline = Tu es hors ligne. Recherche dans la liste des acceptés. Les pointages se synchronisent à ton retour
dr-nobody = Personne n’est encore accepté
dr-nobody-body = Les candidatures acceptées s’affichent ici.
dr-loading = Lecture de la liste des acceptés
dr-error = La liste des acceptés n’a pas chargé
dr-no-session = Pas encore de séance
dr-no-session-body = Ajoute-en une dans Modifier l’atelier, puis pointe ici.
dr-which-group = À la porte de quel groupe es-tu ?
dr-any-group = Tout le monde
dr-any-group-body = Une seule porte pour tous les groupes
dr-change-group = Changer de groupe
dr-to-sync = { $n ->
    [one] 1 modification en attente de synchronisation. Elle part
   *[other] { $n } modifications en attente de synchronisation. Elles partent
} à ton retour en ligne.
dr-not-sent = { $n ->
    [one] 1 modification n’est pas encore enregistrée. Elle reste
   *[other] { $n } modifications ne sont pas encore enregistrées. Elles restent
} sur cet appareil. Erreur { $code }
dr-attendance = Présences
dr-attendance-error = Les présences n’ont pas chargé
dr-session = Séance { $n }
dr-sessions = Séances
dr-present = Présence
dr-absent = Absence
dr-justified = Absence justifiée
dr-justified-absence = Absence justifiée
dr-awaited = Pas encore de pointage
dr-let-in = Entrée acceptée à la porte
dr-because = { $what } : { $reason }
dr-clear = Annuler ce qui est noté
dr-n-present = { $n ->
    [one] { $n } présent
   *[other] { $n } présents
}
dr-n-absent = { $n ->
    [one] { $n } absent
   *[other] { $n } absents
}
dr-n-justified = { $n ->
    [one] { $n } justifié
   *[other] { $n } justifiés
}
dr-n-awaited = { $n } pas encore là
dr-starts-at = La séance { $n } commence { $day } à { $time }
dr-starts = La séance { $n } a lieu { $day }
dr-starts-body = Les présences se remplissent avec les pointages, à l’arrivée.
dr-export = Exporter en PDF ou CSV
dr-col-name = Nom
dr-col-group = Groupe
dr-today = aujourd’hui
dr-tomorrow = demain
dr-list-error = Le pointage n’a pas chargé
dr-list-none = Aucun atelier où pointer
dr-list-none-body = Un atelier publié avec une date s’affiche ici.
mw-came = Séance { $n } : { $present ->
    [one] { $present } présent
   *[other] { $present } présents
}
mw-came-none = Rien pour l’instant

# P2.09 Message aux personnes d’un atelier
wms-title = Message
wms-row = Écrire aux participants
wms-to = À
wms-accepted = Toutes les personnes acceptées ({ $n })
wms-present = Présence enregistrée ({ $n })
wms-not-yet = Acceptées, pas encore arrivées ({ $n })
wms-person = Une personne
wms-picked = { $n ->
    [one] La personne sélectionnée
   *[other] Les { $n } personnes sélectionnées
 }
wms-who = Qui
wms-find = Nom
wms-body = Message
wms-write = Écris le message
wms-send = Envoyer
wms-send-n = { $n ->
    [one] Envoyer à 1 personne
   *[other] Envoyer à { $n } personnes
}
wms-sent-n = { $n ->
    [one] Envoyé à 1 personne, dans sa boîte
   *[other] Envoyé à { $n } personnes, dans leur boîte
}
wms-not-sent = Le message n’est pas parti. Il est toujours là. Réessaie. Erreur { $code }
wms-nobody = Il n’y a personne dans ce groupe pour l’instant. Choisis-en un autre
wms-untold = { $n ->
    [one] 1 personne acceptée n’est pas comptée : son résultat n’est pas encore envoyé
   *[other] { $n } personnes acceptées ne sont pas comptées : leurs résultats ne sont pas encore envoyés
}
wms-sent = Envoyés
wms-none = Aucun message envoyé pour l’instant.
wms-to-accepted = À toutes les personnes acceptées
wms-to-present = Aux personnes présentes
wms-to-not-yet = Aux personnes pas encore arrivées
wms-to-one = À { $name }
wms-to-picked = Aux personnes sélectionnées
wms-to-gone = À une personne
wms-reached = { $n ->
    [one] Reçu par 1 personne
   *[other] Reçu par { $n } personnes
}
wms-by = Envoyé par { $name }
wms-error = Les messages n’ont pas chargé

rm-title = Rappels
rm-day = Un jour avant chaque séance
rm-hour = Une heure avant chaque séance
rm-line-both = Un jour et une heure avant chaque séance
rm-line-day = Un jour avant chaque séance
rm-line-hour = Une heure avant chaque séance
rm-line-none = Aucun automatique
rm-next = Prochain
rm-both = { $first } et { $second }
rm-none = Plus de rappel avant elle
rm-now = Envoyer un rappel maintenant
rm-over = Il ne reste aucune séance.
rm-nobody = Personne n’est encore attendu à cette séance.
rm-sent = { $n ->
    [one] Rappel envoyé à { $n } personne pour la séance { $session }
   *[other] Rappel envoyé à { $n } personnes pour la séance { $session }
}
rm-not-sent = Le rappel n’a pas été envoyé. Réessaie. Erreur { $code }
rm-not-changed = Ce n’est pas enregistré. Réessaie. Erreur { $code }
rm-error = Les rappels n’ont pas été chargés
rm-sheet = Rappel
rm-sheet-error = Le rappel n’a pas été chargé
rm-title-at = { $name }, { $day } à { $time }
rm-in = Séance { $n } en { $room }.
rm-note = Mot pour les organisateurs, facultatif
rm-thanks = Merci. Les organisateurs voient que tu viens.
rm-sorry = Merci. Les organisateurs voient que tu ne peux pas venir.
rm-change = Changer ma réponse
rm-waits = Tu es hors ligne. Ta réponse partira à ton retour
rm-not-saved = Ta réponse n’est pas enregistrée. Réessaie. Erreur { $code }
rm-too-late = Cette séance a commencé.

tm-title = Équipe de l’atelier
tm-count = { $n ->
    [0] Personne encore
    [one] { $n } personne
   *[other] { $n } personnes
}
tm-lead-in = { $name }. Ajoute par nom d’utilisateur, e-mail ou téléphone.
tm-lead-in-view = { $name }
tm-row = { $name }. { $part }
tm-and = { $first } et { $last }
tm-lead = Responsable
tm-lead-line = A tous les pouvoirs de cet atelier et les donne aux autres
tm-instructor = Encadrement
tm-instructor-in = encadrement
tm-instructor-of = { $n ->
    [one] Encadre le groupe { $groups }
   *[other] Encadre les groupes { $groups }
}
tm-instructor-of-in = { $n ->
    [one] encadre le groupe { $groups }
   *[other] encadre les groupes { $groups }
}
tm-teacher = Enseignement
tm-teacher-in = enseignement
tm-organiser = Organisation
tm-organiser-in = organisation
tm-volunteer = Bénévole
tm-volunteer-in = bénévole
tm-sessions = { $n ->
    [one] séance { $sessions }
   *[other] séances { $sessions }
}
tm-mentor = { $n ->
    [one] Mentor de l’équipe { $teams }
   *[other] Mentor des équipes { $teams }
}
tm-mentor-in = { $n ->
    [one] mentor de l’équipe { $teams }
   *[other] mentor des équipes { $teams }
}
tm-all-powers = Tous les pouvoirs de l’atelier
tm-view-only = { $power } (voir seulement)
tm-add = Ajouter quelqu’un
tm-add-yes = Ajouter
tm-who = Nom d’utilisateur, e-mail ou téléphone
tm-part = Son rôle
tm-no-part = Rien de particulier
tm-own = Autre chose
tm-own-words = Avec tes mots
tm-groups = Groupes
tm-all-groups = Tous les groupes
tm-all-sessions = Toutes les séances
tm-powers = Pouvoirs pour cet atelier
tm-no-empower = Ses pouvoirs sont donnés par le responsable de l’atelier ou l’admin de l’app.
tm-remove = Retirer de l’équipe
tm-remove-ask = Retirer { $name } de l’équipe ?
tm-remove-body = { $name } perd ses pouvoirs pour { $workshop }.
tm-remove-mentor = { $name } perd ses pouvoirs pour { $workshop }. Son équipe n’a plus de mentor tant que tu n’en choisis pas un.
tm-remove-yes = Retirer
tm-not-saved = Ce n’est pas enregistré. Rien n’a changé. Réessaie. Erreur { $code }
tm-error = L’équipe n’a pas été chargée
tm-none = Personne dans l’équipe pour l’instant
tm-none-body = Ajoute qui enseigne, organise ou aide à l’entrée.

act-title = Activité
act-none = Rien pour l’instant
act-none-body = Les changements de cet atelier s’affichent ici : décisions, présences, équipe et certificats.
act-error = L’activité n’a pas été chargée
act-older = Afficher les plus anciens
act-older-error = Les plus anciens n’ont pas été chargés. Réessaie. Erreur { $code }
act-app = L’app
act-people = { $n ->
    [one] 1 personne
   *[other] { $n } personnes
}
act-published = { $by } a publié l’atelier
act-archived = { $by } a archivé l’atelier
act-unarchived = { $by } a sorti l’atelier des archives
act-changed = { $by } a modifié { $parts }
act-part-name = le nom
act-part-words = la description
act-part-picture = l’image
act-part-audience = le public
act-part-room = la salle habituelle
act-part-seats = les places
act-part-closing = la clôture des candidatures
act-part-reminders = les rappels
act-part-other = l’atelier
act-session-added = { $by } a ajouté la séance { $n }
act-session-removed = { $by } a supprimé la séance { $n }
act-session-moved = { $by } a déplacé la séance { $n } : { $place }
act-session-changed = { $by } a modifié la séance { $n }
act-accepted = { $by } a accepté { $who }
act-waiting = { $by } a mis { $who } sur la liste d’attente
act-declined = { $by } a refusé { $who }
act-applicant-added = { $by } a ajouté { $who } aux candidatures
act-results-sent = { $by } a envoyé les résultats à { $who }
act-present = { $by } a noté la présence de { $who } à la séance { $n }
act-absent = { $by } a noté l’absence de { $who } à la séance { $n }
act-justified = { $by } a noté l’absence justifiée de { $who } à la séance { $n }
act-unmarked = { $by } a effacé la présence de { $who } à la séance { $n }
act-message = { $by } a envoyé un message à { $who }
act-reminder = { $by } a envoyé un rappel de la séance { $n } à { $who }
act-design = { $by } a changé le modèle de certificat
act-certificate-added = { $by } a ajouté un certificat pour { $who }
act-certificate-confirmed = { $by } a confirmé le certificat de { $who }
act-certificate-withdrawn = { $by } a retiré le certificat de { $who }
act-team-added = { $by } a ajouté { $who } à l’équipe
act-team-removed = { $by } a retiré { $who } de l’équipe
act-team-leads = { $by } a confié l’atelier à { $who }
act-team-led = { $by } a retiré la responsabilité de l’atelier à { $who }
act-team-changed = { $by } a changé le rôle de { $who } dans l’équipe
act-team-powers = { $by } a changé les pouvoirs de { $who }
act-email = { $by } a envoyé un e-mail à { $who }

em-title = E-mail
em-from = De
em-by-filter = Par filtre : { $filter } ({ $n })
em-selected = { $n } choisis dans Candidatures
em-selected-names = { $n } choisis dans Candidatures : { $names }
em-first-name = Commencer par le prénom de chacun
em-first-name-line = « Bonjour Amina, » au lieu de « Bonjour, »
em-no-subject = Écris un objet
em-nobody = Personne n’est sélectionné. Choisis d’abord des personnes ou un filtre dans la liste
em-send = Envoyer
em-send-n = { $n ->
    [one] Envoyer 1 e-mail
   *[other] Envoyer { $n } e-mails
}
em-sent-n = { $n ->
    [one] Envoyé à 1 personne.
   *[other] Envoyé à { $n } personnes, un e-mail chacune.
}
em-going = Envoi : { $n } sur { $all }. Quitter cette page ne les arrête pas
em-to-line = À : { $to }
em-refused = { $n ->
    [one] 1 e-mail n’est pas parti. Erreur N-500
   *[other] { $n } e-mails ne sont pas partis. Erreur N-500
}
em-later = { $n ->
    [one] La limite quotidienne de Gmail est atteinte. 1 e-mail attend et part demain matin. Erreur N-500
   *[other] La limite quotidienne de Gmail est atteinte. { $n } e-mails attendent et partent demain matin. Erreur N-500
}
em-waiting = { $n ->
    [one] 1 e-mail reste à envoyer
   *[other] { $n } e-mails restent à envoyer
}
em-again = Les renvoyer
em-not-sent = Les e-mails ne sont pas partis. Réessaie. Erreur { $code }
em-stopped = Des e-mails ne sont pas encore partis. Ils partent demain matin. Erreur { $code }
em-error = Les envois précédents n’ont pas été chargés
em-these = Écrire à ces { $n } personnes
em-attach = Joindre un fichier
em-file-wait = Le fichier est encore en cours d’envoi. Envoie l’e-mail une fois qu’il est là
em-with-file = Fichier : { $name }
# P2.12 Who's coming
wc-title = Qui vient
wc-cant = Ne peuvent pas venir
wc-waiting = Liste d’attente
wc-free = Libérer la place
wc-let-in = Faire entrer
wc-n-coming = { $n ->
    [one] { $n } vient
   *[other] { $n } viennent
}
wc-n-cant = { $n ->
    [one] { $n } ne peut pas
   *[other] { $n } ne peuvent pas
}
wc-n-silent = { $n } sans réponse
wc-goes-today = Les rappels partent à { $time } aujourd’hui
wc-goes = Les rappels partent { $day } à { $time }
wc-no-reminder = Plus de rappel avant la prochaine séance
wc-none = Pas encore de réponse
wc-none-body = Elles arrivent après le rappel, un jour avant.
wc-none-any = Elles arrivent après un rappel.
wc-free-title = Libérer la place de { $name } ?
wc-free-body = { $n ->
    [one] Cette personne perd sa place dans l’atelier et reçoit un mot dans sa boîte de réception.
   *[other] Cette personne perd sa place dans les { $n } séances et reçoit un mot dans sa boîte de réception.
}
wc-free-next = Tu choisis qui la prend dans la liste d’attente.
wc-free-nobody = Personne n’est sur la liste d’attente.
wc-freed = Place libérée. Choisis qui la prend dans la liste d’attente
wc-freeing = La place de { $name } est libre.
wc-letting = { $name } reçoit une place.
wc-seats-free = { $n ->
    [one] 1 place est libre
   *[other] { $n } places sont libres
}
wc-freed-nobody = Place libérée. Personne n’est sur la liste d’attente
wc-in = { $name } a une place, avec un mot dans sa boîte de réception et un e-mail
wc-in-over = { $name } a une place, avec un mot dans sa boîte de réception et un e-mail. { $accepted } personnes acceptées pour { $seats } places
wc-not-freed = La place de { $name } n’a pas été libérée. Réessaie. Erreur { $code }
wc-not-in = { $name } n’a pas eu la place. Réessaie. Erreur { $code }
wc-error = Les réponses n’ont pas été chargées
st-freed = Ta place a été libérée
st-freed-body = Tu ne pouvais pas venir, elle est libre pour quelqu’un d’autre.
act-seat-freed = { $by } a libéré la place de { $who }
act-let-in = { $by } a fait entrer { $who } depuis la liste d’attente
apl-past-came = { $name } : présence { $came } sur { $held }
apl-past-absent = { $name } : place obtenue, absence
apl-past-justified = { $name } : place obtenue, absence justifiée
apl-never-came = { $n ->
    [one] Une place obtenue en { $year }, sans venir
    [2] Deux places obtenues en { $year }, sans venir
   *[other] { $n } places obtenues en { $year }, sans venir
}


# P7.09 Timetables and the year calendar
tt-calendar = Calendrier
tt-week = Semaine
tt-sheet = Tableau
tt-options = Options
tt-loading = Les emplois du temps se chargent
tt-error = Les emplois du temps ne se sont pas chargés
tt-blocked = Les emplois du temps ne sont pas pour toi
tt-not-yet = Pas encore ajouté
tt-no-groups = Pas encore de niveaux
tt-no-groups-body = Les emplois du temps suivent les niveaux et les groupes de Personnes, Questions du profil.
tt-none = Pas d’emploi du temps pour { $name }
tt-none-body = Ajoute ses séances, ou copie celui d’un autre groupe et change ce qui diffère.
tt-none-first = Ajoute sa première séance.
tt-none-day = Rien ce jour-là
tt-about-week = La semaine par défaut. Chacun modifie la sienne dans Mon emploi du temps ; ceci ne suit pas les changements hebdomadaires.
tt-add = Ajouter une séance
tt-change = Modifier la séance
tt-subject = Matière
tt-subject-must = Matière *
tt-no-subject = Écris la matière
tt-day = Jour
tt-from = De
tt-to = À
tt-kind = Type
tt-lecture = Cours
tt-tutorial = TD
tt-lab = TP
tt-room = Salle
tt-weeks = Semaines
tt-every-week = Chaque semaine
tt-odd-weeks = Semaines impaires
tt-even-weeks = Semaines paires
tt-in-odd = semaines impaires
tt-in-even = semaines paires
tt-odd-short = Impaires
tt-even-short = Paires
tt-copy = Copier d’un autre groupe
tt-copy-into = Copier un emploi du temps dans { $name }
tt-copy-body = Il remplace l’actuel de { $name }. Les changements personnels restent.
tt-copy-go = Copier
tt-delete = Supprimer l’emploi du temps
tt-deleted = { $name } : supprimé.
tt-week-deleted = L’emploi du temps de { $name } est supprimé.
tt-not-saved = Non enregistré. Tes modifications sont toujours là. Réessaie. Erreur { $code }
tt-still-here = Non enregistré. Tes modifications sont toujours là.
tt-again = Réessaie
tt-code = Erreur { $code }
tt-new = Nouvelle séance
tt-add-row = Ajouter une ligne
tt-take-off = Supprimer cette ligne
tt-typing = Tab passe à la cellule suivante, Entrée ajoute une ligne.
tt-row-day = Écris un jour, comme Dim
tt-row-time = Écris une heure, comme 08:00
tt-row-kind = Le type est Cours, TD ou TP
tt-row-weeks = Les semaines sont Impaires ou Paires ; chaque semaine reste vide
tt-add-period = Ajouter une période
tt-change-period = Modifier la période
tt-name = Nom
tt-name-must = Nom *
tt-no-name = Écris son nom
tt-may-move = Les dates peuvent encore bouger
tt-what = Son effet sur les cours
tt-no-classes = Pas de cours
tt-exams = Examens ou contrôles
tt-mark = Juste un repère
tt-who = Qui
tt-everyone = Tout le monde
tt-from-to = { $from } à { $to }
tt-about = Vers { $from } à { $to }
tt-about-day = Vers { $day }
tt-no-dates = Pas encore de dates pour { $years }
tt-no-dates-body = Ajoute les vacances, les examens et le Ramadan.
tt-odd-even = Semaines impaires et paires
tt-now-odd = Cette semaine est impaire
tt-now-even = Cette semaine est paire
tt-this-week = Cette semaine est
tt-odd = Impaire
tt-even = Paire
tt-counted = Les autres semaines sont comptées à partir d’elle.
tt-level-none = Pas encore de groupes
tt-level-none-body = Tout le monde en { $level } a le même emploi du temps. Quand il y aura des groupes, chacun dira le sien dans son profil.
tt-level-none-read = Tout le monde en { $level } a le même emploi du temps.
tt-level-filled = 
    { $n ->
        [one] { $n } groupe sur { $all } rempli
       *[other] { $n } groupes sur { $all } remplis
    }
tt-group-n = Groupe { $group }
tt-everyone-in = Tout le monde en { $level }
tt-sessions = 
    { $n ->
        [one] { $n } séance
       *[other] { $n } séances
    }
tt-people = 
    { $n ->
        [0] personne pour l’instant
        [one] { $n } personne
       *[other] { $n } personnes
    }
tt-no-sessions = aucune séance
tt-edit-groups = Modifier les groupes
tt-add-groups = Ajouter des groupes
tt-groups-of = Groupes de { $level }
tt-groups-same = Chacun choisit dans cette même liste dans son profil.
tt-add-group = Ajouter un groupe
tt-group-new = Nouveau
tt-group-name = Nommer le groupe
tt-name-taken = Un autre groupe porte ce nom
tt-name-long = 40 lettres au plus
tt-remove-group = Retirer { $name }
tt-remove-people = { $people } dans { $name }. On leur redemandera leur groupe.
tt-remove-sessions = L’emploi du temps de { $name } part avec, { $sessions }.
tt-remove-both = { $people } dans { $name }, et { $sessions }. On leur redemandera leur groupe, et son emploi du temps part.
tt-remove-it = Le retirer
tt-keep-it = Le garder
tt-groups-moved = Les groupes ont changé entre-temps, ou des personnes ont rejoint un groupe retiré. Ferme et rouvre.
tt-groups-leave = Quitter sans enregistrer les groupes ?
tt-groups-stay = Continuer
tt-who-changes = Qui peut le modifier
tt-who-group = Seulement l’emploi du temps de { $name }, pour ceux qui n’ont pas ce pouvoir.
tt-who-level = Tous les groupes de { $level }, pour ceux qui n’ont pas ce pouvoir.
tt-who-inherited = Déjà pour tout { $level } : { $names }.
tt-who-failed = La liste n’a pas chargé. Réessaie. Erreur { $code }

# P7.10 Mon emploi du temps
sch-title = Mon emploi du temps
sch-change = Changer
sch-day = Jour
sch-week = Semaine
sch-now-week = Cette semaine
sch-week-of = Semaine du { $day }
sch-drag = Fais glisser sur un créneau vide pour ajouter le tien.
sch-away = Indisponible
sch-in-class = En cours
sch-free = Libre
sch-your-every = Chaque semaine, ton changement
sch-your-week = Cette semaine, ton changement
sch-now-until = Maintenant, jusqu’à { $to }
sch-now = Maintenant
sch-next = Ensuite, de { $from } à { $to }
sch-next-from = Ensuite, à partir de { $from }
sch-rest = Plus rien aujourd’hui
sch-at-club = { $name } au club à { $time }
sch-dashed = En pointillé : tes propres créneaux.
sch-until = { $name }, jusqu’au { $day }
sch-not-yet = L’emploi du temps de { $name } n’est pas encore dans l’application
sch-no-group = On ne connaît pas encore ton groupe
sch-no-group-body = Ajoute ton niveau et ton groupe à ton profil et ton emploi du temps apparaîtra ici. Tu peux aussi ajouter tes propres créneaux.
sch-add-group = Ajouter mon groupe
sch-you-are = Tu es
sch-label = Ce que c’est, toi seul le vois
sch-this-week = Seulement cette semaine
sch-remove = Retirer
sch-removed = Retiré : { $name }.
sch-not-saved = Non enregistré.
sch-again = Réessaie
sch-loading = Ton emploi du temps se charge
sch-error = Ton emploi du temps ne s’est pas chargé
sch-my-time = Un moment à moi
sch-add-subject = Une matière d’un autre groupe
sch-add-subject-body = Pour une matière à refaire, ou suivie avec un autre groupe. Seule ta semaine change.
sch-changed = Ce que j’ai changé
sch-level = Niveau
sch-group = Groupe
sch-meets = En même temps que { $names }
sch-all-added = Toutes les matières de { $name } sont dans ta semaine
sch-with = Avec { $name }
sch-take-for-good = Retirer { $name } pour de bon
sch-taken = { $name } n’est plus dans ta semaine.
sch-is-out = Retirée de ta semaine
sch-is-from = De { $name }
sch-put-back = Remettre
sch-take-out = Retirer
sch-not-changed = Rien n’a changé. Réessaie. Erreur { $code }
sch-subjects-loading = Les matières se chargent
sch-subjects-error = Les matières n’ont pas chargé

# P7.11 Who’s free
free-title = Qui est libre
free-time = Un créneau
free-person = Une personne
free-find = Trouver un créneau
free-week = La semaine
free-week-field = Semaine
free-now = Maintenant
free-who = Qui
free-everyone = Tous ceux qui ont un titre
free-free = Libres, { $n }
free-in-class = En cours, { $n }
free-away = Indisponibles, { $n }
free-unknown = Sans emploi du temps, { $n }
free-until = Jusqu’à { $to }
free-in-a-class = En cours
free-not-available = indisponible
free-exams = { $name }. Les horaires d’examen ne sont pas dans les emplois du temps.
free-exams-away = { $name }. La plupart se sont marqués indisponibles.
free-nobody = Personne n’a encore de titre.
free-name = Nom, nom d’utilisateur ou matricule
free-pick-person = Cherche une personne pour voir sa semaine
free-no-group = Son profil n’a pas encore de groupe : pas d’emploi du temps à montrer.
free-add = Ajoute des personnes ou une équipe
free-pick-people = Ajoute des personnes pour trouver quand elles sont toutes libres
free-remove = Retirer { $name }
free-long = Durée
free-long-30 = 30 minutes
free-long-60 = 1 heure
free-long-90 = 1 h 30
free-long-120 = 2 heures
free-long-180 = 3 heures
free-long-240 = 4 heures
free-between = Entre
free-and = { $from } et { $to }
free-when = { $day }, de { $from } à { $to }
free-all-when = { $n ->
    [2] Quand les deux sont libres
   *[other] Quand les { $n } sont libres
}
free-all-none = { $n ->
    [2] Aucun créneau où les deux sont libres
   *[other] Aucun créneau où les { $n } sont libres
}
free-one-when = Quand { $name } est libre
free-one-none = Aucun créneau où { $name } est libre
free-closest = Les créneaux les plus proches, avec qui ne peut pas venir et pourquoi.
free-all = Les { $n }
free-some = { $k } sur { $n }
free-reason = { $name } : { $why }
free-others = { $n ->
    [one] 1 autre
   *[other] { $n } autres
}
free-show-all = Montrer tous les créneaux
free-people = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
}
free-who-count = { $who }, { $people }
free-number = Nombre de personnes libres. Choisis une heure pour voir les noms.
free-uncounted = { $n ->
    [one] { $n } personne sans emploi du temps n’est pas comptée.
   *[other] { $n } personnes sans emploi du temps ne sont pas comptées.
}
free-loading = Les emplois du temps se chargent
free-error = Les emplois du temps ne se sont pas chargés

# P2.14 Inbox
inbox-unread = Non lu : { $note }
inbox-loading = Tes notes se chargent
inbox-empty = Rien ici pour l’instant
inbox-empty-body = Les décisions, les rappels et les messages des ateliers arrivent ici.
inbox-error = La boîte de réception ne s’est pas chargée
inbox-offline = Tu es hors ligne. Voici les notes de { $time } aujourd’hui
inbox-log-in = Connecte-toi pour lire tes notes
inbox-older = Voir les notes plus anciennes
inbox-older-error = Les notes plus anciennes ne se sont pas chargées. Réessaie. Erreur { $code }
inbox-yesterday = Hier
inbox-from = De { $name }
inbox-open-workshop = Ouvrir l’atelier
inbox-open-status = Voir ta candidature
inbox-open-answer = Dire si tu viens

# P9.04 to P9.07 and P9.09: loans.
ln-lend-n = Prêter { $n }
ln-to = À
ln-once = Compté une fois pour l’équipe.
ln-people = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
  }
ln-items = Articles
ln-only-here = Seulement { $n } dans l’armoire
ln-only-lent = { $n ->
    [one] Seulement { $n } prêté
   *[other] Seulement { $n } prêtés
  }
ln-take-off = Enlever { $name } du prêt
ln-for = Pour
ln-for-none = Rien de précisé
ln-for-search = Chercher ou écrire
ln-for-own = Pour « { $what } »
ln-back-by = Retour avant le
ln-no-date = Sans date
ln-note = Note
ln-who-missing = Choisis qui le prend
ln-without = Prêter à { $name } sans compte
ln-without-line = Nom et téléphone, pour l’historique
ln-without-title = Prêter à quelqu’un sans compte
ln-name = Nom *
ln-name-missing = Écris son nom
ln-phone = Téléphone
ln-later = Si { $name } crée un compte plus tard, lie le prêt depuis la page de l’emprunteur.
ln-later-they = Si cette personne crée un compte plus tard, lie le prêt depuis la page de l’emprunteur.
ln-back = Retour
ln-continue = Continuer
ln-lent = { $n ->
    [one] { $n } article prêté à { $who }. Reçu dans leurs prêts.
   *[other] { $n } articles prêtés à { $who }. Reçu dans leurs prêts.
  }
ln-not-lent = Non prêté. Réessaie. Erreur { $code }
ln-take-back = Reprendre
ln-take-back-n = Reprendre { $n }
ln-take-back-from = Reprendre à { $who }
ln-lent-on = Prêté le { $day }
ln-lent-on-for = Prêté le { $day } pour { $what }
ln-n-lent = { $n ->
    [one] { $n } prêté
   *[other] { $n } prêtés
  }
ln-stay = { $n ->
    [one] { $items } reste à { $who }.
   *[other] { $items } restent à { $who }.
  }
ln-and = { $before } et { $last }
ln-fewer-now = Une partie est revenue entre-temps. Voici les nombres à présent.
ln-took-back = { $n } repris à { $who }. { $left } encore chez eux.
ln-took-back-all = { $n } repris à { $who }. Il ne leur reste rien.
ln-not-saved = Non enregistré. Réessaie. Erreur { $code }
ln-pardon = Excuser
ln-pardon-n = Excuser { $n }
ln-pardon-title = Excuser une partie du prêt { $of }
ln-pardon-body = Choisis combien de chaque ne reviendront pas. Ils quittent le stock ; le reste reste prêté.
ln-why = Pourquoi, pour l’historique
ln-goes = { $name } passe de { $from } à { $to } au total
ln-goes-next = { $name } de { $from } à { $to }
ln-rest-stays = Tout le reste reste à { $who }.
ln-all-stays = Tout reste à { $who }.
ln-pardoned-said = { $n ->
    [one] { $n } excusé pour { $who }.
   *[other] { $n } excusés pour { $who }.
  }
ln-told = { $n ->
    [one] { $n } excusé pour { $who }, { $day }
   *[other] { $n } excusés pour { $who }, { $day }
  }
ln-told-why = { $what } : { $why }
ln-told-back = { $n ->
   *[other] { $n } repris.
  }
ln-not-undone = L’annulation n’a pas marché. Erreur { $code }
ln-show = Afficher
ln-out-now = Sortis maintenant
ln-history = Historique
ln-count = { $n ->
    [one] { $n } prêt
   *[other] { $n } prêts
  }
ln-moves = { $n ->
    [one] { $n } ligne
   *[other] { $n } lignes
  }
ln-n-late = { $n ->
   *[other] { $n } en retard
  }
ln-count-with = { $n ->
    [one] { $n } prêt avec { $item }
   *[other] { $n } prêts avec { $item }
  }
ln-when = Quand
ln-what = Quoi
ln-who = Qui
ln-by = Par
ln-since = Depuis le { $day }
ln-back-by-day = Retour avant le { $day }
ln-late = { $n ->
    [one] { $n } jour de retard
   *[other] { $n } jours de retard
  }
ln-lent-by = Prêté par { $by }
ln-from = De { $by }
ln-moved-lent = Prêté { $items }
ln-moved-back = Repris { $items }
ln-moved-pardoned = Excusé { $items }
ln-moved-written-off = Mis au rebut { $items }
ln-pardoned = Excusé
ln-days = Du { $from } au { $to }
ln-none = Tout est dans l’armoire
ln-none-body = Prête quelque chose depuis l’inventaire ou ici.
ln-none-here = Ce que le club prête s’affichera ici.
ln-no-match = Rien de prêté pour { $q }
ln-no-match-body = Vérifie l’orthographe, ou cherche dans l’historique.
ln-no-moves = Rien dans l’historique pour { $q }
ln-no-moves-body = Vérifie l’orthographe.
ln-never = Rien de prêté pour l’instant
ln-never-body = Ce qui est prêté et rendu s’affichera ici.
ln-error = Les prêts ne se sont pas chargés
ln-history-error = L’historique ne s’est pas chargé
ln-offline = Hors ligne. Voici les prêts de { $at }. Prêter et reprendre attendent la connexion.
ln-no-account = Sans compte
ln-group = groupe { $group }
ln-also-in = Aussi dans { $teams }
ln-receipt-pdf = Reçu (PDF)
ln-receipt = Reçu
ln-reminder = Écrire un rappel
ln-reminder-title = Ce que le club t’a prêté est à rendre
ln-reminder-text = { $items }. À rendre depuis le { $day }. S’il te faut plus de temps, dis-le-nous.
ln-ticket = Ouvrir un ticket
ln-ticket-title = Rendre ce que le club t’a prêté
ln-ticket-text = { $items }. À rendre depuis le { $day }.
ln-reminded = Rappel envoyé à { $who }
ln-given-back = Rendus
ln-nothing-held = Rien ne leur est prêté en ce moment
ln-borrower-error = Cette page ne s’est pas chargée
ln-link = Lier à un compte
ln-link-find = Nom ou nom d’utilisateur
ln-link-body = Ces prêts passent au compte { $of }, et le numéro noté ici est supprimé.
ln-link-go = Lier
ln-link-nobody = Aucun compte au nom de { $q }
ln-linked = C’est lié. Ces prêts sont maintenant au compte { $of }.
ln-r-title = Reçu de prêt
ln-r-since = Depuis
ln-r-by = Prêté par
ln-r-by-name = Par { $by }
ln-r-signed = Signé par l’emprunteur
ln-close = Fermer
ln-print = Imprimer
ln-download = Télécharger le PDF
ln-r-failed = Le reçu n’a pas été créé. Réessaie. Erreur { $code }
ln-mine = Mes prêts
ln-with = Avec { $team }
ln-mine-none = Rien d’emprunté
ln-mine-none-body = Ce que tu empruntes au club s’affiche ici.
ln-happened = Un souci à noter
ln-fine-of = Revenus en bon état, sur { $n }
ln-broken-back = Revenu cassé
ln-gone = Ne reviendra pas
ln-what-happened = Ce qui s’est passé
ln-take-back-item = Reprendre { $name }
ln-take-back-pardon = Reprendre { $n }, excuser { $gone }
ln-wrote-off-too = { $n } mis au rebut.
ln-moved-broken = Cassé : { $items }
ln-moved-corrected = Reprise du { $day } corrigée. Encore dehors : { $items }
ln-correct = Corriger
ln-correct-title = Combien sont vraiment revenus ?
ln-marked-by = Noté par { $by }
ln-marked = { $n ->
    [one] { $n } noté comme revenu
   *[other] { $n } notés comme revenus
  }
ln-cant-correct = Plus dans l’armoire : reprêté ou mis au rebut. Ce n’est plus corrigeable.
ln-only-correct = Seulement { $n } corrigeable. Le reste n’est plus dans l’armoire.
ln-with-again = { $n ->
    [one] { $items } est de nouveau chez { $who }.
   *[other] { $items } sont de nouveau chez { $who }.
  }
ln-corrected-said = Corrigé. { $n } de nouveau chez { $who }.
ln-lent-day = Prêté le
ln-today = Aujourd’hui
ln-back-early = Pas avant le jour du prêt
ln-add-items = Ajouter des articles
ln-find-item = Nom ou code
ln-none-in = aucun dans l’armoire
ln-r-item = Article
ln-lend-something = Prêter depuis l’inventaire

# New group, and Export to PDF
ln-gr-name = Équipe ou projet *
ln-gr-name-missing = Écris le nom de l’équipe ou du projet
ln-gr-lead = Responsable
ln-gr-phone = Téléphone du responsable
ln-gr-members = Membres
ln-gr-add = Ajouter un membre
ln-gr-own = Ajouter { $name } sans compte
ln-gr-own-line = Seulement le nom
ln-gr-title = Nouveau groupe
ln-gr-new = Nouveau groupe : { $name }
ln-gr-new-line = Une équipe ou un projet, son responsable et ses membres
ln-gr-edit = Modifier le groupe
ln-gr-save = Enregistrer
ln-gr-saved = Groupe enregistré.
inv-x-no-category = Sans catégorie

# P9.10 Ajouter depuis un fichier
sf-what = Ajoute seulement : rien de ce qui est déjà dans l’inventaire n’est modifié ni retiré.
sf-not-read = { $file } ne peut pas être lu. Utilise un tableau CSV ou Excel. F-415
sf-no-name = { $file } n’a pas de colonne Nom. Sa première ligne doit contenir les noms de colonnes, comme dans le modèle. F-400
sf-too-many = { $file } a plus de { $n } lignes. Découpe-le en tableaux plus petits.
sf-drop = Dépose le tableau ici, avec ses photos ou en .zip
sf-kinds = CSV ou Excel
sf-kinds-phone = CSV, Excel, ou un .zip avec photos
sf-choose = Choisir le fichier
sf-columns = Colonnes
sf-c-code = SEN-001. Vide, le code suivant de la catégorie. Le même code ajoute au même article, quel que soit son nom.
sf-c-name = Obligatoire.
sf-c-category = Son nom. Un nouveau nom crée une nouvelle catégorie.
sf-c-many = Obligatoire. S’ajoute à ce qui existe déjà.
sf-c-photo = Un lien, ou le nom d’une photo choisie avec le tableau. Une photo nommée d’après le code (SEN-001.jpg) est trouvée sans.
sf-p-code = Vide, le code suivant de la catégorie
sf-p-needed = Obligatoire
sf-p-photo = Un lien, ou le nom d’une photo
sf-template-file = modele-inventaire
sf-rows = { $n ->
    [one] { $n } ligne
   *[other] { $n } lignes
  }
sf-photos = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
  }
sf-and = { $a } et { $b }
sf-reading = Lecture de { $what }
sf-reading-file = Lecture du fichier
sf-until = Rien n’est ajouté avant que tu appuies sur Ajouter.
sf-new = Nouveaux, { $n }
sf-to = Ajoutés à des articles existants, { $n }
sf-to-phone = Ajoutés à, { $n }
sf-out = Non ajoutés, { $n }
sf-in-file = Dans le fichier
sf-adds-to = Ajoute à
sf-row = Ligne
sf-why = Pourquoi
sf-note = Note
sf-n-category = Nouvelle catégorie, code { $code }
sf-n-no-photo = Aucune photo nommée { $file }. Ajouté sans photo.
sf-n-name = Autre nom dans le fichier ; { $name } est gardé
sf-n-description = Sa description vide est remplie depuis le fichier
sf-n-photo = Sa photo manquante vient du fichier
sf-n-both = Sa description et sa photo, vides, viennent du fichier
sf-n-with-row = Compté avec la ligne { $row }, le même article
sf-n-new-code = Reçoit le code { $code }
sf-adds = { $code }, ajoute { $n } à { $name }
sf-same = Sans code. Même nom que { $code } { $name }
sf-add-to-it = Y ajouter
sf-a-new = Un nouvel article
sf-add = { $n ->
    [one] Ajouter { $n } ligne
   *[other] Ajouter { $n } lignes
  }
sf-adding = Ajout
sf-w-name = Sans nom
sf-w-many = Quantité est vide
sf-w-number = Quantité n’est pas un nombre entier
sf-w-nothing = 0, et rien de vide à remplir
sf-w-long = { $column } : trop long, { $n } lettres au plus
sf-none-new = Aucun nouvel article dans ce fichier
sf-none-to = Rien ne va à des articles existants
sf-none-out = Toutes les lignes sont ajoutées
sf-more = { $n ->
    [one] Afficher { $n } ligne de plus
   *[other] Afficher { $n } lignes de plus
  }
sf-get-these = { $n ->
    [one] Télécharger cette ligne
   *[other] Télécharger ces { $n } lignes
  }
sf-get-out = { $n ->
    [one] Télécharger la ligne non ajoutée
   *[other] Télécharger les { $n } lignes non ajoutées
  }
sf-out-file = { $file }, non ajoutées
sf-added = { $n ->
    [one] { $n } ligne ajoutée.
   *[other] { $n } lignes ajoutées.
  }
sf-added-of = { $made ->
    [one] { $made } nouvel article
   *[other] { $made } nouveaux articles
  }, { $to ->
    [one] { $to } ajouté
   *[other] { $to } ajoutés
  } à des articles existants.
sf-r-new = Nouveaux articles
sf-r-to = Ajoutés à des articles existants
sf-r-categories = Nouvelles catégories
sf-r-out = Non ajoutés
sf-r-photos = Photos
sf-photos-of = { $n } sur { $total }
sf-photos-failed = { $n ->
    [one] La photo de { $names } n’a pas été envoyée. Erreur { $code }
   *[other] { $n } photos n’ont pas été envoyées : { $names }. Erreur { $code }
  }
sf-open = Ouvrir l’inventaire
sf-undo = Annuler ce fichier
sf-undo-do = Annuler le fichier
sf-undo-title = Annuler { $file } ?
sf-undo-made = { $n ->
    [one] le nouvel article
   *[other] les { $n } nouveaux articles
  }
sf-undo-to = { $n ->
    [one] la quantité ajoutée à { $n } article
   *[other] les quantités ajoutées à { $n } articles
  }
sf-undo-what = Retire { $what }.
sf-undo-categories = { $n ->
    [one] La nouvelle catégorie { $names } disparaît si elle est vide.
   *[other] Les nouvelles catégories { $names } disparaissent si elles sont vides.
  }
sf-stuck = Impossible d’annuler ce fichier
sf-stuck-lent = { $n ->
    [one] { $n } des articles ajoutés est prêté
   *[other] { $n } des articles ajoutés sont prêtés
  } : { $names }. L’annulation sera possible à leur retour.
sf-stuck-gone = { $n ->
    [one] { $n } des articles ajoutés n’est plus dans l’armoire
   *[other] { $n } des articles ajoutés ne sont plus dans l’armoire
  } : { $names }. L’annulation sera possible quand ils y seront de nouveau.
sf-ok = OK
sf-undone = { $file } est annulé.
sf-was-undone = Ce fichier a été annulé. Ce qu’il avait ajouté a été retiré.
sf-not-added = Rien n’a été ajouté. Réessaie. Erreur { $code }
sf-changed = L’inventaire a changé pendant ta vérification. Rien n’a été ajouté ; regarde encore, puis appuie sur Ajouter.
sf-page-error = Ce fichier ne s’est pas chargé

# The window a list exports from
xp-export = Exporter
xp-file = Fichier
xp-pdf = PDF
xp-csv = CSV
xp-what = Ce qui apparaît
xp-which = Les lignes
xp-filters = Filtres
xp-chosen = { $n } sur { $all } choisis
xp-all = Tout choisir
xp-none = Aucun
xp-nothing = Aucun résultat
xp-failed = Le PDF n’a pas été créé. Réessaie
xp-leave = Quitter sans exporter ?
xp-stay = Continuer à choisir
# How many rows the exports have
xp-people = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
  }
xp-orgs = { $n ->
    [one] { $n } organisation
   *[other] { $n } organisations
  }
xp-papers = { $n ->
    [one] { $n } document
   *[other] { $n } documents
  }
xp-classes = { $n ->
    [one] { $n } cours
   *[other] { $n } cours
  }
xp-periods = { $n ->
    [one] { $n } période
   *[other] { $n } périodes
  }
xp-answers = Leurs réponses
leave-leave = Quitter

# P9.11 Public components
cp-title = Composants
cp-manage-title = Composants publics
cp-says = Ce que le club a pour tes projets. Demande à la logistique pour emprunter.
cp-count = { $n } au club
cp-hidden = Caché de la liste publique
cp-manage = Gérer
cp-add = Ajouter un composant que le club n’a pas
cp-add-it = Ajouter
cp-shown = Affiché sur la liste publique
cp-name = Nom public
cp-own-choice = Son propre choix
cp-note = Note publique
cp-nothing = Aucun composant appelé { $q }
cp-nothing-body = Demande à la logistique, le club peut encore en avoir un.
cp-spelling = Vérifie l’orthographe.
cp-no-match = Aucun composant ne correspond
cp-error-title = Les composants ne se sont pas chargés
cp-none = Pas encore de composants
cp-none-body = Ce que le club a pour les projets s’affichera ici.
cp-none-manage = Les articles de l’inventaire s’affichent ici d’eux-mêmes.
cp-offline = Hors ligne. Voici la liste de { $at }.
cp-not-saved = Pas enregistré. Tout ce que tu as écrit est encore là. Réessaie. Erreur { $code }

# A field somebody adds: its kind, and what it says
own-add = Ajouter un champ
own-kinds = Types de champ
own-change = { $kind }, changer le type
own-text = Texte
own-number = Nombre
own-date = Date
own-link = Lien
own-yesno = Oui ou non
own-choice = Un choix
own-day = Jour
own-answer = Réponse
own-choices = Choix
own-choice-n = Choix { $n }
own-choice-add = Ajouter un choix

# P4.02, P4.04: a workshop's certificates to confirm
cc-title = Certificats à confirmer
cc-organisers-title = Certificats des organisateurs
cc-organisers = Organisateurs
cc-made = { $n ->
    [one] { $n } créé le { $day }
   *[other] { $n } créés le { $day }
}
cc-came = { $n } sur { $all }
cc-n-justified = { $n ->
    [one] { $n } justifiée
   *[other] { $n } justifiées
}
cc-n-absent = { $n ->
    [one] { $n } absence
   *[other] { $n } absences
}
cc-line-sessions = { $n } { $n ->
    [one] séance
   *[other] séances
} sur { $all }
cc-line-tasks = { $n } { $n ->
    [one] tâche
   *[other] tâches
} sur { $all }
cc-no-sign-off = Pas encore validé par le mentor
cc-day-justified = { $day } justifié
cc-day-justified-why = { $day } justifié : { $reason }
cc-day-absent = { $day } absent
cc-day-not-marked = { $day } non pointé
cc-tasks-missing = { $tasks } : non rendu
cc-tasks-handed = { $tasks } : rendu
cc-tasks = Tâches
cc-sign-off = Validation
cc-signed = Validé
cc-sign-waiting = En attente
cc-sign-none = Aucune
cc-mentor = Mentor
cc-signed-mentor = Validé par le mentor
cc-signed-by = Validé par { $name }
cc-not-signed = Pas encore validé
cc-is-to-confirm = À confirmer
cc-is-held = En attente
cc-is-confirmed = Confirmé
cc-is-withdrawn = Retiré
cc-justified-why = Justifiée : { $reason }
cc-not-marked = Non pointée
cc-made-auto = Créé par l’app
cc-added = Ajouté à la main
cc-added-by = Ajouté par { $name }
cc-name-checked = Nom
cc-name-matches = Le même que le profil
cc-name-differs = Le profil dit { $name }
cc-confirmed = Confirmé
cc-confirmed-by = Confirmé par { $name }
cc-held = Mis en attente
cc-held-by = Mis en attente par { $name }
cc-withdrawn = Retiré
cc-withdrawn-by = Retiré par { $name }
cc-put-back = Remis à confirmer
cc-put-back-by = Remis à confirmer par { $name }
cc-reason = Raison, pour le journal
cc-name = Nom
cc-student-id = Numéro d’étudiant
cc-state = État
cc-sessions = Séances
cc-as = En tant que
cc-code = Code
cc-email = E-mail
cc-account = Compte Wameedh
cc-export-title = Certificats
cc-export = Exporter
cc-offline = La confirmation attend ton retour en ligne
cc-making-pdfs = { $n } PDF prêts sur { $all }
cc-all-pdfs = Télécharger tous les PDF
cc-view-to-confirm = À confirmer { $n }
cc-view-held = En attente { $n }
cc-view-confirmed = Confirmés { $n }
cc-view-organisers = Organisateurs { $n }
cc-n-certificates = { $n ->
    [one] { $n } certificat
   *[other] { $n } certificats
}
cc-no-organisers = Pas encore de certificats d’organisateurs
cc-no-organisers-body = Ils sont créés pour l’équipe de l’atelier à la fin de la dernière séance.
cc-none-here = Personne ici
cc-none = Pas encore de certificats
cc-none-until = Ils sont créés à la fin de la dernière séance, le { $day }.
cc-none-no-session = Ils sont créés à la fin de la dernière séance. Cet atelier n’a aucune séance datée.
cc-error = Les certificats n’ont pas chargé
cc-two-lines = Nom sur deux lignes
cc-tick-all = Tout sélectionner
cc-confirm-n = En confirmer { $n }
cc-hold = Mettre en attente
cc-confirm = Confirmer
cc-select = Sélectionner
cc-pdf = Télécharger le PDF
cc-changed = Modifié depuis son envoi. Cette personne a encore l’ancienne version.
cc-send-yourself = Pas de compte. Télécharge le PDF et transmets-le.
cc-send-yourself-to = Pas de compte. Télécharge le PDF et envoie-le à { $email }.
cc-withdraw = Retirer
cc-again = Renvoyer
cc-history = Historique
cc-of = Certificat de { $name }
cc-picture-failed = Ce certificat n’a pas chargé. Erreur { $code }
cc-has-account = A un compte
cc-without-account = Pas de compte
cc-full-name = Nom complet
cc-needs-name = Écris son nom
cc-needs-person = Choisis quelqu’un
cc-needs-role = Dis ce que cette personne a fait
cc-needs-reason = Écris une raison
cc-bad-number = Un numéro d’étudiant a 12 chiffres
cc-bad-email = Cet e-mail est incomplet
cc-own-role = Ce que cette personne a fait
cc-line = Texte sur le certificat
cc-line-help = Reprend la raison au départ. Le modifier ne change pas la raison
cc-already = { $name } a déjà un certificat pour { $workshop }, en tant que { $role }. L’ajout en crée un deuxième.
cc-not-added = { $name } n’a pas été ajouté. Réessaie. Erreur { $code }
cc-withdraw-title = Retirer le certificat de { $name } ?
cc-withdraw-line = La page de vérification dira qu’il n’est plus valide. Il ne pourra pas être rendu.
cc-tell = Prévenir dans la boîte de réception
cc-not-withdrawn = Il n’a pas été retiré. Réessaie. Erreur { $code }
cc-done-confirmed = { $n ->
    [one] { $n } certificat confirmé. Sa personne a reçu une note et peut l’ouvrir.
   *[other] { $n } certificats confirmés. Chaque personne a reçu une note et peut ouvrir le sien.
}
cc-done-organisers = { $n ->
    [one] { $n } certificat d’organisateur confirmé. Sa personne a reçu une note et peut l’ouvrir.
   *[other] { $n } certificats d’organisateurs confirmés. Chaque personne a reçu une note et peut ouvrir le sien.
}
cc-done-held = { $n ->
    [one] { $n } certificat mis en attente. Personne ne le voit avant sa confirmation.
   *[other] { $n } certificats mis en attente. Personne ne les voit avant leur confirmation.
}
cc-done-again = Renvoyé. { $name } a la nouvelle version.
cc-done-withdrawn = Le certificat de { $name } est retiré.
cc-done-added = { $name } est dans À confirmer.
cc-done-added-organisers = { $name } est dans Organisateurs, à confirmer.
cc-not-confirmed = Aucun certificat n’a été confirmé. Rien n’a changé. Réessaie. Erreur { $code }
cc-not-saved = Ce n’est pas enregistré. Rien n’a changé. Réessaie. Erreur { $code }
cc-not-sent = Il n’a pas été renvoyé. Cette personne a encore l’ancienne version. Erreur { $code }
cc-pdf-failed = Le PDF ne s’est pas téléchargé. Réessaie. Erreur { $code }
cc-pdfs-failed = Les PDF ne se sont pas téléchargés. Réessaie. Erreur { $code }
cc-role-attendee = Participation
cc-role-instructor = Formation
cc-role-teacher = Enseignement
cc-role-mentor = Mentorat
cc-role-organiser = Organisation
cc-role-volunteer = Bénévolat
cc-role-speaker = Conférence
cc-role-other = Autre chose

# P4.06 My certificates, P4.07 The check page
inbox-open-certificate = Ouvrir le certificat
mc-yours = Ton certificat
mc-share-link = Partager le lien
mc-copy = Copier le lien
mc-copied = Lien copié. Toute personne qui l’ouvre voit que le certificat vient de Wameedh.
mc-share = Partager le lien de vérification
mc-shows = La page de vérification montre
mc-shows-what = Ton nom et ton numéro d’étudiant, l’atelier
mc-shows-project = Ton nom et ton numéro d’étudiant, l’atelier, ton projet final
mc-offline = Tu es hors ligne. Le PDF déjà téléchargé s’ouvre toujours.
mc-updated = Mis à jour le { $day }. Télécharge-le à nouveau pour avoir la nouvelle version.
mc-error = Tes certificats n’ont pas chargé
mc-none = Pas encore de certificats
mc-none-body = Tu en reçois un à la fin d’un atelier auquel tu as participé.
chk-title = Vérifier un certificat
chk-code = Code sur le certificat
chk-check = Vérifier
chk-from = Le certificat { $code } vient de Wameedh
chk-workshop = Atelier
chk-issued = Délivré
chk-unknown = Aucun certificat n’a le code { $code }
chk-unknown-body = Vérifie le code sur le papier, ou écris à { $email }. Erreur C-404
chk-withdrawn = Le certificat { $code } a été retiré
chk-withdrawn-body = Il n’est plus valide. Des questions : { $email }
chk-error = La page de vérification n’a pas chargé

# The formatted text editor, and a session's text and files
rt-bullets = Liste à puces
rt-numbers = Liste numérotée
rt-picture = Image
rt-video = Vidéo
rt-table = Tableau
rt-code = Code
rt-add = Ajouter
rt-add-row = Ajouter une ligne
rt-add-column = Ajouter une colonne
rt-remove-table = Retirer le tableau
rt-remove-picture = Retirer l’image
rt-remove-video = Retirer la vidéo
rt-caption = Légende
rt-add-picture = Ajouter une image
rt-picture-kinds = JPG, PNG, WebP ou GIF. Un GIF reste animé.
rt-from-phone = Depuis ton téléphone
rt-from-pc = Depuis ton PC
rt-from-media = Depuis Médias
fm-none = Pas encore de photos dans Médias
fm-not-loaded = Les photos n’ont pas chargé
rt-from-link = Depuis un lien
rt-add-table = Ajouter un tableau
rt-rows = Lignes
rt-columns = Colonnes
rt-sending = Envoi, { $n } %
rt-this-picture = Cette image
rt-not-read = { $name } n’a pas pu être lu. Utilise JPG, PNG, WebP ou GIF. Erreur F-415
rt-too-big = { $name } fait { $size }. La limite est de { $limit }. Partage plutôt un lien Drive. Erreur F-413
rt-picture-big = { $name } : fichier trop lourd. Prends-en un plus léger. Erreur F-413
rt-no-picture = Il n’y a pas d’image à ce lien. Erreur F-404
rt-not-sent = { $name } n’a pas été ajouté. Vérifie ta connexion et ajoute-le encore. Erreur { $code }
rt-link-wrong = Écris une adresse web ou un e-mail
rt-picture-lost = Cette image n’a pas chargé
rt-newer = Écrit avec une version plus récente de l’app. Mets la tienne à jour pour le modifier.
sf-attach = Joindre un fichier ou un lien GitHub
sf-file-kind = Fichier { $kind }
sf-not-sent = { $name } n’a pas été envoyé. Vérifie ta connexion et joins-le encore. Erreur { $code }
sf-row-not-sent = Pas envoyé
sf-take-off = Retirer { $name }
sf-pages = { $n ->
    [one] { $n } page
   *[other] { $n } pages
}

# Tasks and tickets (P7.01 to P7.03, P7.12)
tkt-title = Tâches et tickets
tkt-add = Nouveau
tkt-mine = Pour moi
tkt-opened-view = Ouverts par moi
tkt-due = Échéance
tkt-club = Tickets du club
tkt-club-open = { $n } ouverts
tkt-new = { $n ->
    [one] { $n } nouveau
   *[other] { $n } nouveaux
}
tkt-late = En retard
tkt-this-week = Cette semaine
tkt-next-week = Semaine prochaine
tkt-later = Plus tard
tkt-was-due = En retard, prévu le { $day }
tkt-due-on = Pour le { $day }
tkt-opened-stay = Les tickets que tu as ouverts restent ici même si tu ne les suis pas.
tkt-none = Rien pour toi en ce moment
tkt-none-body = Les tâches et tickets pour toi, tes équipes et ceux que tu suis apparaissent ici.
tkt-none-opened = Tu n’en as ouvert aucun
tkt-none-due = Aucune échéance
tkt-none-due-body = Ceux ouverts qui ont une échéance sont listés ici, le plus proche d’abord.
tkt-loading = Tes tickets se chargent
tkt-error = Tes tickets n’ont pas pu se charger
tkt-choose = Choisis un ticket pour le lire ici.
tkt-club-loading = Les tickets du club se chargent
tkt-club-error = Les tickets du club n’ont pas pu se charger
tkt-club-none = Aucun ticket ouvert dans le club
tkt-club-none-body = Quand quelqu’un en ouvre un et le montre ici, il apparaît.
tkt-club-none-done = Aucun ticket terminé dans le club
tkt-club-none-done-body = Ceux montrés ici y restent une fois terminés.
tkt-open = Ouverts
tkt-open-n = Ouverts, { $n }
tkt-team = Équipe
tkt-every-team = Toutes les équipes
tkt-board = Bureau
tkt-note = Note pour toi
tkt-note-on = Note pour toi. { $day }
tkt-from-to = { $name } { $to }. Ouvert le { $day }
tkt-letter-to = De la page sponsors { $to }. { $day }
tkt-letter-line = De la page sponsors. { $name }
tkt-to = à { $name }
tkt-to-app-admin = à l’admin de l’app
tkt-to-president = au président
tkt-to-vice-president = au vice-président
tkt-to-secretary = au secrétaire
tkt-to-head-of-projects = au responsable des projets
tkt-to-project-head = aux chefs de projet
tkt-to-head-of-media = au responsable médias
tkt-to-media-team = à l’équipe médias
tkt-to-head-of-logistics = au responsable logistique
tkt-to-logistics = à la logistique
tkt-to-external-relations = aux relations extérieures
tkt-to-sponsoring = au sponsoring
tkt-to-events = au département événements
tkt-to-learning = au département formation
tkt-to-board-member = au bureau
tkt-to-mentor = aux mentors
tkt-to-teacher = aux enseignants
tkt-to-chairman = au président du conseil
tkt-to-member = aux membres
tkt-someone = Quelqu’un
tkt-you = Toi
tkt-you-object = toi
tkt-says = { $name } : { $what }
tkt-opened = { $name } l’a ouvert.
tkt-opened-you = Tu l’as ouvert.
tkt-opened-app = L’app l’a ouvert.
tkt-took = { $name } l’a pris
tkt-took-you = Tu l’as pris
tkt-left = { $name } l’a rendu
tkt-left-you = Tu l’as rendu
tkt-joined = { $name } a rejoint la conversation
tkt-joined-you = Tu as rejoint la conversation
tkt-offered = { $name } a proposé son aide
tkt-offered-you = Tu as proposé ton aide
tkt-added = { $name } a ajouté { $person }
tkt-added-you = Tu as ajouté { $person }
tkt-did = { $name } l’a marqué terminé
tkt-did-you = Tu l’as marqué terminé
tkt-started = { $name } l’a passé en cours
tkt-started-you = Tu l’as passé en cours
tkt-reopened = { $name } l’a remis à faire
tkt-reopened-you = Tu l’as remis à faire
tkt-status = Statut
tkt-todo = À faire
tkt-doing = En cours
tkt-done = Terminé
tkt-done-on = Terminé. { $day }
tkt-done-closes = Terminé le ferme pour tout le monde. Chaque participant peut le rouvrir.
tkt-mark = Marquer terminé
tkt-again = Le rouvrir
tkt-taken = Pris par
tkt-nobody = Personne encore
tkt-take = Je m’en occupe
tkt-leave = Le rendre
tkt-following = Suivi
tkt-follow = Suivre
tkt-unfollow = Ne plus suivre
tkt-shown = Visible dans Tickets du club
tkt-people = Participants
tkt-offers = Ont proposé leur aide
tkt-add-people = Ajouter des personnes
tkt-about = À propos
tkt-about-search = Nom de l’atelier, de l’album ou du contact
free-ticket = Ouvrir un ticket
tkt-from = De
tkt-email = E-mail
tkt-answer = Répondre à { $name } par e-mail
tkt-no-account = { $name } n’a pas de compte, donc les réponses ici restent dans le club.
tkt-private = Privé. Seuls les participants le voient.
tkt-conversation = Conversation
tkt-album = Album dans Médias
tkt-kb = { $n } Ko
tkt-mb = { $n } Mo
tkt-too-big = { $name } fait { $size } Mo. Un fichier peut faire jusqu’à { $n } Mo ici ; mets les plus gros sur Drive et ajoute un lien. Erreur F-413
tkt-add-file = Ajouter un fichier
tkt-reply = Répondre
tkt-send = Envoyer
tkt-reply-waits = Tu es hors ligne. Ta réponse part à ton retour.
tkt-reply-failed = Non envoyé. Ta réponse est toujours là. Erreur { $code }
tkt-not-done = Ça n’a pas marché. Réessaie. Erreur { $code }
tkt-file-failed = Le fichier ne s’est pas ouvert. Réessaie. Erreur { $code }
tkt-offered-line = Tu as proposé ton aide. { $name } t’ajoutera si besoin.
tkt-offered-app = Tu as proposé ton aide.
tkt-withdraw = Retirer la proposition
tkt-join = Rejoindre la conversation
tkt-offer = Proposer mon aide
tkt-delete-ask = Supprimer ce ticket ?
tkt-delete-body = La conversation et ses fichiers disparaissent pour tous les participants. C’est irréversible.
tkt-gone = Ce ticket n’est pas ici
tkt-gone-body = Il a été supprimé, ou il est privé et tu n’y participes pas. Erreur W-404
tkt-gone-back = Retour à tes tickets
tkt-one-loading = Le ticket se charge
tkt-one-error = Le ticket n’a pas pu se charger
tkt-form-new = Nouvelle tâche ou nouveau ticket
tkt-form-edit = Modifier le ticket
tkt-form-to = À
tkt-form-to-must = À *
tkt-form-title-must = Titre *
tkt-form-no-title = Donne-lui un titre
tkt-form-no-to = Choisis pour qui il est
tkt-form-text = Texte
tkt-form-add-part = Ajouter une partie
tkt-part-text = Texte
tkt-part-checklist = Liste à cocher
tkt-part-choices = Choix
tkt-part-date = Une date
tkt-part-file = Un fichier
tkt-part-link = Un lien
tkt-part-person = Une personne
tkt-part-pictures = Photos de Médias
tkt-head-date = Date
tkt-head-file = Fichier
tkt-head-link = Lien
tkt-head-person = Personne
tkt-who-edits = Modifier et Supprimer sont pour qui l’a ouvert, et pour le bureau.
tkt-part-name = Nom de cette partie
tkt-part-item = Élément { $n }
tkt-part-add-item = Ajouter un élément
tkt-part-remove-item = Retirer l’élément { $n }
tkt-part-url = Adresse, commençant par https://
tkt-part-bad-url = Écris l’adresse entière, avec https://
tkt-part-move = Déplacer { $kind } avec les flèches
tkt-form-due = Échéance
tkt-form-time = Heure
tkt-form-no-time = Pas d’heure
tkt-form-nothing = Rien
tkt-form-follow = Le suivre
tkt-form-search = Chercher un nom, un titre ou une équipe
tkt-form-yourself = Toi-même
tkt-form-titles = Équipes et titres
tkt-form-people = Personnes
tkt-people-n = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
}
tkt-form-failed = Ce n’est pas parti. Tout ce que tu as écrit est toujours là. Réessaie. Erreur { $code }
tkt-form-not-saved = Non enregistré. Tes modifications sont toujours là. Réessaie. Erreur { $code }
tkt-form-waits = Tu es hors ligne. Ça part à ton retour.
tkr-title = Qui peut ouvrir des tickets à qui
tkr-always = Chacun peut toujours s’écrire une note et répondre aux tickets où il est.
tkr-opens = Qui ouvre
tkr-everyone = Tous ceux qui ont un compte
tkr-members = Membres
tkr-board = Membres du bureau
tkr-nobody = Personne
tkr-more = { $names } et { $n } de plus
tkr-can-open = { $name } : peuvent ouvrir des tickets à
tkr-cell = { $opener }, à { $target }
tkr-yes = Oui
tkr-no = Non
tkr-add-title = Ajouter un titre
tkr-add-target = Ajouter un destinataire
tkr-undo = Annuler
tkr-saved = Enregistré
tkr-not-saved = Non enregistré. Tes modifications sont toujours là. Réessaie. Erreur { $code }
tkr-loading = Chargement de qui peut ouvrir des tickets
tkr-error = Ça n’a pas pu se charger
inbox-open-ticket = Ouvrir le ticket

# P1.03, P3.01 to P3.07: a workshop's learning space, tasks and hand-ins
wpg-learning = Espace d’apprentissage
wpg-task-due = { $task } est à rendre { $when }
inbox-open-task = Ouvrir la tâche
inbox-open-team = Ouvrir ton équipe
ls-mentor = Mentor : { $name }
ls-you-mentor = C’est ton équipe à suivre
ls-task-n = Tâche { $n }
ls-task-title = Tâche { $n }. { $title }
ls-session-n = Séance { $n }
ls-due = À rendre { $when }
ls-was-due = Était à rendre { $when }
ls-no-end = Sans date limite
ls-open = Ouvrir
ls-done = Validé
ls-done-at = Validé, { $when }
ls-handed = Rendu
ls-handed-at = Rendu { $when }
ls-late-at = Rendu en retard, { $when }
ls-not-handed = Non rendu
ls-closed = Fermé
ls-closed-at = Fermé { $when }
ls-closed-by = Fermé par { $name }, { $when }
ls-reopened = Rouvert
ls-reopened-you = Rouvert pour toi
ls-reopened-by = { $name } l’a rouvert pour toi
ls-reopened-until = Rouvert jusqu’à { $when }
ls-error = L’espace d’apprentissage n’a pas chargé
ls-none = Pas encore de séances
ls-none-body = Elles apparaîtront ici avec leurs fichiers et leurs tâches, dès que l’organisation les ajoutera.
ls-offline = Tu es hors ligne
ls-offline-pc = Tu es hors ligne. Les séances et les fichiers déjà ouverts restent visibles. Rends ton travail à ton retour
ls-github = Ouvrir sur GitHub
ls-task-files = Fichiers de cette tâche
ls-your-work = Ton travail
ls-team-work = Le travail de ton équipe
ls-add = Ajouter un fichier, une photo ou un lien
ls-add-title = Ajouter à ton travail
ls-take-photo = Prendre une photo
ls-choose-photo = Choisir une photo
ls-choose-file = Choisir un fichier
ls-add-link = Ajouter un lien
ls-link-wrong = Colle l’adresse entière. Elle commence par https://
ls-note = Note
ls-hand-in = Rendre
ls-once = Tu ne peux rendre qu’une fois
ls-once-late = Tu ne peux rendre qu’une fois. Ce sera marqué en retard
ls-once-team = Un seul rendu pour toute l’équipe
ls-by = Par { $name }
ls-ask = Rendre maintenant ?
ls-ask-body = Tu ne peux rendre qu’une fois. Ensuite, seule l’organisation peut le rouvrir pour toi.
ls-not-yet = Pas encore
ls-hand-failed = Ton travail n’a pas été rendu. Il est toujours là. Réessaie. Erreur { $code }
ls-not-changed = Ça n’a pas été enregistré. Réessaie. Erreur { $code }
ls-stopped = L’envoi de { $name } s’est arrêté. Vérifie ta connexion et réessaie. Erreur { $code }
ls-uploading = Envoi de { $name }, { $far }
ls-so-far = { $at } sur { $size } Mo
ls-so-far-kb = { $at } sur { $size } Ko
ls-too-big = { $name } dépasse { $limit } Mo. Partage plutôt un lien Drive. Erreur F-413
ls-task-offline = Tu es hors ligne. Tes fichiers restent ici ; rends-les à ton retour
ls-task-error = Cette tâche n’a pas chargé
ls-session-error = Cette séance n’a pas chargé
ls-session-offline = Tu es hors ligne. Le texte s’affiche ; les fichiers s’ouvrent une fois enregistrés sur ce téléphone
ls-session-offline-pc = Tu es hors ligne. Le texte s’affiche ; les fichiers s’ouvriront à ton retour
ls-team-files = Fichiers de ton équipe
ls-with = Avec { $names }
ls-and = { $names } et { $last }
ls-no-job = Pas encore de travail d’équipe
ls-no-job-by = { $name }, qui suit ton équipe, l’écrit. Tu reçois une note dès qu’il est là.
ls-no-job-body = La personne qui suit ton équipe l’écrit. Tu reçois une note dès qu’il est là.
ls-team-error = Ton équipe n’a pas chargé
ls-code = Erreur { $code }
ls-missed = séance { $n } manquée
ls-missed-more = séances { $names } et { $last } manquées
ls-n-of-tasks = { $n } sur { $of } tâches
hi-title = Rendus
hi-tab-check = À vérifier
hi-tab-done = Validés
hi-tab-missing = Manquants
hi-n-of = { $n } sur { $of } rendus
hi-n-of-teams = { $n } équipes sur { $of } ont rendu
hi-closes = Ferme { $when }
hi-task = Tâche
hi-team-in = Équipe { $n }
hi-late = Rendu en retard
hi-by = Par { $name }, { $when }
hi-late-by = Par { $name }, en retard, { $when }
hi-email = Envoyer un e-mail
hi-email-n = Écrire aux { $n }
hi-edit = Modifier la tâche
hi-open-again = Rouvrir les rendus
hi-reopen-some = Rouvrir pour certaines personnes
hi-select = Sélectionner des personnes
hi-n-selected = Sélection : { $n }
hi-close = Fermer les rendus maintenant ?
hi-close-left = { $n ->
    [one] { $n } personne n’a pas encore rendu.
   *[other] { $n } personnes n’ont pas encore rendu.
}
hi-close-body = C’est affiché comme fermé. Tu peux le rouvrir.
hi-close-now = Fermer maintenant
hi-close-failed = Les rendus n’ont pas été fermés. Réessaie. Erreur { $code }
hi-comment-for = Commentaire pour { $who }
hi-reopen = Rouvrir
hi-reopen-for = Rouvrir pour { $who }
hi-reopen-title = Rouvrir les rendus pour
hi-everyone = Tout le monde
hi-choose = Choisir des personnes
hi-reopen-all = Rouvrir pour tout le monde
hi-until = Jusqu’à *
hi-reopen-failed = Ça n’a pas été rouvert. Réessaie. Erreur { $code }
hi-none = Rien de rendu pour l’instant
hi-none-body = { $task } est à rendre { $day } à { $time }.
hi-none-left = Plus rien à vérifier
hi-none-left-body = Les nouveaux rendus apparaissent ici.
hi-none-done = Rien de validé pour l’instant
hi-none-missing = Il ne manque personne
hi-done-failed = La validation n’a pas été enregistrée. Ton commentaire est toujours là. Réessaie. Erreur { $code }
hi-file-gone = { $name } ne s’est pas ouvert. Il n’est peut-être plus dans le Drive. Réessaie. Erreur { $code }
hi-file-not = { $name } ne s’est pas ouvert. Réessaie. Erreur { $code }
hi-offline = Tu es hors ligne. Ce que tu as ouvert reste visible. Vérifie les travaux à ton retour
hi-error = Les rendus n’ont pas chargé
hi-one-error = Ce rendu n’a pas chargé
hi-who = Nom
hi-how = État
hi-handed-on = Rendu le
hi-done-on = Validé le
te-title = Tâches
te-new = Nouvelle tâche
te-task = Tâche
te-all = Toutes les personnes acceptées
te-everyone = Tout le monde
te-groups = Groupes
te-teams = Équipes
te-choose = Choisir des personnes
te-specific = Certaines personnes
te-add-people = Ajouter des personnes
te-search = Chercher par nom
te-take-off = Retirer { $name }
te-every-team = Toutes les équipes
te-n-done = { $n } sur { $of } validés
te-n-of = { $n } sur { $of }
te-closed-n = Fermé, rendus : { $n }
te-by = par { $name }
te-name = Titre *
te-for = Pour
te-for-must = Pour *
te-which-groups = Quels groupes *
te-which-teams = Quelles équipes *
te-one = Rendus
te-one-team = Un pour l’équipe
te-one-each = Un par personne
te-session = Séance
te-no-session = Aucune séance
te-text = Consignes
te-close = Fermeture des rendus
te-no-end = Sans date limite
te-pick-end = Choisir une date
te-counts = Compte pour le certificat
te-late = Accepter les rendus en retard
te-close-now = Fermer les rendus maintenant
te-reopen = Rouvrir les rendus
te-delete = Supprimer la tâche
te-order = Changer l’ordre
te-order-failed = L’ordre n’a pas été enregistré. Réessaie. Erreur { $code }
te-no-title = Donne un titre à la tâche
te-no-groups = Choisis au moins un groupe
te-no-teams = Choisis au moins une équipe
te-no-people = Choisis au moins une personne
te-failed = Tes modifications n’ont pas été enregistrées. Elles sont toujours là. Réessaie. Erreur { $code }
te-leave = Quitter sans enregistrer ?
te-leave-body = Tes modifications de « { $task } » seront perdues.
te-leave-new = La nouvelle tâche sera perdue.
te-stay = Continuer
te-delete-n = Supprimer la tâche { $n } ?
te-delete-title = Supprimer { $title } ?
te-delete-people = { $n ->
    [one] { $n } personne l’a déjà rendue.
   *[other] { $n } personnes l’ont déjà rendue.
}
te-delete-teams = { $n ->
    [one] { $n } équipe l’a déjà rendue.
   *[other] { $n } équipes l’ont déjà rendue.
}
te-delete-body = Leurs fichiers vont dans « Deleted media » sur le Drive, et la tâche disparaît avec son suivi.
te-delete-none = Personne ne l’a encore rendue.
te-delete-failed = La tâche n’a pas été supprimée. Réessaie. Erreur { $code }
te-keep = La garder
te-none = Pas encore de tâches
te-none-body = Les tâches sont facultatives. Ajoutes-en une pour demander un rendu après une séance.
te-error = Les tâches n’ont pas chargé
mt-group-tasks = Tâches de ton groupe
mt-team-tasks = Tâches de ton équipe
mt-people = Personnes
mt-nobody = Personne pour l’instant
mt-for = Pour les certificats
mt-sign-team = Valider l’équipe
mt-sign-group = Valider le groupe
mt-signed-off = Validé
mt-by = Par { $name }, { $when }
mt-signed = { $name } : validé
mt-signed-by = Validé par { $name }, { $when }
mt-sign = Valider { $name }
mt-take-back = Annuler la validation
mt-sign-failed = La validation n’a pas été enregistrée. Réessaie. Erreur { $code }
mt-email-team = Écrire à l’équipe
mt-email-group = Écrire au groupe
mt-job = Travail : { $name }
mt-does = Ce que fait l’équipe
mt-add = Ajouter
mt-edit = Modifier le travail de l’équipe
mt-no-job = Pas encore de travail d’équipe
mt-no-title = Donne un titre au travail
mt-job-failed = Le travail de l’équipe n’a pas été enregistré. Ton texte est toujours là. Réessaie. Erreur { $code }
mt-none = Tu ne suis pas encore d’équipe
mt-none-body = Les mentors se choisissent dans Groupes et équipes.
mt-person-error = Le travail de cette personne n’a pas chargé
mt-offline = Tu es hors ligne. Valide à ton retour
mw-my-team = Mon équipe
mw-my-group = Mon groupe
mw-n-check = { $n ->
    [one] { $n } rendu à vérifier
   *[other] { $n } rendus à vérifier
}
mw-n-people = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
}
mw-n-tasks = { $n ->
    [one] { $n } tâche
   *[other] { $n } tâches
}

## P4.03 Fit the name, P4.09 Edit one certificate

ce-fit = Ajuster le nom
ce-edit = Modifier ce certificat
ce-title = Certificat de { $name }
ce-only = Seul ce certificat change
ce-name-on = Nom sur le certificat
ce-smaller = Plus petit
ce-bigger = Plus grand
ce-two = Sur deux lignes
ce-shrink = Réduire si besoin
ce-two-long = Deux lignes si le nom est long
ce-shrink-zone = Réduire à la zone
ce-drag-name = Fais glisser le nom pour le déplacer. Seul ce certificat change.
ce-drag = Fais glisser une zone pour la déplacer
ce-reset = Réinitialiser
ce-for = Pour { $name } seulement
ce-another = Utiliser un autre modèle
ce-by = Importé par { $by }
ce-saved = Enregistré
ce-saved-name = Enregistré. Le journal garde l’ancien et le nouveau nom
ce-old-version = Cette personne a encore la version d’avant. Pour lui donner celle-ci, appuie sur Renvoyer à côté du certificat
ce-not-saved = Tes changements ne sont pas enregistrés. Ils sont toujours là. Réessaie. Erreur { $code }
ce-error = Le certificat ne s’est pas chargé

## P4.10 Every certificate, and Create

ca-tabs = Quoi afficher
ca-tab-all = Certificats
ca-tab-designs = Modèles
ca-pdfs = Télécharger les PDF
ca-create = Créer un certificat
ca-create-yes = Créer
ca-from-label = Atelier ou événement
ca-search = Chercher un atelier ou un événement
ca-kind = Type
ca-all = Tous
ca-attendees = Participants
ca-created-kind = Créés à la main
ca-certificate = Certificat
ca-from = Origine
ca-date = Date
ca-no-event = Aucun événement
ca-no-event-line = Créés à part
ca-workshop-in = Atelier, { $month }
ca-none-body = Ils sont faits pour tout le monde à la fin de la dernière séance d’un atelier.
ca-none-create = Ils sont faits pour tout le monde à la fin de la dernière séance d’un atelier. Tu peux aussi en créer un.
ca-no-match = Aucun certificat ne correspond à ces filtres
ca-no-match-body = { $what } n’a { $state ->
    [to-confirm] aucun certificat à confirmer.
    [held] aucun certificat en attente.
    [confirmed] pas encore de certificat confirmé.
    [withdrawn] aucun certificat retiré.
   *[other] aucun certificat.
}
ca-clear = Effacer les filtres
ca-error = Les certificats ne se sont pas chargés
ca-design = Modèle
ca-needs-line = Écris le texte
ca-preview = Aperçu
ca-back-to-form = Retour au formulaire
ca-created = Créé. { $name } a reçu une note dans Boîte de réception ; la page de vérification est en ligne
ca-created-alone = Créé. La page de vérification est en ligne. Télécharge le PDF et donne-le à { $name }
ca-not-created = Le certificat n’a pas été créé. Tes réponses sont toujours là. Réessaie. Erreur { $code }

# P4.08 What the check page shows
ckp-title = Ce que montre la page de vérification
ckp-whole = Tout l’atelier
ckp-only = Seulement pour { $name }
ckp-always = Toujours : nom, numéro d’étudiant, atelier et mois
ckp-always-own = Toujours : nom, numéro d’étudiant et mois
ckp-covered = Ce que l’atelier a couvert
ckp-github = Le GitHub de l’atelier
ckp-project = Projet final
ckp-text-all = Texte pour tous
ckp-hand-ins = Leurs fichiers rendus
ckp-repos = Leur dépôt GitHub, s’ils en ont donné un
ckp-everyone = Pour tous, { $what }
ckp-add-file = Ajouter un fichier
ckp-tasks = Tâches
ckp-their-project = Le projet final de { $name }
ckp-text = Texte
ckp-repo = Dépôt GitHub
ckp-hide = Laisse une partie vide pour la cacher
ckp-repo-wrong = Mets l’adresse d’un dépôt, comme github.com/wameedh/embedded-systems
ckp-saved-all = Enregistré. Les pages de vérification de l’atelier montrent ceci maintenant
ckp-saved = Enregistré. La page de vérification de { $name } montre ceci maintenant
ckp-preview = Aperçu
ckp-error = Ce que montre la page de vérification n’a pas chargé
ckp-theirs = Son rendu, { $what }
ckp-their-repo = Son dépôt GitHub

# Un certificat pour toute une équipe (P4.04, P4.10)
cc-each-person = Chaque personne
cc-one-per-team = Un par équipe
cc-n-members = { $n ->
    [one] { $n } membre
   *[other] { $n } membres
}
cc-team-line = { $state }. { $who }
cc-members = Membres, affichés sur la page de vérification
cc-make-teams = { $n ->
    [one] Créer { $n } certificat d’équipe
   *[other] Créer { $n } certificats d’équipe
}
cc-no-teams = Pas encore de certificats d’équipe
cc-no-teams-body = Chacun porte le nom de l’équipe, et tous ses membres le reçoivent.
cc-done-teams = { $n ->
    [one] { $n } certificat d’équipe confirmé. Ses membres ont reçu une note dans Boîte de réception et peuvent l’ouvrir.
   *[other] { $n } certificats d’équipe confirmés. Les membres ont reçu une note dans Boîte de réception et peuvent ouvrir le leur.
}
cc-done-teams-made = { $n ->
    [one] { $n } certificat d’équipe est prêt à confirmer.
   *[other] { $n } certificats d’équipe sont prêts à confirmer.
}
cc-teams-not-made = Les certificats d’équipe n’ont pas été créés. Réessaie. Erreur { $code }
ca-whose = Pour qui
ca-one-person = Une personne
ca-a-team = Une équipe
ca-team-name = Nom de l’équipe
ca-members = Membres
ca-no-account = { $name }, sans compte
ca-add-member = Ajouter un membre
ca-needs-team = Écris le nom de l’équipe
ca-needs-member = Ajoute au moins un membre
ca-team-shows = La page de vérification affiche le nom de l’équipe et ses membres avec leur numéro d’étudiant
ca-created-team = Créé. Les membres de { $name } ont reçu une note dans Boîte de réception ; la page de vérification est en ligne
ca-created-team-some = Créé. La page de vérification est en ligne. Les membres qui ont un compte ont reçu une note dans Boîte de réception ; donne le PDF aux autres de { $name }
ckp-always-team = Toujours : le nom de l’équipe, ses membres avec leur numéro d’étudiant, et le mois

# P4.11 Avis avant le certificat, P4.12 les réponses, P4.05 le formulaire
fd-ask = Demander un avis avant le certificat
fd-who = À qui
fd-everyone = À tous ceux qui reçoivent un certificat
fd-chosen = À des personnes choisies
fd-search = Rechercher des personnes
fd-came-all = { $n } séances sur { $all }
fd-nobody = Personne n’y participe encore
fd-no-match = Personne à ce nom
fd-people-error = Les personnes n’ont pas chargé
fd-questions = Questions
fd-edit-questions = Modifier les questions
fd-off = Désactivé
fd-on = Activé. { $questions }, { $who }
fd-on-none = Activé. Pas encore de questions
fd-everyone-line = tous ceux qui reçoivent un certificat
fd-people-n = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
}
fd-questions-title = Questions d’avis
fd-picture = Image ou GIF, rien à répondre
fd-scale = { $kind } de { $from } à { $to }
fd-preview = Voir comme un membre
fd-preview-note = Aperçu. Rien n’est envoyé ; c’est ce que voient les membres.
fd-delete-body = { $count ->
    [one] 1 personne y a déjà répondu.
   *[other] { $count } personnes y ont déjà répondu.
} Leurs réponses à cette question ne s’affichent plus.
fa-by = Afficher les avis
fa-by-workshop = Par atelier
fa-by-person = Par personne
fa-answered = { $n } réponses sur { $all }
fa-asked-everyone = Demandé à tous ceux qui reçoivent un certificat
fa-asked-chosen = Demandé à des personnes choisies
fa-last = { $n ->
    [one] 1 avis, { $month }
   *[other] { $n } avis, le dernier en { $month }
}
fa-since = { $n ->
    [one] 1 avis, { $month }
   *[other] { $n } avis depuis { $month }
}
fa-asked-times = { $n ->
    [one] Demandé une fois
   *[other] Demandé { $n } fois
}
fa-nobody = Personne n’a encore répondu
fa-none-said = Pas de réponse à cette question
fa-none = Pas encore d’avis
fa-none-body = Les réponses s’affichent ici dès qu’un atelier ou un événement demande un avis et que des certificats sont ouverts.
fa-error = Les avis n’ont pas chargé
fa-person = Personne
fa-workshop = Atelier
fa-question = Question
fa-answer = Réponse
fa-sent = Envoyé
fa-export-title = Avis
fa-n-answers = { $n ->
    [one] 1 réponse
   *[other] { $n } réponses
}
ff-title = Ton certificat est prêt
ff-intro = { $name }. { $n ->
    [1] D’abord une question des organisateurs, ou passe-la.
    [2] D’abord deux questions des organisateurs, ou passe-les.
    [3] D’abord trois questions des organisateurs, ou passe-les.
    [4] D’abord quatre questions des organisateurs, ou passe-les.
    [5] D’abord cinq questions des organisateurs, ou passe-les.
   *[other] D’abord { $n } questions des organisateurs, ou passe-les.
}
ff-skip = Passer
ff-send = Envoyer
ff-unsent = Pas envoyé. Réessaie, ou passe. Erreur { $code }

# P7.14 Meetings
mee-meetings = Réunions
mee-upcoming = À venir
mee-upcoming-n = À venir, { $n }
mee-history = Historique
mee-new = Nouvelle réunion
mee-edit = Modifier la réunion
mee-n-invited = { $n ->
    [one] { $n } personne invitée
   *[other] { $n } personnes invitées
}
mee-n = { $n ->
    [one] { $n } réunion
   *[other] { $n } réunions
}
mee-none = Aucune réunion à venir.
mee-none-past = Aucune réunion pour l’instant.
mee-choose = Choisis une réunion pour la lire ici.
mee-loading = Chargement des réunions
mee-error = Les réunions n’ont pas chargé
mee-one-loading = Chargement de la réunion
mee-one-error = La réunion n’a pas chargé
mee-gone = Cette réunion n’est pas là
mee-gone-body = Elle a été annulée, ou elle ne t’est pas ouverte.
mee-gone-back = Retour aux réunions
mee-search = Titre, personne ou mot d’un compte rendu
mee-no-match = Aucune réunion ne correspond
mee-report-by = Compte rendu de { $name }
mee-no-report = Pas encore de compte rendu
mee-row-closed = Fermée à tous
mee-csv = CSV
mee-pdf = PDF
mee-title = Titre
mee-day = Jour
mee-time = Heure
mee-place = Lieu
mee-people = Personnes
mee-people-none = Personne pour l’instant
mee-programme = Programme
mee-invite = { $n ->
    [one] Inviter { $n } personne
   *[other] Inviter { $n } personnes
}
mee-invite-none = Inviter
mee-save = Enregistrer
mee-again = Inviter à nouveau
mee-no-title = Écris un titre.
mee-no-day = Choisis son jour.
mee-no-time = Choisis son heure.
mee-no-place = Écris où elle a lieu.
mee-no-people = Choisis qui est invité.
mee-not-sent = Les invitations ne sont pas parties. Ce que tu as écrit est gardé ; réessaie. Erreur { $code }
mee-not-saved = Pas enregistré. Ce que tu as écrit est toujours là ; réessaie. Erreur { $code }
mee-offline-form = Hors ligne. Ce que tu écris est gardé jusqu’à ton retour.
mee-search-people = Nom, titre ou équipe
mee-chosen = Choisis, { $n }
mee-by-title = { $n ->
    [one] { $n } personne, par titre
   *[other] { $n } personnes, par titre
}
mee-remove = Retirer { $name }
mee-titles = Titres et équipes
mee-done = Terminé
mee-when = Quand
mee-where = Où
mee-invited = Invités
mee-came = Présents
mee-came-of = { $n } sur { $of }
mee-by = Par
mee-added = Ajouté par { $name }
mee-someone = quelqu’un
mee-add = Y ajouter
mee-write = Écrire le compte rendu
mee-edit-report = Modifier le compte rendu
mee-see = Qui peut la voir
mee-see-invited = Les personnes invitées
mee-see-board = Le bureau
mee-see-members = Tous les membres
mee-see-nobody = Personne
mee-see-nobody-body = Gardée dans l’historique, fermée à tous, même aux personnes venues. Seuls toi et l’administrateur de l’app pouvez la rouvrir.
mee-cancel = Annuler la réunion
mee-cancel-ask = Annuler cette réunion ?
mee-keep = La garder
mee-cancel-body = Toutes les personnes invitées sont prévenues, et ce qui y a été ajouté disparaît.
mee-add-title = Ajouter à la réunion
mee-text = Texte
mee-text-body = Listes, tableaux et liens
mee-picture = Image ou GIF
mee-file = Fichier
mee-question = Une question à tous
mee-question-body = Tout élément de formulaire : un choix, une date, une réponse courte
mee-ask-it = Poser la question
mee-answer-send = Envoyer ma réponse
mee-answer-change = Changer ma réponse
mee-not-added = Pas ajouté. Réessaie. Erreur { $code }
mee-report = Compte rendu
mee-said = Ce qui a été dit et décidé
mee-who-came = Qui est venu
mee-nobody-ticked = Personne de coché
mee-no-words = Écris d’abord ce qui a été dit.
mee-save-report = Enregistrer le compte rendu
mee-report-not-saved = Le compte rendu n’est pas enregistré. Il est toujours là ; réessaie. Erreur { $code }
mee-saved = { $n ->
    [one] Compte rendu enregistré. La personne invitée peut le lire.
   *[other] Compte rendu enregistré. Les { $n } personnes invitées peuvent le lire.
}
mee-written-by = Écrit par { $name }, { $when }
mee-closed = Personne ne peut voir cette réunion. { $name } l’a fermée le { $day }.
mee-closed-nobody = Personne ne peut voir cette réunion.
mee-open-again = La rouvrir
mee-no-pdf = Le PDF n’a pas été fait. Réessaie. Erreur { $code }
inbox-open-meeting = Ouvrir la réunion

## P8.02 Membres inactifs, P8.03 Revenus
ina-title = Membres inactifs
ina-tab-inactive = Inactifs, { $n }
ina-tab-inactive-bare = Inactifs
ina-tab-again = Revenus, { $n }
ina-again = Revenus
ina-rule-3 = Aucun pointage ni tâche terminée pendant trois mois. Rien ne se passe tout seul : tu décides.
ina-rule-6 = Aucun pointage ni tâche terminée pendant un semestre. Rien ne se passe tout seul : tu décides.
ina-rule-12 = Aucun pointage ni tâche terminée pendant un an. Rien ne se passe tout seul : tu décides.
ina-after = Inactif après
ina-after-3 = Trois mois
ina-after-6 = Un semestre
ina-after-12 = Un an
ina-checked = Dernier pointage { $day }
ina-never-checked = Jamais pointé
ina-task = Dernière tâche { $day }
ina-no-task = Aucune tâche terminée
ina-remove = Retirer leurs titres
ina-remove-one = Retirer les titres de { $name } ?
ina-remove-n = { $n ->
    [one] Retirer les titres de { $n } personne ?
   *[other] Retirer les titres de { $n } personnes ?
}
ina-remove-body = Leurs pouvoirs partent avec les titres. Certificats, étoiles et historique restent. Ils peuvent les récupérer depuis Revenus.
ina-then = Ensuite : { $titles }
ina-then-none = Ensuite : un compte sans titre
ina-remove-do = Retirer
ina-removed-one = Titres retirés pour { $a }.
ina-removed-two = Titres retirés pour { $a } et { $b }.
ina-removed-n = { $n ->
    [one] Titres retirés pour { $n } personne.
   *[other] Titres retirés pour { $n } personnes.
}
ina-failed = Rien n’a changé. Réessaie. Erreur { $code }
ina-none = Personne n’est inactif
ina-none-3 = Tout le monde a pointé ou fini une tâche ces trois derniers mois.
ina-none-6 = Tout le monde a pointé ou fini une tâche ce semestre.
ina-none-12 = Tout le monde a pointé ou fini une tâche cette dernière année.
ina-error = La liste ne s’est pas chargée
ina-again-lead = Les personnes dont les titres ont été retirés et qui sont revenues. Les titres ne reviennent pas tout seuls.
ina-again-none = Personne n’est encore revenu
ina-again-none-body = Quand un inactif pointe ou finit une tâche, il apparaît ici.
ina-did-checked = A pointé le { $day }
ina-did-handed = A rendu une tâche le { $day }
ina-did-task = A fini une tâche le { $day }
ina-was = Était { $titles }. Titres retirés le { $day }
ina-give = Rendre les titres
ina-give-to = Rendre ses titres à { $name }
ina-powers-too = Les pouvoirs reviennent avec.
ina-not-now = Pas maintenant
ina-give-do = Rendre
ina-given = { $name } est à nouveau { $titles }.
ina-and = { $a } et { $b }
ina-col-titles = Titres
ina-col-checked = Dernier pointage
ina-col-task = Dernière tâche terminée
ina-col-was = Titres retirés
ina-col-removed = Retirés le
ina-col-back = Retour le
ina-col-place = Atelier

## P8.04 Présences d’une personne
pat-of = Présences : { $name }
pat-year = Cette année
pat-events = Événements
pat-n-accepted = Séances où il y avait une place
pat-n-came = Présences
pat-n-justified = Absences justifiées
pat-n-absent = Absences sans prévenir
pat-n-late = Pointages avec plus de 15 minutes de retard
pat-came = { $gender ->
    [female] Venue
   *[other] Venu
}
pat-came-at = { $gender ->
    [female] Venue, pointée à { $time }
   *[other] Venu, pointé à { $time }
}
pat-justified = { $gender ->
    [female] Pas venue, justifié
   *[other] Pas venu, justifié
}
pat-justified-why = { $gender ->
    [female] Pas venue. Justifié : { $reason }
   *[other] Pas venu. Justifié : { $reason }
}
pat-absent = { $gender ->
    [female] Pas venue, sans prévenir
   *[other] Pas venu, sans prévenir
}
pat-is-justified = Justifié
pat-not-marked = Les présences n’ont pas été prises
pat-why = Pourquoi
pat-none = Pas encore d’événements
pat-none-body = Chaque atelier et événement où { $name } a une place apparaît ici, avec sa présence.
pat-error = L’historique ne s’est pas chargé

# P8.01 Badges and stars.
bdg-title = Badges et étoiles
bdg-tab-badges = Badges
bdg-tab-waiting = À confirmer, { $n }
bdg-tab-waiting-none = À confirmer
bdg-tab-rules = Règles des étoiles
bdg-tab-due = Étoiles à donner, { $n }
bdg-tab-due-none = Étoiles à donner
bdg-new = Nouveau badge
bdg-by-rule-silent = Par une règle, s’affiche sans validation. { $rule }
bdg-by-rule-confirm = Par une règle, tu confirmes chacun. { $rule }
bdg-by-hand-line = À la main
bdg-by-hand-about = À la main. { $about }
bdg-people = { $n ->
    [one] { $n } personne
   *[other] { $n } personnes
}
bdg-on = { $badge } : on peut l’obtenir
bdg-rule-scan = { $n ->
    [one] Scanner le QR
   *[other] Scanner le QR { $n } fois
}
bdg-rule-scan-workshop = { $n ->
    [one] Scanner le QR à un atelier
   *[other] Scanner le QR { $n } fois en atelier
}
bdg-rule-check_in = { $n ->
    [one] Pointer une fois
   *[other] { $n } pointages
}
bdg-rule-check_in-workshop = { $n ->
    [one] Pointer à un atelier
   *[other] { $n } pointages en atelier
}
bdg-rule-certificate = { $n ->
    [one] Obtenir son premier certificat
   *[other] Obtenir { $n } certificats
}
bdg-rule-helped = { $n ->
    [one] Aider à un événement du club
   *[other] Aider à { $n } événements du club
}
bdg-rule-helped-workshop = { $n ->
    [one] Aider à un atelier
   *[other] Aider à { $n } ateliers
}
bdg-rule-ticket = { $n ->
    [one] Terminer un ticket
   *[other] Terminer { $n } tickets
}
bdg-rule-handed_in = { $n ->
    [one] Rendre une tâche
   *[other] Rendre { $n } tâches
}
bdg-rule-year = { $rule } dans l’année
bdg-rule-place = { $rule }, { $place }
bdg-nth = { $n ->
    [1] 1er
   *[other] { $n }e
}
bdg-met-check_in = { $n ->
    [1] Premier pointage
   *[other] { $nth } pointage
}
bdg-met-certificate = { $n ->
    [1] Premier certificat confirmé
   *[other] { $nth } certificat confirmé
}
bdg-met-helped = { $n ->
    [1] A aidé pour la première fois
   *[other] A aidé pour la { $nth } fois
}
bdg-met-ticket = { $n ->
    [1] Premier ticket terminé
   *[other] { $nth } ticket terminé
}
bdg-met-handed_in = { $n ->
    [1] Première tâche rendue
   *[other] { $nth } tâche rendue
}
bdg-met-day = { $what } { $day }
bdg-waiting-lead = Suggéré par tes règles de badges. Les membres ne voient un badge qu’une fois confirmé.
bdg-not-now = Pas maintenant
bdg-confirm = Confirmer
bdg-confirm-n = Confirmer { $n }
bdg-confirmed-one = Badge confirmé pour { $a }. Visible dès maintenant.
bdg-confirmed-two = Badges confirmés pour { $a } et { $b }. Ils les voient maintenant.
bdg-confirmed-n = { $n ->
    [one] { $n } badge confirmé. Visible dès maintenant.
   *[other] { $n } badges confirmés. Ils les voient maintenant.
}
bdg-passed = { $n ->
    [one] Pas donné pour l’instant.
   *[other] { $n } pas donnés pour l’instant.
}
bdg-waiting-none = Rien à confirmer
bdg-waiting-none-body = Quand quelqu’un remplit une règle de badge, il apparaît ici.
bdg-pick = Sélectionner { $name }
bdg-rules-lead = Les étoiles s’affichent sur le profil public. Tu les donnes selon les points visibles ici et ce que tu sais de la personne.
bdg-mode = Comment les étoiles sont données
bdg-mode-decide = Je décide
bdg-mode-suggest = Me suggérer
bdg-mode-give = Donner automatiquement
bdg-every = Une étoile tous les
bdg-points = { $n ->
    [one] { $n } point
   *[other] { $n } points
}
bdg-most = Au plus
bdg-most-n = { $n ->
    [one] { $n } étoile par an
   *[other] { $n } étoiles par an
}
bdg-most-label = Étoiles par an
bdg-from = Les points viennent de
bdg-from-check_in = Pointages
bdg-from-ticket = Tickets terminés
bdg-from-helped = Aide aux événements
bdg-from-low-ticket = tickets terminés
bdg-from-low-helped = aide aux événements
bdg-from-none = Rien ne compte
bdg-from-body = Points pour chacun. 0 ne compte pas.
bdg-points-label = Points
bdg-number = Un nombre de { $from } à { $to }
bdg-add-rule = Ajouter une règle
bdg-add-rule-title = Une étoile quand quelqu’un
bdg-remove-rule = Retirer cette règle
bdg-star-when = Une étoile pour ceci
bdg-due-lead = Suggéré par ta règle : une étoile tous les { $points }.
bdg-due-lead-more = Suggéré par tes règles des étoiles.
bdg-due-line = { $points }, a passé { $line } le { $day }
bdg-give-star = Donner une étoile
bdg-star-given = Étoile donnée à { $name }. Elle s’affiche sur son profil maintenant.
bdg-star-passed = Pas d’étoile pour { $name } pour l’instant.
bdg-due-none = Aucune étoile à donner
bdg-due-none-body = Personne n’a franchi de règle depuis ta dernière visite.
bdg-due-decide-body = Tu décides : personne n’est suggéré. Change cela dans Règles des étoiles.
bdg-due-give-body = Les étoiles sont données automatiquement. Change cela dans Règles des étoiles.
bdg-name = Nom *
bdg-name-none = Donne-lui un nom
bdg-mark = Marque
bdg-mark-icon = Choisir une icône
bdg-mark-image = Envoyer une image
bdg-icon-bulb = Ampoule
bdg-icon-check = Coche
bdg-icon-certificate = Certificat
bdg-icon-people = Personnes
bdg-icon-trophy = Trophée
bdg-icon-projects = Puce
bdg-icon-star = Étoile
bdg-icon-clock = Horloge
bdg-image-kinds = Carré, PNG, JPG ou SVG, jusqu’à 2 Mo
bdg-image-big = Trop lourd. Jusqu’à 2 Mo. Erreur F-413
bdg-image-wrong = Ni PNG, ni JPG, ni SVG. Erreur F-415
bdg-image-failed = Non envoyée. Réessaie. Erreur { $code }
bdg-image-sending = Envoi, { $n } %
bdg-image-size = { $name }, { $size }
bdg-image-none = Choisis une image
bdg-choose = Choisir
bdg-replace = Remplacer
bdg-about = Texte au survol
bdg-about-help = Facultatif. Vide, seuls le nom et la date s’affichent.
bdg-early = Montrer avant qu’il soit gagné
bdg-early-body = Dans À obtenir sur le profil de chacun
bdg-how = Comment on l’obtient
bdg-by-rule = Par une règle
bdg-by-hand = À la main
bdg-when = Quand
bdg-when-scan = Scanne le QR
bdg-when-check_in = Pointe
bdg-when-certificate = Obtient un certificat
bdg-when-helped = Aide
bdg-when-ticket = Termine un ticket
bdg-when-handed_in = Rend une tâche
bdg-at = À
bdg-at-any = N’importe quoi au club
bdg-at-workshop = N’importe quelle séance d’atelier
bdg-least = Au moins
bdg-times = { $n ->
    [one] Une fois
   *[other] { $n } fois
}
bdg-times-year = { $n ->
    [one] Une fois dans l’année
   *[other] { $n } fois dans l’année
}
bdg-add-condition = Ajouter une condition
bdg-remove-condition = Retirer cette condition
bdg-silent = S’affiche sans validation
bdg-silent-body = Désactivé : chacun attend dans À confirmer
bdg-delete = Supprimer ce badge
bdg-delete-ask = Supprimer { $badge } ?
bdg-delete-body = Personne ne l’a. Il ne peut pas être récupéré.
bdg-delete-do = Supprimer
bdg-give = Donner { $badge }
bdg-give-this = Le donner à des personnes
bdg-find = Nom, nom d’utilisateur ou matricule
bdg-give-n = Donner à { $n }
bdg-give-none = Donner
bdg-nobody = Personne trouvé
bdg-have = Qui l’a
bdg-take = Reprendre à { $name }
bdg-given-one = Badge donné à { $a }. Visible dès maintenant.
bdg-given-n = { $n ->
    [one] Badge donné à { $n } personne. Visible dès maintenant.
   *[other] Badge donné à { $n } personnes. Visible dès maintenant.
}
bdg-taken = Repris à { $name }.
bdg-from-by = { $day }, { $by }
bdg-undone = Annulé.
bdg-failed = Rien n’a changé. Réessaie. Erreur { $code }
bdg-saved = Enregistré.
bdg-error = Les badges ne se sont pas chargés
bdg-stars = Étoiles
bdg-stars-from = { $n }, { $who }
bdg-and = { $a } et { $b }
bdg-yours = Tes badges, { $n }
bdg-get = À obtenir
bdg-given-by = Donné par { $by }, { $day }.
bdg-have-n = { $n ->
    [one] { $n } personne l’a.
   *[other] { $n } personnes l’ont.
}
bdg-none = Pas encore de badges
bdg-none-body = Le premier arrive avec ton premier atelier.
bdg-me-line = { $n ->
    [one] { $n } badge
   *[other] { $n } badges
}
badge-came-about = Venu à un atelier Wameedh et pointé.
inbox-open-badges = Ouvrir tes badges
plog-badge_given = Badge { $title } donné
plog-badge_taken = Badge { $title } repris
audit-what-badge_given = A donné le badge { $title } à { $person }
audit-what-badge_taken = A repris le badge { $title } à { $person }
audit-what-badge_created = A créé le badge { $title }
audit-what-badge_edited = A modifié le badge { $title }
audit-what-badge_deleted = A supprimé le badge { $title }
audit-what-star_rules_changed = A changé les règles des étoiles
audit-kind-badge_given = Badge donné
audit-kind-badge_taken = Badge repris
audit-kind-badge_created = Badge créé
audit-kind-badge_edited = Badge modifié
audit-kind-badge_deleted = Badge supprimé
audit-kind-star_rules_changed = Règles des étoiles changées
audit-what-components_who = A changé qui voit les composants publics
audit-what-component_who = A changé qui voit { $where } dans les composants publics
audit-kind-components_who = Qui voit les composants

# P8.05 Year recap
rcp-your-year = Ton année { $years }
rcp-since = Prête depuis { $day }
rcp-opening = L’année { $of } à Wameedh
rcp-opening-line = Du premier atelier en { $first } au dernier pointage en { $last }.
rcp-in-pictures = Tu es sur { $what }
rcp-of-them = { $n } sont ici
rcp-with = { $place }. Avec { $names }.
rcp-two = { $a } et { $b }
rcp-and = { $a } et { $b }
rcp-took-and = Et { $n } que tu as prises
rcp-took = { $n ->
    [one] { $n } photo que tu as prise
   *[other] { $n } photos que tu as prises
  }
rcp-took-line = La plupart à { $album }.
rcp-thanks = Merci, { $name }.
rcp-thanks-took = { $n ->
    [one] { $n } photo pour que tout le monde se souvienne de l’année
   *[other] { $n } photos pour que tout le monde se souvienne de l’année
  }
rcp-save = Enregistrer en image
rcp-saved = Enregistrée dans tes photos
rcp-not-saved = La photo n’a pas été enregistrée. Autorise l’app à enregistrer des photos dans les paramètres du téléphone. Erreur { $code }
rcp-tap = Touche la lumière
rcp-step = Écran { $n } sur { $of }
rcp-before = Écran précédent
rcp-next = Écran suivant
rcp-a-video = Vidéo
rcp-comes = Ton bilan arrive en fin d’année
rcp-ready-on = Il sera prêt { $day }. On te préviendra dans ta boîte.
rcp-ready-later = On te préviendra dans ta boîte.
rcp-none = Pas de bilan pour cette année
rcp-none-body = Il y en a un pour chaque année où tu es venu, as aidé ou pris des photos.
rcp-not-loaded = Ton bilan ne s’est pas chargé
rcp-lost = Vérifie ta connexion et réessaie. Erreur { $code }
rcp-failed = Le serveur a répondu par une erreur. Réessaie dans un instant. Erreur { $code }
rcp-stars-year = { $n ->
    [one] { $n } étoile cette année
   *[other] { $n } étoiles cette année
  }
rcp-m-first-ever = Ton premier atelier
rcp-m-first = Premier atelier de l’année
rcp-m-certificate = Certificat
rcp-m-helped = { $n ->
    [one] Tu as aidé { $n } soir
   *[other] Tu as aidé { $n } soirs
  }
rcp-m-took = { $n ->
    [one] Tu as pris { $n } photo
   *[other] Tu as pris { $n } photos
  }
rcp-m-last = Ton dernier pointage, { $day }
rcp-n-evenings = { $n ->
    [one] { $n } soirée au club
   *[other] { $n } soirées au club
  }
rcp-n-hours = { $n ->
    [one] { $n } heure d’atelier
   *[other] { $n } heures d’atelier
  }
rcp-n-tasks = { $n ->
    [one] { $n } tâche faite
   *[other] { $n } tâches faites
  }
rcp-n-workshops = { $n ->
    [one] { $n } atelier
   *[other] { $n } ateliers
  }
rcp-n-certificates = { $n ->
    [one] { $n } certificat
   *[other] { $n } certificats
  }
rcp-n-tickets = { $n ->
    [one] { $n } ticket résolu
   *[other] { $n } tickets résolus
  }
rcp-n-took = { $n ->
    [one] { $n } photo prise
   *[other] { $n } photos prises
  }
rcp-n-borrowed = { $n ->
    [one] { $n } objet emprunté
   *[other] { $n } objets empruntés
  }
rcp-n-streak = { $n ->
    [one] { $n } semaine de suite
   *[other] { $n } semaines de suite
  }
rcp-n-points = { $n ->
    [one] { $n } point
   *[other] { $n } points
  }
rcp-n-stars = { $n ->
    [one] { $n } étoile
   *[other] { $n } étoiles
  }
rcp-l-evenings = { $n ->
    [one] soirée au club
   *[other] soirées au club
  }
rcp-l-hours = { $n ->
    [one] heure d’atelier
   *[other] heures d’atelier
  }
rcp-l-tasks = { $n ->
    [one] tâche faite
   *[other] tâches faites
  }
rcp-l-workshops = { $n ->
    [one] atelier
   *[other] ateliers
  }
rcp-l-certificates = { $n ->
    [one] certificat
   *[other] certificats
  }
rcp-l-tickets = { $n ->
    [one] ticket résolu
   *[other] tickets résolus
  }
rcp-l-took = { $n ->
    [one] photo prise
   *[other] photos prises
  }
rcp-l-borrowed = { $n ->
    [one] objet emprunté
   *[other] objets empruntés
  }
rcp-l-streak = { $n ->
    [one] semaine de suite
   *[other] semaines de suite
  }
rcp-l-points = { $n ->
    [one] point
   *[other] points
  }
rcp-l-stars = { $n ->
    [one] étoile
   *[other] étoiles
  }

inbox-open-recap = Ouvrir ton année
inbox-open-pictures = Ouvrir tes photos

rca-heading = Bilan de l’année
rca-year = Année
rca-templates = Modèles
rca-templates-of = Modèles de bilan, { $years }
rca-list = Ordre et liste
rca-rest = Tous les autres
rca-batch = Promotion { $year }
rca-title = Titre { $title }
rca-by-title = Titre
rca-chosen = Personnes choisies
rca-anyone = Un pointage cette année
rca-add = Ajouter un modèle
rca-add-it = Ajouter
rca-cancel = Annuler
rca-send-on = Envoyer le
rca-no-day = Pas encore de jour
rca-visible = Visible
rca-ever = Toujours
rca-days = Entre deux dates
rca-from = De
rca-until = Jusqu’à
rca-prepare = Préparer les bilans
rca-recaps = { $n ->
    [one] 1 bilan
   *[other] { $n } bilans
}
rca-making = Préparation de { $n }. { $done } déjà prêts. Tu peux quitter cette page.
rca-ready = { $n ->
    [one] 1 bilan est prêt.
   *[other] { $n } bilans sont prêts.
}
rca-go-out = Envoi le { $day }.
rca-sent = { $n ->
    [one] Envoyé à 1 personne, dans la boîte de réception et en notification.
   *[other] Envoyé à { $n } personnes, dans la boîte de réception et en notification.
}
rca-not-sent = Les bilans ne sont pas partis. Réessaie. Erreur { $code }
rca-not-saved = Ton changement n’a pas été enregistré. Réessaie. Erreur { $code }
rca-not-made = Les bilans n’ont pas été préparés. Réessaie. Erreur { $code }
rca-send = Envoyer maintenant
rca-again = Recommencer
rca-preview = Aperçu en tant que
rca-find = Nom
rca-edit = Modifier le bilan { $of }
rca-nothing = Rien pour { $name } cette année
rca-nothing-body = Aucun pointage, aucune tâche, aucune photo. { $name } n’a pas de bilan.
rca-not-loaded = Le bilan de l’année n’a pas chargé
rca-theirs-not-loaded = Ce bilan n’a pas chargé
rca-order = Quelqu’un qui correspond à deux modèles reçoit celui placé plus haut. Fais glisser pour changer l’ordre.
rca-template = Modèle
rca-who = Qui le reçoit
rca-screens = Écrans
rca-screens-n = { $n ->
    [one] 1 écran
   *[other] { $n } écrans
}
rca-changed = Modifié
rca-today = Aujourd’hui
rca-name = Nom
rca-no-name = Donne-lui un nom
rca-pick = Choisis pour qui
rca-a-batch = Une promotion
rca-a-title = Un titre
rca-a-people = Des personnes choisies
rca-which-batch = Quelle promotion
rca-which-title = Quel titre
rca-which-people = Quelles personnes
rca-start = Partir de
rca-remove = Retirer { $name }
rca-remove-ask = Retirer { $name } ?
rca-remove-body = Ceux qui l’avaient reçoivent le modèle suivant qui leur correspond. Un bilan déjà envoyé reste comme il est.
rca-remove-it = Retirer

rcp-s-opening = Ouverture
rcp-s-year = L’année sur la piste
rcp-s-numbers = Tes chiffres
rcp-s-stars = Tes étoiles
rcp-s-pictures = Photos et vidéos
rcp-s-picture = Une photo
rcp-s-took = Celles que tu as prises
rcp-s-light = La lumière et merci
rcp-s-own = Ton propre écran
rcp-s-own-line = Arrière-plan et calques au choix
rcp-say-opening = L’année de {"{"}name{"}"} à Wameedh
rcp-say-opening-line = Du premier atelier en {"{"}first{"}"} au dernier pointage en {"{"}last{"}"}.
rcp-say-pictures = Tu es sur {"{"}pictures{"}"}
rcp-say-picture = {"{"}story{"}"}
rcp-say-took = Et {"{"}took{"}"} que tu as prises
rcp-say-took-line = La plupart à {"{"}album{"}"}.
rcp-say-thanks = Merci, {"{"}name{"}"}.
rcp-say-thanks-line = {"{"}evenings{"}"} soirées au club, {"{"}stars{"}"} étoiles, et {"{"}took{"}"} photos pour que tous les autres se souviennent de l’année.
rce-template-info = { $who }. Les modifications ici changent tous les bilans issus de ce modèle.
rce-of = Le bilan { $of }
rce-posted = Publié { $day }. Tes modifications apparaîtront à sa prochaine ouverture.
rce-not-posted = Pas encore envoyé. Tes changements restent quand les bilans sont préparés.
rce-added = Écran ajouté après { $screen }. Enregistre pour le garder.
rce-added-for = Écran ajouté après { $screen }. Enregistre pour le montrer à { $name }.
rce-saved = Enregistré
rce-not-saved = Non enregistré. Réessaie. Erreur { $code }
rce-save = Enregistrer
rce-saving = Enregistrement
rce-preview = Aperçu
rce-reset = Revenir au modèle
rce-reset-ask = Annuler tous les changements pour { $name } ?
rce-reset-body = Ce bilan montre à nouveau les écrans de son modèle.
rce-leave = Partir sans enregistrer ?
rce-stay = Continuer
rce-lost = Tes changements sur ces écrans seront perdus.
rce-without = { $name } ne reçoit pas cet écran : il n’y a rien à y mettre.
rce-add-screen = Ajouter un écran
rce-remove-screen = Retirer cet écran
rce-s-in = Photos et vidéos où ils sont
rce-s-took = Photos qu’ils ont prises
rce-p-text = Un texte
rce-p-text-line = Une phrase en grand
rce-p-picture = Une photo
rce-p-picture-line = Une photo avec son histoire
rce-p-pictures = Photos
rce-p-pictures-line = Une planche de photos
rce-p-number = Un chiffre
rce-p-number-line = Un chiffre et ce qu’il veut dire
rce-background = Arrière-plan
rce-back-plain = Uni
rce-back-trace = La piste
rce-back-file = Envoyé
rce-choose-file = Choisir un fichier
rce-replace = Remplacer
rce-remove = Retirer
rce-choose = Choisir une photo
rce-sending = Envoi, { $n } %
rce-file-415 = { $name } n’a pas pu être lu. Utilise un JPG, PNG, WebP ou MP4. Erreur { $code }
rce-file-413 = { $name } dépasse 20 Mo. Choisis un fichier plus léger. Erreur { $code }
rce-file-failed = { $name } n’a pas été envoyé. Réessaie. Erreur { $code }
rce-layers = Calques
rce-add-layer = Ajouter un calque
rce-remove-layer = Retirer ce calque
rce-l-text = Texte
rce-l-text-line = Avec des champs remplis pour chacun
rce-l-number = Un chiffre ou des étoiles
rce-l-pictures = Photos ou vidéos
rce-l-trace = La piste
rce-l-trace-line = Le long du bord de début
rce-l-bulb = L’ampoule
rce-l-moments = Les points de l’année
rce-text = Texte
rce-title = Titre
rce-empty = Écris quelque chose, ou retire cet écran
rce-blank = Ajouter un champ
rce-blank-pick = Choisis ce qui le remplit
rce-blank-name = Prénom
rce-blank-year = L’année du club
rce-blank-first_day = Leur premier jour au club
rce-blank-last_day = Leur dernier jour au club
rce-blank-workshop = L’atelier où ils sont le plus venus
rce-style = Style
rce-style-display = Très grand
rce-style-title = Titre
rce-style-heading = Sous-titre
rce-style-body = Texte
rce-style-caption = Petit
rce-colour = Couleur
rce-colour-ink = Encre
rce-colour-copy = Doux
rce-colour-muted = Discret
rce-colour-light = Lumière
rce-anim = Animation
rce-a-rise = Apparaît en montant
rce-a-count = Compte
rce-a-stars = Les étoiles s’allument une à une
rce-a-fade = Apparaît
rce-a-pile = Pile de photos
rce-a-none = Aucune
rce-starts = Début
rce-starts-trace = Quand la piste l’atteint
rce-starts-after = Après le calque précédent
rce-delay = Délai
rce-delay-0 = Aucun
rce-delay-2 = 0,2 s
rce-delay-5 = 0,5 s
rce-delay-10 = 1 s
rce-number = Nombre
rce-shown-as = Affiché comme
rce-as-number = Un chiffre
rce-as-stars = Étoiles
rce-stat-evenings = Soirées au club
rce-stat-hours = Heures d’atelier
rce-stat-tasks = Tâches faites
rce-stat-workshops = Ateliers
rce-stat-certificates = Certificats
rce-stat-tickets = Tickets répondus
rce-stat-took = Photos prises
rce-stat-borrowed = Composants empruntés
rce-stat-streak = Semaines d’affilée
rce-stat-points = Points
rce-stat-stars = Étoiles
rce-no-stars = Quelqu’un sans étoile n’a pas cet écran.
rce-no-other = Qui n’en a pas ne voit pas ce chiffre.
rce-which = Lesquelles
rce-what-in = Celles où ils sont
rce-what-one = Une photo
rce-what-took = Celles qu’ils ont prises
rce-what-chosen = Celles choisies
rce-how-many = Combien
rce-count-1 = 1
rce-count-3 = 3
rce-count-6 = 6
rce-count-9 = 9
rce-count-12 = 12
rce-pictures-n = Photos, { $n } affichées
rce-add-pictures = Ajouter des photos
rce-use = Utiliser
rce-removed = Retirée : { $picture }.
rce-no-pictures = Il n’y a pas de photo de { $name } cette année.

audit-what-recap_template_created = A créé le modèle de bilan { $title }
audit-what-recap_template_edited = A modifié un modèle de bilan
audit-what-recap_template_deleted = A retiré le modèle de bilan { $title }
audit-what-recap_edited = A modifié le bilan de { $person }
audit-kind-recap_template_created = Modèle de bilan créé
audit-kind-recap_template_edited = Modèle de bilan modifié
audit-kind-recap_template_deleted = Modèle de bilan retiré
audit-kind-recap_edited = Bilan modifié

alumni-name = Anciens
alumni-title = On y travaille
alumni-body = Anciens : un espace pour ceux qui ont étudié ici et construit des choses avec Wameedh.

rce-saved-for = Enregistré. Ça s’affichera à sa prochaine ouverture du bilan.

# P6.06 Projects (235:81038 to 235:83017)
prj-yours = Ton projet
prj-you-mentor = Tu en es le mentor
prj-mentor-name = Mentor { $name }
prj-no-mentor = Pas encore de mentor
prj-looking-for = Cherche { $what }
prj-n-places = { $n ->
    [one] 1 place
   *[other] { $n } places
}
prj-none-left = Plus de place
prj-hidden-since = Caché depuis le { $day }
prj-open = Ouverts aux candidatures
prj-to-join = Projets à rejoindre
prj-n-open = { $n ->
    [one] { $n } ouvert
   *[other] { $n } ouverts
}
prj-n-waiting = { $n } en attente
prj-requests = Candidatures
prj-requests-n = Candidatures { $n }
prj-shown-n = Affichés { $n }
prj-hidden-n = Cachés { $n }
prj-new = Nouveau projet
prj-more = Que faire de { $name }
prj-loading = Chargement des projets
prj-error = Les projets ne se sont pas chargés
prj-one-error = Le projet ne s’est pas chargé
prj-none = Aucun projet ouvert pour l’instant
prj-none-hidden = Rien n’est caché
prj-edit = Modifier
prj-mentor = Mentor
prj-shown = Affiché dans Projets
prj-show-team = Afficher l’équipe
prj-delete = Supprimer le projet
prj-delete-title = Supprimer { $name } ?
prj-delete-leaves = Il quitte Projets.
prj-delete-told = { $n ->
    [one] La personne de l’équipe reçoit une note dans sa boîte.
   *[other] Les { $n } membres de l’équipe reçoivent une note dans leur boîte.
}
prj-mentor-for = Mentor de { $name }
prj-find-mentor = Nom, identifiant ou carte étudiant
prj-mentor-gets = { $name } reçoit le pouvoir mentor pour ce projet : son équipe, ses tâches et ses demandes.
prj-make-mentor = Nommer mentor
prj-not-saved = Ce n’est pas enregistré. Réessaie. Erreur { $code }
prj-name = Nom
prj-objective = Objectif
prj-who-for = Qui tu cherches
prj-choose = Choisir quelqu’un
prj-who-sees = Qui le voit
prj-no-name = Donne un nom au projet

# P6.07 A project (237:79885)
prj-looking = Recherche
prj-places = Places
prj-left-of = { $left } sur { $all } restantes
prj-none-left-short = Aucune
prj-team = L’équipe
prj-ask = Demander à rejoindre
prj-ask-again = Redemander
prj-ask-name = Demander à rejoindre { $name }
prj-part = La partie que tu prendrais
prj-part-search = Cherche, ou écris le tien
prj-part-own = Prendre « { $part } »
prj-why = Pourquoi ce projet
prj-send = Envoyer
prj-not-sent = Ce n’est pas parti. Réessaie. Erreur { $code }
prj-asked = Tu as demandé le { $day }. La réponse arrivera dans ta boîte.
prj-withdraw = Retirer
prj-not-this-time = Pas cette fois
prj-refused-word = Pas cette fois. { $name } : « { $word } »
prj-refused-said = Pas cette fois. « { $word } »
prj-full = Plus de place.
prj-elsewhere = Tu es dans { $name }. Quitte-le d’abord, ou demande à son mentor.
prj-not-open = Tu ne peux pas demander à rejoindre celui-ci.
prj-gone = Ce projet n’est pas ici
prj-gone-body = Il a été retiré ou caché. Erreur W-404
prj-all = Tous les projets
prj-log-in = Se connecter pour demander à rejoindre

# P6.08 Applications (237:81763)
prj-requests-loading = Chargement des candidatures
prj-requests-error = Les candidatures ne se sont pas chargées
prj-no-requests = Aucune demande en attente
prj-quote = « { $words } »
prj-profile = Profil
prj-accept = Accepter
prj-accepted-me = Accepté par toi, { $day }
prj-accepted-by = Accepté par { $name }, { $day }
prj-accepted = Accepté le { $day }
prj-on-team = { $name } est dans l’équipe
prj-not-for = Pas cette fois pour { $name }
prj-word-for = Un mot pour { $name } (facultatif)
prj-answered-already = Quelqu’un y a déjà répondu, ou la dernière place est prise. Erreur { $code }
audit-what-project_made = A créé le projet { $where }
audit-what-project_changed = A modifié le projet { $where }
audit-what-project_hidden = A caché le projet { $where }
audit-what-project_shown = A affiché le projet { $where }
audit-what-project_deleted = A supprimé le projet { $where }
audit-what-project_joined = A ajouté { $person } au projet { $where }
audit-what-project_left = A retiré { $person } du projet { $where }
audit-kind-project_made = Projet créé
audit-kind-project_changed = Projet modifié
audit-kind-project_hidden = Projet caché
audit-kind-project_shown = Projet affiché
audit-kind-project_deleted = Projet supprimé
audit-kind-project_joined = Arrivée dans un projet
audit-kind-project_left = Départ d’un projet
inbox-open-project = Ouvrir le projet
inbox-open-requests = Ouvrir les candidatures

## The project space (P6.19)
psp-tasks = Tâches
psp-team = Équipe
psp-about = À propos
psp-open = Ouvrir l’espace du projet
psp-to-do = À faire
psp-handed = Rendu
psp-validated = Validé
psp-everyone = Tout le monde
psp-by = D’ici le { $when }
psp-by-in = d’ici le { $when }
psp-handed-on = Rendu le { $when }
psp-validated-on = Validé le { $when }
psp-next = Ensuite : { $task }
psp-you = { $name } (toi)
psp-new-task = Nouvelle tâche
psp-to-check = Rendus à vérifier
psp-waiting = T’attend
psp-none = Pas encore de tâches
psp-none-body = { $name } les ajoute ici.
psp-loading = Chargement du projet
psp-error = Les tâches ne se sont pas chargées
psp-repository = Dépôt
psp-started = Commencé
psp-leave = Quitter le projet
psp-leave-title = Quitter { $project } ?
psp-leave-told = { $name } reçoit une note.
psp-leave-repository = Tu perds l’accès au dépôt ; tes rendus restent.
psp-leave-stays = Tes rendus restent.
psp-leave-do = Quitter
psp-not-in = Tu n’es dans aucun projet pour l’instant
psp-see = Voir les projets à rejoindre
psp-add = Ajouter quelqu’un
psp-add-to = Ajouter quelqu’un à { $project }
psp-add-do = Ajouter
psp-part = Sa partie
psp-take-off = Retirer de l’équipe
psp-take-off-title = Retirer { $name } de { $project } ?
psp-take-off-body = Cette personne reçoit une note. Ses rendus restent.
psp-no-place = Plus de place, ou cette personne est déjà dans un projet. Erreur { $code }
psp-ask-body = Tu ne peux rendre qu’une fois. Ensuite, seul le mentor peut le rouvrir pour toi.
psp-their-work = Le travail de { $name }
psp-team-work = Le travail de l’équipe
psp-word-team = Un mot pour l’équipe (facultatif)
psp-validate = Valider
psp-reopen = Rouvrir
psp-all = Toute l’équipe
psp-due = À rendre
psp-no-date = Sans date
psp-delete-handed = Ce qui a été rendu disparaît aussi. Ses fichiers vont dans « Deleted media » sur le Drive.
audit-what-project_task_made = A créé une tâche dans le projet { $where }
audit-what-project_task_deleted = A supprimé une tâche du projet { $where }
audit-kind-project_task_made = Tâche de projet créée
audit-kind-project_task_deleted = Tâche de projet supprimée

# P6.01 Club, P6.02 About Wameedh, P6.17 First-year guide. Between stars: bold.
clb-about = À propos de Wameedh
clb-guide = Guide de première année
clb-guide-who = Pour les étudiants tout juste arrivés à l’IGEE.
clb-loading = Chargement
clb-not-loaded = Cette page ne s’est pas chargée
clb-guide-not-loaded = Le guide ne s’est pas chargé
clb-edit = Modifier
clb-light-on = Allumer la lumière
clb-light-off = Éteindre la lumière
clb-about-text = Le club scientifique de l’IGEE (ex INELEC), à l’Université de Boumerdès. Des étudiants apprennent à d’autres étudiants l’électronique, les systèmes embarqués, la programmation et la robotique, à travers des ateliers, des compétitions nationales et des projets.
clb-board = Le bureau, { $from } à { $to }
clb-contact = Contact
clb-email = E-mail
clb-what = Ce qu’est un club
clb-what-line = Des étudiants qui organisent pour des étudiants
clb-what-1 = Un club, c’est un groupe d’étudiants qui organise des choses pour d’autres étudiants : ateliers, compétitions, sorties et projets. *Personne ne te note.* Tu apprends en construisant avec des gens qui ont un ou deux ans d’avance.
clb-what-2 = L’IGEE a plusieurs clubs. Chacun a son sujet ; celui de Wameedh, c’est l’électronique, les systèmes embarqués, la programmation et la robotique. Tu peux être dans plusieurs.
clb-why = Pourquoi en rejoindre un
clb-why-line = Ce que tu y gagnes et que les cours ne donnent pas
clb-why-1 = Dans un club, tu *fabriques* ce que les cours ne font qu’expliquer : une carte que tu as soudée, un robot qui court, du code qui tourne sur une puce.
clb-why-2 = Tu rencontres les étudiants qui savent quel prof explique bien et à quoi doit ressembler un compte rendu de TP, et plus tard, des gens qui recrutent.
clb-when = Quand rejoindre
clb-when-line = Plus tôt que tu ne crois
clb-when-1 = Ton *premier semestre* est le meilleur moment. Les premiers ateliers de Wameedh ouvrent en octobre et ne demandent aucune expérience.
clb-when-2 = Guette l’appel sur Telegram et dans l’onglet Ateliers. Rejoindre plus tard, c’est bien aussi ; chaque semestre lance de nouveaux ateliers.
clb-videos = Wameedh en vidéos
clb-videos-line = Le club, le chemin du local, ce que nous faisons
clb-no-videos = Pas encore de vidéo
clb-no-title = Écris un titre
clb-pictures = Photos
clb-pictures-who = Tout le monde les voit, les visiteurs aussi.
clb-add-pictures = Ajouter une photo
clip-play = Lire { $name }
clip-lost = La vidéo ne s’est pas chargée
clip-lost-body = { $site } n’a pas répondu. Réessaie. Erreur G-502
rt-add-video = Ajouter une vidéo
rt-clip-link = Lien YouTube ou Drive
rt-clip-wrong = Utilise un lien YouTube ou Google Drive
audit-what-about_changed = A modifié À propos de Wameedh
audit-what-guide_changed = A modifié le guide de première année
audit-kind-about_changed = À propos de Wameedh modifié
audit-kind-guide_changed = Guide de première année modifié

# Achievements (P6.03 to P6.05)
ach-title = Réussites
ach-latest = Dernier résultat
ach-new = Nouveau résultat
ach-present = Présenter
ach-draft = Brouillon
ach-none = Pas encore de résultats
ach-not-loaded = Les réussites ne se sont pas chargées
ach-one-not-loaded = Ce résultat ne s’est pas chargé
ach-gone = Ce résultat n’est pas ici
ach-gone-body = Il a été retiré, ou le lien est faux. Erreur W-404
ach-about = À propos de cette compétition
ach-ours = Les résultats de Wameedh
ach-in-year = { $result } en { $year }
ach-full = Plein écran
ach-full-exit = Quitter le plein écran
ach-copied = Lien copié
ach-draft-who = Un brouillon. Seules les personnes qui peuvent modifier le voient.
ach-asked = Tu as demandé des photos à l’équipe médias le { $day }. Seules les personnes qui peuvent modifier voient ceci.
ach-asked-them = Des photos ont été demandées à l’équipe médias le { $day }. Seules les personnes qui peuvent modifier voient ceci.
ach-asked-open = Ouvrir le ticket
ach-story = L’histoire
ach-moments = Moments
ach-moments-n = Moments, { $n }
ach-all = Les { $n }
ach-team = L’équipe
ach-project = Le projet
ach-files = Fichiers
ach-link = Lien
ach-picture = Photo
ach-a-video = Vidéo
ach-video-long = Vidéo, { $length }
ach-photo-by = Photo de { $name }
ach-video-by = Vidéo de { $name }
ach-n-of = { $n } sur { $of }
ach-previous = Précédente
ach-next = Suivante
ach-keys-move = précédente, suivante
ach-keys-esc = Échap
ach-keys-leave = quitter
ach-present-close = Quitter la présentation
ach-save-draft = Enregistrer le brouillon
ach-publish = Publier
ach-published = Publié. C’est dans Réussites maintenant
ach-saved = Enregistré
ach-not-published = Ce n’est pas publié. Tes modifications sont gardées. Erreur { $code }
ach-no-event = Donne un nom à la compétition ou à l’événement
ach-result = Résultat
ach-event = Compétition ou événement *
ach-date = Date
ach-choose-day = Choisir une date
ach-place = Place
ach-where = Où
ach-strong = Ce qui l’a rendu fort
ach-fact-name = Nom
ach-fact-value = Valeur
ach-text-title = Titre
ach-add-part = Ajouter une partie
ach-only-event = Seule la compétition est nécessaire. Ce qui reste vide ne s’affiche pas.
ach-part-text = Texte
ach-part-fact = Un fait, comme un prix
ach-part-link = Un lien
ach-part-file = Un fichier
ach-part-person = Une personne
ach-part-pictures = Photos
ach-part-video = Une vidéo
ach-layout = Mise en page
ach-standard = Standard
ach-custom = Visuel personnalisé
ach-cover-photo = Photo de couverture
ach-cover-pick = En choisir une dans un album
ach-from-album = De l’album { $album }
ach-choose = Choisir
ach-change = Changer
ach-poster-up = Envoyer l’affiche
ach-poster-what = PNG, JPG ou PDF, jusqu’à 50 Mo. Elle remplace la couverture et le titre.
ach-choose-file = Choisir un fichier
ach-poster-kind = { $name } ne peut pas être utilisé. PNG, JPG ou PDF seulement. Erreur F-415
ach-poster-big = { $name } fait { $size }. La limite est de { $limit }. Erreur F-413
ach-poster-going = Envoi de { $name }, { $sent } sur { $of }
ach-poster-stopped = L’envoi s’est arrêté avant la fin. Réessaie. Erreur { $code }
ach-shot-kind = { $name } n’est ni une photo ni une vidéo. Erreur F-415
ach-media = Médias
ach-covers-hint = Couverture, jusqu’à 3. On passe de l’une à l’autre en glissant
ach-move-cover = Déplacer cette couverture
ach-choose-media = Choisir dans Médias
ach-add-media = Ajouter depuis Médias
ach-upload = Envoyer
ach-caption = Légende
ach-done = OK
ach-album = Album
ach-rated-hint = Seules les photos notées A ou B s’affichent d’abord. Filtre pour le reste.
ach-show-all = Tout afficher
ach-only-rated = Seulement A et B
ach-none-rated = Aucune photo notée A ou B dans cet album
ach-add = Ajouter
ach-add-n = Ajouter { $n }
ach-not-ready = Les photos ne sont pas prêtes ?
ach-ask-media = Demander des photos aux médias
ach-ask-title = Photos de { $name }
ach-need = Ce qu’il te faut
ach-by = Pour le
ach-no-day = Pas de date
ach-ask-hint = L’équipe médias reçoit un ticket. Tu peux publier sans attendre.
ach-ask = Demander
ach-not-asked = Ce n’est pas envoyé. Réessaie. Erreur { $code }
ach-asked-form = Demandé à l’équipe médias le { $day }. Tu peux publier maintenant ; leurs photos apparaîtront quand ils les ajouteront.
ach-add-person = Ajouter une personne
ach-person-hint = Nom, nom d’utilisateur, matricule, e-mail ou téléphone. Quelqu’un d’une autre université : tape le nom
ach-add-name = Ajouter { $name }
ach-add-name-who = Le nom seul, sans compte
ach-did = Ce que cette personne a fait
ach-team-of = { $n } personnes
ach-project-files = Le projet et les fichiers
ach-project-name = Nom du projet
ach-github = Lien GitHub
ach-add-files = Ajouter des fichiers
ach-who-sees = Qui le voit
ach-audience = Public
ach-as-seen = Tel que les gens le voient
ach-delete = Supprimer ce résultat
ach-delete-sure = Supprimer { $name } ?
ach-delete-what = Il quitte Réussites. Les photos de Médias restent dans leurs albums ; ce qui a été envoyé pour lui est supprimé.
ach-delete-yes = Supprimer
ach-deleted = { $name } supprimé.
ach-not-deleted = Ce n’est pas supprimé. Réessaie. Erreur { $code }
audit-what-result_written = A écrit le résultat { $name }
audit-what-result_published = A publié le résultat { $name }
audit-what-result_changed = A modifié le résultat { $name }
audit-what-result_deleted = A supprimé le résultat { $name }
audit-kind-result_written = Résultat écrit
audit-kind-result_published = Résultat publié
audit-kind-result_changed = Résultat modifié
audit-kind-result_deleted = Résultat supprimé

# Our members’ projects (P6.20, P6.21)
mwk-title = Projets de nos membres
mwk-profile = Projets
mwk-not-loaded = Cette page ne s’est pas chargée
mwk-one-not-loaded = Ce projet ne s’est pas chargé
mwk-none = Rien ici pour l’instant
mwk-gone = Ce projet n’est pas ici
mwk-and-team = { $name } et son équipe
mwk-bachelor = Projet de licence
mwk-master = Projet de master
mwk-club = Projet du club
mwk-personal = Projet personnel
mwk-hidden = Masqué. Seules les personnes qui peuvent modifier le voient.
mwk-add = Ajouter
mwk-shown = Afficher { $name }
mwk-not-changed = La liste n’a pas été enregistrée. Réessaie. Erreur { $code }
mwk-name = Titre
mwk-no-title = Donne un titre au projet
mwk-member = Membre
mwk-choose-member = Choisis qui l’a fait
mwk-person-hint = Nom, nom d’utilisateur, numéro étudiant, e-mail ou téléphone
mwk-kind = Type
mwk-kind-search = Cherche, ou écris un autre type
mwk-year = Année
mwk-files = Fichiers et liens
mwk-none-added = Aucun
mwk-add-file = Ajouter un fichier ou un lien
mwk-cover = Celle que la liste montre
mwk-delete = Supprimer ce projet
mwk-delete-sure = Supprimer ce projet ?
mwk-delete-what = Il quitte les projets de nos membres. Les photos de Médias restent dans leurs albums ; ce qui a été envoyé pour lui est supprimé.
audit-what-work_added = A ajouté le projet de membre { $name }
audit-what-work_shown = A affiché le projet de membre { $name }
audit-what-work_hidden = A masqué le projet de membre { $name }
audit-what-work_changed = A modifié le projet de membre { $name }
audit-what-work_deleted = A supprimé le projet de membre { $name }
audit-kind-work_added = Projet de membre ajouté
audit-kind-work_shown = Projet de membre affiché
audit-kind-work_hidden = Projet de membre masqué
audit-kind-work_changed = Projet de membre modifié
audit-kind-work_deleted = Projet de membre supprimé

# Membres (P6.22)
mbr-title = Membres
mbr-search = Nom, équipe ou compétence
mbr-teams = Équipes
mbr-a-to-z = De A à Z
mbr-many-teams = { $n ->
    [one] { $n } membre
   *[other] { $n } membres
} en { $teams ->
    [one] { $teams } équipe
   *[other] { $teams } équipes
}
mbr-many = { $n ->
    [one] { $n } membre
   *[other] { $n } membres
}
mbr-all = { $n ->
    [one] Ouvrir l’équipe
   *[other] Les { $n }
}
mbr-all-of = { $team }, les { $n }
mbr-team-n = { $team }, { $n }
mbr-know = { $n ->
    [one] { $n } membre connaît { $skill }
   *[other] { $n } membres connaissent { $skill }
}
mbr-none = Aucun membre ne correspond à « { $asked } ».
mbr-offline = Tu es hors ligne. Voici la liste du { $when }.
mbr-not-loaded = Les membres n’ont pas chargé
mbr-not-yours = Cette liste est pour les membres du club.
mbr-given = Ateliers donnés
mbr-since = Membre depuis
mbr-ticket = Ouvrir un ticket
mbr-profile = Profil complet
mbr-only = Seulement les champs que { $name } a choisi de montrer.
mbr-team-board = Bureau
mbr-team-media = Médias
mbr-team-projects = Projets
mbr-team-logistics = Logistique
mbr-team-sponsoring = Sponsoring
mbr-team-external = Relations extérieures
mbr-team-learning = Formation
mbr-team-events = Événements
titles-team = Équipe
titles-no-team = Aucune
titles-team-search = Chercher, ou écrire une nouvelle équipe
titles-add-team = Ajouter l’équipe { $team }

# Actualités (P6.23)
news-title = Actualités
news-none = Rien de publié pour l’instant.
news-not-loaded = Les actualités n’ont pas chargé
news-offline = Tu es hors ligne. Voici les publications du { $day }.
news-older = Plus anciennes
news-write = Écrire une publication
news-new = Nouvelle publication
news-edit = Modifier la publication
news-delete = Supprimer
news-picture = Photo en haut
news-picture-change = Changer ou retirer
news-picture-add = Ajouter une photo en haut
news-picture-not-sent = La photo n’a pas été ajoutée. Réessaie. Erreur { $code }
news-see = Qui le voit
news-see-all = Tout le monde, aussi sur wameedh.tech
news-see-members = Membres seulement
news-post = Publier
news-post-again = Republier
news-posted-all = Publié. C’est en tête des Actualités et sur wameedh.tech.
news-posted = Publié. C’est en tête des Actualités.
news-not-posted-server = Non publié : le serveur du club n’a pas répondu. Ton texte est gardé ; réessaie. Erreur { $code }
news-not-posted = Non publié. Ton texte est gardé ; réessaie. Erreur { $code }
audit-what-news_posted = A publié { $name } dans les Actualités
audit-what-news_changed = A modifié la publication { $name }
audit-what-news_deleted = A supprimé la publication { $name }
audit-kind-news_posted = Actualité publiée
audit-kind-news_changed = Actualité modifiée
audit-kind-news_deleted = Actualité supprimée

# Le calendrier du club (P6.24)
cal-title = Calendrier
cal-everything = Tout
cal-mine = Les miens
cal-pdf = PDF
cal-today = Aujourd’hui, { $day }
cal-from-to = Du { $from } au { $to }
cal-until = { $name } jusqu’au { $day }
cal-session = { $name }, séance { $n }
cal-you-in = Tu y es inscrit
cal-you-give = Tu l’animes
cal-you-invited = Tu es invité
cal-your-task = Ta tâche
cal-university = Université
cal-paused = Le club met les ateliers en pause
cal-may-move = Les dates peuvent encore bouger
cal-none = Rien dans les prochaines semaines.
cal-none-mine = Rien pour toi dans les prochaines semaines.
cal-not-loaded = Le calendrier ne s’est pas chargé
cal-meeting-not-loaded = La réunion ne s’est pas chargée
cal-offline = Tu es hors ligne. C’est le calendrier du { $when }.
cal-open-workshop = Ouvrir l’atelier
cal-open-meeting = Ouvrir la réunion
cal-open-task = Ouvrir la tâche
cal-col-day = Jour
cal-col-time = Heure
cal-col-what = Quoi
cal-col-where = Où, et qui
cal-count = { $n ->
    [one] 1 date
   *[other] { $n } dates
}
