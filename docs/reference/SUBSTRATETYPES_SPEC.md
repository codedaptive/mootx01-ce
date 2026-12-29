---
title: SubstrateTypes Specification
version: 4.1.1
status: active
date: 2026-12-28
description: "Behavioral specification for SubstrateTypes: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - SUBSTRATETYPES_INTERFACE.md  (the API surface this spec contracts)
  - SUBSTRATEKERNEL_SPEC.md      (sibling: hot-path bit operations over these types)
  - SUBSTRATEML_SPEC.md          (sibling: cold-path algorithms over these types)
  - SUBSTRATELIB_SPEC.md         (umbrella: orchestration composing this + Kernel + ML)
  - the four-package substrate contract (the four-package split, this is Layer 1)
  - GENIUSLOCUS_ENGINEERING_COOKBOOK.md  (§2 rows, §3 fingerprints, §5 audit log, §6 matrices, §17 SimHash family, I-30 four-package invariant)
purpose: |
  SubstrateTypes is Layer 1 of the four-package substrate: the
  pure-data foundation that everything else stands on. It owns every
  value type the substrate hands across boundaries: fingerprints, the
  HLC, the audit row, the G-Set audit log, row identity, lattice
  anchors, the four matrix carriers, the recall scoring tuple, the
  bit-tensor, the time range, and the algebra primitives (Hamming,
  SimHash, OR-reduce, FNV, bitwise): but zero compute beyond the
  arithmetic each algebraic primitive contractually defines. No
  kernel dispatch, no hardware backends, no orchestration, no I/O,
  no storage. The companion INTERFACE document carries the bilingual
  signatures.
---

# SubstrateTypes Specification

## § 1: What this package is

SubstrateTypes is the data foundation of the substrate. Every value
that crosses a substrate boundary (between kits, between Swift and
Rust, between peers in a federated estate, between in-memory state
and the audit log on disk) is one of the types in this package.

This package is a **Lib**: pure functions and value types with no
managed state, no actors, no lifecycle, no I/O. It gives values back
and never carries anything between calls. Compute is limited to the
arithmetic each algebraic primitive contractually defines (Hamming
distance, SimHash signing, OR-reduce, FNV hashing, bitwise rotates);
the *hot-path* implementations of those primitives (SIMD, NEON,
BNNS, Metal) live in SubstrateKernel and dispatch back through this
layer's scalar reference.

SubstrateTypes is therefore the substrate's portable surface. A peer
replica that ports SubstrateTypes correctly can deserialize an audit
event from another peer, reconstruct its row, project its state,
project its tier: without ever loading SubstrateKernel or
SubstrateML. The data is complete on its own.

## § 2: Scope

This specification defines:

- The 256-bit fingerprint (`Fingerprint256`) and its three operations
  (XOR, sentinel zero, integer hash) per cookbook §3.
- The Hybrid Logical Clock (`HLC`) and its generator (`HLCGenerator`),
  with one generator per HLC-ordered sequence (the estate audit log
  included), per cookbook §5.2, I-28.
- The instant-to-epoch-milliseconds narrowing (`EpochMillis` /
  `epoch_millis_from_secs`) every kit uses for HLC physical times and
  stored millisecond values (§ 5.13).
- The audit event (`AuditEvent` in this package; the larger
  `GSetAuditLog` carries `AuditEntry`/`AuditVerb`/`AuditValue` for the
  CRDT shape: see § 5.3 below) per cookbook §5.1, I-20.
- The G-Set audit log (`GSetAuditLog`): the CRDT shape, not its fold
  (fold lives in SubstrateML's `AuditLogFold`).
- Row identity (`RowId` = UUID), the substrate row (`Row`), the
  packed-bitmap row carrier (`RowBitmaps`, `BitVector216`).
- Row lifecycle data types (`RowState`, `RowStateCluster`, `RowVerb`,
  `RowStateError`).
  The *automaton* over these (the transition table, validate, the
  forbidden-combinations check) lives in SubstrateLib's
  `RowStateAutomaton`; only the enumerations and error type live here.
- The eight noun categories (`NounType`).
- Lattice anchors (`LatticeAnchor`) per cookbook §2.7, I-16.
- The four matrix carriers (`MatrixF`, `MatrixC`, `MatrixO`,
  `MatrixT`) per cookbook §6, plus their composite keys
  (`CooccurrenceKey`, `CausalityKey`).
- The recall scoring tuple (`RecallScore`, `DistanceBreakdown`,
  `RecallResult`, `RowProjection`).
- The 3-D bit tensor (`ThreeDBitTensor`) per cookbook §4.1 (I-18).
  The cookbook slices the tensor per (field, bit); this type slices it
  per bit.
- The closed-interval time range (`TimeRange`) and HLC-range helpers.
- The count-vector (`CountVector256`) used for fingerprint
  aggregation per cookbook §6.6.
- The block mask (`BlockMask`) for per-block fingerprint slicing.
- The hyperplane family (`Hyperplane`, `HyperplaneFamily`) used to
  generate stable SimHash projections per cookbook §17.
  Each block's seed is the base seed and block index folded into one
  64-bit FNV-1a state and expanded to 32 bytes, so it carries at most
  64 bits of the base seed; the plane generator's own state is 64 bits
  (cookbook §3, Stage 2). The seed is not a secret (R-90).
- The float-input SimHash plane set (`FloatSimHashPlanes`): the
  materialized ±1 hyperplanes that SubstrateML generates and
  SubstrateKernel applies; it lives here so neither layer depends on
  the other.
- The algebra primitives over `Fingerprint256` and integers:
  `Hamming`, `SimHash`, `ORReduce`, `BitwiseArithmetic`, `FNV`,
  `Jaccard`. These carry the scalar arithmetic; the
  hardware-dispatched fast paths live in SubstrateKernel.
  `Jaccard` computes set similarity over 256-bit fingerprints
  (popcount(A AND B) / popcount(A OR B)) and is conformance-gated
  at CRC `0x2fe8941e` (cookbook §8.21).
- The content hash (`ContentHash`): a typed 32-byte SHA-256 digest
  of a leaf payload, semantically distinct from `MerkleRoot`.
  the node-integrity contract §16.
- The Merkle root (`MerkleRoot`): a typed 32-byte hash of an
  interior node's children, semantically distinct from `ContentHash`.
  the node-integrity contract §16.
- The snapshot identifier (`SnapshotId`): a typed UUID wrapper for
  the snapshot registry. the node-integrity contract §15.
- The temporal query coordinate (`AsOfCoordinate`): a discriminated
  `.present` / `.asOf(HLC)` value that prevents zero-HLC ambiguity
  in as-of reads. the node-integrity contract §15–§17.
- The Merkle domain-separation tags (`MerkleDomain`): four frozen
  one-byte constants (`LEAF`, `INTERIOR`, `TOMBSTONE`, `COMMITMENT`)
  prepended before hashing to prevent cross-domain collisions.
  the node-integrity contract §16.

This specification does NOT define:

- API signatures: those live in `SUBSTRATETYPES_INTERFACE.md`.
- Hardware-dispatched fast paths for the algebra primitives: those
  live in `SUBSTRATEKERNEL_SPEC.md`.
- ML algorithms over these types (Bradley-Terry, NMF, FFT,
  Eigenvalue Centrality, the audit-log fold, the matrix decay model,
  feature extractors): those live in `SUBSTRATEML_SPEC.md`.
- Orchestration over these types (the twelve verbs, the row-state
  automaton, the AuditGate write-gate): those live in
  `SUBSTRATELIB_SPEC.md`.
- Persistence schema for these types: that lives in
  `PERSISTENCEKIT_SPEC.md`.

## § 3: Position in the kit family

SubstrateTypes sits at the bottom of the substrate dependency graph.
Nothing else in the substrate depends on a package outside the
four-substrate family, and SubstrateTypes itself depends on nothing
in the family: it is the foundation.

```
              SubstrateLib            (orchestration: verbs + automaton + AuditGate)
                ↑    ↑    ↑
       SubstrateML  ↑   SubstrateKernel    (ML algos / hot-path bit ops)
                ↘  ↑  ↙
              SubstrateTypes           ← THIS PACKAGE
```

**Depends on:** nothing in the four-package family. Standard library
only (Swift: `Foundation`; Rust: `std`). The Rust crate's JSON
wire-format serde derives are optional: the `serde-support` feature
(off by default) enables `serde`, `serde_repr` and `serde-big-array`
and the derives on the types that carry a wire format (`HLC`,
`Fingerprint256`, `RowState`, the G-Set audit types, `CountVector256`,
`Hyperplane`, `HyperplaneFamily` and their dependencies). It mirrors SubstrateLib's feature of the same
name, so a consumer enables both with one flag.

**Consumed by:** SubstrateKernel, SubstrateML, SubstrateLib, every
storage-using kit (PersistenceKit, LocusKit, SynapseKit, CorpusKit,
EngramLib, ConvergenceKit, QueueKit, GeniusLocusKit, NeuronKit).

## § 4: Invariants

The invariants below are restatements of the cookbook's I-1 through
I-30 as they pertain to types this package owns. The cookbook is the
canonical source; this section is a navigation aid.

- **I-1.** Every `Row` carries an immutable `RowId` (UUID, per I-29).
- **I-2.** `RowBitmaps` is three `Int64` columns (adjective,
  operational, provenance), 192 bits per row, per cookbook §2.1.
- **I-3.** `BitVector216` is the abstract 36-field by 6-bit presence
  grid (216 cells, 12 fields per bitmap). Three 72-bit bitmaps do not
  fit in three `Int64` columns, so `RowBitmaps` carries only part of
  the grid: it exposes 4 bits of fields 10, 22 and 34 and none of
  fields 11, 23 and 35. The full grid is reachable only through
  `BitVector216(presenceBytes:)`. Both ports produce the same bytes
  for the same grid.
- **I-5.** `HLC` is totally ordered within an estate; equality requires
  all three fields (`physicalTime`, `logicalCount`, `nodeID`) to match.
- **I-7.** `Fingerprint256` operations are bit-identical across all
  ports: Swift, Rust, future Go and Python. The scalar reference
  in this package is the oracle; the kernel-dispatched fast paths in
  SubstrateKernel must match it on every input.
- **I-16.** `LatticeAnchor` is opaque to the substrate; storage-layer
  validation lives in EngramLib.
- **I-20.** `GSetAuditLog` is a G-Set CRDT; entries are append-only,
  never updated, never deleted.
- **I-22.** `RowVerb` enumeration is closed: the twelve automaton verbs
  (capture, observe, mutate, retract, promote, reject, supersede, decay,
  expire, contest, resolveContest, tombstone) are the only legal
  mutation kinds. This set is not the cookbook's §9.2 input alphabet
  and not its §10 nine verbs; no mapping between them is defined in
  this package. New mutation semantics require a SPEC amendment, not a
  kit-side extension.
- **I-25.** Each algebra primitive (Hamming, SimHash, OR-reduce, FNV,
  Jaccard) has one canonical implementation, one hard port. Multiple
  hardware-dispatched bodies are admitted; multiple algebraic
  definitions are not.
- **I-28.** One `HLCGenerator` per HLC-ordered sequence: every stamp in
  one HLC-ordered sequence comes from one generator. The sequences
  covered are the estate's audit log and any table or queue that
  orders or pages by its `hlc`. The audit log's generator is the
  estate's generator. The reason is the order (§ 5.2): `HLC` compares
  lexicographically on `(physicalTime, logicalCount, nodeID)`, so two
  independent generators that share a `nodeID` can mint equal stamps,
  and an equal pair has no order between its members. Two generators
  feeding the same audit log, or the same ordered or paged table or
  queue, violate the total-ordering guarantee. This is an obligation on
  the code that holds generators: this package supplies `HLCGenerator`
  and does not enforce it, nothing here promises that stamps from
  different generators are distinct, and the rule adds no ordering guarantee
  beyond what one generator's `send` and `receive` produce.
- **I-29.** `RowId` is a UUID. The genesis row-creation event
  generates it; subsequent events reference it.
- **I-30.** The substrate ships as four packages. SubstrateTypes is
  Layer 1.

## § 5: Behavioral contracts

### § 5.1 Fingerprint256

`Fingerprint256` is a 256-bit value type with three contractually
defined operations:

- **XOR** (`a ^ b`): bitwise. Order-independent. The G-Set CRDT
  composes audit events through fingerprint XOR.
- **Sentinel zero** (`isZero`): the all-bits-zero fingerprint is
  reserved for "absent" and never produced by hashing real content.
  Hashes that produce `0x00…00` re-hash with a salt byte until
  non-zero.
- **Integer hash** (`Hashable`): the substrate's `Hashable` conformance
  produces stable hash values across ports.

### § 5.2 HLC

The Hybrid Logical Clock is a triple `(physicalTime, logicalCount, nodeID)`
(Rust `physical_time`, `logical_count`, `node_id`):

- `physicalTime`: milliseconds since Unix epoch.
- `logicalCount`: monotonic counter, incremented on every tick within the
  same physical millisecond.
- `nodeID`: stable per-estate identifier, breaks ties between
  concurrent events from different peers. It orders only stamps whose
  `nodeID` values differ; two generators that share a `nodeID` can mint
  equal stamps (I-28).

`HLC` is totally ordered via lexicographic compare; comparison across
estates is undefined.

`HLCGenerator` advances the HLC. `send(now:)` produces a new HLC
strictly greater than every prior one this generator has produced.
`receive(remote:now:)` advances the generator past an externally observed
HLC, then produces a new HLC strictly greater than both.

When the next `logicalCount` would pass `Int32.max`, the stamp carries to
`(physicalTime + 1, 0, nodeID)`, in `send`, `receive` and `HLC.advanced()`
alike; `physicalTime` may therefore run ahead of the wall clock. Only
`(Int64.max, Int32.max)` has no successor: when the stamp a call would
advance from is that one (in `receive`, the generator's own or the
remote's), the call refuses with `HLCError.counterExhausted`, emits no
stamp, leaves the generator state unchanged, and never traps.

### § 5.3 GSetAuditLog and AuditEvent

The G-Set audit log is the grow-only CRDT that carries every state
transition in the substrate. The fundamental unit is the
**`AuditEntry`** (a 1-row write into a row's audit history) with
fields `(id, hlc, verb, rowID, fieldPath, beforeValue, afterValue,
originRowID)`, where `id` is the entry's 32-byte content hash. Both ports
reject an id that is not exactly 32 bytes on decode, pinned by Swift
`GSetAuditLogTests.serdeRejectsWrongLengthIds` and Rust
`serde_rejects_wrong_length_ids`, for both an entry and a whole log.
In the JSON wire form (Codable / serde), nil `AuditEntry` optional fields
(`beforeValue`, `afterValue`, `originRowID`) are omitted, and explicit
`null` for any of them decodes as nil, pinned by Swift
`GSetAuditLogTests.auditEntryOptionalFieldsWireShape` /
`auditEntryDecodesExplicitNullOptionals` and Rust
`audit_entry_optional_fields_wire_shape` / `audit_entry_decodes_explicit_null_optionals`.
The **`AuditEvent`** (in this package, separate file) is the larger
structured record of one event: `eventID`, `estateUuid`, `rowId`,
`hlc`, `verb`, the row's three bitmaps before (absent at creation)
and after, the lattice anchor before (absent at creation) and after,
`actor`, and an optional `reason`. The provenance bitmap travels in
the bitmap triple; there is no separate provenance field. The audit log composes `AuditEntry`s; consumers
fold the log to project row state.

The CRDT shape is: union of two `GSetAuditLog`s is union of their
entry sets. Duplicate entries (same id, same content) are
merge-idempotent: `add` and `merge` accept them as no-ops.

An entry's id is its content hash, so two entries with the same id and
different content cannot both be valid. `add` and `merge` reject such a
collision with `GSetAuditLogError.idCollision` (Rust
`GSetError::IdCollision`). A rejected `add` leaves the log unchanged.
`merge` checks every incoming entry before it inserts any, so a rejected
`merge` also leaves the log unchanged. Decoding (Codable, and serde in
Rust) rejects a payload with conflicting duplicate ids and collapses
identical duplicates. The constructors (`GSetAuditLog(entries:)`, Rust
`from_entries`) still keep the last colliding entry; that divergence is
recorded in § 7 as BUG K-515 (R-164 item 2).

The ordered accessors (`orderedEntries`, `entries(forRow:)`, and
`entries(since:)`; Rust `ordered_entries`, `entries_for_row`,
`entries_since`) sort by HLC first, then by entry id bytes ascending, so
two entries with equal HLCs have one deterministic order in both ports.

`AuditValue` decodes from exactly one known, non-null key; any other
shape is a decode error.

Folding the audit log into projected row state is **not** owned by
this package: it lives in `SubstrateML.AuditLogFold`. This package
owns the data shape; the fold (which is non-trivial) is an algorithm
and lives one layer up.

### § 5.4 RowState, RowVerb, RowStateError

`RowState` enumerates the ten legal row states; `RowVerb` enumerates the
twelve mutation verbs the automaton accepts (capture, observe, mutate,
retract, promote, reject, supersede, decay, expire, contest,
resolveContest, tombstone).
`RowStateError` is the error type the row-state automaton (in
SubstrateLib) raises on an illegal transition.

Only the *enumerations* live here. The transition table, the
`validate(from:on:targetingFields:)` function, and the forbidden-
combinations check (cookbook §9.5 / I-22) live in
`SubstrateLib.RowStateAutomaton`.

### § 5.5 Lattice anchors

`LatticeAnchor` carries a UDC code plus an optional Wikidata Q-ID.
The substrate treats anchors as opaque values: equality, ordering,
and serialization are defined, but UDC validation (legal code
syntax, prefix existence) is the responsibility of EngramLib at the
storage layer. Substrate consumers receive an anchor and pass it
through.

### § 5.6 Matrices

The four matrix carriers, `MatrixF` (field presence), `MatrixC`
(confidence, derived from F), `MatrixO` (cooccurrence keyed pairs),
`MatrixT` (temporal causality), are *value types*. They carry the contents
and the key schema; the *operations* over them (decay model, NMF
factorization, eigenvalue centrality) live in SubstrateML. A matrix
is movable between kits as a value; a matrix decayed-over-time is a
new matrix.

### § 5.7 Algebra primitives (scalar reference)

`Hamming`, `SimHash`, `ORReduce`, `BitwiseArithmetic`, `FNV`, and
`Jaccard` each provide a **scalar reference implementation** of their
operation. The reference is the canonical oracle: hardware-dispatched
implementations in SubstrateKernel must produce identical output on
every input.

The reference implementations are bit-identical across ports per
I-7 and gated by conformance vectors (cookbook §17.6, M8).

`Hamming` distance and similarity read only bits 0 to 3 of the
`BlockMask` (blocks 0 to 3). Bits 4 to 7 are ignored, and the
similarity denominator counts only the blocks the mask defines, so a mask
with stray high bits gives the same result as the mask without them.

`Jaccard` computes Jaccard set similarity and distance over 256-bit
fingerprints: `similarity(a, b) = popcount(a AND b) / popcount(a OR
b)`, `distance(a, b) = 1 − similarity`. Both operands are integer
popcounts (bit-identical across ports); only the final division is
floating-point, making it IEEE-754-identical given the same small
integer inputs. **Empty-union convention:** two all-zero fingerprints
return similarity 0.0 (not 1.0): no evidence must never read as
perfect match. Lives in SubstrateTypes (Layer 1) because the
underlying operations (AND, OR, popcount) are the same Fingerprint256
algebra Hamming uses. Conformance digest `0x2fe8941e` (cookbook §8.21),
pinned in-package in both ports (§ 7).

### § 5.8 ContentHash

`ContentHash` is a typed 32-byte SHA-256 digest of a leaf payload
(drawer content + vectors). It is semantically distinct from
`MerkleRoot`: the type system prevents mixing them.

The `tombstone` sentinel is the SHA-256 of the bare TOMBSTONE domain
tag byte (0x02). SubstrateTypes computes no SHA-256 (I-30 layering:
the hash lives above this package), so the sentinel is stored as a
byte literal. In SubstrateKernel, Swift `SHA256Tests.swift`
`tombstoneTagByteDigest` and Rust `sha256_vectors.rs`
`tombstone_tag_byte_digest` pin SHA-256([0x02]) to copied hex with the same
bytes as this literal. Their empty-root counterparts,
`interiorTagByteDigest` and `interior_tag_byte_digest`, pin
SHA-256([0x01]) to copied hex with the same bytes as the `MerkleRoot.empty`
literal (§ 5.9). The four tests compare against copied hex; they do not
reference `ContentHash.tombstone` or `MerkleRoot.empty`. The sentinel is
byte-identical across Swift and Rust.

**Hex input.** Decoding a `ContentHash` from its hex form accepts exactly
64 UTF-8 bytes, each an ASCII digit `0`–`9` or a hex letter `a`–`f` or
`A`–`F`. A sign, a `+`, a `0x` prefix, or any other byte is rejected with
`ContentHashError`.

### § 5.9 MerkleRoot

`MerkleRoot` is a typed 32-byte hash of an interior node's children.
It summarizes a subtree (room, wing, or estate), not a single
payload.

The `empty` sentinel is the SHA-256 of the bare INTERIOR domain tag
byte (0x01): a node with zero live children. For the same I-30
layering reason it is stored as a byte literal. SubstrateKernel's Swift
`interiorTagByteDigest` (`SHA256Tests.swift`) and Rust
`interior_tag_byte_digest` (`sha256_vectors.rs`) pin SHA-256([0x01]) to
copied hex with the same bytes as this literal; as § 5.8 explains, they do
not reference `MerkleRoot.empty`. The sentinel is byte-identical across
Swift and Rust.

**Hex input.** The same rule as `ContentHash` (§ 5.8): exactly 64 UTF-8
bytes of ASCII hex digits, with anything else rejected by `MerkleRootError`.

### § 5.10 SnapshotId

`SnapshotId` is a UUID wrapper for the snapshot registry. It prevents
accidental substitution of drawer, node, or estate identifiers at
the type level.

**UUID string input.** A UUID string must be exactly 36 ASCII bytes in the
8-4-4-4-12 layout: `-` at byte offsets 8, 13, 18 and 23, and a hex digit
(either case) at every other offset. Anything else is rejected: Swift
`SnapshotId.init(from:)` throws `SnapshotIdError.invalidUUID`, Swift
`init?(uuidString:)` returns nil, and Rust `SnapshotId::from_uuid_string`
returns `Err(SnapshotIdError::InvalidUUID(...))`.

Swift `AuditEntry.rowID` and `originRowID` apply the same rule through
`SnapshotId`'s parser in the custom decoder (`GSetAuditLog.swift:78-108`),
throwing `DecodingError.dataCorrupted` for an invalid UUID string. Rust GSet
`row_id` and `origin_row_id` serde applies the same rule and converts the
parser error with `serde::de::Error::custom` into the deserializer's
`D::Error` (`serde_json::Error` for JSON).
Both ports accept canonical uppercase and lowercase UUID strings and reject
the same seven noncanonical strings pinned by Swift
`GSetAuditLogTests.serdeRejectsNoncanonicalUuids` and Rust `gset.rs`
`serde_rejects_noncanonical_uuids`. Both also reject canonical UUID strings
followed by NUL, with or without a further suffix, pinned by Swift
`GSetAuditLogTests.serdeRejectsNulSuffixedUuids` and Rust `gset.rs`
`serde_rejects_nul_suffixed_uuids`.

### § 5.11 AsOfCoordinate

`AsOfCoordinate` is a discriminated value for temporal reads:
`.present` means the live state; `.asOf(hlc)` means the state at
that HLC. The discriminant prevents the class of bug where a zero HLC
is passed meaning "present" and the temporal filter interprets it as
the epoch. `.present` and `.asOf(HLC.zero)` are always distinct.

### § 5.12 MerkleDomain

`MerkleDomain` carries the four frozen domain-separation tag
constants: `LEAF` (0x00), `INTERIOR` (0x01), `TOMBSTONE` (0x02),
`COMMITMENT` (0x03). These are one-byte prefixes prepended before
hashing to prevent cross-domain collisions. Values are conformance-
frozen by the Merkle commitment bakeoff (DECISION_MERKLE_COMMITMENT_BACKENDS_2026-06-21) and must be byte-identical across ports.

### § 5.13 Epoch milliseconds

Every narrowing of an instant to integer epoch milliseconds goes
through one function per port: Swift `EpochMillis.from(_ date: Date)`,
Rust `epoch_millis::epoch_millis_from_secs(secs: f64)`. The rule is the
same in both:

- **Round to the nearest millisecond, halves away from zero.** Never
  truncate. A `Date` is a Double count of seconds from 2001-01-01, and
  `timeIntervalSince1970` adds 978 307 200 to it. An f64 epoch-seconds
  value has the same kind of error. Many whole-millisecond instants sit
  a hair below the integer, so `Int64(t * 1000)` or `(secs * 1000.0) as
  i64` reads one millisecond low. Before 2001 that is a large share of
  values in Swift and about one percent in Rust, at different instants.
  The error is far below half a millisecond, so rounding recovers the
  exact millisecond for every representable instant. It takes a
  sub-millisecond instant to its nearest millisecond.
- **NaN gives 0. Out of range clamps** to `Int64.max` / `Int64.min`
  rather than trapping.

The FactExtractionKit providers do not depend on this package, so they
carry their own copy of the rule (`UnixMilliseconds.from`). The
ConvergenceKit Apple Security proof-of-possession encoder carries its
own already-rounding narrowing for the same reason.

One exception keeps truncation on purpose: the
SubstrateML ambient feature extractors (`FeatureExtractors.swift`
`HealthKitExtractor` / `EventKitExtractor`, Rust `feature_extractors.rs`).
- They hash the Double-seconds sample fields `endDate` / `startDate` scaled
  by 1000 and truncated toward zero, and the value feeds a persisted SimHash
  fingerprint. Rounding it would change stored fingerprints.
- The clamp now matches too. Rust's `(x * 1000.0) as i64` saturates (NaN
  gives 0; out of range, including the infinities, gives `i64::MIN` /
  `i64::MAX`). Swift applies the same rule through
  `FeatureNarrowing.int64` instead of the trapping `Int64(x * 1000)`.
- Finite in-range values truncate as before, so both ports agree on every
  input, and no stored fingerprint changes (SUBSTRATEML_SPEC § 5.9; shared
  table `SubstrateML/Tests/SharedVectors/ambient_narrowing.tsv`).

### § 5.14 Decoding CountVector256 and the hyperplane types

Decoding these three types from their JSON wire form (Codable / serde)
checks each type's rules. Data that breaks a rule is refused with an
error (Swift `DecodingError.dataCorrupted`, Rust a serde error); it never
traps or panics.

- **`CountVector256`:** `counts` has exactly 256 entries.
- **`Hyperplane`:** `positiveMask` and `negativeMask` have equal length,
  `bitLength` is not negative, and the masks cover `bitLength` bits.
- **`HyperplaneFamily`:** `blockIndex` is in 0...3, `inputBitLength` is
  not negative, there are exactly 64 planes, and every plane's
  `bitLength` equals `inputBitLength`.

In Rust, a negative value and a `counts` array of the wrong length are
refused by the field types themselves (`usize`, `[u32; 256]`). Encoding
is unchanged. Pinned by Swift
`CountVector256Tests.countVectorDecodeRefusesWrongCountsLength` and
`HyperplaneFamilyTests.hyperplaneDecodeRefuses*` /
`hyperplaneFamilyDecodeRefuses*` /
`hyperplaneDecodeAcceptsMasksCoveringBitLengthExactly`, and their Rust
twins `count_vector_decode_refuses_wrong_counts_length` (`count_vector.rs`)
and `hyperplane_decode_refuses_*` / `hyperplane_family_decode_refuses_*` /
`hyperplane_decode_accepts_masks_covering_bit_length_exactly`
(`hyperplane.rs`).

### § 5.15 Reading a JSON whole number exactly

Every kit that reads a whole-number field written as a JSON number reads
it through one function per port in this package. The function takes
the number's text exactly as written and an inclusive range the caller
gives, and returns the whole number or a refusal. The range bounds and
the result are 128-bit signed (Swift `Int128`, Rust `i128`), so the one
function serves both signed and unsigned 64-bit fields; the caller
narrows the result, which its range already guarantees fits (ADR 0295). The rule is
the same in both ports:

- **Exact, never through a double.** The value judged is the exact
  decimal value of the text, whatever its form: integer, point or
  exponent (`1000`, `1000.0`, `1e3` and `10e2` are all 1000; `1000e-3`
  is 1).
  Nothing is rounded to a double or to anything else, and nothing is
  truncated.
- **A fraction is refused at any magnitude.** `1000.5` is refused, and so
  is `4503599627370497.5`, which a read through a double would see as a
  whole number. Trailing zeros after the point are accepted at any
  length. There is no digit-count limit.
- **Out of range is refused,** never clamped, saturated or wrapped.
- **The written exponent** (leading zeros do not count) has a magnitude
  of at most 127; a larger one is refused whatever the value, so `0e400`
  is refused.
- **`-0` and `-0.0` read as 0.**

The callers are ModelRuntimeKit's descriptor fields (MODELRUNTIMEKIT_SPEC
§ Package identity and loading), ConvergenceKit's timestamp payload
(CONVERGENCEKIT_INTERFACE, Timestamp payload) and QueueKit's integer job
fields (QUEUEKIT_SPEC C-8). Each gives its own range and keeps no reader
of its own (ADR 0292). The shared test vectors pin each form and edge
with one outcome in both ports. Status: the function, its vectors and the
three kits' move onto it are in one conversion, not yet on develop; its
names go in SUBSTRATETYPES_INTERFACE when it lands.

## § 6: Error model (conceptual)

Errors raised by SubstrateTypes are limited to:

- `Fingerprint256Error`: input length mismatch on construction.
- `HLCError`: invalid wire format on deserialize (`invalidWireLength`):
  the 16-byte wire buffer was the wrong length. Per cookbook §5.2
  the HLC triple is `(physicalTime: Int64, logicalCount: Int32,
  nodeID: Int32)`; a logical count past `Int32.max` carries into the
  physical part (§ 5.2). `counterExhausted` (Rust `CounterExhausted`) is
  raised by `send`, `receive` and `HLC.advanced()` only at
  `(Int64.max, Int32.max)`, which has no successor.
- `RowStateError`: re-raised by `RowStateAutomaton` in SubstrateLib;
  the enumeration lives here.
- `ContentHashError`: invalid hex length or character on decode.
- `MerkleRootError`: invalid hex length or character on decode.
- `SnapshotIdError`: invalid UUID string on decode.
- `GSetAuditLogError`: `idCollision(id:)`, raised by `add` and `merge` when
  an incoming entry reuses an id with different content (Rust
  `GSetError::IdCollision`).
- `MatrixWireError`: raised by the wire readers (`readWire` / `read_wire`)
  of `MatrixF`, `MatrixC`, `MatrixO` and `MatrixT`: `lengthMismatch`,
  `fieldOutOfRange`, `unsortedKeys`, `duplicateKey`.
- Decode refusals of `CountVector256`, `Hyperplane` and
  `HyperplaneFamily` (§ 5.14): Swift `DecodingError.dataCorrupted`, Rust a
  serde error from deserialize. No new error type.

No I/O errors, no allocation errors beyond what the standard library
raises, no concurrency errors (the package has no concurrent state).

## § 7: Conformance requirements

Per I-7 and the conformance gate (cookbook §17.6, M8), this package
ships shared conformance vectors that the Swift and Rust ports must
both pass:

- **Fingerprint256 vectors:** XOR identity, XOR commutativity, XOR
  associativity, integer-hash stability, hash domain (all-zero
  reserved).
- **HLC vectors:** total ordering, generator monotonicity, receive
  step, the carry at `Int32.max`, and the `counterExhausted` refusal.
- **Algebra vectors:** Hamming distance over fixed pairs, SimHash
  signing of fixed inputs against a fixed hyperplane family,
  OR-reduce over fixed bit-arrays, FNV hashing over fixed strings,
  bitwise rotations, Jaccard similarity over fixed fingerprint pairs
  (including the empty-union edge case; canonical test vector digest
  `0x2fe8941e`).
- **Audit log vectors:** G-Set merge idempotence, dedup on identical
  entries, id-collision rejection, and HLC-then-id ordering.
- **Epoch-millisecond vectors:** `Tests/Conformance/epoch_millis_rounding.json`.
  It holds 50 ISO 8601 caller strings with their exact millisecond,
  including instants that truncation misses in each port, pre-1970
  instants, offsets and fraction lengths. It also holds 8 sub-millisecond
  instants. Swift `EpochMillisTests` checks the Date path. The aria-mcp
  `epoch_millis_rounding_fixture` checks the Rust parse
  (`rfc3339_millis`) and `epoch_millis_from_secs`. The Swift
  `AriaV2InstantTests` checks the Swift parse.

The vectors live in `tests/` directories of both legs and are
run by CI on every commit. A diff in any vector (between Swift and
Rust output for the same input, or between either port and the
shared expectation) fails the conformance gate.

**Jaccard digest.** Both ports pin the 34 harness cases and their digest
in-package (Swift `JaccardTests.swift`; the Rust `jaccard.rs` tests). The
digest is CRC-32/ISO-HDLC over, for each case in id order, the
similarity's 8 little-endian bytes followed by the distance's 8
little-endian bytes (544 bytes). The CRC is `0x1e94e82f`, whose
little-endian byte hex form is the conformance value `0x2fe8941e` cited in
§ 5.7.

**Known divergence (BUG K-515).** The `GSetAuditLog` constructors
(`GSetAuditLog(entries:)`, Rust `from_entries`) keep the last entry for a
colliding id instead of rejecting it, as § 5.3 requires of `add` and
`merge` (R-164 item 2). The signature change remains pending a
coordination decision, because SubstrateLib tests call the constructors.
