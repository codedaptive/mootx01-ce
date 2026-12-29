# MOOT Math Speed Test

This application measures the speed of GeniusLocus substrate primitives and
kernel backends across Swift and Rust. It is a focused substrate speed test,
not the end-to-end memory benchmark suite, which is the separate MOOT
benchmark program, maintained outside this repository.

AI systems and coding agents should begin with [`AGENTS.md`](AGENTS.md).

## Quick start: run + submit on your hardware

```sh
apps/moot-math-speedtest/submit-results.sh
```

That runs the ten math binaries (Rust + Swift × stress + top-K + ML +
catalog + FDC) on your machine, gathers a system report, and bundles everything in
`apps/moot-math-speedtest/results/<date>-<hardware-tag>/` ready to `git add`
and PR. If a release `mootx01` binary is already built, the script also runs
the isolated product-boundary benchmark. Add `--quick` for a smoke test. See the generated
`SUBMISSION.md` inside the bundle for the next steps.

The current published evidence and its claim-by-claim interpretation are in
[`PERFORMANCE.md`](PERFORMANCE.md). Coverage of the cookbook math is recorded
in [`COVERAGE.md`](COVERAGE.md). The dated 1.0.34 archive of the adversarial retrieval
gauntlet retest (not re-run on 1.1) is documented in [`GAUNTLET.md`](GAUNTLET.md).

## Add a new language port

Rust and Swift are the maintained reference ports. A new port must implement
the same operations, inputs, deterministic seeds, timing phases, and output
fields defined in [`METHODOLOGY.md`](METHODOLOGY.md) and
[`SCHEMA.md`](SCHEMA.md). Validate the port against the canonical vectors
before submitting its results. Every port must emit byte-comparable JSON so
the aggregator can join cross-language data without language-specific rules.

## Why this exists

The substrate has multiple kernel backends per platform:

- **Swift:** ScalarKernel, SimdKernel (`import simd`), NeonKernel
  (designed for aarch64; compiled and reachable on every Apple build),
  BnnsKernel (Apple platforms), MetalKernel (GPU)
- **Rust:** ScalarKernel, plus a nightly portable-SIMD kernel
  (`std::simd::u64x4`, gated on `simd-nightly`), and an x86_64 AVX-512
  Hamming kernel (`--kernel avx512`, on CPUs with `avx512f` and
  `avx512vpopcntdq`; it times the Hamming ops only)

Without `--kernel`, both ports measure ScalarKernel and SimdKernel, and Rust
measures ScalarKernel alone without `simd-nightly`. Swift's NeonKernel and
MetalKernel are measured only when named: `--kernel neon` or `--kernel metal`.

All backends are conformance-gated to be **bit-identical** to the scalar
reference (see `docs/validation/substrate_math_performance/`). The
question this tool answers is *which is the fastest on your hardware*.

Results from the community become the inputs to platform-specific
`#if arch(...)` / `#[cfg(target_feature = ...)]` gates in the kernel
dispatch path, so the default backend on each platform is the one that
actually won on real hardware: not the one someone calculated should
win.

## What it measures

| Bin           | What it sweeps                                       |
| ------------- | ---------------------------------------------------- |
| `stress-test` | Every (op, batch_size, mode) cell across the default kernels (`scalar` and `simd` in Swift and in a Rust `simd-nightly` build, `scalar` alone without it), or one kernel with `--kernel` (`--kernel avx512` runs `hamming` only) |
| `topk-bench`  | `hamming_top_k` across K ∈ {1, 4, 10, 32, 100} × N ∈ {256 … 1M} |
| `ml-bench`    | 17 cold-path algorithm groups for the dreaming-daemon math: the 15 SubstrateML algorithms (NMF, FFT, eigenvalue centrality, anomaly detection, …), plus `qid_adjacency_distance` and the GeniusLocusKit decayed-projection maintenance pass (schema `ml-1`) |
| `catalog-bench` | All 31 canonical cookbook/conformance primitives, after a mandatory conformance pass (schema `catalog-1`) |
| `fdc-bench` | Deterministic classifier v4 encode and semantic stages across resolved, unresolved, long, and code inputs (schema `fdc-1`) |
| `product-bench.py` | Resident `mootx01` loopback MCP calls against a disposable estate (schema `product-1`) |
| The separate MOOT benchmark program | End-to-end suite for retrieval, answer quality, payload economics, storage behavior, latency, and throughput, maintained outside this repository |

Each run produces a structured JSON file with:

- Hardware identification (CPU model, core count, RAM, OS)
- Software identification (commit SHA, Swift/Rust toolchain version)
- Per-cell timing (median, p50, p90, p99 from N iterations)

## Running

### Stress-test and top-K through make

`make bench-stress-test` and `make bench-topk` are the entry points for
`stress-test` and `topk-bench` on either port. `BENCH_PORT` selects the port
(`swift`, the default, or `rust`) and `BENCH_ARGS` passes flags to the binary.
Both targets build in release mode.

```sh
make bench-stress-test BENCH_PORT=swift BENCH_ARGS="--op <op> --out x.json"
make bench-stress-test BENCH_PORT=rust BENCH_ARGS="--op <op> --out x.json"
make bench-topk BENCH_PORT=swift
make bench-topk BENCH_PORT=rust
```

`<op>` is `hamming`, `simhash` or `or_reduce`. `stress-test` rejects
`--out <file.json>` unless `--op` names one op. Leave `--out` out to write to
the standard results location.

A relative `--out` path resolves from the repository root for
`BENCH_PORT=swift` and from `apps/moot-math-speedtest/rust-bench/` for
`BENCH_PORT=rust`. Pass an absolute path to write the same file from either
port.

The Rust leg builds with `--features simd-nightly`, which the make targets
pass. That needs the nightly toolchain pinned in
`rust-bench/rust-toolchain.toml`.

### Swift: ml-bench, catalog-bench, fdc-bench

These three binaries have no make target yet, so they run with `swift run`.

```sh
cd apps/moot-math-speedtest/swift-bench
swift run -c release ml-bench     --out ../results/$(date +%Y-%m-%d)-$(uname -m)-swift-ml.json
swift run -c release catalog-bench --vectors ../../../docs/validation/substrate_math_performance/test-harness/vectors --out ../results/$(date +%Y-%m-%d)-$(uname -m)-swift-catalog.json
swift run -c release fdc-bench --out ../results/$(date +%Y-%m-%d)-$(uname -m)-swift-fdc.json
```

### Rust: ml-bench, catalog-bench, fdc-bench

These three have no make target yet. They build the default features, which
leave `simd-nightly` off, so the SIMD kernel is not registered. Add
`--features simd-nightly` to build it in. The make targets above pass that
feature and time the SIMD kernel.

```sh
cd apps/moot-math-speedtest/rust-bench
stamp="$(date +%Y-%m-%d)-$(uname -m)"
cargo run --release --bin ml-bench      -- --out "../results/${stamp}-rust-ml".json
cargo run --release --bin catalog-bench -- --vectors ../../../docs/validation/substrate_math_performance/test-harness/vectors --out "../results/${stamp}-rust-catalog".json
cargo run --release --bin fdc-bench     -- --out "../results/${stamp}-rust-fdc".json
```

### `--quick` mode

Add `--quick` to skip the long sweeps (good for sanity-checking that the
binaries build + run; full sweeps take a few minutes).

## Submitting results

1. Run all ten math binaries on
   a single piece of hardware in one session.
2. Add the JSON files and run conditions to `results/<date>-<hardware-tag>/`.
3. Open a PR with title `bench: <hardware-tag> <date>` (e.g.
   `bench: apple-m3-max 2026-05-29`).
4. Maintainers review submissions against `results/README.md`, the
   inventory of tracked evidence, and cite specific runs when a default
   kernel changes.

## Conformance is separate

The operation-specific suites measure speed only. `catalog-bench` first
requires every canonical vector to pass, then times the real validator path.
Bit-identity of every backend against the scalar reference is verified by the
conformance harness at
`docs/validation/substrate_math_performance/test-harness/`, with four
release-blocking scripts:

- `check-catalog-drift.py`: CRC docs match vector files
- `check-lockstep.py`: Swift/Rust 1:1 type parity
- `check-test-locations.py`: tests live with their source
- `check-harness-builds-clean.sh`: harness rebuilds clean +
                                     31/31 primitives conformance

A backend that wins the benchmark but fails conformance is rejected.

## Decision-doc protocol

When a new kernel backend is proposed, the protocol per
`docs/engineering/SUBSTRATE_PERFORMANCE_GATE.md`:

1. Implement the candidate as a new `SubstrateKernel` conformer.
2. Register it in `kernel_registry` on both ports.
3. Run the catalog prerequisite and all operation-specific suites above on the
   development hardware; include the product boundary when the claim concerns
   user-visible latency.
4. Attach the resulting JSON files to the decision-doc PR.
5. The decision doc cites the JSON file path + commit hash + hardware
   tag in its "measured at" line.
