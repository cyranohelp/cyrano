// Astro reads this file's named export `collections`, so
// `.oxlintrc.architecture.json` exempts it from the rule of one default export.
import { glob } from "astro/loaders";
import { z } from "astro/zod";
import { defineCollection } from "astro:content";
import benchmarksPageSchema from "./benchmarks/benchmarksPageSchema.ts";
import errorDemoSchema from "./homeSchemas/errorDemoSchema.ts";
import guideDemoSchema from "./homeSchemas/guideDemoSchema.ts";
import remoteSupportDemoSchema from "./homeSchemas/remoteSupportDemoSchema.ts";
import scamDemoSchema from "./homeSchemas/scamDemoSchema.ts";
import titledTextSchema from "./homeSchemas/titledTextSchema.ts";
import privacyPageSchema from "./privacyPageSchema.ts";

/** A text with `{count}` where a number goes. */
const pluralForm = z.string().includes("{count}");

/**
 * Each collection holds one entry per language, named after its code. The
 * schemas check every entry when the site builds. Every field is plain text.
 */
const home = defineCollection({
  loader: glob({ pattern: "*.toml", base: "src/content/home" }),
  schema: z.object({
    /**
     * The headline, one line each, in the language's word order; the brush
     * stroke goes under the line that has it.
     */
    headingLines: z.array(
      z.object({ text: z.string(), brushStroke: z.boolean() }),
    ),
    /**
     * What Cyrano is, under the headline, with the phrase it highlights between
     * asterisks: that the parents solve computer problems on their own. Parsed
     * into its runs of plain and highlighted text.
     */
    lead: z
      .string()
      .refine(
        (lead) => lead.split("*").length === 3,
        "The lead highlights exactly one phrase, between asterisks.",
      )
      .transform((lead) =>
        lead.split("*").map((text, index) => ({
          text,
          highlighted: index % 2 === 1,
        })),
      ),
    /** The label of the buttons that lead to the downloads, the main action. */
    downloadCallToAction: z.string(),
    /** The label of the header's button that leads to Cyrano's repository. */
    repositoryCallToAction: z.string(),
    /**
     * The label of the button that shares the page in place of downloading on a
     * phone or a tablet, where Cyrano cannot be installed: the visitor sends
     * the page to their computer.
     */
    shareCallToAction: z.string(),
    /**
     * What the share button says for a moment once it has copied the page's
     * address, in a browser without a share sheet.
     */
    shareLinkCopied: z.string(),
    /** The desktop app's default shortcut, as the features and the demo show it. */
    shortcutKey: z.string(),
    /**
     * The three features under the headline, each named for its picture, each
     * on two lines of about the same length, broken with a newline.
     */
    features: z.object({
      key: z.string(),
      voice: z.string(),
      nose: z.string(),
    }),
    illustrationDescription: z.string(),
    /**
     * What the user asks in the guiding demo, in the speech bubble beside the
     * illustration and in the demo, which writes it out as he says it. Each
     * demo's request breaks in the bubble where it has a newline, into its two
     * lines.
     */
    request: z.string(),
    guideDemo: guideDemoSchema,
    scamDemo: scamDemoSchema,
    errorDemo: errorDemoSchema,
    remoteSupportDemo: remoteSupportDemoSchema,
    /**
     * The buttons under the hero's computer that choose its demo: the name of
     * their group, for assistive technology, each demo's label, and a shorter
     * one, for a switch too narrow for the labels to keep to one line.
     */
    demoSwitch: z.object({
      label: z.string(),
      guide: z.string(),
      scam: z.string(),
      error: z.string(),
      remoteSupport: z.string(),
      shortLabels: z.object({
        guide: z.string(),
        scam: z.string(),
        error: z.string(),
        remoteSupport: z.string(),
      }),
    }),
    /** What else Cyrano does, under the hero: each point, a title over a line. */
    otherFeatures: z.object({
      heading: z.string(),
      remoteSupport: titledTextSchema,
      noAccount: titledTextSchema,
      languages: z.object({
        title: z.string(),
        /**
         * With `{languages}` where the list goes: three languages by name, the
         * page's own first, then how many others there are.
         */
        text: z.string().includes("{languages}"),
        /**
         * How many others there are, with `{count}` for their number, in each
         * plural form the language uses for a number, by its name in
         * `Intl.PluralRules`: `other` for the numbers no other form takes.
         */
        otherLanguages: z.object({
          one: pluralForm.optional(),
          two: pluralForm.optional(),
          few: pluralForm.optional(),
          many: pluralForm.optional(),
          other: pluralForm,
        }),
      }),
      openSource: z.object({
        title: z.string(),
        /** Names the link to the repository after the title, an icon only. */
        repositoryLink: z.string(),
        /**
         * With `{copyPromptButton}` where the icon button goes that copies
         * `auditPrompt`, for the visitor to give to their coding agent.
         */
        text: z.string().includes("{copyPromptButton}"),
        /**
         * The copy button's name, which only assistive technology reads, and
         * what it says for a moment once it has copied.
         */
        copyPrompt: z.string(),
        promptCopied: z.string(),
        auditPrompt: z.string(),
      }),
    }),
    /**
     * The last call to action: the price during the beta, the prices after it,
     * and who makes Cyrano.
     */
    betaSection: z.object({
      heading: z.string(),
      /** Over the prices that follow the beta: when they start. */
      pricesHeading: z.string(),
      /**
       * Each plan after the beta, and what it gives, if anything more: credits,
       * bought in packs and spent as Cyrano helps, the AI included; a one-time
       * purchase; and Linux, free.
       */
      prices: z
        .array(z.object({ price: z.string(), detail: z.string().optional() }))
        .length(3),
      /** Over the computers, where the page cannot tell the visitor's. */
      platformsHeading: z.string(),
      /** The download button's label, with `{platform}` where its name goes. */
      downloadLabel: z.string().includes("{platform}"),
      /**
       * The Windows waiting list, in the place of Windows's download: its
       * heading; the name of its email field, which assistive technology reads;
       * what the field shows while empty, which names its bell button too, and
       * the shorter one of the small field; what it says when the address is
       * wrong and when sending it fails; and, once sent, its title and the line
       * under it, with `{email}` where the address goes.
       */
      windowsWaitingList: z.object({
        heading: z.string(),
        emailLabel: z.string(),
        notifyMe: z.string(),
        shortNotifyMe: z.string(),
        invalidEmail: z.string(),
        failed: z.string(),
        joined: z.string(),
        joinedDetail: z.string().includes("{email}"),
      }),
    }),
  }),
});

/**
 * The privacy policy: the policy in short in the front matter, and the details
 * in the Markdown.
 */
const privacy = defineCollection({
  loader: glob({ pattern: "*.md", base: "src/content/privacy" }),
  schema: privacyPageSchema,
});

/**
 * The benchmarks page: a run of the guidance model evals, for those who pick a
 * model for Cyrano or follow how models do at pointing on a screen.
 */
const benchmarks = defineCollection({
  loader: glob({ pattern: "*.toml", base: "src/content/benchmarks" }),
  schema: benchmarksPageSchema,
});

export const collections = { home, privacy, benchmarks };
