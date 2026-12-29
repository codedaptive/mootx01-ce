---
title: LocusKit Specification
version: 24.0.1
status: active
date: 2026-12-28
description: "Behavioral specification for LocusKit. 3.0.0 is schema v19 (Encoder Rerank Program): the encoder registry (encoder_models), the span index bit (operationalBitmap bit 27), the ssc_facts column, and the single v10 → v19 migration hop; the adornment tables and the distilled columns are gone. 3.0.1: removed the stored-distillation dependency from subject invalidation. 3.2.0 is schema v20 (Fact Extraction): twelve kg_facts evidence and projection columns, the fact_extractor_models registry, operationalBitmap bit 28 (factsExtracted), KGFactSearchProjectionBackfill, and a two-hop migration ladder (v10 → v19 → v20). 3.3.0: withdrawKGFact / withdraw_kg_fact now accepts changedBy/changed_by and reason parameters and routes through AuditGate.admit (verb Retract, active → withdrawn), emitting a sealed audit row in the same transaction as the bitmap update. 3.4.0: expungeGated / expunge_gated adds a sensitivityCeiling parameter (AdjectiveSensitivity, default .secret / Secret); the lineage cascade refuses any sibling whose sensitivity tier exceeds the ceiling, leaving it byte-identical and recording its id in ExpungeOutcome.refusedSiblingIDs / refused_sibling_ids. 3.5.0: BitmapEvaluationResult / BitmapEvaluationResult reports rows excluded only by the default-injected sensitivity ceiling without surfacing those rows. 3.20.0: kg-fact operational bit 14 (factVectorsIndexed), its insert mask, set/clear, the owed and retired-holder debt reads, and the active-fact clear in EncoderModelStore.activate; no schema change. 3.21.0 (2026-09-28) is schema v22 (ADR-037): kg_facts.template_bitmap and the FactQuery template mask; the ladder records the v20 → v21 hop (the derivation marker, derivation_result_id) and the v21 → v22 hop. 3.22.0 (2026-09-28) is schema v23 (event time, ruling 2026-09-28): drawers.eventTime NOT NULL, idx_drawers_eventTime, the v22 → v23 hop (repair NULL event times with the creation time, rebuild the table to the constraint, index), and no reader substitute for a missing event time. 3.22.0 (2026-09-30): § FACT_EXTRACTION defines the fact-extraction source (live; active cluster or superseded), used by debt, publication and rejection in both ports. 3.23.0: § FACT_REVIEW: KGFact operational bit 15 isProvisional, acceptKGFact / accept_kg_fact, the FactQuery review state, and the template payload confidences (contract 2.0.0 C17). 3.24.0: the merged KGFact operational layout, bit 14 factVectorsIndexed and bit 15 isProvisional; the accept audit row records only the fact review bits. 3.27.0: one canonical_payload format in both ports (Swift JSONEncoder bytes, shared vector canonical_payload_v1.json); a Rust-format row is the typed upgrade error. 3.28.0: only a convertible earlier-encoding row with matching columns is the error, other rows are skipped; shared decode rules (Swift Int, proof fields, nesting, duplicate keys, NUL) pinned by rejected/accepted tables. 3.29.0: UTF-8 with a leading {, ASCII keys, integer keys as integer literals, correctly rounded doubles, byte-compared identity columns including temporal precision. 3.30.0: a strict RFC 8259 recogniser shared by both ports; no underflow, overflow or negative zero; confidences read under the bound key only. 3.31.0: number tokens at most 1,024 bytes and 1e308 in magnitude; no zero with an exponent. 3.33.0: template payload confidences in [0, 1]; doubles read through serde_json float_roundtrip, pinned by json_float_parse_v1.json; fact ids matched by exact text. 3.34.0: combines two development lines' changelogs, one carrying the Core AI and ONNX encoder work. 3.34.1: the status fact count names provisional facts. 3.37.0: B-1a, a capture batch writes its fresh drawers in one transaction and its superseding drawers in a second, both ports (Rust insert_fresh_batch / insert_superseding_batch, Swift insertSupersedingBatch; replaced by 3.38.0, none exists now). 3.37.1: B-1a in-batch lineages supersede; seeding, partial-commit and backend notes. 3.38.0: B-1a a capture batch is one source transaction in input order, all-or-nothing on every backend (Swift insertCaptureBatch, Rust insert_capture_batch). 3.38.1: B-1a nodes created before the batch transaction stay after a rollback; gate telemetry and the SQLite writer wait. 3.39.0: B-1a, a plain write from another task or thread never joins an open capture batch; it waits and runs after it (PersistenceKit SPEC B-2a). 3.45.0: § INBOUND_DEVICE_LOCAL_BITS, drawer bits 27-29 and kg_facts bit 14 recomputed at the inbound sync seam in both ports. 3.46.0: markFactExtractionSettled / mark_fact_extraction_settled. 3.56.0: operationalBitmap bit 30 isVaultClass (vault-class mark; capture mask, vocabulary slot, sticky at the inbound seam); bit 18 reserved again; derived drawers inherit privacy marks. 3.56.1: bit 30 is grow-only on every write path (gated writes, LocusKit consolidation floor). 3.57.0: § FACT_SOURCE_REGRADE Floor, KGFact operationalBitmap bits 17-35 record each fact's filed-access floor; a re-grade never lowers a fact below it; the upgrade repair raises laxer active facts. 3.57.1: the seam refuses an I-22 adjective; a floor never holds I-22; a held-row upsert is raised to its floor. 3.57.2: that upsert records an unrecorded floor before the access moves. 3.58.0: the vault-import rule (VaultImportRule / vault_import_rule) is a LocusKit predicate; the Jev gate refuses a drawer that matches it, the inbound seam marks it with bit 30; no upgrade step touches bit 18; Swift hasFeatureFlag is a raw AND, as Rust. 3.59.0: the floor is per field (only the fields filed stricter than the source; a field with no floor holds its laxest value); an arrival's floor joins the sender's; a re-grade counts the facts its floor held up; the upgrade repair re-derives floors recorded whole. 3.59.1: KGFact operational bit 36 marks a per-field floor, so the upgrade re-derives a whole floor once; a held-row upsert is raised to its held source; both arrival orders record one floor. 3.59.2: a recorded floor a write did not derive keeps its bit 36 as stored; the future-writer rule covers writers out of contested; open ruling R-6 on arrival trust. 3.60.0: B-7b, each container fingerprint OR-in and AND-in of one row is one storage transaction in both ports; the Rust PostgreSQL resolve_node_names forward is tested live. 3.60.1: B-7b states its preconditions and the open rebuild race (ruling R-RB3-REBUILD). 3.61.0: addKGFact / add_kg_fact refuse an undeclared sensitivity or trust and I-22; the inbound seam refuses an undeclared trust and checks tunnels; the Swift ceiling refuses adjectiveBitmap under another letter case; the upgrade access-field repair. 3.61.1: the Swift ceiling refuses an adjectiveBitmap that is not an int or bitmap; the repair refreshes a drawer fingerprint, writes a declared secret-and-public drawer or fact private and keeps tunnel exportability. 3.61.2: the repair event reason names its cause; an undecodable drawer is still repaired. 3.61.3: the repair logs the count of undecodable drawers it kept the fingerprint of. 3.62.0: the upgrade reads a 1.1.x or whole floor against the source as it stood at the fact's filing, from the source's audit trail, falling back to the source today and counting those; LaxFactRegrade.Counts / LaxRepair. 3.62.1: the trail must replay to the row (a planted event falls back), the first event is read when none precedes the filing, a same-millisecond event counts as before, and a fallback is noted on the event. 3.62.2: a first event after the filing is read only when it is a capture; the trust boundary of the trail reading is stated; the note names the cause. 3.62.3: the trail walk skips sensitivity-audit and grant-audit events; a replicated event, not a peer's, is the skew case. 3.62.4: an observability event is skipped only by actor and verb together. 3.63.0: § ID binding, a LocusKit id binds as the text its TEXT column stores (Swift TypedValue.idText), so Swift LocusKit runs on PostgreSQL. 3.64.0: the lifecycle table AuditGate reads carries the cookbook §9.3 edges out of accepted (contest, supersede, retract, decay; never tombstone, S-3), and a fact demotion passes that table check. 3.64.1: S-3 bars only the direct accepted to tombstoned edge; the receiver's contested-agrees rule reads state alone. 3.65.0: the upgrade's lax-fact re-grade notes and counts the floor fields the source's audit trail clears; 3.65.1 states what the notes cannot mark. 3.66.0: tunnels follow I-22 at the seam and in the upgrade repair; addTunnel / add_tunnel and the tunnel restamp refuse an unfileable bitmap, and Rust add_tunnel stamps the endpoint tier as Swift does; the repair counts rows it writes into a forbidden combination and rewrites stale unset-lineage fingerprints; Rust expunge_gated and reanchor_gated read inside their transaction; an unset lineage decodes to the drawer's row key. 3.66.1: the inventory snapshot decodes an unset lineage the same way in both ports; a Rust reanchor the gate refuses creates no node; the Rust orphan seal reads the row once, in its transaction. 3.67.0 (ruling K1 B): S-3 protects the row: expungeGated / expunge_gated refuses a drawer that was ever accepted (accepted now, operationalBitmap bit 31 everAccepted, or an accepted state in its audit trail), target and lineage siblings, whatever state it has moved to; bit 31 is sticky, set by the state writer and the inbound seam. 3.67.1: bit 31 is set through the gate (slot ever_accepted) and kept by gated operational writes; S-3 states its per-device boundary. 3.67.2: bit 31 states why no capture sets it (captureMask). 3.67.3: B-8b names the gate's third sibling refusal. 3.67.4: an already tombstoned sibling skips the S-3 check, as the target does. 3.68.0: both ports hash the estate UUID and the lineage in the drawer fingerprint as Swift's uppercase uuidString (Rust uuid_text), pinned by the shared vector drawer_fingerprint_v1.json; the upgrade's fingerprint refresh (DrawerFingerprintRefresh / drawer_fingerprint_refresh) rewrites every stale drawer fingerprint once and takes over the unset-lineage refresh from the access-field repair. 3.69.0: § ID binding, one public id lookup that matches both stored spellings (Swift LocusID / StoragePredicate.idEq, idIn; Rust id_binding), used by every node-reference lookup and by GeniusLocusKit in both ports; name resolution keyed by the caller's spelling; preservePhysicalUUIDSpellings removed; a source-scan gate against a uuid bind or a single-spelling lookup; tunnel reads order by filedAt then id. 3.70.0: B-7c, the accepted UUID text is exactly 36 bytes, hyphenated, either letter case, read by one parser per port (Swift RowKeyDerivation.uuid(fromText:), Rust parse_uuid_text) at the row key, the merkle node id, the drawer lineage decode and the id lookup. 3.71.0: Rust gains the inbound sensitivity ceiling, locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage, over InboundSyncStorage; both ports' ceilings also refuse an undeclared or I-22 adjectiveBitmap on every table, after the ceiling comparison, pinned by the shared case list sensitivity_ceiling_v1.json. 3.71.1: the ceiling's tombstone guard reads every row the tombstone matches, in both ports; the precondition for syncing proposals, associations or learned_references. 3.72.0: the source re-grade demotion, held and arrival, is admitted by AuditGate.admit as contestFromSourceRegrade against a demotion vocabulary declaring the floor bits 17-36; every gate caller passes its reason in. 3.72.1: a refused arrival demotion refuses the whole inbound row; the bits 17-36 note names the gate slot. 3.73.0: every tunnel writer stamps through one helper (stampedTunnel / stamped_tunnel) that stores the highest of the caller's tier and the endpoint drawers' tiers, an off-tier endpoint read up (AdjectiveSensitivity.upward / from_raw_upward); Swift addTunnel and tunnel capture return the stored tunnel; expungeGated / expunge_gated read the lineage inside their transaction, refuse a sibling without a UUID id and still erase the target, read a sibling's tier up at the ceiling, and report ExpungeOutcome.scrubbedIDs / scrubbed_ids; the Swift orphan seal is one transaction. 3.73.1: the tunnel restamp keeps the stored tier as a floor too. 3.75.0: ManifestRows / manifest_rows reads and removes manifest rows over a bare storage, for the upgrade fold of GLK preference rows. 3.77.0: § FACT_STATE_SYNC (design), a fact's state change syncs as a kg_fact_states row merged by revision, state rank and event id at the inbound seam. 3.77.1: design revision 2, a grow-only set of state events keyed by event id. 3.77.2: withdrawn heads the register order; the upgrade queue keys on real event ids. 3.77.3: combines two development lines (both changelogs kept). 3.77.4: the Swift room reads and the Rust per-container read follow the 3.21.0 order, event time, content, then id. 3.78.0: the bounded training-id read (activeCorpusContentIDs(limit:) / active_corpus_content_ids_limited) orders ids as the unbounded intake list and the room read do, ASCII case folded, then the stored bytes. 3.79.0: B-8c, the tombstone checks the target against the caller's unlock inside its transaction, tier read up; records above the unlock are skipped and counted (ExpungeOutcome.skippedAboveUnlock / skipped_above_unlock; Rust ExpungeOutcome.event is an Option); Drawer.adjectiveSensitivityReadUp / adjective_sensitivity_read_up. 3.80.0: the tombstone takes the caller's exportable-only posture (exportableOnly / exportable_only); a record that is not public is skipped and counted in skippedNotExportable / skipped_not_exportable. 3.80.1: changelog wording only. 3.81.0: the SPEC brought to the code: § 2 nouns, § 3 dependencies and consumers, § 10 telemetry per port, the I-2 pinned bit, Trace-reward write verbs moved from § 12 to § 16 (Chests keeps § 12, which other documents and code cite), process references removed from the body; SPEC and INTERFACE carry one kit version from 3.81.0. 3.82.0: R-7, a drawer erased on this device is never written again from a peer: the inbound seam refuses an insert or upsert to drawers whose id (any spelling) is in erasure_ledger or whose local row is gone here, ledgers an applied peer erase, and ledgers the gone rows a peer delete_sync removes; new § R-7 in both ports. 3.83.0: both wrappers forward the local operations to their base so the base's behaviour is the one that runs; Rust InboundSyncStorage and SensitivityFilteredStorage forward merge_shard, with_bulk_writes and with_deferred_checkpoints; Swift InboundSyncStorage forwards openExisting, withBulkWrites and withDeferredCheckpoints, and Swift SensitivityFilteredStorage forwards openExisting (its two brackets, forwarded to the seam, now reach the base through it); Swift has no shard merge on the Storage protocol, so the merge forward is Rust only; none of these is subject to the inbound rules or the ceiling. 3.84.0: both wrappers forward the encryption-pending report (Rust encryption_pending, Swift encryptionPending) to their base, so a pending encryption is reported rather than read as false; SensitivityFilteredStorage's report reaches the storage through its inbound seam; the report is a read, not an inbound row. 3.85.0: an undeclared adjective raw decodes fail closed on the Drawer, KGFact, Tunnel and Proposal accessors (state rejected, trust ambient, sensitivity secret, exportability private unchanged), in both ports; the S-1 accept pre-check refuses a row whose raw trust is not a declared Trust case. 3.85.1: the held re-grade write refuses an undeclared state raw, and `fileable` returns false for one, so the upgrade repair counts such a row as a forbidden combination and still writes it. 3.85.2: Rust test builds link the vendored SQLCipher 4.16.0 on SQLite 3.53.1 through rusqlite's sqlcipher feature, with no bundled* feature in the manifest; an engine gate test asserts the linked versions. No behavior change. 3.86.0: the recall cluster filters admit only declared state raws; the accept S-1 floor is trust raws 3, 4 and 5 (cookbook §9.5 and §2.6), refusing 0-2, 6 and 7-63; countStatusDrawers counts a drawer only at sensitivity raw 0 or 16, an undeclared raw reading as secret and not counted; an off-tier sensitivity raw is above every inbound ceiling below secret. 3.87.0: every liveness reader branches on the declared state raws (cluster A 0-3, cluster B 16-19, cluster C 32-33), so an undeclared state raw (4-15, 20-31, 34-63) is retired in every reader; the fact-vector debt reads count only declared cluster A raws; the holder reads add the undeclared raws 4-15 that the holder index's floor misses; the partial index WHERE texts are unchanged. 3.88.0: the per-axis read-up rule is stated in § B-8c; the expunge unlock, tunnel stamp and sensitivity repair are pinned fail closed per axis over all 64 raws, both ports. No code or surface change. 3.90.0: an undeclared tunnel lifecycle raw (4-7) decodes as withdrawn, never active, in both ports (R-126); the decode does not throw and never rewrites the stored bitmap. No signature or schema change. 5.2.0: consolidation refuses a living lineage head; fold-in tunnels carry the call's actor and now; committed-capture telemetry is independent of coverage (R-258). 6.0.0: removes the unused Rust wipe_all_content API; B-17 clarifies recovery after a post-link store error (R-217 item 2, R-219). 6.1.0: capture-head-order orders implicit selection and the revive guard's living-successor read by filedAt DESC, id DESC; named captures and fold-in supersede active or contested lineage siblings, refuse a pending row with the same text in both ports, and write exactly one supersedes tunnel per flip; lineage-mismatch text agrees in both ports. No public name, receipt type or schema change. 6.2.0 (S-41, K-520): S-1 admits only trust raws 3-5 at the store check and accept guard alike; accepted rows outside that set stay readable and can leave accepted; AccessFieldRepair.Counts adds report-only post-repair counts of accepted drawers and facts outside the floor on every run, excluded from total, with no new writes or upgrade step. 6.3.0 (S-40): a drawer adjective correction (`correctSensitivity` / `correctExportability` / `correctTrust`) on a pending, contested or accepted drawer, admitted since 6.0.2, is refused again, whatever the value, in LocusKit's correction path before AuditGate.admit, with disciplineViolation (from == to == the state raw, reason "adjective correction refused: the drawer is not active"); every other non-active state shows the same refusal; identity refresh keeps the mutate self-loops. 6.3.1 (capture-ts-seconds): Rust capture events and drawer capture metrics report `ts` in epoch seconds, as Swift does; the epoch-millisecond `now` is divided by 1000 at the telemetry boundary. 6.3.2 (locus-cascade-reason-case): the two audit reasons that interpolate a typed lineage UUID (the supersession cascade and fold-in reasons) write the id in lowercase hyphenated form in both ports, overriding the earlier uppercase spelling. 6.3.3 (reanchor-accept-contract): § Reanchor states the gate's admitted states, placement-only writes and refusal; § acceptKGFact states that the review accept leaves the row state unchanged; no behaviour change. 6.3.4 (locus-cascade-reason-case-2, S-57): the supersession cascade and fold-in audit reasons write the lineage id uppercase hyphenated in both ports (Swift `uuidString`, Rust `uuid_text`); the 6.3.2 lowercase direction is withdrawn. 6.3.5 (regrade-through-gate): the source re-grade event (regradeFromSource) is admitted through AuditGate.admit on verb mutate in both ports; the event id is the gate's content id; a refused re-grade rolls back the whole mutate; no signature or schema change. 6.3.6 (locus-sealed-label, S-60, K-571): `Drawer.sealed` is labelled with its known divergence; no writer exists in either port, so it reads 0; no code, signature or schema change. 6.3.7 (locus-dreaming-recalc-label, S-87, K-628): `Drawer.dreamingRecalcRequired` (adjective bit 26) is labelled with its known divergence; expunge is its only writer and no drain clears it yet; no behaviour, signature or schema change. 6.3.8 (capture-ts-threaded-now, S-85): the capture metrics (`locuskit.drawer.capture_latency_ms`, `locuskit.drawer.capture_count`) take `ts` from the verb's threaded `now` in epoch seconds in both ports; latency start and end times stay on the wall clock. 6.3.9 (locus-metric-ts-other-emitters, S-92, S-93): the KGFact-add and tunnel-add metrics take `ts` from the inserted noun's `filedAt` in epoch seconds in both ports; the drawer-query and KGFact-query metrics read the wall clock for `ts` inside the enabled-only emission body in both ports (R-139 telemetry exemption, cited in I-6); no public signature, metric name, tag or value change. 6.4.0 (locus-floor-mark-old-form, S-132): the upgrade's lax-fact re-grade marks a stored whole floor with bit 36 when the fact has no held source (empty sourceDrawerID, or one that names no drawer row); the marker changes no other bit or field, nothing is re-derived or relaxed, and the held-source path is unchanged; bit 36 means final and treated per field, never re-derived, whether recorded per field or conservatively marked whole; no schema, bit or public signature change. 7.4.0 (locus-batch-proposal-seam): `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` files a batch of contradiction proposals in one serializable transaction, all-or-nothing, with `stale(index:)` / `Stale { index }` for the first stale request; the single filer is the one-element batch; Rust emits `locuskit.tunnel.add_count` once per created tunnel after commit, as Swift does; no schema or bit change. 7.6.0: drawer-id lookups by caller-held text probe exact text plus uppercase and lowercase UUID forms through the shared id lookup; Rust adds `has_association_between_drawers`, matching Swift's `hasAssociationBetweenDrawers`; no stored byte, schema or bit change. 8.0.0 (locus-proposal-digest-s241, MAJOR): the contradiction-proposal request is the ten Rust-shaped fields in both ports (Swift `renewalKey`, `targetDigest`, `evidenceID`, `addedBy`, `filedAt` and `declinePolicy` removed, no aliases); the actor is fixed `aria-v2-contradiction`; `now` is explicit (Swift `Date` through the ISO8601 epoch-millisecond conversion, Rust `i64` ms); digests are recomputed from the fresh rows with Rust's length-prefixed bytes; replay is exact equality on a v1 hex-encoded label field; a tombstoned exact replay settles; the decline history is the same canonical-pair rows in both ports, with optional tiers; the capture family takes a required caller `now` (S-282: Swift `capture(_:now:)`, `captureBatch(_:now:)` and tunnel `capture(_:now:)`, no default and no old-signature overload; Rust `now: i64` unchanged), stamping single-capture filedAt, default eventTime (an explicit eventTime is kept), subjectAt when present, on-demand nodes, audit seeds, coverage, telemetry and observer from it; batch captureDate overrides row clocks, audit seeds and gate-count timestamps, not the batch clock for nodes, coverage, capture events or observer; audit HLC physical time never rewinds; no schema change and no migration. 8.1.0: the Catalog question names hasNoTables / has_no_tables, forwarded by both wrappers to their base; no schema change and no migration. 9.0.0 (locus-floor-mark-push2, S-289): a live re-grade that meets a stored whole floor marks it per field (bit 36), keeping its fields as stored (Never I-22); whole floors came only from dev builds on 2026-10-07 and are outside the upgrade contract; no schema, signature or bit change. 9.1.0 (locus-rust-ceiling-outbound, S-290): both ports filter outbound changes, judge a values-less update by reading the row, and deliver ceiling-lowering retractions to every live drawers subscription; Rust gains retract_and_lower_ceiling; no schema change and no migration. 9.2.0 (r305-derivation-reads-up, R-305): an installed FactDerivationAcceptanceSource answers the binding probe's format branch and the acceptance pointer, so LocusKit reads neither GLK table; with none installed the GLK tables are read directly, a transitional path; no schema change and no migration. 9.3.0 (r334-step5, S-399, R-338): the outbound ceiling section states that PersistenceKit 11.1.0 closed K-481; § INBOUND_DEVICE_LOCAL_BITS no longer cites a repository-wide InboundSyncSiteTests gate (removed under R-338); no code, signature or schema change. 9.3.1: bitmap evaluator event-time and room ordering clarified. 9.3.2: evaluator eventTime ties order by the body at every hydration level; returned content unchanged (S-427, S-432). 9.3.3: associate states that it files a new row or leaves an existing one unchanged, never strengthens, and does not store the weight."
spec_type: kit
authors: MOOTx01 maintainers
package: LocusKit
relates_to:
  - LOCUSKIT_INTERFACE.md  (the API surface this spec contracts)
  - GENIUSLOCUS_ARCHITECTURE_SPEC.md  (§ estate model, bitmap layouts, recall pipeline, audit reconstruction)
  - PERSISTENCEKIT_SPEC.md  (the storage protocol LocusKit binds to)
  - SUBSTRATELIB_SPEC.md  (the write gate AuditGate.admit, the row-state automaton and MerkleHash)
  - SUBSTRATETYPES_SPEC.md  (Fingerprint256, SimHash, HyperplaneFamily and ORReduce: the drawer fingerprint and container pruning)
  - ARIALEXICONLIB_SPEC.md  (the verb vocabulary the estate surface serves)
purpose: |
  LocusKit is the structured-memory and knowledge-graph tier for one
  estate. It owns the four nouns the substrate stores: Drawer (the
  atomic, content-immutable memory unit), KGFact, DiaryEntry, and
  Tunnel: together with the Estate actor that opens storage, validates
  the manifest, and applies the nine ARIA verbs (capture, recall,
  mutate, withdraw, expunge, reanchor, propose, associate, learn). It
  encodes all boolean and categorical row state in Int64 bitmaps (no
  Bool stored properties), keeps an append-only bitmap-audit trail with
  HLC-keyed forward-fold historical reconstruction (via AuditLogFold), and
  prunes recall with per-container OR fingerprints. It depends on PersistenceKit for
  storage, SubstrateLib for the write gate (`AuditGate.admit`), the row-state
  automaton and `MerkleHash`, and SubstrateTypes for fingerprint math; it
  does not coordinate
  multiple estates (that is GeniusLocusKit). The companion INTERFACE
  document carries the signatures.
---

# LocusKit Specification

## Canonical fact enumeration and source history

Canonical fact values are stored separately from the legacy KG triple in
`kg_fact_canonical_values`, owned by `FactCanonicalValueStore` under the
`LocusKitCanonicalFactValues` schema declaration. `KGFactCanonicalValue` retains
catalog and shape identity, typed normalized value, temporal precision, assertion
kind, polarity, modality and attribution. A partial date remains partial; a
missing year is not supplied by enumeration. Original source evidence and the
existing derivation binding remain authoritative.

**Stored payload format.** `canonical_payload` holds one format in both ports.
It is Swift's `JSONEncoder` encoding of `KGFactCanonicalValue` with
`.sortedKeys` and `.withoutEscapingSlashes`:
- compact, with object keys sorted by their UTF-8 bytes at every level;
- camelCase keys (`catalogID`, `catalogDigest`, `shapeID`, `predicateID`,
  `valueType`, `normalizedValue`, `temporalPrecision`, `assertionKind`,
  `polarity`, `modality`, `attribution`, `payloadVersion`, `templatePayload`,
  `sourceAttributionProof`);
- the assertion kind as its `KGAssertionKind` raw value (0 asserted,
  1 inferred, 2 hypothesized, 3 contradicted);
- the vocabulary fields as their Swift enum raw values;
- absent optional fields omitted, never `null`;
- `/` and non-ASCII text left unescaped;
- doubles (the template payload's confidences) as the shortest round-trip
  digits with no trailing `.0`, in exponent form (`1e-05`) below 1e-4 and
  above 2^53.

`FactCanonicalValueStore.encodedPayload(_:)` / `encoded_payload` writes these
bytes, and `decodePayload(_:)` / `decode_payload` reads them. The shared vector
`LocusKit/Tests/Conformance/canonical_payload_v1.json` pins them: one payload
per assertion kind, value type and temporal precision, an attributed value with
a proof, and template payloads. Each port encodes every case to the vector's
exact bytes and decodes it. Both decoders accept the same payloads, and the
vector's `rejected` and `accepted` tables pin that:
- Before decoding, both ports run the same strict recogniser
  (`hasSharedShape` / `shared_shape`). It accepts exactly RFC 8259 JSON: no
  trailing comma, the number grammar
  `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`, the escape grammar, and
  whitespace of space, tab, LF and CR only. This applies to values neither
  decoder reads too, because Foundation accepts trailing commas and does not
  check a value it never decodes.
- The bytes must be valid UTF-8 and the top-level value an object. So a
  byte-order mark or UTF-16 text, which Foundation reads and serde does not,
  is not a canonical value. A `\u` escape must not be a lone surrogate.
- Object keys, after unescaping, must be ASCII and appear once per object.
  Swift compares strings by Unicode equivalence and Rust by bytes; with ASCII
  keys the two agree. Template field names are ASCII by the template library's
  rule. An object holding the same key twice is not a canonical value: Swift's
  decoder would keep the first and serde refuses both.
- The value of an integer key (`assertionKind`, `payloadVersion`, `bit` and
  the proof span offsets; `payload_version` in the earlier encoding) must be a
  plain integer literal that fits in Int64. Every writer writes one, and both
  decoders read it exactly. A fraction or exponent form (`1.0`, `9e0`) is
  refused, because Foundation and serde read it differently.
- Every number token, in any position, is at most 1,024 bytes long
  (`maximumNumberBytes` / `MAXIMUM_NUMBER_BYTES`; writers emit about 25), and
  its magnitude is at most 1e308 (`maximumNumberMagnitude` /
  `MAXIMUM_NUMBER_MAGNITUDE`). It must not round to zero from a non-zero
  literal (`1e-400`), and must not be a zero written with an exponent (`0e1`)
  or a minus sign (`-0`). Foundation, Swift's `Double(String)` and serde
  differ on each of these.
- Doubles (the template payload's confidences) are read correctly rounded in
  both ports: Foundation's decoder is, and every Rust workspace member builds
  serde_json with its `float_roundtrip` feature (root `Cargo.toml`), without
  which serde reads some 17-digit shortest representations one unit in the
  last place off. The shared vector
  `LocusKit/Tests/Conformance/json_float_parse_v1.json` pins the bits of each
  literal in both ports, through the JSON parsers and as a confidence. A decoy
  object under the other template key spelling, which neither decoder binds,
  changes nothing.
- The template payload's `confidence` and `finder_confidence`, where present,
  lie in [0, 1]. Bytes carrying one outside that range (`1.0000000000000002`,
  `-0.25`, `1e308`) are not a canonical value: readers skip the row and the
  upgrade counts it unreadable. `encodedPayload` / `encoded_payload` refuse to
  write one. Writers produce only in-range confidences (contract 2.0.0 C16 and
  C17); the bound keeps a tampered or synced row out of the quality rank.
- A vocabulary value outside the Swift enums does not decode, nor does an
  assertion kind raw value outside 0–3 or a malformed proof.
- A proof keeps only its fields; an unknown key in it is dropped.
- Bytes nested deeper than eight levels
  (`maximumPayloadNesting` / `MAXIMUM_PAYLOAD_NESTING`) are not a canonical
  value.
- U+0000 in an identity field (catalog ID and digest, shape ID, predicate ID,
  normalised value) means the bytes are not a canonical value.

Development Rust builds before this format wrote an encoding of their own
(snake_case keys, the assertion kind as a name, absent optionals as `null`).
No released build wrote it, since fact mining had not shipped, so no estate
holds it and nothing converts it (ADR 0203): there is no earlier-encoding
converter, reader error or upgrade step. Status: on develop
`earlierRustPayloadValue(_:)` / `earlier_rust_payload_value`,
`FactQueryError.unconvertedCanonicalPayload` /
`LocusKitError::unconverted_canonical_payload()` and the vector's `legacyRust`
cases still exist; the ADR 0203 conversion removes them.

`FactCanonicalValueStore.values` / `values` read a row as follows:
- A shared-format row whose identity columns match its payload
  (`identityColumnsMatch` / `identity_columns_match`) is returned. The
  identity columns are catalog ID, shape ID, value type, normalised value,
  payload version and temporal precision, which are every column `insert`
  writes besides the id and the payload. They are compared by bytes in both
  ports.
- Every other row is skipped, including a row whose columns disagree with its
  payload and a row in any other encoding.

Rows are matched by the stored `fact_id` text, compared by bytes, as storage
compares every primary key (PERSISTENCEKIT_SPEC I-28): ids are not
canonicalised, so a row filed under another letter case of the same UUID is a
different row and never answers for the fact.

So once the upgrade has run, no row present at that pass makes a read fail.
A peer can still sync in a new earlier-encoding row; the next upgrade converts
it. The error
message is fixed text naming `mootx01 upgrade`; it carries no stored value,
since fact ids can come from a synced peer.

`Estate.queryFacts` / `Estate::query_facts` enumerates stored canonical facts;
it performs no semantic retrieval or model invocation. A query names the
supported catalog (`fact-shapes-development-v1`) and explicit predicate IDs.
Filters for shape, subject, legacy predicate/object/text, assertion kind,
polarity, modality and source state are combined before limiting. Defaults are
current sources, asserted facts, positive polarity, factual/quoted modality and
100 rows. The lower limit is 1–1000; public ARIA applies its existing 500-row cap.
An explicit superseded source filter admits historical source context without
rewriting the claim into past tense or treating it as false.

The source must remain admissible and its content digest must match the fact.
Retired facts and ineligible or missing sources do not enter the result.

A value carrying a source-attribution proof enters only when the proof holds over
the stored source (Swift `KGSourceAttributionProof.validatesFact`, Rust
`valid_saved_attribution`). Since this specification's 3.41.0 (2026-10-05) both ports apply the GLK receiver's
definition, so a fact the receiver accepted from a peer is visible and one it
refuses is not: the quote is found by its exact bytes and exactly once; a header's
colon is found by Unicode scalar; the header label, speaker, subject and attribution compare as UTF-8 bytes; a subject or object
of Unicode White_Space only is refused; grounding tokens are maximal runs of
alphanumeric scalars (Unicode Alphabetic or general category Nd, Nl or No, never
private use), lowercased with the full mapping and the final-sigma rule. LocusKit
cannot depend on FactExtractionKit, so the token definition is a copy in each port,
held to FactExtractionKit's shared fixture `Tests/Conformance/grounding_tokens_v1.json`,
which LocusKit's tests run. A record's `evidenceAvailable` compares the stored quote
with the source excerpt as UTF-8 bytes. The
public GLK/ARIA path resolves admitted source IDs before enumeration and coverage;
ARIA also injects the fact sensitivity ceiling and exportability restriction.
These server restrictions are not caller-granted authority. Explicit empty
source scope returns no facts. A source context lists only later admissible
members of the same lineage that are within the supplied scope, so a denied
successor is not disclosed.

Ordering is by stored source ID, then fact ID. The opaque cursor binds filters,
source scope, fact disclosure restrictions, limit and snapshot revision. A
changed filter or malformed cursor is invalid; a changed snapshot expires the
cursor. Cursor bytes are port-local opaque values, not a cross-port interchange
format. `enumerationComplete` means all eligible canonical rows were paged;
`coverage.complete` independently describes source-processing coverage. Missing
coverage is reported as unknown, never interpreted as a successful empty run.
`evidenceAvailable` checks the quote and both Unicode-scalar/UTF-8 offsets against
the current source content.

The normal `moot_fact_search` and `moot_fact_timeline` consumers expose canonical
values, current source context, evidence, cursor and coverage metadata while
retaining legacy fact fields and exact source/subject restrictions. Existing
manual/unanchored fact behavior is retained on the legacy routes. This additive
query does not convert a manual triple into a canonical extracted value.

Validation covers canonical dates, polarity/modality, history, source changes,
denied successor visibility, filtering and pagination on both ports.


## Accepted derivation binding

Machine fact publication can bind each fact to its result, WorkKey digest, source
revision digest and content kind. The accepted-result pointer, facts, bindings and
source settlement commit in one guarded domain transaction. A callback refusal
or error rolls back its writes. An existing unbound fact ID, or an existing ID
naming a different claim (source, source digest, subject, predicate, object or
evidence quote), refuses the entire publication. An existing ID naming the same
claim is the identity refresh (§ FACT_EXTRACTION, Identity refresh).
Manual and legacy unbound facts retain their existing semantics.

Bound facts are readable only under their selected local result and current source
content/context. Rewriting or deleting a source removes stale bound facts from the
projection. Supersession alone preserves content identity and historical usefulness;
a newly extracted claim does not inherit its source's superseded fact state.
Existing public source-sensitivity checks still run before the result limit.

An accepted complete-empty result hides the formerly selected machine facts while
retaining their rows and human facts. Including retired facts does not bypass the
accepted-result projection. Historical table preservation and public visibility are
different contracts. `fact_derivation_bindings` is added by this clause; historical upgrades go
through GLK's 1.10→1.11 migration capsule.

Whether an estate carries the binding protocol (`FactDerivationBindingStore.hasProtocolSchema(storage:)` /
`FactDerivationBindingStore::has_protocol_schema`, 7.1.0) is decided the same way in both ports, in this order:
1. the per-kit ledger: a `LocusKitFactDerivations` version above 0 answers yes;
2. the backend catalog: `tableExists("fact_derivation_bindings")` / `table_exists` true answers yes. Composite
   hydration installs component tables under its own schema namespace, so a per-kit version of 0 does not mean the
   protocol is absent, and the catalog keeps transferred, unaccepted facts hidden. Only absence reads as false; a
   failed lookup is thrown / returned, never read as "no protocol";
3. the GLK estate format: with no `GLKEstateFormat` in the ledger the answer is no; with one, the `glk_estate_format`
   row `estate-format` answers yes when its `major`.`minor` is 1.11 or later, and a missing or malformed row is an
   error.

An old estate has none of the three. A current-format estate with a missing binding table still fails its read.

### Acceptance source (9.2.0, R-305)

With an acceptance source installed, LocusKit reads no GeniusLocusKit table (R-305); with none installed it reads
two of them directly (transitional, below). The two facts the binding needs from GeniusLocusKit's tables reach LocusKit
through an acceptance source, `FactDerivationAcceptanceSource` (Swift `Sendable` protocol, Rust `Send + Sync` trait), that
GeniusLocusKit installs on the store (`DrawerStore.installFactDerivationAcceptanceSource` /
`install_fact_derivation_acceptance_source`, with `Estate` pass-throughs). The source answers two questions, and its answers
must be exactly these for the results to equal the direct reads:
1. the format branch (`carriesBindingProtocolByEstateFormat` / `carries_binding_protocol_by_estate_format`): yes iff the
   `GLKEstateFormat` ledger is above 0 and the registered format is 1.11 or later; a missing or malformed format row is an
   error;
2. the acceptance pointer for a work-key digest (`acceptancePointer(workKeyDigest:)` / `acceptance_pointer`): the raw
   `derivation_acceptance` row for that `work_key_digest`, as its `result_id` and `source_revision_digest`
   (`FactDerivationAcceptancePointer`), or none when there is no row, with no other check.

With a source installed, the probe keeps branches 1 and 2 and takes branch 3 from the source, and the accepted-derivation
filter keeps every check in its existing order and takes the pointer from the source: a bound fact is visible only when
the pointer names the binding's result and source revision. LocusKit then reads neither `glk_estate_format`, the
`GLKEstateFormat` ledger, nor `derivation_acceptance`. An error from the source is thrown / returned, never read as "no
protocol" or "no pointer". Each read operation (one filter call, one `countStatusKGFacts` / `count_status_kg_facts`) reads
the installed source once and uses that copy throughout, so installing or clearing a source during the operation does not
change its answer. The additive probe `hasProtocolSchema(storage:acceptanceSource:)` /
`has_protocol_schema_with_acceptance_source` takes the source explicitly.

With no source installed, and through the unchanged `hasProtocolSchema(storage:)` / `has_protocol_schema`, LocusKit reads
the GLK tables directly, exactly as above. This is transitional: it is removed after GeniusLocusKit installs a source at
every estate and store it opens (R-305).


## § 1: What this package is

LocusKit is the single-estate memory tier. An estate is one self-contained
spatial-memory store: a body of verbatim content (`Drawer` rows) organised
into wings and rooms, cross-linked by typed `Tunnel`s, annotated with
`KGFact` triples and `DiaryEntry` records, and reachable through a recall
pipeline that filters on three Int64 bitmaps per row. The `Estate` actor is
the only handle a caller holds; it owns a `DrawerStore` (the
PersistenceKit-backed CRUD layer) and a `ContainerFingerprintStore` (the
recall-pruning aggregate), validates the manifest's bitmap-layout version on
open, and exposes the nine ARIA verbs as its method surface.

GeniusLocusKit composes N estates and runs the Brain layer; LocusKit alone
is exactly one estate, with no awareness of federation, grants, or
cross-estate recall (spec invariant I-13 of the architecture spec keeps
cross-estate access in the ARIA access surface, not the substrate).

This package is a **Kit**: it manages state and lifecycle. The `Estate`,
`DrawerStore`, `NodeStore`, `ContainerFingerprintStore`, and `NodeBundleStore` actors own
a live storage connection and mediate every read and write; the noun value
types they move are immutable `Sendable` structs.

## § 2: Scope

This specification defines:

- The nouns and their field contracts, and the immutability of
  `Drawer.content`. Each is a public value type in both ports (Swift
  `struct`, Rust `pub struct`): the content and graph nouns `Drawer`,
  `KGFact`, `DiaryEntry` and `Tunnel`; `Node`, a container in the
  containment tree (estate root, wing, room, chest); `Proposal`, a proposed
  change awaiting confirmation; `Association`, a statistical or
  dreaming-derived pairing of two rows; and `LearnedReference`, an external
  reference brought in by the `learn` verb.
- The three per-row Int64 bitmaps (adjective § 5.5, operational § 5.6,
  provenance) and the rule that all boolean/categorical row state lives
  in them, decoded through computed accessors only.
- The `Estate` lifecycle: `open`/`create`/`close`, manifest validation,
  and the bitmap-layout-version compatibility gate.
- The nine ARIA verbs and which are implemented at this revision.
- The recall pipeline: `RecallFrame`, the `Filter` algebra,
  `HydrationLevel`, `Ordering`, the paged `RecallStream`/`RecallPage`
  contract, and container-fingerprint pruning.
- The append-only audit trail and HLC-keyed historical reconstruction
  (`auditTrail`, `bitmapState` via `AuditLogFold.projectStateAt`).
- The `Manifest`/`ManifestValues` key-value contract and the
  `LocusKitSchema` registration handed to PersistenceKit.
- The drawer store open over a storage the caller already opened (both
  ports). Swift `DrawerStore.init(storage:hlc:frozen:now:)` and Rust
  `SqliteDrawerStore::from_storage(storage: Arc<SqliteStorage>, now, hlc,
  frozen)` take a PersistenceKit storage that the caller admitted and
  activated (Rust `SqliteStorage::admit`, then `activate`, or
  `activate_frozen` for a frozen open). The open never makes the storage: it
  decides no file key, writes no `db.key`, changes no journal mode, creates
  no folder and sets no file mode. The caller passes `frozen`, because
  PersistenceKit exposes no public phase reader.
  - Not frozen: `LocusKitSchema` opens with `open`, and the open writes the v1
    manifest defaults.
  - Frozen: `LocusKitSchema` opens with `openExisting` / `open_existing`, and
    the open writes no manifest default. An estate with no persisted identity
    (manifest `estate_uuid` absent) is refused with
    `LocusKitError.databaseUnavailable("frozen estate has no persisted
    identity")` / `LocusKitError::DatabaseUnavailable` (§ 6). A present but
    unparseable identity stays `corruptStoredValue`.
  - Rust `from_path_with_config` builds its `SqliteStorage` and then opens
    through `from_storage`.
  - Status: Rust `from_storage` is in LocusKit's change, not yet on develop,
    and in that change Swift still throws
    `EstateError.substrateUnavailable` for the frozen absent identity, with
    the same text.
- The side declarations a store open attaches (7.1.0, both ports). A kit
  opens its declaration on a storage instance before its first read or write
  there (settled rule S-205 item 5), and PersistenceKit refuses a row
  operation on a table not declared on that instance. After opening
  `LocusKitSchema` (`open`, or `openExisting` for a frozen open), the
  `DrawerStore` open (Swift `DrawerStore.init(storage:hlc:frozen:now:)`, Rust
  `DrawerStoreCore`'s open, which the SQLite, PostgreSQL and InMemory stores
  share) attaches LocusKit's three side declarations, each checked against
  the per-kit ledger: `LocusKitFactDerivations` (`fact_derivation_bindings`),
  `LocusKitCanonicalFactValues` (`kg_fact_canonical_values`) and
  `GLKRecallRatings` (`recall_ratings`, declared in this kit). GLK applies
  them with `open` at provision and migration; nothing else declares them when
  an estate is reopened on a fresh storage instance.
  - A ledger version equal to the declaration's version attaches it with
    `openExisting(schema:)` / `open_existing`: validation and registration
    only, no DDL and no write.
  - A version of 0 (never applied: a bare LocusKit estate, or a composite
    estate whose own open declares the tables) or any other version (a
    migration's duty) attaches nothing. A read path never creates a table,
    and a `recall_ratings` read never writes.
  - One exception, for `GLKRecallRatings` only: a writable open of a fresh
    store (one that held no table before the open's `openCurrent`; the open
    takes this from `openCurrent`'s result, true only when it created the
    store, and reads neither the ledger nor the catalog again) creates
    `recall_ratings` with `open` and stamps its ledger, as it creates
    LocusKit's own tables. A store that already held tables gets no
    `recall_ratings` from an open, even when its ledger reads 0 (a populated
    GLK format-1.8 estate before its 1.8 → 1.9 capsule): an existing store
    gains the table only through the upgrade (ADR 0203, ADR 0211). A frozen
    open never creates it.
  - An error that `currentSchemaVersion(for:)` / `current_schema_version_for`
    or `openExisting` / `open_existing` returns fails the open with that error
    (Rust: `LocusKitError::Storage` carrying it). Per
    PersistenceKit's contract for `currentSchemaVersion(for:)` /
    `current_schema_version_for`, an absent ledger reads 0 (not applied) and
    any other failure of the version call is an error, never read as 0, so a
    failed ledger read fails the open (Rust's trait default, for a conformer
    with no per-kit ledger, answers with the global version).
- The `Estate` consumer metadata surface (`meta`/`setMeta`): the public,
  durable, lowest-level key-value primitive over the manifest table that upper
  layers persist their own state through (the daemon-state persistence contract). Consumers MUST namespace
  keys to avoid collision with the typed v1 `ManifestKey` set; values survive
  restarts (the manifest table is durable). User-owned preferences are not
  manifest rows: GeniusLocusKit keeps them in its estate preferences table
  (GENIUSLOCUSKIT_SPEC § Estate preferences table, *The estate settings*).
- Manifest rows over a bare storage (`ManifestRows` / `manifest_rows`, 3.75.0):
  a host that works on an estate file without opening it as an `Estate` (the
  `mootx01 upgrade` step that folds an older build's preference rows into the
  GLK table, inside the resident daemon's pause) reads the manifest rows whose
  key a predicate accepts and removes a list of keys in one transaction. A
  storage without LocusKit's schema (`currentSchemaVersion(for: "LocusKit")`
  is 0) has no manifest: it reads empty and removes nothing. The guard reads
  the per-kit ledger (`currentSchemaVersion(for:)` /
  `current_schema_version_for`), not the table. Per PersistenceKit's contract
  for that call, an absent ledger reads 0 (no manifest) and any other failure
  of the version call is an error, never read as 0; that error propagates, and
  an error a manifest row read or write returns propagates too, so no error is
  taken for absence (Rust's trait default, for a conformer with no per-kit
  ledger, answers with the global version). A
  typed `ManifestKey` (estate identity and format) is never removed: the call
  is refused with nothing removed. Values round-trip verbatim; the helper names
  no other key itself. Precondition (7.1.0): the caller has opened LocusKit's
  declaration on the storage before calling, with `open(schema:)` / `open`, or
  with `openExisting(schema: LocusKitSchema.schema)` /
  `open_existing(&schema::schema())` to attach to an estate already at the
  current version. A row read or write on a table not declared on that storage
  instance is refused, so a call on a storage whose ledger holds LocusKit but
  whose instance never opened the declaration fails with that refusal rather
  than reading empty.
- The Swift ⇄ Rust conformance obligation and the documented port gap.
- LocusKit's role as the canonical Drawer content and identity owner when it is
  composed into GeniusLocusKit.

This specification does NOT define:

- API signatures: those live in `LOCUSKIT_INTERFACE.md`.
- Storage mechanics, the SQLite dialect, or the `Storage` protocol:
  see `PERSISTENCEKIT_SPEC.md`.
- Fingerprint / SimHash math: see `SUBSTRATETYPES_SPEC.md` (`Fingerprint256`,
  `SimHash`, `HyperplaneFamily`, `ORReduce`). The Hamming kernels: see
  `SUBSTRATEKERNEL_SPEC.md`.
- The FDC classifier itself: see `FDC_ENCODER_CANONICAL.md`. LocusKit
  stores a lattice anchor per drawer; it does not own the classification.
- Multi-estate coordination, grants, federation, the Brain layer, or
  vector recall: see `GENIUSLOCUSKIT_SPEC.md` and
  `SYNAPSEKIT_SPEC.md`.
- The ARIA grammar the verbs realise: see `ARIALEXICONLIB_SPEC.md`.

## § 3: Position in the kit family

```
SubstrateLib  SubstrateTypes  SubstrateKernel  SubstrateML
EngramLib     LatticeLib      IntellectusLib   PersistenceKit
        \                |                /
         LocusKit            ← one estate: nouns, verbs, recall, audit
            ▲
            │ composed by
            ├── GeniusLocusKit   (N estates, grants, Brain layer)
            ├── NeuronKit, CognitionKit, VaultKit
            └── AriaMcpKit, the apps and tools (estate exposed over MCP,
                the CLI, the app)
```

**Platforms (Swift):** macOS 27 and iOS 27 (`Package.swift`).

**Depends on (Swift, `Package.swift`):** `PersistenceKit` (the `Storage`
protocol and `SchemaDeclaration`), `SubstrateTypes` (`Fingerprint256`,
`SimHash`, `HyperplaneFamily`, `ORReduce`, `FNV` and `CountVector256` for the
drawer fingerprint, container pruning and bundle materialisation; `RowState`),
`SubstrateLib` (`AuditGate.admit`, `RowStateAutomaton` and `MerkleHash`),
`SubstrateKernel` (`BitField`, the bitmap field reads and writes),
`SubstrateML` (`ContentFingerprint`, the content fingerprint behind the chest
placement key, and `AuditLogFold`), `EngramLib` (the chest
placement key, `ChestPlacement` / `MortonKey`), `LatticeLib` (the Q-ID
closure hashed into the drawer fingerprint), `IntellectusLib` (self-report
telemetry, § 10) and `MootProductIdentity`. System frameworks: Foundation,
OSLog, CryptoKit, Security. Metal is not used here.

**Depends on (Rust, `rust/Cargo.toml`):** `persistence-kit`,
`substrate-lib`, `substrate-types`, `substrate-kernel`, `substrate-ml`,
`engram-lib`, `lattice-lib` and `intellectus-lib`, the same in-repo layers
as Swift less `MootProductIdentity`; third-party crates `uuid`,
`ed25519-dalek`, `rand_core`, `base64`, `unicode-normalization`,
`unicode-segmentation`, `serde` and `serde_json`.

**Consumed by (Swift, packages that declare the `LocusKit` product):**
`GeniusLocusKit` (the heaviest consumer: owns estate handles and verb
fan-out), `NeuronKit`, `CognitionKit`, `AriaMcpKit`, `VaultKit`,
`MootFoundationModelsKit`, `MootIntentKit`, the apps `mootx01`,
`aria-mcp-server` and `Mootx01-App`, the tools `estate-surgery` and
`moot-pump`, and the `SidecarDemo` example. The test-support product
`LocusKitEstateFixture` is consumed by the GeniusLocusKit and `mootx01`
test targets.

**Consumed by (Rust, crates that declare `locus-kit`):** `genius-locus-kit`,
`genius-locus-kit-migrations`, `neuron-kit`, `cognition-kit`, `aria-mcp`
(AriaMcpKit), `vault-kit`, and the apps `mootx01` (`mootx01-cli`) and
`moot-mgr`.

## § 4: Invariants

**I-1 (one estate per handle):** an `Estate` is exactly one estate. It
holds no reference to any other estate and performs no cross-estate read or
write. Multi-estate coordination is GeniusLocusKit's concern.

**I-2 (no Bool stored properties on nouns):** every boolean and categorical
attribute of `Drawer`, `KGFact`, `DiaryEntry`, `Tunnel`, and
`RecallTraceItem` is encoded as a bit or bit-field inside an `Int64` bitmap
column (`adjectiveBitmap`, `operationalBitmap`, `provenance`/
`provenanceBitmap`). Bool surfaces only as a computed property backed by a
bitmap bit (e.g. the pinned flag `DrawerFeatureFlags.isPinned`, bit 16; Rust
`DrawerFeatureFlags::IS_PINNED`, read as a Bool through
`Drawer.hasFeatureFlag(_:)` / `Drawer::has_feature_flag`,
`Drawer.isAnomalous` via bit 26 (low-cohesion outlier flag,
LOCUSKIT_INTERFACE.md, Anomalous-flag write primitive),
`Drawer.sealed` via adjective bit 27 (custody trust hint; Known divergence (BUG K-571): no LocusKit writer sets bit 27; a drawer row received from a peer through the inbound seam keeps the bit 27 it carries), `Drawer.dreamingRecalcRequired` via adjective bit 26 (recalc obligation; Known divergence (BUG K-628): expunge is the only LocusKit writer that sets bit 26; a bitmap handed to a capture, or a drawer row received from a peer through the inbound seam, keeps the bit 26 it carries; no code path clears it), `RecallTraceItem.used` via bit 0, `Tunnel.hasInverse` via bit 12).

**I-3 (drawer content immutable at core):** `Drawer.content` is stored
verbatim (no truncation, no normalisation) and is never mutated in place.
A revision is a new drawer sharing the prior `lineageID`; the predecessor's
state flips to `.superseded` through the supersession cascade rather than
being edited. Verbs change a drawer's bitmaps, never its content bytes.

**I-4 (modelID tagging):** every drawer and diary entry carries an
`embeddingModelID` from creation, even before any embedding is generated, so
vectors produced by different embedders can never be compared accidentally.
`capture` rejects an empty `embeddingModelID`.

**I-5 (every drawer carries a lattice anchor):** `Drawer.udcCode` is `TEXT
NOT NULL DEFAULT ''` at storage; `capture` rejects an empty
`latticeAnchor.udcCode`. The no-anchor sentinel is the empty string, not
nil, so the column stays non-null and migrations remain mechanical.

**I-6 (determinism: `now` passed in):** every engine computation is a pure
function of its inputs, for every public verb. Wall-clock time enters only at
the outermost public verb boundary, as an explicit `now:` parameter threaded to
every store method. No `DrawerStore`, `ContainerFingerprintStore`,
`BundleMaterializer`, evaluator, or validator reads the clock internally. The
Swift `ContainerFingerprintStore` rebuild and maintenance methods (`rebuildRoom`,
`rollUpWing`, `rebuildAll`, `orIn`, `andInOperational`) and `BundleMaterializer`'s
`materializeRoom` and `rollUpWing` take a required `now`, with no default. So do
`respondToTunnel`, `expunge`, `expungeReturningUnsealedEvent`, `NodeBundleStore.put`
and the `DrawerStore` methods `addDrawer`, `mutateState`, `mutateAdjective`,
`mutateOperational`, `mutateProvenance`, `reanchorGated` and `expungeGated`. The
capture family meets this rule: it takes the caller's instant as a required `now` (§ B-1, the capture
clock). So do the Swift verbs recall, withdraw, mutate, reanchor and
captureDatasetHandle, and the Swift store writes `setSpanIndexed`,
`markFactExtractionRejected`, `markFactExtractionSettled`, `insertRecallTraces`,
`setSSCFacts` and both `setFactsExtracted` forms (DrawerStore and the Estate
pass-throughs), with no default; every Swift source-transaction write passes the caller's
instant to the observer. The Rust `reanchor_at`, `mutate_at`, `reanchor_anchor_at` and
`patch_dataset_handle_signatures_at` take `now: i64`; the clockless Rust `mutate`, `reanchor`,
`reanchor_anchor` and `patch_dataset_handle_signatures` do not exist, and neither do clockless
Rust forms of the Estate `set_span_indexed_at`, `mark_fact_extraction_rejected_at`,
`mark_fact_extraction_settled_at` and `insert_recall_traces_at` or of the DrawerStore
`set_span_indexed_at` and `set_facts_extracted_at`, each of which takes `now: i64`. The R-139 telemetry exemption covers telemetry timestamps read by the query
metrics, elapsed-time measurements and log lines, which are not stored
results: the `ts` of a read metric and the latency duration reads in § 10 are
such reads, and none of them reaches a return value.

**I-7 (dates stored as TEXT ISO8601):** every date column
(`filedAt`, `eventTime`, `recalledAt`, `changed_at`, `created_at`,
`last_modified`, tombstone timestamps) is stored as a TEXT ISO8601 string,
never REAL. Rationale: human readability, string sortability, timezone
correctness.
- **Declared timestamp columns.** These go through PersistenceKit's
  `.timestamp` value.
- **Text dates.** These are the manifest's `created_at` / `last_modified`, a
  date column read back as `.text`, and the recall-trace `recalledAt` (Rust
  writes it as text). They are written and read with PersistenceKit's public
  codec, the one codec of PERSISTENCEKIT_SPEC I-3: Swift `ISO8601`, Rust
  `persistence_kit::timestamp::{format_iso8601, parse_iso8601}`.
  - `YYYY-MM-DDTHH:MM:SS.fffZ`, proleptic Gregorian for every year 0001-9999,
    clamped to 9999-12-31T23:59:59.999Z;
  - the reader also accepts the whole-second shape;
  - **`recalledAt` is always the millisecond form**, in both ports, and so is
    every bound compared against it (`since`, `now`, the prune `cutoff`). On
    SQLite the window reads compare the column as TEXT (PostgreSQL holds a
    native TIMESTAMPTZ and compares instants), and `...:00.500Z` sorts before
    `...:00Z`, so one whole-second value would put a row at a window's edge
    second on the wrong side of it. Swift's `recalledAt` and bounds are
    `Date`s written through `.timestamp`. Rust's are strings, so the `Estate`
    verbs `insert_recall_traces`, `recent_recall_traces`,
    `prune_recall_traces` and `mark_recall_traces_used` parse each one with
    `parse_iso8601` and pass it on in the `format_iso8601` form (an instant
    outside 0001-9999, such as the open floor `0000-01-01T00:00:00Z`, is
    clamped quietly); text that is not RFC 3339 is `InvalidContent`. For an
    upper bound that normalisation floors to the second's start, so the
    producers that hold the instant write full-precision milliseconds
    themselves: the GLK recall trace write and its tournament window,
    NeuronKit's governor windows (`recall_window_bound`), AriaMcpKit's
    dreaming windows (`epoch_secs_to_iso8601`) and reward mark
    (`note_usage`). The GLK consolidation sweep's clock is whole seconds by
    its API, so its bound is that second's start. Whole-second rows an
    earlier Rust build wrote are rewritten by `mootx01 upgrade`
    (GENIUSLOCUSKIT_SPEC, recall time convergence). Gates: Rust
    `recall_trace_at_the_edge_second_falls_inside_the_window`,
    `recall_trace_times_are_stored_in_the_millisecond_form`; Swift
    `RecallTraceWindowEdgeTests`.
  - LocusKit Rust has no date parser or calendar code of its own. Swift
    LocusKit has no parser of its own. Its one formatter is the tunnel
    ledger's whole-second `TunnelReviewLedger.isoTimestamp`, below.
  - Gate: Rust `timestamp_text_edges_fixture_through_manifest_and_recall_dates`
    runs the shared fixture `timestamp_text_edges.tsv` through the manifest
    write and read and the recall-date render. The Swift gate is
    `ManifestTimestampTextTests`.
- **Tunnel review ledger.** The ledger's times are whole-second UTC
  (`yyyy-MM-ddTHH:mm:ssZ`), floored to the second.
  - Rust callers write them through the public codec's
    `format_iso8601_whole_seconds`. The codec clamps the instant to 0001..9999,
    and the ledger has no formatter of its own.
  - Swift writes the same bytes through `TunnelReviewLedger.isoTimestamp`, its own
    civil-from-days formatter clamped to the same 0001..9999 range (a NaN date writes
    the epoch). `isoClampsLikeTheRustCodec` and the Rust codec test pin the clamp.
  - The ledger golden fixture pins both ports to the same bytes.
- **Corrupt text.** A non-empty text date that does not parse is
  `corruptStoredValue` (required dates), or no date (optional dates).

**I-8 (audit trail is append-only):** the `bitmap_audit` table accepts only
INSERTs; BEFORE-triggers reject UPDATE and DELETE
(`trg_bitmap_audit_no_update` / `trg_bitmap_audit_no_delete`). Every state
mutation writes its audit row inside the same transaction as the mutation:
there is no observable window in which a bitmap change exists without its
audit entry.

The audited tunnel writes (7.5.0) meet this rule through the `AuditLog` seam
(B-9): `addTunnelAudited` / `add_tunnel_audited` and `unretireTunnelAudited` /
`unretire_tunnel_audited` append their event inside the mutation's own
serializable transaction (§ 5, Audited tunnel insert and unretire). The raw
tunnel insert and unretire, tunnel review and the conflict-proposal filers do not
go through that seam in 7.5.0. Their writes append no audit event. That is an
open gap against I-8, not an exception to it.

**I-9 (bitmap-layout-version gate):** `Estate.open` refuses storage whose
manifest `bitmap_layout_version` differs from
`Estate.expectedBitmapLayoutVersion`, throwing
`EstateError.manifestMismatch`. Bitmap bit positions are part of the on-disk
contract; a mismatch requires an explicit migration before the kit reads the
data.

**I-10 (storage is injected):** `Estate.open`/`create` take an `any Storage`,
never a file path. The kit depends only on the PersistenceKit protocol and
never constructs a concrete backend; the caller owns the connection's
lifecycle.

**I-11 (cross-port parity):** the Swift and Rust version are conformance-gated against shared behaviour. Where the ports differ in shape (async vs sync, SQLite vs in-memory store), the *value-level results* of capture, recall filtering, bitmap encode/decode, and audit-log reconstruction must agree. Neither version leads. See § 8 for the documented surface gap.

**I-12 (`ext` forward-compat slot, the forward-compatible ext-slot contract):** every persistent entity table
carries exactly one nullable `.json` column named `ext`, reserving migration-free
space for future per-row typed metadata (federation, encryption, custody). In 1.0
`ext` is inert: written NULL / omitted on insert and never read; it carries no
behavior. The slot was provisioned across all persistent entity tables during the
1.0.0 free-migration window (`keys` gained it at LocusKit schema v2). `ext` is
excluded from regenerable/cache/bookkeeping tables (manifest, container_fingerprints,
node_bundles). See the forward-compatible ext-slot contract for the full inclusion/exclusion list.

**I-13 (canonical GLK content owner):** when an Estate is composed into GLK,
LocusKit's `Drawer` row is the one canonical stored representation of that
content and `Drawer.id` is its canonical identity. CorpusKit may index the
Drawer only through a GLK-owned adapter over LocusKit reads and change events;
it may not persist a second verbatim document, passage, or chunk copy. This
composition rule adds no CorpusKit dependency to LocusKit and does not change
LocusKit's ability to operate standalone.

## § 5: Behavioral contracts

**B-1 (capture validation, then write):** `capture` validates that
`content`, `room`, `latticeAnchor.udcCode`, `addedBy`, and
`embeddingModelID` are non-empty (throwing `LocusKitError.invalidContent`
naming the violated rule) before any storage call, assembles the operational,
adjective, and provenance bitmaps from the frame's named slots, writes the
drawer, and OR-folds its bitmaps into the per-container fingerprint aggregate.
The provenance bitmap (cookbook §2.5) carries `sourceType` (bits 0–5),
`provenanceChannel` (bits 6–11), `confirmation` (bits 18–23), `confidence`
(bits 24–29), and `provenanceSensitivity` (bits 30–35) from the frame. All five
default to raw 0, so a frame that leaves them unset produces a zero-provenance
drawer byte-for-byte identical to one captured before any provenance slot
existed; a daemon capturing already-confirmed content with a known confidence
band records `confirmation` / `confidence` at birth rather than via a later
`confirm` mutation or enrichment pass. The capture-time write windows match the
drawer's `confirmation` / `confidence` read accessors exactly (round-trip +
default-byte-identity conformance-gated in both ports).

**Capture clock (S-282).** The capture family takes the caller's instant as a
required `now`, with no default value and no overload keeping an older
signature: Swift `capture(_:now:)` (a `CaptureFrame`), `captureBatch(_:now:)`
and `capture(_:now:)` (a `TunnelCaptureFrame`), each with a `Date`; Rust
`capture`, `capture_batch` and `capture_tunnel`, each with `now: i64` in epoch
milliseconds. The two ports stamp identical instants from the supplied value.
Telemetry timestamps are epoch seconds in both ports (§ 10).

- *Single capture.* `now` is the drawer's `filedAt`, the default `eventTime`
  when the frame has none (an explicit `eventTime` is kept), the `subjectAt`
  when the frame carries a `subject`, and the `createdAt` of any wing or room
  node the call creates on demand. It is also the audit HLC tick seed, the
  stamp of the container coverage fold that runs after commit, and the `ts` of
  the capture metrics, the capture event and the source-mutation observer's
  `observe` and `finish`.
- *Batch.* `captureBatch` takes one `now` for the whole batch. The on-demand
  wing and room nodes, the coverage fold, the capture events and
  the observer session take that `now` for every row, even when a frame sets
  `captureDate`. A frame's `captureDate` (B-1a) sets its row's `filedAt`,
  the `eventTime` fallback, its `subjectAt`, the audit seed and the gate-count
  timestamps for that capture; absent `captureDate`, these use the batch
  `now`. An explicit `eventTime` is always kept. A batch emits no drawer
  capture latency or count metric.
- *Tunnel capture.* `capture(_:now:)` with a `TunnelCaptureFrame` stamps the
  tunnel's `filedAt` with `now` and reports its metric and event at `now`. It
  writes no genesis audit event.
- *Placement.* Chest placement (§ 12) reads the room's existing chests and
  creates none, so it takes no timestamp.
- *Latency.* On the `captureDrawer` path, capture latency
  (`locuskit.drawer.capture_latency_ms`) uses Swift monotonic uptime; Rust
  uses `Instant`. Swift `consolidateTransactionally` and
  `foldInTransactionally` still difference wall-clock `Date` reads for this
  metric. These readings measure duration only and do not stamp stored rows.
- *Audit qualification.* The audit tick is seeded from the instant above, but
  the HLC's physical time never moves backward: when the estate's HLC has
  already advanced past `now`, the tick takes the later physical time. An
  audit row's physical time therefore does not always equal the historical
  `now`, and no caller may rely on that equality. A far-future instant (2100)
  is claimed on InMemory only: the SQLite packed HLC has a 40-bit physical
  field, an existing limit this change does not widen.

**B-1a (batch capture: one transaction):** `captureBatch` / `capture_batch`
applies the same frame-validation rules as `capture` to every frame before any
write, then writes every drawer in ONE `storage.transaction(isolation:
.serializable)`, in input order (Swift `DrawerStore.insertPreparedCaptureBatch`,
Rust `DrawerStore::insert_capture_batch_with_metadata`). The store decides inside
that transaction, per drawer, which predecessor it supersedes. Implicit selection
reads the transaction's own rows and selects one live predecessor (state < 3),
newest `filedAt` first, then highest `id` (`filedAt` DESC, `id` DESC), the same
on every backend and in both ports. A row in the store or an earlier drawer of
the same batch with that `lineageID` counts (two frames of one new lineage give
one active head, the second superseding the first). A named predecessor
(`priorID` / `prior_id`, 3.92.0) overrides implicit selection for its frame; its
lookup and B-2 lineage-sibling checks also read the transaction's rows. At the
store level (Swift internal `insertPreparedCaptureBatch`, Rust
`insert_capture_batch_with_metadata`)
each prepared drawer's id is fixed before the transaction, so a name may be an
earlier drawer of the same batch. `captureBatch` / `capture_batch` mint drawer
ids inside the call, so a frame cannot name a drawer of its own batch through
the Estate verb. A drawer with no predecessor
is captured through the write gate. A superseding drawer runs the supersession
cascade of B-2 inside the same transaction, with no nested transaction and no
compensating write, exactly as B-2 does for one drawer: exactly one `supersedes`
tunnel from the new drawer to each row it flips to Superseded, and no other
`supersedes` tunnel from that drawer (R-209 item 1, the record GeniusLocusKit
relies on). Every capture in a batch seeds its HLC tick from the drawer's
`filedAt` (the frame's `captureDate` / `capture_date` when set, else the batch's
`now`). A single fresh capture seeds from the call's `now`; a single cascade
seeds its capture and every flip from the successor's `filedAt`. Ticks
are drawn in input order (capture, then flips, per drawer), so audit and HLC
order equal input order. They equal one-at-a-time `capture` calls in that order
only when every drawer's `filedAt` is the `now` of those calls: single `capture`
files at its `now` and does not read `captureDate`, so a frame with a historical
`captureDate` is seeded differently, and a direct store capture whose `now`
differs from the drawer's `filedAt` can differ as well.
One failing source write (a gate refusal, including a refused predecessor of
either kind, or a source-store error) rolls the whole batch back on every
backend (InMemory, SQLite, PostgreSQL): no drawer, flip, tunnel or audit
event of the batch persists, and no source-mutation session finishes. Wing and
room nodes that the batch created on demand are created before the transaction
and stay after a rollback. Coverage is OR-folded for every drawer after the
source commit. A coverage failure can propagate after those source writes have
committed; it does not roll them back. The Merkle rollup is deferred to
`rollupAllMerkleRoots` / `rollup_all_merkle_roots` (`moot_reindex`). The batch
writes emit no per-drawer capture-latency telemetry (single `capture` does).
Swift counts a gate admit (`gate.admit_count`) for every batch drawer inside the
transaction, so a rolled-back batch's admits are counted; Rust emits no gate
telemetry on this path. On PostgreSQL the batch is one SERIALIZABLE transaction
with no retry, so a serialization abort fails the whole batch. On SQLite the
batch holds the write lock for its whole length. Another transaction on the
estate waits for it (Swift waits at most 60 s, then fails with
`transactionConflict`). A plain write from another task or thread (a
concurrent capture's coverage fold or node creation, a tunnel, a recall trace,
a diary or meta write) waits for the batch to commit or roll back and then
runs on its own, with no time bound. It never joins the batch, so a
rolled-back batch cannot take another caller's coverage bits or tunnels with
it (PersistenceKit SPEC B-2a, both backends). Gate:
`CaptureBatchForeignWriteTests` / `capture_batch_foreign_write_tests.rs`.
Callers must invoke `moot_reindex` / `moot_dream` to rebuild BM25/vector lanes;
batch import intentionally skips the encode queue.

**B-2 (supersession cascade, one transaction):** a capture with a predecessor
files the successor through the gate, writes its genesis audit, and flips the
predecessor to `.superseded` through the gate with a sealed audit event. A named
capture also supersedes the active or contested lineage siblings under the
named-predecessor rule below. The successor, its genesis audit, every
`supersedes` tunnel and every flip with its sealed audit are ONE source
transaction in both ports (Swift `addDrawerWithCascade`, Rust
`add_drawer_with_cascade`). The cascade is all-or-nothing: a refusal or failure
at any step, including any flip, rolls the whole source transaction back, so
none of those effects persists. It runs no compensating delete, and it writes
no withdraw event.

**Supersede record (R-209 item 1).** A capture, single or batch, writes exactly
one `supersedes` tunnel from the new drawer to each row it flips to Superseded,
in the flip's transaction, and no other `supersedes` tunnel from that drawer.
Each tunnel has id `supersedes:<new>:<prior>`. This is a contract GeniusLocusKit
relies on: the new drawer's outgoing active `supersedes` tunnels are exactly the
rows that capture flipped, read with `Estate.activeTunnels(kinds:touching:direction:)`
/ `Estate::active_tunnels_touching`, direction outgoing. No receipt type is
needed.

This is a source-only transaction boundary. On-demand wing/room creation may
precede it. Consolidation and fold-in are each one serializable source
transaction in both ports: the capture, the `_consolidated_from` tunnels and
bit 21 on each constituent, and for fold-in the supersede flips of the prior
and its active or contested lineage siblings, with the vault-class floor
(bit 30) read and enforced inside that transaction. Container coverage
(`containerFP.orIn`) and capture telemetry follow the commit in both
ports. For capture, consolidation and fold-in, telemetry reports a committed
capture whatever the coverage outcome. A post-commit coverage failure can be
returned to the caller without rolling back the committed successor, tunnel,
predecessor flip or audits. The same boundary applies to the whole source
transaction of a batch (B-1a).

The predecessor is selected one of two ways:

- **Implicit.** Select one live row of the same lineage, state < 3
  (`g_state_cluster` below 3: active, pending or contested), excluding the
  successor's own row. Selection is a total order, the same on every backend
  and in both ports: newest `filedAt` first, then highest `id` (`filedAt` DESC,
  `id` DESC), one row. The revive guard's living-successor read uses the same
  order, one row. Active and contested predecessors are superseded. A pending
  predecessor is refused by the flip's gate. The capture raises
  `disciplineViolation` (`from` the predecessor's raw state, `to` superseded (16),
  `reason` the gate's English text, for display; R-231 item 1), and nothing is
  written. Accepted rows are skipped by this rule. With no live predecessor,
  the capture is a plain gated capture.
- **Named (`CaptureFrame.priorID`, Rust `prior_id`, 3.92.0; R-204).** A non-nil
  name identifies one predecessor and overrides implicit selection. The state
  gate admits active, contested and accepted; every other state is refused
  with `disciplineViolation` (R-231 item 1), and nothing is written. An absent
  predecessor refuses with `DrawerNotFound`. In the same transaction as the
  named flip, every other active or contested row in the named predecessor's
  lineage is superseded, each with its own `supersedes` tunnel from the new
  capture, id `supersedes:<new>:<prior>`. The new capture is then the lineage's
  only active or contested row. Another accepted row stays: only the named
  accepted predecessor is superseded. Each sibling flip records verb
  `supersede` and uses the same reason, actor and tick seeding as the named
  prior's flip: reason `supersession cascade, lineageID <uuid>`, where the
  `<uuid>` is the lineage id in uppercase hyphenated form in both ports (Swift
  `uuidString`, Rust `uuid_text`). Rust supersession cascade reasons written
  before 6.3.4, and reasons either port wrote under 6.3.2, carry the lowercase
  spelling; Swift cascade reasons written before 6.3.2 carry uppercase. No
  migration is run (reasons are free text), and readers match by prefix. Actor the
  successor's `addedBy` / `added_by`, ticks seeded from its `filedAt` /
  `filed_at` (fold-in's own reason, actor and clock are stated below).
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
  Lineage: when the frame's `lineageID` is nil, the successor takes the
  predecessor's lineage; when it is set and differs from the predecessor's,
  the capture refuses with `InvalidContent` and exactly
  "capture lineage must match the named predecessor's lineage" in both ports,
  and writes nothing; a matching explicit lineage succeeds. Fold-in's prior
  is a named predecessor too (R-210), so the same sibling and pending-row rules
  apply. A named capture and fold-in are the capture paths that supersede an
  accepted drawer.

**Consolidation (5.2.0, R-258 item 2).** `consolidateTransactionally` /
`consolidate_transactionally` never supersedes: inside the source transaction,
before constituent reads and before any write, it refuses a vague drawer whose
lineage already holds a living drawer (declared state raws 0-3: active, pending,
contested or accepted; `DeclaredStateRaws.currentlyBelieved` /
`declared_state_raws::CURRENTLY_BELIEVED`) with `InvalidContent` and exactly
"consolidation into a lineage that already holds a living drawer; fold-in is the only supersession of a vague item".
Nothing is written: no vague drawer, no tunnel, no bit-21 mark, no flip and no
audit row. A lineage holding only historical rows (Superseded, Decayed,
Withdrawn, Expired or Rejected) still captures with no predecessor. Fold-in is
the only supersession of a vague item.

When neither a predecessor is named nor a live one exists and `lineageID` is nil,
a fresh UUID is stamped so each drawer is its own lineage (architecture spec
§ 5.10). In a capture batch, every superseding drawer's writes share the batch's
one transaction (B-1a), so a refusal rolls back the earlier drawers too.

**Fold-in (3.93.0; 6.1.0 lineage siblings).** `foldInTransactionally` /
`fold_in_transactionally` is one source transaction in both ports: the new
vague item v2 with its genesis audit, the prior's flip and every active or
contested sibling's flip to `.superseded` with sealed audits, exactly one
`supersedes` tunnel from v2 to each row flipped and no other `supersedes` tunnel
from v2, one `_consolidated_from` tunnel per member of the enlarged constituent
set, and bit 21 (`representedByVague`) on each constituent. A refusal or failure
at any step within that source transaction, any flip included, rolls the whole
transaction back; there is no compensating write. Fold-in's prior is a named
predecessor (R-210 items 1 and 2), so in both ports an active, contested or
accepted prior is superseded along with every other active or contested row
in its lineage, each with its own tunnel from v2. Another accepted row stays;
v2 is the lineage's only active or contested row. A pending lineage sibling
(v2 and the named prior excluded) refuses the fold-in before any write, with
the named-capture `DisciplineViolation`, from pending (1) to superseded (16),
and the exact pending-memory reason above; the first pending sibling by
`filedAt` DESC, `id` DESC is named if several exist. A pending prior is instead
refused by the state gate with `disciplineViolation` and the gate's text
(R-231 item 1); the whole transaction rolls back and nothing is written.
A prior in any other state is likewise refused with
`disciplineViolation` (`to` superseded (16); R-231 item 1), and nothing is
written. Per R-222 item 2, every supersede a fold-in writes, the prior's flip
and each sibling flip, records verb `supersede`, reason
`fold-in reconsolidation, vague lineage <id>` (the fold-in's lineage in the
uppercase hyphenated spelling: Swift `uuidString`, Rust `uuid_text`; readers
match by prefix). Fold-in reasons written under 6.3.2 carry lowercase; those
stored before 6.3.2 carry uppercase in both ports. No migration is run, since
reasons are free text. Actor the call's `addedBy` / `added_by`. Each sibling
flip uses the same reason and actor as the prior's flip and takes its tick
from the call's `now`, as the prior's flip does. Every audit row the fold-in
writes, v2's genesis included, takes its tick from that `now`. Per R-258 item 3,
every `supersedes` tunnel carries the call's `addedBy` / `added_by` and `now` in
both ports; each id is `supersedes:<v2>:<prior>`, with `<prior>` the row it
flips. GeniusLocusKit reads all targets through v2's outgoing active
`supersedes` tunnels, as for a capture (R-210 item 3). Ordinary captures keep
the cascade reason, and their `supersedes` tunnels keep the new drawer's actor
and `filed_at` (R-222 item 3).
Gates:
`FoldInParityTests` / `fold_in_parity_tests.rs` run InMemory and SQLite twins:
`fold_in_active_prior_supersedes_atomically`,
`fold_in_contested_prior_supersedes_atomically`,
`fold_in_accepted_prior_supersedes_atomically`,
`fold_in_refused_flip_rolls_back` (pending), `fold_in_superseded_prior_refused`,
and `fold_in_failed_consolidated_from_write_rolls_back`.

**Unset lineage on decode (3.66.0).** A stored `drawers.lineageID` that is the
empty text (the unset sentinel) decodes to the drawer's own row key
(Swift `RowKeyDerivation.deterministicRowKey(from: id)`, Rust
`deterministic_row_key(id)`: the id itself when it is UUID text (B-7c), else a
SHA-256-derived UUID), in both ports (`drawerFromRow` / `drawer_from_row`). Unset
rows still never share a lineage, and every read of a row decodes the same one,
so its recomputed `content_fingerprint`, which hashes the lineage, is the same
on every run. The inventory snapshot decode (Swift
`LocusInventorySnapshotInterpreter`, Rust `inventory_snapshot_decode`) applies
the same rule (3.66.1; Rust refused an empty lineage there, and Swift drew a
random UUID). Before 3.66.0 the decode drew a random UUID per read. A row with an
empty id and an empty lineage is `corruptStoredValue` on `id`. A fingerprint
stored from a random lineage is rewritten once by the upgrade's fingerprint
refresh (3.68.0; § FACT_SOURCE_REGRADE, Upgrade).

**B-3 (recall is non-throwing; the stream is the failure boundary):**
`recall` returns a `RecallStream` and never throws. An internal-read fault does
NOT silently collapse to a genuine-looking empty result. Instead, when an
internal read fails, the bounded corpus scan (`liveRows`), the fingerprint-
pruning room-fingerprint enumeration, a surviving room's drawer read, or the
bitmap evaluator, `recall` records a NAMED stage on `RecallStream.degradedStages`
(`degraded_stages` in Rust) and emits an empty (or short) page sequence. A
GENUINE-EMPTY estate (every read succeeded, no rows matched) emits an empty
single-page sequence with `isLast == true` and an EMPTY `degradedStages`. The
two are therefore DISTINGUISHABLE at the stream: a non-empty `degradedStages`
means a FAILED read (or a lost reward-path trace, below), an empty one means a
clean result. Read/eval stage vocabulary (stable, cross-port):
`locus.liveRows.readFailed`, `locus.roomFingerprints.readFailed`,
`locus.roomDrawerRead.readFailed`, `locus.bitmapEval.failed`, these four
accompany an EMPTY result (the failed read produced no candidates). One further
stage, `recall.trace_write_failed`, covers the opt-in reward-path TRACE WRITE
(B-10): unlike the read/eval stages it fires AFTER reads and evaluation succeed,
so the result is POPULATED and returned normally and the stage records only that
the trace write was lost. The GLK `RecallDirector` merges all of these into
`GLKRecallResult.degradedStages`. Callers needing the rows behind a fault still
go through the store directly; callers needing only to tell failed-from-empty
read `degradedStages`.

**B-4 (filter chain is conjunction):** a `RecallFrame.filterChain` is `[Filter]`
interpreted as implicit AND (equivalent to `Filter.all(chain)`). When the
chain carries no state filter the evaluator prepends `currentlyBelieve`; no
trust filter prepends `trustworthy`; no sensitivity filter prepends
`.sensitivityAtMost(.elevated)`. No confirmation filter is inserted by
default; callers request `.userConfirmed`, `.unconfirmed`, or other
provenance filters explicitly. "No filter" therefore defaults to
currently-believed, action-trustworthy content across any confirmation state
within the Normal tier.

**B-4.1 (recall defaults: tier-aligned sensitivity ceiling):** the default
insertions described in B-4 are the no-claims posture for a caller
that has not asserted access entitlements. The sensitivity default
`.sensitivityAtMost(.elevated)` is the Normal-tier ceiling per the data-movement contract
Decision 2 and the normative tier mapping: Normal tier encompasses
`.normal` and `.elevated`; `.restricted` (Private tier) and `.secret` (Secret
tier) are excluded from default recall. `restricted` and `secret`
drawers are reachable only when the caller explicitly constrains the
sensitivity axis, e.g. `.sensitivity(.secret)` or
`.sensitivityAtMost(.secret)`.

An explicit sensitivity constraint on the filter chain suppresses the default
rather than AND-ing against it. A chain that carries `.sensitivityAtMost(.secret)`
receives no additional sensitivity default; the caller's ceiling is the sole
gate. This is the classifier-suppressed pattern: when the caller constrains an
axis, the evaluator trusts that constraint and does not impose an additional
floor.

Claim-driven default adjustment (future aria-mcp): access claims supplied by an
authenticated aria-mcp caller can LOWER the default ceiling, for example, a
grant set that does not include elevated content would cause the evaluator to
insert `.sensitivityAtMost(.normal)` instead. The default is the conservative
no-claims posture. The plumbing for claim-driven default adjustment is reserved
and is not present at this revision.

**B-4.2 (sensitivity-withheld evaluation result):**
`BitmapEvaluator.evaluateResult` / `BitmapEvaluator::evaluate_result` returns
the normally admitted rows with `withheldBySensitivity` /
`withheld_by_sensitivity`. When the evaluator injected its default sensitivity
ceiling, it evaluates the same already-loaded candidate set a second time with
that ceiling omitted while retaining every other caller predicate and default;
the count is the difference between those admissions. Therefore it counts only
rows excluded by the default ceiling that every other predicate admits. An
explicit sensitivity filter suppresses the default and reports zero. The
additional evaluation never returns the above-ceiling rows across the LocusKit
boundary.

**B-5 (paged stream contract):** the first page is produced when iteration
begins; later pages lazily on each `next()`. Page size is
`RecallFrame.limit` or the default 50, clamped to at least 1. `pageIndex` is
zero-based; exactly the final page has `isLast == true`. An empty corpus
yields a single final page with `rows.isEmpty` and `isLast == true`.

**B-6 (hydration applied at emission):** `HydrationLevel.bitmapOnly` strips
`content` to `""` while preserving every other field (notably all three
bitmaps); `.structured` and `.full` return the row unchanged at this
revision (`.full` diverges only when the blob tier ships). The order the rows
are emitted in is computed from the body at every level (§ Corpus scan order),
and emission does not change it: `.bitmapOnly` strips the body at emission,
`.structured` returns what its load carried, and `.full` returns the row.

**B-7 (container pruning is sound):** when the chain carries a prunable
filter, recall walks per-container OR fingerprints (a wing-level test can
drop a whole wing in one comparison, a room-level test a room) before
fetching rows. The aggregate covers every active container (backfilled on
open, OR-in per capture) and over-approximates each container's bits, so a
survivor is never wrongly dropped; an absent fingerprint is treated as
surviving, never empty.

**B-7b (fingerprint updates are atomic):** each OR-in (`orIn` / `or_in`)
and AND-in (`andInOperational` / `and_in_operational`) of one container row
(room or wing roll-up) is ONE storage transaction, in both ports, on every
backend, never a read and a later separate write. Concurrent writers are
real: tasks reentering the Swift actor between its awaits, a `DrawerStore`
wrapper's store over the same storage, a second process on the same SQLite
file or PostgreSQL schema. A lost OR leaves a bit unset that a drawer carries
(a container wrongly pruned, the unsafe direction for B-7); a lost AND leaves
a bit set that a drawer lacks (a room wrongly skipped by an AND-check).
- The transaction (READ COMMITTED) first updates the row's own `updatedAt`.
  On PostgreSQL that takes the row lock, so a second writer waits until the
  first commits, then reads the committed row. SQLite's transaction is
  `BEGIN IMMEDIATE` and holds the write lock from the start.
- A container with no row gets one by INSERT, never upsert. Two first writers
  on PostgreSQL both find no row; the second's insert fails with the
  duplicate-key error rather than overwriting the first's, its transaction
  rolls back, and the update runs again and finds the row (at most three
  attempts; only that error retries). An AND-in on a container with no row
  writes nothing.
- Every read and write goes through the transaction's own row store
  (PERSISTENCEKIT SPEC B-2a).
- Preconditions: an update is never called inside an open storage
  transaction (every caller runs after its own commit), and each transaction
  locks exactly one fingerprint row, the room row and the wing roll-up each in
  its own transaction, so two writers never hold one row while waiting for
  the other (no deadlock). Inside an open transaction the ports would differ:
  Swift SQLite waits 60 s and refuses, Rust SQLite nests a savepoint, and
  PostgreSQL opens a second connection that deadlocks on a row the outer
  transaction holds.
- **BUG (K-784).** Not covered, an open defect: the rebuilds (`rebuildRoom`, `rollUpWing`,
  `rebuildAll` and their Rust twins, run by every estate open, frozen included (a frozen open rebuilds into its private
  in-memory aggregate), in both ports; each rebuild stamps a row's `updatedAt` with the
  manifest's `last_modified` (Rust: estate/from_manifest.rs), not the wall clock)
  scan the active drawers and then replace whole rows, outside this rule. A
  capture that commits and ORs its bits in between is overwritten by the
  rebuild's older scan, so its container can be wrongly pruned until the
  next open; an AND-in overwritten the same way leaves a room wrongly
  skipped. Both are the unsafe directions of B-7. It arises only with a
  second writer during an open (a daemon and another process on one estate).
- Gated by concurrent-writer tests in both ports: one store and two SQLite
  connections (Swift `ContainerFingerprintStoreTests`, Rust
  `container_fingerprint_store` tests), and two PostgreSQL storages on one
  estate, live (Swift `ContainerFingerprintStorePostgreSQLTests` on
  `POSTGRES_TEST_URL`, Rust `tests/postgres_live_tests.rs` on
  `PERSISTENCEKIT_PG_URL`).

**B-7a (per-drawer fingerprint lattice block: qidClosureHash live):** the
per-drawer structural fingerprint (`EstateFingerprintFamilies.fingerprint`)
populates the lattice block's taxonomic-closure facet, `qidClosureHash`, from
the drawer's `wikidataQID`: the `FNV.hash16` of the sorted-numeric,
`"|"`-joined transitive P31/P279 ancestor closure
(`LatticeLib.QIDClosure.ancestors(of:)`, a pinned offline Wikidata snapshot;
the runtime never re-queries). A drawer with no QID or whose QID has no
ancestors takes the deterministic null `0`: identical to the pre-1.4.0 value, so
fingerprints change only for drawers whose QID carries ancestors. The facet is
no longer null-by-deferral. Both ports compute the closure and hash identically
(same edges, BFS, numeric sort, `"|"`-join, `FNV.hash16`); cross-port
conformance holds.

**B-7c (fingerprint id text, 3.68.0):** the drawer
fingerprint hashes two UUIDs as text, and both ports hash the uppercase,
hyphenated form, Swift's `UUID.uuidString` (Rust
`drawer_fingerprint::uuid_text`): the estate UUID that seeds the four families
(`FNV.hash64("GLfp-base:" + text)`) and the block-3 estate byte
(`FNV.hash64(text)`), and the drawer's lineage in block 2
(`FNV.hash16(text)`). `EstateFingerprintFamilies(estateUUID:)` /
`EstateFingerprintFamilies::new` hash the text they are given verbatim; every
caller that holds a typed UUID passes that form, in both ports. Rust's
`Uuid::to_string()` is lowercase and never feeds a fingerprint. The same holds
for the mind-overlap shared key, which seeds both the families and the DP
noise. Stored id spelling is unaffected: this is the hash input only. The shared
vector `Tests/Conformance/drawer_fingerprint_v1.json` pins the bytes (Swift
`DrawerFingerprintConformanceTests`, Rust
`tests/drawer_fingerprint_conformance.rs`); its UUIDs carry hex letters. Before
3.68.0 the Rust port hashed the lowercase form, so every Rust-written
fingerprint differed from Swift's; the upgrade's fingerprint refresh rewrites
them on SQLite (§ FACT_SOURCE_REGRADE, Upgrade). A Rust PostgreSQL estate is
forward-only (Bob 2026-10-06): a row's fingerprint takes the uppercase form when
the row is next written.

*Accepted UUID text (3.70.0).* Text read as a UUID is
UUID text only when it is exactly 36 bytes of hyphenated hex, in either letter
case; both ports read it through one parser, Swift
`RowKeyDerivation.uuid(fromText:)` and Rust
`persistence_kit::row_key_derivation::parse_uuid_text`. It applies to the row
key of a TEXT id (`deterministicRowKey` / `deterministic_row_key`: other text
derives by SHA-256), the merkle node id of a drawer
(`Estate.deterministicUUID` / `deterministic_uuid`, the same rule), the drawer
lineage decode (`drawerFromRow` / `drawer_from_row`: other non-empty text is
`corruptStoredValue` / `CorruptStoredValue`) and the id lookup (§ ID binding).
The simple, braced and urn forms of a UUID, which Rust's `Uuid::parse_str`
accepts, and a hyphenated UUID followed by NUL and more, which Foundation's
`UUID(uuidString:)` accepts, are not UUID text in either port. Both ports'
SQLite text binding and reading carry a NUL and what follows it (PersistenceKit
SPEC 1.40.0), so every backend hands the decoder the whole stored text. No writer
produces any form but the hyphenated one, so no stored row key, lineage or
merkle id changes and no upgrade step applies. Shared vectors pin the derived
row keys of the four refused forms (Swift
`RowKeyDerivationConformanceTests.sharedVectorNonHyphenatedForms`, Rust
`row_key_derivation::tests::shared_vector_non_hyphenated_forms_derive_as_swift`).

**B-8 (withdraw preserves upper axes):** `withdraw` clears the state field
(bits 0–3 of the adjective bitmap) and OR-s in `State.withdrawn`, leaving
sensitivity / exportability / trust untouched, and writes the mutation plus
its audit row atomically.

**B-8a (deferred audit seal for GLK orchestration):**
Swift splits the seal decision across two named methods,
`Estate.expunge(rowID:reason:confirmation:now:)` seals inside the call, and
`Estate.expungeReturningUnsealedEvent(rowID:reason:confirmation:now:)` defers
the seal (the former `sealAudit:` parameter was removed from the public
surface by secfix/ws2-coredelete). Rust keeps a single
`Estate::expunge(..., seal_audit: bool)`. When sealing inside the call (the
path for direct LocusKit callers), the gate-produced `AuditEvent` is appended
to the substrate audit log inside the call, preserving the historical single-call
atomic contract. On the deferred path (used by the GLK orchestration), the
storage mutation (tombstone, content zeroed, bitmaps written) commits atomically,
but the audit event is returned unsealed. The caller is responsible for calling
one of two sealing methods after determining step-2 success or failure:

- `sealExpungeAudit(_ event: AuditEvent)` (success path): appends the gate-
  produced event as `verb = "tombstone"`, the success audit records the full success.
- `sealExpungeOrphanAudit(rowID:successEvent:now:)` (failure path): constructs and
  appends an `"expungeOrphan"` event, the audit records the partial state
  (storage succeeded, cross-kit delete did not). If this seal call also fails, the
  error is NOT swallowed: it is propagated to the GLK boundary (folded into the
  Rust `CrossKitVectorDeleteFailed.reason` string; logged at OSLog `.fault` in
  Swift before rethrowing the step-2 error).
- `sealExpungeOrphanAuditSynthetic(rowID:now:)` (sweep path): used by the GLK
  integrity sweep after a crash-window row is detected. Constructs the "expungeOrphan"
  event from current drawer state (bitmaps + lattice anchor) rather than from the
  original gate event (which was lost). The bitmaps and the anchor come from one
  read of the row, and in both ports that read and the append share one
  serializable transaction, so the event records bitmaps the row held together
  at the seal. Sweep events carry `beforeBitmaps: nil` /
  `before_bitmaps: None` to mark them as crash-window remediation rather than
  live-expunge orphans.
- `tombstonedRowsWithoutExpungeAudit()` (sweep path): queries for tombstoned
  drawers that have no "tombstone" or "expungeOrphan" audit event. Returns the
  crash-window set for the GLK sweep to remediate. A storage failure is fatal
  (the caller cannot enumerate the orphan set; propagates via `GeniusLocusKitError`).

Both `"tombstone"` and `"expungeOrphan"` substrate verb strings map to
`UnifiedAuditVerb.expunge` in the GLK unified log (`AuditBridge` / `verb_from_str`),
so downstream consumers see the storage-level expunge in both cases. The raw verb
string is preserved in the substrate audit trail for forensic inspection.

Direct callers (not via GLK) use the sealing path and are unaffected.

**B-8b (lineage walk on expunge: a refused sibling preserves the row):**
`DrawerStore.expungeGated` / `expunge_gated` walks the target's full lineage
chain (all rows sharing its `lineageID`). The target and every sibling are read,
gated and written inside one serializable transaction in both ports (Rust since
3.66.0), so a write that commits between a read and the
update, such as an accept, cannot pass the gate; a refusal of the target rolls
the whole expunge back. The lineage chain itself is read inside the same
transaction (3.73.0), so a sibling filed before the
transaction is walked; Swift draws each sibling's HLC tick as the walk reaches
it. The sealed target event carries the caller's reason in
both ports. Swift `reanchorGated` reads the row, resolves its node placement and
writes, all in its one serializable source transaction. Rust `reanchor_gated`
reads the row for its node placement before its transaction, after the gate has
passed on that read, so a move the gate refuses creates no node (3.66.1); inside
the transaction it reads the row again and, when the row's `parent_node_id`,
content or hidden placement changed since, refuses with
`InvalidContent("reanchor source changed while its placement was resolved")`,
and the nodes it resolved stay, empty. Swift has no read before its transaction,
so only Rust refuses this way. On InMemory and SQLite, within one storage
instance, the storage's transaction gate holds every other task's write out until
the transaction ends, and the node writes Swift makes for the move run inside it
and roll back with it (Rust's run before it and stay). On PostgreSQL, SERIALIZABLE isolation aborts a transaction
whose drawer row changed after its read: the caller gets a storage error, not
this refusal, and nodes created on another connection stay, empty. Neither port
ever commits a stale placement. The
target is checked against the caller's unlock first (B-8c, 3.79.0): a target
above it is skipped and the walk does not run. Each sibling is checked in order.
First, the caller's unlock, the `sensitivityCeiling` / `sensitivity_ceiling`
parameter (B-8c): a member whose tier exceeds it is skipped immediately, before
reaching `AuditGate.admit`, and counted in `skippedAboveUnlock` /
`skipped_above_unlock`, never named (3.79.0; before, it was listed as refused).
Under the caller's exportable-only posture (`exportableOnly` /
`exportable_only`, 3.80.0) a member within the tier that is not public is
skipped the same way, in the same first check, and counted in
`skippedNotExportable` / `skipped_not_exportable`, never named.
The member's tier is read up (3.73.0, `AdjectiveSensitivity.upward(raw:)` /
`AdjectiveSensitivity::from_raw_upward`: 0 normal, 1-16 elevated, 17-32
restricted, 33 and above secret), so an off-tier row never passes an unlock as
normal. Second, a member that is not already
tombstoned and whose id is not a hyphenated 36-character UUID has no audit row
key, so it can be neither gated nor checked against its trail: it is refused
(3.73.0), and the target is still tombstoned. Rust checks the
length before parsing, because `Uuid::parse_str` also takes 32 bare hex digits,
braces and a urn prefix, which Swift's `UUID(uuidString:)` refuses. Third, S-3
(3.67.0): a member that was ever accepted is refused, whatever
state it has moved to since (§ S-3 protects the row, below). Fourth, the gate's
transition table: a member it refuses (only a corrupt row reaches this, a
forbidden combination) is refused the same way.
Every skip and every refusal produces the same storage outcome: the member is
left **byte-identical**: no content write, no state write, no representation
clear, no audit append, and **no erasure-ledger record** (the read-time
`ErasureOverlay` nulls content for any ledgered id, so a ledger record alone
would suppress the row). A refusal is a refusal, not a partial apply. The walk
continues over the remaining members, and the
refusal is surfaced, not swallowed: the verb returns an `ExpungeOutcome`
(Swift: `auditEvent: AuditEvent?` + `refusedSiblingIDs: [String]` +
`scrubbedIDs: [String]` + `skippedAboveUnlock: Int` + `skippedNotExportable:
Int`; Rust: `event: Option<AuditEvent>` + `refused_sibling_ids: Vec<String>` +
`scrubbed_ids: Vec<String>` + `skipped_above_unlock: usize` +
`skipped_not_exportable: usize`, walk order) so the caller can
detect a partial tombstone. `scrubbedIDs` / `scrubbed_ids` (3.73.0) is the target, then every
sibling the expunge scrubbed (gated and tombstoned, or already tombstoned and
re-zeroed), from the chain the transaction read. It is the set every caller fans
its follow-up work out over: the Estate wrappers' Merkle rollup (the containers
of the scrubbed members, read after the expunge) and GLK's checkpoint and
cross-kit vector delete. No caller re-reads the lineage after the expunge to
find it, so a sibling filed after the expunge committed keeps its vectors with
its row. The Estate wrappers propagate the outcome whole:
Swift `Estate.expunge` and `expungeReturningUnsealedEvent` return
`DrawerStore.ExpungeOutcome` (no `@discardableResult`), and Rust
`Estate::expunge` returns `ExpungeOutcome`. The binding invariant at every
consuming layer: **an expunge that refused a sibling is not a success, and a
layer that summarises it as one is the defect.** GLK scopes its cross-kit
vector delete to the members that were actually scrubbed and returns the
refusal through its own `ExpungeVerbOutcome`; ARIA reports a partial expunge
as partial, naming the refused count and ids (GENIUSLOCUSKIT_SPEC §B-2a,
ARIA_MCP_SPEC `moot_erase_memory`).
Each sibling the cascade tombstones through the gate records the reason
`lineage expunge cascade from <id>`, the target's stored id.

**Gated column writes.** Every gated drawer column write (`gatedColumnWrite` /
`gated_column_write`) reads the stored row inside its serializable transaction,
in both ports. The prior bitmaps the gate checks, the lattice anchor, and the
vault-class mark (bit 30) and ever-accepted mark (bit 31) the write keeps all
come from that read of the row the update replaces, and the content fingerprint
is recomputed in the same transaction from that row with the write's merged
column. A write that commits between a read and the update therefore cannot
pass the gate.

**B-8c (the sensitivity rule: the caller's unlock):** The sensitivity rule holds for every function that touches a
record:

- the caller must be authenticated (unlocked) to touch a record;
- records above the caller's unlock are skipped;
- the number skipped is reported back through the call.

If the caller can read a record, the caller can tombstone it. MOOT has no
erase: the expunge tombstones and redacts, and this specification says
"tombstone" for the operation (code identifiers keep the `expunge` name).

For the tombstone the rule is enforced by the store, inside the transaction that
writes the tombstone (3.79.0). `expungeGated` / `expunge_gated` takes the
caller's unlock as `sensitivityCeiling` / `sensitivity_ceiling`. It reads the
target's stored tier from the row the transaction will replace, read up
(`AdjectiveSensitivity.upward(raw:)` / `from_raw_upward`): an unrecognised or
off-tier value counts as the next declared tier above it, so raw 40 is secret.
A target above the unlock is skipped: nothing is written, its lineage is not
walked, no audit event is produced (`auditEvent` nil, Rust `event` `None`),
`scrubbedIDs` is empty and `skippedAboveUnlock` is 1. It is not an error and
never a not-found answer. Because the tier is read in the same transaction, a
tier raised by a write that commits first is seen. The check runs before S-3,
so a skipped record tells the caller nothing about its acceptance history. A
sibling above the unlock is skipped the same way and counted, never named,
while the target within the unlock is still tombstoned.

The caller's exportable-only posture is the other half of its unlock (3.80.0).
`expungeGated` / `expunge_gated` takes it as `exportableOnly` / `exportable_only`
(default `false`). Under it, a record whose exportability (bits 12-17) is not
exactly public (32; an off-scale raw counts as private) is skipped the same
way, read from the same row in the same transaction, after the tier check:
counted in `skippedNotExportable` / `skipped_not_exportable`, never named,
left byte-identical. A non-public target ends the operation
(`skippedNotExportable` 1, nothing written); a non-public sibling is skipped
while the public target is tombstoned. The Estate wrappers take the same input.
No layer above checks
the target's level outside the transaction; GeniusLocusKit and ARIA pass the
caller's unlock down and report the count (GENIUSLOCUSKIT_SPEC §B-2a,
ARIA_MCP_SPEC `moot_erase_memory`). The accessor `Drawer.adjectiveSensitivityReadUp`
/ `Drawer::adjective_sensitivity_read_up` gives other access decisions the same
read-up decode; GeniusLocusKit consolidation and the vague recall hop-1 gate use
it (GENIUSLOCUSKIT_SPEC § B-2a, consolidation levels). The ARIA write, export and
federation gates are ceiling gates, not read-up readers. They decode the raw
downward, so every undeclared raw reads as secret. A ceiling gate therefore
passes an undeclared raw only under a secret ceiling and refuses it under every
lower one. It over-refuses an off-tier raw rather than admit it below its
ceiling; that is fail closed for a ceiling gate.

**The adjective accessors' fail-closed decode (3.85.0).** The computed accessors `state`, `adjectiveSensitivity`, `exportability` and `trust` on `Drawer`, `KGFact`, `Tunnel` and `Proposal` decode an undeclared raw fail closed, not to the neutral case. An undeclared state raw (bits 0-5) decodes as `State.rejected`: Cluster C, outside every believed set and outside recall. It is not tombstoned, because a tombstone claims erased content and marks the row dead downstream. An undeclared trust raw (bits 18-23) decodes as `Trust.ambient`, the least trusted. An undeclared sensitivity raw (bits 6-11) decodes as `AdjectiveSensitivity.secret`, never less strict than the read-up decode, which reads 33 and above as secret. An undeclared exportability raw (bits 12-17) stays `AdjectiveExportability.private_`. Declared raws decode as before. The read-up decode (`adjectiveSensitivityReadUp` / `from_raw_upward`) is unchanged. The expunge gate and the read-up consumers (consolidation, vague recall hop-1) read the row's raw bits through the read-up decode, so the accessor fallback does not change them.

**The provenance sensitivity's fail-closed decode.** `Sensitivity.failClosed(raw:)` (Swift) and `Sensitivity::from_raw_fail_closed` (Rust) decode a sensitivity raw, the value of provenance bits 30-35, for access and visibility gates and for the tier a writer persists from a stored raw (GeniusLocusKit's consolidation maxima and its branch and merge copies keep an undeclared raw as secret). `Sensitivity.failClosed(provenance:)` (Swift) and `Sensitivity::from_provenance_fail_closed` (Rust) take a whole provenance word, extract bits 30-35 (the field `Drawer.sensitivity` reads) and decode that raw by the same rule. Raws 0, 16, 32 and 48 decode to `.normal`, `.elevated`, `.restricted` and `.secret`; every other raw (1-15, 17-31, 33-47, 49-63, negatives, values above 63) decodes to `.secret`. The decode admits or refuses nothing itself; the caller decides admission from the tier. The neutral decode (`Drawer.sensitivity`, `Sensitivity::from_raw`) is unchanged and still maps an undeclared raw to `.normal`.

**`Drawer.sealed` (6.3.6).** `Drawer.sealed` / Rust `Drawer::sealed()` reads adjectiveBitmap bit 27, the cookbook §2.3 custody trust hint (1 = sealed). No product code in either port sets it: the AuditGate basis vocabulary stops at adjective bits 24-26. Known divergence (BUG K-571): no LocusKit writer sets bit 27; a drawer row received from a peer through the inbound seam keeps the bit 27 it carries.

**`Drawer.dreamingRecalcRequired` (6.3.7).** `Drawer.dreamingRecalcRequired` / Rust `Drawer::dreaming_recalc_required()` reads adjectiveBitmap bit 26, the cookbook §2.3 recalc obligation (1 = recalc owed). The only LocusKit writer that sets it in either port is expunge: `expungeGated` (Swift `DrawerStore`) and `expunge_gated` (Rust `DrawerStoreCore`, reached by the InMemory, SQLite and Postgres stores) set it on the target row and on the lineage siblings it admits (siblings refused by the ceiling or unlock gate are untouched). Known divergence (BUG K-628): expunge is the only LocusKit writer that sets bit 26; a bitmap handed to a capture, or a drawer row received from a peer through the inbound seam, keeps the bit 26 it carries; no code path clears it.

**The tunnel lifecycle's fail-closed decode (3.90.0, R-126).** `Tunnel.lifecycle` (Swift) and `Tunnel::lifecycle()` (Rust, through `TunnelLifecycle::from_raw`) decode bits 3-5 of a tunnel's operational bitmap. An undeclared lifecycle raw (4-7) decodes as `TunnelLifecycle.withdrawn` (raw 3), never as `.active`. The decode does not throw and never rewrites the stored bitmap. A tunnel at a raw 4-7 is absent from the active-edge view and from traversal: the Rust trait default `all_active_tunnels` and the decode-based `lifecycle == .active` readers exclude it, and the SQL active predicate (lifecycle bits 3-5 zero) excludes raws 4-7 too. The rejection-history readers read `.withdrawn` as data, so a raw 4-7 tunnel on a selected contradiction pair reads like a raw 3 tunnel. A raw 4-7 tunnel whose label parses to the request's exact replay identity is a replay match and reports `settled` in both ports. Any other raw 4-7 tunnel joins the withdrawal history that the filer hands to the decline policy, exactly as a raw 3 tunnel does, and the outcome follows the policy: `settled` if it suppresses, otherwise `created`. It is never `existing`. The direction, origin class and strength axes are unchanged: an undeclared raw in any of them still decodes to its zero case. The batch filer applies these same rules to each of its requests (see the next paragraph).

**Batch contradiction-proposal filing (7.4.0).** `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` files a list of selected contradiction proposals in one serializable source transaction, in request order. The batch is all-or-nothing. The first request that answers stale ends evaluation: the transaction rolls back, nothing is written, later requests are not evaluated, and the batch answers `stale(index:)` / `Stale { index }`, where `index` is that request's zero-based position in the caller's array. Storage, decode and observer errors are not stale. They roll the whole batch back and remain errors. In implementing stores, empty input opens no transaction and no observer session and answers an empty filed result; the Rust trait default refuses all input, including empty input. A committed batch answers one result per request, in request order: created, existing or settled. Duplicate rule: the batch equals filing each request in turn inside one transaction. A request on a pair that an earlier request in the same batch just filed reads that insert and answers existing with that earlier request's tunnel, so exactly one tunnel is written for the pair; a stale duplicate is stale, and the batch rolls back. Each request runs the per-request rules of the contradiction-proposal paragraph below (8.0.0); the batch adds no rule of its own. The single filer is the one-element batch in both ports, with no second path. Batch telemetry is in § 10.

**Contradiction-proposal filing: request, digests, replay and history (8.0.0; S-241, S-253).** The single and batch filers share one request shape and one set of per-request rules, the same in both ports. The shared vectors in `packages/kits/LocusKit/Tests/Conformance/conflict_proposal_v1.json` pin the digest bytes and the outcomes, and both ports load them. The request's fields and signatures are in LOCUSKIT_INTERFACE § Atomic contradiction-proposal filing.

- *Actor and clock.* The actor of a created row is the fixed string `aria-v2-contradiction`. The filer is only the ARIA-selected filing, and the caller passes no actor. `now` is the caller's: Swift converts its `Date` through PersistenceKit's ISO8601 rounded epoch-millisecond conversion, rather than truncating it; Rust takes `i64` epoch milliseconds. A created tunnel's `filedAt` is `now`. A batch shares one `now`. A replay or live answer is not restamped. When a source-mutation observer is installed and the transaction body succeeds, its session's finish receives that same `now` (Swift `finish(rows:now:)`, Rust `finish(rows, now)`) before commit, for both single and batch filing. Stale or throwing bodies skip finish; a finish error rolls the transaction back.
- *Validation.* A non-empty batch validates `now` before opening its transaction; empty input returns without validating `now`. Each evaluated request first rejects an empty renewal or replay identity as `invalidContent`. Drawer ids are looked up, not separately checked for emptiness: a missing drawer answers `stale`. Once both drawers are found and decoded, their event, filed and optional tombstone times are validated before digest comparisons or replay resolution. Unsupported timestamps are `invalidContent`, with nothing written. The supported domain is years 0001 through 9999 (finite dates in Swift). These caller errors are not `stale`; `stale` means that the hunt must run again.
- *Supported endpoint ids.* For the selected filing, the supported case is endpoint ids that are UUID text in any letter case, or non-UUID text whose identity does not depend on telling apart canonically equivalent Unicode spellings. A selected filing that relies on telling a non-UUID endpoint apart from a canonically equivalent but byte-distinct endpoint in the pair history is a caller error, and it is not refused at runtime. The request's own endpoints need not be variants of each other: for example, a selected source `café` with a UUID target, where a foreign history endpoint `café` in the other byte form sits on that same target. The ports' outcomes there differ. The Swift filer compares canonical strings, so a foreign endpoint can enter the decline and replay history and answer `existing` or `settled`, or be suppressed by the decline policy. The Rust filer compares bytes and excludes that foreign history. No parity between the ports is guaranteed outside the supported case. This clause scopes the selected filing only; it does not change how general text ids are stored, the shared digest material, or any other API.
- *Digest coverage.* Filing recomputes the source and target digests from the fresh rows read in its own transaction, and compares the request's `sourceDigest` and `evidenceDigest` with both before any replay or live answer. With valid identities and supported timestamps, any change to the encoded material of either drawer after analysis makes the proposal `stale`; nothing is filed over changed digest material. The request carries no target digest; the target digest reaches the evidence digest only.
- *Digest bytes.* `LP(s)` is the unsigned 64-bit big-endian UTF-8 byte count of `s` followed by its UTF-8 bytes. `I64(n)` is eight bytes, big-endian, two's complement. For a drawer `D`, `M(D)` is `LP(id)` (stored case kept) `‖ LP(parent_node_id) ‖ LP(content) ‖ LP(subject)` (a nil subject and an empty subject are the same bytes) `‖ LP(added_by) ‖ I64(eventTime ms) ‖ I64(filedAt ms) ‖ I64(adjectiveBitmap) ‖ I64(operationalBitmap) ‖ I64(tombstonedAt ms, or Int64.min when live)`. `sourceDigest` is the lowercase hex SHA-256 of `M(source)`, and the target digest is the same over `M(target)`. `evidenceDigest` is the lowercase hex SHA-256 of `LP(sourceDigest) ‖ LP(targetDigest) ‖ tierByte ‖ LP(renewalIdentity)`, where `tierByte` is the tier as one byte and the digests are the hex text. No domain prefix is used. The Rust `conflict_proposal_digests` function is the reference for these bytes.
- *Digest exclusions.* The covered material is the list above and nothing more. Provenance, lineage, source and chunk metadata, lattice fields, SSC facts, subject pipeline version and time, and the embedding model id are not covered, so a change to them does not make a proposal stale. Any stored field not named in `M(D)` is outside the digest.
- *Replay identity and label.* The stored label is the request's `label`, followed by the marker ` [locus-proposal:v1;replay=` , the lowercase hex of the replay identity's UTF-8 bytes, and `]`. The recommended `label` is the renewal identity. A reader takes the rightmost marker in the stored label. The label must end with `]`; the text between the marker and that bracket must be even-length lowercase hex and decode as valid UTF-8. An empty field decodes as an empty identity, which cannot match a valid request. The decoded text is compared with the request's replay identity by exact UTF-8 byte equality, never by prefix, suffix or Unicode canonical equivalence. A label whose v1 marker is malformed carries no replay identity, and it does not fall back to a legacy form.
- *Legacy labels.* With no v1 marker present, a label of the form `<label> aria-v2:<64 lowercase hex>` carries the complete final token as its identity, compared by exact UTF-8 byte equality. The separator must be an ASCII space: a bare token, a token glued to the display label, a tab separator or trailing whitespace does not match. A Swift-filed label `<renewalKey> evidence=<id>` carries no selection identity and never replays. Any other label carries none. No label is rewritten and no row is migrated.
- *Replay and live resolution.* Replay is an exact match on the selection's identity among the `contradicts` tunnels on the pair. A tombstoned match answers `settled` with no write, whatever its lifecycle. A withdrawn or superseded match answers `settled`. A live match answers `existing`. With no replay match, a live fallback answers `existing` for a non-tombstoned `contradicts` tunnel on the pair in lifecycle proposed or active. Tombstoned tunnels are never a live edge.
- *Decline history.* Within the supported endpoint-id case above, the history is the same set in both ports: every `contradicts` tunnel on the canonical lowercased unordered pair, in either direction and any letter case, whose lifecycle is withdrawn or superseded, including tombstoned rows and raw lifecycles 4-7 (decoded as withdrawn, as in the tunnel lifecycle paragraph above). Each element carries the full stored label and a tier from its prefix: `dcp: ` gives 1, `tier2:` gives 2, `tier3:` gives 3, and any other prefix gives nil (Swift) or None (Rust), not dropped and not a sentinel. The history is ordered by `filedAt` ascending, then by stored id bytes (UTF-8) ascending. The caller's decline policy receives it whole; a `true` answer makes the filing `settled`.
- *Migration.* None. No schema change, no label rewrite, and no backfill: populated estates keep every existing row, and the legacy forms are read as above.

**Audited tunnel insert and unretire (7.5.0).** `addTunnelAudited(_:changedBy:now:)` and `unretireTunnelAudited(id:changedBy:now:)` on `DrawerStore` and `Estate` (Rust `add_tunnel_audited` and `unretire_tunnel_audited` on the `DrawerStore` trait, the stores and `Estate`) are the audited tunnel writes. Each runs one serializable source transaction: the authoritative read, the checks, the endpoint sensitivity stamp (insert), the row write and a transaction-local audit append. A row failure leaves no event; an audit failure rolls the row back; an observer finish failure rolls back both. Telemetry follows commit. The call reads no clock: `now` is the caller's, and the HLC ticks from it once per call, as set out under *Clock* below.
- *Identity.* Ids are matched on the complete stored text. A UUID matches its stored spelling in any letter case; any other id matches byte for byte. A stored id with a NUL and more text after it is a distinct id, not an alias of the UUID. The duplicate check and the unretire lookup both use this rule.
- *Clock.* The HLC ticks once per call, after the non-empty checks and before the transaction. A call that fails a non-empty check takes no tick. A call that the transaction refuses or answers as a no-op has already consumed its tick. The stamp is taken outside the transaction body, so a retry of the body reuses it. Both ports order calls this way.
- *Insert.* An existing id is `invalidContent` (Rust `InvalidContent`), by the identity rule above. The id, `changedBy`, `sourceWing`, `sourceRoom`, `targetWing`, `targetRoom`, `label` and `addedBy` must be non-empty. The insert accepts only the tunnel layout's declared slots: a nonzero reserved or undeclared bit is refused, never dropped. An undeclared sensitivity or trust raw in `adjectiveBitmap` is refused first, by the shared access check of the local tunnel writers' stamp-and-check (§ FACT_SOURCE_REGRADE), with `"adjectiveBitmap: the sensitivity field (bits 6-11) is not one of the four tiers"` or `"adjectiveBitmap: the trust field (bits 18-23) is not one of the declared trust values"`. The capture is then admitted through the gate, so an illegal raw inside a declared field is refused as `"Tunnel capture rejected by gate: <reason>"`; then the event's after bitmaps must equal the stamped triple exactly, and a bit no declared field owns is refused as `"Tunnel bitmap contains undeclared fields"`. All three are `invalidContent` (Rust `InvalidContent`). The event is a capture with no before bitmaps, the stored triple after the endpoint stamp as its after bitmaps, a null lattice anchor and `changedBy` as actor. The returned tunnel is the stored one, stamp included.
- *Unretire.* A missing or tombstoned tunnel is `tunnelNotFound` (Rust `TunnelNotFound`). If more than one live row holds the id under different UUID letter cases, which a legacy estate populated with case-variant ids can carry, the call refuses `invalidContent` (Rust `InvalidContent`), `"Tunnel id <id> matches <n> live rows"` with the id the caller passed and the number of live rows, before any write, event or no-op check, and every such row is left byte-identical. A tunnel whose retirement bit is already clear is returned unchanged, with no write and no event. Otherwise the event is a mutate whose before bitmaps are the complete stored triple read inside the transaction and whose after bitmaps differ only in retirement bit 13. Lifecycle, reserved and legacy bits and every other column are preserved. Unretire does not restamp the tier and emits no telemetry.
- *Vocabulary.* The tunnel audit vocabulary is private and frozen, and is not the drawer vocabulary: the drawer's low six operational bits are the capture channel, while a tunnel's low twelve bits encode direction (0-2), lifecycle (3-5), origin class (6-8) and strength (9-11), followed by four individual flags (has-inverse 12, retired 13, endorsed 14, contested 15). The dreamed provenance bit is provenance bit 0. The adjective basis comes from the gate, separate from the drawer layout.
- *Scope.* The raw `addTunnel` / `add_tunnel` and `unretireTunnel` / `unretire_tunnel`, tunnel review and `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` are not converted in 7.5.0. Swift `Estate.addTunnel` stays internal; the public audited insert is the new `Estate.addTunnelAudited`. No schema change accompanies this seam, and it does not carry GeniusLocusKit's pair-level dedup or concurrency policy.

**Estate audit stamp.** `drawAuditStamp(nowMillis:)` on `DrawerStore` (Rust `draw_audit_stamp` on the `DrawerStore` trait) draws one stamp from the estate's drawer-store HLC generator, the generator the store's own write paths stamp their audit events from. That generator is the estate clock, one per estate in the process, keyed by the raw manifest `estate_uuid` text, and LocusKit's own inbound sync seam, upgrade backfills and room re-bin event (`Estate.rebinRoom`, Rust `rebin_room`) draw from it too. It is the stamp for an estate audit-log append made by any caller, LocusKit's own writers included, such as a sensitivity or grant audit entry. I-28 requires one generator per estate audit log (SUBSTRATETYPES_SPEC I-28; S-167 item 1); S-167 item 3 names any other generator feeding it a defect its owner fixes (S-637): such a caller never builds a second generator and never stamps `HLC(now, 0, 0)`. Swift's `Estate` actor exposes the same draw as `drawAuditStamp(nowMillis:)`, forwarding to its store, for callers that hold only the `Estate` (GeniusLocusKit); Rust callers hold the store and call the trait method (S-676).
- *A send.* The draw advances the generator. Two draws with the same `now` are distinct and strictly ordered, and draws interleaved with the store's own write stamps are strictly ordered both ways.
- *Bound.* The counter does not wrap: a send with no newer `now` past the counter's maximum carries into the physical part (SubstrateTypes `HLCGenerator.send`, R-295), so the orderings above hold over every stamp the generator can make. Only at the top of the range, (`Int64.max`, `Int32.max`), does the generator refuse: the draw throws `hlcCounterExhausted` (Rust returns `Err(HlcCounterExhausted)`), no stamp is made up, and the generator is left as it was. Every store, node-store and estate verb that draws a stamp refuses the same way with nothing written: it draws before its first write, or inside the write's transaction, which rolls back.
- *Node id.* The stamp carries the store generator's node id.
- *Monotonic.* A draw with an earlier `now` never goes back: it sorts after every stamp already drawn.
- *Errors.* Both ports fail with `hlcCounterExhausted` / `HlcCounterExhausted` on an exhausted generator (*Bound*). In Rust the trait default refuses with `DatabaseUnavailable`; `DrawerStoreCore` draws, and `InMemoryDrawerStore`, `SqliteDrawerStore`, `PostgresDrawerStore` and `impl DrawerStore for Arc<dyn DrawerStore>` forward to it, returning `Err` otherwise only when the generator lock is poisoned.

**The declared-state guard (3.85.1).** The held re-grade write (`FactSourceRegrade` held write, `fact_source_regrade::write`) reads the state of the row it is about to write from bits 0-5 through `FactSourceRegrade.declaredState(_:)` (Swift) and `fact_source_regrade::declared_state` (Rust). The helper returns the `RowState` for the declared state raws 0, 1, 2, 3, 16, 17, 18, 19, 32 and 33, and nil for every other raw in the field (4-15, 20-31 and 34-63). Bits above the state field do not change the result. The write refuses a nil with the same error it returns for a forbidden combination, and nothing is written. No current caller reaches that refusal: every caller filters to states 0-3 and the merges keep the state bits, so it is a safeguard, not a live path. `AccessFieldRepair.fileable` (Swift) and `access_field_repair::fileable` (Rust) return false for an undeclared state raw, so the upgrade repair counts such a row in `forbiddenCombinations` / `forbidden_combinations` and still writes it (§ FACT_SOURCE_REGRADE, Upgrade).

**The recall filters and the typed accessors (3.86.0).** The typed accessors do not feed the recall filters, and `BitmapEvaluator` reads the raw bits in both ports. For an undeclared raw, no filter admits a row that the typed reading would exclude. The cluster filters `CurrentlyBelieve`, `UsedToBelieve`, `KnewOnceAndErased` and `StateInCluster` admit only the declared state raws of their cluster: `CurrentlyBelieve` and `StateInCluster(.knowNow)` admit 0-3, `UsedToBelieve` and `StateInCluster(.knewPast)` admit 16-19, and `KnewOnceAndErased` and `StateInCluster(.terminal)` admit 32 (33 is excluded earlier by the tombstone guard). An undeclared state raw, which `state` reads as `.rejected`, matches none of them. For sensitivity, `sensitivityAtMost(_)` reads an undeclared raw as secret, so it admits one only under a `.secret` ceiling, as the typed reading does. For trust, `Trustworthy` admits the raws below the threshold 4 and `requiresConfirmation` admits the raws at or above it, so an undeclared raw (7-63) is refused by the first and admitted by the second, as `trust` reads `.ambient`. `trustAtMost(_)` refuses every undeclared trust raw. The exact `state(_)`, `sensitivity(_)` and `trust(_)` filters match only their own declared raw, so `state(.rejected)`, `sensitivity(.secret)`, `trust(.ambient)` and `trustAtMost(.ambient)` do not match an undeclared raw that the typed accessor reads as that value. These filters are stricter than the typed reading, and 3.86.0 leaves them unchanged.

**The per-axis read-up rule (3.88.0).** A reader that gates a record on an axis applies the rule for that axis. There is no single floor across axes.

- *Sensitivity.* The reader decodes the tier up with `AdjectiveSensitivity.upward(raw:)` / `from_raw_upward`, or with a raw threshold that matches it. An off-tier raw counts as the tier above it, and any raw above 32 counts as secret.
- *State.* The reader admits an allow-list of declared states, drawn from `DeclaredStateRaws` / `declared_state_raws`, never a deny-list. An undeclared raw decodes to `rejected`, so it matches none of the states the reader admits.
- *Trust.* Where a reader gates trust, the floor is the declared raws 3-5; raws 0-2, 6 and 7-63 are refused. `requiresConfirmation` (trust 4 and above, so raws 7-63 need confirmation) and `trustworthy` (below 4) are unchanged.

The three read-up readers below gate the axes shown. Each is pinned, in both ports, by a test over all 64 raws of each axis it gates.

- *Expunge unlock* (`expungeGated` / `expunge_gated`, its lineage per-sibling check, and the Estate expunge wrappers) gates sensitivity on the target and on each sibling, by read-up. It does not gate trust. Its state branch is the automaton edge: an undeclared prior state reads as `rejected`, and `rejected` has an expunge edge to `tombstoned`, so the row is tombstoned as a rejected row is. An undeclared state never keeps a row from erasure.
- *Tunnel stamp* (`stampedTunnel` / `stamped_tunnel`) gates sensitivity: each endpoint's tier is read up, and the caller's own tier must be a declared tier. It has no state gate and no trust floor.
- *Sensitivity repair* (`updateTunnelAdjBitmap` / `stamp_tunnel_adjective_bitmap`) gates sensitivity: the caller's bitmap must be fileable, the stored tier is read up, and the result is the highest of the repair's tier, the stored tier and the endpoint tiers, so it is never lower than the stored tier. It has no state gate and no trust floor.

The tunnel stamp and the sensitivity repair refuse a caller bitmap that is not fileable (`FactSourceRegrade.unfileableAccess` / `unfileable_access`): an undeclared sensitivity tier, an undeclared trust raw (7-63), or secret with public exportability. That refusal is a write-side check on the caller's bitmap, not a read-side trust gate. Neither writer applies the 3-5 floor: the fileable check admits a declared trust raw 0-6 and refuses 7-63.

**Liveness.** A state raw is live only when it is a declared Cluster-A raw, 0-3 (`DeclaredStateRaws.currentlyBelieved` / `declared_state_raws::CURRENTLY_BELIEVED`; R-122). The typed accessors read an undeclared state raw (4-15, 20-31, 34-63) as `.rejected`, and every reader that asks whether a row is live reads it the same way: as retired, like raw 32. No liveness reader compares the raw with the Cluster-B floor 16, because `< 16` admits the undeclared raws 4-15. The storage form of each check is the membership `g_state_cluster IN (set)` (`DeclaredStateRaws.membership` / `declared_state_raws::membership`). In both ports:

- *Kg-fact listings and counts.* `allKGFacts` / `all_kg_facts`, `kgFacts(forDrawerID:)` / `kg_facts_for_drawer`, Swift `kgFacts(subjectEq:sourceDrawerIDEq:)`, and `countStatusKGFacts` / `count_status_kg_facts` admit a fact only at raws 0-3 (§ 8, KG-fact active filter).
- *The fact query.* `Estate.queryFacts` / `query_facts` returns a fact only when its own state raw is 0-3. It reads the fact's source drawer as superseded at raw 16 and as current at raws 0-3; a source at any other raw supports no fact.
- *Fact-extraction source.* `Drawer.isFactExtractionSource` / `is_fact_extraction_source` and its SQL predicate (`DrawerStore.factExtractionSourcePredicate` / `fact_extraction_source_predicate`) hold for a drawer that is not tombstoned and whose state raw is 0-3 or 16 (`DeclaredStateRaws.factExtractionSource`). The fact-extraction debt reads through that predicate.
- *Kg-fact bit 14.* `EncoderModelStore.activate` / `activate` clears bit 14 only on facts at raws 0-3. The inbound seam sets bit 14 on an arriving `kg_facts` row whose raw is not 0-3 (§ INBOUND_DEVICE_LOCAL_BITS).
- *Fact-vector debt and holders.* The debt reads admit a fact with bit 14 clear only at raws 0-3; the retired holders are the facts with bit 14 set at every other raw, the undeclared raws 4-15 included (§ FACT_VECTORS_BIT, Debt predicates).
- *Derivation binding.* `filterAcceptedFactDerivations` / `filter_accepted_fact_derivations` keeps a bound fact visible only while its source drawer is a fact-extraction source.
- *Lineage.* `livingSuccessorInLineage` / `living_successor_in_lineage` names a successor only at raws 0-3.
- *Publication and identity.* Extraction publication reads a stored fact at a raw outside 0-3 as inactive: it neither retires a duplicate claim nor is retired as one. Identity inheritance (`assignStoredFactIdentities` / `assign_stored_fact_identities`, through `inheritStoredFactIdentities`) lends a stored fact's id only from raws 0-3 or withdrawn (18).

**Corpus scan order.** The full-corpus drawer scans order by (`eventTime`, `content`, `id`), every key in the call's direction, so the descending order is the exact reverse of the ascending one. Swift `DrawerStore.allDrawers(hydrationLevel:limit:direction:)` takes the direction; Rust `all_drawers`, `all_drawers_bounded` and `all_drawers_bounded_projected` scan ascending and `all_drawers_bounded_desc` and `all_drawers_bounded_projected_desc` descending, on the InMemory, SQLite and PostgreSQL stores alike. Content breaks an `eventTime` tie because a drawer id is minted per estate build: an id tie-break would order time-tied rows differently in two estates built from the same data, and a batch import can give every row one instant. Content is identical across such builds. `id` orders only drawers with identical content, whose mutual order carries no meaning. The bitmap evaluator's event-time orders (`byEventTimeAsc` / `byEventTimeDesc`, Rust `ByEventTimeAsc` / `ByEventTimeDesc`) use the same three keys, every key in the call's direction, and compare `content` and `id` by their UTF-8 bytes, so a descending recall is the exact reverse of an ascending one over the same rows. The order is the same at every hydration level: a row handed to the evaluator without its body is ordered by its body. To do that, the evaluator reads, in one batched read, the bodies of the admitted rows that share their `eventTime` with another admitted row and hold `content` "" (a row loaded without its body, or one whose stored body is empty), and uses them only as sort keys; it reads no body for an untied row, a row that holds a non-empty body, a `byRoomAsc` order, or its counting passes. On a batch import, where every row in the window has one instant, a `.structured` or `.bitmapOnly` recall therefore reads the body of every admitted row: O(admitted rows) blob reads, at most the window. `byRoomAsc` / `ByRoomAsc` orders by room name, then `id`, both by UTF-8 bytes.

**B-9 (HLC-keyed forward-fold reconstruction):** `bitmapState(rowID:asOf:)`
reconstructs a row's three bitmaps at a specific HLC (hybrid logical clock)
by forward-folding the row's audit log via `AuditLogFold.projectStateAt`
(SubstrateML, cookbook § 5.3). The audit log is replayed in HLC order from
the genesis capture event forward; events at or before `asOf` are included.
State is keyed on HLC, not wall-clock (§11 clock decision;
the clock-triangle time model). An `asOf` before the genesis event
throws `drawerNotFound`. The parameter label is `asOf:` and the type is
`HLC`, not `Date`. Both legs (`EstateAudit.swift` / `estate_audit.rs`) call
the substrate primitive; no XOR arithmetic appears in the kit layer.

**B-10 (recall trace hook):** trace writes are opt-in via `RecallFrame.traceLimit`.
`traceLimit = nil` (the default) writes NO trace rows: internal scans and
VaultBridge-style full-estate reads must not accumulate reward data.
`traceLimit = n` writes at most the first n surfaced rows as
`RecallTraceItem` rows (`used == false`); the later two-source reward path
sets `used = true` for rows the caller acted on, feeding Bradley-Terry
weighting in NeuronKit. Only the GLK RecallDirector primary locus call sets
`traceLimit`; all other callers leave it nil. A trace-write failure is
FAIL-CLOSED: it does not throw and does not empty the result (the caller still
receives its rows) but the lost trace is surfaced as the `recall.trace_write_failed`
degraded stage (B-3) so the reward sweep's missing input is observable rather than
silently swallowed. A genuine successful trace write records no stage.
The GLK RecallDirector's trace rows never wait on the estate's transaction gate
before the reply: GLK queues them and its background writer inserts them through
`insertRecallTraces` later (GENIUSLOCUSKIT_SPEC "Reward traces leave the reply
path", ADR 0222). For that path the stage marks a failed enqueue.

**B-10a (HARD RULE: trace origin):** the read log records
EXTERNAL experience only. Reads performed on behalf of an external consumer
(a human or an outside AI system arriving through the ARIA access surface)
are the only reads that may write recall traces. Internal reads NEVER trace:
maintenance and autonomic functions (dreaming, standing signals, the matrix
tier, the training daemon), recipe and lens internals, migration and vault
scans, and regression/benchmark harnesses all leave `traceLimit = nil`.
Rationale: the reward pipeline learns from experience WITH users; a system
tracing its own internal reads trains on its own reflection, and re-opens
the unbounded-growth failure the opt-in + bound + retention-prune mechanism
was built to close. Enforcement: request origin is asserted at the ARIA
boundary and flows down, the director never assumes it. Conformance: an
internal read producing a trace row is a defect.

**B-11 (scan cap honors explicit limits, counts admissible rows: 3.18.0):**
the scan bound is `max(frame.limit ?? 0, recallCandidateCap)`. Director-style
callers (limit ~20) keep the 256 floor; explicit large-limit callers (e.g.
limit 10_000_000 for a full-estate VaultBridge scan) get a true full scan so
no drawer is silently truncated. The bound counts rows the filter chain
ADMITS, not rows read: the unscoped read takes the newest `bound` rows,
evaluates the chain over them, and while fewer than `bound` are admissible
and the store returned a full window it doubles the window and reads again,
newest-first, until the bound is met by admissible rows or the estate is
exhausted. A frame most rows satisfy settles on the first window; a frame few
rows satisfy (a time window, a lineage, a room, a lattice anchor) returns its
newest `bound` matches wherever they lie. Before 3.18.0 the bound was applied
to rows read, so a filtered recall over a large estate returned the matches
among the newest 256 (2026-09-22). Gate: `BoundedScanWideningTests.swift` /
`rust/tests/bounded_scan_widening.rs`.

**B-11b (scope-first candidate load by identity, 3.19.0):** when the filter
chain names an id set (an `idIn` / `IdIn` predicate at the top level or
inside an `all`, never inside an `any` or a `not`) the recall candidate set
is exactly those rows, read by id in both UUID spellings and dropping
tombstones; the estate-wide bounded scan is not run. The filter chain then
runs over the loaded rows as in every path, so a wing or any other predicate
named beside the id set narrows it. Ids compare case-insensitively at the
structured tier, a query-tier rule: storage compares ids by bytes
(PERSISTENCEKIT_SPEC I-28), which is why the load reads both spellings. The
shared ordinary lookup (§ ID binding) matches non-UUID text byte for byte; this
structured tier keeps its case-insensitive comparison of non-UUID ids, so the two
differ for non-UUID text only. Why: a scope of a few hundred ids on a large estate would
otherwise force the bounded newest-first scan to widen until the whole estate
was walked (B-11), and the scoped-recall recipe names its scope this way on
every call. Gate: `IdScopedRecallTests.swift` / `rust/tests/id_scoped_recall.rs`.

**B-11a (scope-first candidate load, 3.18.0):** when the filter chain names
a wing (an `inWing` predicate at the top level or inside an `all`, never
inside an `any` or a `not`) the recall candidate set is that wing's
non-tombstoned drawers (its rooms and their chests; the named room only when
an `inRoom` sits beside it), read through `drawersIn(wing:)` /
`drawers_in_wing` and `drawersIn(wing:room:)` / `drawers_in_wing_room`,
uncapped: the wing is the scope, and B-11's bound is the estate-wide scan's,
not the scope's. The filter chain then runs over the loaded rows as in every
path. Without a wing the load is unchanged. Why: the bounded newest-first
scan applied before the wing predicate left every drawer outside the newest
256 invisible to a wing-scoped recall, so on a 20,000-wing estate a scoped
recall found nothing (2026-09-22). Gate: `WingScopedRecallTests.swift` and
`rust/tests/wing_scoped_recall.rs`. `BitmapEvaluator.wingScope(_:)` /
`wing_scope` is the one reader of the scope.

**Projected room read.** The projected room read (`roomMembers` /
`room_members`) returns, for each drawer with `tombstonedAt IS NULL` whose
`parent_node_id` is the room or one of its active chests, in either stored id
spelling: the drawer id as stored; the chest id, the id of the container the
drawer is filed on (the room itself for a drawer filed directly on it), as the
upper-case UUID comparison key (§ ID binding); state = `adjectiveBitmap` bits
0-5; tier = `adjectiveBitmap` bits 6-11, the raw field. It reads only the
`id`, `parent_node_id` and `adjectiveBitmap` columns, never content. It is
ordered by id with ASCII letters folded to lower case, then by the stored
bytes, and never by `eventTime` or content. Both ports return the same list.
Admission is not applied: every live drawer is returned, and the caller
admits. An absent or empty room returns an empty list. A drawer row the read
cannot decode (its `id`, `parent_node_id` or `adjectiveBitmap` unreadable) is
skipped, in both ports: it is not returned and is not an error, and the call
logs the number of skipped rows once, as B-21a does. The return shape does
not change. Such a row is never repaired; recall, subject work and fact
extraction already never see it, and failing the read would hold that room's
topics duty forever. Status: the corrupt-row skip is in LocusKit's
fix-forward, not yet on develop.

**B-12 (frame-aware by-id load):** `getDrawers(ids:matchingFrame:hydrationLevel:)`
(Swift) / `get_drawers_matching_frame(ids, frame)` (Rust) is an O(candidates)
by-id load that applies the frame's filter chain through the SAME
`BitmapEvaluator` pipeline `recall` uses, so the returned `admissible` set is
exactly the frame-filtered subset of `ids`, with the default insertions of B-4
(implied `currentlyBelieve`/`trustworthy`/sensitivity ceiling, NO confirmation
default; see B-4) and tombstone exclusion applied identically. A frame override (e.g.
`.usedToBelieve`) admits the corresponding non-active drawers, just as it does
on the full `recall` path. The result also reports `loadedIDs` (Swift) /
`loaded_ids` (Rust): every id whose row physically loaded, REGARDLESS of the
frame filter. This is the contract that lets a caller gate a drop on load
success: an id that loaded but is absent from `admissible` failed the frame
filter (drop it); an id absent from `loadedIDs` did not load (a transient or
partial read) and must be degraded gracefully, never dropped. The
GLK RecallDirector uses this to build its corpus/vector hydration `drawerIndex`
so a withdrawn drawer is dropped from default recall but surfaces under a
`.usedToBelieve` frame: identical to the Rust recall path whose `drawer_index`
is derived from a frame-filtered `estate.recall(frame)` scan.

Both ports load the rows through the batched by-id load at a hydration level
(`DrawerStore.getDrawers(ids:hydrationLevel:)` / `get_drawers_at`, 3.39.0): one
`IN` query per 900 distinct spellings (each id is expanded to its spellings
first, § ID binding); at `structured` and `bitmapOnly` the read
projects every drawer column except `content`, so the body never leaves
storage and the row carries an empty body; at `full` every column is read.
The level is the caller's (Swift: the `hydrationLevel` argument; Rust: the
frame's `hydration_level`), except that a filter chain holding a content
predicate loads at `full`, so the predicate is evaluated against the real body
before anything is cleared. At a `bitmapOnly` level the admitted rows have
their body cleared after evaluation in both ports (B-6; 3.40.0), so a content
predicate that forced the `full` load never returns a body to a `bitmapOnly`
caller. Tombstoned rows load unfiltered; the evaluator excludes them.

**B-12a (batched active-tunnel read by kind and direction, 3.38.0):**
`activeTunnels(kinds:touching:direction:)` / `active_tunnels_touching`
returns, in one call, the active tunnels of any kind in `kinds` with a drawer
endpoint in the touching list on the side `TunnelReadDirection` names
(`outgoing`: the drawer is the source; `incoming`: the target; `both`:
either). Active is three store predicates, never an in-memory filter, in both
ports: `tombstonedAt IS NULL`, lifecycle bits 3–5 of `operationalBitmap` zero,
and the retirement bit 13 clear. The kind term leads every statement so the
compound `(kind_id, sourceDrawerId)` / `(kind_id, targetDrawerId)` indexes
serve it; drawer ids go as an OR of equalities, 128 terms per statement, counted after
each id is expanded to its spellings (§ ID binding) and the expanded list is
deduplicated; `both` is
one statement per endpoint column, never an OR across the two columns. A
tunnel matched more than once, in one chunk or across chunks, appears once. Drawer ids compare
case-insensitively, as B-11b's id reads do (3.41.0): each requested id is
asked in both UUID spellings, lowercase (Rust-authored estates) and uppercase
(Swift-authored), so either spelling reaches the tunnels the estate stored in
the other, and the returned tunnels keep their endpoints' stored spelling. A
caller (the GLK chain walk, the composed-recall door) passes its ids as it
holds them and never resolves the stored spelling first. The result is
ordered by `filedAt` ascending, then tunnel id ascending, across the whole
result. Empty
`kinds` or an empty touching list reads nothing. `TunnelReadDirection` is a
read parameter, distinct from the stored `TunnelDirection` axis.

**B-16 (GLK content-source projection):** GLK projects the existing Drawer
read/capture/mutation lifecycle into CorpusKit's `CorpusContentSource` contract.
The projection exposes canonical id, current content, revision/digest metadata,
and an incremental cursor without transferring ownership. Corpus indexing and
recall results remain keyed by `Drawer.id`; LocusKit never imports CorpusKit or
writes CorpusKit tables.

**B-17 (federation identity opt-out):** `Estate.open` establishes the
estate's Ed25519 federation identity on a federating first open. The
federation posture is declared per open by the caller, never read from the
environment: the host decides it from the estate catalog record (a
registered estate federates; a transient estate does not). A
non-federating open performs the identity step not at all: no keypair is
generated, the identity key store is never touched in either direction,
and no public key is written to the manifest. Grant issuance on a
non-federating instance throws at the signing step; every other estate
capability is unaffected. The declaration governs only the open it is
passed to: an estate opened later with a federating posture mints then.
The private half of the federation identity is never in the manifest and
never in the estate database. The manifest holds only the public half
(`ed25519_public_key`, base64 STANDARD of 32 bytes). The private half is held
by an identity key store keyed by estate UUID (R-219).

Rust custody. `FileEstateIdentityKeyStore` (`estate_identity_key_store/file_estate_identity_key_store.rs`)
keeps one file per estate, `<identity folder>/<estate UUID, lowercase
hyphenated>.key`, holding exactly 32 bytes: the Ed25519 seed. The host passes
the identity folder with a federating open; LocusKit never derives the folder.
A federating open of a durable backend with no folder is an error
(`IdentityFolderRequired`). A federating open of an in-memory backend uses
`InMemoryEstateIdentityKeyStore`; a folder passed with it is ignored.

- Store: publishing is atomic. The seed is written to a temp file in the
  identity folder named `.<estate UUID>.key.<16 lowercase hex>.tmp`, created by
  an exclusive create at mode 0600 and fsynced. The temp is then published as
  `<estate UUID>.key` by a hard link, which never replaces an existing file:
  `EEXIST` surfaces as `IdentityKeyExists`, and an existing key is never
  overwritten. The temp is unlinked; the folder is fsynced on Unix only
  (no folder fsync on Windows). Exclusivity on the key name comes from the
  link. A reader never sees a short `<estate UUID>.key`. A failed write before
  the hard link leaves no key file, so the next federating open mints. If the
  hard link succeeds but unlinking the temp or fsyncing the folder then fails,
  the store returns an error with the full key already live at
  `<estate UUID>.key`, so the federating open fails; the next federating open
  finds that stored key and, because the manifest has no public key yet,
  adopts it and writes its public half rather than minting a new key (a stored
  key is adopted, never re-minted or overwritten). Only the temp-then-hard-link
  publish is shared with ESTATEENCRYPTION_SPEC § 8.3; the identity key store has
  no exclusive-create fallback. If the folder's filesystem cannot hold a hard
  link, the store fails with `IdentityKeyStore`, so the federating open fails.
- Folder: created at mode 0700 when absent, as a leaf only (a missing parent
  is an error). An existing folder is refused when it is a symbolic link, is
  not a directory, or has any group or other permission bit set. On Windows
  there are no mode bits; the file inherits the folder ACL.
- Load: never creates anything. An absent folder or file reads as absent. The
  file is opened `O_NOFOLLOW` and nonblocking; `lstat` taken before the open
  and `fstat` after it must agree on device and inode, and the entry must be a
  regular file; its length must be exactly 32. Any other entry is refused.
  Load reads only `<estate UUID>.key`; a temp is never read.
- Delete: removes the key file, and also removes any temp of this estate that a
  crash left behind. An absent key file is not an error. The key entry and
  every matching temp are inspected before any deletion; a non-regular key
  entry or temp (including a directory or symbolic link) is refused with
  `IdentityKeyStore`, and nothing is removed.
- No backup: the key is written to no second location. The key is never
  logged, and no error message carries key bytes.
- Host: a host that passes an identity folder passes one whose parent the user
  owns. The folder checks above guard only the folder itself, not its
  ancestors, so a writer to the parent could swap the folder.

Swift custody: the Keychain store and the in-memory store
(`EstateIdentityKeyStore.swift`). Both refuse to overwrite: a duplicate throws
`identityKeyExists`.

Identity step (both ports, identical logic). A frozen open or a non-federating
open skips the step entirely and makes zero store calls.

- Manifest public key present: load the stored key. No stored key gives state
  Absent. A stored key whose public half differs from the manifest gives state
  Mismatch. Otherwise the key is loaded. Open never re-mints and never writes
  the manifest.
- Manifest public key absent (first federating open): a stored key is adopted
  and its public half written to the manifest; the stored bytes are unchanged.
  With no stored key, the open mints, stores the private key durably, and only
  then writes the public half to the manifest. A store failure aborts the open
  before any manifest write. A manifest write that fails after the store leaves
  a stored key, which the next federating open adopts, so no dead public key
  is left behind.
- Race on a first federating open: the store refuses with `IdentityKeyExists`
  because another opener published a key first. The open reloads the store,
  adopts the key it finds, and publishes that key's public half. If the reload
  returns nothing, the open fails with `IdentityKeyUnavailable` (reason
  `Absent`) before any public key is written. Contrast a manifest that already
  holds a public key with no stored key: there the estate opens and only
  signing throws.
- A refused or unreadable store entry on a federating open fails the open. It
  is not treated as absent.

Signing. Rust `Estate::signing_key()` and Swift `Estate.signingKey()` return
the loaded key or throw `IdentityKeyUnavailable` with reason `NotFederating`,
`Absent`, or `Mismatch`. A `Mismatch` estate opens but never signs; its error
names both public keys. An `Absent` estate opens but does not sign.

Posture. Rust takes the open posture as `IdentityPosture` (`Off`,
`Federating { identity_folder }`, `FederatingWithStore`). Swift keeps the
`federate:` and `identityKeyStore:` parameters. The posture type is Rust-only,
an R-14 asymmetry noted in LOCUSKIT_INTERFACE.

## § 6: Error model (conceptual)

| Category | Trigger | Recovery posture |
|---|---|---|
| `LocusKitError.databaseUnavailable` / `.sqliteError` | a cause that is not a storage call (no storage attached, a poisoned lock, a backend that does not implement a call, a LocusKit transaction block that produced no result, a frozen drawer store open of an estate with no persisted identity: `"frozen estate has no persisted identity"`, both ports; `Estate.open` wraps it as `EstateError.substrateUnavailable`), or a SQLite call returns non-OK (`sqliteError`) | surface; carries the verbatim `sqlite3_errmsg` for logging |
| Rust `LocusKitError::Storage` / Swift's thrown `StorageError` | a PersistenceKit storage call fails | surface typed: the caller reads the `StorageError` case (`poolExhausted` is contention, `backendUnavailable` is unavailable, `transactionConflict` is a storage conflict). A LocusKit verb that returns `LocusKitError` never reports a gate refusal as this error: it is `invalidContent` or `disciplineViolation` (below). Rust's `StorageResult` surfaces (`fact_source_regrade::apply` at the inbound sync seam, `backfill_lax` / `backfill_accepted` in the upgrade) report a fact re-grade refusal as `StorageError::ConstraintViolation` (`"fact re-grade rejected for <id>: …"`), where Swift throws `invalidContent` with that text; Rust Display text `DatabaseUnavailable: <storage error text>` |
| `LocusKitError.invalidContent` | a capture/verb slot violates a non-empty or content rule; or the gate refuses a direct `mutate` / `mutateState` (`"state mutation rejected by gate: …"`), a field write (adjective, operational, provenance; I-22 included: `"<column> mutation rejected by gate: …"`), a lattice reanchor, guarded or not (`"reanchor rejected by gate: …"`), a guarded lattice reanchor whose validation returns false (`"reanchor source or accepted result changed"`; a row missing in its transaction is `drawerNotFound`), a Rust `reanchor_gated` whose row changed after its placement read (`"reanchor source changed while its placement was resolved"`, Rust only), a tunnel insert the gate refuses (`"Tunnel capture rejected by gate: …"`) or whose bitmap holds a bit no declared field owns (`"Tunnel bitmap contains undeclared fields"`), a tunnel unretire whose id matches more than one live row (`"Tunnel id <id> matches <n> live rows"`), or a KG fact re-grade (`"fact re-grade rejected for <id>: …"`), refresh (`"fact refresh rejected by audit gate: …"`, the prefix `DrawerStore.factRefreshGateRefusal` / `drawer_store::FACT_REFRESH_GATE_REFUSAL`) or replacement write (`"fact replacement rejected by audit gate: …"`) | surface; the message names the violated rule and is part of the contract |
| `LocusKitError.drawerNotFound` / `.tunnelNotFound` / `.diaryEntryNotFound` / `.recallTraceItemNotFound` | a verb references an id that is absent | routine query miss; the caller decides whether it is an error |
| `LocusKitError.disciplineViolation` | a supersession whose predecessor flip the state gate refuses (a pending named prior receives the gate's text and rolls the whole transaction back with nothing written) or whose named lineage holds a pending sibling (the new drawer and named prior excluded; the capture cascade, single and batch, implicit and named, and fold-in's prior and lineage siblings; `to` superseded (16); R-231 item 1), a `revive` the guard refuses, a forbidden bitmap combination refused by the standalone `ForbiddenCombinationValidator` / `forbidden_combination_validator` (I-3), an expunge of a drawer that was ever accepted (S-3), or an illegal transition refused by `DrawerStateValidator.validate` / `drawer_state_validator::validate`. A direct `mutate` the state gate refuses is `invalidContent("state mutation rejected by gate: …")`, and a gate-refused field write is `invalidContent("<column> mutation rejected by gate: …")`, not this | surface; names the rule (carries `from`/`to` State raw values) |
| `LocusKitError.schemaTooNew` | on-disk schema version newer than this build | surface; reserved for the migration workflow, not thrown at this revision |
| `LocusKitError.corruptStoredValue` | a stored TEXT value in a required column (e.g. `drawers.lineageID`, a `.timestamp` column, or the manifest `estate_uuid`) is present but cannot be parsed to its declared type | surface fail-loud; never substitutes a default (random UUID, epoch-0 date, node 0). An ABSENT value (legitimate fresh state) is distinct and does NOT throw: only a present-but-unparseable value is corruption |
| `LocusKitError.notSupported` | a verb targets a feature not implemented in this revision | surface; distinguishes "code missing" from "data missing" (`*NotFound`) |
| `LocusKitError.hlcCounterExhausted` (Rust `HlcCounterExhausted`) | a verb draws a stamp from an exhausted HLC generator, the estate clock or the node store's, at (`Int64.max`, `Int32.max`) (R-295) | surface; no stamp is made up and nothing is written |
| `EstateError.emptyOwnerIdentifier` | `OwnerCredentials.ownerIdentifier` is empty | surface before any storage call: structurally distinct from a substrate fault |
| `EstateError.substrateUnavailable` | the store could not be opened or created | surface; wraps the underlying diagnostic |
| Rust `EstateError::Storage` / Swift's thrown `StorageError` | `meta` / `set_meta` (Swift `meta(key:)` / `setMeta(key:value:)`): the store fails with a PersistenceKit storage error | surface typed: the caller reads the `StorageError` case, as for `LocusKitError::Storage` above. Any other failure in those two calls is `substrateUnavailable`. Display text is the storage error's own |
| `EstateError.manifestMismatch` | a manifest value (notably `bitmap_layout_version`) is incompatible (I-9) | surface; requires a migration before the estate can be read |

All categories are programmer/protocol or substrate-fault conditions, not
silent fallbacks. `EstateError` is the estate-lifecycle surface;
`LocusKitError` is the substrate/verb surface. `EstateError` text is the same in
both ports for every case with a Rust/Swift twin (the texts are listed in
LOCUSKIT_INTERFACE.md § 4, "Message texts"); `keychainError` is Swift-only, and
`IdentityKeyStore` and `IdentityFolderRequired` are Rust-only.

## § 7: Conformance requirements

**C-1 (bitmap round-trip):** for every noun, encoding a set of named
adjective/operational/provenance axis values and decoding them through the
computed accessors returns the original values; an unrecognised adjective raw
decodes fail closed, not to the neutral case (3.85.0, § B-8c: `State.rejected`,
`Trust.ambient`, `AdjectiveSensitivity.secret`, `AdjectiveExportability.private_`).
The operational and provenance axes keep their neutral case (e.g.
`CaptureChannel.typed`), and the provenance `Sensitivity` also has a fail-closed decode for gates (§ B-8c) while its computed accessor keeps the neutral case, except the tunnel lifecycle (bits 3-5), which decodes an undeclared raw as `TunnelLifecycle.withdrawn` (3.90.0, § B-8c). No accessor is partial.

**C-2 (capture invariants I-3/I-4/I-5):** `capture` stores `content`
verbatim, rejects empty `embeddingModelID` and empty `udcCode`, and stamps a
fresh `lineageID` when none is supplied; a matching live `lineageID` selects
one predecessor by `filedAt` DESC, `id` DESC (state < 3: active, pending or
contested; pending is refused with nothing written) and fires the supersession
cascade in one source transaction (B-2). A named predecessor (`priorID`,
3.92.0) fires it for that predecessor, accepted included, and every active or
contested lineage sibling; a pending lineage sibling (new drawer and named
prior excluded) refuses before any write. A pending named prior is refused by
the state gate with its text (R-231 item 1); the whole transaction rolls back
and nothing is written. Another accepted row stays (R-204). The successor inherits the named predecessor's
lineage when none is supplied. Single and batch capture write exactly one
`supersedes` tunnel per flip and no other outgoing `supersedes` tunnel from
the new drawer (R-209 item 1).

**C-3 (recall pipeline):** the filter chain evaluates as conjunction with the
documented default-filter insertion (B-4, B-4.1); pruning never drops a
surviving container (B-7); the paged stream honours the page/`isLast`/hydration
contract (B-5, B-6). The sensitivity default must be `.sensitivityAtMost(.elevated)`
(not `.normal`); see B-4.1 for the tier rationale and the explicit-override
suppression rule.

**C-4 (audit append-only + reconstruction):** every state mutation writes
its audit row in the mutation's transaction (I-8); `bitmapState` reconstructs
past state by HLC-keyed forward-fold via `AuditLogFold.projectStateAt` (B-9);
the audit log rejects non-INSERT writes at the storage level.

**C-5 (manifest gate):** `Estate.open` admits storage only when
`bitmap_layout_version` equals `expectedBitmapLayoutVersion`, otherwise
throws `manifestMismatch`; `open`/`create` reject an empty owner identifier
before touching storage (I-9, error model).

**C-6 (determinism):** running any verb twice with identical inputs and the
same injected `now` produces identical stored rows and audit deltas; no
engine reads the system clock internally (I-6). For the capture family
(§ B-1, the capture clock; § B-1a; the tunnel capture) this holds subject to
the HLC qualification in § B-1: an HLC already advanced past `now` is not
rewound. The Swift verbs recall, withdraw, mutate, reanchor and
captureDatasetHandle take a required `now` (I-6), so every Swift call is inside C-6.
The Rust verbs and the `_at` source writes named in I-6 take `now: i64` and have no
clockless form, so every Rust call to them is inside C-6 too.

**C-7 (cross-port, I-11):** the Swift and Rust version produce identical
value-level results for C-1…C-4 and C-6 against shared behaviour, allowing
for the documented surface gap (§ 8). A value-level divergence fails the
conformance gate.

**C-8 (GLK shared-content composition):** the GLK adapter conformance fixture
must prove that capture/change/delete are observed under the original
`Drawer.id`, that Corpus recall returns that same id, and that indexing creates
no second verbatim-content row. The fixture runs against both ports.

## § 8: Out of scope

- The `Storage` protocol, SQLite dialect, triggers as a mechanism →
  `PERSISTENCEKIT_SPEC.md`.
- Fingerprint / SimHash / count-fold math → `SUBSTRATETYPES_SPEC.md`; the
  Hamming kernels → `SUBSTRATEKERNEL_SPEC.md`.
- The FDC classification encoder → `FDC_ENCODER_CANONICAL.md`.
- Vector embeddings and ANN recall → `SYNAPSEKIT_SPEC.md`.
  Relevance-ranked recall is a GLK-level operation delivered through
  NeuronKit/HybridRecall on top of SynapseKit; LocusKit's `Ordering` enum
  does not include a relevance case because LocusKit has no scoring signal.
  Callers that need relevance ordering must use GLK RecallDirector.
- N-estate coordination, grants, cross-estate recall, branches, the Brain
  layer → `GENIUSLOCUSKIT_SPEC.md`.
- Hybrid recall, dreaming, maintenance, reward sweeps → NeuronKit.
- The ARIA grammar the verbs realise → `ARIALEXICONLIB_SPEC.md`.

**Cross-version shape contract (I-11).** The Swift and Rust versions realise
the same contract with different host shapes:

- **Concurrency.** Swift verbs and stores are `actor`-isolated and `async`;
  the Rust version is synchronous (`pub fn ... -> Result<...>`), serialising
  access through the backend's internal mutex.
- **Time.** The capture family takes the caller's instant as a required `now`
  in both ports (§ B-1, the capture clock): Swift `capture(_:now:)` and
  `captureBatch(_:now:)` take a `Date`, and Rust `capture`, `capture_batch` and
  `capture_tunnel` take `now: i64`, so the clock read is pushed to the caller.
  The Swift verbs, including recall, withdraw, mutate, reanchor and
  captureDatasetHandle, take a required `now` and thread it down (I-6). The Rust
  verbs take `now: i64` as an explicit parameter, a stricter realisation of the same
  determinism rule; neither they nor the `_at` source writes named in I-6 have a clockless form.
- **Store backends.** The Swift `DrawerStore` is a concrete actor over any
  injected `Storage`; the Rust version realises the same store contract
  through a `DrawerStore` trait. Both legs are conformance-gated to identical
  value-level results. The Rust version also surfaces helper shapes the Swift
  version keeps internal (`BitmapAuditPair`, `RoomBundle`, `RoomLevelEntry`).
  The Rust trait carries `withdraw_kg_fact`
  (mirroring the Swift `withdrawKGFact` present on the actor); both
  now accept `changedBy`/`changed_by` (non-empty string) and
  `reason`/`reason` (optional string). Both route through
  `AuditGate.admit` / `audit_gate::admit` with verb `Retract`, emitting
  a sealed audit row in the same transaction as the bitmap update
  (adjective bits 0-5 set to `State.withdrawn` raw value 18).
  The trait default returns `DatabaseUnavailable` so existing
  implementations are not broken: only `DrawerStoreCore` carries the
  live bitmap update and audit-emission logic.
  Most empty-success reads default fail-loud
  (`DatabaseUnavailable`). Two reads (`all_drawers` and
  `room_level_fingerprints`) instead carry NO default at all: per the SDK
  compile-enforcement ruling, a backend that forgets a corpus-scan /
  container-fingerprint read must fail to COMPILE rather than fail loud at
  runtime, matching the Swift surface where both are bare actor members.
  Because the durable newtypes
  (`SqliteDrawerStore`, `PostgresDrawerStore`) hand-forward each method to
  their inner `DrawerStoreCore` with no `Deref`, every such method MUST be
  explicitly forwarded; for the fail-loud-default reads an omitted forward
  inherits the default and hard-errors on a real estate, and for the two
  compile-required reads an omitted implementation is a build error. The
  newtype-forwarding contract is therefore an invariant: no durable-backend
  read method may inherit a trait default (and the two compile-required reads
  have no default to inherit).
  The Swift leg has no trait-default mechanism (`DrawerStore` is one concrete
  actor implementing every method directly), so this fail-loud-default posture
  is structurally Rust-only; Swift reaches the same durable behaviour by
  implementing every method against its injected `Storage`.

- **KG-fact active filter, single authoritative definition.** The active KGFact
  recall paths (`allKGFacts()` / `all_kg_facts`, `kgFacts(forDrawerID:)` /
  `kg_facts_for_drawer`, and the GLK `recallKGFacts` / `recall_kg_facts`
  pass-throughs) return the **RowState Cluster-A** set, the
  currently-believed states `active`/`pending`/`contested`/`accepted`.
  The `g_state_cluster` generated column stores the raw 6-bit RowState
  (`adjectiveBitmap & 0x3F`, 0–63), and the active predicate is the
  membership `g_state_cluster IN (0, 1, 2, 3)`, built in both ports from one
  declared set (`DeclaredStateRaws.membership(_:_:)` over
  `DeclaredStateRaws.currentlyBelieved`, Rust `declared_state_raws::membership`
  over `CURRENTLY_BELIEVED`), never a hand-rolled literal. It is not a
  comparison with the Cluster-B floor 16: `< 16` admits the undeclared raws
  4-15, which the typed accessor reads as `.rejected` (§ 5, Liveness). Both
  ports and every backend (the SQL `IN` predicate and the in-memory
  `StoragePredicate` `In` evaluation) classify identically. The retired/historical (Cluster B, 16+)
  and terminal (Cluster C, 32+) states are excluded from active recall but
  remain visible through `allKGFactsIncludingRetired` / the
  `moot_fact_timeline` path.

- **KG-fact adjective axes: full Drawer parity.** `KGFact` shares the
  four-axis adjective-bitmap encoding with `Drawer` (cookbook §2.3 / §5.5)
  and exposes all four axes as computed accessors in both ports: `state`
  (bits 0–5), `adjectiveSensitivity` / `adjective_sensitivity` (bits 6–11),
  `exportability` (bits 12–17), and `trust` (bits 18–23). Each decodes a
  6-bit field with the same fail-closed fallback as the corresponding
  `Drawer` accessor (3.85.0, § B-8c: `.rejected` / `.secret` / `.private_` /
  `.ambient` for an unrecognised raw), so a fact and its source drawer give the same typed
  reading of an undeclared raw. The recall filters read the raw bits; for an undeclared raw none admits a row this reading would exclude, and the exact filters and `trustAtMost(.ambient)` can be stricter (§ B-8c). Conformance: a
  shared-bitmap vector setting a distinct non-default value on each axis
  asserts every accessor reads only its own field (no mask/shift cross-talk),
  pinned in both `kg_fact/tests.rs` and `KGFactTests+AdjectiveAccessors.swift`.

These are *shape* differences; the value-level results that C-7 gates are
required to agree.

## § 9: Verb-noun acceptance

The nine verbs are not uniformly legal on every noun. Legality is defined by
the acceptance matrix (`AriaLexiconLib.Acceptance`, architecture spec § 7.2),
which is data so a conformance harness checks both ports agree:

| Noun | Accepts |
|---|---|
| `Drawer` | capture, reanchor, mutate, withdraw, expunge, recall |
| `Tunnel` | capture, mutate, withdraw, expunge, recall |
| `KGFact` | mutate, withdraw, expunge, recall |
| `DiaryEntry` | recall |
| `Proposal` | mutate, withdraw, expunge, recall |
| `Association` | mutate, expunge, recall |
| `LearnedReference` | learn, mutate, withdraw, expunge, recall |
| `Vector` | (none: substrate-managed, not verb-addressable) |

- `mutate` carries the `MutationKind` axis with nine implemented cases:
  - **Confirmation axis**: `confirm`: writes `userConfirmed` to provenance
    bits 18–23.
  - **State axis**: `reject` (→ rejected), `contest` (→ contested; a fact
    also moves from accepted to contested when its source's access tightens,
    which no verb does: § FACT_SOURCE_REGRADE),
    `resolve` (contested → active; guard: only from contested), `accept`
    (→ accepted; guard: the S-1 accept floor, trust raw 3, 4 or 5 (canonical, derived, proposed) per cookbook §9.5 and §2.6; a raw 0-2, 6 or 7-63 is refused as `invalidContent` with the accept refusal text `accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)`, and the row is left byte-identical (3.86.0)),
    `supersede` (→ superseded, from active, contested or accepted; pending is
    refused by the lifecycle table, R-150 item 1, SubstrateLib 2.4.0, 3.91.0), `revive` (historical Cluster-B → active per
    §9.3). `revive` restores any terminal-but-recoverable state to active:
    `decayed`, `withdrawn`, and `expired` revive unconditionally; `superseded`
    revives only when no living successor (a Cluster-A row sharing the
    `lineageID`) holds the lineage head. Its living-successor read selects one
    row by `filedAt` DESC, `id` DESC, as implicit capture does, on every backend
    and in both ports. If a living successor exists, the guard raises
    `disciplineViolation` naming the lineage conflict, because two active
    rows at one lineage position is a domain contradiction (§ B-2). Live
    (Cluster-A) and terminal (`rejected`/`tombstoned`) states refuse with a
    named `disciplineViolation`, never `notSupported`. The automaton
    (SubstrateLib `RowStateAutomaton`) legalizes all four Cluster-B → active
    transitions via `.observe`; the superseded lineage rule is enforced one
    layer up in LocusKit's revive guard, which has store access.

    An accepted row whose trust is outside {3, 4, 5} (raws 0-2, 6 and 7-63), from before the floor or from a peer, stays readable and can leave accepted (contest, supersede, retract, decay; never expunged while accepted, S-3); every write that keeps it accepted is refused by S-1 until a write moves its trust into 3-5.

  - **Adjective axis**: `correctSensitivity(AdjectiveSensitivity)`: rewrites
    bits 6–11; `correctTrust(Trust)`: rewrites bits 18–23;
    `correctExportability(AdjectiveExportability)`: rewrites bits 12–17
    (cookbook §2.3, 6-bit scale-gapped field; raw 0 = `.private_`, raw 32 =
    `.public_`). This is the only post-capture write path for the exportability
    axis: a drawer is born private by default and is promoted or demoted via
    this mutation. `filter:exportable` recall returns drawers whose bits 12–17
    equal raw 32 (`.public_`). A correction that changes its field re-grades the
    drawer's facts in the same transaction (§ FACT_SOURCE_REGRADE); one that
    names the value an active drawer already holds writes nothing. On a drawer
    in any other state (pending, contested, accepted, withdrawn, superseded,
    tombstoned and the rest) the correction path refuses it, whatever the value,
    before `AuditGate.admit`, with `disciplineViolation(from:to:reason:)` (`from`
    and `to` both the drawer's state raw; reason "adjective correction refused:
    the drawer is not active"). Nothing is written: no drawer row, no audit
    event, nothing for sync (6.3.0, S-40).
  - Every admitted case routes through `DrawerStore.mutateState` or
    `DrawerStore.mutateAdjective`, which validate via `AuditGate.admit` and
    append one sealed `AuditEvent` atomically. A refused or no-op correction
    does not reach the gate.

**the data-movement contract Decision 2: Privacy-tier mapping on the sensitivity axis:**
The the data-movement contract three-tier model maps onto the existing four-value
`AdjectiveSensitivity` axis without adding new bits or schema changes.
The normative mapping is:

| `AdjectiveSensitivity` | Raw | the data-movement contract tier | Bulk-channel rule |
|---|---|---|---|
| `.normal` | 0 | Normal | Free bulk export |
| `.elevated` | 16 | Normal | Free bulk export |
| `.restricted` | 32 | Private | Bulk requires owner-held key (v1.0 gold) |
| `.secret` | 48 | Secret | Never rides bulk channels |

Three computed predicates on `AdjectiveSensitivity` encode this mapping
(Swift: `var isBulkExportable: Bool`, `var requiresOwnerKeyForBulk: Bool`,
`var isExcludedFromBulk: Bool`; Rust: identical `fn` equivalents). The
predicates are mutually exclusive and collectively exhaustive: exactly
one is `true` for every variant. Cite: the data-movement contract Decision 2.
- `learn` is legal only on `LearnedReference`: it records a learned reference
  through the LRF noun substrate. `Estate.learn(_:now:)` derives the
  reference's genuine lattice anchor from its `SourceCatalogEntry` (the
  `source` slot of `LearnFrame`), catalogs the source durably in
  `source_catalog` if not already present, and persists a `LearnedReference`.
  It fails loud (`invalidContent`) only on a genuinely invalid input: an
  empty reference handle. No sentinel anchor is ever fabricated.
- `propose` and `associate` are `Estate` verb methods in both ports (Swift
  `Estate.propose(_:now:)` / `Estate.associate(_:now:)`, Rust
  `Estate::propose` / `Estate::associate`); they write through the `Proposal`
  and `Association` noun stores.
- `associate` never strengthens an association. After validating its endpoints,
  it builds a new active `Association` (fresh id, operational and provenance
  bitmaps 0) and attempts to insert it. When a row with the same natural key (source wing, room and drawer id;
  target wing, room and drawer id; label) already exists, the insert is a
  no-op: the existing row is left unchanged, and the returned value carries
  an id that was not stored. `AssociateFrame.weight` is accepted and not
  stored, so no signal source is recorded either (operational bits 0-11,
  `signal_sources_seen`, stay 0).
- `propose` stamps genuine provenance: `Estate.propose(_:now:)` writes all
  five proposal operational axes (cookbook §2.4) into the proposal's
  `operationalBitmap`: `ProposalKind` (bits 0–5) and `ProposalTargetObjectType`
  `.drawer` (bits 6–11) from the verb, plus the three provenance axes
  `ProposalConfirmationSource` (bits 12–17), `ProposalGeneratedByClass`
  (bits 18–23), and `ProposalConfidenceBucket` (bits 24–29) supplied through
  `ProposeFrame.confirmation` / `.generatedBy` / `.confidence`. These windows
  are no longer hard-zeroed: a daemon-emitted proposal can record its true
  producer class and confidence rather than inheriting the raw-0 fallback
  (`.human` / `.dreamingDaemon` / `.null`). Those raw-0 values remain the
  frame defaults, so a frame that leaves the provenance slots unset produces
  a byte-identical operational bitmap to the pre-wiring behaviour. The bit
  windows match the `confirmationSource` / `generatedByClass` /
  `confidenceBucket` read accessors exactly (round-trip + default-byte-identity
  conformance-gated, both ports).
- A verb applied to a noun outside its accepted set is rejected by the
  acceptance check before any storage call.

---

## § 10: Self-report telemetry

The drawer store (Swift `DrawerStore`; Rust `DrawerStoreCore`, in
`drawer_store_inmemory/drawer_store_core.rs`, which the SQLite, PostgreSQL and in-memory stores
forward to)
emits `locuskit.*` metrics via IntellectusLib when monitoring is enabled.
Off by default (the global enabled gate is `false`); the off-path cost is
one `AtomicBool` load + branch per emit site (~1 ns, negligible).

**Design invariant:** telemetry MUST NOT affect results. Every emit site
(Swift: seventeen calls to seven emitters; Rust: fifteen calls to five emitters;
listed under *Per port* below) returns byte-identical values whether
monitoring is on or off. The emit call is
placed after the operation completes, at the operation boundary; it never
participates in the result computation path.

### Metrics emitted

| Metric name | Value | Tags | Emitted by |
|---|---|---|---|
| `locuskit.drawer.capture_latency_ms` | Wall time for the `addDrawer` round-trip (ms) | `estate=<UUID>` | `addDrawer` / `add_drawer` |
| `locuskit.drawer.capture_count` | 1.0 per successful capture | `estate=<UUID>` | `addDrawer` / `add_drawer` |
| `locuskit.drawer.query_latency_ms` | Wall time for the drawer query (ms) | `estate=<UUID>`, `query=<label>` | `drawersIn(wing:)`, `drawersIn(wing:room:)`, `allDrawers()` |
| `locuskit.drawer.query_result_count` | Drawer rows returned (f64) | `estate=<UUID>`, `query=<label>` | `drawersIn(wing:)`, `drawersIn(wing:room:)`, `allDrawers()` |
| `locuskit.kgfact.add_count` | 1.0 per successful KGFact insert | `estate=<UUID>` | `addKGFact` / `add_kg_fact` |
| `locuskit.kgfact.query_result_count` | KGFact rows returned (f64) | `estate=<UUID>`, `query=<label>` | `kgFacts(forDrawerID:)`, `allKGFacts()` |
| `locuskit.tunnel.add_count` | 1.0 per successful tunnel insert | `estate=<UUID>` | `addTunnel` / `add_tunnel`, `addTunnelAudited` / `add_tunnel_audited`; the committed batch `fileAtomicConflictProposals` / `atomic_file_conflict_proposals`, once per created tunnel |
| `locuskit.gate.admit_count` | 1.0 per capture the audit gate admits | `estate=<UUID>` | Swift gated capture only |
| `locuskit.gate.reject_count` | 1.0 per capture the audit gate refuses | `estate=<UUID>`, `reason=<violation, at most 64 characters>` | Swift gated capture only |

### Tags

- `estate`: UUID string of the estate. Every metric carries this tag so
  per-estate statistics are queryable. Tests filter by estate tag to isolate
  emissions across concurrent test suites.
- `query`: short label identifying the query variant. Present on all query
  metrics. Values: `"wing"` (`drawersIn(wing:)`), `"wing_room"`
  (`drawersIn(wing:room:)`), `"all"` (`allDrawers()`, `allKGFacts()`),
  `"drawer"` (`kgFacts(forDrawerID:)`). The full per-port label set is under
  *Per port* below.
- `reason`: on `locuskit.gate.reject_count` only (Swift), the gate's
  violation description truncated to 64 characters.

### Off-path cost

When monitoring is disabled (the default):
- Swift: `Intellectus.report(_:)` evaluates its `@autoclosure` argument
  only when `_enabled.load(ordering: .acquiring) == true`. One atomic load + branch.
  `Date().timeIntervalSince1970` reads are unconditional. The duration reads
  are also unconditional, because emitter arguments are evaluated before the
  emitter's gate runs. The query operations, in `DrawerStore+drawersIn.swift` and `DrawerStore+AllDrawers.swift`
  (`drawersIn(wing:)`, whose empty-wing early return reads both too,
  `drawersIn(wing:room:)`, and `allDrawers(hydrationLevel:limit:direction:)`,
  which `allDrawers()` delegates to), read `Date()` twice per call: a
  wall-clock `start` before the operation and a wall-clock `end` passed as an
  argument to the emitter. `captureDrawer` (reached by `addDrawer` and
  `Estate.capture`) reads monotonic uptime for `start` and `end` instead
  (S-282). `consolidateTransactionally` and `foldInTransactionally` still
  read `Date()` twice for capture latency. These reads measure
  duration only: they feed the `locuskit.*_latency_ms` values and never reach
  a result.
  The `ts` clock reads are separate. The drawer-query and KGFact-query
  metrics take `ts` from `Date()` inside the `@autoclosure` payload, so that
  clock runs only when monitoring is enabled (S-93). The KGFact-add and
  tunnel-add metrics read no clock: their `ts` is the stored noun's `filedAt`.
  The capture metrics use the threaded `now`. Disabled monitoring therefore
  skips the query and KGFact-query `ts` reads, but not the duration reads
  above.
- Rust: the `report!` macro expands to `if Intellectus::is_enabled() { … }`.
  One `AtomicBool::load(Acquire)` + branch. `Instant::now()` captures in
  `add_drawer`, `drawers_in_wing`, `all_drawers`, `all_drawers_bounded`,
  `all_drawers_bounded_projected`, `all_drawers_bounded_desc` and
  `all_drawers_bounded_projected_desc` are unconditional. The `SystemTime::now()`
  reads behind the drawer-query and KGFact-query `ts`, and the `elapsed()`
  calls for latency, sit inside each `report!` body, so disabled monitoring
  performs neither. Only the entry `Instant` capture runs.

### Parity

The Swift and Rust ports emit the same seven metric names with the same
tag keys and values. The `ts` field is epoch seconds (f64) in both ports.
The capture metrics' `ts` is the verb's threaded `now`. The KGFact-add and
tunnel-add metrics' `ts` is the inserted noun's `filedAt` (`KGFact.filedAt`
and `Tunnel.filedAt` in Swift, `filed_at` in Rust). The drawer-query and
KGFact-query metrics' `ts` is wall-clock epoch seconds read inside the
enabled-only emission body. That is the read-metric telemetry exemption under
R-139, cited in I-6. Capture latency (`locuskit.drawer.capture_latency_ms`)
uses a monotonic clock on Swift's `captureDrawer` path and Rust's capture
emitter sites (S-282). Swift consolidation and fold-in still use wall-clock
`Date` differences; query latency clocks are unchanged.
Value semantics: latency_ms is elapsed milliseconds (f64); count metrics
are f64 with integer values.

### Per port

What each port emits, read from the code. Where this differs from
*Parity* above, the code does not meet the parity contract.

**Swift** (`LocusKitTelemetry.swift`, seven emitters, nine metric names):
- `emitDrawerCapture` (capture latency and count): `captureDrawer(_:now:)`
  (the `addDrawer` / `Estate.capture` path), `consolidateTransactionally` and
  `foldInTransactionally`, one call each.
- `emitGateAdmit` / `emitGateReject` (gate admit and reject counts): the gated
  capture body, inside the capture transaction, on the gate's admit or refusal.
- `emitDrawerQuery` (query latency and result count): `drawersIn(wing:)`
  (`"wing"`), `drawersIn(wing:room:)` (`"wing_room"`),
  `allDrawers(hydrationLevel:limit:direction:)` (`"all"`).
- `emitKGFactAdd`: `addKGFact`.
- `emitKGFactQuery`: `kgFacts(forDrawerID:)` (`"drawer"`), `allKGFacts()`
  (`"all"`), `kgFacts(subjectEq:sourceDrawerIDEq:)` (`"filtered"`),
  `allKGFactsIncludingRetired()` (`"timeline"`).
- `emitTunnelAdd`: `addTunnel`, `addTunnelAudited` (after its transaction commits), and
  `fileAtomicConflictProposals`, once per created result after the batch commits (the
  one-element `fileAtomicConflictProposal` goes through it), three sites.
- `ts`: epoch seconds (`timeIntervalSince1970`) throughout. The capture
  metrics carry the call's threaded `now`; batches emit neither capture metric.
  Gate admit and reject counts carry the `now` the gated capture body was
  given: the caller's `now` on a fresh `addDrawer` capture, consolidation
  and fold-in; the successor's `filedAt` on the supersession cascade; and
  each row's `filedAt` in a batch (`captureDate ?? now`). The KG-fact add
  (`addKGFact`) and the tunnel add carry the inserted noun's `filedAt`:
  `KGFact.filedAt` and `Tunnel.filedAt`, the tunnel as stored for `addTunnel` and `addTunnelAudited`,
  and the count from `fileAtomicConflictProposals` carries the batch's `now` in
  epoch seconds, which is the `filedAt` of each created tunnel. Replay and settled
  answers emit nothing.
  The drawer-query and KGFact-query metrics read the wall clock inside the
  enabled-only autoclosure (S-93), so no sample reads it while monitoring is off.
- `StatSample.event`, kind `.capture` (noun type, row id, estate, `ts` = the
  call's `now` in epoch seconds): `Estate.capture(_:now:)` (`CaptureFrame`),
  each row of `Estate.captureBatch(_:now:)` (the batch `now` for every row), and
  `Estate.capture(_:now:)` (`TunnelCaptureFrame`).

**Rust** (`telemetry.rs`, five emitters, seven metric names; no gate admit or
reject emitter):
- `emit_drawer_capture`: `add_drawer_with_metadata` (the `add_drawer` path),
  `consolidate_transactionally` and `fold_in_transactionally`, one call each;
  the epoch-millisecond `now` is divided by 1000 in `telemetry/epoch_ms_to_secs.rs`.
- `emit_drawer_query`: `drawers_in_wing` (`"wing"`), `all_drawers` (`"all"`),
  `all_drawers_bounded` (`"all_bounded"`), `all_drawers_bounded_projected`
  (`"all_bounded_structured"`), `all_drawers_bounded_desc`
  (`"all_bounded_desc"`), `all_drawers_bounded_projected_desc`
  (`"all_bounded_structured_desc"`). `drawers_in_wing_room` emits nothing.
- `emit_kgfact_add`: `add_kg_fact`.
- `emit_kgfact_query`: `kg_facts_for_drawer` (`"drawer"`), `all_kg_facts`
  (`"all"`), `all_kg_facts_including_retired` (`"timeline"`).
- `emit_tunnel_add`: `add_tunnel`, `add_tunnel_audited` (after its transaction commits), and `atomic_file_conflict_proposals`, once
  per `Created` after the batch commits (the one-element
  `atomic_file_conflict_proposal` goes through it), three sites.
- `ts`: the capture metrics and capture events carry the call's `now`. The
  KGFact-add and tunnel-add metrics carry the inserted noun's `filed_at`. The
  batch's tunnel count carries the batch `now`, which is the `filed_at` of each
  created tunnel. Both pass through `epoch_ms_to_secs`, so the unit is epoch
  seconds. The drawer-query
  and KGFact-query metrics read `SystemTime::now()` inside each `report!` body,
  so the clock runs only when monitoring is enabled. No Rust metric passes `0.0`.
- `StatSample::event`, `EventKind::Capture` (`ts` = the call's `now` in epoch
  seconds): `Estate::capture`, each row of `Estate::capture_batch` (in input
  order, after the batch commits, `ts` = the batch `now` for every row), and
  `Estate::capture_tunnel`. A refused or rolled-back batch reports none.

---

## § 11: Temporal Read APIs

Two read-only methods on `DrawerStore` that feed substrate algorithm layers.
No schema changes: purely additive reads against existing columns.

### § 11.1 `fingerprintsCaptured(in:)` / `fingerprints_captured_in`

Returns the `Fingerprint256` of every non-tombstoned drawer whose effective
capture time falls within a closed date window, in ascending `id` order.

**Purpose:** feeds the MomentSummary OR-fold (predicate π₁: capture-time
window membership). The caller OR-reduces the returned fingerprints into a
single summary fingerprint for a temporal segment.

**Two-clock handling:** a drawer's effective capture time is
`eventTime` when present, or `filedAt` when `eventTime` is NULL. The
implementation uses an OR-predicate so both columns are checked:
`(eventTime IS NOT NULL AND eventTime IN [lower, upper])
 OR (eventTime IS NULL AND filedAt IN [lower, upper])`.

**Ordering:** ascending `id` column (TEXT UUID string, lexicographic). Both
legs agree: Swift `ORDER BY id ASC`; Rust uses the same in-memory sort key.

**Swift signature:**
```swift
public func fingerprintsCaptured(in window: ClosedRange<Date>) async throws -> [Fingerprint256]
```

**Rust signature:**
```rust
fn fingerprints_captured_in(&self, start_epoch: i64, end_epoch: i64)
    -> Result<Vec<Fingerprint256>, LocusKitError>
```

### § 11.2 `fingerprintBitSeries` / `fingerprint_bit_series`

Returns one `Bool` per time bucket (oldest bucket first): whether any
non-tombstoned drawer captured in that bucket has the requested fingerprint
bit set.

**Purpose:** feeds the FFT rhythm spectrum. The caller passes the bit-series
array to the FFT to extract a periodicity signal for a given fingerprint
feature.

**Bucket layout** (index `i` ∈ `[0, bucketCount)`):
```
lower_i = endingAt − (bucketCount − i) × bucketSeconds
upper_i = endingAt − (bucketCount − i − 1) × bucketSeconds
```
Interval: `[lower_i, upper_i)` (lower inclusive, upper exclusive) so a
capture exactly on a shared boundary belongs to the later (higher-time)
bucket. The final bucket uses `[lower, endingAt]` (inclusive on both ends).

**Bit layout:** `block0` carries bits 0–63, `block1` 64–127, `block2`
128–191, `block3` 192–255.

**Determinism:** `endingAt` / `ending_at` is always caller-supplied. Neither
leg reads system time inside the method.

**Validation:**
- `bit > 255` → `LocusKitError.invalidContent` / `LocusKitError::InvalidContent`
- `bucketSeconds < 1` → same error
- `bucketCount == 0` → returns `[]` (not an error)

**Swift signature:**
```swift
public func fingerprintBitSeries(
    bit: Int, bucketSeconds: Int, bucketCount: Int, endingAt: Date
) async throws -> [Bool]
```

**Rust signature:**
```rust
fn fingerprint_bit_series(
    &self,
    bit: usize,
    bucket_seconds: i64,
    bucket_count: usize,
    ending_at: i64,
) -> Result<Vec<bool>, LocusKitError>
```

---

## § 16: Trace-reward write verbs

### § 16.1 `markRecallTracesUsed(target:since:now:)` / `mark_recall_traces_used`

Marks every recall-trace row whose `target` field equals the supplied
drawer-id AND whose `recalledAt` timestamp is within `[since, now]` as
**used** by setting bit 0 of `operationalBitmap` (the `flagUsed` bit) and
updating `updatedAt` to `now`.

**Purpose:** feeds the dreaming daemon's reward sweep. The sweep reads
`recentRecallTraces`, maps `used → 1.0` / `unused → 0.0` per target, and
passes the signal to Bradley-Terry. Without this verb the reward pipeline
sees only 0.0 for every surfaced drawer.

**B-10a alignment:** only the ARIA boundary calls this verb, it is invoked
from the GLK pass-through `markRecallUsed` which is invoked by aria-mcp
only when a dereference verb (withdraw/update/confirm/move) acts on a
drawer-id that appears in the session-scoped surfaced-recall ledger.
Internal callers MUST NOT call `markRecallTracesUsed`.

**v1 scope:** positive-only marking; no negative marking in v1.

**Return value:** the count of rows actually updated (0 if the drawer has
never been surfaced in the given window).

**Determinism:** `now` is always caller-supplied; the method never reads the
system clock.

**Error model:** throws / returns `LocusKitError` on storage failure. A
zero-row update is not an error.

**Swift signature:**
```swift
public func markRecallTracesUsed(target: String, since: Date, now: Date) async throws -> Int
```

**Rust signature:**
```rust
fn mark_recall_traces_used(
    &self,
    target: &str,
    since: &str,
    now: &str,
) -> Result<usize, LocusKitError>
```

The Rust bounds are RFC 3339 strings; `Estate::mark_recall_traces_used`
passes them on in the millisecond form (I-7) and refuses text that is not
RFC 3339 with `InvalidContent`.

**Backend coverage:** `DrawerStoreCore` implements the method (SQL UPDATE
path for the two SQLite-backed stores; in-memory scan for
`InMemoryDrawerStore`). `SqliteDrawerStore` and `PostgresDrawerStore`
delegate to their inner `DrawerStoreCore`.

---

### § 16.2 `countRecallTraces()` / `count_recall_traces`

Returns the total number of rows in the `recall_trace` table for the
estate.

**Purpose:** estate-status reporting. aria-mcp's `moot_estate_status` tool
includes this count so operators can verify trace accumulation is occurring
and retention-prune is working.

**Error model:** throws / returns `LocusKitError` on storage failure.

**Swift signature:**
```swift
public func countRecallTraces() async throws -> Int
```

**Rust signature:**
```rust
fn count_recall_traces(&self) -> Result<usize, LocusKitError>
```

---

## § 17: Node row counts

`countNodeRows()` / `count_node_rows` is a SQL `COUNT(*)` of every row in the
`nodes` table, tombstoned rows included. `countTombstonedNodeRows()` /
`count_tombstoned_node_rows` is a `COUNT(*)` of the `nodes` rows whose
`lifecycle` is 1 (tombstoned; 0 is active; `NodeStore.tombstoneNode` /
`tombstone_node` sets 1). No row is decoded. Adding a node raises the first by
one and leaves the second; tombstoning it leaves the first and raises the
second by one.

**Purpose:** for GLK's composite topology-change signature, to see node adds
and tombstones, which produce no audit event, without reading LocusKit's table
itself.

**Both ports:** Swift `Estate` delegates to the same two methods on
`DrawerStore` (`async throws -> Int`). Rust `Estate` delegates to the
`DrawerStore` trait methods (`Result<usize, LocusKitError>`), whose defaults
fail loud with `DatabaseUnavailable` ("not implemented for this DrawerStore
impl"); `DrawerStoreCore` overrides them, and `InMemoryDrawerStore`,
`SqliteDrawerStore`, `PostgresDrawerStore` and `impl DrawerStore for Arc<dyn
DrawerStore>` forward them. Storage failure throws / returns `LocusKitError`.

---

## § 13: Dataset handle behavioral contracts

The MX-TAB-4 dataset-handle feature introduces `contentKind == .dataset` drawers
managed through the dedicated Estate extension in `DatasetHandle.swift` /
`estate_verbs.rs`. Three behavioral contracts govern this surface.

**B-13 (authorized creation seam: FDC-classifier barring):**
`contentKind == .dataset` drawers may only be created through
`Estate.captureDatasetHandle(...)` / `Estate::capture_dataset_handle(...)`. The FDC
classifier (`moot_n_fdc` / `runReclassifyFDC`) is explicitly barred from emitting
`contentKind .dataset`; dataset handles are skipped during every reclassification
sweep. The ordinary `capture(_:now:)` verb (`CaptureFrame`) does not set `contentKind` to
`.dataset`: `CaptureFrame` has no `contentKind` parameter (it predates the dataset
kind). This seam assembles the correct operational bitmap (`ContentKind.dataset` raw 7
in bits 6–11), structures the `DatasetHandleContent` JSON payload, and stamps the
sentinel `embeddingModelID = "dataset-handle"` (satisfying the non-empty invariant
I-4 while signalling to the SynapseKit encode pipeline that no embedding should be
generated). Any path other than `captureDatasetHandle` that produces a `.dataset`-kind
drawer is a conformance defect.

**B-14 (sensitivity floor: operator convention, v1):** rows appended to the backing
dataset table are expected to carry sensitivity at or below the handle drawer's
`sensitivity` tier (`AdjectiveSensitivity`). This is an operator convention in v1:
no per-row enforcement exists in the LocusKit or PersistenceKit layer at this revision.
MX-TAB-5 will add column-level row-sensitivity gating. The handle itself participates
in the normal recall pipeline under its adjective bitmap sensitivity field; individual
dataset rows stored in the PersistenceKit `DatasetStore` are not recallable through the
drawer recall pipeline and are not subject to bitmap-sensitivity filtering.

**B-15 (handle lifecycle: withdrawal vs. erase, and the expunge cascade):**
`Estate.resolveActiveDatasetHandle` / `Estate::resolve_active_dataset_handle` returns
the cluster-A (currently-believed: `active`/`pending`/`contested`/`accepted`) non-tombstoned
handle for a given `datasetId`. Withdrawal of a handle is a belief-state change only: the
backing dataset table is NOT dropped by `withdraw` or by a state-axis `mutate`. A full
erase (dropping both the handle drawer and the backing dataset table) requires routing
through GLK's expunge verb (Swift `GeniusLocusKit.expunge`, Rust
`EstateCoordinator::expunge`), which implements the erase cascade in two steps:

1. Reads the handle's `DatasetHandleContent` JSON BEFORE the storage expunge zeroes the
   blob (via `drawerById`) to extract the `datasetId`, then calls
   `DatasetStore.dropDataset(id:)` to drop the backing table.
2. After the storage expunge commits, appends a supplementary audit event recording the
   table-drop (via `appendAuditEvent` / `append_audit_event`), carrying verb
   `"datasetTableDrop"` and the `datasetId` as reason context.

`drawerById` and `appendAuditEvent` are `public extension Estate` methods consumed
exclusively by GLK in this cascade path; they are not intended for general direct use.
Direct callers that need only belief-state withdrawal use `Estate.withdraw` / the
normal verb surface.

## § 14: Subject representation behavioral contracts

The subject is a one-sentence, AI-facing summary of a drawer's content:
the second column of the canonical candidate row (ARIA_MCP_SPEC 2.0.0
§ 8: UUID · subject · best span · SSC facts · event_time · score). Schema
v12 stores it as three nullable `drawers` columns (`subject`,
`subject_pipeline_version`, `subject_at`) that are written and cleared
together; every content write NULLs them in the same statement, exactly as
it NULLs `ssc_facts`.

- **B-17 (returned, never searched):** the subject is presentation data.
  No index, no generated column, no bitmap bit, no recall filter, and no
  container-fingerprint rollup may reference it. It exists so a consuming
  AI can decide which rows are worth pursuing: it is never an input to
  ranking or matching math.
- **B-18 (length contract):** `setSubjectRepresentation` /
  `set_subject_representation` reject an empty subject or one longer than
  120 grapheme clusters (`DrawerStore.subjectLengthContract` ↔
  `SUBJECT_LENGTH_CONTRACT`; the unit is grapheme clusters, counted
  identically by Swift's `String.count` and by the Rust
  `locus_kit::drawer_store::subject_length` helper, not bytes or Unicode
  scalars). The cap keeps the candidate row's per-row cost near-uniform.
- **B-19 (atomic set):** the trio is populated by ONE UPDATE statement.
  `subject_pipeline_version` records producer provenance (e.g. `ai-v1`,
  `minillm-v1`) and is the regeneration lever; `subject_at` is the
  generation instant, passed in as a parameter (I-6 determinism: never
  read from a clock inside the store).
- **B-20 (content-write invalidation):** every write that changes or
  erases `content` NULLs the subject trio in the same statement. A subject
  must never describe content that no longer exists. Erasure paths (`expungeGated`) scrub it; dataset-content
  updates clear it for regeneration.
- **B-21 (NULL is the debt marker):** NULL `subject` on a live,
  non-empty-content drawer means "subject debt", eligible for backfill.
  `countMissingSubject(pipelineVersion:)` / `count_missing_subject`
  report the debt as NULL-subject rows plus rows whose
  `subject_pipeline_version` differs from the requested producer. A NULL
  `subject_pipeline_version` differs from every requested producer, so a
  live, non-empty-content drawer with a subject and no recorded version
  is counted as debt too. The live and non-empty-content gates are
  unchanged. A row flagged `subjectNotSubject` (bit 32, B-21a) is excluded
  from the report. There is no presence bit: the operational feature-flag
  region (bits 12–23) is fully assigned, and the NULL predicate is
  already exact.
- **B-21a (subject debt count and batch):**
  `countSubjectDebt(includingPipelines:refusedBy:)` /
  `count_subject_debt_for_producer` counts the rows that
  `subjectDebtBatch(limit:includingPipelines:refusedBy:)` /
  `subject_debt_batch_for_producer` selects from for the same pipelines and
  refusing producer: live, non-empty-content drawers with a NULL subject
  (less those the producer refused) or a subject from one of the named
  pipelines. A row the batch cannot decode (the decode fails with
  `corruptStoredValue` / `CorruptStoredValue`, or the store skips it as corrupt)
  is flagged as processed with the outcome `not subject` (Bob, 2026-12-23); any
  other decode error is thrown / returned to the caller as it is, and the batch
  flags nothing for it: `operationalBitmap` bit 32
  `subjectNotSubject` (§ operationalBitmap bit 32). The flag is the only write: the
  row's content and every other column stay as they are, and nothing repairs
  or rewrites content to make processing succeed. A flagged row is not subject
  debt for any producer. The count and the batch both exclude it in SQL
  alone, so they agree without decoding, and no count cache or decode
  paging remains. A write that changes or erases content clears the flag with
  the subject trio (B-20), so the drawer becomes debt again. The bit is in
  `clearedOnContentWrite` / `CLEARED_ON_CONTENT_WRITE` and in the inbound
  device-local drawer mask (§ INBOUND_DEVICE_LOCAL_BITS). The batch finds the
  rows the store skips by an id-only projection, and re-reads each undecodable
  candidate in a serializable transaction before flagging it. An undecodable
  row is counted until a batch flags it. A row the re-read cannot match by its
  id text is not flagged, stays counted, and the batch widens its read window
  past it. Each batch that flags rows logs their number once. `mootx01 upgrade`
  does nothing to these rows. `countMissingSubject` / `count_missing_subject`
  exclude bit 32 too. Both ports; in Rust the rule lives in `DrawerStoreCore`,
  so the InMemory, SQLite and PostgreSQL stores share it.
- **B-26 (custody event):** every subject write seals a `"setSubject"`
  audit event, actor, HLC timestamp, and the caller's note as `reason`
  (absent when no note was supplied; an absent reason is never an absent
  row), in the SAME transaction as the trio UPDATE: the column write and
  the audit append succeed or fail together. Bitmaps and lattice anchor
  are unchanged, so the event carries before == after on every value
  field. The prior subject text is deliberately not preserved: the audit
  event shape carries no text values, the subject is derived from
  `content`, and content carries its own audit trail, the custody row
  plus the content trail reconstructs the history. A write that matches
  no row (unknown id) seals nothing.

## § ENCODER_MODELS: encoder registry, span index bit, ssc_facts (schema v19)

Schema v19 (ENCODER_RERANK_CONTRACT §2, §5, §6, §12) replaces the adornment
tables and the distilled columns with three things LocusKit owns.

### The encoder registry

```text
encoder_models
  model_id        TEXT PRIMARY KEY   -- <model>-w<window_words>, e.g. minilm-l6-v2-w60
  model_version   TEXT NOT NULL      -- weights revision; a change is a re-index
  dim             INTEGER NOT NULL
  query_prefix    TEXT NOT NULL      -- "" when the card has none
  doc_prefix      TEXT NOT NULL
  pooling         TEXT NOT NULL      -- "mean" | "cls"
  tokenizer_hash  TEXT NOT NULL      -- sha256 hex of the vendored vocab file
  window_words    INTEGER NOT NULL
  overlap_divisor INTEGER NOT NULL   -- 2 = half overlap (step = window / 2)
  max_spans       INTEGER NOT NULL   -- 32
  max_sequence    INTEGER NOT NULL
  is_active       INTEGER NOT NULL DEFAULT 0
  ext             TEXT NULL
```

One row per shipped model per device; `is_active` is an Int64 bitmap whose
bit 0 marks the active row (bit 0 = active, other bits reserved, bit 63 never
assigned), and exactly one row carries bit 0 at a time. The stored 0 and 1 of
earlier estates are bit 0 alone, so the column is unchanged. The span window is part of the identity: a different window is a
different index and is never compared. `EncoderModelStore` is the only
writer: `upsert` inserts or replaces a row without touching activation;
`activate(modelID:)` makes one row active, demotes every other, and clears
bit 27 on every drawer that carries it, in one transaction, so the
span-encode duty re-encodes the whole estate under the new model; `active()`
returns the active row or nil (lexical-only recall).

### The span index bit

`operationalBitmap` bit 27 (`spanIndexed`) means "at least one encoder span
row exists in `vectors` under the ACTIVE model for this row's current
`content_hash`". It is set by the span-encode duty after a successful span
write (`setSpanIndexed`), cleared by every content write in the same
statement that changes `content` (`DrawerFeatureFlags.clearedOnContentWrite`
also clears the retained bit 19), and cleared estate-wide by
`EncoderModelStore.activate`. A clear bit IS the duty's work-item predicate:
`spanIndexDebtBatch(limit:afterDrawerID:)` returns active, non-empty drawers
whose bit is clear, ordered by id, and `countSpanIndexDebt()` is the drain's
`pending`. On SQLite the page reads the partial index `idx_drawers_span_debt_bytes`
(`tombstonedAt`, `id`) and the count `idx_drawers_span_debt_count`
(`tombstonedAt`, `operationalBitmap`), both over this predicate, so neither
reads drawers that are not owed. The count passes the predicate as
`StoragePredicate.literal` so SQLite answers it from the count index alone;
bound, it re-read `content` from every owed drawer's row. Bit 19 (`hasCurrentRepresentation`) keeps its assignment with no
writer. Bits 28 and 29 are the fact-extraction bits and bit 30 is the vault-class mark (§§ below).

**Byte-order id-paging indices.** The span-debt index above, the fact-vector-debt
index and the retired-holder index (§ below), and `idx_drawers_active_id_bytes`
(`id`, partial on `tombstonedAt IS NULL`) are declared in byte order
(`collation: .byteOrder`, Rust `IndexCollation::ByteOrder`). On PostgreSQL
PersistenceKit compares and orders Text by UTF-8 bytes (`COLLATE "C"`), which a
default-collation btree does not serve, and the primary-key index on `id` is
default-collated; so the three debt indices can serve their `id > cursor ORDER BY id`
pages, and `idx_drawers_active_id_bytes` can serve `activeDrawersAfter`,
`activeDrawersAfterStrict` and `factExtractionDebtBatch` (Rust
`active_drawers_after`, `fact_extraction_debt_batch`). On SQLite the DDL carries
no COLLATE (BINARY is byte order) and results are unchanged; without ANALYZE its
planner keeps `idx_drawers_tombstoned` for the active-drawer reads. InMemory
ignores collation. `CREATE INDEX IF NOT EXISTS` keeps a same-named index, so the
byte-order indices carry the `_bytes` suffix. The uncollated
`idx_drawers_span_debt`, `idx_kg_facts_vector_debt` and
`idx_kg_facts_vector_holders` are not declared; the v23 → v24 hop drops them
from an upgraded estate. The two `_count` indices are unchanged. PERSISTENCEKIT_SPEC B-25
(collation) and B-4 govern the collation.

### ssc_facts

`drawers.ssc_facts` (TEXT, nullable, declared beside `content_fingerprint`)
holds the grammar-v1 fact anchors of `content` as inner text without the
`(*[` `]*)` delimiters, pairs comma-separated (`kind: hobby, entity:
painting, place: brazil`). NULL when the content has no fact anchors and NULL
after every content write, which is the enrichment stage's "needs facts"
predicate. `setSSCFacts(_:for:now:)` writes or clears it (a direct column write,
no audit event, no digest bump); the BM25 document takes its tokens and the
candidate row renders it. It rides the structured hydration tier and the
`drawers` sync manifest unchanged.

### The migration hops

The ladder carries SEVEN entries: v10 → v19, v19 → v20, v20 → v21, v21 → v22,
v22 → v23, v23 → v24 and v24 → v25. A v10 estate (CE 1.0.35/1.0.37) traverses all seven; an
estate at 19, 20, 21, 22, 23 or 24 receives only the hops above it.
The v10 → v19 hop applies the deltas that survive at 19: `operationalAND` on
`container_fingerprints` (v11), the subject trio (v12), the kg_facts identity
trio (v13), `idx_drawers_filedAt` (v14), the recall_trace attribution trio
(v15), `encoder_models` and `ssc_facts` (v19). It never creates the v16–v18
adornment or distilled objects. The same hop fills the kg_facts identity of
legacy zero-bitmap facts from their source drawers (`KGFactIdentityBackfill` /
`kg_fact_identity_backfill`, ADR 0203): only a v10 estate can hold such rows,
so the backfill runs only inside this hop and a later estate never runs it.
The backfill reads each source drawer's identity through a resolver the routine
takes as a parameter: a protocol (Rust trait) LocusKit owns in its
schema-migrations target, whose implementation is VaultKit's and is joined to
the routine by the program (`mootx01 upgrade`, or an SDK developer's install
step), so LocusKit depends on no VaultKit code (ADR 0204). Stamp 19 is recorded
only after the backfill commits: a failed backfill leaves the estate at 10 and
the next upgrade runs the hop again. Status: on develop the backfill is a
separate `mootx01 upgrade` step that runs on every SQLite estate and calls
VaultKit directly. The v19 → v20 hop adds the twelve kg_facts
evidence and projection columns and creates `fact_extractor_models` (see
§ FACT_EXTRACTION below). The v20 → v21 hop adds the nullable
`kg_facts.derivation_result_id` membership marker (NULL on every existing
row). The v21 → v22 hop adds `kg_facts.template_bitmap` (see § TEMPLATE_MASK
below). The v22 → v23 hop (event time, ruling 2026-09-28) runs three
operations in order: (a) repair, `UPDATE drawers SET eventTime = filedAt WHERE
eventTime IS NULL`, so a row with no event time takes its creation time (what
the reader had always substituted; `mootx01 upgrade` counts those rows first
and logs the count, and never refuses over them); (b) `rebuildTable(drawers)`,
PersistenceKit's twelve-step SQLite rebuild that brings the existing table to
the declared layout, where `eventTime` is NOT NULL; (c)
`idx_drawers_eventTime`. After that hop no reader substitutes a saved time for
a missing event time: `drawerFromRow` / `drawer_from_row` and the
inventory-snapshot decoders treat an absent event time as a corrupt row, and
the fingerprint window reads (`fingerprintsCaptured`, `fingerprintBitSeries`)
are a plain range on `eventTime`. The v23 → v24 hop drops, in this order,
`idx_drawers_span_debt`, `idx_kg_facts_vector_debt` and
`idx_kg_facts_vector_holders` (`DROP INDEX IF EXISTS` on every backend); on a
fresh estate, which never had them, it is a no-op. The v24 → v25 hop adds
`snapshot_registry.physical_time`, `logical_count` and `node_id` (int, NOT NULL DEFAULT 0,
in that order) with three addColumn operations: the snapshot HLC at full precision
(PERSISTENCEKIT_SPEC B-28). No backfill runs: a row written before the hop reads 0 in each
column. The table's declaration stays PersistenceKit's (`SnapshotSchema.registryTable` /
`registry_table_declaration`); the hop adds the columns whether or not that declaration
lists them. A hop changes nothing where the declared layout already holds what it adds;
this one adds the columns wherever they are absent. Every hop is idempotent:
addColumn skips a present column, CREATE and addIndex DDL is IF NOT EXISTS,
dropIndex is IF EXISTS, and a rebuild of a table already at its declaration is
a no-op. CE 1.0.35 and 1.0.37 ship schema 10;
development estates written at 11–18 are moved by the SQL surgery script,
never by this ladder.
`upgradePath(storedVersion:)` / `upgrade_path` (with `SchemaUpgradePath` and
`supportedUpgradeFloor`, 10) decides BEFORE the schema opens: 0 fresh, 10 or 19–24 upgrade, 25
current, anything else refused by version. They live in the schema-migrations target, not the
library. `mootx01 upgrade` applies that gate first and skips every later step on a refusal.

**The routine.** The hops live in
LocusKit's schema-migrations target (Swift `LocusKitSchemaMigrations`, Rust crate
`locus-kit-schema-migrations` at `LocusKit/rust/schema-migrations/`), which only `mootx01 upgrade` and
GeniusLocusKit's public upgrade routine link; the LocusKit library does not depend on it (ADR 0203). LocusKit's public
upgrade routine in that target, `upgradeLocusKitSchema(storage:admission:resolveForeignKey:through:)` /
`upgrade_locus_kit_schema(storage, admission, resolver, through)`, takes PersistenceKit's `SchemaUpgradeAdmission`
(PERSISTENCEKIT_SPEC I-7, ADR 0204) and is the one way a hop runs; GeniusLocusKit's
capsules call it with the admission they were given and never call
`migrate(to: LocusKitSchema)` themselves. Its order of checks:
- The admission comes first, before any storage call. Without it the routine throws `SchemaUpgradeNotAdmitted`
  ("schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade") and changes nothing.
- `through` (default: the current version) must be a ladder version, 19 to 25, or the routine refuses with
  `notSupported("LocusKit schema upgrade target <t> is not a ladder version")`. The routine may stop at any ladder
  version.
- A stamp of 0 on a store with no tables returns an empty report. A stamp of 0 on a store with tables, or a stamp
  outside 10 and 19–25, is `notSupported("LocusKit schema <s> has no upgrade path")`.
- A stamp at or above `through` runs no hop and reads only the ledger.
- On PostgreSQL a stamp of 10 is refused before any write ("LocusKit schema 10 cannot be upgraded on PostgreSQL:
  its migrate does not join the upgrade transaction"), because the identity backfill and the 10 → 19 hop must commit
  together.

It returns `LocusKitSchemaUpgradeReport` (stored version, reached version, hops applied, and the identity backfill's
report when the 10 → 19 hop ran). The resolver is `KGFactForeignKeyResolver` /
`KGFactForeignKeyResolver` (one function: a stable source key to a lineage UUID; Rust has a blanket impl for
`Fn(&str) -> Uuid`).

**Opening.** Every opener, `open(schema:)` / `open` included, runs no hop: each goes through
`LocusKitSchema.openCurrent(_:frozen:)` / `schema::open_current(storage, frozen)`, and `LocusKitSchema.schema` /
`schema::schema()` declares the current layout only. It reads
`currentSchemaVersion(for:)` first. At 25 it opens (`openExisting` when frozen). A stored version of 0 on a store with no
user table, opened not frozen, is a fresh store, created at 25. `openCurrent` returns true only when it created a
fresh store, else false (Rust `Result<bool, LocusKitError>`); the `DrawerStore` open keys its `GLKRecallRatings`
exception on that result (ADR 0212; Status: built in both ports in LocusKit's lk-schema-migrations-firewall
(1d549f079b), not yet on develop). Any other version below 25, a
frozen open included, is
refused with `LocusKitError.migrationRequired(stored:required:)` (Rust
`LocusKitError::MigrationRequired { stored, required }`), text "LocusKit schema <stored> is older than the current
<required>; run mootx01 upgrade", and the file is left unchanged; GeniusLocusKit maps it, with
its cause, to its own `migrationRequired`. The ledger check comes first, in both ports: PersistenceKit's store-kind
and layout refusals (`notAPersistenceKitStore`, `storageLayoutRequiresMigration`) come only from the
`open(schema:)` / `openExisting(schema:)` that follows it. So a SQLite file PersistenceKit did not make, which holds
tables but no LocusKit ledger row, is refused as `migrationRequired` with stored 0, never as
`notAPersistenceKitStore`; VaultKit's vault-class backfill reports it as `frozenSchemaRequiresMigration`. Inside the upgrade,
PersistenceKit's runner refuses a stored version inside the ladder's range with
no hop starting at it (a ladder hole: 11–18 here) with `migrationFailed`, never
stamped over. Status: on develop `open(schema:)` applies the ladder, a stored
version below every hop opens by the base-CREATE convention, `LocusKitError` has
no `migrationRequired` case, and GeniusLocusKit's capsules call
`migrate(to: LocusKitSchema)`; the LocusKit firewall order makes the open refuse
and moves the capsules to the routine.

A served GLK estate reaches the current version through the estate-format
capsule chain (GENIUSLOCUSKIT_SPEC), which applies this ladder and re-stamps
the composite schema; `mootx01 upgrade` runs both.

No ledger repair (ADR 0204). An estate stamped 20 with the v10 → v19 hop never
applied came only from a development build at 11–18, which never shipped, so
LocusKit has no repair for it: the ledger repair, with PersistenceKit's
`missingLadderColumns` and `replayLadder`, is deleted in one landing set.
Status: on develop the `current` branch of `mootx01 upgrade` still probes every
column the ladder adds from v10 and replays the hops when one is missing.

### Conformance pins

- A fresh row has `ssc_facts` NULL and bit 27 clear, and is span-index debt.
- `setSSCFacts` / `setSpanIndexed` round-trip; a second `setSpanIndexed` is a
  no-op (returns 0); empty facts are refused.
- Expunge and the dataset-content patch NULL `ssc_facts` and clear bit 27 in
  the same statement as the content change.
- `activate` demotes the previous active row and clears bit 27 on exactly
  the drawers that carried it; an unregistered id is refused.
- A schema-10 SQLite file opened with the current declaration traverses every
  hop and lands at 24 with `template_bitmap`, `derivation_result_id`, `encoder_models`, `ssc_facts`, `subject`, `addedBy`,
  `operationalAND`, the recall_trace trio, the twelve kg_facts evidence and
  projection columns, and `fact_extractor_models` present, and no
  `distilled*`, `adornment` column or `adornments` / `adornment_minters`
  table; `upgradePath` refuses 11–18.
- A schema-19 or schema-20 file holding a drawer with no event time lands at
  21 with that drawer's `eventTime` equal to its `filedAt`, a dated drawer
  untouched, and an insert that omits `eventTime` refused by the constraint
  (both ports, `SchemaUpgradeTests` / `schema_upgrade_tests`).

## § FACT_EXTRACTION: fact extractor registry, kg_facts evidence and projection columns, factsExtracted bit (schema v20)

### Atomic generation publication (3.8.0; no schema change)

`DrawerStore.publishExtractedFacts` / `publish_extracted_facts` admits a completed
source generation only while the drawer is a fact-extraction source and its
exact source body and active recipe still match. Source admission, new deterministic KGFact inserts, audit-gated duplicate
retirement and setting bit 28 share one serializable transaction. Stale source
or recipe returns nil/None with no changes; an already-set bit returns zero.
New rows inherit source access metadata inside that transaction. With a
derivation context, the acceptance callback receives a `FactDerivationSourceGuard`
holding the source row's ID, content, content kind, adjective bitmap and
provenance bitmap as read inside that transaction, in both ports, so the caller
can refuse a source whose access policy changed since inference; a refusal rolls
the whole transaction back. The stored row is the fact normalized to the source
(Swift `KGFact.normalizedForSource`, Rust `KGFact::normalized_for_source`): the
source's adjective bitmap, with a superseded source's state written as active,
and its provenance bitmap. Only an active
machine fact with the same subject, predicate, object and evidence quote may be
retired by a positively accepted replacement. Omission is not retraction; an
empty pass retires nothing. Retired deterministic IDs are not resurrected.

### Identity refresh (3.35.0; no schema change)

A re-extraction that produces a claim already stored for the source keeps the
stored row (both ports).

- **Inheritance.** `DrawerStore.inheritStoredFactIdentities(_:sourceID:workKeyDigest:)` /
  `inherit_stored_fact_identities(source_id, work_key_digest, facts)` returns the facts with each
  one's id replaced by the id of the stored fact it matches. The caller (GLK's
  fact adapter) runs it on the facts as they will be staged and before anything
  keyed by their ids is built or digested, so a derivation artifact carries the
  inherited ids and a replay of the same recipe stays a replay. A stored row
  matches when it is a machine fact of the source (non-empty
  `extractionSchemaVersion`) whose binding names the publication's work key
  (`fact_derivation_bindings.work_key_digest`: the same task, semantic recipe,
  catalog, target policy and source revision, so a typed and an untyped result
  never take each other's rows), in the active cluster or withdrawn (raw 18), with the same source digest, subject,
  predicate, object and evidence quote. These compare as UTF-8 bytes in both ports: a
  precomposed and a decomposed `é` are different claims, as are the refresh's column comparisons and the
  canonical-value comparison (Swift `DrawerStore.sameText` / `sameValue`; Rust compares `String`s
  bytewise). Assignment is one to one and
  deterministic: a fact whose own id is already stored for the source keeps it;
  every other fact, in id order, takes the best unclaimed match (active before
  withdrawn, then the same UTF-8 span, then the same template mask, then the
  lower id). An active match lends its id and its history fields (`addedBy`,
  `foreignSourceKey`, `foreignRecordID`, `filedAt`); a withdrawn match lends only
  its id. Legacy unbound rows are not matched.
- **Refresh.** Publication of a fact whose id is stored, naming the same claim,
  refreshes an active-cluster machine row in place. It writes only what differs
  among: operational bits 0-12 (extractor class, assertion kind, specificity,
  confidence band) and bit 16 (which judge decided the fact, 3.52.0;
  `KGFact.extractionAxesMask` / `KGFact::EXTRACTION_AXES_MASK`),
  the extractor provider, model and version, `extractionSchemaVersion`, the four
  evidence offsets, `searchProjection`, `searchProjectionVersion`,
  `template_bitmap`, the canonical value (the context's `canonicalValues` /
  `canonical_values`), and the derivation marker and binding. It never writes the
  id, the claim, the adjective or provenance bitmap, `addedBy`, `filedAt`,
  operational bit 13, bit 14 (span vectors encode subject, predicate and object,
  which a refresh never changes), bit 15 (the review state: a refresh never
  undoes or makes a review) or bits 17-62 (bits 17-36 are the per-field filed-access floor, § FACT_SOURCE_REGRADE).
- **Audit.** Any change, the move to a new result included, appends one audit
  event through `AuditGate.admit`: verb mutate, no field writes, the prior
  operational bitmap masked to the extraction axes (bits 0-12 and 16), and the reason
  `refreshed by grounded extraction generation: result <old> -> <new>,
  confidence band <old> -> <new>, extractor <old> -> <new>` (the old result
  is the row's marker or, when the marker already names the new result, the
  stale binding a repair moves; a missing result reads `none`; the band is the raw value of bits 10-12; an extractor is
  provider, model, version and extraction schema joined by `|`), the same text in
  both ports. Actor `fact-extraction-duty` on publication, `derivation-receiver`
  on a transferred result. A row with nothing to change gets no write and no event.
- **Withdrawn rows** (raw 18) are part of the match and stay withdrawn: no field,
  binding, marker or canonical write and no event. Every other non-active row is
  likewise left as it is.
- **Omission** is still not retraction: a stored fact the new pass does not
  produce keeps its values. A bound row whose result is no longer the accepted
  one is not served (§ Accepted derivation binding), so a claim the new pass
  omits, or cuts under the confidence floor, stops being served while its row
  survives.
- **Transferred results.** `kg_facts`, bindings and canonical values sync
  append-only (CONVERGENCEKIT_SPEC I-14), so a peer's in-place refresh never
  reaches a device that already holds the row; the new result does.
  `DrawerStore.refreshTransferredFacts(sourceID:facts:context:now:acceptDerivation:)`
  / `refresh_transferred_facts` runs the receiver's acceptance callback inside one
  serializable transaction and, on `publish`, applies the same refresh to every
  artifact fact whose stored marker or binding names another result (the two
  tables arrive independently, so they can disagree; both are repaired). A
  withdrawn row and a row whose marker and binding both name the result are
  unchanged. A missing row, a different claim or a binding of another work key
  refuses the whole transaction; nil / None when the source row is gone.
  The receiver checks a transferred fact's evidence offsets, schema and extractor
  model and version against the source and the result's package (GENIUSLOCUSKIT_SPEC
  § Transferred derivations). `searchProjection`, its version, the extractor
  provider id and the template mask cannot be re-derived (the projection holds
  model-supplied aliases that are stored nowhere else), so they are taken on the
  producer's word, as they are for any synced row.

A **fact-extraction source** is a drawer that is not tombstoned and whose
state is in the active cluster (raw < 16) or is `superseded` (raw 16):
supersession preserves the evidence a source carries, while decayed,
withdrawn, expired and terminal drawers are not sources. Swift
`Drawer.isFactExtractionSource` / Rust `Drawer::is_fact_extraction_source` is
the row form; the store's SQL predicate of the same rule guards debt
enumeration, publication (both arms), the rejection mark and the rejected
count, so a superseded source that is selected can always be settled.

Debt enumeration admits only nonempty fact-extraction sources, ordered by
drawer ID with an optional exclusive `afterDrawerID` cursor. GLK
owns retry/eligibility/continuation state in QueueKit; LocusKit has no new
extraction ledger or schema version for this workflow.

Schema v20 (Fact Extraction Program) adds the evidence provenance and search
projection tier to KGFacts and the fact-extractor model registry to LocusKit.

### The twelve kg_facts columns (v19 to v20)

The v19 to v20 migration adds twelve columns to `kg_facts`. Text columns
default to the empty string; integer columns default to -1. A row that carries
the empty string defaults was written before extraction ran and is backfill
debt until `KGFactSearchProjectionBackfill` runs.

```text
evidenceQuote             TEXT NOT NULL DEFAULT ''
evidenceStart             INTEGER NOT NULL DEFAULT -1  -- Unicode-scalar start in the source
evidenceEnd               INTEGER NOT NULL DEFAULT -1  -- Unicode-scalar end, exclusive
evidenceStartUTF8Byte     INTEGER NOT NULL DEFAULT -1  -- UTF-8 byte offset start
evidenceEndUTF8Byte       INTEGER NOT NULL DEFAULT -1  -- UTF-8 byte offset end, exclusive
sourceDigest              TEXT NOT NULL DEFAULT ''     -- SHA-256 hex of the source content at extraction time
extractorProviderID       TEXT NOT NULL DEFAULT ''
extractorModelID          TEXT NOT NULL DEFAULT ''
extractorModelVersion     TEXT NOT NULL DEFAULT ''
extractionSchemaVersion   TEXT NOT NULL DEFAULT ''     -- schema revision of the extraction prompt
searchProjection          TEXT NOT NULL DEFAULT ''     -- pre-built BM25/vector search projection
searchProjectionVersion   TEXT NOT NULL DEFAULT ''     -- version token; a row without the target version is projection debt
```

`KGFact` carries these as stored fields, with defaults matching the migration
defaults so a manually filed or imported fact writes the shape it always did.

### The fact_extractor_models table

`fact_extractor_models` (created by the v19 to v20 migration) is the
registry for active and historical fact extractor configurations.

```text
recipe_id                 TEXT NOT NULL PRIMARY KEY
provider_id               TEXT NOT NULL
model_id                  TEXT NOT NULL
model_version             TEXT NOT NULL
schema_version            TEXT NOT NULL
extractor_kind            TEXT NOT NULL
maximum_input_characters  INTEGER NOT NULL
maximum_facts_per_source  INTEGER NOT NULL
is_active                 INTEGER NOT NULL DEFAULT 0
ext                       BLOB NULL   -- declared .json; SQLite stores JSON columns as BLOB
```

`FactExtractorModelStore` (Swift actor, Rust struct) manages this table.
`active()` returns the one active row; `all()` lists every row; `upsert(_:)`
inserts or replaces by `recipe_id`; `activate(recipeID:)` promotes one entry,
demotes the previous active entry, and clears bit 28 on every drawer that
carried it, all inside one transaction. Only one row may be active at a time:
as in `encoder_models`, `is_active` is an Int64 bitmap and bit 0 marks the
active row.

The `ext` column records the template-to-bit table of the library a recipe
was activated with (schema v22, ADR-037): `recordTemplateBits(recipeID:bits:)`
/ `record_template_bits` writes `{"template_bits": {...}}` on an existing row,
and `recordedTemplateBits()` / `recorded_template_bits` returns the union
across every row, failing when two rows disagree. A record is merged into the
row's existing table, never replaced, so a recipe re-activated with a library
that dropped a template keeps that retired template's bit reserved. That union is the estate's
record of which bits are in use; GeniusLocusKit refuses to activate a library
that contradicts it. `upsert` and `activate` never touch `ext`.

### operationalBitmap bit 18: isLockedZone, reserved (3.56.0)

Bit 18 of `Drawer.operationalBitmap` (`DrawerFeatureFlags.isLockedZone` in Swift, `DrawerFeatureFlags::IS_LOCKED_ZONE`
in Rust, wire value `1 << 18`) is reserved for the 1.2 read-only lock.
It is inert through 1.1: no product code writes it, nothing reads it, and it carries no sensitivity meaning. The
capture seam still keeps it from a frame (it lies in the feature region 12-23) and copies carry it, as they carry every
feature flag. The vault-class mark is bit 30, not this bit. Bit 18 is untouched by every `mootx01 upgrade` step
(3.58.0): the vault-class step writes bit 30 only.

### S-3 protects the row: a drawer that was ever accepted is never expunged (3.67.0)

Both ports. An accepted memory is audit-grade. Leaving accepted (contest,
supersede, withdraw, decay; the lifecycle table admits all four since 3.64.0) does not open the erase.

- *Ever accepted* means any of:
  - the state is accepted now;
  - `operationalBitmap` bit 31 `everAccepted` is set (below);
  - the row's audit trail holds an event whose before or after state is accepted. This covers drawers accepted
    before bit 31 existed, with no migration. The audit log is this device's and does not sync.
- *The check.* `expungeGated` / `expunge_gated` reads the target inside its serializable transaction. It refuses an
  ever-accepted target before `AuditGate.admit`, with `LocusKitError.disciplineViolation(from:to:reason:)` /
  `DisciplineViolation { from, to, reason }`, `to` = tombstoned (33) and `reason` =
  `DrawerStore.everAcceptedExpungeRefusal` / `drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL`, the same text in both
  ports: `S-3: a drawer that was ever accepted is never expunged`. Nothing is written. A tombstoned target skips the
  check and meets the gate's refusal as before.
- *Lineage siblings.* An ever-accepted sibling within the caller's unlock is refused: left byte-identical, reported in
  `refusedSiblingIDs` / `refused_sibling_ids` (B-8b). A sibling above the unlock is skipped and counted first (B-8c). A sibling already tombstoned skips the check, as the target does:
  its content is already zeroed, and the walk only re-zeroes it and records it in the erasure ledger. Such rows exist
  only where a build before 3.67.0 erased a drawer that had left accepted.
- *No waiver.* The check is unconditional: no caller can pass a confirmation that lifts it, because no row-level owner
  erase exists. The owner removes such a drawer only with its whole estate (moot-mgr estate destroy). Every route
  into the expunge meets it: the ARIA erase verb, community duplicate resolution, the consolidation defrag, and
  `Estate.expunge` / `archiveDrawer`.
- *At the sync seam* (3.74.0). A peer running a build without this check can still erase a drawer
  that left accepted. The inbound seam (`InboundSyncStorage`, both ports) refuses that erase when this device knows the
  drawer was ever accepted (its state, bit 31, or this device's audit trail), so an older peer cannot set the policy
  here. A peer's erase reaches the seam two ways, and both are refused inside the transaction that would apply them:
  - a tombstone (`deleteSync` / `delete_sync`, a hard delete): every row its predicate matches is read, and any
    ever-accepted match refuses the whole delete. Every engine tombstone arm runs the delete in one transaction, so a
    wrapper that splits it per matched row (GLK's `DerivationSyncStorage`) commits all of it or none;
  - an inbound drawer row that carries either erase marker (3.74.2): a state of tombstoned (only an
    expunge writes it), or a non-null `tombstonedAt` under any letter case of the key, which on its own hides the
    drawer from every reader and puts it in the expunge integrity sweep. The held drawer is looked up by every spelling
    of the sent id, so another letter case cannot file a tombstoned twin.
  A row already gone here (state tombstoned or `tombstonedAt` set) is skipped, as the local check skips a tombstoned
  target. Blanking `content` alone is not an erase marker: an edit can replace content, and nothing hides the drawer. The refusal is
  `StorageError.constraintViolation` / `StorageError::ConstraintViolation` with the detail
  `InboundSyncStorage.everAcceptedEraseRefusal` / `inbound_sync::EVER_ACCEPTED_ERASE_REFUSAL`, the same text in both
  ports: `S-3: a peer's erase of a drawer that was ever accepted is refused`. The sync engines count it as a conflict
  and write nothing, the tombstone HLC included (CONVERGENCEKIT_SPEC B-9). The record is dropped, not retried. The two
  devices then disagree about the row until the row is written again on the refusing device; upgrading the erasing
  peer does not repair it, because that peer has already applied its own erase and nothing re-sends the kept row. A
  CloudKit zone, and any device that syncs fresh from it or from the erasing peer, never receives the kept row: it
  exists only on the devices that refused. The S-3 seam sits below the sensitivity ceiling: a tombstone that matches a
  drawer held above the ceiling here is stopped first by the ceiling's own guard, which deletes nothing and returns 0, so
  the engine records the tombstone HLC and counts it pulled, not a conflict (CONVERGENCEKIT_SPEC B-9, the silent
  contract). The drawer survives either way. A tombstone held in an engine's schema-skew queue that this seam refuses on
  replay is dropped from the queue; any other replay failure keeps it queued. A drawer accepted and moved out of accepted
  on such a peer and first synced here afterwards arrives with neither bit 31 nor a local accepted event, so the seam
  cannot know it; the guarantee covers it once every synced device runs this build.
- *The lifecycle table is unchanged.* contested, superseded, withdrawn and decayed still reach tombstoned there,
  because a drawer that was never accepted takes those paths.

### R-7: a drawer erased on this device is never written again from a peer (3.82.0)

Both ports, identical behaviour. S-3 keeps an accepted drawer from a peer's erase. R-7 is the other half: once a
drawer is gone here, a peer cannot write it back. A peer that has not yet seen the erase still holds the pre-erase
copy, and without R-7 its next sync would restore the content. The rule lives in the inbound seam
(`InboundSyncStorage`, § INBOUND_DEVICE_LOCAL_BITS) and runs inside the transaction that would apply the write.

- *Gone here* means either of:
  - the drawer's id is in `erasure_ledger`, in any spelling (§ ID binding). The local expunge records the id there
    unless the ledger already holds it in any spelling, so one drawer has one ledger entry when the expunge
    scrubs both physical copies of its UUID. So does an applied peer erase, below;
  - a local `drawers` row with that id is tombstoned: a state of tombstoned (`adjectiveBitmap` bits 0-5) or a
    non-null `tombstonedAt`. This covers a drawer a peer erased before the seam ledgered erases, and a drawer on a
    storage with no ledger table.
- *Write refusal.* An inbound insert or upsert to `drawers` (`insertSync` / `upsertSync`, `writeSync` / `write_sync`
  in the seam) for a drawer that is gone here is refused with `StorageError.constraintViolation` /
  `StorageError::ConstraintViolation` carrying `InboundSyncStorage.erasedDrawerWriteRefusal` /
  `inbound_sync::ERASED_DRAWER_WRITE_REFUSAL`, the same text in both ports: `R-7: a write to an erased drawer is
  refused`. Nothing is written. The check does not read the engine's HLC, so a newer peer copy, an older one, and an
  erase marker for the erased drawer are all refused. It holds on the storage and inside a caller's transaction
  block, and through the sensitivity ceiling (`SensitivityFilteredStorage`), which wraps the seam. Every `drawers`
  write takes the seam's transaction, so the check and the write commit or roll back together. The pull loops of
  both sync engines count the refusal as a conflict and move past the record. The schema-skew replays (Swift
  CloudKit, Swift federation, Rust federation) drop a refused record from their queue only when it is a tombstone,
  so a refused content write or erase marker stays queued and is retried on each replay; that is ConvergenceKit's
  to change, in all three. A repeated erase for a drawer already gone here (an echo of this device's erase, or
  one erase relayed by several peers) is refused and counted the same way.
- *Peer erase ledgering.* A peer's erase is an inbound `drawers` row that carries an erase marker (a state of
  tombstoned, or a non-null `tombstonedAt`; § S-3, *At the sync seam*). S-3 is checked first. A marker that passes
  S-3 and the write refusal has its id, as sent, recorded in `erasure_ledger` and is then written, in the same
  transaction. When the write then fails and a caller's block commits anyway, the entry stays: every later inbound
  write to the drawer is refused, and the held row stays as it was until a peer delete or a local expunge removes
  it. A marker for an id with no local row is applied and ledgered too: the erase wins. The entry outlives
  the row, so a later peer tombstone of the row does not reopen the drawer to a pre-erase copy. The entry's
  `erased_hlc` comes from the estate clock (§ Estate audit stamp), the clock a source re-grade applied here uses.
- *Peer delete.* A peer's `deleteSync` / `delete_sync` on `drawers` (a hard delete; S-3 still applies first) is not
  a content write and is not refused by R-7. Every row the delete matches that is already gone here has its stored
  id recorded in `erasure_ledger` before the delete runs, in the delete's transaction. The row is the only mark that
  such a drawer was erased, and the delete would otherwise remove it. A live row is deleted and not ledgered: a
  delete is not an erase.
- *No second entry.* An id the ledger already holds, in any spelling, gets no new entry, from a peer erase or a peer
  delete. Neither reads the estate's `estate_uuid` in that case, so such an erase or delete is not refused for a
  missing `estate_uuid`.
- *Refused before anything is written.* Both refusals below are decided before the first write, so a refusal leaves
  nothing behind:
  - an id that is neither text nor a UUID value cannot be held in the ledger's text column under the key the check
    reads. The row is refused with `typeMismatch(column: "id", expected: .text, ...)` /
    `StorageError::TypeMismatch { column: "id", expected: ColumnType::Text, .. }`. The error names the type sent,
    never the value;
  - an entry that must be recorded on an estate with no readable `estate_uuid` is refused with
    `constraintViolation` carrying `InboundSyncStorage.eraseLedgerNoEstateRefusal` /
    `inbound_sync::ERASE_LEDGER_NO_ESTATE_REFUSAL`, the same text in both ports: `R-7: a peer's erase cannot be
    ledgered: the estate has no readable estate_uuid`. An erase is never applied without its ledger entry.
- *A storage with no ledger table.* The seam wraps any storage, and a test or non-LocusKit schema may not declare
  `erasure_ledger`. LocusKit's own schema declares it on every backend, so a LocusKit estate never takes this path.
  The rule is the same on every backend, PostgreSQL included (7.1.0):
  - The seam asks its base `tableExists("erasure_ledger")` / `table_exists` once, before any transaction opens, never
    inside one: in `transaction` (Swift) / `transaction` (Rust) before the caller's block opens, and, for a direct
    `drawers` write or delete, before the transaction that write or delete opens. The answer is carried into the
    transaction. Asked inside it, the probe would take a second PostgreSQL pool connection and read outside the
    transaction's snapshot.
  - Absent: no ledger query is issued, no drawer reads as ledgered and nothing is recorded; the tombstone check
    still runs, and the write or delete proceeds.
  - Present: every ledger query error propagates and refuses the write or delete with that error.
  - A probe that fails refuses the `drawers` write or delete with the probe's error, with nothing written. Inside a
    caller's block only a `drawers` sync write or delete reads the carried answer; every other call in the block is
    untouched by a failed probe.
  - No error text is read (settled rule S-205).
- *Known limits.* Both are current behaviour.
  - A UUID text id a peer sends in mixed letter case is ledgered verbatim. A lookup reads the ledger by the id as
    given, its uppercase form and its lowercase form, so a lookup under the uppercase or lowercase form does not
    find a mixed-case entry. Only a hostile peer sends such an id.
  - An upsert keyed on conflict columns other than `id` is not guarded, because R-7 reads the row's `id`. The sync
    engines always send `id`.
- Gates: `InboundErasedDrawerGuardTests.swift` / `inbound_erased_drawer_guard_tests.rs`.

### operationalBitmap bit 32: subjectNotSubject

Bit 32 of `Drawer.operationalBitmap` (`DrawerFeatureFlags.subjectNotSubject` in Swift,
`DrawerFeatureFlags::SUBJECT_NOT_SUBJECT` in Rust, wire value `1 << 32` = `0x100000000`) records that the subject
debt batch found the row undecodable and processed it with the outcome `not subject` (B-21a; Bob, 2026-12-23; ADR
0226). It is the lowest free bit: bit 31 `everAccepted` is the highest assigned before it. The bit lies outside the
feature region 12-23.

- *Set.* Only the subject debt batch sets it, both ports, and it writes nothing else on the row.
- *Read.* The subject debt count and batch exclude a row holding it, in SQL alone (B-21a).
- *Cleared.* It is in `clearedOnContentWrite` / `CLEARED_ON_CONTENT_WRITE` with the subject trio (B-20), so a write
  that changes or erases content makes the drawer subject debt again. It is not in `captureMask` / `CAPTURE_MASK`,
  so a new row does not carry it.
- *No migration.* An estate holds no row with the bit until a batch sets it; `mootx01 upgrade` does nothing to it.

### operationalBitmap bit 31: everAccepted (3.67.0)

Bit 31 of `Drawer.operationalBitmap` (`DrawerFeatureFlags.everAccepted` in Swift, `DrawerFeatureFlags::EVER_ACCEPTED`
in Rust, wire value `1 << 31` = `0x80000000`) records that the drawer was accepted at some point. The accessor is
`Drawer.wasEverAccepted` / `was_ever_accepted()`. The bit lies outside the feature region 12-23. Bit 32 is
`subjectNotSubject` (below); bits 33-62 are free, and bit 63 is never assigned.

- *Set.* The drawer state writer (`mutateState` / `mutate_state`) sets it whenever the prior or the new state is
  accepted, as a second `FieldWrite` in the same `AuditGate.admit` as the state move. The sealed event therefore
  records it, and the as-of folds (`bitmap_state`, `reconstructAt`) agree with the row.
- *Sticky.* It has its own write-gate vocabulary slot, `ever_accepted` (`LocusKitVocabulary.everAcceptedSlot` /
  `vocabulary::ever_accepted_slot()`). A gated operational write (`mutateOperational` / `mutate_operational`) reads the
  row in its transaction and writes a held bit 31 back as 1, as it does bit 30. It is not in
  `clearedOnContentWrite` / `CLEARED_ON_CONTENT_WRITE`, so an edit keeps it. It is not in `captureMask` /
  `CAPTURE_MASK`, so a copy, a new row, does not carry it. No capture seam sets it: `Estate.capture` and the batch
  capture keep a frame's flags through `captureMask` / `CAPTURE_MASK`, and the other production inserts build the
  bitmap from constants. The store-level insert (`addDrawer` / `add_drawer`) writes the bitmap it is given; it is not
  an agent surface.
- *Every writer reads inside its transaction* (3.74.0). A writer that reads `operationalBitmap` and
  writes it back does both in one serializable transaction, so a bit 31 a peer set between the read and the write is
  never dropped. In Swift the consolidation writers (`consolidateTransactionally`, `foldInTransactionally`)
  read each constituent's bitmap inside the transaction that ORs in bit 21; the flag writers already did. In Rust the
  flag writers (`set_facts_extracted`, `set_facts_extracted_if_content_matches`, `set_span_indexed`,
  `set_anomalous_flag`) run in one source transaction as Swift's do, `patch_dataset_handle_content` reads inside its
  transaction, and the consolidation and fold-in write bit 21 through one transaction that reads each constituent.
- *Sync.* The bit travels with the row. The inbound seam (§ INBOUND_DEVICE_LOCAL_BITS) keeps a held bit 31, and sets
  it on a drawer whose incoming or stored state is accepted. A peer that predates the bit therefore still delivers a
  protected row.

### operationalBitmap bit 30: isVaultClass, the vault-class mark (3.56.0)

Bit 30 of `Drawer.operationalBitmap` (`DrawerFeatureFlags.isVaultClass` in Swift, `DrawerFeatureFlags::IS_VAULT_CLASS`
in Rust, wire value `1 << 30` = `0x40000000`) marks a vault-class drawer: one captured by vault import. The accessor is `Drawer.isVaultClass` / `is_vault_class()`. The bit lies outside the feature region
12-23, so `featureFlags` / `feature_flags()` never show it. `hasFeatureFlag(.isVaultClass)` / `has_feature_flag` is a
raw AND in both ports and answers true (3.58.0).

- *The vault-import rule (3.58.0).* One LocusKit predicate says a drawer was captured by vault import,
  marked or not: Swift `VaultImportRule.matches(operationalBitmap:addedBy:)` and `Drawer.matchesVaultImportRule`, Rust
  `vault_import_rule::matches(operational_bitmap, added_by)` and `Drawer::matches_vault_import_rule()`.
  - It matches when the capture channel (bits 0-5, compared raw) is `importedFile` and `addedBy` is not one of
    `otherImporters` / `OTHER_IMPORTERS`: the JSON importer's actor `jsonimportbridge-import`
    (`jsonImporterActor` / `JSON_IMPORTER_ACTOR`) and the palace importer's `palacebridge-import`
    (`palaceImporterActor` / `PALACE_IMPORTER_ACTOR`). An absent actor matches.
  - A deny-list, not the vault's actor, because a note's frontmatter `addedBy` replaces `vaultkit-import`. It errs
    toward matching: a drawer it matches wrongly only keeps its text on the device.
  - It lives in LocusKit because GeniusLocusKit cannot import VaultKit. VaultKit's importers take their actors from
    these constants. The upgrade step, the Jev gate, the inbound seam, the consolidation builders, the derived-drawer
    floor and gated operational writes call the one function (the last four through `isVaultSourced` /
    `is_vault_sourced`).
  - VaultKit's frame builder marks every vault frame with bit 30 unconditionally, before any bitmap exists; that is
    stricter than the rule (a re-imported note whose frontmatter names an importer actor stays marked).
  - Bit 30 written at capture is the going-forward contract. The rule is for rows written before the mark or without it,
    and is not a pattern for new properties: a new privacy property is a bit written at capture.
  - `CaptureChannel.importedFile` / `ImportedFile` is reserved for the three VaultKit importers. A new writer of that
    channel adds its fixed actor to `otherImporters` / `OTHER_IMPORTERS` in the same change or uses another channel;
    otherwise its drawers become vault-class for good (the seam adds bit 30 and nothing clears it).
  - It closes three windows bit 30 alone leaves open: a row synced from an older peer, an estate the upgrade step has
    not run on, and a PostgreSQL estate, which gets no repair step.

- *Writers.*
  - VaultKit's `DrawerMapping.makeCaptureFrame` / `make_capture_frame` sets it on every frame a vault import builds
    (VAULTKIT_SPEC B-12).
  - The `mootx01 upgrade` vault-class step sets it on drawers the vault-import rule matches (INSTALLER_INTERFACE
    § Vault-class backfill).
  - The inbound sync seam sets it on an inbound drawer the rule matches (*Sync*, below).
  - The JSON import and the palace import are not vault import and do not set it.
- *Capture seam.* `Estate.capture` / `captureBatch` and Rust `capture` / `capture_batch` keep from a frame's
  `featureFlags` exactly `DrawerFeatureFlags.captureMask` / `CAPTURE_MASK` = `0xFFF000 | 1 << 30`: the feature region
  plus bit 30. The derived bits 26-29 are never taken from a frame; their own duties write them.
- *Write-gate vocabulary.* `LocusKitVocabulary.unionSlots` / `vocabulary::union_slots` declare an operational slot at
  shift 30, width 1, label `vault_class`, in both ports.
  - The sealed capture event records the mark.
  - A gated operational write addresses it like any declared field.
  - Bits 26-29 have no slot: their maintenance paths write them outside the gate.
- *Reader.* The Jev judge's sensitivity gate reads it (FACTEXTRACTIONKIT_SPEC § Jev judge). GeniusLocusKit
  `sourceAccess` / `source_access` set `FactSourceAccess.vaultClass` / `vault_class` when bit 30 is set or the drawer
  matches the vault-import rule (3.58.0), so an unmarked vault drawer is refused too. A vault-class drawer's text never
  leaves the device for the cloud judge. No recall filter reads it.
- *Lifetime: grow-only (3.56.1).* Every path that writes the bitmap keeps a held bit 30, and nothing clears it:
  - Edits keep it: it is not in `clearedOnContentWrite`.
  - A gated operational write keeps it: `mutateOperational` / `mutate_operational` (`gatedColumnWrite` /
    `gated_column_write`) ORs the stored bit 30 into the caller's value, so a value built without it does not clear
    the mark. It also sets bit 30 when the stored row is vault-sourced (3.58.0), so a write that moves the capture
    channel cannot take an unmarked vault drawer out of the vault-import rule.
  - Copies keep it. Branch derive, promote and merge build their frames from `Drawer.captureFeatureFlags` /
    `capture_feature_flags()` (the bitmap masked to `captureMask`), never from `featureFlags`.
  - Derived drawers inherit it (*Derived drawers*, below).
  - Sync ORs it (*Sync*, below).
  - Consequences:
    - Every merge of the bit is an OR, so peers converge whatever the order of arrival.
    - There is no way to unmark a drawer in a synced estate: a device that cleared it would have it set again by any
      peer that holds it.
    - A future unmark or reclassify feature needs its own mechanism (for example a separate override bit). Clearing
      bit 30 will not work.
    - Marks are permanent, including the upgrade step's deliberate over-marking (MCP-filed drawers an earlier handler
      stamped `importedFile`) and every note that round-trips through a vault export and re-import.
    - The upgrade step sets this gate-declared field by a direct row write with no audit event.
- *Sync.* Bit 30 is carried, not recomputed, so it is not in the device-local mask (bits 27-29 and 32,
  § INBOUND_DEVICE_LOCAL_BITS). It says where the content came from, which is true on every device, not work this
  device did. The inbound seam keeps a held bit 30 when a peer's bitmap lacks it, so an older peer cannot strip the mark.
  It also sets bit 30 on an inbound drawer that matches the vault-import rule and lacks it (3.58.0), so a vault drawer
  from a peer that predates the mark arrives marked (§ INBOUND_DEVICE_LOCAL_BITS). No in-tree Rust product path wraps a
  sync engine's storage in the seam today, so on Rust the gate's rule leg is what keeps such a row's text local.
- *Derived drawers (privacy marks inherit).* A drawer built from other drawers carries privacy marks at
  least as strict as the strictest of its inputs. A consolidation (vague) drawer, new or folded-in, takes:
  - the highest adjective and capture-time sensitivity of its constituents and, for a fold-in, of the prior vague item;
  - exportability born private (raw 0), the strictest value, whatever the inputs carry;
  - bit 30 when any input is vault-sourced: it carries bit 30 or matches the vault-import rule (3.58.0), so
    an unmarked vault drawer's text keeps its mark in what is built from it.
  A branch, promote or merge output is a one-to-one copy, so it keeps its source's sensitivity, exportability and
  bit 30. GeniusLocusKit's consolidation sweep builds the vague drawer (GENIUSLOCUSKIT_SPEC). LocusKit's
  `consolidateTransactionally` / `consolidate_transactionally` and `foldInTransactionally` / `fold_in_transactionally`
  hold the floor: they refuse (`invalidContent` / `InvalidContent`) a vague drawer that lacks bit 30 when a constituent
  or, for a fold-in, the prior vague item is vault-sourced (3.56.1; the rule leg 3.58.0). The accessor is
  `Drawer.isVaultSourced` / `is_vault_sourced()` (`VaultImportRule.isVaultSourced` / `vault_import_rule::is_vault_sourced`
  over a raw bitmap and actor); every reader that keeps vault text on the device reads it, never bit 30 alone.
  - Vague drawers consolidated before this rule are not re-marked.
  - They are born private, so the Jev gate already keeps their text on the device.
- *Upgrade.* The vault-class step marks every drawer the vault-import rule matches. It writes `bitmap | 1 << 30`:
  - it sets bit 30 and no other bit;
  - bit 18 is untouched, by this step and by every other upgrade step (3.58.0);
  - a second run changes nothing;
  - SQLite only: PostgreSQL is forward-only, and new captures carry bit 30 on every backend. A PostgreSQL drawer the
    step never reached is still refused by the gate's rule leg.

### operationalBitmap bit 29: factsRejected (3.9.0)

Bit 29 of `Drawer.operationalBitmap` (`DrawerFeatureFlags.factsRejected` in
Swift, `DrawerFeatureFlags::FACTS_REJECTED` in Rust, wire value `1 << 29`)
records that the active recipe REJECTED the drawer's current content: the
extractor's output failed source grounding on its final attempt, or the
request was invalid for the recipe. A rejection is SETTLED for that recipe
(ruling 2026-09-16), so bit 29 is always set together with bit 28 and the
drawer leaves the extraction debt. The rows carrying bit 29 are the rejected
corpus for analysis; the reason and the rejected-candidate count stay in the
duty's checkpoint row, keyed by recipe. Bit 29 is in `clearedOnContentWrite`
with bits 19, 27 and 28, and `activate(recipeID:)` clears it with bit 28 so a
new recipe re-tries every rejected source.

Verbs (both ports): `markFactExtractionRejected(sourceID:expectedContent:recipeID:)`
/ `mark_fact_extraction_rejected` sets bits 28 and 29 in one write, only
while the drawer is a fact-extraction source, its content equals the inference
snapshot and the recipe is active (nil/None on a changed source or recipe, 0
when already settled, 1 when written); `countFactExtractionRejected()` /
`count_fact_extraction_rejected` counts fact-extraction sources carrying bit 29.

`markFactExtractionSettled(sourceID:expectedContent:recipeID:)` /
`mark_fact_extraction_settled` sets bit 28 alone under the same transaction and
guards (live fact-extraction source, content equal to `expectedContent`, recipe
active; nil/None, 0 or 1 as above). GLK's fact duty calls it when a peer result
this device accepted settles the source (GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY,
peer settle). Rust: every `DrawerStore` wrapper, `Arc<dyn DrawerStore>` included,
forwards both marks and the rejected count (§ DRAWER_STORE_FORWARDING).

### operationalBitmap bit 28: factsExtracted

Bit 28 of `Drawer.operationalBitmap` (`DrawerFeatureFlags.factsExtracted` in
Swift, `DrawerFeatureFlags::FACTS_EXTRACTED` in Rust, wire value `1 << 28`)
records that one extraction attempt has completed for the drawer's current
content under the active extractor recipe. The bit being set does not imply
facts were found. It is included in `clearedOnContentWrite` alongside bits 19
and 27, so any content write resets it together with the other content-derived
flags. A recipe activation via `activate(recipeID:)` also clears it on every
carrier drawer.

### KGFactSearchProjectionBackfill

`KGFactSearchProjectionBackfill.run(storage:buildProjection:projectionVersion:now:)`
(Swift static method) and `locus_kit::kg_fact_search_projection_backfill::run`
(Rust free function) fill `searchProjection` and `searchProjectionVersion` on
every fact row that does not already carry the target version, deriving the
projection from the row's own subject, predicate, and object. The projection
function and version string are caller-injected because LocusKit sits below
FactExtractionKit and must not import it. The operation is idempotent: a
second call with the same version scans zero rows. It is run by `mootx01
upgrade` and by nothing else. Both ports; the Swift method also takes a required
`now` that stamps a fresh estate's manifest through the store it opens, and the
Rust function takes none.

### Conformance pins

- A row that carries all-empty-string defaults is backfill debt for
  `searchProjection`; no query or predicate is broken by its presence.
- `KGFactSearchProjectionBackfill.run` with the current version and an estate
  already at that version reports scanned: 0, updated: 0.
- `activate(recipeID:)` clears bit 28 on every carrier in one transaction;
  drawers that do not carry the bit are not touched.
- `clearedOnContentWrite` includes bit 28 alongside bits 19 and 27.
- Both ports.

## § FACT_VECTORS_BIT: kg-fact operational bit 14 (`factVectorsIndexed`, no schema change)

A kg-fact is carried as two span-store vectors (GENIUSLOCUSKIT_SPEC
§ FACT_VECTORS). LocusKit owns the debt signal for them, the fact twin of
drawer bit 27.

### The bit

`kg_facts.operationalBitmap` bit 14 (`KGFact.factVectorsIndexedFlag`,
`1 << 14`; computed accessor `isFactVectorsIndexed` / Rust
`is_fact_vectors_indexed`) means "the fact's two span vectors (subject half
at `vector_index` 0, body half at 1) exist in SynapseKit's `vectors` table
under the ACTIVE encoder model". The KGFact operational layout is now: bits
0–3 extractor class, 4–6 assertion kind, 7–9 specificity, 10–12 confidence
band, 13 isCanonical, 14 factVectorsIndexed, 15 isProvisional (§ FACT_REVIEW);
bits 16–62 free; bit 63 never assigned. No column is added: the bitmap column exists.

It is a derived-signal bit written by a direct bitmap update, never through
`AuditGate`, like drawer bits 26 and 27. It lies inside the write-gate
vocabulary's `feature_flags` bitset slot (operational bits 12–23, no
enumerated values), so a later gated write on the fact (the withdrawal's
`.retract`) admits a prior bitmap that carries it.

### Writers

- Every kg_facts INSERT masks bit 14 off, whatever the inserted value
  carried (`addKGFact`, the extraction publication): a row being written has
  no vectors yet. A copied or exported bitmap cannot claim vectors.
- `setFactVectorsIndexed(factID:indexed:)` / `set_fact_vectors_indexed` sets
  or clears it on one row: read-modify-write in one serializable transaction,
  no audit event, returns 0 when the row is absent or already has the value.
  GeniusLocusKit sets it after writing the two rows and clears it after
  deleting them.
- Every kg-fact retire in the store sets it on the retired row, in the same
  row update as the state write and outside the gate: `withdrawKGFact` /
  `withdraw_kg_fact` and the extraction publication's replacement retire. On
  a retired fact the bit means "span vectors may still exist and must be
  deleted", whatever it read before the retire, so the fact is swept once
  under every encoder lane and the bit cleared (by GeniusLocusKit's retire
  verb, or by the span-encode duty's sweep).
- `EncoderModelStore.activate` clears it on every ACTIVE fact (RowState
  Cluster A) in the same transaction as the drawer bit 27 clear, so the duty
  re-encodes every fact under the new model. A RETIRED fact keeps the bit:
  clearing it would orphan the rows still to be deleted. `activate` still
  returns the drawer count only. An active fact's rows under the replaced
  model stay in place (activation reclaims no rows by model; SynapseKit's
  `reclaimRetiredVectorRows` runs only from `mootx01 upgrade`); the retire
  rule above deletes them when the fact retires.
- Sync. A `kg_facts` row applied by sync has bit 14 recomputed on this
  device at LocusKit's inbound seam: clear on an ACTIVE row (the receiving
  device owes the fact's vectors), SET on a RETIRED row (the apply is a
  full-row write and this device may have indexed the fact while it was
  active, so the set bit hands it to the sweep, a no-op delete when no rows
  exist). See § INBOUND_DEVICE_LOCAL_BITS.

### Debt predicates

- Owed: ACTIVE (a declared Cluster-A raw 0-3, § 5 Liveness) and bit 14 clear.
  The partial-index predicate is `g_state_cluster <
  RowState.activeClusterUpperBoundRaw` (16) with bit 14 clear, which also
  admits the undeclared raws 4-15, so every debt read ANDs the Cluster-A
  membership onto it. `factVectorDebtBatch(limit:afterFactID:)` /
  `fact_vector_debt_batch` returns such facts ordered by id ascending, paged
  by `afterFactID`; `countFactVectorDebt()` / `count_fact_vector_debt` is one
  `COUNT(*)`, the `facts.vectors` drain lane's `pending`. On SQLite the page
  reads the partial index `idx_kg_facts_vector_debt_bytes` (`id`) and the count
  `idx_kg_facts_vector_debt_count` (`g_state_cluster`, `operationalBitmap`),
  both over the index predicate.
- Holding: RETIRED (any raw outside 0-3: Cluster B or C, or an undeclared raw)
  and bit 14 set: a retired fact whose
  rows have not yet been deleted, because the retire could not reach
  SynapseKit (the extraction publication's replacement retire), the retire
  verb ran on an estate with no vector store attached (it skips the delete
  and the fact keeps the bit until a store is attached and the sweep runs),
  the verb's delete failed, a fact write landed on a fact retired meanwhile
  and the writer's reclaim (its re-read of the fact, or its delete of the
  rows just written) failed, so the bit is left set on purpose for the sweep,
  or a synced retired row arrived (the Sync writer above). `retiredFactVectorHolders(limit:afterFactID:)` /
  `retired_fact_vector_holders` returns their ids ordered by id ascending,
  paged by `afterFactID` (the span-encode duty's sweep reads after a cursor,
  so a holder whose delete keeps failing cannot hold back the ones behind
  it);
  `countRetiredFactVectorHolders()` / `count_retired_fact_vector_holders`
  counts them. On SQLite both read the partial index
  `idx_kg_facts_vector_holders_bytes` (`g_state_cluster`, `id`) whose WHERE is the
  holder predicate itself, so each costs the number of holders, not the
  number of facts; the index is declared from the same predicate value the
  two reads use. The count, like `countFactVectorDebt()` over
  `idx_kg_facts_vector_debt_count`, passes its predicate as
  `StoragePredicate.literal` and reads the index alone. The undeclared raws
  4-15 sit below the holder index's floor, so a second read covers them
  (Swift `undeclaredHolderPredicate`, Rust `declared_state_raws::UNDECLARED_BELOW_B`):
  the page merges both reads by id and the count adds them.

All five are also on `Estate` as pass-throughs.

### Conformance pins

- `KGFact.factVectorsIndexedFlag == 1 << 14`; the bit decodes independently
  of the five § 5.6 axes.
- An insert carrying bit 14 stores it clear and keeps every other bit.
- Set and clear touch bit 14 only; a repeat returns 0; an absent id returns 0.
- The debt batch sees active facts with the bit clear in id order, paged;
  a retired fact is never owed.
- A retired fact with the bit set is a holder; withdrawing a fact whose prior
  bitmap carries the bit is admitted by the gate.
- `activate` clears the bit on active facts and keeps it on retired holders.
- `withdrawKGFact` and the publication's replacement retire set the bit on a
  retired fact whose bit was clear, keeping every other bit.
- A synced ACTIVE `kg_facts` row arrives through the inbound seam with the
  bit clear; a synced RETIRED row arrives with the bit set and is a holder on
  a device whose local copy was indexed. Both ports (`InboundSyncStorage`).
- Gate: `KGFactVectorsIndexedTests.swift` / `kg_fact_vectors_indexed_tests.rs`. Both ports. The SQLite holder-index read
  (§ Debt predicates) is gated by `KGFactVectorHolderIndexTests.swift` /
  `kg_fact_vector_holder_index_tests.rs` (integration group). Both ports.

## § INBOUND_DEVICE_LOCAL_BITS: operational bits a peer never sets (no schema change)

Some operational bits describe work done on THIS device, against tables that
do not sync. An inbound sync row never carries the peer's value for them;
LocusKit's inbound seam recomputes them on every sync-tagged write
(`insertSync` / `upsertSync`, on the storage and inside its transactions).
One rule, both ports, applied by the same wrapper: `InboundSyncStorage`
(public in both ports), which runs the rule Swift `InboundDeviceLocalBits`
(internal) / Rust `locus_kit::inbound_sync::device_local_bits` on every
sync-tagged write. The same wrapper applies the fact arrival rule and a peer's
source re-grade (§ FACT_SOURCE_REGRADE), S-3 to a peer's erase of a drawer
(§ S-3 protects the row, *At the sync seam*): a tombstone (`deleteSync` /
`delete_sync` on drawers) and a drawer row that carries an erase marker, and
R-7 to a drawer erased here (§ R-7): every inbound `drawers` write is refused
for such a drawer, an applied peer erase is recorded in `erasure_ledger`, and a
peer's `deleteSync` / `delete_sync` records the gone rows it removes. Every
other call forwards unchanged. The order on one inbound row is the same in both
ports: the re-grade plan is read from the stored row, the device-local bits are
recomputed, the arrival rule files a first-time fact, the S-3 check reads the
held drawer inside the write's transaction when the row carries an erase
marker, then the row is written and any re-grade runs in the
same transaction. Before S-3, in that transaction, the R-7 write refusal reads
the ledger and the held row (§ R-7), and an erase that S-3 admits is ledgered
with its write.

**Where the seam sits.**
- Swift: the rule needs no sensitivity ceiling. `SensitivityFilteredStorage`
  is built over an `InboundSyncStorage` (its own, or the one it is handed,
  never two when the inbound wrapper is handed in directly), so its ceiling
  gate runs first and the rows it admits meet the rule. Every composition
  passes the sensitivity wrapper, which is the exact
  handle each engine holds: the daemon's CloudKit
  service (`DaemonSyncService.enable`, under GLK's `DerivationSyncStorage`),
  the app's `SyncController.enable` (same), and the daemon's federation
  session and its peer probes (`DaemonFederationService`, which stacks no
  `DerivationSyncStorage`).
- `InboundSyncSiteTests` exercises a source tracer on supplied examples; it does
  not scan the Swift source trees. The tracer follows storage arguments and
  composition closures to check for `SensitivityFilteredStorage` and rejects
  bare `InboundSyncStorage` except at files on its empty allow-list.
- Rust: `FederationSyncEngine` applies rows into the `Storage` its caller passes. `SensitivityFilteredStorage`
  supplies both the inbound ceiling and the outbound filter over `InboundSyncStorage`: `new(base, ceiling)` builds
  the seam, while `over(seam, ceiling)` takes an existing seam. The inbound refusals and tombstone guard match Swift.
  Rust has no site gate tracing engine storage to the ceiling, and GLK Rust's `DerivationSyncStorage` does not take the ceiling.
  Therefore no Rust production source under `packages/` or `apps/` outside ConvergenceKit names
  `FederationSyncEngine`, directly, through an alias or through a qualified path; Temperare's
  `security-federation-sync-engine-rust` rule checks this. A Rust sync engine must not be built on this wrapper until PersistenceKit's
  observer API reports a dropped consumer.
- **Every engine site, both ports.** Any site that enables an engine over an estate's storage uses the sensitivity
  wrapper. For the standalone corpus only, inside `CorpusKitSync.enable`, the storage is `CorpusInboundSyncStorage`
  (Swift `inboundStorage(wrapping:)`, Rust `CorpusInboundSyncStorage::during_enable` / `::new`; CORPUSKIT_SPEC § 13.4).
  Temperare's `security-enable-wrapped-storage` rule checks that the function that enables an engine builds a `SensitivityFilteredStorage`; it does not check that the wrapper is the storage passed, and its header in tools/temperare/tao.toml lists the forms it does not cover.
- **Outbound ceiling, both ports (S-290).** Each observer reads the current ceiling when handling an event. A
  readable `adjectiveBitmap` above the ceiling suppresses an insert or delete, or an update without a row key;
  an update with a key becomes one content-free local delete with the same table and key, no HLC or changed columns.
  Other events pass unchanged. An undeclared sensitivity raw reads as secret; a missing or unreadable bitmap is not above.
  - For a values-less update with a key on `drawers`, `tunnels`, `kg_facts`, `proposals`, `associations` or
    `learned_references`, the filter reads all base rows whose `id` matches the UUID, lowercase UUID text or uppercase
    UUID text. Any above-ceiling match produces the same tombstone; no match or no above-ceiling match forwards the
    update unchanged. A read error withholds the event and logs the table and error, never a value. Values-less inserts,
    deletes and updates on other tables pass; blob and dirty-chain streams pass unchanged.
  - Retractions fan out to every live `drawers` subscription regardless of its event set, and never to other
    subscriptions. Before any drawers subscription has existed, tombstones are held in order for the first one;
    after one has existed, delivery to none returns `streamTerminated`. Ended upstreams finish and deregister their
    outputs; a gone consumer is deregistered when delivery discovers it (S-290).
  - **Consumer-drop limitation.** Rust has one forwarding thread per subscription; after its consumer drops, the thread
    ends only at the next forwarded event on that table, when its upstream ends, or when storage drops. PersistenceKit's observer receiver, the std
    `mpsc::Receiver` returned by `StorageObserver::observe`, cannot report a dropped consumer. A drawers hub sender is
    also removed at the next retraction send. PersistenceKit's `ObserverHub` and GLK's `DerivedObserver` share a weaker
    limit: a dead sender or entry is kept until the next send, holding no thread of its own (`ObserverHub` runs none;
    GLK runs one shared driver thread for all its entries, not one per subscription). Swift ends its forwarding task on the
    stream's `onTermination`.
  - Lowering stores the ceiling first, then scans requested tables and rows in order. An above-ceiling row's UUID id
    is its key; nonempty text is deterministically mapped to a key (UUID text maps to that UUID). Missing or empty id
    returns `MissingRowIdentifier`; a scan error returns `Storage` in Rust and is rethrown in Swift. Earlier deliveries
    and the lowered ceiling remain. A raise updates the ceiling and emits no tombstones for rows below it.
  - Shared `sensitivity_ceiling_v1.json` sections `outbound` and `retractionIDs` are read by Rust
    `sensitivity_outbound_tests.rs` and Swift `SensitivityOutboundTests`.
  - **What can still reach an outbox.** An event carrying an above-ceiling bitmap never does: it is suppressed or
    replaced by a content-free tombstone. A values-less update outside the six tables, or whose non-UUID text id cannot
    be read back, is forwarded without values. Values-less caller-initiated deletes pass without content. SQLite in both
    ports emits a change for an update on a declared TEXT primary key too (PersistenceKit 11.1.0 closed K-481), and
    carries the statement's row when PersistenceKit can pair and decode it; it is judged by those values like any event
    carrying values, so a tier rise written by `update(where:)` on the six scoped tables is replaced by a tombstone.
    An update that arrives without values is handled as described above for values-less updates. An `upsert` carries
    values and a tier rise is filtered. The row read for a values-less update reflects storage when the event is handled.
    An event carrying values is judged by those values alone, so an event whose values hold no readable
    `adjectiveBitmap` passes with its content, and an event carrying a below-ceiling snapshot passes even when the
    stored row has since risen (the rise's own event, when it emits one, is handled after it and retracts it). A synthetic tombstone names its table and row
    key, never content.
- Local operations (3.83.0): the wrappers forward the operations that are not inbound rows to their base, so the
  base's own behaviour runs. A shard merge copies this device's own shard file, and a bulk-write or
  deferred-checkpoint bracket and a read-only open act on this device's own storage; none carries rows a peer sent,
  so R-7, S-3, the device-local bits and the sensitivity ceiling do not apply to them.
  - Rust: `InboundSyncStorage` and `SensitivityFilteredStorage` forward `merge_shard(shard_path, copy_sql)`,
    `with_bulk_writes` and `with_deferred_checkpoints` to their base. Over a SQLite base the merge copies the
    shard's rows and a bracket runs under the base's checkpoint policy. Over a base with no file to attach
    (InMemory) the merge returns the base's own `StorageError::FeatureGated { feature: "mergeShard" }`.
  - Swift: `InboundSyncStorage` forwards `openExisting(schema:)`, `withBulkWrites` and
    `withDeferredCheckpoints(walPages:)` to its base; `SensitivityFilteredStorage` forwards `openExisting(schema:)`
    through its inbound seam to the base, and its two brackets reach the base the same way. A bracket entered
    through either wrapper suspends or defers the base's checkpoints, and `openExisting` reaches the base's own
    support for a read-only open.
  - Index-drop window (both ports): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
    `withIndicesDropped(_:_:)` (Swift) / `with_indices_dropped` (Rust) to their base, the ceiling through its seam, so
    the block runs inside the base's index-drop window (PERSISTENCEKIT_INTERFACE `withIndicesDropped`) rather than with the indices in
    place, as the protocol default would run it. The block's result or error passes through unchanged (Rust: a panic
    too). A window is a local operation, not an inbound row: R-7, S-3, the device-local bits and the ceiling do not
    apply.
  - Bulk-write options (both ports): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
    `withBulkWrites(options:_:)` (Swift) / `with_bulk_writes_options` (Rust) to their base with the caller's options
    unchanged, the ceiling through its seam, so the base applies them (PERSISTENCEKIT_INTERFACE
    `withBulkWrites(options:_:)` / `with_bulk_writes_options`). Without the forward the protocol default would drop
    the options and run the plain bracket, so a durability opt-in through a wrapper would do nothing and the bracket
    would stay durable. A bracket is a local operation, not an inbound row: R-7, S-3, the device-local bits and the
    ceiling do not apply.
  - Audit-table question (both ports): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
    `auditTableExists()` (Swift) / `audit_table_exists` (Rust) to their base, the ceiling through its seam, so a caller
    holding either wrapper reads the base's own answer rather than the protocol default
    `featureGated("auditTableExists")` / `FeatureGated { feature: "auditTableExists" }`. A question about a table is
    not an inbound row: R-7, S-3, the device-local bits and the ceiling do not apply.
  - On-demand WAL checkpoint (both ports): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
    `checkpointWAL(mode:)` (Swift) / `checkpoint_wal(mode)` (Rust) to their base with the caller's mode unchanged, the
    ceiling through its seam, so a caller holding either wrapper reads the base's own `WalCheckpointResult`
    (PERSISTENCEKIT_INTERFACE `checkpointWAL(mode:)` / `checkpoint_wal`) rather than the protocol default
    `WalCheckpointResult.noWAL` / `WalCheckpointResult::NO_WAL` (busy false, log -1, checkpointed -1). A checkpoint acts
    on this device's own storage, not an inbound row: R-7, S-3, the device-local bits and the ceiling do not apply.
  - Catalog question (7.1.0, both ports): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
    `tableExists(_:)` (Swift) / `table_exists` (Rust) to their base, the ceiling through its seam, so a caller holding
    either wrapper reads the base's own answer rather than the protocol default `featureGated` / `FeatureGated`. They
    forward the ledger question the same way (7.2.0): `schemaLedgerVersion(for:)` (Swift) /
    `schema_ledger_version_for` (Rust) answers with the base's own ledger: absent (`.absent` / `Absent`) when the
    ledger table does not exist, and the kit's version (`.version(n)` / `Version(n)`, 0 for a kit with no row) when it
    does (PersistenceKit SPEC B-33). Absence is a fact about the table, not about which declarations this instance has
    opened: a SQLite or PostgreSQL ledger already stored reads `.version(n)` / `Version(n)` on a fresh instance before
    any open, and `migrate` creates the ledger without one; an InMemory base, which keeps no table, has its ledger
    once an `open` or `migrate` on that instance passes validation. Rust
    `InboundSyncStorage` and `SensitivityFilteredStorage` also forward `open_existing` to their base, so a read-only
    open through either reaches the base's own support (Swift has forwarded `openExisting(schema:)` since 3.83.0). They
    forward the database question the same way (8.1.0): `hasNoTables()` (Swift) / `has_no_tables()` (Rust) answers with
    the base's own answer, whether the database holds no table, `SensitivityFilteredStorage` through its inbound seam.
    A question about a table, the ledger or the database, not a row, is not an inbound row: R-7, S-3, the device-local
    bits and the ceiling do not apply.
  - Grouped count (both ports): the `InboundSyncStorage` and `SensitivityFilteredStorage` row stores forward
    `countGrouped(table:groupBy:where:)` (Swift) / `count_grouped` (Rust) to their base unchanged, the ceiling through
    its seam, so the base runs the count, its refusal of an undeclared column included (PERSISTENCEKIT_INTERFACE
    `countGrouped` / `count_grouped`). A count returns numbers, not rows: R-7, S-3, the device-local bits and the
    ceiling do not apply to it.
  - Storage layout upgrade (both ports): `InboundSyncStorage` and `SensitivityFilteredStorage` forward
    `upgradeStorageLayout()` (Swift) / `upgrade_storage_layout` (Rust) to their base unchanged, the ceiling through its
    seam, so the base's own layout steps run and stamp its layout ledger. The upgrade carries no row: R-7, S-3, the
    device-local bits and the ceiling do not apply to it.
  - Swift has no shard merge on the `Storage` protocol: `mergeShard` is a method on the concrete `SQLiteStorage`
    (PersistenceKit), so neither Swift wrapper carries it.
- Encryption-pending report (3.84.0): `InboundSyncStorage` and `SensitivityFilteredStorage` forward the report to their
  base in both ports, so the base's answer is the one a caller reads: Rust `encryption_pending()`, Swift
  `encryptionPending`. The `Storage` protocol default is `false`; the wrappers forward the base's answer, so a pending
  encryption is not reported as absent. A pending encryption is a plaintext estate opened with a full-database key
  configured or a key present at the install key path, which the operator clears with `mootx01 upgrade`. `SensitivityFilteredStorage`'s base is the
  `InboundSyncStorage` seam in both ports, so its report reaches the real storage through the seam. The report
  describes this device's own storage and is not an inbound row, so R-7, S-3, the device-local bits and the sensitivity
  ceiling do not apply to it.

**drawers, vault-class bit 30 (3.56.0)** is not device-local and is not in the mask. A peer's set bit arrives with
the row. When the stored row carries it and the peer's bitmap does not, the seam keeps it, so an older peer's edit
cannot strip the privacy mark (§ operationalBitmap bit 30).

**drawers, ever-accepted bit 31 (3.67.0)** is not device-local and is not in the mask. The seam keeps a held bit 31
when the peer's bitmap lacks it, and sets it when the incoming or the stored `adjectiveBitmap` state is accepted, with
or without a sent `operationalBitmap` (a new row sent without one gains it). The seam only adds the bit (§ operationalBitmap
bit 31, § S-3 protects the row).

**drawers, the vault-import rule (3.58.0).** The seam sets bit 30 on an inbound drawer whose bitmap as it will be stored
matches the vault-import rule (§ operationalBitmap bit 30) and lacks it, with a sent bitmap and, when none is sent, on
the stored bitmap the row keeps. The actor is the sent `addedBy`, else the stored row's. A new row with no bitmap takes
the column default, whose channel is not `importedFile`. A stored row the rule matches (its own bits and actor) is
marked whatever the peer sends, so a write that relabels the actor or moves the channel cannot take an unmarked vault
drawer out of the rule. The seam only adds bit 30.

**drawers: mask bits 27, 28, 29, 32** (`DRAWER_MASK` / `drawerMask`). Bit 27 says
span rows exist in this device's `vectors` table; bits 28 and 29 say what this
device settled under its own active recipe and its own acceptance; bit 32 says
this device's subject debt batch could not decode the row (§ operationalBitmap
bit 32). A local content write clears all four
(`clearedOnContentWrite` / `CLEARED_ON_CONTENT_WRITE`).
- The local row holds the same `content` and content kind (bits 6-11): its
  own masked bits stay, whatever the peer sent.
- A new row, or one whose content or content kind changed: the masked bits
  arrive clear, so the span encode and the extraction are owed here.
- A row that changes `content` without sending `operationalBitmap` has the
  stored masked bits cleared. An upsert without `content` leaves the stored
  content in place, so it counts as the same content.
- A row with no `id` passes through unchanged.

**kg_facts: bit 14** (`factVectorsIndexed`), as § FACT_VECTORS_BIT: clear on an
ACTIVE row, set on a RETIRED row; a row with no `adjectiveBitmap` is active.

**Refusal.** On both tables an `operationalBitmap` sent as any type other than
int or bitmap is refused with `typeMismatch` / `TypeMismatch`, because storage
coercion (SQLite INTEGER affinity) would store a text or real number as the
peer's bits. The error names the type sent, never the value. The engines count
a refused record as a conflict, log its table and key (CONVERGENCEKIT_SPEC
B-18), and move past it: the row is dropped, not retried.

**Echo.** The rewritten value goes through the sync-tagged write, so it never
ships back to the peer. The value keeps the variant the peer sent (int or
bitmap). Every other column and table passes through unchanged.

**Existing SQLite estates.** A drawer stored before this rule with a peer's
bit 27 and no span rows here is re-encoded by the existing span-encode step of
`mootx01 upgrade` (Swift `SpanEncodeBackfill.run`, Rust
`span_encode_backfill::run`): its repair walk re-encodes every live non-empty
drawer whose bit 27 is set and whose span rows under the active model are
absent (`requiresRepair` / `requires_repair`). The step runs on every upgrade
and needs an active encoder model; the resident duty reads only the bit-27
debt, so such a drawer waits for the next upgrade. No new step. PostgreSQL:
forward-only.

**Conformance pins** (both ports): an unreadable type is refused on both
tables and both write paths and stores nothing, its error naming no value;
changed content without bits clears the masked bits (the tests set bits 27-29) and keeps the rest; the same
content and kind keep this device's bits and the peer's variant; a changed kind
clears them; a write inside a transaction passes the seam (Rust); a drawer
arriving with the peer's bits 27-29 on a device that never encoded it lands in
the span-encode debt and the extraction debt on both write paths, and the same
record arriving after this device encoded it keeps bit 27; a Swift
`InboundSyncStorage` with no ceiling above it applies the rule on the storage
and in a block, and a ceiling over one applies the rule beneath it and gates
first. Gates: `InboundDeviceLocalBitsTests.swift` / `inbound_sync_tests.rs`,
`InboundSyncSiteTests.swift` (source-tracer examples, not a repository scan); end to end,
GLK `P14DerivationSyncTests.inboundDrawerRowsCarryThisDevicesExtractionBits` /
`inbound_drawer_rows_carry_this_devices_extraction_bits` and the federation
session `DaemonFederationInboundBitsTests` (apps/mootx01).

## § DRAWER_STORE_FORWARDING: every DrawerStore impl defines every defaulted method (Rust, 3.51.0)

The Rust `DrawerStore` trait gives most methods a default body: a refusal
(`Err(DatabaseUnavailable("… not implemented for this DrawerStore impl"))`,
the trait saying a backend must implement the method), or a fallback such as
the no-op `and_in_container_fingerprint` and the empty `resolve_node_names`.
Several impls are wrappers that forward to an inner store:
`Arc<dyn DrawerStore>` (for code generic over `S: DrawerStore`, such as the
autonomic governor's sinks), and `InMemoryDrawerStore`, `SqliteDrawerStore`
and `PostgresDrawerStore`, which wrap `DrawerStoreCore`. A wrapper that does
not forward a defaulted method replaces the inner store's behaviour with the
default for every call through it: a refusal fails the call, a fallback makes
it quietly wrong.

**Rule.** Every top-level `impl DrawerStore for X` in LocusKit's `src` defines
every trait method that has a default body, except a default that only
composes other trait methods and that `DrawerStoreCore` does not override
(`metadata`, `has_association_between_drawers`, `all_active_tunnels`,
`taxonomy`, `atomic_file_conflict_proposal`): through a wrapper such a
default computes what the inner store's would.

**Gate.** Tests check two of the forwards the rule requires.
`drawer_store_postgres::forwarding_tests`
(`add_tunnel_audited_reaches_the_wrapped_core`,
`unretire_tunnel_audited_reaches_the_wrapped_core`) checks, over an in-memory
core, that `PostgresDrawerStore`'s `add_tunnel_audited` and
`unretire_tunnel_audited` pass the call to its core.
`drawer_store_forwarding_tests.rs` keeps the behavioural tests
`counts_flag_and_review_work_through_estate_and_a_generic_arc` and
`subject_debt_family_works_on_sqlite_through_estate_and_a_generic_arc`, which
run the forwarded methods on SQLite through `Estate` and through an
`Arc<dyn DrawerStore>` used as a generic store.

**What 3.51.0 forwarded.** `Arc<dyn DrawerStore>`: `count_kg_fact_rows`,
`count_tunnel_rows`, `respond_to_tunnel`, `set_anomalous_flag`,
`and_in_container_fingerprint`. `SqliteDrawerStore` and `PostgresDrawerStore`:
`count_subject_debt_for_producer`, `subject_debt_batch_for_producer`,
`count_subject_refused`, `mark_subject_refused` (before, the subject duty
refused on every SQLite and PostgreSQL estate) and
`and_in_container_fingerprint` (before, a drawer bit clear left the
container's `operationalAND` stale). `PostgresDrawerStore`:
`resolve_node_names` (before, it returned no names, so on a Rust PostgreSQL
estate wing- and room-scoped evaluator reads came back empty, drawer node
names did not resolve and frozen-open fingerprints skipped every drawer;
nothing persisted needs repair, as the names are computed at read time; the
live case `tests/postgres_live_tests.rs` reads wing- and room-scoped rows
through it on a PostgreSQL server named by `PERSISTENCEKIT_PG_URL`). Stale
`operationalAND` left by the old no-op heals on the next non-frozen open,
which rebuilds every room's container fingerprint, so no upgrade step is
added. Swift's `DrawerStore`
is one concrete type with no wrapping implementations, so the rule is Rust's
alone.

**What 3.92.0 forwarded.** The two capture methods that carry a named predecessor, `add_drawer_with_metadata` and `insert_capture_batch_with_metadata`, have default bodies, so the rule covers them. The default refuses a named request with `InvalidContent` before any write, so a wrapper that did not forward them would refuse every named capture the native store supports. `Arc<dyn DrawerStore>`, `InMemoryDrawerStore`, `SqliteDrawerStore` and `PostgresDrawerStore` forward both to the store they wrap; `DrawerStoreCore` implements them, with the one-transaction cascade of § B-2. `rust/tests/integration/store_impls_define_trait_defaults.rs` checks that every product impl defines both methods, not that each definition forwards; `fold_in_parity_tests.rs` runs `add_drawer_with_metadata` with a named predecessor through `Arc<dyn DrawerStore>` over the SQLite and in-memory stores. No Temperare rule checks the pair.

## § FACT_SOURCE_REGRADE: a source re-grade re-derives its facts' access bits (3.47.0; no schema change)

Both ports. Swift `FactSourceRegrade` (internal); Rust `locus_kit::fact_source_regrade`.

A fact takes its source's access policy when it is filed (`KGFact.normalizedForSource` /
`normalized_for_source`, and `add_kg_fact` callers that copy the source bitmap). A refresh never writes access
bits (§ FACT_EXTRACTION, Identity refresh). A change to any access field of the source afterwards is its own
audited event.

- **Trigger (3.53.0).** A drawer adjective write (`mutateAdjective` / `mutate_adjective`, the one
  path every `correctSensitivity`, `correctExportability`, `correctTrust` and consolidation repair takes) whose
  access fields (bits 6-23: sensitivity, exportability, trust) differ before and after.
  - An exportability-only change triggers it, so a source made private takes its facts with it.
  - A state or flag change alone (bits 0-5, 24-63) does not trigger it.
  - When a re-grade runs, all three access fields are re-derived, whichever one changed: each becomes the stricter
    of the source's and the fact's filed-access floor (Floor, 3.57.0; per field since 3.59.0). A fact keeps its
    filed access on the fields it was filed stricter than its source; every other field follows the source both
    ways.
- **Scope.** Every `kg_facts` row whose `sourceDrawerID` is the drawer and whose state is active, pending or
  contested (raw below `accepted`, 3).
  - Facts of other sources are untouched.
  - **Accepted facts (3.55.0).** When the source write tightens its access (Tightening below), the
    source's accepted facts (raw 3) are in scope too. Each one whose source is stricter on some access field leaves
    accepted for contested (raw 2), with its own event (Audit). It then takes the stricter of its own access and the
    source's on each field (3.55.1, `stricter(fact:source:)` / `stricter`):
    - sensitivity: the higher decoded rank;
    - exportability: public only when both are;
    - trust: the higher raw (less trusted), the order `tightens` and the recall filters read; a raw above ambient (6)
      is kept as it is (3.55.2). The typed reader (`KGFact.trust`, `Trust` decode) reads such a raw as ambient, the least
      trusted (3.85.0, the fail-closed decode). The `Trustworthy` filter refuses it too (raw at or above 4), and `trustAtMost` refuses it too: for `trustAtMost(.ambient)` it is stricter than the typed reader (§ B-8c). No local writer produces one, the inbound seam
      refuses one from a peer (Receiver, Refusals), and the upgrade's access-field repair writes a stored one as
      ambient (Upgrade); a re-grade copies its source's trust raw onto active facts as it stands.

    It is never a wholesale copy, so a relaxation that was withheld from an accepted fact is never delivered by a
    later tightening of another field.
    - **Why contested.** It is the cookbook §9.3 edge `δ(accepted, mutate.contest) = contested`, also in the §10
      verb table (`RowStateAutomaton.verbTable`). Contested is the Cluster-A state the review verbs leave, so the
      fact is re-reviewed.
      - The enum-keyed lifecycle table, which `AuditGate` reads, carries the edge too (3.64.0), with
        the other cookbook §9.3 edges out of accepted: supersede, retract (the §10 `withdraw`) and decay. Accepted to
        tombstoned stays refused (S-3), as do accepted to active and to rejected. The table bars only that direct
        edge; LocusKit's expunge protects the row itself (3.67.0): a drawer that has left accepted
        through one of the four audited moves is still never tombstoned (§ S-3 protects the row). The implicit supersession cascade (`findActivePredecessor`, `g_state_cluster` below 3: live
        state active, pending or contested) still skips accepted rows by its own predicate. A named
        predecessor (`CaptureFrame.priorID`, 3.92.0) or an explicit supersede moves one.
      - The demotion event is admitted by the write gate (3.72.0): `FactSourceRegrade.demotionEvent` /
        `demotion_event` calls `AuditGate.admit` / `audit_gate::admit` on verb `contest` from the accepted bitmap, with
        the event name `contestFromSourceRegrade` and its reason, which the floor repair keys on. It admits against
        its own vocabulary (`demotionVocabulary` / `demotion_vocabulary`): the basis and one operational slot,
        `access_floor`, bits 17-36, so the event records the floor it sets. The drawer vocabulary cannot hold that
        slot: its feature_flags, state_extension, lineage_clustering, vault_class and ever_accepted slots overlap those
        bits. Only the slots that change are written (the state, the floor on a held fact, the access fields on an
        arrival); the gate refuses an access raw off its scale, and an event whose bitmaps differ from the intended
        ones is refused. The event bytes are the ones the direct writer wrote; its ID is the gate's content ID (the
        Rust writer already used it, Swift used a random ID). The written row passes the same table check through
        `demoted` (Swift `FactSourceRegrade.demoted(_:operational:provenance:)`, Rust `demoted`). The derivation
        receiver's contested-agrees rule reads the stored state alone, not the event. The same holds
        for an accepted row filed contested on arrival; a refusal there is `constraintViolation` /
        `ConstraintViolation` and names no sent value; on a held fact Swift throws `invalidContent` and Rust returns
        `ConstraintViolation`, naming the fact. A refused arrival demotion refuses the whole inbound row: the row
        write and the demotion share one transaction in both ports (the caller's block, or one the seam opens), so
        it rolls back and nothing is written. The gate admits the name `contestFromSourceRegrade` only on `contest`,
        and the re-grade name `regradeFromSource` only on `mutate`, where SubstrateLib registers both (SUBSTRATELIB_SPEC § 5.3).
      - The re-grade event moves no state and is admitted through `AuditGate.admit` on verb `mutate` (Verb, below).
        The `setSubject` custody event moves no state and is built directly, not admitted through the gate.
      - No production verb moves a fact's state today. The contested fact is served and filtered as contested;
        no fact state verb exists to re-accept it.
    - **Why not in place.** An accepted fact is audit-grade: S-1 admits only trust raws 3-5 at SubstrateLib's store
      check and the `accept` guard alike, and S-4 requires sensitivity at or below elevated. So the source's access
      is never written onto it while it is accepted, and the source's tightening is never refused for its sake.
      An accepted row whose trust is outside {3, 4, 5} (raws 0-2, 6 and 7-63), from before the floor or from a peer, stays readable and can leave accepted (contest, supersede, retract, decay; never expunged while accepted, S-3); every write that keeps it accepted is refused by S-1 until a write moves its trust into 3-5.
    - **Which facts move.** Only those whose source is stricter on some field. An accepted fact the source is
      nowhere stricter than (for example, the source's trust raw falls below canonical, which S-1 would refuse)
      stays accepted and is not written.
    - **A relaxing write** (no field tightens) never touches an accepted fact.
    - **A mixed write** (one field tightens, another relaxes) demotes. The fact takes the tightened field and keeps
      its own value on the relaxed one.
    - **After the demotion** the fact is contested, so later re-grades of its source move it as any contested fact,
      but never below the access it held while accepted: the demotion records that access as its floor (Floor,
      3.57.0).
    - **Where facts arise.** Facts copy their source's whole adjective bitmap when filed, state included, so the
      accepted facts are those of an accepted source. The correction path refuses a correction on any drawer that
      is not active, before `AuditGate.admit`, with `disciplineViolation` (6.3.0, S-40), so a tightening meets
      accepted facts only after a sync write moves their source out of accepted (a concurrent peer's correction
      that wins the row), or in an estate written before this rule (Upgrade).
  - **Retired rows are untouched** (superseded, decayed, withdrawn, expired, rejected, tombstoned). A refresh that
    inherits a withdrawn id takes only the id and never revives the row.
- **Tightening (3.55.0).** `tightens(prior:after:)` / `tightens` holds when any of these holds:
  - the decoded sensitivity rank rises (a raw outside the tiers ranks secret);
  - exportability leaves public (raw 32; any other raw reads private);
  - the trust raw rises. Trust raws order from verbatim (0) to ambient (6), most to least trusted. The default
    recall filter (`Trustworthy`, raw below 4) and `trustAtMost` read that order. A raw above 6 is unknown and
    ranks least trusted.

  The local write compares the drawer before and after. The seam compares the held row with the inbound one. A
  prior that is unknown (a drawer that lands after its facts, or a held row whose bitmap cannot be read) counts as
  a tightening; the per-fact check still guards each accepted fact.
- **Write (3.57.0).** The fact's adjective bitmap becomes `stricter(merge(fact, source), floor)`: the merge is
  `(fact & ~ACCESS) | (source & ACCESS)` (`regraded`) for a held drawer, and each access field is then raised to the
  fact's filed-access floor (Floor below). `ACCESS` is bits 6-23 (sensitivity, exportability and trust; Swift
  `FactSourceRegrade.accessMask`, Rust `ACCESS_MASK`).
  - A demoted accepted fact takes `stricter(fact, source)` instead (Accepted facts above), and its state field becomes
    contested. Otherwise the state field, bits 24-63 of the adjective, the operational bitmap outside the floor
    (review bit 15 included), provenance and every other column are never written.
  - A fact already equal gets no write and no event, except that an unrecorded floor holding a field is recorded
    in a write of its own (Floor, 3.59.0).
  - Every written fact is active, pending or contested, so the only invariant a re-grade can meet is I-22, which a
    gate-admitted source already satisfies. A local re-grade is never refused.
- **Floor (3.57.0, per field since 3.59.0).** A fact keeps, per access
  field, the value this device filed it with where it filed it stricter than its source, and a re-grade never
  lowers that field below it. Every other field follows its source both ways. Tightening still reaches every fact;
  relaxing a source lowers a fact to the source's access except on its floored fields.
  - **Where it lives.** KGFact operational bits 17-36 (§ KGFact operationalBitmap bits 17-36): bit 17 says the floor
    is recorded, bits 18-35 hold its three access fields (the adjective's bits 6-23 shifted left 12), and bit 36
    (3.59.0) says the floor is final, treated per field and never re-derived: it was recorded per field or is a
    stored whole floor conservatively marked by the upgrade while `sourceDrawerID` is empty or names no drawer row
    (6.4.0), with its fields kept as stored, or marked by a live re-grade write that meets it (S-289), recording its fields
    through Never I-22; a demotion can strengthen them to the accepted access. Accessors
    `KGFact.accessFloor` / `access_floor()`; helpers `floor(operational:adjective:source:)` / `floor`,
    `stricterFields(_:than:)` / `stricter_fields`, `recordingFloor` / `recording_floor`. No schema change.
  - **Which fields are floored (3.59.0).** A field with no floor holds its laxest value (`laxestAccess` /
    `LAXEST_ACCESS`: sensitivity normal 0, exportability public 32, trust raw 0). The merge passes such a field
    through, so no further bit records which fields are floored. Bit 36 (`accessFloorPerFieldMask` /
    `ACCESS_FLOOR_PER_FIELD_FLAG`) is set on every floor `recordingFloor` / `recording_floor` writes; bit 17 set with
    bit 36 clear is a floor recorded whole by a 3.57.0-3.58.1 build, which only the upgrade repair reads as such
    (Upgrade); on a covered active, pending or contested fact with no held source the repair marks it with bit 36
    and keeps its fields as stored (6.4.0). A live re-grade
    write that meets one also marks it, recording its fields as stored through Never I-22 (S-289). Exportability's laxest raw is 32, not 0: a floor is
    built from `laxestAccess`, never zero-filled, or every fact would be floored private. A floor with secret
    sensitivity records private exportability (Never I-22), so a fact floored secret never follows a public source's
    exportability, as I-22 requires.
  - **Why a new field.** Nothing recorded all three filed fields per fact. Provenance is the source drawer's, copied
    verbatim: its bits 30-35 are the drawer's capture-time sensitivity (the Jev gate's input), not the fact's, and it
    carries no exportability or trust. Arrival writes no audit event, so the audit log does not record an arrived
    fact's filing.
  - **What it is.** The fields this device filed the fact stricter than its source (`stricterFields`: the decoded
    sensitivity rank above the source's, private under a public source, a trust raw above the source's):
    - **Filed here.** A fact holds its filed access until a re-grade first reads its floor, so an unrecorded floor
      reads as the fields the fact holds stricter than its source before the write (the source after it when the
      prior is unknown; with no source at all, every field, fail-safe). The first re-grade that reads it records it:
      in the fact's own write, or, when the access is left equal and a field is floored, in a write of its own with
      reason `filed-access floor recorded from source <id>` (otherwise a later re-grade would read it against a
      stricter source and lose the field). A fact filed under its source's access (`normalizedForSource`, every
      local filing) has no field floored. Every later writer of the operational bitmap keeps bits 17-36 (an
      identity refresh writes only the extraction axes; accept, withdraw, retire and the vector bit are
      read-modify-write). The insert builder (`kgFactValues` / `kg_fact_values`) masks bits 17-36 off every insert,
      as it masks bit 14, so a caller's bitmap never brings a floor this device did not record.
    - **Arrived (3.59.0).** A new row's floor is, per field, the stricter of the sender's floor and
      the fields it is filed stricter than its held source (after the arrival merge, Arrival below).
      - The sender's floor is the sent operational bits 17-35, read only when bit 17 is set and only through this
        rule (`readableFloor` / `readable_floor`), without its trust field (`withoutTrust` / `without_trust`): the
        arrival merge files the held source's trust, so a peer's floor never pins a fact less trusted, out of default
        recall. It is validated as the adjective is: a sensitivity that is not one
        of the four tiers, or secret with public, is refused (`constraintViolation` / `ConstraintViolation`, naming
        the field, never the value). A sent bitmap with bit 17 clear has bits 18-35 cleared.
      - With no held source, the floor is the sender's; when the sender sent none it stays unrecorded, and the
        re-grade that runs when the drawer lands reads it against the landed drawer, from the fact as the arrival
        merge would file it (`apply(..., landing:)` / `landing`), so the fact-first and drawer-first orders record the
        same floor, trust included.
      - A covered row is filed at least at its floor on each field.
      - A peer can add floor fields; it cannot remove the ones this device's arrival rule sets, and the two devices
        converge after a relaxation instead of the receiver keeping its arrival access.
      - A row this device already holds keeps its recorded floor, and an upsert of it is raised on each field to its
        floor (3.57.1) and, since 3.59.0, to its held source's access, so a peer never lowers it below either (a
        per-field floor alone leaves the unfloored fields at their laxest). `kg_facts` sync append-only, so no engine
        sends such an upsert today; the rule holds on that path anyway; when no floor is recorded yet, that upsert records the held row's
        floor (against its held source) before it moves the access (3.57.2). A new row with no adjective has the
        peer's floor bits cleared.
    - **Demoted.** An accepted fact a tightening demotes takes, as its floor, the stricter of its
      floor and the access it held while accepted, on every field; an accepted arrival filed contested takes the
      access it was sent with, joined with the sender's floor. A later relaxation therefore never lowers it below its
      accepted access.
  - **Never I-22 (3.57.1).** A floor is a lower bound every later re-grade merges with, so it never holds secret
    and public together: `floor` and `recordingFloor` / `recording_floor` read and record such a value with private
    exportability (`withoutI22` / `without_i22`), and the seam refuses an I-22 adjective or sent floor (Refusals). A
    stored I-22 fact (from an estate written before 3.61.0, when `addKGFact` took a caller's bitmap unchecked) is
    therefore made private by its next re-grade instead of blocking it.
  - **Rule for future writers.** The unrecorded-floor reading holds only while nothing but the re-grade, the seam
    and the upgrade repair moves a fact's access bits 6-23 after filing. Any new writer of those bits must record
    the floor (`recordingFloor`) in the same write, before it moves them. Any writer that moves a fact out of
    accepted (3.59.0) must record its floor first, as the demotion does: the floor-only write skips accepted facts.
    Any writer that moves a fact out of contested (3.59.2) must first make the upgrade repair's demotion reading
    hold: the repair reads demotion events only on contested facts, so a demoted fact moved out of contested before
    the repair has marked its floor (bit 36) would lose the floor its demotion recorded. Every write that records a
    floor sets bit 36, including a live re-grade that meets a stored whole floor: it records that floor through
    Never I-22 and marks it; a demotion can strengthen it to the accepted access (S-289).
  - **Convergence (3.59.0).** Devices that apply the same re-grades to a fact agree after a relaxation whichever
    order the fact and its drawer's tightening reach them, when the receiver holds the tightened drawer first or
    when it holds none, trust included. One case still diverges, fail-safe: a fact that arrives after a tightening,
    while this device still holds the source as it was before that tightening, is floored on the tightened fields,
    because the receiver cannot tell it from a fact filed stricter than its source. Its mirror diverges the same
    way: a receiver that already holds a relaxed drawer when a fact filed under the older, stricter source arrives
    floors the older source's stricter fields. Tables sync on their own, first arrival wins, so these cases are not
    rare; on such a receiver a later publish-through-source does not reach those fields. With a recorded sender
    floor, the two arrival orders agree only when the receiver's drawer is the sender's source. `kg_facts` sync append-only, so the sender's
    later floor never reaches a peer that holds the row. The floor is not compared by the derivation receiver
    (GENIUSLOCUSKIT_SPEC "Received fact rows").
  - **Events.** The re-grade event's operational bitmaps show the floor it recorded; a demotion's after-operational
    carries the accepted floor.
- **Count (3.55.0; 3.59.0).** `apply` returns `Outcome` (`regraded`, `demoted`, and since 3.59.0 `heldUp` /
  `held_up`: the facts whose floor kept a field stricter than a merge that relaxed it, written or
  not; `floorHeld` / `floor_held`). When it demoted any accepted facts or the floor held any up, the local store and
  the seam log the three counts (`Outcome.summary` / `Outcome::summary`, the one line both ports print): Swift through OSLog (`LocusKit`, `LocusKit.InboundSync`), Rust on
  stderr (`[locus_kit] ...`, as the crate has no log facade). The correction verbs' signatures are unchanged.
- **Audit.** One event per written fact, in the source write's transaction. A demoted fact first gets one more
  (3.55.0):
  - **Demotion.** Verb `contestFromSourceRegrade` (Swift `FactSourceRegrade.demotionVerb`, Rust `DEMOTION_VERB`).
    Its before is the accepted bitmap and its after the same bitmap with the state contested; the access move is
    the next event's. The reason names the source change: `contested: source <id> tightened its access from <hex>
    to <hex>` (bits 6-23 in place, lowercase hex). With no known prior it reads `contested: source <id> holds
    stricter access than this accepted fact`. The anchor, actor and stamping are the re-grade event's.
  - **Verb.** `regradeFromSource`, admitted through `AuditGate.admit` on verb `mutate` (SubstrateLib registers
    `Mutate` -> `regradeFromSource`, SUBSTRATELIB_SPEC § 5.3). The row-state automaton admits `mutate` as a self-loop
    on each Cluster-A state (active, pending, contested and accepted; SubstrateLib 2.5.0), and the re-grade selects
    no Cluster-B or Cluster-C facts. The event moves no state: active, pending or contested stays as it is. An
    accepted fact's state moves to contested in its own `contestFromSourceRegrade` event, written first, so this
    event's before is the contested state. The event is validated against the demotion vocabulary (the basis and the
    access floor slot, bits 17-36), so it records the floor it sets, as the demotion event does. LocusKit's
    declared-state guard runs before the gate. The `setSubject` custody event stays a direct build, not admitted
    through the gate.
    The access-field repair (`repairAccessField`) keeps its own builder: its events are not re-grades.
  - **Contents.** The before and after bitmaps, the source's udc and QID anchor, the caller as actor, and the reason
    `access re-derived from source <id>`; an event that records a floor and leaves the access as it is reads
    `filed-access floor recorded from source <id>` (`floorRecordedReason` / `floor_recorded_reason`, 3.59.0).
  - **Refusal.** The gate's validate runs the I-22 forbidden-combination check on the bitmap written (a demoted
    fact's is contested, so only I-22 can apply). The writer carries no copy of that check. The gate also refuses an
    access raw off its scale, such as a trust raw above 6. The inbound seam and the upgrade repair refuse or repair
    such a raw before the re-grade reaches the gate, so the gate's refusal backstops corrupt input. Refusals read
    `fact re-grade rejected for {id}:` and roll back the whole write. An undeclared state raw in the written row is
    refused before the gate runs (3.85.1; § B-8c).
  - **Stamps.** Each event has its own HLC, because the audit cursor is exclusive across ties.
    - Swift `DrawerStore` reserves one stamp per event (one per covered fact, two per accepted fact on a tightening;
      `FactSourceRegrade.eventCount`), plus a margin of 8, before the transaction, and only when the write is a
      re-grade. A cascade that needs more refuses with "source facts changed during re-grade;
      retry".
    - Rust stamps each event from the store's clock inside the transaction.
  - **Event id.** The gate's content id of the event's wire fields, in both ports, so Swift and Rust agree for the
    same inputs. The `setSubject` event's id is its own rule.
- **No-op.** On an active drawer, `correctSensitivity`, `correctExportability` or `correctTrust` naming the value
  it already holds writes nothing: no drawer row, no audit event, nothing for sync to carry. On a drawer in any other
  state the correction path refuses the correction before `AuditGate.admit`, whatever the value: `disciplineViolation`
  with `from` and `to` both the drawer's state raw, and nothing written (6.3.0, S-40). The `mutate` self-loops that
  remain on pending, contested and accepted serve identity refresh (raws 0-3 refresh in place) and the other mutate
  writes; only the correction is refused there.
- **Receiver (CONVERGENCEKIT_SPEC I-14).** `kg_facts` sync append-only, so the origin's re-graded fact rows never
  land on a peer; the drawer row does. LocusKit's inbound seam (`InboundSyncStorage`, both ports; in Swift also under
  `SensitivityFilteredStorage`) runs these rules on every sync-tagged write.
  - **Re-grade.** The seam reads the stored drawer before a drawer write. The re-grade runs on the same row store,
    with events in the same audit log, actor `inbound-sync`, when the written row:
    - changes any access field (bits 6-23) of a held drawer, the same trigger as a local write, or
    - is a drawer this device does not hold yet whose facts arrived first. Those facts were filed elsewhere, so each
      takes the arrival merge below (the stricter of what it carries and the drawer), never a wholesale copy. The
      re-grade writes nothing for facts that already match.
  - **Atomicity.** The drawer write and the re-grade share one transaction: the caller's block, or one the seam opens
    on a direct write. A refusal therefore leaves nothing written, whatever the engine's conflict policy.
  - **When a re-grade is planned.** A drawer not held yet plans one only when its facts arrived first (accepted ones
    included), so a new drawer with no facts costs no transaction. A held drawer whose stored bitmap cannot be read
    counts as changed, and as a tightening. The plan carries the held row's bitmap as the prior, so a peer's
    tightening contests this device's accepted copies with the same rule and events as a local one (actor
    `inbound-sync`), and a peer's relaxation leaves them.
  - **Reads before the transaction.** The plan, the device-local bit rule and the arrival rule read before the
    write's transaction. That is sound because every engine applies inbound records one at a time, and the re-grade
    re-reads inside the transaction. A local re-grade of the source that commits between the arrival read and the
    fact's insert is not covered: the fact keeps the access it was filed with until the source's next re-grade.
  - **Arrival.** A `kg_facts` row this device does not hold yet, in scope and with its source held, is filed under
    the stricter of what the peer sent and what the source holds here (`arrived(sent:held:)` / `arrived`). Without
    this, a fact a peer filed before it saw a re-grade this device already applied would keep the older access for
    good, since no later trigger reaches it.
    - **What it takes from each side.**
      - **Sensitivity.** The higher decoded sensitivity rank, written as its canonical raw. A raw outside the four
        tiers ranks as secret.
      - **Exportability.** Public only when both sides are exactly public (raw 32); anything else files private.
      - **Trust.** The held trust: this device's current grade of the source. Trust does not gate export or sync,
        but default recall filters on it (`Trustworthy`).
      - **Floor (3.57.0; 3.59.0).** The row's floor is the stricter of the sender's floor and the fields it is filed
        stricter than the held source (Floor above).
      - Every other bit is the peer's. Ranks are decoded before they are compared, never raw integers.
    - **It only tightens.** Copying the held value wholesale could make a fact more exportable or less sensitive here
      than where it was filed: for example, a source made private by an exportability-only change the receiver has
      not seen.
    - **Identity (3.55.1).** A `kg_facts` row whose `id` or `sourceDrawerID` is sent as anything but text is refused
      (`typeMismatch` / `TypeMismatch`, naming the column, never the value). Otherwise SQLite would store it past this
      rule.
    - **Letter case (3.55.2).** A drawers or kg_facts row that sends `id`, `sourceDrawerID`, `adjectiveBitmap`,
      `operationalBitmap` or `content` under another ASCII letter case is refused before any read or write
      (`constraintViolation` / `ConstraintViolation` naming the column, never the key or value;
      `refuseCaseVariantColumns` / `refuse_case_variant_columns`). SQLite matches column names ignoring case, so
      such a key would be stored under the real column while every rule that reads the exact name skipped it.
    - **No audit event** for an arrival: the row is filed here as it arrives. A fact that arrives before its drawer
      does get an event, from the drawer's re-grade. The two orders leave different audit trails for the same
      result.
    - **An accepted arrival (3.55.0).** An accepted row under a held source is in scope as well.
      - If the held source is stricter on some field, it is filed contested with the stricter of each field
        (`stricter`, as a demotion of a held fact) and gets one `contestFromSourceRegrade` event (actor
        `inbound-sync`; before is the bitmap the peer sent). The event is written in the same transaction as the
        insert: the caller's block, or one the seam opens on a direct write. The access merge itself writes no event,
        as for any arrival.
      - If the held source is nowhere stricter, it is filed as sent and never widened.
    - **Derivation receiver.** It checks a stored fact's adjective against the artifact's
      (`KGFact.storedAccessAgrees` / `stored_access_agrees`, GENIUSLOCUSKIT_SPEC "Received fact rows"). Outside
      bits 0-23 the two must be equal. The state fields agree when equal, or when the stored one is contested and
      the artifact's accepted (3.55.0): a tightening contested this device's copy. The rule does not ask what
      contested the copy. Only a source tightening contests a fact (no fact state verb exists), and the access
      rule still applies, so access cannot widen through it. The access fields agree in
      either of two cases:
      - **Re-graded.** All three equal the held source's.
      - **Stricter.** Each is at least as strict as the artifact's: the sensitivity rank is at or above it, the
        exportability is private or the artifact's is public, and the trust is the artifact's, the held source's, or
        the stored row's recorded floor's (3.57.0: a re-grade keeps the stricter of the floor and the source) when
        that floor holds a trust: a floor trust at its laxest (raw 0) is no floor and excuses nothing (3.59.0).

      A re-graded or merged row is therefore accepted. A mix laxer than the artifact keeps the result waiting, and so
      does a stored sensitivity outside the four tiers unless it is the artifact's own raw (the typed reader reads such a
      raw as secret, 3.85.0, never as normal).
  - **Refusals.** On drawers and kg_facts, before anything is written (`readableAdjective` / `readable_adjective`;
    tunnels, see below):
    - an `adjectiveBitmap` of any type other than int or bitmap (`typeMismatch` naming the type, never the value),
      because storage coercion would store it past the ceiling gate and the re-grade;
    - **(3.53.0)** an `adjectiveBitmap` whose sensitivity field (bits 6-11) is not one of the four
      tier raws 0, 16, 32, 48 (`constraintViolation` / `ConstraintViolation`, naming the field, never the value).
      A local drawer write files a tier: `AuditGate.admit` / `audit_gate::admit` refuses any other value of the
      sensitivity slot, on capture and on every adjective edit. Production fact writers copy a stored drawer's bits
      (or 0), and the public `addKGFact` / `add_kg_fact` refuse what this refuses (3.61.0, below). Admitted from a
      peer, a raw between the tiers would decode as secret through the accessors (3.85.0), rank as secret in the arrival
      merge, and be copied onto facts by a re-grade.
      In Swift the ceiling gate runs first and refuses a raw above the ceiling itself, with `SensitivityCeilingError`,
      whose text names the row's sensitivity raw (the peer's own 6-bit field, no row content); one at or below the
      ceiling reaches this refusal, which names no value. Rust's ceiling (3.71.0) refuses a raw above the ceiling with
      `ConstraintViolation`, naming the field and the ceiling, never a value. A federation engine counts either
      refusal as a conflict and skips the record;
    - **(3.61.0)** an `adjectiveBitmap` whose trust field (bits 18-23) is not one of the declared
      trust raws 0-6, verbatim to ambient (`trustValues` / `TRUST_VALUES`; `constraintViolation` /
      `ConstraintViolation`, naming the field, never the value). The gate refuses any other value of the trust slot
      on a local drawer write. Admitted from a peer, a raw above 6 is refused by the recall filters
      (`Trustworthy`, `trustAtMost`) and reads as ambient in the typed reader (3.85.0); `Trustworthy` agrees with the typed reader, and `trustAtMost(.ambient)` is stricter than it, refusing a raw the reader places at ambient (§ B-8c);
    - **(3.57.1)** an `adjectiveBitmap` that is secret (raw 48) and public (raw 32) together, the pair I-22 forbids
      (`constraintViolation` / `ConstraintViolation`, naming the fields, never the value). The tier check alone
      admitted it, and under the floor such a fact would have blocked every later re-grade of a public source;
    - **(3.59.0)** on a new kg_facts row, a sent `operationalBitmap` whose floor (bit 17 set) has a
      sensitivity field (bits 18-23) that is not one of the four tiers, or is secret and public together
      (`readableFloor` / `readable_floor`; `constraintViolation` / `ConstraintViolation`, naming the field, never the
      value). The sender's floor is read only through the arrival rule, so it is validated as the adjective is.

    **Tunnels (3.61.0; 3.66.0).** Tunnels carry the same `adjectiveBitmap` layout and sync too, so the seam refuses,
    before anything is written, a tunnels row that sends `adjectiveBitmap` under another ASCII letter case
    (`refuseCaseVariantColumns` / `refuse_case_variant_columns` with the tunnel column set), or one the drawers and
    kg_facts rule refuses: of a type other than int or bitmap, with a sensitivity field off the four tiers, with an
    undeclared trust, or secret and public together, I-22 (3.66.0; `readableAdjective` /
    `readable_adjective`). A tunnel row carries no re-grade.

    **The local tunnel writers (3.66.0; 3.73.0).** Every local tunnel write goes through one stamp-and-check, Swift `DrawerStore.stampedTunnel(_:rows:)` and
    Rust `stamped_tunnel`: `addTunnel` / `add_tunnel`, `addTunnelAudited` / `add_tunnel_audited`, the supersession cascade (single drawer and capture batch), the
    atomic conflict proposal, consolidation, fold-in and the consolidation restamp (Swift
    `updateTunnelAdjBitmap`, Rust `stamp_tunnel_adjective_bitmap`).
    - It refuses, before any write, a bitmap the seam would refuse (`unfileableAccess` / `unfileable_access`;
      `LocusKitError.invalidContent` / `InvalidContent`, naming the field, never the value), as `addKGFact` does.
    - It reads each named endpoint drawer through the writer's own rows (inside a transaction, the transaction's), and
      decodes its tier up (`AdjectiveSensitivity.upward(raw:)` / `from_raw_upward`), so an off-tier endpoint never
      reads as normal. A named drawer that is not held adds nothing.
    - It stores the highest of the caller's tier and the endpoint tiers: the derived tier is a floor, never a
      replacement, so a secret tunnel to an elevated drawer stays secret. The restamp also keeps the tunnel's own stored
      tier (read up) as a floor, so a repair never lowers a tunnel's tier. Every other bit is the caller's; a room-level tunnel keeps the caller's bitmap.
    - It refuses the result when it is secret and public, so a public tunnel to a secret drawer is refused.

    Swift `addTunnel` returns the tunnel as stored (`@discardableResult`), and Swift tunnel capture
    (`Estate.capture(_: TunnelCaptureFrame, now:)`, `Estate+CaptureTunnel.swift`) returns it, stamp included, as Rust `Estate::capture_tunnel` (`estate_verbs/capture_tunnel.rs`)
    does by reading the stored tunnel back. Its `filedAt` is the call's `now` (§ B-1, the capture clock), its metric and
    event are reported at that `now`, and it writes no genesis audit event.

    **`addKGFact` / `add_kg_fact` (3.61.0).** The public fact insert refuses an
    `adjectiveBitmap` with a sensitivity off the four tiers, an undeclared trust, or secret with public, before any
    write (`unfileableAccess` / `unfileable_access`; `LocusKitError.invalidContent` / `InvalidContent`, naming the
    field, never the value). Every peer's seam refuses such a fact, so filing one would leave this device holding a
    row no peer accepts.

    **The ceiling (Swift, 3.61.0).** `SensitivityFilteredStorage` reads `adjectiveBitmap` by exact
    name on every table it gates, so it first refuses an inbound row on any table that sends that column under
    another ASCII letter case (`constraintViolation`, naming the column, never the key or value), and one that sends
    `adjectiveBitmap` as anything but an int or bitmap (`typeMismatch`, naming the column and the type, never the
    value; 3.61.1): the ceiling cannot read such a value, and SQLite's INTEGER affinity would store text "3072" or real
    3072.0 as the integer 3072, secret. Before, either passed the ceiling on proposals, associations,
    learned_references and tunnels.

    **The ceiling, both ports (3.71.0).** Six tables carry `adjectiveBitmap` with the cookbook §2.3
    layout: drawers, tunnels, kg_facts, proposals, associations and learned_references. The ceiling reads the column
    on whichever table a row names, and refuses, in this order, on `insertSync` / `upsertSync` (the storage's and a
    transaction's), writing nothing:
    1. the key under another ASCII letter case (`constraintViolation` / `ConstraintViolation`);
    2. a value that is not an int or bitmap (`typeMismatch` / `TypeMismatch`);
    3. a sensitivity field above the ceiling (Swift `SensitivityCeilingError`; Rust `ConstraintViolation`, naming
       the field and the ceiling, never a value), an off-tier sensitivity raw reads as secret, so it is above every ceiling below secret: under an elevated ceiling a raw such as 8 or 50 is refused here (3.86.0);
    4. a bitmap no row may hold: a sensitivity off the four tiers, a trust above 6, or secret with public, I-22
       (`unfileableAccess` / `unfileable_access`; `constraintViolation` / `ConstraintViolation`, the seam's text).
       The seam refuses the same on drawers, kg_facts and tunnels. Proposals, associations and learned_references
       reach no later rule, so this is their refusal. Under the secret ceiling an off-tier sensitivity is not above the ceiling and reaches this refusal: raws 8, 17, 50 and 63 are refused here, naming the field and no value (3.86.0).

    Swift gained refusal 4 in 3.71.0. Rust gained the ceiling in 3.71.0: Swift's ceiling's inbound half,
    `locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage`. In both ports an inbound tombstone deletes
    nothing when any row it matches is held above the ceiling (3.71.1). The guard reads every match with
    the tombstone's own predicate, which names the UUID and both its text spellings, so one key can match a row per
    letter case.

    **Precondition for syncing proposals, associations or learned_references (3.71.1).** None of the three
    is in a sync manifest today. Their local writers (`addProposal`, `addAssociation`, `addLearnedReference` and the
    Rust twins) do not refuse an unfileable bitmap, and the upgrade's access-field repair covers drawers, kg_facts
    and tunnels only. Before any of the three joins a manifest, its writer must refuse what refusal 4 refuses and the
    repair must cover it. Otherwise a row this device files would be refused by every peer, silently. The shared case list
    `LocusKit/Tests/Conformance/sensitivity_ceiling_v1.json` sends every case on all six tables and every write path
    in both ports: Swift `SensitivityCeilingConformanceTests` and Rust `sensitivity_ceiling_conformance.rs`. The case list pins the off-tier reading (3.86.0): raws 5 and 8 under an elevated ceiling are refused by refusal 3; raws 8, 17, 50 and 63 under a secret ceiling are refused by refusal 4; a held raw 8 or 50 under an elevated ceiling is kept by a tombstone, and a held raw 50 under a secret ceiling is deleted.

    An estate with no readable `estate_uuid` also refuses.
  - **Clock.** The seam stamps from the estate clock (§ Estate audit stamp), the generator the estate's store
    stamps from, so its stamps and the store's form one sequence. The seam is constructed with the caller's clock
    (Swift `InboundSyncStorage(wrapping:now:)`, Rust `InboundSyncStorage::new(base, now)`), a provider of the
    current time, and reads no clock itself (I-6). Each apply, regrade or erase takes its time from that provider
    once. The product's constructors (apps/mootx01, Mootx01-App) pass the wall clock; a test passes a fixed one.
    That time only sets the clock's floor.
    An exhausted clock (R-295) refuses the write with `StorageError.constraintViolation` /
    `StorageError::ConstraintViolation` carrying `InboundSyncStorage.clockExhaustedRefusal` /
    `inbound_sync::CLOCK_EXHAUSTED_REFUSAL`, the same bytes in both ports: "R-295: the HLC counter is exhausted: the
    write is refused with nothing written". The write's transaction rolls back and the clock is left as it was. The
    upgrade backfills, which draw from the same estate clock (`AcceptedFactRegrade`, `LaxFactRegrade`,
    `AccessFieldRepair`; Rust `backfill_accepted`, `backfill_lax`, `access_field_repair::backfill`), refuse the same
    way. The Swift CloudKit pull loop counts this refusal as a conflict and does not retry it (S-694).
- **Gating (ADR 0203, ADR 0204).** Every step below runs only on an estate whose stamp is below the step's target,
  so a current estate runs none and reads no row. The access-field repair is a function in LocusKit's
  schema-migrations target that takes the `SchemaUpgradeAdmission`
  (`repairLocusKitAccessFields(storage:admission:now:)` / `repair_locus_kit_access_fields(storage, admission,
  now_ms)`); GeniusLocusKit's 1.15 → 1.16 estate-format
  capsule is its one caller, so it runs once per estate, on an estate below 1.16. The capsule is its gate: format
  1.16 and the write gate landed together, LocusKit has no schema version of its own for them, and the repair
  carries no stamp check. It checks the admission first (without it, `SchemaUpgradeNotAdmitted` and nothing
  changes), then opens through `openCurrent`, then repairs. It returns `AccessFieldRepair.Counts` (drawers, kgFacts,
  tunnels, forbiddenCombinations), with no S-41 counts. The KGFact identity backfill runs
  inside the v10 → v19 hop (§ The migration hops). Neither is reached outside the schema-migrations target, which
  only `mootx01 upgrade` and the kits' public upgrade routines link. The accepted-fact and lax-fact re-grades are queued work, not upgrade
  steps: the upgrade queues them (the queue below) and LocusKit's slow-drain queue duty runs them after the upgrade,
  in `--offline` mode inside it. Status: on develop `mootx01 upgrade` runs all four on every SQLite estate on every
  run; the ADR 0203 conversion gates them.
- **Upgrade (3.55.0; 3.57.0; 3.59.0; 3.61.0; 3.68.0).** `mootx01 upgrade` runs the fact source re-grade repair once
  per SQLite estate, after the KGFact identity backfill (which files legacy facts that carry no access bits), in four
  transactions (INSTALLER `upgrade` step list):
  - **the access-field repair (3.61.0)**, first, so the re-grades read declared values
    (Swift `AccessFieldRepair.backfill(storage:now:)`, Rust `access_field_repair::backfill`). Every drawer, kg_fact
    and tunnel whose sensitivity field is off the four tiers is mapped up to the next stricter tier (1-15 to 16,
    17-31 to 32, 33-47 to 48, and 49-63 to 48), and one whose trust field is above ambient to ambient (6). A drawer or
    fact that is then secret and public, or already was, is written private (I-22, 3.61.1), and so is a tunnel
    (3.66.0). Every other bit and column is kept, `content_fingerprint` included: the repair computes no fingerprint.
    LocusKit's fingerprint refresh queue duty (`DrawerFingerprintRefresh` / `drawer_fingerprint_refresh`), which
    the upgrade queues after the 1.15 → 1.16 capsule, rewrites every stale fingerprint, the repaired rows included
    (ADR 0203 item 5; `--offline` drains it in the same process). Status: on develop the repair refreshes a repaired
    drawer's fingerprint in the same update (3.61.1). A drawer row that does not decode
    is still repaired, so one bad row never blocks the step (3.61.2); the count of such rows, and no id
    or content, is logged (Swift OSLog `LocusKit.AccessFieldRepair`, Rust stderr; 3.61.3). One `repairAccessField` event per
    written row (actor `mootx01-upgrade`; the reason names the table and the cause, an undeclared value or I-22 on a
    declared row, and no content: `AccessFieldRepair.reason` / `reason`), and the step reports the count per table.
    A written row whose new bitmap fails a forbidden combination (`ForbiddenCombinations.check` /
    `check_forbidden_combinations`, the state read from the written bitmap; an accepted row tightened above
    elevated, S-4, for instance) is written anyway, since the repair only tightens and nothing leaks, and counted
    (`Counts.forbiddenCombinations` / `forbidden_combinations`, 3.66.0); the count, and no id or
    content, is logged and the step reports it. A gated edit is refused while its resulting bitmap still fails a
    forbidden combination. A row whose state raw is undeclared is counted and written the same way (3.85.1):
    `fileable` returns false for it, so the repair writes it and counts it in `forbiddenCombinations` /
    `forbidden_combinations`. The log names both cases, a row that fails a forbidden combination and a row that
    carries an undeclared state; this step makes no refusal claim for an undeclared-state row, since the gate that
    refuses edits decodes state in SubstrateLib.

    **Accepted rows outside S-1 (6.2.0; S-41).** On every run, this existing pass also counts accepted drawers
    (`Counts.acceptedOutsideFloorDrawers` / `accepted_outside_floor_drawers`) and accepted `kg_facts`
    (`Counts.acceptedOutsideFloorFacts` / `accepted_outside_floor_facts`) whose trust raw is outside 3-5, read on
    the post-repair value. Only a declared accepted state counts; an undeclared state is not accepted. These
    report-only counts are excluded from `total`, which remains the sum of the three tables' access writes.
    The pass rewrites nothing new for these rows and adds no upgrade step. A second run reports the same counts
    and writes nothing more. Only the counts, no id or content, are logged (Swift OSLog
    `LocusKit.AccessFieldRepair`, Rust stderr).

    A drawer the repair does not write keeps its stored fingerprint; the refresh below rewrites a stale one (3.68.0: the
    unset-lineage refresh of 3.66.0 moved there). A second run writes nothing. It stamps from the estate clock (§ Estate audit stamp) at the
    step's time. Such rows predate the gate's legal values; every peer refuses them and nothing else repairs
    them;
  - **the fingerprint refresh (3.68.0)** (Swift `DrawerFingerprintRefresh.backfill(storage:)`,
    Rust `drawer_fingerprint_refresh::backfill`), second. Every drawer row that decodes and whose stored
    `content_fingerprint` is not the one it hashes to now (B-7c) has it rewritten, in one transaction, with no audit
    event (the fingerprint is derived, not an access field), and the step reports the count. That covers a drawer an
    earlier Rust build stored, hashed from the lowercase UUID text, and a drawer whose unset lineage was hashed from a
    random UUID (§ Unset lineage on decode). A Rust-written row is not told apart: every row is recomputed and compared,
    so a Swift-written row and a row already refreshed write nothing, and a second run writes nothing. A row that does
    not decode keeps its stored fingerprint; their count, and no id or content, is logged (Swift OSLog
    `LocusKit.DrawerFingerprintRefresh`, Rust stderr);
  - the accepted-fact re-grade (Swift `AcceptedFactRegrade.backfill(storage:now:)`, Rust `backfill_accepted`),
    below;
  - **the lax-fact re-grade (3.57.0)** (Swift `LaxFactRegrade.backfill(storage:now:)`, Rust
    `backfill_lax`). 1.1.x estates had no cascade, so their active, pending and contested facts can be laxer than
    their sources. Each such fact with a held source moves to the stricter of its own access, its floor and its
    source's on each field, never to anything looser, with one `regradeFromSource` event (actor `mootx01-upgrade`)
    and its floor recorded, in one transaction. A second run writes nothing. It stamps from the estate clock
    (§ Estate audit stamp) at the step's time. It returns how many facts it wrote and how many of those had
    their floor read against the source today (Swift `LaxFactRegrade.Counts { regraded, fellBack }`, Rust
    `LaxRepair { regraded, fell_back }`; 3.62.0), and how many of those had a floor field cleared by the source's
    audit trail, with the fields summed (`trailCleared`, `trailClearedFields` / `trail_cleared`,
    `trail_cleared_fields`; 3.65.0); the step prints each of these counts when it is not zero. A second run counts
    nothing.
  - **The fact with no held source (6.4.0).** A covered fact whose `sourceDrawerID` is empty, or names no drawer row, has
    nothing to re-derive from. A floor recorded whole (bit 17 set, bit 36 clear) is marked: bit 36 is set and no other
    bit or field changes, so the stored floor payload is kept even when it is not canonical, and no field is re-derived
    or relaxed. Each marked fact takes one `regradeFromSource` event through `AuditGate.admit` (verb `mutate`, actor
    `mootx01-upgrade`, the estate clock, anchored at `udcQid("", "")`, Rust `udc_qid("", "")`), with reason
    `stored whole access floor marked per field without a source (sourceDrawerID: <ID>)`, where `<ID>` is the stored
    `sourceDrawerID`, possibly empty. Its before and after snapshots differ only in bit 36. A covered fact with no source
    and no recorded floor, or with bit 36 already set, is not written. The marker-only write counts in `regraded` and in
    no other counter; `fellBack` and `trailCleared` exclude it. The whole run is one serializable transaction, so an
    error rolls back every write it made. A second run writes nothing and adds no audit event. The marker is
    conservative (ruling S-132, option B item 1): the upgrade never re-derives a floor carrying bit 36, so the fields a
    stored whole floor holds stay floored even where a later source would hold them less strictly.
  - **The floor of a fact filed before 3.57.0** (3.59.0, 3.62.0) is the fields it
    was filed stricter than its source, read against the source **as it stood at the fact's filing**. For 1.1.x field
    estates no writer moved a fact's access bits after filing, but 1.1.x had no cascade, so a source could move after
    its facts were filed; read against the source today, a fact filed at its source's access under a source the user
    relaxed afterwards would be floored at its filed access.
    - **The source at filing** (Swift `FactSourceRegrade.sourceAccess(at:trail:today:)`, Rust `source_access_at`;
      3.62.1). The source drawer's audit events are read in HLC order, skipping GeniusLocusKit's observability
      events (actor `sensitivity-audit` or `grant-audit` with one of their six grant and sensitivity verbs, payload
      bitmaps; 3.62.3, verbs 3.62.4: an owner or agent may carry those names), and
      must **replay to the row**: each event
      after the first starts from the access the walk holds (its before-bitmap's bits 6-23, or with no before-bitmap
      its after-bitmap's), and the last leaves the access the row holds today. A single stray or planted event that
      does not chain with the real ones is refused this way; a consistent forged chain is not, since the trail
      carries no proof of origin. The reading trusts the estate's audit log as its history: audit events reach it
      only from the estate's own writers and from replication or hydration of the same estate, which copies
      `kg_facts` rows as stored too, and no peer sync path delivers them (3.62.2). On an
      unbroken chain the source's access at filing is the access after the last event whose HLC physical time (ms) is
      at or before the fact's `filedAt`; an event in the same millisecond counts as before (a batch capture seeds its
      stamp from the drawer's `filedAt`, which its facts share). With no event that early it is the first event's
      after-access when that event is a capture (no before-bitmap; a capture stamped after the filing by a clock
      running ahead), checked by the chain. A first event with a before-bitmap (a drawer captured by a build that
      wrote no capture event) is not read: nothing checks where a trail starts (3.62.2). A replicated event of the same estate stamped by a clock running behind
      can read as before the filing; the error is bounded by the skew. The value is read as the access-field repair
      maps a row (undeclared values up, secret with public private); the repair's own events are in the trail.
    - **Fallback.** When the trail does not give the access at filing (empty, an access change with no audit event,
      an event that does not start where the one before left off, or a first event after the filing that is not a
      capture) or the fact's `filedAt` does not read, the floor is read against the source today, the fact is
      counted, and its event reason ends with `; floor read against the source today: the source's audit trail does
      not give its access at filing` (Swift `FactSourceRegrade.floorReadTodayNote`, Rust
      `FLOOR_READ_TODAY_NOTE`), so such floors can be found later; they carry bit 36 like any other.
    - **A field the trail clears is noted** (3.65.0). The step trusts the estate's audit log as
      built. When the floor read against the source at filing leaves unfloored a field that the floor read
      against the source today would have floored, the written fact is counted and its event reason ends with
      `; floor fields cleared by the source's audit trail at filing: ` followed by the cleared fields, named
      `sensitivity`, `exportability`, `trust` in that order and joined by `, ` (Swift
      `FactSourceRegrade.trailClearedNotePrefix`, `trailClearedFields(today:filing:)`, `trailClearedNote(_:)`; Rust
      `TRAIL_CLEARED_NOTE_PREFIX`, `trail_cleared_fields`, `trail_cleared_note`). Both floors are compared as the
      step writes them (I-22 applied). A field the filing reading floors and the today reading does not is not
      named. A floor that fell back clears nothing, so the two notes never share an event. From the notes alone,
      without re-reading the trail, a repair that floors every field the fact holds stricter than either reading can
      find every such fact and the fields to restore. The values to floor them at are on the same event: the fact's
      before-adjective for an unrecorded floor, or the whole floor it replaced (the before-operational floor bits)
      for a recorded one.
      The notes mark the facts whose floor the today reading would have kept. A forged pair under a source that has
      since tightened to at least the fact's access clears a floor that neither reading keeps: no note is written,
      and a repair that floors fields stricter than either reading would not restore it either (3.65.1). A note is
      identified by an event with actor `mootx01-upgrade`, verb `regradeFromSource` and the note as the reason's
      suffix, never by a substring anywhere in the reason.
    - **Not loosened at upgrade.** The step never loosens a fact: a fact whose source was relaxed after its
      filing gets no floor field and keeps its access until the source's next change, which it then follows.
    - **Recorded in the step.** An unrecorded floor that differs from the one the fact reads against its source
      today is recorded by the step (a floor-only write, reason `filed-access floor recorded from source <id>`), so
      no later re-grade reads it against a later source. A fact equal to its source today is not written; a later
      re-grade reads its floor against the source before that write, which is the source the step saw.
    - **The live re-grade** reads an unrecorded floor against the source before its write. For every fact this
      build files that is the source at filing: every write that changes a drawer's access fields re-grades its
      facts, and the first write records the floor. No live path reads a floor against a later source on a SQLite
      estate the step has run on. A PostgreSQL estate gets no step (forward-only, Bob 2026-10-06), so its 1.1.x
      facts' floors are read against the source before their first re-grade.
  - **Floors recorded whole (3.59.0).** Whole floors came only from dev builds on 2026-10-07 (3.57.0-3.58.1);
    no stable release carries them: the latest stable release, v1.1.4, predates floors. They are outside the upgrade
    contract (S-144, S-289). A live re-grade write that meets one marks it, keeping each field as strict as stored
    through Never I-22 (S-122 item 3); a demotion can strengthen it to the accepted access. Live re-grades cover
    active, pending and contested facts and accepted facts being demoted, not withdrawn facts.
    The upgrade's accepted-fact backfill (`AcceptedFactRegrade` / `backfill_accepted`) marks one when it demotes an accepted fact whose source is stricter. Such a floor has
    bit 17 set and bit 36 clear, and holds the access the fact
    held at its first re-grade, which no earlier write had moved. This step re-derives each of an active, pending or
    contested fact with a held source per field (a fact with no held source is marked instead, see the lax-fact re-grade, 6.4.0): the fields that access holds stricter than the source at the fact's filing (the same
    reading and fallback as above, 3.62.0) stay floored, the rest are cleared. Every floor it writes, and every marker it
    sets, carries bit 36, and a floor carrying bit 36 is never re-derived, so the step re-derives a held-source floor once,
    on the first upgrade that sees it, and a later upgrade never clears a field a source tightening has since met.
    - **Floors carrying bit 36 are not re-derived under the filing-time reading (3.62.0).** Bit 36 also marks the
      floors this build records live: first recordings, demotions, and arrival floors that join a sender's floor
      (Floor, Arrived). Reading those against the drawer's trail would clear a sender floor's fields. The 3.59 step that
      marked a floor may also have raised the fact's access to its source, so a field it cleared cannot be restored
      from the row. Such floors exist only on dev and lab estates that ran a 3.59-3.61 upgrade.
    - A contested fact whose audit history holds a `contestFromSourceRegrade` event keeps its floor whole: it is the
      access it held while accepted. A recorded one is kept and marked; one demoted by a 3.55.0-3.56.x build,
      which recorded no floor, takes its whole access, the stricter of its accepted access and its source's.
    - A fact whose recorded floor alone changes is written too, with one event, reason `filed-access floor recorded
      from source <id>`; its access only tightens.
    - Reading the source at filing removes both residues of the 3.59 reading: a fact the whole floor held above a
      source relaxed since is no longer held, and a field the source has since tightened to meet stays floored. They
      remain only where the floor falls back to the source today (noted on the event), because the row cannot tell a
      field filed under a stricter source from one that arrived stricter.
    - A second run writes nothing: every floor the step writes, and every marker it sets, carries bit 36.
    - PostgreSQL is forward-only (Bob 2026-10-06): a floor recorded whole there keeps its fields.

  The accepted-fact re-grade:
  - **What it repairs.** An accepted fact whose source was tightened before this rule kept laxer access, and no
    later write reaches it until the source tightens again. The step demotes every accepted fact whose source is
    stricter on some field, giving it the stricter of each field (`stricter`), with the same two events (actor
    `mootx01-upgrade`), in one transaction. No field of the fact widens.
  - **What it leaves.** A fact its source is nowhere stricter than stays accepted. Active, pending and contested facts
    are the lax-fact re-grade's; retired facts are not re-graded.
  - **Idempotence.** A demoted fact is contested, so a second run demotes nothing.
  - **Clock.** The estate clock (§ Estate audit stamp), stamped at the step's time.
  - **PostgreSQL** is forward-only and skipped.
- **Not covered.** A fact stricter than its source in a stored estate keeps its stricter fields (it is never
  loosened). Provenance is not re-derived.

Gates: Swift `FactSourceRegradeTests`, Rust `fact_source_regrade_tests`:
- raise and lower, with one event per fact;
- other sources, review bit, withdrawn rows and state unchanged;
- trust; exportability alone (one event per fact; accepted and retired facts untouched); the identical no-op,
  exportability included;
- a peer's exportability-only change at the seam, on the direct and transaction paths;
- the held value on a withdrawn drawer refused;
- accepted facts under a tightening of sensitivity, trust or exportability: contested, under the stricter of each field
  (here equal to the source's access, as only one field moves), one demotion and one re-grade event each with distinct
  stamps, the tightening committed;
- a governed column sent under another letter case refused on kg_facts and drawers; `stricter` reading trust in the
  order `tightens` does;
- a relaxation (sensitivity, exportability, and trust raw 3 to 1) leaving accepted facts untouched; `tightens` itself;
- a peer's tightening contesting accepted copies on both paths (a mixed change taking the stricter of each field), and
  a peer's relaxation leaving them;
- a relaxation withheld from an accepted fact, then an unrelated tightening, locally, from a peer and through the
  backfill: the fact never becomes public;
- a `kg_facts` row whose `id` or `sourceDrawerID` is not text refused, nothing written;
- accepted facts arriving before a stricter drawer; an accepted arrival under a stricter held source (contested,
  one demotion event, direct and in a caller's block) and under a laxer one (as sent);
- the upgrade backfill, and a second run;
- a fact already matching, with bits 24-63 kept;
- the peer re-grade at the seam on the direct and transaction paths;
- a late fact's arrival; facts arriving before their drawer;
- arrival only tightening exportability and sensitivity, with ranks decoded;
- a drawer arriving after its facts never widening them;
- the receiver agreement (the held triple, or at least as strict as the artifact; lax mixes refused);
- a refused peer re-grade writing nothing;
- an unreadable `adjectiveBitmap`;
- a drawer or fact sent with a sensitivity raw between the tiers or above secret (8, 17, 50, 63), held or new, on `insertSync`,
  `upsertSync` and the transaction path: refused as a constraint violation naming no value, nothing written (above the ceiling under an elevated ceiling, an unfileable sensitivity under the secret ceiling, 3.86.0); a tombstone keeps a held row of that kind under an elevated ceiling and deletes it under the secret ceiling;
- (3.57.0) the floor bits; a fact filed secret under a normal source staying secret through a sensitivity, a trust and an
  exportability-only re-grade, locally and from a peer; tightening above the floor and relaxing back to it; an arrived
  fact keeping the floor it was filed with, a peer unable to set or rewrite it; the demoted-fact sequence (accepted,
  tightening, relaxation, unrelated tightening) never ending looser than the accepted access, locally and from a peer;
  the lax-fact repair and its second run, source-held and source-less (6.4.0); the receiver's trust agreement with a floor; making a source public stopping
  at a private floor, locally and from a peer; (3.57.1) an I-22 fact refused at the seam with the public source's next
  correction committing; a held-row upsert never lowering a fact below its floor; the insert masking floor bits; a
  receiver that gets a tightened fact before its drawer keeping its arrival access as the floor.

The real engines: GLK `P14DerivationSyncTests.regradeAfterAcceptanceReachesTheReceiver` /
`a_source_regraded_on_the_producer_after_acceptance_reaches_the_receivers_facts_through_the_engine` and
`receiverRegradeBeforeArrivalStillAccepts` /
`a_receiver_trust_regrade_before_the_result_arrives_still_accepts_with_the_held_trust`; and, for accepted facts,
`demotedBeforeAcceptanceStillAccepts` / `facts_contested_on_the_receiver_before_acceptance_still_accept_their_result`
and `demotedAfterAcceptanceIsRetained` / `a_fact_contested_after_its_result_was_accepted_is_retained_on_the_next_lap`.
The upgrade step: `UpgradeFactSourceRegradeRepairStepTests` / `fact_source_regrade_repair_step_tests` and
`UpgradeAccessFieldRepairStepTests` / `access_field_repair_step_tests` on fixture estates. Undeclared access values
(3.61.0): `SensitivityTierCleanupTests` / `sensitivity_tier_cleanup_tests` (`addKGFact` refusals, the tunnel and
trust refusals at the seam, and in Swift the ceiling's letter-case probe on every gated table); the mapping itself,
`access_field_repair::tests`.

*End of LocusKit Specification.*

## § FACT_STATE_SYNC: every device holds the same state for a fact (3.77.0)

**Status.** Design, revision 2.1. No LocusKit code in either port implements it.
- Revision 1 was rejected in architecture review: a remoteWins register does not converge on CloudKit.
- Revision 2 was accepted with conditions. Conditions 1-4 are taken here. Condition 5: if the review bit (D2) is
  folded into this design, a revision 3 returns to architecture review before implementation.

The rule the design serves, with the state table it reads: every state change of a fact, accepted or not, reaches
every device.

### The defect

- `kg_facts` sync append-only (CONVERGENCEKIT_SPEC I-14): a row's first arrival is applied, and a later change to a
  row the receiver holds is not.
- A fact's state (`adjectiveBitmap` bits 0-5) changes after filing (D2 lists the writers). None of those changes
  reaches a device that already holds the fact.
- Drawer sync is last-writer-wins, so a tighten-then-relax is never seen as a tightening elsewhere.
- Two devices can therefore disagree on a fact's state for good.

### D1. The carrier: a grow-only set of state events

A new table, `kg_fact_states`. Each row is one recorded state change of one fact and is never updated:

| Column | Type | Meaning |
|---|---|---|
| `event_id` | TEXT, primary key | the audit event that made the change on the device that wrote the row, as lowercase 36-byte UUID text |
| `fact_id` | TEXT, indexed | the fact's id, as `kg_facts.id` stores it |
| `state` | INTEGER | the `State` raw the change moved the fact to; never accepted, never tombstoned |
| `revision` | INTEGER | the highest revision this device held for the fact, plus 1 (the first change is 1) |

- **The fact's register** is the maximum of its held rows under D3. It is computed, never stored.
- **Content.** None. No column is encrypted, because there is no content column. A row names a fact id and a state.
- **Schema.** A declaration of its own, kit id `LocusKitFactStates`, version 1: Swift
  `FactStateRegister.schemaDeclaration`, Rust `fact_state_register::schema_declaration`.
  - It also carries the local-only queue `kg_fact_state_catchup` (D7), which has the same columns and never syncs.
  - Both tables are composed into the GeniusLocusKit estate composite. Existing estates gain them through estate
    format 1.17 (D7).
- **Sync.** GLK `DerivationTransferTables.sourceAndArtifactTables` declares `kg_fact_states`: primary key `event_id`,
  policy appendOnly, tombstones allowed, as `kg_fact_canonical_values` is.
  - Every row is distinct and immutable. Neither a CloudKit overwrite nor outbox coalescing per (table, row key) can
    then lose the maximum.
  - Both engines' appendOnly arms, and their HLC side table for tombstones, are used unchanged.
- **Outbound.** GLK's authorizer (`DerivationSyncStorage.derivedTables`, both ports) withholds a row while its fact's
  source drawer may not leave the device, as it does for `kg_fact_canonical_values`.
  - Every key-column branch that names `kg_fact_canonical_values` names this table too.
  - Unlike `kg_fact_canonical_values`, the table is not in `retractions`. `retractions` returns at once for
    `kg_fact_states`, named explicitly, so a permission change never emits a delete of a register row. The key-column
    branches in `scan` and `deleteSync` name `event_id`. Both ports.
  - Both ports' ceiling filters gate rows by `adjectiveBitmap`; neither `kg_fact_states` nor
    `kg_fact_canonical_values` declares that column. Their outbound gate is GLK's authorizer above. No Rust product
    source names a federation engine (§ INBOUND_DEVICE_LOCAL_BITS).
- **Deletion.** Register rows leave a device only with their fact.
  - An inbound tombstone of a register row is refused while its fact is held: the seam deletes nothing and returns
    zero, as GLK's `preserveRetractedRow` does for a retracted row, so the engine writes no tombstone HLC for it.
  - A peer's tombstone of a fact, applied here (a fact retraction), deletes the fact's register rows in the same
    transaction, through the sync-tagged `deleteSync`, so nothing is sent.
  - Why neither delete may be sent: on CloudKit a sent delete removes the record from the zone, and no device that
    joins later would ever see that row.
  - No local path deletes a `kg_facts` row (an expunge scrubs the source drawer and its canonical values and keeps
    the fact row), so no local path deletes register rows.
  - A retracted fact is not re-sent when its source becomes exportable again. That is true of `kg_facts` today, and
    its register rows follow it.

### D2. Writing: the closed set of fact-state writers

Every write that changes a fact's state on this device inserts one row in the same transaction:
- `revision` = the highest revision held for the fact + 1, or 1 when none is held. "Held" reads both tables:
  `kg_fact_states` and the queue (D7), as D3's register does. An increment past 2^31 - 1 is refused.
- `state` = the state written.
- `event_id` = the audit event the write appended.

The writers, both ports, are the closed set this design covers:

| Writer | Swift | Rust |
|---|---|---|
| withdrawal | `DrawerStore.withdrawKGFact` | `DrawerStoreCore::withdraw_kg_fact` (`drawer_store_inmemory.rs`; sqlite, postgres, `estate_verbs` and GLK `withdraw_kg_fact` route through it) |
| replacement retract | `DrawerStore.publishExtractedFacts` | `publish_extracted_facts` and `publish_extracted_facts_with_derivation` (two arms) |
| held re-grade demotion | `FactSourceRegrade` held write | `fact_source_regrade::write` |
| arrival demotion | `FactSourceRegrade.appendArrivalDemotion` (seam) | `fact_source_regrade::append_arrival_demotion` (seam) |
| peer move (D4) | `InboundSyncStorage` | `inbound_sync` |

- The demotions the inbound seam derives (a peer's drawer re-grade, an arrival) are recorded through a plain, not
  sync-tagged, insert. So they are sent: any device that derives a demotion publishes it.
- A seam-derived demotion fires only on accepted to contested, once per fact, so this cannot loop.
- Storing a peer's row (D4) is the only sync-tagged write of the table. The fact move it causes writes its own row
  only in the audit log, never a new register row: the peer's row is the record.

**Writers outside D2:**
- **Offline writers** (`mootx01 upgrade`: `AcceptedFactRegrade.backfill`, `LaxFactRegrade.backfill` and their Rust
  twins) run with no engine attached, so their writes are never sent. They insert their rows into the queue instead
  (D7).
- **Access-only writers** (`AccessFieldRepair` / `access_field_repair`): they write bits 6-23 only. They are not
  state writers.
- **Filing writers.** Filing sets a fact's state from its source drawer
  (`KGFact.normalizedAdjectiveBitmap(forSource:)`), and so does the identity backfill of legacy zero-bitmap rows
  (`KGFactIdentityBackfill` / `kg_fact_identity_backfill`). Every device files and extracts on its own, so two
  devices can file one fact in different states. This design does not cover that divergence.
- **The review bit.** Operational bit 15 (`isProvisional`, `acceptKGFact`) is not a state. It does not sync either,
  and this design does not carry it.

### D3. The order

Row a beats row b when `(withdrawn(state), revision, rank(state), event_id)` is greater, compared in that order:
- `withdrawn(state)` is 1 for withdrawn and 0 otherwise;
- `event_id` compares as bytes.

Withdrawn heads the order. It is the only terminal recorded state, and nothing a fact can record leads out of it, so
a later contested row can never take a register away from withdrawn (revision 2, condition 1). A re-review verb
lifts only a contest, so it does not touch this. The rank:

| State | accepted | active | pending | contested | expired | decayed | superseded | rejected | withdrawn |
|---|---|---|---|---|---|---|---|---|---|
| rank | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |

- Rows are distinct, so the order is total. The register is the maximum over a grow-only set: devices that hold the
  same rows hold the same register, whatever order the rows arrived in.
- Among rows that are not withdrawn, a change made after seeing another has a higher revision and wins.
- Concurrent changes share a revision, and the state further from accepted wins.
- A withdrawal beats any demotion, earlier or concurrent. Contested to withdrawn is a lifecycle edge; the reverse is
  not.
- Example: a fact held accepted behind its register (a refused move) is demoted at revision max + 1. That contested
  row still loses to a withdrawn row at revision max.

### D4. Receiving: LocusKit's inbound seam

On a sync-tagged insert into `kg_fact_states` (`InboundSyncStorage`, both ports), inside the write's transaction:
1. **Refuse** a malformed row and nothing else (`StorageError.constraintViolation` / `ConstraintViolation`; the engine
   counts a conflict and skips the record; the detail names the column, never the value). Malformed means:
   - a column sent under another letter case;
   - a `fact_id` that is not text;
   - a `state` that is not a declared `State` raw, or is accepted or tombstoned;
   - a `revision` that is not an int in 1 ... 2^31 - 1;
   - an `event_id` that is not lowercase 36-byte UUID text.
2. **Store** every well-formed row, sync-tagged, so it is not echoed. The register is pure data and converges whatever
   happens to the fact.
3. **Move the fact** when it is held and the new register state differs from its state:
   - through `AuditGate.admit`, with the first verb, in a fixed order, whose lifecycle edge leads from the fact's
     state to the register's;
   - with event name `stateFromPeer`, registered in the gate's closed table for `contest` and `retract`, the only
     verbs a recorded state needs (D4a);
   - actor `inbound-sync`, reason `fact state revision <n> from a peer`.
   Only the state bits are written; access bits and the floor do not move.
4. **No move** in two cases. The row stays stored, and one counted, logged event is written: no fact id, no value.
   - **No edge**, or the gate refuses. The fact keeps its state, and D6 does not count it as agreeing.
   - **The fact is held above this device's sync ceiling.** This mirrors I-14's rule for a tombstone of such a row.
     `SensitivityFilteredStorage` hands its ceiling to the `InboundSyncStorage` it is built over.
5. **Filing honours a held register.** A fact filed when rows for its id are already held is filed in the register's
   state through the same edge rule, with its event in the filing transaction. The no-edge and ceiling cases file it
   as it would have been filed. This covers three filings:
   - a sync arrival (`normalizedArrival` / `normalized_arrival`), before the arrival access rule;
   - publication (`publishExtractedFacts` / `publish_extracted_facts[_with_derivation]`);
   - capture (`addKGFact` / `add_kg_fact`).

#### D4a. Which pairs move

The register states a row can carry are contested and withdrawn. D2's writers produce no other, and D7 queues only
audited contest and retract changes. Contested rows exist only at revision 1, because they come only from accepted,
which is never recorded.

A held fact can be in any filing state. The outcome of each pair:

| Held state | Row state | Outcome |
|---|---|---|
| contested | contested | none (equal) |
| withdrawn | withdrawn | none (equal) |
| accepted | contested | move, contest |
| active | contested | move, contest |
| pending | contested | move, contest |
| accepted | withdrawn | move, retract |
| active | withdrawn | move, retract |
| pending | withdrawn | move, retract |
| contested | withdrawn | move, retract |
| withdrawn | contested | not reached: withdrawn heads the order (D3), so a contested row never becomes a withdrawn fact's register |
| expired, decayed or rejected | any | no edge |

The no-edge pairs arise only from filing-state divergence (R1). A shared conformance vector,
`LocusKit/Tests/Conformance/fact_state_moves_v1.json`, pins every pair in both ports.

### D5. Demotion, withdrawal and a future re-review verb

- Demotion, withdrawal and the replacement retract are recorded changes. The receiver
  applies them through D4.
- No fact re-review verb exists. A re-review verb records like any writer: a re-acceptance after a demotion has a
  higher revision and wins.
- D4 step 1 refuses a peer's move into accepted, so no peer can accept a fact. Lifting that refusal needs a
  `LocusKitFactStates` declaration bump: older builds would refuse those rows as malformed, and the bump makes them
  set the rows aside instead. With the refusal lifted, the gate still checks S-1 and S-4 on the receiver.
- Publishing seam-derived demotions makes a transient tightening seen by one device fleet-wide, and no verb reverses
  it. That is the convergent reading of the rule above (every state change reaches every device), and it is
  recorded here so it is not filed as a defect.

### D6. The GLK derivation receiver and the acceptance cursor

- A stored fact state agrees with an artifact's state when:
  - it is equal;
  - it is contested (§ FACT_SOURCE_REGRADE);
  - it is a withdrawn machine row; or
  - (new) it equals the fact's register state on this device.
- A fact left behind by a no-edge pair does not agree, so a result citing it waits (CONVERGENCEKIT B-18) until the
  divergence is resolved.
- Acceptance never writes a fact's state. A refresh touches only active-cluster rows, and only their refreshed
  columns.
- The acceptance cursor re-checks an accepted result without reading its facts. A synced state change after
  acceptance changes nothing there.

### D7. Existing estates

- A state change made before this build has no row and has reached no peer. Withdrawals (`withdrawKGFact`, replacement
  retracts) shipped in 1.1.x; demotions exist only on this branch's builds.
- **The capsule.** `mootx01 upgrade` runs estate format 1.16 → 1.17 on both backends and creates both tables. 1.17 is
  this change's; the estate-preference fold, if ruled in, moves to 1.18.
- **The queue (SQLite only).** After the identity backfill, the access-field repair and the accepted-fact and lax-fact
  re-grades, the upgrade writes one queued row for each fact that meets all three:
  - its current state is contested or withdrawn;
  - this device's audit log holds a contest or retract event for its row key;
  - it has no register row.

  The queued row:
  - `revision`: the count of those events;
  - `state`: the fact's current state;
  - `event_id`: the newest of those events' own event id (revision 2, condition 2). That is a real event id on each
    device, so two devices that share an estate uuid, such as a restored copy whose histories split, never share a
    key for different content.

  The upgrade's own re-grade demotions are queued the same way.
- **Before the drain.** Queued rows count in the fact's register (D3 reads both tables). A peer row that arrives
  before the drain therefore meets recorded state, never unrecorded state.
- **The drain.** GLK's bounded recovery (`DerivationSyncSession.recover`, Rust twin; 64 rows per beat) moves each
  queued row into `kg_fact_states` as a local insert, so it is sent, and removes it from the queue, in one transaction. A queued row
  whose `event_id` is already held, or whose fact is gone, is only removed.
- **PostgreSQL** (forward-only, Bob 2026-10-06): the tables are created and nothing is queued. A pre-build divergence
  there remains.
- **The outcome.** A fact withdrawn on device A and active on device B converges to withdrawn once A has upgraded and
  synced. A fact changed on both sides converges by D3, unless a pair has no edge (D4a).

### D8. Schema skew

- `GeniusLocusKitSchema.version` is the live sum of its component declarations, and the manifest sends it as
  `schemaVersion`. The new declaration raises it.
- Until both devices of a pair run 1.17:
  - a 1.16 device sets every record from a 1.17 device aside in its pending skew queue (every table, not only this
    one);
  - a 1.17 device refuses every record from a 1.16 device as `older schema`.
- Sync between mixed builds therefore stalls in both directions until both upgrade. Every capsule behaves this way
  (CONVERGENCEKIT skew rules), so folding the review bit into this design's bump costs one stall where a separate
  bump would cost two.

### D9. Tests the design requires

- Two devices: one demotes a fact; after sync both agree.
- Two concurrent changes resolve to the same state on both devices, in both arrival orders.
- A contested row at a higher revision than a held withdrawn row leaves the fact withdrawn on every device.
- A CloudKit-shaped overwrite: a lower row arrives last and the maximum still holds.
- A refused move still stores the row.
- A register-row tombstone is refused while the fact is held.
- The ceiling case.
- Filing honours a held register.
- The receiver and cursor rules of D6.
- The upgrade's queue and the drain, on fixture estates.
- `fact_state_moves_v1.json`.
- A seam-derived demotion reaches the outbox: Swift Federation, Swift CloudKit (fixture) and Rust Federation. Each
  test asserts the row is in the outbox, not only that the insert ran. This proves the engines tag the origin per
  statement, not per transaction.
- A fact tombstone deletes the register rows and sends nothing. A register-row tombstone deletes nothing while its
  fact is held.

### D10. Cost

- One row per state change, and the table grows by one row per change.
- One indexed read of a fact's rows per arriving row and per local change.
- The queue is written once, at upgrade, and drained 64 rows per sync beat.

## § TEMPLATE_MASK: kg_facts.template_bitmap (schema v22, ADR-037)

### The column

```text
template_bitmap           INTEGER NOT NULL DEFAULT 0   -- Int64 mask, one permanent bit per template, bits 0-62
```

`KGFact.templateBitmap` / `KGFact::template_bitmap` records the templates
that produced the fact: bit n set means the template whose library
definition carries `bit: n` produced it. It is a mask rather than an ID so
one fact can record several templates. 0 means no template is recorded
(manual, imported, legacy and non-template extractor facts; every fact that
existed before v22). Bit 63 is never assigned. The column is separate from
`operationalBitmap`, which is unchanged; the drawer's mined bit (28) is
unchanged.

The template-to-bit table lives in the external template library
(FACTEXTRACTIONKIT_SPEC § Template library bits), not in LocusKit. LocusKit
stores and filters the mask; it never interprets a bit as a template name.

Encode and decode (both ports, pinned by the shared vector
`FactExtractionKit/Tests/Conformance/template_bits_v1.json`):
`KGFact.templateBitmap(forBits:)` / `KGFact::template_bitmap_for_bits` sets
each listed bit in 0–62 and returns nil / None when any listed bit is
outside that range; `templateBits` /
`template_bits()` lists the set bits 0–62 in ascending order.

`KGFactExtractionMetadata` carries `templateBitmap` / `template_bitmap`
(default 0) through the capture door with the other extraction columns.
`KGFactTemplatePayload` carries the optional `bit` so a stored canonical value
round-trips the extraction payload exactly (absent for values written before
v22, omitted from JSON when absent).
The row codec reads a missing column as 0. The KGFact wire form writes
`templateBitmap` only when it is non-zero, so every fact without a template
encodes exactly as before v22.

### Fact enumeration filter

`FactQuery.templateMask` / `template_mask` (optional Int64): when present,
only facts whose `templateBitmap & templateMask != 0` (any-of) are returned.
A present mask must be positive; zero or negative is an invalid query. The
mask binds the cursor like every other filter; an absent mask is left out of
the cursor filter, so cursors issued before v22 still match. Template facts
carry canonical payload version 3 and no attribution proof; a value with a
template payload must be version 3, and a value carrying both a template
payload and a proof is refused at any version. Enumeration admits template
facts in both ports.

### Conformance pins

- A v21 estate opened with the v22 declaration gains `template_bitmap` with
  0 on every existing row; the hop is idempotent.
- `templateBitmap(forBits:)` and `templateBits` round-trip every vector case;
  a bit outside 0–62 yields nil / None.
- A template-mask query returns exactly the facts sharing a bit with the
  mask; an absent mask filters nothing.

## § 15: Tunnel review state (ext ledger + bits 14/15)

The review ladder's per-tunnel state lives in LocusKit;
review POLICY (who may endorse, when an objection withdraws) lives in
GeniusLocusKit (GENIUSLOCUSKIT_SPEC.md § TIERED_CONTRADICTION).

**Storage.** `Tunnel.ext` is a JSON side-car column. Its review-ladder
tenant is `TunnelReviewLedger`: endorsement votes (one per distinct
endorser: a repeat endorsement by the same endorser refreshes its
timestamp only), objections with reviewer identity, and `reviewedBy`
recorded on every transition. Serialization is canonical and
byte-identical across ports. Unknown ext tenants are preserved on
parse/serialize; a corrupt ledger fails loud (`invalidContent`) rather
than being overwritten.

**Bitmap.** Bits 14 and 15 of `operationalBitmap`:
- bit 14 `isEndorsed`: set on first model endorsement; lifecycle
  stays `.proposed`.
- bit 15 `isContested`: set when the ledger holds BOTH a model
  endorsement and a model objection.
Both are computed accessors; no Bool stored properties (schema
invariant). `withEndorsed()` / `withContested()` return bit-setting
copies.

**Verbs.** `Estate.getTunnel(id:)` reads one tunnel by id.
`Estate.stampTunnelReview(id:operationalBitmap:ext:)` persists the
review state (bitmap + ledger) in ONE update: the write primitive
behind the GLK endorse/object verbs; it throws `tunnelNotFound` for an
unknown id and interprets nothing. `respondToTunnel` (accept →
`.active`, reject → `.withdrawn`, `.proposed`-only) additionally
records `changedBy` into the ledger's `reviewedBy`: reviewer identity
is recorded on accept and reject alike.

## Counted endpoint hydration

`Estate.hydrateWithSensitivityCount` and `Estate::hydrate_with_sensitivity_count`
load only the supplied unique drawer IDs, evaluate the caller frame with the
existing default-sensitivity-only evaluator, and return admitted rows plus the
integer. Missing IDs and rows excluded by any other frame predicate do not
contribute. Rejected rows and loaded-ID sets are not returned. Explicit
sensitivity predicates disable the default-ceiling count. The rows load
through the batched by-id load at the requested level, `full` when the chain
holds a content predicate, and a `bitmapOnly` level clears the admitted rows'
bodies after evaluation, exactly as B-12 describes.

## Security repair contract

`Estate.activeCorpusContentIDs(limit:)` / `active_corpus_content_ids_limited(limit)` expose a bounded list of eligible training IDs. Shipping stores apply active/nonempty/nondataset filters and `(filedAt, content, id)` ascending order in storage, project IDs only, and enforce the limit before loading document bodies. The id key compares as the unbounded intake list (`activeContentIDs()` / `active_content_ids`) and the room read compare it: ASCII case folded, then the stored bytes, so the bounded read is always a prefix of the unbounded one. SQL cannot fold case in an order clause, so the stores read the ids twice, id ascending and id descending: rows equal on filedAt and content occupy the same positions in both reads in reverse, the shortest stretch where both reads hold the same ids is one such run, and each run is re-sorted by the folded id. A run the limit cuts is re-read with a doubled limit until it is whole, still IDs only. Swift `DrawerStore` and each Rust storage adapter implement the same query.

### Counted candidates and extraction identity

Recall and frame-filtered hydration carry the default-sensitivity exclusion
count produced by their existing candidate evaluation, without a second estate
scan. Explicit sensitivity filters retain the evaluator's zero withheld-count
contract. Fact-extraction debt counting materializes no drawer rows. Recipe
upsert and activation enforce single-active identity and invalidate bit 28 in
the same transaction when the recipe identity or activation changes. Evidence
character offsets count Unicode scalars, independently of UTF-8 byte offsets.

## § 12: Chests: bounded containment below rooms (ADR-026)

The node tree is `estate (0) → wing (1) → room (2) → chest (3)`; drawers are
leaves whose `parent_node_id` is a chest. I-NT-2 reads `depth = parent.depth
+ 1, max 3`. Chests never nest. A chest holds at most `chestCapacity = 500`
drawers; a re-bin fills chests to `chestFill = 250`.

**Chests are internal.** Every verb, frame, filter and read that names a
container names a wing and a room. `drawersIn(wing:room:)` and every
room-scoped read return the union of the room's chests. The estate map and
every emit surface report rooms; chests are never a caller-visible address.
Like `containers(in:room:)`, `roomMembers` exposes chest ids, hidden chests
included, to the composition layer only. Chests stay invisible to callers above
GeniusLocusKit.

**Chest groups in the topology snapshot (Bob, 2026-11-12).** One exception
to the rule above: the topology snapshot may report a room's chests as
unnamed groups, each of at most `chestCapacity` drawers. A chest is still
never a caller-visible address: room-scoped reads return the union of the
room's chests, and the estate map and every other emit surface report rooms
only. Where the snapshot reports a room's chests it names none of them,
hidden or not: the `-hidden` chests of restricted and secret drawers
("Ranges are the chest names", below) are carried as unnamed groups like any
other (R-354).

**Placement key.** `ChestPlacement.key(fingerprint) -> MortonKey` is the
Morton (Z-order) interleave of two bit orderings of a 256-bit fingerprint:
the natural order and the fixed permutation `chestKeyPermutation` (pinned in
the conformance vectors). The fingerprint fed to it is the drawer's
**content fingerprint**, `ContentFingerprint.fingerprint(of: content)`
(SubstrateML § 5.5d): the SimHash of the drawer's character 3-shingles,
computed at capture, at content rewrite and at re-bin, never stored. It is
never the stored `content_fingerprint` column, which is structural (bitmaps,
lattice, lineage, channel) and carries no text; two drawers filed alike
collide on it whatever they say, and placement must follow what they say.
The stored fingerprint and every reader of it are unchanged. Both ports
produce identical keys for identical content. A Hilbert order over the same
two orderings is the noted future replacement; nothing above the key reads
its internals.

**Ranges are the chest names.** No range table is stored. A chest node's
`display_name` (and its normalised `lookup_name`) starts with its low key as
128 lowercase hex characters, the `MortonKey` words most significant first,
and may carry two suffixes: `-hidden` for a chest of restricted or secret
drawers, and `-<n>` for the n-th further range at the same low key within
one deal (3.14.0; `NodeStore.chestName` / `chest_name`, parsed back by
`chestLowKeyHex` / `chest_low_key_hex`). The room's ranges are its active
chest children sorted by name: each chest runs from its own low key up to the
next chest's low key, and the last chest is open above. A capture is placed
among the chests of its own class (hidden when its adjective sensitivity is
restricted or secret, the tier the containment gate enforces; visible
otherwise) by binary search over those names: the chest whose low key is the
greatest not above the drawer's key, the last such chest when several share
that key, or the first chest of the class when the key falls below every low
key. A room with no chest of the drawer's class places on the room itself
(D6). Nothing new is stored: one existing text column carries one new valid
value, and the node invariants govern the rows. Placement only reads the
room's existing chests and selects one: it creates no node and takes no
timestamp, so a capture's `now` stamps the drawer and any on-demand wing or
room node, never a chest (S-282).

**Re-bin.** When any chest in a room reaches `chestCapacity`, the room is
owed a re-bin (`Estate.rebinRoom(wing:room:now:)` / `rebin_room`): read every
live drawer of the room's subtree, split it into the visible and the hidden
drawers, and for each class key each drawer by content, sort by key (ties on
the drawer id), deal into ⌈n / chestFill⌉ chests in order and name each chest
by its low key (with the class and ordinal suffixes above); write every moved
drawer's `parent_node_id` in one transaction; chests the deal did not produce
are tombstoned afterwards; then store every kept chest's Merkle root and roll
the room, wing and estate roots up over them, so a later incremental rollup
folds current sibling roots (3.14.0). Hidden drawers dealt apart from visible
ones means a hidden drawer never decides a visible drawer's chest, so chest
boundaries reveal nothing about hidden content to a caller who can probe
only visible drawers. One
audit event records the re-bin: verb `chestRebin`, row id = the room node,
zero bitmaps and the null anchor (the marker form), reason
`room=<wing>/<room> drawers=<n> chests=<m>`. A moved drawer records no event
of its own (placement, not a user reanchor). A room with no live drawers
re-bins to no chests. The chest stamps are drawn from the node store's HLC
generator and the event stamp from the estate clock (§ Estate audit stamp),
all before the first write, so an exhausted generator
(`hlcCounterExhausted`) refuses the re-bin with nothing written. Sync carries the pointer rows. A room re-bins only
whole; a chest is never split alone. Re-binning is idempotent: an unchanged
room deals to the same chests with the same derived ids and moves nothing.

**Chest identity.** A chest's id is derived, not random: SHA-256 over
`chest:<room uuid, lowercase>:<low key hex>` folded to a version-5-shaped
UUID, the same fold `deterministicUUID` applies to drawer ids. Two devices
re-binning the same room name the same chest with the same id, so their
rows converge under sync (ADR-026 D7). A tombstoned chest whose derived id a
later re-bin produces again is revived in place (lifecycle active, tombstone
fields cleared) rather than re-inserted: it carries nothing but its name.
Rooms and wings keep the no-resurrection guard; chests are the one node kind
whose identity is a function of its name.

**Every read that means "the room" resolves through the chest.** A drawer's
parent is its room or a chest under its room; `NodeStore.roomNode(forParent:)`
/ `room_node_for_parent` returns the room either way, and every per-room
computation goes through it: the Merkle rollups (a room's root is over its
subtree, the room and its chests, so a re-bin never changes a room's root and
chests carry no root of their own), the withdraw and expunge rollups, the
contradiction proposal's endpoint resolution, tunnel association labels, and
the inventory snapshot's ancestry, which reports root, wing, room and never a
chest. The wing read, the wing summaries and the room summaries join drawers
on the rooms and their chests. Placement is applied wherever a drawer is
filed or moved: capture, batch capture, dataset-handle capture and reanchor.

**Chest Merkle roots (ADR-027 D1).** A chest node carries its own
`merkle_root`: the interior hash over its live drawers' content hashes, the
leaf rule the room used. A room's root is the interior hash over its
children's roots, its chests in id order, plus the leaf set of any drawers
filed directly on the room; a room with no chests hashes its direct drawers
as before, so an estate never re-binned computes the same root it did. The
rollup after a write hashes the drawer's container first (its chest, or the
room's direct set), then folds room, wing and estate. A re-bin's marker
event drives a rollup that rehashes every chest the deal produced and folds
the room once. Roots are recomputed from data: no migration, and every
replica's root changes the same way at its first rollup after this rule.
The full-tree recompute (`recomputeAllMerkleRoots` / `recompute_all_merkle_roots`)
has an until form (`recomputeAllMerkleRootsUntil` /
`recompute_all_merkle_roots_until`) that asks a predicate before each chest and
each room, stops when it answers false, and writes no wing or estate root when
stopped.

**Containers.** For the composition layer's duties a room exposes its
**containers**: its chests, and the room itself (low key zero) while drawers
are filed directly on it. `containers(in:room:)` lists them with live
counts and `drawersIn(containerNodeId:)` reads one; the anomaly sweep
scores per container and the re-bin duty measures each against
`chestCapacity`. `liveContainerCounts()` / `live_container_counts()`
counts every container's live drawers in one grouped count over
`drawers.parent_node_id`, keyed by the container id's upper-case hyphenated
text, and leaves out zero counts. It follows § ID binding as
`liveDrawerCount(containerNodeId:)` / `live_drawer_count` and
`containers(in:room:)` do: a container's upper-case and
lower-case stored spellings count under its one key; a mixed-case stored
UUID, which neither port writes, keeps its stored text as its own key, as
non-UUID text does. So the three readers give the same count for every
container whose rows hold only spellings the ports write. A UUID stored both
in upper or lower case and in a mixed-case variant is the one case where they
differ: `liveDrawerCount` given the mixed text widens it to its own, upper and
lower spellings (§ ID binding) and counts every one of those rows, while
`liveContainerCounts` keys the mixed variant apart. Both figures are correct for
their reader; no write path produces that estate. The three readers move to a
fold of every spelling together or not at all.

**Existing estates.** No migration writes chests. A drawer whose parent is a
room (depth 2) reads as a chest of one until the room's first re-bin, which
the dreaming cycle pays lazily; `mootx01 upgrade` writes nothing for chests.

**Reanchor.** `reanchor(rowID:toRoom:toWing:toLattice:now:)` resolves the target room and places
the drawer by key exactly as a capture does. A move between chests of the
same room is placement and is not a reanchor. The gate admits a drawer in one of
the four Cluster-A states (active, pending, contested, accepted) through the
`mutate` self-loop; a valid accepted row is admitted, and S-1 and S-4 still
apply, so an accepted row outside trust raws 3-5 is refused. Every other state,
withdrawn included, is refused by the gate with `invalidContent("reanchor
rejected by gate: <reason>")`, and the refusal is the same in every store
(Swift `DrawerStore.reanchorGated`; the Rust core `reanchor_gated` body that the
SQLite and PostgreSQL stores forward to). A refused reanchor changes no drawer
column and appends no audit row, and a move the gate refuses creates no node.
Rust alone reads the row for its placement before its transaction, and refuses a
row that changed since with `InvalidContent("reanchor source changed while its
placement was resolved")`, leaving the nodes it resolved, empty; Swift reads,
places and writes in one serializable transaction. On InMemory and SQLite the
storage's transaction gate holds other writes out and Swift's node writes for the
move roll back with it; on PostgreSQL a drawer row changed after the read aborts the
transaction with a storage error, and nodes created on another connection stay,
empty. Neither port commits a stale placement (§ 5, the gated-read paragraph,
3.66.1). An admitted reanchor writes placement only:
`parent_node_id` (the target wing and room nodes are created on demand and the
drawer is filed by its chest placement key), and, when a lattice anchor is given,
`udcCode`, `udcFacets`, `wikidataQID` and `wikidataQidsSecondary`. Whenever the
row is updated, `content_fingerprint` is recomputed in the same transaction, in
both ports. The three bitmaps are unchanged, and one `mutate` audit row carries
the anchor delta.

## § FACT_REVIEW: provisional facts (contract 2.0.0 C17)

Every machine-extracted fact is provisional until the user accepts or
declines it. LocusKit stores the state and the accept; GeniusLocusKit sets it
on extraction and owns decline (GENIUSLOCUSKIT_SPEC § Fact review).

### KGFact operationalBitmap bit 15: isProvisional

`KGFact.operationalBitmap` (§ 5.6) packs, low to high: extractor class (bits
0–3), assertion kind (4–6), specificity (7–9), confidence band (10–12),
`isCanonical` (13), `factVectorsIndexed` (14, the derived fact-vector index
signal, § FACT_VECTORS_BIT), `isProvisional` (15) and `isJudgedByJev` (16,
§ KGFact operationalBitmap bit 16), `accessFloorRecorded` (17) and the filed-access
floor (18–35) and its per-field mark (36, § KGFact operationalBitmap bits 17-36). Bits 37–62 are reserved; bit 63
is never assigned. `isProvisional` / `is_provisional()` is a
computed accessor over bit 15 (`KGFact.provisionalBit` / `PROVISIONAL_BIT` =
15, `provisionalMask` / `PROVISIONAL_MASK` = `1 << 15`); no Bool is stored.

The set bit is provisional and the clear bit accepted, so every fact stored
before the bit existed, every manually filed fact and every imported fact
reads accepted with no data change: they predate review or are the user's
own. This is the only stored-data change, so there is no migration step.

### KGFact operationalBitmap bit 16: isJudgedByJev (3.52.0)

Set when the optional cloud Jev judge decided the fact (FACTEXTRACTIONKIT_SPEC
§ Jev judge); clear when the on-device judge, or no judge, did. Written by the
fact duty (GENIUSLOCUSKIT_SPEC; `GeniusLocusKit.factOperationalBitmap` /
`fact_operational_bitmap` with the candidate's judge source) and rewritten by
an identity refresh with the other extraction axes, so a re-extraction whose
judge changed records the new one. `isJudgedByJev` / `is_judged_by_jev()` is a
computed accessor over the bit (`KGFact.judgedByJevBit` / `JUDGED_BY_JEV_BIT`
= 16, `judgedByJevMask` / `JUDGED_BY_JEV_MASK` = `1 << 16`); no Bool is
stored. Every fact stored before the bit existed reads clear, which is
correct (Jev never judged one), so there is no migration step. The bit lies in
the write-gate vocabulary's operational `feature_flags` slot (bits 12–23), so
gated writes admit it; the accept audit row never carries it (only the review
bits), and it travels with the fact on sync.

### KGFact operationalBitmap bits 17-36: the filed-access floor (3.57.0; bit 36 since 3.59.0)

Bit 17 (`KGFact.accessFloorRecordedMask` / `ACCESS_FLOOR_RECORDED_FLAG` = `1 << 17`) says
the floor is recorded; bits 18-35 hold the floor's sensitivity (18-23), exportability
(24-29) and trust (30-35), the adjective's bits 6-23 shifted left by
`accessFloorShift` / `ACCESS_FLOOR_SHIFT` (12). Bit 36 (`accessFloorPerFieldMask` /
`ACCESS_FLOOR_PER_FIELD_FLAG` = `1 << 36`, 3.59.0) says the floor is final, treated per field
and never re-derived. It was recorded per field, or is a stored whole floor conservatively marked by the
upgrade's lax repair while `sourceDrawerID` is empty or names no drawer row, keeping its fields as stored
(6.4.0; § FACT_SOURCE_REGRADE, Upgrade), or marked by a live re-grade write that meets it, recording its fields through
Never I-22; a demotion can strengthen them to the accepted access (S-289). Bit 17 set with bit 36 clear still means a floor recorded whole:
on a covered active, pending or contested fact the SQLite upgrade re-derives it once when a source is held, or only
marks it when no source is held. The lax repair does not reach accepted or retired facts (S-289).
Every floor this build records sets bit 36. `accessFloorMask` / `ACCESS_FLOOR_MASK`
covers bits 17-36. `KGFact.accessFloor` / `access_floor()` returns the floor as
adjective access fields, or nil / `None` when bit 17 is clear. Since 3.59.0 the floor is
per field: a field with no floor holds its laxest value (sensitivity 0, exportability
public 32, trust 0; `laxestAccess` / `LAXEST_ACCESS`). Written only by the
re-grade, the inbound seam and the upgrade repair, by direct row updates; a demotion's
event records the floor it sets through the write gate (`accessFloorSlot` /
`access_floor_slot`, the only gate slot over these bits, 3.72.0); the insert builder masks
the bits off every insert. Semantics, sync and
upgrade: § FACT_SOURCE_REGRADE, Floor. Wire values: bit 17 = 131072 (0x20000), bit 36 =
68719476736. Never reuse these positions; the next free KGFact operational bit is 37.
### acceptKGFact / accept_kg_fact

`DrawerStore.acceptKGFact(id:changedBy:now:)` / `accept_kg_fact(id,
changed_by, now)` clears bit 15 in one serializable transaction:

- the fact must exist (`invalidContent("kgFact not found: <id>")`) and be
  provisional (`invalidContent("kgFact is not provisional: <id>")`); nothing
  is written otherwise;
- the write goes through `AuditGate.admit` with verb `mutate`, a self-loop on
  each Cluster-A state (active, pending, contested, accepted), so a withdrawn
  fact, or one in any other Cluster-B or Cluster-C state, is refused by the
  row-state automaton. It addresses the estate vocabulary's operational
  `feature_flags` slot (bits 12–23, a value-unconstrained bitset; the
  vocabulary declares no kg_facts-specific operational slot). The gate sees
  the operational bitmap masked to the fact review bits
  (`KGFact.reviewBitsMask` / `REVIEW_BITS_MASK`, today bit 15 alone), so the
  audit row's before and after operational snapshots carry the review bits
  and nothing else: bit 14 (`factVectorsIndexed`), the extraction axes and
  the free bits never enter a review record;
- the lattice anchor is the source drawer's, as in `withdrawKGFact`;
- the row's `operationalBitmap` clears bit 15 and keeps every other bit (the
  confidence band, `isCanonical`, `factVectorsIndexed`, the free bits), and
  one sealed audit row is appended with actor `changedBy` and reason
  `"accepted"`.

The review accept and the `accepted` row state are separate: clearing bit 15
moves no fact to `accepted`, leaves every other bit of the row's
`operationalBitmap` unchanged, and leaves the fact's `adjectiveBitmap`, and so
its row state, unchanged; `KGFactReviewState.accepted` is only the read filter
that matches a fact whose bit 15 is clear.

The Rust `DrawerStore` trait carries a fail-loud default; the in-memory core
implements it and every forwarding impl delegates. `Estate.accept_kg_fact`
(Rust) is the estate-level pass-through.

### Event-time window

`FactQuery.eventAfter` / `eventBefore` (Rust `event_after` / `event_before`,
epoch milliseconds) select facts whose event time (`filedAt` / `filed_at`) is
at or after and at or before the bounds; both are inclusive and either may be
absent. They apply before paging, bind the cursor, and are left out of the
cursor filter when absent so existing cursors still match. The ARIA
`start_date` / `end_date` window reaches canonical fact queries through them.
Both ports.

### Review-state filter

`FactQuery.reviewState` / `review_state` (optional `KGFactReviewState`:
`provisional` or `accepted`) returns only facts in that state; absent returns
both. It binds the cursor, and is left out of the cursor filter when absent so
existing cursors still match. A review-state query's snapshot revision also
binds each fact's operational bitmap, so an accept expires its cursor; other
queries keep the revision they had.

### Template payload confidences

`KGFactTemplatePayload.confidence` and `.finderConfidence` (JSON keys
`confidence` and `finder_confidence`, optional) round-trip the extraction
payload's confidences (FACTEXTRACTIONKIT_SPEC § Template library v4). They are
omitted when absent, so stored values without them read and encode as before.

### Conformance pins

- The four flag tests for bit 15 in both ports (default clear, set reads
  true, clearing leaves every other bit, a store / Codable round trip keeps
  it).
- Accept clears only bit 15 and writes one `mutate` row with reason
  `accepted`; it refuses an accepted, absent or withdrawn fact
  (`KGFactReviewTests` / `kg_fact_review_tests.rs`).
- The review state filters, binds the cursor and follows an accept
  (`TemplateMaskTests` / `template_mask_tests.rs`).
- GeniusLocusKit `Tests/Conformance/fact_review_v1.json` pins the accept
  arithmetic through the store in both ports.

## § STATUS_COUNTS: estate-status counts by COUNT (no schema change)

An estate status counts drawers and facts without reading a drawer row.
`countStatusDrawers()` / `count_status_drawers()` answers three COUNT
queries over the *visible* drawers (`tombstonedAt IS NULL`, and sensitivity
bits 6–11 of `adjectiveBitmap` are normal, raw 0, or elevated, raw
16). The count reads the raw bits in SQL and admits only those two raws, so an undeclared sensitivity raw is not counted, as its accessor decodes it as secret (3.86.0): the count and the accessor agree. `active` adds a
defined Cluster-A state (raw 0–3: active, pending, contested, accepted),
`subjectEligible` adds non-empty `content`, and `subjectBearing` adds a
non-null `subject`. `countStatusKGFacts()` / `count_status_kg_facts()`
answers the number `allKGFacts()` returns (`g_state_cluster` below 16,
passing derivation acceptance), every active fact that passes derivation acceptance, provisional or accepted, whatever its
sensitivity, the number both ports' status reports: one COUNT query, then, on an estate carrying the derivation protocol, only the facts
with a derivation marker or a binding row are read (in `IN` batches of 512)
and put through the acceptance check. The derivation filter reads each
distinct source drawer once per call, in `IN` batches (PersistenceKit's
chunk of 900), and asks the acceptance source once per distinct work digest;
the facts it keeps, their order and the order of its errors are the same as
a check that reads each fact's drawer on its own. The facts it drops are
subtracted. A row the full scan skips as corrupt is
counted. Both ports; the Rust trait's default fails loud.

`countTunnelStates()` / `count_tunnel_states()` answers six counts
(`TunnelStateCounts`) over every row in `tunnels`, tombstoned rows included.
No row is decoded and no clock is read. `retired`, `endorsed` and `contested`
count the rows whose `operationalBitmap` carries bit 13, 14 or 15; a row may be
in several. `proposed` counts lifecycle raw 1 and `superseded` raw 2 (bits 3-5,
exact match). `withdrawn` counts the decoded state: lifecycle raw 3 or any
undeclared raw 4-7, per the tunnel lifecycle decode rule above ("An undeclared
lifecycle raw (4-7) decodes as `TunnelLifecycle.withdrawn`"). Active rows are
in no count. On SQLite and PostgreSQL each count is one SQL `COUNT`; on
InMemory the row store selects the matching rows and counts them. `Estate`
delegates to the store in both ports; a Rust store that does not implement it
returns `DatabaseUnavailable` (the trait default).

## Source-mutation observer sessions

An upper layer may join a canonical drawer write with derived state through
the source-mutation observer, installed only when the observer's backing
storage is the estate's own storage (otherwise the install clears any observer
and returns false). Every canonical write runs in the store's source
transaction. With an observer installed, that transaction:

1. makes one session from the observer;
2. runs the write body over a row store that reports each changed drawer row to
   the session (`observe(before, after, rows, now)`, in write order; `before` is
   nil on insert, `after` nil on delete). A row whose content, parent node,
   tombstone and low 12 adjective bits are all unchanged is not reported;
3. after the body returns, calls the session's `finish(rows, now)` once on the
   transaction's own row store, before commit.

If the body throws, `finish` is not called and the session is dropped with the
rolled-back transaction; if `finish` throws, the whole source transaction rolls
back. Both calls receive the transaction's own rows (not the observing
wrapper) and must never re-enter an Estate or Storage. Further guarantees, both
ports:

- the session is made inside the transaction closure, so every attempt of that
  closure gets a fresh session;
- `observe` calls are serialized by the writer (each is awaited or returned
  before the next write);
- `finish` is called at most once per session;
- a source transaction opened inside another one's body writes to the storage,
  not the outer wrapper, so it gets its own session and the outer session never
  sees its rows.

A capture batch is one session in both ports (B-1a). `now` is a `Date` in Swift
and epoch milliseconds in Rust. A single capture's session and a batch's session
observe and finish at the capture's supplied `now`; a batch's session takes the
batch `now` whatever a row's `captureDate` (S-282).


## § ID binding: ids bind as text, and a lookup matches both spellings (3.63.0, 3.69.0)

Every LocusKit id column is declared TEXT: `nodes.id`, `nodes.parent_id`,
`drawers.parent_node_id`, `drawers.lineageID` and every other `id` column in the
schema. An id binds against one as text, in every predicate and every write, on
every backend. PostgreSQL has no `text = uuid` operator: a `.uuid` /
`TypedValue::Uuid` value binds there as a native uuid parameter, so an id
predicate bound that way fails with `operator does not exist: text = uuid`, and
an insert of one assignment-casts to PostgreSQL's lowercase uuid text. LocusKit
and GeniusLocusKit bind no id as `.uuid` / `TypedValue::Uuid`, in either port.
Temperare checks this over the production sources of LocusKit, GeniusLocusKit
and the mootx01 app, both ports, tests excluded: `locus-id-no-uuid-bind` reports
a constructed `.uuid` / `TypedValue::Uuid`, except a predicate value against
CorpusKit's uuid-typed `chunks.id`; `locus-id-lookup` (rule 3) reports a
single-spelling `eq` / `neq` / `in` against `nodes.id`, `nodes.parent_id`
(including NodeStore's `col` shorthand), `drawers.parent_node_id`,
`drawers.lineageID` or `grants.id`; a predicate split across lines still
counts. A lookup whose table name is a
variable (the repair and migration passes that update a row by the id they just
read from it, an exact match by design) is outside the rule. In LocusKit's
sources, a lookup by caller-held text on a drawer-id column, `drawers.id`,
`kg_facts.sourceDrawerID`, the tunnel and association endpoint columns, the
`recall_ratings` drawer reference, or `erasure_ledger.drawer_id`, uses the
shared lookup below. The one
exception is a lookup by an id just read from the stored row itself, matched
exactly; the line that opens that predicate carries the comment
`id-binding: stored-row key`. Temperare's `locus-drawer-id-lookup` (rule 5)
checks this over LocusKit's sources, the comment exempting its line, and
`erasure_ledger.drawer_id` with it; a lookup whose Column is held in a variable
is not seen, so review holds that case to the rule.
The conflict-proposal filer writes no drawer-id
predicate: its pair history
reads the contradiction rows and compares canonical lowercased pairs in memory
(§ 5, contradiction-proposal filing).
Exception: ConvergenceKit's sync row
identity (Swift `SyncRowIdentity` `predicate` and `primaryKey`, Rust
`federation.rs` `apply_record`) binds the transport row key as a uuid
beside its two text spellings.

**Writes keep each port's spelling.** Swift writes a UUID id as its uppercase
hyphenated text (`TypedValue.idText(_:)`, `.text(id.uuidString)`); on SQLite this
is the same bytes a `.uuid` bind writes, so no upgrade step exists. Rust writes
the lowercase form (`Uuid::to_string`). Stored bytes are never rewritten. A widened read that then writes binds the id
text the row it found stores, so the write reaches that row in its own spelling
and creates no second row. Consolidation and fold-in write their cross-references
in the spelling the caller supplied.

**A lookup matches both spellings.** A node id is a typed UUID in both ports'
models, so each port re-spells it when it writes a cross-reference
(`drawers.parent_node_id`, `nodes.parent_id`, `drawers.lineageID`), and one
estate can hold both spellings of one id (a drawer Rust filed under a room Swift
created, a lineage both ports extended). Every lookup on those columns, and
every lookup that formats a typed UUID into text for another LocusKit or
GeniusLocusKit id column (the GLK `grants.id`, a drawer id built from an audit
row id), goes through one public lookup:

- Swift `LocusID.spellings(_:)` and `StoragePredicate.idEq(_:_:)` /
  `idIn(_:_:)`; Rust `locus_kit::id_binding` (`id_spellings`,
  `text_id_spellings`, `id_eq`, `text_id_eq`, `text_id_in`).
- The spelling list of a text id is PersistenceKit's, PERSISTENCEKIT_SPEC D-5
  (id spellings) (`RowKeyDerivation.idSpellings(fromText:)` /
  `id_spellings_from_text`), and LocusKit's spelling functions return it. The
  spellings of a typed UUID are that list for its uppercase text: uppercase,
  then lowercase, one form when they are equal. The list is finite: a
  mixed-case UUID the caller supplies is included as given, but a lookup does
  not find other mixed-case stored variants of the same UUID.
- A widened lookup widens every leg of its query: the lineage reads exclude
  their own row in every spelling (`not(idEq)`), and expunge, deleteForSource
  and the regrade passes widen every leg of their reads, with their refusal,
  access and audit rules unchanged. A read that needs one row from several
  spellings takes the copy in the caller's spelling first, then uppercase, then
  lowercase (GENIUSLOCUSKIT_SPEC I-9b for grants). A list or batch read may
  return every physical row, so a batch that meets duplicate copies is not
  promised to match the single-row reads row for row.
- The predicate is `.in(column, [text…])` / `StoragePredicate::In`, every
  value its own text parameter: a TEXT comparison on SQLite and PostgreSQL. The
  spellings are expanded and deduplicated before the chunking in the batch drawer
  reads (Swift `getDrawers(ids:hydrationLevel:)`, Rust `get_drawers` and
  `get_drawers_at`), which cut one chunk per 900 expanded spellings, below
  SQLite's conservative 999-parameter ceiling. The batched tunnel reads cut 128
  terms per statement after expansion (B-12a), and a row found in more than one
  chunk is returned once. Swift name resolution is not part of that change: it
  reads 450 caller ids per query, and that query's spelling list binds up to 900
  values for canonical UUID input (two spellings each) and up to 1350 when a
  caller supplies distinct mixed-case spellings of the same UUIDs (three each).
  This section does not claim the 999 ceiling holds for every input of that
  query.
- In-memory compares a `.uuid` and its uppercase text as one stored value
  (PERSISTENCEKIT_SPEC I-28), so a row held as written still matches.
- The result map of `activeTunnelsFrom(drawerIds:)` is keyed under the first
  caller spelling of each source identity; tunnel endpoints keep their stored spelling. Swift
  String keys compare by canonical equivalence, so a map cannot hold two
  canonically equivalent id texts as separate keys.

**Name resolution answers under the caller's spelling.**
`resolveNodeNames(parentNodeIds:)` / `resolve_node_names` look each id up in
every spelling and key the result by the spelling supplied; internally the
room, chest and wing maps are keyed by `LocusID.key` / `id_key` (the uppercase
form of a UUID), so a reference stored in one spelling meets the node row
stored in the other.

Drawer-id lookups by text the caller holds (`getDrawer(id:)`, reads keyed on
`drawers.id`, `kg_facts.sourceDrawerID`, tunnel endpoints, association endpoints
and `recall_ratings` drawer references) use the shared lookup and match every
spelling the list above names. Rust writes UUID ids in lowercase
(`Uuid::to_string`), so a row Rust wrote in lowercase is found by a caller
holding the uppercase text, and a row Swift wrote in uppercase is found by a
caller holding the lowercase text. Rows keep the text they store; no upgrade step
rewrites them. Free association (COGNITIONKIT_SPEC) matches its seed and tunnel
endpoints up to letter case. Two rows holding one id in two spellings (a grant
both ports wrote) are both found by a lookup.

**Association existence.** `hasAssociationBetweenDrawers(drawerIdA:drawerIdB:)`
(Swift) and `has_association_between_drawers` (Rust) report whether a
non-tombstoned association joins the two drawers in either direction. Each
endpoint is matched through the shared lookup, so an association stored in the
other spelling is found. A Rust store with no storage answers
`DatabaseUnavailable`, not `false`.

**Audited identity.** The audited tunnel duplicate check and unretire lookup
(Audited tunnel insert and unretire, 7.5.0) keep their complete-identity rule: a
UUID matches in any letter case, any other id matches byte for byte, and an
unretire of a live id held under two UUID letter cases refuses. They share one internal identity
query with this layer. The finite spelling list does not govern them, and they
add no spelling.

**Tunnel read order.** `tunnelsFrom(wing:)` / `tunnels_from_wing` and the
wing/room form order by `filedAt`, then by tunnel id, in both ports, so a lens
that walks tunnels in read order walks the same graph in both (Swift
`TunnelReadOrderTests`, Rust `tests/tunnel_read_order.rs`). `tunnelsTo(wing:)`
still orders by `filedAt` alone; no lens walks it.

The live gates: the Swift scoped-read case (`PostgreSQLScopedReadTests`, twin of
Rust `live_wing_and_room_scoped_reads_return_their_rows`), and the cross-spelling
cases, Swift `liveRustSpelledNodeTreeIsFoundBySwiftLookups` (a lowercase node
tree read by Swift) and Rust `live_swift_spelled_node_tree_is_found_by_rust_lookups`
(an uppercase tree read by Rust), with their SQLite twins in `IDBindingTests` and
`tests/id_lookup_both_spellings.rs`.
