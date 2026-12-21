import { z } from "astro/zod";

/** The copy of the benchmarks page, in one language. Every field is plain text. */
export default z.object({
  title: z.string(),
  description: z.string(),
  heading: z.string(),
  /** Under the heading: what the benchmarks are, and what they measure. */
  lead: z.string(),
  /** Over a card for each provider's best model. */
  bestModelsHeading: z.string(),
  /** The label of the button that copies a model's ID, on its card. */
  copyId: z.string(),
  /**
   * Names the button that copies a model's ID in the summary, an icon only, for
   * assistive technology, with `{model}` for the model's name.
   */
  copyModelId: z.string().includes("{model}"),
  /** Either button's label once it has copied the ID. */
  idCopied: z.string(),
  summaryHeading: z.string(),
  columns: z.object({
    rank: z.string(),
    model: z.string(),
    /**
     * How much sense a model makes, its overall score: correctness, time and
     * cost together.
     */
    overall: z.string(),
    /** The share of cases that a model got right. */
    correctness: z.string(),
    /** The time to the whole answer, the slowest of 20 but one. */
    time: z.string(),
    /** How far from the centre of the target the model points. */
    precision: z.string(),
    /** What 1,000 queries cost. */
    cost: z.string(),
  }),
  /**
   * The summary's titles on a phone, where each keeps to one line: a word or
   * two, as short as the language allows.
   */
  shortColumns: z.object({
    overall: z.string(),
    correctness: z.string(),
    time: z.string(),
    cost: z.string(),
  }),
  evalsHeading: z.string(),
  /** Each eval's name, by the name of its file in the evals' cases. */
  evalNames: z.record(z.string(), z.string()),
  evalCasesHeading: z.string(),
  /** Names the tree of the evals and their cases, for assistive technology. */
  casesLabel: z.string(),
  /**
   * How many models got a case right, which assistive technology reads in the
   * tree, with `{passed}` and `{played}` for the models.
   */
  casePassed: z.string().includes("{passed}").includes("{played}"),
  /** For a case of several screens, under its request. */
  screenCount: z.string().includes("{count}"),
  /** Names the group of the buttons that pick a screen of the case. */
  screensLabel: z.string(),
  /** Names each of those buttons, which show only `{index}`. */
  screenLabel: z.string().includes("{index}"),
  /**
   * Names, in place of `screenLabel`, the button of a screen on which at least
   * one model missed the case.
   */
  screenMissedLabel: z.string().includes("{index}"),
  /** Before the kinds of guidance and the cautions that a screen expects. */
  expected: z.string(),
  /**
   * After them, for a screen whose answer must give values that it shows, with
   * `{facts}` for the values, each quoted by `quotedFact`.
   */
  expectedFacts: z.string().includes("{facts}"),
  /**
   * One of those values, with `{fact}` for it, in the language's quotation
   * marks.
   */
  quotedFact: z.string().includes("{fact}"),
  screenshotDescription: z.string(),
  /** What each model did on the shown case. */
  /**
   * Names the list of the expected answer and the models', for assistive
   * technology.
   */
  answersLabel: z.string(),
  results: z.object({
    /** For an answer that is right, with no distance to tell. */
    right: z.string(),
    /** With `{pixels}` for the distance. */
    offset: z.string().includes("{pixels}"),
    otherRoute: z.string(),
    missed: z.string(),
    /**
     * After `missed`, for an answer right but for a value that it did not give,
     * with `{fact}` for the value, quoted by `quotedFact`.
     */
    missingFact: z.string().includes("{fact}"),
    /**
     * For a model that missed the case on another screen than the one shown,
     * with `{index}` for that screen's number.
     */
    missedOnScreen: z.string().includes("{index}"),
    notPlayed: z.string(),
    /**
     * For a screen after the one where the model's case ended, where it did not
     * end on a miss.
     */
    notReached: z.string(),
    /** For a screen where no query got an answer. */
    noAnswer: z.string(),
  }),
  /** Each kind of guidance, as the evals name it. */
  kinds: z.object({
    click_step: z.string(),
    manual_step: z.string(),
    indication: z.string(),
    wait: z.string(),
    done: z.string(),
    cannot_help: z.string(),
  }),
  /** Each caution, as the evals name it, and none. */
  cautions: z.object({
    none: z.string(),
    confirm: z.string(),
    danger: z.string(),
    scam: z.string(),
  }),
  /** What the user did to bring a screen after the first. */
  after: z.object({
    clicked_inside_target: z.string(),
    followed_the_step: z.string(),
    pressed_next: z.string(),
    wait_over: z.string(),
    accepted_suggested_action: z.string(),
    /** With `{question}` for the follow-up question. */
    asked_follow_up: z.string().includes("{question}"),
  }),
});
