# GENIUSLOCUS_ARCHITECTURE changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from GENIUSLOCUS_ARCHITECTURE_SPEC.md on 2026-11-11

### 16.2.0 -- 2026-11-09

- 2026-11-08 — v2-reland-GeniusLocusKit (R-284, K-833, K-834): GeniusLocusKit gains the dream sink in both ports: a gated REM-ALPHA co-recall pair becomes a dreamed tunnel, or revives its retired dreamed tunnel under the same id, through LocusKit audited writes in one transaction each, within a bound of creates plus revivals; a declared tunnel is never touched.

Added: enum DreamGateVerdict (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), struct DreamedTunnelCandidate (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), let newTunnelID (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), init init (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), enum DreamedTunnelOutcome (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), struct DreamedTunnelReport (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var created (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var revived (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var housekeepingWrites (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), enum DreamGateVerdict (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), struct DreamedTunnelCandidate (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), enum DreamedTunnelOutcome (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), struct DreamedTunnelReport (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn created (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn revived (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn housekeeping_writes (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn write_dreamed_tunnels (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), mod dreamed_tunnel_sink (packages/kits/GeniusLocusKit/rust/src/lib.rs).

### 1.6.1 -- 2026-10-24
§ 7.2: the Proposal and Association rows name their creating verbs, `propose (creates)` and `associate (creates)`, as the LearnedReference row does and as AriaLexiconLib's `Acceptance` matrix already holds (ARIALEXICONLIB_SPEC C-3; S-18 item 25). No contract change.

### 1.6.0 -- 2026-10-19
Tunnel operational tunnel_lifecycle (§ 5.6): an undeclared raw (4–7) decodes
as 3=withdrawn in both ports (R-126). It never reads as active, the decode
does not throw, and it never rewrites the stored bitmap. Raws 4–7 stay
reserved.

### 1.5.1 -- 2026-10-01
KGFact operational bit 15 is `isProvisional`: set on every extracted fact
until the user accepts or declines it; bits 16–62 are reserved. Bit 14 keeps
its `factVectorsIndexed` assignment.

### 1.3.2 -- 2026-09-28
KGFact operational bit 14 carries a second meaning on a retired fact: set,
it says span vector rows may still exist and must be deleted. Every retire
sets it, a sync apply of a retired row sets it, and the span-encode duty's
sweep clears it once the rows are deleted under every encoder lane.

### 1.3.1 -- 2026-09-28
Bitmap tables brought in line with the shipped layouts. KGFact operational
bit 14 is `factVectorsIndexed`, a derived signal set when the fact's two span
vectors exist under the active encoder; bits 15–62 are reserved and bit 63 is
never assigned. Tunnel operational bits 13–15 (`is_retired`, `is_endorsed`,
`is_contested`) are listed; bits 16–62 are reserved and bit 63 is never
assigned.

### 1.3.0 -- 2026-09-04
Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.2.0 -- 2026-08-17

Recorded the estate storage format as 1.1 in the manifest schema (§5.9). The
string had read 1.0 since v1.0 ratification while the format moved twice
beneath it: the shared-content cutover retired the legacy `chunks` copy lane,
and the shadow-generation vector swap added generation columns and the
`vector_generations` / `vector_rep_claims` tables. Documented that detection of
the older format is structural rather than a read of the version string, and
that `manifest_version` is a separate value which remains 1.0.

### 1.1.0 -- 2026-07-20

Defined shared-content kit composition: one canonical LocusKit Drawer dataset,
CorpusKit attached indexing, Drawer-id results, standalone-only passage
chunking, and the required pre-1.1 migration/rebuild gate.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.4.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.4.0 — 2026-09-23

Record implemented runtime/provider and derivation ownership across Swift and Rust, preserving the existing estate, scheduler and pure-library boundaries.

## 17.0.0 -- 2026-11-11

- 2026-11-11 — agent-a74b97de4d0d28d84 (no K or R id): an impatient capture retries its inline centroid fold when a fenced commit loses to a concurrent fold, and if every attempt loses the drawer is left owed a rebuild and the capture returns normally (both ports, with SPEC, INTERFACE and comments; Rust `capture_with_mode`, Swift `capture(_:_:mode:now:)`). The SPEC names the Swift verb correctly.
- 2026-11-11 — agent-a6fe02e0c938d7f8a (no K or R id): an EstateCoordinator dropped without close now stops and joins each engine's drain worker on the dropping thread (Rust `Drop` for `EstateCoordinator`, coordinator.rs:1664-1676), so the engine is released before the drop returns and a drain pass in flight cannot outlive the coordinator. The GeniusLocusKit INTERFACE row "Release without close" names the Swift twin test DrainWorkerOwnershipTests.swift; the Swift close path awaits dropIngestQueue, and its deinit cannot await. Rust tests only, in drain_worker_ownership_tests.rs; the mid-pass test releases the parked hook after a bounded wait and is ordered by the counter, never by queue depth. Build and test runs are not Kong's; this entry records the review only.

## 17.0.1 -- 2026-11-11

- 2026-11-11 — agent-a9cd4a629f2909962 (R-284, B-1): GeniusLocusKit's dream-sink docs name REM-ALPHA's caller now that NeuronKit's EstateDreamingSink routes passing pairs to write_dreamed_tunnels (Swift DreamingDaemon.runCycle; Rust run_cycle); the all_active_tunnels doc names write_dreamed_tunnels as the revival path. Comments and docs only; no code, signature or surface change.

## 17.1.0 -- 2026-11-12

- 2026-11-12 — agent-abdf6a64ef5d340bb (request glk-selector-windows-case; no K or R id cited): GeniusLocusKit's directory-local case probe on Windows (Rust) compares the volume serial and full 128-bit file ID of no-follow, metadata-only handles; unavailable evidence gives exact comparison. SPEC and INTERFACE (selector identity) describe it; Swift and Rust pins added. The Windows path has not been run on Windows.

## 17.1.1 -- 2026-11-12

- 2026-11-12 — agent-a6e735837e87e1bcf (no K or R id cited): GeniusLocusKit's integration test group. The Swift package gets a GROUP-gated `GeniusLocusKitIntegrationTests` target that holds the 11 cases of three former sync-target files; the Rust crate gets a `tests/integration/` program, `test = false`, that holds the drain-ownership tests. Moved tests are unchanged. AGENTS and the INTERFACE test section name the group and its run commands; two fold comments are corrected. Test group and documentation only; no product behaviour change.

## 18.0.0 -- 2026-11-12

- 2026-11-12 — agent-a78f33156e2a4cd67 (no K or R id cited; request glk-estate-manifest-remove-s198): GeniusLocusKit's manifest removal is bound to the record the caller inspected, in both ports. EstateCatalog.removeManifest(of:) and Rust remove_manifest(&record) refuse a record that does not match the registered one (recordMismatch), compare record paths and backends byte for byte, and clamp parent segments above the root. Validation refusals are reported apart from unlink failures. The catalog's guide anchor for EstateCatalog is corrected to EstateCatalog.swift:380.
- 2026-11-12 — agent-a2d46b71446c7a404 (no K or R id cited): GeniusLocusKit deferred room-rollup recovery stamps its recomputed roots with the caller's instant, both ports: Swift wireSubstores and wireCorpusRoomRollup take now, the public wireGLKSubstores reads the clock once; Rust wire_corpus_on_encoded takes now_millis; a recovery test in each port.

## 18.1.0 -- 2026-11-12

- 2026-11-12 — agent-a08673c763a645d1d (S-493 item 3, S-495): GeniusLocusKit gives a rendered recall row its best span's verbatim text (RecallHit spanText in Swift, span_text in Rust), cut from the hydrated content by CorpusKit's word ranges, widened to whole characters, and nil when the span's content version is stale or the bounds are out of range; the span hit carries that content version in both ports; shared vectors pin both ports.

## 18.1.1 -- 2026-11-12

- 2026-11-12 — agent-a148f981d3b009e3a (no K or R id): GeniusLocusKit SPEC I-26 and AGENTS.md B-5 now say reconcile keeps the released lane-1 claim, and that the remaining gap is CorpusKit's indexing writers (registerClaims, backfillProviderCoverage) re-claiming lane 1 on ingest, citing CORPUSKIT_SPEC I-21; doc lines only, the published twin identical to its source.

## 19.0.0 -- 2026-11-12

- 2026-11-12 — agent-a5407cf64cd77929b (S-500): GeniusLocusKit reindexKeywords(handle:) drops the instant it only forwarded, following CorpusKit's keyword-only reindex; the INTERFACE and SPEC rows name the new signature.

## 19.1.0 -- 2026-11-12

- 2026-11-12 — agent-aad5bf47a81ebc646 (S-498 item 1, S-504): the 1.13→1.14 capsule's composite-only fallback registers the frozen 1.13 composite at the composite version its ledger records, in both ports (the built-in version when the ledger records none, so the refusal stands); the SPEC bullet and the comments match, and the tests cover recorded, live and absent ledgers.

## 20.0.0 -- 2026-11-13

- 2026-11-12 — agent-ae42636795630f6bc (S-511, S-510): the Swift SpanRerankHit conforms to Codable so CognitionKit's Codable match types can carry it; a NaN cosine follows the encoder's float strategy; the Rust twin is unchanged.

## 21.0.0 -- 2026-11-13

- 2026-11-12 — agent-a761342b663bd5e87 (S-195, R-1, R-3, K-742): GeniusLocusKit creates the current layout only for a database proved new before any store opens on it: a classifier mints a NewEstateDatabase token that createCurrentLayout and provision take, and an unstamped estate is refused with migrationRequired, never stamped.

## 21.0.1 -- 2026-11-13

- 2026-11-13 — agent-afd687959a189d5ed (S-498, S-504): the 1.13→1.14 capsule's frozen composite is documented at the composite version the ledger records, with the 1.13 layout check as the guard; the AssociateFrame weight doc says what the code does; frontmatter symbols are in code spans, wording unchanged.

## 22.0.0 -- 2026-11-13

- 2026-11-13 — agent-a5d22a04c2642cfdc (no K or R id named): the GeniusLocusKit INTERFACE documents the mandatory wiring instant of wireSubstores and wire_corpus_on_encoded, the current registerCorpus declaration, and what registerCorpus checks (nothing; attached plus passages is refused at CorpusContentConfiguration with attachedModeViolation); the SPEC wording is not in this change.

## 23.0.0 -- 2026-11-14

- 2026-11-14 — agent-a7c740fd1ef0a27e5 (S-523): GeniusLocusKit provision takes the new-database token; a SQLite backing counts as new only when minted by sqliteFile(at:); classify answers ledger state for SQLite, in Swift and Rust; the backing check runs for every estate kind.

## 23.1.0 -- 2026-11-14

- 2026-11-14 — agent-a3a41170b7e4fc237 (no K or R id named; settled S-523): GeniusLocusKit's EstateBackingStorage and the provision admission checks move into their own source files in both ports; no behaviour, public surface, SPEC section or INTERFACE section changes.

## 23.2.0 -- 2026-11-15

- 2026-11-15 — agent-ab6a434b0b5db26dd (S-234, S-195): the unit target uses the estate-database fixture from the shared test-support target, with no copy of its own; the SQLite path fixture is one public overload per file; the creation-only cite in the fixture and in two Swift sources names S-234 in place of R-3; the Swift unit and integration test targets share the fixture as AGENTS states; no SPEC or INTERFACE section changes.

## 23.3.0 -- 2026-11-15

- 2026-11-14 — agent-adc7e76e7541a27c5 (S-154): GeniusLocusKit offers one batch selected-proposal filing entry in both ports; the selection files all or nothing in one LocusKit transaction, returning the filed results or the first stale index with nothing filed; the per-candidate entries keep their contract; the INTERFACE section Selected conflict proposals follows the code.
- 2026-11-15 — agent-adc7e76e7541a27c5 (S-571, S-154): the eight batch selected-proposal twin tests move to the integration groups in both ports with their bodies unchanged; the Swift integration target gains the LocusKit and SubstrateML products its tests import; the INTERFACE twin-test path names the new Rust location; no SPEC section changes.

## 23.4.0 -- 2026-11-15

- 2026-11-15 — agent-a0edc6dfd466cbce0 (S-517; S-582; S-571): GENIUSLOCUSKIT_INTERFACE gains the estate node tree read in both ports (wings, rooms and chests with live drawer counts and a hidden flag, pre-order), chest-held drawers resolve to their room's names in resolve_drawer_node_names and the Wing and Room grant scopes, the Swift topology-change signature counts nine components (tunnel retired, endorsed, contested, proposed, superseded and withdrawn counts added), and the tunnel review and topology signature tests move to the integration group.

## 23.5.0 -- 2026-11-16

- 2026-11-15 — agent-ac4f23f7cf882a2bd (S-571): GeniusLocusKit's Rust node-name read gains try_resolve_drawer_node_names, which returns a stale handle as EstateNotOpen and returns node-store read failures instead of skipping them; resolve_drawer_node_names keeps its signature until its callers move; the interface document states both forms.

## 23.7.0 -- 2026-11-16

- 2026-11-16 — agent-afd33383999fbf746 (no K or R id): GeniusLocusKit's wing-lexicon document budget is per coordinator and lowered only by a test seam (Rust under test or test-seams, Swift internal); every wing-lexicon reader uses it; the import tail's LSA matrix-budget case is restored on the 4,097-source fixture in both ports; default behaviour unchanged.

## 24.0.0 -- 2026-11-17

- 2026-11-16 — assoc-layout-docs (S-602): GENIUSLOCUS_ARCHITECTURE_SPEC 5.6 gives the association operational layout as the cookbook §2.4 and both ports read it (signal bits 0–11, decay bits 12–17, arity bits 18–19); the cookbook §19.3 and CLAIMS_LEDGER I-23 stop calling binary arity an I-23 limit (I-23 is the pairing algebra, §12.1). No code change.
- 2026-11-16 — agent-a5ce02ec873a365b0 (R-348; settled S-154): GeniusLocusKit removes the per-candidate selected-proposal filing entries (Swift `fileSelectedConflictProposal`, Rust `file_selected_conflict_proposals`) now that the batch entry leaves them with no caller; the INTERFACE drops the per-candidate row and names the Contradiction-scout signal as registered third; the AGENTS drift rows name the migration chain to 1.18→1.19 and its eleven default capsules; the comment sweep changes no code.
- 2026-11-16 — agent-a3f48491e2c6f95a2 (no K or R id; settled S-598): GeniusLocusKit's reindex per-pass limit is per coordinator in both ports, default 10,000, lowered only by a test seam that refuses a limit below 1; Rust `is_small_reindex_delta` classifies the whole missing count with no cap guard, as Swift does; INTERFACE names the seam and the rule (additive, minor).

## 25.0.0 -- 2026-11-17

- 2026-11-17 — agent-ad8ac10a595c69f12 (S-611): GENIUSLOCUSKIT_INTERFACE names the public Swift `GeniusLocusKit.reindexMaxJobsDefault` (10,000; the twin of Rust's pub `EstateCoordinator::reindex_max_jobs_cap()`), and records that the public static `reindexMaxJobs` was removed. The per-coordinator limit and its test setter stay internal. Documentation only, both twins; Doc-Level major.
- 2026-11-17 — agent-a0c31e1a9396b7af2 (no K or R id): GeniusLocusKit's wing-lexicon cohort builds an attached engine's records from the drawer rows it already read, so each drawer is read once; the Swift zero-read test gains a positive control; the Rust drawer-read counters live once in the test-only test_support module (behind test-seams); the INTERFACE gains the row for that module. Test and documentation changes; no production behaviour change.
- 2026-11-17 — agent-a68c3945a0f2c3fd2 (no K or R id): the MiniLLM test helper miniLLMModelAvailable moves from the unit and integration producer test files into GeniusLocusKitTestSupport, one definition both test targets import (Kong #33071). Test code only; no production change.

## 25.0.1 -- 2026-11-18

- 2026-11-17 — agent-a6e248a213308b2b6 (no K or R id): GeniusLocusKit test groups. CohortRecords tests move to the integration group in both ports, and the drawer-read counter moves to the Swift test-support target and the Rust test-seams module with the cohort_records seam; the Apple on-device live-model tests move to a new Swift validation group. GENIUSLOCUSKIT_INTERFACE: the subject backfill unavailable text (sweep stops at the drawer, not marked) and the drawer-read counting test-support row now match the code.

## 26.0.0 -- 2026-11-18

- 2026-11-18 — agent-ac8bde77cdf50a096 (S-627): the Swift allDrawers(in:limit:), recallLearnedReferences, qidPendingDrawers and currentAuditLog refuse a quiesced or draining estate with estateQuiesced, without a recall-generation bump, as Rust's reads do.
- 2026-11-17 — agent-adbd6deaaea986953 (no K or R id): GeniusLocusKit registerCorpus refuses an engine that is not attached with the wholeContent index unit (GeniusLocusKitError.corpusModeViolation; Rust register_corpus returns Result). GENIUSLOCUSKIT_INTERFACE names the refusal, the Rust signature and the Swift throwing form; a refused engine leaves any registration in place.

## 26.1.0 -- 2026-11-18

- 2026-11-18 — agent-aad30d1c4ae3f44f9 (S-620, S-635): the subject walk for the Neural Engine's no-resources code visits each distinct error once and answers unavailable past 256 distinct errors; the 256 and 257 boundaries are pinned by tests, and the SPEC and INTERFACE state the bound.

## 27.0.0 -- 2026-11-19

- 2026-11-19 — agent-adfae70a059e02763 (no K or R id): the Rust GeniusLocusKit node-name resolver's infallible form is removed; every caller already uses the form that returns a result, and the INTERFACE (reference and public twin) drops the removed method and its paragraph. Removing a public method is a major change for GENIUSLOCUSKIT_INTERFACE.

## 27.2.0 -- 2026-11-22

- 2026-11-21 — agent-a8dd001ce9682ee16 (GeniusLocusKit; no K or R id recorded): the encoder-activation tests move from the unit group to the integration group, since they drive the real kit through its registry seam. A dead-lane test that repeated another's check on the same setup is removed; the other test also checks the rerank stage is unregistered.

## 28.0.0 -- 2026-11-28

- 2026-11-22 — xwnruuoxyovstowovptszwzpxxzskxvr (GeniusLocusKit v5.4 carry, backlog #4, #8, #9, #10): the dreamed-tunnel types are one file per type in both ports (gate verdict, candidate, outcome, report; the report's counters are computed from its outcomes); estate close now clears every per-estate registry for the handle, so a reopened estate no longer resolves a subject producer, scheduler, cache, preference store or duty state the caller did not register this open; a structural test enumerates the per-estate registries and fails if close misses one; the Swift test suites are split by group.
- okotlrvsrxsyworrpvvvxxvzswlqrnow: GeniusLocusKit: orphaned duty claims reclaimed at mount under a claim lease, an owed retrain stays owed; model rows built through their constructors; close clears every per-estate registry, with its test restored; dreamed tunnel sink and its tests split (both ports)
- vpktzsotksmwsumqlrzwuxtkmksmxryu: GeniusLocusKit: carry R-295's throwing HLC send in both ports. A refused stamp (counterExhausted) is GeniusLocusKitError.counterExhausted; the duty enqueue passes it up (Swift throws, Rust Err) and marks nothing queued; the dreaming enqueue stays best-effort and withholds the item; the standing-signal scheduler restores the signal's prior state, drains the lane, then returns the refusal (Rust tick/request_fire return Result); estate maintenance passes it up. Refusal tests in both ports; INTERFACE counterExhausted row confirmed.
- szvlpvprzvmxqwvtmuuuulzvkupxuvpx: GeniusLocusKit: acceptance source for fact derivation, fresh owed count after a drain, close clears recall settings, golden and scheduler tests in the integration group
- ovmsqoyolskwwsvytykvqqpmpqwrmkzu: GeniusLocusKit: record a basis retrain's outcome outside reindex_corpus; Rust GeniusLocusKitError prints Swift's description text
- urrrqosxtrslsyrpokqyksyttruvnokz: GeniusLocusKit: subject deadline, retrain hooks, governor calls, close resets, id lookups
- usksmqormkylskokxyklkyvpsnuxwzvl: GeniusLocusKit: one audit clock for sensitivity, grant and removal entries; duty lifecycle SPEC
- uxtxrmumwzzuoqxoyymtlztokwpupulm: GeniusLocusKit: file a proposal whose target is a system-state key (Swift proposeSystemState, Rust propose_system_state)
- knyzvlxlmpozsvpozuxuvqorzsntuyqm: GeniusLocusKit: drain retry waits through a held drain; derivation sync forwards durability calls and keeps accepted results under either id spelling; topology signature counts node writes; Rust audit_trail
- svmuyllnrqtmlowkroqmupqqlkvymntz: squash zone/GeniusLocusKit
- srxzkrpnzmnvumzkmwpsrxzunyztyyun: squash zone/GeniusLocusKit
- kxzoywuvlnonwmtqymlsrwlrpqtoyqlm: squash zone/GeniusLocusKit
- ywuqzrzwkvsmnpszopnwxqkqytnttvts: squash zone/GeniusLocusKit

## 28.1.0 -- 2026-11-29

- znllzuwkqnrrsmsnxtsyuwntvmrwutuq: squash zone/GeniusLocusKit

## 29.0.0 -- 2026-11-30

- ukovsslvywsqmxyrnlnksutvpwnykpuv: squash zone/GeniusLocusKit

## 30.0.0 -- 2026-12-09

- zuxxussqsknopnrpxrtkvumsurkyrsov: land zuxxussqsknopnrpxrtkvumsurkyrsov (zone/GeniusLocusKit)
- zworlrquznsqvkvtolnzvusluqvooqwm: land zworlrquznsqvkvtolnzvusluqvooqwm (zone/GeniusLocusKit)
- knrmxryursnwkklryyxyxmkkxxsuyzms: land knrmxryursnwkklryyxyxmkkxxsuyzms (zone/GeniusLocusKit)
- nyssxymklmrnqvzwruoqurzqyyvypktp: land nyssxymklmrnqvzwruoqurzqyyvypktp (zone/GeniusLocusKit)
- kzxusnvkuzszyuzywutxxqprztnkswwl: land kzxusnvkuzszyuzywutxxqprztnkswwl (zone/GeniusLocusKit)
- tsrrnomrrowxwvunzlqzymtpszonrlsy: land tsrrnomrrowxwvunzlqzymtpszonrlsy (zone/GeniusLocusKit)
- rsowqxxlnmpupuqxwuxlmnlqtypylluq: land rsowqxxlnmpupuqxwuxlmnlqtypylluq (zone/GeniusLocusKit)
- tqrloxsnykvvuqxvumzzzwyurspnnpkt: land tqrloxsnykvvuqxvumzzzwyurspnnpkt (zone/GeniusLocusKit)
- zmuqtqlrwmqqtquoqwunqnxztuopqzur: GeniusLocusKit: receiver verbs refuse a quiesced or draining estate in both ports, checking the mount state, then the limit, then the handle, and Swift rewind refuses a closed handle with estateNotOpen instead of returning false; Rust normalize_column sets any non-zero uniform column to 0.5, as Swift and the SPEC do; receiver-limit and quiesced-estate tests in both ports; comments: split pieces keep their own headers, the substrate-math banner stays only where substrate primitives are called, test headers, counts and cites are true; docs: SPEC census sentence and mounted-write set, INTERFACE receiver rows, AriaMcpKit cites and coordinator layout, public twins regenerated. Doc-Level: minor

## 30.0.1 -- 2026-12-09

- nutotpuonqtkprrnxnxzxyzkuzswwuxw: GeniusLocusKit: provenance-sensitivity gates, consolidation and branch/merge copies decide from LocusKit's fail-closed decode in both ports, so an undeclared raw is refused or persisted as secret (stored rows are not restamped); public verbs refuse a handle not in the registry with estateNotOpen in both ports, checked against the Swift registry rather than storage, except that basisRetrainOwed answers false, encodeUnqueuedOwed answers 0 and setServeTransport stores nothing; DerivationSyncStorage has no allow-all source-access default in either port (Rust DerivationSyncStorage::new is removed, so every caller passes the check); denial and stale-handle twin tests; docs: INTERFACE stale-handle and derivation-sync rows, public twin regenerated; comments on source access, observer order and the peer fixture are now true. Doc-Level: major

## 31.0.0 -- 2026-12-09

- zzoznmsnssoruqllzsqmmnoyrkoslwry: land zzoznmsnssoruqllzsqmmnoyrkoslwry (GeniusLocusKit)

## 31.1.0 -- 2026-12-09

- kuwuppymvsorwzxrqlpqxtnuloxpnxzz: GeniusLocusKit: Swift open reads the node store before registry admission and re-checks the open after its monitoring await, so it never registers topology for or returns a closed estate; close drops the developer signal log on both paths; destroy refuses a handle whose close is running with estateNotOpen before any step and re-checks before its vector teardown and its close step, and an already-closed handle stays a no-op; reviewActiveLatticeScores refuses a stale handle in Swift, and Rust review and apply of the active lattice scorer return a typed LatticeVerbError with the Swift cases; the six Rust storage reads in vague recall and the consolidation sweep fail as Verb(UnderlyingEstateFailure), not RecallLaneUnavailable; twin tests; docs: INTERFACE rows, public twin regenerated. Doc-Level: major

## 31.2.0 -- 2026-12-09

- uwoktztzvntvtwvnlzoqpsvnllrnulpt: GeniusLocusKit: Kong fix-forwards (rsowqxxl, tqrloxsn, rnzprpxo#60), both ports, plus docs

## 31.2.4 -- 2026-12-10

- uzyszutlykzqvzvpwwmooxqlxnsunmpz: GeniusLocusKit: Rust recall lane unavailable carries Swift's lane and text; interface names the split files

## 32.0.0 -- 2026-12-10

- ozyununppmqposyxysylsnxnslsquptw: land ozyununppmqposyxysylsnxnslsquptw (GeniusLocusKit)

## 33.0.0 -- 2026-12-10

- yvplxkupryqmwsxrlutlqvoqtnxyrxvv: land yvplxkupryqmwsxrlutlqvoqtnxyrxvv (GeniusLocusKit)

## 34.0.0 -- 2026-12-10

- pusnrkpuxltxzynpuvtxkmyykknuonus: GeniusLocusKit: required now on open and provision, a caller clock for the settle loop, service-moment errors matched in any form

## 35.0.0 -- 2026-12-10

- xurrtlqsmpqyoyqmyovmxvqzqvlvsunz: GeniusLocusKit: the caller's instant reaches propose, associate, addDiaryEntry and vagueRecall, and the standing-signal scheduler carries the drain instant to every routed emission

## 36.0.0 -- 2026-12-10

- vymvtqksoyxtpkxmsmqsmlxnomqmzkqr: land vymvtqksoyxtpkxmsmqsmlxnomqmzkqr (GeniusLocusKit)

## 36.1.0 -- 2026-12-10

- mrutymwqvqkoyoktqouyxrssysovumut: GeniusLocusKit: passes its instant to LocusKit's staged now forms; nine more verbs take a staged now (SPEC I-8 stage 1); Rust _at forms; CrossEncoder-gated Swift tests run

## 36.2.0 -- 2026-12-11

- qozrmsnqtlknxkyltvussuykwoonwrnp: GeniusLocusKit: scoreUnitsFact, recall, recallWithWingLexicon and fileDataset take the caller's instant (SPEC I-8 stage 1); Rust drain_statuses_at, duty_debt_at pub, one now_ms helper, ms test instants; composed rows carry epoch seconds

## 37.0.0 -- 2026-12-11

- mlnwyyptlwrlvyxlwpquoloossryswkp: GeniusLocusKit: composed recall compares whole epoch seconds in both ports; Swift drainStatuses(_:now:) and BranchHandle recall(_:now:); verifyMigration skips blank entries in both ports; ms test instants

## 38.0.0 -- 2026-12-11

- mxvwvstssnuyupzmvxoqtykqqnmurvqu: land mxvwvstssnuyupzmvxoqtykqqnmurvqu (GeniusLocusKit)

## 39.0.0 -- 2026-12-14

- yrnyyyooyprmlxwlykqzntyynqwmxmmt: land yrnyyyooyprmlxwlykqzntyynqwmxmmt (GeniusLocusKit)

## 39.1.0 -- 2026-12-15

- xtsnpzsmxrspwpvpvqumlzrzpoyqpzsx: GeniusLocusKit: a joined bulk encoder load is waited on with no timer (glk-joined-load-no-timer, ADR 0056/0086, Swift); INTERFACE 39.1.0 names the Rust placement provider (fixes llwlrpkz#1).

## 39.3.0 -- 2026-12-15

- pyrpzputlrrmtnrzsqqqnrmpkymnvwut: land pyrpzputlrrmtnrzsqqqnrmpkymnvwut (GeniusLocusKit)

## 39.3.1 -- 2026-12-15

- nqtyvslnxwqwwyuwzumxqopkwqrwxzst: land nqtyvslnxwqwwyuwzumxqopkwqrwxzst (GeniusLocusKit)

## 39.3.2 -- 2026-12-15

- ouwusmzumurytnzmqoxqlnmlvlmxxksw: GeniusLocusKit: span-encoder load errors follow untimed CorpusKit loads, install-tree code split by symbol, filesystem under-tree tests in integration, docs

## 40.0.0 -- 2026-12-20

- wvmqroywtwmxttqowwpzuysssxlzyotr: GeniusLocusKit: every lane's span encoder (recall and bulk) and the pair scorer are built through a maker the product installs, both ports (installSpanEncoderMaker / installPairScorerMaker, install_span_encoder_maker / install_pair_scorer_maker; SpanEncoderMaker gets spec, unit, resolved directory, batch; PairScorerMaker gets profile, unit, resolved directory), and through CorpusKitProviders' factories when none is installed (GENIUSLOCUSKIT_SPEC Where the lanes' models run, ADR 0157). One span maker serves every lane; a bulk lane on another unit gets its own maker call. The model directory is resolved on every path before a maker is called. A maker error is an ordinary load failure; lane-fatal stays modelDead and deadlineExceeded only. The test setters (setTestPairScorerMaker, setTestBulkSpanEncoderMaker, set_test_span_encoder_maker, set_test_bulk_span_encoder_maker, set_test_pair_scorer_maker) are removed; tests use the install calls. GENIUSLOCUSKIT_INTERFACE gains Encoder and scorer makers. Doc-Level: docs/reference/GENIUSLOCUSKIT_INTERFACE.md major

## 41.0.0 -- 2026-12-24

- uvwrtklttspkwqrvtoqspvlukrvwtzwk: land uvwrtklttspkwqrvtoqspvlukrvwtzwk (GeniusLocusKit)

## 41.1.0 -- 2026-12-24

- mmywklmstslxvsqnwvtmtvnrnzzqxkvo: land mmywklmstslxvsqnwvtmtvnrnzzqxkvo (GeniusLocusKit)

## 41.2.0 -- 2026-12-24

- nsuwptmqvusuxrqtqyymmplwmupunooo: land nsuwptmqvusuxrqtqyymmplwmupunooo (GeniusLocusKit)

## 42.0.0 -- 2026-12-27

- toqnsxnvpszuzwotlzslpvprzoqurkym: fact-extraction-off-default (GeniusLocusKit): fact extraction is off by default and a manifest preference fold skips the fact-extraction row; plus fix-forwards for mmywklms (sorted-key recall queue payloads, subject-backfill pass-through reasons, duty batch-failure twins) and nsuwptmq (enqueue-missing passes skip drawers a live encode job already covers), both ports.

## 43.0.0 -- 2026-12-28

- qwrukwxoskowqoszkrykzoyzxsnutuvy: land qwrukwxoskowqoszkrykzoyzxsnutuvy (GeniusLocusKit)

## 43.1.0 -- 2026-12-28

- ytxwmvutmynzzqkpyoqlsqsqpnmlxnop: land ytxwmvutmynzzqkpyoqlsqsqpnmlxnop (GeniusLocusKit)
