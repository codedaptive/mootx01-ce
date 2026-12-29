# SUBSTRATETYPES changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from SUBSTRATETYPES_INTERFACE.md on 2026-11-11

### 3.0.11 -- 2026-11-09

agent-aa424c8edf2238dc6 (SubstrateTypes)

### 3.0.10 -- 2026-11-09

agent-a3dab1b44ca7e2560 (SubstrateTypes)

### 3.0.9 -- 2026-11-09

Shares the SPEC 3.0.9 version (VERSIONING.md § 5 rule 6). PATCH: Rust aligns with Swift by omitting nil `AuditEntry` optional fields
from JSON; wire-shape tests pin omission and explicit-null decoding in
both ports, and § 7 test counts are updated.

### 3.0.8 -- 2026-11-09

Shares the SPEC 3.0.8 version (VERSIONING.md § 5 rule 6). PATCH:
documentation-only; consumers need not act (VERSIONING.md § 1.3).
(1) Document Swift and Rust `AuditEntry` decoding and validation errors.
(2) Clarify pairing-family seed and audit node ID comments in both ports.

### 3.0.7 -- 2026-11-08

PATCH: §7 Rust test counts follow the R-335 step 5 test changes (duplicate tests removed; Rust twins of Swift tests added). No contract change.

### 3.0.6 -- 2026-10-26

Shares the SPEC 3.0.6 version (VERSIONING.md § 5 rule 6). PATCH:
clarification of an existing requirement; consumers need not act
(VERSIONING.md § 3.3). The `HLC`, `HLCGenerator` entry states the order
and the one-generator-per-HLC-ordered-sequence obligation of SPEC I-28.
No interface, signature or concordance change.

### 3.0.5 -- 2026-10-25

Shares the SPEC 3.0.5 version (VERSIONING.md § 5 rule 6). PATCH:
documentation-only; consumers need not act (VERSIONING.md § 1.3). Wording
only: the paired SPEC's BUG K-515 known-divergence paragraph states the
pending signature change as a coordination decision (R-137). No interface,
signature or concordance change.

### 3.0.4 -- 2026-10-24

Shares the SPEC 3.0.4 version (VERSIONING.md § 5 rule 6). PATCH:
corrects behavior to the existing contract; consumers need not act
(VERSIONING.md § 1.3).
(1) BUG K-544: Swift `AuditEntry.rowID` and `originRowID` decode with the
strict UUID rule, pinned by `serdeRejectsNulSuffixedUuids` /
`serde_rejects_nul_suffixed_uuids`.
(2) Swift `AuditEntry` decoding rejects ids that are not exactly 32 bytes,
pinned for entries and whole logs by `serdeRejectsWrongLengthIds` /
`serde_rejects_wrong_length_ids` (SPEC § 5.3).
(3) The UUID string-input contract names the actual errors for Swift
`SnapshotId` decoding, Rust `from_uuid_string`, and Swift/Rust `AuditEntry`
decoding.
(4) § 7 `AuditEntry` and `GSetAuditLog` concordance rows are Confirmed, with
17 Swift tests and 16 Rust tests; G-Set source anchors are refreshed to the
declarations they name.

### 3.0.3 -- 2026-10-24

Shares the SPEC 3.0.3 version (VERSIONING.md § 5 rule 6). PATCH:
documentation corrections only; no API or behavior change.
(1) K-529: re-point each stale `file:line` source citation in § 7
(Swift/Rust Concordance), and the § 3 Jaccard Swift citation, to the
declaration it names. Citations in earlier changelog entries are historical
and are left as written.
(2) § 7 3-D bit tensor row: add the `bit_tensor.rs` test cell (3 tests).
(3) § 7 G-Set audit entry and G-Set audit log CRDT rows report 15 Swift
tests (14 Rust twins plus the Swift-only `auditValueWireShape`); the Rust
count remains 14.

### 3.0.2 -- 2026-10-24

Shares the SPEC 3.0.2 version (VERSIONING.md § 5 rule 6). PATCH:
documentation only; no API or behavior change. The Swift `AuditEntry`
NUL-suffix divergence is labelled `Known divergence (BUG K-544)` in the
`AuditEntry` concordance row and in the Rust `row_id` comment, and the
`GSetAuditLog` concordance row (which decodes whole logs through it) carries
the same label.

### 3.0.1 -- 2026-10-24

Shares the SPEC 3.0.1 version (VERSIONING.md § 5 rule 6). PATCH:
documentation corrections only; no API or behavior change.
(1) Label the constructor divergence BUG K-515 (R-164 item 2).
(2) Close K-516: SPEC §§ 5.8 and 5.9 cite SubstrateKernel's Swift
`tombstoneTagByteDigest` / `interiorTagByteDigest` and Rust
`tombstone_tag_byte_digest` / `interior_tag_byte_digest`. They pin
SHA-256([0x02]) / SHA-256([0x01]) against copied hex, not direct references
to the SubstrateTypes constants.
(3) K-517 (R-14): record Rust test renames
`contract_vectors_pin_all_widths_and_lattice_anchor` → `contract_vectors`,
`diversified_seed_contract_vectors` → `diversified_seed_vectors`, and
`canonical_hash_contract_vector` → `canonical_hash_vector`, plus the Swift
UUID-rejection twin `GSetAuditLogTests.serdeRejectsNoncanonicalUuids`.
(4) Record the known Swift `AuditEntry` NUL-suffix divergence in the
concordance and SPEC § 5.10, separately from the seven-string rejection
tests; no K-id is assigned.
(5) Correct both G-Set concordance rows to 14 tests in Swift
`GSetAuditLogTests.swift` and Rust `gset.rs`, and the Rust `hyperplane.rs`
count to 7.

### 3.0.0 -- 2026-10-24

Shares the SPEC 3.0.0 version (VERSIONING.md § 5 rule 6). MAJOR: Swift
`GSetAuditLog.add`/`merge` now require `try` for `throws(GSetAuditLogError)`,
all four Swift `readWire` methods change from Optional to
`throws(MatrixWireError)`, and Rust `add`/`merge` and the four `read_wire`
methods return `Result` (the readers replacing `Option`), so the signature
changes invalidate existing client code (VERSIONING.md §§ 1.1, 3.3).
New public error types are `GSetAuditLogError` (Rust `GSetError`) and
`MatrixWireError`. The hex and UUID input rules are stated for `ContentHash`,
`MerkleRoot` and `SnapshotId`; the `Hamming` mask bits 4 to 7 are stated as
ignored; the Jaccard digest is stated as pinned in-package. The Rust FNV-1a
consolidation changes no public surface. Concordance Rust test counts and
changed-file definition anchors are current; the wire-error description
states per-entry validation order, and the Rust matrix docs distinguish
update zero-cell removal from wire preservation.

### 2.3.0 -- 2026-10-18

Shares the SPEC 2.3.0 version (VERSIONING.md § 5 rule 6); the SPEC states
the 64-bit per-block seed ceiling (R-90). No signature changed.

### 2.2.0 -- 2026-10-18

Shares the SPEC 2.2.0 version (VERSIONING.md § 5 rule 6). The
`RowBitmaps.adjective` note no longer claims 12 packed 6-bit fields in one
`Int64` (SPEC I-3), and `ThreeDBitTensor` cites cookbook §4.1, not §6.7.
No signature changed.

### 2.1.0 -- 2026-10-14

Synced to the code in both ports; SPEC and INTERFACE now carry one
version. (1) §1: `Cargo.toml` has no required dependencies; `serde`,
`serde_repr` and `serde-big-array` are optional behind the
`serde-support` feature (newly documented); there is no `serde_json` or
`uuid` dependency. `Tests/Conformance/` listed; front-matter file count
is thirty-two. (2) §2: `Fingerprint256Error` is
`invalidWireLength(Int)` / `InvalidWireLength(usize)` in both ports;
Rust `HLC::zero()`, `GSetAuditLog::is_empty()` and
`RowBitmaps::BITMAPS_COUNT` added; Rust audit types use `RowId`;
matrix carriers list their full public surface in both ports;
`ThreeDBitTensor.rowCount`, the Rust `CountVector256` accessors and
`HyperplaneFamily` generation helpers added. (3) §3: `ORReduce` block
reduce takes `blocks: Set<Int>` plus `defaults` (Swift) and
`blocks_mask: u8` plus `defaults` (Rust). (4) §4: Fingerprint256 error
row corrected; hex/UUID errors are raised by the Decodable
`init(from:)`. (5) §5: all thirty-two Swift test files listed
(`Fingerprint256CombinatorsTests.swift`, not `Fingerprint256Tests.swift`);
shared fixtures live in this package's `Tests/Conformance/`. (6) §7:
source anchors and Rust test counts corrected to the code.

### 2.0.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.0.0 -- 2026-10-07
Major version for the removal recorded in 1.7.0: removing the public
`AuditEvent.withReason(_:)` is breaking under VERSIONING.md. No further surface change.

### 1.7.0 -- 2026-10-07
Removed the Swift `AuditEvent.withReason(_:)` copy helper (§2 and the
audit-event concordance row). Its callers annotated a gate event after
`AuditGate.admit`, which now takes the reason itself (SUBSTRATELIB_INTERFACE
1.5.0); the ports now agree, neither has a
copy helper.

### 1.6.1 -- 2026-10-05
§1 Swift source file count corrected to 32.

### 1.6.0 -- 2026-10-05
Added the epoch-millisecond narrowing. (1) §3: new `EpochMillis` (Swift) / `epoch_millis_from_secs` (Rust) section: round to nearest, NaN to 0, clamp, and the shared fixture `Tests/Conformance/epoch_millis_rounding.json`. (2) §6: the HLC example narrows with `EpochMillis.from` (it truncated). (3) §7: concordance row. (4) §1: file count and the Rust module list include `epoch_millis.rs`.

### 1.5.0 -- 2026-08-21
Added `Jaccard` algebra primitive, present in both ports since the W2.5/L7 Jaccard activation wave (M1). (1) §3: new `Jaccard` section documenting `similarity` and `distance` in both Swift (`Jaccard.swift:20`) and Rust (`jaccard.rs:10`), with the empty-union convention (both-zero → `0.0`) and conformance CRC `0x2fe8941e`. (2) §5: `JaccardTests.swift` added to the Swift conformance test entry point list. (3) §7: concordance row for `Jaccard namespace / jaccard::*` with parity note and vector binding. (4) §1 Rust module list updated to include `jaccard.rs`.

### 1.4.0 -- 2026-07-16
Concordance table corrections and parity additions adopted from the Community edition 1.1.x line. (1) `Row` concordance row corrected: both ports inline three bitmap fields directly; no `RowBitmaps` carrier; no `createdAt` field. (2) `FingerprintBuilder` concordance row added for both ports. (3) `RowState` concordance row expanded to include cluster helpers and `description`/`token()` detail. (4) `RowStateCluster.isActive` / `is_active()` parity note added. (5) `RowVerb::token()` Rust-only detail moved to concordance table.

### 1.3.0 -- 2026-07-16
Added missing public surface found during full audit. (1) `FloatSimHashPlanes`: a public type in both ports absent from the doc (Swift 30th file, Rust `float_simhash_planes.rs`; §1 file count corrected, §2 new section, §7 concordance row added). (2) `HLC.advanced()` / `HLC.physicalSecondsSinceEpoch()`: present in both ports since initial commit, not documented; added to §2 HLC block and concordance. (3) `HLC.init(physicalTime:logicalCount:nodeId:)`: Swift-only back-compat alias; documented with note. (4) `RowState` cluster helpers: `cluster`, `isActiveCluster`, `activeClusterUpperBoundRaw`, `cluster(ofRawState:)` and `description` conformance (Swift); Rust `ACTIVE_CLUSTER_UPPER_BOUND_RAW`, `from_raw`, `cluster`, `is_active_cluster`, `cluster_of_raw_state` equivalents added with parity notes. (5) `RowVerb::token()`: Rust-only method returning the lowercase verb string; documented with parity note. (6) `LatticeAnchor.udcQid(_:qid:)` / `udc_qid()`: both ports, omitted since initial doc; added to §2 and concordance. (7) `LatticeAnchor::fnv1a64()`: Rust-only helper; documented with parity note. (8) `RowStateError.description`: `CustomStringConvertible` conformance; added to §2.

### 1.2.0 -- 2026-06-20
Added five new types for the node-integrity contract content-integrity and snapshots: ContentHash, MerkleRoot, SnapshotId, AsOfCoordinate, MerkleDomain (§2). Updated §1 file count from 24 to 29. Added ContentHashError, MerkleRootError, SnapshotIdError to §4. Added nine concordance rows to §7. Updated Rust module list.

### 1.1.0 -- 2026-06-17
Added `reason: String?` / `reason: Option<String>` field to `AuditEvent` in both ports (A-8: audit reason persistence). The field is nil/None when no caller reason is supplied and is persisted as nullable TEXT in the `_storagekit_audit` table's `reason` column. Added `withReason(_:) -> AuditEvent` copy helper (Swift). Updated concordance table row and init signature accordingly.

### 1.0.1 -- 2026-06-14
§ 7 Concordance: corrected the stale `RowStateError` source-line citations (Swift `RowState.swift:65`→`:137`, Rust `row_state.rs:104`→`:185`) to the actual enum definition lines, and named the Rust variants (`IllegalTransition`/`ViolatesInvariant`). Variant names were already correct throughout (`illegalTransition`/`violatesInvariant`); no `forbiddenCombination` case exists in the source.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from SUBSTRATETYPES_SPEC.md on 2026-11-11

### 3.0.10 -- 2026-11-09

agent-aa424c8edf2238dc6 (SubstrateTypes)

### 3.0.9 -- 2026-11-09

PATCH: Rust aligns with Swift by omitting nil `AuditEntry` optional fields
from JSON; wire-shape tests pin omission and explicit-null decoding in
both ports. The paired INTERFACE updates its § 7 test counts.

### 3.0.8 -- 2026-11-09

PATCH: documentation-only; consumers need not act (VERSIONING.md § 1.3). The companion interface documents existing `AuditEntry` decoding errors; the specification is unchanged.

### 3.0.7 -- 2026-11-08

PATCH: Version follows the shared kit version (INTERFACE 3.0.7). No contract change.

### 3.0.6 -- 2026-10-26

PATCH: clarification of an existing requirement with no substantive
change; consumers need not act (VERSIONING.md § 3.3). I-28 now says what
the one-generator rule covers: every stamp in one HLC-ordered sequence
(the estate audit log, and any table or queue that orders or pages by
its `hlc`) comes from one generator, and the audit log's generator is
the estate's generator. It gives the reason, the lexicographic order on
`(physicalTime, logicalCount, nodeID)` under which independent
generators that share a `nodeID` can mint equal stamps, and it states
the rule as an obligation on the code that holds generators. The
§ 2 scope bullet and the § 5.2 `nodeID` entry match. No code, signature,
vector or behavior change.

### 3.0.5 -- 2026-10-25

PATCH: documentation-only; consumers need not act (VERSIONING.md § 1.3).
Wording only: the BUG K-515 known-divergence paragraph states the pending
signature change as a coordination decision (R-137). No contract, behavior,
constructor name or identifier change.

### 3.0.4 -- 2026-10-24

PATCH: corrects behavior to the existing contract; consumers need not act
(VERSIONING.md § 1.3).
(1) BUG K-544: Swift `AuditEntry.rowID` and `originRowID` decode with the
strict UUID rule in § 5.10, pinned by `serdeRejectsNulSuffixedUuids` /
`serde_rejects_nul_suffixed_uuids`.
(2) Swift `AuditEntry` decoding rejects ids that are not exactly 32 bytes;
§ 5.3 pins the rule for entries and whole logs with
`serdeRejectsWrongLengthIds` / `serde_rejects_wrong_length_ids`.
(3) § 5.10 names the actual errors for Swift `SnapshotId` decoding, Rust
`from_uuid_string`, and Swift/Rust `AuditEntry` decoding.
(4) The paired INTERFACE's `AuditEntry` and `GSetAuditLog` concordance rows
are Confirmed, with 17 Swift tests and 16 Rust tests; source anchors are
refreshed to the declarations they name.

### 3.0.3 -- 2026-10-24

PATCH: documentation corrections only; no API or behavior change. Version
kept in step with INTERFACE 3.0.3, which re-points its stale source-line
citations (K-529), corrects the Swift G-Set test count and adds the
`bit_tensor.rs` test cell in its § 7 concordance. No SPEC content change.

### 3.0.2 -- 2026-10-24

PATCH: documentation only; no API or behavior change. The Swift `AuditEntry`
NUL-suffix divergence (§ 5.10) is labelled `Known divergence (BUG K-544)`
(R-164 item 2); the INTERFACE concordance rows carry the same label.

### 3.0.1 -- 2026-10-24

PATCH: documentation corrections only; no API or behavior change.
(1) Label the constructor divergence BUG K-515 (R-164 item 2).
(2) Close K-516: §§ 5.8 and 5.9 cite SubstrateKernel's Swift
`tombstoneTagByteDigest` / `interiorTagByteDigest` and Rust
`tombstone_tag_byte_digest` / `interior_tag_byte_digest`. They pin
SHA-256([0x02]) / SHA-256([0x01]) against copied hex, not direct references
to the SubstrateTypes constants.
(3) K-517 (R-14): record Rust test renames
`contract_vectors_pin_all_widths_and_lattice_anchor` → `contract_vectors`,
`diversified_seed_contract_vectors` → `diversified_seed_vectors`, and
`canonical_hash_contract_vector` → `canonical_hash_vector`, plus the Swift
UUID-rejection twin `GSetAuditLogTests.serdeRejectsNoncanonicalUuids`.
(4) Document the known Swift `AuditEntry` NUL-suffix divergence separately
from the seven-string rejection tests; no K-id is assigned.
(5) Correct the paired INTERFACE counts: Swift `GSetAuditLogTests.swift`
and Rust `gset.rs` each have 14 tests; Rust `hyperplane.rs` has 7.

### 3.0.0 -- 2026-10-24

MAJOR: Swift `GSetAuditLog.add`/`merge` now require `try` for
`throws(GSetAuditLogError)`, all four Swift `readWire` methods change from
Optional to `throws(MatrixWireError)`, and Rust `add`/`merge` and the four
`read_wire` methods return `Result` (the readers replacing `Option`), so the
signature changes invalidate existing client code (VERSIONING.md §§ 1.1, 3.3).
(1) § 5.3: `GSetAuditLog.add` and `merge` reject an id collision
with different content (`GSetAuditLogError.idCollision`; Rust
`GSetError::IdCollision`); `merge` is atomic; the ordered accessors sort by
HLC then id bytes; `AuditValue` decodes from exactly one known non-null key.
The constructors keep last-write-wins, recorded as a known gap in § 7.
(2) § 5.8 to § 5.10: `ContentHash` and `MerkleRoot` hex input is exactly 64
ASCII hex digits; `SnapshotId` UUID string input is exactly the 8-4-4-4-12
layout. (3) § 5.7: `Hamming` reads only mask bits 0 to 3. (4) § 6: adds
`GSetAuditLogError` and `MatrixWireError`. (5) § 7: the Jaccard digest is
pinned in-package in both ports, and its known gap is closed; the
SubstrateKernel bridge gap stays open. (6) Internal only: Rust has one
FNV-1a 64; no public surface change.

### 2.3.0 -- 2026-10-18

§ 2: the hyperplane family states that per-block seeds carry at most 64
bits of the base seed, by design (R-90).

### 2.2.0 -- 2026-10-18

Rulings on the comment-review-1017 unclear items. (1) I-2 and I-3:
`RowBitmaps` is three `Int64` columns (192 bits, cookbook §2.1);
`BitVector216` is the abstract 216-cell grid, of which `RowBitmaps`
carries part. (2) § 5.3: `AuditEvent` fields are listed as the code has
them; the provenance bitmap travels in the bitmap triple. (3) I-22: the
twelve `RowVerb` cases are stated without the cookbook §10 attribution;
they are neither the §9.2 alphabet nor the nine verbs. (4) § 5.8 and §
5.9: the byte-literal sentinels cite I-30 layering, not I-25. (5) § 2:
`ThreeDBitTensor` cites cookbook §4.1 (I-18), not §6.7. (6) § 7: Known
gaps record the unchecked Jaccard digest and the missing bridge test.

### 2.1.0 -- 2026-10-14

Synced to the code; SPEC and INTERFACE now carry one version (this
document moves from 1.4.3). (1) § 3: the Rust crate depends on `std`
only; serde is optional behind the `serde-support` feature, now
documented with what it enables. (2) § 2: scope lists `RowStateCluster`
and `FloatSimHashPlanes`. (3) I-5 and § 5.2: HLC fields are
`physicalTime`/`logicalCount`/`nodeID`; the generator method is
`receive(remote:now:)`. (4) § 5.3: `AuditEntry` field list matches the
code. (5) § 5.6: `MatrixF` is field presence and `MatrixC` is
confidence.

### 1.4.3 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.4.2 -- 2026-10-05
§ 5.13: the SubstrateML ambient-feature exception now clamps as Rust does in both ports (NaN gives 0; out-of-range values saturate). Truncation is kept for finite in-range values, so stored fingerprints do not change.

### 1.4.1 -- 2026-10-05
§ 5.13 names the SubstrateML ambient-feature exception (truncation kept in both ports; it feeds persisted fingerprints).

### 1.4.0 -- 2026-10-05
Added § 5.13 Epoch milliseconds. Every instant-to-milliseconds narrowing rounds to the nearest millisecond (halves away from zero) through `EpochMillis.from` (Swift) or `epoch_millis_from_secs` (Rust). NaN gives 0 and out-of-range values clamp. § 2 scope lists it. § 7 adds the shared fixture `Tests/Conformance/epoch_millis_rounding.json`.

### 1.3.0 -- 2026-08-21
Added `Jaccard` to the algebra-primitives surface (§ 2, § 5.7, § 7). Jaccard set similarity and distance over 256-bit fingerprints (cookbook §8.21, CRC `0x2fe8941e`): `similarity(a, b) = popcount(a AND b) / popcount(a OR b)`, `distance = 1 − similarity`. Empty-union convention: both-empty → 0.0. Lives in SubstrateTypes (not SubstrateML) because the underlying operations are the same `Fingerprint256` algebra Hamming uses. Conformance vectors pinned in the harness (`vectors/jaccard.json`); gated since W2.5 Track M1 activation. Updated I-25, §5.7 scalar-reference description, and §7 conformance vectors list.

### 1.2.0 -- 2026-07-16
Corrected § 5.4: `RowVerb` has twelve verbs (capture, observe, mutate, retract, promote, reject, supersede, decay, expire, contest, resolveContest, tombstone), not nine, and the earlier list of verb names (reanchor, withdraw, expunge, recall, propose, associate, learn) did not match the shipped enum. Corrected `RowState` description from "the legal row states" to "the ten legal row states" for consistency with the scale-gapped raw-value layout.

### 1.1.0 -- 2026-06-20
Added five new types for the node-integrity contract content-integrity and snapshots: ContentHash (§5.8), MerkleRoot (§5.9), SnapshotId (§5.10), AsOfCoordinate (§5.11), MerkleDomain (§5.12). Added three new error types to §6: ContentHashError, MerkleRootError, SnapshotIdError.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 3.0.12 -- 2026-11-11

- agent-a047222b0cea01647: SubstrateTypes Swift: decoding CountVector256, Hyperplane and HyperplaneFamily refuses data that breaks their rules with DecodingError.dataCorrupted instead of building an invalid value (Added: init init (packages/libs/SubstrateTypes/Sources/SubstrateTypes/CountVector256.swift), init init (packages/libs/SubstrateTypes/Sources/SubstrateTypes/HyperplaneFamily.swift))

## 3.0.13 -- 2026-11-22

- 2026-11-21 — agent-a949c3ba503a1040c (no K or R id recorded): the SubstrateTypes INTERFACE Fingerprint256 row and the package AGENTS.md no longer say the type has an XOR operator. XOR is reachable only through zip4 in both ports, as the code shows; the isZero and salted re-hash claims still hold. Documents only.

## 4.0.0 -- 2026-11-28

- prqkusvuxlpkzvrpuzprktxzvztkmnsm: SubstrateTypes: R-295 HLC carries at Int32.max and refuses (Int64.max, Int32.max) with counterExhausted; send/receive/advanced throw (Swift) / return Result (Rust); INTERFACE and AGENTS.md follow. Set r295, member 1 of 10 (carry of v5.4 agent-a5cad15 = tooling agent-ab59d75).
- pltskntmuwotnxpryrxlnovzqrsyprpy: SubstrateTypes: small-files conversion of both ports (moves only, public names and paths unchanged; HLC split redone over R-295), and the INTERFACE Doc-Level major line R-295 owed (fix-forward prqkusvu#1)
- nvnxuuwptvmysyvtoxvwxnykmxmwmtwy: orc: lane SPEC text (R-369) and public twins: MOOTFOUNDATIONMODELSKIT B-4 and the MOOTINTENTKIT capture row (grant-floor's contract), OBSERVERSINK SPEC (one-transaction migration, close waits for admitted calls), public twins of GENIUSLOCUSKIT_INTERFACE, LOCUSKIT_INTERFACE, OBSERVERSINK_INTERFACE and PERSISTENCEKIT_SPEC regenerated from their sources; R-376 and R-377; MODEL_ENGINE_TARGETS model-preparation and licensing sections move to a private engineering note
- puvutptykpplmkwvpxrxstlyrmwwmnkq: docs(substratetypes): SPEC states R-295's HLC carry and counterExhausted refusal

## 4.1.0 -- 2026-12-25

- muornyukoqumprqwnllpyptvwrxkzwtz: feat(SubstrateTypes): one JSON whole-number reader per port (Swift JSONWholeNumber.decode, Rust decode_json_whole_number): reads a JSON number as written into a caller-given 128-bit range, never through a double, with no digit-count limit; 215 shared conformance vectors

## 4.1.1 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
