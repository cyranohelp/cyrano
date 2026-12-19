/**
 * The file name, without its extension, of the scene image of what the desktop
 * app shows on the `turnIndex`th screen of the benchmark's `caseIndex`th case:
 * for the answer of its `modelIndex`th model, as its `models` list them, or for
 * the expected answer. It goes by position only: content blockers hide images
 * whose path names what they show, such as a cookie banner or an ad.
 */
export default function sceneImageName(
  caseIndex: number,
  turnIndex: number,
  modelIndex: number | "expected",
): string {
  return `answer-${caseIndex}-${turnIndex}-${modelIndex}`;
}
