# Benchmark Framework

Empirical kernel benchmark sweep for the GeniusLocus substrate. Every
candidate kernel that's compiled in gets measured here, across every
(op, batch_size, mode) cell. Decision docs cite specific runs of this
framework instead of paper estimates.

## Evidence layers

The current evidence deliberately separates five questions:

1. `catalog-bench` proves that all 31 canonical primitives validate in each
   port, then times the validator-shaped workload for broad regressions.
2. `stress-test`, `topk-bench`, and `ml-bench` measure operation-shaped math
   without product transport or storage.
3. `fdc-bench` measures the current deterministic classifier v4 and semantic
   model paths, which are newer than the canonical primitive catalog.
4. `product-bench.py` measures a built `mootx01` binary over resident loopback
   MCP against a disposable estate, preserving raw samples and percentiles.
5. The gauntlet of the separate MOOT benchmark program, maintained outside
   this repository, measures retrieval quality and latency through the product
   MCP boundary on a deterministic adversarial corpus. The current CE evidence
   reruns MOOT only.

These layers are not interchangeable. Catalog per-case time includes
comparison and CRC work over pre-parsed cases; a microbenchmark does not establish product latency;
and a 120-row product run does not establish 1M-row scaling. The current
claim-by-claim interpretation is in `PERFORMANCE.md`.

The gauntlet adds recall@k, MRR, exact returned-content completeness,
distractor contamination, mean latency, and P95 latency at 1,040 records. A
DegeneracyGuard refuses a run when distinct probe queries do not produce a
healthy ranking. Its full query run reuses the already loaded and dreamed
scratch estate, so it is not an ingest benchmark. Details and provenance are in
`GAUNTLET.md` and the published evidence bundle.

## Candidate protocol

The methodology gate (see
`docs/engineering/SUBSTRATE_PERFORMANCE_GATE.md`)
requires every kernel candidate to be implemented and measured, not
rejected on paper. A measured claim takes the form
"measured at N ns/call on `<hardware>` `<date>`, commit `<sha>`,
M times slower than SimdKernel."

When a new candidate is proposed, the protocol is:

1. Implement the candidate as a new `SubstrateKernel` conformer.
2. Register it in `kernel_registry` (Rust:
   `docs/validation/substrate_math_performance/test-harness/rust/src/harness/kernel_registry.rs`;
   Swift: `docs/validation/substrate_math_performance/test-harness/swift/Sources/Harness/Core/KernelRegistry.swift`).
3. Run `stress-test --kernel <name>` on the dev hardware, so the candidate is
   measured by name in both ports. Caveats states which kernels each port's
   default sweep includes.
4. Attach the resulting JSON files to the decision-doc PR.
5. The decision doc cites the JSON file path + commit hash + hardware
   tag in its "measured at" line.

## Running

From the repository root, through make (both legs build in release mode;
README.md "Running" covers `BENCH_PORT`, `BENCH_ARGS` and how a relative
`--out` resolves):

```
make bench-stress-test BENCH_PORT=rust  BENCH_ARGS="[flags]"
make bench-stress-test BENCH_PORT=swift BENCH_ARGS="[flags]"
```

### Flags

| Flag | Default | Meaning |
|---|---|---|
| `--seed <0xhex>` | `0xcafebabedeadbeef` | RNG seed; identical runs reproduce |
| `--op <name>` | `all` | `hamming`, `simhash`, `or_reduce`, or `all` |
| `--kernel <name>` | (absent: the default sweep) | Single-kernel run; mutually exclusive with `--all` |
| `--all` | implicit when `--kernel` absent | The default sweep; Caveats gives each port's rule |
| `--out <path>` | standard location | Either a directory or a `.json` path |
| `--quick` | full budget | 10ms warmup + 40ms measure per cell (use for iteration, not for publishable numbers) |

### Output location

When `--out` is omitted, the binary writes to:

```
apps/moot-math-speedtest/results/{YYYY-MM-DD}-{hardware-slug}/
  {prefix}-{language}.json
```

`{prefix}` is the binary's output prefix (`SCHEMA.md`, "Naming the output file").
`{hardware-slug}` is generated from `sysctl machdep.cpu.brand_string`
on macOS, `/proc/cpuinfo` on Linux. Examples: `apple-m3-max`,
`apple-m5-max`, `arm-neoverse-n2`, `intel-xeon-platinum-8480cl`.

The `results/` directory is tracked in git for known-hardware
reference snapshots; individual contributors' submissions land
under `apps/moot-math-speedtest/results/{date}-{hardware-tag}/`. The
expectation is small files (one JSON per (op, language)), not
binary dumps. Specific numbers that matter end up cited in
decision docs.

### Time budget

A full sweep at default timing (50ms warmup + 200ms measure per cell)
runs in roughly:

```
ops * batch_sizes * modes * kernels * (warmup + measure)
= 3 * 9 * 2 * N * 250ms
= 13.5 * N seconds
```

For N=2 (scalar + simd) that's ~27 seconds per language, ~55 seconds
total. Each new kernel adds ~14 seconds.

Use `--quick` for ~5x faster iteration when developing a candidate;
switch back to full timing for the run cited in the decision doc.

## Output schema (v2)

One JSON file per (op, language). The kernels swept for that op (the default
sweep, or the one kernel named by `--kernel`) are in the `measurements` array. Top-level fields capture provenance:

```json
{
  "schema_version": "2",
  "language": "rust",
  "op": "or_reduce_batch",
  "date": "2026-05-18",
  "generated_at": "2026-05-18T02:04:26Z",
  "hardware_tag": "apple-m5-max",
  "commit_sha": "<sha>",
  "seed": "0xcafebabedeadbeef",
  "timing": {
    "warmup_ms": 50,
    "measure_ms": 200,
    "quick_mode": false
  },
  "platform": { "arch": "aarch64", "os": "macos" },
  "measurements": [
    {
      "kernel": "scalar",
      "batch_size": 256,
      "mode": "batched",
      "iterations": 35272,
      "ns_per_call_min": 1000,
      "ns_per_call_mean": 1103,
      "ns_per_call_stddev": 451,
      "ns_per_element_min": 3.906
    },
    ...
  ]
}
```

### Key fields

- `ns_per_call_min`: best observed wall-clock for one call. The
  most useful "is this kernel fast" number; tail noise gets filtered
  to the mean+stddev.
- `ns_per_call_mean`, `ns_per_call_stddev`: distribution of
  samples; large stddev means the measurement is noisy and worth
  re-running.
- `ns_per_element_min`: `ns_per_call_min / batch_size`. The cross-
  over point between two kernels is where this number is equal;
  below that point, the higher per-call-overhead kernel loses.
- `iterations`: how many samples the measurement loop collected.
  Low iterations (< 100) on a slow op means the measure window
  was too short.

## Adding a new candidate kernel

The candidate matrix:

| Candidate | Swift | Rust | Status |
|---|---|---|---|
| ScalarKernel | ✓ | ✓ | Always-on reference |
| SimdKernel (portable SIMD) | ✓ | ✓ (nightly, `simd-nightly` feature) | Default on arm64 (Rust: only in a `simd-nightly` build) |
| NeonKernel (NEON-specific, via `import simd`) | ✓ (`--kernel neon` reaches it on every Apple build; the registry lists it on aarch64 only, outside the Swift default sweep either way) | n/a | Registered; measured only with `--kernel neon` (`stress-test`, `topk-bench`), not by the default sweep |
| MetalKernel (GPU) | ✓ | n/a | Registered only when `MetalKernel()` constructs; measured only with `--kernel metal` (`stress-test`, `topk-bench`), not by the default sweep |

Rust is for non-Apple ports. Apple-specific kernels (Metal) are Swift-only;
the Rust registry notes this in a comment
(`docs/validation/substrate_math_performance/test-harness/rust/src/harness/kernel_registry.rs:10-12`)
rather than shimming through bindgen.

To add a new candidate (call it `FooKernel`):

1. Add the implementation next to the existing kernel code: in
   `packages/libs/SubstrateKernel/rust/src/` for Rust, and in
   `packages/libs/SubstrateKernel/Sources/SubstrateKernel/` for Swift.
   Make it a `SubstrateKernel` conformer. The Swift bench does not link
   SubstrateKernel, so the Swift kernel also needs its copy under
   `docs/validation/substrate_math_performance/GeniusLocusReference/`
   (the `glref-swift-PortableKernel*.swift` files).
2. Add a `KernelKind` variant for it. Rust: the enum in
   `packages/libs/SubstrateKernel/rust/src/kernel.rs`, with its
   `parse()` and `as_str()` arms. Swift: the enum in
   `packages/libs/SubstrateKernel/Sources/SubstrateKernel/PortableKernel.swift`,
   and the matching enum in
   `docs/validation/substrate_math_performance/GeniusLocusReference/glref-swift-PortableKernel.swift`,
   which is the one the Swift bench reads.
3. Wire it in `PortableKernel::of_kind` in
   `packages/libs/SubstrateKernel/rust/src/kernel.rs` (Rust), and in
   `PortableKernel.kernel(of:)` in both Swift files named in step 2.
   Return the new kernel when asked by kind, and fall through to
   ScalarKernel on platforms that do not have it.
4. Register it in `kernel_registry::available()`
   (`docs/validation/substrate_math_performance/test-harness/rust/src/harness/kernel_registry.rs`)
   or `KernelRegistry.available()`
   (`docs/validation/substrate_math_performance/test-harness/swift/Sources/Harness/Core/KernelRegistry.swift`).
   Gate on `#[cfg(feature = "...")]` in Rust, or an `#if` predicate in
   Swift, if the kernel is not unconditionally available.
5. Add a dispatcher selection test in each language that asserts the
   kind resolves to itself. Swift: `kernel(of: .foo).kind == .foo`,
   following `packages/libs/SubstrateKernel/Tests/SubstrateKernelTests/PortableKernelTests.swift`
   (lines 88-97) and `packages/libs/SubstrateKernel/Tests/SubstrateKernelTests/NeonHamming256Tests.swift` (lines 35-41 and 51-72).
   Rust: `of_kind(KernelKind::Foo).kind() == KernelKind::Foo`, following
   `of_kind_scalar_returns_scalar` in
   `packages/libs/SubstrateKernel/rust/src/kernel.rs` (lines 513-529).
   For a conditional kernel, gate the Rust test like the Rust SIMD test
   (`kernel.rs:523-528`, `#[cfg(feature = "simd-nightly")]`), and list the
   Swift test only when `MetalKernel` constructs, as the Metal entry in
   `NeonHamming256Tests.swift` (lines 35-41) does. The Swift SIMD test is
   ungated. These tests live in SubstrateKernel, which is another zone, so
   the lane that owns it adds them.
6. Pass conformance: every kernel must produce byte-identical output
   to ScalarKernel for the existing test vectors. The harness
   `validate-vectors --kernel foo <vectors>.json` runs the
   conformance gate.
7. Run `stress-test --kernel <name>` and commit the resulting JSON snapshot
   reference in the decision doc.

Once steps 2 and 3 are done, `--kernel <name>` reaches the kernel: the name
parses and `of_kind` / `kernel(of:)` returns it. `--kernel` never consults
the registry. Registration in step 4 changes the default sweep by port: in Swift
a kernel joins it only if its kind is `scalar` or `simd`; in Rust a kernel
registered in `kernel_registry::available()` joins it. Registration does not
change default selection; see Caveats.

## How decision docs cite results

Inside a decision record, a citation looks like:

```
Measured at apple-m5-max on 2026-05-18, commit <sha>:
- ScalarKernel or_reduce_batch bs=256: 1000 ns/call
- SimdKernel  or_reduce_batch bs=256: 458 ns/call (2.2x faster)

Full sweep: apps/moot-math-speedtest/results/2026-05-18-apple-m5-max/
            or_reduce-rust.json
```

Anyone with the same hardware can re-run `stress-test --seed
0xcafebabedeadbeef --op or_reduce` at the same commit and produce a
byte-identical output (modulo timing noise). The reproducibility is the
point.

## Top-K benchmark

A parallel binary, `topk-bench`, writes to the same
`apps/moot-math-speedtest/results/{date}-{hw}/` directory but emits a
distinct schema (`topk-1`) and is not part of the recurring
stress-test sweep. It measures `hamming_top_k` latency across K and N;
`SCHEMA.md` defines its output and `results/2026-05-22-apple-m5-max`
holds the cross-language baseline.

## Caveats

**Timing noise is real.** On a busy macOS machine with Slack and
Chrome running, ns_per_call_min can swing 20-30%. For decision-doc
citations, run the sweep on a quiet machine, prefer ns_per_call_min,
and confirm with a second run if the speedup margin is under 1.5x.

**Per-element timing is best-case.** `ns_per_element_min` divides the
min observed call by the batch size. It's the right metric for
"what is the asymptotic per-element cost when the kernel is hot,"
but it ignores per-call overhead. For the crossover question
(at what batch size does kernel A beat kernel B), compare
`ns_per_call_min` curves across batch sizes.

**Cargo incremental cache can confuse negative tests.** If a test
starts failing mysteriously after you've been swapping kernel code
in and out for negative-testing the dispatcher, run `cargo clean`
before assuming the test is wrong.

**The default sweep is set per port. Production picks one by priority.**
Without `--kernel`, `stress-test` and `topk-bench` sweep the default set of each
port. Swift filters `KernelRegistry.available()` to the kinds `scalar` and
`simd`, in registry order, so Swift's `neon` and `metal` are measured only under
`--kernel neon` or `--kernel metal`. Rust sweeps `kernel_registry::available()`
unfiltered: `scalar` and `simd` in a `simd-nightly` build, `scalar` alone without
it. A kernel registered in Rust's `kernel_registry` therefore joins the Rust
default sweep.
With `--kernel <name>` the harness runs that one kernel, and skips it if its
dispatcher returns a different kind. With `--kernel avx512` it runs only the
Hamming-family ops (`hamming` in `stress-test`, `hamming_top_k` in
`topk-bench`): the Rust avx512 kernel runs scalar code for `simhash_block` and
`or_reduce_256`, so Rust `stress-test` skips `simhash` and `or_reduce` under
that name with a stderr line and writes no cell for them (SPEC § 5 B-3).
Production default selection
is `kernelForCurrentPlatform()` (Swift) or `PortableKernel::for_current_platform()`
(Rust). Each walks a priority list and takes the first kind that is
available and admitted. Swift returns SimdKernel on arm64 and ScalarKernel
elsewhere. Rust returns SimdKernel on aarch64 only in a `simd-nightly`
build, and ScalarKernel otherwise. Metal and NEON are never chosen by
default. Admission is recorded in DECISION_HAMMING_BACKENDS_2026-05-17
and DECISION_PHASE_2_FINAL_SELECTION_2026-05-18.

Adding a candidate does not change this. Once steps 2 and 3 are done, the
new kernel is reachable with `--kernel <name>`, which never consults the
registry. Registration joins the default sweep as stated above, which is not
default selection. It becomes the default only if it is added to the selection
list and admitted.
