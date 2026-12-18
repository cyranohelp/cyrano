/** A line that a demo says, in one language, and who says it. */
export default interface DemoLine {
  /** The demo's name, as `data-demo` has it. */
  demoName: string;
  /** The clip's name within its demo, as `demo-phases.js` names it. */
  clipName: string;
  /** The user, who asks, Cyrano, who answers, or the helper, who helps him. */
  speaker: "user" | "cyrano" | "helper";
  text: string;
}
