import { useId, useState } from "react";
import type { FormEvent } from "react";
import { SupportKey } from "../generated/support-wasm/cyrano_support_wasm.js";
import useTexts from "../texts/useTexts.ts";
import StatusLine from "../ui/StatusLine.tsx";
import RemoveSavedName from "./RemoveSavedName.tsx";

interface Props {
  /** The saved name that the helper chose, or null for none. */
  initialName: string | null;
  onUnlocked: (name: string, supportKey: SupportKey) => void;
  onBack: () => void;
  /** The helper removed the saved name chosen from the list. */
  onRemove: (name: string) => void;
}

/**
 * Unlocking with a saved support key: a login form that the password manager
 * fills in, with the key saved under the name. A saved name chosen can be
 * removed from the list here.
 */
export default function UnlockPage({
  initialName,
  onUnlocked,
  onBack,
  onRemove,
}: Props) {
  const { common, key } = useTexts();
  const nameId = useId();
  const keyId = useId();
  const [name, setName] = useState(initialName ?? "");
  const [supportKeyText, setSupportKeyText] = useState("");
  const [invalid, setInvalid] = useState(false);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    let supportKey: SupportKey;
    try {
      supportKey = SupportKey.fromText(supportKeyText);
    } catch {
      setInvalid(true);
      return;
    }
    onUnlocked(name.trim(), supportKey);
  };

  return (
    <form className="page" method="post" onSubmit={submit}>
      <h1 className="title">{key.unlockTitle(initialName)}</h1>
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
          required
          maxLength={100}
          value={name}
          onChange={(event) => setName(event.target.value)}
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
          autoComplete="current-password"
          type="password"
          required
          aria-invalid={invalid}
          aria-describedby={invalid ? `${keyId}-error` : undefined}
          value={supportKeyText}
          onChange={(event) => {
            setSupportKeyText(event.target.value);
            setInvalid(false);
          }}
        />
        {invalid && (
          <StatusLine tone="error" id={`${keyId}-error`}>
            {key.invalidKey}
          </StatusLine>
        )}
      </div>
      <div className="buttons buttons-apart">
        <button
          type="button"
          className="button button-secondary"
          onClick={onBack}
        >
          {common.back}
        </button>
        <button type="submit" className="button button-primary">
          {key.unlock}
        </button>
      </div>
      {initialName !== null && (
        <RemoveSavedName
          name={initialName}
          onRemove={() => onRemove(initialName)}
        />
      )}
    </form>
  );
}
