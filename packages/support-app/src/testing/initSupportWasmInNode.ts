import { readFileSync } from "node:fs";
import { initSync } from "../generated/support-wasm/cyrano_support_wasm.js";

// The unit tests run in Node, which cannot fetch the bindings' module: it is
// read from the disk instead.
initSync({
  module: readFileSync(
    new URL(
      "../generated/support-wasm/cyrano_support_wasm_bg.wasm",
      import.meta.url,
    ),
  ),
});
