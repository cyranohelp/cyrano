import type Texts from "./Texts.ts";

/**
 * The support app in European Portuguese. It puts no article before a name,
 * whose gender it does not know.
 */
export default {
  language: "pt",
  common: {
    back: "Voltar",
    next: "Seguinte",
    offline:
      "Não é possível contactar o servidor do Cyrano: a tentar de novo dentro de momentos.",
  },
  key: {
    welcomeTitle: "Ajude quem usa o Cyrano",
    haveCode: "Tenho um código",
    haveKey: "Já tenho uma chave",
    savedNamesTitle: "Quem quer ajudar?",
    addSomeone: "Adicionar outra pessoa",
    codeTitle: "Escreva o código",
    codeLabel: "O código",
    whereIsCodeTitle: "Onde está o código?",
    whereIsCodeInstructions: [
      [
        "Quem recebe a sua ajuda abre as definições do Cyrano, na página ",
        "Ajuda à distância",
      ],
      [
        "Escolhe ",
        "Adicionar ajudante",
        ", escreve o seu nome e depois escolhe ",
        "Gerar código",
      ],
      ["Lê-lhe os nove algarismos. O código é válido durante 10 minutos."],
    ],
    receivingKey: "A receber a chave…",
    unknownCode:
      "Ninguém está a mostrar este código. Verifique se o escreveu bem; se já passaram 10 minutos, peça um código novo.",
    wrongCode:
      "O código não está certo. Peça a quem recebe a sua ajuda que gere um novo código. Depois, escreva-o aqui.",
    interrupted:
      "A receção da chave foi interrompida. Peça um código novo e tente outra vez.",
    saveKeyTitle: "Guarde a chave",
    saveKeyLead:
      "Com esta chave, pode ajudar esta pessoa a partir de qualquer computador ou telemóvel. Se a perder, essa pessoa terá de adicionar de novo um ajudante para lhe dar outra chave.",
    openWhenAsked:
      "Quando essa pessoa lhe pedir ajuda, por telefone ou pessoalmente, abra esta página.",
    key: "Chave",
    saveToPasswordManager: "Guardar no gestor de palavras-passe",
    checkSaved:
      "Verifique se o seu gestor de palavras-passe a guardou. Se não se ofereceu para o fazer, copie a chave e guarde-a manualmente, com o nome acima.",
    copyKey: "Copiar a chave",
    keyCopied: "Chave copiada",
    unlockTitle: (name) =>
      name === null ? "Desbloqueie com a sua chave" : `Ajude ${name}`,
    userName: "Pessoa",
    unlock: "Desbloquear",
    invalidKey:
      "Esta não é uma chave do Cyrano. Verifique se a copiou toda: começa por CyranoKey_.",
    removeFromList: "Remover da lista",
    removalQuestion: (name) => `Remover ${name} da lista?`,
    removalExplanation: (name) =>
      `Este browser esquece o nome e a fotografia de ${name}. A chave fica no seu gestor de palavras-passe: para voltar a ajudar ${name}, escolha «Já tenho uma chave».`,
    cancelRemoval: "Cancelar",
    remove: "Remover",
  },
  room: {
    helping: (name) => `A ajudar ${name}`,
    waitingTitle: (name) => `Ajude ${name}`,
    waitingText: (name) =>
      `Quando ${name} lhe pedir ajuda, ligue a ${name} a partir daqui: o computador toca e, se ${name} atender, vai ver o ecrã dessa pessoa e poderão falar.`,
    connected: "Ligado",
    connecting: "A ligar…",
    helpAnother: "Ajudar outra pessoa",
    microphoneDenied:
      "O browser não deixa o Cyrano usar o microfone: autorize-o nas definições do site e depois ligue de novo.",
    callWithoutMicrophone: "Ligar sem microfone",
    call: (name) => `Ligar a ${name}`,
    callingTitle: (name) => `A ligar a ${name}`,
    callingText: (name) =>
      `Quando ${name} atender, vai ver o ecrã dessa pessoa e poderão falar.`,
    reachingComputer: (name) => `A ligar para o computador de ${name}…`,
    ringingComputer: (name) => `Está a tocar no computador de ${name}`,
    hangUp: "Cancelar",
  },
  remoteSupportSession: {
    connecting: (name) => `A ligar ao ecrã de ${name}…`,
    screenOf: (name) => `O ecrã de ${name}`,
    pointHintMouse: (name) =>
      `Clique num ponto, ou arraste sobre uma área, para mostrar a ${name}`,
    pointHintTouch: (name) =>
      `Mantenha o dedo num ponto para o mostrar a ${name}, ou mantenha-o e arraste sobre uma área; toque duas vezes para ampliar`,
    remoteSupportSessionWith: (name) => `Ajuda à distância com ${name}`,
    tools: "Ferramentas",
    moveTools: "Arraste para mover as ferramentas",
    clearPointer: "Remover o retângulo",
    microphone: "Microfone",
    turnOffMicrophone: "Desligar o microfone",
    turnOnMicrophone: "Ligar o microfone",
    noMicrophone: "Ligou sem microfone",
    end: "Terminar a sessão de ajuda à distância",
    speaking: (name) => `${name} está a falar`,
    userMicrophoneOff: (name) => `O microfone de ${name} está desligado`,
    inRemoteSupportSession: (duration) =>
      `Em sessão de ajuda à distância · ${duration}`,
    gestureHints: [
      { gesture: "Toque duas vezes:", effect: "ampliar ou reduzir" },
      { gesture: "Dois dedos:", effect: "afastar para ampliar, depois mover" },
      { gesture: "Mantenha o dedo:", effect: "marcar um ponto" },
      { gesture: "Mantenha e arraste:", effect: "marcar uma área" },
    ],
    closeGestureHints: "Fechar as dicas",
    showWholeScreen: "Mostrar o ecrã inteiro",
    notStartedTitle: "A sessão de ajuda à distância não começou",
    notStartedText: (name) =>
      `A ligação ao Cyrano caiu antes de a sessão de ajuda à distância poder começar. Volte atrás e ligue de novo a ${name}.`,
    endedTitle: "A sessão de ajuda à distância terminou",
    endedByUser: (name) => `${name} terminou a sessão de ajuda à distância.`,
    endedByYou: "A sessão de ajuda à distância foi terminada por si.",
    notConnectedTitle: "Não é possível ligar",
    notConnectedText: (name) =>
      `A ligação ao computador de ${name} não funcionou: uma das duas redes pode estar a bloquear as sessões de ajuda à distância. Experimente a partir de outra rede, como os dados móveis do seu telemóvel, e ligue de novo a ${name}.`,
    connectionLostTitle: "A ligação caiu",
    connectionLostText: (name) =>
      `A ligação ao computador de ${name} caiu durante a sessão de ajuda à distância. Se ${name} ainda precisar de ajuda, ligue de novo a ${name}.`,
    helperCallDeclinedTitle: (name) => `${name} não pode atender agora`,
    helperCallDeclinedText: (name) =>
      `${name} recusou a chamada. Pode tentar mais tarde.`,
    helperCallNotAnsweredTitle: (name) => `${name} não atendeu`,
    helperCallNotAnsweredText: () =>
      "O computador tocou durante um minuto. Tente mais tarde: a chamada perdida fica no computador.",
    helperCallUnreachableTitle: (name) =>
      `O computador de ${name} não responde`,
    helperCallUnreachableText:
      "Pode estar desligado, ou o Cyrano pode não estar aberto. Tente mais tarde.",
    helperCallBusyTitle: (name) => `${name} está a usar o Cyrano neste momento`,
    helperCallBusyText: "Tente de novo daqui a pouco.",
  },
} satisfies Texts;
