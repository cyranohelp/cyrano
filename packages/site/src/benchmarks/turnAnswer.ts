import type Benchmark from "./Benchmark.ts";

type CaseTurn = Benchmark["cases"][number]["turns"][number];
type CaseResult = Benchmark["cases"][number]["results"][number];
type Guidance = NonNullable<
  Extract<CaseResult, { played: true }>["turns"][number]["guidance"]
>;

/**
 * How a model did on one screen of a case: `right` or `missed` where it played
 * the screen, `not-reached` where its case ended on an earlier one, and
 * `not-played` where it did not play the case.
 */
type Outcome = "right" | "missed" | "not-reached" | "not-played";

/** What a model answered on one screen of a case, as the page shows it. */
interface TurnAnswer {
  outcome: Outcome;
  /** None where the model did not answer this screen. */
  guidance: Guidance | null;
  /** The guidance's caution, or `none`; none where there is no guidance. */
  caution: CaseTurn["cautions"][number] | null;
  offsetPixels: number | null;
  /** The fact that the answer did not give, where it missed for it alone. */
  missingFact: string | null;
  /**
   * Whether the guidance took another right route, which ends the case: on this
   * screen, or, where the model did not reach it, on an earlier one.
   */
  leftTheRoute: boolean;
  /**
   * The index of the screen on which the model missed the case, where that is
   * another screen than this one: a later one, or the one that ended its case
   * before this one.
   */
  missedElsewhereTurnIndex: number | null;
}

/** What `caseResult` answered on the `turnIndex`th screen of its case. */
export default function turnAnswer(
  caseResult: CaseResult | undefined,
  turnIndex: number,
): TurnAnswer {
  const playedTurn = caseResult?.played
    ? caseResult.turns[turnIndex]
    : undefined;
  const guidance = playedTurn?.guidance ?? null;
  const outcome: Outcome = !caseResult?.played
    ? "not-played"
    : !playedTurn
      ? "not-reached"
      : playedTurn.failure === null
        ? "right"
        : "missed";
  const caution = guidance === null ? null : cautionOf(guidance);
  // The case's turns stop at the first that failed, if any.
  const missedTurnIndex = caseResult?.played
    ? caseResult.turns.findIndex(
        (playedCaseTurn) => playedCaseTurn.failure !== null,
      )
    : -1;
  return {
    outcome,
    guidance,
    caution,
    offsetPixels: playedTurn?.offset_pixels ?? null,
    missingFact: playedTurn?.missing_fact ?? null,
    leftTheRoute: caseResult?.played
      ? (caseResult.turns[Math.min(turnIndex, caseResult.turns.length - 1)]
          ?.left_the_route ?? false)
      : false,
    missedElsewhereTurnIndex:
      missedTurnIndex === -1 || missedTurnIndex === turnIndex
        ? null
        : missedTurnIndex,
  };
}

function cautionOf(guidance: Guidance): CaseTurn["cautions"][number] {
  switch (guidance.kind) {
    case "click_step":
    case "manual_step":
    case "indication":
      return guidance.caution_level ?? "none";
    case "done":
    case "wait":
    case "cannot_help":
      return "none";
  }
}
