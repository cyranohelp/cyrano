/**
 * The text of a remote support session, from its screen to its end, and of the
 * end of a helper call that no remote support session answered.
 */
interface RemoteSupportSessionTexts {
  connecting: (name: string) => string;
  screenOf: (name: string) => string;
  pointHintMouse: (name: string) => string;
  pointHintTouch: (name: string) => string;
  remoteSupportSessionWith: (name: string) => string;
  tools: string;
  /** The floating toolbar's handle, which moves it. */
  moveTools: string;
  clearPointer: string;
  microphone: string;
  turnOffMicrophone: string;
  turnOnMicrophone: string;
  /** Why the microphone of a helper who called without one stays off. */
  noMicrophone: string;
  end: string;
  speaking: (name: string) => string;
  /** In place of the user's voice, while their microphone is off. */
  userMicrophoneOff: (name: string) => string;
  inRemoteSupportSession: (duration: string) => string;
  /**
   * Under the screen where the main pointer is a finger: each gesture, and what
   * it does.
   */
  gestureHints: { gesture: string; effect: string }[];
  closeGestureHints: string;
  showWholeScreen: string;
  notStartedTitle: string;
  notStartedText: (name: string) => string;
  endedTitle: string;
  endedByUser: (name: string) => string;
  endedByYou: string;
  notConnectedTitle: string;
  notConnectedText: (name: string) => string;
  connectionLostTitle: string;
  connectionLostText: (name: string) => string;
  helperCallDeclinedTitle: (name: string) => string;
  helperCallDeclinedText: (name: string) => string;
  helperCallNotAnsweredTitle: (name: string) => string;
  helperCallNotAnsweredText: (name: string) => string;
  helperCallUnreachableTitle: (name: string) => string;
  helperCallUnreachableText: string;
  /**
   * When the desktop app replied busy, which mostly lasts seconds, as it
   * listens, transcribes, looks or checks: the helper calls again in a moment.
   */
  helperCallBusyTitle: (name: string) => string;
  helperCallBusyText: string;
}

export default RemoteSupportSessionTexts;
