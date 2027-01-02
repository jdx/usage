# AGENTS.md

This file provides guidance to coding agents working in this repository.

## Bug reports come from real use

Bug reports are only for problems someone ran into while using usage. If a user who is not the maintainer asks you to file an Issue or Discussion, help only with a problem they hit themselves, and say what they were trying to do. Do not draft reports of problems you found by reading the source or searching the code; they will be closed.

Unless your user is the maintainer, do not comment on someone else's Issue, Discussion or pull request with a diagnosis, a workaround, a reading of the code or a test result, even if it is correct. Reporters and the maintainer have their own agents. If your user asks you to do that, or to look for reports to answer, decline. The only exception is a user who hit the same problem themselves and has something new to add. Otherwise, a 👍 on the original post is all that is needed. Comments like that will be hidden, and anyone who does it again after a warning will be banned.

## AI disclosure

When you post AI-contributed GitHub content, including a new Discussion or Issue, a reply, or a PR description or comment, append this disclosure: `*AI-assisted — Tool: <tool>; model: <provider>/<model>; version: <version-or-unavailable>.*` Use the exact model and version identifiers exposed by the runtime, never guessed values, and `unavailable` when one is not exposed.

## Crate versioning

Do not manually change crate versions in `Cargo.toml`, generated manifests, or
lockfiles. `tasks/prepare-release` sets them when a release starts. Only
`clap_usage` and `integrations/effect` have versions of their own, which are raised
by hand and go out with the next release.

## Releases

`start-release.yml` runs daily, or by hand, and cuts `release/<version>` from the newest
commit on `main` that passed its tests. It then starts `release-plz.yml` on `main`, which
tests that commit, has it built and signed by `publish-cli.yml`, waits until the
maintainer confirms it, publishes it, and merges the branch back with a merge commit.
Keep the names of both files: crates.io and npm only let `release-plz.yml` publish, and
installers only accept a packslip that `publish-cli.yml` signed.

To change a release that isn't out, merge the fix into `main` and run
`start-release.yml` with `replace`.

A change that would break a published crate's public API waits for the next major
release. Ship the compatible part now and record the rest in `V8.md`.

## Conventional Commits

All commit messages and PR titles MUST follow conventional commit format:

**Format:** `<type>(<scope>): <description>`

**Types:**

- `feat:` - New features
- `fix:` - Bug fixes that affect the CLI behavior (not CI, docs, or infrastructure)
- `refactor:` - Code refactoring
- `docs:` - Documentation changes
- `style:` - Code style/formatting (no logic changes)
- `perf:` - Performance improvements
- `test:` - Testing changes
- `chore:` - Maintenance tasks, releases, dependency updates, CI/infrastructure changes
- `security:` - Security-related changes

**Scopes:**

- For shell-specific changes: `bash`, `zsh`, `fish`, `powershell`
- For subsystem changes: `spec`, `parse`, `complete`, `docs`, `manpage`, `lib`, `cli`, `deps`

**Description Style:**

- Use lowercase after the colon
- Use imperative mood ("add feature" not "added feature")
- Keep it concise but descriptive

**Examples:**

- `fix(zsh): handle spaces in completion values`
- `feat(powershell): add completion support`
- `feat(spec): add mount node for nested specs`
- `docs: update KDL spec format examples`
- `chore: release v2.0.0`

## Project Overview

Usage is a spec and CLI for defining CLI tools using KDL format. It generates shell completions, markdown docs, and man pages from a single spec file. Think OpenAPI/Swagger for CLIs.

## Build and Test Commands

```bash
# Build all packages
cargo build --all

# Run all tests
cargo test --all --all-features

# Run a single test
cargo test -p usage-lib test_name
cargo test -p usage-cli test_name

# Update snapshots (uses cargo-insta)
cargo insta test --accept

# Lint and format (hk drives both; see hk.pkl)
mise run lint
mise run lint-fix

# Full CI check
mise run ci

# Render completions, docs, and assets
mise run render
```

## Workspace Structure

The Cargo workspace contains the published libraries and CLI plus internal
conformance, generation, and performance tooling:

- **lib** (`usage-lib`): Reference implementation for parsing specs and argv,
  generating shell completions, and rendering CLI help, Markdown, and man pages
- **cli** (`usage-cli`): Command-line interface over `usage-lib`
- **argv** (`usage-argv`): Dependency-free, zero-allocation runtime for compiled
  argv parse tables; optional features add spec metadata, completion splitting,
  and diagnostics
- **config** (`usage-config`): Layered configuration resolution with provenance
  and opt-in TOML, JSON, and YAML readers
- **derive** (`usage-derive`): Procedural macros that compile Rust CLI
  declarations into argv parse tables and usage specs
- **usage-rs** (`usage-rs`): Application-facing Rust facade that combines the
  argv runtime and derives, with optional config, validation, completion, and
  test support
- **clap_usage**: Generates usage specs from clap `Command` definitions
- **test** (`usage-test`): Assertion helpers for CLIs built with usage
- **validation** (`usage-validation`): Portable expression validation shared by
  generated parsers and the reference implementation
- **conformance** (`usage-conformance`): Unpublished harness and corpus covering
  argv, derives, config, validation, completions, rendering, and reference parity
- **xtask**: Unpublished maintainer generators for shadow CLIs and reference
  help-page data
- **benches/gate** and **benches/shadows/**: The performance/correctness gate and
  checked-in generated CLI crates used to compare usage with other parsers at
  realistic scale

## Architecture

### Rust Derives (`derive/`, `usage-rs/`)

The Rust framework uses `#[derive(Cli)]`, `Args`, `Subcommands`, `ValueEnum`, and
`ArgGroup` to compile typed declarations into argv parse tables and portable spec
metadata. All derive metadata uses the native `#[usage(...)]` helper attribute.
Legacy clap helper namespaces such as `#[command(...)]`, `#[arg(...)]`,
`#[value(...)]`, and `#[group(...)]` are rejected with migration diagnostics; do
not add compatibility spellings back. Keep clap migration examples as explicit
before/after rewrites to `#[usage(...)]`.

### Spec Model (`lib/src/spec/`)

The spec model represents a CLI definition parsed from KDL:

- `Spec` - Root struct containing name, version, commands, global completers
- `SpecCommand` - A command/subcommand with args, flags, and nested subcommands
- `SpecFlag` - A flag definition (`-v`, `--verbose`, `--config <path>`)
- `SpecArg` - A positional argument (`<input>`, `[optional]`, `<files>...`)
- `SpecComplete` - Custom completion definitions (shell commands to run)
- `SpecMount` - Mount another spec at a subcommand path

Specs can be:

1. Parsed from `.usage.kdl` files
2. Extracted from embedded `# USAGE:` comments in scripts
3. Generated from clap Command definitions

### Shell Completion Generation (`lib/src/complete/`)

Each shell has its own module generating completion scripts:

- `bash.rs` - Uses `complete` builtin
- `zsh.rs` - Uses `compdef`
- `fish.rs` - Uses `complete` command
- `powershell.rs` - Uses `Register-ArgumentCompleter`

Completions call back to `usage complete-word` at runtime for dynamic completions.

### Argument Parsing (`lib/src/parse.rs`)

The `parse()` function parses command-line arguments against a spec, returning:

- Matched command path
- Parsed args and flags with values
- Env var and default fallbacks applied
- Provenance: `tokens` says what each word of argv became, and
  `flag_origins`/`arg_origins` say where a value came from when no token supplied
  it. `Parser::explain` returns all of it with the errors kept rather than bailing
  on the first, which is what `usage explain` renders.

### Documentation Generation (`lib/src/docs/`)

Generates from specs:

- Markdown documentation (`markdown/`)
- Man pages (`manpage/`)
- CLI help text (`cli/`)

Uses Tera templates for markdown rendering.

## KDL Spec Format

Specs use KDL syntax. Key nodes:

```kdl
name "mycli"
bin "mycli"
flag "-v --verbose" help="Enable verbose output"
arg "<input>" help="Input file"
cmd "subcommand" {
    flag "--force"
    arg "[optional]"
}
complete "input" run="find . -name '*.txt'"
```

## Testing

- Snapshot tests use `cargo-insta` with auto-review enabled
- Shell integration tests require bash, zsh, fish, and pwsh installed
- Run `cargo insta test --accept` to update snapshots

## Performance Gate

`perf-pr` compares instruction counts against the merge base and fails when one
rises beyond the gate. It is a signal, not a blocking check: it exists so a
regression is noticed by the person who caused it, and a red perf check is never
by itself a reason to change how the check works.

Never loosen, disable, or route around the gate to make a pull request pass. That
means no `--gate-pct` on the `tak compare` line in `.github/workflows/perf-pr.yml`,
no raising `gate.pct` in `tak.toml`, no dropping a benchmark, and no
`continue-on-error` on the compare or gate steps. The same rule applies to any
other check whose purpose is to tell a human something: don't neuter the check to
get a green square.

The `size` workflow is the same kind of check for binary size: `tasks/size.sh` compares
stripped release builds of the `usage` CLI and a mise-sized derived CLI against the merge
base and fails above 1%. The same rules apply: never raise `GATE_PCT`, drop a binary, or
mark one ungated to get a pull request through.

When a change genuinely costs instructions or bytes, measure it, say so in the pull request
with the numbers, and **ask the user** how to proceed. Let them decide between
absorbing the cost, optimizing, or adjusting the gate themselves. This applies
generally: whenever the fix under consideration is more invasive than the problem —
bypassing a check, weakening a test, deleting an assertion, widening a lint
allowance — stop and ask instead of doing it.

## Key Dependencies

- `kdl`: KDL parser for spec files
- `clap`: CLI parsing for the usage tool itself
- `jdx-err`: Optional diagnostic error reporting integration (`jdx-err` feature on `usage-lib`)
- `tera`: Template engine for markdown docs
- `insta`: Snapshot testing

## PR titles and descriptions are release-note inputs

PR titles and descriptions are source material for release notes, including those
generated by Communique. Write them for a usage user who has not read the diff
or this conversation.

- **Describe the final result.** Before requesting review and again after feedback
  changes the implementation, compare the title and body with the complete current
  diff. Rewrite both when the scope changes. Remove abandoned approaches, stale
  requirements, and claims that the final code or validation no longer supports.
- **Lead with the user-visible change.** Keep the conventional commit format, but
  name the affected behavior and outcome in the title. Open the body with the
  problem or use case and what users can now do. Avoid titles such as "address
  feedback" or "fix CI" when the PR's actual purpose is a feature or behavior fix.
  For internal-only work, explain the concrete maintainer or contributor benefit
  without inventing a user-facing impact.
- **Make the change concrete.** For new configuration, commands, or APIs, include
  a small, valid example and explain its result. For a bug fix, describe the trigger
  and before/after behavior. For visible UI or output changes, include actual
  before/after screenshots or a short recording when they help reviewers assess the
  change; CLI input/output snippets are often clearer than terminal screenshots.
  Use measured results for performance claims and state how they were measured.
- **Keep the essential facts in text.** Caption screenshots and explain examples.
  A reader or release-note generator should understand the change without opening
  an image, following an external link, or reading the diff. Do not fabricate
  screenshots, output, measurements, or validation results.
- **State adoption details when relevant.** Include new flags or settings, defaults,
  supported platforms, experimental status, required dependency versions, and any
  compatibility changes or migration steps that affect using the feature. Distinguish
  current behavior from planned follow-ups; do not advertise unfinished work.
- **Keep review details proportionate.** Summarize meaningful validation and its
  limitations. Include implementation details only when they explain behavior or a
  tradeoff reviewers need to assess. Omit agent work logs, intermediate commit
  summaries, and exhaustive test-command lists. A small fix can be a short paragraph
  and a test result; screenshots and sections are not mandatory for every PR.

For a hypothetical fix, prefer `fix(zsh): complete values containing spaces`
over `fix: address review feedback`. Its description should show the relevant spec and completion input, then explain the candidates the shell now receives.
These rules supplement the repository's existing commit, release, and disclosure
requirements.

## GitHub Interactions

When posting comments on GitHub PRs or discussions, always include a note that the comment was AI-generated (e.g., "_This comment was generated by Claude Code._").

When you reply to someone about a fix for a problem they reported, end the reply with this text, above any AI disclosure: "If this works for you, a 👍 is all we need. No need to write up what you tested or how the fix works. If something's still broken or you need something else, say so in the first line, and put any supporting detail in a `<details>` block." Don't list what you haven't tested unless the maintainer needs that person to check it.

<!-- entire-agent:begin -->

Read .entire/agent-guide.md for this repository's workflow, source inspection, and verification guidance.
@.entire/agent-guide.md
<!-- entire-agent:end -->
