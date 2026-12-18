import type Texts from "./Texts.ts";

/** The support app in Italian, the canvas's language. */
export default {
  language: "it",
  common: {
    back: "Indietro",
    next: "Avanti",
    offline: "Non raggiungo il server di Cyrano: riprovo tra poco.",
  },
  key: {
    welcomeTitle: "Aiuta chi usa Cyrano",
    haveCode: "Ho un codice",
    haveKey: "Ho già una chiave",
    savedNamesTitle: "Chi vuoi aiutare?",
    addSomeone: "Aggiungi qualcuno",
    codeTitle: "Scrivi il codice",
    codeLabel: "Il codice",
    whereIsCodeTitle: "Dov’è il codice?",
    whereIsCodeInstructions: [
      [
        "Chi aiuti apre le impostazioni di Cyrano, alla pagina ",
        "Supporto remoto",
      ],
      [
        "Sceglie ",
        "Aggiungi un aiutante",
        ", scrive il tuo nome, poi ",
        "Genera codice",
      ],
      ["Ti legge le nove cifre. Il codice vale 10 minuti."],
    ],
    receivingKey: "Ricevo la chiave…",
    unknownCode:
      "Nessuno mostra questo codice. Controlla di averlo scritto giusto; se sono passati 10 minuti, chiedi un codice nuovo.",
    wrongCode:
      "Il codice non è giusto. Chiedi a chi aiuti di generare un nuovo codice e scrivilo qui.",
    interrupted:
      "La ricezione della chiave si è interrotta. Chiedi un codice nuovo e riprova.",
    saveKeyTitle: "Salva la chiave",
    saveKeyLead:
      "Con questa chiave aiuti questa persona da qualsiasi computer o telefono. Se la perdi, ti deve aggiungere di nuovo.",
    openWhenAsked:
      "Quando ti chiede aiuto, al telefono o di persona, apri questa pagina.",
    key: "Chiave",
    saveToPasswordManager: "Salva nel gestore di password",
    checkSaved:
      "Controlla che il gestore di password l’abbia salvata. Se non te l’ha chiesto, copia la chiave e salvala a mano, con il nome qui sopra.",
    copyKey: "Copia la chiave",
    keyCopied: "Chiave copiata",
    unlockTitle: (name) =>
      name === null ? "Sblocca con la tua chiave" : `Aiuta ${name}`,
    userName: "Persona",
    unlock: "Sblocca",
    invalidKey:
      "Questa non è una chiave di Cyrano. Controlla di averla copiata tutta: comincia con CyranoKey_.",
    removeFromList: "Rimuovi dall’elenco",
    removalQuestion: (name) => `Rimuovere ${name} dall’elenco?`,
    removalExplanation: (name) =>
      `Questo browser dimentica il nome e la foto di ${name}. La chiave resta nel gestore di password: per aiutare di nuovo ${name}, scegli «Ho già una chiave».`,
    cancelRemoval: "Annulla",
    remove: "Rimuovi",
  },
  room: {
    helping: (name) => `Aiuti ${name}`,
    waitingTitle: (name) => `Aiuta ${name}`,
    waitingText: (name) =>
      `Quando ${name} ti chiede aiuto, chiama ${name} da qui: il suo computer squilla e, se risponde, vedrai il suo schermo e vi parlerete.`,
    connected: "In linea",
    connecting: "Mi collego…",
    helpAnother: "Aiuta un’altra persona",
    microphoneDenied:
      "Il browser non dà il microfono a Cyrano: permettilo nelle impostazioni del sito, poi chiama di nuovo.",
    callWithoutMicrophone: "Chiama senza microfono",
    call: (name) => `Chiama ${name}`,
    callingTitle: (name) => `Chiamo ${name}`,
    callingText: () => "Quando risponde, vedrai il suo schermo e vi parlerete.",
    reachingComputer: (name) => `Chiamo il computer di ${name}…`,
    ringingComputer: (name) => `Squilla sul computer di ${name}`,
    hangUp: "Annulla",
  },
  remoteSupportSession: {
    connecting: (name) => `Mi collego allo schermo di ${name}…`,
    screenOf: (name) => `Lo schermo di ${name}`,
    pointHintMouse: (name) =>
      `Fai clic su un punto, o trascina su un’area, per indicarla a ${name}`,
    pointHintTouch: (name) =>
      `Tieni premuto su un punto per indicarlo a ${name}, o tieni premuto e trascina su un’area; tocca due volte per ingrandire`,
    remoteSupportSessionWith: (name) => `Supporto remoto con ${name}`,
    tools: "Strumenti",
    moveTools: "Trascina per spostare gli strumenti",
    clearPointer: "Togli il riquadro",
    microphone: "Microfono",
    turnOffMicrophone: "Spegni il microfono",
    turnOnMicrophone: "Accendi il microfono",
    noMicrophone: "Hai chiamato senza microfono",
    end: "Termina la sessione di supporto remoto",
    speaking: (name) => `${name} sta parlando`,
    userMicrophoneOff: (name) => `Il microfono di ${name} è spento`,
    inRemoteSupportSession: (duration) =>
      `In sessione di supporto remoto · ${duration}`,
    gestureHints: [
      { gesture: "Tocca due volte:", effect: "ingrandisci o rimpicciolisci" },
      { gesture: "Due dita:", effect: "allarga per ingrandire, poi sposta" },
      { gesture: "Tieni premuto:", effect: "segna un punto" },
      { gesture: "Tieni premuto e trascina:", effect: "segna un’area" },
    ],
    closeGestureHints: "Chiudi i suggerimenti",
    showWholeScreen: "Mostra tutto lo schermo",
    notStartedTitle: "La sessione di supporto remoto non è partita",
    notStartedText: (name) =>
      `Il collegamento con Cyrano si è interrotto prima che la sessione di supporto remoto partisse. Torna indietro e chiama di nuovo ${name}.`,
    endedTitle: "La sessione di supporto remoto è finita",
    endedByUser: (name) =>
      `${name} ha terminato la sessione di supporto remoto.`,
    endedByYou: "Hai terminato la sessione di supporto remoto.",
    notConnectedTitle: "Non riesco a collegarmi",
    notConnectedText: (name) =>
      `Il collegamento con il computer di ${name} non è riuscito: forse una delle due reti blocca le sessioni di supporto remoto. Prova da un’altra rete, per esempio dal telefono con i dati mobili, e chiama di nuovo ${name}.`,
    connectionLostTitle: "La connessione si è interrotta",
    connectionLostText: (name) =>
      `Il collegamento con il computer di ${name} si è interrotto durante la sessione di supporto remoto. Se ${name} ha ancora bisogno di aiuto, chiama di nuovo ${name}.`,
    helperCallDeclinedTitle: (name) => `${name} non può rispondere adesso`,
    helperCallDeclinedText: () =>
      "Ha rifiutato la chiamata. Puoi riprovare più tardi.",
    helperCallNotAnsweredTitle: (name) => `${name} non ha risposto`,
    helperCallNotAnsweredText: () =>
      "Il suo computer ha squillato per un minuto. Riprova più tardi: sul suo computer resta la chiamata persa.",
    helperCallUnreachableTitle: (name) => `Il computer di ${name} non risponde`,
    helperCallUnreachableText:
      "Forse è spento, o Cyrano non è aperto. Riprova più tardi.",
    helperCallBusyTitle: (name) => `${name} sta usando Cyrano proprio ora`,
    helperCallBusyText: "Riprova tra un attimo.",
  },
} satisfies Texts;
