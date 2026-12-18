import { useEffect, useRef, useState } from "react";
import useTexts from "../texts/useTexts.ts";
import FramedMessage from "../ui/FramedMessage.tsx";
import Icon from "../ui/Icon.tsx";

interface Props {
  /** The saved name that the unlock page was opened with. */
  name: string;
  onRemove: () => void;
}

/**
 * Removing a saved name from the start page's list, once the helper confirms:
 * the browser forgets the name and its user's photo, while the key stays in the
 * password manager.
 */
export default function RemoveSavedName({ name, onRemove }: Props) {
  const { key } = useTexts();
  const [confirming, setConfirming] = useState(false);
  const removeFromListRef = useRef<HTMLButtonElement>(null);
  const cancelRef = useRef<HTMLButtonElement>(null);
  const askedRef = useRef(false);

  // Each of the two steps takes the place of the other, button and all: the
  // focus moves to the step that shows, rather than fall back to the page.
  useEffect(() => {
    if (confirming) {
      askedRef.current = true;
      cancelRef.current?.focus();
    } else if (askedRef.current) {
      removeFromListRef.current?.focus();
    }
  }, [confirming]);

  if (!confirming) {
    return (
      <div className="remove-saved-name">
        <button
          ref={removeFromListRef}
          type="button"
          className="button button-danger align-start"
          onClick={() => setConfirming(true)}
        >
          <Icon name="bin" size={20} strokeWidth={2.6} />
          {key.removeFromList}
        </button>
      </div>
    );
  }
  return (
    <div className="remove-saved-name">
      <FramedMessage
        tone="attention"
        title={key.removalQuestion(name)}
        text={key.removalExplanation(name)}
      />
      <div className="buttons buttons-apart">
        <button
          ref={cancelRef}
          type="button"
          className="button button-secondary"
          onClick={() => setConfirming(false)}
        >
          {key.cancelRemoval}
        </button>
        <button
          type="button"
          className="button button-danger"
          onClick={onRemove}
        >
          <Icon name="bin" size={20} strokeWidth={2.6} />
          {key.remove}
        </button>
      </div>
    </div>
  );
}
