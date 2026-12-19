/** The share of the cases played that passed: 0 when none was played. */
export default function passedShare(caseCounts: {
  passed_cases: number;
  played_cases: number;
}): number {
  return caseCounts.played_cases > 0
    ? caseCounts.passed_cases / caseCounts.played_cases
    : 0;
}
