import type Texts from "./Texts.ts";

/**
 * "de" before `name`, elided before a vowel, a mute h, or a y said as a vowel,
 * before a consonant, as French writes it: "l’écran de Marc", "l’écran d’Anne",
 * "l’écran d’Yves", "l’écran de Yann".
 */
function withPrepositionDe(name: string): string {
  return /^(?:[aeiouhàâäéèêëîïôöùûü]|y(?![aeiouyàâäéèêëîïôöùûü]))/iu.test(name)
    ? `d’${name}`
    : `de ${name}`;
}

/**
 * The support app in French. It speaks of the user as "la personne", so that
 * the pronouns that follow, "elle", fit everyone.
 */
export default {
  language: "fr",
  common: {
    back: "Retour",
    next: "Suivant",
    offline:
      "Le serveur de Cyrano est injoignable\u00a0: nouvel essai dans un instant.",
  },
  key: {
    welcomeTitle: "Aidez quelqu’un qui utilise Cyrano",
    haveCode: "J’ai un code",
    haveKey: "J’ai déjà une clé",
    savedNamesTitle: "Qui voulez-vous aider\u00a0?",
    addSomeone: "Ajouter quelqu’un",
    codeTitle: "Saisissez le code",
    codeLabel: "Le code",
    whereIsCodeTitle: "Où est le code\u00a0?",
    whereIsCodeInstructions: [
      [
        "La personne que vous aidez ouvre les réglages de Cyrano, à la page ",
        "Assistance à distance",
      ],
      [
        "Elle choisit ",
        "Ajouter un aidant",
        ", écrit votre nom, puis choisit ",
        "Générer un code",
      ],
      ["Elle vous lit les neuf chiffres. Le code est valable 10 minutes."],
    ],
    receivingKey: "Réception de la clé…",
    unknownCode:
      "Personne n’affiche ce code. Vérifiez que vous l’avez bien saisi\u00a0; si 10 minutes sont passées, demandez un nouveau code.",
    wrongCode:
      "Le code n’est pas le bon. Demandez à la personne que vous aidez de générer un nouveau code et saisissez-le ici.",
    interrupted:
      "La réception de la clé a été interrompue. Demandez un nouveau code et réessayez.",
    saveKeyTitle: "Enregistrez la clé",
    saveKeyLead:
      "Avec cette clé, vous aidez cette personne depuis n’importe quel ordinateur ou téléphone. Si vous perdez la clé, cette personne devra vous ajouter de nouveau.",
    openWhenAsked:
      "Quand elle vous demande de l’aide, au téléphone ou en personne, ouvrez cette page.",
    key: "Clé",
    saveToPasswordManager: "Enregistrer dans le gestionnaire de mots de passe",
    checkSaved:
      "Vérifiez que votre gestionnaire de mots de passe l’a enregistrée. S’il ne vous l’a pas proposé, copiez la clé et enregistrez-la vous-même, avec le nom ci-dessus.",
    copyKey: "Copier la clé",
    keyCopied: "Clé copiée",
    unlockTitle: (name) =>
      name === null ? "Déverrouillez avec votre clé" : `Aidez ${name}`,
    userName: "Personne",
    unlock: "Déverrouiller",
    invalidKey:
      "Ce n’est pas une clé Cyrano. Vérifiez que vous l’avez copiée en entier\u00a0: elle commence par CyranoKey_.",
    removeFromList: "Retirer de la liste",
    removalQuestion: (name) => `Retirer ${name} de la liste\u00a0?`,
    removalExplanation: (name) =>
      `Ce navigateur oublie le nom et la photo ${withPrepositionDe(name)}. La clé reste dans votre gestionnaire de mots de passe\u00a0: pour aider ${name} de nouveau, choisissez «\u00a0J’ai déjà une clé\u00a0».`,
    cancelRemoval: "Annuler",
    remove: "Retirer",
  },
  room: {
    helping: (name) => `Vous aidez ${name}`,
    waitingTitle: (name) => `Aidez ${name}`,
    waitingText: (name) =>
      `Quand ${name} vous demande de l’aide, appelez ${name} d’ici\u00a0: son ordinateur sonne et, si ${name} répond, vous verrez son écran et vous pourrez vous parler.`,
    connected: "En ligne",
    connecting: "Connexion…",
    helpAnother: "Aider une autre personne",
    microphoneDenied:
      "Le navigateur ne donne pas accès au micro à Cyrano\u00a0: autorisez-le dans les paramètres du site, puis appelez de nouveau.",
    callWithoutMicrophone: "Appeler sans micro",
    call: (name) => `Appeler ${name}`,
    callingTitle: (name) => `Vous appelez ${name}`,
    callingText: (name) =>
      `Quand ${name} répondra, vous verrez son écran et vous pourrez vous parler.`,
    reachingComputer: (name) =>
      `Appel vers l’ordinateur ${withPrepositionDe(name)}…`,
    ringingComputer: (name) =>
      `Ça sonne sur l’ordinateur ${withPrepositionDe(name)}`,
    hangUp: "Annuler",
  },
  remoteSupportSession: {
    connecting: (name) => `Connexion à l’écran ${withPrepositionDe(name)}…`,
    screenOf: (name) => `L’écran ${withPrepositionDe(name)}`,
    pointHintMouse: (name) =>
      `Cliquez sur un endroit, ou faites glisser sur une zone, pour l’indiquer à ${name}`,
    pointHintTouch: (name) =>
      `Maintenez le doigt sur un endroit pour l’indiquer à ${name}, ou maintenez puis faites glisser sur une zone\u00a0; touchez deux fois pour zoomer`,
    remoteSupportSessionWith: (name) => `Assistance à distance avec ${name}`,
    tools: "Outils",
    moveTools: "Faites glisser pour déplacer les outils",
    clearPointer: "Effacer le cadre",
    microphone: "Micro",
    turnOffMicrophone: "Couper le micro",
    turnOnMicrophone: "Activer le micro",
    noMicrophone: "Vous avez appelé sans micro",
    end: "Terminer la session d’assistance à distance",
    speaking: (name) => `${name} parle`,
    userMicrophoneOff: (name) =>
      `Le micro ${withPrepositionDe(name)} est coupé`,
    inRemoteSupportSession: (duration) =>
      `Session d’assistance à distance · ${duration}`,
    gestureHints: [
      { gesture: "Touchez deux fois\u00a0:", effect: "zoomer ou dézoomer" },
      {
        gesture: "Deux doigts\u00a0:",
        effect: "écarter pour zoomer, puis déplacer",
      },
      { gesture: "Maintenez\u00a0:", effect: "marquer un endroit" },
      {
        gesture: "Maintenez, puis glissez\u00a0:",
        effect: "marquer une zone",
      },
    ],
    closeGestureHints: "Fermer les astuces",
    showWholeScreen: "Afficher tout l’écran",
    notStartedTitle: "La session d’assistance à distance n’a pas démarré",
    notStartedText: (name) =>
      `La connexion à Cyrano a été coupée avant le début de la session d’assistance à distance. Revenez en arrière et appelez ${name} de nouveau.`,
    endedTitle: "La session d’assistance à distance est terminée",
    endedByUser: (name) =>
      `${name} a mis fin à la session d’assistance à distance.`,
    endedByYou: "Vous avez mis fin à la session d’assistance à distance.",
    notConnectedTitle: "Connexion impossible",
    notConnectedText: (name) =>
      `La connexion avec l’ordinateur ${withPrepositionDe(name)} n’a pas abouti\u00a0: l’un des deux réseaux bloque peut-être les sessions d’assistance à distance. Essayez depuis un autre réseau, par exemple les données mobiles de votre téléphone, et appelez ${name} de nouveau.`,
    connectionLostTitle: "La connexion a été perdue",
    connectionLostText: (name) =>
      `La connexion avec l’ordinateur ${withPrepositionDe(name)} a été coupée pendant la session d’assistance à distance. Si ${name} a encore besoin d’aide, appelez ${name} de nouveau.`,
    helperCallDeclinedTitle: (name) =>
      `${name} ne peut pas répondre pour le moment`,
    helperCallDeclinedText: () =>
      "L’appel a été refusé. Vous pouvez réessayer plus tard.",
    helperCallNotAnsweredTitle: (name) => `${name} n’a pas répondu`,
    helperCallNotAnsweredText: () =>
      "Son ordinateur a sonné pendant une minute. Réessayez plus tard\u00a0: l’appel manqué reste affiché sur son ordinateur.",
    helperCallUnreachableTitle: (name) =>
      `L’ordinateur ${withPrepositionDe(name)} ne répond pas`,
    helperCallUnreachableText:
      "Il est peut-être éteint, ou Cyrano n’est pas ouvert. Réessayez plus tard.",
    helperCallBusyTitle: (name) => `${name} est en train d’utiliser Cyrano`,
    helperCallBusyText: "Réessayez dans un instant.",
  },
} satisfies Texts;
