# EngramLib howto

Product-integration guide for EngramLib (Swift and Rust). For
agents and engineers building features ON TOP of the kit, not
maintaining the kernel layer underneath it.

## What EngramLib is

A library for similarity, retrieval, and aggregation over 256-bit
engrams. Stateless by default. Thread-safe. `Engram` is the
substrate's `Fingerprint256` under this name. The kernel is selected
internally, and you write product code against the public functions.

Two parallel implementations:

- **Swift**: this package (SwiftPM, swift-tools 6.2, macOS 27 and iOS 27)
- **Rust**: `./rust`, the `engram-lib` crate (Cargo)

API shape is parallel across both. Naming follows each language's
idiom (`findNearest` / `find_nearest`).

## Install

**Swift:**
```swift
.package(path: "../EngramLib")
```
Then `import EngramLib`.

**Rust:**
```toml
engram-lib = { path = "../EngramLib/rust" }
```
Then `use engram_lib::{Engram, EngramLib, Match};`.

## The five things you actually do

### Swift

```swift
// 1. Pair distance
let d = EngramLib.distance(a, b)

// 2. Batch distance (probe against estate)
let ds = EngramLib.distances(probe: probe, candidates: estate)

// 3. Top-K nearest
let topK = EngramLib.findNearest(probe: probe, in: estate, k: 10)

// 4. Radius search
let near = EngramLib.findWithin(probe: probe, in: estate, maxDistance: 16)

// 5. Set union (OR-reduce)
let cohort = EngramLib.union(engrams)
```

### Rust

```rust
// 1. Pair distance
let d = EngramLib::distance(&a, &b);

// 2. Batch distance
let ds = EngramLib::distances(&probe, &estate);

// 3. Top-K nearest
let top_k = EngramLib::find_nearest(&probe, &estate, 10);

// 4. Radius search
let near = EngramLib::find_within(&probe, &estate, 16);

// 5. Set union
let cohort = EngramLib::union(&engrams);
```

The other public functions are single nearest (`findNearest(probe:in:)`
returning `Match?`, or `find_nearest_one` returning `Option<Match>`),
pair union (`union(_:_:)` or `union_pair`), and batch Jaccard
(`jaccardSimilarities(probe:candidates:)` or `jaccard_similarities`).
See "Jaccard and the chest key" below.

## Sessions

`EngramLib.session()` and `EngramLib::session()` cover `distance`,
`distances`, top-K `findNearest`, `findWithin`, and set `union`.
Single-nearest, pair union, and Jaccard are on the static API only.

```swift
let session = EngramLib.session()
for probe in probes {
    let matches = session.findNearest(probe: probe, in: estate, k: 5)
}
```

```rust
let session = EngramLib::session();
for probe in &probes {
    let matches = session.find_nearest(probe, &estate, 5);
}
```

## Constructing engrams

```swift
let probe = Engram(blocks: 0xDEAD, 0xBEEF, 0xCAFE, 0xBABE)
let zero  = Engram.zero
```

```rust
let probe = Engram::new(0xDEAD, 0xBEEF, 0xCAFE, 0xBABE);
let zero  = Engram::ZERO;
```

Product code treats engrams as opaque values. The block layout is the
substrate's, and product code should not depend on it.

The wire form is 32 bytes: block 0 first, each block little-endian. Any
other length is an error.

```swift
let bytes = probe.wireBytes                  // [UInt8], 32 bytes
let back  = try Engram(wireBytes: bytes)     // back == probe
do {
    _ = try Engram(wireBytes: Array(bytes.prefix(31)))
} catch EngramLib.WireError.invalidWireLength(let n) {
    // n == 31
}
```

```rust
use engram_lib::{Engram, WireError};

let bytes = probe.wire_bytes();              // [u8; 32]
let back  = Engram::from_wire_bytes(&bytes)?; // back == probe
assert_eq!(Engram::from_wire_bytes(&bytes[..31]), Err(WireError::InvalidWireLength(31)));
```

## Returns and ordering

- `findNearest` / `find_nearest` and `findWithin` / `find_within`
  return matches sorted by distance ascending, ties by index
  ascending.
- `Match` is `{ index, distance }`. Index points into the input
  candidate array.
- Empty candidate inputs return empty arrays / vectors for batch and
  multi-match search; empty set union returns the zero engram. `k <= 0` (Swift) and
  `k == 0` (Rust) return empty. `k > n` returns n matches.
- Swift `maxDistance < 0` returns empty. Rust's bound is `u32` and
  cannot be negative.
- Single nearest returns `nil` (Swift) or `None` (Rust) for an empty
  candidate set.
- Swift `Match`: Hashable, Sendable, Codable, Comparable.
- Rust `Match`: Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize,
  Deserialize. `PartialOrd` and `Ord` are written by hand and order
  by `(distance, index)`.

## Concurrency

EngramLib static methods are stateless and safe to call from any
task or thread. Swift `Session` is `Sendable`. Rust `Session` holds
a `Box<dyn SubstrateKernel>`, and `SubstrateKernel` has `Send + Sync`
as supertraits, so `Session` is `Send + Sync`. No locks, no actors
required.

## What EngramLib does NOT do

- No storage. Bring your own `[Engram]` / `Vec<Engram>`.
- No capture. Construct engrams upstream.
- No metadata filtering. Filter before or after the kit call.
- No persistence. RAM only.

These belong in higher layers built on top of EngramLib.

## Common patterns

**Recall similar.** Load candidate engrams from your store, call
`findNearest` / `find_nearest`, map the returned indices back to
your store records.

**Deduplicate near-duplicates.** Call `findWithin` / `find_within`
with a small maxDistance (4-8 bits) and treat the matches as
duplicates.

**Build a cohort engram.** Collect member engrams, call `union(_:)`
(Swift) or `EngramLib::union` (Rust), and store the result as the
cohort's structural signature.

**Compare two sets structurally.** Union each set independently,
then take the Hamming distance between the two union engrams.

## Jaccard and the chest key

- `jaccardSimilarities(probe:candidates:)` and
  `jaccard_similarities(&probe, &candidates)` return one Jaccard
  similarity per candidate, in candidate order. Set arithmetic is
  delegated to the substrate's `Jaccard`. Both ports test it, including
  both-zero = 0.0.
- The chest placement key (`MortonKey`, and `ChestPlacement` in Swift
  or `chest_placement` in Rust) is how LocusKit places drawers in
  chests. Its permutation is pinned by test vectors; changing it can change
  placement keys and re-bin estates. Product code does not normally call it.
- Hex names: `MortonKey(hex:)` and `MortonKey::from_hex` take exactly 128
  ASCII hex digits, either case; anything else gives nil / `None`.

## Performance

This lane records no performance measurements. Do not quote
throughput figures from the lane documents. Measure in the consuming
product.

## Swift vs Rust selection

Choose by host:

- macOS / iOS app, server-side Swift, command-line Swift tool:
  Swift kit.
- Cross-platform service, embedded host, anything non-Apple:
  Rust kit.
- Both: each language's product code consumes its own kit. Both ports
  are specified to return identical results for identical inputs. The
  kernels differ: Swift on arm64 runs `SimdKernel`, and the Rust default
  is `ScalarKernel` (`SimdKernel` only with `simd-nightly` on aarch64).
  The contract is agreement between the ports, not a shared kernel.

## When to use Session vs static

Rust: a session holds one kernel and avoids selection on each kernel-backed static call.
Use it inside a loop that runs hundreds or thousands of operations.

Swift: the kernel-backed static functions already use the shared module
kernel, so a session avoids no kernel selection. Use either.

## What you do NOT need to know

- The block layout of an engram. Treat engrams as opaque values.
- Which kernel is running (`SimdKernel`, `ScalarKernel`).
- The substrate's internals: kernel implementations, the conformance
  harness, and the decision records. Those live in the substrate
  packages.

Engineers maintaining the kernel layer work in the substrate packages
and in `docs/validation/substrate_math_performance/`. That is a
different job.
