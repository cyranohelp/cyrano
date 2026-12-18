import type SavedName from "../app/SavedName.ts";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";
import SavedNameButton from "./SavedNameButton.tsx";

interface Props {
  /**
   * The names under which the helper saved support keys on this device, with
   * their users' photos: at least one.
   */
  savedNames: SavedName[];
  onChoose: (name: string) => void;
  /** The helper wants to add someone: the two ways in. */
  onAdd: () => void;
}

/**
 * Who the helper wants to help: the saved names, then adding someone new.
 * Choosing a saved name unlocks with the key that the password manager fills
 * in.
 */
export default function SavedNamesPage({ savedNames, onChoose, onAdd }: Props) {
  const { key } = useTexts();
  return (
    <div className="page page-choices">
      <h1 className="title title-one-line">{key.savedNamesTitle}</h1>
      <ul className="choices saved-names">
        {savedNames.map((savedName) => (
          <li key={savedName.name}>
            <SavedNameButton
              savedName={savedName}
              onChoose={() => onChoose(savedName.name)}
            />
          </li>
        ))}
        <li>
          <button type="button" className="choice" onClick={onAdd}>
            <span className="choice-icon">
              <Icon name="plus" size={28} strokeWidth={2.6} />
            </span>
            <span className="choice-label">{key.addSomeone}</span>
            <Icon name="chevron" size={24} strokeWidth={2.4} />
          </button>
        </li>
      </ul>
    </div>
  );
}
