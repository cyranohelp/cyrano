Read and follow every `AGENTS.md` from the repository root to the directory you
edit. More specific instructions take precedence within their scope.

These files hold only instructions for writing code and doing other technical
work, and only those that an agent would not follow by default: what cannot be
inferred from the code or the tooling, and what departs from common practice.
Keep out product decisions, how a feature looks and behaves, and descriptions of
existing structure: they belong in code comments, `docs/ARCHITECTURE.md` or an
ADR. Omit examples.

# Commands

- `mise run qa` runs every check, Markdown formatting included, and takes
  minutes. Run it once, before you report a change as done. While the developer
  iterates with you on a change, run only the tests of what you changed between
  rounds.
- CI checks every commit on Ubuntu only. The checks of macOS run only when the
  developer starts the workflow `Manual macOS tests`: macOS minutes are the
  developer's to spend. Never start it, and never make a push, a pull request, a
  label or a tag run a check on macOS. Say so when a change would deserve the
  checks of macOS, and leave the decision to the developer.
- Repository-level commands are mise tasks; pnpm scripts run the TypeScript
  packages' own commands.

# General principles and conventions

- Name variables after the full type or returned value they represent. Do not
  shorten names in ways that obscure what the variable holds or produces.

- Add defensive checks only when strongly justified by a concrete reason. Always
  explain that reason in a comment beside the check.

- Validate data once, where it crosses one of the untrusted boundaries that
  `docs/ARCHITECTURE.md` lists. Parse it there into a type that carries the
  guarantee. Code past the boundary trusts the type and never validates the same
  thing again.

- Define distinct types independently, accepting minor duplication. Share a
  definition only when the copies share their meaning and their reasons to
  change; structural similarity alone is incidental.

- Code that handles every variant of one of our enums matches on it
  exhaustively, with no wildcard arm. A new variant then fails compilation until
  every match handles it. Clippy's `wildcard_enum_match_arm` checks it; a match
  on another crate's enum may keep a catch-all, under an `#[expect]` that says
  why.

- A source file holds one public item and is named after it. A crate's `lib.rs`
  only declares modules and re-exports the crate's public items. In Rust the
  public item is the `pub` one: constants, and `pub(crate)` helpers beside it,
  do not count, and a file of constants only names none. A file without a `pub`
  item but with one `pub(crate)` item is named after that one. In TypeScript the
  item is the file's default export, and a package's `src/index.ts` only
  re-exports by name.

- A source file has at most 250 lines, not counting its `#[cfg(test)]` module
  or, in TypeScript, its test files. A folder has at most 20 source files.
  Stylesheets have no line limit: their rules apply in the order they are
  written, and splitting one by length would scatter a component's rules. Astro
  components keep the limit, though no tool checks it.

- In TypeScript, avoid the `readonly` modifier unless an external API requires
  it.

- Put every file, type and function as close to its users as their number
  allows. Judge by who uses it, not by what it resembles.

- Write everything the user or a helper sees or hears in every supported
  language. Code, comments and documents are English. Fixed user-visible text
  lives in one module of the crate that shows or speaks it, never inline in
  logic. A label that one crate shows and another speaks lives in a module of
  its own in the crate that speaks it, so that both say the same word.

- `docs/ARCHITECTURE.md` maps the components and the boundaries between them,
  and defines the project's terms. Keep out of it how a feature looks and
  behaves for the user, and the implementation details of one feature: they
  belong in the code and its comments.

- The developer designs the look of every phase in a design canvas outside the
  repository, which the code's comments call the canvas. Match the existing
  look, and ask the developer before departing from it.

# Terminology

- Use the terms that `docs/ARCHITECTURE.md` defines, with those meanings, in
  code, comments, tests and documents.
- One concept has one term, and one term has one concept. Before you introduce a
  term, search for the one the project already uses.
- Pick the most precise term available. Name a field for its role and a type for
  what it is.
- Use a library's or a platform's own term for its own concept.
- Ask the developer before you rename a term. Apply an agreed rename everywhere
  at once.

# ADRs

`docs/adr/` records the fundamental decisions of the project, one per file. Each
file name states its decision.

## Using ADRs

- Before you design a change, read the summary of every ADR whose title touches
  the area you change. Read its `Details for agents` section only when the
  summary bears on your change.
- An ADR is a decision taken at a point in time, with the information available
  then. New information can change it. Follow it by default, but never contort a
  design to comply with it.
- Stop and ask the developer before you continue when any of these is true:
  - The task cannot be done as requested without contradicting an ADR.
  - Complying with an ADR needs code that exists only to comply, such as a
    workaround, an adapter, an extra indirection, or duplicated logic.
  - Complying with an ADR gives a clearly worse design for the task than an
    option the ADR rules out.
  - The existing code already contradicts an ADR.

  Say which ADR it is, what it decides, what that makes difficult, and the
  options, including revising the ADR. Do not work around the ADR, and do not
  deviate from it silently.

## Recording ADRs

- Suggest an ADR only for a decision that meets all of these criteria. Never
  write one without the developer's agreement.
  - It is fundamental: it shapes the architecture of Cyrano. UX details and the
    implementation details of one feature do not qualify.
  - It could have gone very differently, in a way that would strongly change the
    architecture, and it was reached after extensive discussion with the
    developer.
  - It is costly to reverse.
  - An agent that reads only the code could plausibly undo it, or propose the
    rejected alternative again.
- Record a smaller decision in a code comment beside the code it shapes, and in
  the nearest `AGENTS.md` only if it is an instruction for writing code.
- When a change alters a decision that an ADR records, update that ADR in the
  same change.

# Testing guidelines

- In TypeScript, always use Vitest, never Node's built-in test runner
  (`node:test`).
- Do not write browser end-to-end tests. Test components with Vitest browser
  mode (`*.browser.test.tsx`), in Chromium through Playwright, and never stub
  browser APIs in place of a browser. Install the browser once with
  `pnpm --filter @cyrano/support-app exec playwright install chromium`.
- Name each test as a plain-English sentence: in snake case in Rust, with spaces
  in TypeScript, which Vitest prints. Name the action and the expected result;
  avoid cryptic shorthand and abstract descriptions of implementation rules.
- Keep test fixtures to a minimum. Define test data inside each test. Never
  share test data between tests through constants, fixtures, or builders with
  predefined data, even when they return fresh values. Only generic utilities
  that do not supply test data may be shared.
- Divide every test into comment-labeled sections separated by a blank line.
- Use `Setup mocks` only when mocking something, and `Setup SUT` only when
  initializing or setting up the system under test or other non-mock
  prerequisites.
- Put the behavior being tested and its specific input data and supporting
  values in `Exercise`. Setup can generally serve tests of different behaviors;
  exercise code is specific to the behavior that test covers. Utility tests may
  omit `Setup SUT` when no setup is needed.
- Put all assertions in `Verify`. Combine exercise and verification into
  `Exercise and verify` only when they are essentially a one-liner.
- Test exactly one behavior per test, with a single exercise section followed by
  a single verify section. Never append another exercise and verification to an
  existing test, even when a separate test would repeat its setup line by line.
  Duplicate the setup instead: duplicated tests are far better than entangled
  ones where changing one check affects others.
- Parameterize a test only to run the same behavior against different input
  data, where every case shares one description, setup, exercise, and
  verification and differs only in values. If the body branches on the
  parameter, or the cases would deserve different names, write separate tests.
- `#[ignore]` marks a test that needs a display, and nothing else. Gate each
  such test file to the one system whose display it tests. A test that needs
  GNOME Shell on Wayland goes in its package's `tests/on_gnome_shell.rs`, and
  the package in `scripts/gnome-shell-tests/packages.sh`.
- Test `AiSupportSession` as a black box: send it commands and read the states
  it publishes, with scripted requirement implementations. Never inspect or
  modify its internals. Time comes from the `Clock` requirement, so no test
  sleeps.
