import { z } from "astro/zod";

/**
 * The demo in which a relative helps the user from her browser: her helper call
 * rings, the user answers, he asks her, she answers and points at what to
 * click, and Cyrano points at it on the user's screen.
 */
export default z.object({
  /** What the user asks the helper. */
  request: z.string(),
  /** What the helper answers, as she points. */
  reply: z.string(),
  /** The helper's name: Laura in every language. */
  helperName: z.string(),
  /** The Mac's browser, in the menu bar. */
  application: z.string(),
  /** What happens in each part of the demo, for the visitor. */
  captions: z.object({
    start: z.string(),
    asking: z.string(),
    pointing: z.string(),
    click: z.string(),
  }),
  /** The recipe that the user reads, written too small. */
  browser: z.object({
    address: z.string(),
    heading: z.string(),
    ingredients: z.array(z.string()),
    method: z.string(),
  }),
  /**
   * The remote support session's own text, as the desktop app shows it in this
   * language, in crates/ui/src/text/remote_support_session_text/.
   */
  desktopApp: z.object({
    remoteSupport: z.string(),
    helperCallTitle: z.string(),
    helperCallHint: z.string(),
    decline: z.string(),
    answer: z.string(),
    seesScreen: z.string(),
    microphoneOn: z.string(),
    end: z.string(),
  }),
});
