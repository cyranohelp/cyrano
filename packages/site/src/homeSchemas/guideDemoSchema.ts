import { z } from "astro/zod";
import titledTextSchema from "./titledTextSchema.ts";

/**
 * The guiding demo, in which the user attaches a photo to an email, and what
 * the other demos share with it: the play button, the captions' name, the menu
 * bar, the mail program and its file chooser, and the panel while it listens.
 */
export default z.object({
  /** Under the play button that starts the demo, with reduced motion. */
  playLabel: z.string(),
  /** Names the list of what a demo shows, its text alternative. */
  captionsLabel: z.string(),
  /** Names the button under the demo's screen that turns its sound on and off. */
  soundLabel: z.string(),
  /** What happens in each part of the demo, for the visitor. */
  captions: z.object({
    start: z.string(),
    listening: z.string(),
    firstStep: z.string(),
    click: z.string(),
    secondStep: z.string(),
    done: z.string(),
  }),
  /** The Mac's menu bar, as it shows while the mail program is in front. */
  menuBar: z.object({
    application: z.string(),
    menus: z.array(z.string()),
    clock: z.string(),
  }),
  mail: z.object({
    windowTitle: z.string(),
    send: z.string(),
    attach: z.string(),
    toLabel: z.string(),
    to: z.string(),
    subjectLabel: z.string(),
    subject: z.string(),
    body: z.array(z.string()),
  }),
  fileChooser: z.object({
    windowTitle: z.string(),
    /** Six file names, in the grid's order; the second is the photo. */
    files: z.array(z.string()).length(6),
    cancel: z.string(),
    open: z.string(),
  }),
  /** The desktop app's own text, as the desktop app shows it in this language. */
  desktopApp: z.object({
    listeningTitle: z.string(),
    listeningHint: z.string(),
    finishedSpeaking: z.string(),
    done: z.string(),
    doneDetail: z.string(),
    firstStep: titledTextSchema,
    secondStep: titledTextSchema,
  }),
});
