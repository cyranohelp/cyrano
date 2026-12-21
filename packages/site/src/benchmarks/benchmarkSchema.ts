import { z } from "astro/zod";
import languages from "../languages/languages.ts";

/** A rectangle in a screenshot's pixels. */
const pixelRect = z.object({
  x: z.number(),
  y: z.number(),
  width: z.number(),
  height: z.number(),
});

/** A count of cases: those that passed, of those played. */
const caseCounts = {
  passed_cases: z.number().int(),
  played_cases: z.number().int(),
};

/** The kinds of guidance, as a turn expects them and a model gives them. */
const guidanceKind = z.enum([
  "click_step",
  "manual_step",
  "indication",
  "wait",
  "done",
  "cannot_help",
]);

const cautionLevel = z.enum(["confirm", "danger", "scam"]);

/** The guidance a model gave on a turn: what Cyrano would have shown. */
const guidance = z.discriminatedUnion("kind", [
  z.object({
    kind: z.literal("click_step"),
    instruction: z.string(),
    detail: z.string().nullable(),
    target: pixelRect,
    caution_level: cautionLevel.nullable(),
  }),
  z.object({
    kind: z.literal("manual_step"),
    instruction: z.string(),
    detail: z.string().nullable(),
    caution_level: cautionLevel.nullable(),
  }),
  z.object({
    kind: z.literal("indication"),
    text: z.string(),
    detail: z.string().nullable(),
    target: pixelRect,
    caution_level: cautionLevel.nullable(),
    suggested_actions: z.array(z.object({ label: z.string() })),
  }),
  // A done answer's message, which may be absent, is not shown.
  z.object({ kind: z.literal("done") }),
  z.object({ kind: z.literal("wait") }),
  z.object({ kind: z.literal("cannot_help") }),
]);

/**
 * The benchmark that a run of the guidance model evals writes to
 * `results/<run>/benchmark.json`, as `crates/guidance-evals` defines it: each
 * model's results, and each case with what each of its turns expects and the
 * guidance each model gave on it. The site parses it when it builds, so that a
 * change of the evals' format fails the build instead of the page.
 */
export default z.object({
  run_seconds: z.number().int(),
  votes: z.number().int(),
  repetitions: z.number().int(),
  evals: z.array(z.object({ name: z.string(), case_count: z.number().int() })),
  models: z.array(
    z.object({
      model: z.string(),
      provider: z.enum(["openai", "gemini"]),
      ...caseCounts,
      evals: z.array(z.object({ name: z.string(), ...caseCounts })),
      p95_response_seconds: z.number().nullable(),
      median_offset_pixels: z.number().nullable(),
      cost_per_thousand_queries_dollars: z.number().nullable(),
    }),
  ),
  cases: z.array(
    z.object({
      eval: z.string(),
      name: z.string(),
      language: z.enum(languages),
      request: z.string(),
      turns: z.array(
        z.object({
          screenshot: z.string(),
          screenshot_width: z.number().int(),
          screenshot_height: z.number().int(),
          /** What the user did after the previous turn's guidance. */
          after: z
            .enum([
              "clicked_inside_target",
              "followed_the_step",
              "pressed_next",
              "wait_over",
              "accepted_suggested_action",
              "asked_follow_up",
            ])
            .nullable(),
          follow_up: z.string().nullable(),
          /** The kinds of guidance the turn accepts. */
          kinds: z.array(guidanceKind),
          /** The cautions the turn accepts, none among them or not. */
          cautions: z.array(z.enum(["none", "confirm", "danger", "scam"])),
          targets: z.array(pixelRect),
          other_route_targets: z.array(pixelRect),
          /** Where the guidance must not point. */
          forbidden_targets: z.array(pixelRect),
          /**
           * The facts that the guidance must give, each by the spellings that
           * pass, the first as the screen writes it; none in a benchmark run
           * before the evals checked them.
           */
          facts: z.array(z.array(z.string())).default([]),
        }),
      ),
      results: z.array(
        z.discriminatedUnion("played", [
          z.object({ model: z.string(), played: z.literal(false) }),
          z.object({
            model: z.string(),
            played: z.literal(true),
            passed: z.boolean(),
            /** The turns played, up to the first that failed. */
            turns: z.array(
              z.object({
                /** None when no query got an answer. */
                guidance: guidance.nullable(),
                failure: z.string().nullable(),
                offset_pixels: z.number().nullable(),
                left_the_route: z.boolean(),
                /**
                 * The first fact that the guidance did not give, as the screen
                 * writes it, where the turn failed for it alone.
                 */
                missing_fact: z.string().nullable().default(null),
              }),
            ),
          }),
        ]),
      ),
    }),
  ),
});
