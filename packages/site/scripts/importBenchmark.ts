// Imports a run of the guidance model evals into the site: its
// `benchmark.json`, which the benchmarks page shows, the screenshots of its
// cases, and the images of what the desktop app shows for each answer and
// each screen's expected answer, which
// the run wrote with `--overlays`, made lossless WebP, a sixth of their PNG's
// size. It replaces the run imported before, images included.
//
// Run as `pnpm --filter @cyrano/site import-benchmark <run directory>`, with
// the directory that the run wrote under `crates/guidance-evals/results/`.
import { copyFile, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import sharp from "sharp";
import benchmarkSchema from "../src/benchmarks/benchmarkSchema.ts";
import overlayName from "../src/benchmarks/overlayName.ts";

const siteDirectory = path.join(import.meta.dirname, "..");
const screenshotsDirectory = path.join(
  siteDirectory,
  "../../crates/guidance-evals/screenshots",
);
const runDirectory = process.argv[2];
if (!runDirectory) {
  throw new Error("Give the directory of the run to import.");
}
// Parsed here too, so that a run the page cannot show is refused at once.
const benchmark = benchmarkSchema.parse(
  JSON.parse(await readFile(path.join(runDirectory, "benchmark.json"), "utf8")),
);
// The answers' images, by the run's names, before the screenshots' names
// change below.
const overlays = benchmark.cases.flatMap((benchmarkCase, caseIndex) =>
  benchmarkCase.turns.flatMap((_, turnIndex) => [
    {
      source: path.join(
        runDirectory,
        "overlays",
        benchmarkCase.eval,
        benchmarkCase.name,
        `${turnIndex + 1}-expected.png`,
      ),
      name: overlayName(caseIndex, turnIndex, "expected"),
    },
    ...benchmark.models.flatMap((model, modelIndex) => {
      const caseResult = benchmarkCase.results.find(
        (result) => result.model === model.model,
      );
      const guidance = caseResult?.played
        ? caseResult.turns[turnIndex]?.guidance
        : null;
      return guidance
        ? [
            {
              source: path.join(
                runDirectory,
                "overlays",
                benchmarkCase.eval,
                benchmarkCase.name,
                `${turnIndex + 1}-${model.model}.png`,
              ),
              name: overlayName(caseIndex, turnIndex, modelIndex),
            },
          ]
        : [];
    }),
  ]),
);
// Each screenshot goes by a name of its own on the site, `screen-<n>`:
// content blockers hide images whose path names what the screenshot shows,
// such as a cookie banner or an ad.
const screenshots = [
  ...new Set(
    benchmark.cases.flatMap((benchmarkCase) =>
      benchmarkCase.turns.map((caseTurn) => caseTurn.screenshot),
    ),
  ),
];
const siteScreenshotName = (screenshot: string) =>
  `screen-${screenshots.indexOf(screenshot) + 1}`;
for (const benchmarkCase of benchmark.cases) {
  for (const caseTurn of benchmarkCase.turns) {
    caseTurn.screenshot = siteScreenshotName(caseTurn.screenshot);
  }
}
await writeFile(
  path.join(siteDirectory, "src/benchmarks/benchmark.json"),
  `${JSON.stringify(benchmark, null, 2)}\n`,
);
const publicScreenshotsDirectory = path.join(
  siteDirectory,
  "public/assets/benchmarks/screenshots",
);
await rm(publicScreenshotsDirectory, { recursive: true, force: true });
await mkdir(publicScreenshotsDirectory, { recursive: true });
for (const screenshot of screenshots) {
  await copyFile(
    path.join(screenshotsDirectory, `${screenshot}.jpg`),
    path.join(
      publicScreenshotsDirectory,
      `${siteScreenshotName(screenshot)}.jpg`,
    ),
  );
}
const publicOverlaysDirectory = path.join(
  siteDirectory,
  "public/assets/benchmarks/overlays",
);
await rm(publicOverlaysDirectory, { recursive: true, force: true });
await mkdir(publicOverlaysDirectory, { recursive: true });
for (const overlay of overlays) {
  await sharp(overlay.source)
    .webp({ lossless: true, effort: 6 })
    .toFile(path.join(publicOverlaysDirectory, `${overlay.name}.webp`))
    .catch((error: unknown) => {
      throw new Error(
        `Cannot convert ${overlay.source}: write the run's overlays with \`mise run guidance-evals -- --overlays-of <run directory>\`.`,
        { cause: error },
      );
    });
}
console.log(
  `Imported ${benchmark.cases.length} cases, ${screenshots.length} screenshots and ${overlays.length} answers' images.`,
);
