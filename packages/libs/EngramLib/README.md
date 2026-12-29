# EngramLib

EngramLib is the product-facing API for 256-bit engram similarity and retrieval over the GeniusLocus substrate. It has a Swift package and a Rust crate with the same surface, named in each language's idiom.

EngramLib gives consumers a small surface over the substrate's kernel layer. Kernel selection, dispatch, and substrate internals are not part of that surface.

## What it provides

| Surface | Swift | Rust |
|---|---|---|
| Hamming distance, single and batch | `EngramLib.distance`, `EngramLib.distances` | `EngramLib::distance`, `EngramLib::distances` |
| Top-K nearest | `EngramLib.findNearest(probe:in:k:)` | `EngramLib::find_nearest` |
| Single nearest | `EngramLib.findNearest(probe:in:)` returns `Match?` | `EngramLib::find_nearest_one` returns `Option<Match>` |
| Radius search | `EngramLib.findWithin` | `EngramLib::find_within` |
| Set union (bitwise OR) | `EngramLib.union(_:)` | `EngramLib::union` |
| Pair union | `EngramLib.union(_:_:)` | `EngramLib::union_pair` |
| Batch Jaccard similarity | `EngramLib.jaccardSimilarities` | `EngramLib::jaccard_similarities` |
| Chest placement key | `MortonKey`, `ChestPlacement` | `MortonKey`, `chest_placement` |
| Reusable handle | `EngramLib.session()` | `EngramLib::session()` |

`Engram` is the substrate's 256-bit `Fingerprint256`: four 64-bit blocks for bitmap-LSH, lattice-LSH, lineage and temporal, and channel and source. EngramLib treats it as an opaque value.

## Using it

Swift:

```swift
let probe = Engram(blocks: 0xDEAD, 0xBEEF, 0xCAFE, 0xBABE)
let estate: [Engram] = loadFromStore()

let matches = EngramLib.findNearest(probe: probe, in: estate, k: 10)
let close = EngramLib.findWithin(probe: probe, in: estate, maxDistance: 32)
let cohort = EngramLib.union(estate)
```

Rust:

```rust
use engram_lib::{Engram, EngramLib};

let probe = Engram::new(0xDEAD, 0xBEEF, 0xCAFE, 0xBABE);
let estate: Vec<Engram> = load_from_store();

let matches = EngramLib::find_nearest(&probe, &estate, 10);
let close = EngramLib::find_within(&probe, &estate, 32);
let cohort = EngramLib::union(&estate);
```

## Sessions for hot loops

A session covers `distance`, `distances`, top-K `findNearest`, `findWithin`, and set `union`. Single-nearest, pair union, and Jaccard are on the static API only.

- **Rust:** `EngramLib::session()` holds one kernel for its lifetime. The kernel-backed static functions select a kernel on each call (`jaccard_similarities` and `union_pair` use none), so a session avoids that work in a loop.
- **Swift:** the static functions and every session share one kernel, selected once on first use. A session is an equivalent handle: it holds the same shared kernel, so it saves no selection work.

```swift
let session = EngramLib.session()
for query in queries {
    let matches = session.findNearest(probe: query, in: estate, k: 10)
}
```

## Dependencies

```
EngramLib -> SubstrateTypes    (Fingerprint256, Jaccard)
EngramLib -> SubstrateKernel   (PortableKernel, SubstrateKernel)
```

The Rust crate also depends on `serde`, for `Match` serialization. Its `simd-nightly` feature forwards to `substrate-kernel`.

Kernel selection is internal and neither port exposes it:

- Swift selects `SimdKernel` on arm64 and `ScalarKernel` elsewhere.
- Rust selects `ScalarKernel` by default. On aarch64 with the `simd-nightly` feature it selects `SimdKernel`.

Both ports are specified to return identical results for identical inputs.

## Building and testing

Run from the repository root. Build and test go through `make`:

```
make test-one DIR=packages/libs/EngramLib        # Swift package: 39 tests, 4 suites
make test-one DIR=packages/libs/EngramLib/rust   # Rust crate: 41 integration tests, 3 unit tests, 1 doctest ignored
```

The Swift package uses swift-tools 6.2 and targets macOS 27 and iOS 27. The Rust crate is `engram-lib` (library `engram_lib`) and is not published.

## Public API stability

`Engram` is the public name for the engram type. It is an alias of the substrate's `Fingerprint256` and adds no wrapper. `Engram(blocks:)` (Swift) and `Engram::new` (Rust) construct one.

A change to the substrate representation, such as a wider fingerprint, would change what `Engram` is. That would be a breaking change to this surface, and the alias does not hide it.

Adding methods to `EngramLib` or `Session` is additive. Removing or changing a signature is breaking and needs a major version bump.

## See also

- the `engramkit-product` skill (installed by the agent catalog): product-integration skill
- `../../../docs/guide/ENGRAMLIB_AGENT_HOWTO.md`: agent-facing usage notes
- `../../../docs/reference/ENGRAMLIB_INTERFACE_DOCTRINE.md`: rules for downstream consumers
- `AGENTS.md`: lane guide, with the boundary, invariants, and open items
- `../../../docs/reference/ENGRAMLIB_INTERFACE.md` and `../../../docs/reference/ENGRAMLIB_SPEC.md`: contract documents
- `../SubstrateTypes/` and `../SubstrateKernel/`: the substrate packages EngramLib consumes
