---
title: SubstrateLib Specification
version: 5.0.1
status: active
date: 2026-12-09
description: "Behavioral specification for SubstrateLib: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SUBSTRATELIB_INTERFACE.md (the API surface this spec contracts)
  - docs/reference/SUBSTRATETYPES_SPEC.md (Layer 1: value types this package orchestrates)
  - docs/reference/SUBSTRATEKERNEL_SPEC.md (Layer 2: hot-path primitives this package composes)
  - docs/reference/SUBSTRATEML_SPEC.md (Layer 3: cold-path algorithms this package composes)
  - docs/engineering/GENIUSLOCUS_ENGINEERING_COOKBOOK.md (§5 audit log, §9 row-state automaton, §10 the nine verbs, I-22 / I-25 / I-26 / I-30)
purpose: |
  SubstrateLib is Layer 4 of the four-package substrate: the
  orchestration control surface that composes Layers 1-3 into a
  writable substrate. It owns the nine substrate verbs (the
  `Substrate` reference driver), the row-state automaton
  (`RowStateAutomaton`), and the single write-gate (`AuditGate`). Every mutation to a substrate row goes
  through this layer. The companion INTERFACE document carries the
  signatures.
---

# SubstrateLib Specification

## § 1: What this package is

SubstrateLib is the orchestration control surface of the substrate.
It is not data (those are SubstrateTypes), not hot-path bit
operations (those are SubstrateKernel), not cold-path algorithms
(those are SubstrateML). It is the *composition*: the layer that
takes the value types, calls the kernel primitives, runs the
algorithms, and assembles them into the nine substrate verbs and
the AuditGate write path.

This package is a **Lib**: no actors and no I/O. The gate, the
automaton, the Merkle pipeline and the keyed commitment are pure
functions over value types. Two types carry state. `Substrate`
(`Verbs.swift` / `verbs/substrate.rs`) is an in-memory reference verb driver:
a struct holding rows, audit events, the F/O/T matrices and the
HLC, mutated by its verb methods; a verb refused for want of a next
HLC stamp changes none of them (§ 5.1). `CommitmentAuditLog`
(`KeyedCommitmentAudit.swift` / `keyed_commitment/commitment_audit_log.rs`) is a G-Set
CRDT value with mutating `add` and `merge`. It depends on every layer below
it (Types + Kernel + ML) plus the IntellectusLib telemetry floor.

Consumers, from manifests and call sites in each port. Site lists below are
production examples unless labelled as tests. No kit and no app constructs
the `Substrate` reference driver, and `canTransition` / `verbs::can_transition`
have no caller outside this package, in either port.

- **LocusKit** (Swift and Rust, a declared dependency in both): its
  stores and source re-grade call the write gate and row-state automaton.
  Its Estate Merkle-rollup extension calls `MerkleHash`; its estate verbs
  build the audit events they author themselves directly, not through the gate.
  - `AuditGate.admit`: called by the stores and the source re-grade in
    both ports. Swift: the `DrawerStore+*.swift` write files (12 call sites
    in 11 files, for example `DrawerStore+GatedCaptureBody.swift:76`) and the
    re-grade files `FactSourceRegrade+DemotionEvent.swift`,
    `FactSourceRegrade+write.swift` and `LaxFactRegrade+MarkStoredFloor.swift` (3).
    Rust: `drawer_store_inmemory.rs` (10) and its `drawer_store_inmemory/`
    files `flip_state_in.rs`, `gated_column_write.rs`, `prepare_capture.rs`
    and `refresh_stored_fact.rs` (4), and `fact_source_regrade/demotion_event.rs`,
    `mark_whole_floor_without_source.rs` and `write.rs` (3). The estate-verb files
    (`Estate+*.swift`, `estate_verbs/`, `estate_rebin_room.rs`) do not call `admit`: a state
    change there goes through the store's `mutateState` / `mutate_state`,
    which does, and the events they author themselves are built as
    `AuditEvent` values directly (`Estate+RebinRoom.swift:85`;
    `estate_verbs/audit_markers.rs:114`, `estate_rebin_room.rs:95`).
  - Vocabulary: Swift `VocabularyValidator.freeze(union:)`
    (`LocusKitVocabulary.swift:73`, `FactSourceRegrade+DemotionEvent.swift:29`), Rust
    `audit_gate::freeze` (`vocabulary/frozen.rs:6`, `fact_source_regrade/demotion_vocabulary.rs:10`).
    The basis is read by Swift `Vocabulary.basis` (`DrawerStore+DeclaredSlots.swift:28`,
    `FactSourceRegrade+DemotionEvent.swift:62`, `FactSourceRegrade+write.swift:132`) and Rust
    `audit_gate::basis` (`drawer_store_inmemory.rs:3508`,
    `drawer_store_inmemory/gated_column_write.rs:36`, `drawer_store_inmemory/prepare_capture.rs:45`;
    `fact_source_regrade/demotion_event.rs:31`, `fact_source_regrade/write.rs:130`).
  - Content ID: production callers are Rust-only. Public `audit_gate::content_id`
    sites include `estate_verbs/audit_markers.rs:106`, `estate_rebin_room.rs:96`;
    `drawer_store_inmemory.rs:1628`, `:1692`, `:2713`, `:2826`, `:2871`, `:2927`,
    `:3069`; `fact_source_regrade/fact_event.rs:12`.
    Tests call it in both ports; Swift's `AuditGate.contentID` is `internal` but reachable
    via `@testable import SubstrateLib` (for example, `FactSourceRegradeTests+EventIDAndNoOp.swift:18`).
  - Row-state automaton: gated writes reach it through `admit`. Direct production
    examples: Swift `RowStateAutomaton.validate`
    (`DrawerStateValidator.swift:111`, `FactSourceRegrade+Access.swift:65`) and
    `RowStateAutomaton.transition` (`DrawerStateValidator.swift:54`). Rust:
    `row_state::validate` (`drawer_state_validator/validate_with_fields.rs:47`,
    `fact_source_regrade/demoted.rs:13`) and `row_state::transition`
    (`drawer_state_validator/validate.rs:34`). Tests also call `validate` in both ports
    (for example, Swift `FactSourceRegradeTests+DemotionTableCheck.swift:19`, Rust
    `tests/fact_source_regrade_tests/demotion_lifecycle_table.rs:26`). Access-field repair calls the
    forbidden-combination check directly: Swift `ForbiddenCombinations.check`
    (`AccessFieldRepair.swift:90`), Rust `row_state::check_forbidden_combinations` (`access_field_repair/fileable.rs:12`).
  - `MerkleHash`: the Merkle rollup calls it in both ports. Swift
    `Estate+MerkleRoots.swift`: `leaf` at `:49`, `interior(childHashes:)` at
    `:62`, `:75`, `:79`, `interior(childRoots:)` at `:81`, `:98`.
    Rust `merkle_rollup/estate_merkle_roots.rs`: `leaf` at `:75`, `interior` at `:90`,
    `:106`, `:113`, `interior_roots` at `:115`, `:136`. `tombstone` has no
    caller outside this package.
  - `KeyedCommitment` has no caller outside this package at this
    version, in either port.
- **CorpusKit** (Swift and Rust): `MerkleHash.leaf` and
  `MerkleHash.interior` for bundle content hashes. Swift `BundleStore.swift`:
  `leaf` at `:84`; `BundleStore+MerkleRoot.swift`: `leaf` at `:58`,
  `interior(childHashes:)` at `:69`, `:121`. Rust `bundle_store/open.rs`:
  `leaf` at `:44`; `bundle_store/rollup_corpus_merkle_root.rs`: `leaf` at `:60`,
  `interior` at `:69`; `bundle_store/corpus_merkle_roots.rs`: `interior` at `:82`.
- **GeniusLocusKit**: Rust (`[dependencies]`) uses only substrate-types
  re-exports, no symbol this package owns: `verbs::AuditEvent` in production
  (`coordinator/audit_trail.rs:22`, `coordinator/audit_events.rs:17`) and tests (including `tests/fact_identity_refresh_tests.rs:104`,
  `tests/rebuild_derived_accelerators_parity/support.rs:42`); `row_state::RowVerb` in tests only
  (`tests/composed_recall_verbs/support.rs:24`). Swift imports `SubstrateLib`
  (`GeniusLocusKit+createComposedSnapshot.swift:16`, test `MerkleCompositionTests.swift:7`) without
  using a SubstrateLib symbol or declaring the dependency in its package
  manifest; the module resolves through LocusKit and CorpusKit.
- **CognitionKit** (Rust `[dev-dependencies]` only): one test uses the
  `row_state::RowVerb` re-export (`rust/tests/composed_recall/support/seed.rs:22`). The Swift
  port does not depend on this package.

Other kits read substrate types directly from
SubstrateTypes/Kernel/ML without going through this layer.

The three retained symbols (`Substrate`, `RowStateAutomaton`,
`AuditGate`) share a structural property: they compose lower
layers into a coherent control surface. None of them decomposes
cleanly into Types, Kernel, or ML; pushing them down would either
duplicate logic across kits (violating I-25) or scatter the
single-hard-port control surface (violating I-30).

## § 2: Scope

This specification defines:

- The nine substrate verbs (the `Substrate` struct in Swift
  `Verbs.swift` / `verbs::Substrate` in the Rust `verbs` module) per
  cookbook §10:
  capture, reanchor, mutate, withdraw, expunge, recall, propose,
  associate, learn.
- The row-state automaton (`RowStateAutomaton`) (the transition
  table, the `validate(from:on:targetingFields:)` function, the
  forbidden-combinations check, the `BitmapFields` carrier) per
  cookbook §9.
- The AuditGate write-gate (`AuditGate.admit`): the single legal
  path to a substrate mutation, which:
  1. Validates the vocabulary (field existence, legal value, width).
  2. Validates the transition (calls `RowStateAutomaton.validate`).
  3. Validates the forbidden combinations (I-22).
  4. Read-modify-writes the FieldWrites into the prior bitmaps.
  5. Computes the content-ID hash.
  6. Emits one canonical `AuditEvent`.

- The Merkle content-integrity hash pipeline (`MerkleHash`) per
  the node-integrity contract §16: domain-separated SHA-256 hashing for leaf content,
  interior tree nodes, and tombstones.
- The keyed-commitment API (`KeyedCommitment`) per the node-integrity contract §17:
  HMAC-SHA256 commitment for expunge provenance, plus the
  `CommitmentAuditLog` G-Set CRDT for audit trail.

This specification does NOT define:

- API signatures: those live in `SUBSTRATELIB_INTERFACE.md`.
- The value types these verbs operate on: those live in
  `SUBSTRATETYPES_SPEC.md`.
- The hot-path primitives AuditGate consumes (BitField, SHA256):
  those live in `SUBSTRATEKERNEL_SPEC.md`.
- The cold-path algorithms verbs may call (AuditLogFold, MatrixDecay):
  those live in `SUBSTRATEML_SPEC.md`.
- Per-verb storage I/O: that's PersistenceKit's job; verbs here
  produce audit events and write through a `StorageRow` interface
  that consumers implement. At this version the `Substrate` value
  holds rows and audit events in memory and writes through no
  storage interface; see § 9, BUG-6.
- The kit-side use of the gate, the automaton and `MerkleHash`: that lives
  in `LOCUSKIT_SPEC.md` (and the spec of any other consuming kit). No kit
  drives the `Substrate` reference driver at this version, so there is no
  kit-side driver glue to specify.

## § 3: Position in the kit family

```
              SubstrateLib              ← THIS PACKAGE (orchestration)
                ↑    ↑    ↑    ↑
       SubstrateML  ↑   SubstrateKernel ↑
                ↘  ↑  ↙             IntellectusLib (telemetry floor)
              SubstrateTypes
```

**Depends on:** `SubstrateTypes`, `SubstrateKernel`, `SubstrateML`,
`IntellectusLib`.

`IntellectusLib` is a permitted lower-layer dependency: the
zero-dependency telemetry floor (no substrate imports). It sits
below SubstrateLib without inverting layering.

**Consumed by:** `LocusKit` (the gate, the automaton and `MerkleHash`,
both ports), `CorpusKit` (`MerkleHash`, both ports), `GeniusLocusKit`
(Rust, through the substrate-types re-exports; the Swift port imports the
module without using it), and `CognitionKit` (Rust dev-dependency, one
test, through the same re-exports). See § 1 for the call sites.
Internal tests + conformance gates also consume.

## § 4: Invariants

- **I-1.** The verbatim rung is immutable. No verb rewrites a
  row's `content`: it is set at capture and only cleared at
  expunge, where it is set to `nil` / `None` (Swift `Verbs.swift:147`
  set, `:403` cleared; Rust `verbs/substrate/substrate_impl.rs:104` set,
  cleared in `expunge`).
- **I-22.** Forbidden state combinations (cookbook § 9.5 and § 9.9): a secret
  row (sensitivity raw 48) is never exportable (exportability raw
  32), whatever its state. `ForbiddenCombinations.check` /
  `row_state::check_forbidden_combinations` refuses it
  (`RowStateAutomaton.swift:176-179`;
  `row_state/check_forbidden_combinations.rs:27-30`), together
  with the § 5.2 S-1, S-2 and S-4 safety rules, and both the gate
  and the automaton run that check on every gated write. The mutation
  kinds are closed: `RowVerb` (SubstrateTypes) is a fixed enum of
  twelve lifecycle verbs, and the automaton and the gate accept no
  other.
- **I-25.** Each algebra primitive has one canonical implementation.
  AuditGate, RowStateAutomaton, and Verbs are themselves
  one-implementation-per-port; they are the *composition* over the
  lower-layer primitives.
- **I-26.** Every row creation emits a gated genesis event (the
  capture verb produces one through AuditGate per §10.1).
- **I-27.** Integrity triangle, leg 2 (the content-plus-HLC seal):
  `admit` computes SHA-256 over the estate, row, the full HLC wire
  bytes (maker node id included), the recorded verb name, the
  after-bitmaps and the after-anchor, and folds it into the event
  id (`AuditGate+Admit.swift:113`, `contentID` at
  `AuditGate+ContentID.swift:13`; `audit_gate/admit.rs:101`, `content_id`
  at `audit_gate/content_id.rs:9`). The plaintext HLC
  (leg 1) is SubstrateTypes'; the companion HLC seal (leg 3) is not
  authored in this package.
- **I-30.** The substrate ships as four packages. SubstrateLib is
  Layer 4.

Orchestration-specific:

- **O-1.** Every mutation to a substrate row goes through
  `AuditGate.admit`. Direct writes to a row's bitmaps without
  passing through the gate are forbidden.
- **O-2.** `AuditGate.admit` is deterministic: same inputs (prior
  state, verb, writes, HLC, vocabulary) produce the same output
  (audit event, content-ID hash). Determinism is a federation
  invariant: peers replaying the same operations produce
  bit-identical events.
- **O-3.** `RowStateAutomaton.validate(from:on:targetingFields:)`
  is total: every (prior state, verb) pair returns either a legal
  next state or a `RowStateError`. There are no silent
  acceptances and no panics. A prior whose state raw is not a declared
  `RowState` is not a state: `AuditGate.admit` decodes it to `rejected`
  (§ 5.3), so it reaches `validate` only as `rejected`.
- **O-4.** AuditGate's vocabulary validation is conservative: a
  write to an undeclared field is rejected; a write of a value
  outside the declared range is rejected; a write that mutates a
  bit outside the declared field width is rejected. Corruption
  is unrepresentable through the gate.
- **O-5.** AuditGate's basis vocabulary is derived from typed
  enums, not hardcoded integer arrays. The four SubstrateLib-local
  CaseIterable enums (`AuditState`, `AuditSensitivity`,
  `AuditExportability`, `AuditTrust`) are the single authoritative definition
  of the legal values of each adjective-axis basis slot. Adding a
  new enum case automatically extends the gate vocabulary. Cross-layer
  adjective parity vs LocusKit's adjective types is CI-enforced.
  The Rust port expresses the same four value sets as typed const
  slices (`AUDIT_STATE_VALUES`, `AUDIT_SENSITIVITY_VALUES`,
  `AUDIT_EXPORTABILITY_VALUES`, `AUDIT_TRUST_VALUES`,
  `audit_gate/audit_values.rs:13-22`), the single definition `basis()` reads.

## § 5: Behavioral contracts

### § 5.1 The nine substrate verbs

`Substrate` is a stateful in-memory estate struct. Each verb method
is `mutating` (Swift) / `&mut self` (Rust) and:

1. Validates preconditions (row exists for non-capture verbs;
   capture has no row).
2. Takes the next audit stamp: the HLC's carry successor
   (`HLC.advanced()`, SubstrateTypes; R-295). A clock with no successor
   (physical `Int64.max` with logical `Int32.max`) refuses the verb with
   `counterExhausted(HLCError)` (Rust `CounterExhausted(HLCError)`).
3. Computes the new row state via the row-state automaton.
4. Builds the FieldWrites that encode the mutation.
5. Calls `AuditGate.admit` to produce the canonical audit event.
6. Appends the produced audit event to `self.auditEvents` and
   returns the new row's id, `Result<UUID, SubstrateError>` (Rust
   `Result<RowId, SubstrateError>`), for the four verbs that create a
   row (capture, propose, associate, learn), or
   `Result<(), SubstrateError>` for reanchor, mutate, withdraw and
   expunge.
   `recall` is non-mutating and returns `[Row]` (Swift) /
   `Vec<&Row>` (Rust).

**A refused stamp changes nothing.** Every mutating verb (capture,
reanchor, mutate, withdraw, expunge) takes the stamp after its
precondition checks and before its first write, so a precondition error
is reported first, and a verb refused for want of a stamp leaves the
`Substrate` wholly unchanged: the HLC, the rows, the active-row count,
the F/O/T matrices, the audit log and the row-id counter (a refused
capture mints no id). It emits no telemetry. `propose`, `associate` and
`learn` go through `capture` and inherit the refusal. With physical
time below `Int64.max`, a stamp at logical `Int32.max` carries into the
next millisecond (SubstrateTypes' rule), so an audit stamp may run ahead
of the wall clock. Twin tests: Swift `VerbsClockRefusalTests` and
`rust/tests/verbs_clock_refusal.rs`.

The verbs do not perform I/O, do not talk to any database, and do
not log. LocusKit, which calls `admit` itself and not this driver, wraps
the audit event `admit` returns in a transaction that also updates the
materialized projection (the live `drawers` table, etc.); the events its
estate verbs author themselves are built directly (§ 1).

**One `Substrate` per estate.** An estate has exactly one `Substrate`
instance at a time, in both ports. Row ids come from a per-instance
counter (Swift `allocRowId`, Rust `alloc_row_id`): the id is the estate
UUID's high 64 bits followed by a counter that starts at 0 when the
instance is created and lives only on that instance. Two `Substrate`
instances on the same estate therefore mint colliding row ids: the first
capture on each gets counter 0, the second counter 1, and so on. The
package does not detect or refuse a second instance, and the counter
carries no per-instance namespace. Any consumer that constructs a
`Substrate` holds exactly one per estate and routes every verb on that
estate through it. At this version only this package's tests construct
one; LocusKit authors rows through its own stores and `AuditGate.admit`,
and builds the events its estate verbs author directly (§ 1). That two instances fed the same verb sequence mint
the same ids is the § 7 determinism property (the Set B vectors), which
holds for replaying one sequence; it does not make two concurrent
writers on one estate safe.

Per-verb semantics live in cookbook §10. The verbs in
SubstrateLib are the canonical implementations; kit-side variants
(e.g. NeuronKit's `Tournament/BradleyTerry.swift` which is kit-local
batch MLE) are not substrate verbs.

### § 5.2 RowStateAutomaton

The row-state automaton is a closed transition table from
`(RowState, RowVerb)` to either `RowState` (the legal next state)
or `RowStateError.illegalTransition`. It holds the cookbook § 9.3
transitions it keys on a `(RowState, RowVerb)` pair; it is not the whole
of § 9.3. The eight edges listed below have no such key and live in the
§ 10 verb table (see the split below).

The four Cluster-B historical states (`decayed`, `withdrawn`,
`expired`, `superseded`) each carry a `revive` edge back to `active`
keyed on `.observe` ("re-observation revives"); this is the complete
revive surface. The automaton is stateless on `(state, verb)`, so it
admits `superseded → active` unconditionally; the lineage-conflict
domain rule (a superseded row may not revive while a living successor
holds the lineage head) is enforced by the consuming kit (LocusKit's
revive guard), not here. `accepted`, `rejected`, and `tombstoned` have
no revive edge.

`mutate` is a self-loop on each of the four Cluster-A states: `active`,
`pending`, `contested` and `accepted` each map `mutate` to themselves.
Identity refresh updates an active-cluster row (raw < 16) in place with
one `mutate` audit event through `AuditGate.admit`, preserving its state
(`LOCUSKIT_SPEC.md:2546-2568`, § Identity refresh). No Cluster-B or Cluster-C state has a
`mutate` edge. The §10 verb table models state moves, has no self-entry
and does not model these in-place lifecycle mutations.

`contested` carries a `supersede` edge to `superseded` (cookbook § 9.3), as
the §10 verb table (`contested`, `supersede`) does; its other edges
are `mutate` → `contested`, `resolveContest` → `active`, `reject` →
`rejected`, `retract` → `withdrawn` and `tombstone` → `tombstoned`.
`supersede` is legal from
`active`, `contested` and `accepted`; `pending` has no `supersede` edge,
in either port: a pending row reaches `superseded` only through `active`
(`observe`) or `contested` (`contest`). A `rejected` row has no edge but
`tombstone` and is never superseded.

The § 10 verb table also admits `(contested, expunge) → tombstoned` (cookbook
2.0.10 § 9.3, line 2637), which is the § 9 edge `(contested, tombstone)` under
the § 10 verb name. S-3 does not bar it, because S-3 closes only the direct
accepted edge.

`accepted` carries the four cookbook §9.3 edges the §10 verb table
(`canTransition(from:to:viaVerb:)`, Rust `verbs::can_transition`) also
carries: `contest` → `contested`, `supersede` → `superseded`,
`retract` → `withdrawn` (the §10 verb `withdraw`) and `decay` →
`decayed`. The §9 lifecycle table additionally carries the `mutate`
self-loop. It has no `tombstone` edge (S-3: an accepted row is never
expunged while it is accepted), no `reject` edge and no revive edge.
S-3 bars only that direct edge: a row that has left `accepted` through
one of the four audited moves can be tombstoned from its new state, as
cookbook §9.3 allows. The forbidden-combination
check runs on the next state, including the `accepted` → `accepted`
`mutate` self-loop, so S-1 and S-4 still bind on every mutate of an
accepted row. S-1 admits only canonical (raw 3), derived (raw 4) or
proposed (raw 5) trust. Raws 0-2 are below canonical; ambient (raw 6) is
declared in `AuditTrust` but refused (cookbook §2.6; the S-1 rule that an accepted row's trust is canonical,
derived or proposed), as are
undeclared raws 7-63. The refusal is `RowStateError.violatesInvariant`
with `S-1: accepted row must have trust canonical, derived or proposed`.
An accepted row with trust outside 3-5 stays readable and can leave accepted, and every write that keeps it accepted is refused by S-1 until a write moves its trust into 3-5. Raws 0-2 reach such a row only from a peer or from a writer that skips S-1, because S-1 has refused them since 1.0.0; raws 6 and 7-63 reach it from before the floor or from a peer.

S-4 bounds the sensitivity of an accepted row. When the target state is
accepted, the sensitivity raw is bits 6-11 of the adjective bitmap,
`(adjective >> 6) & 0x3F`. A raw above 16 (elevated) is refused with
`RowStateError.violatesInvariant`: `S-4: accepted row must have sensitivity <=
elevated`. Both ports emit this one string, byte for byte (ASCII `<=`
in Swift and Rust alike). Raw 16 is admitted, so
elevated is the inclusive boundary, and restricted (32) and secret (48) are
refused. S-4 binds only while the row stays accepted, as S-1 does: a write
whose target state is not accepted is not checked by it, and the accepted →
accepted `mutate` self-loop is checked on every mutate.

`rejected` reaches only `tombstoned`, and both tables agree. The § 9
table admits only `tombstone`; the § 10 verb table admits only `expunge`
(→ `tombstoned`). A `confirm` on a rejected row is refused in both ports
(S-16) with `invalidStateTransition(from: .rejected, to: .accepted,
verb: "confirm")` from the `mutate` verb (Rust
`SubstrateError::InvalidStateTransition`). `tombstoned` has no edges.

S-2 applies when the target state is withdrawn or rejected. The state raw is
bits 0-5 of the adjective bitmap, `adjective & 0x3F`, and it must equal that
state's own code: 18 for withdrawn and 32 for rejected (cookbook § 2.3). Any
other raw is refused with `RowStateError.violatesInvariant`. The Swift text is
`S-2: withdrawn state must encode state=\(RowState.withdrawn.rawValue)` and
`S-2: rejected state must encode state=\(RowState.rejected.rawValue)`, which
render as `state=18` and `state=32`. The Rust literals are `S-2: withdrawn
state must encode state=18` and `S-2: rejected state must encode state=32`.
Other target states are not checked by S-2.

**The two tables.** The § 9 table above is keyed on `RowVerb`. `validate`
reads it, so `AuditGate.admit`, LocusKit's `DrawerStateValidator` and its re-grade reach it through
`validate`. The § 10 verb table is a second predicate: the verb-edge
predicate for `MutationKind` and `withdraw` (Swift
`RowStateAutomaton.canTransition(from:to:viaVerb:)`, Rust
`verbs::can_transition`). Only `Substrate.mutate` and `Substrate.withdraw`
read it. The two tables name some verbs differently: § 10 `withdraw` is § 9
`retract`, § 10 `expunge` is § 9 `tombstone`, and the Cluster-B revive is
`confirm` in § 10 and `observe` in § 9. Of the 35 § 10 edges, 27 have a § 9
edge with the same (from, to), and both tables agree on each of those 27.
The other eight have no § 9 edge, and § 9 admits none of them. The
cookbook line numbers in this list are for cookbook 2.0.10:

- `(pending, confirm) → accepted`: cookbook § 9.3, line 2624.
- `(pending, automated_confirm) → accepted`: cookbook § 9.3, line 2628;
  § 10.3, lines 2926-2927 (`MutationKind`); and § 14.4, lines 3702-3704
  (the `automated_confirm` mutate on a pending proposal).
- `(pending, actuator_confirm) → accepted`: cookbook § 9.3, line 2627.
- `(contested, confirm) → accepted`: cookbook § 9.3, line 2633.
- `(superseded, withdraw) → withdrawn`: cookbook § 9.3, line 2647, and
  § 10.4, lines 2952-2953.
- `(decayed, withdraw) → withdrawn`: cookbook § 9.3, line 2665, and § 10.4,
  lines 2952-2953.
- `(expired, withdraw) → withdrawn`: cookbook § 9.3, line 2674, and § 10.4,
  lines 2952-2953.
- `(superseded, lineage_advance) → decayed`: cookbook § 9.3, line 2649.

The § 9 table has no key for these eight, for three reasons.

- Edges 1 and 4 use `confirm`. That verb means accepted from pending or
  contested, but active from Cluster B, where § 9 uses `observe`, so no
  single `RowVerb` keys it.
- Edges 2, 3 and 8 use `automated_confirm`, `actuator_confirm` and
  `lineage_advance`, which have no `RowVerb` at all.
- Edges 5-7 use `withdraw`, which corresponds to `retract`. § 9 has no
  `retract` edge out of Cluster B (superseded, decayed, expired), and
  adding one would change what `validate` admits for LocusKit's estate
  verbs.

`validate(from:on:targetingFields:)` (Rust
`validate(state, verb, fields)`) is the entry point for a row that
already exists. It takes a non-optional prior state; a prior whose raw is not a declared
state is decoded to `rejected` before this entry point is called
(`AuditGate` does this, § 5.3). It:

1. Looks up `(state, verb)` in the table; an absent pair is
   `RowStateError.illegalTransition`.
2. Checks forbidden combinations of the table's next state on the
   merged fields via `ForbiddenCombinations.check(state:fields:)`
   (I-22, S-1, S-2, S-4).
3. Returns the next state.

Row creation has no prior state and does not pass through
`validate`. `AuditGate.admit` handles it: with no prior bitmaps it
requires the `.capture` verb and a written state of `.active` or
`.pending`, then runs `ForbiddenCombinations.check` on that state
(`AuditGate+Admit.swift:87-94`; `audit_gate/admit.rs:77-86`). Every other
verb goes through `validate` (`AuditGate+Admit.swift:100`;
`audit_gate/admit.rs:89`).

`BitmapFields` is the input carrier: `(adjective, operational,
provenance)` as `UInt64` triples. The automaton inspects the merged
bitmap to evaluate forbidden combinations.

### § 5.3 AuditGate

`AuditGate.admit` is the single legal mutation path. It takes:

- The estate UUID, row ID, noun type, verb.
- The prior bitmap fields and prior lattice anchor.
- The vocabulary's frozen union (basis + the instance's declared
  fields).
- The HLC, the actor identifier.
- A list of `FieldWrite`s: each `(slot, value)` describing what
  to write where.
- The event name and a reason, both stated by every caller (nil /
  `None` when absent). The event name is the verb the event records;
  absent, it is the verb's own token. Any other name must be
  registered for the verb in the gate's closed table
  (`AuditGate.recordedEventNames` / `audit_gate::recorded_event_names`),
  or the write is refused (`unregisteredEventName` /
  `UnregisteredEventName`): readers key on the recorded name, so a
  name is an alias of the verb the gate checked, never free text. The
  table holds two entries: `contest` → `contestFromSourceRegrade` (LocusKit's source re-grade demotion)
  and `mutate` → `regradeFromSource` (LocusKit's re-grade through the gate, R-279); adding one changes this
  section in both ports. The state check always follows the verb, so a
  name never opens an edge the verb's table refuses. The content ID is
  computed over the recorded name, so it always matches the stored
  event. The reason is recorded as given and is not part of the
  content ID.

It produces a `Result<AuditEvent, GateViolation>`. The success
case carries the canonical event; the failure case enumerates the
rejection reason (undeclared field, illegal value, basis violation,
state-inconsistent-with-verb, or unregistered event name).

The "corruption is unrepresentable" guarantee:

- Vocabulary validation: every FieldWrite's slot must be declared
  in the vocabulary; the value must fit the slot's width; the
  value must be in the slot's legal range. The basis FieldSlots'
  legal-value sets are derived from SubstrateLib-local CaseIterable
  enums (`AuditState`, `AuditSensitivity`, `AuditExportability`,
  `AuditTrust`): no hardcoded integer arrays. Cross-layer adjective
  parity vs LocusKit's adjective types is CI-enforced. Bit 27 (sealed) is
  assigned to seal custody (cookbook § 2.3, § 5.8) and lies outside the gate
  vocabulary (S-60): no basis slot covers it, so without a consumer union slot
  there the gate neither validates, sets, clears nor checks it, and admit
  carries it from `prior` as found (0 on capture). No code in either port
  writes it (BUG K-571).
- Basis validation: after merging the writes into the prior, the
  resulting state must satisfy the row-state automaton
  (`RowStateAutomaton.validate`).
- Undeclared prior: on a mutation, a prior state raw that is not a
  declared `RowState` decodes to `rejected` before the basis check.
  `rejected` admits only `tombstone`, so such a row is refused every
  other verb with `basisViolation` (wrapping
  `illegalTransition(rejected, verb)`) and can still be tombstoned. This
  is fail-closed, not refuse-all. Capture has no prior and is unaffected.
- I-22 check: the merged fields must not violate any forbidden
  combination (via `ForbiddenCombinations.check`).

These three checks together guarantee that an admitted audit event
encodes a legal substrate state. Consumers that *only* mutate
through `AuditGate.admit` cannot produce a corrupt substrate row
no matter what they do.

### § 5.4 MerkleHash pipeline (the node-integrity contract §16)

`MerkleHash` computes domain-separated SHA-256 hashes for the Merkle
content-integrity tree. Four functions in each port: Swift
`leaf`, `interior(childHashes:)`, `interior(childRoots:)` and
`tombstone`; Rust `leaf`, `interior`, `interior_roots` and
`tombstone`.

- **`leaf`**: hashes a drawer's content and embedding vectors with domain
  tag 0x00 (LEAF). The canonical byte encoding (v2) is: domain tag (1 byte) +
  drawer UUID (16 bytes big-endian) + content length (8 bytes u64 BE) +
  content bytes + vector count (4 bytes u32 BE) + sorted vectors. Vectors
  are sorted by modelID ascending by UTF-8 byte order in both ports, then
  vectorIndex ascending. Model IDs are not NFC-normalised: canonically
  equivalent spellings with different UTF-8 bytes are different IDs. Each
  vector is encoded as:
  model_id UTF-8 length (4 bytes u32 BE) + model_id bytes +
  vector_index (4 bytes u32 BE) + float count (4 bytes u32 BE) +
  IEEE-754 LE floats. The v2 encoding writes vector identity (model_id +
  vector_index) into the preimage before the float payload so that
  substituting a vector from a different model or slot changes the leaf hash.
  Cross-port conformance pin (SHA-256, drawer=12345678-1234-1234-1234-123456789abc,
  content="hello", one vector model-a/idx=0/[1.0f,2.0f]):
  cb18e8a5dcff4eb955f731bf75c078b9390a175ff225cc67a1ff0f1d3fa192dc.
- **`interior`**: hashes a set of child (UUID, ContentHash) pairs with
  domain tag 0x01 (INTERIOR). Children are sorted by UUID big-endian
  bytes before hashing, making the result order-independent. An empty
  child set returns `MerkleRoot.empty`.
- **`interior` over roots** (Swift `interior(childRoots:)`, Rust
  `interior_roots`): the same INTERIOR hash over `(UUID, MerkleRoot)`
  children, used at wing and estate level where children already
  carry roots. Same domain tag, same UUID sort, same bytes: for equal
  32-byte child values it returns the same root as `interior`.
- **`tombstone`**: hashes a drawer UUID with domain tag 0x02 (TOMBSTONE).

Invariants:
- **Deterministic**: same inputs produce the same hash across calls and
  across Swift/Rust ports (bit-identical).
- **Domain-separated**: leaf, interior, and tombstone hashes for the same
  UUID are always distinct due to the domain tag prefix.
- **Vector order-independent**: the hash is invariant to the input order
  of vectors (canonical sort before hashing).
- **Vector identity-bound (v2)**: replacing a vector's model_id or
  vector_index while keeping the same floats always changes the leaf hash.
  This binding closes the vector substitution gap in keyed commitments.

The `canonicalLeafBytes` helper is shared with `KeyedCommitment` (§5.5):
one encoding, two uses.

### § 5.5 KeyedCommitment API (the node-integrity contract §17)

`KeyedCommitment.commit` computes an HMAC-SHA256 over the canonical leaf
bytes (the same encoding `MerkleHash.leaf` uses) but with the COMMITMENT
domain tag 0x03 instead of LEAF 0x00. The HMAC key is an estate-held
secret; the key version is preserved alongside the HMAC output in
`KeyedCommitmentValue`.

Invariants:
- **Deterministic**: same key + key version + drawer + content + vectors
  produce the same HMAC across calls and across ports.
- **Domain-separated from leaf hash**: a commitment is always distinct
  from the corresponding leaf hash (different domain tag + HMAC vs SHA-256).
- **Key-dependent**: different keys produce different commitments.
- **Key version preserved**: the `keyVersion` field is carried through
  unchanged, enabling key rotation without commitment recomputation.

`KeyedCommitmentAuditEntry` is an immutable audit record carrying the
drawer ID, the commitment value, the tombstone HLC, and a reason string.
Its `id` field is a deterministic 32-byte SHA-256 over the entry's
identifying fields, ensuring two replicas producing the same logical
entry produce identical IDs.

`CommitmentAuditLog` is a grow-only set (G-Set CRDT) keyed by content
hash. Add is idempotent; merge is set union. Two replicas converge
regardless of message order.

## § 6: Error model (conceptual)

The package raises:

- `GateViolation.undeclaredField(label:)`: the FieldWrite's slot
  is not present in the frozen vocabulary (basis ∪ union).
- `GateViolation.illegalValue(label:value:)`: the value is outside
  the slot's declared legal set or exceeds the slot's bit width.
- `GateViolation.basisViolation(Error)`: the RowStateAutomaton
  refused the transition or the I-22 forbidden-combination check
  failed (wraps the underlying `RowStateError`).
- `GateViolation.stateInconsistentWithVerb(verb:)`: the verb
  argument and the written state do not match (e.g. capture with
  a non-initial written state, or mutate without a state
  transition).
- `GateViolation.unregisteredEventName(verb:event:)`: the recorded
  event name is neither the verb's token nor registered for it in
  the gate's closed table (§ 5.3).
- `RowStateError.illegalTransition(RowState, RowVerb)`: the
  (state, verb) pair is absent from the transition table.
- `RowStateError.violatesInvariant(String)`: the merged bitmap
  violates I-22 or one of the S-1, S-2, S-4 safety rules (checked by
  `ForbiddenCombinations.check`). S-1 admits only trust raws 3, 4 and 5
  (canonical, derived and proposed). Raws 0-2, ambient (6) and undeclared
  raws 7-63 are refused with
  `S-1: accepted row must have trust canonical, derived or proposed`.

`SubstrateError` is the surface error type of the `Substrate` driver; it
carries verb-context such as `rowNotFound`, `alreadyTombstoned`,
`invalidStateTransition`, and `missingLatticeAnchor`. `mutate` also
returns `forbiddenStateCombination` (Rust `ForbiddenStateCombination`)
when the new state raw is not a declared `RowState`; the reason is
`unknown state raw N`, so the rendered text is
`forbidden combination: unknown state raw N`. The refusal comes after
the row-exists and not-tombstoned checks and before the transition
check, so the row is left untouched. Both ports refuse the same inputs
with the same message. Every mutating verb returns `counterExhausted`
(Rust `CounterExhausted`), carrying SubstrateTypes' `HLCError`, when the
HLC has no next stamp (§ 5.1, R-295); the refused verb leaves the
`Substrate` unchanged.

**Error text.** Both ports render each `SubstrateError` case to the text
in the table below: Swift through `description`, Rust through `Display`.
The text is developer-facing ASCII, not UI text, so it is not localized.
Swift's `errorDescription`, `localizedDescription`, `"\(error)"` and
`String(describing:)` all return the same text. The two Swift-only cases
are declared and carry text, but no verb produces either of them.

| Case (Swift / Rust) | Text |
|---|---|
| `invalidStateTransition(from:to:verb:)` / `InvalidStateTransition{from,to,verb}` | `invalid transition <From> --<verb>--> <To>` |
| `missingLatticeAnchor` / `MissingLatticeAnchor` | `missing lattice anchor (I-16)` |
| `invalidNounType` / `InvalidNounType` | `invalid noun type` |
| `rowNotFound(id)` / `RowNotFound(id)` | `row not found: RowId(<n>)` |
| `forbiddenStateCombination(s)` / `ForbiddenStateCombination(s)` | `forbidden combination: <s>` |
| `alreadyTombstoned(id)` / `AlreadyTombstoned(id)` | `row already tombstoned: RowId(<n>)` |
| `counterExhausted(e)` / `CounterExhausted(e)` | `audit stamp refused: <e>` |
| `proposalRequired` (Swift only) | `proposal required` |
| `nonProposalCannotUseProposalVerb` (Swift only) | `non-proposal row cannot use a proposal verb` |

Rendering rules for the placeholders:

- `<From>` and `<To>` are the `RowState` variant names in PascalCase
  (`Active` through `Tombstoned`), which is Rust's derived `Debug`. This
  deliberately differs from the lowercase `RowState` description that
  `RowStateError` text uses.
- `<n>` is the row id as an unsigned 128-bit decimal: Rust's derived
  `Debug` of `RowId(u128)`. In Swift, the UUID's 16 bytes are read
  big-endian as one 128-bit integer.
- `<e>` is the wrapped `HLCError`'s text: Rust's `Display` of it
  (SubstrateTypes), which Swift's `SubstrateError.description` mirrors:
  `HLC counter exhausted: no representable successor stamp` or `HLC wire
  length must be 16, got <length>`. The verbs' refusal therefore reads `audit stamp
  refused: HLC counter exhausted: no representable successor stamp`.
- Twin tests: Swift `SubstrateErrorTextTests` and
  `rust/tests/substrate_error_text.rs` pin the same literals, both
  `HLCError` wrappings included.

## § 7: Conformance requirements

Per I-7 (cross-port bit-identity) and ML-5 (federation determinism),
this package ships conformance vectors:

- **AuditGate vectors:** identical events emitted for identical
  inputs across Swift and Rust ports. Includes content-ID hash
  identity.
- **RowStateAutomaton vectors:** every (state, verb) pair returns
  the same next state (or the same error) across ports.
- **ForbiddenCombinations vectors:** every forbidden combination
  identified by cookbook §9.5 is rejected; every legal combination
  is accepted; this matches across ports.
- **Verb vectors:** each of the nine verbs, given a fixture audit
  event sequence, produces an identical event across ports.

- **MerkleHash vectors:** leaf, interior, and tombstone hashes are
  deterministic and bit-identical across Swift and Rust ports for the
  same inputs. Vector sort-order independence is verified by passing
  the same vectors in different orders and asserting identical hashes.
- **KeyedCommitment vectors:** HMAC commitments are deterministic
  and bit-identical across ports. Domain separation from leaf hash
  is verified (different domain tag + HMAC vs SHA-256).
- **CommitmentAuditLog vectors:** deterministic content-ID for
  identical entry fields across ports. Idempotent add, set-union
  merge, tombstone-HLC ordering all verified.

The vectors live in `tests/` directories of both legs.

What pins cross-port parity at this version: per-port unit tests
that run the same scenarios in each port, plus seven values pinned
identically in both ports' tests: the AuditGate content-ID shared
vector (`AuditGateTests.testContentIDSharedVector` ↔
`audit_gate::tests::content_id_shared_vector`, `SHARED_VECTOR_HEX`),
the Merkle v2 leaf vector (`MerkleHashLeafTests.v2CrossPortConformanceVector`
↔ `merkle_hash::tests::v2_cross_port_conformance_vector`), the non-NFC
model-ID byte-order leaf vector (`MerkleHashLeafTests.nonNFCModelIDByteOrderVector`
↔ `merkle_hash::tests::non_nfc_model_id_byte_order_vector`, both pin
`b11ca69f9e163f47a78915b9ab26bbf9abdba749b7fb264dcfe3fd91877d6ac1`), the
commitment audit-entry id (`KeyedCommitmentTests.deterministicID` ↔
`keyed_commitment::tests::audit_entry_deterministic_id`), the whole
transition table (`RowStateAutomatonTests.wholeTableIsPinned` ↔
`row_state::tests::whole_table_is_pinned`), and the two Set B row-id
vectors: the estate A sequence
(`VerbsParityVectorTests.testEstateARowIdSequenceIsDeterministic` ↔
`verbs_parity_vectors.rs::row_id_sequence_fixed_vector`) and the estate B
low-bit drop (`VerbsParityVectorTests.testEstateBRowIdDropsLow64BitsOfEstate`
↔ `verbs_parity_vectors.rs::row_id_estate_low_64_bits_dropped`). The shared
AuditGate, RowStateAutomaton, ForbiddenCombinations and verb vector files
this section requires do not exist; the verb vectors exist as mirrored
inline vectors. See § 9, BUG-5.

## § 8: Self-report telemetry

SubstrateLib emits telemetry via `IntellectusLib`. The telemetry is
**off by default**: when monitoring is disabled (the default), every
`report!` / `Intellectus.report(_:)` call is a single atomic load
plus branch (~1 ns). No `StatSample` is constructed, no lock is
acquired, no allocation occurs on the off-path.

### Emit sites

| Metric name | Emitted at | Tags |
|---|---|---|
| `substratelib.verb.capture_count` | After successful `capture` | `noun_type` (NounType ordinal string) |
| `substratelib.verb.reanchor_count` | After successful `reanchor` | n/a |
| `substratelib.verb.mutate_count` | After successful `mutate` | `mutation_kind` (verb token) |
| `substratelib.verb.withdraw_count` | After successful `withdraw` | n/a |
| `substratelib.verb.expunge_count` | After successful `expunge` | n/a |
| `substratelib.verb.recall_count` | After `recall` returns | `result_count` (row count string) |
| `substratelib.audit_gate.admit_count` | After successful `AuditGate.admit` | `noun_type` |
| `substratelib.audit_gate.reject_count` | After rejected `AuditGate.admit` | `violation` (gate violation name) |
| `substratelib.write_gate.admitted_count` | Same as audit admit | `verb` |
| `substratelib.write_gate.rejected_count` | Same as audit reject | `verb`, `reason` |

### Determinism invariant

Timestamps are caller-supplied (`ts: Double` Swift / `ts: f64` Rust:
epoch seconds). SubstrateLib never reads a clock. The caller
stamps once at the verb boundary and passes the value through.

This is mandatory: SubstrateLib is the determinism floor. Any clock
read inside the substrate would break federation determinism and
the scalar/Metal/BLAS conformance guarantee.

### Test isolation

Tests that install a telemetry sink must not corrupt parallel test
runs. The strategy is a timestamp-filtered sink: each test picks a
unique sentinel `Double` / `f64` and passes it as `ts:` to the verb
call. The sink records only samples whose `ts` exactly equals the
sentinel. Non-telemetry calls use `ts: 0.0`, which every
timestamp-filtered sink discards.

## § 9: Known defects

The requirements above stand. Each item below is a place where the
code at this version does not meet them; the fix belongs in the
code, not in this document. Document lines refer to this file;
code paths are relative to `packages/libs/SubstrateLib/`.

- **BUG-1. The `Substrate` verb driver does not route through
  `AuditGate.admit`.** Required by § 5.1 steps 4-5 (lines 278-279),
  § 4 I-26 (line 217) and § 4 O-1 (line 233). Both ports build the
  audit event themselves in a private helper and never call `admit`:
  Swift `appendAudit` (`Sources/SubstrateLib/Verbs.swift:471`), Rust
  `append_audit` (`rust/src/verbs/substrate/substrate_impl.rs`). The
  event id is the same content ID `admit` computes, but no vocabulary,
  value-width or verb-consistency check runs on a driver write.
- **BUG-4. `admit` emits none of its § 8 metrics.** Required by the
  § 8 emit-site table (lines 771-774): `audit_gate.admit_count`,
  `audit_gate.reject_count`, `write_gate.admitted_count`,
  `write_gate.rejected_count`. Neither `admit` emits anything
  (`Sources/SubstrateLib/AuditGate+Admit.swift:24-133`;
  `rust/src/audit_gate/admit.rs:19-118`). The Swift helpers
  `emitAuditGateAdmit`, `emitAuditGateReject`, `emitWriteGateAdmitted`,
  `emitWriteGateRejected` (in `Sources/SubstrateLib/`:
  `emitAuditGateAdmit.swift:21`, `emitAuditGateReject.swift:18`,
  `emitWriteGateAdmitted.swift:14`, `emitWriteGateRejected.swift:15`)
  and the Rust `emit_audit_gate_admit`, `emit_audit_gate_reject`,
  `emit_write_gate_admitted`, `emit_write_gate_rejected` (in
  `rust/src/substrate_lib_telemetry/`: `emit_audit_gate_admit.rs:15`,
  `emit_audit_gate_reject.rs:12`, `emit_write_gate_admitted.rs:12`,
  `emit_write_gate_rejected.rs:13`) are called only from tests (Rust:
  `rust/tests/substrate_lib_telemetry_tests.rs:447-450`).
- **BUG-5. The shared conformance vector files § 7 requires do not
  exist.** Required by § 7 (lines 701-715): AuditGate,
  RowStateAutomaton, ForbiddenCombinations and verb vectors in the
  `tests/` directories of both legs. No shared vector file of those
  four kinds exists in `Tests/` or `rust/tests/`. The verb vectors
  exist as mirrored inline vectors, not as shared files, in
  `Tests/SubstrateLibTests/VerbsParityVectorTests.swift` and
  `rust/tests/verbs_parity_vectors.rs`. Parity rests on those, on the
  per-port tests, and on the pinned values listed in § 7.
- **BUG-6. The verbs write through no `StorageRow` interface.**
  Required by § 2 (lines 161-163): verbs write through a `StorageRow`
  interface that consumers implement. `Substrate` keeps rows and audit
  events in memory on the value (`Sources/SubstrateLib/Verbs.swift:62-63`,
  `rows`, `auditEvents`; `rust/src/verbs/substrate.rs:14-15`, `rows`,
  `audit_events`) and no verb writes through a storage interface.
  `StorageRow` exists in PersistenceKit
  (`packages/kits/PersistenceKit/Sources/PersistenceKit/StorageRow.swift:6`;
  `packages/kits/PersistenceKit/rust/src/types/storage_row.rs:8`, imported as
  `persistence_kit::StorageRow` at
  `packages/libs/ObserverSink/rust/src/store/event_row_impl.rs:3`); this package does
  not depend on PersistenceKit and does not use it.
- **BUG-7. The Rust transition table is not public.** Required by § 7
  (I-7 cross-port bit-identity) and its "RowStateAutomaton vectors"
  (lines 709-710), and by SUBSTRATELIB_INTERFACE § 2, which documents a
  public Rust `row_state::TRANSITIONS` beside the Swift
  `RowStateAutomaton.transitions`. Swift exposes the table as
  `public static let transitions`
  (`Sources/SubstrateLib/RowStateAutomaton+Transitions.swift:11`); Rust
  builds it in a `pub(super) fn transitions()` (visible to the
  `row_state` module only) over a `OnceLock`
  (`rust/src/row_state/transitions.rs:8-9`), readable only through
  `transition`.
- **BUG-8. The Swift metric names are not public.** Required by the
  § 8 emit-site table (lines 765-774), whose metric names
  SUBSTRATELIB_INTERFACE § 2 documents as the public
  `SubstrateLibMetric` enum beside the public Rust `metric` module.
  Swift `SubstrateLibMetric` is `internal`
  (`Sources/SubstrateLib/SubstrateLibTelemetry.swift:77`); Rust
  re-exports `metric` publicly (`rust/src/lib.rs:36`, module at
  `rust/src/substrate_lib_telemetry.rs:44`). A Swift consumer cannot
  name a metric the Rust port exposes.
- **BUG-9. The `Substrate` driver's `associate` neither creates nor
  strengthens an association between `rowA` and `rowB`.** Required by
  cookbook § 10.8 (`docs/engineering/GENIUSLOCUS_ENGINEERING_COOKBOOK.md:3054`):
  "Creates or strengthens an Association row". Both ports capture a bare
  `.association` row and discard `rowA`, `rowB`, `signalSourcesBitset` and
  `weight` (`Sources/SubstrateLib/Substrate+Associate.swift:14-42`;
  `rust/src/verbs/substrate/substrate_impl.rs`, `associate`). No kit or app constructs the driver (§ 1,
  lines 49-51), so no product path reaches it. When the driver is brought to
  § 10.8, the row follows LocusKit's `Association` noun
  (`docs/reference/LOCUSKIT_INTERFACE.md:1792`, § `Association`).
