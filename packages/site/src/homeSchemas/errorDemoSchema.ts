import { z } from "astro/zod";
import titledTextSchema from "./titledTextSchema.ts";

/**
 * The demo in which a document will not print, and Cyrano explains the cryptic
 * error in plain words.
 */
export default z.object({
  /** What the user asks, as the hero's `request` is for the guiding demo. */
  request: z.string(),
  /** What happens in each part of the demo, for the visitor. */
  captions: z.object({
    start: z.string(),
    listening: z.string(),
    explaining: z.string(),
  }),
  /** The Mac's application that shows the document, in the menu bar. */
  application: z.string(),
  /** The document's file name, in its window's title bar. */
  documentTitle: z.string(),
  /** The error, as the Mac shows it, over the document. */
  alert: z.object({
    title: z.string(),
    message: z.string(),
    cancel: z.string(),
    tryAgain: z.string(),
  }),
  /** What Cyrano says the error means, and what to do. */
  desktopApp: titledTextSchema,
});
