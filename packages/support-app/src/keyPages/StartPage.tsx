import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";

interface Props {
  onHaveCode: () => void;
  onHaveKey: () => void;
  /**
   * Back to the saved names, when there are any: the helper came here to add
   * someone. Null on a first visit, when this page is the start.
   */
  onBack: (() => void) | null;
}

/**
 * The two ways in: a code to receive a support key, the main way, or a key
 * already saved in the password manager.
 */
export default function StartPage({ onHaveCode, onHaveKey, onBack }: Props) {
  const { common, key } = useTexts();
  return (
    <div className="page page-choices">
      <h1 className="title title-one-line">{key.welcomeTitle}</h1>
      <div className="choices">
        <button
          type="button"
          className="choice choice-primary"
          onClick={onHaveCode}
        >
          <span className="choice-icon">
            <Icon name="keypad" size={28} strokeWidth={3.4} />
          </span>
          <span className="choice-label">{key.haveCode}</span>
          <Icon name="chevron" size={24} strokeWidth={2.4} />
        </button>
        <button type="button" className="choice" onClick={onHaveKey}>
          <span className="choice-icon">
            <Icon name="key" size={28} />
          </span>
          <span className="choice-label">{key.haveKey}</span>
          <Icon name="chevron" size={24} strokeWidth={2.4} />
        </button>
      </div>
      {onBack !== null && (
        <div className="buttons">
          <button
            type="button"
            className="button button-secondary"
            onClick={onBack}
          >
            {common.back}
          </button>
        </div>
      )}
    </div>
  );
}
