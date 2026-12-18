/**
 * Why the support key did not arrive: no desktop app shows the code's nameplate
 * (`unknownCode`), the code does not match the desktop app's (`wrongCode`), or
 * the desktop app or the relay server went away first (`interrupted`).
 */
export default class PairingFailure extends Error {
  reason: "unknownCode" | "wrongCode" | "interrupted";

  constructor(reason: PairingFailure["reason"], message: string) {
    super(`${reason}: ${message}`);
    this.name = "PairingFailure";
    this.reason = reason;
  }
}
