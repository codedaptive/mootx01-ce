# moot-math-speedtest output schema

Every moot-math-speedtest port (Rust, Swift, Go, Python, anything else)
emits results in one of the schema families below. Tooling that ingests
results (decision-doc citations,
default-kernel-selection scripts) treats these as a hard contract:
*every field is required*, *no unknown fields*, *types must match
exactly*. If your new port can't produce these shapes byte-for-byte,
the result file will be rejected.

---

## Schema `topk-1`: `topk-bench` output

Produced by the `topk-bench` binary. Sweeps `hamming_top_k` across
K ∈ {1, 4, 10, 32, 100} × N ∈ {256, 1024, 4096, 16384, 65536, 262144,
1048576} for the default kernels (`scalar` and `simd` in Swift and in a Rust
`simd-nightly` build, `scalar` alone without it), or the one kernel named by
`--kernel`. With `--metric jaccard` the same
sweep runs the brute-force Jaccard scan (`op` `"jaccard_top_k"`,
cookbook §8.21); Jaccard has no kernel op (the product serves it from
the brute-force engine only) so every jaccard measurement reports
kernel `"scalar"`.

```json
{
  "schema_version": "topk-1",
  "language": "rust",
  "op": "hamming_top_k",
  "date": "2026-05-22",
  "hardware_tag": "apple-m5-max",
  "seed": "0xcafebabedeadbeef",
  "timing": {
    "warmup_ms": 50,
    "measure_ms": 200,
    "quick_mode": false
  },
  "measurements": [
    {
      "kernel": "scalar",
      "n": 256,
      "k": 1,
      "iterations": 122587,
      "ns_per_call_min": 1458,
      "ns_per_call_mean": 1599,
      "ns_per_call_stddev": 357
    }
    /* ... one entry per (kernel, n, k) cell */
  ]
}
```

### Field-by-field

| Field | Type | Required | Constraint |
|---|---|---|---|
| `schema_version` | string | yes | exactly `"topk-1"` |
| `language` | string | yes | implementer chooses (`"rust"`, `"swift"`, `"go"`, `"python"`, etc.) |
| `op` | string | yes | `"hamming_top_k"`, or `"jaccard_top_k"` for `--metric jaccard` runs (all-scalar) |
| `date` | string | yes | `YYYY-MM-DD` of the run |
| `hardware_tag` | string | yes | short identifier, e.g. `"apple-m5-max"`, `"graviton4-c8g"`. No spaces. |
| `seed` | string | yes | hex with `0x` prefix, e.g. `"0xcafebabedeadbeef"`. Determines random-input generation. |
| `timing.warmup_ms` | int | yes | warmup window before measurement begins (ms) |
| `timing.measure_ms` | int | yes | measurement window (ms) |
| `timing.quick_mode` | bool | yes | true if `--quick` flag was passed |
| `measurements` | array | yes | one object per (kernel, n, k) cell |
| `.kernel` | string | yes | e.g. `"scalar"`, `"simd"`, `"neon"`, `"bnns"`, `"metal"`: see [Kernel naming](#kernel-naming) |
| `.n` | int | yes | dataset size |
| `.k` | int | yes | top-K |
| `.iterations` | int | yes | how many calls were averaged |
| `.ns_per_call_min` | int | yes | minimum observed wall-clock time in nanoseconds |
| `.ns_per_call_mean` | int | yes | mean observed wall-clock time in nanoseconds |
| `.ns_per_call_stddev` | int | yes | std-dev of observed times in nanoseconds |

### Default sweep grid

| Parameter | Values |
|---|---|
| `n` | 256, 1024, 4096, 16384, 65536, 262144, 1048576 |
| `k` | 1, 4, 10, 32, 100 |

`--quick` mode shortens the timing window only (10ms warmup / 40ms
measure); the N/K grid above is swept in both quick and full mode. Do not
shrink the grid for `--quick`: doing so changes the cell set and breaks
the cross-language join.

---

## Schema `2`: `stress-test` output

Produced by the `stress-test` binary. Sweeps a single op
across batch sizes and modes for the default kernels (`scalar` and `simd` in
Swift and in a Rust `simd-nightly` build, `scalar` alone without it), or the
one kernel named by `--kernel`.

```json
{
  "schema_version": "2",
  "language": "rust",
  "op": "hamming_distance_batch",
  "date": "2026-05-18",
  "generated_at": "2026-05-18T03:11:13Z",
  "hardware_tag": "apple-m5-max",
  "commit_sha": "39cef1d",
  "seed": "0xcafebabedeadbeef",
  "timing": {
    "warmup_ms": 50,
    "measure_ms": 200,
    "quick_mode": false
  },
  "platform": {
    "arch": "aarch64",
    "os": "macos"
  },
  "measurements": [
    {
      "kernel": "scalar",
      "batch_size": 1,
      "mode": "batched",
      "iterations": 4378250,
      "ns_per_call_min": 3,
      "ns_per_call_mean": 14,
      "ns_per_call_stddev": 33,
      "ns_per_element_min": 3.0
    }
    /* ... one entry per (kernel, batch_size, mode) cell */
  ]
}
```

### Field-by-field

Same as `topk-1` for the common fields. Differences:

| Field | Type | Required | Constraint |
|---|---|---|---|
| `schema_version` | string | yes | exactly `"2"` |
| `op` | string | yes | one of: `"hamming_distance_batch"`, `"simhash_block_batch"`, `"or_reduce_batch"` (the emitted op-field token; the `--op` CLI flag accepts the short forms `hamming`, `simhash`, `or_reduce`) |
| `generated_at` | string | yes | ISO-8601 UTC timestamp |
| `commit_sha` | string | yes | git SHA (short form: 7 chars OK) of the repo at run time |
| `platform.arch` | string | yes | `"aarch64"` or `"x86_64"`. Lower-case, no underscores other than what's shown. |
| `platform.os` | string | yes | `"macos"`, `"linux"`, `"windows"` |
| `measurements[].batch_size` | int | yes | dataset size for this cell |
| `measurements[].mode` | string | yes | `"batched"` (the trait's batched method) or `"sequential"` (an explicit N-call loop of the pair-at-a-time op) |
| `measurements[].ns_per_element_min` | float | yes | min observed time per element (ns); for `mode == "sequential"` this MAY equal `ns_per_call_min` |

### Default batch grid

| Parameter | Values |
|---|---|
| `batch_size` | 1, 2, 4, 8, 16, 32, 64, 128, 256 |
| `mode` | `"batched"`, `"sequential"` |

---

## Schema `ml-1`: `ml-bench` output

Produced by the `ml-bench` binary. Sweeps the 17 cold-path algorithm
groups across realistic input sizes: the 15 **SubstrateML**
cold-path / dreaming-daemon algorithms, plus `qid_adjacency_distance`
and the GeniusLocusKit `matrix_decayed_projection` maintenance pass.
The measurements inform the dreaming-daemon schedule and default-backend
selection (see the performance methodology gate).

```json
{
  "schema_version": "ml-1",
  "language": "rust",
  "op": "substrate_ml",
  "date": "2026-05-29",
  "hardware_tag": "apple-m5-max",
  "seed": "0xcafebabedeadbeef",
  "timing": {
    "warmup_ms": 50,
    "measure_ms": 200,
    "quick_mode": false
  },
  "measurements": [
    {
      "algorithm": "nmf_factorize",
      "params": "m=64,n=64,rank=8",
      "iterations": 14,
      "ns_per_call_min": 1400916,
      "ns_per_call_mean": 1450000,
      "ns_per_call_stddev": 35000
    }
    /* ... one entry per (algorithm, params) cell, 95 total */
  ]
}
```

### Field-by-field

| Field | Type | Required | Constraint |
|---|---|---|---|
| `schema_version` | string | yes | exactly `"ml-1"` |
| `language` | string | yes | `"rust"`, `"swift"`, `"go"`, `"python"`, or `"<your-port>"` |
| `op` | string | yes | exactly `"substrate_ml"` (literal: distinguishes from topk-1/stress-2) |
| `date` | string | yes | ISO date `YYYY-MM-DD` UTC of the run |
| `hardware_tag` | string | yes | see Kernel naming → Hardware tag below |
| `seed` | string | yes | hex `0x...` 16 chars, matches `--seed` argument |
| `timing.warmup_ms` | int | yes | `50` for normal, `5` for `--quick` |
| `timing.measure_ms` | int | yes | `200` for normal, `20` for `--quick` |
| `timing.quick_mode` | bool | yes | `true` ↔ `--quick` was passed |
| `measurements` | array | yes | exactly one entry per `(algorithm, params)` cell |
| `measurements[].algorithm` | string | yes | one of the algorithm names in the grid below (17 groups, 27 names) |
| `measurements[].params` | string | yes | free-form size/params tag, e.g. `"n=1024"`, `"m=64,n=64,rank=8"` |
| `measurements[].iterations` | int | yes | how many calls fit in the measurement window |
| `measurements[].ns_per_call_min` | int | yes | minimum wall-ns/call seen |
| `measurements[].ns_per_call_mean` | int | yes | mean wall-ns/call |
| `measurements[].ns_per_call_stddev` | int | yes | stddev of wall-ns/call |

### Canonical sweep grid (17 algorithm groups, 95 cells)

| Algorithm name(s) | Sweep axis | Cells |
|---|---|---|
| `anomaly_z_score`, `anomaly_modified_z_score` | `n ∈ {100, 1k, 10k, 100k}` | 8 |
| `bradley_terry_observe`, `bradley_terry_observe_batch` | `items ∈ {10, 100, 1000}` | 6 |
| `community_detection` | `n ∈ {50, 200, 1000}` | 3 |
| `composite_distance` | `single_call` | 1 |
| `eigenvalue_centrality` | `n ∈ {50, 200, 1000}` | 3 |
| `feature_extractor_healthkit`, `feature_extractor_corelocation` | `single_sample` | 2 |
| `fft_forward`, `fft_magnitude_spectrum` | `n ∈ {64, 256, 1024, 4096, 16384}` | 10 |
| `float_simhash_project` | `dim ∈ {128, 384, 768, 1536}` | 4 |
| `info_theory_entropy`, `info_theory_kl`, `info_theory_cross_entropy`, `info_theory_mi` | `k ∈ {64, 256, 1024}` | 12 |
| `lattice_distance_udc` | `len ∈ {3, 6, 10, 18}` | 4 |
| `llm_calibration_observe`, `llm_calibration_ece`, `llm_calibration_brier` | `warm_obs ∈ {100, 1000, 10000}` | 9 |
| `moment_summary` | `rows ∈ {100, 1k, 10k, 100k}` | 4 |
| `nmf_factorize` | `(m, n) × rank` (rank < min(m,n)) | 11 |
| `random_walks_walk` | `n × length` | 6 |
| `temporal_compression_compress` | `rows ∈ {100, 1k, 10k}` | 3 |
| `qid_adjacency_distance` | `n ∈ {100, 1k, 10k}` | 3 |
| `matrix_decayed_co_occurrence`, `matrix_rebuild_temporal_decayed` | `entries ∈ {1k, 10k, 100k}` | 6 |
| **Total** |   | **95** |

The `params` string within each cell is **free-form key=value pairs
joined by commas**. Both the Rust and Swift reference ports emit
identical `params` strings for identical sweep points, and the
aggregator joins on `(hardware_tag, algorithm, params)`. New ports
MUST emit identical strings for the same cells; if a port adds a
new sweep point, it gets a new params value (it doesn't reformat
the existing ones).

---

## Schema `catalog-1`: canonical primitive validation

Produced by `catalog-bench`. The runner loads every checked-in canonical
vector file, requires validation to pass, and then times repeated calls through
the production validator. One row is emitted for each of the 31 conformant
primitives. This is deliberately a broad **math + comparison + CRC**
measurement, not an isolated kernel timing.

Required top-level fields are `schema_version`, `language`, `op`, `date`,
`generated_at`, `hardware_tag`, `commit_sha`, `vector_root`, `timing`,
`platform`, and `measurements`. Each measurement contains:

| Field | Type | Meaning |
|---|---|---|
| `primitive` | string | Canonical primitive name from the registry |
| `cookbook_section` | string | Governing cookbook section |
| `cases_per_iteration` | int | Vector cases validated per batch |
| `iterations` | int | Timed validation batches |
| `ns_per_batch_min/mean/stddev` | number | Distribution for a full vector validation |
| `ns_per_case_min` | float | Best batch time divided by case count |

## Schema `fdc-1`: deterministic classifier v4

Produced by `fdc-bench`. Required provenance includes classifier, data, and
semantic-model versions and the semantic-model SHA-256. `cold_start_ns`
captures first-use initialization. Each row identifies `operation`, `workload`,
input `bytes` and `tokens`, `iterations`, and the usual
`ns_per_call_min/mean/stddev`. The canonical workload set covers short,
medium, long/mixed, unresolved, and code input; the operation set covers full
encode, anchor encode without novelty recording, eight semantic candidates,
and semantic decision.

## Schema `product-1`: shipped product boundary

Produced by `product-bench.py`, not by a language port. It records the binary
identifier, version, SHA-256, git SHA, platform, daemon startup, dataset size,
and the fact that a disposable estate was used. Each named MCP operation has
the raw wall-clock samples plus `min_ns`, `mean_ns`, `p50_ns`, `p95_ns`,
`p99_ns`, and `max_ns`. Raw samples make the published percentiles auditable
without rerunning the product.

Product results are workload-specific. The estate size is recorded only as
`dataset.measured_writes` and `dataset.warmup_writes`; a run does not
establish one-million-row behaviour.

## External schema `gauntlet-v1`: adversarial product retrieval

The historical retrieval gauntlet is owned by the separate MOOT benchmark
program, maintained outside this repository, not by the local language-port
schema. Its source-native JSON records the seed, columns, every per-query
score and latency, retained failures, guard result, and superiority verdict.
It intentionally remains in that native shape so the evidence can be audited
with the tool that produced it.

The CE evidence bundle adds a `gauntlet-provenance-1` companion that pins the
tested product version and binary hash, harness SHA, historical report path,
corpus dimensions and hashes, isolation, background-work state, and artifact
hashes. Execution metadata records whether a comparative rerun was performed
and whether superiority is evaluable; historical comparator rows cannot be
promoted to a current comparison.

---

## Kernel naming

The `kernel` string identifies which backend was used. Stable values:

| Name | Meaning | Required? |
|---|---|---|
| `scalar` | The scalar reference. The substrate's oracle: bit-identical output is gated against this. | **Required.** Every port MUST implement and emit this. |
| `simd` | Generic portable SIMD (e.g. Rust `std::simd::u64x4`, Swift `import simd`, Go SIMD package). | Optional. Emit only if you implemented it. |
| `neon` | NEON kernel. The Swift port reaches it through `import simd`, on any Apple build; it needs no ARM-specific intrinsics. | Optional. |
| `avx2`, `avx512` | x86_64 vector kernels. An `avx512` cell is written only for the Hamming-family ops it accelerates (`hamming_distance_batch`, `hamming_top_k`); SPEC § 5 B-3. | Optional. |
| `bnns` | Apple BNNS framework (Apple-only). | Optional. |
| `metal` | Apple Metal GPU compute (Apple-only). | Optional. |

If you implement a kernel under a new name (e.g. `riscv-vector`), add it
to this table in your PR. The aggregation tooling tolerates unknown
kernel names: they are just not comparable across ports until
named here.

---

## Reproducibility

Each entry in `measurements` is the result of:

1. Generate inputs from `seed` (same seed → same inputs across all ports).
2. Run a warmup loop for `timing.warmup_ms` milliseconds without recording.
3. Run a measurement loop for `timing.measure_ms` milliseconds, recording
   wall-clock nanoseconds per call.
4. Report `iterations` (call count), `ns_per_call_min`,
   `ns_per_call_mean`, `ns_per_call_stddev`.

Wall-clock time is `std::time::Instant` (Rust),
`clock_gettime(CLOCK_MONOTONIC_RAW)` (Swift `stress-test` and `topk-bench`),
`DispatchTime` (Swift `ml-bench`, `catalog-bench` and `fdc-bench`),
`time.Now()` (Go), `time.perf_counter_ns()` (Python).
*Not* CPU time. We're measuring what the kernel actually delivers
to the user.

## Naming the output file

Format: `<prefix>-<language>.json` placed in
`apps/moot-math-speedtest/results/<date>-<hardware-tag>/`. The binary sets
the prefix:

- `stress-test`: `hamming-`, `simhash-` or `or_reduce-`, one file per op
- `topk-bench`: `hamming_topk-` or `jaccard_topk-`
- `ml-bench`: `substrate_ml-`
- `catalog-bench`: `catalog-`
- `fdc-bench`: `fdc-`
- `product-bench.py`: `product.json`, with no language suffix

Examples:

- `apps/moot-math-speedtest/results/2026-05-22-apple-m5-max/hamming_topk-rust.json`
- `apps/moot-math-speedtest/results/2026-05-22-apple-m5-max/hamming_topk-swift.json`
- `apps/moot-math-speedtest/results/2026-05-22-apple-m5-max/hamming_topk-go.json` ← *your contribution*

A single hardware/date directory may contain results from many languages;
the aggregator joins them on `(hardware_tag, op, kernel, n, k)`.
