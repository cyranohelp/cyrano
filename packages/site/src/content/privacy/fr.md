---
title: "Politique de confidentialité"
description:
  "Où vont votre écran, votre voix et vos données quand vous utilisez Cyrano, en
  bref et en détail."
updated: "Décembre 2026"
heading: "Votre vie privée"
aiSupport:
  heading: "Quand vous demandez de l’aide à Cyrano"
  diagram:
    computer: "Votre ordinateur"
    aiProvider: "Votre fournisseur d’IA"
    aiProviders: "OpenAI ou Google Gemini"
    toAiProvider:
      screenshots: "Captures d’écran"
      voice: "Voix"
      memory: "Mémoire"
      accessibleName:
        "De votre ordinateur à votre fournisseur d’IA : captures d’écran, voix
        et mémoire"
    facts:
      when: "Seulement pendant que vous demandez de l’aide."
      where: "Rien ne nous parvient."
  questions:
    - question: "Cyrano regarde-t-il mon écran ?"
      answer:
        "Seulement pendant que vous lui demandez de l’aide. Il regarde votre
        écran pour trouver l’étape suivante, et s’arrête quand vous avez fini.
        Le reste du temps, sauf si vous répondez à l’appel d’un aidant, il ne
        regarde pas et n’écoute pas."
    - question: "Qui voit ce que je montre et ce que je dis ?"
      answer:
        "Seulement le fournisseur d’IA que vous avez choisi, OpenAI ou Google
        Gemini, avec votre propre clé. Tout va directement de votre ordinateur à
        lui, et rien ne nous parvient."
    - question: "Le fournisseur d’IA le garde-t-il ?"
      answer:
        "Quand vous avez fini, Cyrano supprime la conversation chez OpenAI.
        Gemini ne garde aucune conversation à supprimer, mais avec l’offre
        gratuite de Gemini, Google peut, selon l’endroit où vous vivez, utiliser
        ce que vous envoyez pour améliorer ses produits ; avec une offre
        payante, non. Ce qu’ils gardent d’autre de leur côté, comme des
        journaux, dépend de leurs propres conditions."
    - question: "De quoi Cyrano se souvient-il ?"
      answer:
        "De ce que vous avez demandé et de la façon dont cela s’est passé,
        pendant 7 jours, pour mieux vous comprendre la prochaine fois. Cette
        mémoire reste sur votre ordinateur et ne va au fournisseur d’IA que
        lorsque vous redemandez de l’aide. Dans les réglages, vous pouvez
        changer sa durée, la désactiver ou faire tout oublier à Cyrano."
    - question: "Cyrano peut-il cliquer ou taper à ma place ?"
      answer: "Non. Il vous montre où cliquer, et c’est vous qui le faites."
remoteSupport:
  heading: "Quand un aidant vous appelle"
  diagram:
    relayServer: "Notre serveur relais"
    relayServerRole: "Relaie l’appel, ne peut *pas* lire les messages"
    helperCall:
      label: "Appelle"
      accessibleName: "De votre aidant à notre serveur relais : l’appel"
    ring:
      label: "Sonne"
      accessibleName:
        "De notre serveur relais à votre ordinateur : l’appel sonne"
    screenAndVoice:
      screen: "Votre écran"
      conjunction: "et"
      voice: "votre voix"
      accessibleName:
        "De votre ordinateur à votre aidant : votre écran et votre voix,
        chiffrés"
    voiceAndPointer:
      voice: "Sa voix"
      conjunction: "et"
      pointer: "son pointeur"
      accessibleName:
        "De votre aidant à votre ordinateur : sa voix et son pointeur, chiffrés"
    computer: "Votre ordinateur"
    helper: "Votre aidant"
    facts:
      when: "Seulement après votre réponse"
      how: "Chiffré"
      where: "Jamais par notre serveur"
  questions:
    - question: "Qui peut m’appeler ?"
      answer:
        "Seulement les personnes que vous avez ajoutées comme aidants : chacune
        a saisi un code que votre ordinateur vous a montré. Personne d’autre ne
        peut vous appeler, pas même nous."
    - question: "Un aidant peut-il voir mon écran à mon insu ?"
      answer:
        "Non. Son appel sonne, et rien n’est partagé tant que vous ne répondez
        pas. Ensuite, il voit votre écran et vous entend, et il peut montrer des
        choses, mais il ne peut ni cliquer ni taper. Vous pouvez raccrocher à
        tout moment."
    - question: "L’appel passe-t-il par vos serveurs ?"
      answer:
        "Non. Votre écran et votre voix vont directement de votre ordinateur à
        celui de votre aidant, chiffrés, et personne ne les enregistre. Notre
        serveur relais ne fait que faire sonner l’appel et vous mettre en
        relation, avec des messages scellés qu’il ne peut pas lire."
detailsHeading: "Les détails"
---

### Qui est responsable

Cyrano est développé par Paolo Scanferla, sous le nom floor 0, à Vilnius, en
Lituanie. Au sens du RGPD, la loi de l’Union européenne sur la protection des
données, la responsabilité du traitement des données personnelles que décrit
cette politique incombe à Paolo Scanferla. Pour toute question sur vos données,
ou pour exercer vos droits, écrivez à
[privacy@cyrano.help](mailto:privacy@cyrano.help).

<!-- TO CONFIRM: when floor 0 is registered as a company, in January 2027, name it here as the controller, with its legal form, company code and postal address. -->

### Ce qui ne nous parvient jamais

Cyrano n’a pas de comptes, et aucun serveur à nous ne reçoit vos demandes. Ce
que vous montrez et dites quand vous demandez de l’aide va de votre ordinateur à
votre fournisseur d’IA, et une session d’assistance à distance va de votre
ordinateur à celui de votre aidant : rien de tout cela ne passe par nous. Ce
dont Cyrano se souvient, les noms et les photos de vos aidants, la clé de votre
fournisseur d’IA et vos réglages restent sur votre ordinateur. Tout comme le
journal de ce que l’application a fait, qui ne contient jamais ce que vous avez
dit ou montré.

### Votre fournisseur d’IA

Quand vous demandez de l’aide, l’application envoie vos captures d’écran, votre
voix, vos questions et ce dont elle se souvient au fournisseur d’IA que vous
avez choisi, OpenAI ou Google, avec votre propre clé. C’est une entreprise que
vous avez choisie et avec laquelle vous avez votre propre accord : elle traite
ce que vous envoyez selon ses propres conditions et sa propre politique de
confidentialité, pas les nôtres. Quand vous avez fini, l’application supprime la
conversation que garde OpenAI. Gemini ne garde aucune conversation à supprimer.
Avec l’offre gratuite de Gemini, Google peut utiliser ce que vous envoyez pour
améliorer ses produits, sauf si vous vivez dans l’Espace économique européen, en
Suisse ou au Royaume-Uni ; là, et avec une offre payante, il ne le fait pas.

### Assistance à distance

Pour ajouter un aidant, votre ordinateur affiche un code que l’aidant saisit
dans l’application web support.cyrano.help. Son navigateur reçoit ainsi une clé
que seuls votre ordinateur et le sien possèdent. Avec elle partent votre nom et,
si vous en avez choisi une, votre photo, que l’application web lui montre ; ils
repartent chaque fois que vous répondez à son appel.

Tant que Cyrano fonctionne, il reste connecté à notre serveur relais, une fois
pour chaque aidant, pour que vos aidants puissent vous appeler. Le serveur
relais transmet la clé, les appels et les messages qui lancent une session
d’assistance à distance, tous scellés, si bien qu’il ne peut pas les lire. Il
peut savoir que Cyrano fonctionne, mais pas qui vous êtes, et il n’enregistre
aucune adresse IP. Il garde ce dont il a besoin pour transmettre les messages
pendant quelques heures, même si sa base de données peut mettre quelques jours
de plus à l’effacer, et un journal de ses erreurs, sans aucun message ni adresse
IP, pendant un mois.

Pendant une session d’assistance à distance, votre écran (l’écran principal, si
vous en avez plusieurs), votre voix, ainsi que la voix et le pointeur de votre
aidant passent directement entre votre ordinateur et le sien, chiffrés, et
personne ne les enregistre. Pour trouver un chemin l’un vers l’autre, les deux
ordinateurs demandent d’abord à des serveurs publics de Google et de Cloudflare,
appelés serveurs STUN, leur propre adresse sur internet. Ces serveurs voient
l’adresse IP de chaque ordinateur. Ensuite, les deux ordinateurs se connectent
directement, donc chacun voit aussi l’adresse IP de l’autre.

### Pour les aidants

Si vous aidez quelqu’un avec Cyrano, l’application web support.cyrano.help garde
sur votre appareil uniquement les noms des personnes que vous aidez et leurs
photos, dans le stockage de votre navigateur jusqu’à ce que vous les retiriez,
et le fait que vous avez fermé ses astuces. Chaque clé reste dans votre
gestionnaire de mots de passe, si vous l’y avez enregistrée. Vos appels et les
sessions d’assistance à distance fonctionnent comme décrit plus haut : votre
voix et ce que vous montrez vont directement à leur ordinateur, chiffrés, et
votre navigateur demande son adresse aux mêmes serveurs STUN. Le nom et la photo
sous lesquels ils vous ont ajouté restent sur leur ordinateur. Nous ne gardons
aucune trace des visites de l’application web.

### Mises à jour

Sur un Mac, l’application consulte notre site une fois par heure pour trouver
une version plus récente. Sous Linux, le paquet que vous avez installé ajoute
notre dépôt à votre système, qui le consulte chaque fois qu’il cherche des mises
à jour. Nous comptons ces vérifications comme des visites du site, plus bas ; la
vérification d’un Mac nous indique aussi la version de l’application.

### Ce site

Le site n’utilise ni cookies, ni suivi, ni publicité. Pour chaque page ou
fichier que vous en obtenez, téléchargements compris, nous gardons la date et
l’heure, la page, la page qui y menait, ce que votre navigateur dit de lui-même
(comme son nom et votre système d’exploitation) et votre pays, mais jamais votre
adresse IP. Nous ne nous en servons que pour compter les visites et les
téléchargements, et nous les gardons un an. Si vous fermez la suggestion d’une
autre langue que fait le site, votre navigateur s’en souvient ; cela ne quitte
jamais votre navigateur.

### La liste d’attente pour Windows

Si vous laissez votre adresse e-mail pour savoir quand Cyrano fonctionnera sur
Windows, nous la gardons, avec la langue de la page, uniquement pour vous écrire
une fois, quand ce sera le cas, puis nous la supprimons. Chaque matin, les
adresses du jour nous sont envoyées par e-mail et supprimées du serveur ; elles
restent dans notre boîte mail jusqu’à ce que nous vous ayons écrit. La laisser
ne dépend que de vous, et vous pouvez nous demander de la supprimer à tout
moment.

### Les e-mails que vous nous écrivez

Si vous nous écrivez, nous gardons votre e-mail pendant un an pour vous répondre
et traiter votre demande, puis nous le supprimons.

### Pourquoi nous les avons, et combien de temps

- **Statistiques de visites et de téléchargements, et vérifications de mises à
  jour** : pour voir comment le site et l’application sont utilisés, et quelles
  versions fonctionnent encore. La loi le permet au titre de notre intérêt
  légitime, puisque rien de tout cela ne nous dit qui vous êtes. Gardées un an.
- **La connexion au serveur relais** : pour que vos aidants puissent vous
  appeler, le service que vous avez demandé en les ajoutant. Gardée quelques
  heures.
- **Votre adresse sur la liste d’attente** : parce que vous nous avez demandé de
  vous écrire, c’est-à-dire avec votre consentement. Gardée jusqu’à ce que nous
  vous ayons écrit.
- **Les e-mails que vous nous écrivez** : pour vous répondre, au titre de notre
  intérêt légitime, ou parce que la loi l’exige quand vous exercez vos droits.
  Gardés un an.

Nous ne vendons jamais vos données, nous ne les utilisons pas pour la publicité
et nous ne prenons aucune décision automatisée à votre sujet.

### Qui d’autre les traite

Amazon Web Services (AWS) fait fonctionner pour nous le site, le serveur relais
et la liste d’attente, dans ses centres de données de Stockholm, en Suède, dans
l’Union européenne. Son réseau répond à chaque visite du site et de
l’application web des aidants depuis l’endroit le plus proche de vous, qui peut
se trouver hors de l’Union européenne. AWS ne traite vos données que selon nos
instructions.

<!-- TO CONFIRM: the AWS company that the data processing agreement is with, and the safeguards, such as the standard contractual clauses, for what CloudFront handles outside the European Union. -->

Notre boîte mail, qui reçoit les e-mails que vous nous écrivez et les adresses
de la liste d’attente, est hébergée par FounderMail, un service de messagerie de
la société italienne Webco S.r.l.s. Il stocke les e-mails aux États-Unis, dans
les centres de données de Microsoft, avec les garanties que le droit de l’UE
exige pour cela : le cadre de protection des données UE–États-Unis et les
clauses contractuelles types de la Commission européenne. Il ne les traite que
selon nos instructions.

### Vos droits

Vous pouvez nous demander de vous montrer les données que nous avons sur vous,
de les corriger, de les supprimer, de limiter ce que nous en faisons, de cesser
de les utiliser ou de vous les remettre dans un format que vous pouvez emporter
ailleurs. Quand nous les avons avec votre consentement, vous pouvez le retirer à
tout moment. Écrivez à [privacy@cyrano.help](mailto:privacy@cyrano.help) : nous
répondons dans un délai d’un mois. Les statistiques de visites ne contiennent
rien qui nous dise lesquelles sont les vôtres, nous ne pouvons donc pas trouver
les vôtres pour vous les montrer ou les supprimer.

Si vous pensez que nous avons mal traité vos données, vous pouvez porter plainte
auprès de l’Inspection nationale de la protection des données de Lituanie
(Valstybinė duomenų apsaugos inspekcija, VDAI), sur
[vdai.lrv.lt](https://vdai.lrv.lt), ou auprès de l’autorité de protection des
données du pays de l’UE où vous vivez.

### Modifications de cette politique

Quand nous modifions cette politique, nous la modifions sur cette page, avec la
date en haut.
