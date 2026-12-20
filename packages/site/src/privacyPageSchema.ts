import { z } from "astro/zod";

/**
 * An arrow of a diagram: the words beside it, and its accessible name, which
 * says from where to where it goes and what it carries, for assistive
 * technology.
 */
const diagramArrow = z.object({
  label: z.string(),
  accessibleName: z.string(),
});

/** A question that the visitor may have, and its short answer. */
const question = z.object({ question: z.string(), answer: z.string() });

/**
 * What the user's computer sends their AI provider when they ask for help, and
 * what comes back.
 */
const aiSupportDiagram = z.object({
  computer: z.string(),
  aiProvider: z.string(),
  /** Under the AI provider: the providers that the user can choose. */
  aiProviders: z.string(),
  /** The user's computer to their AI provider. */
  toAiProvider: diagramArrow,
  /** The AI provider back to the user's computer. */
  answer: diagramArrow,
  caption: z.string(),
});

/**
 * A helper call, which the relay server passes on, and the remote support
 * session that answers it, straight between the two computers.
 */
const remoteSupportDiagram = z.object({
  relayServer: z.string(),
  /** Under the relay server's name: what it does, and what it cannot. */
  relayServerRole: z.string(),
  /** The helper call, from the helper to the relay server. */
  helperCall: diagramArrow,
  /** The relay server to the user's computer. */
  ring: diagramArrow,
  /** The user's computer to the helper, in the remote support session. */
  screenAndVoice: diagramArrow,
  /** The helper to the user's computer, in the remote support session. */
  voiceAndPointer: diagramArrow,
  computer: z.string(),
  helper: z.string(),
  caption: z.string(),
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
  /** The page's heading, over the policy in short. */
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
