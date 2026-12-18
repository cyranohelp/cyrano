import { useId, useState } from "react";
import type { FormEvent } from "react";
import type ReceivedSupportKey from "../pairing/ReceivedSupportKey.ts";
import useTexts from "../texts/useTexts.ts";
import FramedMessage from "../ui/FramedMessage.tsx";
import Icon from "../ui/Icon.tsx";

interface Props {
  receivedSupportKey: ReceivedSupportKey;
  /** Goes on to the room of the key. */
  onSaved: () => void;
}

/**
 * A real login form with the support key as its password and the name that the
 * user gave themself as its user name, so that the browser's password manager
 * offers to save it, then a check that it did.
 */
export default function SaveKeyPage({ receivedSupportKey, onSaved }: Props) {
  const { common, key } = useTexts();
  const { supportKeyText, userName } = receivedSupportKey;
  const nameId = useId();
  const keyId = useId();
  const [submitted, setSubmitted] = useState(false);
  const [copied, setCopied] = useState(false);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    setSubmitted(true);
    // Chromium offers to save a credential that the page stores; other
    // browsers offer it on the form's submission alone.
    if ("PasswordCredential" in window) {
      const credential = new PasswordCredential({
        id: userName,
        password: supportKeyText,
        name: userName,
      });
      navigator.credentials.store(credential).catch((error: unknown) => {
        console.warn("The browser did not store the key.", error);
      });
    }
  };

  const copyKey = () => {
    navigator.clipboard.writeText(supportKeyText).then(
      () => setCopied(true),
      (error: unknown) => console.warn("The key is not copied.", error),
    );
  };

  return (
    <form className="page" method="post" onSubmit={submit}>
      <div className="heading">
        <h1 className="title">{key.saveKeyTitle}</h1>
        <p className="text">{key.saveKeyLead}</p>
        {/* Said here, where the helper is about to leave with the key. */}
        <p className="text">{key.openWhenAsked}</p>
      </div>
      <div className="field">
        <label htmlFor={nameId} className="label">
          {key.userName}
        </label>
        <input
          id={nameId}
          className="input"
          name="username"
          autoComplete="username"
          type="text"
          readOnly
          value={userName}
        />
      </div>
      <div className="field">
        <label htmlFor={keyId} className="label">
          {key.key}
        </label>
        <input
          id={keyId}
          className="input"
          name="password"
          autoComplete="new-password"
          type="password"
          readOnly
          value={supportKeyText}
        />
      </div>
      {submitted ? (
        <>
          <FramedMessage tone="attention" text={key.checkSaved} />
          <div className="buttons">
            <button
              type="button"
              className="button button-secondary"
              onClick={copyKey}
            >
              {copied ? key.keyCopied : key.copyKey}
            </button>
            <button
              type="button"
              className="button button-primary"
              onClick={onSaved}
            >
              {common.next}
              <Icon name="arrowRight" size={20} strokeWidth={2.6} />
            </button>
          </div>
        </>
      ) : (
        <button type="submit" className="button button-primary align-start">
          <Icon name="lock" size={20} strokeWidth={2.6} />
          {key.saveToPasswordManager}
        </button>
      )}
    </form>
  );
}
