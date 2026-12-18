import initSupportWasm from "../generated/support-wasm/cyrano_support_wasm.js";

// As the app's start does, before anything uses the bindings.
await initSupportWasm();
