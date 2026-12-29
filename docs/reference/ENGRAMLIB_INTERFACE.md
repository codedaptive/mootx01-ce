---
title: EngramLib Interface
version: 1.4.0
status: active
date: 2026-12-09
description: "Public API surface for EngramLib in both the Swift and Rust ports: the Engram type, similarity / nearest-neighbour / threshold / union / Jaccard operations, the Match result type, the Session reuse handle, and the chest placement key."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/ENGRAMLIB_SPEC.md
---

# EngramLib Interface

## § 1: Package layout

**Swift:** `packages/libs/EngramLib/`

- `Sources/EngramLib/Engram.swift`: the `Engram` typealias
- `Sources/EngramLib/Engram+Blocks.swift`: `Engram.init(blocks:)`
- `Sources/EngramLib/EngramLib.swift`: the `EngramLib` namespace and its
  static functions
- `Sources/EngramLib/EngramLib+Session.swift`: `EngramLib.Session`
- `Sources/EngramLib/EngramLib+WireError.swift`: `EngramLib.WireError`
- `Sources/EngramLib/Match.swift`: the `Match` result type
- `Sources/EngramLib/MortonKey.swift`, `KeyRange.swift`,
  `ChestPlacement.swift`: `MortonKey`, `KeyRange`, `ChestPlacement`
- `Tests/EngramLibTests/` (the wire suite is `EngramLibWireTests.swift`),
  `Package.swift`
- depends on `SubstrateTypes` + `SubstrateKernel`

**Rust:** `packages/libs/EngramLib/rust/`

- `src/lib.rs`: crate `engram-lib`: the module lines and the crate-root
  re-exports, including `WireError`
- `src/engram.rs`: the `Engram` type alias
- `src/engram_lib.rs`, `src/engram_lib_impl.rs`: `EngramLib` and its
  functions
- `src/session.rs`, `src/session_impl.rs`, `src/session_default.rs`:
  `Session`
- `src/matchx.rs`: the `Match` result type (re-exported from the
  crate root)
- `src/morton_key.rs`: `MortonKey`, `KeyRange`, the `chest_placement`
  module (all three re-exported from the crate root)
- `tests/engram_lib_tests.rs`, `tests/engram_wire_tests.rs`
- depends on `substrate-types` + `substrate-kernel`; forwards the
  optional `simd-nightly` feature to `substrate-kernel`

## § 2: Public types

### `Engram`

The encoded-memory unit; a stable alias over the substrate fingerprint
(SPEC § 4, I-1).

**Swift:**

```swift
public typealias Engram = SubstrateTypes.Fingerprint256

extension Engram {
    /// Construct an engram from four 64-bit blocks (treated opaquely).
    public init(blocks b0: UInt64, _ b1: UInt64, _ b2: UInt64, _ b3: UInt64)
}

// The substrate's members, EngramLib surface through the alias:
//   static let zero: Engram
//   var block0, block1, block2, block3: UInt64
//   var wireBytes: [UInt8]                      // 32 bytes: block 0 first, each block little-endian
//   init(wireBytes: [UInt8]) throws             // throws EngramLib.WireError unless exactly 32 bytes
```

**Rust:**

```rust
pub type Engram = Fingerprint256;

// The substrate's members, EngramLib surface through the alias:
//   pub const ZERO: Engram;
//   pub block0: u64, pub block1: u64, pub block2: u64, pub block3: u64
//   pub fn wire_bytes(&self) -> [u8; 32];                          // block 0 first, each block little-endian
//   pub fn from_wire_bytes(bytes: &[u8]) -> Result<Engram, WireError>; // Err unless exactly 32 bytes
```

EngramLib declares no members of its own with these names: a same-name
member would be ambiguous in a module that imports both EngramLib and
SubstrateTypes. They are EngramLib surface through the `Engram` alias in both
ports (Orc-Moot ruling, 2026-12-09); a consumer that imports only EngramLib
reaches them. In Swift that holds under default member visibility:
MemberImportVisibility (SE-0444) is not enabled in EngramLib's or its
consumers' Package.swift.

### `Match`

A single similarity result (SPEC § 5, B-6).

**Swift:**

```swift
public struct Match: Hashable, Sendable, Codable, Comparable {
    public let index: Int      // position in the candidates array
    public let distance: Int   // Hamming distance from the probe
    public init(index: Int, distance: Int)
    // Comparable: by distance asc, then index asc
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Match { pub index: usize, pub distance: u32 }
// Ord/PartialOrd: by distance asc, then index asc
```

### `EngramLib.Session`

A reusable handle holding a kernel for hot loops; result-equivalent to
the static API (SPEC § 4, I-3).

**Swift:**

```swift
extension EngramLib {
    public struct Session: Sendable {
        public init()
        public func distance(_ a: Engram, _ b: Engram) -> Int
        public func distances(probe: Engram, candidates: [Engram]) -> [Int]
        public func findNearest(probe: Engram, in candidates: [Engram], k: Int) -> [Match]
        public func findWithin(probe: Engram, in candidates: [Engram], maxDistance: Int) -> [Match]
        public func union(_ engrams: [Engram]) -> Engram
    }
}
```

**Rust:**

```rust
pub struct Session { /* holds a kernel */ }
impl Session {
    pub fn new() -> Self;
    pub fn distance(&self, a: &Engram, b: &Engram) -> u32;
    pub fn distances(&self, probe: &Engram, candidates: &[Engram]) -> Vec<u32>;
    pub fn find_nearest(&self, probe: &Engram, candidates: &[Engram], k: usize) -> Vec<Match>;
    pub fn find_within(&self, probe: &Engram, candidates: &[Engram], max_distance: u32) -> Vec<Match>;
    pub fn union(&self, engrams: &[Engram]) -> Engram;
}
```

### `MortonKey`, `KeyRange`, `ChestPlacement`

SPEC § 5 (chest placement key). The placement key LocusKit bins a room's
drawers by (LocusKit spec § 12, ADR-026): a 512-bit Morton (Z-order)
interleave of two bit orderings of a 256-bit fingerprint. Pure functions of
their inputs; pinned vectors in `EngramLibTests` / `engram_lib_tests.rs`.

```swift
public struct MortonKey: Hashable, Sendable, Comparable {
    public let words: [UInt64]                 // 8 words, most significant first; `<` is numeric order
    public init(words: [UInt64])
    public var hex: String                     // 128 lowercase hex characters; string order = key order
    public init?(hex: String)                  // nil unless exactly 128 hex characters (either case)
}
public struct KeyRange<Key: Comparable & Sendable>: Sendable { public let low: Key; public let high: Key; public let count: Int }
public enum ChestPlacement {
    public static let capacity = 500           // a chest at or above this owes its room a re-bin
    public static let fill = 250               // chests are dealt to this size on a re-bin
    public static func permutation(_ i: Int) -> Int          // (97 i + 41) mod 256, a bijection
    /// Key bit 2i = fingerprint bit i; key bit 2i+1 = fingerprint bit permutation(i); bit 0 most significant.
    public static func key(_ fingerprint: Fingerprint256) -> MortonKey
    public static func deal<Key>(sortedKeys: [Key], fill: Int) -> [KeyRange<Key>]
    public static func rangeIndex<Key>(of key: Key, in ranges: [KeyRange<Key>]) -> Int?
}
```

```rust
pub mod morton_key {
    pub struct MortonKey { pub words: [u64; 8] }          // Ord = numeric order
    impl MortonKey { pub fn hex(&self) -> String; pub fn from_hex(hex: &str) -> Option<MortonKey>; }
    pub struct KeyRange<K> { pub low: K, pub high: K, pub count: usize }
    pub mod chest_placement { /* below */ }
}
pub use morton_key::{chest_placement, KeyRange, MortonKey};
// morton_key::chest_placement:
pub mod chest_placement {
    pub const CAPACITY: usize;  pub const FILL: usize;
    pub fn permutation(i: usize) -> usize;
    pub fn key(fingerprint: &Fingerprint256) -> MortonKey;
    pub fn deal<K: Copy>(sorted_keys: &[K], fill: usize) -> Vec<KeyRange<K>>;
    pub fn range_index<K: Ord>(key: &K, ranges: &[KeyRange<K>]) -> Option<usize>;
}
```

## § 3: Public functions

All on the `EngramLib` namespace (Swift) / `EngramLib` unit struct
(Rust). Behavioral contracts: SPEC § 5.

**Swift:**

```swift
public enum EngramLib {
    // Distance
    public static func distance(_ a: Engram, _ b: Engram) -> Int                     // 0…256
    public static func distances(probe: Engram, candidates: [Engram]) -> [Int]       // same indexing as input

    // Nearest neighbour
    public static func findNearest(probe: Engram, in candidates: [Engram], k: Int) -> [Match]
    public static func findNearest(probe: Engram, in candidates: [Engram]) -> Match? // k = 1 convenience

    // Threshold filter
    public static func findWithin(probe: Engram, in candidates: [Engram], maxDistance: Int) -> [Match]

    // Jaccard (SPEC B-7)
    public static func jaccardSimilarities(probe: Engram, candidates: [Engram]) -> [Double] // same indexing as input

    // Aggregation
    public static func union(_ engrams: [Engram]) -> Engram      // OR-reduce; [] -> zero
    public static func union(_ a: Engram, _ b: Engram) -> Engram // pairwise OR

    // Session factory
    public static func session() -> Session
}
```

**Rust:**

```rust
pub struct EngramLib;
impl EngramLib {
    pub fn distance(a: &Engram, b: &Engram) -> u32;
    pub fn distances(probe: &Engram, candidates: &[Engram]) -> Vec<u32>;
    pub fn find_nearest(probe: &Engram, candidates: &[Engram], k: usize) -> Vec<Match>;
    pub fn find_nearest_one(probe: &Engram, candidates: &[Engram]) -> Option<Match>;
    pub fn find_within(probe: &Engram, candidates: &[Engram], max_distance: u32) -> Vec<Match>;
    pub fn jaccard_similarities(probe: &Engram, candidates: &[Engram]) -> Vec<f64>;
    pub fn union(engrams: &[Engram]) -> Engram;
    pub fn union_pair(a: &Engram, b: &Engram) -> Engram;
    pub fn session() -> Session;
}
```

## § 4: Errors

EngramLib defines no error enum of its own. It names the substrate's wire
error:

```swift
extension EngramLib {
    public typealias WireError = Fingerprint256Error   // case invalidWireLength(Int): the length received
}
```

```rust
pub use substrate_types::fingerprint256::Fingerprint256Error as WireError; // InvalidWireLength(usize): the length received
```

Swift `Engram(wireBytes:)` throws `EngramLib.WireError.invalidWireLength`
and Rust `Engram::from_wire_bytes` returns `Err(WireError::InvalidWireLength)`
unless the input is exactly 32 bytes. Nothing else throws.

Edge inputs return empty/`nil`/zero results (SPEC B-2…B-5). Swift
`MortonKey.init?(hex:)` returns `nil` and Rust `MortonKey::from_hex` returns
`None` unless the input is exactly 128 ASCII hex digits.

Swift `MortonKey.init(words:)` traps unless given eight words; Rust's
`[u64; 8]` enforces the count in the type. `deal` requires `fill > 0`:
Swift traps and Rust panics if the precondition is violated (SPEC § 6).

## § 5: Conformance test entry points

Run from the repository root, through `make` (it pins the shared Rust
build directory and the Swift package order).

**Swift** (target `EngramLibTests`):

```
make test-one DIR=packages/libs/EngramLib
```

**Rust** (crate `engram-lib`, tests in `tests/engram_lib_tests.rs` and
`tests/engram_wire_tests.rs`):

```
make test-one DIR=packages/libs/EngramLib/rust
```

## § 6: Examples

```swift
import EngramLib

let probe = Engram(blocks: 0xDEAD, 0xBEEF, 0xCAFE, 0xBABE)
let estate: [Engram] = loadFromStore()

let top10 = EngramLib.findNearest(probe: probe, in: estate, k: 10)   // sorted, ties by index
let near  = EngramLib.findWithin(probe: probe, in: estate, maxDistance: 32)
let cohort = EngramLib.union(estate)                                 // structural union

// Hot loop: reuse one kernel.
let s = EngramLib.session()
for q in queries { _ = s.findNearest(probe: q, in: estate, k: 5) }
```

## Swift/Rust Concordance

One row per public concept. The shape rule states how the two ports are
permitted to differ while remaining result-equivalent.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule |
|---|---|---|---|---|
| Engram (256-bit memory unit) | `Engram` typealias (+ `init(blocks:_:_:_:)` extension) | `Engram` type alias | public / `pub` | Stable alias over `Fingerprint256` in both. Swift adds an `init(blocks:)` convenience extension; Rust uses the substrate `Engram::new` constructor directly (no wrapper). The substrate's `zero`/`ZERO`, `block0`..`block3`, `wireBytes`/`wire_bytes()` and `init(wireBytes:)`/`from_wire_bytes` are EngramLib surface through the alias. |
| Wire error | `EngramLib.WireError` typealias (nested) = `Fingerprint256Error` | `WireError` re-export at crate root = `Fingerprint256Error` | public / `pub` | Same single case: Swift `invalidWireLength(Int)` vs Rust `InvalidWireLength(usize)`, the length received. Swift nests in the namespace, Rust is flat at the crate root: host-language idiom. |
| Match (similarity result) | `Match` struct (+ `Comparable` conformance) | `Match` struct (+ `Ord`/`PartialOrd`) | public / `pub` | Identical concept; field-width idiom: Swift `index: Int`, `distance: Int` vs Rust `index: usize`, `distance: u32`. Ordering identical (distance asc, then index asc). Swift `Codable`/`Hashable`/`Sendable`; Rust `Debug/Clone/Copy/PartialEq/Eq/Hash`: language-idiomatic trait sets, same value semantics. |
| EngramLib API surface (distance / distances / findNearest / findWithin / union / session) | `EngramLib` enum | `EngramLib` unit struct | public / `pub` | Swift namespace = caseless `enum`; Rust namespace = unit `struct` with `impl`: host-language idiom for a static-method namespace. Method names differ by case convention (`findNearest`/`find_nearest`, `findWithin`/`find_within`). Convenience overloads map by name: Swift `findNearest(...)->Match?` / Rust `find_nearest_one`; Swift `union(_:_:)` pairwise / Rust `union_pair`. Same return-shape contracts (empty/`nil`/zero on edge inputs). |
| Jaccard similarity (batch) | `EngramLib.jaccardSimilarities(probe:candidates:)` | `EngramLib::jaccard_similarities` | public / `pub` | Same concept and values: `[Double]` / `Vec<f64>`, one per candidate, same indexing; both map the substrate `Jaccard` scalar primitive. Static API only in both ports; `Session` does not carry it. |
| Chest placement key | `MortonKey` (`words: [UInt64]`), `KeyRange<Key>`, `ChestPlacement` enum | `MortonKey` (`words: [u64; 8]`), `KeyRange<K>`, `chest_placement` module | public / `pub` | Identical keys, ranges and hex names for identical inputs (pinned vectors). Swift namespace = caseless `enum` with `capacity`/`fill`; Rust = module with `CAPACITY`/`FILL` consts. Swift `init?(hex:)` / Rust `MortonKey::from_hex`. Swift `MortonKey.init(words:)` traps unless given eight words; Rust's fixed array makes the count a type. |
| Session (kernel-reuse handle) | `EngramLib.Session` struct (nested); factory `session()` | `Session` struct (top-level); factory `session()` | public / `pub` | Swift nests `EngramLib.Session`; Rust uses a flat `Session`: host-language namespacing idiom. Swift holds the module-cached Sendable kernel; Rust holds a `Box<dyn SubstrateKernel>` per session: host-language ownership idiom. Result-equivalent to the static API by contract. Rust adds a `Default` impl, a language idiom with no Swift counterpart needed. |

This package binds no Apple-platform-specific types: kernel selection
(`PortableKernel.kernelForCurrentPlatform()` / `for_current_platform()`)
is internal in both ports, so EngramLib's public surface has no
Metal/BNNS/CoreML/CloudKit/Keychain exemptions.

---

*End of EngramLib Interface.*
