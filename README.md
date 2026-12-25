# cargo-braintax4rust

A cognitive tax estimator for Rust code — quantify the mental effort required to
understand a function.

`braintax` measures the cognitive load required to understand a piece of Rust code.
Not cyclomatic complexity. Not lines of code. Not nesting depth alone.

The **total price, in mental effort, that a reader pays to understand what a function
does, why it does it, and what it interacts with** — including everything the reader
must travel to outside the function itself to form a complete mental model.

---

## The formula, briefly

```
braintax = cyclomatic × cfg_factor × depth_factor × trait_factor
           + hidden_dep_weight + name_opacity + macro_density + generics
           + self_ref_cost + return_complexity
```

Complexity compounds: a function that's internally complex, buried deep,
gated behind cfg flags, *and* implementing an expensive trait is not
"complex + deep + gated + trait-heavy" — it's those four things at once,
so those four factors multiply. Everything else is an independent cost
layered on top, so it adds.

Every function also gets a normalized `braintax_normalized` (0–100, higher
= simpler), and every module/repo gets `total_braintax` — the sum across
every function in scope, plus its own `braintax_normalized`.

Full derivation of every term, every weight, and the severity table for
hidden dependencies: **[`docs/FORMULA.md`](docs/FORMULA.md)**.

---

## Documentation

| Doc | What's in it |
|---|---|
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | How a `braintax` invocation flows through the code, module by module. |
| [`docs/FORMULA.md`](docs/FORMULA.md) | Every scoring term, in full, kept in sync with `core/src/`. |
| [`docs/ADRs/`](docs/ADRs/) | Why the codebase is shaped the way it is. |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | What's shipped, what's next. |
| [`docs/OPEN_POINTS.md`](docs/OPEN_POINTS.md) | Known gaps, deliberately deferred. |
| [`CHANGELOG.md`](CHANGELOG.md) | Release history. |

---

## Installation

```sh
cargo install cargo-braintax4rust
```

## Development

```sh
just stage1
just stage2
```

Both must be green before a change is complete. Stage 1 runs formatting, clippy
and tests — cargo built-ins only, so it works on a fresh checkout with none of
the tools below installed. Stage 2 is `cargo xtask stage2`, which runs, in
order: a **technology-free core** check (the analysis crate, `core/`, depends
on `libm` and `syn` only, is `#![no_std]`, and none of its files reaches the
file system, a process or stdout), `cargo stern4rust` (house coding rules), `cargo grout4rust` (house design rules), `cargo shuck4rust` (house test rules),
`cargo shear` (every declared dependency used), `cargo octopus4rust` (no
struct holding injected collaborators writes two of them on one path in too
many methods, or tangles them too much), `cargo mudball4rust` (every
import between files and every dependency between crates follows the folder
tree as one DAG, against `mudball4rust-baseline.json`), `cargo dry4rust` (no
duplication in `core/src` and `cli/src` beyond `dry4rust-baseline.json`),
**braintax self-analysis**, `cargo crap4rust` (complexity against coverage),
`cargo twin4rust` (every source file has a mirrored test file),
`cargo iceberg4rust` (file risk) and `cargo deny` (no dependency carries an
advisory, a refused licence or a source other than crates.io). Every gate but
the self-analysis comes from [`serge4rust`](https://crates.io/crates/serge4rust),
the house's gates as a library.

The self-analysis gate is this repository's own. It builds `cargo-braintax4rust`
from the working tree, points it at `core/` and then at `cli/`, and hands it a
ceiling of **5.0** on average brain tax — letting the tool render its own
verdict rather than re-implementing the comparison in the gate, so a change that
costs this codebase clarity is caught by the very measure the tool exists to
report. `core/` scores **3.1** today and `cli/` **3.1**.

It measures the tool's two crates specifically, not the whole tree. `fixture/`
holds crates written to score badly, because they are what braintax is
*pointed at* — they are the question, not the answer.

The workspace's members: `core/` is the analysis, published as
`braintax4rust-core` (library `braintax`); `cli/` is the command, published as
`cargo-braintax4rust` (library `braintax_cli`); `xtask/` runs the gates;
`validation/` holds the ordinal ranking over the fixtures; `fixture/` the
analysis input. `.cargo/mutants.toml` scopes cargo-mutants to `core/src`.

`xtask` is itself a workspace member and is gated like everything else. The
crate that runs the gates is not exempt from them.

Everything the two stages need, none of which ships with cargo:

| Tool | Install | Needed by |
|---|---|---|
| [`just`](https://github.com/casey/just) | `cargo install just` | both stages |
| [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) | `cargo install cargo-llvm-cov` | stage 2 |
| `llvm-tools` rustup component | `rustup component add llvm-tools` | stage 2 |
| `cargo-stern4rust` | `cargo install cargo-stern4rust` | stage 2 |
| `cargo-grout4rust` | `cargo install cargo-grout4rust` | stage 2 |
| `cargo-shuck4rust` | `cargo install cargo-shuck4rust` | stage 2 |
| `cargo-octopus4rust` | `cargo install cargo-octopus4rust` | stage 2 |
| `cargo-mudball4rust` | `cargo install cargo-mudball4rust` | stage 2 |
| `cargo-dry4rust` | `cargo install cargo-dry4rust` | stage 2 |
| `cargo-crap4rust` | `cargo install cargo-crap4rust` | stage 2 |
| `cargo-twin4rust` | `cargo install cargo-twin4rust` | stage 2 |
| `cargo-iceberg4rust` | `cargo install cargo-iceberg4rust` | stage 2 |
| [`cargo-shear`](https://github.com/Boshen/cargo-shear) | `cargo install --locked cargo-shear --version 1.14.0` | stage 2 |
| [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) | `cargo install --locked cargo-deny --version 0.20.2` | stage 2 |

`cargo-llvm-cov` and `llvm-tools` are what the CRAP gate needs; without them it
fails with a bare exit code that says nothing about a missing install.

`cargo-braintax4rust` itself is deliberately absent from that table — the gate
builds it from your checkout rather than taking an installed copy.

CI (`.github/workflows/ci.yml`) runs both stages on Ubuntu, Windows and macOS
for every pull request and every push to `main`.

## Usage

```sh
cargo braintax4rust [OPTIONS] [PATH]
```

**Arguments:**

| Argument | Description |
|---|---|
| `[PATH]` | Path to Rust crate or workspace root (default: `.`) |

**Options:**

| Option | Description |
|---|---|
| `--json` | Emit structured JSON output |
| `--threshold N` | Exit 1 if any function's cyclomatic complexity exceeds N — checks the repo's `max_cyclomatic`, not the composite `braintax` score. Alias: `--max-complexity` |
| `--max-avg-braintax N` | Exit 1 if the repo's `avg_braintax` exceeds N. Accepts a decimal. This is the composite score's own gate; combine it with `--threshold` and both must pass |
| `--top N` | Show the N most complex functions in the report (default: `10`) |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

**Examples:**

```bash
cargo braintax4rust                              # current directory
cargo braintax4rust /path/to/crate               # specific path
cargo braintax4rust --json                       # structured output
cargo braintax4rust --threshold 10               # CI gate: fail if any function's CC > 10
cargo braintax4rust --max-avg-braintax 9.5       # CI gate: fail if avg braintax > 9.5
cargo braintax4rust --top 20                     # show the 20 most complex functions
cargo braintax4rust --json --threshold 10 --top 5
```

## Output

```
cargo-braintax4rust 0.16.1 -- core
══════════════════════════════════════════════

  Overall braintax:            3.1
  Maximum braintax:           15.3
  Total braintax:             439.1
  Normalized braintax:        79 / 100

Cyclomatic complexity:
  Total functions:             141
  Average complexity:         2.0
  Maximum complexity:         9
  Total complexity:           285

Per module:
  Module                          Funcs   Avg BT    Max
  ------------------------------  ------  --------  -----
  analysis                        38      3.4       11.7
  counting                        57      3.2       8.7
  invocation                      8       3.1       6.3
  reporting                       38      2.7       15.3

Top 5 most complex functions:
  Function                                            Module           CC      BT    BT%
  --------------------------------------------------  ------------  -----  ------  -----
  reporting::overall_stats                            reporting         3    15.3      0
  reporting::module_stats                             reporting         2    14.6      3
  analysis::visit_item                                analysis          9    11.7     22
  analysis::strip_prefix                              analysis          7     9.1     39
  counting::score_generics                            counting          8     8.7     42
```

(`braintax`'s own `core/` source, analyzed by itself. `BT%` is that
function's own `braintax_normalized` — 0 at or above the CRAP-gate
ceiling, 100 at zero cost.)

### CI Gate

Use `--threshold N` to exit with code 1 if any function exceeds the maximum
cyclomatic complexity:

```bash
cargo braintax4rust --threshold 10
echo $?  # 0 if pass, 1 if fail, 2 if no verdict
```

Use `--max-avg-braintax N` to gate on the composite score instead. It bounds
`avg_braintax`, the same figure `braintax_normalized` is derived from, but
unrounded and unclamped — so it keeps resolving above the normalization ceiling
of `15.0`, where the normalized score has already saturated to `0`:

```bash
cargo braintax4rust --max-avg-braintax 9.5
echo $?  # 0 if pass, 1 if fail, 2 if no verdict
```

Both flags may be combined, in which case both bounds must hold. Either way the
report is still printed — the exit code is a verdict on the run, not a
replacement for its output.

A run that gives no verdict exits **2**: an error of the tool's own — no Rust
source found under the path, a source file it cannot read, a report it cannot
write — printed as `error: <message>` on stderr, and a usage error, for which
2 is clap's code. So a gate can tell a bound not held from a run that never
measured anything:

| Exit code | Meaning |
|---|---|
| `0` | every bound given holds, or none was given |
| `1` | a bound given by `--threshold` or `--max-avg-braintax` is not held |
| `2` | no verdict: an error of the tool's own, or of its usage |

Up to 0.15.0 an error of the tool's own exited 1, like a breach.

Rust files that hold no function with a body -- a crate of traits alone --
are measured, not refused: the report has 0 functions and every figure at 0,
text and JSON alike, and the run exits 0, under any bound, since nothing
breaches one. Up to 0.16.0 such a crate failed with `error: no Rust source
files found`, which is still the error, exit 2, for a path holding no Rust file
at all.

---

## Limitations

- **AST-only, no type resolution.** Trait-factor and hidden-dependency
  classification are name/structure-based against a fixed known-list, not
  resolved against the trait's or call's actual origin. A third-party
  trait or call not on the list is invisible by design — see
  [`docs/ADRs/ADR-AstOnlyNoTypeResolution.md`](docs/ADRs/ADR-AstOnlyNoTypeResolution.md).
- **No cross-crate trait shape resolution.** `TraitRegistryBuilder` sees
  every trait definition and `impl` within the analyzed project, but not
  in its dependencies — a trait defined in an external crate falls back
  to the known-standard-trait or generic-custom-trait heuristic.
- **Formula constants are hand-picked, not empirically calibrated.** Every
  weight (severity values, penalty magnitudes, the normalization ceiling)
  reflects judgment, not measured correlation with actual comprehension
  time. See `OPEN_POINTS.md`'s "Configurable braintax formula weights".

---

## License

Licensed under MIT.
