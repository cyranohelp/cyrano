# Support app

- The support protocol is the WebAssembly bindings' in `src/generated/`, which
  `pnpm sync` builds and git ignores. Never write protocol logic or cryptography
  in TypeScript: when the bindings lack something, extend `crates/support-wasm`.
- The deployment serves the app under a strict content security policy
  (`packages/infra/src/constructs/SupportApp.ts`): no inline scripts or styles,
  no workers, and the relay server as the only other origin. Code that needs
  more changes that policy in the same change.
- The favicon and the icons of `public/` come from
  `scripts/render-support-app-icons.sh`; change the script, not the images.
