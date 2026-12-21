# Site

- Render no text as raw HTML (`set:html`): the content's fields are plain text,
  and its Markdown Astro renders itself.
- The scripts in `public/` hold no text of their own: they read what they show
  from the page.
- `public/assets/og/` comes from `assets/marketing/render.sh`; change the
  script, not the images.
- `src/benchmarks/benchmark.json` is a run of the guidance model evals, as the
  run wrote it, which `mise run site:import-benchmark` copies in, writing too
  what the settings window's menu of guidance models shows of it, in
  `crates/settings`; never edit either by hand. The benchmarks page exists only
  once a run is imported. Its images, in `public/assets/benchmarks/`, are not
  kept: `mise run site:benchmark-assets` makes them, and `mise run site:build`
  runs it first.
- The demos' clips come from scripts: their voices, in
  `public/assets/demo/voices/`, from `scripts/demoVoices/`, and their other
  sounds from `scripts/makeDemoSounds.ts`. When a text that a demo says changes,
  in any language, make its clips again with `--clips`. The voices cost money:
  the QA never makes them.
- In the privacy policy's Markdown, mark what the developer has still to confirm
  with a `TO CONFIRM` HTML comment, which the build drops. In `.astro`
  templates, write comments in JavaScript (`{/* */}`): HTML comments reach the
  pages.
