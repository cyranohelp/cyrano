/** Where a helper call stands, as the pages show it. */
interface HelperCallState {
  /**
   * `reaching` until the desktop app says that it rings; then `ringing`. It
   * ends `answered` when the user answers it with a remote support session,
   * `hungUp` when the helper hangs up, `declined` when the user declines it,
   * `notAnswered` when it rang without an answer, `unreachable` when the
   * desktop app did not say that it rings, and `busy` when the desktop app
   * replied that the user is busy: as it listens, transcribes, looks or checks,
   * for seconds, while another helper's helper call rings, in a remote support
   * session, or when the user pressed the shortcut as it rang.
   */
  phase:
    | "reaching"
    | "ringing"
    | "answered"
    | "hungUp"
    | "declined"
    | "notAnswered"
    | "unreachable"
    | "busy";
}

export default HelperCallState;
