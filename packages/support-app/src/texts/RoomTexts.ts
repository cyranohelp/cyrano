/**
 * The text of the unlocked support app, which waits in the room until the
 * helper calls the user, and of the helper call until the user answers it.
 */
interface RoomTexts {
  helping: (name: string) => string;
  waitingTitle: (name: string) => string;
  waitingText: (name: string) => string;
  connected: string;
  connecting: string;
  helpAnother: string;
  /** On the waiting page, once the browser refused the microphone. */
  microphoneDenied: string;
  callWithoutMicrophone: string;
  call: (name: string) => string;
  callingTitle: (name: string) => string;
  callingText: (name: string) => string;
  /** Until the user's desktop app says that the helper call rings. */
  reachingComputer: (name: string) => string;
  ringingComputer: (name: string) => string;
  hangUp: string;
}

export default RoomTexts;
