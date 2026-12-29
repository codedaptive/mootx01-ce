---
title: LocusKit Interface
version: 24.0.1
status: active
date: 2026-12-28
description: "Interface contract for LOCUSKIT. 3.4.0: withdrawKGFact / withdraw_kg_fact signature widened, changedBy/changed_by and reason added; both ports route through AuditGate.admit (verb Retract) and emit a sealed audit row. 3.5.0: expungeGated / expunge_gated, Estate.expunge, and Estate.expungeReturningUnsealedEvent all accept a sensitivityCeiling / sensitivity_ceiling parameter (AdjectiveSensitivity, default .secret / Secret); the lineage cascade refuses siblings above the ceiling byte-identically and reports them in ExpungeOutcome.refusedSiblingIDs / refused_sibling_ids. 3.6.0: BitmapEvaluationResult / BitmapEvaluationResult adds an evaluator result with admitted rows and the default-sensitivity-withheld count. 3.8.0: the raw manifest key fact_extraction is a GeniusLocusKit-owned key stored via Estate.meta/setMeta; the estate format and its current version are GeniusLocusKit's. 3.9.0: RecallRating and the Estate/DrawerStore pair upsertRecallRatings / recallRatings(ids:) over the recall_ratings table. 3.14.0: the atomic contradiction-proposal filer documented in both ports; Rust gains pair_key on the request and Stale on the outcome. 3.22.0: KGFact.factVectorsIndexedFlag / isFactVectorsIndexed (bit 14) and the fact vector debt surface (setFactVectorsIndexed, factVectorDebtBatch, countFactVectorDebt, retiredFactVectorHolders, countRetiredFactVectorHolders) on DrawerStore and Estate, both ports. 3.25.0 (2026-09-28): schema v23 — version = 23 / SCHEMA_VERSION = 23, upgradePath / upgrade_path upgrades from 10, 19, 20, 21 and 22 (0 is a fresh estate, 23 is current, anything else is refused), eventTimeRepairSQL / EVENT_TIME_REPAIR_SQL, idx_drawers_eventTime. 3.23.0: schema v22 template mask (ADR-037): KGFact.templateBitmap, KGFactExtractionMetadata.templateBitmap, FactQuery.templateMask, FactExtractorModelStore.recordTemplateBits / recordedTemplateBits. 3.24.0: Drawer.isFactExtractionSource / is_fact_extraction_source documented in both ports (live, active cluster or superseded); every fact-extraction store guard uses it. 3.25.0 (2026-09-30): fact review (contract 2.0.0 C17): KGFact.isProvisional, acceptKGFact / accept_kg_fact, KGFactReviewState and FactQuery.reviewState, KGFactTemplatePayload confidences. 3.30.0: canonical payload bytes (FactCanonicalValueStore encodedPayload/decodePayload, encoded_payload/decode_payload), the canonicalPayloadNeedsUpgrade / CanonicalPayloadNeedsUpgrade error, Rust KGFactCanonicalValue serializes Swift's form. 3.31.0: decodePayload/decode_payload return an optional, earlierRustPayloadValue/earlier_rust_payload_value, identityColumnsMatch/identity_columns_match, the nesting limit, a fixed-text upgrade error, Rust payload_version i64. 3.32.0: identity match includes temporal precision and compares by bytes. 3.34.0: the canonical payload encoder and decoder bound template confidences to [0, 1]; values matches fact ids by exact text. 3.35.0: combines two development lines' changelogs, one carrying the Core AI and ONNX encoder work. 3.38.0 (replaced by 3.39.0; none of these symbols exists now): Rust DrawerStore find_active_predecessor / insert_fresh_batch / insert_superseding_batch and Swift insertSupersedingBatch; a capture batch was one fresh and one superseding transaction. 3.38.1: batch writes validate fields and re-check the fresh precondition. 3.39.0: one batch write, insert_capture_batch / insertCaptureBatch, one source transaction in input order; find_active_predecessor, insert_fresh_batch and insert_superseding_batch leave the Rust trait. 3.44.0: the inbound sync seam, Rust locus_kit::inbound_sync (DRAWER_MASK, device_local_bits, InboundSyncStorage). 3.45.0: markFactExtractionSettled / mark_fact_extraction_settled. 3.54.0: drawer vault-class bit 30 (isVaultClass / IS_VAULT_CLASS, captureMask, captureFeatureFlags, vault_class vocabulary slot). 3.55.0: the filed-access floor (KGFact operational bits 17-35; KGFact.accessFloor, FactSourceRegrade floor helpers, LaxFactRegrade / backfill_lax; storedAccessAgrees / stored_access_agrees gain the floor). 3.55.1: readable_adjective / readableAdjective refuse I-22; without_i22 / withoutI22. 3.55.2: a held row with no recorded floor records it on its first adjective-carrying upsert. 3.56.0: VaultImportRule / vault_import_rule (the vault-import rule predicate and the importers' actors); the inbound seam marks a matching drawer with bit 30; Swift Drawer.hasFeatureFlag is a raw AND. 3.57.0: the per-field floor (floor gains source; LAXEST_ACCESS / laxestAccess, stricter_fields, readable_floor, floor_held, floor_recorded_reason; Outcome.held_up / heldUp); the sender's floor joins an arrival's; backfill_lax re-derives floors recorded whole. 3.57.1: ACCESS_FLOOR_PER_FIELD_FLAG / accessFloorPerFieldMask (bit 36); apply gains landing; Outcome::summary; without_trust. 3.57.2: recording_floor's entry names bit 36. 3.58.0: ContainerFingerprintStore orIn / andInOperational (Rust or_in / and_in_operational) are each one storage transaction per row (SPEC B-7b); no signature changes. 3.59.0: addKGFact / add_kg_fact refuse an undeclared sensitivity or trust and I-22; the inbound seam refuses an undeclared trust and checks tunnels; public AccessFieldRepair / access_field_repair, the upgrade's access-field repair. 3.59.1: AccessFieldRepair.declared takes i22 (false for tunnels); the repair refreshes a drawer fingerprint. 3.59.2: AccessFieldRepair.reason / reason. 3.60.0: backfill_lax returns LaxRepair and LaxFactRegrade.backfill returns Counts (regraded, fell back); source_access_at; the floor is read against the source at the fact's filing (ruling R-5 A). 3.60.1: source_access_at takes today and requires the trail to replay to the row; FLOOR_READ_TODAY_NOTE. 3.60.2: a first event after the filing is read only when it is a capture; the note names the cause. 3.60.3: SYNTHETIC_AUDIT_ACTORS. 3.60.4: SYNTHETIC_AUDIT_VERBS. 3.61.0: TypedValue.idText(_:), the Swift binding of a LocusKit id against its TEXT column. 3.62.0: Rust demoted(adjective, operational, provenance) -> Result<i64, RowStateError>, the fact demotion through the lifecycle table check. 3.62.1: MutationKind.contest admits accepted. 3.63.0: LaxRepair / LaxFactRegrade.Counts count the floor fields the source's audit trail clears; TRAIL_CLEARED_NOTE_PREFIX, trail_cleared_fields, trail_cleared_note. 3.64.0: the tunnel seam applies I-22 through readable_adjective (readable_tunnel_adjective / readableTunnelAdjective removed); addTunnel / add_tunnel and the tunnel restamp refuse an unfileable bitmap; AccessFieldRepair.declared / declared lose i22; Counts gains forbiddenCombinations / forbidden_combinations and lineageFingerprints / lineage_fingerprints; AccessFieldRepair.fileable / fileable; drawerFromRow / drawer_from_row decode an unset lineage to the row key. 3.64.1: the inventory snapshot decode applies the same rule in both ports; Rust capture_tunnel returns TunnelNotFound when the filed tunnel cannot be read back. 3.65.0 (ruling K1 B): DrawerFeatureFlags.everAccepted / EVER_ACCEPTED (bit 31) and Drawer.wasEverAccepted / was_ever_accepted; DrawerStore.everAcceptedExpungeRefusal / drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL; expungeGated / expunge_gated refuses an ever-accepted target with disciplineViolation / DisciplineViolation and an ever-accepted sibling into refusedSiblingIDs. 3.65.1: everAcceptedSlot / ever_accepted_slot in the vocabulary union; gated operational writes keep a held bit 31. 3.65.2: the expungeGated API comment names ceiling and S-3 sibling refusals. 3.65.3: the expungeGated API comment names all three sibling refusals. 3.66.0: Rust pub fn drawer_fingerprint::uuid_text (the uppercase uuidString hash text every Rust fingerprint caller passes); public DrawerFingerprintRefresh / drawer_fingerprint_refresh, the upgrade's fingerprint refresh; AccessFieldRepair.Counts loses lineageFingerprints / lineage_fingerprints. 3.67.0: the id lookup, Swift LocusID and StoragePredicate.idEq / idIn, Rust locus_kit::id_binding; resolveNodeNames and getDrawers(ids:matchingFrame:hydrationLevel:) lose preservePhysicalUUIDSpellings. 3.68.0: Rust locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage (new, over InboundSyncStorage); both ports' ceilings refuse an undeclared or I-22 adjectiveBitmap on every table; signatures of existing symbols unchanged. 3.68.1: both ports' ceiling deleteSync / delete_sync refuses a tombstone when any matched row is above the ceiling. 3.69.0: Rust fact_source_regrade gains access_floor_slot, demotion_vocabulary and demotion_event; the source re-grade demotion is admitted by the write gate as contestFromSourceRegrade. 3.69.1: demotion_event refusals name neither the fact nor a value. 3.70.0: Swift DrawerStore.addTunnel returns the stored Tunnel (@discardableResult); AdjectiveSensitivity.upward(raw:) / AdjectiveSensitivity::from_raw_upward; ExpungeOutcome.scrubbedIDs / scrubbed_ids; the tunnel writers' stamp keeps the higher of the caller's and the endpoints' tiers; the expunge refuses a sibling without a UUID id and reads its lineage in its transaction; the Swift orphan seal is one transaction. 3.70.1: the tunnel restamp keeps the stored tier as a floor too. 3.72.0: ManifestRows / manifest_rows (manifest rows read and removed over a bare storage). 3.73.0: ManifestRows.remove / manifest_rows::remove refuse a ManifestKey (invalidContent / InvalidContent), nothing removed. 3.73.1: combines two development lines (both changelogs kept). 3.74.0: activeCorpusContentIDs(limit:) / active_corpus_content_ids_limited order like the unbounded intake list, so the bounded read is its prefix; signatures unchanged. 3.75.0: expungeGated / expunge_gated skip a target above the caller's unlock (sensitivityCeiling, tier read up); ExpungeOutcome gains skippedAboveUnlock / skipped_above_unlock; new Drawer.adjectiveSensitivityReadUp / adjective_sensitivity_read_up(); Rust ExpungeOutcome.event becomes Option<AuditEvent>. 3.76.0: expungeGated / expunge_gated and the Estate expunge wrappers take exportableOnly / exportable_only; ExpungeOutcome gains skippedNotExportable / skipped_not_exportable. 3.81.0: SPEC and INTERFACE carry one kit version; re-checked against the code in both ports (package layout, errors, concordance, telemetry per port, Rust set_anomalous_flag). 3.82.0: InboundSyncStorage.erasedDrawerWriteRefusal and eraseLedgerNoEstateRefusal (Rust ERASED_DRAWER_WRITE_REFUSAL, ERASE_LEDGER_NO_ESTATE_REFUSAL) for the R-7 refusals at the inbound seam; SPEC and INTERFACE carry one kit version. 3.83.0: Rust InboundSyncStorage and SensitivityFilteredStorage forward merge_shard, with_bulk_writes and with_deferred_checkpoints to their base; Swift InboundSyncStorage forwards openExisting(schema:), withBulkWrites and withDeferredCheckpoints(walPages:), and Swift SensitivityFilteredStorage forwards openExisting(schema:) (its two brackets, forwarded to the seam, now reach the base through it); Swift mergeShard is on SQLiteStorage, not the Storage protocol, so the merge forward is Rust only. 3.84.0: both wrappers forward encryption_pending (Swift encryptionPending) to their base; SensitivityFilteredStorage forwards it through its inbound seam; the report is a read, not an inbound row, and the sensitivity ceiling does not apply to it. 3.85.0: an undeclared adjective raw decodes fail closed on the Drawer, KGFact, Tunnel and Proposal accessors (state rejected, trust ambient, sensitivity secret, exportability private unchanged), in both ports; the accept pre-check refuses a raw trust that is not a declared Trust case. 3.85.1: the held re-grade write refuses an undeclared state raw, and `fileable` returns false for one, so the upgrade repair counts such a row as a forbidden combination and still writes it. 3.85.2: Rust test builds link the vendored SQLCipher 4.16.0 on SQLite 3.53.1 through rusqlite's sqlcipher feature, with no bundled* feature in the manifest; an engine gate test asserts the linked versions. No API change. 3.86.0: the recall cluster filters admit only declared state raws; the accept S-1 floor is trust raws 3, 4 and 5 (cookbook §9.5 and §2.6), refusing 0-2, 6 and 7-63; countStatusDrawers counts a drawer only at sensitivity raw 0 or 16, an undeclared raw reading as secret and not counted; an off-tier sensitivity raw is above every inbound ceiling below secret. 3.87.0: the fact-vector debt and holder reads, the fact-extraction source, publication and identity inheritance read only the declared state raws; undeclared raws 4-15 are retired, and the holder reads include them; signatures unchanged. 3.88.0: no surface changed; the per-axis read-up rule is stated in LOCUSKIT_SPEC § B-8c, and the B-8c references in this document already agree with it. 3.90.0: the operational enums keep the neutral case except `TunnelLifecycle`, which decodes an undeclared raw (4-7) as `.withdrawn` in both ports (R-126); no signature change. 5.2.0: consolidation refuses a living lineage head; fold-in tunnels carry the call's actor and now; committed-capture telemetry is independent of coverage (R-258). 6.0.0: removes the unused Rust wipe_all_content API; B-17 clarifies recovery after a post-link store error (R-217 item 2, R-219). 6.1.0: capture-head-order orders implicit selection and the revive guard's living-successor read by filedAt DESC, id DESC; named captures and fold-in supersede active or contested lineage siblings, refuse a pending row with the same text in both ports, and write exactly one supersedes tunnel per flip; lineage-mismatch text agrees in both ports. No public name, receipt type or schema change. 6.2.0 (S-41, K-520): S-1 admits only trust raws 3-5 at the store check and accept guard alike; accepted rows outside that set stay readable and can leave accepted; AccessFieldRepair.Counts adds report-only post-repair counts of accepted drawers and facts outside the floor on every run, excluded from total, with no new writes or upgrade step. 6.3.0 (S-40): a drawer adjective correction (`correctSensitivity` / `correctExportability` / `correctTrust`) on a pending, contested or accepted drawer, admitted since 6.0.2, is refused again, whatever the value, in LocusKit's correction path before AuditGate.admit, with disciplineViolation (from == to == the state raw, reason "adjective correction refused: the drawer is not active"); every other non-active state shows the same refusal; identity refresh keeps the mutate self-loops. 6.3.1 (capture-ts-seconds): Rust capture events and drawer capture metrics report `ts` in epoch seconds, as Swift does; the epoch-millisecond `now` is divided by 1000 at the telemetry boundary. 6.3.2 (locus-cascade-reason-case): the supersession cascade and fold-in audit reasons write the lineage id in lowercase hyphenated form in both ports, overriding the earlier uppercase spelling. 6.3.3 (reanchor-accept-contract): the reanchor gate's admitted states, placement-only writes and refusal, and the review-only effect of acceptKGFact, documented in both ports; no behaviour change. 6.3.4 (locus-cascade-reason-case-2, S-57): the supersession cascade and fold-in audit reasons write the lineage id uppercase hyphenated in both ports (Swift `uuidString`, Rust `uuid_text`); the 6.3.2 lowercase direction is withdrawn. 6.3.5 (regrade-through-gate): the source re-grade event (regradeFromSource) is admitted through AuditGate.admit on verb mutate in both ports; the event id is the gate's content id; a refused re-grade rolls back the whole mutate; no signature or schema change. 6.3.6 (locus-sealed-label, S-60, K-571): `Drawer.sealed` / `Drawer::sealed()` (adjective bit 27) is documented with its known-divergence label; no writer exists in either port, so it reads 0; no code, signature or schema change. 6.3.7 (locus-dreaming-recalc-label, S-87, K-628): `Drawer.dreamingRecalcRequired` / `Drawer::dreaming_recalc_required()` (adjective bit 26) is documented as public surface in both ports with its known-divergence label; expunge is its only writer, so it is set and nothing clears it yet; no behaviour, signature or schema change. 6.3.8 (capture-ts-threaded-now, S-85): the capture metrics (`locuskit.drawer.capture_latency_ms`, `locuskit.drawer.capture_count`) take `ts` from the verb's threaded `now` in epoch seconds in both ports; latency start and end times stay on the wall clock. 6.3.9 (locus-metric-ts-other-emitters, S-92, S-93): the KGFact-add and tunnel-add metrics take `ts` from the inserted noun's `filedAt` in epoch seconds in both ports; the drawer-query and KGFact-query metrics read the wall clock for `ts` inside the enabled-only emission body in both ports (R-139 telemetry exemption); no public signature change. 6.4.0 (locus-floor-mark-old-form, S-132): `backfill_lax` / `LaxFactRegrade.backfill` also marks a whole floor on a covered fact with no held source with bit 36 and nothing else; no new public symbol, field, signature or schema change. 7.4.0 (locus-batch-proposal-seam): batch contradiction-proposal filing, `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` on the store and on `Estate`, with the batch outcome types; the single filer is the one-element batch; Rust emits the tunnel add count from the atomic filer; the existing signatures are unchanged. 7.6.0: drawer-id lookups by caller-held text probe exact text plus uppercase and lowercase UUID forms through the shared id lookup; Rust adds `has_association_between_drawers`, matching Swift's `hasAssociationBetweenDrawers`; no stored byte, schema or bit change. 8.0.0 (locus-proposal-digest-s241, MAJOR): `fileAtomicConflictProposal` and `fileAtomicConflictProposals` take an explicit `now` (Swift `Date`, Rust `i64` ms) and the request is the ten Rust-shaped fields in both ports (Swift `renewalKey`, `targetDigest`, `evidenceID`, `addedBy`, `filedAt` and `declinePolicy` removed, no aliases); the Rust decline callback takes `Option<u8>` tiers; `AtomicConflictProposalRequest.digests` (Swift) and `conflict_proposal_digests` (Rust) are the shared digest helpers. S-282 (same MAJOR): Swift `capture(_:now:)`, `captureBatch(_:now:)` and the tunnel `capture(_:now:)` take a required `now` (no default, no old-signature overload); Rust `capture`, `capture_batch` and `capture_tunnel` already took `now: i64` (epoch milliseconds) and are unchanged; no schema change and no migration. 8.1.0: `hasNoTables()` / `has_no_tables()` are named on both wrappers as base-forwarding catalog reads; no schema change and no migration. 9.0.0 (locus-floor-mark-push2, S-289): a live re-grade that meets a stored whole floor marks it per field (bit 36), keeping its fields as stored (Never I-22); whole floors came only from dev builds on 2026-10-07 and are outside the upgrade contract; no schema, signature or bit change. 9.1.0 (locus-rust-ceiling-outbound, S-290): Rust SensitivityFilteredStorage gains the outbound filter, retract_and_lower_ceiling and SensitivityRetractionError; both ports deliver ceiling-lowering retractions to every live drawers subscription; no Swift signature change. 9.2.0 (r305-derivation-reads-up, R-305): FactDerivationAcceptanceSource and FactDerivationAcceptancePointer, the store and Estate install pair, and the additive probe hasProtocolSchema(storage:acceptanceSource:) / has_protocol_schema_with_acceptance_source in both ports; existing signatures unchanged."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - LOCUSKIT_SPEC.md
---

# LocusKit Interface

## Canonical query interface

| Public value | Implemented fields or cases |
|---|---|
| `KGFactTemplatePayload` | `template`, optional `variant`, `parent`, `fields`, optional `conversationDate`, optional `speaker`, `sourceRowID`, `libraryDigest`, optional `bit` (the producing template's library bit), optional `confidence`, optional `finderConfidence` (JSON key `finder_confidence`); absent optionals are omitted from JSON |
| `KGFactCanonicalValue` | `catalogID`, `catalogDigest`, `shapeID`, `predicateID`, `valueType`, `normalizedValue`, optional `temporalPrecision`, `assertionKind`, `polarity`, `modality`, optional `attribution`, `payloadVersion` |
| `KGFactCanonicalValueType` | `text`, `date` |
| `KGFactTemporalPrecision` | `day`, `minute`, `second`, `monthDay`, `month`, `year` |
| `KGFactPolarity` / `KGFactModality` | positive/negative/unknown; factual/quoted/hypothetical/uncertain |
| `FactSourceScope` / `FactSourceState` | estate or explicit source IDs; current or superseded |
| `FactQuery` | `catalogID`, optional `shapeID`, `predicateIDs`, optional `subject`, `textQuery`, `object`, `predicate`, `templateMask`; `scope`, `sourceStates`, `assertionKinds`, `polarities`, `modalities`, `limit`, optional `cursor`; host-supplied `maxFactSensitivity`, `exportableFactsOnly` |
| `FactSourceContext` | `sourceID`, `sourceRevision`, `currentState`, `visibleSuccessorIDs`, `sourceTimestamp`, `evidenceAvailable` |
| `FactQueryRecord` | `fact`, `canonicalValue`, `source` |
| `FactCoverage` | `eligibleSources`, `completedWithFacts`, `completedEmpty`, `filteredNegative`, `partial`, `rejected`, `failed`, `unsupported`, `deferred`, `legacyUnknown`, `complete` |
| `FactQueryPage` | `facts`, optional `nextCursor`, `enumerationComplete`, `coverage`, `snapshotRevision` |

These are the actual LocusKit names; the earlier pending `CanonicalFactValue`
label is not the stored LocusKit type. Swift property spellings above correspond
to Rust snake_case fields. Both ports serialize `KGFactCanonicalValue` to the
same JSON, Swift's Codable form (camelCase keys, `assertionKind` as the
`KGAssertionKind` raw value, absent optionals omitted). That JSON is the stored
`canonical_payload` (LOCUSKIT_SPEC § Canonical fact enumeration, Stored payload
format), and ARIA's public `canonicalValue` object uses the same shape. In
Rust, `assertion_kind` is `KGAssertionKind`, and `value_type`,
`temporal_precision`, `polarity` and `modality` are `String`s that deserialize
only the Swift enum raw values. `KGAssertionKind` implements
`Serialize`/`Deserialize` as its raw value and refuses one outside 0–3.

Canonical payload bytes:

```swift
public enum FactCanonicalValueStore {
    public static let maximumPayloadNesting: Int   // 8
    public static func encodedPayload(_ value: KGFactCanonicalValue) throws -> Data
    public static func decodePayload(_ bytes: Data) -> KGFactCanonicalValue?
    public static func earlierRustPayloadValue(_ bytes: Data) -> KGFactCanonicalValue?
    public static func identityColumnsMatch(_ row: StorageRow, _ value: KGFactCanonicalValue) -> Bool
    public static func values(factIDs: [String], rowStore: any RowStore) async throws -> [String: KGFactCanonicalValue]
    /* insert(_:factID:rowStore:) and schemaDeclaration unchanged */
}
public enum FactQueryError { /* … */ case canonicalPayloadNeedsUpgrade(String)
    public static let unconvertedCanonicalPayload: FactQueryError }
```

```rust
impl FactCanonicalValueStore {
    pub const MAXIMUM_PAYLOAD_NESTING: usize;   // 8
    pub fn encoded_payload(value: &KGFactCanonicalValue) -> Result<Vec<u8>, LocusKitError>;
    pub fn decode_payload(bytes: &[u8]) -> Option<KGFactCanonicalValue>;
    pub fn earlier_rust_payload_value(bytes: &[u8]) -> Option<KGFactCanonicalValue>;
    pub fn identity_columns_match(row: &BTreeMap<String, TypedValue>, value: &KGFactCanonicalValue) -> bool;
    pub fn values(rows: &dyn RowStore, fact_ids: &[String])
        -> Result<BTreeMap<String, KGFactCanonicalValue>, LocusKitError>;   // was StorageError
    /* insert and schema_declaration unchanged */
}
pub enum LocusKitError { /* … */ CanonicalPayloadNeedsUpgrade(String), Storage(StorageError) }
impl LocusKitError { pub fn unconverted_canonical_payload() -> Self; }
// KGFactCanonicalValue.payload_version: i64 (Swift Int); KGFactTemplatePayload.bit decodes as Swift Int.
```

`decodePayload` / `decode_payload` return the shared-format value or nil /
`None`; both refuse the same bytes (LOCUSKIT_SPEC § Stored payload format).
`identityColumnsMatch` / `identity_columns_match` compare catalog ID, shape ID,
value type, normalised value, payload version and temporal precision, by
bytes. `earlierRustPayloadValue` / `earlier_rust_payload_value` convert a row
in the earlier Rust encoding, or return nil when `mootx01 upgrade` could not
convert it. `values` reads each row as follows:
- a shared-format row with matching identity columns is returned;
- a convertible earlier-encoding row with matching columns raises the upgrade
  error, whose message, the same in both ports, is
  ``a canonical fact value is stored in the retired Rust payload format; run `mootx01 upgrade` to convert it``;
- every other row is skipped.

`values` matches each row by its stored `fact_id` text, compared by bytes
(PERSISTENCEKIT_SPEC I-28): a row filed under another letter case of the same
UUID is a different row and never answers for the fact.

Rust `values` reports a storage failure as `LocusKitError::Storage`.
`encodedPayload` / `encoded_payload` fail only for a template payload
`confidence` or `finder_confidence` outside [0, 1] (non-finite included):
Swift throws `FactQueryError.invalidQuery`, Rust returns
`LocusKitError::InvalidContent`. `decodePayload` / `decode_payload` return nil /
`None` for stored bytes carrying such a confidence.

Swift exposes `Estate.queryFacts(_:coverageResolver:) async throws -> FactQueryPage`.
`FactCoverageResolver` is an optional asynchronous throwing closure from
`FactQuery` to `FactCoverage`. Rust exposes
`Estate::query_facts(&FactQuery, Option<&dyn FactCoverageResolver>)`, returning
`Result<FactQueryPage, LocusKitError>`; its resolver trait supplies `resolve`.
The implemented names are not the proposed `factQuery` / `fact_query` aliases.
Source contexts are returned in query records; no separate
`factSourceContext(ids:)` operation is introduced.

`KGSourceAttributionProof.validatesFact(_:subject:object:evidence:attribution:) -> Bool`
(public, used by `queryFacts`) applies the GLK receiver's proof definition since
this interface's 3.41.0 (2026-10-05) (LOCUSKIT_SPEC § queryFacts): byte comparisons, White_Space blank subject and
object, and the internal `groundingTokens(_:) -> Set<[UInt8]>`, Rust's grounding
tokens. The signature is unchanged.

Swift `FactQuery` defaults are estate scope, current source state, asserted
assertion kind, positive polarity, factual/quoted modalities, limit 100, no
cursor and no host fact restriction. GLK/ARIA supplies authorized source scope
and fact restrictions for public access. All fields bind the cursor and apply
before pagination. Swift errors are `FactQueryError.invalidQuery(String)`,
`invalidCursor` and `cursorExpired`; Rust returns its typed lower error with the
invalid-query/cursor or expired-snapshot reason. A stored canonical row in the
earlier Rust encoding that `mootx01 upgrade` converts is
`FactQueryError.canonicalPayloadNeedsUpgrade` /
`LocusKitError::CanonicalPayloadNeedsUpgrade` in both ports. Port-specific opaque cursors
must be returned unchanged to the same query service.

`FactCanonicalValueStore` owns the `kg_fact_canonical_values` rows. The existing
`FactDerivationBinding` contains `factID`, `resultID`, `sourceRevisionDigest` and
`workKeyDigest`; the full source revision is GLK-owned. The public estate facade
is GLK `queryFacts(_:in:)` / `query_facts`, not an ARIA-held `LocusKit.Estate`.
The normal ARIA fact search/timeline routes add `canonicalValue`, `sourceContext`,
`evidence`, `nextCursor`, `enumerationComplete`, `coverage` and `snapshotRevision`.
Coverage reports accepted source work separately from fact-row enumeration.

## Publication transaction interface

`FactDerivationPublicationContext` identifies the result, work digest, source
revision digest and expected content kind. `FactDerivationSourceGuard` supplies
the live source ID/content, content kind, adjective bitmap and provenance bitmap
inside publication (Swift `sourceID`, `content`, `contentKind`, `adjectiveBitmap`,
`provenance: Int64`; Rust `source_id`, `content`, `content_kind`,
`adjective_bitmap`, `provenance: i64`), read from the drawer row in the same
transaction, so the callback can refuse a source whose access policy changed.

`KGFact.normalizedForSource(adjectiveBitmap:provenance:) -> KGFact` (Rust
`KGFact::normalized_for_source(&self, adjective_bitmap: i64, provenance: i64) -> KGFact`)
returns the fact carrying the source's adjective bitmap and provenance bitmap,
with a superseded source's state field written as active.
`KGFact.normalizedAdjectiveBitmap(forSource:) -> Int64` (Rust
`KGFact::normalized_adjective_bitmap(adjective_bitmap: i64) -> i64`) is that
adjective rule on its own. Publication stores
facts in this form, and a caller staging a derivation artifact applies it first
so the artifact matches the stored rows.
The acceptance callback receives the same transaction's row store and returns
`Publish`, `RetainExisting` or `Refuse` (Swift lower camel case).

Swift's existing `publishExtractedFacts` accepts optional derivation context and
callback; Rust exposes `publish_extracted_facts_with_derivation`. Refusal throws
or returns an error to roll back callback writes. `RetainExisting` settles the
current recipe without replacing the selected result. Pre-callback source/recipe
mismatch returns no publication.

`FactDerivationPublicationContext.canonicalValues: [String: KGFactCanonicalValue]`
(init parameter, default empty; Rust `canonical_values: BTreeMap<String,
KGFactCanonicalValue>`, empty from `new`) carries each typed fact's stored
canonical value; publication writes it for a new or refreshed fact and leaves a
withdrawn row's value alone.

Identity refresh (3.36.0; LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh):

- Swift `DrawerStore.inheritStoredFactIdentities(_ facts: [KGFact], sourceID:
  String, workKeyDigest: String) async throws -> [KGFact]`; Rust
  `DrawerStore::inherit_stored_fact_identities(&self, source_id: &str,
  work_key_digest: &str, facts: &[KGFact]) -> Result<Vec<KGFact>, LocusKitError>`
  (trait default refuses; `Estate` forwards). Returns the facts with each
  matching one (a machine row bound to `workKeyDigest`) under the stored id; call
  before staging or digesting anything keyed by fact id.
- Swift `DrawerStore.refreshTransferredFacts(sourceID: String, facts: [KGFact],
  context: FactDerivationPublicationContext, now: Date, acceptDerivation:
  FactDerivationAcceptanceWriter) async throws -> Int?`; Rust
  `DrawerStore::refresh_transferred_facts(&self, source_id: &str, facts: &[KGFact],
  now: i64, context: &FactDerivationPublicationContext, accept_derivation: &mut
  FactDerivationAcceptanceWriter<'_>) -> Result<Option<usize>, LocusKitError>`
  (trait default refuses; `Estate` forwards). The derivation receiver's commit
  path for a fact result: the callback decides inside one serializable
  transaction; on `Publish` each artifact fact whose marker or binding names
  another result is refreshed in place and rebound; a binding of another work
  key refuses. Returns the number refreshed, 0 for
  `RetainExisting`, nil / None when the source row is gone.
- `KGFact.extractionAxesMask` / `KGFact::EXTRACTION_AXES_MASK` (bits 0-12 and,
  3.51.0, bit 16) is the operational write set of a refresh.
- Publication (`publishExtractedFacts` / `publish_extracted_facts[_with_derivation]`)
  refreshes a stored active machine row naming the same claim instead of
  skipping it; a different claim under a stored id still refuses the whole
  derivation publication. Signatures unchanged.
- A fact refresh the audit gate refuses throws / returns
  `invalidContent("\(factRefreshGateRefusal): <gate violation>")` /
  `InvalidContent(format!("{FACT_REFRESH_GATE_REFUSAL}: {violation}"))`, the
  violation in its English text (Swift `\(v)`, Rust Display); a caller tells it
  from other `invalidContent` by that prefix and `: ` (the constants are listed
  with the S-3 refusal, § Drawer ever-accepted bit 31).

`FactDerivationBindingStore` declares/publishes the binding records. The accepted
binding filter is applied to existing fact read paths; it preserves unbound legacy
rows. The binding itself is a local projection, not a new sync surface.

Swift `FactDerivationBindingStore.hasProtocolSchema(storage: any Storage) async throws -> Bool` and Rust
`FactDerivationBindingStore::has_protocol_schema(storage: &dyn Storage) -> Result<bool, LocusKitError>` (signatures
unchanged; 7.1.0 order, both ports): the per-kit ledger for `LocusKitFactDerivations` (above 0: true), then
`tableExists("fact_derivation_bindings")` / `table_exists` (true: true; an error is thrown / returned, never read as
false), then the GLK estate format (no `GLKEstateFormat`: false; a registered format of 1.11 or later: true; a missing
or malformed format row: error). See LOCUSKIT_SPEC § Accepted derivation binding.

### Acceptance source (9.2.0, R-305)

Swift `public struct FactDerivationAcceptancePointer: Sendable, Equatable` (`resultID`, `sourceRevisionDigest`,
`init(resultID:sourceRevisionDigest:)`) and `public protocol FactDerivationAcceptanceSource: Sendable` with
`carriesBindingProtocolByEstateFormat() async throws -> Bool` and
`acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer?`.
`DrawerStore.installFactDerivationAcceptanceSource(_ source: (any FactDerivationAcceptanceSource)?) -> Bool`
(`@discardableResult`; true iff a source is now installed, nil clears) and `hasFactDerivationAcceptanceSource: Bool`, with
`Estate` async pass-throughs of both. Additive probe
`FactDerivationBindingStore.hasProtocolSchema(storage: any Storage, acceptanceSource: (any FactDerivationAcceptanceSource)?) async throws -> Bool`.

Rust module `fact_derivation_acceptance_source`: `pub struct FactDerivationAcceptancePointer { pub result_id, pub source_revision_digest }`
with `new`, and `pub trait FactDerivationAcceptanceSource: Send + Sync` with
`carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError>` and
`acceptance_pointer(&self, work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError>`.
The `DrawerStore` trait gains `install_fact_derivation_acceptance_source(&self, Option<Arc<dyn FactDerivationAcceptanceSource>>) -> bool`
and `fact_derivation_acceptance_source(&self) -> Option<Arc<dyn FactDerivationAcceptanceSource>>`, both with default bodies
(install nothing, return none) so implementers outside this crate keep compiling; the stores LocusKit ships
(`DrawerStoreCore` and its `InMemoryDrawerStore`, `SqliteDrawerStore` and `PostgresDrawerStore` wrappers, and
`Arc<dyn DrawerStore>`) forward them; an implementer that keeps the defaults installs nothing and reads the GLK tables.
`Estate::install_fact_derivation_acceptance_source` and `Estate::has_fact_derivation_acceptance_source`. Additive probe
`FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(storage: &dyn Storage, source: Option<&dyn FactDerivationAcceptanceSource>) -> Result<bool, LocusKitError>`.

`hasProtocolSchema(storage:)` / `has_protocol_schema` and `filterAcceptedFactDerivations(_:)` /
`filter_accepted_fact_derivations(storage, store, facts)` keep their signatures; the filters use the store's installed
source. Without a source, the GLK tables are read directly: a transitional path removed after GeniusLocusKit adopts
(R-305). Behaviour, the answers a source must give, errors and the one-read-per-operation rule: LOCUSKIT_SPEC
§ Accepted derivation binding, Acceptance source.


## Rejected-source settlement (3.13.0)

Swift `DrawerStore.markFactExtractionRejected(sourceID: String, expectedContent:
String, recipeID: String, now: Date) async throws -> Int?` and
`countFactExtractionRejected() async throws -> Int`, with `Estate`
pass-throughs of the same names; the mark's `now: Date` is required on both. `now` stamps the mark's
source transaction (its observer rows). The Rust `DrawerStore` trait exposes
`mark_fact_extraction_rejected(&self, source_id: &str, expected_content: &str,
recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError>`; `Estate` exposes
`mark_fact_extraction_rejected_at(.., recipe_id, now: i64)` and no clockless form. Both expose
`count_fact_extraction_rejected(&self) -> Result<usize, LocusKitError>`.
The mark sets bits 28 and 29 together under the same fact-extraction-source,
same-content, active-recipe guard as publication; nil/None means a changed source or
recipe, zero means already settled. `DrawerFeatureFlags.factsRejected` /
`FACTS_REJECTED` (`1 << 29`) and `Drawer.areFactsRejected` /
`are_facts_rejected()` are additive. Nonimplementing Rust custom stores refuse
both operations by default. See [bit 29](LOCUSKIT_SPEC.md#operationalbitmap-bit-29-factsrejected-390).

## Drawer vault-class bit 30 (3.54.0)

Additive, both ports. Behaviour: LOCUSKIT_SPEC § operationalBitmap bit 30 (the vault-class mark) and § bit 18
(reserved again).

**Swift:**

```swift
// DrawerFeatureFlags
public static let isVaultClass = DrawerFeatureFlags(rawValue: 1 << 30)   // outside the 12-23 region
public static let captureMask: Int64                                      // 0xFFF000 | 1 << 30
// Drawer
public var isVaultClass: Bool { get }                                     // operationalBitmap & (1 << 30) != 0
public var captureFeatureFlags: DrawerFeatureFlags { get }                // operationalBitmap & captureMask
// LocusKitVocabulary.unionSlots gains FieldSlot(column: .operational, shift: 30, width: 1, label: "vault_class")
```

**Rust:**

```rust
// DrawerFeatureFlags
pub const IS_VAULT_CLASS: i64 = 1 << 30;
pub const CAPTURE_MASK: i64 = Self::FIELD_MASK | Self::IS_VAULT_CLASS;
// Drawer
pub fn is_vault_class(&self) -> bool;
pub fn capture_feature_flags(&self) -> i64;
// vocabulary::union_slots() gains FieldSlot::new(Column::Operational, 30, 1, "vault_class")
```

`CaptureFrame.featureFlags` / `feature_flags` is kept through `captureMask` / `CAPTURE_MASK`, not the feature region
alone. The `featureFlags` / `feature_flags()` accessor and `FIELD_MASK` are unchanged (bits 12-23). The inbound sync
seam keeps a held bit 30 (§ Inbound sync seam).

Grow-only (3.54.1):
- `mutateOperational` / `mutate_operational` keep a held bit 30 when the new value lacks it, and (3.56.0) set bit 30
  when the stored row matches the vault-import rule.
- `consolidateTransactionally` / `consolidate_transactionally` and `foldInTransactionally` / `fold_in_transactionally`
  throw `invalidContent` / return `InvalidContent` for a vague drawer that lacks bit 30 when a constituent (or the
  fold-in's prior vague item) is vault-sourced: carries bit 30 or (3.56.0) matches the vault-import rule.
- `hasFeatureFlag(_:)` / `has_feature_flag` is a raw AND over the whole bitmap in both ports (3.56.0): every bit of
  the flag must be set, inside or outside the 12-23 region, so `hasFeatureFlag(.isVaultClass)` answers true on a marked
  drawer in both. `featureFlags` / `feature_flags()` stay masked to 12-23.

## Drawer ever-accepted bit 31 and the S-3 expunge refusal (3.65.0)

Additive surface, changed `expungeGated` / `expunge_gated` behaviour, both ports. Behaviour: LOCUSKIT_SPEC § S-3
protects the row and § operationalBitmap bit 31.

**Swift:**

```swift
// DrawerFeatureFlags
public static let everAccepted = DrawerFeatureFlags(rawValue: 1 << 31)    // outside the 12-23 region
public static let subjectNotSubject = DrawerFeatureFlags(rawValue: 1 << 32) // outside the 12-23 region
// Drawer
public var wasEverAccepted: Bool { get }                                   // operationalBitmap & (1 << 31) != 0
// DrawerStore
public static let everAcceptedExpungeRefusal: String                       // "S-3: a drawer that was ever accepted is never expunged"
public static let factRefreshGateRefusal: String                           // "fact refresh rejected by audit gate"
// InboundSyncStorage (3.71.0)
public static let everAcceptedEraseRefusal: String                         // "S-3: a peer's erase of a drawer that was ever accepted is refused"
// LocusKitVocabulary
public static let everAcceptedSlot: FieldSlot                              // operational, shift 31, width 1, "ever_accepted"; in unionSlots
```

**Rust:**

```rust
// DrawerFeatureFlags
pub const EVER_ACCEPTED: i64 = 1 << 31;
pub const SUBJECT_NOT_SUBJECT: i64 = 1 << 32;
// Drawer
pub fn was_ever_accepted(&self) -> bool;
// drawer_store
pub const EVER_ACCEPTED_EXPUNGE_REFUSAL: &str;                             // same text as Swift
pub const FACT_REFRESH_GATE_REFUSAL: &str;                                 // same text as Swift
// inbound_sync (3.71.0)
pub const EVER_ACCEPTED_ERASE_REFUSAL: &str;                               // same text as Swift
// vocabulary
pub fn ever_accepted_slot() -> FieldSlot;                                  // Operational, 31, 1, "ever_accepted"; in union_slots()
```

- `expungeGated` / `expunge_gated` (and `Estate.expunge`, `expungeReturningUnsealedEvent`, Rust `Estate::expunge`)
  throw / return `LocusKitError.disciplineViolation(from: <state>, to: 33, reason: everAcceptedExpungeRefusal)` /
  `DisciplineViolation { from, to: 33, reason: EVER_ACCEPTED_EXPUNGE_REFUSAL }` for a target that was ever accepted:
  its state is accepted, bit 31 is set, or its audit trail holds an event whose before or after state is accepted.
  Before 3.65.0 an accepted target met the gate's `invalidContent("expunge rejected by gate: ...")`; since then that
  error covers only the gate's other refusals.
- A lineage sibling within the caller's unlock that was ever accepted is left byte-identical and listed in
  `refusedSiblingIDs` / `refused_sibling_ids`.
- Since 3.75.0 (LOCUSKIT_SPEC B-8c, Bob 2026-10-13) `sensitivityCeiling` / `sensitivity_ceiling` is the caller's
  unlock and also governs the target. Inside the transaction, a target whose stored tier, read up, exceeds it is
  skipped: nothing written, lineage not walked, no event, `scrubbedIDs` empty, `skippedAboveUnlock` 1, no error. A
  sibling above it is skipped and counted in `skippedAboveUnlock` / `skipped_above_unlock`, never listed in
  `refusedSiblingIDs`.
- Since 3.76.0 (LOCUSKIT_SPEC B-8c) `exportableOnly` / `exportable_only` (default `false`) is the caller's
  exportable-only posture, the other half of its unlock. Under it, a target whose exportability (bits 12-17) is not
  exactly public is skipped the same way (`skippedNotExportable` 1, nothing written), and a sibling within the tier
  that is not public is skipped and counted in `skippedNotExportable` / `skipped_not_exportable`, never named.
- Since 3.70.0 the lineage chain is read inside the expunge's transaction, and a
  sibling that is not tombstoned and whose id is not a hyphenated UUID is refused the same way (left byte-identical,
  listed in `refusedSiblingIDs` / `refused_sibling_ids`) while the target is still tombstoned. Every tier at the
  unlock is read up (`AdjectiveSensitivity.upward(raw:)` / `from_raw_upward`).
- `mutateState` / `mutate_state` sets bit 31 on a move into or out of accepted, as a second write in the same gate
  admission, so the sealed event carries it. `mutateOperational` / `mutate_operational` write a held bit 31 back as
  1. The inbound sync seam keeps a held bit 31 and sets it on an incoming or stored accepted state.
- Since 3.71.0 the inbound seam's `deleteSync` / `delete_sync` on `drawers`, and a sync-tagged
  drawer write that carries an erase marker (a sent state of tombstoned, or a non-null `tombstonedAt` under any key
  case; 3.71.1), looked up by every spelling of its id, throw / return `StorageError.constraintViolation(detail:
  everAcceptedEraseRefusal)` / `StorageError::ConstraintViolation { detail: EVER_ACCEPTED_ERASE_REFUSAL }` when a row
  they reach was ever accepted (state, bit 31 or this device's audit trail) and is not already gone here (state
  tombstoned or `tombstonedAt` set). The check
  reads inside the transaction that would apply the erase: the caller's block, or one the seam opens on a direct call.
  Nothing is written. Other tables and other rows forward unchanged.
- Since 3.71.0 every writer of `operationalBitmap` reads it inside the transaction that writes it
  back (LOCUSKIT_SPEC § operationalBitmap bit 31). No signature changes.
- `captureMask` / `CAPTURE_MASK` and `clearedOnContentWrite` / `CLEARED_ON_CONTENT_WRITE` do not include bit 31.

## The vault-import rule (3.56.0)

Additive, both ports. Behaviour: LOCUSKIT_SPEC § operationalBitmap bit 30, *The vault-import rule*.

**Swift:**

```swift
public enum VaultImportRule {
    public static let jsonImporterActor: String        // "jsonimportbridge-import"
    public static let palaceImporterActor: String      // "palacebridge-import"
    public static let otherImporters: Set<String>      // the two above
    /// Capture channel (bits 0-5, raw) == importedFile and addedBy not in otherImporters; nil addedBy matches.
    public static func matches(operationalBitmap: Int64, addedBy: String?) -> Bool
}
// VaultImportRule
public static func isVaultSourced(operationalBitmap: Int64, addedBy: String?) -> Bool   // bit 30 || matches
// Drawer
public var matchesVaultImportRule: Bool { get }      // VaultImportRule.matches(operationalBitmap, addedBy)
public var isVaultSourced: Bool { get }              // isVaultClass || matchesVaultImportRule
```

**Rust:**

```rust
// locus_kit::vault_import_rule
pub const JSON_IMPORTER_ACTOR: &str;                 // "jsonimportbridge-import"
pub const PALACE_IMPORTER_ACTOR: &str;               // "palacebridge-import"
pub const OTHER_IMPORTERS: [&str; 2];
pub fn matches(operational_bitmap: i64, added_by: Option<&str>) -> bool;
pub fn is_vault_sourced(operational_bitmap: i64, added_by: Option<&str>) -> bool;   // bit 30 || matches
// Drawer
pub fn matches_vault_import_rule(&self) -> bool;
pub fn is_vault_sourced(&self) -> bool;
```

Users: VaultKit's importers take their actors from the constants; the upgrade step (`VaultClassMarker.backfill` /
`vault_class_marker::backfill`) marks matching drawers; GeniusLocusKit's Jev gate input sets `vaultClass` /
`vault_class` from `isVaultSourced` / `is_vault_sourced()`; the consolidation builders and LocusKit's derived-drawer
floor (`consolidateTransactionally`, `foldInTransactionally` and Rust twins) read vault-sourced on their inputs; the
inbound sync seam sets bit 30 on a drawer the rule matches, incoming or as stored.

## Inbound sync seam: device-local bits (3.44.0)

Rust `locus_kit::inbound_sync` (new module):
- `pub const DRAWER_MASK: i64`: drawer bits 27, 28, 29 and 32; a local content write clears them too
  (`CLEARED_ON_CONTENT_WRITE`).
- `pub fn device_local_bits(table: &str, values: BTreeMap<String, TypedValue>,
  rows: &dyn RowStore) -> StorageResult<BTreeMap<String, TypedValue>>`: the
  inbound row with its device-local bits recomputed (drawers: bits 27-29 and 32;
  kg_facts: bit 14); `StorageError::TypeMismatch` when `operationalBitmap` is
  any type other than Int or Bitmap, its `actual` naming the type only.
- `pub struct InboundSyncStorage` with `pub fn new(base: Arc<dyn Storage>) ->
  Self`, implementing `Storage`: `insert_sync` / `upsert_sync` (on the storage
  and inside `transaction` blocks) apply `device_local_bits`; `delete_sync` on
  drawers, and a drawer write that carries an erase marker, are checked against
  S-3 (3.71.0, § Drawer ever-accepted bit 31); every `drawers` write is checked
  against R-7 and `delete_sync` on drawers ledgers the gone rows it removes
  (3.82.0, below); `merge_shard(shard_path, copy_sql)`, `with_bulk_writes`, `with_deferred_checkpoints` and `encryption_pending()` forward
  to `base` (3.83.0 and 3.84.0, below); `fn table_exists(&self, name: &str) -> StorageResult<bool>` and
  `fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()>` forward to `base` (7.1.0), and
  `fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion>` forwards to `base` (7.2.0),
  and `fn has_no_tables(&self) -> StorageResult<bool>` forwards to `base` (8.1.0),
  so the base's own answer is read rather than the trait default `FeatureGated`. `fn audit_table_exists(&self) ->
  StorageResult<bool>` forwards to `base`, so the base's own answer is read rather than the trait default
  `FeatureGated { feature: "auditTableExists" }`. `with_indices_dropped` forwards to `base`, so its block runs inside
  the base's index-drop window. `with_bulk_writes_options` forwards to `base` with the caller's options unchanged,
  so the base applies them rather than the trait default dropping them and running the plain bracket
  (PERSISTENCEKIT_INTERFACE `with_bulk_writes_options`). `fn checkpoint_wal(&self, mode: WalCheckpointMode) ->
  StorageResult<WalCheckpointResult>` forwards to `base` with the mode unchanged, so the base's own checkpoint row is
  read rather than the trait default `WalCheckpointResult::NO_WAL`. Everything else forwards to `base`. A Rust sync composition passes the ceiling over it (below), or a wrapper over the ceiling,
  to its engine.

Local operations (3.83.0, Rust): `InboundSyncStorage::merge_shard` returns what `base.merge_shard` returns, and
`with_bulk_writes` and `with_deferred_checkpoints` run their block under the base's checkpoint policy. Over a SQLite
base the merge copies the shard's rows. Over a base with no file to attach (InMemory) the merge returns the base's own
`StorageError::FeatureGated { feature: "mergeShard" }`. A shard merge copies this device's own shard file, and a
bracket acts on this device's own storage; neither is rows a peer sent, so R-7, S-3 and the device-local bits do not
apply to them.

Index-drop window and audit-table question (Rust): `InboundSyncStorage::with_indices_dropped` runs its block inside the
base's index-drop window (PERSISTENCEKIT_INTERFACE `with_indices_dropped`), the block's result, error or panic passing through unchanged, and
`audit_table_exists` returns what `base.audit_table_exists` returns. A window and a catalog question are not rows a
peer sent, so R-7, S-3 and the device-local bits do not apply to them.

Encryption-pending report (3.84.0, Rust): `InboundSyncStorage::encryption_pending()` returns what
`base.encryption_pending()` returns, so a pending encryption on the base is reported through the wrapper. The report
is a read of the base's storage, not a row a peer sent, so R-7, S-3 and the device-local bits do not apply to it.

Swift (3.50.0): `public final class InboundSyncStorage: Storage` with
`public init(wrapping base: any Storage)`, the twin of Rust's: `insertSync` /
`upsertSync` (on its `rowStore` and inside `transaction` blocks) apply the same
rule (internal `InboundDeviceLocalBits.apply(table:_:rows:)`, `drawerMask`),
the fact arrival rule and a peer's source re-grade, and refuse an unreadable
`operationalBitmap` or `adjectiveBitmap` (`StorageError.typeMismatch`,
`actual` = the type description); `deleteSync` on drawers, and a drawer write
that carries an erase marker, are checked against S-3 (3.71.0, § Drawer
ever-accepted bit 31); every `drawers` write is checked against R-7 and
`deleteSync` on drawers ledgers the gone rows it removes (3.82.0, below);
`openExisting(schema:)`, `withBulkWrites` and `withDeferredCheckpoints(walPages:)` forward to `base` (3.83.0), so a
read-only open reaches the base's own support and a bracket runs under the base's checkpoint policy; `encryptionPending`
forwards to `base` (3.84.0), so the base's answer is the one a caller reads; `public func tableExists(_ name: String)
async throws -> Bool` forwards to `base` (7.1.0), so the base's catalog answer is read rather than the protocol default
`featureGated`; `public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion` forwards to
`base` (7.2.0), so the base's own ledger answer (`.absent`, or `.version(n)`) is read rather than the protocol default
`featureGated`; `public func hasNoTables() async throws -> Bool` forwards to `base` (8.1.0), so the base's own answer
(whether the database holds no table) is read rather than the protocol default `featureGated`; `public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult` forwards to `base` with the mode unchanged, so the base's own checkpoint row is read rather than the protocol default `WalCheckpointResult.noWAL`. `withIndicesDropped(_:_:)`
forwards to `base`, so the body runs inside the base's index-drop window, its result or error unchanged. `public func
withBulkWrites<T: Sendable>(options: BulkWriteOptions, _ body: @Sendable () async throws -> T) async throws -> T`
forwards to `base` with the caller's options unchanged, so the base applies them rather than the protocol default
dropping them and running the plain bracket (PERSISTENCEKIT_INTERFACE `withBulkWrites(options:_:)`). `public func
auditTableExists() async throws -> Bool` forwards to `base`, so the base's catalog answer is read rather than the
protocol default `featureGated("auditTableExists")`. None of these is an
inbound row, so R-7, S-3 and the device-local bits do not apply; everything else forwards to `base`.
`SensitivityFilteredStorage(wrapping:ceiling:)` is unchanged in signature and
is built over an `InboundSyncStorage` (the one it is handed, or its own), so
its ceiling gate runs before the rule. Compositions pass the
`SensitivityFilteredStorage`, or a GeniusLocusKit `DerivationSyncStorage` built
over it (the daemon sync composition and the app sync controller), to every
engine's `enable(manifest:storage:)` (security amendment 1), so every call
reaches storage through the filter; `InboundSyncStorage` is the type that carries the
rules beneath it.
See [§ INBOUND_DEVICE_LOCAL_BITS](LOCUSKIT_SPEC.md).

## Inbound sync seam: a drawer erased here (3.82.0)

Both ports, no signature change beyond the constants below. Behaviour: LOCUSKIT_SPEC § R-7.

**Swift:**

```swift
// InboundSyncStorage
public static let erasedDrawerWriteRefusal: String        // "R-7: a write to an erased drawer is refused"
public static let eraseLedgerNoEstateRefusal: String      // "R-7: a peer's erase cannot be ledgered: the estate has no readable estate_uuid"
public static let everAcceptedEraseRefusal: String        // S-3, unchanged (§ Drawer ever-accepted bit 31)
public static let clockExhaustedRefusal: String           // "R-295: the HLC counter is exhausted: the write is refused with nothing written"
```

**Rust:**

```rust
// locus_kit::inbound_sync
pub const ERASED_DRAWER_WRITE_REFUSAL: &str;              // same text as Swift
pub const ERASE_LEDGER_NO_ESTATE_REFUSAL: &str;           // same text as Swift
pub const EVER_ACCEPTED_ERASE_REFUSAL: &str;              // S-3, unchanged
pub const CLOCK_EXHAUSTED_REFUSAL: &str;                  // same text as Swift
```

- Write refusal. `insertSync` / `upsertSync` (`insert_sync` / `upsert_sync`) on `drawers`, on the storage and inside
  `transaction` blocks, and through `SensitivityFilteredStorage`, throw / return `StorageError.constraintViolation(detail:
  erasedDrawerWriteRefusal)` / `StorageError::ConstraintViolation { detail: ERASED_DRAWER_WRITE_REFUSAL }` when the
  drawer id, in any spelling (LOCUSKIT_SPEC § ID binding), is in `erasure_ledger`, or a local `drawers` row with that id
  is gone here (state tombstoned in `adjectiveBitmap` bits 0-5, or `tombstonedAt` non-null). The check does not depend
  on the HLC. Nothing is written. Every `drawers` write takes the seam's transaction.
- Peer erase ledgering. An applied peer erase marker (a `drawers` row with a tombstoned state or a non-null
  `tombstonedAt`) has its id, as sent, recorded in `erasure_ledger` in the same transaction as the write, also when no
  local row exists (the erase wins). S-3 (`everAcceptedEraseRefusal`) is checked first. The `erased_hlc` comes from
  the estate's audit clock (§ Estate audit stamp).
- `deleteSync` / `delete_sync` on `drawers`. Every matched row already gone here has its stored id recorded in
  `erasure_ledger` before the delete, in the delete's transaction. Live rows are deleted and not ledgered. An id the
  ledger already holds, in any spelling, gets no entry; in that case neither a peer erase nor a peer delete reads
  `estate_uuid`.
- Refused before anything is written:
  - an id that is neither text nor a UUID value: `StorageError.typeMismatch(column: "id", expected: .text, ...)` /
    `StorageError::TypeMismatch { column: "id", expected: ColumnType::Text, .. }`, naming the type and not the value;
  - an estate with no readable `estate_uuid` when an entry must be recorded: `constraintViolation` carrying
    `eraseLedgerNoEstateRefusal` / `ERASE_LEDGER_NO_ESTATE_REFUSAL`.
- Clock refusal (R-295). The seam and the upgrade backfills (`AcceptedFactRegrade`, `LaxFactRegrade`,
  `AccessFieldRepair`; Rust `fact_source_regrade::backfill_accepted` / `backfill_lax`, `access_field_repair::backfill`)
  stamp from the estate's audit clock (§ Estate audit stamp). When it is exhausted, the write throws / returns `constraintViolation` carrying
  `clockExhaustedRefusal` / `CLOCK_EXHAUSTED_REFUSAL`, and its transaction rolls back with nothing written. The
  Swift CloudKit pull loop counts it as a conflict and does not retry it (S-694).
- Missing ledger table (7.1.0). The seam asks its base `tableExists("erasure_ledger")` / `table_exists` once, before
  any transaction opens, never inside one: in `transaction`, before the caller's block opens, and for a direct
  `drawers` write or delete, before the transaction that write or delete opens. The answer is carried into the
  transaction. Absent: no ledger query is issued, nothing reads as ledgered, nothing is recorded, and the tombstone
  check still runs. Present: every ledger query error propagates and refuses the write or delete. A failed probe
  refuses the `drawers` write or delete with the probe's error, nothing written; inside a block, other calls are
  untouched. No error text is read (settled rule S-205); the rule is the same on every backend, PostgreSQL included.
  LocusKit's schema declares the table.
- Known limits. A mixed-case UUID text id ledgered verbatim from a peer is not found by uppercase or lowercase
  lookups (a hostile peer only). An upsert keyed on conflict columns other than `id` is not guarded; the sync engines
  always send `id`.

## Inbound sensitivity ceiling, both ports (3.68.0)

Rust `locus_kit::sensitivity_filtered_storage` (new module):
- `pub struct SensitivityFilteredStorage`, implementing `Storage`:
  - `pub fn new(base: Arc<dyn Storage>, ceiling: AdjectiveSensitivity) -> Self`: the ceiling over a new
    `InboundSyncStorage` over `base` (pass raw storage, never a seam);
  - `pub fn over(seam: Arc<InboundSyncStorage>, ceiling: AdjectiveSensitivity) -> Self`: the ceiling over an
    existing seam;
  - `pub fn sync_ceiling(&self) -> AdjectiveSensitivity`.
- `insert_sync` / `upsert_sync` (on `row_store()` and inside `transaction` blocks) refuse, in order:
  1. an `adjectiveBitmap` key under another ASCII letter case (`StorageError::ConstraintViolation`);
  2. a value that is not Int or Bitmap (`TypeMismatch`);
  3. a sensitivity field above the ceiling (`ConstraintViolation`, detail naming the field and "above the sync
     ceiling", no value);
  4. an unfileable bitmap (`fact_source_regrade::unfileable_access`; `ConstraintViolation`).

  It then forwards to the seam, whose R-7 rules apply to an admitted `drawers` row (§ Inbound sync seam: a drawer
  erased here).
- `delete_sync` returns 0 and deletes nothing when any row its predicate matches is held above the ceiling; it
  reads every match (3.68.1; Swift `deleteSync` likewise).
- `new` over a storage that is already a seam would run the seam's rules, the re-grade plan included, twice;
  `over` exists for that case.
- `merge_shard(shard_path, copy_sql)`, `with_bulk_writes` and `with_deferred_checkpoints` forward to the seam, which
  forwards to its base (3.83.0). The ceiling does not apply: the merge copies this device's own shard file and a
  bracket acts on this device's own storage, not rows a peer sent. SQLite base: the shard's rows are copied and a
  bracket runs under the base's checkpoint policy. InMemory base: the merge returns the base's own
  `FeatureGated { feature: "mergeShard" }`.
- `with_bulk_writes_options` forwards to the seam, which forwards to its base with the caller's options unchanged, so
  the base applies them rather than the trait default dropping them (PERSISTENCEKIT_INTERFACE
  `with_bulk_writes_options`). The ceiling does not apply: a bracket acts on this device's own storage, not rows a
  peer sent.
- `encryption_pending()` forwards to the seam, which forwards to its base (3.84.0). The ceiling does not apply: the report
  describes the base's own storage, not a row a peer sent.
- `fn table_exists(&self, name: &str) -> StorageResult<bool>` and `fn open_existing(&self, schema: &SchemaDeclaration)
  -> StorageResult<()>` forward to the seam, which forwards to its base (7.1.0), so the base's own answer is read
  rather than the trait default `FeatureGated`. The ceiling does not apply: a catalog question and a read-only open
  are about tables, not rows a peer sent.
- `fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion>` forwards to the seam,
  which forwards to its base (7.2.0), rather than the trait default `FeatureGated`: `Absent` when the base's ledger
  table does not exist, `Version(n)` (0 for a kit with no row) when it does (PersistenceKit SPEC B-33). Absence is a
  fact about the table, not about which declarations this instance has opened: a SQLite or PostgreSQL ledger already
  stored reads `Version(n)` on a fresh instance before any open, and `migrate` creates the ledger without one; an
  InMemory base, which keeps no table, has its ledger once an `open` or `migrate` on that instance passes validation.
  The ceiling does not apply: the ledger is not a row a peer sent.
- `fn has_no_tables(&self) -> StorageResult<bool>` forwards to the seam, which forwards to its base (8.1.0), rather than
  the trait default `FeatureGated`. The ceiling does not apply: the database's table catalog is not a row a peer sent.
- `with_indices_dropped` and `fn audit_table_exists(&self) -> StorageResult<bool>` forward to the seam, which forwards
  to its base: the block runs inside the base's index-drop window (PERSISTENCEKIT_INTERFACE `with_indices_dropped`), its result, error or panic
  unchanged, and the audit-table question reads the base's own answer rather than the trait default
  `FeatureGated { feature: "auditTableExists" }`. The ceiling does not apply: a bracket and a catalog question are not
  rows a peer sent.
- `fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult>` forwards to the seam, which
  forwards to its base, with the mode unchanged, rather than the trait default `WalCheckpointResult::NO_WAL`. The
  ceiling does not apply: a checkpoint acts on this device's own storage, not rows a peer sent.
- `observer()` filters outbound table changes using the current ceiling. Above-ceiling inserts and deletes are
  suppressed; an above-ceiling update with a row key becomes a content-free local delete, otherwise it is suppressed.
  A values-less update with a key on the six ceiling-scoped tables reads matching base rows; any above-ceiling row
  produces a tombstone, a missing row passes, and a read error withholds the event. Other eligible events pass unchanged
  (SPEC § INBOUND_DEVICE_LOCAL_BITS). Other calls forward.
  Rust has one forwarding thread per subscription; after its consumer drops, the thread ends only at the next forwarded
  event on that table, when its upstream ends, or when storage drops. PersistenceKit's observer receiver, the std `mpsc::Receiver` returned by
  `StorageObserver::observe`, cannot report a dropped consumer. A drawers hub sender is also removed at the next
  retraction send. PersistenceKit's `ObserverHub` and GLK's `DerivedObserver` share a weaker limit: a dead sender or
  entry is kept until the next send, holding no thread of its own (`ObserverHub` runs none; GLK runs one shared driver
  thread for all its entries, not one per subscription). Swift ends its forwarding task on the stream's `onTermination`.
- `pub fn retract_and_lower_ceiling(&self, new_ceiling: AdjectiveSensitivity, tables: &[&str]) -> Result<(), SensitivityRetractionError>`
  stores the new ceiling first, scans the tables in order and sends tombstones for above-ceiling rows. UUID ids are
  keys; nonempty text ids derive deterministic keys. Missing ids and storage errors stop the scan, leaving the ceiling
  lowered and prior deliveries intact. Per S-290, tombstones fan out to all live drawers subscriptions, are held for
  the first if none has ever existed, and otherwise fail when none is live; ended outputs deregister.
- `pub enum SensitivityRetractionError { MissingRowIdentifier { table: String }, StreamTerminated { table: String, row_key: Uuid }, Storage(StorageError) }`
  implements `Display` and `std::error::Error`. Rust has no twin of Swift's `.streamDropped`: unbounded buffers never
  produce that result.
- `sync_ceiling`, the row stores and observer read the shared current ceiling. Swift's
  `retractAndLowerCeiling(to:tables:)` signature is unchanged; its delivery now follows S-290 fan-out.

Port note (3.83.0): Swift `SensitivityFilteredStorage` forwards `openExisting(schema:)` through its seam to the base;
its `withBulkWrites` and `withDeferredCheckpoints(walPages:)` reach the base the same way. Swift has no shard merge to
forward: `mergeShard` is a method on the concrete `SQLiteStorage` (PersistenceKit), not on the `Storage` protocol, so
neither Swift wrapper carries it. The merge forward is Rust only.

Port note (index-drop window and audit-table question): Swift `SensitivityFilteredStorage` forwards
`withIndicesDropped(_:_:)` and `auditTableExists()` through its inbound seam to the base, as `InboundSyncStorage` does
to its own base. It forwards `withBulkWrites(options:_:)` through its inbound seam the same way, the caller's options
unchanged.

Port note (upgrade attach and user-table check): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
`openExistingForUpgrade(schema:)` and `databaseHasUserTables()` (Rust `open_existing_for_upgrade`,
`database_has_user_tables`) to their base unchanged, both ports, as PERSISTENCEKIT_INTERFACE requires of a `Storage`
wrapper. Status: both ports' forwards are in LocusKit's change, not yet on develop; until then a wrapped store answers
PersistenceKit's `featureGated` default.

Port note (3.84.0): Swift `InboundSyncStorage` and `SensitivityFilteredStorage` both forward `encryptionPending` to their
base; `SensitivityFilteredStorage` does so through its inbound seam, so the report reaches the storage through either
wrapper.

Port note (grouped counts): The row stores the two wrappers hand out (and the source-mutation row store the drawer
store builds over them) forward `countGrouped(table:groupBy:where:)` (Swift) / `count_grouped` (Rust) to the base row
store unchanged: the wrappers apply no sensitivity filter or ceiling to a count, so the base's own query answers a
grouped count rather than the protocol default on a wrapper.

Port note (7.1.0): Swift `SensitivityFilteredStorage` adds `public func tableExists(_ name: String) async throws ->
Bool`, forwarded through its inbound seam to the base; the ceiling does not apply to a question about a table.

Port note (7.2.0): Swift `SensitivityFilteredStorage` adds `public func schemaLedgerVersion(for kitID: String) async
throws -> SchemaLedgerVersion`, forwarded through its inbound seam to the base; the ceiling does not apply to a
question about the ledger.

Port note (8.1.0): Swift `InboundSyncStorage` and `SensitivityFilteredStorage` both forward `hasNoTables()` to their base;
`SensitivityFilteredStorage` does so through its inbound seam, so the base's answer reaches a caller holding either
wrapper. Rust carries the same pair as `has_no_tables`. The ceiling does not apply to a question about the catalog.

Port note (WAL checkpoint): Swift `InboundSyncStorage` and `SensitivityFilteredStorage` both add `public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult`, forwarded to their base; `SensitivityFilteredStorage` does so through its inbound seam, so the base's own checkpoint row reaches a caller holding either wrapper. Rust carries the same pair as `checkpoint_wal`. The ceiling does not apply to a checkpoint.

Swift `SensitivityFilteredStorage(wrapping:ceiling:)`: no signature change. Its `insertSync` / `upsertSync` gain
refusal 4 (`StorageError.constraintViolation`, the `unfileableAccess` text) on every table, after the ceiling's
`SensitivityCeilingError`.

The shared case list is `Tests/Conformance/sensitivity_ceiling_v1.json`. An off-tier sensitivity raw reads as secret, so refusal 3 refuses it under an elevated ceiling and refusal 4 under the secret ceiling; the list pins both (3.86.0). See
[§ INBOUND_DEVICE_LOCAL_BITS, The ceiling, both ports](LOCUSKIT_SPEC.md).

Vault-import rule at the seam (3.56.0, both ports, no signature change): on an
inbound drawer whose bitmap as it will be stored matches `VaultImportRule` /
`vault_import_rule::matches` (the actor is the sent `addedBy`, else the stored
row's), or whose stored row matches it, and that lacks bit 30, the seam stores
it with bit 30 set, for a sent bitmap
and for the stored bitmap an upsert without one keeps. It only adds bit 30. No
in-tree Rust product path wraps a sync engine's storage in this seam today.

## DrawerStore forwarding (Rust, 3.50.0)

No signature changes. `impl DrawerStore for Arc<dyn DrawerStore>` now forwards
`count_kg_fact_rows`, `count_tunnel_rows`, `respond_to_tunnel`,
`set_anomalous_flag` and `and_in_container_fingerprint`; `SqliteDrawerStore`
and `PostgresDrawerStore` forward `count_subject_debt_for_producer`,
`subject_debt_batch_for_producer`, `count_subject_refused`,
`mark_subject_refused` and `and_in_container_fingerprint`;
`PostgresDrawerStore` forwards `resolve_node_names`. Calls that refused, or
fell back to a no-op or an empty map, through those impls now reach the
store's implementation. See
[§ DRAWER_STORE_FORWARDING](LOCUSKIT_SPEC.md).

Subject debt (Rust, both forwarded methods; LOCUSKIT_SPEC B-21a): `count_subject_debt_for_producer(&self,
pipelines: &[String], refused_by: Option<&str>) -> Result<usize, LocusKitError>` counts the rows
`subject_debt_batch_for_producer(&self, limit: usize, pipelines: &[String], refused_by: Option<&str>) ->
Result<Vec<Drawer>, LocusKitError>` can return for the same arguments. An undecodable row is excluded from the
count and skipped by the batch, never deleted or rewritten; each call that meets undecodable rows logs their number
once (a count answered from its cache logs nothing). `DrawerStoreCore` (so `InMemoryDrawerStore`, `SqliteDrawerStore` and `PostgresDrawerStore` alike) caches the
undecodable figure per `(pipelines, refused_by)`, keyed by the SQL row count; a same-count change shows when the
SQL count next moves or an empty batch drops the figure. A batch with `limit > 0` that returns no row drops every
cached figure whose debt is above zero, across all keys, and a count paging meanwhile does not record its figure.
`count_subject_debt` / `count_subject_debt_including` and `subject_debt_batch` / `subject_debt_batch_including`
pass `&[]` and `None`, or `None`, through to them.

Since 3.92.0, `impl DrawerStore for Arc<dyn DrawerStore>`, `InMemoryDrawerStore`, `SqliteDrawerStore` and `PostgresDrawerStore` forward `add_drawer_with_metadata` and `insert_capture_batch_with_metadata` to the store they wrap. A named capture (`CaptureRequest.prior_id` set) through any of them reaches the native cascade; the trait default would refuse it with `InvalidContent` before any write.

`impl DrawerStore for Arc<dyn DrawerStore>`, `InMemoryDrawerStore`, `SqliteDrawerStore` and `PostgresDrawerStore` forward `draw_audit_stamp` to the store they wrap, so the stamp comes from the wrapped store's generator; the trait default would refuse it with `DatabaseUnavailable` (§ Estate audit stamp).

## Source re-grade (3.46.0)

One new public symbol in Swift, `KGFact.storedAccessAgrees(stored:artifact:sourceAdjective:floor:) -> Bool` (the
derivation receiver's adjective check: the held source's access triple, or at least as strict as the artifact; since 3.53.0 a contested stored state agrees with an accepted artifact's; 3.55.0 adds `floor: Int64? = nil`, the stored row's recorded filed-access floor, whose trust also agrees; since 3.57.0 only a floor trust that is not its laxest, raw 0). Behaviour of existing symbols widens (LOCUSKIT_SPEC
§ FACT_SOURCE_REGRADE):
- `DrawerStore.mutateAdjective` / `mutate_adjective`: a write that changes any access field (bits 6-23:
  sensitivity, exportability or trust; 3.52.0) also re-derives those fields on the drawer's active, pending and
  contested facts in the same transaction, one `regradeFromSource` audit event per fact written, admitted by `AuditGate.admit` on verb `mutate` (since 6.3.5). When the write
  tightens access (3.53.0), each accepted fact it would tighten is first contested, with one
  `contestFromSourceRegrade` event, then re-graded; a relaxation never touches accepted facts. The demoted count is
  logged; signatures are unchanged. Since 3.55.0 each access field becomes the stricter of the
  source's and the fact's filed-access floor (KGFact operational bits 17-36), never lower; the first write of a fact
  records its floor, and a demotion records the accepted access as the floor. Since 3.57.0 the floor is per field
  (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE): only the fields the fact was filed stricter than its source are floored, the
  rest follow the source both ways; an unrecorded floor holding a field is recorded by the first re-grade that reads
  it, in a write of its own when the access is left equal; the count of facts the floor held up is logged with the
  demoted count.
- `Estate.mutate` `.correctSensitivity` / `.correctExportability` / `.correctTrust` (Rust `CorrectSensitivity` /
  `CorrectExportability` / `CorrectTrust`): naming the value an active drawer already holds is a no-op (no write, no
  event; `correctExportability` since 3.52.0). On a drawer in any other state (pending, contested, accepted, withdrawn,
  superseded, tombstoned and the rest) the correction path refuses it, whatever the value, before `AuditGate.admit`,
  with `disciplineViolation` / `DisciplineViolation`: `from` and `to` both the drawer's state raw, reason
  "adjective correction refused: the drawer is not active"; nothing is written (6.3.0, S-40). The `mutate` self-loops
  that remain on pending, contested and accepted serve identity refresh (raws 0-3 refresh in place) and the other
  mutate writes; only the correction is refused there.
- `InboundSyncStorage` (both ports; in Swift since 3.50.0, and under `SensitivityFilteredStorage`): an inbound
  drawer row that changes any access field of a held drawer (bits 6-23, the local trigger), or a drawer not held yet
  whose facts arrived first (tightening only), re-grades this device's copies of its facts (actor `inbound-sync`) in
  one transaction with the write; a `kg_facts` row arriving for the first time takes the stricter of its sent access
  and its held source's. A peer's tightening contests this device's accepted copies by the same rule (3.53.0), and an
  accepted row arriving under a stricter held source is filed contested with one demotion event in the insert's
  transaction. Since 3.57.0 a new `kg_facts` row's floor is the stricter of the sender's floor (bit 17
  set; refused with `constraintViolation` / `ConstraintViolation` when its sensitivity is not a tier or it is secret
  and public) and the fields it is filed stricter than its held source; with no held source the sender's floor, or
  none recorded; a covered row is raised to it. A held row keeps a recorded floor, and one with no recorded floor
  records its floor (against its held source) on the first upsert that sends an adjective, before the access moves;
  the sent access is raised to the floor and, since 3.57.1, to the held source's access. Since 3.57.1 the sender's
  floor is taken without its trust field. On drawers and kg_facts, before any write, an `adjectiveBitmap` that is not an int or
  bitmap is refused (`typeMismatch`), and one whose sensitivity field (bits 6-11) is not 0, 16, 32 or 48 is refused
  (`constraintViolation` / `ConstraintViolation`, naming the field, never the value; 3.52.0). Constructors are
  unchanged.

Rust `locus_kit::fact_source_regrade` (new module):
- `pub const VERB: &str = "regradeFromSource"`, `pub const INBOUND_ACTOR: &str = "inbound-sync"`,
  `pub const DEMOTION_VERB: &str = "contestFromSourceRegrade"`, `pub const UPGRADE_ACTOR: &str = "mootx01-upgrade"`
  (3.53.0),
  `pub const STATE_FIELD: i64 = 63`, `pub const ACCESS_MASK: i64` (bits 6-23),
  `pub const SENSITIVITY_TIERS: [i64; 4]` (0, 16, 32, 48; 3.52.0). `TRIGGER_FIELDS` is gone in 3.52.0: the trigger
  is `ACCESS_MASK`. `pub const TRUST_VALUES: RangeInclusive<i64>` (0..=6, the declared trust raws; 3.59.0).
- `pub fn triggers(prior: i64, after: i64) -> bool` (any bit of `ACCESS_MASK` differs); `pub fn regraded(fact: i64, source: i64) -> i64`;
  `pub fn covers(adjective: i64) -> bool` (active, pending, contested);
  `pub fn is_accepted(adjective: i64) -> bool`, `pub fn tightens(prior: i64, after: i64) -> bool` (sensitivity rank
  up, exportability leaves public, or trust raw up) and `pub fn demoted(adjective: i64, operational: i64, provenance: i64)
  -> Result<i64, RowStateError>` (state to contested through `row_state::validate` from Accepted on `Contest`, the
  error when the table or I-22 refuses; 3.53.0, checked since 3.62.0; the others all 3.53.0); `fn declared_state(adjective: i64) -> Option<RowState>` (3.85.1, crate-private (`pub(crate)`), not part of the public surface: `None` exactly for an undeclared state raw, reading bits 0-5 only; the held write refuses `None`; its Swift twin `FactSourceRegrade.declaredState` is internal);
  `pub fn access_floor_slot() -> FieldSlot` (operational bits 17-36, `access_floor`),
  `pub fn demotion_vocabulary() -> Result<Vocabulary, VocabularyError>` (the basis plus that slot) and
  `pub fn demotion_event(estate_uuid: Uuid, fact_id: &str, hlc: HLC, before: (i64, i64, i64), after: (i64, i64,
  i64), anchor: LatticeAnchor, actor: &str, reason: String) -> StorageResult<audit_log::AuditEvent>` (the demotion
  event admitted by `audit_gate::admit` on `Contest` with the event name `DEMOTION_VERB` and the reason, writing the
  changed slots only; `ConstraintViolation` when the gate refuses or its after bitmaps differ from `after`, naming
  neither the fact nor a value; public so the integration tests can pin its refusals; 3.69.0;
  the Swift twins `FactSourceRegrade.accessFloorSlot`, `demotionVocabulary()` and
  `demotionEvent(...)` are internal); `pub fn stricter(fact: i64, source: i64) -> i64` (3.53.1: the stricter of each access field, the
  access a demoted accepted fact takes; trust the higher raw, uncapped since 3.53.2);
  `pub const GOVERNED_COLUMNS: [&str; 5]` and `pub fn refuse_case_variant_columns(table: &str, values:
  &BTreeMap<String, TypedValue>) -> StorageResult<()>` (3.53.2: a governed column under another letter case refused
  with `ConstraintViolation`; 3.59.0: on tunnels, `pub const TUNNEL_GOVERNED_COLUMNS: [&str; 1]`, `adjectiveBitmap`);
  `pub fn arrived(sent: i64, held: i64) -> i64` (the tighten-only merge, ranks decoded);
  `pub fn sensitivity_rank(adjective: i64) -> usize` (an unknown raw ranks secret);
  `pub fn is_public(adjective: i64) -> bool` (exportability raw 32 exactly);
  `pub fn stored_access_agrees(stored: i64, artifact: i64, source_adjective: Option<i64>, floor: Option<i64>) -> bool`
  (the receiver's check; Swift `KGFact.storedAccessAgrees`; 3.55.0 adds `floor`, the stored row's recorded floor;
  3.57.0: a floor trust of raw 0 excuses nothing);
  `pub fn floor(operational: i64, adjective: i64, source: Option<i64>) -> i64` (3.57.0 adds `source`: the recorded
  floor as access fields, or, when none is recorded, the fields the fact holds stricter than `source`, or its own
  access fields when `source` is `None`); `pub const LAXEST_ACCESS: i64` (3.57.0: `32 << 12`, a field with no floor);
  `pub fn stricter_fields(fact: i64, source: i64) -> i64` (3.57.0: the fields where `fact` is stricter, the rest
  laxest); `pub fn readable_floor(operational: Option<i64>) -> StorageResult<Option<i64>>` (3.57.0: the sender's
  floor, refused as the adjective is); `pub fn floor_held(prior: i64, merged: i64, floored: i64) -> bool` (3.57.0);
  `pub fn floor_recorded_reason(source_id: &str) -> String` (3.57.0); `pub fn without_trust(access: i64) -> i64`
  (3.57.1: the trust field at raw 0, applied to a sender's floor); `pub fn recording_floor(operational: i64,
  access: i64) -> i64` (3.55.0: bit 17 set and bits 18-35 replaced; 3.57.1: bit 36 set); `pub fn without_i22(access: i64) -> i64`
  (3.55.1: secret and public read as private; `floor` and `recording_floor` apply it).
- `pub fn readable_adjective(values: &BTreeMap<String, TypedValue>) -> StorageResult<Option<i64>>` (refuses a
  non-integer value with `TypeMismatch`, and a sensitivity outside `SENSITIVITY_TIERS`, since 3.59.0 a trust outside
  `TRUST_VALUES`, or, since 3.55.1, a secret and public pair (I-22) with `ConstraintViolation`);
  `readable_adjective` refuses tunnels rows too, I-22 included (3.64.0; the 3.59.0 tunnels twin
  `readable_tunnel_adjective` is removed);
  `pub fn undeclared_access(bits: i64) -> Option<&'static str>` and `pub fn unfileable_access(bits: i64) ->
  Option<&'static str>` (3.59.0: the refusal text, naming the field and never the value, for an undeclared value, and
  for that or I-22; `DrawerStore::add_kg_fact`, and since 3.64.0 `add_tunnel` and `stamp_tunnel_adjective_bitmap`,
  refuse with the latter; since 3.70.0 every tunnel writer refuses through the one stamp-and-check, `stamped_tunnel`);
  `pub fn normalized_arrival(table: &str, values: BTreeMap<String, TypedValue>, rows: &dyn RowStore) ->
  StorageResult<(BTreeMap<String, TypedValue>, Option<ArrivalDemotion>)>` (3.53.0: the demotion an accepted arrival
  carries; 3.53.1: a non-text `id` or `sourceDrawerID` is refused with `TypeMismatch`); `pub struct ArrivalDemotion { pub fact_id: String, pub source_id: String, pub sent: i64 }`;
  `pub fn append_arrival_demotion(demotion: &ArrivalDemotion, rows: &dyn RowStore, audit: &dyn AuditLog, estate_uuid:
  Uuid, actor: &str, stamp: &mut dyn FnMut() -> StorageResult<HLC>) -> StorageResult<()>`.
- `pub fn covered_facts(source_id: &str, rows: &dyn RowStore, including_accepted: bool) ->
  StorageResult<Vec<StorageRow>>` (3.53.0: `including_accepted` adds accepted facts, for a tightening).
- `pub fn apply(source_id: &str, prior_source: Option<i64>, rows: &dyn RowStore, audit: &dyn AuditLog, estate_uuid:
  Uuid, actor: &str, merge: fn(i64, i64) -> i64, stamp: &mut dyn FnMut() -> StorageResult<HLC>) -> StorageResult<Outcome>`
  (`merge` is `regraded` or `arrived`, each field then raised to the fact's floor (3.55.0); 3.57.1 adds `landing:
  bool` before `stamp`, true when a drawer lands after its facts, so an unrecorded floor is read from the fact as
  `arrived` files it; `Outcome::summary(&self) -> Option<String>` is the logged line (3.57.1); 3.53.0: `prior_source` is the source's bitmap before the write, `None` when
  unknown, which counts as a tightening; `pub struct Outcome { pub regraded: usize, pub demoted: usize, pub held_up: usize }`, `held_up` since 3.57.0): refuses
  with `StorageError::ConstraintViolation` when the written bitmap breaks a forbidden combination, and with the same error when its state raw is undeclared (3.85.1: `declared_state` returns `None`).
- `pub fn demotion_reason(source_id: &str, prior: Option<i64>, after: i64) -> String` (3.53.0).
- `pub fn backfill_accepted(storage: &dyn Storage, now_ms: i64) -> StorageResult<usize>` (3.53.0): the `mootx01
  upgrade` accepted-fact re-grade; returns how many accepted facts it contested, 0 on a second run. It stamps from
  the estate's audit clock (§ Estate audit stamp) at `now_ms`, as `backfill_lax` and `access_field_repair::backfill`
  do.
- `pub fn backfill_lax(storage: &dyn Storage, now_ms: i64) -> StorageResult<LaxRepair>` (3.55.0; returns
  `LaxRepair` since 3.60.0): the `mootx01 upgrade` lax-fact re-grade; moves each active, pending and contested fact
  with a held source to the stricter of its own access, its floor and its source's, records the floor, and returns
  how many it wrote, 0 on a second run; since 3.57.0 it also re-derives a covered held-source floor recorded whole
  per field (kept whole for a fact with a demotion event) and counts a fact whose floor alone it rewrote; since 3.57.1 only a floor without
  bit 36, once, and a demoted fact with no floor recorded takes its whole access; since 3.60.0 an
  unrecorded or whole floor is read against the source's access at the fact's `filedAt` (`source_access_at`), falling
  back to the source today, and an unrecorded floor that differs from the today reading is recorded; since 3.63.0
  a written fact whose floor read at filing clears a field the today reading would have floored
  carries `trail_cleared_note` on its event reason and is counted. Since 6.4.0 (S-132) a covered fact with no held source (empty `sourceDrawerID`, or one that names no drawer row) whose floor is recorded whole gets bit 36 set and nothing else, as described in LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade.
- `pub struct LaxRepair { pub regraded: usize, pub fell_back: usize, pub trail_cleared: usize, pub
  trail_cleared_fields: usize }` (3.60.0; the last two 3.63.0; `Debug, Clone, Copy, Default, PartialEq, Eq`): facts
  written; how many of those had their floor read against the source today because the source's trail does not give
  its access at their `filedAt` (`source_access_at` returned `None`) or `filedAt` does not read; how many had a floor
  field cleared by the trail, and the fields so cleared, summed. A marker-only write (6.4.0) is counted in `regraded` alone. All 0 on a second run.
- `pub const TRAIL_CLEARED_NOTE_PREFIX: &str = "; floor fields cleared by the source's audit trail at filing: "`,
  `pub fn trail_cleared_fields(today: i64, filing: i64) -> Vec<&'static str>`, `pub fn trail_cleared_note(fields:
  &[&str]) -> String` (3.63.0): the fields (`"sensitivity"`, `"exportability"`, `"trust"`, in that order) that floor
  `today` holds off their laxest value and floor `filing` holds at it; the note is the prefix then the names joined by
  `", "`. Never on the same event as `FLOOR_READ_TODAY_NOTE`. Swift internal `FactSourceRegrade.trailClearedNotePrefix`,
  `trailClearedFields(today:filing:) -> [String]`, `trailClearedNote(_:)`.
- `pub fn source_access_at(trail: &[persistence_kit::AuditEvent], filed_ms: i64, today: i64) -> Option<i64>` (3.60.0;
  `today` since 3.60.1): the access fields (bits 6-23) a drawer whose row holds `today` held at `filed_ms`, from its
  audit events in HLC order. `None` unless the trail replays to the row (each later event starts from the access the
  walk holds, the last leaves `today`'s). Otherwise the access after the last event at or before that HLC physical
  time (ties count as before), or with none that early the first event's after-access when it has no before (a
  capture; `None` when it has one, 3.60.2), mapped by `access_field_repair::declared` (3.64.0: no `i22` argument).
- `pub const SYNTHETIC_AUDIT_ACTORS: [&str; 2] = ["sensitivity-audit", "grant-audit"]` (3.60.3): actors whose events
  `source_access_at` skips together with `pub const SYNTHETIC_AUDIT_VERBS: [&str; 6]` (3.60.4: the grant and
  sensitivity `UnifiedAuditVerb` raws; an event is skipped only when both match). Swift internal
  `FactSourceRegrade.syntheticAuditActors` and `syntheticAuditVerbs`.
- `pub const FLOOR_READ_TODAY_NOTE: &str` (3.60.1): appended to a repair event's reason when its floor was read
  against the source today.
- `pub fn estate_identity(rows: &dyn RowStore) -> StorageResult<(Uuid, String)>`.

Swift twins (internal): `FactSourceRegrade` (`verb`, `demotionVerb`, `inboundActor`, `accessMask`, `sensitivityTiers`,
`triggers`, `tightens`, `regraded`, `stricter` (3.53.1), `governedColumns` and `refuseCaseVariantColumns` (3.53.2), `demoted`, `covers`, `isAccepted`, `coveredFacts(sourceID:rows:includingAccepted:)`,
`eventCount`, `sensitivityRank`, `isPublic`, `arrived`, `normalizedArrival` (returns `ArrivalFiling`),
`appendArrivalDemotion`, `readableAdjective`, `Outcome`, `demotionReason`, `apply(sourceID:priorSource:...)`, `declaredState(_:)` (3.85.1),
`estateIdentity`, and 3.55.0 `recordingFloor(_:access:)`, `writeLax`, 3.55.1 `withoutI22`, 3.57.0
`floor(operational:adjective:source:)`, `laxestAccess`, `stricterFields(_:than:)`, `readableFloor`, `floorHeld`,
`floorRecordedReason`, `Outcome.heldUp`, `LaxFactRegrade.reDerivedFloor` (3.60.0: takes the source's `trail` and
returns `(floor: Int64?, fellBack: Bool)`; 3.63.0 `(floor: Int64?, fellBack: Bool, cleared: [String])`), 3.57.1 `withoutTrust`, `Outcome.summary`, `apply(..., landing:)`,
3.60.0 `sourceAccess(at:trail:)` (3.60.1 `sourceAccess(at:trail:today:)`, `floorReadTodayNote`),
`LaxFactRegrade.filedMillis` (3.60.1: `EpochMillis.from`, reads `.int` too)),
`ReservedStamps`. The seam and the three upgrade backfills stamp from the estate's audit clock (§ Estate audit
stamp); exhausted, it refuses with `StorageError.constraintViolation` carrying
`InboundSyncStorage.clockExhaustedRefusal`.

Swift public (3.53.0): `public enum AcceptedFactRegrade` with `public static let actor = "mootx01-upgrade"` and
`public static func backfill(storage: any Storage, now: Date) async throws -> Int`, the `mootx01 upgrade`
accepted-fact re-grade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade). Rust twin `backfill_accepted`.

Swift public (3.55.0): `public enum LaxFactRegrade` with `public static let actor = "mootx01-upgrade"` and
`public static func backfill(storage: any Storage, now: Date) async throws -> Counts` (returns `Counts` since 3.60.0),
the `mootx01 upgrade` lax-fact re-grade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade). Rust twin `backfill_lax`.
`public struct Counts: Sendable, Equatable { public var regraded, fellBack, trailCleared, trailClearedFields: Int;
init(regraded: Int = 0, fellBack: Int = 0, trailCleared: Int = 0, trailClearedFields: Int = 0) }` (3.60.0;
`trailCleared` and `trailClearedFields` 3.63.0). A marker-only write (6.4.0) counts in `regraded` alone. Rust twin `LaxRepair`.

Swift public (3.59.0): `public enum AccessFieldRepair` with `public static let actor = "mootx01-upgrade"`,
`public static let verb = "repairAccessField"`, `public struct Counts: Sendable, Equatable { public var drawers,
kgFacts, tunnels, forbiddenCombinations, acceptedOutsideFloorDrawers, acceptedOutsideFloorFacts: Int;
public var total: Int { get } }` (3.64.0: `forbiddenCombinations`; 3.66.0: `lineageFingerprints` removed;
6.2.0, S-41: `acceptedOutsideFloorDrawers`, `acceptedOutsideFloorFacts`; `total` counts only the three tables'
access writes, excluding both accepted-outside-floor counts), with
`public init(drawers: Int = 0, kgFacts: Int = 0, tunnels: Int = 0, forbiddenCombinations: Int = 0,
acceptedOutsideFloorDrawers: Int = 0, acceptedOutsideFloorFacts: Int = 0)`;
`public static func declared(_ bits: Int64) -> Int64` (3.64.0: I-22 on every table,
tunnels included; the 3.59.1 `i22` parameter is removed), internal
`static func fileable(_ adjective: Int64, operational: Int64, provenance: Int64) -> Bool` (3.64.0:
`ForbiddenCombinations.check` with the state read from the adjective; 3.85.1: false for an undeclared state raw, the case `declaredState` returns nil for) and
`public static func backfill(storage: any Storage, now: Date) async throws -> Counts`, the `mootx01 upgrade`
access-field repair (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade): every drawer,
kg_fact and tunnel whose sensitivity is off the tiers or whose trust is above 6 is mapped to the next stricter
declared value, and a secret-and-public row is written private, one `repairAccessField` event each; a repaired
drawer's `content_fingerprint` is refreshed in the same update; a written row that fails a forbidden combination is
counted and the count logged. Since 6.2.0 (S-41), every run also counts accepted drawers in
`acceptedOutsideFloorDrawers` / `accepted_outside_floor_drawers` and accepted `kg_facts` in
`acceptedOutsideFloorFacts` / `accepted_outside_floor_facts` whose trust raw is outside 3-5, read on the
post-repair value. Only a declared accepted state counts; an undeclared state is not accepted. These report-only
fields are excluded from `total` / `total()`. The pass rewrites nothing new for them and adds no upgrade step,
so a second run reports the same counts and writes nothing more. Only the counts, no id or content, are logged
(Swift OSLog `LocusKit.AccessFieldRepair`, Rust stderr). Swift `DrawerStore.drawerFromRow` and Rust
`drawer_store_inmemory::drawer_from_row` are internal / `pub(crate)` for it and for the refresh below.

Swift public (3.66.0): `public enum DrawerFingerprintRefresh` with `public static func backfill(storage: any Storage)
async throws -> Int`, the `mootx01 upgrade` fingerprint refresh (LOCUSKIT_SPEC
§ FACT_SOURCE_REGRADE, Upgrade): in one transaction, every drawer whose row decodes and whose stored
`content_fingerprint` is not the one it hashes to now has it rewritten, no audit event; returns the count; a row
that does not decode keeps its fingerprint and the count of such rows is logged. Rust twin
`locus_kit::drawer_fingerprint_refresh`: `pub fn backfill(storage: &dyn Storage) -> StorageResult<usize>`. Rust twin `locus_kit::access_field_repair`: `pub const ACTOR`,
`pub const VERB`, `pub struct Counts { pub drawers, pub kg_facts, pub tunnels, pub forbidden_combinations,
pub accepted_outside_floor_drawers, pub accepted_outside_floor_facts }` (all fields `usize`), with derived
`Default` (all zero) and `total()` (3.64.0: `forbidden_combinations`; 3.66.0: `lineage_fingerprints` removed;
6.2.0, S-41: `accepted_outside_floor_drawers`, `accepted_outside_floor_facts`; `total()` excludes both new
report-only fields), `pub fn declared(bits: i64) -> i64` (3.64.0),
`pub fn fileable(adjective: i64, operational: i64, provenance: i64) -> bool` (3.64.0; 3.85.1: false for an undeclared state raw, the case `declared_state` returns `None` for), `pub fn reason(prior: i64, table: &str) -> String` (3.59.2; Swift
`public static func reason(prior: Int64, table: String) -> String`: the event reason, naming the table and the cause),
`pub fn backfill(storage: &dyn Storage, now_ms: i64) -> StorageResult<Counts>`. Swift internal additions to `FactSourceRegrade` (3.59.0): `trustValues`,
`tunnelGovernedColumns`, `undeclaredAccess`, `unfileableAccess` (`readableTunnelAdjective` removed in 3.64.0: tunnels
use `readableAdjective`).

Drawer decode (3.64.0): `drawerFromRow` / `drawer_from_row` decode an empty stored `lineageID` to the drawer's row key
(`RowKeyDerivation.deterministicRowKey(from:)` / `deterministic_row_key`) instead of a random UUID, and throw
`corruptStoredValue` / `CorruptStoredValue` on `id` for a row with neither an id nor a lineage (LOCUSKIT_SPEC, Unset
lineage on decode).

## Peer-result settlement (3.45.0)

Swift `DrawerStore.markFactExtractionSettled(sourceID: String, expectedContent:
String, recipeID: String, now: Date) async throws -> Int?` with an `Estate`
pass-through of the same name (`now: Date` required on both; `now` stamps the source transaction); Rust
`DrawerStore` trait `mark_fact_extraction_settled(&self, source_id: &str, expected_content: &str,
recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError>`, and on `Estate`
`mark_fact_extraction_settled_at(.., recipe_id, now: i64)` and no clockless form. Sets bit 28 alone under
the guards of `markFactExtractionRejected` (live fact-extraction source, same
content, active recipe, one serializable transaction): nil/None on a changed source
or recipe, 0 when already settled, 1 when written. Nonimplementing Rust custom stores
refuse it by default; the `Arc<dyn DrawerStore>` impl forwards it, the reject mark
and `count_fact_extraction_rejected`.

## Fact-extraction source (3.24.0)

Swift `Drawer.isFactExtractionSource: Bool` (LocusKit
`Drawer+FactExtractionSource.swift`) and Rust `Drawer::is_fact_extraction_source(&self)
-> bool` (`locus_kit::fact_extraction_source`): true when the drawer is not
tombstoned and its state is in the active cluster (raw < 16) or is
`superseded` (raw 16). The store's SQL form of the same rule guards the debt
batch and count, publication (both arms), the rejection mark and the rejected
count in both ports, so a superseded source owes extraction and can be
settled. Decayed, withdrawn, expired and terminal states are not sources.
See [§ FACT_EXTRACTION](LOCUSKIT_SPEC.md).

## Atomic contradiction-proposal filing (8.0.0)

Swift `DrawerStore.fileAtomicConflictProposal(_ request: AtomicConflictProposalRequest, now: Date) async throws -> AtomicConflictProposalOutcome`
and Rust `DrawerStore::atomic_file_conflict_proposal(&self, request: &AtomicConflictProposalRequest, now: i64) -> Result<AtomicConflictProposalOutcome, LocusKitError>`
(also on `Estate`, same arguments) file one selected contradiction proposal. The
filer is the one-element batch of § Batch contradiction-proposal filing (7.4.0),
so every rule below holds per request on both paths. The filer is only the
ARIA-selected filing, so its actor is fixed (see *Clock and actor*). Nonimplementing
Rust custom stores refuse the operation by default.

**Request.** The request is aligned field for field in both ports. Swift
`AtomicConflictProposalRequest` has exactly these ten stored properties, in this
order, and its initialiser takes them in this order:

```swift
public struct AtomicConflictProposalRequest: Sendable {
    public let sourceDrawerID: String
    public let targetDrawerID: String
    public let pairKey: String
    public let tier: UInt8
    public let renewalIdentity: String
    public let label: String
    public let replayIdentity: String
    public let sourceDigest: String
    public let evidenceDigest: String
    public let declineSuppresses: @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool
}
```

Rust `AtomicConflictProposalRequest` has the same ten fields in snake_case:

```rust
pub struct AtomicConflictProposalRequest {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
    pub pair_key: String,
    pub tier: u8,
    pub renewal_identity: String,
    pub label: String,
    pub replay_identity: String,
    pub source_digest: String,
    pub evidence_digest: String,
    pub decline_suppresses: fn(u8, &str, &[(Option<u8>, String)]) -> bool,
}
```

8.0.0 removes the Swift properties `targetDigest`, `evidenceID`, `addedBy`,
`filedAt`, `renewalKey` and `declinePolicy`. There are no aliases. The Rust fields
keep their names; the callback's history element changes from `u8` to `Option<u8>`.

- `sourceDrawerID` / `source_drawer_id`, `targetDrawerID` / `target_drawer_id`: the
  two drawer ids as the caller holds them. The fresh rows are read through the
  shared drawer-id lookup (§ ID binding). A missing drawer, including an empty id
  that finds no row, is `stale`; ids are not separately checked for emptiness.
- `pairKey` / `pair_key`: the hunt's canonical pair (both ids lowercased, sorted,
  joined by `||`). Filing recomputes it from the two ids; a mismatch is `stale`.
- `tier`: the hunt's tier. It is bound into the evidence digest as one byte, and it
  is the first argument to `declineSuppresses`.
- `renewalIdentity` / `renewal_identity`: the finding's identity (the former Swift
  `renewalKey`). It must be non-empty. It is bound into the evidence digest and is
  the recommended display label.
- `label`: the display label before the replay marker. LocusKit appends the marker
  (SPEC § 5, *Replay identity and label*). The recommended value is
  `renewalIdentity`.
- `replayIdentity` / `replay_identity`: the identity of this exact selection. ARIA
  builds `aria-v2:` followed by the lowercase hex SHA-256 of `analysis_ref`, a NUL
  byte and `candidate_id`. LocusKit treats it as opaque text, compared by exact
  UTF-8 bytes, not Unicode canonical equivalence. It must be non-empty.
- `sourceDigest` / `source_digest`, `evidenceDigest` / `evidence_digest`: the
  digests retained at analysis. Filing recomputes both from the fresh rows (SPEC
  § 5, *Digest bytes*); a mismatch in either is `stale`.
- `declineSuppresses` / `decline_suppresses`: the caller's pure policy. It is called
  once for each request that reaches the decline step, with the request tier, the
  request renewal identity and the decline history (below). `true` answers `settled`.

**Digests.** Swift: `static func digests(source: Drawer, target: Drawer, tier: UInt8, renewalIdentity: String) throws -> (sourceDigest: String, evidenceDigest: String)`
on `AtomicConflictProposalRequest`. It throws when a timestamp is outside the
supported domain. Rust: `drawer_store::conflict_proposal_digests(source: &Drawer, target: &Drawer, tier: u8, renewal_identity: &str) -> (String, String)`,
unchanged and infallible. The filer validates timestamps before it calls it.

**Clock and actor.** The created row's actor is the fixed string
`aria-v2-contradiction`; the caller passes no actor. The GeniusLocusKit sweep
files its own proposals under `conflict-projection` through the tunnel capture
seam, so the actor tells the two apart. `now` is the caller's: Swift takes a
`Date` and converts it with PersistenceKit's `ISO8601.epochMilliseconds(from:)`
(rounded to milliseconds, rather than truncated); Rust takes `i64` epoch milliseconds. A created tunnel's
`filedAt` is `now`. A batch shares its `now`. A replay or live answer is not
restamped. When a source-mutation observer is installed and the transaction body
succeeds, its session's finish receives that same `now` (Swift `finish(rows:now:)`,
Rust `finish(rows, now)`) before commit, for both single and batch filing. Stale
or throwing bodies skip finish; a finish error rolls the transaction back.

**Validation.** A non-empty batch validates `now` before opening its transaction;
empty input returns without validating `now`. Each evaluated request first
rejects an empty renewal or replay identity as `invalidContent` / `InvalidContent`.
It then looks up both drawers: a missing row is `stale`. Once both rows are found
and decoded, their event, filed and optional tombstone times are validated before
digest comparisons or replay resolution. Unsupported timestamps are
`invalidContent` / `InvalidContent`, with nothing written. The supported domain is
years 0001 through 9999 (finite dates in Swift). These caller errors are not
`stale`; `stale` means that the hunt must run again.

**Supported endpoint ids.** For the selected filing, the supported case is endpoint
ids that are UUID text in any letter case, or non-UUID text whose identity does not
depend on telling apart canonically equivalent Unicode spellings. A selected
filing that relies on telling a non-UUID endpoint apart from a canonically equivalent
but byte-distinct endpoint in the pair history is a caller error, and it is not
refused at runtime. The request's own endpoints need not be variants of each other:
for example, a selected source `café` with a UUID target, where a foreign history
endpoint `café` in the other byte form sits on that same target. The outcomes differ by
port there: Swift compares canonical strings, so a foreign endpoint can enter the
decline and replay history and answer `existing` or `settled`, or be suppressed by
the decline policy; Rust compares bytes and excludes that foreign history. No parity
between the ports is guaranteed outside the supported case. This scopes the selected
filing only, and adds no Unicode normalisation, API or cross-kit read.

**Filing order.** For each request, in order:

1. Reject empty renewal or replay identities.
2. Read and decode both drawers, then validate their timestamps as above.
3. Freshness checks: a tombstoned drawer, a mismatched canonical pair key or a
   mismatched recomputed digest is `stale`. Rust checks tombstones before the pair
   key and digests; Swift computes digests, compares the pair key and digests,
   then checks tombstones with the endpoint checks.
4. Lifecycle, sensitivity and endpoints: `stale` when either drawer's lifecycle
   state has left cluster A (active, pending, contested, accepted), either
   sensitivity field is unrecognised, or either drawer has no active endpoint room.
5. Exact replay: a `contradicts` tunnel on the pair whose stored label carries this
   request's replay identity (SPEC § 5). Tombstoned: `settled`, no write, whatever
   its lifecycle. Withdrawn or superseded: `settled`. Otherwise `existing`.
6. Live fallback: a non-tombstoned `contradicts` tunnel on the pair in lifecycle
   proposed or active answers `existing`. Tombstoned tunnels are never live.
7. Decline: the decline history is passed to `declineSuppresses`; `true` answers
   `settled`.
8. Otherwise one proposed `contradicts` tunnel is inserted and answers `created`.

**Decline history.** The history is every `contradicts` tunnel on the pair, matched
by the canonical lowercased unordered pair in either direction and any letter
case, whose lifecycle is withdrawn or superseded. Tombstoned rows and raw
lifecycles 4-7 (decoded as withdrawn) are included. Each element is the full
stored label (including any replay trailer), with `tier` from its prefix: `dcp: ` gives `1`, `tier2:` gives `2`,
`tier3:` gives `3`, and any other prefix gives `nil` / `None`. The order is
`filedAt` ascending, then stored id bytes (UTF-8) ascending. The store does not
filter the history by tier or renewal; the policy does.

**Outcomes.** `created(tunnel)` / `Created`; `existing(tunnel)` / `Existing`;
`settled` / `Settled`; or `stale` / `Stale`. Nothing is written on `stale`; the
ARIA surface answers `proposal_stale` and the hunt must run again.

## Batch contradiction-proposal filing (7.4.0)

Swift `DrawerStore.fileAtomicConflictProposals(_ requests:
[AtomicConflictProposalRequest], now: Date) async throws -> AtomicConflictProposalBatchOutcome`
and Rust `DrawerStore::atomic_file_conflict_proposals(&self, requests:
&[AtomicConflictProposalRequest], now: i64) -> Result<AtomicConflictProposalBatchOutcome,
LocusKitError>` file the requests in array order inside one serializable source
transaction. `Estate` forwards both: Swift `Estate.fileAtomicConflictProposals(_:now:)`,
Rust `Estate::atomic_file_conflict_proposals(&self, requests, now)`. The batch
shares one `now`. Each request takes the per-request rules of § Atomic
contradiction-proposal filing (8.0.0), including its request shape, fixed actor,
digest coverage, replay identity and decline history.

```swift
public enum FiledConflictProposalOutcome: Sendable, Equatable {
    case created(Tunnel)
    case existing(Tunnel)
    case settled
}

public enum AtomicConflictProposalBatchOutcome: Sendable, Equatable {
    case filed([FiledConflictProposalOutcome])   // one element per request, in request order
    case stale(index: Int)                       // zero-based index of the first stale request
}
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FiledConflictProposalOutcome {
    Created { tunnel_id: String, lifecycle: String },
    Existing { tunnel_id: String, lifecycle: String },
    Settled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtomicConflictProposalBatchOutcome {
    Filed(Vec<FiledConflictProposalOutcome>), // one element per request, in request order
    Stale { index: usize },                   // zero-based index of the first stale request
}
```

The payloads follow each port's single-filer outcome: Swift `Tunnel`, Rust
`tunnel_id` and `lifecycle`. The Swift `AtomicConflictProposalOutcome` now
conforms to `Equatable` (its payload `Tunnel` already does). The Rust
`AtomicConflictProposalOutcome` is unchanged and already derives
`PartialEq, Eq`.

- **Filed.** A committed batch returns `filed` / `Filed` with one result per
  request in request order: `created` / `Created` (a new proposed `contradicts`
  edge), `existing` / `Existing`, or `settled` / `Settled`.
- **Stale.** The first request that answers stale ends the batch. Later requests
  are not evaluated, the transaction rolls back, and nothing is written. The
  result is `stale(index:)` / `Stale { index }`, not an error. The index is the
  zero-based position in the caller's array. Rust decides stale from the batch's
  own record of the first stale index, never from an error variant.
- **Errors.** Storage, decode and observer errors are not stale. They roll the
  whole batch back and are thrown (Swift) or returned as `Err` (Rust).
- **Empty input.** `filed([])` / `Filed(vec![])` is returned with no transaction
  and no source-mutation observer session. This is the rule of the implementing
  stores. A Rust custom store that does not implement the batch refuses even
  empty input, as below.
- **Duplicates.** The batch equals filing each request in turn inside one
  transaction. A request on a pair that an earlier request in the same batch
  just filed reads that insert and answers `existing` with that earlier
  request's tunnel. Exactly one tunnel is written for the pair. A stale
  duplicate is stale, and the batch rolls back.
- **Single filer.** Swift `fileAtomicConflictProposal(_:now:)` and Rust
  `atomic_file_conflict_proposal` are the one-element batch in both ports. Each
  calls the batch with one request and maps the one result (created, existing,
  settled, or stale) to its single outcome. Rust's single method is a provided
  trait method over the batch, so no implementation forwards it. There is no
  second filing path.
- **Refusal default (Rust).** The `DrawerStore` trait default
  `atomic_file_conflict_proposals` returns `Err(LocusKitError::DatabaseUnavailable)`
  for a store that does not implement it, including for empty input.
  `DrawerStoreCore` implements it. `InMemoryDrawerStore`, `SqliteDrawerStore`,
  `PostgresDrawerStore` and the `Arc<dyn DrawerStore>` impl forward it. A custom
  store that implements neither the batch nor the single method fails closed on
  both, because the single method reaches the batch.
- **Telemetry.** A committed batch emits `locuskit.tunnel.add_count` once per
  `created`, after commit, in both ports. Nothing is emitted on stale or on an
  error. See § Telemetry.

## Audited tunnel insert and unretire (7.5.0)

Swift `DrawerStore.addTunnelAudited(_ tunnel: Tunnel, changedBy: String, now: Date) async throws -> Tunnel` and `DrawerStore.unretireTunnelAudited(id: String, changedBy: String, now: Date) async throws -> Tunnel`. `Estate` forwards both as public methods with the same signatures. Swift `Estate.addTunnel` stays internal, so the audited insert is the public Estate insert.

Rust `DrawerStore` trait methods `add_tunnel_audited(&self, tunnel: &Tunnel, changed_by: &str, now: i64) -> Result<Tunnel, LocusKitError>` and `unretire_tunnel_audited(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<Tunnel, LocusKitError>`. `Estate::add_tunnel_audited` and `Estate::unretire_tunnel_audited` take the same arguments. `InMemoryDrawerStore`, `SqliteDrawerStore`, `PostgresDrawerStore` and the `Arc<dyn DrawerStore>` impl each forward explicitly to the shared core. A custom store that does not implement them fails closed with `DatabaseUnavailable`, as the batch filer does.

- **One transaction.** Each call runs one serializable source transaction: the authoritative read, the checks, the endpoint sensitivity stamp (insert), the row write and a transaction-local audit append. A row failure leaves no event. An audit failure rolls the row back. An observer finish failure rolls back both. Telemetry follows commit.
- **Clock.** The call reads no clock. `now` is the caller's. The HLC ticks once per call, after the non-empty checks and before the transaction. A call that fails a non-empty check takes no tick. A call the transaction refuses or answers as a no-op keeps its tick. The stamp is taken outside the transaction body, so a transaction retry reuses it. Both ports order calls this way.
- **Identity.** Ids are matched on the complete stored text. A UUID matches its stored spelling in any letter case; any other id matches byte for byte. A stored id with a NUL and more text after it is a distinct id. The duplicate check and the unretire lookup both use this rule. They read through the shared identity query of § ID binding, which is internal: no symbol is added here.
- **Insert.** An existing id is `invalidContent` / `InvalidContent`, by the identity rule above. The id, `changedBy`, `sourceWing`, `sourceRoom`, `targetWing`, `targetRoom`, `label` and `addedBy` must be non-empty. Only the declared slots are accepted: a nonzero reserved or undeclared bit is refused, never dropped. An undeclared sensitivity or trust raw in `adjectiveBitmap` is refused first, by the shared access check (`unfileableAccess` / `unfileable_access`), with `"adjectiveBitmap: the sensitivity field (bits 6-11) is not one of the four tiers"` or `"adjectiveBitmap: the trust field (bits 18-23) is not one of the declared trust values"`. The capture is then admitted through the gate, so an illegal raw inside a declared field is refused as `"Tunnel capture rejected by gate: <reason>"`; then the event's after bitmaps must equal the stamped triple exactly, and a bit no declared field owns is refused as `"Tunnel bitmap contains undeclared fields"`. All three are `invalidContent` / `InvalidContent`. The event is a capture with no before bitmaps, the stored triple after the endpoint stamp, a null lattice anchor and `changedBy` as actor. The return value is the stored tunnel.
- **Unretire.** A missing or tombstoned tunnel is `tunnelNotFound` / `TunnelNotFound`. If more than one live row holds the id under different UUID letter cases, which a legacy estate populated with case-variant ids can carry, the call refuses `invalidContent` / `InvalidContent`, `"Tunnel id <id> matches <n> live rows"` with the id the caller passed and the number of live rows, before any write, event or no-op check, and every such row is left byte-identical. A tunnel whose retirement bit is already clear is returned unchanged, with no write and no event. Otherwise the event is a mutate: before bitmaps are the complete stored triple read in the transaction, and after bitmaps differ only in retirement bit 13. No tier restamp and no metric.
- **Vocabulary.** The tunnel audit vocabulary is private and frozen. Operational bits 0-2 are direction, 3-5 lifecycle, 6-8 origin class, 9-11 strength, and 12-15 are individual flags (has-inverse, retired, endorsed, contested). Provenance bit 0 is dreamed. The adjective basis comes from the gate.
- **Telemetry.** `addTunnelAudited` / `add_tunnel_audited` emits `locuskit.tunnel.add_count` once, after commit, with the stored `filedAt`. `unretireTunnelAudited` emits nothing.
- **Scope.** The raw `addTunnel` / `add_tunnel` and `unretireTunnel` / `unretire_tunnel`, `respondToTunnel`, `stampTunnelReview`, and `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` keep their behaviour and signatures. None of them is converted in 7.5.0.

## Estate audit stamp

One stamp from the estate's drawer-store HLC generator, for an estate audit-log append made by any caller,
LocusKit's own writers included (such as a sensitivity or grant audit entry). I-28 requires one generator per estate audit log
(SUBSTRATETYPES_SPEC I-28; S-167 item 1); S-167 item 3 names any other generator feeding it a defect its owner fixes
(S-637): such a caller stamps its entry with this and never builds a second generator or stamps `HLC(now, 0, 0)`.
The generator is the estate's audit clock, one per estate in the process, keyed by the raw manifest `estate_uuid`
text; LocusKit's inbound sync seam, upgrade backfills and room re-bin event (`Estate.rebinRoom`, Rust `rebin_room`) stamp from it too.

### Swift: `DrawerStore` (actor, `Sources/LocusKit/DrawerStore+AuditStamp.swift`)

`public func drawAuditStamp(nowMillis: Int64) throws -> HLC`. Throws `hlcCounterExhausted` when the generator is
exhausted.

### Rust: `DrawerStore` trait (`rust/src/drawer_store.rs`)

`fn draw_audit_stamp(&self, now_millis: i64) -> Result<HLC, LocusKitError>`. The trait default refuses with
`DatabaseUnavailable`. `DrawerStoreCore` draws the stamp; `InMemoryDrawerStore`, `SqliteDrawerStore`,
`PostgresDrawerStore` and `impl DrawerStore for Arc<dyn DrawerStore>` forward to the store they wrap. LocusKit's
stores return `Err` only when the generator lock is poisoned or the generator is exhausted (`HlcCounterExhausted`).

- **One generator.** The stamp comes from the generator the store's own write paths stamp their audit events from,
  and carries that generator's node id.
- **A send.** Each draw advances the generator. Two draws with the same `now` are distinct and strictly ordered;
  draws interleaved with the store's own write stamps are strictly ordered both ways.
- **Bound.** The counter does not wrap: a send with no newer now carries past the counter's maximum into the
  physical part (SubstrateTypes HLC, R-295), so the orderings hold over every stamp the generator makes. Only at the
  top of the range (`Int64.max`, `Int32.max`) does the draw refuse with `hlcCounterExhausted` /
  `HlcCounterExhausted`, drawing nothing.
- **Through `Estate` (Swift).** `public func drawAuditStamp(nowMillis: Int64) async throws -> HLC` on the `Estate`
  actor (`Sources/LocusKit/Estate+AuditStamp.swift`) awaits the estate's `DrawerStore.drawAuditStamp(nowMillis:)` in
  one line, for a caller that holds only the `Estate`. It throws what the store's draw throws
  (`hlcCounterExhausted`); it holds no generator of its own. Rust adds no `Estate` method: Rust callers draw through the estate's store with
  `DrawerStore::draw_audit_stamp`.
- **Monotonic.** A draw with an earlier `now` than a previous stamp still sorts after it.
- **Tests.** Swift `Tests/LocusKitTests/DrawerStoreAuditStampTests.swift` (unit),
  `Tests/Integration/LocusKitIntegrationTests/DrawerStoreAuditStampIntegrationTests.swift` and
  `Tests/Integration/LocusKitIntegrationTests/EstateAuditStampIntegrationTests.swift` (integration); Rust
  `rust/src/draw_audit_stamp_tests.rs` (unit: the draw), `rust/tests/draw_audit_stamp_tests.rs` (unit: the trait
  default and the `Arc<dyn DrawerStore>` forwarder) and `rust/tests/integration/draw_audit_stamp_integration_tests.rs`
  (integration).

## Atomic extracted-fact publication (3.12.0)

Swift `DrawerStore.publishExtractedFacts(sourceID: String, expectedContent:
String, recipeID: String, facts: [KGFact], now: Date) async throws -> Int?`
atomically files a completed generation. Rust's `DrawerStore` trait and
`Estate` expose `publish_extracted_facts(&self, source_id: &str,
expected_content: &str, recipe_id: &str, facts: &[KGFact], now: i64)
-> Result<Option<usize>, LocusKitError>`; supplied time is milliseconds.
Nil/None means stale source or recipe; zero may be valid empty completion or
idempotent replay. Invalid/mismatched fact fields and storage/audit failure
throw/return an error with no partial publication. Nonimplementing Rust custom
stores refuse this operation by default rather than silently using nonatomic
inserts. See [publication rules](LOCUSKIT_SPEC.md#atomic-generation-publication-380-no-schema-change).

This document describes the public API surface of LocusKit in both ports,
in two tiers within § 2. Tier 1 is the CONSUMED CONTRACT, the types
GeniusLocusKit, NeuronKit, and aria-mcp actually import (the Estate actor,
the four nouns, the verb frames, the recall stream, the filter algebra, the
bitmap value enums, the manifest, and the error surfaces), documented with
bilingual signatures. Tier 2 (§ 2's closing subsection) is the BROADER
SURFACE: the internal stores, validators, fingerprint machinery, and bitmap
helpers that are public for testing and intra-kit use, consumed by the kit's
own pipeline and tests rather than another package; a table of contents
(name + role + source file). The companion SPEC carries the behavioral
contracts (invariants I-1…I-13, conformance C-1…C-8).

## § 1: Package layout

**Swift:** `packages/kits/LocusKit/`

- `Package.swift`: platforms macOS 27 and iOS 27. Products: the `LocusKit`
  library and the `LocusKitEstateFixture` test-support library (a real
  on-disk estate for test targets in packages above LocusKit; shipped in no
  binary). Targets: `LocusKit`, `LocusKitEstateFixture`, the
  `EstateFixtureEmit` executable (regenerates the Rust fixture under
  `rust/tests/fixtures`), and the unit test targets `LocusKitTests` and
  `LocusKitEstateFixtureTests`, and two declared only when `scripts/moot-test`
  sets `GROUP`: `LocusKitIntegrationTests` (`GROUP=integration`) and
  `LocusKitValidationTests` (`GROUP=validation`).
- `LocusKit` target dependencies: MootProductIdentity, SubstrateLib,
  SubstrateTypes, SubstrateKernel, SubstrateML, EngramLib, PersistenceKit,
  IntellectusLib, LatticeLib. `LocusKitTests` depends on LocusKit,
  PersistenceKitSQLite, PersistenceKitInMemory, PersistenceKitPostgreSQL
  (test-only) and IntellectusLib.
- `Sources/LocusKit/`: 76 files: one per noun, per bitmap-axis family,
  per store, plus the `Estate` actor and its verb / audit extensions.
- `Sources/LocusKitEstateFixture/`, `Sources/EstateFixtureEmit/`
- `Tests/LocusKitTests/`, `Tests/LocusKitEstateFixtureTests/`,
  `Tests/Integration/LocusKitIntegrationTests/`,
  `Tests/Validation/LocusKitValidationTests/`
- `Tests/Conformance/`: the shared vectors both ports read (§ 5).

**Rust:** `packages/kits/LocusKit/rust/`

- `Cargo.toml`: crate `locus-kit` (library `locus_kit`), a member of the
  repository-root Cargo workspace. Dependencies: persistence-kit,
  substrate-lib, substrate-types, substrate-kernel, substrate-ml, engram-lib,
  intellectus-lib, lattice-lib, uuid, ed25519-dalek, rand_core, base64,
  unicode-normalization, unicode-segmentation, serde, serde_json (workspace).
  Dev-dependencies: persistence-kit with `test-support`; rusqlite with the
  `sqlcipher`, `limits` and `modern_sqlite` features (persistence-kit's set),
  and the `sqlcipher` path crate (packages/libs/SQLCipher/rust). Test builds
  link the vendored SQLCipher 4.16.0 on SQLite 3.53.1. Feature `test-seams`
  exposes the test-only fault-injection seams.
- `src/`: mostly one module per Swift file with the name in snake case
  (`drawer.rs`, `estate.rs`, `estate_verbs.rs`, `filter.rs`, …), plus
  in-crate test modules (`*_tests.rs`). Where the names differ:
  `LocusKit.swift` ↔ `lib.rs`, `LocusKitError.swift` ↔ `error.rs`,
  `LocusKitSchema.swift` ↔ `schema.rs`, `LocusKitTelemetry.swift` ↔
  `telemetry.rs`, `LocusKitVocabulary.swift` ↔ `vocabulary.rs`,
  `DrawerSourceMutation.swift` ↔ `source_mutation.rs`,
  `InboundSyncStorage.swift` + `InboundDeviceLocalBits.swift` ↔
  `inbound_sync.rs`, `InventorySnapshotInterpreter.swift` ↔
  `inventory_snapshot_decode.rs`, `FactCanonicalValueStore+Deletion.swift` ↔
  `fact_canonical_deletion.rs`, `LearnedReferenceOperational.swift` ↔
  `learned_reference.rs`. `DrawerStore+SensitivityRepair.swift` is a
  `DrawerStore` extension; its `updateTunnelAdjBitmap(id:adjBitmap:)` is the
  Rust trait method `stamp_tunnel_adjective_bitmap`. Paired:
  `EstateIdentityKeyStore.swift` + `InMemoryEstateIdentityKeyStore.swift` ↔
  `estate_identity_key_store.rs` (the protocol
  and the in-memory store; the Keychain store, `KeychainEstateIdentityKeyStore.swift`, is Swift only, and
  `FileEstateIdentityKeyStore` is Rust only). Swift only:
  `SourceAttributionProof.swift` (`KGSourceAttributionProof`; the Rust
  fact query decodes the same shape in `fact_query.rs`). Rust only:
  `canonical_payload_json.rs`.
- The Rust `DrawerStore` is a trait (`drawer_store.rs`) with three backends
  over one shared core, `DrawerStoreCore` (`drawer_store_inmemory/drawer_store_core.rs`):
  `InMemoryDrawerStore` (`drawer_store_inmemory/in_memory_drawer_store.rs`), `SqliteDrawerStore`
  (`drawer_store_sqlite.rs`) and `PostgresDrawerStore`
  (`drawer_store_postgres.rs`).
- `tests/`: three test programs (`autotests = false`): `tests/main.rs` (unit),
  `tests/integration/main.rs` and `tests/validation/main.rs`, each declaring
  its test files as modules.

Naming differs by port convention (Swift `addDrawer` / `bitmapAuditTrail`;
Rust `add_drawer` / `bitmap_audit_trail`). The two ports also differ in
*shape*: Swift is `actor`/`async`, the Rust version is synchronous and takes
`now: i64` explicitly; Rust has no clockless form beside any `_at` form (no clockless `Estate` `mutate`,
`reanchor`, `set_span_indexed`, `mark_fact_extraction_rejected`, `mark_fact_extraction_settled` or
`insert_recall_traces`, and no clockless `DrawerStore` `set_span_indexed` or `set_facts_extracted`). The value-level results agree (SPEC, Out of scope:
the cross-version shape contract; SPEC I-11).

### GLK shared-content composition (1.1 target)

LocusKit's public API remains independent of CorpusKit. When composed by GLK,
the existing `Drawer` surface is the canonical content-source surface:

- `Drawer.id` is the identity used by CorpusKit indexes and returned by Corpus
  recall; GLK does not mint a chunk or passage identity for it.
- `Drawer.content` is read through a GLK-owned `CorpusContentSource` adapter.
  CorpusKit receives content for indexing but does not own or copy the Drawer.
- capture, supersession, withdrawal, and expunge are converted by GLK into
  revision/digest/cursor-bearing source changes. Attached Corpus queue payloads
  carry those references, not verbatim Drawer text.
- LocusKit exposes no CorpusKit type and writes no CorpusKit table. CorpusKit
  likewise imports no LocusKit type; GLK owns the adapter and lifecycle.

`Drawer.chunkIndex` is source/provenance metadata already present on a canonical
Drawer. It is not a CorpusKit RAG passage, does not authorize a second content
row, and is not used as GLK recall identity.

> **Two-tier surface.** LocusKit declares 74 public types in the Swift version,
> of which 33 are referenced by another package (GeniusLocusKit, NeuronKit,
> aria-mcp). Several of those measured hits are
> common-word coincidences from unrelated local types in the consumer
> (`State`, `Channel`, `Sensitivity`, `Vector`, `Element`, `AsyncIterator`)
>: the genuinely consumed contract is the ~24 types in Tier 1 below. § 2
> Tier 1 documents that contract in full. The Tier 2 subsection at the end of
> § 2 is a table of contents for the rest: public for testing and intra-kit
> use, consumed by the kit's own pipeline and tests rather than another
> package.

## § 2: Public types

### Tier 1: consumed contract

#### `Estate`

The top-level handle to one estate (SPEC, What this package is; SPEC I-1). An actor in Swift; a
synchronous struct in Rust (SPEC, Out of scope: the cross-version shape contract).

```swift
public actor Estate {
    public static let expectedBitmapLayoutVersion: String   // "v0.35"

    public static func open(storage: any Storage, owner: OwnerCredentials,
                            identityKeyStore: (any EstateIdentityKeyStore)? = nil,
                            federate: Bool = false, frozen: Bool = false,
                            fingerprintStorage: (any Storage)? = nil,
                            now: Date) async throws -> Estate
    // federate is the caller's declaration, off by default: false skips the
    // Ed25519 identity step entirely (no keypair, no key-store contact, no
    // manifest public key) and grant issuance throws for that instance;
    // true adopts a stored key or mints one on a first open (the private key is
    // stored before the manifest public key), and on later opens loads and checks
    // the stored key against the manifest; a stored key that does not match is
    // never overwritten or re-minted. Nothing is
    // read from the process environment; the host decides from the estate
    // catalog record (a registered estate federates, a transient or branch
    // estate does not). Per-open declaration, never a persistent estate
    // property. Rust twin: Estate::open is a non-federating open;
    // Estate::open_with_federation(store, owner, identity_posture) takes an
    // IdentityPosture (Rust only; see "Identity key custody" below). The
    // identityKeyStore default is the Keychain store for a durable backend and
    // an in-memory store for an in-memory backend.
    // `now` is passed to DrawerStore.init: a non-frozen open stamps the manifest
    // created_at / last_modified from it on fresh storage (an existing estate keeps its
    // dates), and every open seeds the estate clock from it. Rust Estate::open takes no
    // `now`: its caller passes `now` to the store constructor.
    public static func create(storage: any Storage, owner: OwnerCredentials,
                              manifest initialValues: ManifestValues? = nil,
                              now: Date) async throws -> Estate
    // create passes `now` to DrawerStore.init, as open does (it stamps the manifest on fresh
    // storage). Rust Estate::create takes no `now`: its caller passes `now` to the store
    // constructor.
    public func close() async throws

    public var manifest: ManifestValues { get async throws }
    public var estateUUID: UUID { get }

    // Estate metadata — consumer key-value surface over the manifest table
    // (Estate+Metadata.swift). The substrate-owned, durable, lowest-level KV primitive
    // upper layers (e.g. NeuronKit daemons) persist their own state through,
    // rather than reaching around the substrate to a host-owned store. Consumers
    // MUST namespace keys (e.g. "neuronkit.dreaming.policy") to avoid collision
    // with the typed v1 ManifestKey set. Values survive restarts.
    public func meta(key: String) async throws -> String?
    public func setMeta(key: String, value: String) async throws
    // User-owned preferences are not manifest rows: GeniusLocusKit keeps them in
    // its estate preferences table (GENIUSLOCUSKIT_SPEC § Estate preferences table).

    // Verbs (public extension Estate, Estate+*.swift):
    // Preserves priorID and lineage intent through captureDrawerCovered ->
    // DrawerStore.captureDrawer; source commit precedes containerFP.orIn (§11.5).
    // S-282: `now` is required (no default, no overload with the old signature). It
    // stamps filedAt, the default eventTime (an explicit one is kept), subjectAt when a
    // subject is set, on-demand wing/room nodes, the audit tick seed, coverage, the
    // capture metrics and event, and the observer's observe/finish. SPEC § B-1 "Capture clock".
    // The audit HLC is seeded from `now` but never rewinds: its physical time may be later.
    public func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer
    // captureBatch: validates every frame before any write, then writes every
    // drawer in ONE transaction, in input order (DrawerStore.insertPreparedCaptureBatch).
    // Per drawer: a gated capture, or successor capture + one supersedes tunnel
    // per flip in the same transaction (SPEC B-2). A named priorID supersedes the
    // active, contested or accepted prior and every active or contested sibling;
    // a pending lineage sibling (new drawer and named prior excluded) refuses
    // before any write. A pending named prior is refused by the state gate with
    // its text (R-231 item 1); the whole transaction rolls back with nothing written.
    // Accepted siblings stay. Otherwise select one live predecessor, state < 3 (active,
    // pending or contested), by filedAt DESC, id DESC, on every backend and in
    // both ports (pending refuses with nothing written; accepted is skipped).
    // Either read sees earlier drawers of the batch.
    // One failing source write rolls the whole source transaction back,
    // earlier drawers included. Prepared inputs retain priorID and lineage intent.
    // Post-insert coverage (containerFP.orIn) runs for every drawer after the
    // commit; a coverage failure can throw after source writes have committed.
    // The Merkle rollup is deferred to moot_reindex. Returns drawers in input
    // order. Callers invoke moot_reindex / moot_dream afterwards to light
    // BM25/vector lanes. Rust twin: Estate::capture_batch over
    // DrawerStore::insert_capture_batch_with_metadata.
    // S-282: `now` is required. The one batch `now` stamps the on-demand nodes, coverage,
    // capture events and the observer for every row; captureDate sets row clocks,
    // audit seeds and gate-count timestamps. Batches emit no drawer capture metrics.
    public func captureBatch(_ frames: [CaptureFrame], now: Date) async throws -> [Drawer]
    // Tunnel capture: stamps filedAt and the metric/event with `now`; writes no genesis audit.
    // Returns the tunnel as stored. Rust twin: Estate::capture_tunnel(frame, now: i64).
    public func capture(_ frame: TunnelCaptureFrame, now: Date) async throws -> Tunnel
    // Public helper for an already materialized drawer; delegates to internal
    // captureDrawerCovered without named-predecessor metadata. Source commit
    // precedes coverage, and a coverage failure does not roll the source back.
    public func addDrawerCovered(_ drawer: Drawer, now: Date) async throws
    public func recall(_ frame: RecallFrame, now: Date) async -> RecallStream
    // Frame-aware by-id load (Estate+GetDrawers.swift): O(candidates) by-id load that applies
    // the frame's filter chain via BitmapEvaluator (the exact recall pipeline), so
    // `admissible` is precisely the frame-filtered subset of `ids`. `loadedIDs`
    // reports every id whose row physically loaded (regardless of the frame filter)
    // so callers gate a drop on load success: an id that loaded but is absent from
    // `admissible` failed the frame filter (drop); an id absent from `loadedIDs`
    // did not load (degrade, never drop). Used by GLK RecallDirector to honor the
    // recall frame's state filter on the corpus/vector hydration join. A content
    // predicate loads `.full`; at `.bitmapOnly` the admitted rows come back with
    // `content == ""`, cleared after evaluation (SPEC B-6, B-12).
    public func getDrawers(ids: [String], matchingFrame frame: RecallFrame,
                           hydrationLevel: HydrationLevel) async throws -> FrameFilteredDrawers
    public func withdraw(rowID: RowID, reason: String? = nil, now: Date) async throws
    public func mutate(rowID: RowID, kind: MutationKind, payload: String? = nil, now: Date) async throws
    // expunge seals the audit atomically inside the call (direct-caller contract);
    // expungeReturningUnsealedEvent defers the seal — the GLK orchestration path (§B-2a)
    // seals via sealExpungeAudit/sealExpungeOrphanAudit after the cross-kit vector delete,
    // preventing a false-success audit on step-2 failure. (Rust keeps one
    // Estate::expunge(..., seal_audit: bool) covering both paths.)
    //
    // Both wrappers return the full ExpungeOutcome, deliberately NOT
    // @discardableResult. Invariant (SPEC B-8b): an expunge that refused a sibling is not
    // a success, and a layer that summarises it as one is the defect. On the sealing path
    // auditEvent is nil (already sealed); on the deferred path it is non-nil whenever the
    // target was tombstoned, and nil only when the target was skipped (above the unlock, or
    // not public under exportableOnly: scrubbedIDs empty, a skip count 1; SPEC B-8c). The
    // Merkle rollup is skipped when nothing was scrubbed.
    public func expunge(rowID: RowID, reason: String, confirmation: Bool, sensitivityCeiling: AdjectiveSensitivity = .secret, exportableOnly: Bool = false, now: Date) async throws -> DrawerStore.ExpungeOutcome
    public func expungeReturningUnsealedEvent(rowID: RowID, reason: String, confirmation: Bool, sensitivityCeiling: AdjectiveSensitivity = .secret, exportableOnly: Bool = false, now: Date) async throws -> DrawerStore.ExpungeOutcome
    // Rust (3.76.0): Estate::expunge(row_id, reason, confirmation, now, seal_audit,
    //       sensitivity_ceiling, exportable_only) -> Result<ExpungeOutcome, LocusKitError>;
    //       DrawerStore::expunge_gated(drawer_id, changed_by, reason, now, seal_audit,
    //       sensitivity_ceiling, exportable_only). Swift DrawerStore.expungeGated takes
    //       exportableOnly: Bool = false after sensitivityCeiling.
    // The storage-layer verb behind expunge is DrawerStore.expungeGated (public; Rust trait
    // DrawerStore::expunge_gated). It returns ExpungeOutcome rather than a bare event: the
    // lineage walk preserves id- (not a UUID), S-3- (ever accepted) and gate-refused (corrupt row) siblings
    // byte-identical — no content/state/audit/erasure-ledger writes — and reports them so the caller can detect
    // a partial tombstone (SPEC B-8b). Records above the caller's unlock (sensitivityCeiling, read up, checked
    // inside the transaction for the target and every sibling) are skipped the same way and counted, never
    // named (SPEC B-8c; SPEC 3.79.0, this interface 3.75.0); under exportableOnly a record that is not public is
    // skipped and counted the same way (SPEC 3.80.0, this interface 3.76.0). The lineage is read inside the expunge's transaction (3.70.0).
    public struct DrawerStore.ExpungeOutcome: Sendable {          // Rust: locus_kit::drawer_store::ExpungeOutcome
        public let auditEvent: AuditEvent?                        // Rust: event: Option<AuditEvent>; nil/None when the
                                                                  // target was skipped above the unlock
        public let refusedSiblingIDs: [String]                    // Rust: refused_sibling_ids: Vec<String>, walk order
        public let scrubbedIDs: [String]                          // 3.70.0. Rust: scrubbed_ids: Vec<String>; the target,
                                                                  // then each scrubbed sibling, walk order: the set a
                                                                  // caller fans its cross-kit deletes out over; empty
                                                                  // when the target was skipped
        public let skippedAboveUnlock: Int                        // 3.75.0. Rust: skipped_above_unlock: usize; records
                                                                  // above the caller's unlock, never named
        public let skippedNotExportable: Int                      // 3.76.0. Rust: skipped_not_exportable: usize; records
                                                                  // not public under exportableOnly, never named
    }
    public func sealExpungeAudit(_ event: AuditEvent) async throws
    public func sealExpungeOrphanAudit(rowID: RowID, successEvent: AuditEvent, now: Date) async throws
    // sealExpungeOrphanAuditSynthetic: sweep path — constructs orphan event from current drawer
    // (DrawerStore.sealExpungeOrphanForSweep; since 3.70.0 its one read and its append share one
    // serializable transaction in Swift, as in Rust seal_expunge_orphan_for_sweep)
    // state (beforeBitmaps: nil). Used by GLK runExpungeIntegritySweep (§B-2b) when the
    // original gate event was lost in a crash window.
    func sealExpungeOrphanAuditSynthetic(rowID: RowID, now: Int64) async throws
    // tombstonedRowsWithoutExpungeAudit: sweep path — returns tombstoned drawers with no
    // "tombstone" or "expungeOrphan" audit event (crash-window set for the GLK sweep).
    // NOTE: DrawerStore.tombstonedRowsWithoutExpungeAudit is `public func` (called by GLK);
    // Estate.tombstonedRowsWithoutExpungeAudit is `internal func` (wraps the store, GLK-only).
    func tombstonedRowsWithoutExpungeAudit() async throws -> [Drawer]   // Estate: internal; DrawerStore: public
    public func reanchor(rowID: RowID, toRoom: RoomID? = nil, toWing: String? = nil, toLattice: LatticeAnchor? = nil, now: Date) async throws
    public func learn(_ frame: LearnFrame, now: Date) async throws -> LearnedReference

    // History (extension Estate, EstateAudit.swift):
    // Returns the sealed AuditEvent log for one row (HLC order, genesis-forward).
    // The wall-clock range form auditTrail(since:until:) was dropped — HLC is the
    // ordering axis (§11 clock decision; wall-clock is not a fold axis).
    func auditTrail(rowID: RowID) async throws -> [AuditEvent]   // internal
    // Reconstructs bitmaps at a past HLC via AuditLogFold.projectStateAt (SPEC B-9).
    // Parameter label is asOf: (not at:), type is HLC (not Date).
    func bitmapState(rowID: RowID, asOf: HLC) async throws -> BitmapState   // internal

    // Association graph (extension Estate, Estate+Tunnels.swift); ordered by filedAt,
    // then tunnel id, in both ports (LOCUSKIT_SPEC § ID binding, tunnel read order):
    public func tunnelsFromWing(_ wing: String, includingRestricted: Bool = false) async throws -> [Tunnel]
    public func activeTunnelsFrom(drawerId: String) async throws -> [Tunnel]
    // 3.28.0: every source in drawerIds in one read (one query per 128 terms, counted
    // after each id is expanded to its spellings), grouped under the first caller spelling
    // of each source identity, each group in filedAt order; sources without active tunnels are
    // absent. Endpoints keep their stored spelling. The unionBest graph lane reads its
    // anchors through this.
    public func activeTunnelsFrom(drawerIds: [String]) async throws -> [String: [Tunnel]]
    public func activeTunnelsTo(drawerId: String) async throws -> [Tunnel]
    // 3.41.0: active tunnels of any kind in `kinds` with a drawer endpoint in
    // drawerIds on the side `direction` names (.outgoing = source, .incoming =
    // target, .both = either), one batched read (128 terms per query after spelling expansion; .both is one
    // query per endpoint column). Tombstone, lifecycle and retirement filtered in
    // SQL. Each tunnel once, ordered filedAt ascending then id ascending. Ids
    // compare case-insensitively: each is asked in both UUID spellings, and the
    // tunnels keep their stored endpoint spelling. Empty kinds or drawerIds
    // reads nothing. SPEC B-12a.
    public func activeTunnels(kinds: Set<TunnelKind>, touching drawerIds: [String],
                              direction: TunnelReadDirection) async throws -> [Tunnel]

    // Dreaming substrate reads (extension Estate, Estate+DreamingReads.swift):
    // recalledAt and both bounds are written as millisecond text (SPEC I-7).
    public func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem]
    // The row with `id`; nil for an unknown, empty or malformed id. A storage error propagates.
    public func getRecallTrace(id: String) async throws -> RecallTraceItem?
    public func upsertRecallRatings(_ ratings: [RecallRating]) async throws          // one insert-or-replace per row keyed on recall_ratings.drawer_id
    public func recallRatings(ids: [String]) async throws -> [String: RecallRating]  // ids without a row are absent; empty
                                                                                     // when the ledger has no GLKRecallRatings;
                                                                                     // otherwise reads the declaration the store
                                                                                     // open attached (7.1.0)
    public func allTunnels() async throws -> [Tunnel]

    // Dataset handle verbs (public extension Estate, DatasetHandle.swift — MX-TAB-4 / MX-TAB-5):
    // captureDatasetHandle is the ONLY authorised creation path for contentKind == .dataset
    // drawers. The FDC classifier (moot_n_fdc / runReclassifyFDC) is barred from emitting this
    // content kind; dataset handles are skipped during every reclassification sweep (SPEC B-13).
    // Sensitivity floor (v1): rows in the backing dataset table are expected at or below the
    // handle's sensitivity tier — operator convention, no per-row enforcement yet (SPEC B-14).
    func captureDatasetHandle(datasetId: UUID, columns: [DatasetColumnSummary], rowCount: Int,
                              sourceDescription: String, wing: String? = nil, room: String,
                              addedBy: String, sensitivity: AdjectiveSensitivity = .normal,
                              latticeAnchor: LatticeAnchor, now: Date) async throws -> Drawer
    // Return all .dataset-kind drawers referencing datasetId, ordered by filedAt ascending.
    // Full-corpus scan in v1 (O(datasets), not O(drawers)); targeted index deferred.
    func findDatasetHandles(datasetId: UUID) async throws -> [Drawer]
    // Return the cluster-A (active/pending/contested/accepted) non-tombstoned handle.
    // Throws drawerNotFound when no handle exists for datasetId; withdrawnDatasetHandle when all
    // handles are cluster-B. Withdrawal is a belief-state change — the backing table is NOT
    // dropped (use GLK VerbSurface.expunge to erase both handle and table) (SPEC B-15).
    func resolveActiveDatasetHandle(datasetId: UUID) async throws -> Drawer
    // Patch MX-TAB-5 computed signatures into an existing dataset handle's content JSON.
    // Decodes DatasetHandleContent from rowID, replaces tableSignature / columnSignatures,
    // re-encodes, writes via DrawerStore.updateDatasetContent — no audit event, no supersession
    // cascade. Idempotent: same inputs produce the same hex strings. Called by
    // GeniusLocusKit.computeDatasetSignatures (MX-TAB-5). Throws drawerNotFound when rowID is
    // absent or the update affects zero rows; invalidContent when the stored JSON fails to decode.
    func patchDatasetHandleSignatures(rowID: String, tableSignature: String,
                                      columnSignatures: [String: String], now: Date) async throws -> Drawer
    // Read one drawer by id, unfiltered (tombstoned / content-zeroed rows included). Used by
    // GLK VerbSurface.expunge to read DatasetHandleContent BEFORE the storage expunge zeroes the
    // blob, enabling the dataset-erase cascade to extract datasetId and call
    // DatasetStore.dropDataset (SPEC B-15).
    func drawerById(rowID: String) async throws -> Drawer?
    // Append an arbitrary audit event to this estate's audit log. Semantically distinct from
    // sealExpungeAudit: records supplementary events such as the "datasetTableDrop" annotation
    // that accompanies the erase of a .dataset-kind handle. Used by GLK VerbSurface.expunge
    // Step 2.5 (SPEC B-15).
    func appendAuditEvent(_ event: AuditEvent) async throws
}
```
**Rust recall-trace times (SPEC I-7):** `Estate::insert_recall_traces`,
`recent_recall_traces(since: &str, now: &str)`, `prune_recall_traces(cutoff:
&str)` and `mark_recall_traces_used(target, since: &str, now: &str)` take
RFC 3339 text, store and compare it in the `format_iso8601` millisecond form
(an instant outside 0001-9999 clamped quietly), and return
`LocusKitError::InvalidContent` for text that is not RFC 3339.
`Estate::insert_recall_traces_at(items, now: i64)` passes the caller's instant (epoch milliseconds) to the store's
source transaction; there is no clockless `insert_recall_traces` on `Estate`.
The `DrawerStore` trait form is `insert_recall_traces(&self, items: &[RecallTraceItem], now: i64)`.

**Rust recall trace by id:** `Estate::get_recall_trace(&self, id: &str) -> Result<Option<RecallTraceItem>,
LocusKitError>` returns the row with `id`, and `Ok(None)` for an unknown, empty or malformed id. A storage error
propagates unchanged. A store with no recall-trace read (the `DrawerStore` trait default) returns
`LocusKitError::DatabaseUnavailable`.

**Rust:** `pub struct Estate` with `open`, `create`, `close`, `manifest`,
`estate_uuid`, the consumer metadata surface `meta(key: &str) ->
Result<Option<String>, EstateError>` / `set_meta(key: &str, value: &str) ->
Result<(), EstateError>` (mirrors Swift `meta`/`setMeta`), and verbs
`capture(frame, now: i64)`, `capture_batch(frames, now: i64)`,
`capture_tunnel(frame, now: i64)` (epoch milliseconds; S-282), `recall(frame, now: i64)`,
`withdraw(...)`, `expunge(...)`, `learn(...)`, `reanchor_at(row_id, to_room, to_wing,
to_lattice, now: i64)` and `mutate_at(row_id, kind, payload, now: i64)`, each taking
`now: i64`. There is no clockless `reanchor` and no clockless `mutate`.
`reanchor_anchor_at(row_id, to_lattice, changed_by, reason, now: i64)` is the
lattice reanchor; there is no clockless `reanchor_anchor`. Plus the association-graph read
`tunnels_from_wing(wing: &str) -> Result<Vec<Tunnel>, LocusKitError>` and,
3.28.0, the anchored read
`active_tunnels_from_sources(source_ids: &[String]) -> Result<Vec<Tunnel>, LocusKitError>`
(the named sources' active tunnels in `filed_at` order, one read; the Swift
twin returns them grouped by source).
3.41.0 adds the by-kind, by-direction batched read
`active_tunnels_touching(kinds: &[TunnelKind], drawer_ids: &[String],
direction: TunnelReadDirection) -> Result<Vec<Tunnel>, LocusKitError>`
(the Swift `activeTunnels(kinds:touching:direction:)` contract: store-side
tombstone, lifecycle and retirement predicates, each tunnel once, `filed_at`
then id order, each id matched in both UUID spellings), delegating to the
`DrawerStore` trait method of the same name,
whose default is fail-loud (`DatabaseUnavailable`) and which the in-memory
core implements and the SQLite, PostgreSQL, `InMemoryDrawerStore` and
`Arc<dyn DrawerStore>` impls forward.

`TunnelReadDirection` (Swift `Tunnel.swift`: `public enum TunnelReadDirection:
String, Sendable, Codable, CaseIterable { case outgoing, incoming, both }`;
Rust `tunnel.rs`: `pub enum TunnelReadDirection { Outgoing, Incoming, Both }`)
is the read parameter naming which tunnel endpoint the touching list matches.
It is distinct from `TunnelDirection`, the stored bits 0–2 axis of
`operationalBitmap`.

**Association existence (7.6.0).** Swift `DrawerStore.hasAssociationBetweenDrawers(drawerIdA: String, drawerIdB: String) async throws -> Bool` and the Rust `DrawerStore` provided method `fn has_association_between_drawers(&self, a: &str, b: &str) -> Result<bool, LocusKitError>` report whether a non-tombstoned association joins the two drawers in either direction. Each endpoint is matched through the shared id spellings (§ ID binding below). The Rust method's default reads storage, so `SqliteDrawerStore`, `PostgresDrawerStore`, `InMemoryDrawerStore` and `Arc<dyn DrawerStore>` inherit it with no required change. A store with no storage answers `DatabaseUnavailable`, not `false`. Behaviour: [LocusKit SPEC, ID binding](LOCUSKIT_SPEC.md).

The frame-aware by-id load is
`get_drawers_matching_frame(ids: &[RowID], frame: &RecallFrame) ->
Result<FrameFilteredDrawers, LocusKitError>` (`estate_verbs.rs`), where
`FrameFilteredDrawers { admissible: Vec<Drawer>, loaded_ids: HashSet<String> }`
mirrors the Swift struct. It loads through `DrawerStore::get_drawers_at` at
`frame.hydration_level` (the level Swift takes as the `hydrationLevel`
argument), `Full` when the chain holds a content predicate; a `BitmapOnly`
frame's admitted rows have their body cleared after evaluation. A caller that
reads `content` from the result sets `frame.hydration_level = Full`. Both ports
apply the same `BitmapEvaluator` filter chain to the by-id candidate set.
All synchronous (SPEC, Out of scope: the cross-version shape contract).
`propose` and `associate` are `pub fn` on `Estate` and write through the
`Proposal` and `Association` noun stores (SPEC, the verb list).

The Rust port exposes the dataset-handle verbs as `pub fn` on `Estate`
(`estate_verbs.rs`): `capture_dataset_handle(dataset_id: Uuid, columns:
Vec<DatasetColumnSummary>, row_count: i64, source_description: &str,
wing: Option<&str>, room: &str, added_by: &str, sensitivity_raw: i64,
udc_code: &str, now: i64) -> Result<Drawer, LocusKitError>` (the `sensitivity_raw`
parameter carries the `AdjectiveSensitivity` raw value 0/16/32/48 in place of
the Swift named enum, no Rust enum boundary crossing for this seam);
`find_dataset_handles(dataset_id: Uuid) -> Result<Vec<Drawer>, LocusKitError>`;
`resolve_active_dataset_handle(dataset_id: Uuid) -> Result<Drawer, LocusKitError>`;
`drawer_by_id(row_id: &str) -> Result<Option<Drawer>, LocusKitError>`;
`append_audit_event(event: &AuditEvent) -> Result<(), LocusKitError>`.
`patch_dataset_handle_signatures_at(drawer_id: &str, table_signature: &str,
column_signatures: HashMap<String,String>, now: i64) -> Result<Drawer, LocusKitError>`
is on `Estate` in the Rust port too (`dataset_handle/`); there is no clockless
`patch_dataset_handle_signatures`. All mirror the Swift
counterparts in semantics; the signed payload format and error cases are identical.

#### `Drawer`

The atomic, content-immutable memory unit (SPEC, What this package is; SPEC I-3). Three Int64
bitmaps carry all categorical/boolean state (I-2).

```swift
public struct Drawer: Equatable, Hashable, Codable, Sendable {
    public let id: String
    public let lineageID: UUID
    public let content: String                 // verbatim, never mutated (I-3)
    // Wing and room are NOT stored on Drawer. The drawer belongs to a room node in
    // the estate containment tree. Display names are resolved via
    // DrawerStore.resolveNodeNames(parentNodeIds:) when needed.
    public let parentNodeId: String            // UUID of the chest node (depth=3); the chest's parent is the room. A pre-chest drawer may still point at a room (depth=2) until its room's first re-bin.
    public let sourceFile: String?
    public let chunkIndex: Int?
    public let addedBy: String
    public let filedAt: Date                    // ingest clock; TEXT ISO8601 (I-7)
    public let eventTime: Date                  // authored-in-world clock
    public let embeddingModelID: String         // modelID-tagging (I-4)
    public let tombstonedAt: Date?
    public let removedByBatch: String?
    public let provenance: Int64                // bitmap
    public let adjectiveBitmap: Int64           // bitmap (state/sensitivity/exportability/trust)
    public let operationalBitmap: Int64         // bitmap (channel/kind/flags/state-ext)
    public let udcCode: String                  // lattice anchor, NOT NULL DEFAULT '' (I-5)
    public let udcFacets: String?
    public let wikidataQID: String?
    public let wikidataQidsSecondary: String?
    // SSC facts — the grammar-v1 fact anchors of `content` as inner text
    // (`kind: hobby, entity: painting, place: brazil`); NULL when none and
    // NULL after every content write (the enrichment stage's "needs facts"
    // predicate). Written by setSSCFacts; rides the structured tier.
    public let sscFacts: String?
    // Subject trio — one-sentence AI-facing summary returned as the
    // canonical candidate row's subject column (ARIA_MCP_SPEC 2.0.0 § 8).
    // RETURNED, never searched or indexed.
    // NULL-together; cleared by the same content-write invalidation as
    // ssc_facts. NULL `subject` = backfill-eligible.
    public let subject: String?                 // ≤ 120 grapheme clusters (subjectLengthContract)
    public let subjectPipelineVersion: String?  // producer provenance: "ai-v1", "minillm-v1"
    public let subjectAt: Date?
    public init(id: String = UUID().uuidString, content: String, parentNodeId: String,
                sourceFile: String? = nil, chunkIndex: Int? = nil, addedBy: String,
                filedAt: Date, eventTime: Date? = nil, embeddingModelID: String,
                tombstonedAt: Date? = nil, removedByBatch: String? = nil,
                provenance: Int64 = 0, adjectiveBitmap: Int64 = 0, operationalBitmap: Int64 = 0,
                lineageID: UUID = UUID(), udcCode: String = "", udcFacets: String? = nil,
                wikidataQID: String? = nil, wikidataQidsSecondary: String? = nil,
                sscFacts: String? = nil,
                subject: String? = nil, subjectPipelineVersion: String? = nil,
                subjectAt: Date? = nil)

    // Computed accessors (no Bool stored property, I-2):
    public var sourceType: SourceType; public var confirmation: Confirmation
    public var confidence: Confidence; public var channel: Channel; public var sensitivity: Sensitivity
    public var state: State; public var adjectiveSensitivity: AdjectiveSensitivity
    // 3.75.0 (SPEC B-8c): bits 6-11 read UP (`AdjectiveSensitivity.upward(raw:)`; 40 reads as
    // .secret). The decode for access decisions. Rust: Drawer::adjective_sensitivity_read_up().
    public var adjectiveSensitivityReadUp: AdjectiveSensitivity
    public var exportability: AdjectiveExportability; public var trust: Trust
    // 3.85.0 (SPEC B-8c): an undeclared raw decodes fail closed, not to the neutral case. state (bits 0-5): .rejected;
    // adjectiveSensitivity (bits 6-11): .secret, never less strict than adjectiveSensitivityReadUp above; trust (bits
    // 18-23): .ambient, the least trusted. exportability (bits 12-17) stays .private_. Rust: the matching Drawer methods
    // (drawer_operational.rs). The recall filters read the raw bits; for an undeclared raw none admits a row this reading would exclude, and `trustAtMost(.ambient)` and the exact filters can be stricter (SPEC § B-8c).
    public var captureChannel: CaptureChannel; public var contentKind: ContentKind
    public var featureFlags: DrawerFeatureFlags
    public func hasFeatureFlag(_ flag: DrawerFeatureFlags) -> Bool
    public var stateExtensionActive: Bool
    public var isCurrentlyBelieved: Bool; public var isKnewPast: Bool; public var isTerminal: Bool
    public var isUserConfirmed: Bool; public var isInstruction: Bool; public var isContested: Bool
    public var isAnomalous: Bool                // bit 26 (outside the featureFlags region)
    public var isSpanIndexed: Bool              // bit 27 (outside the featureFlags region)
    public var sealed: Bool                     // adjective bit 27 (cookbook §2.3 custody trust hint); Rust Drawer::sealed(). Known divergence (BUG K-571): no LocusKit writer sets bit 27; a drawer row received from a peer through the inbound seam keeps the bit 27 it carries
    public var dreamingRecalcRequired: Bool     // adjective bit 26 (cookbook §2.3 dreaming recalc obligation); Rust Drawer::dreaming_recalc_required(). Known divergence (BUG K-628): expunge is the only LocusKit writer that sets bit 26; a bitmap handed to a capture, or a drawer row received from a peer through the inbound seam, keeps the bit 26 it carries; no code path clears it
}
```
**Rust:** `pub struct Drawer` with the same fields (`snake_case`) and the
same accessor set; bitmap decode is byte-identical.

#### `KGFact`, `DiaryEntry`, `Tunnel`

The other three nouns. Each is an immutable `Sendable` struct with Int64
bitmaps (I-2) and TEXT ISO8601 dates (I-7).

```swift
public struct KGFact: Equatable, Hashable, Codable, Sendable {
    public let id, subject, predicate, object, sourceDrawerID: String
    // sourceDrawerID holds a LOCAL drawer id or "" — never a host name or a
    // foreign estate's key. Those have their own fields:
    public let addedBy: String            // filing host/agent identity, "" when unrecorded
    public let foreignSourceKey: String   // foreign palace's stable source key, "" when local
    public let foreignRecordID: String    // foreign palace's own record id, "" when local
    // v20 evidence and projection fields (default "" / -1 for pre-extraction rows):
    public let evidenceQuote: String
    public let evidenceStart: Int; public let evidenceEnd: Int      // Unicode-scalar range, -1/-1 when absent
    public let evidenceStartUTF8Byte: Int; public let evidenceEndUTF8Byte: Int
    public let sourceDigest: String
    public let extractorProviderID: String; public let extractorModelID: String
    public let extractorModelVersion: String; public let extractionSchemaVersion: String
    public let searchProjection: String; public let searchProjectionVersion: String
    public let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
    public let filedAt: Date
    public init(id: String = UUID().uuidString, subject: String, predicate: String, object: String,
                sourceDrawerID: String, addedBy: String = "", foreignSourceKey: String = "",
                foreignRecordID: String = "", evidenceQuote: String = "",
                evidenceStart: Int = -1, evidenceEnd: Int = -1,
                evidenceStartUTF8Byte: Int = -1, evidenceEndUTF8Byte: Int = -1,
                sourceDigest: String = "", extractorProviderID: String = "",
                extractorModelID: String = "", extractorModelVersion: String = "",
                extractionSchemaVersion: String = "", searchProjection: String = "",
                searchProjectionVersion: String = "", adjectiveBitmap: Int64 = 0,
                operationalBitmap: Int64 = 0, provenanceBitmap: Int64 = 0, filedAt: Date)
    // All four adjective-bitmap axes (cookbook §2.3 / §5.5; same encoding as Drawer):
    public var state: State                            // bits 0–5; raw 0 = .active, undeclared raw = .rejected (3.85.0)
    public var adjectiveSensitivity: AdjectiveSensitivity  // bits 6–11; raw 0 = .normal, undeclared raw = .secret (3.85.0)
    public var exportability: AdjectiveExportability   // bits 12–17; raw 0 = .private_, undeclared raw = .private_ (unchanged)
    public var trust: Trust                            // bits 18–23; raw 0 = .verbatim, undeclared raw = .ambient (3.85.0)
    // operational accessors in KGFact+Operational.swift (Tier 2)
}

public struct DiaryEntry: Equatable, Hashable, Codable, Sendable {
    public let id, agentName, entry, topic, wing, room: String
    public let filedAt: Date
    public let embeddingModelID: String        // I-4
    public let tombstonedAt: Date?; public let removedByBatch: String?
    public let operationalBitmap: Int64
    public init(id: String = UUID().uuidString, agentName: String, entry: String, topic: String,
                wing: String, room: String, filedAt: Date, embeddingModelID: String,
                tombstonedAt: Date? = nil, removedByBatch: String? = nil, operationalBitmap: Int64 = 0)
    // operational accessors in DiaryOperational.swift (Tier 2)
}

public struct Tunnel: Equatable, Hashable, Codable, Sendable {
    public let id, sourceWing, sourceRoom: String; public let sourceDrawerId: String?
    public let targetWing, targetRoom: String; public let targetDrawerId: String?
    public let label: String; public let kind: TunnelKind
    public let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
    public let addedBy: String; public let filedAt: Date
    public let tombstonedAt: Date?; public let removedByBatch: String?
    public let orderKey: Double?  // fractional-index sibling ordering under parent edges (the node-integrity contract §11)
    public let ext: String?  // JSON side-car column; review-ladder tenant is TunnelReviewLedger — unknown tenants preserved on parse/serialize
    public init(id: String, sourceWing: String, sourceRoom: String, sourceDrawerId: String? = nil,
                targetWing: String, targetRoom: String, targetDrawerId: String? = nil,
                label: String, kind: TunnelKind = .references, adjectiveBitmap: Int64 = 0,
                operationalBitmap: Int64 = 0, provenanceBitmap: Int64 = 0, addedBy: String,
                filedAt: Date, tombstonedAt: Date? = nil, removedByBatch: String? = nil,
                orderKey: Double? = nil, ext: String? = nil)
    public var direction: TunnelDirection; public var lifecycle: TunnelLifecycle
    public var originClass: TunnelOriginClass; public var strength: TunnelStrength
    public var hasInverse: Bool   // bit 12, computed (I-2)
    public var isEndorsed: Bool   // bit 14, computed — a model reviewer endorsed this proposed tunnel; lifecycle untouched
    public var isContested: Bool  // bit 15, computed — the ext ledger holds BOTH a model endorsement and a model objection
    // withEndorsed() / withContested() return bit-setting copies (TunnelOperational.swift)
    // Adjective accessor (3.85.0, both ports): adjectiveSensitivity (bits 6-11) decodes an undeclared raw as .secret, the
    // fail-closed case, not .normal; never less strict than the read-up decode the tunnel endpoint writer applies (SPEC
    // § The local tunnel writers). exportability (bits 12-17) keeps .private_. Swift Tunnel.swift; Rust
    // Tunnel::adjective_sensitivity (tunnel.rs), both through the from_raw decode.
}
```
**Rust:** `pub struct KGFact`, `DiaryEntry`, `Tunnel` mirror these fields and
accessors (`snake_case`).

#### `Association`, `Proposal`, `LearnedReference`

The three substrate-derived / grounding nouns behind the `propose`,
`associate`, and `learn` lexicon entries (architecture spec § 7.2). Each is an immutable
`Sendable` value type with the three Int64 bitmaps (I-2) and TEXT ISO8601
dates (I-7); verb behaviour lives in `Estate+*.swift`, not on the noun. Per the
§ 7.2 acceptance matrix: `Association` accepts mutate / expunge / recall (no
capture, no withdraw); `Proposal` accepts mutate / withdraw / expunge /
recall; `LearnedReference` accepts learn / mutate / withdraw / expunge /
recall.

```swift
public struct Association: Equatable, Codable, Sendable {
    public let id: String
    public let sourceWing, sourceRoom: String; public let sourceDrawerId: String?
    public let targetWing, targetRoom: String; public let targetDrawerId: String?
    public let label: String
    public let latticeAnchor: LatticeAnchor
    public let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
    public let addedBy: String; public let filedAt: Date
    public let tombstonedAt: Date?; public let removedByBatch: String?
    public init(/* memberwise; bitmaps default 0 */)
    // operational axes in AssociationOperational.swift (Tier 2):
    // AssociationSignalSources (OptionSet), AssociationDecayClass, AssociationArity
}

public struct Proposal: Equatable, Codable, Sendable {
    public let id: String
    public let targetRowID: String                 // empty for brand-new-object proposals
    public let justification: String?
    public let candidateState: Int64
    public let latticeAnchor: LatticeAnchor
    public let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
    public let filedAt: Date
    // Adjective accessors (3.85.0, both ports): state (bits 0-5 of adjectiveBitmap) and adjectiveSensitivity (bits 6-11).
    // An undeclared state raw decodes as .rejected; an undeclared sensitivity raw as .secret (fail closed, the same as
    // Drawer). Raw 0 is .active and .normal. Swift Proposal.swift; Rust Proposal::state and Proposal::adjective_sensitivity
    // (proposal.rs).
    public init(/* memberwise; bitmaps default 0 */)
    // operational axes in ProposalOperational.swift (Tier 2):
    // ProposalKind, ProposalTargetObjectType, ProposalConfirmationSource,
    // ProposalGeneratedByClass, ProposalConfidenceBucket
}

public struct LearnedReference: Equatable, Codable, Sendable {
    public let id: String
    public let sourceCatalogID: String             // SourceCatalogEntry reference
    public let handle: String                      // indexed; learn dedupes on it
    public let latticeAnchor: LatticeAnchor
    public let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
    public let addedBy: String; public let filedAt: Date
    public let tombstonedAt: Date?; public let removedByBatch: String?
    public init(/* memberwise; bitmaps default 0 */)
    // operational axes in LearnedReferenceOperational.swift (Tier 2):
    // RefreshPolicy, DriftSeverity, LearnMode, LearnedReferenceSource
}

public struct SourceCatalogEntry: Equatable, Codable, Sendable {
    public let id: String                          // LearnedReference.sourceCatalogID points here
    public let kind: SourceKind                    // stored as Int raw
    public let handle: String                      // the source's own locator; indexed
    public let latticeAnchor: LatticeAnchor        // genuine, non-empty; learn inherits it
    public let firstSeen: Date
    public let addedBy: String
    public init(/* memberwise */)
}
// SourceKind: .user/.federation/.householdPairing/.fleetPairing/
//   .tierInheritance/.pairedEstate (Int raw; .fromRaw fails closed to .user)
```

`SourceCatalogEntry` is the durable, queryable record of an external source
from which references are learned (spec § 7.8.2). The `learn` verb derives
every `LearnedReference`'s genuine lattice anchor from the matching catalog
entry: never a sentinel. Persisted in the `source_catalog` table
(`idx_source_catalog_handle`). Store surface: `addSourceCatalogEntry`,
`getSourceCatalogEntry(id:)`, `sourceCatalogEntry(forHandle:)`.
**Rust:** `pub struct Association`, `Proposal`, `LearnedReference` (each with
`pub fn new(…)`) mirror these fields (`snake_case`); the operational-axis
enums (`AssociationSignalSources` as an `i64` newtype, `AssociationDecayClass`,
`AssociationArity`, `ProposalKind`, `ProposalTargetObjectType`,
`ProposalConfirmationSource`, `ProposalGeneratedByClass`,
`ProposalConfidenceBucket`, `RefreshPolicy`, `DriftSeverity`, `LearnMode`,
`LearnedReferenceSource`) mirror the Swift raw values byte-identically
(`association.rs`, `proposal.rs`, `learned_reference.rs` + `*_operational.rs`).

#### Verb frames: `CaptureFrame`, `RecallFrame`, `LearnFrame`, `MutationKind`

The named-slot inputs to the verbs (SPEC, Behavioral contracts). No raw bit value crosses these
boundaries.

```swift
public struct CaptureFrame: Sendable {
    public var content: String; public var channel: CaptureChannel
    public var sensitivity: AdjectiveSensitivity; public var kind: ContentKind
    public var exportability: AdjectiveExportability  // bits 12–17; default .private_
    // Provenance axes written at capture time (provenance bitmap, cookbook §2.5):
    public var provenanceChannel: Channel; public var sourceType: SourceType
    public var provenanceSensitivity: Sensitivity   // bits 30–35; default .normal
    public var confirmation: Confirmation            // bits 18–23; default .unconfirmed
    public var confidence: Confidence                // bits 24–29; default .null
    public var lineageID: LineageID?; public var priorID: String?   // named predecessor (3.92.0); nil = implicit, see SPEC B-2
    public var room: RoomID; public var latticeAnchor: LatticeAnchor
    public var addedBy: String; public var embeddingModelID: String; public var eventTime: Date?
    public var featureFlags: DrawerFeatureFlags     // bits 12-23 through captureMask; default []
    public var wing: String?                         // nil → defaultWing() at capture time
    public var subject: String?                      // nil → born as subject debt (B-21)
    /// Per-record ingest clock (schema v1.2 import seam). When non-nil,
    /// `captureBatch` uses this as the row's `filedAt`, its `eventTime`
    /// fallback (an explicit `eventTime` is kept), its `subjectAt` and its audit
    /// HLC seed and gate-count timestamps. The batch `now` still stamps the
    /// on-demand nodes, coverage, capture events and observer (S-282).
    /// Nil → the batch `now`. `Estate.capture(_:now:)` ignores this field.
    /// Rust: `pub capture_date: Option<i64>`
    /// (epoch milliseconds). Cross-port golden pin: "2026-01-15T10:00:00Z"
    /// → `filedAt = 1768471200000 ms`.
    public var captureDate: Date?
    public init(content: String, channel: CaptureChannel, room: RoomID, latticeAnchor: LatticeAnchor,
                addedBy: String, embeddingModelID: String, sensitivity: AdjectiveSensitivity = .normal,
                kind: ContentKind = .prose, provenanceChannel: Channel = .uiTyped,
                sourceType: SourceType = .user, provenanceSensitivity: Sensitivity = .normal,
                confirmation: Confirmation = .unconfirmed, confidence: Confidence = .null,
                lineageID: LineageID? = nil, eventTime: Date? = nil,
                featureFlags: DrawerFeatureFlags = [],
                exportability: AdjectiveExportability = .private_,
                wing: String? = nil, subject: String? = nil, captureDate: Date? = nil,
                priorID: String? = nil)
}
public struct RecallFrame: Sendable {
    public var filterChain: [Filter]            // implicit AND (B-4)
    public var hydrationLevel: HydrationLevel; public var limit: Int?
    public var ordering: Ordering; public var asOf: HLC?   // HLC, not wall-clock Date (§11 clock decision)
    /// nil = write NO trace rows (default); n = trace at most the first n
    /// surfaced rows. Only the GLK RecallDirector primary locus call sets
    /// this; all other estate.recall calls leave it nil.
    public var traceLimit: Int?
    public init(filterChain: [Filter], hydrationLevel: HydrationLevel = .structured,
                limit: Int? = nil, ordering: Ordering = .byEventTimeDesc,
                asOf: HLC? = nil, traceLimit: Int? = nil)
}
public struct LearnFrame: Sendable {
    public var source: SourceCatalogEntry          // carries the genuine anchor learn inherits
    public var handle: String                       // the reference's locator; must be non-empty
    public var mode: LearnMode                       // → operational bit 12
    public var refreshPolicy: RefreshPolicy          // → operational bits 0–5
    public init(source: SourceCatalogEntry, handle: String,
                mode: LearnMode = .byReference, refreshPolicy: RefreshPolicy = .weekly)
}
public enum MutationKind: Sendable {
    // Confirmation axis (provenance bits 18–23):
    case confirm                                   // → userConfirmed
    // State axis (adjectiveBitmap bits 0–5 via DrawerStore.mutateState):
    case reject                                    // → rejected (automaton: from pending or contested)
    case contest                                   // → contested (from active, pending, accepted)
    case resolve                                   // contested → active (guard: must be contested)
    case supersede                                 // → superseded (from active, contested, accepted)
    case revive                                    // historical Cluster-B → active (§9.3):
                                                   //   decayed/withdrawn/expired unconditional;
                                                   //   superseded only if no living successor holds
                                                   //   the lineage head (else disciplineViolation);
                                                   //   read one by filedAt DESC, id DESC, as capture;
                                                   //   live + terminal states refuse by domain rule
    case accept                                    // → accepted (guard: the S-1 accept floor, trust raw 3-5, canonical, derived or proposed, cookbook §9.5 and §2.6; a raw 0-2, 6 or 7-63 is refused as invalidContent with the accept refusal text, and the row is unchanged; 3.86.0)
    // S-41: An accepted row whose trust is outside {3, 4, 5} (raws 0-2, 6 and 7-63), from before the floor or from a peer, stays readable and can leave accepted (contest, supersede, retract, decay; never expunged while accepted, S-3); every write that keeps it accepted is refused by S-1 until a write moves its trust into 3-5.
    // Adjective axis (adjectiveBitmap via DrawerStore.mutateAdjective):
    case correctSensitivity(AdjectiveSensitivity)  // bits 6–11
    case correctExportability(AdjectiveExportability) // bits 12–17; raw 0 = .private_, raw 32 = .public_
    case correctTrust(Trust)                       // bits 18–23
    // A correction that changes its field re-grades the drawer's facts (SPEC § FACT_SOURCE_REGRADE);
    // on an active drawer, one naming the value already held writes nothing. On any other state the
    // correction path refuses it before AuditGate.admit, whatever the value: disciplineViolation with
    // from == to == the drawer's state raw, reason "adjective correction refused: the drawer is not active"
    // (6.3.0, S-40). The mutate self-loops on pending, contested and accepted serve identity refresh (raws 0-3
    // refresh in place) and the other mutate writes; only the correction is refused there.
}
```
**Rust:** `pub struct CaptureFrame`, `RecallFrame`, `LearnFrame`,
`pub enum MutationKind` mirror these. Rust verbs add an explicit `now: i64`
parameter; there is no clockless `mutate` (SPEC, Out of scope: the cross-version shape contract). Rust
`CaptureFrame` carries `pub prior_id: Option<String>` (3.92.0, the named
predecessor; `None` selects the implicit rule) beside `pub lineage_id:
Option<LineageID>`. The supported construction is `CaptureFrame::new(content,
channel, room, lattice_anchor, added_by, embedding_model_id)`, which sets
`prior_id` to `None`, followed by field assignment (`frame.prior_id =
Some(id)`). This supported source contract does not require enumerating the
struct's fields.

#### `Filter`, `StateCluster`, and the recall enums

The named recall-filter algebra (SPEC B-4, B-4.1). Every case is a named
value or a domain argument: no raw masks or thresholds.

**Recall defaults.** When no sensitivity filter is present in the chain, the
evaluator prepends `.sensitivityAtMost(.elevated)`: the Normal-tier ceiling
per the data-movement contract Decision 2 (Normal tier = `.normal` + `.elevated`;
`.restricted` = Private; `.secret` = Secret). `restricted` and `secret`
drawers are excluded from default (no-claims) recall. They are reachable only
by an explicit sensitivity constraint in the caller's chain, e.g.
`.sensitivity(.secret)` or `.sensitivityAtMost(.secret)`. An explicit
sensitivity constraint suppresses the default entirely (classifier-suppressed
pattern). § 9.2 access-claims plumbing (future aria-mcp) can LOWER this
ceiling; the default is the conservative no-claims posture. Confirmation is
not defaulted: fresh unconfirmed captures remain recallable by ordinary recall.
Callers that need only aging/retention-vouched rows must add
`.userConfirmed` explicitly.

```swift
public indirect enum Filter: Sendable {
    // state:       currentlyBelieve, usedToBelieve, knewOnceAndErased, state(State), stateInCluster(StateCluster)
    // trust:       trustworthy, requiresConfirmation, trust(Trust), trustAtMost(Trust)
    // sensitivity: sensitivity(AdjectiveSensitivity), sensitivityAtMost(AdjectiveSensitivity)
    // export:      exportable, contained
    // provenance:  userConfirmed, automatedConfirmedOnly, unconfirmed, sourceType(SourceType),
    //              channel(ProvenanceChannel), confidenceAtLeast(Confidence)
    // operational: captureChannel(CaptureChannel), contentKind(ContentKind), hasFeatureFlag(FeatureFlag)
    // structural:  inRoom(RoomID), inWing(WingID), lineageID(LineageID), createdAfter(Date),
    //              createdBefore(Date), latticeAnchor(LatticeAnchor), latticeUnder(udcPrefix: String),
    //              wikidataConcept(WikidataQID), idIn(Set<String>)   (Rust: IdIn(Vec<String>))
    // content:     contentMatches(String)
    // composition: all([Filter]), any([Filter]), not(Filter)
}
public enum StateCluster: Sendable { case knowNow, knewPast, terminal }
public enum HydrationLevel: Sendable { case structured, full, bitmapOnly }   // B-6
public enum Ordering: Sendable { case byEventTimeDesc, byEventTimeAsc, byRoomAsc }
// Note: byRelevanceDesc was removed. Relevance ordering requires SynapseKit's
// scoring signal and lives at the GLK RecallDirector layer (NeuronKit/HybridRecall).
// LocusKit is a bitmap-filter engine; no in-kit relevance score exists.
```
**Rust:** `pub enum Filter` (and `StateCluster`, `HydrationLevel`, `Ordering`)
mirror these cases.

#### `RecallStream` / `RecallPage`

The paged async result sequence (SPEC B-5/B-6).

```swift
public struct RecallStream: AsyncSequence, Sendable {
    public typealias Element = RecallPage
    public static let defaultPageSize = 50
    // Named fault stages recorded while Estate.recall produced this stream.
    // Empty for a clean result (including the genuine-empty estate); non-empty
    // when an internal read FAILED (naming which stage) OR the opt-in reward
    // trace write was lost. This is how a FAILED recall is distinguished from a
    // GENUINE-EMPTY estate (SPEC B-3). Read/eval vocabulary (accompany an
    // EMPTY result): locus.liveRows.readFailed, locus.roomFingerprints.readFailed,
    // locus.roomDrawerRead.readFailed, locus.bitmapEval.failed. Reward-path
    // write stage: recall.trace_write_failed — fires AFTER reads/eval succeed,
    // so the rows ARE returned (fail-closed) and only the trace was dropped (B-10).
    public let degradedStages: [String]
    public func makeAsyncIterator() -> AsyncIterator
    public struct RecallPage: Sendable {
        public let rows: [Drawer]; public let pageIndex: Int; public let isLast: Bool
    }
    public struct AsyncIterator: AsyncIteratorProtocol {
        public mutating func next() async -> RecallPage?
    }
}
```
**Rust:** `pub struct RecallStream` + `pub struct RecallPage` exposing the
same page/`is_last` contract; the Rust iterator is a synchronous pull.
`degraded_stages()` returns the same byte-identical stage vocabulary (the four
read/eval stages plus `recall.trace_write_failed`), and
`collect_all_with_degraded(self) -> (Vec<Drawer>, Vec<String>)` drains the
stream and returns those stages (the GLK coordinator's locus lanes use it).

#### Lattice / identity value types: `LatticeAnchor`, `OwnerCredentials`, `RowID`, `RoomID`, `WingID`, `LineageID`, `WikidataQID`

```swift
public struct LatticeAnchor: Sendable, Equatable, Codable {
    public let udcCode: String; public let udcFacets, wikidataQID, wikidataQidsSecondary: String?
    public init(udcCode: String, udcFacets: String? = nil, wikidataQID: String? = nil,
                wikidataQidsSecondary: String? = nil)
    public static func udc(_ code: String) -> LatticeAnchor
}
public struct OwnerCredentials: Sendable, Equatable { public let ownerIdentifier: String; public init(ownerIdentifier: String) }
public typealias RowID = String          // every noun's TEXT PRIMARY KEY
public typealias RoomID = String          // free-form
public typealias WingID = String          // wings emerge via SELECT DISTINCT
public typealias LineageID = UUID
public typealias WikidataQID = String
```
**Rust:** `pub struct LatticeAnchor`, `OwnerCredentials`; the id aliases are
plain `String`/`Uuid`.

#### Bitmap value enums (the named axes the accessors decode)

All `Int64`-backed. An undeclared adjective raw decodes fail closed (3.85.0; SPEC C-1, § B-8c): `State` to `.rejected`, `Trust` to `.ambient`, `AdjectiveSensitivity` to `.secret`, `AdjectiveExportability` to `.private_`. Operational and provenance enums keep the neutral case, except `TunnelLifecycle`: an undeclared raw (4-7) decodes as `.withdrawn` (3.90.0, SPEC § B-8c, R-126). The provenance `Sensitivity` has a separate fail-closed decode for access and visibility gates. The raw form takes the sensitivity raw: Swift `Sensitivity.failClosed(raw:)`, Rust `Sensitivity::from_raw_fail_closed(v:)`. The word form takes a whole provenance word and reads bits 30-35 itself: Swift `Sensitivity.failClosed(provenance:)`, Rust `Sensitivity::from_provenance_fail_closed(provenance:)`. Raws 0, 16, 32 and 48 decode to themselves; every other raw decodes to `.secret` (SPEC § B-8c). The neutral decode (`Drawer.sensitivity`, `Sensitivity::from_raw`) is unchanged. The recall filters read the raw bits and do not call these decodes; for an undeclared raw none admits a row these decodes would exclude, and the exact filters and `trustAtMost(.ambient)` can be stricter (SPEC § B-8c).
Bit layouts per architecture spec § 5.5 / § 5.6 and `Q1_the provenance-bitmap contract`.

```swift
// adjective bitmap (Adjectives.swift) — scale-gapped raws per cookbook §2.3 (F13/v0.6)
public enum State: Int { case active=0, pending=1, contested=2, accepted=3, superseded=16, decayed=17, withdrawn=18, expired=19, rejected=32, tombstoned=33 }   // an undeclared raw decodes as .rejected (3.85.0)
public enum Trust: Int, Comparable { case verbatim=0, observed, imported, canonical, derived, proposed, ambient }   // ambient=6 NEW in v0.6; an undeclared raw decodes as .ambient (3.85.0)
public enum AdjectiveSensitivity: Int { case normal=0, elevated=16, restricted=32, secret=48 }   // scale-gapped; an undeclared raw decodes as .secret (3.85.0)
static func upward(raw: Int64) -> AdjectiveSensitivity   // 3.70.0: an off-tier raw decoded UP (0 normal, 1-16 elevated,
                                                         // 17-32 restricted, 33+ secret); Rust from_raw_upward(v: i64)
// 3.85.0, Rust: State::from_raw, Trust::from_raw, AdjectiveSensitivity::from_raw and AdjectiveExportability::from_raw
// decode an undeclared raw fail closed, to the cases above; from_raw_upward is unchanged.
// the data-movement contract Decision 2 privacy-tier predicates on AdjectiveSensitivity (no new bits):
var isBulkExportable: Bool           // true for .normal, .elevated  (Normal tier)
var requiresOwnerKeyForBulk: Bool    // true for .restricted          (Private tier)
var isExcludedFromBulk: Bool         // true for .secret              (Secret tier)
// Rust: pub fn is_bulk_exportable(&self) -> bool / requires_owner_key_for_bulk / is_excluded_from_bulk
public enum AdjectiveExportability: Int { case private_=0, public_=32 }
// operational bitmap (DrawerOperational.swift) — cookbook §2.4
public enum CaptureChannel: Int { case typed=0, voiced, ocr, importedFile, sensor, actuator }   // actuator=5 NEW in v0.6
public enum ContentKind: Int { case prose=0, code, transcript, list, structuredJSON, imageCaption, fingerprintOnly, dataset }   // fingerprintOnly=6 NEW in v0.6; dataset=7 NEW in MX-TAB-3
public struct DrawerFeatureFlags: OptionSet { /* hasAttachments(12), hasVoice(13), hasImage(14), hasLinks(15), isPinned(16) */ }
public typealias FeatureFlag = DrawerFeatureFlags
// provenance bitmap (Provenance.swift) — cookbook §2.5 (F13/v0.6)
public enum SourceType: Int { case user=0, observed, imported, canonical, derived, federationAggregate, tierAggregate, pairedEstate, ambient, actuator }
public enum Confirmation: Int { case unconfirmed=0, userConfirmed, automatedConfirmed, peerConfirmed, actuatorConfirmed }   // F13 rename from ConfirmationState
public enum Confidence: Int, Comparable { case null=0, low=16, medium=32, high=48, verified=56 }   // scale-gapped (F13: was unknown=0..certain=6)
public enum Channel: Int { case uiTyped=0, uiVoiced, mcpAgent, fileImport, apiGrounding, federationInbound, dreamProposal, dreamAssociation, dreamMiningResult, deviceSensor=15, actuatorOutcome=16 }
public enum Sensitivity: Int { case normal=0, elevated=16, restricted=32, secret=48 }   // scale-gapped, mirrors AdjectiveSensitivity; fail-closed decode: Sensitivity.failClosed(raw:) / Sensitivity::from_raw_fail_closed, and from a whole provenance word Sensitivity.failClosed(provenance:) / Sensitivity::from_provenance_fail_closed; an undeclared raw decodes as .secret (SPEC § B-8c)
public enum EnrichmentStatus: Int { case none=0, qidPending, qidCompleted, closureCached, qidProposed }   // §2.5 (QID resolution lifecycle); qidProposed(4) = terminal in-workflow after an enrichment proposal is filed
public typealias ProvenanceChannel = Channel
public typealias Vector = [Float]      // vector recall composes via SynapseKit
```
**Rust:** identical enums and raw values (`snake_case` cases); `DrawerFeatureFlags`
is a Rust bitflags-style struct with the same bit positions.

#### Audit history: `AuditEvent` (SubstrateTypes), `BitmapState`

Returned by `Estate.auditTrail` / `bitmapState` (SPEC B-9; append-only I-8).
The audited tunnel writes (7.5.0) append their event in the mutation's own transaction: a `capture` for a successful `addTunnelAudited` and a `mutate` for `unretireTunnelAudited` when it clears retirement bit 13. An already-clear unretire appends no event.

`AuditRow`, `AuditActor`, and `BitmapColumn` have been replaced by `AuditEvent`
(declared in `SubstrateTypes/AuditEvent.swift`). `auditTrail(rowID:)` returns
`[AuditEvent]`; the wall-clock range form `auditTrail(since:until:)` has been
dropped (HLC is the ordering axis per §11 clock decision).

```swift
// SubstrateTypes.AuditEvent — the CRDT audit row (G-Set audit log, cookbook §5.1)
public struct AuditEvent: Sendable {
    public let eventID: UUID
    public let estateUuid: UUID; public let rowId: UUID; public let hlc: HLC
    public let verb: String
    public let beforeBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)?
    public let afterBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)
    public let beforeLatticeAnchor: LatticeAnchor?; public let afterLatticeAnchor: LatticeAnchor
    public let actor: String   // "capture" | "mcp_agent" | "dreaming_daemon" | …
    public let reason: String?
}
// BitmapState snapshot returned by Estate.bitmapState(rowID:asOf:)
public struct BitmapState: Sendable {
    public let rowID: RowID; public let asOf: HLC  // HLC, not wall-clock Date (§11)
    public let adjectiveBitmap, operationalBitmap, provenanceBitmap: Int64
}
```
**Rust:** `pub struct AuditEvent` in `substrate_types` mirrors the Swift struct
(`snake_case` fields; `before_bitmaps`/`after_bitmaps` are `Option<(i64,i64,i64)>`
and `(i64,i64,i64)` tuples). `pub struct BitmapState` in `locus-kit` mirrors
the Swift struct with `as_of: substrate_types::hlc::HLC`.

#### `RecallTraceItem`

The two-source reward hook (SPEC B-10). `used` is bit 0: computed, never
stored (I-2).

```swift
/// One drawer's Bradley-Terry rating from the end-of-day tournament (RecallRating.swift).
/// Persisted in recall_ratings (drawer_id TEXT PRIMARY KEY, rating REAL, contests INTEGER,
/// updated_at TEXT ISO8601). rating is the estimator log-strength; contests is the running
/// count of preference observations the drawer has taken part in.
public struct RecallRating: Sendable, Equatable {
    public let drawerID: String
    public var rating: Double
    public var contests: Int
    public var updatedAt: Date
    public init(drawerID: String, rating: Double, contests: Int, updatedAt: Date)
}
```

**Rust twin (`recall_rating.rs`, `drawer_store.rs`, `estate_verbs.rs`):**

```rust
pub const RECALL_RATINGS_TABLE: &str = "recall_ratings";
pub struct RecallRating {
    pub drawer_id: String,
    pub rating: f64,
    pub contests: i64,
    pub updated_at: String,        // ISO8601 TEXT, as stored
}
pub fn recall_ratings_schema() -> SchemaDeclaration;   // kit id "GLKRecallRatings", version 1

// DrawerStore trait (default impl returns DatabaseUnavailable; SQLite, PostgreSQL and
// InMemory stores implement both) and the Estate wrappers in estate_verbs.rs:
fn upsert_recall_ratings(&self, ratings: &[RecallRating]) -> Result<(), LocusKitError>;   // insert-or-replace keyed on drawer_id
fn recall_ratings(&self, ids: &[&str]) -> Result<Vec<RecallRating>, LocusKitError>;       // rows for ids that have one; ids without a row are absent
```

The ratings read creates no table and writes nothing: with no `GLKRecallRatings` in the per-kit ledger it returns
empty. When the ledger holds the declaration at its version, the store's open attached it to the storage instance
with `openExisting(schema:)` / `open_existing` (7.1.0, § `LocusKitSchema`, `DrawerStore`), so the read is of a
declared table on a freshly opened instance too.

```swift
public struct RecallTraceItem: Equatable, Hashable, Codable, Sendable {
    public static let flagUsed: Int64 = 1 << 0
    public let id, target: String; public let recalledAt: Date
    public let score: Double?; public let operationalBitmap: Int64
    public var used: Bool { operationalBitmap & RecallTraceItem.flagUsed != 0 }
    public init(id: String = UUID().uuidString, target: String, recalledAt: Date,
                score: Double? = nil, operationalBitmap: Int64 = 0)
}
```
**Rust:** `pub struct RecallTraceItem` with the same `flag_used` constant and
`used()` accessor.

#### Manifest: `ManifestKey`, `ManifestValues`

The estate key-value manifest contract (architecture spec § 5.9).

```swift
public enum ManifestKey: String, CaseIterable { /* 18 required + 8 optional keys; static .required, .optional */ }
public struct ManifestValues: Sendable {
    // 18 required fields (manifestVersion, schemaVersion, estateUUID, estateName, ownerIdentifier,
    // latticeCitation, frameworkProfile, frameworkProfileDefinition, zoomWindowLow/High,
    // accessPosture, provenanceDefaults, activeStorageMode, tablesPresent, createdAt, lastModified,
    // bitmapLayoutVersion, provenanceBitmapVersion) + 7 optional (federationGroupID, miningPatternsHash,
    // tinyModelID, tinyModelTrainingCorpusSize, operationalBitmapLayouts, ed25519PublicKey, ed25519PrivateKeyWrapped)
    public init(/* memberwise; two Ed25519 fields default nil */)
}
```
The manifest key `index_composition_policy`, written by GeniusLocusKit 2.15.0
through 2.22.0 via `Estate.setMeta(key:value:)`, is no longer a `ManifestKey`
case: no port reads or writes it, and a manifest row that still carries it is
ignored (GeniusLocusKit spec I-23, historical record).

**Rust:** `pub enum ManifestKey`, `pub struct ManifestValues` mirror these.

**Manifest rows over a bare storage (3.72.0).** For a host that works on an
estate file without opening it as an `Estate` (the `mootx01 upgrade`
preference fold):

```swift
public enum ManifestRows {
    public static let tableName = "manifest"
    public static func exists(in storage: any Storage) async throws -> Bool      // LocusKit's schema is present
    public static func values(in storage: any Storage,
                              matching: (String) -> Bool) async throws -> [String: String]   // empty without a manifest
    public static func remove(_ keys: [String], from storage: any Storage) async throws      // one transaction; no-op without a manifest;
                                                                                             // a ManifestKey throws invalidContent, nothing removed
}
```

```rust
pub mod manifest_rows {
    pub const TABLE_NAME: &str = "manifest";
    pub fn exists(storage: &dyn Storage) -> Result<bool, LocusKitError>;
    pub fn values(storage: &dyn Storage, matching: &dyn Fn(&str) -> bool) -> Result<BTreeMap<String, String>, LocusKitError>;
    pub fn remove(storage: &dyn Storage, keys: &[String]) -> Result<(), LocusKitError>;   // a ManifestKey: InvalidContent, nothing removed
}
```

`exists` reads LocusKit's per-kit schema-version ledger (`currentSchemaVersion(for:)` /
`current_schema_version_for`), not the table: a storage without LocusKit's schema reads empty and removes nothing. Per
PersistenceKit's contract for that call, an absent ledger reads 0 and any other failure of the version call is an
error, never read as 0; that error propagates, and so does an error a manifest row read or write returns, so no error
is taken for absence (Rust's trait default, for a conformer with no per-kit ledger, answers with the global version).
Precondition of `values` and `remove` (7.1.0, both
ports, signatures unchanged): the caller has opened LocusKit's declaration on `storage` before calling, with
`open(schema:)` / `open`, or with `openExisting(schema: LocusKitSchema.schema)` / `open_existing(&schema::schema())`
to attach to an estate already at the current version. A row read or write on a table not declared on that storage
instance is refused, so a call on a storage whose ledger holds LocusKit but whose instance never opened the
declaration fails with that refusal rather than reading empty.

#### The upgrade routine (`LocusKitSchemaMigrations`, ADR 0203)

The Swift target `LocusKitSchemaMigrations` and the Rust crate `locus-kit-schema-migrations`
(`LocusKit/rust/schema-migrations/`) hold the ladder, one internal hop per version (10 → 19 … 24 → 25), the KGFact
identity backfill (inside the 10 → 19 hop) and the access-field repair. The LocusKit library does not depend on
them; only `mootx01 upgrade` and GeniusLocusKit's upgrade routine link them. Both routines check the admission
first, before any storage call, and without it throw `SchemaUpgradeNotAdmitted` ("schema upgrade refused: not
admitted by the upgrader; run mootx01 upgrade") with nothing changed. Their checks and refusals: SPEC, § The
migration hops (The routine) and § Gating.

```swift
import LocusKitSchemaMigrations
public func upgradeLocusKitSchema(storage: any Storage, admission: SchemaUpgradeAdmission?,
                                  resolveForeignKey: any KGFactForeignKeyResolver,
                                  through targetVersion: Int = LocusKitSchema.version) async throws -> LocusKitSchemaUpgradeReport
public func repairLocusKitAccessFields(storage: any Storage, admission: SchemaUpgradeAdmission?,
                                       now: Date) async throws -> AccessFieldRepair.Counts   // drawers, kgFacts, tunnels, forbiddenCombinations
public protocol KGFactForeignKeyResolver: Sendable { func lineageID(forStableSourceKey key: String) -> UUID }
public struct LocusKitSchemaUpgradeReport { public let storedVersion: Int; public let reachedVersion: Int
                                            public let hopsApplied: [Int]
                                            public let identityBackfill: KGFactIdentityBackfillReport? }
extension LocusKitSchema {
    public static let supportedUpgradeFloor = 10
    public static func upgradePath(storedVersion: Int) -> SchemaUpgradePath   // 0 fresh; 10, 19-24 upgrade; version current; else unsupported
}
public enum SchemaUpgradePath: Equatable, Sendable { case fresh, upgrade(from: Int), current, unsupported(found: Int) }
```

```rust
pub fn upgrade_locus_kit_schema(storage: &dyn Storage, admission: Option<&SchemaUpgradeAdmission>,
    resolver: &dyn KGFactForeignKeyResolver, through: i32)
    -> Result<LocusKitSchemaUpgradeReport, LocusKitSchemaUpgradeError>;
pub fn repair_locus_kit_access_fields(storage: &dyn Storage, admission: Option<&SchemaUpgradeAdmission>,
    now_ms: i64) -> Result<Counts, LocusKitSchemaUpgradeError>;
pub trait KGFactForeignKeyResolver { fn lineage_id(&self, stable_source_key: &str) -> Uuid; }
// blanket impl for Fn(&str) -> Uuid
pub enum LocusKitSchemaUpgradeError { NotAdmitted(SchemaUpgradeNotAdmitted), LocusKit(LocusKitError) }
pub const SUPPORTED_UPGRADE_FLOOR: i32 = 10;
pub const EVENT_TIME_REPAIR_SQL: &str;   // the 22 -> 23 hop's custom operation, SQLite and PostgreSQL
pub fn upgrade_path(stored_version: i32) -> SchemaUpgradePath;   // 0 fresh; 10, 19-24 upgrade; SCHEMA_VERSION current; else unsupported
pub enum SchemaUpgradePath { Fresh, Upgrade { from: i32 }, Current, Unsupported { found: i32 } }
```

Not in either library any longer: `AccessFieldRepair.backfill`, `KGFactIdentityBackfill.run`,
`locus_kit::kg_fact_identity_backfill`, `access_field_repair::backfill`, `schema::{upgrade_path,
SchemaUpgradePath, SUPPORTED_UPGRADE_FLOOR, EVENT_TIME_REPAIR_SQL}`. Rust `backfill_accepted`, `backfill_lax` and
`drawer_fingerprint_refresh::backfill` (queue duties) return `Result<_, LocusKitError>`.

#### `LocusKitSchema`, `DrawerStore`

The PersistenceKit schema registration and the CRUD store. `DrawerStore` is
consumed directly by GeniusLocusKit; it is an `actor` in Swift and a `trait`
in Rust (SPEC, Out of scope: the cross-version shape contract).

```swift
public enum LocusKitSchema { public static let kitID = "LocusKit"; public static let version = 25
                             public static var schema: SchemaDeclaration { get }   // the current layout only, no migrations
                             // Every open path: 25 opens (openExisting when frozen); 0 with hasNoTables() and not
                             // frozen creates 25; any other stamp below 25 throws migrationRequired(stored:required:),
                             // nothing written. Returns true only when this open created the store (ledger 0, no
                             // table, not frozen), else false. Rust: schema::open_current(storage: &dyn Storage,
                             // frozen: bool) -> Result<bool, LocusKitError>, same meaning. The ledger check
                             // runs before PersistenceKit's store-kind and layout refusals, which only the
                             // open that follows raises (SPEC, Opening).
                             @discardableResult
                             public static func openCurrent(_ storage: any Storage, frozen: Bool = false) async throws -> Bool }
public actor DrawerStore {
    // 7.1.0: after opening LocusKitSchema (open, or openExisting when frozen), init attaches
    // LocusKit's side declarations — LocusKitFactDerivations, LocusKitCanonicalFactValues,
    // GLKRecallRatings — each with openExisting(schema:) when the per-kit ledger holds that
    // declaration's version; 0 or another version attaches nothing (no DDL, no write), except
    // that GLKRecallRatings is created with open(schema:) and stamped when openCurrent returned
    // true (it created the store); an existing store at ledger 0 gets no recall_ratings from an
    // open, only from the upgrade (ADR 0211); init reads no catalog of its own for this. An
    // error currentSchemaVersion(for:) or openExisting(schema:) throws is rethrown (S-205
    // item 5). Per PersistenceKit's contract for currentSchemaVersion(for:), an absent
    // ledger reads 0 and any other failure is thrown, never read as 0. Rust: the
    // DrawerStoreCore open shared by the SQLite, PostgreSQL and InMemory stores does the
    // same with current_schema_version_for and open_existing, errors as
    // LocusKitError::Storage.
    // `now` stamps the manifest created_at / last_modified on first open (kept on later opens) and,
    // when hlc == nil, seeds the estate clock; with an injected hlc `now` still stamps the manifest on first open
    // but does not seed the clock.
    public init(storage: any Storage, hlc: HLCGenerator? = nil, frozen: Bool = false, now: Date) async throws
    // Store capture methods are internal. Estate.capture retains frame metadata
    // through captureDrawerCovered -> store.captureDrawer; Estate.captureBatch
    // uses store.insertPreparedCaptureBatch. Source writes commit before the
    // Estate layer applies containerFP.orIn (§11.5 Option B add-coverage guarantee).
    // Public Estate.addDrawerCovered supplies a materialized Drawer to
    // captureDrawerCovered. Direct addDrawer use is for LocusKit rebuild/backfill.
    internal func addDrawer(_ d: Drawer, now: Date) async throws
    public func getDrawer(id: String) async throws -> Drawer?
    public func drawersIn(wing: String) async throws -> [Drawer]
    public func drawersIn(wing: String, room: String) async throws -> [Drawer]   // every chest of the room (subtree)
    /// The room's chest ranges in key order; empty for a room never re-binned.
    public func chests(in wing: String, room: String) async throws -> [ChestRange]
    // The projected room read is on Estate, not DrawerStore: `Estate.roomMembers(wing: String, room: String)
    // async throws -> [RoomMember]`, Rust `Estate::room_members(&self, wing: &str, room: &str)
    // -> Result<Vec<RoomMember>, LocusKitError>`; listed with `containers(in:room:)` below.
    /// Re-bin the room into ⌈n/ChestPlacement.fill⌉ chests in one transaction; returns the chest count. SPEC, Chests.
    @discardableResult public func rebinRoom(wing: String, room: String, now: Date) async throws -> Int
    public func allDrawers() async throws -> [Drawer]
    public func mutateAdjective(...) async throws; public func mutateOperational(...) async throws
    public func mutateProvenance(...) async throws; public func mutateState(...) async throws
    @discardableResult public func addTunnel(_ t: Tunnel) async throws -> Tunnel   // 3.70.0: returns the tunnel as stored
    public func addTunnelAudited(_ tunnel: Tunnel, changedBy: String, now: Date) async throws -> Tunnel   // 7.5.0: audited insert, see § Audited tunnel insert and unretire
    public func unretireTunnelAudited(id: String, changedBy: String, now: Date) async throws -> Tunnel   // 7.5.0: audited unretire, same section
    public func getTunnel(id: String) async throws -> Tunnel?
    /// addTunnel (3.64.0) throws invalidContent, naming the field, for an adjectiveBitmap
    /// that unfileableAccess refuses, and for a public tunnel the endpoint tier stamp makes secret. Since
    /// 3.70.0 every tunnel writer goes through the one internal stamp-and-check
    /// `stampedTunnel(_:rows:)` (Rust `stamped_tunnel`), which stores the higher of the caller's tier and the
    /// endpoint drawers' tiers, an off-tier endpoint read up. `updateTunnelAdjBitmap(id:adjBitmap:)` and Rust
    /// `stamp_tunnel_adjective_bitmap` refuse the same bitmaps and keep the endpoints' tier and the tunnel's
    /// own stored tier as a floor (3.70.1).
    /// Tunnel capture (`Estate.capture(_: TunnelCaptureFrame, now:)`) returns the stored tunnel.
    /// Review a .proposed tunnel: accept → .active, reject → .withdrawn; only
    /// .proposed is reviewable (stale reviews cannot rewrite settled edges).
    /// Records `changedBy` into the ext review ledger's `reviewedBy` on EVERY
    /// transition; fail-loud on a corrupt ext ledger.
    public func respondToTunnel(id: String, accept: Bool, changedBy: String,
                                reason: String? = nil, now: Date) async throws
    /// Review-ladder write primitive behind the GLK endorse/object verbs:
    /// persists operationalBitmap (endorsed/contested/lifecycle bits) and the
    /// ext review ledger in ONE update. LocusKit owns the column; GLK owns the
    /// review policy. Also surfaced at Estate level with getTunnel(id:).
    public func stampTunnelReview(id: String, operationalBitmap: Int64, ext: String?) async throws
    public func addKGFact(_ f: KGFact) async throws  // 3.59.0: throws LocusKitError.invalidContent (naming the field, never the value) for an adjectiveBitmap with a sensitivity off the four tiers, a trust above 6, or secret with public (I-22); Rust DrawerStore::add_kg_fact refuses the same with LocusKitError::InvalidContent
    public func kgFacts(forDrawerID: String) async throws -> [KGFact]
    public func withdrawKGFact(id: String, changedBy: String, reason: String? = nil, now: Date) async throws  // routes through AuditGate.admit (verb Retract); transitions adjectiveBitmap bits 0-5 to State.withdrawn raw 18 (RowState Cluster B) and emits a sealed audit row in the same transaction; changedBy must be non-empty
    public func addDiaryEntry(_ e: DiaryEntry) async throws; public func readDiary(agentName: String, lastN: Int = 10) async throws -> [DiaryEntry]
    public func insertRecallTrace(_ item: RecallTraceItem) async throws
    public func getRecallTrace(id: String) async throws -> RecallTraceItem?
    public func recallTraceSince(_ since: Date) async throws -> [RecallTraceItem]
    public func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem]
    public func markRecallTraceUsed(id: String, now: Date) async throws
    /// Bulk-marks every trace row for `target` within [since, now] as used (bit 0 of operationalBitmap).
    /// Returns the count of rows updated. Positive-only; internal callers must not call this (B-10a).
    public func markRecallTracesUsed(target: String, since: Date, now: Date) async throws -> Int
    /// End-of-day tournament ratings (recall_ratings: drawer_id TEXT PK, rating REAL, contests INTEGER, updated_at TEXT).
    public func upsertRecallRatings(_ ratings: [RecallRating]) async throws
    public func recallRatings(ids: [String]) async throws -> [String: RecallRating]
    /// Returns the total number of recall_trace rows in the estate. Used by moot_estate_status.
    public func countRecallTraces() async throws -> Int
    /// COUNT(*) of every nodes row, tombstoned included; no row decoded (SPEC § 17). Also on Estate.
    public func countNodeRows() async throws -> Int
    /// COUNT(*) of nodes rows with lifecycle 1 (tombstoned); no row decoded (SPEC § 17). Also on Estate.
    public func countTombstonedNodeRows() async throws -> Int
    /// Subject trio (progressive recall). Contract cap for `subject` length in grapheme clusters.
    public static let subjectLengthContract = 120  // = Rust SUBJECT_LENGTH_CONTRACT
    /// Writes subject + pipelineVersion + at in ONE atomic UPDATE and seals a
    /// "setSubject" custody audit event in the same transaction — the column
    /// write and the audit append succeed or fail together. Rejects empty
    /// or > subjectLengthContract subjects. Returns rows updated (0 = unknown
    /// id, in which case no audit event is sealed). `changedBy` is the audit
    /// actor (nil resolves to the manifest owner, or "estate"); `reason` is
    /// the caller's note (nil ⇒ the event's reason is absent — the row still
    /// seals). No bitmap write, no container-fingerprint rollup — nothing
    /// filters on subject.
    public func setSubjectRepresentation(drawerId: String, subject: String,
                                         pipelineVersion: String, at: Date,
                                         changedBy: String? = nil,
                                         reason: String? = nil) async throws -> Int
    /// Subject debt: live, non-empty-content drawers whose subject is NULL or
    /// whose subject_pipeline_version differs from `pipelineVersion`. A NULL
    /// subject_pipeline_version differs from every `pipelineVersion`, so a
    /// drawer with a subject and no recorded version is counted.
    public func countMissingSubject(pipelineVersion: String) async throws -> Int
    /// Subject debt for one producer (SPEC B-21a): counts the rows subjectDebtBatch with the same
    /// pipelines and refusedBy can return. Undecodable rows are excluded from the count and skipped
    /// by the batch, never deleted or rewritten; each call that meets them logs their number once
    /// (a count answered from its cache logs nothing).
    /// The count caches the undecodable figure per (pipelines, refusedBy), keyed by the SQL row
    /// count; a same-count change shows when the SQL count next moves or an empty batch drops the
    /// figure. A batch with limit > 0 that returns no row drops every cached figure whose debt is
    /// above zero, across all keys, and a count paging meanwhile does not record its figure.
    /// The shorter forms pass [] for pipelines and nil for refusedBy.
    public func countSubjectDebt(includingPipelines: [String], refusedBy: String?) async throws -> Int
    public func subjectDebtBatch(limit: Int, includingPipelines: [String], refusedBy: String?) async throws -> [Drawer]
    public func allTunnels() async throws -> [Tunnel]
    // Outline helpers (the node-integrity contract §11) — typed parent edges with fractional ordering
    public func outlineChildren(of parentDrawerId: String) async throws -> [Tunnel]
    public func outlineAncestors(of drawerId: String) async throws -> [String]
    public func reparentDrawer(_ childId: String, newParentId: String?, orderKey: Double,
                               wing: String, room: String, addedBy: String, now: Date) async throws
    public func listWings() async throws -> [WingSummary]; public func listRooms(in wing: String?) async throws -> [RoomSummary]
    public func readManifest() async throws -> ManifestValues; public func setMeta(key: String, value: String) async throws
    // Audit reads — returns SubstrateTypes.AuditEvent rows (not AuditRow; that type is retired)
    public func auditEventsForRow(_ rowID: UUID) async throws -> [AuditEvent]
    public func auditEventCountForRow(_ rowID: UUID) async throws -> Int
    // … full CRUD + audit surface, see DrawerStore.swift
}
```
**Rust:** `pub trait DrawerStore: Send + Sync` with `InMemoryDrawerStore`
(plus `SqliteDrawerStore` and `PostgresDrawerStore` delegation wrappers);
methods are synchronous and take `now: i64`. `get_drawers(&self, ids: &[&str])
-> Result<Vec<Drawer>, LocusKitError>` is the batch by-id load (twin of Swift
`DrawerStore.getDrawers(ids:)`): unspecified order, absent ids omitted,
tombstoned rows unfiltered. `DrawerStoreCore` returns each physical stored id
once, potentially several copies of one UUID, with one `IN` query per 900
expanded spellings. Every wrapper forwards it. The trait default resolves each
distinct caller text through `get_drawer`, so different caller spellings can
return the same stored row. `Estate::get_drawers`
calls it and returns the rows in `ids` order, a repeated id repeated.
`get_drawers_at(&self, ids: &[String], hydration_level: HydrationLevel) ->
Result<Vec<Drawer>, LocusKitError>` is the batch by-id load at a hydration
level (twin of Swift `DrawerStore.getDrawers(ids:hydrationLevel:)`): each physical
stored id once, ordered by its first matching caller id and then spelling
priority, absent ids omitted, tombstoned rows unfiltered. `Structured` and
`BitmapOnly` project every column except `content` (the row's body is `""`).
`Full` reads every column with `get_drawer`'s decoder, but can return several
physical UUID spellings where a single read chooses one copy. `DrawerStoreCore`
answers it with one `IN` query per 900 spellings, after expansion,
every wrapper (`SqliteDrawerStore`, `PostgresDrawerStore`,
`InMemoryDrawerStore`, `Arc<dyn DrawerStore>`) forwards it, and the trait
default is fail-loud (`DatabaseUnavailable`). `Estate::get_drawers_at` forwards
it.

**Indexed lineage lookup (both ports).** `DrawerStore.occupiedLineageIDs(among: [UUID])
async throws -> LineageOccupancy` (Rust `DrawerStore::occupied_lineage_ids(&self,
lineage_ids: &[Uuid]) -> Result<LineageOccupancy, LocusKitError>`, trait default
`DatabaseUnavailable`; `Estate.occupiedLineageIDs(among:)` / `Estate::occupied_lineage_ids`
forward it) answers which of the asked lineages the estate already carries.
`LineageOccupancy` is `{ lineageIDs: Set<UUID>, rowsRead: Int }` (Rust
`{ lineage_ids: HashSet<Uuid>, rows_read: usize }`). A lineage is occupied when ANY
`drawers` row carries it: live, withdrawn, erased, or an absorbed constituent, at every
trust and sensitivity level, whatever its bitmaps say. The read is O(rows carrying the
asked lineages): the indexed `lineageID` column, `IN` lists of at most 900 bound values
per statement (each lineage asked as upper- and lower-case text, so an estate built by
either port answers), only the `lineageID` column read, no content, no row limit.
`rowsRead` / `rows_read` counts rows storage returned and is the test seam for that
bound.

**Rows of asked lineages (both ports).** `DrawerStore.drawers(carryingLineages: [UUID])
async throws -> [Drawer]` (Rust `DrawerStore::drawers_carrying_lineages(&self,
lineage_ids: &[Uuid]) -> Result<Vec<Drawer>, LocusKitError>`, trait default
`DatabaseUnavailable`; `Estate.drawers(carryingLineages:)` / `Estate::drawers_carrying_lineages`
forward it) returns every row carrying one of the asked lineages, fully hydrated (content
included), of any state: live, withdrawn, erased, absorbed. Same indexed `lineageID`
column, `IN` lists of at most 900 bound values and two-spelling asks as
`occupiedLineageIDs`; rows come back in unspecified order, a lineage can carry more than
one row, and rows that fail to decode are skipped. Callers ask in bounded slices for
lineages `occupiedLineageIDs` found, never for the estate. `Estate::kg_facts_for_drawer(&self,
source_drawer_id: &str) -> Result<Vec<KGFact>, LocusKitError>` (Rust) forwards
`DrawerStore::kg_facts_for_drawer`: the active facts anchored to one drawer, the Rust
twin of Swift `Estate.kgFacts(sourceDrawerIDEq:)`.

The Swift `DrawerStore` is a
concrete actor over any injected `Storage` (SQLite in production); the Rust
version realises the same store contract through the trait (SPEC, Out of scope: the cross-version shape contract).
The Rust trait exposes `withdraw_kg_fact(id: &str, changed_by: &str, reason: Option<&str>, now: i64)`
with a `DatabaseUnavailable` default; `DrawerStoreCore` carries the live
implementation which routes through `audit_gate::admit` (verb `Retract`),
writes bits 0-5 of `adjective_bitmap` to `State::Withdrawn` raw 18, and
appends a sealed audit row in the same transaction: mirrors `withdrawKGFact`
in the Swift actor. `changed_by` must be non-empty.

**Newtype-forwarding contract (durable backends).** Every `DrawerStore`
trait method that carries a `DatabaseUnavailable` fail-loud default MUST be
explicitly forwarded to the inner `DrawerStoreCore` by both durable newtypes
(`SqliteDrawerStore`, `PostgresDrawerStore`). The newtypes hand-forward each
method individually (there is no `Deref`) so an omitted forward silently
inherits the fail-loud default and HARD-ERRORS on a real estate. A regression
guard exercises the dreaming-reader B-1 path (`Estate::all_tunnels`) over a
durable SQLite estate. The invariant: no durable-backend read method may
inherit a trait default.

**§11.5 Option B add-coverage guarantee (Swift).** Store capture methods,
including `DrawerStore.addDrawer`, are `internal`. External frame-based writers
(GeniusLocusKit, ARIA surfaces) use `Estate.capture` or `Estate.captureBatch`,
not the store directly. `Estate.capture` preserves the frame's `priorID` and
lineage intent in `DrawerStore.CaptureInput` and calls the internal
`Estate.captureDrawerCovered`, which awaits `store.captureDrawer`'s source
commit, then resolves container names and applies `containerFP.orIn` to the
stored drawer. `Estate.captureBatch` passes those metadata-aware inputs to
`store.insertPreparedCaptureBatch` in one source transaction, then OR-folds
coverage for the returned drawers after commit.

`Estate.addDrawerCovered(_:now:)` is **public**: its declaration inherits
access from `public extension Estate`. It accepts an already materialized
`Drawer` and delegates to internal `captureDrawerCovered` without named-predecessor
metadata; it is not the route used by frame-based `capture` or `captureBatch`.
`DrawerStore.addDrawer` delegates to `captureDrawer` without coverage and is
reserved for direct in-package callers such as rebuild/backfill and tests.
`@testable import LocusKit` exposes internal store methods to tests, not to
product callers.

Coverage is maintained by these Estate paths after the source transaction,
not atomically or simultaneously with it. A coverage failure can propagate
after the source writes have committed; it does not roll them back or prove
a source rollback. The all-or-nothing guarantee covers source rows, tunnels,
flips and audits, not the later coverage fold. On-demand wing/room creation
can also precede the source transaction (SPEC B-1a/B-2).

**§11.5 Option B add-coverage guarantee (Rust).** `DrawerStoreCore::add_drawer`
delegates an unnamed `CaptureRequest` to `add_drawer_with_metadata`.
`Estate::capture` uses that metadata-aware method directly, while
`Estate::capture_batch` uses `insert_capture_batch_with_metadata`. Both core
methods commit their source transaction before `or_in_coverage` resolves
container names and calls `ContainerFingerprintStore::or_in` for the stored
drawers. Native stores and their forwards retain this post-commit coverage
step; source writes and coverage are not one atomic transaction. A coverage
error can therefore be returned after the source writes have committed,
without rolling them back. The trait's `or_in_container_fingerprint` method
remains for rebuild/backfill paths only.

**Capture writes (Rust `DrawerStore`).** `Estate::capture` reaches
`add_drawer_with_metadata(&CaptureRequest, now)` and `Estate::capture_batch`
reaches `insert_capture_batch_with_metadata(&[CaptureRequest], now)` (3.92.0).
Each `CaptureRequest` carries the drawer, the named predecessor (`prior_id`,
`None` for implicit selection) and the explicit lineage intent (`lineage_id`).
The Rust source contract is `CaptureRequest::new(drawer)`, which sets `prior_id`
and `lineage_id` to `None`; set optional fields by assignment.
Swift has no public equivalent: `CaptureInput` stays internal and Swift callers reach the store only through `CaptureFrame`, so the constructible `CaptureRequest` is a Rust-only source contract.
`DrawerStoreCore`, `InMemoryDrawerStore`, `SqliteDrawerStore`, `PostgresDrawerStore`
and `Arc<dyn DrawerStore>` implement both methods. The trait defaults apply an
unnamed request's lineage intent to a clone and delegate to `add_drawer` /
`insert_capture_batch`. A named request is refused before any write with
`InvalidContent("named predecessor capture is not supported by this DrawerStore impl")`,
so a store that cannot support it never drops the name silently.

```rust
#[non_exhaustive]
pub struct CaptureRequest { pub drawer: Drawer, pub prior_id: Option<String>, pub lineage_id: Option<uuid::Uuid> }
fn add_drawer_with_metadata(&self, request: &CaptureRequest, now: i64) -> Result<Drawer, LocusKitError>;
fn insert_capture_batch_with_metadata(&self, requests: &[CaptureRequest], now: i64) -> Result<Vec<Drawer>, LocusKitError>;
fn insert_capture_batch(&self, drawers: &[Drawer], now: i64) -> Result<(), LocusKitError>; // unnamed batch, fail-loud default
```

- Each capture runs in ONE source transaction that owns every row and audit
  handle it uses, including the predecessor and lineage-sibling reads and the
  tunnel stamps. A batch holds one transaction for all its drawers, in input
  order. Implicit selection and the sibling checks see earlier drawers of the
  batch. At this store level every `CaptureRequest` drawer already carries its
  id, so a named `prior_id` may also be an earlier request of the same batch.
  `Estate::capture_batch` mints drawer ids inside the call, so its frames cannot
  name a drawer of their own batch.
- Lineage, both ports: an absent `lineageID` / `lineage_id` inherits a named
  predecessor's lineage. A conflicting explicit lineage is refused with
  `InvalidContent` and exactly
  "capture lineage must match the named predecessor's lineage"
  (Swift `LocusKitError.invalidContent`, Rust `LocusKitError::InvalidContent`),
  with nothing written. An absent predecessor is `DrawerNotFound { id }`.
- Implicit selection reads one live predecessor (state < 3: active, pending or
  contested, same lineage, another id) through the transaction, by the total
  order newest `filedAt` first, then highest `id` (`filedAt` DESC, `id` DESC),
  the same on every backend and in both ports. The revive guard's
  living-successor read uses the same order, one row. None: a gated capture,
  its tick seeded from the call's `now` on the single path and from the drawer's
  `filed_at` in a batch. Active or contested: successor capture, `supersedes`
  tunnel, and predecessor → superseded through the gate (`RowVerb::Supersede`,
  reason `supersession cascade, lineageID <uuid>`, where the `<uuid>` is the
  lineage id in uppercase hyphenated form in both ports (Swift `uuidString`,
  Rust `uuid_text`). Rust supersession cascade reasons written before 6.3.4,
  and reasons either port wrote under 6.3.2, carry the lowercase spelling;
  Swift cascade reasons written before 6.3.2 carry uppercase. No migration is
  run (reasons are free text), and readers match by prefix), actor the
  successor's `addedBy` / `added_by`, capture and flip
  ticks seeded from the successor's
  `filedAt` / `filed_at` on both paths). A fold-in records its own reason,
  actor and ticks instead (R-222 item 2); ordinary captures keep this cascade
  reason. Pending: the flip is refused by the state gate and the capture raises
  `LocusKitError.disciplineViolation(from:to:reason:)` /
  `LocusKitError::DisciplineViolation { from, to, reason }`, with `from` the
  predecessor's raw state, `to` 16 (superseded) and `reason` the gate's English
  text, for display (R-231 item 1). Nothing is written. Accepted rows are skipped
  by implicit selection.
- Named selection (R-204): an active, contested or accepted named predecessor
  is superseded; every other state refuses with `disciplineViolation` (R-231 item
  1). In the same transaction as the named flip, every other active or contested
  row in the named predecessor's lineage is superseded, each with its own
  `supersedes` tunnel `supersedes:<new>:<prior>` from the new capture. The new
  capture is then the lineage's only active or contested row. Another accepted
  row stays. Each sibling flip uses the same reason, actor and tick seeding as
  the named prior's flip: verb `supersede`, the cascade reason and successor's
  actor above, ticks seeded from the successor's `filedAt` / `filed_at`.
  A pending lineage sibling (the new drawer and named prior excluded) refuses
  before any write with `LocusKitError.disciplineViolation(from:to:reason:)` /
  `LocusKitError::DisciplineViolation { from, to, reason }`, from pending (1) to
  superseded (16), with reason exactly
  `cannot supersede a pending memory; confirm or reject it first (pending memory <id>)`.
  `<id>` is the pending drawer's id, the first by `filedAt` DESC, `id` DESC if
  several siblings are pending. AriaMcpKit's memory-supersession reuses this exact text.
  A pending named prior is instead refused by the state gate with
  `disciplineViolation` and the gate's text (R-231 item 1); the whole transaction
  rolls back and nothing is written.
- Supersede record (R-209 item 1): a capture, single or batch, writes exactly one
  `supersedes` tunnel from the new drawer to each row it flips to Superseded, in
  the flip's transaction, and no other `supersedes` tunnel from that drawer.
  Each has id `supersedes:<new>:<prior>`. This is a contract GeniusLocusKit relies
  on: it reads the new drawers' outgoing active `supersedes` tunnels with
  `Estate.activeTunnels(kinds:touching:direction:)` /
  `Estate::active_tunnels_touching`, direction outgoing. There is no receipt
  type.
- A gate refusal of the successor is `InvalidContent("capture rejected by
  gate: …")`.
- A failure inside the source transaction rolls the whole batch back on every
  backend, earlier drawers included. No tunnel, flip or audit row persists, and
  no compensating delete runs.
  HLC ticks are drawn in input order (capture, then flips, per drawer), each
  seeded from that drawer's `filed_at`. The audit log equals one-at-a-time
  `add_drawer` calls in that order only when each call's `now` equals its
  drawer's `filed_at`, since a fresh single capture seeds from `now`.
  `Estate::capture` files at its `now`, so its single captures meet that
  condition. A direct store call with another `now` can differ, and a batch
  frame whose `capture_date` sets a historical `filed_at` is seeded from that
  instant, which single `Estate::capture` does not read. A tick seed is never
  applied below the HLC's current physical time (S-282), so an audit row's
  physical time can be later than the historical instant it was seeded from.
- After source commit every drawer is OR-folded into the container fingerprint
  aggregate, as `add_drawer` does. A coverage error can be returned after the
  source transaction has committed; it does not roll back those source writes.
  No per-drawer capture-latency telemetry is emitted (Swift
  `insertPreparedCaptureBatch` emits none either).
- Twin of Swift `DrawerStore.insertPreparedCaptureBatch(_:)` (internal), which
  `captureBatch` reaches. The predecessor lookup is inherent in both ports
  (`find_active_predecessor_in` / `findActivePredecessor`), not part of the trait.

**Consolidation writes (5.2.0, both ports).**
`Estate.consolidateTransactionally` / `Estate::consolidate_transactionally`
delegates to the corresponding `DrawerStore` method. One source transaction
holds the vague capture with its genesis audit, one `_consolidated_from` tunnel
per constituent, and the bit-21 (`representedByVague`) mark on each constituent.
The vague drawer must carry bit 20; otherwise the call refuses with
`InvalidContent`. Inside the source transaction, before constituent reads and
before any write, the call refuses a vague drawer whose lineage already holds
a living drawer (declared state raws 0-3: active, pending, contested or accepted;
`DeclaredStateRaws.currentlyBelieved` / `declared_state_raws::CURRENTLY_BELIEVED`)
with `InvalidContent` and exactly
"consolidation into a lineage that already holds a living drawer; fold-in is the only supersession of a vague item"
(R-258 item 2). A lineage holding only historical rows (Superseded, Decayed,
Withdrawn, Expired or Rejected) still captures with no predecessor; consolidation
never supersedes. The vault-class floor (bit 30) is read and enforced inside the
source transaction; a vague drawer below that floor is refused with
`InvalidContent`. A refusal or failure within the source transaction leaves no
vague drawer, tunnel, bit-21 mark, flip or audit row. Container coverage and
capture telemetry follow the source commit; a coverage failure can be returned
without rolling back committed source writes. Telemetry reports a committed
capture whatever the coverage outcome. See LOCUSKIT_SPEC § B-2
(R-258 items 2 and 4).

**Fold-in writes (3.93.0, both ports).**
`Estate.foldInTransactionally` / `Estate::fold_in_transactionally` delegates to
the corresponding `DrawerStore` method with the regenerated vague item v2,
`priorVagueID` / `prior_vague_id`, the full enlarged constituent set, actor
and `now`. The prior is a named predecessor (R-210 items 1 and 2), not an
implicit lineage selection. An active, contested or accepted prior becomes
Superseded along with every other active or contested row in its lineage,
each with exactly one `supersedes` tunnel from v2 and no other `supersedes`
tunnel from v2. Another accepted row stays; v2 is the lineage's only active or
contested row. A pending lineage sibling (v2 and the named prior excluded)
refuses the fold-in before any write with
`LocusKitError.disciplineViolation(from:to:reason:)` /
`LocusKitError::DisciplineViolation { from, to, reason }`, from pending (1) to
superseded (16), with the exact pending-memory reason in Named selection above;
the first pending sibling by `filedAt` DESC, `id` DESC is named if several exist.
A pending prior is instead refused by the state gate with `disciplineViolation`
and the gate's text (R-231 item 1); the whole transaction rolls back and nothing
is written. A prior in any other state raises `disciplineViolation` (`from` the prior's raw
state, `to` 16, `reason` the gate's text; R-231 item 1), and nothing is written.
V2 must share the prior's lineage; a mismatch is `InvalidContent` before any
write. V2 and its genesis audit, every `supersedes` tunnel, the prior's and each
sibling's flip with sealed audits, all `_consolidated_from` tunnels, and every
constituent's bit-21 mark share one source transaction. A refusal or failure
within it leaves none of those writes. Per R-222 item 2, every supersede the
fold-in writes, the prior's flip and each sibling flip, records verb
`supersede`, reason `fold-in reconsolidation, vague lineage <id>` (the lineage
in the uppercase hyphenated spelling: Swift `uuidString`, Rust `uuid_text`;
readers match by prefix). Fold-in reasons written under 6.3.2 carry lowercase;
those stored before 6.3.2 carry uppercase in both ports. No migration is run,
since reasons are free text. Actor the call's `addedBy` / `added_by`. Each
sibling flip uses the same reason and actor as the prior's flip and takes its
tick from the call's `now`, as the prior's flip does. Every audit row the
fold-in writes, v2's genesis included, takes its tick from that `now`. Per
R-258 item 3, every `supersedes` tunnel carries the call's `addedBy` /
`added_by` and `now` in both ports; each id is `supersedes:<v2>:<prior>`, with
`<prior>` the row it flips. GeniusLocusKit reads all targets through v2's
outgoing active `supersedes` tunnels, as for a capture (R-210 item 3). Ordinary
captures keep the cascade reason, and their `supersedes` tunnels keep the new
drawer's actor and `filed_at` (R-222 item 3).
Gate twins: `FoldInParityTests` / `fold_in_parity_tests.rs`,
including `fold_in_accepted_prior_supersedes_atomically`,
`fold_in_refused_flip_rolls_back` (pending), and `fold_in_superseded_prior_refused`.
See LOCUSKIT_SPEC § B-2 Fold-in for the full gate list.

**Compile-required reads (no default at all).** Two `DrawerStore` reads
(`all_drawers` and `room_level_fingerprints`) carry NO trait default. Per the
SDK compile-enforcement ruling, a backend that forgets a corpus-scan /
container-fingerprint read must fail to COMPILE rather than fail loud at
runtime. For these two the omitted-forward failure mode is a build error, not a
runtime `DatabaseUnavailable`; the rest of the read surface retains the
fail-loud default described above. This matches the Swift surface, where both
are bare (non-defaulted) members of the concrete `DrawerStore` actor.

### Tier 2: broader surface (table of contents)

The following public types are part of the kit's surface and consumed by its
own pipeline and tests, not (yet) by another package.
They are public for `@testable` intra-kit use and conformance tests. Recorded
as a navigable index: name, role, source file. Full signatures live in the
cited file.

- **Recall-pruning fingerprints:** `ContainerFingerprint`,
  `ContainerFingerprintStore` (per-container OR aggregate, recall pruning,
  SPEC B-7; `orIn` / `andInOperational`, Rust `or_in` / `and_in_operational`,
  update each row in one storage transaction, so concurrent writers on one
  storage, one SQLite file or one PostgreSQL schema lose no bit, SPEC B-7b),
  `EstateFingerprintFamilies` (per-drawer fingerprint via SubstrateTypes
  `HyperplaneFamily` and `SimHash`): `ContainerFingerprintStore.swift`,
  `DrawerFingerprint.swift`.
  `EstateFingerprintFamilies(estateUUID:)` / `EstateFingerprintFamilies::new` hash
  the text they are given verbatim; callers pass the uppercase hyphenated form
  (Swift `uuidString`; Rust `pub fn uuid_text(id: &Uuid) -> String` in
  `drawer_fingerprint`, 3.66.0), and the lineage is hashed in that form in both
  ports (SPEC B-7c). Shared vector
  `Tests/Conformance/drawer_fingerprint_v1.json`.
  The lattice block's `qidClosureHash` facet is now live: when a
  drawer's `wikidataQID` has P31/P279 ancestors in LatticeLib's pinned Q-ID
  closure snapshot, the block hashes `FNV.hash16` of the sorted-numeric,
  `"|"`-joined transitive ancestor list (`LatticeLib.QIDClosure.ancestors(of:)`);
  no QID or no ancestors → the deterministic null 0. This adds a
  LocusKit → LatticeLib dependency (downstream → upstream, no cycle; authority
  the package-dependency rule).
- **Bundle materialisation:** `BundleMaterializer`, `NodeBundleStore`,
  `NodeBundleStore.BundleKind` (count-vector roll-ups over rooms/wings):
  `BundleMaterializer.swift`, `NodeBundleStore.swift`.
- **Validators:** `DrawerStateValidator` + `TransitionVerb` (the
  `(state, verb) → state` automaton), `ForbiddenCombinationValidator`
  (forbidden bitmap combinations): `DrawerStateValidator.swift`,
  `ForbiddenCombinationValidator.swift`.
- **Bitmap helpers:** free functions `andMask`, `thresholdCompare` + `ThresholdOp`,
  `shiftExtract`, `andMask.swift`, `shiftExtract.swift`, `thresholdCompare.swift`, `ThresholdOp.swift`; `BitmapEvaluator.evaluateResult` /
  `BitmapEvaluator::evaluate_result` returns `BitmapEvaluationResult` with the
  admitted rows and `withheldBySensitivity` / `withheld_by_sensitivity`.
- **KG-fact operational axes:** `KGExtractorClass`, `KGAssertionKind`,
  `KGSpecificity`, `KGConfidenceBand`, `KGFact+Operational.swift`.
- **Diary operational axes:** `DiaryEventClass`, `DiarySeverity`,
  `DiaryActorClass`, `DiaryBatchMembership`, `DiaryOperational.swift`.
- **Tunnel operational axes (declared in Tier 1 nouns, indexed here):**
  `TunnelDirection`, `TunnelLifecycle`, `TunnelOriginClass`, `TunnelStrength`,
  `TunnelOperational.swift`.
- **Association operational axes (declared in Tier 1 nouns, indexed here):**
  `AssociationSignalSources` (OptionSet), `AssociationDecayClass`,
  `AssociationArity`: `AssociationOperational.swift`.
- **Proposal operational axes (declared in Tier 1 nouns, indexed here):**
  `ProposalKind`, `ProposalTargetObjectType`, `ProposalConfirmationSource`,
  `ProposalGeneratedByClass`, `ProposalConfidenceBucket`,
  `ProposalOperational.swift`.
- **LearnedReference operational axes (declared in Tier 1 nouns, indexed
  here):** `RefreshPolicy`, `DriftSeverity`, `LearnMode`,
  `LearnedReferenceSource`, `LearnedReferenceOperational.swift`.
- **Dataset handle types (MX-TAB-4):** `DatasetColumnSummary` (column schema
  summary: `name: String`, `dataType: String`), `DatasetHandleContent` (JSON payload
  for `contentKind == .dataset` drawers: `datasetId: UUID`, `columns`, `rowCount`,
  `sourceDescription`, plus reserved `tableSignature`/`columnSignatures` for
  MX-TAB-5), and the module-level constant `datasetHandleEmbeddingModelID = "dataset-handle"`
  (sentinel that satisfies the non-empty embeddingModelID invariant for handle
  drawers, which carry no vector embedding): `DatasetHandle.swift`.
  `DatasetHandleContent.encode() throws -> String` / `decode(from:) throws`
  round-trip the JSON payload for `Drawer.content` storage.
  Rust: `pub struct DatasetColumnSummary`, `pub struct DatasetHandleContent` (serde
  `rename_all = "camelCase"`), `pub const DATASET_HANDLE_EMBEDDING_MODEL_ID`:
  `dataset_handle.rs`.
- **Vocabulary gate (estate write-gate arming):** `LocusKitVocabulary`, a `public enum`
  namespace (`LocusKitVocabulary.swift`) that declares two members:
  `public static let unionSlots: Set<FieldSlot>`, the operational and provenance field
  slots for drawer estates, with their legal value sets per cookbook §2.4 / §2.5
  (12 slots covering `capture_channel`, `content_kind` including the MX-TAB-3 `.dataset`
  raw 7, `feature_flags`, `state_extension`, `lineage_clustering`, `source_type`, `channel`,
  `prov_capture_channel`, `confirmation`, `confidence`, `sensitivity_at_capture`,
  `enrichment_status`). The adjective-bitmap slots (state / sensitivity / exportability / trust)
  are substrate-owned and supplied by the `AuditGate` itself: `LocusKitVocabulary` declares
  only the consumer operational and provenance slots.
  `public static func frozen() -> Result<Vocabulary, VocabularyError>`: freezes `unionSlots`
  via `VocabularyValidator.freeze`; called at estate open to arm the `AuditGate` before any
  write is admitted. Static and known-valid; always succeeds.
  Rust: module `vocabulary` in `vocabulary.rs`, `pub fn union_slots() -> Vec<FieldSlot>` and
  `pub fn frozen() -> Result<Vocabulary, VocabularyError>` (free functions; Swift-enum-namespace /
  Rust free-fn module sanctioned shape). Both legs carry identical slot declarations and legal
  value sets; the gate uses `union_slots()` / `frozen()` identically at estate open and per-write
  validation time.
- **Default wings (estate provisioning):** `DefaultWings.swift` (module-level public constants
  and a struct used at estate provision time:
  `public let defaultWingName: String = "Agentic Memory"`) the default wing for `capture`
  when no explicit wing is supplied; all new captures without an explicit wing land here.
  `public let hintRoom: String = "AI_Charter_Hint"`: room name for per-wing hint drawers.
  `public let hintUDCCode: String = "001"`: UDC class code stamped on hint drawers.
  `public let hintAddedBy: String = "estate-provision"`, actor string for hint drawer
  provenance (recorded for provenance only, no code branches on this value).
  `public struct WingDefinition: Sendable, Equatable { name: String; hint: String }`: a wing
  name paired with its hint text.
  `public let defaultWings: [WingDefinition]`: the seven wings seeded at estate provision
  (`"Agentic Memory"`, `"User Canon"`, `"Source Corpus"`, `"Personal"`, `"Professional"`,
  `"Projects"`, `"Temp"`). These are suggestions, not a fixed schema; the AI may create any
  additional wing; nothing enforces this set as complete.
  Rust: `default_wings.rs`, `pub const DEFAULT_WING_NAME: &str`, `pub struct WingDefinition
  { name: &'static str, hint: &'static str }`, `pub const DEFAULT_WINGS: &[WingDefinition]`.
  Hint text is verbatim-identical in both ports.
- **Taxonomy summaries:** `WingSummary`, `RoomSummary` (computed
  `GROUP BY` projections; no wings/rooms table): `Summaries.swift`.
- **Rust-only helper shapes:** `BitmapAuditPair`, `RoomBundle`,
  `RoomLevelEntry`, `InMemoryDrawerStore`, present in the Rust version where
  the Swift version keeps the equivalent internal (SPEC, Out of scope: the cross-version shape contract).

## § 3: Public functions

The principal Tier-1 entry points are the `Estate` verb and history methods
(§ 2) (`capture`, `recall`, `withdraw`, `auditTrail`, `bitmapState`) plus
the lifecycle `open` / `create` / `close`. Standalone functions:

```swift
LatticeAnchor.udc(_ code: String) -> LatticeAnchor
// BitmapOps (Tier 2 helpers):
andMask(_ bitmap: Int64, mask: Int64, expected: Int64) -> Bool
thresholdCompare(_ bitmap: Int64, mask: Int64, shift: Int, op: ThresholdOp, value: Int64) -> Bool
shiftExtract(_ bitmap: Int64, shift: Int, mask: Int64) -> Int64
```

## § 4: Errors

The behavioral meaning of each case is in SPEC, Error model.

```swift
public enum LocusKitError: Error, Sendable, Equatable {
    case databaseUnavailable(String)
    case drawerNotFound(id: String)
    case tunnelNotFound(id: String)
    case diaryEntryNotFound(id: String)
    case recallTraceItemNotFound(id: String)
    case sqliteError(String)
    case schemaTooNew(found: Int, expected: Int)
    case invalidContent(String)
    case disciplineViolation(from: Int, to: Int, reason: String)
    case corruptStoredValue(table: String, column: String, storedText: String)
    case notSupported(String)
    // A dataset handle exists for `datasetId` but its state is in cluster B
    // (withdrawn/superseded/decayed/expired). Thrown by
    // Estate.resolveActiveDatasetHandle(datasetId:) (MX-TAB-4).
    case withdrawnDatasetHandle(datasetId: UUID)
    // The tunnel left `.proposed` since the caller's read; a stale model-review
    // write was refused (DrawerStore.stampTunnelReview).
    case tunnelNoLongerProposed(id: String)
    // The store's HLC generator is at the top of its range (R-295); a verb
    // that draws a stamp from it writes nothing.
    case hlcCounterExhausted
}
public enum EstateError: Error, Sendable, Equatable, CustomStringConvertible {
    case substrateUnavailable(String)
    case manifestMismatch(key: String, found: String, expected: String)
    case emptyOwnerIdentifier
    case keychainError(status: Int32)          // Swift only: KeychainEstateIdentityKeyStore
    case identityKeyExists(estateID: UUID)     // exclusive store refused an existing key
    case identityKeyUnavailable(estateID: UUID, reason: IdentityKeyUnavailableReason)
}
public enum IdentityKeyUnavailableReason: Sendable, Equatable {
    case notFederating                         // opened without federation, or frozen
    case absent                                // manifest public key present, no stored private key
    case mismatch(manifestPublicKey: String, storedPublicKey: String)
}
```
**Rust:** `pub enum LocusKitError` (`error.rs`) and `pub enum EstateError`
(`estate_types.rs`) carry the same cases in UpperCamel. `corruptStoredValue` ↔
`CorruptStoredValue { table, column, stored_text }`; `notSupported` ↔
`NotSupported`; `withdrawnDatasetHandle` ↔ `WithdrawnDatasetHandle { dataset_id:
Uuid }`; `tunnelNoLongerProposed` ↔ `TunnelNoLongerProposed { id }`;
`hlcCounterExhausted` ↔ `HlcCounterExhausted`. The ports
differ in these places. Rust `EstateError` has no `keychainError` (the Keychain
store is Swift only). Rust `EstateError` adds `IdentityKeyStore(String)` (a
store operation failed or refused an unsafe entry; the message names the path
and cause, never key bytes) and `IdentityFolderRequired` (a federating open of a
durable backend with no identity folder). Swift has no twin for either: its
Keychain failures surface as `keychainError(status:)`, and Swift never needs a
caller-supplied folder. `IdentityKeyExists { estate_id }` and
`IdentityKeyUnavailable { estate_id, reason }` are twins of the Swift identity
cases, with identical texts (see "Identity key custody"). `EstateError` text is
the same in both ports for every case with a twin; `keychainError` is Swift-only,
and `IdentityKeyStore` and `IdentityFolderRequired` are Rust-only. Rust `LocusKitError`
adds
`CanonicalPayloadNeedsUpgrade(String)`, the twin of Swift
`FactQueryError.canonicalPayloadNeedsUpgrade` with the same message. Rust
`LocusKitError` also adds `Storage(StorageError)`: a PersistenceKit storage call
failed, and its `StorageError` is carried unchanged. The caller reads its case:
`PoolExhausted` is contention, `BackendUnavailable` is unavailable, and
`TransactionConflict` is a storage conflict. A LocusKit verb that returns
`LocusKitError` never reports a gate refusal as `Storage`: it is
`InvalidContent` or `DisciplineViolation` (LOCUSKIT_SPEC § 6). The exception
is the `StorageResult` surfaces (`fact_source_regrade::apply` at the inbound
sync seam, `backfill_lax` / `backfill_accepted` in the upgrade): they report a
fact re-grade refusal as `StorageError::ConstraintViolation` ("fact re-grade
rejected for <id>: …"), where Swift throws `invalidContent` with that text.
The Rust Display text is `DatabaseUnavailable: <the StorageError's Display text>`. Swift has no such
case: its untyped `throws` passes the `StorageError` itself through, with its
own text. Rust `DatabaseUnavailable(String)` keeps the causes that are not a
storage call: no storage attached, a poisoned lock, a trait default, a
LocusKit transaction block that produced no result. `LocusKitError` stays
`PartialEq + Eq`.

#### Identity key custody (R-219)

The federation identity's private key is never in the manifest. It lives
behind an identity key store keyed by estate UUID; the manifest holds only the
public key. The identity step (adopt, match, store-then-publish) is the same in
both ports and is specified in LOCUSKIT_SPEC § B-17.

**Rust** (`estate_identity_key_store.rs`, `estate.rs`):

```rust
pub trait EstateIdentityKeyStore: Send + Sync {
    fn load_private_key(&self, estate_id: Uuid) -> Result<Option<SigningKey>, EstateError>;
    fn store_private_key(&self, key: &SigningKey, estate_id: Uuid) -> Result<(), EstateError>;
    fn delete_private_key(&self, estate_id: Uuid) -> Result<(), EstateError>;
}
impl FileEstateIdentityKeyStore { pub fn new(identity_folder: PathBuf) -> Self }
impl InMemoryEstateIdentityKeyStore { pub fn new() -> Self }
```

- `load_private_key` never creates anything: an absent folder or file is
  `Ok(None)`. `store_private_key` never overwrites: an existing key is
  `Err(IdentityKeyExists { .. })`. `delete_private_key` is idempotent: an absent
  key is `Ok(())`. Before deleting anything, the file store inspects the key
  entry and every matching temp; a non-regular key entry or temp (including a
  directory or symbolic link) is refused with `IdentityKeyStore`, and nothing
  is removed.
- `FileEstateIdentityKeyStore` keeps one file per estate,
  `<identity folder>/<estate UUID>.key`, exactly 32 bytes (the Ed25519 seed).
  It publishes the key atomically: the seed goes to an exclusive-create temp
  `.<estate UUID>.key.<16 lowercase hex>.tmp` at mode 0600 and is fsynced, then
  a hard link publishes it as `<estate UUID>.key`, which never replaces an
  existing file (`IdentityKeyExists`). The temp is unlinked; the folder is
  fsynced on Unix only (no folder fsync on Windows). Only the temp-then-hard-link
  publish is shared with ESTATEENCRYPTION_SPEC § 8.3; the identity key store has
  no exclusive-create fallback. If the folder's filesystem cannot hold a hard
  link, the store fails with `IdentityKeyStore`, so the federating open fails.
  A reader never sees a short key file, and a failed write before the hard
  link leaves no key file. If the hard link succeeds but unlinking the temp or
  fsyncing the folder then fails, the store returns an error with the full key
  already live at `<estate UUID>.key`, so the federating open fails; the next
  federating open finds that stored key and, because the manifest has no
  public key yet, adopts it and writes its public half rather than minting a
  new key (a stored key is adopted, never re-minted or overwritten).
  `load_private_key` reads only `<estate UUID>.key`, and `delete_private_key`
  also removes temps a crash left behind. The other custody rules (0700
  leaf-only folder, `O_NOFOLLOW` load with an inode check, non-regular entries
  and wrong lengths refused, Windows inherits the folder ACL, no backup, never
  logged) are LOCUSKIT_SPEC § B-17.
- Host: the host supplies the identity folder and passes one whose parent the
  user owns. The folder checks guard only the folder itself, not its ancestors.
  LocusKit never derives the folder.
- `InMemoryEstateIdentityKeyStore` holds keys in process memory and serves
  in-memory backends.
- First federating open, race: when the store refuses with `IdentityKeyExists`,
  the open reloads the store, adopts the key it finds, and publishes that key's
  public half. If the reload returns nothing, the open fails with
  `IdentityKeyUnavailable` (reason `Absent`) before any public key is written.
  Contrast a manifest that already holds a public key with no stored key: the
  estate opens and only `signing_key()` throws.
- `IdentityPosture` is the posture of one open. It is Rust only:

```rust
#[derive(Clone)]
pub enum IdentityPosture {
    Off,                                                  // never touches a key store
    Federating { identity_folder: Option<PathBuf> },      // store chosen from the backend
    FederatingWithStore(Arc<dyn EstateIdentityKeyStore>), // explicit store (tests; served-from-memory estates)
}
```

  Its hand-written `Debug` prints `FederatingWithStore(..)` and never store
  contents. For `Federating`, an in-memory backend gets
  `InMemoryEstateIdentityKeyStore` and any folder passed is ignored; any other
  backend, or a store that exposes no backend, gets `FileEstateIdentityKeyStore`
  over the folder; a durable backend with no folder is `IdentityFolderRequired`.
  `FederatingWithStore` uses the store given.
- `Estate::open(store, owner)` is unchanged and is `IdentityPosture::Off`.
- `Estate::open_with_federation(store, owner, identity_posture: IdentityPosture)`
  replaces the `federate: bool` form.
- `Estate::open_with_policy(store, owner, identity_posture: IdentityPosture, frozen: bool)`
  replaces the `federate: bool` form. A frozen open and `Off` make zero
  key-store calls.
- `Estate::signing_key(&self) -> Result<SigningKey, EstateError>` returns a clone
  of the cached key. `SigningKey` (ed25519-dalek 2; zeroized on drop) is
  re-exported from `locus_kit` (`pub use ed25519_dalek::SigningKey;`) so a
  consumer without a dalek dependency, such as GeniusLocusKit, can name it.
- Rust `EstateError` additions: `IdentityKeyStore(String)`,
  `IdentityFolderRequired`, `IdentityKeyExists { estate_id: uuid::Uuid }`,
  `IdentityKeyUnavailable { estate_id: uuid::Uuid, reason: IdentityKeyUnavailableReason }`.
  Rust `IdentityKeyUnavailableReason` is `NotFederating`, `Absent`, and
  `Mismatch { manifest_public_key: String, stored_public_key: String }`.
  Public keys are base64 STANDARD.

**Swift** (`EstateIdentityKeyStore.swift`, `Estate.swift`, `EstateError.swift`):

- `Estate.open` takes trailing defaulted parameters `frozen` and `fingerprintStorage`, then a
  required `now`; calls written against `open(storage:owner:identityKeyStore:federate:)` must
  add `now:`. `identityKeyStore` defaults to the Keychain store for a durable backend and to
  `InMemoryEstateIdentityKeyStore` for an in-memory backend.
- `EstateIdentityKeyStore.storePrivateKey` never overwrites. A Keychain
  `errSecDuplicateItem` and an existing in-memory key both throw
  `EstateError.identityKeyExists(estateID:)`.
- `public func signingKey() throws -> Curve25519.Signing.PrivateKey` on `Estate`
  replaces the removed `retrievePrivateSigningKeyData() -> Data?`. It throws
  `identityKeyUnavailable(estateID:reason:)` with `notFederating`, `absent`, or
  `mismatch(manifestPublicKey:storedPublicKey:)`.
- Swift has no `identityKeyStore(String)` and no `identityFolderRequired` case.
  Keychain failures keep `keychainError(status:)`.

**Posture asymmetry (R-14).** `IdentityPosture` and the file store are Rust only.
Swift keeps `federate: Bool` and `identityKeyStore:`. This is the one deliberate
shape difference in the identity surface; the logic and the message texts are
identical.

**Message texts** (identical in both ports; keys are base64 STANDARD):

| Error | Text |
|-------|------|
| `SubstrateUnavailable` / `substrateUnavailable` | `SubstrateUnavailable: <msg>` |
| `ManifestMismatch` / `manifestMismatch` | `ManifestMismatch: key='<key>' found='<found>' expected='<expected>'` |
| `EmptyOwnerIdentifier` / `emptyOwnerIdentifier` | `EmptyOwnerIdentifier` |
| `IdentityKeyExists` / `identityKeyExists` | `estate <uuid> already has a stored identity key` |
| `IdentityKeyUnavailable` / `identityKeyUnavailable`, `NotFederating` | `estate <uuid> was opened without federation; it has no signing identity` |
| `IdentityKeyUnavailable` / `identityKeyUnavailable`, `Absent` | `estate <uuid> has no identity key in its key store` |
| `IdentityKeyUnavailable` / `identityKeyUnavailable`, `Mismatch` | `estate <uuid> identity key does not match the manifest ed25519_public_key (manifest <b64>, stored <b64>)` |
| `IdentityFolderRequired` (Rust) | `federating open of a durable estate requires an identity folder` |

Other public error enums: `FactQueryError` (Swift; `invalidQuery`,
`invalidCursor`, `cursorExpired`, `canonicalPayloadNeedsUpgrade`),
`LocusInventorySnapshotError` (Swift) ↔ `InventorySnapshotDecodeError` (Rust),
`FactDerivationBindingError` (Swift, `sourceChanged`) and
`SensitivityRetractionError` (Swift and Rust).
Meaning: SPEC, Error model.

**Manifest `estate_uuid` classification at open.** Opening a `DrawerStore`
(Swift) / `DrawerStoreCore` (Rust) resolves the store's stamping identity
and HLC maker node id from the manifest `estate_uuid` value. Three outcomes,
mutually exclusive: an absent value and a corrupt value are NOT conflated:

| Manifest `estate_uuid` | Outcome |
|---|---|
| Absent (row never written: fresh estate) | Legitimate: a fresh identity is minted and the maker node id is `0`. No error. |
| Present and parses as a UUID | The persisted identity is used; maker node id = `FNV-1a-32(rawText) & 0x7FFF_FFFF`. |
| Present but non-parseable (data corruption) | Fail loud: `corruptStoredValue(table: "manifest", column: "estate_uuid", storedText:)` / Rust `CorruptStoredValue`. Never collapses to node `0` or a random UUID. |

The maker node id is hashed from the raw stored text (not the re-serialised
UUID) so both ports derive byte-identical ids. Both ports enforce this
identically (Swift `DrawerStore.classifyEstateUuid`, Rust
`DrawerStoreCore::classify_estate_uuid`).

## § 5: Conformance test entry points

**Swift:**

```
make test-one DIR=packages/kits/LocusKit
```

(Unit test targets: `LocusKitTests`, `LocusKitEstateFixtureTests`; with
`GROUP=integration` or `GROUP=validation` on the same make line, the run takes
`LocusKitIntegrationTests` or `LocusKitValidationTests` instead. The telemetry
suite is `Tests/LocusKitTests/LocusKitTelemetryTests.swift`.)

**Rust:**

```
make test-one DIR=packages/kits/LocusKit/rust
```

(The in-crate unit tests plus the unit program `tests/main.rs`,
whose modules include the `DrawerStore` contract tests, the telemetry gate
`locuskit_telemetry_tests.rs` and the conformance suites. `GROUP=integration` or `GROUP=validation` on the same
make line runs the `integration` or `validation` program instead.)

**Shared vectors** (`Tests/Conformance/`, read by both ports):

| Vector | Swift | Rust |
|---|---|---|
| `canonical_payload_v1.json` | `CanonicalPayloadConformanceTests.swift` | `rust/tests/canonical_payload_conformance.rs` |
| `drawer_fingerprint_v1.json` | `DrawerFingerprintConformanceTests.swift` | `rust/tests/drawer_fingerprint_conformance.rs` |
| `json_float_parse_v1.json` | `JSONFloatParseConformanceTests.swift` | `rust/tests/json_float_parse_conformance.rs` |
| `sensitivity_ceiling_v1.json` | `SensitivityCeilingConformanceTests.swift` | `rust/tests/sensitivity_ceiling_conformance.rs` |

## § 6: Examples

```swift
import LocusKit
import PersistenceKit

let storage = try await SQLiteStorage(/* … */)            // caller builds the backend (I-10)
let estate = try await Estate.create(storage: storage,
                                     owner: OwnerCredentials(ownerIdentifier: "icloud:owner"),
                                     now: Date())

// Capture — validated, then written; bitmaps assembled from named slots.
let drawer = try await estate.capture(CaptureFrame(
    content: "Organic chemistry covers carbon compounds.",
    channel: .typed,
    room: "chemistry",
    latticeAnchor: .udc("547"),                            // udcCode required (I-5)
    addedBy: "owner",
    embeddingModelID: "text-embedding-3-small"),           // required (I-4)
    now: Date())                                           // required (S-282): the caller's instant

// Recall — implicit-AND filter chain; defaults to currently-believed,
// trustworthy, and within the Normal tier (≤ .elevated) when those axes
// are unspecified (B-4, B-4.1). Confirmation is explicit: add
// `.userConfirmed` when the caller wants only user-vouched rows.
// Restricted and secret drawers require an explicit sensitivity
// constraint to surface.
let stream = await estate.recall(RecallFrame(
    filterChain: [.inRoom("chemistry"), .latticeUnder(udcPrefix: "54")],
    hydrationLevel: .structured,
    ordering: .byEventTimeDesc))
for await page in stream {                                 // first page synchronous; final page isLast (B-5)
    for row in page.rows { print(row.content) }
}

// History — reconstruct a row's bitmaps as they stood in the past (B-9).
let past = try await estate.bitmapState(rowID: drawer.id, at: someEarlierDate)
```

## § 7: Swift/Rust Concordance

This section tracks schema-level parity between the Swift and Rust ports.
"Present" means the table or symbol is declared in both ports and produces
bit-identical DDL. Gaps are tracked until resolved.

| Element | Swift | Rust | Status | Notes |
|---------|-------|------|--------|-------|
| `drawers` table | `LocusKitSchema.drawersTable` (LocusKitSchema+DrawersTable.swift) | `drawers_table()` (schema/drawers_table.rs) | Present | Generated columns and indices match; `ssc_facts` + the subject trio match (pinned by `drawers_column_set` and the GLK composite layout-signature fixture) |
| `tunnels` table | `LocusKitSchema.tunnelsTable` (LocusKitSchema+TunnelsTable.swift) | `tunnels_table()` (schema/tunnels_table.rs) | Present | `kind_id` default 1 matches |
| `diary` table | `LocusKitSchema.diaryTable` (LocusKitSchema+DiaryTable.swift) | `diary_table()` (schema/diary_table.rs) | Present | |
| `manifest` table | `LocusKitSchema.manifestTable` (LocusKitSchema+ManifestTable.swift) | `manifest_table()` (schema/manifest_table.rs) | Present | |
| `kg_facts` table | `LocusKitSchema.kgFactsTable` (LocusKitSchema+KGFactsTable.swift) | `kg_facts_table()` (schema/kg_facts_table.rs) | Present | `g_state_cluster` generated column matches |
| `proposals` table | `LocusKitSchema.proposalsTable` (LocusKitSchema+ProposalsTable.swift) | `proposals_table()` (schema/proposals_table.rs) | Present | `candidateState` bitmap + lattice anchor columns match |
| `associations` table | `LocusKitSchema.associationsTable` (LocusKitSchema+AssociationsTable.swift) | `associations_table()` (schema/associations_table.rs) | Present | |
| `learned_references` table | `LocusKitSchema.learnedReferencesTable` (LocusKitSchema+LearnedReferencesTable.swift) | `learned_references_table()` (schema/learned_references_table.rs) | Present | |
| `node_bundles` table | `LocusKitSchema.nodeBundlesTable` (LocusKitSchema+NodeBundlesTable.swift) | `node_bundles_table()` (schema/node_bundles_table.rs) | Present | Three-part composite PK matches |
| `container_fingerprints` table | `LocusKitSchema.containerFingerprintsTable` (LocusKitSchema+ContainerFingerprintsTable.swift) | `container_fingerprints_table()` (schema/container_fingerprints_table.rs) | Present | |
| `recall_trace` table | `LocusKitSchema.recallTraceTable` (LocusKitSchema+RecallTraceTable.swift) | `recall_trace_table()` (schema/recall_trace_table.rs) | Present | `score` REAL nullable matches |
| `keys` table | `LocusKitSchema.keysTable` | `keys_table()` | Present | key_id TEXT PK, algorithm TEXT, wrapped BLOB, created_at TIMESTAMP (ISO8601), ext JSON nullable (the forward-compatible ext-slot contract forward-compat slot, schema v2); no bitmap columns; no generated columns |
| `source_catalog` table | `LocusKitSchema.sourceCatalogTable` (LocusKitSchema+SourceCatalogTable.swift) | `source_catalog_table()` (schema/source_catalog_table.rs) | Declared in both (DDL not compared in 3.81.0) | |
| `nodes` table | `LocusKitSchema.nodesTable` (LocusKitSchema+NodesTable.swift) | `nodes_table()` (schema/nodes_table.rs) | Declared in both (DDL not compared in 3.81.0) | |
| `erasure_ledger` table | `ErasureLedgerSchema.ledgerTable` (PersistenceKit, ErasureLedgerSchema.swift) | `erasure_ledger_table()` (schema/erasure_ledger_table.rs) | Declared in both (DDL not compared in 3.81.0) | Swift takes PersistenceKit's declaration; Rust declares it in `schema/erasure_ledger_table.rs`. The inbound seam reads it to refuse a write to an erased drawer and records a peer's erase in it (3.82.0, § Inbound sync seam: a drawer erased here) |
| `snapshot_registry` / `snapshot_attestations` tables | `SnapshotSchema.registryTable` / `.attestationsTable` (PersistenceKit, SnapshotSchema.swift) | `persistence_kit::snapshot_registry::registry_table_declaration()` / `attestations_table_declaration()` (PersistenceKit, snapshot_registry/attestations_table_declaration.rs) | Shared: PersistenceKit declarations in both ports | Swift and Rust both take PersistenceKit's declarations; LocusKit declares neither table. The v24 → v25 hop adds `physical_time`, `logical_count` and `node_id` to an existing registry. |
| `encoder_models` table | `LocusKitSchema.encoderModelsTable` (LocusKitSchema+EncoderModelsTable.swift) | `encoder_models_table()` (schema/encoder_models_table.rs) | Declared in both (DDL not compared in 3.81.0) | v19 |
| `fact_extractor_models` table | `LocusKitSchema.factExtractorModelsTable` (LocusKitSchema+FactExtractorModelsTable.swift) | `fact_extractor_models_table()` (schema/fact_extractor_models_table.rs) | Declared in both (DDL not compared in 3.81.0) | v20 |

**Date storage invariant:** all `timestamp` / `created_at` / `filedAt` columns use
`ColumnType::Timestamp` in Rust (emitted as TEXT ISO8601 by PersistenceKit backends),
matching Swift's `.timestamp(...)`: never REAL (Unix timestamp).

**Schema version:** both ports declare `version = 25` (`LocusKitSchema.version`
↔ `SCHEMA_VERSION`, pinned by Rust `schema_version_is_twenty_five_with_snapshot_hlc_hop`
and Swift `schemaVersionIsTwentyFiveWithSnapshotHLCHop`).
The base declaration carries every column fresh (`eventTime` NOT NULL); the
migration ladder is SEVEN entries: v10 → v19, v19 → v20, v20 → v21, v21 → v22,
v22 → v23, v23 → v24 and v24 → v25. The first hop applies the deltas that survive at 19
(`operationalAND`, the subject trio, the kg_facts identity trio,
`idx_drawers_filedAt`, the recall_trace attribution trio, `encoder_models`,
`ssc_facts`) and never the v16–v18 adornment or distilled objects. The second
hop adds the twelve kg_facts evidence and projection columns and creates
`fact_extractor_models`. The third adds the nullable
`kg_facts.derivation_result_id`; the fourth adds `kg_facts.template_bitmap`
(ADR-037). The fifth repairs a NULL `eventTime` with the row's `filedAt`
(`LocusKitSchema.eventTimeRepairSQL` / `EVENT_TIME_REPAIR_SQL`), rebuilds
`drawers` to the NOT NULL declaration (`SchemaOperation.rebuildTable` /
`RebuildTable`) and adds `idx_drawers_eventTime`. The sixth drops
`idx_drawers_span_debt`, `idx_kg_facts_vector_debt` and
`idx_kg_facts_vector_holders`, in that order (`SchemaOperation.dropIndex` /
`DropIndex`, `DROP INDEX IF EXISTS`); on a fresh estate it is a no-op. The seventh
adds `snapshot_registry.physical_time`, `logical_count` and `node_id` (`.int`, not null,
default 0, in that order; `SchemaOperation.addColumn` / `AddColumn`) with no backfill: a
row written before the hop reads 0 in each. Populated
estates exist at 10 (CE 1.0.35/1.0.37), 19, 20, 21, 22, 23 and 24; `upgradePath(storedVersion:)` /
`upgrade_path` refuses everything else before the schema opens. The per-version history is the `LocusKitSchema.version`
doc comment in both ports.

**Byte-order indices:** `LocusKitSchema.indices` / `schema::indices` declares four
indices with `collation: .byteOrder` / `IndexCollation::ByteOrder`:
`idx_drawers_span_debt_bytes` (`drawers`: `tombstonedAt`, `id`; partial on the
span-index-debt predicate), `idx_kg_facts_vector_debt_bytes` (`kg_facts`: `id`;
partial on the fact-vector-debt predicate), `idx_kg_facts_vector_holders_bytes`
(`kg_facts`: `g_state_cluster`, `id`; partial on the retired-holder predicate)
and `idx_drawers_active_id_bytes` (`drawers`: `id`; partial on `tombstonedAt IS
NULL`). `idx_drawers_span_debt`, `idx_kg_facts_vector_debt` and
`idx_kg_facts_vector_holders` are no longer declared; `idx_drawers_span_debt_count`
and `idx_kg_facts_vector_debt_count` are unchanged. The v23 → v24 hop drops the
uncollated `idx_drawers_span_debt`, `idx_kg_facts_vector_debt` and
`idx_kg_facts_vector_holders` from an upgraded estate.

### Public type surface: concept-level concordance

One row per public concept. Each Swift symbol and Rust symbol is a real
top-level declaration found in source; the file named is the declaration
site (line numbers are not cited: they move with every edit). **Visibility** is the actual visibility of both sides. **Shape rule**
states how the two ports are allowed to differ. **Test/vector binding** names
the conformance/parity test that proves Swift==Rust for the concept (the
LP0 vector pair `LocusKitVectorsTests.swift` ↔ `rust/tests/lp0_vectors.rs`
exercises the entity lifecycles end to end; the three bitmap-conformance
pairs prove the adjective/operational/provenance enum encodings byte-for-byte).

Recurring sanctioned shapes:
- **Swift-enum-namespace / Rust free-fn module**: Swift uses a caseless
  `public enum` as a namespace for `static func`s; Rust has no namespace-type
  idiom and uses a `pub mod` of `pub fn`s. The Swift type exists; the Rust
  counterpart is the module's functions (free functions are out of the audit's
  type scope by design). Both ports implement the concept.
- **Swift nested / Rust flat**: a type Swift nests inside its owning
  store/stream is declared flat at module top level in Rust.
- **Swift tuple / Rust named struct**: a method that returns an anonymous
  labelled tuple in Swift returns a named `pub struct` in Rust.

#### Entities (nouns)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Drawer | `Drawer` (Drawer.swift) | `Drawer` (drawer.rs) | public / pub | identical | `LocusKitVectorsTests.swift` ↔ `lp0_vectors/vector_files.rs::lp0_drawer_lifecycle` | Confirmed |
| Tunnel | `Tunnel` (Tunnel.swift) | `Tunnel` (tunnel.rs) | public / pub | identical | `LocusKitVectorsTests.swift` ↔ `lp0_vectors/vector_files.rs::lp0_tunnel_traverse` | Confirmed |
| KG fact | `KGFact` (KGFact.swift) | `KGFact` (kg_fact.rs) | public / pub | identical | `LocusKitVectorsTests.swift` ↔ `lp0_vectors/vector_files.rs::lp0_kgfact_temporal` | Confirmed |
| Diary entry | `DiaryEntry` (DiaryEntry.swift) | `DiaryEntry` (diary_entry.rs) | public / pub | identical | `DiaryEntryTests.swift` (structural; same columns as `diary_table`) | Confirmed |
| Proposal | `Proposal` (Proposal.swift) | `Proposal` (proposal.rs) | public / pub | identical | `ProposalTests.swift` ↔ `proposal_tests.rs` | Confirmed |
| Association | `Association` (Association.swift) | `Association` (association.rs) | public / pub | identical | `AssociationTests.swift` ↔ `association_tests.rs` | Confirmed |
| Learned reference | `LearnedReference` (LearnedReference.swift) | `LearnedReference` (learned_reference.rs) | public / pub | identical | `LearnedReferenceTests.swift` ↔ `learned_reference_tests.rs` | Confirmed |
| Container fingerprint | `ContainerFingerprint` (ContainerFingerprintStore.swift) | `ContainerFingerprint` (container_fingerprint_store.rs) | public / pub | identical | `ContainerFingerprintStoreTests.swift` | Confirmed |
| Tree node | `Node` (Node.swift, `public struct`) | `Node` (node.rs, `pub struct`) | public / pub | identical; thirteen fields: `id`, `parentId`/`parent_id`, `displayName`/`display_name`, `lookupName`/`lookup_name`, `depth`, `lifecycle` (lifecycle-state bitmap, no-resurrection guard the node-integrity contract), `createdHlc`/`created_hlc`, `tombstonedHlc`/`tombstoned_hlc`, `tombstonedAt`/`tombstoned_at`, `merkleRoot`/`merkle_root`, `createdAt`/`created_at`, `updatedAt`/`updated_at`, `ext` (JSON forward-compat). `Date?` / `Option<i64>` for date fields: ISO8601-TEXT seam (sanctioned). | `NodeStoreTests.swift` ↔ `node_store/tests/` tests | Confirmed |
| Recall rating (tournament) | `RecallRating` `Sources/LocusKit/RecallRating.swift` | `RecallRating` `rust/src/recall_rating.rs` | `public` / `pub` | identical fields; Swift `updatedAt: Date` / Rust `updated_at: String` (ISO8601 TEXT as stored); store pair `upsertRecallRatings` / `upsert_recall_ratings`, `recallRatings(ids:)` (keyed dictionary) / `recall_ratings` (vector of found rows) | `DrawerStoreTests.swift` ; `drawer_store` tests | Confirmed |

#### Adjective enums (proved by `adjective_bitmap_conformance.rs`)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Lifecycle state | `State` (Adjectives.swift) | `State` (adjectives.rs) | public / pub | identical | `AdjectiveBitmapConformanceTests.swift` ↔ `adjective_bitmap_conformance/state.rs::state_raw_values_match_verification_table` | Confirmed |
| Trust | `Trust` (Adjectives.swift) | `Trust` (adjectives.rs) | public / pub | identical | `AdjectiveBitmapConformanceTests.swift` ↔ `adjective_bitmap_conformance.rs` | Confirmed |
| Adjective sensitivity | `AdjectiveSensitivity` (Adjectives.swift) | `AdjectiveSensitivity` (adjectives.rs) | public / pub | identical | `AdjectiveBitmapConformanceTests.swift` ↔ `adjective_bitmap_conformance.rs` | Confirmed |
| Adjective exportability | `AdjectiveExportability` (Adjectives.swift) | `AdjectiveExportability` (adjectives.rs) | public / pub | identical | `AdjectiveBitmapConformanceTests.swift` ↔ `adjective_bitmap_conformance.rs` | Confirmed |
| State cluster | `StateCluster` (Filter.swift) | `StateCluster` (filter.rs) | public / pub | identical | `StateTransitionTests.swift` | Confirmed |

#### Provenance enums (proved by `provenance_bitmap_conformance.rs`)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Source type | `SourceType` (Provenance.swift) | `SourceType` (provenance.rs) | public / pub | identical | `ProvenanceBitmapConformanceTests.swift` ↔ `provenance_bitmap_conformance.rs` | Confirmed |
| Channel | `Channel` (Provenance.swift) | `Channel` (provenance.rs) | public / pub | identical | `ProvenanceBitmapConformanceTests.swift` ↔ `provenance_bitmap_conformance.rs` | Confirmed |
| Confirmation | `Confirmation` (Provenance.swift) | `Confirmation` (provenance.rs) | public / pub | identical | `ProvenanceBitmapConformanceTests.swift` ↔ `provenance_bitmap_conformance.rs` | Confirmed |
| Confidence | `Confidence` (Provenance.swift) | `Confidence` (provenance.rs) | public / pub | identical | `ProvenanceBitmapConformanceTests.swift` ↔ `provenance_bitmap_conformance.rs` | Confirmed |
| Sensitivity | `Sensitivity` (Provenance.swift) | `Sensitivity` (provenance.rs) | public / pub | identical | `ProvenanceBitmapConformanceTests.swift` ↔ `provenance_bitmap_conformance.rs` | Confirmed |
| Sensitivity fail-closed decode | `Sensitivity.failClosed(raw:)` (Sensitivity+FailClosed.swift) | `Sensitivity::from_raw_fail_closed` (provenance/sensitivity_fail_closed.rs) | public / pub | identical (0/16/32/48 to themselves, every other raw to Secret) | `SensitivityFailClosedTests.swift` ↔ `provenance/tests/sensitivity.rs` | Confirmed |
| Sensitivity fail-closed decode of a provenance word | `Sensitivity.failClosed(provenance:)` (Sensitivity+FailClosedProvenance.swift) | `Sensitivity::from_provenance_fail_closed` (provenance/sensitivity_from_provenance_fail_closed.rs) | public / pub | identical (bits 30-35 extracted, then the raw rule: 0/16/32/48 to themselves, every other raw to Secret) | `SensitivityFailClosedProvenanceTests.swift` ↔ `provenance/tests/sensitivity_from_provenance.rs` | Confirmed |
| Enrichment status | `EnrichmentStatus` (Provenance.swift) | `EnrichmentStatus` (provenance.rs) | public / pub | identical | `ProvenanceBitmapConformanceTests.swift` ↔ `provenance_bitmap_conformance.rs` | Confirmed |

#### Operational enums / flag sets (proved by `operational_bitmap_conformance.rs`)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Capture channel | `CaptureChannel` (DrawerOperational.swift) | `CaptureChannel` (drawer_operational.rs) | public / pub | identical | `OperationalBitmapConformanceTests.swift` ↔ `operational_bitmap_conformance.rs` | Confirmed |
| Content kind | `ContentKind` (DrawerOperational.swift) | `ContentKind` (drawer_operational.rs) | public / pub | identical | `OperationalBitmapConformanceTests.swift` ↔ `operational_bitmap_conformance.rs` | Confirmed |
| Drawer feature flags | `DrawerFeatureFlags` (DrawerOperational.swift) | `DrawerFeatureFlags` (drawer_operational.rs) | public / pub | Swift `OptionSet` struct / Rust ZST struct of `const` bit masks (idiomatic; same bit layout). Bit 26 (`isAnomalous` / `IS_ANOMALOUS`) is the low-cohesion outlier flag (INTERFACE, Anomalous-flag write primitive); `Drawer.isAnomalous` / `is_anomalous()` reads bit 26 of `operationalBitmap` directly (not via `featureFlags`, which covers bits 12–23 only). Set/cleared by the GeniusLocusKit anomaly-flag sweep; LocusKit write primitive `Estate.setAnomalousFlag`. | `OperationalBitmapConformanceTests.swift` ↔ `operational_bitmap_conformance.rs` (FIELD_MASK + per-bit table; `DrawerOperationalTests.swift` covers bit 26) | Confirmed |
| Tunnel kind | `TunnelKind` (TunnelOperational.swift) | `TunnelKind` (tunnel_operational.rs) | public / pub | identical | `TunnelKindTests.swift` ↔ `capture_tunnel_tests.rs` | Confirmed |
| Tunnel direction | `TunnelDirection` (TunnelOperational.swift) | `TunnelDirection` (tunnel_operational.rs) | public / pub | identical | `TunnelBitmapTests.swift` | Confirmed |
| Tunnel lifecycle | `TunnelLifecycle` (TunnelOperational.swift) | `TunnelLifecycle` (tunnel_operational.rs) | public / pub | identical | `TunnelBitmapTests.swift` | Confirmed |
| Tunnel origin class | `TunnelOriginClass` (TunnelOperational.swift) | `TunnelOriginClass` (tunnel_operational.rs) | public / pub | identical | `TunnelBitmapTests.swift` | Confirmed |
| Tunnel strength | `TunnelStrength` (TunnelOperational.swift) | `TunnelStrength` (tunnel_operational.rs) | public / pub | identical | `TunnelBitmapTests.swift` | Confirmed |
| Tunnel review bits | `Tunnel.isEndorsed` / `isContested` + `withEndorsed()` / `withContested()` (TunnelOperational.swift) | `Tunnel::is_endorsed` / `is_contested` + `with_endorsed()` / `with_contested()` (tunnel_operational.rs) | public / pub | bits 14 (endorsed) and 15 (contested) of `operationalBitmap`, computed accessors: no Bool stored properties (schema invariant). Endorsed = a model reviewer endorsed the proposed tunnel; contested = the ext ledger holds both a model endorsement and a model objection. | `TunnelBitmapTests.swift` ↔ `capture_tunnel_tests.rs` | Confirmed |
| Tunnel review ledger | `TunnelReviewLedger` (TunnelReviewLedger.swift) | `TunnelReviewLedger` (tunnel_review_ledger.rs) | public / pub | the `ext` column's review-ladder tenant: endorsements (one per distinct endorser, idempotent timestamp refresh), objections with reviewer identity, `reviewedBy` on every transition. Canonical byte-identical serialization across ports; unknown ext tenants preserved; corrupt ledgers fail loud (`invalidContent`). `parse` / `serialized` / `recordEndorsement` / `recordObjection` / `recordReview` / `distinctEndorserCount` / `isContestedEvidence` (snake_case in Rust). | `TunnelReviewLedgerTests.swift` ↔ `capture_tunnel_tests.rs` ledger block | Confirmed |
| Tunnel review write primitive | `Estate.getTunnel(id:)` + `Estate.stampTunnelReview(id:operationalBitmap:ext:)` (Estate+TunnelWrites.swift; store method DrawerStore+stampTunnelReview.swift) | `Estate::get_tunnel` + `DrawerStore::stamp_tunnel_review` (estate_verbs.rs / drawer_store.rs, all backends) | public / pub | one-update persistence of the review-ladder state (bitmap + ext ledger) behind the GLK endorse/object verbs; LocusKit owns the column, GLK owns the review policy. `respondToTunnel` additionally records `changedBy` into the ledger's `reviewedBy` on every accept/reject. | `TunnelReviewLedgerTests.swift` ↔ `capture_tunnel_tests.rs` (`respond_to_tunnel_records_reviewer_identity_in_ext`, unknown-tenant + corrupt-ext blocks) | Confirmed |
| Estate audit stamp | `DrawerStore.drawAuditStamp(nowMillis:) throws -> HLC` (DrawerStore+AuditStamp.swift) | `DrawerStore::draw_audit_stamp(&self, now_millis: i64) -> Result<HLC, LocusKitError>` (drawer_store.rs; Core draws, InMemory/SQLite/Postgres/`Arc<dyn DrawerStore>` forward) | public / pub | Swift `throws` / Rust `Result`: both fail with `hlcCounterExhausted` / `HlcCounterExhausted` on an exhausted generator; Rust Default: DatabaseUnavailable; LocusKit's Rust stores also fail on a poisoned generator lock. One stamp from the estate's drawer-store generator, a send (§ Estate audit stamp). | `DrawerStoreAuditStampTests.swift` ↔ `draw_audit_stamp_tests.rs` | Confirmed |
| Diary event class | `DiaryEventClass` (DiaryOperational.swift) | `DiaryEventClass` (diary_operational.rs) | public / pub | identical | `DiaryOperationalTests.swift` ↔ `diary_operational/tests.rs` | Confirmed |
| Diary severity | `DiarySeverity` (DiaryOperational.swift) | `DiarySeverity` (diary_operational.rs) | public / pub | identical | `DiaryOperationalTests.swift` | Confirmed |
| Diary actor class | `DiaryActorClass` (DiaryOperational.swift) | `DiaryActorClass` (diary_operational.rs) | public / pub | identical | `DiaryOperationalTests.swift` | Confirmed |
| Diary batch membership | `DiaryBatchMembership` (DiaryOperational.swift) | `DiaryBatchMembership` (diary_operational.rs) | public / pub | identical | `DiaryOperationalTests.swift` | Confirmed |
| KG extractor class | `KGExtractorClass` (KGExtractorClass.swift) | `KGExtractorClass` (kg_fact_operational.rs) | public / pub | identical | `KGFactTests.swift` ↔ `kg_fact_operational/tests.rs` | Confirmed |
| KG assertion kind | `KGAssertionKind` (KGAssertionKind.swift) | `KGAssertionKind` (kg_fact_operational.rs) | public / pub | identical | `KGFactTests.swift` | Confirmed |
| KG specificity | `KGSpecificity` (KGSpecificity.swift) | `KGSpecificity` (kg_fact_operational.rs) | public / pub | identical | `KGFactTests.swift` | Confirmed |
| KG confidence band | `KGConfidenceBand` (KGConfidenceBand.swift) | `KGConfidenceBand` (kg_fact_operational.rs) | public / pub | identical | `KGFactTests.swift` | Confirmed |
| Proposal kind | `ProposalKind` (ProposalOperational.swift) | `ProposalKind` (proposal_operational.rs) | public / pub | identical | `ProposalTests.swift` ↔ `proposal_tests.rs` | Confirmed |
| Proposal target object type | `ProposalTargetObjectType` (ProposalOperational.swift) | `ProposalTargetObjectType` (proposal_operational.rs) | public / pub | identical | `ProposalTests.swift` | Confirmed |
| Proposal confirmation source | `ProposalConfirmationSource` (ProposalOperational.swift) | `ProposalConfirmationSource` (proposal_operational.rs) | public / pub | identical | `ProposalTests.swift` | Confirmed |
| Proposal generated-by class | `ProposalGeneratedByClass` (ProposalOperational.swift) | `ProposalGeneratedByClass` (proposal_operational.rs) | public / pub | identical | `ProposalTests.swift` | Confirmed |
| Proposal confidence bucket | `ProposalConfidenceBucket` (ProposalOperational.swift) | `ProposalConfidenceBucket` (proposal_operational.rs) | public / pub | identical | `ProposalTests.swift` | Confirmed |
| Association signal sources | `AssociationSignalSources` (AssociationOperational.swift) | `AssociationSignalSources` (association_operational.rs) | public / pub | Swift `OptionSet` struct / Rust newtype `struct(i64)` (same bit layout) | `AssociationTests.swift` ↔ `association_tests.rs` | Confirmed |
| Association decay class | `AssociationDecayClass` (AssociationOperational.swift) | `AssociationDecayClass` (association_operational.rs) | public / pub | identical | `AssociationTests.swift` | Confirmed |
| Association arity | `AssociationArity` (AssociationOperational.swift) | `AssociationArity` (association_operational.rs) | public / pub | identical | `AssociationTests.swift` | Confirmed |
| Refresh policy | `RefreshPolicy` (LearnedReferenceOperational.swift) | `RefreshPolicy` (learned_reference.rs) | public / pub | identical | `LearnedReferenceTests.swift` ↔ `learned_reference_tests.rs` | Confirmed |
| Drift severity | `DriftSeverity` (LearnedReferenceOperational.swift) | `DriftSeverity` (learned_reference.rs) | public / pub | identical | `LearnedReferenceTests.swift` | Confirmed |
| Learn mode | `LearnMode` (LearnedReferenceOperational.swift) | `LearnMode` (learned_reference.rs) | public / pub | identical | `LearnedReferenceTests.swift` | Confirmed |
| Learned reference source | `LearnedReferenceSource` (LearnedReferenceOperational.swift) | `LearnedReferenceSource` (learned_reference.rs) | public / pub | identical | `LearnedReferenceTests.swift` | Confirmed |

#### Frames (verb argument bundles)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Capture frame | `CaptureFrame` (CaptureFrame.swift) | `CaptureFrame` (frames.rs) | public / pub | identical | `FrameTests.swift` ↔ `lp0_vectors.rs` (capture path) | Confirmed |
| Tunnel capture frame | `TunnelCaptureFrame` (TunnelCaptureFrame.swift) | `TunnelCaptureFrame` (frames.rs) | public / pub | identical | `CaptureTunnelTests.swift` ↔ `capture_tunnel_tests.rs` | Confirmed | carries `originClass` (bits 6–8) and `lifecycle` (bits 3–5, default `.active`); `.proposed` is the agent-derived review state reviewed via `Estate.respondToTunnel` / `Estate::respond_to_tunnel` (accept → `.active`, reject → `.withdrawn`; only `.proposed` is reviewable): `ProposedTunnelLifecycleTests.swift` tests ↔ `capture_tunnel_tests.rs` proposed-lifecycle block |
| Recall frame | `RecallFrame` (RecallFrame.swift) | `RecallFrame` (filter.rs) | public / pub | identical (different source file per port) | `RecallPaginationTests.swift` ↔ `lp0_vectors/vector_files.rs::lp0_recall_stream` | Confirmed |
| Mutation kind | `MutationKind` (MutationKind.swift) | `MutationKind` (frames.rs) | public / pub | identical | `MutateMutationKindTests.swift` | Confirmed |
| Learn frame | `LearnFrame` (LearnFrame.swift) | `LearnFrame` (frames.rs) | public / pub | identical | `FrameTests.swift` | Confirmed |
| Propose frame | `ProposeFrame` (ProposeFrame.swift) | `ProposeFrame` (frames.rs) | public / pub | identical | `FrameTests.swift`, `ProposeProvenanceTests.swift` ↔ `estate_verbs/tests/propose.rs::propose_*_provenance*` | Confirmed | carries `target`, `kind`, `justification`, plus three provenance axes `confirmation` (default `.human`), `generatedBy` (default `.dreamingDaemon`), `confidence` (default `.null`) wired into the proposal operational bitmap at bits 12–17 / 18–23 / 24–29; defaults reproduce the pre-wire bitmap byte-for-byte |
| Associate frame | `AssociateFrame` (AssociateFrame.swift) | `AssociateFrame` (frames.rs) | public / pub | identical | `FrameTests.swift` | Confirmed |
| Hydration level | `HydrationLevel` (HydrationLevel.swift) | `HydrationLevel` (filter.rs) | public / pub | identical (different source file per port) | `FrameTests.swift` | Confirmed |
| Ordering | `Ordering` (Ordering.swift) | `Ordering` (filter.rs) | public / pub | identical (different source file per port): 3 cases, byEventTimeDesc, byEventTimeAsc, byRoomAsc. byRelevanceDesc removed (no in-kit scoring signal; relevance ordering lives at GLK RecallDirector). | `RecallPaginationTests.swift` | Confirmed |
| Filter | `Filter` (Filter.swift, `public indirect enum`) | `Filter` (filter.rs) | public / pub | Swift `indirect enum` (recursive) / Rust `enum` with boxed recursion (same case set) | `RecallPaginationTests.swift` ↔ `lp0_vectors.rs` (filtered recall) | Confirmed |
| Threshold op | `ThresholdOp` (ThresholdOp.swift) | `ThresholdOp` (bitmap_ops.rs) | public / pub | identical | `BitmapOpsTests.swift` | Confirmed |

#### Identifier typealiases

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Row id | `RowID` (RowID.swift) | `RowID` (estate_types.rs) | public / pub | identical (`typealias`/`type` = String) | N/A (structural) | Confirmed |
| Lineage id | `LineageID` (Filter.swift, =UUID) | `LineageID` (filter.rs, =Uuid) | public / pub | identical alias; Swift `UUID` / Rust `Uuid` (platform UUID type) | `LineageTests.swift` | Confirmed |
| Wikidata QID | `WikidataQID` (Filter.swift) | `WikidataQID` (filter.rs) | public / pub | identical (alias = String) | N/A (structural) | Confirmed |
| Room id | `RoomID` (Filter.swift) | none: Rust passes `&str`/`String` directly at call sites; no port-level alias | public / (none) | Swift convenience alias (=String); Rust has no `type RoomID` alias | N/A (structural) | Confirmed |
| Wing id | `WingID` (Filter.swift) | none: Rust passes `&str`/`String` directly at call sites; no port-level alias | public / (none) | Swift convenience alias (=String); Rust has no `type WingID` alias | N/A (structural) | Confirmed |
| Provenance channel alias | `ProvenanceChannel` (Filter.swift, =`Channel`) | none: Rust references `Channel` directly | public / (none) | Swift convenience alias of `Channel`; the underlying `Channel` concept is concordant (see Provenance enums) | `ProvenanceBitmapConformanceTests.swift` (via `Channel`) | Confirmed |
| Feature flag alias | `FeatureFlag` (Filter.swift, =`DrawerFeatureFlags`) | none: Rust references `DrawerFeatureFlags` directly | public / (none) | Swift convenience alias of `DrawerFeatureFlags`; the underlying flag set is concordant (see Operational) | `OperationalBitmapConformanceTests.swift` (via `DrawerFeatureFlags`) | Confirmed |

#### Estate / store types

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Estate Interface | `Estate` (Estate.swift, `public actor`) | `Estate` (estate.rs, `pub struct`) | public / pub | Swift `actor` (async, compiler-serialized) / Rust `struct` (sync; no async runtime: sanctioned, cf. NeuronKit policy-store seam) | `EstateTests.swift` / `EstateVerbTests.swift` ↔ `lp0_vectors.rs` (`Estate::create`) | Confirmed |
| Owner credentials | `OwnerCredentials` (OwnerCredentials.swift) | `OwnerCredentials` (estate_types.rs) | public / pub | identical | `EstateTests.swift` | Confirmed |
| Lattice anchor | `LatticeAnchor` (LatticeAnchor.swift) | `LatticeAnchor` (estate_types.rs) | public / pub | identical | `LatticeAnchorTests.swift` | Confirmed |
| Estate error | `EstateError` (EstateError.swift) | `EstateError` (estate_types.rs) | public / pub | same case set except Swift-only `keychainError` (the Keychain store is Swift only; no Rust twin) and Rust-only `IdentityKeyStore(String)` and `IdentityFolderRequired` (no Swift twin; R-219), and Rust-only `Storage(persistence_kit::StorageError)`: `meta` and `set_meta` return it when the store fails with a storage error, so the caller can match its class, and every other failure there is `SubstrateUnavailable` (`estate/accessors.rs`, `storage_or_substrate`); Swift `meta(key:)` / `setMeta(key:value:)` throw the store's `StorageError` itself, so Swift needs no case; its Display text is the storage error's own; text identical for each shared case | `EstateTests.swift`, `EstateErrorTextTests.swift` ↔ `estate_types/tests/estate_error_text_tests.rs` | Confirmed |
| Estate fingerprint families | `EstateFingerprintFamilies` (DrawerFingerprint.swift) | `EstateFingerprintFamilies` (drawer_fingerprint.rs) | public / pub | identical | `DrawerFingerprintTests.swift` | Confirmed |
| Kit error | `LocusKitError` (LocusKitError.swift) | `LocusKitError` (error.rs) | public / pub | same case set, `hlcCounterExhausted` / `HlcCounterExhausted` included, except Rust-only `CanonicalPayloadNeedsUpgrade(String)`, whose Swift twin is `FactQueryError.canonicalPayloadNeedsUpgrade`, and Rust-only `Storage(StorageError)`, whose Swift twin is the thrown `StorageError` | `LocusKitVectorsTests.swift` (error paths) | Confirmed |
| Bitmap state snapshot | `BitmapState` (AuditTypes.swift) | `BitmapState` (audit_types.rs) | public / pub | identical | `BitmapAuditTests.swift` ↔ `two_clock_ingest_tests.rs` | Confirmed |
| Drawer store | `DrawerStore` (DrawerStore.swift, `public actor` over PersistenceKit `Storage`) | `DrawerStore` trait (drawer_store.rs) + `DrawerStoreCore` (drawer_store_inmemory/drawer_store_core.rs) + `InMemoryDrawerStore` (drawer_store_inmemory/in_memory_drawer_store.rs) + `SqliteDrawerStore` (drawer_store_sqlite.rs, three constructors: `from_path` (bare/no-cache), `from_path_with_install_key_backup(path, now, hlc, busy_timeout_secs, install_key_backup: Option<InstallKeyBackup>)` (bare/no-cache, with the install-key backup location used when an install key is loaded; `None` is the platform default, and `from_path` is this with `None`) and `from_path_with_config(EstateConfiguration, now, hlc)` (cache-accepting)) + `PostgresDrawerStore` (drawer_store_postgres.rs) | public / pub | Architectural seam: Swift is ONE actor that abstracts the backend through PersistenceKit's `Storage` protocol (SQLite/Postgres/InMemory chosen at the PersistenceKit layer: cache config threaded through `EstateConfiguration.cacheConfig`); Rust splits the backend into a `DrawerStore` trait with per-backend structs sharing `DrawerStoreCore`. `SqliteDrawerStore::from_path_with_config` enables cache parity with the InMemory path: both backends wrap `row_store()` in `CachingRowStore` when `EstateConfiguration.cache_config.enabled` is true. Same backends reached at different layers: sanctioned, no async runtime in Rust. | `DrawerStoreTests.swift` ↔ `lp0_vectors.rs` (drives `InMemoryDrawerStore` via `dyn DrawerStore`) + `rust/tests/drawer_store_sqlite.rs`; `apps/moot-mgr/rust/src/estate_admin/tests/caching.rs` (`sqlite_live_estate_is_caching`, `sqlite_cache_disabled_reverts_to_bare_store`) | Confirmed |
| Container fingerprint store | `ContainerFingerprintStore` (ContainerFingerprintStore.swift, `actor`) | `ContainerFingerprintStore` (container_fingerprint_store.rs, `struct`) | public / pub | Swift `actor` / Rust `struct` (sync; no async runtime: sanctioned) | `ContainerFingerprintStoreTests.swift` | Confirmed |
| Room-level fingerprint entry | `roomLevelEntries()` returns tuple `(wing, room, fingerprint)` (ContainerFingerprintStore.swift) | `RoomLevelEntry` (container_fingerprint_store.rs) | public / pub | Swift labelled tuple / Rust named `pub struct` (same fields) | `ContainerFingerprintStoreTests.swift` | Confirmed |
| Node bundle store | `NodeBundleStore` (NodeBundleStore.swift, `actor`) | `NodeBundleStore` (node_bundle_store.rs, `struct`) | public / pub | Swift `actor` / Rust `struct` (sync; no async runtime: sanctioned) | `BundleMaterializerTests.swift` (exercises the store) | Confirmed |
| Bundle kind | `BundleKind` (NodeBundleStore.swift, nested) | `BundleKind` (node_bundle_store.rs, flat) | public / pub | Swift nested in `NodeBundleStore` / Rust flat top-level (same case set) | `BundleMaterializerTests.swift` | Confirmed |
| Room bundle | `rooms()` returns tuple `(room, bundle)` (NodeBundleStore.swift) | `RoomBundle` (node_bundle_store.rs) | public / pub | Swift labelled tuple / Rust named `pub struct` (same fields) | `BundleMaterializerTests.swift` | Confirmed |
| Bundle materializer | `BundleMaterializer` (BundleMaterializer.swift) | `BundleMaterializer` (bundle_materializer.rs, `<'a, K: SubstrateKernel>`) | public / pub | identical concept; Rust is generic over the substrate kernel (lifetime + `K` param) | `BundleMaterializerTests.swift` | Confirmed |
| Node store | `NodeStore` (NodeStore.swift, `public actor`) | `NodeStore` (node_store.rs, `pub struct`) | public / pub | Swift `actor` (async) / Rust `struct` (sync; no async runtime: sanctioned); verbs: `createNode`/`create_node`, `getNode`/`get_node`, `childNodes`/`child_nodes`, `rootNode`/`root_node`, `tombstoneNode`/`tombstone_node`, `updateMerkleRoot`/`update_merkle_root`, `createRoot`/`create_root`; `generateHLC(nowMs:) throws -> HLC` / `generate_hlc(&self, now_ms: i64) -> Result<HLC, LocusKitError>` draws one stamp from the store's generator and fails with `hlcCounterExhausted` / `HlcCounterExhausted` when it is exhausted. | `NodeStoreTests.swift` ↔ `node_store/tests/` tests | Confirmed |

#### Recall / trace types

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Recall stream | `RecallStream` (RecallStream.swift, `AsyncSequence`) | `RecallStream` (recall_stream.rs) | public / pub | Swift `AsyncSequence` / Rust sync paginating iterator (no async runtime: sanctioned) | `RecallPaginationTests.swift` ↔ `lp0_vectors/vector_files.rs::lp0_recall_stream` | Confirmed |
| Recall page | `RecallPage` (RecallStream.swift, nested) | `RecallPage` (recall_stream.rs, flat) | public / pub | Swift nested in `RecallStream` / Rust flat top-level (same fields, `isLast`/`is_last`) | `RecallPaginationTests.swift` ↔ `lp0_vectors/vector_files.rs::lp0_recall_stream` | Confirmed |
| Recall trace item | `RecallTraceItem` (RecallTraceItem.swift) | `RecallTraceItem` (recall_trace_item.rs) | public / pub | identical | `RecallTraceItemTests.swift` ↔ `recall_trace` table | Confirmed |

#### Summaries

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Wing summary | `WingSummary` (Summaries.swift) | `WingSummary` (summaries.rs) | public / pub | identical | `SummariesTests.swift` | Confirmed |
| Room summary | `RoomSummary` (Summaries.swift) | `RoomSummary` (summaries.rs) | public / pub | identical | `SummariesTests.swift` | Confirmed |

#### Manifest

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Manifest key | `ManifestKey` (Manifest.swift) | `ManifestKey` (manifest.rs) | public / pub | identical case set | `ManifestTests.swift` | Confirmed |
| Manifest values | `ManifestValues` (Manifest.swift) | `ManifestValues` (manifest.rs) | public / pub | identical | `ManifestTests.swift` | Confirmed |

#### Namespace / validator types (Swift-enum-namespace / Rust free-fn module)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---------|--------------|-------------|------------|------------|---------------------|--------|
| Schema declaration | `LocusKitSchema` (LocusKitSchema.swift, caseless `enum`; `schema` in LocusKitSchema+schema.swift) | `mod schema` free fns (`schema()` in `schema/declaration.rs`; `drawers_table()`/… one file per table under `schema/`) | public / pub | Swift-enum-namespace / Rust free-fn module (same DDL: see § 7 table rows above) | per-table rows in § 7 above; `PackageBuildTests.swift` | Confirmed |
| Drawer state validator | `DrawerStateValidator` (DrawerStateValidator.swift, caseless `enum`) | `mod drawer_state_validator` free fns (drawer_state_validator.rs) | public / pub | Swift-enum-namespace / Rust free-fn module (thin adapter to substrate row-state, per M1) | `StateTransitionTests.swift` ↔ substrate row-state conformance | Confirmed |
| Forbidden-combination validator | `ForbiddenCombinationValidator` (ForbiddenCombinationValidator.swift, caseless `enum`) | `mod forbidden_combination_validator` `pub fn validate` (forbidden_combination_validator.rs) | public / pub | Swift-enum-namespace / Rust free-fn module (cookbook §9.5 forbidden combo) | `ForbiddenCombinationTests.swift` ↔ `forbidden_combination_validator/tests.rs` | Confirmed |
| Kit vocabulary | `LocusKitVocabulary` (LocusKitVocabulary.swift, caseless `enum`) | `mod vocabulary` free fns (`frozen()`/`union_slots()`, vocabulary.rs) | public / pub | Swift-enum-namespace / Rust free-fn module (frozen write-gate vocabulary) | `LocusKitVocabularyTests.swift` | Confirmed |
| Bitmap evaluator | `BitmapEvaluator`, `BitmapEvaluationResult` (BitmapEvaluator.swift) | `BitmapEvaluator`, `BitmapEvaluationResult` (bitmap_evaluator.rs) | public / pub | `evaluate` / `evaluate_result` preserve the row-returning evaluator surface. `evaluateResult` / `evaluate_result` add admitted `rows` plus `withheldBySensitivity` / `withheld_by_sensitivity`: the count of rows excluded only by the default-injected sensitivity ceiling. Explicit sensitivity filters return zero and the withheld rows do not leave LocusKit. | `EvaluatorTests.swift` ↔ `bitmap_evaluator/tests.rs` | Confirmed |

### Additional public types

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Recall-filtered result | `FrameFilteredDrawers` (`FrameFilteredDrawers.swift`) | `FrameFilteredDrawers` (`estate_verbs.rs`) | Swift public struct / Rust pub struct | identical 3-field struct: `admissible: [Drawer]`/`Vec<Drawer>`, `loadedIDs: Set<String>`/`loaded_ids: HashSet<String>`, plus `withheldBySensitivity: Int` / `withheld_by_sensitivity: usize`; the return type of `Estate.getDrawers(ids:matchingFrame:hydrationLevel:)` / `Estate::get_drawers_matching_frame` carrying the admissible drawers, the full set of IDs loaded from storage, and the count withheld only by the default sensitivity ceiling | `EstateTests.swift` (recall paths) ↔ `lp0_vectors/vector_files.rs::lp0_recall_*` | Confirmed |
| Source catalog entry | `SourceCatalogEntry` (`SourceCatalogEntry.swift`) | `SourceCatalogEntry` (`source_catalog_entry.rs`) | both public/pub | identical 6-field struct: `id`, `kind: SourceKind`/`SourceKind`, `handle`, `latticeAnchor`/`lattice_anchor: LatticeAnchor` (the genuine anchor `learn` inherits), `firstSeen`/`first_seen` (Date/i64 ISO8601-TEXT seam: sanctioned), `addedBy`/`added_by: String` | `EstateTests.swift` (source-catalog paths) ↔ `source_catalog_entry/tests.rs` | Confirmed |
| Source kind | `SourceKind` (`SourceCatalogEntry.swift`) | `SourceKind` (`source_catalog_entry.rs`) | both public/pub | identical 6-case enum stored as Int raw value: `.user`/`User`=0, `.federation`/`Federation`=1, `.householdPairing`/`HouseholdPairing`=2, `.fleetPairing`/`FleetPairing`=3, `.tierInheritance`/`TierInheritance`=4, `.pairedEstate`/`PairedEstate`=5; Swift lowerCamel / Rust UpperCamel: idiom | `EstateTests.swift` ↔ `source_catalog_entry/tests.rs` | Confirmed |
| Recall internal-read fault seam | `Estate.RecallInternalRead` (`Estate+RecallInternalRead.swift`, nested public enum; `_testForceInternalReadError` stored property in `Estate.swift`) | `RecallInternalRead` (`estate/recall_internal_read.rs`, `#[cfg(any(test, feature = "test-seams"))]` pub enum; `test_force_internal_read_error: Arc<AtomicU8>` field, `pub(crate)`) | Swift public nested in `Estate` actor / Rust pub (test-seams only) | 5-case test fault-injection seam (`liveRows`/`LiveRows`, `roomFingerprints`/`RoomFingerprints`, `roomDrawerRead`/`RoomDrawerRead`, `bitmapEval`/`BitmapEval`, `traceWrite`/`TraceWrite`); Swift lowerCamel / Rust UpperCamel: idiom. Present in both ports; Rust gates behind `#[cfg(any(test, feature="test-seams"))]` (not in the production binary). The seam declaration lives on `Estate` in both ports (Swift stored property, Rust `AtomicU8` field): not on the verb extensions (`Estate+*.swift`, `estate_verbs.rs`), which cannot own stored properties. | `RecallInternalReadFailureTests.swift` ↔ GeniusLocusKit `rust/tests/recall_scored_parity.rs` (`LocusRecallInternalReadDegradationTests` suite, through the `test-seams` feature) | Confirmed (test-seam; production binary excludes the Rust enum) |
| Wing provisioning definition | `WingDefinition` (DefaultWings.swift, `public struct`) | `WingDefinition` (default_wings.rs, `pub struct`) | public / pub | identical concept; two fields: `name` (String / `&'static str`), `hint` (String / `&'static str`): the wing's role-description text, seeded as a NORMAL drawer in the wing's `AI_Charter_Hint` room (no special room/provenance/embedding; see the wing-organization contract §2 amendment 2026-06-23). Swift uses owned `String`; Rust uses static string literals: same semantic values at runtime. Seeded at estate provision as the seven the wing-organization contract default wings. | `EstateTests.swift` (provision path) ↔ `capture_into_wing_tests.rs` (estate provision exercises WingDefinition) | Confirmed |
| Snapshot attestation (PersistenceKit-homed) | `PersistenceKit.SnapshotAttestation` (SnapshotAttestation.swift) | `persistence_kit::snapshot_registry::SnapshotAttestation` (snapshot_registry.rs), re-exported as `locus_kit::merkle_rollup::SnapshotAttestation` | public / pub | Declared by PersistenceKit in both ports; LocusKit's Merkle rollup uses it and the Rust module re-exports it. Not a LocusKit type. | `MerkleRollupTests.swift` ↔ `merkle_rollup_tests.rs` | Confirmed (both ports in PersistenceKit) |
| Snapshot record (PersistenceKit-homed) | `PersistenceKit.SnapshotRecord` (SnapshotRecord.swift) | `persistence_kit::snapshot_registry::SnapshotRecord` (snapshot_registry.rs), re-exported as `locus_kit::merkle_rollup::SnapshotRecord` | public / pub | Same as `SnapshotAttestation` above. | `MerkleRollupTests.swift` ↔ `merkle_rollup_tests.rs` | Confirmed (both ports in PersistenceKit) |

---

## § Telemetry

Both ports emit `locuskit.*` metrics through IntellectusLib when the global
monitoring gate is enabled (off by default; off-path cost is one atomic load
and a branch). The emitters are internal: Swift `LocusKitTelemetry.swift`,
Rust `telemetry.rs` (`pub(crate)`). Behaviour: SPEC, Self-report telemetry.

The contract is parity: Rust emit sites mirror Swift exactly (`add_drawer`,
`drawers_in_wing`, `all_drawers`, `add_kg_fact`, `kg_facts_for_drawer`,
`all_kg_facts`, `add_tunnel`), all in `DrawerStoreCore`. The code does not
meet it yet: the per-port tables below are what each port emits today, and
the gaps are listed after them.

### Dependencies

- `Package.swift` / `Cargo.toml`: `IntellectusLib` / `intellectus-lib`, an
  in-repository dependency of the `LocusKit` target (and the `LocusKitTests`
  test target) / of the crate. A lib below the kits; no cycle.

### Emit surface: Swift (`DrawerStore`, `Estate`)

| Swift call site | Metric or event emitted | Tags |
|---|---|---|
| `captureDrawer(_:now:)` (internal; reached by `Estate.capture` and `addDrawer`), `consolidateTransactionally`, `foldInTransactionally` (a capture batch emits no capture metric in either port) | `locuskit.drawer.capture_latency_ms`, `locuskit.drawer.capture_count` | `estate=<UUID>` |
| every gated drawer capture (`addDrawer`, the supersession cascade, the capture batch, consolidation, fold-in): `AuditGate.admit` succeeds | `locuskit.gate.admit_count` | `estate=<UUID>` |
| the same gated capture: `AuditGate.admit` refuses | `locuskit.gate.reject_count` | `estate=<UUID>`, `reason=<violation, first 64 characters>` |
| `drawersIn(wing:)` | `locuskit.drawer.query_latency_ms`, `locuskit.drawer.query_result_count` | `estate=<UUID>`, `query="wing"` |
| `drawersIn(wing:room:)` | `locuskit.drawer.query_latency_ms`, `locuskit.drawer.query_result_count` | `estate=<UUID>`, `query="wing_room"` |
| `allDrawers()` and `allDrawers(hydrationLevel:limit:direction:)` | `locuskit.drawer.query_latency_ms`, `locuskit.drawer.query_result_count` | `estate=<UUID>`, `query="all"` |
| `addKGFact(_:)` | `locuskit.kgfact.add_count` | `estate=<UUID>` |
| `kgFacts(forDrawerID:)` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="drawer"` |
| `allKGFacts()` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="all"` |
| `kgFacts(subjectEq:sourceDrawerIDEq:)` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="filtered"` |
| `allKGFactsIncludingRetired()` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="timeline"` |
| `addTunnel(_:)`, `addTunnelAudited(_:changedBy:now:)` (once, after its transaction commits), and `fileAtomicConflictProposals(_:now:)` (the one-element `fileAtomicConflictProposal(_:now:)` reaches it) once per `created` after commit | `locuskit.tunnel.add_count` | `estate=<UUID>` |
| `Estate.capture(_:now:)` (`CaptureFrame`), each row of `Estate.captureBatch(_:now:)`, `Estate.capture(_:now:)` (`TunnelCaptureFrame`) | `StatSample.event`, kind `.capture` (noun type, row id, estate, `ts` = the call's `now` in epoch seconds; a batch's rows share the batch `now`) | n/a |

The metric timestamp (`ts`) of a Swift `DrawerStore` metric depends on the
site. The capture metrics' `ts` is the verb's threaded `now` in epoch seconds
in both ports. Capture latency uses monotonic uptime on Swift's
`captureDrawer` path and `Instant` at Rust's capture emitter sites (S-282).
Swift consolidation and fold-in still use wall-clock `Date` differences;
query latency clocks are unchanged. The KG-fact
add and the tunnel add carry the inserted noun's `filedAt` in epoch seconds:
`addTunnel` and `addTunnelAudited` report the tunnel as stored, and the count from
`fileAtomicConflictProposals` carries the batch's `now` in epoch seconds, which is the `filedAt` of each created tunnel; replay and settled answers emit nothing. The drawer
queries and the KG-fact queries read the wall clock inside the enabled-only
`@autoclosure` payload (S-93), so no sample reads it while monitoring is off.
The gate admit and reject counts carry the `now` the gated capture body was
given: the caller's `now` on a fresh `addDrawer` capture,
`consolidateTransactionally` and `foldInTransactionally`, the successor's
`filedAt` on the supersession cascade (the call's `now` for a single capture),
and each row's `filedAt` (`captureDate ?? now`) in the capture batch. Batch
capture events and observer sessions instead share the batch `now` (S-282).

### Emit surface: Rust (`DrawerStoreCore`, `Estate`)

All metric sites are in `DrawerStoreCore`, so `InMemoryDrawerStore`,
`SqliteDrawerStore` and `PostgresDrawerStore` emit identically.

| Rust call site | Metric or event emitted | Tags |
|---|---|---|
| `add_drawer_with_metadata` (on success; the `add_drawer` path), `consolidate_transactionally`, `fold_in_transactionally` | `locuskit.drawer.capture_latency_ms`, `locuskit.drawer.capture_count` | `estate=<UUID>` |
| `drawers_in_wing` | `locuskit.drawer.query_latency_ms`, `locuskit.drawer.query_result_count` | `estate=<UUID>`, `query="wing"` |
| `all_drawers` | the two query metrics | `estate=<UUID>`, `query="all"` |
| `all_drawers_bounded` / `all_drawers_bounded_projected` / `all_drawers_bounded_desc` / `all_drawers_bounded_projected_desc` | the two query metrics | `estate=<UUID>`, `query="all_bounded"` / `"all_bounded_structured"` / `"all_bounded_desc"` / `"all_bounded_structured_desc"` |
| `add_kg_fact` | `locuskit.kgfact.add_count` | `estate=<UUID>` |
| `kg_facts_for_drawer` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="drawer"` |
| `all_kg_facts` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="all"` |
| `all_kg_facts_including_retired` | `locuskit.kgfact.query_result_count` | `estate=<UUID>`, `query="timeline"` |
| `add_tunnel`, `add_tunnel_audited` (once, after its transaction commits), and `atomic_file_conflict_proposals` once per `Created` after commit (the one-element `atomic_file_conflict_proposal` reaches it) | `locuskit.tunnel.add_count` | `estate=<UUID>` |
| `Estate::capture`, `Estate::capture_batch` (each row), `Estate::capture_tunnel` | `StatSample::event`, `EventKind::Capture` (`ts` = the call's `now` in epoch seconds; a batch's rows share the batch `now`) | n/a |

The Rust capture metrics and capture events carry the caller's `now` as `ts`,
in epoch seconds: `telemetry.rs` divides the epoch-millisecond `now` by 1000
in one helper, so both ports report the same unit as Swift's
`timeIntervalSince1970`. The Rust KG-fact add and tunnel add carry the inserted
noun's `filed_at` through the same helper. The batch's tunnel count carries the
batch `now`, which is the `filed_at` of each created tunnel. The drawer queries
and KG-fact queries read `SystemTime::now()` inside the enabled-only `report!`
body (S-93). No Rust metric passes `0.0`.

Not emitted by Rust, emitted by Swift: `locuskit.gate.admit_count` and
`locuskit.gate.reject_count` (no Rust gate emitter exists), the
`query="wing_room"` drawer query (`drawers_in_wing_room` emits nothing), and the
`query="filtered"` KG-fact query. Not emitted by Swift, emitted by Rust: the four `all_bounded*` query
labels (Swift labels every corpus scan `"all"`).

### Test suite: `LocusKitTelemetryTests.swift` (Swift)

File: `Tests/LocusKitTests/LocusKitTelemetryTests.swift` (the parent suite; the nested suites are in `LocusKitTelemetrySuite+*.swift`)

One serialised parent suite, `LocusKit Telemetry`, with nine nested suites
(33 tests). Every body holds `IntellectusTestMutex` (an async actor mutex in
`IntellectusTestLock.swift`). Enabled-path tests filter emitted samples by
`estate` tag to tolerate concurrent suites.

- `§1 LocusKitTelemetry — disabled gate`: 4 tests, no metrics from
  `addDrawer`, `drawersIn`, `addKGFact`, `addTunnel` when monitoring is off.
- `§2 LocusKitTelemetry — drawer capture emissions`: 4 tests, `addDrawer`
  emits latency + count, value=1.0, two calls = two counts, non-negative
  latency.
- `§3 LocusKitTelemetry — drawer query emissions`: 3 tests, `drawersIn(wing:)`
  metrics and `query="wing"`, `allDrawers` with `query="all"`.
- `§4 LocusKitTelemetry — KGFact emissions`: 3 tests, `add_count`, and
  `query_result_count` with `query="drawer"` and `query="all"`.
- `§5 LocusKitTelemetry — tunnel emissions`: 2 tests, `addTunnel` emits
  `add_count`, two calls = two counts.
- `§6 LocusKitTelemetry — conformance (results unaffected by telemetry)`:
  2 tests, `addDrawer` and `drawersIn` results identical with monitoring on
  and off.
- `§7 LocusKitTelemetry — verb-layer event emissions`: 7 tests,
  `capture(_:now:)` with a `CaptureFrame` and with a `TunnelCaptureFrame` emit the capture
  event; `capture_batch_emits_one_capture_event_per_row` emits one capture event per
  row of a batch, and `capture_batch_refused_emits_no_capture_event` emits none when
  the batch is refused. The three S-85 twins
  (`capture_drawer_emits_metrics_with_epoch_seconds_timestamp`,
  `consolidate_emits_metrics_with_epoch_seconds_timestamp`,
  `fold_in_emits_metrics_with_epoch_seconds_timestamp`) assert each capture
  metric's `ts` equals the threaded `now` in epoch seconds.
- `§8 LocusKitTelemetry — write-gate emit`: 3 tests, gate admit on a
  successful `addDrawer` with monitoring on, none with monitoring off, gate
  reject on a forbidden bitmap.
- `§9 LocusKitTelemetry — metric timestamps`: 5 tests, the S-92 and S-93
  twins. `kg_fact_add_uses_filed_at_timestamp` and
  `tunnel_add_uses_filed_at_timestamp` assert the add metric's `ts` equals the
  noun's `filedAt` in epoch seconds (fixture 1_700_000_000.5 s).
  `drawer_query_timestamp_in_wall_clock_window` and
  `kg_fact_query_timestamp_in_wall_clock_window` assert each query metric's
  `ts` lies in the wall-clock window around the call.
  `disabled_queries_emit_no_timestamp_samples` asserts that a disabled monitor
  records no query samples. It does not prove where the `ts` clock is read;
  that gate placement is shown by inspection.

### Test suite: `locuskit_telemetry_tests.rs` (Rust)

File: `rust/tests/locuskit_telemetry_tests.rs` (a module of `tests/main.rs`)

29 tests, all holding the shared process lock `crate::serial::global_lock()`, a
static `Mutex<()>` in `rust/tests/serial.rs` (the one-program test crate shares a process, so
the telemetry sink is process-wide state; the lock recovers a poisoned guard). The one other
test that changes process-wide state, the captured-history test in
`tunnel_lifecycle_undeclared_raw.rs`, takes the same lock. They mirror
Swift §1 to §7 (disabled gate 4, capture 4, query 2, KG fact 3, tunnel 2,
results unaffected 2, capture events 7), and the five Swift §9 timestamp
twins: `kg_fact_add_uses_filed_at_timestamp`, `tunnel_add_uses_filed_at_timestamp`,
`drawer_query_timestamp_in_wall_clock_window`,
`kg_fact_query_timestamp_in_wall_clock_window` and
`disabled_queries_emit_no_timestamp_samples`. There is no Rust counterpart of
Swift §8 (write-gate emit). Every sample assertion, the disabled path included,
filters by `estate` tag, so an emission from an unlocked test cannot satisfy or
break another test.

---

## Temporal Read APIs

Two read-only methods on `DrawerStore`; no schema changes, no new
dependencies. Behaviour: SPEC, Temporal Read APIs.

### Swift: `DrawerStore` (actor, `Sources/LocusKit/DrawerStore.swift`)

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `fingerprintsCaptured(in:)` | `window: ClosedRange<Date>` | `[Fingerprint256]` | Ascending `id` order. Windowed on `eventTime` (NOT NULL since schema v23). |
| `fingerprintBitSeries(bit:bucketSeconds:bucketCount:endingAt:)` | `bit: Int`, `bucketSeconds: Int`, `bucketCount: Int`, `endingAt: Date` | `[Bool]` | Half-open buckets, last bucket inclusive. Throws on invalid `bit` or `bucketSeconds`. |

### Rust: `DrawerStore` trait (`rust/src/drawer_store.rs`)

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `fingerprints_captured_in` | `start_epoch: i64`, `end_epoch: i64` | `Result<Vec<Fingerprint256>, LocusKitError>` | Ascending id order. The trait default returns `Err(DatabaseUnavailable)` (fail loud, never silently empty); all three backends override it. |
| `fingerprint_bit_series` | `bit: usize`, `bucket_seconds: i64`, `bucket_count: usize`, `ending_at: i64` | `Result<Vec<bool>, LocusKitError>` | Half-open buckets, last inclusive. Returns `Err(InvalidContent)` on invalid bit or bucket_seconds. The trait default returns `Err(DatabaseUnavailable)`; all three backends override it. |

**Backend coverage:** `DrawerStoreCore` (InMemory path) implements both
methods. `SqliteDrawerStore` and `PostgresDrawerStore` delegate to their
inner `DrawerStoreCore`. The `Arc<dyn DrawerStore>` blanket impl delegates
to the inner trait object.

### Test suites

- Swift: `Tests/LocusKitTests/TemporalReadsTests.swift` (4) and `TemporalReadsTests+FingerprintBitSeries.swift` (5), 9 tests
  (`fingerprintsCaptured`: full window, narrow, single-point, empty;
  `fingerprintBitSeries`: zero buckets, invalid bit, invalid bucket seconds,
  empty window, bucket-edge semantics).
- Rust: `rust/tests/temporal_reads_tests.rs`, 10 tests: the nine Swift
  cases (same fixture constants, same boundary checks) plus
  `gated_writes_store_the_uppercase_hashed_fingerprint`.

---

## Trace-reward write verbs

Two write methods on `DrawerStore` that close the reward loop between ARIA
dereference verbs and the dreaming daemon's Bradley-Terry sweep. Behaviour:
SPEC, Trace-reward write verbs. `Estate` forwards both in both ports
(Swift `Estate.markRecallTracesUsed(target:since:now:)` /
`countRecallTraces()`, Rust `Estate::mark_recall_traces_used` /
`count_recall_traces`).

### Swift: `DrawerStore` (actor, `Sources/LocusKit/DrawerStore.swift`)

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `markRecallTracesUsed(target:since:now:)` | `target: String`, `since: Date`, `now: Date` | `Int` (rows updated) | Sets bit 0 of `operationalBitmap` on matching rows. B-10a: ARIA boundary only. |
| `countRecallTraces()` | n/a | `Int` | Row count of `recall_trace` table. Used by `moot_estate_status`. |

### Rust: `DrawerStore` trait (`rust/src/drawer_store.rs`)

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `mark_recall_traces_used` | `target: &str`, `since: &str`, `now: &str` | `Result<usize, LocusKitError>` | RFC 3339 bounds, in the millisecond form (compared as TEXT on SQLite); `Estate::mark_recall_traces_used` re-formats them (SPEC I-7). Default: DatabaseUnavailable. |
| `count_recall_traces` | n/a | `Result<usize, LocusKitError>` | Default: DatabaseUnavailable. |

**Backend coverage:** `DrawerStoreCore` carries the live implementation;
`SqliteDrawerStore` and `PostgresDrawerStore` delegate to their inner
`DrawerStoreCore`. `InMemoryDrawerStore` inherits via `DrawerStoreCore`.

### Test suites

- Swift: `packages/kits/GeniusLocusKit/Tests/GeniusLocusKitTests/TraceRewardWiringTests.swift`, 7 tests
  (bulk mark sets used bits; reward sweep sees 1.0; B-10a conformance, internal
  recall writes zero trace rows on SQLite backend; estate-status trace count).
- Rust: `drawer_store_inmemory/tests/mark_recall_traces_used_tests.rs` tests `mark_recall_traces_used_*`,
  plus the aria-mcp integration tests (`dispatch_tests.rs`).

---

## Node row counts

Behaviour: SPEC § 17. `Estate` delegates both to `DrawerStore` in both ports.

| Port | Signature | Meaning |
|---|---|---|
| Swift | `Estate.countNodeRows() async throws -> Int` | `COUNT(*)` of every `nodes` row, tombstoned included. |
| Swift | `Estate.countTombstonedNodeRows() async throws -> Int` | `COUNT(*)` of `nodes` rows with `lifecycle` 1 (tombstoned). |
| Rust | `Estate::count_node_rows(&self) -> Result<usize, LocusKitError>` | As `countNodeRows`. Trait default: `DatabaseUnavailable`. |
| Rust | `Estate::count_tombstoned_node_rows(&self) -> Result<usize, LocusKitError>` | As `countTombstonedNodeRows`. Trait default: `DatabaseUnavailable`. |

`impl DrawerStore for Arc<dyn DrawerStore>`, `InMemoryDrawerStore`, `SqliteDrawerStore` and `PostgresDrawerStore` forward `count_node_rows` and `count_tombstoned_node_rows` to the store they wrap; the trait default would refuse them with `DatabaseUnavailable`.

---

## Audit markers (A2/A3, benchmark reset 2026-08-13)

Informational audit events with `beforeBitmaps == afterBitmaps`, appended
directly (no `AuditGate`: the gate governs bitmap mutations and these
mutate nothing; same precedent as `setSubject`). The `reason` column
carries the machine-parseable payload; no schema change.

### Swift: `DrawerStore` (actor) and `Estate` wrappers

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `appendEncodeCompleteMarker(drawerId:rowCount:unitSessionID:at:)` | `String, Int, String, Date` | n/a | One per encode drain unit, anchored on the unit's FIRST drawer. Verb `encodeComplete`, actor `encode_worker`, reason `session=<id> rows=<n>`. Absent row = silent no-op. |
| `appendDreamCycleMarker(phase:unitSessionID:at:)` | `DreamCyclePhase, String, Date` | n/a | Estate-anchored (`rowId == estateUuid`), verbs `dreamStart` / `dreamEnd`, actor `dreaming_daemon`, reason `session=<id>`. |
| `appendReindexCompleteMarker(rowCount:unitSessionID:at:)` | `Int, String, Date` | n/a | C3: estate-anchored, verb `reindexComplete`, actor `reindex_worker`, reason `session=<id> rows=<n>`, the CYCLE tier-3 boundary. Empty session id refused. |
| `auditEvents(after:limit:)` | `HLC?, Int` | `[AuditEvent]` | Estate-wide HLC-ordered audit page (pass-through to `AuditLog.iterate`); the C3/A6 timing-derivation watermark-paging seam. |
| `Estate.appendEncodeCompleteMarker(firstDrawerID:rowCount:unitSessionID:at:)` | n/a | n/a | Pass-through. |
| `Estate.appendDreamCycleMarker(phase:unitSessionID:at:)` | n/a | n/a | Pass-through. |
| `Estate.appendReindexCompleteMarker(rowCount:unitSessionID:at:)` | n/a | n/a | Pass-through. |
| `Estate.auditEventsForRow(_:)` | `UUID` | `[AuditEvent]` | Public audit read pass-through (marker readers, C3 derivation). |
| `Estate.auditEvents(after:limit:)` | `HLC?, Int` | `[AuditEvent]` | Pass-through. |

Constants: `DrawerStore.encodeCompleteVerb`, `DrawerStore.encodeWorkerActor`,
`DrawerStore.DreamCyclePhase` (`.start` = `dreamStart`, `.end` = `dreamEnd`).

### Rust: `DrawerStore` trait (`rust/src/drawer_store.rs`)

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `append_encode_complete_marker` | `&str, usize, &str, i64` | `Result<(), LocusKitError>` | `completed_at` epoch ms. Default: DatabaseUnavailable. |
| `append_dream_cycle_marker` | `verb: &str, &str, i64` | `Result<(), LocusKitError>` | Verb string `dreamStart` / `dreamEnd`. |
| `append_reindex_complete_marker` | `usize, &str, i64` | `Result<(), LocusKitError>` | C3: estate-anchored `reindexComplete` / `reindex_worker`, reason `session=<id> rows=<n>`. Default: DatabaseUnavailable. |
| `audit_events` | `Option<HLC>, usize` | `Result<Vec<AuditEvent>, LocusKitError>` | Estate-wide HLC-ordered page (`AuditLog::iterate` pass-through); C3/A6 paging seam. Default: DatabaseUnavailable. `Estate::audit_events` mirrors. |

Constants: `ENCODE_COMPLETE_VERB`, `ENCODE_WORKER_ACTOR`. Backend coverage
identical to the trace-reward verbs (Core live; SQLite/Postgres delegate;
InMemory inherits).

### Test suites

- Swift: `Tests/LocusKitTests/EncodeMarkerTests.swift`, 6 tests
  (A2 encode ×3, A3 dream ×1, C3 reindex ×2).
- Rust: `drawer_store_inmemory/tests/` tests `encode_marker_*` (`encode_marker_tests.rs`),
  `dream_brackets_share_session` (`dream_cycle_marker_tests.rs`), `reindex_marker_*` (`reindex_marker_tests.rs`), 6 tests.

---

## Anomalous-flag write primitive

Derived-signal write: sets or clears bit 26 (`isAnomalous`) of a drawer's
`operationalBitmap`. No audit event is written, no lifecycle or lineage
field is touched. The GeniusLocusKit anomaly-flag sweep is the only caller;
LocusKit owns the write primitive so the composition layer does not bypass
the store interface.

### Swift: `DrawerStore` and `Estate` wrappers

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `DrawerStore.setAnomalousFlag(drawerId:anomalous:now:)` | `String, Bool, Date` | `async throws -> Int` | Serializable transaction: read-modify-write on `operationalBitmap`. Sets bit 26 when `anomalous == true`, clears it otherwise. Returns 0 when the bit is already in the correct state (skip-write optimisation). Throws `invalidContent` on empty `drawerId`; unknown `drawerId` returns 0. |
| `Estate.setAnomalousFlag(drawerId:anomalous:now:)` | `String, Bool, Date` | `async throws -> Int` | Pass-through to `DrawerStore`, forwarding `now`. |

Note: in Swift `now` (required) stamps the source transaction's derived rows;
bit 26 itself carries no timestamp. The Rust `now` likewise goes to the store's source transaction for its
derived rows.

### Rust

| Method | Parameters | Returns | Notes |
|---|---|---|---|
| `DrawerStore::set_anomalous_flag(drawer_id, anomalous, now)` | `&str, bool, i64` | `Result<usize, LocusKitError>` | Same read-modify-write as Swift: sets or clears `IS_ANOMALOUS` (bit 26), no audit event; 1 when written, 0 when the drawer is absent or the bit already matches. The trait default returns `Err(DatabaseUnavailable)`; `DrawerStoreCore` implements it and `InMemoryDrawerStore`, `SqliteDrawerStore`, `PostgresDrawerStore` delegate. |
| `Estate::set_anomalous_flag(drawer_id, anomalous, now)` | `&str, bool, i64` | `Result<usize, LocusKitError>` | Pass-through, forwarding `now`. |

The Rust caller is the GeniusLocusKit anomaly-flag sweep
(`brain/anomaly_flag_sweep.rs`), as in Swift. Recall filtering reads
`is_anomalous()` (bit 26 of `operational_bitmap`) on hydrated drawers.

---

## Encoder registry, span index bit and ssc_facts (schema v19)

**Swift:**

```swift
public enum Pooling: String, Sendable, Equatable, Codable { case mean, cls }

public struct EncoderModelRow: Sendable, Equatable, Codable {   // one encoder_models row
    public let modelID: String; public let modelVersion: String; public let dim: Int
    public let queryPrefix: String; public let docPrefix: String; public let pooling: Pooling
    public let tokenizerHash: String
    public let windowWords: Int; public let overlapDivisor: Int; public let maxSpans: Int; public let maxSequence: Int
    public let stateBitmap: Int64          // the INTEGER is_active column; bit 0 = active, other bits reserved
    public static let activeFlag: Int64 = 1 << 0
    public var isActive: Bool              // computed: stateBitmap & activeFlag != 0
    public init(modelID: String, modelVersion: String, dim: Int,
                queryPrefix: String, docPrefix: String, pooling: Pooling,
                tokenizerHash: String, windowWords: Int, overlapDivisor: Int,
                maxSpans: Int, maxSequence: Int, isActive: Bool = false)   // stateBitmap = activeFlag or 0
}

public actor EncoderModelStore {
    public init(storage: any Storage)
    public func active() async throws -> EncoderModelRow?
    public func all() async throws -> [EncoderModelRow]
    public func upsert(_ spec: EncoderModelRow) async throws
    @discardableResult public func activate(modelID: String) async throws -> Int   // drawers whose bit 27 cleared
}

// DrawerStore and Estate (pass-throughs)
// `now` (required on both) stamps the source transaction.
@discardableResult public func setSSCFacts(_ facts: String?, for drawerId: String, now: Date) async throws -> Int
@discardableResult public func setSpanIndexed(drawerId: String, now: Date) async throws -> Int
@discardableResult public func setFactsExtracted(drawerId: String, now: Date) async throws -> Int
@discardableResult public func setFactsExtracted(drawerId: String, ifContentMatches expectedContent: String, now: Date) async throws -> Int
// DrawerStore and Estate (`now` required; Estate forwards): the caller's instant stamps the source transaction.
public func insertRecallTraces(_ items: [RecallTraceItem], now: Date) async throws
// Estate only: lattice reanchor, `now` required (Rust reanchor_anchor_at(row_id,
// to_lattice, changed_by, reason, now: i64); Rust has no clockless reanchor_anchor).
public func reanchorAnchor(rowID: RowID, toLattice: LatticeAnchor, changedBy: String, reason: String = "anchor Q-ID resolved via enrichment-proposal acceptance", now: Date, validation: (@Sendable (StorageRow, any RowStore) async throws -> Bool)? = nil) async throws
public func spanIndexDebtBatch(limit: Int, afterDrawerID: String? = nil) async throws -> [Drawer]
public func countSpanIndexDebt() async throws -> Int

// LocusKitSchema (upgradePath, SchemaUpgradePath, supportedUpgradeFloor and the hops are in
// LocusKitSchemaMigrations, § The upgrade routine)
public static let version = 25

// DrawerFeatureFlags
public static let spanIndexed = DrawerFeatureFlags(rawValue: 1 << 27)
public static let clearedOnContentWrite: Int64   // bit 19 | 27 | 28 | 29 | 32
```

**Rust:**

```rust
pub enum Pooling { Mean, Cls }               // as_str() / parse()
pub struct EncoderModelRow { pub model_id: String, pub model_version: String, pub dim: i64,
    pub query_prefix: String, pub doc_prefix: String, pub pooling: Pooling, pub tokenizer_hash: String,
    pub window_words: i64, pub overlap_divisor: i64, pub max_spans: i64, pub max_sequence: i64,
    pub state_bitmap: i64 }                 // the INTEGER is_active column; bit 0 = active, other bits reserved
impl EncoderModelRow {
    pub const ACTIVE_FLAG: i64 = 1 << 0;
    pub fn new(model_id: String, model_version: String, dim: i64, query_prefix: String, doc_prefix: String,
        pooling: Pooling, tokenizer_hash: String, window_words: i64, overlap_divisor: i64,
        max_spans: i64, max_sequence: i64, is_active: bool) -> Self;   // state_bitmap = ACTIVE_FLAG or 0
    pub fn is_active(&self) -> bool;        // state_bitmap & ACTIVE_FLAG != 0
}
pub struct EncoderModelStore { /* storage */ }
impl EncoderModelStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    pub fn active(&self) -> Result<Option<EncoderModelRow>, LocusKitError>;
    pub fn all(&self) -> Result<Vec<EncoderModelRow>, LocusKitError>;
    pub fn upsert(&self, spec: &EncoderModelRow) -> Result<(), LocusKitError>;
    pub fn activate(&self, model_id: &str) -> Result<usize, LocusKitError>;
}
// DrawerStore trait; `now` (epoch milliseconds) goes to the source transaction's derived rows
fn set_ssc_facts(&self, drawer_id: &str, facts: Option<&str>, now: i64) -> Result<usize, LocusKitError>;
fn update_dataset_content(&self, drawer_id: &str, content: &str, now: i64) -> Result<usize, LocusKitError>;
fn set_span_indexed_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError>;
fn set_facts_extracted_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError>;
// Estate: no clockless forms
pub fn set_ssc_facts_at(&self, drawer_id: &str, facts: Option<&str>, now: i64) -> Result<usize, LocusKitError>;
pub fn set_span_indexed_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError>;
pub fn set_facts_extracted(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError>;        // `now` required
// DrawerStore trait and Estate pass-throughs
fn span_index_debt_batch(&self, limit: usize, after_drawer_id: Option<&str>) -> Result<Vec<Drawer>, LocusKitError>;
fn count_span_index_debt(&self) -> Result<usize, LocusKitError>;
// schema (upgrade_path, SchemaUpgradePath, SUPPORTED_UPGRADE_FLOOR, EVENT_TIME_REPAIR_SQL and the hops are in
// the locus-kit-schema-migrations crate, § The upgrade routine)
pub const SCHEMA_VERSION: i32 = 25;
pub fn open_current(storage: &dyn Storage, frozen: bool) -> Result<bool, LocusKitError>;   // true only when it created a fresh store
// DrawerFeatureFlags
pub const SPAN_INDEXED: i64 = 1 << 27;
pub const CLEARED_ON_CONTENT_WRITE: i64;      // bit 19 | 27 | 28 | 29 | 32
```

`activate` clears bit 27 row by row inside one transaction: PersistenceKit's
RowStore has no bitwise UPDATE expression, and only rows carrying the bit are
touched. `EncoderModelRow` is declared in LocusKit because the registry row
is LocusKit's; CorpusKit's encoder contract declares a field-identical type
and the composition layer converts field for field (the two kits are
siblings and neither imports the other).

The active row is marked by bit 0 of `is_active`; the stored 0 and 1 are
bit 0 alone, so the column does not change. Both ports' readers test the bit, and
`activate` changes bit 0 alone on every row, keeping the other bits;
`upsert` writes the given row's `stateBitmap` / `state_bitmap` as given. Rust
callers build rows with `new` or a literal with `state_bitmap`, and read
`is_active()`.

Both Swift rows (`EncoderModelRow` here, `FactExtractorModelRow` below)
remain `Codable`; their synthesized coding key is `stateBitmap`, not
`isActive`. Nothing in the product encodes these rows.

Inline compression reads source content without adding fields to Drawer.
There is no `Drawer.adornment`, no `Drawer.distilled*`, no adornment store
API and no `setDistilledRepresentation` in the 3.0 surface. Bit 28 is
`factsExtracted` (see the Fact extraction section below); bits 29 to 32 are
`factsRejected`, `isVaultClass`, `everAccepted` and `subjectNotSubject`; bit 19
keeps its assignment with no writer.

---

## Fact extraction registry and kg_facts columns (schema v20)

**Swift:**

```swift
// KGFact v20 fields — carried directly on the struct (see KGFact concordance row)
// evidenceQuote: String, evidenceStart: Int, evidenceEnd: Int,
// evidenceStartUTF8Byte: Int, evidenceEndUTF8Byte: Int,
// sourceDigest: String, extractorProviderID: String, extractorModelID: String,
// extractorModelVersion: String, extractionSchemaVersion: String,
// searchProjection: String, searchProjectionVersion: String
// All default to "" / -1 in the designated initializer.

// KGFactExtractionMetadata — convenience bundle for passing v20 fields together
public struct KGFactExtractionMetadata: Sendable, Equatable, Hashable, Codable {
    public let evidenceQuote: String
    public let evidenceStart: Int; public let evidenceEnd: Int
    public let evidenceStartUTF8Byte: Int; public let evidenceEndUTF8Byte: Int
    public let sourceDigest: String
    public let extractorProviderID: String; public let extractorModelID: String
    public let extractorModelVersion: String; public let extractionSchemaVersion: String
    public let searchProjection: String; public let searchProjectionVersion: String
    public let operationalBitmap: Int64
    public static let empty: KGFactExtractionMetadata    // all-empty-string / -1 / 0 defaults
}

public struct FactExtractorModelRow: Sendable, Equatable, Codable {
    public let recipeID: String; public let providerID: String
    public let modelID: String; public let modelVersion: String
    public let schemaVersion: String; public let extractorKind: String
    public let maximumInputCharacters: Int; public let maximumFactsPerSource: Int
    public let stateBitmap: Int64          // the INTEGER is_active column; bit 0 = active, other bits reserved
    public static let activeFlag: Int64 = 1 << 0
    public var isActive: Bool              // computed: stateBitmap & activeFlag != 0
    public init(recipeID: String, providerID: String, modelID: String,
                modelVersion: String, schemaVersion: String, extractorKind: String,
                maximumInputCharacters: Int, maximumFactsPerSource: Int,
                isActive: Bool = false)    // stateBitmap = activeFlag or 0
}

public actor FactExtractorModelStore {
    public init(storage: any Storage)
    public func active() async throws -> FactExtractorModelRow?
    public func all() async throws -> [FactExtractorModelRow]
    public func upsert(_ row: FactExtractorModelRow) async throws
    @discardableResult public func activate(recipeID: String) async throws -> Int   // drawers whose bit 28 cleared
}

// KGFactSearchProjectionBackfill
public struct KGFactSearchProjectionBackfillReport: Sendable, Equatable {
    public var scanned: Int; public var updated: Int
}
public enum KGFactSearchProjectionBackfill {
    public static func run(
        storage: any Storage,
        buildProjection: @Sendable (String, String, String) -> String,
        projectionVersion: String,
        now: Date   // stamps a fresh estate's manifest through the store this opens
    ) async throws -> KGFactSearchProjectionBackfillReport
}

// DrawerFeatureFlags
public static let factsExtracted = DrawerFeatureFlags(rawValue: 1 << 28)
// clearedOnContentWrite now: bit 19 | 27 | 28 | 29 | 32
```

**Rust:**

```rust
// KGFact gains twelve fields; see concordance table row for kg_fact.rs line reference.
// All default to "" / -1 in the struct initializer.

// KGFactExtractionMetadata — convenience bundle for passing v20 fields together
// into the capture door. Manual and imported callers use Default::default().
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KGFactExtractionMetadata {
    pub evidence_quote: String,
    pub evidence_start: i64, pub evidence_end: i64,
    pub evidence_start_utf8_byte: i64, pub evidence_end_utf8_byte: i64,
    pub source_digest: String,
    pub extractor_provider_id: String, pub extractor_model_id: String,
    pub extractor_model_version: String, pub extraction_schema_version: String,
    pub search_projection: String, pub search_projection_version: String,
    pub operational_bitmap: i64,
    // Default: all "" / -1 / 0
}

pub struct FactExtractorModelRow {
    pub recipe_id: String, pub provider_id: String,
    pub model_id: String, pub model_version: String,
    pub schema_version: String, pub extractor_kind: String,
    pub maximum_input_characters: i64, pub maximum_facts_per_source: i64,
    pub state_bitmap: i64,                  // the INTEGER is_active column; bit 0 = active, other bits reserved
}
impl FactExtractorModelRow {
    pub const ACTIVE_FLAG: i64 = 1 << 0;
    pub fn new(recipe_id: String, provider_id: String, model_id: String, model_version: String,
        schema_version: String, extractor_kind: String, maximum_input_characters: i64,
        maximum_facts_per_source: i64, is_active: bool) -> Self;   // state_bitmap = ACTIVE_FLAG or 0
    pub fn is_active(&self) -> bool;        // state_bitmap & ACTIVE_FLAG != 0
}

pub struct FactExtractorModelStore { /* storage: Arc<dyn Storage> */ }
impl FactExtractorModelStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    pub fn active(&self) -> Result<Option<FactExtractorModelRow>, LocusKitError>;
    pub fn all(&self) -> Result<Vec<FactExtractorModelRow>, LocusKitError>;
    pub fn upsert(&self, row: &FactExtractorModelRow) -> Result<(), LocusKitError>;
    pub fn activate(&self, recipe_id: &str) -> Result<usize, LocusKitError>;
}

// locus_kit::kg_fact_search_projection_backfill
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct KGFactSearchProjectionBackfillReport { pub scanned: usize, pub updated: usize }
pub fn run(
    storage: &dyn Storage,
    build_projection: &dyn Fn(&str, &str, &str) -> String,
    projection_version: &str,
) -> Result<KGFactSearchProjectionBackfillReport, LocusKitError>;

// DrawerFeatureFlags
pub const FACTS_EXTRACTED: i64 = 1 << 28;
// CLEARED_ON_CONTENT_WRITE: bit 19 | 27 | 28 | 29 | 32
```

`FactExtractorModelRow` has no `ext` field in the Swift or Rust value type,
and neither `upsert` nor `activate` touches the column. The `ext` column holds
the template-to-bit table of the library an extractor recipe was activated
with (see Template mask below); only `recordTemplateBits` /
`record_template_bits` writes it.

The active recipe is marked by bit 0 of `is_active`, as in the encoder
registry above: both ports' readers (the drawer store's fact-extraction readers
included) test the bit, and `activate` changes bit 0 alone on every row.
`upsert` of an active row first clears bit 0 on every row, keeping their other
bits, then writes the given row's `stateBitmap` / `state_bitmap` as given. When `upsert` decides whether a changed row
invalidates the extraction debt, it compares `isActive` / `is_active()`, not the whole
bitmap.

`KGFactSearchProjectionBackfill.run` is idempotent: rows whose
`searchProjectionVersion` already equals `projectionVersion` are skipped.
A second run over a fully projected estate reports scanned: 0, updated: 0.
The projection function and version are injected by the caller because
LocusKit sits below FactExtractionKit and must not import it.

`activate(recipeID:)` clears bit 28 on every drawer in one transaction.
PersistenceKit's RowStore has no bitwise UPDATE expression, so the clear uses
a read-modify-write per carrier row, touching only rows that carry the bit.

## KGFact bit 14 and fact vector debt (3.22.0; no schema change)

LOCUSKIT_SPEC § FACT_VECTORS_BIT.

**Swift:**

```swift
public extension KGFact {
    static let factVectorsIndexedFlag: Int64          // 1 << 14
    var isFactVectorsIndexed: Bool { get }            // read-only; KGFact is immutable
}

// DrawerStore (actor) and Estate (pass-throughs), same signatures:
@discardableResult
public func setFactVectorsIndexed(factID: String, indexed: Bool) async throws -> Int
public func factVectorDebtBatch(limit: Int, afterFactID: String? = nil) async throws -> [KGFact]
public func countFactVectorDebt() async throws -> Int
public func retiredFactVectorHolders(limit: Int, afterFactID: String? = nil) async throws -> [String]
public func countRetiredFactVectorHolders() async throws -> Int
```

**Rust:**

```rust
impl KGFact {
    pub const FACT_VECTORS_INDEXED_FLAG: i64 = 1 << 14;
    pub fn is_fact_vectors_indexed(&self) -> bool;
}

// DrawerStore trait (every backend) and Estate pass-throughs, the same
// synchronous shape as set_span_indexed / span_index_debt_batch /
// count_span_index_debt:
fn set_fact_vectors_indexed(&self, fact_id: &str, indexed: bool) -> Result<usize, LocusKitError>;
fn fact_vector_debt_batch(&self, limit: usize, after_fact_id: Option<&str>) -> Result<Vec<KGFact>, LocusKitError>;
fn count_fact_vector_debt(&self) -> Result<usize, LocusKitError>;
fn retired_fact_vector_holders(&self, limit: usize, after_fact_id: Option<&str>) -> Result<Vec<String>, LocusKitError>;
fn count_retired_fact_vector_holders(&self) -> Result<usize, LocusKitError>;
```

`addKGFact` and the extraction publication store bit 14 clear on insert.
`EncoderModelStore.activate(modelID:)` / `activate` additionally clears bit
14 on every active fact that carries it, in the same transaction, with the
same read-modify-write per carrier; its return value still counts drawers
only.

---

## Template mask (schema v22, ADR-037)

**Swift:**

```swift
// KGFact
public let templateBitmap: Int64            // init parameter `templateBitmap: Int64 = 0`, after provenanceBitmap
public var templateBits: [Int] { get }      // set bits 0–62, ascending
public static func templateBitmap(forBits bits: [Int]) -> Int64?   // nil when any bit is outside 0–62

// KGFactExtractionMetadata
public let templateBitmap: Int64            // init parameter `templateBitmap: Int64 = 0`; `.empty` carries 0

// FactQuery
public let templateMask: Int64?             // init parameter `templateMask: Int64? = nil`; any-of

// FactExtractorModelStore
public func recordTemplateBits(recipeID: String, bits: [String: Int]) async throws
public func recordedTemplateBits() async throws -> [String: Int]
```

**Rust:**

```rust
// KGFact
pub template_bitmap: i64;                   // KGFact::new sets 0
pub fn template_bits(&self) -> Vec<i64>;    // set bits 0–62, ascending
pub fn template_bitmap_for_bits(bits: &[i64]) -> Option<i64>;   // None when any bit is outside 0–62

// KGFactExtractionMetadata
pub template_bitmap: i64;                   // Default: 0

// FactQuery
#[serde(default)] pub template_mask: Option<i64>;   // any-of

// FactExtractorModelStore
pub fn record_template_bits(&self, recipe_id: &str, bits: &BTreeMap<String, i64>) -> Result<(), LocusKitError>;
pub fn recorded_template_bits(&self) -> Result<BTreeMap<String, i64>, LocusKitError>;
```

`kg_facts.template_bitmap` is `INTEGER NOT NULL DEFAULT 0`; the row codec
reads an absent column as 0. The KGFact wire form (Swift `Codable`, the Rust
derivation artifact) writes `templateBitmap` only when non-zero and decodes an
absent key as 0.

`FactQuery.templateMask`, when present, admits only facts with
`templateBitmap & templateMask != 0`; a zero or negative mask is
`FactQueryError.invalidQuery` / `LocusKitError::InvalidContent`. The mask is
part of the cursor filter digest.

`recordTemplateBits` merges the table into `{"template_bits": {<template>: <bit>}}`
in the `ext` column of the existing `recipe_id` row (keys sorted; the row's
earlier entries and any other `ext` keys are preserved) and fails with
`LocusKitError.invalidContent` / `InvalidContent` when the row does not exist,
a bit is outside 0–62, or the merge would move a recorded template or hand a
recorded bit to another template.
`recordedTemplateBits` returns the union of every row's recorded table and
fails with the same error when two rows assign one template different bits or
one bit to two templates. Rows with a NULL `ext` contribute nothing.

*End of LocusKit Interface.*

## Counted endpoint hydration

Swift: `Estate.hydrateWithSensitivityCount(ids:matchingFrame:hydrationLevel:)`
returns `BitmapEvaluationResult`. Rust:
`Estate::hydrate_with_sensitivity_count(ids: &[RowID], frame: &RecallFrame)`
returns `Result<BitmapEvaluationResult, LocusKitError>`. The result contains
only `rows` and `withheldBySensitivity` / `withheld_by_sensitivity`.
Unlike `FrameFilteredDrawers`, it exposes no loaded-ID channel. The rows load
at the requested level (Rust: `frame.hydration_level`), `Full` when the chain
holds a content predicate, as the frame-aware by-id load does; at `bitmapOnly`
the returned rows carry `content == ""` in both ports. The count uses
the exact supplied candidate IDs and all caller-frame predicates; only the
implicit adjective-sensitivity ceiling is removed for the comparison.

## Security repair contract

`Estate.activeCorpusContentIDs(limit:)` / `active_corpus_content_ids_limited(limit)` expose a bounded list of eligible training IDs. Shipping stores apply active/nonempty/nondataset filters and `(filedAt, content, id)` ascending order in storage, project IDs only, and enforce the limit before loading document bodies. The id key compares as the unbounded intake list (`activeContentIDs()` / `active_content_ids`) and the room read compare it: ASCII case folded, then the stored bytes, so the bounded read is always a prefix of the unbounded one. SQL cannot fold case in an order clause, so the stores read the ids twice, id ascending and id descending: rows equal on filedAt and content occupy the same positions in both reads in reverse, the shortest stretch where both reads hold the same ids is one such run, and each run is re-sorted by the folded id. A run the limit cuts is re-read with a doubled limit until it is whole, still IDs only. Swift `DrawerStore` and each Rust storage adapter implement the same query.

### Candidate counts and extractor upserts

`RecallStream.withheldBySensitivity` (Swift) and
`RecallStream::withheld_by_sensitivity()` (Rust) carry the sensitivity-only
exclusion count from the stream's existing candidate evaluation.
`FrameFilteredDrawers` carries the same count for the requested loaded IDs.
No companion estate scan is performed. The default is zero for streams not
created by a counted evaluation.

`FactExtractorModelStore.upsert` is transactional. An active insertion, or a
change to an existing recipe's provider, model, model version, schema version,
or activation, invalidates facts-extracted bit 28 through the same path as
`activate`. Active upserts deactivate other recipes. Debt counts use storage
COUNT without materializing drawer rows.

Fact `evidenceStart`/`evidenceEnd` and Rust twins are half-open Unicode-scalar
offsets. UTF-8 byte offsets remain separate; absent offsets are -1/-1.

#### `ChestPlacement`, `ChestRange` (SPEC, Chests)

```swift
public enum ChestPlacement {                // EngramLib
    public static let capacity = 500        // a chest at or above this owes its room a re-bin
    public static let fill = 250            // chests are dealt to this size on a re-bin
    /// Morton interleave of the fingerprint's natural bit order with the permuted order; 512 bits.
    /// LocusKit passes `ContentFingerprint.fingerprint(of: drawer.content)` (SubstrateML), never the stored structural fingerprint. SPEC, Chests.
    /// Future: a Hilbert order over the same two orderings; callers never read the key's bits.
    public static func key(_ fingerprint: Fingerprint256) -> MortonKey
    public static func permutation(_ i: Int) -> Int          // (97 i + 41) mod 256, pinned by vectors
    public static func deal<Key>(sortedKeys: [Key], fill: Int) -> [KeyRange<Key>]
    public static func rangeIndex<Key>(of key: Key, in ranges: [KeyRange<Key>]) -> Int?
}
public struct MortonKey: Hashable, Sendable, Comparable {      // EngramLib; 8 words, most significant first
    public let words: [UInt64]
    public var hex: String                    // 128 lowercase hex characters: a chest's node name
    public init?(hex: String)                 // nil unless exactly 128 hex characters
}
public struct ChestRange: Sendable, Equatable {                 // LocusKit read model, never persisted
    public let chestNodeId: String; public let lowKey: MortonKey; public let count: Int
}
public struct RoomMember: Sendable, Equatable {                 // LocusKit read model, never persisted
    public let drawerId: String; public let chestId: String; public let state: Int64; public let tier: Int64
    public init(drawerId: String, chestId: String, state: Int64, tier: Int64)
}
// Rust: `locus_kit::estate_verbs::RoomMember { pub drawer_id: String, pub chest_id: String, pub state: i64,
// pub tier: i64 }`, deriving Debug, Clone, PartialEq, Eq.
public struct RecomputeOutcome: Sendable, Equatable {
    public let completed: Bool; public let finishedContainerIds: [UUID]
    public init(completed: Bool, finishedContainerIds: [UUID])
}
// Rust: `locus_kit::merkle_rollup::RecomputeOutcome { pub completed: bool, pub finished_container_ids: Vec<Uuid> }`,
// deriving Debug, Clone, PartialEq, Eq.

extension Estate {
    public static let chestRebinVerb = "chestRebin"   // the one audit event a re-bin writes; row id = the room node
    /// The room's active chests in key order with live counts; [] for a room never re-binned or absent.
    public func chests(in wing: String, room: String) async throws -> [ChestRange]
    /// Merkle (ADR-027 D1): the interior hash over one chest's live drawers, written to the chest node.
    func computeChestMerkleRoot(chestNodeId: UUID) async throws -> MerkleRoot
    /// The room root: its chests' roots (id order) folded with the leaf set of its direct drawers.
    func computeRoomMerkleRoot(roomNodeId: UUID) async throws -> MerkleRoot
    /// Rollup after a write to `containerNodeId` (a room or a chest): the chest first when it is one,
    /// then room, wing, estate. `rollupRoomsForDrawers` groups its ids by container.
    public func rollupMerkleRoots(containerNodeId: UUID, now: Date) async throws
    /// Every chest, room, wing and estate root recomputed from data, walking each wing's rooms and each room's
    /// active chests. `rollupAllMerkleRoots` calls `recomputeAllMerkleRoots`. Rust
    /// `recompute_all_merkle_roots(&self, now: i64)` and `rollup_all_merkle_roots(&self, now: i64)`, each
    /// `-> Result<(), LocusKitError>`.
    public func recomputeAllMerkleRoots(now: Date) async throws
    public func rollupAllMerkleRoots(now: Date) async throws
    /// The same pass, asking `shouldContinue` before each chest and each room. A false answer stops the pass
    /// and returns `completed` false with the container ids finished so far, in walk order; a stopped pass
    /// writes no wing or estate root. A pass that reaches the end writes the wing and estate roots and returns
    /// `completed` true. `recomputeAllMerkleRoots`, `rollupAllMerkleRoots` and `createSnapshot` run this body
    /// with a never-stop predicate, so their roots are unchanged. Rust `recompute_all_merkle_roots_until(&self,
    /// now: i64, should_continue: &dyn Fn() -> bool) -> Result<RecomputeOutcome, LocusKitError>`; Rust
    /// `recompute_all_merkle_roots`, `rollup_all_merkle_roots` and `create_snapshot` run it the same way.
    public func recomputeAllMerkleRootsUntil(now: Date, shouldContinue: @Sendable () -> Bool) async throws -> RecomputeOutcome
    /// `rollupRoomsForDrawers` in two halves, for a caller that coalesces batches: the containers the
    /// drawers live in, each with its drawers' latest filedAt; then one rollup of a container set,
    /// each room and wing once and the estate root once. Rust `rollup_containers_for_drawers`,
    /// `rollup_containers(&HashMap<Uuid, i64>)`.
    public func rollupContainers(forDrawers drawerIds: [String]) async throws -> [UUID: Date]
    public func rollupContainers(_ containers: [UUID: Date]) async throws
    /// The room's containers with live counts, in key order: the room itself first (low key zero) while
    /// drawers are filed directly on it, then its chests. The anomaly sweep's unit. [] when absent or empty.
    public func containers(in wing: String, room: String) async throws -> [ChestRange]
    /// `roomMembers(wing:room:)` / `room_members` lists the drawers of the same container set
    /// `containers(in:room:)` counts: the room and its active chests. Every live drawer, unfiltered; [] for an
    /// absent or empty room. SPEC, Projected room read. Rust `room_members(&self, wing: &str, room: &str)
    /// -> Result<Vec<RoomMember>, LocusKitError>`.
    public func roomMembers(wing: String, room: String) async throws -> [RoomMember]
    /// The live drawer count of one container (a room or a chest), matching its id in either stored
    /// spelling: one indexed COUNT, the figure `containers(in:room:)` reports for it, without listing the room.
    /// Rust `live_drawer_count(&str) -> Result<usize, _>`.
    public func liveDrawerCount(containerNodeId: String) async throws -> Int
    /// The live drawers filed directly under one container (a room or a chest), in the room read's order.
    public func drawersIn(containerNodeId: String) async throws -> [Drawer]
    /// Key every live drawer of the room by content, deal into ⌈n/fill⌉ chests, move in one transaction
    /// with one audit event, tombstone chests the deal did not produce. Idempotent. Returns the chest count.
    @discardableResult public func rebinRoom(wing: String, room: String, now: Date) async throws -> Int
}

extension NodeStore {
    public static let chestDepth = 3
    /// The active node named `displayName` under `parentId`, without creating it.
    public func findNode(displayName: String, parentId: UUID) async throws -> Node?
    /// The active chests under a room, sorted by name (= key order).
    public func activeChests(roomId: UUID) async throws -> [Node]
    /// The room a drawer's parent denotes: itself for a room, its parent for a chest; nil otherwise.
    public func roomNode(forParent parentId: UUID) async throws -> Node?
    /// The room itself when it has no chests, else the chest whose low key is the greatest not above
    /// the content key, or the first chest below every low key (SPEC, Chests).
    public func placementParent(roomId: UUID, content: String) async throws -> UUID
    /// SHA-256("chest:<room uuid, lowercase>:<name>") folded to a version-5-shaped UUID (ADR-026 D7).
    public static func chestId(roomId: UUID, name: String) -> UUID
    /// The chest named `name` under a room: the active row, a revived tombstoned row with the
    /// derived id, or a new depth-3 row. The creation stamp is drawn first: an exhausted clock throws
    /// `LocusKitError.hlcCounterExhausted` with nothing written.
    public func createChest(roomId: UUID, name: String, now: Date) async throws -> Node
}
```

`ChestPlacement`, `MortonKey` and `KeyRange` live in EngramLib (`MortonKey.swift`; Rust `engram_lib::chest_placement::{CAPACITY, FILL, permutation, key(&Fingerprint256) -> MortonKey, deal, range_index}`, `MortonKey { words: [u64; 8], hex(), from_hex() }`, `KeyRange<K>`); LocusKit depends on EngramLib for them (`Package.swift`, `Cargo.toml`). `ChestRange` is a read model, never persisted: a chest's low key is its node name. Rust twins: `Estate::chests_in(wing, room) -> Result<Vec<ChestRange>, _>`, `Estate::containers_in(wing, room)`, `Estate::drawers_in_container(node_id) -> Result<Vec<Drawer>, _>`, `Estate::rebin_room(wing, room, now_millis) -> Result<usize, _>`, `estate_verbs::CHEST_REBIN_VERB`, `ChestRange { chest_node_id, low_key, count }`; `NodeStore::{CHEST_DEPTH, find_node, active_chests, room_node_for_parent, placement_parent, chest_id, create_chest}`. `NodeStore::create_node` admits depth 3 with a room parent (I-NT-2 max 3).

Placement is applied at every write that files or moves a drawer: `capture`, `captureBatch`, the dataset-handle capture, and `reanchorGated` / `reanchor_gated`. Every read that means "the room" resolves through `roomNode(forParent:)`: the Merkle rollups (a room's root covers its subtree, so a re-bin never changes it), the withdraw and expunge rollups, the contradiction endpoint, the tunnel association labels, the inventory snapshot ancestry (root, wing, room; chests are never reported), and the wing read, wing summaries and room summaries, which join drawers on the rooms and their chests. Rust `InventorySnapshotDrawer.parent_node_id` names the parent as it is (room or chest).

`reanchorGated` / `reanchor_gated` (Swift `DrawerStore`, Rust core `reanchor_gated` forwarded by the SQLite and PostgreSQL stores) admits a drawer in active, pending, contested or accepted (the gate's `mutate` self-loop; S-1 and S-4 still apply to accepted). Every other state is refused with `invalidContent("reanchor rejected by gate: <reason>")`. A guarded lattice reanchor (Swift `reanchorGated(..., validation:)`, Rust `reanchor_lattice_if` / `Estate::reanchor_anchor_if`) also refuses a row missing in its transaction with `drawerNotFound` (Rust `DrawerNotFound { id }`) and a validation that returns false with `invalidContent("reanchor source or accepted result changed")`; none of these reaches the caller as `Storage`. A refused reanchor changes no column and appends no audit row; a move the gate refuses creates no node. Rust `reanchor_gated` reads the row for its placement before its transaction, after the gate passes on that read; inside the transaction it reads the row again and, when `parent_node_id`, content or hidden placement changed since, refuses with `InvalidContent("reanchor source changed while its placement was resolved")`, and the nodes it resolved stay, empty. Swift `reanchorGated` reads, places and writes in its one serializable source transaction, so it has no such refusal. On InMemory and SQLite, within one storage instance, the storage's transaction gate holds every other task's write out until the transaction ends, and Swift's node writes for the move run inside it and roll back with it (Rust's run before it and stay). On PostgreSQL, SERIALIZABLE isolation aborts a transaction whose drawer row changed after its read: the caller gets a storage error, not this refusal, and nodes created on another connection stay, empty. Neither port commits a stale placement (LOCUSKIT_SPEC § 5, the gated-read paragraph, 3.66.1). An admitted reanchor writes `parent_node_id`, the lattice columns when a lattice anchor is given, and `content_fingerprint` (recomputed in the same transaction, both ports); the three bitmaps are unchanged and one `mutate` audit row carries the anchor delta.

## Fact review (3.25.0, contract 2.0.0 C17)

**Swift:**

```swift
public extension KGFact {
    var isProvisional: Bool { get }              // operationalBitmap bit 15 (bit 14 is factVectorsIndexed)
    static let provisionalBit: Int               // 15
    static let provisionalMask: Int64            // 1 << 15
    static let reviewBitsMask: Int64             // the fact review bits: provisionalMask
    var isJudgedByJev: Bool { get }              // operationalBitmap bit 16: the Jev judge decided it (3.51.0)
    static let judgedByJevBit: Int               // 16
    static let judgedByJevMask: Int64            // 1 << 16
    static let extractionAxesMask: Int64         // bits 0-12 and 16
    static let accessFloorRecordedMask: Int64    // 1 << 17: the filed-access floor is recorded (3.55.0)
    static let accessFloorShift: Int64           // 12: floor fields at bits 18-35 (adjective bits 6-23 << 12)
    static let accessFloorPerFieldMask: Int64    // 1 << 36: the floor is final and treated per field, never re-derived by upgrade; either recorded per field or stored whole and conservatively marked by upgrade when no source is held or by a live re-grade write that meets it (3.57.1)
    static let accessFloorMask: Int64            // bits 17-36
    var accessFloor: Int64? { get }              // the floor as adjective bits 6-23, nil when not recorded;
                                                 // per field since 3.57.0 (a field with no floor holds its laxest value)
    static func accessFloor(operational: Int64) -> Int64?
}
extension DrawerStore {
    /// Clears bit 15; AuditGate verb .mutate, reason "accepted". The audit
    /// row's operational snapshots carry only reviewBitsMask's bits.
    /// Throws invalidContent when absent, not provisional, or refused by the gate
    /// (`"kgFact accept rejected by gate: <reason>"`). Clears bit 15 only: every
    /// other bit of the fact's `operationalBitmap` is unchanged.
    /// Leaves the fact's `adjectiveBitmap`, and so its row state, unchanged;
    /// `KGFactReviewState.accepted` is the bit-15-clear read filter, not a row state.
    public func acceptKGFact(id: String, changedBy: String, now: Date) async throws
}
public enum KGFactReviewState: String, Codable, Sendable, CaseIterable {
    case provisional, accepted
    public func contains(_ fact: KGFact) -> Bool
}
public struct FactQuery {
    public let reviewState: KGFactReviewState?   // init(..., reviewState: KGFactReviewState? = nil)
    public let eventAfter: Date?                 // init(..., eventAfter: Date? = nil); inclusive, by filedAt
    public let eventBefore: Date?                // init(..., eventBefore: Date? = nil); inclusive, by filedAt
}
public struct KGFactTemplatePayload {
    public let confidence: Double?               // JSON "confidence"; omitted when nil
    public let finderConfidence: Double?         // JSON "finder_confidence"; omitted when nil
    public init(template:variant:parent:fields:conversationDate:speaker:sourceRowID:libraryDigest:bit:
                confidence: Double? = nil, finderConfidence: Double? = nil)
}
```

**Rust:**

```rust
impl KGFact {
    pub const PROVISIONAL_BIT: u32;              // 15
    pub const PROVISIONAL_MASK: i64;             // 1 << 15
    pub const REVIEW_BITS_MASK: i64;             // the fact review bits: PROVISIONAL_MASK
    pub fn is_provisional(&self) -> bool;
    pub const JUDGED_BY_JEV_BIT: u32;            // 16 (3.51.0)
    pub const JUDGED_BY_JEV_MASK: i64;           // 1 << 16
    pub fn is_judged_by_jev(&self) -> bool;
    pub const EXTRACTION_AXES_MASK: i64;         // bits 0-12 and 16
    pub const ACCESS_FLOOR_RECORDED_FLAG: i64;   // 1 << 17 (3.55.0)
    pub const ACCESS_FLOOR_SHIFT: i64;           // 12
    pub const ACCESS_FLOOR_PER_FIELD_FLAG: i64;  // 1 << 36 (3.57.1)
    pub const ACCESS_FLOOR_MASK: i64;            // bits 17-36
    pub fn access_floor(&self) -> Option<i64>;   // per field since 3.57.0 (an unfloored field holds its laxest value)
    pub fn access_floor_of(operational: i64) -> Option<i64>;
}
pub trait DrawerStore {
    /// Fail-loud default; DrawerStoreCore implements it, every forwarder delegates.
    /// Clears bit 15 only; every other bit of the fact's `operational_bitmap` is
    /// unchanged. Leaves the fact's `adjective_bitmap`, and so its row state,
    /// unchanged; `KGFactReviewState::Accepted` is the bit-15-clear read filter.
    fn accept_kg_fact(&self, id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError>;
}
impl Estate { pub fn accept_kg_fact(&self, id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError>; }
pub enum KGFactReviewState { Provisional, Accepted }   // serde snake_case
impl KGFactReviewState {
    pub fn contains(self, fact: &KGFact) -> bool;
    pub fn as_str(self) -> &'static str;
    pub fn from_name(name: &str) -> Option<Self>;
}
pub struct FactQuery { #[serde(default)] pub review_state: Option<KGFactReviewState>,
    #[serde(default)] pub event_after: Option<i64>,    // epoch ms, inclusive, by filed_at
    #[serde(default)] pub event_before: Option<i64>,   // epoch ms, inclusive, by filed_at
    /* unchanged */ }
pub struct KGFactTemplatePayload {
    #[serde(default, skip_serializing_if = "Option::is_none")] pub confidence: Option<f64>,
    #[serde(default, rename = "finder_confidence", skip_serializing_if = "Option::is_none")] pub finder_confidence: Option<f64>,
    /* unchanged fields */
}
// PartialEq without Eq from 3.25.0 (f64 fields): KGFactTemplatePayload,
// KGFactCanonicalValue, FactQueryRecord, FactQueryPage.
```

The rules are in the specification section "§ FACT_REVIEW".

## Status counts (3.29.0)

```swift
public struct DrawerStatusCounts: Sendable, Equatable {
    public let active: Int, subjectEligible: Int, subjectBearing: Int
    public init(active: Int, subjectEligible: Int, subjectBearing: Int)
}
public struct KGFactStatusCounts: Sendable, Equatable {
    public let active: Int
    public init(active: Int)
}
public struct TunnelStateCounts: Sendable, Equatable {
    public let retired: Int, endorsed: Int, contested: Int, proposed: Int, superseded: Int, withdrawn: Int
    public init(retired: Int, endorsed: Int, contested: Int, proposed: Int, superseded: Int, withdrawn: Int)
}
extension DrawerStore { public func countStatusDrawers() async throws -> DrawerStatusCounts
                        public func countStatusKGFacts() async throws -> KGFactStatusCounts
                        public func countTunnelStates() async throws -> TunnelStateCounts }
extension Estate      { public func countStatusDrawers() async throws -> DrawerStatusCounts
                        public func countStatusKGFacts() async throws -> KGFactStatusCounts
                        public func countTunnelStates() async throws -> TunnelStateCounts }
```

```rust
pub mod status_counts {
    pub struct DrawerStatusCounts { pub active: usize, pub subject_eligible: usize, pub subject_bearing: usize }
    pub struct KGFactStatusCounts { pub active: usize }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TunnelStateCounts { pub retired: usize, pub endorsed: usize, pub contested: usize,
                                   pub proposed: usize, pub superseded: usize, pub withdrawn: usize }
}
trait DrawerStore {
    fn count_status_drawers(&self) -> Result<DrawerStatusCounts, LocusKitError>;   // default: DatabaseUnavailable
    fn count_status_kg_facts(&self) -> Result<KGFactStatusCounts, LocusKitError>;  // default: DatabaseUnavailable
    fn count_tunnel_states(&self) -> Result<TunnelStateCounts, LocusKitError>;     // default: DatabaseUnavailable
}
impl Estate { pub fn count_status_drawers(&self) -> ...; pub fn count_status_kg_facts(&self) -> ...;
              pub fn count_tunnel_states(&self) -> Result<TunnelStateCounts, LocusKitError>; }
```

Semantics in SPEC § STATUS_COUNTS. The in-memory store implements
`count_status_drawers`, `count_status_kg_facts` and `count_tunnel_states`;
the SQLite and PostgreSQL stores and the boxed and wrapped stores forward.
`Estate.countTunnelStates()` / `Estate::count_tunnel_states()` delegates to
the store. `TunnelStateCounts` holds six counts over every `tunnels` row,
tombstoned rows included: `retired`, `endorsed` and `contested` (operational
bits 13, 14, 15; a row may be in several), `proposed` (lifecycle raw 1),
`superseded` (raw 2) and `withdrawn` (the decoded state: raw 3 or any raw 4-7).
Active rows are in no count.

## Source-mutation observer

Swift (`DrawerSourceMutation.swift`):

```swift
public protocol DrawerSourceMutationObserver: Sendable {
    func makeSession() -> any DrawerSourceMutationSession
}
public protocol DrawerSourceMutationSession: Sendable {
    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws
    func finish(rows: any RowStore, now: Date) async throws
}
extension DrawerStore {
    public func installSourceMutationObserver(backing: any Storage,
        observer: (any DrawerSourceMutationObserver)?) -> Bool
    public var hasSourceMutationObserver: Bool { get }
}
extension Estate {
    func installSourceMutationObserver(backing: any Storage,
        observer: (any DrawerSourceMutationObserver)?) async -> Bool
    var hasSourceMutationObserver: Bool { get async }
}
```

Rust (`source_mutation.rs`):

```rust
pub trait SourceMutationObserver: Send + Sync {
    fn session(&self) -> Arc<dyn SourceMutationSession>;
}
pub trait SourceMutationSession: Send + Sync {
    fn observe(&self, before: Option<&StorageRow>, after: Option<&StorageRow>,
        rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()>;
    fn finish(&self, rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()>;
}
// DrawerStore trait
fn set_source_mutation_observer(&self, observer: Option<Arc<dyn SourceMutationObserver>>) -> bool;
fn has_source_mutation_observer(&self) -> bool;
// Estate
pub fn install_source_mutation_observer(&self, backing: &Arc<dyn Storage>,
    observer: Arc<dyn SourceMutationObserver>) -> bool;
pub fn has_source_mutation_observer(&self) -> bool;
```

One session per source transaction; `observe` per reported drawer row; `finish`
once on the transaction's own rows before commit, not called when the body
fails; at most once per session; a fresh session per attempt of the transaction
closure; a nested source transaction gets its own session. Rust `now` is epoch
milliseconds. A single capture's and a batch's session observe and finish at the
capture's supplied `now`; a batch's takes the batch `now` whatever a row's `captureDate` (S-282). A capture batch is one source transaction in both ports (SPEC
B-1a), so a batch of N drawers costs one session and one `finish`, not N. Behaviour: [LocusKit SPEC §
Source-mutation observer sessions](LOCUSKIT_SPEC.md#source-mutation-observer-sessions).


## ID binding (3.61.0, 3.67.0)

```swift
// LocusKit/IDBinding.swift
extension TypedValue {
    /// A LocusKit id bound as the text its column stores; the form Swift writes.
    public static func idText(_ id: UUID) -> TypedValue          // .text(id.uuidString)
}
/// The stored spellings an id lookup matches.
public enum LocusID {
    public static func spellings(_ id: UUID) -> [String]          // RowKeyDerivation.idSpellings(fromText: id.uuidString): [upper, lower]; one when equal
    public static func spellings(_ text: String) -> [String]      // RowKeyDerivation.idSpellings(fromText: text)
    public static func spellings<S: Sequence>(_ texts: S) -> [String] where S.Element == String  // union, first-seen order
    public static func key(_ text: String) -> String              // uppercase form of a UUID; the text otherwise
}
extension StoragePredicate {
    public static func idEq(_ column: Column, _ id: UUID) -> StoragePredicate     // .in(column, spellings)
    public static func idEq(_ column: Column, _ text: String) -> StoragePredicate
    public static func idIn(_ column: Column, _ texts: [String]) -> StoragePredicate
    public static func idIn(_ column: Column, _ ids: [UUID]) -> StoragePredicate
}
```

```rust
// locus_kit::id_binding
pub fn id_spellings(id: &Uuid) -> Vec<String>;                    // id_spellings_from_text on the uppercase text: [upper, lower]; one when equal
pub fn text_id_spellings(text: &str) -> Vec<String>;              // persistence_kit::id_spellings_from_text(text)
pub fn texts_id_spellings<S: AsRef<str>>(texts: &[S]) -> Vec<String>;
pub fn id_key(text: &str) -> String;
pub fn id_eq(column: Column, id: &Uuid) -> StoragePredicate;      // StoragePredicate::In(column, texts)
pub fn text_id_eq(column: Column, text: &str) -> StoragePredicate;
pub fn text_id_in<S: AsRef<str>>(column: Column, texts: &[S]) -> StoragePredicate;
```

The spelling list is PERSISTENCEKIT_SPEC D-5 (id spellings); LocusKit's spelling
functions return it.

**Package-level items, not contract.** Rust `#[doc(hidden)] pub` items exist only
for LocusKit's own migrations crate (`locus-kit-schema-migrations`) and LocusKit's
tests: `estate_stamp`, `fact_source_regrade::{bits, text, fact_event}`,
`id_binding::{preferred_row, storage_id_text}` and the `LatticeAnchor` re-export.
Swift declares their twins `package` (`EstateClock+EstateStamp.swift`). No other
kit calls them, and they carry no compatibility promise; another kit that needs
one asks for an interface row first.
Every LocusKit id column is TEXT. A write binds a Swift `UUID` through `idText`
(uppercase) and a Rust `Uuid` as `TypedValue::Text(id.to_string())` (lowercase).
Never `.uuid(id)` / `TypedValue::Uuid`: PostgreSQL binds that as a native uuid
parameter and has no `text = uuid` operator. Every lookup on a node-reference
column, and every lookup that formats a typed UUID for another id column, goes
through `idEq` / `idIn` / `id_eq` / `text_id_eq` / `text_id_in`, which match both
stored spellings. `DrawerStore.resolveNodeNames(parentNodeIds:)` /
`resolve_node_names` (and the `Estate` and `GeniusLocusKit` forwards) answer under
the spelling the caller supplied and take no spelling-preservation parameter.
Drawer-id lookups by caller-held text (`getDrawer(id:)`, `drawers.id`,
`kg_facts.sourceDrawerID`, tunnel and association endpoints, `recall_ratings`
drawer references) take the same path. Their list is the caller's text, then
uppercase and lowercase for a UUID, and it does not discover other mixed-case
stored variants of the UUID. Audited identity (§ Audited tunnel insert and
unretire) is a separate complete-identity check in the same layer and exposes no
public symbol.
Whether a text is UUID text (36 bytes, hyphenated) is decided by PersistenceKit's
`RowKeyDerivation.uuid(fromText:)` / `persistence_kit::row_key_derivation::parse_uuid_text`
([PersistenceKit interface](PERSISTENCEKIT_INTERFACE.md)); LocusKit calls them and
declares no symbol of its own for it. Behaviour: [LocusKit SPEC, ID
binding](LOCUSKIT_SPEC.md).
