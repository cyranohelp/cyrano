// Whether the visitor can see the chosen demo: a page in the background, or
// behind the window of another application, hides it, as does scrolling most
// of its screen out of view. Each change calls `onChange`.

// The share of the chosen demo's screen that must be in view for the visitor
// to see it.
const SHARE_IN_VIEW = 0.25;

export default class DemoSight {
  #isScreenInView = false;
  /**
   * Whether the window has the focus, as its last focus or blur says: assumed
   * at first, as `document.hasFocus()` is not, since some in-app browsers on
   * phones report no focus until the first tap.
   */
  #windowHasFocus = true;

  /** `chosenDemo` gives the demo that the switch has chosen, now. */
  constructor(demos, chosenDemo, onChange) {
    document.addEventListener("visibilitychange", onChange);
    addEventListener("load", onChange);
    for (const [windowEvent, hasFocus] of [
      ["blur", false],
      ["focus", true],
    ]) {
      addEventListener(windowEvent, () => {
        this.#windowHasFocus = hasFocus;
        onChange();
      });
    }
    // Every demo's screen is in the same place, and only the chosen one
    // shows: the others, hidden, report that they are out of view.
    const screenObserver = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.target.closest("figure.demo") === chosenDemo()) {
            this.#isScreenInView = entry.intersectionRatio >= SHARE_IN_VIEW;
            onChange();
          }
        }
      },
      { threshold: [0, SHARE_IN_VIEW] },
    );
    for (const demo of demos) {
      screenObserver.observe(demo.querySelector(".demo-screen"));
    }
  }

  get canBeSeen() {
    return !document.hidden && this.#windowHasFocus && this.#isScreenInView;
  }
}
