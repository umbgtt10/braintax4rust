# Changelog

All notable changes to `cargo-braintax4rust` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Changed (repository)
- Stage 2 runs on serge4rust 0.3.6 and gates cargo-mudball4rust, right after
  cargo-shear and before dry4rust: every import between a crate's files and
  every dependency between the workspace's crates follows the folder tree as
  one DAG, against `mudball4rust-baseline.json`, which holds no offence, only
  the figures. CI installs cargo-mudball4rust.
- Stage 2 runs on serge4rust 0.3.7 and gates cargo-octopus4rust, right after
  cargo-shear and before mudball4rust: no struct holding injected
  collaborators writes two of them on one path in too many methods, or
  tangles them too much. No struct reaches a threshold, so there is no
  baseline. CI installs cargo-octopus4rust.

### Changed (library paths)
The library's modules follow its folders as one DAG, as cargo-mudball4rust
asks: the records a seam speaks sit in `traits/` beside the trait that names
them, so `analysis/` and `reporting/` depend on `traits/` and it on neither.
Breaking for a dependent of `braintax4rust-core`; nothing else changes.
- `analysis::source_path::SourcePath` moves to `traits::source_path::SourcePath`.
- `analysis::source_read_failure::SourceReadFailure` moves to
  `traits::source_read_failure::SourceReadFailure`.
- `reporting::braintax_report::BraintaxReport` moves to
  `traits::braintax_report::BraintaxReport`.
- `reporting::module_stats::ModuleStats` moves to
  `traits::module_stats::ModuleStats`.
- `reporting::overall_stats::OverallStats` moves to
  `traits::overall_stats::OverallStats`.
- `reporting::render_failure::RenderFailure` moves to
  `traits::render_failure::RenderFailure`.
- `analysis::trait_info::TraitInfo` moves to `counting::trait_info::TraitInfo`,
  beside `SignatureScorer`, which weighs it.
- `Collector::trait_info` is `TraitRegistryBuilder::trait_info`, the builder
  whose registry it fills, so the two no longer call each other; its test moved
  with it.

## [0.16.1] - 2026-11-28

A fix: a crate of traits alone, Rust files with no function with a body, is
measured and scores 0 where the command refused it with an error and exit 2.
A path holding no Rust file is still refused, as before. No score of a crate
with functions moves; the flags, the exit codes, the messages and the JSON's
shape are unchanged.

### Fixed
- **A crate of traits alone is measured, not refused.** Rust files holding
  no function with a body -- `pub trait T { fn f(&self); }` and nothing
  else -- failed the run with `error: no Rust source files found in <path>`
  and exit 2: `App::run` took no function found for no file found, so the
  message was wrong and the run should not have failed. It now refuses only
  a path where the walk finds no Rust file, with the same error and exit 2;
  Rust files with no function in them are a report of 0 functions, every
  figure 0 and no module or function listed, in text and JSON alike, and
  exit 0 under `--threshold` and `--max-avg-braintax` too, since nothing
  breaches either (the owner's decision: such a crate scores 0, as
  cargo-grip4rust scores it). The scorer's figures for no function are its
  defaults, `braintax_normalized` included -- it never divides by a count
  of 0, so no figure is NaN -- and the JSON's `overall.total_braintax` is
  `0.0`, which serge4rust 0.3.3's commit-score hook reads as a total of 0
  -- so a library crate of traits alone can join a repository's scored
  crates. Written test-first: two core tests, a report of no function and
  both bounds held at 0, and three of the binary over a crate of traits
  alone, its exact text report, its JSON document and its exit code under
  both bounds. The tests of the refusal are unchanged.

### Removed
- `just sync` and `cargo xtask sync`: stage 1 no longer starts with
  `cargo update`. `just ripe` plans each compatible move and the round applies
  it under both stages; a blind sync inside them moved more than the upgrade
  being checked.

### Changed
- README's sample report is the one 0.16.1 prints for its own `core/`: a
  total of 439.1 where 0.16.0's had 440.5 and a total complexity of 285
  where it had 286, by the shorter `App::collect_functions`.
- `binary_prints_version` asserted the literal `0.16.0`, so the bump moved
  it to `0.16.1`.

## [0.16.0] - 2026-11-28

Breaking, for the command and for the library. The command's exit code
tells a breach from an error: a bound not held still exits 1, and a failure
of the tool's own now exits 2, where it exited 1. And `braintax4rust-core`
parses with syn 3, so its public items that take a syn type take syn 3's,
and a library user on syn 2 must move with it. No score moves -- 0.15.0 and
0.16.0 score the same code the same, function by function -- and the flags,
the messages and the JSON's shape are unchanged. The rest is the gates':
taken from serge4rust, declared to ripe4rust, run on Rust 1.100.1.

### Changed
- **The exit code tells a breach from an error -- a change to the
  command's interface.** `cargo braintax4rust` exited 1 both for a bound not
  held (`--threshold`, `--max-avg-braintax`) and for a failure of its own:
  no Rust source files found under the path, a source file it could not
  read, a report it could not render or write. A failure of its own now
  exits 2, which is also clap's code for a usage error; a bound not held
  still exits 1, as documented, and a pass 0. stdout and stderr are
  unchanged -- the failure still prints `error: <message>`. A script that
  took any non-zero code for a breach now sees 2 for a run that gave no
  verdict; one that failed only on 1 now passes over an error, and must
  test for 2 to catch it. README's CI Gate section and ARCHITECTURE.md
  state the three codes. Written test-first: an unreadable source file and
  a missing directory exit 2 in process, the missing directory from the
  binary too, and a breach still exits 1 and a usage error 2. The
  self-analysis gate already read 1 alone as a breach and any other end, 2
  included, as a run that could not run; a test now pins 2 there.
  `run_against_a_directory_that_does_not_exist_returns_failure` asserted
  `ExitCode::FAILURE`; it is
  `run_against_a_directory_that_does_not_exist_returns_exit_code_2` and
  asserts `ExitCode::from(2)`.
- **syn 3.** `braintax4rust-core` parses with syn 3.0.10, from 2.0.119, and
  the tree holds one syn where it held two: clap's and serde's derives and
  serge4rust were already on 3. No score moves. Ported by what syn 3 moved:
  a match arm's guard is now a `Pat::Guard` around its pattern, counted as
  the guard was; an impl's `!` left the trait tuple, which braintax never
  read; and a receiver's `mut` is now either the binding's (`mut self`) or,
  in `ReceiverKind::Reference`, the reference's (`&mut self`) -- read where
  syn 2 kept both in one field, so `&mut self` still costs 0.4. 0.15.0's
  build and this one print byte-identical reports, text and JSON, over the
  1,361 functions of four codebases: the whole of this repository, fixtures
  included, and three others. A new test pins `mut self` at 0.4 beside
  `&mut self`. The core's public items that take a syn type --
  `SignatureScorer::return_complexity` and `self_ref_cost`,
  `is_marker_supertrait`, `GenericsCounter::score_generics`,
  `Collector::trait_info`, `DeriveAttrScorer::score`,
  `NameOpacityCounter::visit_params` and the four counters' `Visit`
  implementations -- take syn 3's types now, so a library user on syn 2
  must move with it.
- Stage 2's gates come from serge4rust, the house's gates as a library,
  taken from crates.io as `serge4rust = "0.3.3"`: the stage, the command
  runner, every gate but one, the failures, the crap report and the commit
  scoring. `xtask` keeps `main.rs`, which configures them with this
  repository's constants, and the braintax self-analysis, the one gate no
  other repository runs, built on serge4rust's `Gate` and `CommandRunner`
  with its seven tests. Every gate runs as before, in the same order; the
  streamed output differs in stern4rust's file count, 245 to 169, the
  gates' own sources having left the workspace, and in the failure wording
  below. The commit scores are written byte for byte as they were. Since 0.3.3 a
  gate whose tool could not run says how the run ended -- `could not run,
  exit code 2`, `could not run, terminated by signal`, and a crap report
  never produced `(exit code 101)` -- where it printed the exit code as
  Rust's `Option`, `Some(2)`.
- The self-analysis gate says `avg braintax exceeds the ceiling of 5.0`
  only for exit code 1, the code cargo-braintax4rust documents for a bound
  not held. Every other end read as that breach too: cargo's 101 for a
  build that failed or a binary that panicked, and a signal. They now read
  `could not run, exit code 101` and `could not run, terminated by signal`.
- `[workspace.metadata.ripe4rust]` names both stages as the gates
  cargo-ripe4rust holds each step of its plan to, and `just ripe` prints
  that plan without applying it. Its `published` names
  `braintax4rust-core`, so a breaking dependency in the core's public API,
  as syn is, is asked about.
- The gates run on Rust 1.100.1, from 1.99.1, pinned in
  `rust-toolchain.toml`, and each of the eighteen fixtures carries an empty
  `[lints]` table, which 1.100.1's cargo asks of a member that inherits none
  of the workspace's lints. Neither reaches a user: `cargo install` builds
  with the user's own toolchain.
- README's sample report is the one 0.16.0 prints for its own `core/`: 141
  functions where 0.15.0's had 140, and a total of 440.5 where it had
  438.3, by the code the syn 3 port adds.
- `binary_prints_version` asserted the literal `0.15.0`, so the bump moved
  it to `0.16.0`.

## [0.15.0] - 2026-11-25

Scoring fixes: the bugs sentinel4rust's mutation round at 61eaa96 pointed
at, each fixed test-first, two of them as the owner decided. Scores move,
deliberately, so a 0.15.0 score does not compare with a 0.14.0 one: a doc
comment or a built-in attribute no longer costs anything, an unknown
attribute on the function itself now does, a trait object returned behind
its pointer costs 1.0, and a function inside an inline module is that much
deeper. No fixture's score moves -- none has a shape these fixes reach --
and `core/`'s own total goes from 431.45 to 438.31, by the code the fixes
add (`pointee`, `inner_module`, a longer `type_complexity`) less the
shorter `is_known_attr`. The flags and exit codes are unchanged and the
JSON keeps its shape; its `module` and `depth` now count inline modules,
and the text report's top table names a root-module function. Minor rather
than patch because scores move; no `pub` item of either library changed
signature.

### Fixed
- **Attributes are charged by a list of their own.** `MacroCounter` charged
  every attribute outside the function-like macro list -- plus `cfg_attr`,
  `allow`, `deny` and `warn` -- 3 apiece. A doc comment, which is a
  `#[doc]` attribute, cost 3 a line: a nested item under three `///` lines
  scored braintax 10.0 where `//` scored 1.0. `#[inline]`, `#[must_use]` and
  every other built-in attribute cost 3, while `#[println]` cost nothing.
  The known attributes are now every built-in attribute of the Rust
  reference's index whose name is one identifier -- `doc` among them, so a
  doc comment is never charged. A path of more segments is still not
  counted.
- **A function's own attributes count** by the same rule as attributes on
  items inside its body (the owner's decision); only the body was walked.
  `#[my_attr] fn tagged() {}` scores 4.0 where it scored 1.0; doc comments,
  `#[inline]` and `#[must_use]` on it add nothing, and its `cfg` and
  `cfg_attr` stay its cfg gates.
- **A trait object is charged where it is returned.** Only a bare
  `-> dyn Trait`, which does not compile, reached the trait-object cost:
  `Box<dyn Trait>` scored 0.3, as a path with one generic argument, and
  `&dyn Trait` 0.0. A reference, a parenthesised type, and a `Box`, `Rc` or
  `Arc` (by its first type argument) now cost what they point to, so a
  trait object behind any of them costs 1.0 -- and `impl Trait` costs more
  than a trait object for the reason the test of it names, 1.5 > 1.0. The
  look-through applies to anything pointed to: `&Self::Output` costs 1.0
  where it cost 0.0, and `Box<u32>` 0.0 where it cost 0.3. No other
  generic type is looked into.
- **Inline modules count toward a function's module and depth** (the
  owner's decision). `mod a { mod b { fn deep() {} } }` in `src/lib.rs`
  reported module `.` at depth 1; `deep` is now in module `a/b`, at depth
  3, with a depth factor of 1.3. An inline module extends the module path
  of the file it sits in: `mod inner` in `src/bar/baz.rs` is `bar/inner`.
- **The text report's top table names a root-module function.** It showed
  the function's file path, so every function of `src/lib.rs` read
  `src/lib.rs`; it now shows the function's name.

### Changed
- `dispatch_penalty` drops a final `.min(0.27)` that could never take
  effect: its base is capped at 0.18 and its amplifier is at most 1.5, and
  0.18 × 1.5 is 0.27 exactly in f64. No value moves.
- `Collector` derives a function's depth from its module, so the two cannot
  disagree; the depth it kept beside the module is gone.
- sentinel4rust's round at 61eaa96 found 51 surviving mutants in `core`:
  45 are killed by 18 new tests; five could not die and are restated
  without the redundancy that let them live -- `is_known_attr`'s second
  check of `cfg`, a match's arm count as `saturating_sub(1)`, the time and
  randomness arm of `HiddenDepSeverity::severity` left to the fallback of
  the same value, the cfg factor as `exp2(gates)` alone, and
  `module_stats`'s average cyclomatic count divided unguarded, as its
  average braintax already was; the last, the unreachable trait-object
  arm, is fixed above. No score moved.
- FORMULA.md documents each fix, and corrects two statements: the terms
  are combined by `BraintaxComponents::compute_braintax`, not a free
  function in `default_scorer.rs`, and `impl Iterator<Item = T>` costs
  1.5, not 1.8 -- an `impl Trait`'s bounds were never looked into.
- Stage 2 gains a ninth gate, `cargo deny`, last: advisories, licences,
  bans and sources against `deny.toml`, the advisory database fetched
  first, up to three times, then checked `--frozen`.
- Stage 1 starts with `just sync`: `cargo update`, every dependency to its
  newest compatible version, in the lock file only, committed on its own.
- Every commit carries `core`'s grip and braintax and their ratio, scored
  as staged by `cargo xtask grip-braintax` from `.githooks/commit-msg`;
  `just hooks` enables it, once a clone.
- Every path stern4rust's coming `imported-paths` rule reports -- syn's
  enum variants in patterns, three macros' own paths -- is reached through
  an import. No change in behaviour.
- README's sample report, last printed by 0.11.0 with every function shown
  as its file, is the report 0.15.0 prints for its own `core/`.
- `binary_prints_version` asserted the literal `0.14.0`, so the bump moved
  it to `0.15.0`.

### Deferred (`docs/OPEN_POINTS.md`)
- `DefaultScorer::compute_braintax` has no caller outside its own test and
  combines 5 of the 10 components. The owner decided to remove it, but its
  one test tests nothing else and a test is removed only with the owner's
  OK, so it stays, its retirement recorded.
- One shared "is this test code?" check, deferred by the owner as a
  cross-tool item: `Collector::has_test_attr` takes a `cfg` mentioning
  "test" anywhere -- `not(test)` included -- for test code, and misses
  `#[tokio::test]`.
- A trait object or `impl Trait` inside another type's generic arguments,
  `Option<Box<dyn Error>>`, costs only the 0.3 of the argument.

## [0.14.0] - 2026-10-27

The command line, output and exit codes are unchanged: stdout, stderr and
exit codes are compared byte for byte against 0.13.1. One exception is
deliberate: a scanned `.rs` file whose path is not UTF-8 fails the run naming
it (`error: failed to read <path>`, exit 1), where 0.13.1 scored it under a
name it does not have; a file the walk leaves out is still never read. On
Windows, paths in error messages show `/`. The library is not unchanged: two
`pub` free functions became associated functions and one moved, for
stern4rust 0.17.0's new `owned-functions` rule -- a file with a subject holds
no free function; and the repository splits into a technology-free core and a
cli crate (`docs/history/[IMPLEMENTED] CORE_CLI_SPLIT.md`), which changes how the library is
packaged and much of its API.

### Changed (packages)
- `cargo-braintax4rust` is now the command-line crate (`cli/`): the
  `cargo-braintax4rust` binary and a library, `braintax_cli`. The analysis
  library `braintax` is published by a new package, `braintax4rust-core`
  (`core/`); a dependent replaces `cargo-braintax4rust` with
  `braintax4rust-core`, and paths under `braintax::` stay for what remains
  there. Both crates share the workspace's version.
- `invocation::args::Args` moves to `braintax_cli::invocation::args::Args`. Its
  fields, `pub` in 0.13.1, are private, and `Args::config` builds the `Config`
  that `Config::from_args` built.
- `invocation::entry_point::EntryPoint` moves to
  `braintax_cli::invocation::entry_point::EntryPoint`.
- `invocation::config::Config` stays a record, as in 0.13.1, without
  `from_args`; its `path` is a `SourcePath`.
- `analysis::fs_walk::FsWalk` is split in two: which files are read --
  everything but a build script and what sits below a `target`, `.git`,
  `tests`, `examples` or `benches` directory -- is
  `analysis::source_walk::SourceWalk::new(Box<dyn SourceTree>, SourcePath)`,
  and the disk is `braintax_cli::system::walkdir_source_tree::WalkdirSourceTree`,
  an implementation of the new port `traits::source_tree::SourceTree`
  (`rust_files`, `read_source`).
- Paths are `analysis::source_path::SourcePath`, text with `/` as its only
  separator, which cli's `system::portable_path::PortablePath` makes of a
  platform path: `Walk::rust_files` returns `Vec<(SourcePath, String)>` and
  fails with `analysis::source_read_failure::SourceReadFailure` ("failed to
  read <path>"); `Collector::collect`, `Collector::build_trait_registry` and
  `TraitRegistryBuilder::build` take `SourcePath`s.
- `traits::reporter::Reporter` (`render`, `write`) is
  `traits::report_renderer::ReportRenderer`, which only renders: `render(&self,
  &BraintaxReport) -> Result<String, RenderFailure>`
  (`reporting::render_failure::RenderFailure`). Writing to stdout is
  `EntryPoint`'s.
- `reporting::stdout_reporter::StdoutReporter::new(json, top)` is two
  renderers: `reporting::text_report_renderer::TextReportRenderer::new(top)`,
  the text report, and `braintax_cli::system::json_report_renderer::JsonReportRenderer`,
  the JSON one, with serde records of its own in today's field order.
- `App::new` takes a `Box<dyn ReportRenderer>`; `App::run` returns an
  `invocation::run_outcome::RunOutcome` -- the report, its rendering and the
  verdict, `passes` -- instead of printing and answering with an exit code.
- `FunctionComplexity`, `ModuleStats`, `OverallStats` and `BraintaxReport` no
  longer implement `Serialize` or `Deserialize`: serde leaves the library.
- The library is `#![no_std]` and depends on `libm` and `syn` only: no anyhow,
  clap, serde, serde_json or walkdir. It fails with errors of its own:
  `App::run` with `invocation::run_failure::RunFailure` (`NoSourceFiles`,
  `Render`, `SourceRead`), and `EntryPoint::run_from_args` with
  `braintax_cli::invocation::entry_failure::EntryFailure` (`Run`, `Write`);
  every message is the one 0.13.1 printed. `Collector::build_trait_registry`,
  `Collector::collect` and `TraitRegistryBuilder::build` use a `BTreeMap` for
  the trait registry where they used a `HashMap`. `round` and the cfg factor's
  power of two come from `libm`, bit for bit what the standard library
  computes on every value measured, so no score moves.

### Changed
- The free `invocation::app::run` is gone: `main.rs` hands the process's
  arguments to `EntryPoint::run`, which strips the cargo subcommand.
  `Args::parse_cargo`, which only `run` used, goes with it.
- `App::new(config)`, which built its own parts, is gone: `App::with_deps` is
  renamed `App::new` and is the only constructor, taking every dependency, for
  stern4rust's coming `injected-dependencies` rule -- a field declared as a
  trait holds only what the caller passed in. The concrete parts are built by
  the new composition root `invocation::entry_point::EntryPoint` (`compose`,
  `run`, `run_from_args`); `invocation::app::run_from_args` is
  `EntryPoint::run_from_args`, and `main.rs` calls `EntryPoint::run`.
- `reporting::default_scorer::compute_braintax` is
  `BraintaxComponents::compute_braintax`, and `BraintaxComponents` moves to
  `reporting::braintax_components` with its four tests.
  `DefaultScorer::compute_braintax`, which a test reached only through the free
  function's name, has a test of its own.
- All twenty-four stern4rust rules apply to every workspace member.
- `Collector::trait_info` is `pub`, with a test of its own, where it was
  `pub(crate)`: `TraitRegistryBuilder` calls it, and stern4rust's coming
  `public-or-private` rule asks that a method be `pub` or private.
- `FunctionComplexity`, `ModuleStats`, `OverallStats` and `BraintaxReport` are
  records, as in 0.13.1: their fields are `pub`, with no getters, constructors
  or `with_` steps, for stern4rust's coming `records-and-objects` rule. The
  first three now derive `Default`, so a literal can set the fields it needs
  and take `..Default::default()` for the rest.
- `TraitInfo`, `ComplexityVisitor`, `HiddenDepsCounter`, `MacroCounter`,
  `NameOpacityCounter` and `BraintaxComponents` now keep their fields private
  behind getters: they have behaviour, and stern4rust's coming
  `records-and-objects` rule asks an object to hide its fields. Each field that
  was `pub` in 0.13.1 is read through a getter named after it; `TraitInfo::new`
  builds a `TraitInfo`, `TraitInfo::count_impl` counts one more implementation,
  and `BraintaxComponents` is built over its `Default` with a `with_<field>`
  step per field.
- Stage 2 runs a new gate first, "Technology-free core": the core's manifest
  may name only `libm` and `syn`, its crate root must carry `#![no_std]` and
  `#![forbid(unsafe_code)]`, and no file under `core/src` or `core/tests` may
  reach the file system, a process, the environment, the network or stdout.
  dry4rust runs once over the workspace, over both published crates' sources;
  the measuring gates cover both crates, and the self-analysis measures `core/`
  and `cli/` each against the ceiling.
- `.cargo/mutants.toml` scopes cargo-mutants to the core, tested by its own
  tests: 456 mutants, where the workspace without it lists 1,797, 1,138 of
  them in the fixtures.

## [0.13.1] - 2026-10-10

How the repository is gated, not what the tool measures. No scoring rule
changed, no flag moved, and the output and exit codes are the same, so no
crate's brain tax moves. Patch rather than minor because no `pub` item of the
library changed signature: the one change under `core/src` adds a private
associated function to `MacroCounter`.

### Changed
- **Every stern4rust rule now applies to every workspace member.**
  `stern4rust.toml` stood down 79 rule-package pairs across the eighteen
  fixture crates and `validation`, and `spdx-matches-manifest` went
  unconfigured in nineteen members for want of a `license` field. All
  twenty-two rules now apply everywhere, with nothing skipped, selected or
  unconfigured; a bare `cargo stern4rust` scans 174 files and finds nothing.
  - Each fixture's acceptance test moved from `tests/analysis_tests.rs` to
    `tests/lib_tests.rs` (`compute_tests.rs` in `base_macros`), behind a
    `tests/all_tests.rs` and an `all_tests` test target, with its imports
    ordered and `serde_json::from_str` imported. braintax reads nothing under
    `tests/`, so no fixture score moved and no assertion changed.
  - `validation`'s fixture-running helper, a free function in its test file,
    is now `FixtureAnalyzer` in `validation/src`, and the ordinal ranking test
    is named for it: `fixture_analyzer_tests.rs`.
  - Eight fixture source files break a rule by construction -- several
    implementors of one trait in one file, a public function nothing calls, a
    macro defined in `lib.rs`, standard paths written out in full. They are
    the shapes braintax is pointed at, so each is excluded by name with its
    reason rather than corrected.
- Stage 2 gains a sixth gate, `cargo dry4rust`, second after the house rules:
  no duplicated code in `core/src` beyond `dry4rust-baseline.json`, counting
  units of 25 AST nodes or more. CI installs `cargo-dry4rust` with the other
  stage 2 tools.
- What it found is shared rather than copied. `MacroCounter`'s
  `visit_expr_macro` and `visit_stmt_macro` repeated the same twelve lines of
  macro-name lookup and scoring; that is now `MacroCounter::macro_cost`, and
  every macro costs what it did. The two overrides `Visit` requires are the
  baseline's one entry. `core/`'s own score moves from 4.1 to 4.0 because the
  shared code is measured once.
- `binary_prints_version` asserted the literal `0.13.0`, so the bump moved it
  to `0.13.1`.

## [0.13.0] - 2026-08-24

How the gates are run, not what the tool measures. No scoring rule changed and
no flag moved, so no crate's brain tax moves. Minor rather than patch because
the workspace gained a member and the test suite grew by 69.

### Added
- `xtask/`, a real crate replacing the stage 2 PowerShell script. Each of the
  five gates is a `Gate` implementation constructed against a `CommandRunner`
  trait, so the argument lists and failure messages are covered by 69
  integration tests rather than being unobservable shell.
- `.github/workflows/ci.yml`: both stages on Ubuntu, Windows and macOS, for
  every pull request and every push to `main`. CI runs `just stage1` /
  `just stage2` -- the same two commands a developer runs -- so there is no
  second definition of the gates to drift out of step.

### Changed
- Gates run through `just stage1` / `just stage2` on all three platforms.
- The stern gate now covers `xtask` as well as `cargo-braintax4rust`. The crate
  that runs the gates is not exempt from them, and it earned its place
  immediately: the first stage 2 run failed on a misordered test in `xtask`'s
  own suite. The fixture crates stay out of the gate, as before.
- The braintax self-gate hands its ceiling to the tool rather than judging the
  average itself, so there is one implementation of that comparison and it is
  the one that ships.
- **The self-gate now measures `core/` rather than the whole tree, at a ceiling
  of 5.0 rather than 9.03.** It had no target argument, so it defaulted to the
  working directory and swept in `fixture/` -- 79 of the 178 functions it
  scored, at 26 to 52 brain tax each, from crates written to score badly
  because they are what braintax is pointed at. They outvoted the tool's own
  code: 8.0 overall against `core/`'s 4.1.

  That only became visible when the gate started running somewhere other than
  Windows. `fixture/base_assoc_only` scores 41.2 on macOS and 38.8 on Linux --
  same 178 functions, same cyclomatic complexity to the decimal, different
  brain tax -- which pushed the whole-tree average across 9.03 on macOS alone.
  Every `core/src` module is identical on both platforms, so scoping the gate
  to `core/` removes the disagreement rather than hiding it.

  The platform-dependence in that fixture is a real finding about the tool and
  is not addressed here.
- Stage 1 now lints test targets too (`cargo clippy --workspace --all-targets`),
  which the PowerShell script never did.
- CI checks formatting instead of applying it (`cargo fmt --check` when `CI` is
  set), so drift fails the build rather than being silently rewritten where
  nobody is there to review it. A local `just stage1` still formats in place.
- `binary_prints_version` asserted the literal `0.12.0`, so the bump moved it to
  `0.13.0`. Left as a literal rather than switched to `env!("CARGO_PKG_VERSION")`:
  the binary derives its version from that same constant, so the comparison
  would pass whatever either side reported.

### Removed
- `scripts/run_stage_1.ps1` and `scripts/run_stage_2.ps1`. A Windows-only gate
  is not a gate contributors on Linux or macOS can run.

## [0.12.0] - 2026-08-17

The composite score gets a CI gate of its own, and setting a threshold no
longer swallows the report.

### Added
- `--max-avg-braintax N` — exit non-zero when the repo's `avg_braintax`
  exceeds `N`. Until now the only gate was `--threshold`, which compares
  `max_cyclomatic`; the composite score this tool exists to compute could not
  fail a build at all. It bounds `avg_braintax` rather than
  `braintax_normalized` because the two are the same measurement —
  `DefaultScorer` computes `braintax_normalized` as
  `normalize(avg_braintax)` — but the raw average is neither rounded to an
  integer nor clamped, so it keeps resolving above the normalization ceiling of
  `15.0`, where the normalized score has already saturated to `0`. Accepts a
  decimal. Combines with `--threshold`: both bounds must hold.
- `ThresholdGate` — the exit-code decision, extracted from
  `App::handle_output` into a struct that takes the two bounds and answers
  `passes(&OverallStats) -> bool`. An unset bound always passes. Reachable from
  a test without walking a filesystem or scoring anything, which
  `App::handle_output` was not.

### Fixed
- Setting a threshold no longer suppresses the report. `App::handle_output`
  returned the exit code before reaching `self.reporter.write(report)`, so
  `--threshold 10` printed nothing at all — on failure it exited `1` with no
  indication of which function was too complex, or by how much. The report is
  now always written and the exit code is decided afterwards. This is why
  `scripts/run_stage_2.ps1` previously parsed `--json` by hand rather than
  using the tool's own gate; it now calls `--max-avg-braintax` directly.

### Changed
- `Config` carries `max_avg_braintax: Option<f64>` alongside `threshold`.

## [0.11.1] - 2026-08-17

Documentation and CI only. No change to analysis, scoring or public API.

### Added
- `Invoke-Braintax4RustSelfGate` in `scripts/run_stage_2.ps1` — stage 2 now
  holds `braintax` to its own score, with a floor of 38 on
  `overall.braintax_normalized` that ratchets upward. Previously the
  self-analysis step ran `cargo run ... --json | Out-Null`, which discarded the
  report and so caught only an outright panic; the score could have collapsed
  without turning the gate red. The bound is a floor rather than a ceiling
  because `BraintaxNormalizer` inverts the cost — `(1 - braintax / 15) * 100`,
  so 100 is free to read and 0 is at the ceiling. The gate reads the JSON
  rather than passing `--threshold`, which compares `max_cyclomatic` rather
  than any braintax figure and, because `App::handle_output` returns before the
  reporter runs, exits non-zero having printed nothing to explain itself.
- `Invoke-Twin4RustGate` in `scripts/run_stage_2.ps1` — the mirrored-test rule
  is now enforced here, as it already was in `crap4rust`, `grip4rust`,
  `slotgate` and both `etheram` protocol repos. Only `cargo-braintax4rust` is
  gated: the fixture crates are analysis inputs whose purpose is to be small
  and odd, and `test-utils` is harness code. Already at zero gaps when wired.
  Requires `cargo-twin4rust` 0.2.0 or later.

### Fixed
- Links to `ROADMAP.md` and `OPEN_POINTS.md`, both of which moved into `docs/`.
  `README.md`'s documentation table pointed at the old repository-root paths,
  so both entries were dead links on crates.io and GitHub. Five prose
  references were also stale, in `README.md`, `docs/FORMULA.md`,
  `docs/ARCHITECTURE.md`, `docs/ADRs/README.md` and
  `docs/ADRs/ADR-SeverityWeightedHiddenDeps.md`.

## [0.11.0] - 2026-07-26

### Fixed
- `trait_info`'s supertrait count treated every bound in a trait's `: Bound1 +
  Bound2` clause as equally costly, including zero-cost auto-traits (`Send`,
  `Sync`, `Unpin`, `Sized`) that add no methods and no conceptual surface.
  Adding `: Send` to a trait purely to satisfy a clippy lint
  (`arc_with_non_send_sync`) inflated `trait_factor` — and therefore `braintax`
  — for every method of every implementor. `trait_info` now filters out known
  marker traits (and lifetime bounds) before counting supertraits, so only
  bounds that actually cost the reader something contribute to the dimension
  penalty. Found via empirical analysis of Faction's commit history.

## [0.10.0] - 2026-07-25

### Added
- `HiddenDepSeverity` struct — hidden dependencies are no longer counted
  as a flat penalty; each one is weighted by how much it actually
  compromises testability: `unsafe` +8, `process::exit`/`abort` +6,
  filesystem calls +5, time/randomness +4, env/thread calls +3,
  print-family +2. Matches the severity table `README.md` already
  documented but the formula never implemented.
- `FunctionComplexity` gains `hidden_dep_weight: f64` and
  `hidden_dep_labels: Vec<String>` — every hidden dependency's call
  site is now named in the output, not just counted.
- `docs/ADRs/` (index, `ADR-AstOnlyNoTypeResolution.md`,
  `ADR-DynDispatchAppOverGenerics.md`, `ADR-SeverityWeightedHiddenDeps.md`),
  `docs/ARCHITECTURE.md`, and `docs/FORMULA.md` — the authoritative
  formula and architecture reference, verified line-by-line against
  `core/src/`, including two terms (`self_ref_cost`, `return_complexity`)
  that were previously undocumented anywhere.
- `README.md`: a missing Installation section, and a full CLI
  Arguments/Options table (previously the Usage section was example
  invocations only, with no reference table and no mention of the
  `--max-complexity` alias for `--threshold`).

### Changed
- `compute_braintax`'s hidden-dep term is now the severity-weighted sum
  (`hidden_dep_weight`) instead of `hidden_deps * 4.0`. No fixture's
  expected `braintax` value changed — none of the 17 fixtures exercise
  the hidden-dep dimension — but any project with `unsafe` blocks or
  filesystem/process calls will now see a different (more
  differentiated) score than before.
- `README.md`: formula section trimmed to the headline equation plus a
  link to `docs/FORMULA.md`; the duplicate "Current phase"/"Roadmap"
  section (already diverged from `ROADMAP.md`) removed in favor of a
  Documentation nav table; the stale "Output" example (missing
  `Total braintax`/`Normalized braintax` and the `BT%` column) replaced
  with real captured output; new Limitations section added (previously
  had none, unlike grip's README).
- `ROADMAP.md` reconciled with shipped reality: every phase's status had
  been frozen at "Planned"/"In progress" since first written despite
  v0.2.0 through v0.8.0 having long since shipped; removed the unbuilt
  git-history/grip-integration phase; added the two phases (Generics
  v0.7.0, Trait refinement v0.8.0) that existed only as unlabeled
  Timeline rows with no write-up, plus this release.
- `docs/FORMULA.md`: the `grip / braintax` testability-index ratio,
  previously flagged as an open question, is now decided —
  `TI = grip_absolute_total / total_braintax` (raw sums, not the
  normalized `grip_score`/`braintax_normalized`). Still not implemented
  by any released code.
- `OPEN_POINTS.md`: fixed a stale reference to the flat
  `hidden_deps * 4.0` penalty (see the severity-weighting change above)
  that the "Configurable braintax formula weights" entry still
  described after it had already been replaced.

### Fixed
- Hidden-dependency detection matched exact full-path strings
  (`"Instant::now"`, `"env::var"` *and* `"std::env::var"` as separate,
  redundant entries) instead of suffix-matching the last two path
  segments the way grip's `HiddenDepFinder` does. A fully-qualified
  `std::time::Instant::now()` or a third-party-qualified
  `rand::random()`/`rand::thread_rng()` call was silently missed.
  `hidden_deps_counter.rs` now extracts the last two path segments and
  matches against a collapsed, short-form-only list, gated so a
  same-named third-party module (`mycrate::fs::read`) can't false-positive.
  Also adds `rand::random`, `rand::thread_rng`, and `process::abort` as
  newly-recognized hidden deps. New `fixture/base_hidden_deps` isolates
  the hidden-dep dimension end-to-end the way every other dimension
  already has its own fixture.

## [0.9.0] - 2026-07-25

### Added
- Per-function `braintax_normalized: u32` on `FunctionComplexity` — every
  function reports both its raw `braintax` score and a 0–100 normalized
  score.
- `total_braintax: f64` and `braintax_normalized: u32` on `OverallStats` and
  `ModuleStats` — summed/aggregate values, so a repo's braintax index can
  always be computed.
- `BraintaxNormalizer` struct — `100 × clamp(1 − braintax / 15.0, 0, 1)`,
  ceiling matches the CRAP gate's own threshold.
- "Total braintax" / "Normalized braintax" lines and a `BT%` column on the
  top-functions table in human-readable stdout output.
- `TraitRegistryBuilder` — two-pass trait registry built once across all
  files before any file is scored (see Fixed: cross-file trait factor).
- 8 new fixture crates plus `base_trait_multi`, completing full trait-factor
  scenario coverage (17 fixtures total), and an ordinal-ranking regression
  test across all of them.
- `app_new_with_empty_dir_returns_error` / `app_new_with_valid_dir_returns_success`
  — direct, in-process coverage of `App::new()`'s real dependency wiring,
  previously reachable only indirectly through CLI subprocess tests.

### Changed
- **Breaking:** `App<W: Walk, S: Scorer, R: Reporter>` is now a non-generic
  `App` holding `Box<dyn Walk>` / `Box<dyn Scorer>` / `Box<dyn Reporter>`
  fields. `with_deps()` takes those boxes directly. `App::reporter()` and
  `#[derive(Debug)]` removed.
- `CaptureReporter` (test-utils) holds `Arc<Mutex<String>>` instead of
  `Mutex<String>` so callers can keep a handle to the captured output after
  moving the reporter into `App`.
- Trait factor formula recalibrated for LLM-realism: inherent impl
  1.0→0.95; assoc/supertrait penalties now diminishing (+0.15 first, +0.05
  second) instead of flat +0.10 each; dispatch penalty changed from a step
  function to `0.06×(n−1)` capped at 0.18 (×1.5 amplified with associated
  types); method penalty 0.02→0.01 per method after the 3rd.
- `self_ref_cost` lowered: `&self` 0.5→0.2, `&mut self` 1.0→0.4 — the
  original weight dominated the score for otherwise-trivial methods.
- Added `return_complexity` to the formula (`Self` +1.0, `impl Trait` +1.5,
  `dyn Trait` +1.0, generics +0.3/arg).
- Internal `crate::` fully-qualified paths replaced with `use` imports
  throughout.
- Bumped version to 0.9.0.

### Fixed
- **Cross-file trait factor** (headline bug): `Collector` built a fresh,
  file-scoped trait registry per `collect()` call, so `compute_trait_factor`
  could only see a trait's real shape when the trait was defined in the
  same file as its impl. The ordinary cross-file pattern silently fell back
  to an empty `TraitInfo`, which happens to equal the same 0.90 as a
  genuinely-verified simple trait, so it never looked wrong. Fixed with a
  two-pass flow via `TraitRegistryBuilder`.
- `stdout_reporter.rs`: module table's Max column had no float precision,
  leaking values like `26.299999999999997` to the terminal.
- `stdout_reporter.rs`: top-functions table sorted by raw cyclomatic
  complexity instead of the composite `braintax` score.
- `fs_walk.rs`: same unanchored-substring exclusion bug as grip, same fix.

## [0.8.0] - 2026-05-10

### Added
- Phase 8: refined trait factor — associated types, supertraits, method methods count
- `TraitInfo` struct tracking methods, assoc types, supertraits
- `compute_trait_factor` with known-std discount (0.80) and custom trait model
- `base_trait_refined` fixture with `Extended: Base` (supertrait + assoc type)

### Changed
- Trait factor now accounts for: base (1.15), assoc types (+0.10), supertraits (+0.10), both (+0.10), extra methods (+0.02 each after 3rd)
- Known std traits (Debug, Clone, Iterator, etc.) get 0.80
- Bumped version to 0.8.0

## [0.7.0] - 2026-05-10

### Added
- Phase 7: generics scoring — type params (+2), trait bounds (+1), const generics (+3)
- `GenericsCounter` with where-clause support
- `BraintaxComponents` struct bundling all score dimensions
- `base_generics` fixture (CC=3, generics=9, braintax=12.0)
- 9 direct tests for generics scoring

### Changed
- Formula: `braintax = base × cfg × depth × trait + hidden + name + macros + generics`
- `compute_braintax_impl` refactored into `compute_braintax(&BraintaxComponents)`
- Bumped version to 0.7.0

## [0.6.0] - 2026-05-10

### Added
- Phase 5: user-defined macro density scoring (+3 per unknown macro)
- `MacroCounter` visitor: detects custom macros, excludes known std macros and derives
- `base_macros` fixture with custom `custom_add!` macro (CC=3, braintax=9.0)

### Changed
- Braintax formula: `braintax = base × cfg × depth × trait + hidden + name + macros`
- Known std macros/derives cost 0 — only user-defined macros add cognitive load
- Bumped version to 0.6.0

## [0.5.0] - 2026-05-10

### Added
- Phase 4: name opacity scoring — single-letter identifiers add cognitive cost
- `NameOpacityCounter` visitor: scores params, locals, for-vars, match bindings
- `base_opaque` fixture demonstrating poor naming (braintax 24.0 vs flat 18.0)

### Changed
- Braintax formula: `braintax = base × cfg × depth × trait + hidden + name_opacity`
- Existing fixtures use perfect naming (value, result, index) — no assertion changes
- Bumped version to 0.5.0

## [0.4.0] - 2026-05-10

### Added
- Phase 3: `depth_factor = 1.0 + (module_depth - 1) × 0.15`
- Phase 3: `trait_factor` — cheap (0.8), inherent (1.0), expensive (1.3)
- Depth tracked per function (module hierarchy depth)
- Trait definitions collected per file to assign method-count-based factors
- Functions inside `impl` blocks now receive the correct trait factor

### Changed
- Braintax formula now multiplies all four factors:
  `braintax = base × cfg × depth × trait + hidden`
- Fixture tests assert distinct values: flat 18.0, depth1 20.7, cfg 36.0, trait 14.4
- Bumped version to 0.4.0

## [0.3.0] - 2026-05-10

### Added
- Phase 2: `cfg_factor = 2.0 ^ gates` on `#[cfg]`-attributed functions
- Hidden dependency detection: `unsafe`, `println!`, `eprintln!`, `Instant::now`,
  `SystemTime::now`, `rand::random`, `thread_rng`, `File::open`, `std::fs::read/write`,
  `std::env::var`, `std::process::exit`, `abort`, `std::thread::sleep`
- `HiddenDepsCounter` visitor for detecting hidden deps in function bodies
- `cfg_body_gates` tracking in `ComplexityVisitor` for `#[cfg]` blocks inside bodies
- Composite `braintax` score: `cyclomatic × cfg_factor + hidden_deps_penalty`
- `FunctionComplexity.cfg_gates`, `.hidden_deps`, `.braintax` fields
- `ModuleStats` and `OverallStats` with `avg_braintax` / `max_braintax`
- Human output now shows braintax alongside cyclomatic complexity
- Separate `HiddenDepsCounter` tester with 7 tests
- Collector tests for `cfg_gates` counting and `unsafe`/`println!` detection

### Changed
- Bumped version to 0.3.0

## [0.2.0] - 2026-05-10

### Added
- Walk → Collector → Scorer → Reporter architecture pipeline with DI
- Cyclomatic complexity per function (McCabe formula `M = 1 + decision points`)
- CLI: `--json`, `--threshold N`, `--top N` flags
- Per-function tracking with `FunctionComplexity` struct
- Human-readable and JSON output with overall, per-module, and per-function breakdown
- CI gate via `--threshold N` (exit code 1 if max CC exceeds limit)
- Phase 2: `cfg_factor = 2.0 ^ gates`, hidden dependency detection
- 70 integration tests with fixture crates for four dimensions

### Changed
- Complete rewrite from v0.1.0 placeholder
- Crate renamed from `braintax` to `cargo-braintax4rust`
- Workspace structure: `core/`, `test-utils/`, `fixture/` crates

## [0.1.0] - 2026-05-08

### Added
- Initial placeholder release (`braintax` crate)
