#!/usr/bin/env bash
# The checks of the QA whose result is the same on every system: the Rust
# crates' formatting, the audits of the Rust crates' and the TypeScript
# packages' dependencies, the architecture checks, the check of the site's
# benchmark, and the TypeScript packages' `pnpm qa`: formatting, lint, type
# checks, tests and builds. scripts/qa.sh runs them, and CI, on Ubuntu alone.
# The audits need the network, to fetch the RustSec advisory database and the
# npm registry's advisories.
set -euo pipefail
cd "$(dirname "$0")/../.."

echo "== cargo fmt --check"
cargo fmt --all --check
echo "== cargo deny"
# Every crate of Cargo.lock against the RustSec advisories, and its licence and
# source against deny.toml's.
cargo deny check advisories licenses sources
echo "== pnpm audit"
# Every package of pnpm-lock.yaml, dev dependencies included, against the npm
# registry's advisories, but those that pnpm-workspace.yaml ignores, and says
# why.
pnpm audit
echo "== architecture checks"
scripts/check-architecture.sh
echo "== benchmark check"
# The site's build paints the imported benchmark's scene images, which it
# refuses once a case or a screenshot has changed since the benchmark's run:
# checked here, so that such a change fails its pull request, not the
# deployment.
if [[ -f packages/site/src/benchmarks/benchmark.json ]]; then
    cargo run --quiet --package cyrano-guidance-evals -- --check-benchmark packages/site/src/benchmarks/benchmark.json
fi
echo "== TypeScript packages: pnpm qa"
pnpm install --frozen-lockfile --silent
pnpm qa
