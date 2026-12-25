# Braintax4Rust

## Meaning

`braintax` is a cargo subcommand that measures the cognitive load required to
understand a piece of Rust code — a composite score across complexity, cfg gating,
nesting depth, trait boundaries, hidden dependencies, naming, macros, and generics.

It is self-contained.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `braintax/` unless the user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

## Quality Gates

### Mandatory after every change to `src/` or `tests/` of any crate in the workspace

Run gates:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete.

Both run identically on Windows, Linux and macOS, and CI runs the same two
commands -- there is no second definition of the gates to drift out of step.

Stage 1 is formatting, clippy and tests -- cargo built-ins only, so it works on
a fresh checkout with none of the house tools installed. It lints test targets
as well as sources (`--all-targets`), which the PowerShell script did not.

Stage 1 does not move the lock file. `just ripe` plans each compatible move,
and the round applies it under both stages: a `cargo update` inside them would
move more than the upgrade they are checking.

Stage 2 is `cargo xtask stage2` -- a real crate under `xtask/`, gated like any
other code, rather than a script. Its gates come from serge4rust, the house's
gates as a library, taken from crates.io as `serge4rust = "0.3.7"`: each is a
`Gate` implementation constructed against a `CommandRunner` trait, so the
argument lists and the failure messages are covered by serge4rust's own
integration tests. `xtask` keeps `main.rs` -- which gates run, in what order,
with this repository's constants -- and the one gate that is this tool's alone,
the braintax self-analysis, built on serge4rust's traits and tested in `xtask`.
A gate that needs a change is changed in serge4rust and released, never
patched in place here. It runs these gates, in this order:

| gate | asks |
|---|---|
| Technology-free core | does `core` still touch no technology |
| `cargo stern4rust` | do the house coding rules hold |
| `cargo grout4rust` | do the house design rules hold |
| `cargo shuck4rust` | do the house test rules hold |
| `cargo shear` | is every declared dependency used, in the section that uses it |
| `cargo octopus4rust` | does any struct holding injected collaborators write two of them on one path in too many methods, or tangle them too much |
| `cargo mudball4rust` | does every dependency, between files and between crates, follow the folder tree as one DAG, and has no crate grown more entangled |
| `cargo dry4rust` | did this change add duplicated code |
| `cargo braintax4rust` | does this tool still pay its own bill |
| `cargo crap4rust` | is any function complex and untested |
| `cargo twin4rust` | does every source file have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source |

The technology-free gate runs **first**. It is serge4rust's, given this
repository's rule in `main.rs` -- no tool to install -- and asks three things
of `core`: that its manifest names only
`libm` and `syn`, in any section (read from `cargo metadata --no-deps`; a
package missing from the metadata fails); that `core/src/lib.rs` carries
`#![no_std]` and `#![forbid(unsafe_code)]`, which hand `core/src` to the
compiler; and that no file under `core/src` or `core/tests` reaches
`std::{env,fs,io,net,os,process}`, a printing macro, a file-system method of
`Path` or `extern crate std`, read with syn so a string literal is data. The
`core/src` scan is a backstop to the compiler; `core/tests`, where std is
linked, depends on it. Calls inside a macro's arguments are not seen, and a
method of one's own named like a file-system one would be flagged. Its fix is
moving code into `cli`, which changes what every gate behind it measures, and
it takes a second.

stern4rust runs **second** because its corrections are renames, file moves and
directory splits: a layout it is about to reject is a layout the others would
have measured for nothing. Its findings are also the cheapest to act on.

All the house rules -- cargo-stern4rust 0.29.0's, cargo-grout4rust 0.3.0's and
cargo-shuck4rust 0.2.0's -- apply to every member
of the workspace, with nothing skipped, nothing selected and nothing
unconfigured. `docs/header.txt`
holds the three-line header every `.rs` file carries and `stern4rust.toml` names
it -- in the config rather than the gate script, so a hand-run of
`cargo stern4rust` checks exactly what the gate checks. Every member's manifest
carries `license = "MIT"`, which is what lets `spdx-matches-manifest` apply.

The stern gate judges every member, as a bare `cargo stern4rust` does --
`xtask`, the fixtures and `validation` included. The crate that runs the gates
is not exempt from them; it caught a misordered test in its own suite on the
first run. While the gate named only the published crate and `xtask`, the
fixtures broke `named-subject` six times with stage 2 green.

The one thing kept out of the scan is eight fixture source files that break a
rule by construction: a second type implementing the trait in the same file, a
public function nothing calls, a macro defined in `lib.rs`, a standard path
written out in full rather than imported. Each is excluded by name in
`stern4rust.toml`, beside the reason, rather than having a rule stood down; the
report counts every exclusion. Never "fix" one of them -- the shape of a
fixture's `src/` is the question braintax is asked, and its scores are pinned
twice over, by the fixture's own acceptance test and by the ordinal ranking in
`validation`. The acceptance tests under each fixture's `tests/` are not
analysis input (braintax reads nothing under `tests/`), so they follow the house
layout like any other suite.

cargo-shear runs **third**: its corrections edit manifests only -- a
dependency removed, or moved to the section that uses it -- so they change
nothing the gates behind it measure, and it takes a second. It runs `--locked`,
reading the lock file and never writing it, and `--deny-warnings`, so an
optional dependency no feature's code uses fails as an unused one does. A
dependency it cannot see used -- linked only for what it provides, declared
only to switch on a feature, used only by generated code -- goes in
`[package.metadata.cargo-shear] ignored`, and the gate refuses an entry without
its reason in the same table's `reasons`; there are none today. Pinned at
1.14.0, as CI installs it.

octopus4rust runs **after cargo-shear** and before mudball4rust, for
stern4rust's reason: its corrections move methods and create files, which the
folder rule then measures. It measures each struct that holds injected
collaborators -- its arms -- and fails on one whose crossings, the methods
writing two arms on one path, or whose knot, how far they tangle them, reaches
a threshold or rises above `octopus4rust-baseline.json`. No struct reached one
when the gate arrived (2026-12-25), so there is no baseline.

mudball4rust runs **after cargo-shear**, whose corrections drop dependencies
it reads, and before dry4rust, for stern4rust's reason: its corrections are
files moved between folders and dependencies dropped. It reads every member and
holds each import between a crate's files, and each dependency between the
workspace's crates -- dev-dependencies included -- to one DAG that follows the
folder tree: a subfolder never imports its parent folder's own files, and no
folder's entries depend on each other in a loop. It ranks each crate and the
workspace by NCCD, each file counted as its functions, and fails on an offence
or a figure beyond `mudball4rust-baseline.json`. The repository reached zero
offences when the gate arrived (2026-12-25): the records each seam speaks
moved into `core/src/traits/` beside it, `TraitInfo` beside `SignatureScorer`,
and `Collector::trait_info` became `TraitRegistryBuilder::trait_info`. The
baseline holds no offence, only the figures. Re-record it only to record
figures lower, with the owner's permission: `cargo mudball4rust --write-baseline`.

`dry4rust` runs **after mudball4rust** for the same reason stern4rust runs early: removing
a duplicate moves code between files and functions, which changes what every
gate behind it measures -- the braintax self-analysis included. It makes one run
over the workspace with the trees it must not judge excluded by full path --
`xtask`, the fixtures and `validation`, which are not published, and
`core/tests` and `cli/tests`, which repeat their arrangement by design -- so it
judges `core/src` and `cli/src` together and sees a copy from one into the
other. It checks with zero ceilings against `dry4rust-baseline.json`, the
duplication still there when the gate arrived. So it fails on what a change adds, not on what it inherited; a
duplicate removed is admitted, a copy added to a recorded group is not.

It counts only code units of 25 AST nodes or more. Below that sit the one-call
`Visit` overrides -- `visit_expr_while`, `visit_expr_try` and their siblings,
each bumping a counter and recursing -- and the one- and two-field
constructors; at dry4rust's default of 10 they form four groups whose sameness
is the trait's or the struct's rather than a copy.
At 25 the first run found one real copy: `MacroCounter`'s `visit_expr_macro`
and `visit_stmt_macro` each carried the same twelve lines of name lookup and
scoring, now shared as `MacroCounter::macro_cost`. What is left of the pair --
two four-line overrides `Visit` requires, one per node type -- is the baseline's
one entry.

Re-record the baseline only to drop groups that are gone, never to admit new
ones, and at the same floor -- a baseline matches only at the floor it was
recorded at: `cargo dry4rust --path "$PWD" --exclude "$PWD/xtask" --exclude "$PWD/fixture" --exclude "$PWD/validation" --exclude "$PWD/core/tests" --exclude "$PWD/cli/tests" --min-nodes 25 --baseline "$PWD/dry4rust-baseline.json" baseline`.

cargo-deny runs **last**, and is the one gate that can turn red with nothing
changed: its advisories come from the RustSec database, so a newly published
one fails an untouched checkout, and it fetches that database over the network.
That is the point of it, and running last keeps it from hiding what the house
gates say about a change. `deny.toml` is the same file in every *4rust
repository and slotgate: licences MIT, Apache-2.0 and Unicode-3.0 -- the union
of what their trees carry -- crates.io as the only source, duplicate versions a
warning, and a wildcard requirement refused except a path dependency in an
unpublished crate. An accepted advisory goes in `[advisories] ignore` with its
id and its reason. The gate fetches the advisory database first, on its own and
up to three times, then checks `--frozen` -- locked and offline -- so a fetch
that keeps failing reports the gate as unable to run, never as an advisory
found. It decodes cargo-deny's exit code, one bit per failed check, into the
checks' names; a `deny.toml` it cannot read exits 1, as advisories does, and the
streamed output says which.

`cargo install just`
`cargo install cargo-llvm-cov`
`cargo install cargo-stern4rust`
`cargo install cargo-grout4rust`
`cargo install cargo-shuck4rust`
`cargo install cargo-octopus4rust`
`cargo install cargo-mudball4rust`
`cargo install cargo-dry4rust`
`cargo install cargo-crap4rust`
`cargo install cargo-twin4rust`
`cargo install cargo-iceberg4rust`
`cargo install --locked cargo-shear --version 1.14.0`
`cargo install --locked cargo-deny --version 0.20.2`

### Every commit carries core's scores

The owner's rule of 2026-11-11: every commit message carries the grip and
braintax of `core`, and their ratio, scored as the commit stages it.
`.githooks/commit-msg` runs `cargo xtask grip-braintax` on the message's file,
which writes the scores in as a paragraph of their own above the trailers:
`core`'s `grip_absolute_total` over its `total_braintax` and their ratio, under
a title naming the releases of `cargo-grip4rust` and `cargo-braintax4rust` --
scores of different releases do not compare. The files under `core/` that the
index holds are exported into a scratch directory and scored there, so nothing
unstaged counts; `cli` and `xtask` are not scored. An amend scores again, in
place of the earlier scores; a message with no words is left alone, so git
still aborts its commit; a scoring that fails stops the commit, and
`--no-verify` skips it, deliberately. Git runs a repository's own hooks only
where a clone asks it to: `just hooks`, once a clone, on each machine.
`cargo xtask grip-braintax` with no file prints the scores.

The braintax is the installed `cargo-braintax4rust`'s, not this workspace's build of
it: a score compares only with scores of the same release, and the release
being written here changes under them.

`cargo install cargo-grip4rust`
`cargo install cargo-braintax4rust`

Those two installs serve the commit hook alone; stage 2 needs neither, which is
why cargo-braintax4rust is not among the stage 2 installs above, nor in CI's.
The self-analysis gate never runs the installed copy: it builds `cli`'s binary
from this checkout, pointed at `core/` and then at `cli/`, each against the
ceiling, so the number it reports is the number for the tree being changed
rather than for whatever version happens to be installed.

The measuring stage 2 gates are scoped to the two published crates,
`braintax4rust-core` and `cargo-braintax4rust` -- the dry gate judges their
`src/` directories -- which is what keeps the other members out of them; the
stern and dependency gates hold every member to the house rules and its
manifest, nothing more:

- the eighteen `fixture/` crates are analysis inputs, deliberately written to
  score badly. They are workspace members, so `cargo test` builds them and
  their own tests run, but no gate measures them.
- `validation/` holds the ordinal ranking test, which drives the analyser over
  every fixture in turn and asserts their scores stay in one fixed order. Its
  subject is the scoring model rather than any source file in `core/`, so it
  has no mirror there. Its own `src/` holds `FixtureAnalyzer`, the harness that
  runs one fixture end to end through `cli`'s `EntryPoint`, and the test file
  is named for that.

### ripe4rust plans what moves

`[workspace.metadata.ripe4rust]` in the root `Cargo.toml` names the gates
cargo-ripe4rust holds each step of its plan to: `just stage1` and
`just stage2`, the two every change here is held to. `just ripe` runs
`cargo ripe4rust plan`, which says what is ripe to move and in what order, and
applies nothing: the plan is information, and a move it names is still taken
on its own.

Its `published` names `braintax4rust-core` alone, the crate others depend on
as a library: a breaking upgrade of a dependency that reaches its public API
is a breaking change of ours too, and ripe4rust asks about it (its rule 8).
syn is one -- the core's public items take syn types. `cargo-braintax4rust` is
published as well, but its library is the command's, kept for its own tests
and the fixtures', which is not what `published` means.

`cargo install cargo-ripe4rust`

## Layout

A workspace with a virtual root that holds no package:

| member | what it is |
|---|---|
| `core/` | the analysis: package `braintax4rust-core`, library `braintax`. `#![no_std]`, `#![forbid(unsafe_code)]`, no technology -- see "Technology-free core" below. Published. |
| `cli/` | the command: package `cargo-braintax4rust`, library `braintax_cli`, binary `cargo-braintax4rust`. `Args`, the composition root `EntryPoint`, every adapter and the JSON report. Published. |
| `xtask/` | gate orchestration, run as `cargo xtask`. `publish = false`. |
| `validation/` | the ordinal ranking over the fixtures. `publish = false`. |
| `fixture/*` | eighteen crates of analysis input, each with its acceptance test. `publish = false`. |

`core` and `cli` share the workspace's `version`. `[workspace.lints.rust]`
forbids `unsafe_code` in `core`, `cli`, `xtask` and `validation`, every target;
`core` says so at its crate root as well. The fixtures do not opt in, and
each says so with an empty `[lints]` table, which is what cargo asks of a
member that inherits nothing: `base_hidden_deps` weighs an `unsafe` block by
construction.

## Technology-free core

`core` touches no technology -- no file system, process, environment, argument
parsing, serialisation or stdout -- so mutation testing it needs nothing but its
own tests, which run in under a tenth of a second. `.cargo/mutants.toml` scopes
cargo-mutants to `core/src`, each mutant tested by core's tests only; the
fixtures, which are analysis input, are never mutated.

Whatever technology core needs is a port: a trait in `core/src/traits/`
(`SourceTree`, `ReportRenderer`), beside the records it speaks; an in-memory fake for core's tests in
`core/tests/traits/support/`; and the real adapter in `cli/src/system/`, composed in
`cli`'s `EntryPoint`. `Walk` and `Scorer` are ports too, with core's own
implementations, `SourceWalk` and `DefaultScorer`. Paths in core are
`SourcePath`s, text whose only separator is `/`, read component by component
the way `std::path` reads them; `cli`'s `PortablePath` converts at the edge,
and a scanned `.rs` file whose path is not UTF-8 fails the run naming it. The
text report is core's `TextReportRenderer`; the JSON one is cli's
`JsonReportRenderer`, with serde records of its own -- core has no serde. core's
failures are typed (`RunFailure` and the failures it wraps), so `EntryPoint`
prints `error: <message>` as it always has. `round` and the cfg factor's power
of two come from `libm`, bit for bit what the standard library computes.

## Publishing

`cli` publishes as `cargo-braintax4rust` so cargo resolves
`cargo braintax4rust`. The library `braintax` publishes as
`braintax4rust-core`, with a short README of its own.

A release publishes **both**, `braintax4rust-core` first, since `cli` names it
by version: `cargo publish --workspace` orders them and leaves the unpublished
members out. Their shared version moves once, in `[workspace.package]` and in
the root's `braintax` dependency together.

`cli`'s `Args::without_cargo_subcommand` strips the repeated subcommand name
that cargo inserts as `argv[1]`; running the binary directly does not repeat it,
so the strip is conditional, and it is tested.

Before publishing, `cargo publish --workspace --dry-run` must succeed.

## Orthogonality, trait surface and cognitive complexity

**When changing productive code, always maximize orthogonality and testable surface through traits, and minimize cognitive complexity.**

Specifically:
- prefer extracting behavior behind traits so individual pieces can be tested and swapped independently
- prefer small, focused methods with a single responsibility over large methods with many branches
- prefer named structs with methods over free functions operating on external state
- when `braintax` or a reviewer flags a function as too complex, reduce it by extracting internal structs with methods and adding integration coverage — not by extracting standalone helper functions
- never increase cognitive complexity to pass a test; find the root cause and fix it there
- when introducing a new protocol dependency seam, place the contract in `traits/`, place the protocol-facing state/data model parallel to the protocol, and place the concrete implementation in its own dedicated implementation area
- make constructors depend on traits, not directly on concrete implementations
- ALL dependencies are injected through the SINGLE constructor and stored in the struct
- apply the same split recursively to nested dependencies: trait first, state/data model second, concrete implementation third

## User coding standards

- one object per file; records where record-home puts them
- no unnecessary comments in code
- unit tests are not allowed. Only integration tests are
- consolidate scattered functions inside structs as appropriate
- no `&mut` input parameters; prefer return values
- only use `pub mod` in `mod.rs` and `lib.rs`
- split test files so there is one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- apply AAA (`Arrange`, `Act`, `Assert`) structure to tests with blank-line separation between the three sections
- use `// Arrange & Act` if there is no separate `Arrange`
- use `// Act & Assert` if there is no separate `Act`
- add the repository copyright and license header to every Rust source file
- tests should be named as follows `<method under test>_<test description>_<result>`
- all dependencies (both external and internal path deps) are declared in the workspace root `Cargo.toml` under `[workspace.dependencies]`
- member crates reference them via `dependency.workspace = true` — no version strings or path declarations in member Cargo.toml files
- do not use fully qualified paths; use `use` imports instead
