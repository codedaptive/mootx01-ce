---
title: EngramLib Specification
version: 1.4.1
status: active
date: 2026-12-09
description: "Behavioral specification for EngramLib: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/ENGRAMLIB_INTERFACE.md
  - docs/reference/SUBSTRATETYPES_SPEC.md
  - docs/reference/SUBSTRATEKERNEL_SPEC.md
  - docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md
purpose: |
  EngramLib is the typed 256-bit memory-encoding API over the
  substrate's SubstrateTypes and SubstrateKernel packages. It names the
  substrate's hash unit `Engram` and exposes the product-facing
  similarity, nearest-neighbour, threshold-filter, union and Jaccard
  operations over engrams, plus the chest placement key: hiding kernel
  selection and dispatch entirely. It is stateless and thread-safe; a `Session` handle offers
  kernel reuse for hot loops without changing results. The companion
  INTERFACE document carries the signatures.
---

# EngramLib Specification

## § 1: What this package is

EngramLib is the thin, product-facing typed layer over the substrate's
fingerprint math (SubstrateTypes for the value types, SubstrateKernel
for the hardware-dispatched kernels). It defines `Engram` (today a
typealias for `Fingerprint256`) as the stable public name for a unit of
encoded memory, and exposes the operations product code performs on
engrams: distance, nearest-neighbour (`findNearest`), threshold
filtering (`findWithin`), union (OR-reduce) and batch Jaccard
similarity. It also carries the chest placement key (§ 5.1) that
LocusKit bins a room's drawers by. It uses, internally, the kernel
SubstrateKernel selects (the first in its priority list that is
available on the host and admitted) and never exposes kernel types or
dispatcher decisions to callers.

This package is a **Lib**: stateless, pure encoding math over the
substrate packages, with no managed state. The optional `Session` value type
holds a kernel instance for reuse but is itself `Sendable` and produces
results identical to the static API.

## § 2: Scope

This specification defines:

- The `Engram` type name and its stability contract.
- Distance and batch-distance over engrams.
- k-nearest-neighbour and single-nearest retrieval, with ordering.
- Threshold-bounded filtering (`findWithin`).
- Union (OR-reduce) aggregation.
- Batch Jaccard similarity of a probe against candidates.
- The chest placement key, its deal into ranges, and its hex name form.
- The `Match` result type and its ordering.
- The `Session` reuse handle and its result-equivalence to the
  static API.
- The `WireError` name for the error that `Engram(wireBytes:)` and
  `from_wire_bytes` throw (§ 6). The wire form and the zero and block
  members are SubstrateTypes' and are not restated here.

This specification does NOT define:

- API signatures: those live in `ENGRAMLIB_INTERFACE.md`.
- The fingerprint representation and the Jaccard arithmetic: those are
  SubstrateTypes' (`SUBSTRATETYPES_SPEC.md`).
- Kernel dispatch and the bit-for-bit scalar-reference obligation: those
  are SubstrateKernel's (`SUBSTRATEKERNEL_SPEC.md`).
- Where engrams are stored or how vectors are indexed: see
  `SYNAPSEKIT_SPEC.md` and `PERSISTENCEKIT_SPEC.md`.

## § 3: Position in the kit family

```
SubstrateTypes   SubstrateKernel
        ▲             ▲
        └──EngramLib──┘   ← depends on both
              ▲
   ├── SynapseKit      (engram distance and Jaccard in ANN ranking, Session)
   ├── LocusKit        (chest placement key)
   ├── CorpusKit, NeuronKit, CognitionKit, AriaMcpKit
   └── GeniusLocusKit  (recall Jaccard lanes, chest re-bin)
```

**Depends on:** SubstrateTypes and SubstrateKernel.

**Consumed by:** SynapseKit, LocusKit, CorpusKit, GeniusLocusKit,
NeuronKit, CognitionKit and AriaMcpKit, in both ports where each has
one: any layer that needs typed engram similarity without touching
kernels directly.

## § 4: Invariants

**I-1 (Engram stability):** `Engram` is the stable public name for the
encoded-memory unit. Its underlying representation is `Fingerprint256`
today and may widen in a future substrate version; callers treat the
engram opaquely. They construct it through the provided initializers
(`Engram(blocks:)`, `Engram(wireBytes:)`, `Engram::new`,
`Engram::from_wire_bytes`) and may read `block0`..`block3`, `zero` and
the 32-byte wire form, which are EngramLib surface through the `Engram`
alias. Those members are SubstrateTypes', so a change of representation
changes them, and that is breaking.

**I-2 (statelessness):** the static API holds no mutable state and is
thread-safe. In the Swift port the kernel is resolved once, lazily on first
use, and shared as a stateless `Sendable` value
(`_engramLibCachedKernel`); in the Rust port the static functions
construct a fresh kernel per call via `PortableKernel::for_current_platform()`.
Both strategies are correct because the kernel is stateless: every
static call is thread-safe and produces the same result regardless of
which reuse strategy the port uses.

**I-3 (Session equivalence):** a `Session` produces results identical
to the static methods for every operation; it differs only in holding a
kernel instance for reuse. `Session` is `Sendable`.

**I-4 (delegation):** compute delegates to SubstrateKernel kernels for
all non-trivial operations (distance, batch distance, top-K nearest,
OR-reduce over a set). The pairwise-union overloads (`union(_:_:)` in
Swift, `union_pair` in Rust) operate directly on the substrate
`Fingerprint256` block representation without a kernel dispatch call:
the operation is a bitwise OR of four 64-bit words and is trivially
correct without a kernel intermediary. Jaccard similarity maps the
SubstrateTypes `Jaccard` scalar primitive over the candidates, also
without a kernel call. The chest placement key (§ 5.1) is EngramLib's
own pure bit arithmetic, pinned by conformance vectors in both ports.
For everything else, EngramLib introduces no independent math and
therefore inherits SubstrateKernel's scalar-reference and cross-port
parity guarantees (`SUBSTRATEKERNEL_SPEC.md`, I-7).

## § 5: Behavioral contracts

**B-1 (distance range):** `distance` is Hamming distance, 0…256;
identical engrams → 0, bit-inverses → 256.

**B-2 (batch indexing):** `distances(probe:candidates:)` returns an
array with the same count and indexing as `candidates`; empty input →
empty output.

**B-3 (nearest ordering):** `findNearest(…k:)` returns
`min(k, candidates.count)` matches sorted by distance ascending, ties
broken by candidate index ascending; `k <= 0` or empty input → empty.

**B-4 (within bound):** `findWithin(…maxDistance:)` returns every match
with `distance <= maxDistance` (inclusive), same ordering as B-3;
empty input → empty. In Swift the bound is an `Int` and a negative
bound → empty; in Rust the bound is a `u32` and cannot be negative.

**B-5 (union identity):** `union([])` is the zero engram; `union` is
the bitwise OR across inputs (associative, commutative).

**B-6 (Match equality/order):** two `Match` values are equal iff both
`index` and `distance` agree; `Match` is `Comparable` by (distance,
index).

**B-7 (Jaccard similarity):** `jaccardSimilarities(probe:candidates:)`
returns one `Double` per candidate, same count and indexing as
`candidates`; empty input → empty. Each value is SubstrateTypes'
`Jaccard.similarity(probe, candidate)` =
`popcount(probe AND c) / popcount(probe OR c)`, in 0…1; two all-zero
engrams give 0.0, never 1.0 (`SUBSTRATETYPES_SPEC.md` § 5.7). The
operation is on the static API only; `Session` does not carry it.

### § 5.1 Chest placement key

`ChestPlacement.key(fingerprint)` is the 512-bit Morton (Z-order) key
LocusKit bins a room's drawers by (LocusKit spec § 12, ADR-026 D2). Two
orderings of the fingerprint's 256 bits are interleaved: key bit `2i` is
fingerprint bit `i` and key bit `2i+1` is fingerprint bit `permutation(i)`,
with `permutation(i) = (97 i + 41) mod 256` (a bijection, pinned by the
conformance vectors), bit 0 most significant. Both orderings cover the
same 256 bits, so each fingerprint bit appears twice in the key and its
second copy is never the first key bit at which two keys differ; sorting
by the key is therefore exactly a sort by the fingerprint's bits in one
fixed order (0, 41, 1, 138, 2, 235, ...), and the key has a single sort's
locality (ADR-026 D2). The input is whatever 256-bit fingerprint the
caller supplies; LocusKit supplies the content fingerprint (SubstrateML
§ 5.5d), never the stored structural one. `deal(sortedKeys:fill:)` cuts
keys already in ascending order into consecutive ranges of up to `fill`
keys; `rangeIndex(of:in:)` is a binary search for the range holding a key
(nil in a gap or outside). `MortonKey.hex` is the key as 128 lowercase
hex characters, most significant word first, so string order equals key
order; it is the low key a chest's name starts with (the name may carry a
suffix; LocusKit spec § 12), and `init?(hex:)` reads it back. `capacity`
(500) and `fill` (250) are the room's re-bin trigger and deal size. A
Hilbert order over the same two orderings is the noted future
replacement; it would change the keys, and `words` is public, so callers
can depend on their bits. Both ports produce identical keys, ranges and
names for identical inputs; pinned vectors in `EngramLibTests` /
`engram_lib_tests.rs`.

## § 6: Error model (conceptual)

EngramLib defines no error enum of its own and throws nothing of its own.
It names the substrate's `Fingerprint256Error` as `WireError` (Swift
`EngramLib.WireError`, Rust `engram_lib::WireError`); `Engram(wireBytes:)`
and `from_wire_bytes` fail with it unless the input is exactly 32 bytes.
Edge inputs return
empty/`nil`/zero results (B-2…B-5). MortonKey hex parsing is failable:
Swift `init?(hex:)` returns `nil` and Rust `MortonKey::from_hex` returns
`None` unless the input is exactly 128 ASCII hex digits.

Swift `MortonKey.init(words:)` traps unless given eight words; Rust's
`[u64; 8]` enforces that count in the type. `deal` requires `fill > 0`:
Swift traps and Rust panics if the precondition is violated. The wire
error's type is SubstrateTypes' (`SUBSTRATETYPES_SPEC.md`); EngramLib
names it and does not redefine it.

## § 7: Conformance requirements

**C-1:** `findNearest` and `findWithin` ordering (distance asc, then
index asc) holds for every input, including ties (B-3, B-4).

**C-2:** `Session` results equal the static-API results for distance,
distances, findNearest, findWithin, and union on every shared test
vector (I-3).

**C-3:** `union([])` == zero engram; `distances(probe:[])` == `[]`;
`findNearest(…, in: [])` == `[]` / `nil` (B-2, B-3, B-5).

**C-4 (cross-port):** the Swift and Rust ports agree on distance,
nearest, within, and union for every shared test vector (inherits
`SUBSTRATEKERNEL_SPEC.md`, I-7).

**C-5 (wire form):** an engram's 32-byte wire form round-trips, and a
non-32-byte input fails with `WireError`, in both ports on the same
pinned vector (block 0 first, each block little-endian); pinned in
`EngramLibWireTests` and `engram_wire_tests.rs`.
