# MOOT_MATH_SPEEDTEST changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOT_MATH_SPEEDTEST_INTERFACE.md on 2026-11-11

### 5.0.0 -- 2026-11-08
MAJOR: paired version update to match MOOT_MATH_SPEEDTEST_SPEC.md 5.0.0 (`simd-nightly` off by default); no interface body change.

### 4.0.3 -- 2026-11-06
PATCH: correct the test entry points and document lane-internal fdc write support; no behaviour change.

### 4.0.2 -- 2026-10-25
PATCH: paired version update to match MOOT_MATH_SPEEDTEST_SPEC.md 4.0.2; no interface body or contract change.

### 4.0.1 -- 2026-10-25
PATCH: correct the product probe's `db create` invocation to include `--no-encrypt`.

### 4.0.0 -- 2026-10-24
MAJOR: Rust `stress-test --kernel avx512` no longer writes `simhash` or
`or_reduce` cells on x86_64, which the 3.0.0 INTERFACE listed (VERSIONING § 3.3,
"removes or redefines an existing requirement"; ruling S-43). Under `--kernel
avx512` only the Hamming-family ops run (SPEC § 5 B-3): Rust skips `simhash` and
`or_reduce` before the dispatcher check, printing `skipping avx512 for <op> (the
avx512 kernel accelerates only Hamming ops; this op would time scalar code)` on
every host, because the avx512 kernel runs scalar code for them. The `hamming`
op and `topk-bench --metric hamming` write an `avx512` cell only where the
dispatcher returns the avx512 kernel, an x86_64 CPU with `avx512f` and
`avx512vpopcntdq`; elsewhere the dispatcher skip line prints as before.
`topk-bench --metric jaccard --kernel avx512` keeps its one `scalar` pass and
writes no `avx512` cell. Swift is unchanged: it skips `avx512` for every op with
its dispatcher line. The per-name table and the avx512 note in § 3
(`stress-test`) state the rule, and a port difference records the stderr text.
The Testing note now lists the failure and default-sweep suites, which
run the built executables, not only the results-folder tests.

### 3.0.0 -- 2026-10-24
MAJOR: the default kernel sweep is redefined. Without `--kernel` (and with
`--all`), `stress-test` and `topk-bench` sweep the default set of each port.
Swift filters `KernelRegistry.available()` to the kinds `scalar` and `simd`;
Rust sweeps `kernel_registry::available()` unfiltered, which is `scalar` and
`simd` with `simd-nightly` and `scalar` alone without it. Swift's default run
emits neither `neon` nor `metal` cells; those are reached only by `--kernel neon`
or `--kernel metal`. SPEC § 9 item 3 (default kernel list differs between ports)
is closed, and SPEC § 7 C-3 is met for the default sweep when Rust is built with
`simd-nightly`. The fdc-bench `code` workload
text is the same in both ports, and the five fdc workload texts are listed in
§ 2 (`fdc-bench`).

### 2.0.1 -- 2026-10-24
`stress-test` `--kernel` port-difference note now states which names each port
parses, which of them produce a cell, and which are skipped with what stderr
message (ledger issue 6). Skipped kernels print one stderr line per op,
indented two spaces (three under the default `--op all`). `topk-bench --metric
jaccard` ignores the parsed kernel and runs one scalar pass in both ports; an
unknown kernel name exits 2 whatever the metric. The Rust `avx512` `simhash` and
`or_reduce` cells always time scalar code. The Swift `metal` cell depends on
`MetalKernel()` constructing.

### 2.0.0 -- 2026-10-24
MAJOR: an unrecognised `ml-bench --algorithm` is now a usage error (exit 2,
nothing written); the 1.1.x documents said it ran nothing and wrote a file
with an empty `measurements` array (VERSIONING 3.3, ruling S-43). Rebooked
from SPEC 1.1.3 / INTERFACE 1.1.4 so the pair carries one number.
Swift failure crashes closed (SPEC § 9 item 4). `ml-bench`: a flag with no value
exits 2 in both ports; an unknown `--algorithm` exits 2 and writes nothing; a
file-path `--out` gets its parent folder; a failed write exits 1. `topk-bench`:
`--n` and `--k` lists are validated the same way in both ports, and the list
port difference is removed. `catalog-bench` and `fdc-bench`: both ports create
the `--out` parent folder, and a failed write exits 1 with a `cannot write`
message. `catalog-bench` missing vector file and validation drift are exit 1 in
both ports. § 4: the crash and other non-zero rows are removed, and their cases
are in row 1.

### 1.1.3 -- 2026-10-19
R-141, `platform.arch` option (a): `platform.arch` is the schema spelling in
both ports, `aarch64` or `x86_64`, as `SCHEMA.md` states. Swift writers take it
from one shared `platformArch()`; Rust writers take it from `platform_arch()`
in `rust-bench/src/lib.rs`, which returns `std::env::consts::ARCH`. Swift
`catalog-bench` writes `platform.os` as the literal `macos`. The stress-test
port-difference note is removed.

### 1.1.2 -- 2026-10-15
`ml-bench`, `catalog-bench` and `fdc-bench` also default to
`apps/moot-math-speedtest/results/<date>-<hw>/` in both ports (ruling R-21,
every binary); the working-directory defaults are gone.

### 1.1.1 -- 2026-10-15
Default results folder of `stress-test` and `topk-bench` is now
`apps/moot-math-speedtest/results/<date>-<hw>/` in both ports (ruling R-21);
the unit tests that pin it replace the no-tests statement.

### 1.1.0 -- 2026-10-14
Initial document; versioned with the app (`rust-bench/Cargo.toml` 1.1.0).

## Earlier entries, moved from MOOT_MATH_SPEEDTEST_SPEC.md on 2026-11-11

### 5.0.0 -- 2026-11-08
MAJOR: the rust-bench `simd-nightly` feature is no longer a default feature, so the workspace type checks on stable; the zone's tests enable it through `[package.metadata.moot-test]` test-features, and the bench make targets pass `--features simd-nightly`. A bare `cargo run` of the bench now times no SIMD kernel.

### 4.0.3 -- 2026-11-06
PATCH: correct the description of test coverage; no behaviour change.

### 4.0.2 -- 2026-10-25
PATCH: neutralize the ruling attribution in the historical 4.0.0 changelog, retaining S-31 and K-547. The document body is unchanged.

### 4.0.1 -- 2026-10-25
PATCH: clarify the temporary-home environment mechanism that preserves I-8.

### 4.0.0 -- 2026-10-24
MAJOR: the avx512 kernel's output is redefined (VERSIONING § 3.3, ruling S-43).
Rust `stress-test --kernel avx512` no longer writes `simhash` or `or_reduce`
cells on x86_64, which the 3.0.0 INTERFACE listed. B-3 gains the op rule: under
`--kernel avx512` only the Hamming-family ops run, and the others are skipped
with a stderr line and no cell, because the avx512 kernel runs scalar code for
them and its reported kind does not depend on the op. C-3 lists `avx512` with
the explicit-only kernels outside the default comparison.
§ 2 now states that the five fdc-bench workload strings are shared by both ports
(ruling S-31; K-547).

### 3.0.0 -- 2026-10-24
MAJOR: the default kernel set is redefined (VERSIONING § 3.3). Without
`--kernel`, each port sweeps its own registry rule: Swift keeps the kinds
`scalar` and `simd`, and Rust sweeps its registry list unfiltered. With
`simd-nightly` both ports sweep `scalar` and `simd`; a Swift default run carries
neither `neon` nor `metal` cells, which appear only under an explicit `--kernel`.
§ 9 item 3 closed: the default kernel list matches between ports, and C-3 now
states the default set. The fdc-bench `code` workload text is the same in both
ports.

### 2.0.1 -- 2026-10-24
No SPEC statement changes; the version moves with the INTERFACE 2.0.1 (the pair
carries one number, VERSIONING § 5 rule 6). The INTERFACE `--kernel` note and
METHODOLOGY dispatcher claims are corrected against the code.

### 2.0.0 -- 2026-10-24
MAJOR: an unrecognised `ml-bench --algorithm` is now a usage error (exit 2,
nothing written); the 1.1.x documents said it ran nothing and wrote a file
with an empty `measurements` array (VERSIONING 3.3, ruling S-43). Rebooked
from SPEC 1.1.3 / INTERFACE 1.1.4 so the pair carries one number.
§ 9 item 4 (Swift failure crashes) closed: both ports exit 1 on a failed write
of `catalog-bench`, `fdc-bench` and `ml-bench`, and create the `--out` parent
folder for `catalog-bench`, `fdc-bench` and file-path `ml-bench` output. § 6
lists unknown `ml-bench` algorithm as a usage error, states output failure as
exit 1, and drops the claim that ports differ in exit status for a missing flag
value.

### 1.1.2 -- 2026-10-15
`ml-bench`, `catalog-bench` and `fdc-bench` also default to
`apps/moot-math-speedtest/results/<date>-<hw>/` in both ports (ruling R-21,
every binary); the working-directory defaults are gone.

### 1.1.1 -- 2026-10-15
Default results folder of `stress-test` and `topk-bench` is now
`apps/moot-math-speedtest/results/<date>-<hw>/` in both ports (ruling R-21);
the unit tests that pin it replace the no-tests statement.

### 1.1.0 -- 2026-10-14
Initial document; versioned with the app (`rust-bench/Cargo.toml` 1.1.0).

## 5.1.0 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.
- agent-a26b005962af7dc47: Point the INTERFACE test-layout paragraph at the Rust integration group

## 5.1.1 -- 2026-11-21

- 2026-11-20 — agent-afb3638f02fd6db48 (no K or R id): the fdc-bench tests now run their child with the lattice pool in the test's own scratch folder, so they cannot change the user's writable word-class table. A planted stale table is checked to be quarantined and replaced, in both the Swift and Rust suites. The unwritable-output test requires a non-empty reason after the cannot-write prefix, and the report test requires each shared workload in one ordered block. The twin lists in both suites' headers are updated to match.

## 5.1.2 -- 2026-12-09

- uxqvmnpspqslkopunxosyqnzlqznqrlp: land uxqvmnpspqslkopunxosyqnzlqznqrlp (zone/moot-math-speedtest)
- xlpzttynwrrpmzryruxrmlywyupuxwkp: land xlpzttynwrrpmzryruxrmlywyupuxwkp (moot-math-speedtest)
