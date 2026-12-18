import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    // Each test synthesizes a whole CDK stack, and the first of a file also
    // loads the CDK library: some 7 seconds on GitHub's macOS runner while the
    // other packages' tests ran beside it, beyond Vitest's default of 5.
    testTimeout: 30_000,
  },
});
