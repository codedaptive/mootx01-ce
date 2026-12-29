# CONVERGENCEKIT_PLAYGROUND_RULES changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from CONVERGENCEKIT_PLAYGROUND_RULES.md on 2026-12-09

### v0.5.0 -- 2026-11-02

Rule 6 gains the privacy-erasure consumer rule: an erasure writes an ordinary replicating row, drops the queued outbound entries of the erased keys and fences those keys (SPEC B-11, B-19) in every backend whose side declaration the composition has initialised. A handoff's fence read must see the committed fence to exclude the key; a read before that commit permits the send, and no handed-off batch is recalled. The receiver must reach the erased state in either arrival order. Rule 7 is unchanged. The SPEC cross-reference table and the MUST NOT assume list state the same limit. MINOR: a consumer rule is added; no rule is removed.

### v0.4.0 -- 2026-10-29

The two SPEC B-4 cross-references describe `appendOnly` as idempotent insert-if-absent on the primary key, not as an upsert. The policy table's `appendOnly` row and the idempotent-pull guarantee state that a record for a row the device already holds is never applied, whether its values are identical or differ. Rule 2 is unchanged.

### v0.3.0 -- 2026-10-14

Brought into line with the code. `ConflictPolicy` has five cases. The Rule 3 hook example receives an `AppliedBatch` and reads `batch.storage`; the hook is described as what it is, invoked by both engines in both ports after every pull batch that applied a row, and the manual post-`pull()` pass is kept as the option for code without a hook. Rule 4's alternative is no longer called a workaround. Rule 6's delete example uses `delete(table:where:)`. Rule 7 adds the lossless full-width HLC (`HLCWireRepresentation.fullWidthV2`, 16-byte `HLC.wireBytes`) and side-schema v10 full-width persistence. Rule 8 and the version-skew capability say that newer-schema records are held and replayed and only older-schema records raise `schemaMismatch`. Rule 9 states that `fieldLevelLWW` has shipped in both ports. The policy table records that `appendOnly` with `allowsTombstones` accepts remote deletes through the HLC gate. Stale-insert resurrection prevention moves to "MAY assume". The sensitivity-gated sync advisory describes the shipped retraction path through `OutboundSyncAuthorizing` and narrows the known limitation to `SensitivityFilteredStorage` used without an authorizer. Private document paths and internal review and decision identifiers are replaced by SPEC references or dropped.

### v0.2.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### v0.2 -- 2026-07-17
- Promoted all `[DRAFT: v1.2]` example labels to `[SHIPPED]`
  (`fieldLevelLWW`, `excludedColumns`, `postApplyIntegrityHook`: all
  shipped in ConvergenceKit v1.2).
- Removed `(v1.2-draft)` markers from Policy Decision Table, Capability
  Matrix, and SPEC cross-reference table.
- Updated B-6 cross-ref in Rule 7 to name both HLC packing layouts
  explicitly per SPEC §5 B-6 revision.
- Updated stale-insert note in MUST NOT (B-9 is shipped).
- Added Consumer Advisory: Sensitivity-Gated Sync (sensitivity-filtered storage precedent;
  critical wrapper-must-be-single-handle invariant; tier-rise retraction
  tracked follow-up).

### v0.1 -- 2026-07-16
Initial document. Establishes ten playground rules for consumers composing
PersistenceKit and ConvergenceKit for sync. Rules 1–9 are derived from the
concurrent multi-device architecture (2026-07-16). Rule 10, the Rule 6
pushOnly caveat and the Rule 7 slot-registry prerequisite note come from an
architecture review.

## 0.5.1 -- 2026-12-09

- kwvmtkyntnzkvzynwxzpxkyoloxxpxmx: land kwvmtkyntnzkvzynwxzpxkyoloxxpxmx (zone/ConvergenceKit)
