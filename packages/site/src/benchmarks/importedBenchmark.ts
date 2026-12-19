import type Benchmark from "./Benchmark.ts";
import benchmarkSchema from "./benchmarkSchema.ts";

/**
 * The benchmark that `pnpm import-benchmark` copied in, from the run that the
 * site shows, as the page reads it. None until a run is imported: the site then
 * has no benchmarks page, and links to none.
 */
const importedBenchmark: Benchmark | undefined = Object.values(
  import.meta.glob("./benchmark.json", { eager: true, import: "default" }),
).map((benchmarkJson) => benchmarkSchema.parse(benchmarkJson))[0];

export default importedBenchmark;
