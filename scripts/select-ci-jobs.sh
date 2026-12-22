#!/usr/bin/env bash
# Usage: scripts/select-ci-jobs.sh [<range of commits>]
#
# Which of the jobs of .github/workflows/_qa.yml that not every change needs
# must run for the changes of the range, as `git diff` takes it, or, without
# one, all of them. It prints the outputs of the workflow's job select-jobs:
#
# - install_tests, true or false: the install tests of the .deb, of the macOS app
#   and of the setup program for Windows, and the build of a pull request's
#   setup program;
# - macos_and_windows_checks, true or false: the system-dependent checks on
#   macOS and on Windows, which Ubuntu always runs;
# - gnome_shell_ubuntu_releases, a JSON array: the Ubuntu releases on whose
#   GNOME Shell the tests that need it run, or none of them.
#
# A job is skipped only when nothing that it checks can have changed: a path
# that the lists below do not know counts as a change wherever it can.
set -euo pipefail
cd "$(dirname "$0")/.."

source scripts/gnome-shell-tests/packages.sh
source scripts/gnome-shell-tests/ubuntu-releases.sh
all_ubuntu_releases=$(printf '%s\n' "${ubuntu_releases[@]}" | jq --raw-input . | jq --slurp --compact-output .)

if [[ $# -eq 0 ]]; then
    echo "install_tests=true"
    echo "macos_and_windows_checks=true"
    echo "gnome_shell_ubuntu_releases=$all_ubuntu_releases"
    exit 0
fi
changed_range=$1

# Prints the output given with its first value if a path that the pathspecs
# match changed, else with its second, and the changed paths on standard error.
# Without renames, whose old path git would not list. Called outside any
# condition, in which bash would ignore a failure of git, and skip the job.
select_job() {
    local output=$1 value_if_changed=$2 value_if_unchanged=$3
    shift 3
    local changed_paths
    changed_paths=$(git diff --no-renames --name-only "$changed_range" -- "$@")
    if [[ -n "$changed_paths" ]]; then
        printf '== %s, for the changes of:\n%s\n' "$output" "$changed_paths" >&2
        echo "$output=$value_if_changed"
    else
        echo "== $output: nothing changed" >&2
        echo "$output=$value_if_unchanged"
    fi
}

# The evals, the relay server, the support app's bindings, and the tests
# against GNOME Shell with what they share, are not the desktop app's: the smoke
# test runs none. The harness of those tests, in scripts/gnome-shell-tests/, is
# not listed either.
install_tests_paths=(
    crates ':(exclude)crates/guidance-evals' ':(exclude)crates/transcription-evals'
    ':(exclude)crates/relay-server' ':(exclude)crates/lambda-relay-server'
    ':(exclude)crates/support-wasm' ':(exclude)crates/gnome-shell-testing'
    ':(exclude,glob)crates/**/tests/on_gnome_shell.rs' assets packaging
    Cargo.toml Cargo.lock rust-toolchain.toml .cargo scripts/deb-tests.sh scripts/macos-app-tests.sh
    scripts/windows-app-tests.sh scripts/windows-app-tests scripts/smoke-test-ai-support-session.sh
    scripts/fetch-libwebrtc.sh scripts/libwebrtc-pin.sh scripts/fetch-sparkle.sh scripts/sparkle-pin.sh
    .github/workflows/_qa.yml scripts/select-ci-jobs.sh
)
select_job install_tests true false "${install_tests_paths[@]}"

# Everything but what no Rust crate reads: the TypeScript packages, with the
# lockfile of their dependencies, and the documents.
select_job macos_and_windows_checks true false . ':(exclude)packages' ':(exclude)pnpm-lock.yaml' ':(exclude)docs' ':(exclude,glob)*.md'

# The packages with tests that need GNOME Shell, and every workspace crate that
# they depend on, dev-dependencies included, as their manifests say; the assets,
# which the crates embed; and what builds and runs the tests.
gnome_shell_test_crates=$(cargo metadata --format-version 1 --no-deps |
    jq --raw-output --arg repository "$PWD/" '
        (.packages | map({key: .name, value: .}) | from_entries) as $crates
        | def with_dependencies: . as $names
            | ($names + [$names[] | $crates[.].dependencies[].name | select($crates[.])] | unique)
            | if . == $names then . else with_dependencies end;
        $ARGS.positional | unique | with_dependencies[]
        | $crates[.].manifest_path | ltrimstr($repository) | rtrimstr("/Cargo.toml")
    ' --args "${gnome_shell_test_packages[@]}")
gnome_shell_tests_paths=(
    $gnome_shell_test_crates assets Cargo.toml Cargo.lock rust-toolchain.toml .cargo
    packaging/linux/install-build-dependencies.sh packaging/linux/install-gnome-shell-extension.sh
    scripts/gnome-shell-tests.sh scripts/gnome-shell-tests scripts/fetch-libwebrtc.sh scripts/libwebrtc-pin.sh
    .github/workflows/_qa.yml scripts/select-ci-jobs.sh
)
select_job gnome_shell_ubuntu_releases "$all_ubuntu_releases" "[]" "${gnome_shell_tests_paths[@]}"
