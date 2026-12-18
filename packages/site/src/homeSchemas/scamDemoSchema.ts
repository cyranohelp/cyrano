import { z } from "astro/zod";

/**
 * The demo in which the user asks how to pay a fine that an email demands, and
 * Cyrano gives him a caution at the Scam level.
 */
export default z.object({
  /** What the user asks, as the hero's `request` is for the guiding demo. */
  request: z.string(),
  /** What happens in each part of the demo, for the visitor. */
  captions: z.object({
    start: z.string(),
    listening: z.string(),
    caution: z.string(),
  }),
  /** The scam email, open in the mail program. */
  mail: z.object({
    windowTitle: z.string(),
    subject: z.string(),
    /** The sender's initials, in the round picture before their name. */
    senderInitials: z.string(),
    senderName: z.string(),
    senderAddress: z.string(),
    received: z.string(),
    body: z.array(z.string()),
    payButton: z.string(),
  }),
  /**
   * The desktop app's caution, as the desktop app shows it at the Scam level:
   * its label, what to do, and why.
   */
  desktopApp: z.object({
    label: z.string(),
    title: z.string(),
    text: z.string(),
  }),
});
