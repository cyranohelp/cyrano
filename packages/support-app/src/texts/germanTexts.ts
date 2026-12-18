import type Texts from "./Texts.ts";

/**
 * The support app in German, which says "du", as the site does. It repeats the
 * name where English says "they": German pronouns would need the person's
 * gender.
 */
export default {
  language: "de",
  common: {
    back: "Zurück",
    next: "Weiter",
    offline:
      "Der Server von Cyrano ist gerade nicht erreichbar. Neuer Versuch in Kürze…",
  },
  key: {
    welcomeTitle: "Hilf jemandem, der Cyrano nutzt",
    haveCode: "Ich habe einen Code",
    haveKey: "Ich habe schon einen Schlüssel",
    savedNamesTitle: "Wem möchtest du helfen?",
    addSomeone: "Neue Person hinzufügen",
    codeTitle: "Gib den Code ein",
    codeLabel: "Code",
    whereIsCodeTitle: "Wo finde ich den Code?",
    whereIsCodeInstructions: [
      [
        "Die Person, der du hilfst, öffnet in den Einstellungen von Cyrano die Seite ",
        "Fernhilfe",
      ],
      [
        "Sie wählt ",
        "Helfer hinzufügen",
        ", gibt deinen Namen ein und wählt dann ",
        "Code erstellen",
      ],
      ["Sie liest dir die neun Ziffern vor. Der Code gilt 10 Minuten."],
    ],
    receivingKey: "Schlüssel wird empfangen…",
    unknownCode:
      "Dieser Code wird nirgends angezeigt. Prüfe, ob du ihn richtig eingegeben hast; wenn 10 Minuten vergangen sind, lass dir einen neuen Code geben.",
    wrongCode:
      "Der Code stimmt nicht. Bitte die Person, der du hilfst, einen neuen Code zu erstellen, und gib ihn hier ein.",
    interrupted:
      "Der Empfang des Schlüssels wurde unterbrochen. Lass dir einen neuen Code geben und versuche es noch einmal.",
    saveKeyTitle: "Speichere den Schlüssel",
    saveKeyLead:
      "Mit diesem Schlüssel hilfst du dieser Person von jedem Computer oder Handy aus. Wenn du ihn verlierst, muss sie dich neu hinzufügen.",
    openWhenAsked:
      "Wenn sie dich am Telefon oder persönlich um Hilfe bittet, öffne diese Seite.",
    key: "Schlüssel",
    saveToPasswordManager: "Im Passwort-Manager speichern",
    checkSaved:
      "Prüfe, ob dein Passwort-Manager ihn gespeichert hat. Falls er es nicht angeboten hat, kopiere den Schlüssel und speichere ihn selbst, mit dem Namen oben.",
    copyKey: "Schlüssel kopieren",
    keyCopied: "Schlüssel kopiert",
    unlockTitle: (name) =>
      name === null ? "Mit deinem Schlüssel entsperren" : `${name} helfen`,
    userName: "Person",
    unlock: "Entsperren",
    invalidKey:
      "Das ist kein Schlüssel von Cyrano. Prüfe, ob du ihn vollständig kopiert hast: Er beginnt mit CyranoKey_.",
    removeFromList: "Aus der Liste entfernen",
    removalQuestion: (name) => `${name} aus der Liste entfernen?`,
    removalExplanation: (name) =>
      `Dieser Browser vergisst Namen und Foto von ${name}. Der Schlüssel bleibt in deinem Passwort-Manager: Um ${name} wieder zu helfen, wähle „Ich habe schon einen Schlüssel“.`,
    cancelRemoval: "Abbrechen",
    remove: "Entfernen",
  },
  room: {
    helping: (name) => `Du hilfst ${name}`,
    waitingTitle: (name) => `${name} helfen`,
    waitingText: (name) =>
      `Wenn ${name} dich um Hilfe bittet, ruf ${name} von hier aus an: Der Computer klingelt, und wenn ${name} annimmt, siehst du den Bildschirm, und ihr könnt miteinander sprechen.`,
    connected: "Verbunden",
    connecting: "Verbindung wird hergestellt…",
    helpAnother: "Einer anderen Person helfen",
    microphoneDenied:
      "Der Browser gibt Cyrano keinen Zugriff auf das Mikrofon: Erlaube ihn in den Website-Einstellungen und rufe dann erneut an.",
    callWithoutMicrophone: "Ohne Mikrofon anrufen",
    call: (name) => `${name} anrufen`,
    callingTitle: (name) => `Du rufst ${name} an`,
    callingText: (name) =>
      `Sobald ${name} annimmt, siehst du den Bildschirm, und ihr könnt miteinander sprechen.`,
    reachingComputer: (name) => `Der Computer von ${name} wird angerufen…`,
    ringingComputer: (name) => `Es klingelt auf dem Computer von ${name}`,
    hangUp: "Abbrechen",
  },
  remoteSupportSession: {
    connecting: (name) =>
      `Verbindung zum Bildschirm von ${name} wird hergestellt…`,
    screenOf: (name) => `Bildschirm von ${name}`,
    pointHintMouse: (name) =>
      `Klicke auf eine Stelle oder ziehe über einen Bereich, um ${name} etwas zu zeigen`,
    pointHintTouch: (name) =>
      `Halte eine Stelle gedrückt, um sie ${name} zu zeigen, oder halte und ziehe über einen Bereich; tippe zweimal zum Zoomen`,
    remoteSupportSessionWith: (name) => `Fernhilfe mit ${name}`,
    tools: "Werkzeuge",
    moveTools: "Ziehen, um die Werkzeuge zu verschieben",
    clearPointer: "Rahmen entfernen",
    microphone: "Mikrofon",
    turnOffMicrophone: "Mikrofon ausschalten",
    turnOnMicrophone: "Mikrofon einschalten",
    noMicrophone: "Du hast ohne Mikrofon angerufen",
    end: "Fernhilfe beenden",
    speaking: (name) => `${name} spricht`,
    userMicrophoneOff: (name) => `Das Mikrofon von ${name} ist aus`,
    inRemoteSupportSession: (duration) => `Fernhilfe läuft · ${duration}`,
    gestureHints: [
      { gesture: "Zweimal tippen:", effect: "vergrößern oder verkleinern" },
      {
        gesture: "Zwei Finger:",
        effect: "auseinanderziehen zum Vergrößern, dann verschieben",
      },
      { gesture: "Gedrückt halten:", effect: "eine Stelle markieren" },
      { gesture: "Halten, dann ziehen:", effect: "einen Bereich markieren" },
    ],
    closeGestureHints: "Hinweise schließen",
    showWholeScreen: "Ganzen Bildschirm zeigen",
    notStartedTitle: "Die Fernhilfe ist nicht gestartet",
    notStartedText: (name) =>
      `Die Verbindung zu Cyrano ist abgebrochen, bevor die Fernhilfe starten konnte. Geh zurück und ruf ${name} erneut an.`,
    endedTitle: "Die Fernhilfe ist beendet",
    endedByUser: (name) => `${name} hat die Fernhilfe beendet.`,
    endedByYou: "Du hast die Fernhilfe beendet.",
    notConnectedTitle: "Keine Verbindung möglich",
    notConnectedText: (name) =>
      `Die Verbindung mit dem Computer von ${name} hat nicht geklappt: Vielleicht blockiert eines der beiden Netzwerke die Fernhilfe. Versuche es über ein anderes Netzwerk, zum Beispiel mit den mobilen Daten deines Handys, und ruf ${name} erneut an.`,
    connectionLostTitle: "Die Verbindung ist abgebrochen",
    connectionLostText: (name) =>
      `Die Verbindung mit dem Computer von ${name} ist während der Fernhilfe abgebrochen. Wenn ${name} noch Hilfe braucht, ruf ${name} erneut an.`,
    helperCallDeclinedTitle: (name) => `${name} kann gerade nicht annehmen`,
    helperCallDeclinedText: (name) =>
      `${name} hat den Anruf abgelehnt. Du kannst es später noch einmal versuchen.`,
    helperCallNotAnsweredTitle: (name) => `${name} hat nicht angenommen`,
    helperCallNotAnsweredText: () =>
      "Der Computer hat eine Minute lang geklingelt. Versuche es später noch einmal: Der verpasste Anruf wird dort weiter angezeigt.",
    helperCallUnreachableTitle: (name) =>
      `Der Computer von ${name} antwortet nicht`,
    helperCallUnreachableText:
      "Vielleicht ist er ausgeschaltet, oder Cyrano ist nicht geöffnet. Versuche es später noch einmal.",
    helperCallBusyTitle: (name) => `${name} nutzt Cyrano gerade`,
    helperCallBusyText: "Versuche es gleich noch einmal.",
  },
} satisfies Texts;
