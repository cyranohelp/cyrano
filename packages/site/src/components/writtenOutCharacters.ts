/**
 * From the first character written out to the last, in milliseconds. The phases
 * of `assets/demo/demo-phases.js` in which the user speaks last this long and a
 * beat more, and `assets/demo/demo-sound.js` paces it to his voice.
 */
const WRITING_TIME = 1800;

interface WrittenOutCharacter {
  character: string;
  /** When it shows, from the start of the demo's listening phase. */
  delay: string;
}

/**
 * The characters of what the user asks, as the speech bubble and the demo write
 * them out while he speaks: one at a time, at an even pace, as smooth text
 * streaming does. Both use these, so that they write in step.
 */
export default function writtenOutCharacters(
  text: string,
): WrittenOutCharacter[] {
  const characters = Array.from(text);
  return characters.map((character, characterIndex) => ({
    character,
    delay: `${Math.round((characterIndex * WRITING_TIME) / Math.max(characters.length - 1, 1))}ms`,
  }));
}
