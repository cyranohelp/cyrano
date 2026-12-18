import type Texts from "./Texts.ts";

/** The support app in Lithuanian, which says "jūs", as the site does. */
export default {
  language: "lt",
  common: {
    back: "Atgal",
    next: "Toliau",
    offline: "Cyrano serveris nepasiekiamas: netrukus bandysiu vėl.",
  },
  key: {
    welcomeTitle: "Padėkite Cyrano naudotojui",
    haveCode: "Turiu kodą",
    haveKey: "Jau turiu raktą",
    savedNamesTitle: "Kam norite padėti?",
    addSomeone: "Pridėti naują",
    codeTitle: "Įveskite kodą",
    codeLabel: "Kodas",
    whereIsCodeTitle: "Kur rasti kodą?",
    whereIsCodeInstructions: [
      [
        "Žmogus, kuriam padedate, atidaro Cyrano nustatymus, puslapį ",
        "Nuotolinė pagalba",
      ],
      [
        "Jis pasirenka ",
        "Pridėti pagalbininką",
        ", įrašo jūsų vardą, tada ",
        "Sukurti kodą",
      ],
      ["Jis perskaito jums devynis skaitmenis. Kodas galioja 10 minučių."],
    ],
    receivingKey: "Gaunamas raktas…",
    unknownCode:
      "Šio kodo niekas nerodo. Patikrinkite, ar įvedėte jį teisingai; jei praėjo 10 minučių, paprašykite naujo kodo.",
    wrongCode:
      "Kodas neteisingas. Paprašykite žmogaus, kuriam padedate, sukurti naują kodą ir įveskite jį čia.",
    interrupted:
      "Rakto gavimas nutrūko. Paprašykite naujo kodo ir bandykite dar kartą.",
    saveKeyTitle: "Išsaugokite raktą",
    saveKeyLead:
      "Su šiuo raktu padedate šiam žmogui iš bet kurio kompiuterio ar telefono. Jei jį prarasite, jis turės jus pridėti iš naujo.",
    openWhenAsked:
      "Kai jis paprašys pagalbos, telefonu ar gyvai, atidarykite šį puslapį.",
    key: "Raktas",
    saveToPasswordManager: "Išsaugoti slaptažodžių tvarkyklėje",
    checkSaved:
      "Patikrinkite, ar slaptažodžių tvarkyklė jį išsaugojo. Jei ji to nepasiūlė, nukopijuokite raktą ir išsaugokite jį patys, su aukščiau esančiu vardu.",
    copyKey: "Kopijuoti raktą",
    keyCopied: "Raktas nukopijuotas",
    unlockTitle: (name) =>
      name === null ? "Atrakinkite savo raktu" : `Padėkite: ${name}`,
    userName: "Žmogus",
    unlock: "Atrakinti",
    invalidKey:
      "Tai ne Cyrano raktas. Patikrinkite, ar nukopijavote jį visą: jis prasideda CyranoKey_.",
    removeFromList: "Pašalinti iš sąrašo",
    removalQuestion: (name) => `Pašalinti iš sąrašo: ${name}?`,
    removalExplanation: (name) =>
      `Ši naršyklė pamirš vardą ${name} ir nuotrauką. Raktas lieka slaptažodžių tvarkyklėje: norėdami vėl padėti šiam žmogui, pasirinkite „Jau turiu raktą“.`,
    cancelRemoval: "Atšaukti",
    remove: "Pašalinti",
  },
  room: {
    helping: (name) => `Padedate: ${name}`,
    waitingTitle: (name) => `Padėkite: ${name}`,
    waitingText: (name) =>
      `Kai ${name} paprašys pagalbos, skambinkite iš čia: kompiuteris suskambės ir, jei atsilieps, matysite ekraną ir kalbėsitės.`,
    connected: "Prisijungta",
    connecting: "Jungiamasi…",
    helpAnother: "Padėti kitam žmogui",
    microphoneDenied:
      "Naršyklė neduoda Cyrano mikrofono: leiskite jį svetainės nustatymuose ir skambinkite dar kartą.",
    callWithoutMicrophone: "Skambinti be mikrofono",
    call: (name) => `Skambinti: ${name}`,
    callingTitle: (name) => `Skambinama: ${name}`,
    callingText: () => "Kai atsilieps, matysite ekraną ir kalbėsitės.",
    reachingComputer: (name) => `Skambinama į kompiuterį: ${name}…`,
    ringingComputer: (name) => `Skamba kompiuteryje: ${name}`,
    hangUp: "Atšaukti",
  },
  remoteSupportSession: {
    connecting: (name) => `Jungiamasi prie ekrano: ${name}…`,
    screenOf: (name) => `Ekranas: ${name}`,
    pointHintMouse: (name) =>
      `Spustelėkite vietą arba pažymėkite sritį tempdami, kad ${name} ją pamatytų`,
    pointHintTouch: (name) =>
      `Palaikykite vietą, kad ${name} ją pamatytų, arba palaikykite ir tempkite per sritį; palieskite du kartus, kad padidintumėte`,
    remoteSupportSessionWith: (name) => `Nuotolinė pagalba: ${name}`,
    tools: "Įrankiai",
    moveTools: "Tempkite, kad perkeltumėte įrankius",
    clearPointer: "Pašalinti rėmelį",
    microphone: "Mikrofonas",
    turnOffMicrophone: "Išjungti mikrofoną",
    turnOnMicrophone: "Įjungti mikrofoną",
    noMicrophone: "Paskambinote be mikrofono",
    end: "Baigti nuotolinės pagalbos sesiją",
    speaking: (name) => `${name} kalba`,
    userMicrophoneOff: (name) => `Mikrofonas išjungtas: ${name}`,
    inRemoteSupportSession: (duration) =>
      `Nuotolinės pagalbos sesija · ${duration}`,
    gestureHints: [
      {
        gesture: "Palieskite du kartus:",
        effect: "padidinkite arba sumažinkite",
      },
      {
        gesture: "Du pirštai:",
        effect: "išskėskite, kad padidintumėte, tada stumkite",
      },
      { gesture: "Palaikykite:", effect: "pažymėkite vietą" },
      { gesture: "Palaikykite ir tempkite:", effect: "pažymėkite sritį" },
    ],
    closeGestureHints: "Uždaryti patarimus",
    showWholeScreen: "Rodyti visą ekraną",
    notStartedTitle: "Nuotolinės pagalbos sesija neprasidėjo",
    notStartedText: () =>
      "Ryšys su Cyrano nutrūko nuotolinės pagalbos sesijai dar neprasidėjus. Grįžkite ir paskambinkite dar kartą.",
    endedTitle: "Nuotolinės pagalbos sesija baigėsi",
    endedByUser: (name) => `${name} baigė nuotolinės pagalbos sesiją.`,
    endedByYou: "Baigėte nuotolinės pagalbos sesiją.",
    notConnectedTitle: "Nepavyksta prisijungti",
    notConnectedText: (name) =>
      `Ryšys su kompiuteriu nepavyko (${name}): galbūt vienas iš dviejų tinklų blokuoja nuotolinės pagalbos sesijas. Pabandykite iš kito tinklo, pavyzdžiui, per telefono mobilųjį internetą, ir paskambinkite dar kartą.`,
    connectionLostTitle: "Ryšys nutrūko",
    connectionLostText: (name) =>
      `Ryšys su kompiuteriu (${name}) nutrūko nuotolinės pagalbos sesijos metu. Jei pagalbos vis dar reikia, paskambinkite dar kartą.`,
    helperCallDeclinedTitle: (name) => `${name} dabar negali atsiliepti`,
    helperCallDeclinedText: () =>
      "Skambutis atmestas. Galite pabandyti vėliau.",
    helperCallNotAnsweredTitle: (name) => `${name} neatsiliepė`,
    helperCallNotAnsweredText: () =>
      "Kompiuteris skambėjo minutę. Bandykite vėliau: kompiuteryje liks praleistas skambutis.",
    helperCallUnreachableTitle: (name) => `Kompiuteris neatsako: ${name}`,
    helperCallUnreachableText:
      "Galbūt jis išjungtas arba Cyrano neatidarytas. Bandykite vėliau.",
    helperCallBusyTitle: (name) => `${name} šiuo metu naudoja Cyrano`,
    helperCallBusyText: "Netrukus pabandykite dar kartą.",
  },
} satisfies Texts;
