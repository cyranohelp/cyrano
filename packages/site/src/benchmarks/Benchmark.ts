import type { z } from "astro/zod";
import type benchmarkSchema from "./benchmarkSchema.ts";

/** A run of the guidance model evals, as the benchmarks page shows it. */
type Benchmark = z.infer<typeof benchmarkSchema>;

export default Benchmark;
