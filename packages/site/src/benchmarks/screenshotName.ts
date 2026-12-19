import type Benchmark from "./Benchmark.ts";

/**
 * The file name, without its extension, of the benchmark's screenshot
 * `screenshot` on the site: `screen-<n>`, by the order in which its cases first
 * show it, as content blockers hide images whose path names what they show,
 * such as a cookie banner or an ad.
 */
export default function screenshotName(
  benchmark: Benchmark,
  screenshot: string,
): string {
  const screenshots = [
    ...new Set(
      benchmark.cases.flatMap((benchmarkCase) =>
        benchmarkCase.turns.map((caseTurn) => caseTurn.screenshot),
      ),
    ),
  ];
  return `screen-${screenshots.indexOf(screenshot) + 1}`;
}
