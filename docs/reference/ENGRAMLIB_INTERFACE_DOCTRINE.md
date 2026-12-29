# EngramLib Interface Doctrine

For coding agents using EngramLib in product code or downstream kits.

## 1. Always go through the public API

Call `EngramLib.distance`, `EngramLib.findNearest`, `EngramLib.findWithin`, `EngramLib.union`, or `EngramLib.session()` (Rust: `EngramLib::distance` and so on). Never import SubstrateTypes or SubstrateKernel from product code just to call a kernel method. The dispatcher and kernel selection are internal; consumers do not see them.

```swift
// CORRECT
let matches = EngramLib.findNearest(probe: query, in: estate, k: 10)

// WRONG
import SubstrateKernel
let raw = PortableKernel.kernelForCurrentPlatform().hammingTopK(...)
```

If you find yourself reaching for the substrate packages directly from a non-substrate kit, file a decision record proposing a new EngramLib surface for that need.

## 2. Treat Engram as opaque

The `Engram` typealias names the substrate's `Fingerprint256` (SubstrateTypes). Product code that constructs engrams with `Engram(blocks: b0, b1, b2, b3)` (Swift) or `Engram::new` (Rust) and passes them to EngramLib needs no change. Code that reads `.block0` through `.block3` depends on the substrate's layout. A change of representation in the substrate would change what `Engram` is. That is a breaking change to this interface, and the alias does not hide it.

```swift
// CORRECT
let e = Engram(blocks: 0xDEAD, 0xBEEF, 0xCAFE, 0xBABE)
let d = EngramLib.distance(e1, e2)

// FRAGILE: depends on the underlying representation
let e: Engram = something
let firstBlock = e.block0
```

If you genuinely need the block layout (federation handshakes, an encoding other than the 32-byte `wireBytes` / `wire_bytes` form), do that work inside a substrate-aware kit, not in product code.

## 3. Use Session for hot loops

The kernel-backed static methods (`EngramLib.distance`, `EngramLib.findNearest`, etc.) select a kernel as follows. In Swift, the first use selects one kernel for the process, and kernel-backed static calls and every session share it. In Rust, each kernel-backed static call selects a kernel, and a session holds its own kernel for reuse. So in Rust, prefer `EngramLib::session()` for hundreds or thousands of operations in a hot path. In Swift, a session avoids no kernel selection; either form is equivalent.

```swift
let session = EngramLib.session()
for q in queries {
    let matches = session.findNearest(probe: q, in: estate, k: 10)
    process(matches)
}
```

A session covers `distance`, `distances`, top-K `findNearest`, `findWithin`, and set `union`. Single-nearest, pair union, and Jaccard are on the static API only.

`EngramLib.Session` is `Sendable` (Rust `Session` is `Send + Sync`) and safe to share across tasks.

## 4. Match ordering is stable

`findNearest` and `findWithin` return matches ordered by distance ascending, with ties broken by candidate index ascending. The two ports are required to agree (AGENTS.md § 5), and that requirement must hold across different kernels: Swift on arm64 runs `SimdKernel`, while Rust runs `ScalarKernel` unless built for aarch64 with `simd-nightly`. Tests can assume this ordering; product code can rely on it for UI rendering.

## 5. Distance semantics are Hamming

All distance methods return Hamming distance, 0...256. Zero means identical engrams; 256 means bit-inverse. EngramLib's distance contract is Hamming.

Jaccard similarity is a separate similarity, not a distance. It is available as `EngramLib.jaccardSimilarities` (Swift) and `EngramLib::jaccard_similarities` (Rust), and returns one `Double` / `f64` per candidate in candidate order. Other metrics are outside this interface. SynapseKit provides cosine distance for float vectors.

## 6. Union semantics are bitwise OR

`EngramLib.union(_ engrams:)` returns the bitwise OR of all inputs. The result has a 1-bit at every position where at least one input had a 1-bit. Empty input returns the zero engram. This is the substrate's set-union operator.

## 7. Empty input identities

`findNearest(probe:in:[], k:)` returns `[]`. `findWithin(probe:in:[], maxDistance:)` returns `[]`. `distances(probe:candidates: [])` returns `[]`. `union([])` returns `Engram.zero` (Rust `Engram::ZERO`). Single-nearest returns `nil` (Swift `Match?`) or `None` (Rust `Option<Match>`) for an empty candidate set.

The static API does not throw and has no error type. Product code can call these with empty collections safely. A negative `maxDistance` returns `[]` in Swift; Rust's bound is `u32` and cannot be negative.

## 8. When you need something EngramLib does not expose

File a decision record. Examples of valid additions:

- A different distance metric (cosine over engrams, hyperplane-family-aware)
- Approximate nearest neighbor (LSH index, HNSW over engrams)
- Streaming top-K over a sequence rather than an array
- Bit-pattern queries (find engrams with all bits in a mask set)

Examples of invalid additions:

- Exposing kernel selection (`EngramLib.useMetalKernel`): defeats the dispatcher
- Returning raw substrate types (`EngramLib.rawKernel()`): leaks abstraction
- Mutating-shape methods (engrams are values; product code never mutates them)
