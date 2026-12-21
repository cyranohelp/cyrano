// Imports a run of the guidance model evals into the site: its
// `benchmark.json`, which the benchmarks page shows, as the run wrote it, in
// place of the run imported before. `makeBenchmarkAssets.ts` makes the
// page's images from it when the site builds. Writes too what the desktop
// app's menu of guidance models shows of it, into the settings window's
// crate, which embeds it: `modelMenuBenchmark.test.ts` fails while the two
// disagree.
//
// Run as `pnpm --filter @cyrano/site import-benchmark <run directory>`, with
// the directory that the run wrote under `crates/guidance-evals/results/`.
import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import benchmarkSchema from "../src/benchmarks/benchmarkSchema.ts";
import modelMenuBenchmark from "../src/benchmarks/modelMenuBenchmark.ts";

const siteDirectory = path.join(import.meta.dirname, "..");
const runDirectory = process.argv[2];
if (!runDirectory) {
  throw new Error("Give the directory of the run to import.");
}
const benchmarkText = await readFile(
  path.join(runDirectory, "benchmark.json"),
  "utf8",
);
// Parsed here too, so that a run the page cannot show is refused at once.
// The file is kept whole: the scene images need every field of each answer's
// guidance, which the page's schema leaves out.
const benchmark = benchmarkSchema.parse(JSON.parse(benchmarkText));
await writeFile(
  path.join(siteDirectory, "src/benchmarks/benchmark.json"),
  benchmarkText,
);
await writeFile(
  path.join(
    siteDirectory,
    "../../crates/settings/src/provider_options/guidance_model/model_menu_benchmark.json",
  ),
  `${JSON.stringify(modelMenuBenchmark(benchmark), null, 2)}\n`,
);
console.log(`Imported ${benchmark.cases.length} cases.`);
