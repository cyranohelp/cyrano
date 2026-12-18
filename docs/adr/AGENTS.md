# Format

Every ADR has this structure and no other sections:

```markdown
# <Number>. <Title that states the decision>

Decided: <date>

<Summary>

## Details for agents

<Details>
```

- The summary is for the developer. Its first paragraph says what is decided and
  why it matters. After that it names the main alternative that was rejected,
  with the reason, and the new information that would reopen the decision
  (`Revisit if`). Write it in plain English, without code identifiers unless the
  decision is about them. Keep it under 120 words.
- The details are for agents. They hold what an agent needs to apply the
  decision and cannot get from the summary: exact rules, boundaries, the code
  involved, other rejected alternatives, and known costs. Do not repeat the
  summary, and do not retell how the decision evolved. Keep them under 400
  words.
- When the decision is taken but the code does not implement it yet, add the
  line `Not implemented yet.` below the date.

# Maintenance

- Every ADR in this directory is in force and states only the current decision.
  ADRs have no status.
- Edit ADRs in place. Never add an ADR that amends or supersedes another one.
- When a decision is replaced by a different one, rewrite its ADR, rename the
  file to match the new title, and add this line below the date:
  `Revised: <date>. This ADR replaced an earlier decision. See the git history of this file.`
  Do not add the line for edits that leave the decision unchanged. The git
  history starts when the repository was made public: a `Revised` line of an
  earlier revision says instead that the earlier decision is not kept. Replace
  that line with the line above when the ADR is revised again. Rename the file
  in a commit of its own, before the rewrite. In one commit, git sees a deleted
  file and a new one, and the history of the file loses the earlier decision.
- When a decision is dropped and nothing replaces it, delete its ADR.
- Keep the number of an ADR for its whole life, and never reuse the number of a
  deleted one.
- When you rename or delete an ADR, update every reference to it in the
  repository.
