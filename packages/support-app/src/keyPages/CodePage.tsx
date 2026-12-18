import { useEffect, useId, useRef, useState } from "react";
import type { FormEvent } from "react";
import PairingFailure from "../pairing/PairingFailure.ts";
import type ReceivedSupportKey from "../pairing/ReceivedSupportKey.ts";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";
import StatusLine from "../ui/StatusLine.tsx";
import Instructions from "./Instructions.tsx";

interface Props {
  /** Resolves with the support key that the code gives, and the user's name. */
  receiveSupportKey: (pairingCode: string) => Promise<ReceivedSupportKey>;
  onReceived: (receivedSupportKey: ReceivedSupportKey) => void;
  onBack: () => void;
}

/** The nine digits of the desktop app's pairing code, grouped in threes. */
function grouped(typed: string): string {
  const digits = typed.replace(/\D/gu, "").slice(0, 9);
  return (digits.match(/\d{1,3}/gu) ?? []).join(" ");
}

/**
 * The pairing code that the user's desktop app shows, which gives its support
 * key to this device by pairing, in one centred column, with where the user
 * finds the code under it.
 */
export default function CodePage({
  receiveSupportKey,
  onReceived,
  onBack,
}: Props) {
  const { common, key } = useTexts();
  const codeId = useId();
  const codeInput = useRef<HTMLInputElement>(null);
  const [pairingCode, setPairingCode] = useState("");
  const [receiving, setReceiving] = useState(false);
  const [failure, setFailure] = useState<PairingFailure["reason"] | null>(null);
  const complete = pairingCode.length === 11;

  // The code is all that the page asks for: the helper types it at once.
  useEffect(() => codeInput.current?.focus(), []);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    // Enter in the code, the form's only field, submits it again while the
    // key is on its way.
    if (receiving) {
      return;
    }
    setReceiving(true);
    setFailure(null);
    receiveSupportKey(pairingCode).then(onReceived, (error: unknown) => {
      console.warn("The support key did not arrive.", error);
      setReceiving(false);
      setFailure(
        error instanceof PairingFailure ? error.reason : "interrupted",
      );
    });
  };

  return (
    <form className="page page-column" method="post" onSubmit={submit}>
      <h1 className="title page-column-title">{key.codeTitle}</h1>
      <input
        ref={codeInput}
        id={codeId}
        className="code-input"
        aria-label={key.codeLabel}
        type="text"
        inputMode="numeric"
        autoComplete="one-time-code"
        placeholder="000 000 000"
        maxLength={11}
        readOnly={receiving}
        aria-invalid={failure !== null}
        aria-describedby={failure === null ? undefined : `${codeId}-error`}
        value={pairingCode}
        onChange={(event) => {
          setPairingCode(grouped(event.target.value));
          setFailure(null);
        }}
      />
      {failure !== null && (
        <StatusLine tone="error" id={`${codeId}-error`}>
          {key[failure]}
        </StatusLine>
      )}
      {receiving ? (
        <div className="code-receiving">
          <StatusLine tone="pending">{key.receivingKey}</StatusLine>
        </div>
      ) : (
        <div className="buttons buttons-apart">
          <button
            type="button"
            className="button button-secondary"
            onClick={onBack}
          >
            {common.back}
          </button>
          <button
            type="submit"
            className="button button-primary"
            disabled={!complete}
          >
            {common.next}
            <Icon name="arrowRight" size={20} strokeWidth={2.6} />
          </button>
        </div>
      )}
      <Instructions
        title={key.whereIsCodeTitle}
        instructions={key.whereIsCodeInstructions}
      />
    </form>
  );
}
