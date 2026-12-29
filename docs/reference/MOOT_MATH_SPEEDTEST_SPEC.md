---
title: moot-math-speedtest Specification
version: 5.1.2
status: active
date: 2026-12-09
description: Specifies moot-math-speedtest, the dual-port application that measures substrate kernel and primitive speed (not retrieval or answer quality), its evidence layers, invariants, dependencies and result-bundle layout.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOT_MATH_SPEEDTEST_INTERFACE.md
  - docs/engineering/SUBSTRATE_PERFORMANCE_GATE.md
  - apps/moot-math-speedtest/SCHEMA.md
  - apps/moot-math-speedtest/METHODOLOGY.md
---

# moot-math-speedtest Specification

## § 1: What this package is

moot-math-speedtest is an **application**, not a kit; its front-matter
`spec_type` is `kit` only because the reference catalog uses that value for
applications as well. It times the GeniusLocus substrate math (kernel
backends, SubstrateML algorithms, the canonical primitive catalog, the
deterministic classifier) through matching Swift and Rust executables, and
records the timings as structured JSON that can be compared across ports,
kernels and machines. A Python probe adds one black-box latency measurement of
a built `mootx01` binary.

It measures **speed**. It does not measure memory retrieval quality, answer
quality, payload economics or end-to-end throughput. Those belong to the
separate MOOT benchmark program, which is maintained outside this repository.
A kernel timing from this application is never a retrieval-latency,
throughput or answer-quality result, and the two must not be combined.

The application lives in `apps/moot-math-speedtest/`: a Swift package
(`swift-bench/`), a Rust crate (`rust-bench/`), the product probe
(`product-bench.py`), a bundle runner (`submit-results.sh`) and tracked
historical evidence (`results/`).

## § 2: Scope

This specification defines:

- the boundary of the application and what it measures (§ 1, § 3);
- the evidence layers and what each one establishes (§ 5);
- the invariants every port and every result must hold (§ 4);
- the per-port dependencies (§ 3);
- the result-bundle layout produced by `submit-results.sh` (§ 5, B-6);
- current behaviour that departs from the intended layout (§ 9).

This specification does NOT define:

- command lines, defaults and top-level result keys: those live in
  `MOOT_MATH_SPEEDTEST_INTERFACE.md`;
- field-level result schemas: those live in
  `apps/moot-math-speedtest/SCHEMA.md`;
- the experimental protocol in full: `apps/moot-math-speedtest/METHODOLOGY.md`;
- bit-identity conformance of the primitives themselves: that is the
  conformance harness under `docs/validation/substrate_math_performance/`.

## § 3: Position in the kit family

moot-math-speedtest sits at the top of the graph as a consumer. Nothing in the
repository depends on it.

```
apps/moot-math-speedtest
 ├── swift-bench ──► Harness (conformance harness library), GeniusLocusReference,
 │                   SubstrateTypes, SubstrateML, LatticeLib, GeniusLocusKit
 ├── rust-bench  ──► geniuslocus-test-harness, substrate-types, substrate-kernel,
 │                   substrate-ml, lattice-lib, genius-locus-kit
 └── product-bench.py ──► a built mootx01 binary, as a black box over loopback HTTP
```

**Depends on (Swift, `swift-bench/Package.swift`):** the conformance harness
library `Harness` and `GeniusLocusReference`, both under
`docs/validation/substrate_math_performance/`; `SubstrateTypes`,
`SubstrateML`, `LatticeLib`; `GeniusLocusKit` (for the matrix decayed
projection cells of `ml-bench`). No external Swift packages.

**Depends on (Rust, `rust-bench/Cargo.toml`):** `geniuslocus-test-harness`
(the conformance harness library), `substrate-types`, `substrate-kernel`,
`substrate-ml`, `lattice-lib`, `genius-locus-kit`, plus `serde`, `serde_json`
and `chrono`. It does not depend on `substrate-lib`: it times primitives, not
verbs. The `simd-nightly` feature is off by default. When enabled it forwards
to the harness and to `substrate-kernel` so the portable-SIMD kernel resolves,
and it requires the nightly toolchain pinned in
`rust-bench/rust-toolchain.toml` (`nightly-2026-05-16`). The zone's tests
enable it through the crate's `[package.metadata.moot-test]` test-features,
and the bench make targets and the nightly branch of `submit-results.sh` pass
`--features simd-nightly`. Without the feature the harness registers no SIMD
kernel, and the crate builds on stable when a stable toolchain is selected.

**Depends on (product probe):** Python 3 standard library only, and a built
`mootx01` binary supplied on the command line.

**Consumed by:** nothing in code. The bundles under `results/` are cited by
the application's own `PERFORMANCE.md` and `GAUNTLET.md` and by its public
README.

## § 4: Invariants

**I-1: Conformance before speed.** Conformance and speed are separate gates.
A backend or primitive is timed only after it passes the canonical vectors;
a fast result that fails them is rejected. `catalog-bench` enforces this per
run: it validates each primitive once before timing and aborts on failure,
and it re-checks validation inside the timed loop.

**I-2: Swift and Rust in lockstep.** Each of the five math executables exists
once per port with the same name, flags, defaults, seeds, deterministic inputs,
timing phases and JSON shape. A change to any of these lands in both ports,
in `SCHEMA.md` and in `METHODOLOGY.md` together. Where the ports currently
differ, `MOOT_MATH_SPEEDTEST_INTERFACE.md` records both behaviours.

**I-3: The schema is a cross-language contract.** Every result file carries a
`schema_version` and a `language`; the remaining fields are identical across
ports, with no language-specific fields. Tooling joins results across ports on
the shared keys (for example `hardware_tag`, `op`, `kernel`, `n`, `k`; or
`hardware_tag`, `algorithm`, `params`).

**I-4: `--quick` is smoke only.** `--quick` shortens the timing windows (and,
for the product probe, the call counts) and sets `quick_mode` in the output.
It never shrinks a sweep grid. Quick output is smoke evidence; publishable
timing uses the full protocol and records hardware, toolchain, commit, seed,
run shape and raw samples.

**I-5: Historical bundles are never normalised.** A bundle under `results/`
is preserved exactly as recorded, including bundles produced under earlier
schema versions or by ports no longer maintained here. A schema change is
applied to new runs only.

**I-6: Determinism of inputs.** Every seeded executable derives its inputs
from the seed (default `0xCAFEBABEDEADBEEF`) through a SplitMix64 generator
with the same constants in both ports, so the same seed yields the same inputs
in both ports. `catalog-bench` and `fdc-bench` take no seed: their inputs are
the checked-in vectors and a fixed workload list.

**I-7: Wall-clock, not CPU time.** Timings are monotonic wall-clock
nanoseconds per call or per batch.

**I-8: The product probe is isolated.** `product-bench.py` creates a
disposable estate in a temporary directory, serves it on loopback, and deletes
it afterwards. It never opens the user's estate catalog.
Every product subprocess receives `HOME`, `CFFIXED_USER_HOME` and
`XDG_DATA_HOME` under the live temporary directory, so `db create` uses a
disposable catalog there.

## § 5: Behavioral contracts

**B-1: Evidence layers.** The application answers four separate questions,
which are not interchangeable:

1. `catalog-bench` checks every canonical primitive against its conformance
   vectors, then times the validator-shaped workload (math plus comparison
   plus CRC) for broad regressions.
2. `stress-test`, `topk-bench` and `ml-bench` time operation-shaped math with
   no product transport or storage: kernel ops across batch sizes and modes,
   top-K over N and K (Hamming, plus a brute-force Jaccard variant), and the
   SubstrateML and GeniusLocusKit matrix maintenance algorithms.
3. `fdc-bench` times the deterministic classifier v4 and its semantic stages.
   Both ports time the same five workload strings under the same names
   (`short_resolved`, `medium_resolved`, `long_mixed`, `unresolved`, `code`), so
   cells join across ports (C-3). The texts are listed in the INTERFACE
   (`fdc-bench` schema section) and are part of this contract: a port changes one
   only with a version bump of both documents.
4. `product-bench.py` times a built `mootx01` over resident loopback MCP
   against a disposable estate and keeps the raw samples.

A fifth layer, adversarial retrieval quality and latency, is the separate
MOOT benchmark program's and is not produced here. A microbenchmark does not
establish product latency, and a small product run does not establish
large-estate scaling.

**B-2: Timing protocol.** In the math executables each measured cell runs a
warmup window that is not recorded, then a measurement window that records one
sample per call (per validation batch in `catalog-bench`). Each cell reports
the iteration count and the minimum, mean and standard deviation in
nanoseconds. The product probe instead runs a fixed number of warmup calls and
then a fixed number of measured calls, and reports percentiles and the raw
samples. Window lengths and call counts per executable are given in the
INTERFACE.

**B-3: Kernel honesty.** When a requested kernel is not available in the
current build (for example SIMD on a stable Rust build), the dispatcher
returns a different kernel; `stress-test` and `topk-bench` then skip that
kernel rather than report its numbers under the requested name. A kernel that
accelerates only some ops is skipped for the others too: under `--kernel
avx512` only the Hamming-family ops run (those built on `hamming_distance_256`,
its batch form and top-K: `stress-test` `hamming` and `topk-bench --metric
hamming`). The Rust avx512 kernel runs scalar code for `simhash_block` and
`or_reduce_256`, and the kernel kind it reports does not depend on the op, so
`stress-test` skips `simhash` and `or_reduce` under `avx512` before it asks the
dispatcher, writing no cell and one stderr skip line per op that names this
reason. `topk-bench --metric jaccard` dispatches no kernel and labels its one
pass `scalar`, so it writes no `avx512` cell under any `--kernel`.

**B-4: One file per run unit.** `stress-test` writes one file per op;
`topk-bench`, `ml-bench`, `catalog-bench`, `fdc-bench` and `product-bench.py`
each write one file per run.

**B-5: Provenance in every file.** Every file records `schema_version`,
`date` and enough provenance to cite it: `hardware_tag` for the math
executables, plus `commit_sha` (stress, catalog, fdc), `seed` (stress, topk,
ml) and `git_sha` with binary version and SHA-256 (product).

**B-6: The result bundle.** `submit-results.sh`, run from any directory,
changes into `apps/moot-math-speedtest/` and writes the bundle
`results/<UTC date>-<hardware tag>/` there. The hardware tag is detected from
the CPU (or given with `--tag`) and reduced to `[A-Za-z0-9_-]`, falling back to
`unknown`. The bundle holds:

| File | Producer |
|---|---|
| `hamming_topk-rust.json`, `hamming_topk-swift.json` | `topk-bench` (Hamming only; the bundle runner does not run the Jaccard variant) |
| `hamming-<lang>.json`, `simhash-<lang>.json`, `or_reduce-<lang>.json` | `stress-test`, given the bundle directory as `--out` |
| `substrate_ml-rust.json`, `substrate_ml-swift.json` | `ml-bench` |
| `catalog-rust.json`, `catalog-swift.json` | `catalog-bench`, against `docs/validation/substrate_math_performance/test-harness/vectors` |
| `fdc-rust.json`, `fdc-swift.json` | `fdc-bench` |
| `product.json` | `product-bench.py`, only when a product binary is given or found |
| `system-report.txt` | uname, git HEAD and short status, Swift and Rust toolchain versions, CPU and memory |
| `SUBMISSION.md` | a template the submitter fills in with hardware details |

A failing math executable is reported as `FAILED` and the bundle is left
incomplete; the runner continues with the next math executable. This holds
for the ten math executable runs only. A failure of the product probe aborts
the runner before `system-report.txt` and `SUBMISSION.md` are written
(§ 9 item 5).

## § 6: Error model (conceptual)

| Category | Trigger | Recovery posture |
|---|---|---|
| Usage error | unknown flag, missing flag value, unknown op, kernel, metric, primitive or `ml-bench` algorithm, invalid seed or list, conflicting flags | exit 2 with a usage or diagnostic line on stderr; nothing written |
| Conformance prerequisite failure | `catalog-bench`: a primitive fails its vectors before or during timing | abort with non-zero exit; nothing written |
| Missing artifacts | `fdc-bench`: classifier artifacts unavailable | abort, exit 1 |
| Output failure | the output directory or file cannot be created or written | abort with exit 1 |
| Product failure | binary missing, port in use, daemon exits early or does not listen within 120 s, an MCP call returns an error | abort with non-zero exit; the daemon is terminated and the temporary estate deleted |

The ports differ in some stderr text (for example the invalid-seed message and
the `ml-bench` usage listing of algorithm names); the INTERFACE records each
case. The exit statuses above hold in both ports.

## § 7: Conformance requirements

**C-1:** Both packages build through the repository Makefile:

```sh
make build-one DIR=apps/moot-math-speedtest/swift-bench
make build-one DIR=apps/moot-math-speedtest/rust-bench
```

`make build-one` is the command that proves each port builds every
executable. `BenchPathsTests` and the tests in `rust-bench/src/*/tests.rs` cover
results paths and the estate and platform labels. The fdc output write tests
and the shared fdc workload test call the lane libraries directly; the
failure-parity suites also exercise built executables (INTERFACE § 5). These tests do not prove a benchmark measures correctly. The make runner enters
the crate directory before invoking cargo, so rustup honours
`rust-bench/rust-toolchain.toml` and the Rust build uses the pinned nightly
with the SIMD kernel.

**C-2:** For each executable, the flag set and the output `schema_version`
are the same in both ports (see the INTERFACE flag tables).

**C-3:** For the same seed, flags and grid, the two ports emit the same cell
set (the same `(kernel, batch_size, mode)`, `(kernel, n, k)` or
`(algorithm, params)` keys), so files can be joined cell by cell. The
default kernel set is each port's own registry rule (INTERFACE, `stress-test`
*Default kernels*): with the Rust `simd-nightly` feature both ports sweep
`scalar` then `simd`; without it Rust emits `scalar` alone (§ 9 item 2). `neon`,
`metal` and `avx512` cells are produced only under an explicit `--kernel neon`,
`--kernel metal` or `--kernel avx512` (Rust, Hamming-family ops only, B-3), so
they are outside C-3's default comparison.

**C-4:** A new result field, op, algorithm or schema version lands in both
ports and in `apps/moot-math-speedtest/SCHEMA.md` in the same change.

## § 8: Out of scope

- Bit-identity of primitives across ports → the conformance harness under
  `docs/validation/substrate_math_performance/`.
- Retrieval quality, answer quality, payload economics and end-to-end
  throughput → the separate MOOT benchmark program, maintained outside this
  repository.
- The performance methodology gate that consumes these numbers →
  `docs/engineering/SUBSTRATE_PERFORMANCE_GATE.md`.
- Go and Python math ports. Results from such ports appear in one historical
  bundle; the ports are not maintained in this repository.

## § 9: Current behaviour departing from the intended layout

These describe what the code does today.

1. **Default output folder (closed 2026-10-15, ruling R-21).** Without
   `--out`, every executable in both ports writes to
   `apps/moot-math-speedtest/results/<date>-<hardware tag>/`, the tracked
   folder the bundle runner also uses; `ml-bench`, `catalog-bench` and
   `fdc-bench` write one file there, `stress-test` and `topk-bench` one per
   op. Each port has tests asserting the path. The Rust default is fixed from
   `CARGO_MANIFEST_DIR` and the Swift default from the compile-time source
   path, so a binary writes into the tree it was built in.
2. **The bundle runner calls the toolchains directly.** `submit-results.sh`
   invokes `cargo run --release` and `swift build -c release` itself rather
   than through make. When the pinned nightly `nightly-2026-05-16` is not
   installed it builds the Rust executables on stable with
   `--no-default-features`, which is scalar only, and records that mode in its
   console output.
3. **The default kernel list matches between ports (closed 2026-10-24).**
   Without `--kernel`, `stress-test` and `topk-bench` sweep each port's default
   set, which the INTERFACE gives per port: Swift keeps the registry kinds
   `scalar` and `simd`, and Rust sweeps its registry list. With the
   `simd-nightly` feature both ports sweep `scalar` and then `simd`; without it
   Rust emits `scalar` alone. Swift's `neon` (every Apple build) and `metal` (when
   `MetalKernel()` constructs) cells appear only under an explicit
   `--kernel neon` or `--kernel metal`, so the default files of the two ports
   join cell by cell when Rust is built with `simd-nightly`.
4. **Swift failure crashes (closed 2026-10-24).** Both ports exit 1 on a
   failed write of `catalog-bench`, `fdc-bench` and `ml-bench`, with
   `<exe>: cannot write <path>: <reason>` on stderr, and the Rust `ml-bench`
   does the same. Both ports create the parent folder of `--out` for
   `catalog-bench` and `fdc-bench`, and for a file-path `--out` of `ml-bench`.
   Swift `catalog-bench` exits 1 on a missing or unreadable vector file and on
   validation drift during timing, as the Rust port does, and no Swift path in
   these executables traps on these cases.
5. **A product-probe failure aborts the bundle runner.** `submit-results.sh`
   runs under `set -e`, and the `product-bench.py` call is not wrapped the
   way the math executables are. When the probe exits non-zero (port in use,
   daemon failure, an MCP error), the runner stops there: `system-report.txt`
   and `SUBMISSION.md` are not written, and the bundle holds only the math
   results.

---

*End of moot-math-speedtest Specification.*
