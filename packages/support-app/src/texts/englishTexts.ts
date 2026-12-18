import type Texts from "./Texts.ts";

/** The support app in English. */
export default {
  language: "en",
  common: {
    back: "Back",
    next: "Next",
    offline: "Cyrano’s server is out of reach: trying again shortly.",
  },
  key: {
    welcomeTitle: "Help someone who uses Cyrano",
    haveCode: "I have a code",
    haveKey: "I already have a key",
    savedNamesTitle: "Who do you want to help?",
    addSomeone: "Add someone new",
    codeTitle: "Type the code",
    codeLabel: "The code",
    whereIsCodeTitle: "Where is the code?",
    whereIsCodeInstructions: [
      [
        "The person you help opens Cyrano’s settings, on the page ",
        "Remote support",
      ],
      [
        "They choose ",
        "Add a helper",
        ", write your name, then ",
        "Generate code",
      ],
      ["They read you the nine digits. The code lasts 10 minutes."],
    ],
    receivingKey: "Receiving the key…",
    unknownCode:
      "No one shows this code. Check that you typed it right; if 10 minutes have passed, ask for a new code.",
    wrongCode:
      "The code is not right. Ask the person you help to generate a new code, then type it here.",
    interrupted:
      "Receiving the key was interrupted. Ask for a new code and try again.",
    saveKeyTitle: "Save the key",
    saveKeyLead:
      "With this key you help this person from any computer or phone. If you lose it, they have to add you again.",
    openWhenAsked:
      "When they ask you for help, on the phone or in person, open this page.",
    key: "Key",
    saveToPasswordManager: "Save in the password manager",
    checkSaved:
      "Check that your password manager saved it. If it did not offer to, copy the key and save it yourself, with the name above.",
    copyKey: "Copy the key",
    keyCopied: "Key copied",
    unlockTitle: (name) =>
      name === null ? "Unlock with your key" : `Help ${name}`,
    userName: "Person",
    unlock: "Unlock",
    invalidKey:
      "This is not a Cyrano key. Check that you copied all of it: it starts with CyranoKey_.",
    removeFromList: "Remove from the list",
    removalQuestion: (name) => `Remove ${name} from the list?`,
    removalExplanation: (name) =>
      `This browser forgets ${name}’s name and photo. The key stays in your password manager: to help ${name} again, choose “I already have a key”.`,
    cancelRemoval: "Cancel",
    remove: "Remove",
  },
  room: {
    helping: (name) => `Helping ${name}`,
    waitingTitle: (name) => `Help ${name}`,
    waitingText: (name) =>
      `When ${name} asks you for help, call ${name} from here: their computer rings and, if they answer, you will see their screen and talk to each other.`,
    connected: "Connected",
    connecting: "Connecting…",
    helpAnother: "Help another person",
    microphoneDenied:
      "The browser does not give Cyrano the microphone: allow it in the site’s settings, then call again.",
    callWithoutMicrophone: "Call without a microphone",
    call: (name) => `Call ${name}`,
    callingTitle: (name) => `Calling ${name}`,
    callingText: () =>
      "When they answer, you will see their screen and talk to each other.",
    reachingComputer: (name) => `Calling ${name}’s computer…`,
    ringingComputer: (name) => `Ringing on ${name}’s computer`,
    hangUp: "Cancel",
  },
  remoteSupportSession: {
    connecting: (name) => `Connecting to ${name}’s screen…`,
    screenOf: (name) => `${name}’s screen`,
    pointHintMouse: (name) =>
      `Click a spot, or drag across an area, to show it to ${name}`,
    pointHintTouch: (name) =>
      `Hold a spot to show it to ${name}, or hold, then drag across an area; tap twice to zoom`,
    remoteSupportSessionWith: (name) => `Remote support with ${name}`,
    tools: "Tools",
    moveTools: "Drag to move the tools",
    clearPointer: "Remove the box",
    microphone: "Microphone",
    turnOffMicrophone: "Turn the microphone off",
    turnOnMicrophone: "Turn the microphone on",
    noMicrophone: "You called without a microphone",
    end: "End the remote support session",
    speaking: (name) => `${name} is speaking`,
    userMicrophoneOff: (name) => `${name}’s microphone is off`,
    inRemoteSupportSession: (duration) =>
      `In remote support session · ${duration}`,
    gestureHints: [
      { gesture: "Tap twice:", effect: "zoom in or out" },
      { gesture: "Two fingers:", effect: "spread to zoom, then move" },
      { gesture: "Hold:", effect: "mark a spot" },
      { gesture: "Hold, then drag:", effect: "mark an area" },
    ],
    closeGestureHints: "Close the hints",
    showWholeScreen: "Show the whole screen",
    notStartedTitle: "The remote support session did not start",
    notStartedText: (name) =>
      `The connection to Cyrano dropped before the remote support session could start. Go back and call ${name} again.`,
    endedTitle: "The remote support session has ended",
    endedByUser: (name) => `${name} ended the remote support session.`,
    endedByYou: "You ended the remote support session.",
    notConnectedTitle: "Cannot connect",
    notConnectedText: (name) =>
      `The connection with ${name}’s computer did not work: one of the two networks may block remote support sessions. Try from another network, such as your phone’s mobile data, and call ${name} again.`,
    connectionLostTitle: "The connection was lost",
    connectionLostText: (name) =>
      `The connection with ${name}’s computer dropped during the remote support session. If ${name} still needs help, call ${name} again.`,
    helperCallDeclinedTitle: (name) => `${name} cannot answer right now`,
    helperCallDeclinedText: () =>
      "They declined the call. You can try again later.",
    helperCallNotAnsweredTitle: (name) => `${name} did not answer`,
    helperCallNotAnsweredText: () =>
      "Their computer rang for a minute. Try again later: the missed call stays on their computer.",
    helperCallUnreachableTitle: (name) =>
      `${name}’s computer is not responding`,
    helperCallUnreachableText:
      "It may be off, or Cyrano may not be open. Try again later.",
    helperCallBusyTitle: (name) => `${name} is using Cyrano right now`,
    helperCallBusyText: "Try again in a moment.",
  },
} satisfies Texts;
