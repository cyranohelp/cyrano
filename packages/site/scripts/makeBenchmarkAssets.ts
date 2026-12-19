// Makes the benchmarks page's images, which the repository does not keep,
// from the imported `benchmark.json`: its screenshots, copied from the
// guidance model evals' own, and its scene images, made lossless WebP, a
// sixth of their PNG's size, from those that the evals painted into the
// directory given. `mise run site:benchmark-assets` paints them and runs
// this; `mise run site:build` runs that first.
//
// Run as `pnpm --filter @cyrano/site benchmark-assets <scene images directory>`.
import { copyFile, mkdir, readFile, rm } from "node:fs/promises";
import path from "node:path";
import sharp from "sharp";
import benchmarkSchema from "../src/benchmarks/benchmarkSchema.ts";
import sceneImageName from "../src/benchmarks/sceneImageName.ts";
import screenshotName from "../src/benchmarks/screenshotName.ts";

const siteDirectory = path.join(import.meta.dirname, "..");
const evalsScreenshotsDirectory = path.join(
  siteDirectory,
  "../../crates/guidance-evals/screenshots",
);
const sceneImagesDirectory = process.argv[2];
if (!sceneImagesDirectory) {
  throw new Error("Give the directory of the benchmark's scene images.");
}
const assetsDirectory = path.join(siteDirectory, "public/assets/benchmarks");
await rm(assetsDirectory, { recursive: true, force: true });
const benchmarkText = await readFile(
  path.join(siteDirectory, "src/benchmarks/benchmark.json"),
  "utf8",
).catch((error: unknown) => {
  // Without an imported run the site has no benchmarks page, and no images
  // to make for it.
  if (error instanceof Error && "code" in error && error.code === "ENOENT") {
    return null;
  }
  throw error;
});
if (benchmarkText === null) {
  console.log("No benchmark is imported: no images to make.");
  process.exit(0);
}
const benchmark = benchmarkSchema.parse(JSON.parse(benchmarkText));
await mkdir(path.join(assetsDirectory, "screenshots"), { recursive: true });
await mkdir(path.join(assetsDirectory, "scene-images"), { recursive: true });

const screenshots = new Set(
  benchmark.cases.flatMap((benchmarkCase) =>
    benchmarkCase.turns.map((caseTurn) => caseTurn.screenshot),
  ),
);
for (const screenshot of screenshots) {
  await copyFile(
    path.join(evalsScreenshotsDirectory, `${screenshot}.jpg`),
    path.join(
      assetsDirectory,
      "screenshots",
      `${screenshotName(benchmark, screenshot)}.jpg`,
    ),
  );
}

const sceneImages = benchmark.cases.flatMap((benchmarkCase, caseIndex) =>
  benchmarkCase.turns.flatMap((_, turnIndex) => {
    const caseDirectory = path.join(
      sceneImagesDirectory,
      benchmarkCase.eval,
      benchmarkCase.name,
    );
    return [
      {
        source: path.join(caseDirectory, `${turnIndex + 1}-expected.png`),
        name: sceneImageName(caseIndex, turnIndex, "expected"),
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
                  caseDirectory,
                  `${turnIndex + 1}-${model.model}.png`,
                ),
                name: sceneImageName(caseIndex, turnIndex, modelIndex),
              },
            ]
          : [];
      }),
    ];
  }),
);
for (const sceneImage of sceneImages) {
  await sharp(sceneImage.source)
    .webp({ lossless: true, effort: 6 })
    .toFile(
      path.join(assetsDirectory, "scene-images", `${sceneImage.name}.webp`),
    );
}
console.log(
  `Made ${screenshots.size} screenshots and ${sceneImages.length} scene images.`,
);
