---
title: moot-math-speedtest Interface
version: 5.1.2
status: active
date: 2026-12-09
description: "Command-line and result-file surface of moot-math-speedtest: every executable's flags, defaults and output schema_version and top-level keys, per port, satisfying MOOT_MATH_SPEEDTEST_SPEC.md."
spec_type: kit
authors: MOOTx01 maintainers
languages: [swift, rust, python, shell]
relates_to:
  - docs/reference/MOOT_MATH_SPEEDTEST_SPEC.md
  - apps/moot-math-speedtest/SCHEMA.md
---

# moot-math-speedtest Interface

The application's public surface is its command lines and the JSON files they
write. The `rust-bench` crate's lib (`publish = false`) exports items for the
crate's own bins only: `BENCH_ESTATE`, `DEFAULT_SEED`, `MEASURE_FULL`,
`MEASURE_QUICK`, `WARMUP_FULL`, `WARMUP_QUICK`, `WriteFailure`,
`cannot_write_message`, `default_output_dir`, `default_output_dir_in`,
`default_output_file`, `fdc_workloads`, `platform_arch`, `write_output_file` and
`write_report`. Behavioural promises are in
`MOOT_MATH_SPEEDTEST_SPEC.md` and are cited here by section. Field-level
detail of each result shape is in `apps/moot-math-speedtest/SCHEMA.md`; where
that document and the code disagree, this document states what the code does.

Everything below is taken from the argument parsers and writers in the code.
Where the two ports differ, both behaviours are given and marked
**Port difference**.

## § 1: Package layout

All paths are under `apps/moot-math-speedtest/`.

| Executable | Swift (`swift-bench/`, package `moot-math-speedtest`) | Rust (`rust-bench/`, crate `moot-math-speedtest` 1.1.0) |
|---|---|---|
| `stress-test` | `Sources/StressTest/main.swift` | `src/bin/stress_test.rs` |
| `topk-bench` | `Sources/TopKBench/main.swift` | `src/bin/topk_bench.rs` |
| `ml-bench` | `Sources/MLBench/main.swift` | `src/bin/ml_bench.rs` |
| `catalog-bench` | `Sources/CatalogBench/main.swift` | `src/bin/catalog_bench.rs` |
| `fdc-bench` | `Sources/FDCBench/main.swift` | `src/bin/fdc_bench.rs` |

Not per port:

- `product-bench.py`: the product-boundary probe (Python 3, standard library).
- `submit-results.sh`: the bundle runner (bash).
- `results/`: tracked historical bundles (SPEC § 4 I-5).

Manifests: `swift-bench/Package.swift` (swift-tools 6.2, macOS 27 floor),
`rust-bench/Cargo.toml`, `rust-bench/rust-toolchain.toml` (pins
`nightly-2026-05-16`).

## § 2: Result shapes

One `schema_version` per executable. Top-level keys are listed in the order
the Rust writer emits them. The Swift writers of `stress-test`, `topk-bench`
and `ml-bench` emit the same order; the Swift writers of `catalog-bench` and
`fdc-bench` encode with sorted keys, so the same key set appears in
alphabetical order.

| Executable | `schema_version` | `op` value |
|---|---|---|
| `stress-test` | `"2"` | `hamming_distance_batch`, `simhash_block_batch` or `or_reduce_batch` |
| `topk-bench` | `"topk-1"` | `hamming_top_k`, or `jaccard_top_k` with `--metric jaccard` |
| `ml-bench` | `"ml-1"` | `substrate_ml` |
| `catalog-bench` | `"catalog-1"` | `canonical_primitive_validation` |
| `fdc-bench` | `"fdc-1"` | `fdc_classifier_v4` |
| `product-bench.py` | `"product-1"` | (no `op` key) |

### `stress-test` — schema `"2"`

```
schema_version, language, op, date, generated_at, hardware_tag, commit_sha,
seed, timing { warmup_ms, measure_ms, quick_mode }, platform { arch, os },
measurements [ { kernel, batch_size, mode, iterations, ns_per_call_min,
                 ns_per_call_mean, ns_per_call_stddev, ns_per_element_min } ]
```

`commit_sha` is the short SHA (`git rev-parse --short HEAD`), or `unknown`.
`mode` is `batched` or `sequential`; `batch_size` sweeps 1, 2, 4, 8, 16, 32,
64, 128, 256.

### `topk-bench` — schema `"topk-1"`

```
schema_version, language, op, date, hardware_tag, seed,
timing { warmup_ms, measure_ms, quick_mode },
measurements [ { kernel, n, k, iterations, ns_per_call_min,
                 ns_per_call_mean, ns_per_call_stddev } ]
```

No `generated_at`, `commit_sha` or `platform`. Jaccard runs report kernel
`scalar` for every cell.

### `ml-bench` — schema `"ml-1"`

```
schema_version, language, op, date, hardware_tag, seed,
timing { warmup_ms, measure_ms, quick_mode },
measurements [ { algorithm, params, iterations, ns_per_call_min,
                 ns_per_call_mean, ns_per_call_stddev } ]
```

`timing` records 50 / 200 ms, or 5 / 20 ms with `--quick`, in both ports.

### `catalog-bench` — schema `"catalog-1"`

```
schema_version, language, op, date, generated_at, hardware_tag, commit_sha,
vector_root, timing { warmup_ms, measure_ms, quick_mode }, platform { arch, os },
measurements [ { primitive, cookbook_section, cases_per_iteration, iterations,
                 ns_per_batch_min, ns_per_batch_mean, ns_per_batch_stddev,
                 ns_per_case_min } ]
```

`commit_sha` is the full SHA (`git rev-parse HEAD`), or `unknown`. Both
registries hold 31 primitives, so a run without `--primitive` emits 31 rows.

Swift writes `platform.os` as the literal `macos`.

### `fdc-bench` — schema `"fdc-1"`

```
schema_version, language, op, date, generated_at, hardware_tag, commit_sha,
classifier_version, data_version, semantic_model_version,
semantic_model_sha256, cold_start_ns, timing { warmup_ms, measure_ms },
quick_mode, measurements [ { operation, workload, bytes, tokens, iterations,
                             ns_per_call_min, ns_per_call_mean,
                             ns_per_call_stddev } ]
```

`quick_mode` is top-level here, not inside `timing`. There is no `platform`
and no `seed`. Workloads: `short_resolved`, `medium_resolved`, `long_mixed`,
`unresolved`, `code`. Operations: `encode`, `encode_anchor_no_record`,
`semantic_candidates_8`, `semantic_decision`.

**Shared workloads:** both ports time the same five workload strings under the
same names, so `bytes`, `tokens` and timings are the same input in both ports.
The texts:

| Workload | Text |
|---|---|
| `short_resolved` | `graph algorithms and information retrieval` |
| `medium_resolved` | `A deterministic local memory system classifies documents, stores fingerprints, and retrieves related evidence with graph centrality and matrix scoring.` |
| `long_mixed` | `The memory substrate combines deterministic classification, bitmap filtering, semantic ranking, graph traversal, temporal scoring, and durable audit records.`, repeated ten times, separated by single spaces |
| `unresolved` | `florble quux zibble wump snarkle` |
| `code` | `fn hamming(a: u64, b: u64) -> u32 { (a ^ b).count_ones() }` |

### `product-bench.py` — schema `"product-1"`

Written with sorted keys and two-space indentation:

```
binary, binary_sha256, binary_version, daemon_startup_ns,
dataset { measured_writes, warmup_writes }, date, generated_at, git_sha,
isolation, measurements { <operation>: { samples, min_ns, mean_ns, p50_ns,
                                         p95_ns, p99_ns, max_ns,
                                         raw_samples_ns } },
platform { machine, processor, python, release, system }, quick_mode,
schema_version
```

Operations: `estate_ping`, `file_memory_impatient`,
`memory_search_relevance`, `recall_precise`, `estate_status`.

## § 3: Command lines

Common rules for the five math executables, both ports:

- Flags are parsed left to right; a later occurrence of a flag replaces an
  earlier one. There are no positional arguments; any token that is not a
  listed flag (or a listed flag's value) is a usage error.
- `--help` and `-h` print the usage line to stderr and exit 2.
- A seed is hexadecimal with an optional `0x` prefix (`ml-bench` also accepts
  `0X`). Default seed `0xCAFEBABEDEADBEEF`.

### `stress-test`

```
stress-test [--seed <0xhex>] [--op <name>] [--kernel <name> | --all]
            [--out <path>] [--quick]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--seed` | hex | `0xCAFEBABEDEADBEEF` | |
| `--op` | `hamming`, `simhash`, `or_reduce` (also `or-reduce`), `all` | `all` | |
| `--kernel` | kernel name | the default sweep (see below); Swift's `neon` and `metal` only when named (Rust: `neon` skipped, `metal` exit 2) | mutually exclusive with `--all` (exit 2) |
| `--all` | none | (implied when `--kernel` is absent) | selects the default sweep (see below) |
| `--out` | path | see below | a path ending in `.json` is one file and requires a single `--op` (exit 2 otherwise); any other path is a directory, created if missing, holding `<op>-<lang>.json` with `<op>` the short name (`hamming`, `simhash`, `or_reduce`) |
| `--quick` | none | off | windows 10 / 40 ms instead of 50 / 200 ms |
| `--help`, `-h` | none | | |

**Port difference (`--kernel` names):** each port parses a fixed set of names.
A name outside that set exits 2 with `unknown kernel: <name>` and writes
nothing. A parsed name is then requested from the dispatcher. If the dispatcher
returns a different kernel, the name is skipped (SPEC § 5 B-3): no cell is
written for it, and stderr gets one line per op, each indented by two spaces
(the default `--op all` prints three). Rust prints
`skipping <name> (<name> requested but dispatcher returned <kind>)`; Swift
prints `skipping <name> (requested but dispatcher returned <kind>)`.
Rust `stress-test` applies one more skip, the avx512 op rule (SPEC § 5 B-3),
before it asks the dispatcher: under `--kernel avx512` an op outside the
Hamming family (`simhash`, `or_reduce`; only `hamming` is in it) writes no cell
and prints, indented by two spaces,
`skipping avx512 for <op> (the avx512 kernel accelerates only Hamming ops; this op would time scalar code)`,
with `<op>` the short name (`simhash` or `or_reduce`, also for `--op or-reduce`).
Because that check comes first, this is the line
printed for those two ops on every host, including the hosts where the
dispatcher returns `scalar` for `avx512`.
`topk-bench` takes the same names. With `--metric hamming` it gives the same
results and prints `skipping <name> (dispatcher returned <kind>)` in both
ports; `hamming_top_k` is a Hamming op, so the avx512 op rule never skips it.
With `--metric jaccard` both ports ignore the parsed kernel and run one
scalar pass whose rows are labelled `scalar`, so `--kernel avx512 --metric
jaccard` writes no `avx512` cell and prints no skip line. An unknown name exits
2 in both ports, whatever the metric. The table gives the result for each name.

| `--kernel` | Swift | Rust |
|---|---|---|
| `scalar` | parsed; cell | parsed; cell |
| `simd` | parsed; cell | parsed; cell only in a `simd-nightly` build, otherwise skipped |
| `neon` | parsed; cell on every Apple build | parsed; always skipped (no Rust kernel) |
| `metal` | parsed; cell only when `MetalKernel()` constructs, otherwise skipped | exit 2, `unknown kernel: metal` |
| `avx512` | parsed; always skipped (no Swift kernel) | parsed; `hamming` (and `topk-bench --metric hamming`) cell only on an x86_64 CPU with `avx512f` and `avx512vpopcntdq`, otherwise skipped; `simhash` and `or_reduce` always skipped by the avx512 op rule |
| `avx2` | parsed; always skipped (no Swift kernel) | parsed; always skipped (no Rust kernel) |

The Rust dispatcher (`PortableKernel::of_kind`,
`packages/libs/SubstrateKernel/rust/src/kernel.rs:436`) returns the `avx512`
kernel only on an x86_64 CPU that reports both `avx512f` and
`avx512vpopcntdq`; on any other CPU or architecture it returns `scalar`, and
the kind check skips the name. That kernel accelerates only its Hamming methods
(`hamming_distance_256`, its batch form and top-K). Its `or_reduce_256` and
`simhash_block` are the scalar code
(`packages/libs/SubstrateKernel/rust/src/kernel_avx512.rs:460-469`), and its
`kind()` takes no op, so the kind check alone would let `simhash` and
`or_reduce` cells time scalar code under the `avx512` label. The avx512 op rule
above skips them instead, so every `avx512` cell Rust writes times AVX-512 code:
`hamming` in `stress-test`, `hamming_top_k` in `topk-bench`.

**Port difference (`--kernel avx512` stderr):** for `simhash` and `or_reduce`
Rust prints the avx512 op rule line and Swift prints its dispatcher line. Both
ports write no cell for those ops, so the cell sets agree; only the stderr text
differs.

**Default kernels (per port):** without `--kernel` (or with `--all`), each port
sweeps the kernels its registry supplies, under the rule for that port. Swift
filters `KernelRegistry.available()` to the kinds `scalar` and `simd`, in
registry order, so a kernel joins the Swift sweep only when its kind is one of
those two. Swift's `neon` and `metal` cells appear only when `--kernel neon` or
`--kernel metal` is passed (`neon` on every Apple build; `metal` when `MetalKernel()`
constructs). Rust sweeps `kernel_registry::available()` unfiltered, so a kernel
registered there joins the Rust sweep. That list is `scalar` and `simd` in a
build with `simd-nightly` and `scalar` alone in a build without it. With
`simd-nightly` the two ports emit the same default cell set (SPEC § 7 C-3,
SPEC § 9 item 3, closed 2026-10-24); without it Rust emits `scalar` cells only.
To measure one kernel, pass `--kernel` to both ports.

Without `--out`, both ports write to
`apps/moot-math-speedtest/results/<date>-<hw>/`, the tracked folder the bundle
runner also uses and the default of every executable (SPEC § 9 item 1). Swift derives it from the source file path
at compile time (`BenchPaths.defaultResultsDir`); Rust from `CARGO_MANIFEST_DIR`.

### `topk-bench`

```
topk-bench [--seed <0xhex>] [--metric <hamming|jaccard>] [--kernel <name>]
           [--n <comma-list>] [--k <comma-list>] [--out <path>] [--quick]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--seed` | hex | `0xCAFEBABEDEADBEEF` | |
| `--metric` | `hamming`, `jaccard` | `hamming` | `jaccard` runs one scalar brute-force pass, labelled `scalar`, and ignores `--kernel`, so `--kernel avx512` writes no `avx512` cell under it |
| `--kernel` | kernel name | the default sweep, the same as `stress-test` (per-port rule under *Default kernels* in the `stress-test` section; SPEC § 9 item 3) | same name sets as `stress-test`, including both port differences |
| `--n` | comma-separated non-negative integers | `256,1024,4096,16384,65536,262144,1048576` | no empty element; an empty list, a negative or non-integer element: `invalid --n list: <value>`, exit 2 |
| `--k` | comma-separated non-negative integers | `1,4,10,32,100` | no empty element; an empty list, a negative or non-integer element: `invalid --k list: <value>`, exit 2 |
| `--out` | file path | see below | always a single file; the parent folder is not created (both ports) |
| `--quick` | none | off | windows 10 / 40 ms; the N and K grid is unchanged |
| `--help`, `-h` | none | | |

Without `--out`, the file is `hamming_topk-<lang>.json` or
`jaccard_topk-<lang>.json` in the same default folder as `stress-test`.

**Lists (both ports):** `--n` and `--k` reject an empty element, an empty list,
and a negative or non-integer element with `invalid --n list: <value>` or
`invalid --k list: <value>`, exit 2.

**Port difference (seed):** an invalid seed prints `invalid seed` in Rust and
the usage line in Swift; both exit 2.

### `ml-bench`

```
ml-bench [--seed <0xhex>] [--algorithm <name>] [--out <path>] [--quick]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--seed` | hex | `0xCAFEBABEDEADBEEF` | |
| `--algorithm` | `anomaly`, `bradley_terry`, `community_detection`, `composite_distance`, `eigenvalue_centrality`, `feature_extractors`, `fft`, `float_simhash`, `info_theory`, `lattice_distance`, `llm_calibration`, `moment_summary`, `nmf`, `random_walks`, `temporal_compression`, `qid_adjacency`, `matrix_decayed_projection`, `all` | `all` | selects a group; the emitted `algorithm` values are finer-grained (for example `anomaly` emits `anomaly_z_score` and `anomaly_modified_z_score`). An unrecognised name prints `unknown algorithm: <name>` and usage, exits 2, and writes nothing |
| `--out` | path | `apps/moot-math-speedtest/results/<date>-<hw>/substrate_ml-<lang>.json` | an existing directory, or a path with no extension, is a directory (created if missing) holding `substrate_ml-<lang>.json`; any other path is the file, and its parent folder is created if missing |
| `--quick` | none | off | windows 5 / 20 ms instead of 50 / 200 ms |
| `--help`, `-h` | none | | |

A flag with no following value (`--seed`, `--algorithm` or `--out` as the last
argument) prints usage and exits 2 in both ports. Unknown flags print
`unknown arg: <flag>` and usage in both ports. A failed write prints
`ml-bench: cannot write <path>: <reason>` and exits 1 in both ports.

**Port difference (usage text):** Rust's usage text lists the algorithm names;
Swift's does not.

### `catalog-bench`

```
catalog-bench --vectors <dir> [--primitive <name>] [--out <path>] [--quick]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--vectors` | directory | **required** (usage, exit 2) | holds `<primitive>.json` vector files; the repository's set is `docs/validation/substrate_math_performance/test-harness/vectors` |
| `--primitive` | a registry name | all 31 primitives | unknown name: `unknown primitive`, exit 2 |
| `--out` | file path | `apps/moot-math-speedtest/results/<date>-<hw>/catalog-<lang>.json` (parent folder created if missing) | |
| `--quick` | none | off | windows 5 / 20 ms instead of 30 / 120 ms |
| `--help`, `-h` | none | | |

Both ports create the parent folder of `--out`. A missing or unreadable vector
file prints `catalog-bench: cannot read <path>: <reason>` and exits 1; a
primitive that drifts during timing prints `catalog-bench: validation drift in
<primitive>` and exits 1; a failed write prints `catalog-bench: cannot write
<path>: <reason>` and exits 1 (SPEC § 9 item 4, closed 2026-10-24).

### `fdc-bench`

```
fdc-bench [--out <path>] [--quick]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--out` | file path | `apps/moot-math-speedtest/results/<date>-<hw>/fdc-<lang>.json` (parent folder created if missing) | |
| `--quick` | none | off | windows 5 / 20 ms instead of 30 / 120 ms |
| `--help`, `-h` | none | | |

Exits 1 with `FDC artifacts unavailable` when the classifier artifacts are
missing. Both ports create the parent folder of `--out`; a failed write prints
`fdc-bench: cannot write <path>: <reason>` and exits 1 (SPEC § 9 item 4, closed
2026-10-24).

### `product-bench.py`

```
python3 product-bench.py --binary <path> --out <path> [--port <n>] [--quick]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--binary` | path to a built `mootx01` | **required** | must be an existing file |
| `--out` | file path | **required** | parent folders are created |
| `--port` | integer | `43873` | must be free on `127.0.0.1` |
| `--quick` | none | off | 30 measured writes and 20 measured reads per operation instead of 120 and 80 |
| `-h`, `--help` | none | | argparse help, exit 0 |

The probe runs `<binary> db create <tmp>/benchmark --no-encrypt`, then
`<binary> serve --db <tmp>/benchmark --http <port>`, and afterwards
`<binary> --version`; it also runs `git rev-parse HEAD`, so it must be started
inside a git checkout. Read operations take 5 warmup calls, the write
operation 1.

### `submit-results.sh`

```
apps/moot-math-speedtest/submit-results.sh [--quick] [--tag <tag>]
                                           [--product-binary <path>]
```

| Flag | Value | Default | Notes |
|---|---|---|---|
| `--quick` | none | off | passed to every executable |
| `--tag` | hardware tag | detected from the CPU | reduced to `[A-Za-z0-9_-]`; empty becomes `unknown` |
| `--product-binary` | path | a release `mootx01` build in the sibling app, if present | without one, the product probe is skipped |

Any other argument prints `unknown arg` and exits 2. The bundle layout is
SPEC § 5 B-6. The runner builds and runs the executables with cargo and
SwiftPM directly, using the pinned nightly when installed and stable
`--no-default-features` otherwise (SPEC § 9 item 2).

## § 4: Errors

The executables report errors through exit status and a stderr line. There
is no error type in the public surface; the categories are SPEC § 6.

| Exit status | Meaning |
|---|---|
| 0 | the file was written |
| 1 | runtime failure. `stress-test` and `topk-bench`, both ports: the output folder or file cannot be created or written. `ml-bench` and `fdc-bench`, both ports: the output cannot be written (`<exe>: cannot write <path>: <reason>`); `fdc-bench` also when the FDC artifacts are unavailable (`FDC artifacts unavailable`). `catalog-bench`, both ports: a vector file is missing or unreadable (`catalog-bench: cannot read <path>: <reason>`), a primitive fails its conformance check before timing, or it drifts during timing (`catalog-bench: validation drift in <primitive>`), or the output cannot be written (`catalog-bench: cannot write <path>: <reason>`). `product-bench.py`: any uncaught Python exception, for example the port is in use, the daemon exits early or does not listen, or an MCP call returns an error |
| 2 | usage error, including an unknown `ml-bench` `--algorithm` (`unknown algorithm: <name>`, nothing written) and `product-bench.py` given a `--binary` that does not exist |

## § 5: Conformance test entry points

Run from the repository root, through make only:

```sh
make build-one DIR=apps/moot-math-speedtest/swift-bench
make build-one DIR=apps/moot-math-speedtest/rust-bench
```

`make build-one` proves that each port builds every executable (SPEC § 7 C-1).
`BenchPathsTests` (Swift) and the tests in `rust-bench/src/*/tests.rs` cover
results paths and the estate and platform labels. The fdc `--out` tests call
the lane-library write functions directly without an FDC workload. Swift
`BenchPathsTests.ReportWriteTests` holds two real-file tests,
`fdcBenchCreatesMissingOutParent` and `fdcBenchUnwritableOutMessageNamesPath`, and
two stub-writer tests. The stub-writer tests in both ports (Rust:
`rust-bench/tests/failure_parity.rs`) test the exit mapping by calling Swift
`writeReport` and Rust `write_report` with a stub writer. The Rust real-file twins,
`fdc_bench_creates_missing_out_parent` and
`fdc_bench_unwritable_out_message_names_path`, call `write_output_file` on real
scratch files in `rust-bench/tests/integration/fdc_bench.rs` (the `integration` test
group: `make test-one DIR=apps/moot-math-speedtest/rust-bench GROUP=integration`).
`fdcCodeWorkloadMatchesAcrossPorts` (Swift `BenchPathsTests.FDCWorkloadsTests`)
and `fdc_code_workload_matches_across_ports` (`failure_parity.rs`) call the
shared fdc workload table. The other failure-parity and kernel-sweep cases in
`swift-bench/Tests/Integration/BenchFailureTests` (the Swift `integration` group:
`make test-one DIR=apps/moot-math-speedtest/swift-bench GROUP=integration`)
and the modules under `rust-bench/tests/integration/` run built executables. fdc-bench's
binary tests (`fdcBenchUnwritableOutExitsOne` / `fdc_bench_unwritable_out_exits_one`,
`fdcBenchReportNamesExactlyTheSharedWorkloads` /
`fdc_bench_report_names_exactly_the_shared_workloads`) pin that it exits with the
write seam's code and that its report names exactly the shared workload table; the stress-test and
catalog-bench `platform.arch` tests run the built executables likewise. The timing
code has no unit tests.

The fdc writers are lane-internal support, not part of the CLI or JSON surface:

- Swift `writeReportFile` creates the parent folder and missing ancestors, then
  writes data atomically. Rust `write_output_file` creates parent directories and
  writes the contents unchanged without atomic replacement.
- Swift `cannotWriteMessage` and Rust `cannot_write_message` format
  `<tool>: cannot write <path>: <error>` without a trailing newline.
- Swift `writeReport` and Rust `write_report` take the writer as a parameter
  (fdc-bench passes `writeReportFile` / `write_output_file`). A failed write
  returns `ReportWriteFailure` / `WriteFailure` with exit code 1 and the
  `cannot write` diagnostic, and fdc-bench exits with that code.
- Swift `fdcWorkloads` and Rust `fdc_workloads()` hold the fdc-bench input texts
  as (name, text) pairs in run order, with the same entries in both ports;
  fdc-bench times this table.

The CLI, JSON shapes, messages and exit codes are unchanged. The Rust build uses
the toolchain pinned in `rust-bench/rust-toolchain.toml` because the make runner
enters the crate directory before invoking cargo.

## § 6: Examples

A bundle for the current machine, both ports, plus the product probe:

```sh
apps/moot-math-speedtest/submit-results.sh --product-binary <path-to-mootx01>
```

A single op from a built `stress-test`, to an explicit file:

```sh
stress-test --op hamming --kernel scalar --out /tmp/hamming-scalar.json
```

---

*End of moot-math-speedtest Interface.*
