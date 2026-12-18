---
name: subagent-review
description:
  Use when the user asks for a subagent-review, or when a plan calls for a
  review before returning.
---

# Subagent review

## Run it

- Start one fresh, read-only subagent with the model and effort the user named.
  Without them, use your own model at high effort.
- Give it the change and the project's documents: every `AGENTS.md` from the
  root to the files changed, `docs/ARCHITECTURE.md` and the ADRs in `docs/adr/`.
  Never give it your own conclusions or earlier reviews. Tell it to read
  untracked files too, and to edit nothing.
- If the user names a focus, such as terminology, make that the brief and tell
  the subagent to leave the rest.
- Give it the rules under "What to check", "What to report" and "Terminology".

## What to check

- **Correctness.** Anything that behaves wrongly at runtime, in the desktop app,
  the relay server, the support app, the infrastructure or the site.
- **Terminology:**
  - Each term is one that `docs/ARCHITECTURE.md` defines, with its meaning, or
    else the most precise one available, colliding with no term the project
    already uses. Search to check.
  - One concept has one term, and one term has one concept, across code,
    comments, tests, docs, and stored and deployed names.
  - A property is named for its role, a type for what it is.
  - A library's or a platform's own term stays for its own concept.
  - Weigh a rename by its reach: stored and public names matter most.
  - List the terms examined and kept, with the reason.
- **Placement.** Every file, folder, type and export sits at the right level of
  the hierarchy: as close to its users as their number allows. Judge by who uses
  it, not by what it resembles.
- **Omissions.** What the change should have touched and did not, especially
  where types cannot tell: docs, ADRs, scripts, workflows, the
  scripted requirement implementations, the fake server, every language,
  lists of names.
- **Tests.** Each test checks what its name says, and would fail if that
  behavior broke.
- **Guidelines.** The `AGENTS.md` files, the architecture document and the ADRs.

Following an existing pattern is not evidence of being right. Check that the
reason behind the pattern applies to the new code.

## What to report

- Keep a finding only if it happens in practice and its fix is worth the
  complexity it adds.
- For each finding: where, what is wrong, a realistic scenario, the fix and its
  size, and whether it was run or reasoned.
- No preferences that no written guideline backs. No padding.

## Act on the findings

- Evaluate each finding yourself before fixing it. Dismiss one that never
  happens in practice, or whose fix would contort the code for a trivial gain.
- Fix the findings that pass. Ask the developer before changing terminology.
- Apply an agreed rename everywhere at once.
- Run `mise run qa` again.
- Report every finding, fixed or dismissed, with the reason.
