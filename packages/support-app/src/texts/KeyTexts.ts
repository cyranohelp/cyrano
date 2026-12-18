/**
 * A sentence in parts, of which the second, the fourth and so on are in bold:
 * the desktop app's own labels, word for word as its settings window shows them
 * in `crates/settings/src/text/helpers_page_text.rs`.
 */
type Emphasised = string[];

/**
 * The text of the pages before the support app is unlocked: the two ways in,
 * the saved names, the code, saving the key, and unlocking with it or removing
 * a saved name.
 */
interface KeyTexts {
  welcomeTitle: string;
  haveCode: string;
  haveKey: string;
  savedNamesTitle: string;
  /** The last of the saved names: adding someone, by the two ways in. */
  addSomeone: string;
  codeTitle: string;
  codeLabel: string;
  whereIsCodeTitle: string;
  /** Where the user finds the code, in the desktop app's settings window. */
  whereIsCodeInstructions: Emphasised[];
  receivingKey: string;
  unknownCode: string;
  wrongCode: string;
  interrupted: string;
  saveKeyTitle: string;
  saveKeyLead: string;
  /** What the helper does once they leave with the key. */
  openWhenAsked: string;
  key: string;
  saveToPasswordManager: string;
  checkSaved: string;
  copyKey: string;
  keyCopied: string;
  /** `name` is null when the helper chose no saved name. */
  unlockTitle: (name: string | null) => string;
  userName: string;
  unlock: string;
  invalidKey: string;
  /** Removing a saved name, from its unlock page, after a question. */
  removeFromList: string;
  removalQuestion: (name: string) => string;
  /** What the browser forgets, and that the key stays. */
  removalExplanation: (name: string) => string;
  cancelRemoval: string;
  remove: string;
}

export default KeyTexts;
