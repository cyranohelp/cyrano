import { useState } from "react";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";

/**
 * Whether the helper closed the gesture hints, in local storage: a convenience
 * flag, which says nothing of the helper, the user or their support key.
 */
const GESTURE_HINTS_CLOSED_KEY = "cyrano-support-app.gestureHintsClosed";

/**
 * What the fingers do on the user's screen, under it, until the helper closes
 * them for good. The stylesheet shows them only where the main pointer is a
 * finger, and in portrait.
 */
export default function GestureHints() {
  const { remoteSupportSession: texts } = useTexts();
  const [closed, setClosed] = useState(
    () => localStorage.getItem(GESTURE_HINTS_CLOSED_KEY) !== null,
  );
  if (closed) {
    return null;
  }
  return (
    <div className="gesture-hints">
      {/* The screen's label says the same to assistive technologies. */}
      <div className="gesture-hints-list" aria-hidden="true">
        {texts.gestureHints.map(({ gesture, effect }) => (
          <div key={gesture}>
            <strong>{gesture}</strong> {effect}
          </div>
        ))}
      </div>
      <button
        type="button"
        className="gesture-hints-close"
        aria-label={texts.closeGestureHints}
        // Closing the hints touches the screen's stage, but makes no gesture.
        onPointerDown={(event) => event.stopPropagation()}
        onPointerUp={(event) => event.stopPropagation()}
        onClick={() => {
          localStorage.setItem(GESTURE_HINTS_CLOSED_KEY, "true");
          setClosed(true);
        }}
      >
        <Icon name="cross" size={20} strokeWidth={2.4} />
      </button>
    </div>
  );
}
