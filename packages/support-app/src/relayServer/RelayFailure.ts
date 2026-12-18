/**
 * A request that the relay server did not carry out: its `error` answer's code,
 * `rateLimited`, `tooLarge`, `roomFull`, an answer of another type than the
 * request expects (`unexpectedAnswer`), a request too large to send at all
 * (`messageTooLarge`), or a connection that closed first (`connectionClosed`),
 * as it does when a request gets no answer in time.
 */
export default class RelayFailure extends Error {
  code: string;

  constructor(code: string, message: string) {
    super(`${code}: ${message}`);
    this.name = "RelayFailure";
    this.code = code;
  }
}
