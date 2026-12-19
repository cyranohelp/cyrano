# Site

- Render no text as raw HTML (`set:html`): the content's fields are plain text,
  and its Markdown Astro renders itself.
- The scripts in `public/` hold no text of their own: they read what they show
  from the page.
- `public/assets/og/` comes from `assets/marketing/render.sh`; change the
  script, not the images.
- `src/benchmarks/benchmark.json` and `public/assets/benchmarks/` come from a
  run of the guidance model evals, through `mise run site:import-benchmark`;
  never edit them by hand. The benchmarks page exists only once a run is
  imported.
- The demos' clips come from scripts: their voices, in
  `public/assets/demo/voices/`, from `scripts/demoVoices/`, and their other
  sounds from `scripts/makeDemoSounds.ts`. When a text that a demo says changes,
  in any language, make its clips again with `--clips`. The voices cost money:
  the QA never makes them.
- In the privacy policy's Markdown, mark what the developer has still to confirm
  with a `TO CONFIRM` HTML comment, which the build drops. In `.astro`
  templates, write comments in JavaScript (`{/* */}`): HTML comments reach the
  pages.
