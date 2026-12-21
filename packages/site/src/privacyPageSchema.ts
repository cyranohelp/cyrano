import { z } from "astro/zod";

/**
 * A dashed arrow of the helper call's path: the word beside it, and its
 * accessible name, which says from where to where it goes and what it carries,
 * for assistive technology, which skips the word.
 */
const helperCallArrow = z.object({
  label: z.string(),
  accessibleName: z.string(),
});

/** A question that the visitor may have, and its short answer. */
const question = z.object({ question: z.string(), answer: z.string() });

/**
 * What the user's computer sends their AI provider when they ask for help: the
 * three things, each in a pill of its own, labelled by a bare noun, and the
 * arrow's accessible name, which says them all, for assistive technology, which
 * skips the pills. Under the drawing, two facts: when, and that nothing reaches
 * us.
 */
const aiSupportDiagram = z.object({
  computer: z.string(),
  aiProvider: z.string(),
  /** Under the AI provider: the providers that the user can choose. */
  aiProviders: z.string(),
  toAiProvider: z.object({
    screenshots: z.string(),
    voice: z.string(),
    memory: z.string(),
    accessibleName: z.string(),
  }),
  facts: z.object({ when: z.string(), where: z.string() }),
});

/**
 * A helper call, which the relay server passes on, and the remote support
 * session that answers it, straight between the two computers: each way, a pill
 * of two things joined by the language's "and", and the arrow's accessible
 * name, which says them, for assistive technology, which skips the pill. Under
 * the drawing, three facts: when, how, and that it never goes through our
 * server.
 */
const remoteSupportDiagram = z.object({
  relayServer: z.string(),
  /**
   * Under the relay server's name: what it does, and what it cannot, with the
   * word that it emphasises, the negation, between asterisks. Parsed into its
   * runs of plain and emphasised text.
   */
  relayServerRole: z
    .string()
    .refine(
      (relayServerRole) => relayServerRole.split("*").length === 3,
      "The relay server's role emphasises exactly one phrase, between asterisks.",
    )
    .transform((relayServerRole) =>
      relayServerRole.split("*").map((text, index) => ({
        text,
        emphasised: index % 2 === 1,
      })),
    ),
  /** The helper call, from the helper to the relay server. */
  helperCall: helperCallArrow,
  /** The relay server to the user's computer, which rings. */
  ring: helperCallArrow,
  /** The user's computer to the helper, in the remote support session. */
  screenAndVoice: z.object({
    screen: z.string(),
    conjunction: z.string(),
    voice: z.string(),
    accessibleName: z.string(),
  }),
  /** The helper to the user's computer, in the remote support session. */
  voiceAndPointer: z.object({
    voice: z.string(),
    conjunction: z.string(),
    pointer: z.string(),
    accessibleName: z.string(),
  }),
  computer: z.string(),
  helper: z.string(),
  facts: z.object({ when: z.string(), how: z.string(), where: z.string() }),
});

/**
 * The privacy policy, in one language: its title, as the browser's tab shows
 * it; on top, the policy in short and in plain words, in two parts, each with a
 * diagram and the questions it answers; then the details, the legal text, in
 * the Markdown under this front matter. Every field is plain text.
 */
export default z.object({
  title: z.string(),
  description: z.string(),
  /** When the policy last changed, as the page shows it. */
  updated: z.string(),
  /** The page's heading, beside the date. */
  heading: z.string(),
  aiSupport: z.object({
    heading: z.string(),
    diagram: aiSupportDiagram,
    questions: z.array(question),
  }),
  remoteSupport: z.object({
    heading: z.string(),
    diagram: remoteSupportDiagram,
    questions: z.array(question),
  }),
  /** Over the details, the Markdown. */
  detailsHeading: z.string(),
});
