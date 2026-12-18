import type Texts from "./Texts.ts";

/**
 * The support app in Polish, which says "ty", as the site does. A name cannot
 * be declined, so it stays in the nominative, after a colon where the sentence
 * would decline it; and since neither the helper's nor the user's gender is
 * known, no past tense has either of them as its subject.
 */
export default {
  language: "pl",
  common: {
    back: "Wstecz",
    next: "Dalej",
    offline: "Brak połączenia z serwerem Cyrano: za chwilę spróbuję ponownie.",
  },
  key: {
    welcomeTitle: "Pomóż komuś, kto używa Cyrano",
    haveCode: "Mam kod",
    haveKey: "Mam już klucz",
    savedNamesTitle: "Komu chcesz pomóc?",
    addSomeone: "Dodaj kogoś nowego",
    codeTitle: "Wpisz kod",
    codeLabel: "Kod",
    whereIsCodeTitle: "Gdzie jest kod?",
    whereIsCodeInstructions: [
      [
        "Osoba, której pomagasz, otwiera ustawienia Cyrano na stronie ",
        "Pomoc zdalna",
      ],
      [
        "Wybiera ",
        "Dodaj pomocnika",
        ", wpisuje twoje imię, a potem wybiera ",
        "Utwórz kod",
      ],
      ["Czyta ci dziewięć cyfr. Kod jest ważny 10 minut."],
    ],
    receivingKey: "Odbieram klucz…",
    unknownCode:
      "Nikt nie wyświetla tego kodu. Sprawdź, czy kod jest wpisany poprawnie; jeśli minęło 10 minut, poproś o nowy.",
    wrongCode:
      "Kod jest nieprawidłowy. Poproś osobę, której pomagasz, o utworzenie nowego kodu i wpisz go tutaj.",
    interrupted:
      "Odbieranie klucza zostało przerwane. Poproś o nowy kod i spróbuj ponownie.",
    saveKeyTitle: "Zapisz klucz",
    saveKeyLead:
      "Z tym kluczem pomożesz tej osobie z dowolnego komputera lub telefonu. Jeśli go zgubisz, będzie musiała dodać cię ponownie.",
    openWhenAsked:
      "Gdy poprosi cię o pomoc, przez telefon lub osobiście, otwórz tę stronę.",
    key: "Klucz",
    saveToPasswordManager: "Zapisz w menedżerze haseł",
    checkSaved:
      "Sprawdź, czy menedżer haseł go zapisał. Jeśli tego nie zaproponował, skopiuj klucz i zapisz go samodzielnie, pod nazwą widoczną powyżej.",
    copyKey: "Skopiuj klucz",
    keyCopied: "Skopiowano klucz",
    unlockTitle: (name) =>
      name === null ? "Odblokuj swoim kluczem" : `Pomóż: ${name}`,
    userName: "Osoba",
    unlock: "Odblokuj",
    invalidKey:
      "To nie jest klucz Cyrano. Sprawdź, czy został skopiowany w całości: zaczyna się od CyranoKey_.",
    removeFromList: "Usuń z listy",
    removalQuestion: (name) => `Usunąć z listy: ${name}?`,
    removalExplanation: (name) =>
      `Ta przeglądarka zapomni imię „${name}” i zdjęcie tej osoby. Klucz zostaje w menedżerze haseł: aby znowu jej pomóc, wybierz „Mam już klucz”.`,
    cancelRemoval: "Anuluj",
    remove: "Usuń",
  },
  room: {
    helping: (name) => `Pomagasz: ${name}`,
    waitingTitle: (name) => `Pomóż: ${name}`,
    waitingText: (name) =>
      `Gdy ${name} poprosi cię o pomoc, zadzwoń stąd: komputer tej osoby zacznie dzwonić, a po odebraniu zobaczysz ekran i porozmawiacie.`,
    connected: "Połączono",
    connecting: "Łączę się…",
    helpAnother: "Pomóż innej osobie",
    microphoneDenied:
      "Przeglądarka nie udostępnia Cyrano mikrofonu: zezwól na dostęp w ustawieniach strony, a potem zadzwoń ponownie.",
    callWithoutMicrophone: "Zadzwoń bez mikrofonu",
    call: (name) => `Zadzwoń: ${name}`,
    callingTitle: (name) => `Dzwonisz: ${name}`,
    callingText: () =>
      "Po odebraniu zobaczysz ekran tej osoby i porozmawiacie.",
    reachingComputer: (name) => `Dzwonię na komputer: ${name}…`,
    ringingComputer: (name) => `Komputer dzwoni: ${name}`,
    hangUp: "Anuluj",
  },
  remoteSupportSession: {
    connecting: (name) => `Łączę się z ekranem: ${name}…`,
    screenOf: (name) => `Ekran: ${name}`,
    pointHintMouse: (name) =>
      `Kliknij miejsce albo przeciągnij po obszarze, a ${name} to zobaczy`,
    pointHintTouch: (name) =>
      `Przytrzymaj miejsce, a ${name} je zobaczy, albo przytrzymaj i przeciągnij po obszarze; stuknij dwa razy, aby powiększyć`,
    remoteSupportSessionWith: (name) => `Pomoc zdalna: ${name}`,
    tools: "Narzędzia",
    moveTools: "Przeciągnij, aby przesunąć narzędzia",
    clearPointer: "Usuń ramkę",
    microphone: "Mikrofon",
    turnOffMicrophone: "Wyłącz mikrofon",
    turnOnMicrophone: "Włącz mikrofon",
    noMicrophone: "Połączono bez mikrofonu",
    end: "Zakończ sesję pomocy zdalnej",
    speaking: (name) => `${name} mówi`,
    userMicrophoneOff: (name) => `${name} ma wyłączony mikrofon`,
    inRemoteSupportSession: (duration) => `Sesja pomocy zdalnej · ${duration}`,
    gestureHints: [
      {
        gesture: "Stuknij dwa razy:",
        effect: "powiększenie lub pomniejszenie",
      },
      {
        gesture: "Dwa palce:",
        effect: "rozsuń, aby powiększyć, potem przesuń",
      },
      { gesture: "Przytrzymaj:", effect: "zaznaczenie miejsca" },
      { gesture: "Przytrzymaj i przeciągnij:", effect: "zaznaczenie obszaru" },
    ],
    closeGestureHints: "Zamknij wskazówki",
    showWholeScreen: "Pokaż cały ekran",
    notStartedTitle: "Sesja pomocy zdalnej się nie rozpoczęła",
    notStartedText: () =>
      "Połączenie z Cyrano zostało przerwane, zanim sesja pomocy zdalnej się rozpoczęła. Wróć i zadzwoń ponownie.",
    endedTitle: "Sesja pomocy zdalnej się zakończyła",
    endedByUser: (name) =>
      `Sesję pomocy zdalnej zakończyła osoba, której pomagasz: ${name}.`,
    endedByYou: "Sesja pomocy zdalnej została zakończona po twojej stronie.",
    notConnectedTitle: "Nie można się połączyć",
    notConnectedText: (name) =>
      `Nie udało się połączyć z komputerem, którego używa ${name}: być może jedna z dwóch sieci blokuje sesje pomocy zdalnej. Spróbuj z innej sieci, na przykład przez dane komórkowe w telefonie, i zadzwoń ponownie.`,
    connectionLostTitle: "Połączenie zostało przerwane",
    connectionLostText: (name) =>
      `Połączenie z komputerem, którego używa ${name}, zostało przerwane podczas sesji pomocy zdalnej. Jeśli ${name} nadal potrzebuje pomocy, zadzwoń ponownie.`,
    helperCallDeclinedTitle: (name) => `${name} nie może teraz odebrać`,
    helperCallDeclinedText: () =>
      "Połączenie zostało odrzucone. Możesz spróbować później.",
    helperCallNotAnsweredTitle: (name) => `Brak odpowiedzi: ${name}`,
    helperCallNotAnsweredText: () =>
      "Komputer dzwonił przez minutę. Spróbuj później: nieodebrane połączenie zostanie na komputerze.",
    helperCallUnreachableTitle: (name) => `Komputer nie odpowiada: ${name}`,
    helperCallUnreachableText:
      "Może jest wyłączony albo aplikacja Cyrano nie jest otwarta. Spróbuj później.",
    helperCallBusyTitle: (name) => `${name} właśnie korzysta z Cyrano`,
    helperCallBusyText: "Spróbuj ponownie za chwilę.",
  },
} satisfies Texts;
