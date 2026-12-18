import type Texts from "./Texts.ts";

/** The support app in Spanish, which says "tú", as the site does. */
export default {
  language: "es",
  common: {
    back: "Atrás",
    next: "Siguiente",
    offline:
      "No consigo contactar con el servidor de Cyrano: lo vuelvo a intentar enseguida.",
  },
  key: {
    welcomeTitle: "Ayuda a quien usa Cyrano",
    haveCode: "Tengo un código",
    haveKey: "Ya tengo una llave",
    savedNamesTitle: "¿A quién quieres ayudar?",
    addSomeone: "Añadir a otra persona",
    codeTitle: "Escribe el código",
    codeLabel: "El código",
    whereIsCodeTitle: "¿Dónde está el código?",
    whereIsCodeInstructions: [
      [
        "La persona a la que ayudas abre los ajustes de Cyrano, en la página ",
        "Asistencia remota",
      ],
      [
        "Hace clic en ",
        "Añadir un ayudante",
        ", escribe tu nombre y luego hace clic en ",
        "Generar código",
      ],
      ["Te lee las nueve cifras. El código dura 10 minutos."],
    ],
    receivingKey: "Recibiendo la llave…",
    unknownCode:
      "Nadie muestra este código. Comprueba que lo has escrito bien; si han pasado 10 minutos, pide un código nuevo.",
    wrongCode:
      "El código no es correcto. Pide a la persona a la que ayudas que genere un código nuevo y escríbelo aquí.",
    interrupted:
      "Se ha interrumpido la recepción de la llave. Pide un código nuevo y vuelve a intentarlo.",
    saveKeyTitle: "Guarda la llave",
    saveKeyLead:
      "Con esta llave ayudas a esta persona desde cualquier ordenador o móvil. Si la pierdes, tendrá que volver a añadirte.",
    openWhenAsked:
      "Cuando te pida ayuda, por teléfono o en persona, abre esta página.",
    key: "Llave",
    saveToPasswordManager: "Guardar en el gestor de contraseñas",
    checkSaved:
      "Comprueba que tu gestor de contraseñas la ha guardado. Si no te lo ha ofrecido, copia la llave y guárdala tú, con el nombre de arriba.",
    copyKey: "Copiar la llave",
    keyCopied: "Llave copiada",
    unlockTitle: (name) =>
      name === null ? "Desbloquea con tu llave" : `Ayuda a ${name}`,
    userName: "Persona",
    unlock: "Desbloquear",
    invalidKey:
      "Esta no es una llave de Cyrano. Comprueba que la has copiado entera: empieza por CyranoKey_.",
    removeFromList: "Quitar de la lista",
    removalQuestion: (name) => `¿Quitar a ${name} de la lista?`,
    removalExplanation: (name) =>
      `Este navegador olvidará el nombre y la foto de ${name}. La llave se queda en tu gestor de contraseñas: para volver a ayudar a ${name}, elige «Ya tengo una llave».`,
    cancelRemoval: "Cancelar",
    remove: "Quitar",
  },
  room: {
    helping: (name) => `Ayudando a ${name}`,
    waitingTitle: (name) => `Ayuda a ${name}`,
    waitingText: (name) =>
      `Cuando ${name} te pida ayuda, llama a ${name} desde aquí: su ordenador sonará y, si responde, verás su pantalla y podréis hablar.`,
    connected: "Conectado",
    connecting: "Conectando…",
    helpAnother: "Ayudar a otra persona",
    microphoneDenied:
      "El navegador no deja a Cyrano usar el micrófono: permítelo en los ajustes del sitio y vuelve a llamar.",
    callWithoutMicrophone: "Llamar sin micrófono",
    call: (name) => `Llamar a ${name}`,
    callingTitle: (name) => `Llamando a ${name}`,
    callingText: () => "Cuando responda, verás su pantalla y podréis hablar.",
    reachingComputer: (name) => `Llamando al ordenador de ${name}…`,
    ringingComputer: (name) => `Está sonando en el ordenador de ${name}`,
    hangUp: "Cancelar",
  },
  remoteSupportSession: {
    connecting: (name) => `Conectando con la pantalla de ${name}…`,
    screenOf: (name) => `La pantalla de ${name}`,
    pointHintMouse: (name) =>
      `Haz clic en un punto, o arrastra sobre una zona, para señalárselo a ${name}`,
    pointHintTouch: (name) =>
      `Mantén pulsado un punto para señalárselo a ${name}, o mantén pulsado y arrastra sobre una zona; toca dos veces para ampliar`,
    remoteSupportSessionWith: (name) => `Asistencia remota con ${name}`,
    tools: "Herramientas",
    moveTools: "Arrastra para mover las herramientas",
    clearPointer: "Quitar el recuadro",
    microphone: "Micrófono",
    turnOffMicrophone: "Apagar el micrófono",
    turnOnMicrophone: "Encender el micrófono",
    noMicrophone: "Has llamado sin micrófono",
    end: "Terminar la sesión de asistencia remota",
    speaking: (name) => `${name} está hablando`,
    userMicrophoneOff: (name) => `El micrófono de ${name} está apagado`,
    inRemoteSupportSession: (duration) => `En asistencia remota · ${duration}`,
    gestureHints: [
      { gesture: "Toca dos veces:", effect: "amplía o reduce" },
      {
        gesture: "Dos dedos:",
        effect: "sepáralos para ampliar y luego muévelos",
      },
      { gesture: "Mantén pulsado:", effect: "marca un punto" },
      { gesture: "Mantén pulsado y arrastra:", effect: "marca una zona" },
    ],
    closeGestureHints: "Cerrar las indicaciones",
    showWholeScreen: "Ver toda la pantalla",
    notStartedTitle: "La sesión de asistencia remota no ha empezado",
    notStartedText: (name) =>
      `Se ha perdido la conexión con Cyrano antes de que empezara la sesión de asistencia remota. Vuelve atrás y llama de nuevo a ${name}.`,
    endedTitle: "La sesión de asistencia remota ha terminado",
    endedByUser: (name) =>
      `${name} ha terminado la sesión de asistencia remota.`,
    endedByYou: "Has terminado la sesión de asistencia remota.",
    notConnectedTitle: "No se puede conectar",
    notConnectedText: (name) =>
      `No se ha podido conectar con el ordenador de ${name}: puede que una de las dos redes bloquee las sesiones de asistencia remota. Prueba desde otra red, por ejemplo con los datos móviles de tu teléfono, y llama de nuevo a ${name}.`,
    connectionLostTitle: "Se ha perdido la conexión",
    connectionLostText: (name) =>
      `Se ha perdido la conexión con el ordenador de ${name} durante la sesión de asistencia remota. Si ${name} aún necesita ayuda, llama de nuevo a ${name}.`,
    helperCallDeclinedTitle: (name) => `${name} no puede responder ahora`,
    helperCallDeclinedText: () =>
      "Ha rechazado la llamada. Puedes volver a intentarlo más tarde.",
    helperCallNotAnsweredTitle: (name) => `${name} no ha respondido`,
    helperCallNotAnsweredText: () =>
      "Su ordenador ha sonado durante un minuto. Inténtalo más tarde: la llamada perdida queda en su ordenador.",
    helperCallUnreachableTitle: (name) => `El ordenador de ${name} no responde`,
    helperCallUnreachableText:
      "Puede que esté apagado o que Cyrano no esté abierto. Inténtalo más tarde.",
    helperCallBusyTitle: (name) => `${name} está usando Cyrano justo ahora`,
    helperCallBusyText: "Inténtalo de nuevo en un momento.",
  },
} satisfies Texts;
