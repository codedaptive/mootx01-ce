---
title: GeniusLocusKit Interface
status: draft
authors: MOOTx01 maintainers
date: 2026-12-28
version: 43.1.0
spec_type: kit
description: "Interface contract for GENIUSLOCUSKIT. 16.0.1: corrects the Rust integration test executable's required features to test-seams and developer; no interface or behaviour change. 3.22.0: `retireKGFact` / `withdraw_kg_fact` signature widened, `changedBy`/`changed_by` and reason added; both ports route through `AuditGate.admit` (verb Retract) and emit a sealed audit row. 3.23.0: sensitivity ceiling enforced on expunge and `retireKGFact`/`withdraw_kg_fact`, rows and facts at `.restricted`/`.secret` are refused with the absent-row error; no caller-visible signature change. 3.24.0: adds the public fact-extraction duty surface in Swift and Rust. 3.25.0: adds `withheldBySensitivity` / `withheld_by_sensitivity` to every GLK recall carrier and the counted endpoint hydration API. 3.26.0: adds `FactExtractionSetting`, the `fact_extraction` meta key constant, and the `provisionFactExtraction` / `provisionedFactExtraction` accessor pair in both ports (I-27). 3.27.0: retires the fact-first recall surface; the fact layer moves to its own door. 3.31.0: adds the 1.8→1.9 preference-seed capsule, `runPreferenceSeedMigration` / `run_preference_seed_migration`, trait `MigrationV1_8ToV1_9` / feature migration-v1-8-to-v1-9, and `EstateFormatVersion.v1_9` / `V1_9` as current; both ports. 3.32.0: `registerDefaultStandingSignals` / `default_standing_signal_specs` documented with every optional preference-gated cycle, the default/preference-gated name lists, the adaptive-recall trio (`runTemporalCausalityFold`, `runTrainingTick`, `endOfDayTournament`) and `similarRecall` / `similar_recall` in both ports. 3.33.0: Route 1 of the recall router sets the degradable apply directive (reason route:cross_encoder_routing); the strict transcript directive is the transcript operation's own. 3.34.0: every migration capsule trait is in the package's default trait set, so a bare `swift test` runs each capsule test target; consumers still select a floor. 3.35.0: adds `EstatePreferenceKey.factExtractor` / `FactExtractor` and `EstatePreferenceValue.nuextract.apple` / Nuextract, Apple; per-key `allowedValues` / `allowed_values` and `defaultValue` / `default_value` on `EstatePreferenceKey`; `provisionedPreference` and `provisioned_preference` use `key.defaultValue` / `key.default_value()`; `provision_preference` / `provisioned_preference` validate against `allowedValues`; both ports. 3.37.0: `drainStatuses` / `drain_statuses` always report the `fact_extraction` lane (`DrainStatus.factExtractionName` / `FACT_EXTRACTION_NAME`): pending = `countFactExtractionDebt` / `count_fact_extraction_debt` (drawers whose bit 28 is clear for the active recipe), in-flight 0, detail names a missing extractor; both ports. 3.38.0: adds the handle-scoped estate reads (`allDrawers(in:hydrationLevel:limit:)`, `getDrawers(in:ids:hydrationLevel:)`, `getDrawers(in:ids:matchingFrame:hydrationLevel:)`, `getTunnel(in:id:)`, `activeTunnels(in:from:)`, `activeTunnels(in:to:)`, `kgFacts(in:subjectEq:sourceDrawerIDEq:)`, `meta(in:key:)`, `resolveActiveDatasetHandle(in:datasetId:)`, `countSubjectDebt(in:)`) beside the existing `allDrawers(in:)`, `allDrawers(in:limit:)`, `allTunnels(in:)` and `resolveNodeNames(_:parentNodeIds:)`. 3.39.0: completes the handle-scoped contract with `listRooms`, `auditTrail`, `setMeta`, `setSSCFacts`, and `setSubjectRepresentation`; estate resolution is internal to GLK. 4.17.0: fact vectors and the five fact reads (`FactProbe`, `FactHalf`, `FactVectorMatch`, `FactMemoryMatch`, `FactLexicalMatch`; `factsNearest`, `factsMatchingText`, `memoriesForFact`, `factsForMemory`, `factsLikeFact`) the `facts.vectors` drain lane (named by the recall signal id) and the signal:facts stage switch; both ports. 4.18.0: no substitute encoder; `activeEncoderModelSpec` / `active_encoder_model_spec` removed, `activeEncoderModelRecord` / `active_encoder_model_record` is the strict read; `activateSpanEncoder(for:seedIfAbsent:)` / `activate_span_encoder(handle, seed_if_absent)` with no default; an estate with no active `encoder_models` row has its encoder lane off and the `span_encode` / `facts.vectors` drain detail reads encoder off: <reason>; both ports. 4.19.0: adds `memoriesForFacts(_:factIDs:limit:)` / `memories_for_facts(handle, fact_ids, limit)`, the batch form of `memoriesForFact`; both ports. 4.25.0: `RecallFormula` / `RecallRanker`, `RecallShape` formula and `formulaParameters`, `RecallScoreVector` span and cross, the signal log line with formula / span / cross / ranks, the manifest keys `recall_formula` / `recall_formula.<wing>` / `recall_formula_params`, `scoreCrossColumn`, `SpanRerankStage.fuse` and `CrossEncoderStage.fuse` / reorder removed. 4.26.0: the signal log line gains `raw` after `final`; `RecallSignalLog.line` / `recall_signal_log::line` take it; the `unionBest` `RecallRankContext.rrfLanes` / `rrf_lanes` is `laneRankKeys` / `LANE_RANK_KEYS`; the Swift `unionBest` `findNearest` read carries the Shape's binary metric. 4.27.0: `RecallMatrixScorer.fieldFit` takes `candidateCoords`; `MatrixTier::field_fit` (Rust). 4.28.0: `RecallWeights` gains span and cross (init parameters); `RecallSignalBudget.Column` / `SignalColumn` gain span and cross; `RecallShape.SignalKey.span` / `.cross` and `SIGNAL_SPAN` / `SIGNAL_CROSS`; both ports. 4.29.0: `fuseLaneLists` takes formula and parameters; `RecallFormula.laneListDefault(for:)` / `lane_list_default`; `resolveLaneListFormula`. 4.34.0: plan, fetch, compute, select: `RecallFetchPlan`, `RecallFetched`, the fetch cache, `readsSpan`, the Ranker's techniques, `recall_formula_by_door`. 4.38.0: estate format 1.16 (`EstateFormatVersion.v1_16` / `V1_16` current) with the 1.15→1.16 derivation quality rank capsule and the rank backfill; `DerivationStore` `acceptanceIsDangling`, `rankedResults`, `danglingAcceptances`; `DerivationReceiverReport.restored`; `FactDerivationAdapter.publish` / `publish_with_profile` `onDiscardFailure` / `on_discard_failure`; both ports. 4.38.1: `DerivationStore.rankedResults` / `ranked_results` becomes `restoreCandidates` / `restore_candidates` (ranked, then unranked, bounded in the query). 4.38.2: `restoreCandidates` / `restore_candidates` count publications only; attempt records are skipped. 4.39.0: `DerivationOutcomeSpellingBackfill` / `normalize_derivation_outcome_spellings`; the fact batch prefetches a stage-ordered extractor. 4.45.0: `EncoderComputeUnits`, `EncoderLane`, `setEncoderComputeUnits` / `set_encoder_compute_units`, the bulk-lane span encoder and pair scorer; `EncoderPlacementReport` gains lane and `requestedUnit` / `requested_unit`. 4.53.1: `captureBatch` writes superseding drawers in one transaction. 4.54.0: the fact-result artifact rows state the `filedAt` unit, reference-date seconds, both ports. 4.55.0: `captureBatch` writes every drawer in one transaction, in input order. 4.56.0: a received envelope or artifact that repeats a key is refused in both ports through the internal receive entry point (Swift `ReceivedJSON`, Rust `derivations::received_json`). 4.57.0: Swift `vectorHits` holds admissible rows only and Rust `RecallFetched.sorted_ids` is the capped lane lists' ids. 4.57.1: `sorted_ids` is capped on every union-best recall, unfiltered included. 4.58.0: the internal receive entry point checks a received document against its dictionary positions (Swift `ReceivedJSON.check(_:as:)`, `ReceivedDocument`; Rust `received_json::check`, `ReceivedDocument`). 4.58.1: the receive entry point paragraph names the 64-level nesting refusal, both ports. 4.58.2: the fetch record's Lane B merge, admitted graph ranks in the frame's order and no-drop Swift buffer are stated, both ports; no signature change. 4.58.3: `graph_score_map` and `graphHits` rank the admitted neighbours in discovery order. 4.58.4: the `captureBatch` comment no longer names the removed Swift `RowStore` bracket. 4.59.0: the receive entry point refuses confusable key scalars, bad escapes, non-integer values at integer fields and non-ASCII or non-string values at identifier fields, with the new position lists and constant in both ports. 4.62.0: one exclusion-reason grammar in both ports (internal Swift `ExclusionReason`, Rust `derivations::exclusion_reason`), the two `coverage.reason` bodies as received documents in Swift, and activation refusals for the lattice policy `catalogId` and `policyRevision` and the Rust qualifier `templateCatalogId`. 4.63.0: adds `rewindDerivationAcceptance` / `rewind_derivation_acceptance`, and states the acceptance cursor lap and the waiting rule on `reconcileDerivedArtifacts`. 4.63.1: records the Swift qualification proof check's visibility change. 4.64.0: adds the Rust-only upgrade pass `rederive_retired_typed_fact_results`; the typed fact work key and the whole-source qualification work key are one value in both ports. 4.64.1: `TypedFactRederiveReport.incomplete`; provider-upgrade fact selections current only as the source's legacy or typed key, both ports. 4.68.0: `DerivationSyncStorage` keeps this device's drawer bits 28 and 29 on inbound sync; an invalid stored row counts invalid in both ports' receiver pass. 4.68.1: the inbound rewrite refuses an unreadable `operationalBitmap` and clears the two bits on a content change sent without it. 4.76.1: expunge refused siblings: ceiling, ever accepted (S-3), or gate (corrupt row) (ruling K1 B). 4.77.0: `FactQualityLevelSetting`, `FactQualityLevelError`, `qualityLevelRows` / `quality_level_rows` and `setQualityLevel` / `set_quality_level`. 4.78.0: `getDrawers(in:ids:matchingFrame:hydrationLevel:)` and `resolveNodeNames` lose `preservePhysicalUUIDSpellings`; GLK id lookups use the `LocusKit` id lookup (both spellings). 4.78.1: the expunge entry names `ExpungeOutcome.scrubbedIDs` as the scrubbed set; no signature change. 4.80.0: the estate settings (`EstateSettingKeys`) are preferences-table rows read there only; every preference writer takes now; `ManifestPreferenceFold`. 4.61.0: the `unionBest` pool ceiling (`recallPoolCeiling` / `RECALL_POOL_CEILING`, `RecallPoolAdmission`, `poolCeilingDropped`) and the keyword-only reindex (`reindexKeywords` / `reindex_keywords`, mootx01 reindex --lane keyword); both ports. 4.62.0: scope-first semantic lanes; Rust `recall_fetch::scoped_binary_nearest`; both ports.; `SignalReadError::CentroidCommitLost` (Rust) names a lost container-centroid commit; mutate/withdraw/reanchor retry it and succeed with the repair marker set; test seams `forceCentroidCommitLossesForTests` / `force_centroid_commit_losses_for_tests`; both ports. 4.82.1: combines two development lines (both changelogs kept). 4.82.2: two SPEC citations of the renumbered SPEC entry carry its new number, SPEC 4.64.1. 4.86.0: `ExpungeFrame.exportableOnly` / `exportable_only` and `ExpungeVerbOutcome.skippedNotExportable` / `skipped_not_exportable`. 4.108.0: synced to the code (open, `captureKGFact`, `auditLog`, `glkEventLagPairs` signatures; shared HLC; Rust verbs on `EstateCoordinator`; `mount_state`; `CorpusKit` queue API; migration floors to 1.15 and format 1.16; error enums; test entry points through make; fourteen standing signals); version matches the SPEC. 4.108.1: `RecallShape` dense keys (`randomIndexing`, lsa, all), `antiSimilarLanes` and `floatMetric` compiled in every build of both ports; the ppmi, nmf and fdc keys are retired techniques, not selectable in either port. 4.109.0: Rust Grant, `StoredGrant`, `GrantLifetime::Until` and `DecayPolicy` hold Unix seconds in memory; the signing token carries reference-date seconds in both ports (SPEC I-9c, R-22). 4.110.0: `Grant.storedInstant(_:)` (Swift) and `Grant::stored_instant` (Rust), the instant the grant store keeps; `issueGrant` / `issue_grant` issue at it (R-22). 4.111.0: `EstateOpenPosture.resolve` and `EstateOpenPosture::resolve_file` handle the `EstateFileState` empty case as absent (R-38). 4.112.0: Rust `DerivationSyncStorage` forwards `merge_shard`, `estimated_reclaimable_bytes` and `perform_maintenance` to its base. 4.113.0: `EstateCatalog.mounted`, `isMounted(name:)`, `mount(name:)`, `unmount(name:)` and `EstateCatalogError.cannotUnmountDefault` (Rust `mounted()`, `is_mounted`, mount, unmount, `CannotUnmountDefault`). 4.114.0: @`_spi(Testing)` @`TaskLocal` `EstateCatalog.scopedConfigurationDirectory`; `configurationDirectoryOverride` lock-guarded; Rust `set_configuration_directory_override` per thread. 4.115.0: the Rust catalog test seam falls back to the most recent override for a thread that never set one, so a worker thread never reaches the real catalog. 4.117.0: estate format 1.17 (`EstateFormatVersion.v1_17` / `V1_17` current) with the 1.16→1.17 grant wire-form hop (`GrantWireFormMigration`, `runGrantWireFormMigration`, trait `MigrationV1_16ToV1_17`, floor `MigrationFloor1_16`; Rust `migrate_grant_wire_form`, `converted_scope`, `converted_lifetime`, feature migration-v1-16-to-v1-17, floor migration-floor-1-16); `GrantScope` and `GrantLifetime` Codable is the type-tagged wire form; `GrantError.legacyWireForm(column:)` and Rust `GrantStoreError::LegacyWireForm` with `legacy_wire_form_fix_it` (R-42). 4.118.0: the shared-content migration and the whole-record float vacuum obtain the storage's shared `VectorStore` and fail before any delete on a sidecar mismatch (SPEC I-26a), no signature change. 4.121.0: open-posture key custody (`resolve_file` takes the backup location; encryption pending in both ports); `DerivationSyncStorage` forwards encryption pending. 4.122.0: new error case for a zero-length estate file with other links (R-55), Swift `estateFileHasOtherLinks(databaseURL:)`, Rust `EstateOpenPostureError::EstateFileHasOtherLinks` { database }. 4.123.0: `GrantError.unconvertedWireForm` / `GrantStoreError::UnconvertedWireForm` and `unconverted_wire_form_fix_it`, the re-issue fix-it for a pre-1.17 grant row on a 1.17 estate. 4.124.0: Rust `GrantStore::debit_budget` joins the refusing reads, refusing before it debits; no signature change. 4.125.0: `GLKMigrationCatalog.prepare` refuses before any write; no signature change. 4.126.0: Rust `EstateOpenPosture::encryption_pending`(record: &`EstateRecord`) -> Result<bool, `EstateOpenPostureError`>, the read-only twin of Swift `encryptionPending(for:)`. 4.127.0: branch disqualification, Swift `BranchHandle.disqualify(reason:)` with `disqualificationReason` and `isDisqualified`, and the Rust coordinator verb `glk_disqualify_branch(&mut self, branch_id: BranchId, reason: &str) -> Result<(), BranchError>` with `EstateBranch::disqualification_reason()` and `is_disqualified()`; a marker orthogonal to `BranchStatus` (no new case), in memory only, with the `BranchError` variants `Disqualified` and `EmptyDisqualificationReason`. 4.128.0: estate open posture key origin (R-81 step 1): Rust `resolve_with_key_origin` and `resolve_file_with_key_origin` returning Option<`EstateOpenPostureKeyOrigin`>, Swift `resolveWithKeyOrigin` and `provideKeyWithOrigin` returning `KeyOrigin` with the four cases Minted, Existing, `RecreatedFromBackup` and `RestoredFromBackup` (Swift never produces the backup cases, R-12); the Rust `EstateOpenPostureError::InstallKeyRefusedBesideEncryptedEstate` { key, estate, detail } (R-78); the old forms are removed in R-81 step 3; the mint-path text is corrected in both ports. 4.129.0: the open posture refuses an absent estate file whose `.pre-encryption` aside is beside it, before any key call, for every record kind and in harness builds (R-93), with the new Rust `PreEncryptionOrphan` and Swift `preEncryptionOrphan` errors; the guard is read-only and writes nothing. 4.130.0: the estate directory itself is refused when it is a symbolic link, both ports, through the existing `UnreadableEstateManifest` / `ManifestRefused` cases. 4.131.0: the Rust inline fact extractor is named by its constructor `NuExtractInline::new(spec, engine)`; `NuExtractInline::load` no longer exists in `FactExtractionKit`. 4.132.0: estate format 1.18 and the 1.17 to 1.18 tombstone shared-rows hop (`TombstoneSharedRowsMigration` / `migrate_tombstone_shared_rows`); Swift `VectorSimilaritySignal.spec` gains `corpusIndexState`:. 6.0.0: `destroy` tears down the Corpus recall index and the `VectorStore` vectors, then closes the estate, and disposes of no key and rewrites no canonical row, in both ports (R-217); the Rust `dispose_estate_keys` is removed; Swift `disposeEstateKeys(for:storage:)` is replaced by `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)`, a throwing surface that deletes the identity key only. 8.0.0: `runExpungeIntegritySweep(_:now:)` loses its `Date()` default, so `now` is required (MAJOR, R-152 item 3, K-379); the expunge verb and the sweep stamp the corpus removal with the caller's instant in both ports (Rust `expunge` and `run_expunge_integrity_sweep` pass their `now` to `remove_content`). 8.1.0: `DerivationSyncStorage` gains the observer failure surface in both ports: Swift `init(wrapping:sourceAccess:reportFailure:)` with default `DerivationSyncStorage.logFailure`, Rust `with_failure_reporter`, and the public `DerivationSyncFailure` type (shape under the transfer table); an authorizer error on an observed insert or update withholds the change and never retracts it, and a failed retraction scan is retried in-stream on a capped backoff and reported once as `retractionAbandoned` / `RetractionAbandoned` if still pending when the stream ends. 8.2.0: no signature change; `similarRecall` / `similar_recall` returns declared rejected (32) rows a frame admits, the consolidation sweep folds into active, accepted and contested vague items only, and a lattice source snapshot is authorized (K-81, K-83, K-232, K83-SHADOW). 8.2.1: the observer's thread model is one process-wide driver thread in Rust and per-stream tasks ended on termination in Swift; no signature change. 8.2.2: the EE-only tool path in the 2.2.0 and 1.53.0 entries is replaced with maintainer tooling, and the Rust provenance stderr line no longer names the private seam design or the tool path; no behaviour change. 8.2.3: source comments and historical entries cite published contracts or state the facts inline instead of naming private documents; the lattice-region comment correctly says closed; no behaviour change. 8.2.4: pair version only; the SPEC § 9 `DreamingProposalSink` adapter text is corrected to the code; no interface or behaviour change. 8.2.5: the hydration phase list, the composite schema version statement and the 1.53.0 pointer are restated against the code; no signature or behaviour change. 8.3.0: adds the Rust `EstateCoordinator::resolve_enrichment_proposal` twin of the Swift `resolveEnrichmentProposal` (R-227, K-285); the Rust method is public with test callers only, and the Swift signature is unchanged. 9.0.0 (R-202, K-231): the `DreamingSignal` contract reports one diagnostic per fire and never Propose, and the `dreamingCycle` default records not-wired in both ports; breaking signatures, see the changelog. 9.0.1: the hydrate phases, the composite version statement, the `HydratedEstate`, `open_estate_directly` and `full_rebuild` signatures are restated against the code, with the Swift and Rust hydrate paths stated separately; no signature or behaviour change. 9.1.0: adds the Rust `SerialLaneScheduler::for_estate` (GLK mints the per-estate standing-signals lane), `SerialLaneScheduler::sweep_stale_in_flight` (K-327) and the crate-root `format_iso8601` re-export; no existing signature changes; Swift unchanged. 9.1.1: the `genius-locus-kit-migrations` test modules are one test program (`tests/main.rs`) with each capsule's modules behind its feature; no interface or behaviour change. 9.1.2: the migrations test program gates only the capsule modules behind their capsule's feature, and the SPEC and INTERFACE share one version; no interface or behaviour change. 9.1.3: the model lab is named by role, not repository name; no contract change. 9.2.0: a `LocusKit` refusal inside `captureBatch` / `capture_batch` is remapped through the single-capture table with verb `captureBatch` (S-38), and a refused batch writes no drawer, flip, tunnel or audit event (on-demand wing and room nodes stay); no signature change. 9.2.1: the `captureBatch` storage-error divergence is labelled Known divergence (BUG K-534) in the SPEC and INTERFACE; the INTERFACE comment states the behaviour consequence of the type-shape difference: Rust gets no `storage_busy` code or retryable flag where Swift gets both; comments only, no behaviour change. 10.0.0: `SerialLaneScheduler::for_estate` returns `Result<Self, SchedulerError>` and throws `SchedulerError::QueueOpenFailed { step: QueueOpenStep, detail }` on a SQLite queue-open failure instead of degrading to the transient lane; `QueueOpenStep` is re-exported at the crate root (R-271); the sweep row names its Swift twin tests. 11.0.0: Swift `rebuildDerivedAccelerators(for:now:frozen:)` loses its `Date()` default and the hydrated `open(inMemory:owner:hydrateFrom:now:)` takes a required `now`, matching Rust `open_hydrating` and `rebuild_derived_accelerators`; BUG K-109 labels the Rust-only quiesced/draining refusal of the enrichment resolution and BUG K-451 the hydrate-sequence divergence. 11.0.1: `NeuronKit`'s governor is named as the production caller of `for_estate` and `sweep_stale_in_flight`, with its R-271 failure handling; K-326 closed; governor citations by function; no contract change. 12.1.0: `rebuildDerivedAccelerators` agrees in both ports (S-79, S-100, K-608): a handle with registered storage publishes a new matrix generation unless frozen; a bare in-memory estate with no registered storage is rebuilt in place from its audit log and drawers, deterministic in now; a frozen handle still installs its rebuilt tier in memory but publishes no generation and flushes no vector sidecar, on either branch; a quiesced or draining handle is refused with `estateQuiesced`; `estateNotOpen` remains for a stale, closed or replaced handle. Rust `open_hydrating`'s now is epoch milliseconds (K-607). No signature change. 12.1.1: drain skips the vector-sidecar flush for an estate opened frozen, both ports; no signature change. 12.1.2: K-661 (S-106) makes the storage-backed `rebuildDerivedAccelerators` tier decayed at its own now in both ports, so a joined matrix pass at another now is waited on and requested again through the same owner until the installed stamp matches; K-659 (S-108) and K-660 (S-109) state the Swift refusal order after the refresh suspension (stale handle, then worker error, then `estateQuiesced` for a successful refresh only) and that a refusal after the suspension does not undo a generation already published and installed; no signature change. 12.1.3: the public `EstateFormatStore` admission check is documented (Swift `requireCurrent`, Rust `require_current`, no wrapper); the current format is corrected to 1.18 and the Swift floor list to `MigrationFloor1_17`; historical conversion and geometry normalization are upgrade-only, while manifest refresh remains for upgrade and explicit provisioning, not runtime opens (R-287); consumer migration is staged; no signature change. 12.1.4: corrects the offline-chain capsule callers and missing-stamp classification, makes B-17 offline-only, and preserves the provisioning exception in summaries; no public signature or production behavior change. 12.2.0: estate format 1.19 and the posture declaration stamp hop (1.18 to 1.19, stamp-only, the chain's last write); the current format is 1.19 and the 1.17 to 1.18 tombstone hop runs only for a stamp below 1.18; no data, schema or open-path change. 12.3.0: adds `EstateCatalog.removeManifest(name:)` / `remove_manifest(name)`, which deletes a registered SQLite estate's `estate.json` only when nothing is at its database path, with the new cases `databaseFilePresent(url:)` / `DatabaseFilePresent` and `notSQLiteEstate(_:)` / `NotSqliteEstate`; both ports. 12.3.1: Rust `recall_tunnels` keeps only the tree edges whose child resolves to the queried wing (G5), as Swift does; no signature change. 13.0.0: `open(selecting:)` / `open_selecting` select a registered estate reached by its directory instead of attaching a transient (S-139, booked MAJOR by K-761), and adds the frozen catalog opens `EstateCatalog.openFrozen()` and `openFrozen(selecting:)` (Rust `open_frozen()` and `open_frozen_selecting(value)`), which never write; with no catalog file they return the first-run catalog in memory; both ports. 13.0.1: `DerivationSyncStorage` forwards `openExisting` / `open_existing` and `tableExists` / `table_exists` to its base, both ports; the row names both; no signature change. 13.0.2: `record(atDirectory:)` / `record_at_directory` resolves the longest existing prefix (symbolic links, on-disk case) and matches an ASCII case variant of the absent tail where the prefix directory looks names up case-insensitively, both ports; names compare by the target filesystem's identity (S-227); no signature change. 13.1.0: the opening contract on an existing estate: `readIfPresent` / `read_if_present` register the format declaration with `openExisting` / `open_existing` before the stamp read, `EstatePreferenceTable.exists()` / exists attaches the preference declaration, and every coordinator open, provision, prepare / `run_offline_migration_chain`, the 1.13 -> 1.14 capsule and the frozen GLK open attach what they read; adds Rust `hydration::derivations_v1_schema`, `source_store_schemas` and `attach_recorded_source_store_schemas`; both ports. 13.1.1: `DerivationSyncStorage` forwards `schemaLedgerVersion(for:)` / `schema_ledger_version_for` to its base in both ports; no signature change. 14.0.0: the public capture surfaces take the caller's write instant (Swift `capture(_:_:mode:now:)`, `ParallelRunHandle.capture(_:now:)`, `glkPromoteBranch` and `glkMergeDrawers` now:; Rust `collect_reindex_jobs` and `sweep_reindex_missing` `write_instant_millis`); each queued `CorpusKit` job is stamped with the write instant, and the drawer's filed date is source data only; the signature change is MAJOR. 16.1.0: dreamed-tunnel creates and same-id revivals use `LocusKit` audited writes in both ports; each write and audit event share one transaction, and audit failure leaves nothing written for that candidate. 39.1.0: the Rust EncoderPlacementReport carries the seam's provider and the serve line prints on <unit>[/<provider>] (SPEC, ADR 0061); Swift seams report none."
package: GeniusLocusKit
languages: [swift, rust]
relates_to:
  - GENIUSLOCUSKIT_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of GeniusLocusKit in both ports, in two tiers within
  § 2. Tier 1 is the CONSUMED CONTRACT: the types NeuronKit and aria-mcp
  actually import (the GeniusLocusKit actor, the unified verb surface and
  its frames, the recall results, the fan-out and grant-gated federated
  read, the grant model, COW branching, the unified audit log, and the
  migration API): documented with bilingual signatures. Tier 2 (§ 2's
  closing subsection) is the BROADER SURFACE: the Brain-layer scheduler,
  the fourteen standing-signal specs (six always-on, eight
  preference-gated), the matrix tier, the training daemon, the
  scope-key/decay-key internals, and the audit projection/recovery
  machinery that are public for intra-kit and conformance use, consumed
  by the kit's own pipeline rather than another package; a table of
  contents (name + role + source
  file). The companion SPEC carries the behavioral contracts (invariants
  I-1…I-19, conformance C-1…C-13).
---

# GeniusLocusKit Interface

## ADR-032/033 — fact extraction interface

These are current symbols, not the earlier proposed generic facades. Swift
operations below are on `GeniusLocusKit` unless a type is named; Rust exposes the
corresponding coordinator operations with explicit handle arguments. See the
[specification](GENIUSLOCUSKIT_SPEC.md#adr-032033--implemented-room-topics-fact-duties-and-worker-coordination)
for acceptance, resource and evidence boundaries.

### Room topics and fact/filing consumers

| Swift / Rust | Contract |
|---|---|
| `rebuildRoomTopics` / `rebuild_room_topics` | Handle, room ID, time and build options → `RoomTopicBuildReport` |
| `runRoomTopicsBatch` / `run_room_topics_batch` | Bounded room build from the duty census's owed rooms; default limit 1 completed build; refused builds are reported, do not count toward the limit, and are set aside until the next fresh count |
| `queryRoomTopics` / `query_room_topics` | Room, query, authorized filter, result/evidence limits and optional budget → `SignalReadResult` with containers and NMF generation receipt |
| `activateFactQualifier` / `activate_fact_qualifier` | Qualifier, `FactQualificationPolicy`, optional language hint and estate; absent language cannot authorize language-scoped filtering |
| `activateLatticeScorer` / `activate_lattice_scorer` | Active scorer, catalog and policy binding. A handle not in the registry throws `estateNotOpen` (Rust `Err("estate not open")`) before the policy is checked. |
| `runLatticeScoreBatch` / `run_lattice_score_batch` | Scorer/catalog/policy, bounded source limit and time → `LatticeScoreBatchReport`. Scoring runs first for the whole batch; derivation results are written at the end, each after reading its drawer again. A scorer error, or a score that does not match its request (source revision, catalog, package, provider recipe, policy profile), fails the batch at that source: it writes no score rows and rejects only that source's provider-upgrade ticket. Status: the run-then-write order is in GeniusLocusKit's duty-model-phases change, where the match is still checked at the end (ADR 0276). |
| `reviewLatticeScores` / `review_lattice_scores` | Current accepted suggestions for source IDs under catalog/policy. A handle not in the registry throws `estateNotOpen` (Rust: an `Err` string carrying `EstateNotOpen`'s Debug text). |
| `applyLatticeScores` / `apply_lattice_scores` | Explicit `LatticeApplyRequest` values, catalog/policy, actor and time → apply outcomes. A handle not in the registry throws `estateNotOpen` (Rust: an `Err` string carrying `EstateNotOpen`'s Debug text), after the recall-generation bump. |
| `reviewActiveLatticeScores`, `applyActiveLatticeScores` / `review_active_lattice_scores`, `apply_active_lattice_scores` | Review/apply using the active binding. Both throw `estateNotOpen` (Rust `Err(LatticeVerbError::EstateNotOpen { estate_uuid })`) for a handle not in the registry; apply checks after the recall-generation bump. On an open estate with no active scorer, review answers `[]` and apply answers `refused` for each request. With a scorer active, apply refuses a blank actor id with `LatticeScoreError.invalidPolicy` (Rust `LatticeVerbError::InvalidPolicy`); other storage or derivation failures are rethrown (Rust `LatticeVerbError::Underlying { reason }`). |
| `latticeScoreOwedCount` / `lattice_score_owed_count` | Full filing debt, independent of the foreground gate. Only the internal census count gives way. |
| `queryFacts(_:in:coverageResolver:)` / `query_facts` | `FactQuery` → `FactQueryPage`, canonical source-context values and stable cursor |
| `factQueryCoverage` / `fact_query_coverage` | Current accepted source-work coverage, including complete-empty/filtered-negative and distinct legacy/deferred state |
| `acceptedFactRejectionReasonCounts` / `accepted_fact_rejection_reason_counts` | Current accepted source result → bounded diagnostic reason/count map; absent legacy metadata means empty |

Qualified negative suppression and positive shape routing occur inside the
existing extraction workflow. These APIs neither introduce another classifier
scan nor auto-apply filing suggestions. Typed fact extraction preserves canonical
value and evidence semantics. Finished mixed results save their individually
validated facts and retain rejection counts separately. A call with no validated
facts and rejected candidates remains rejected, never successful empty output.

### Coordination values and control

| Value | Actual contract fields / meaning |
|---|---|
| `QualifiedWorkerProfile` | taskID, language, shapeIDs, packageID, providerRecipeID, contractVersion, qualityProfileID, rank; local trusted catalog |
| `ProviderRegistration` | id, deviceID, taskID, packageID, providerRecipeID, contractVersion, qualityProfileID, languageSet, shapeIDs, authorizedScopeRef, resourceClass, readiness, issuedAt, expiresAt, recordRevision |
| `WorkClaim` | id, sourceID, workKeyDigest, deviceID, registrationID, selectionPolicyRevision, issuedAt, expiresAt, recordRevision |
| `FeaturePreference` | taskID, enabled, desiredQualityProfile; no implemented upgradePolicy field. `FeaturePreference.absent(taskID:)` (public static) / `FeaturePreference::absent(task_id)` (pub) is the value of an absent row: disabled for `fact-extraction`, enabled for every other task |
| `DeviceExecutionPreference` | deviceID, taskID, mode, localBudget, remoteWaitMillis, fallback |
| `CoordinationPolicy` | registrationMaxAgeMillis, claimDurationMillis, renewBeforeExpiryMillis, futureSkewMillis, revision |
| `PreferredWorkerConfiguration` | localDeviceID, language, authorizedScopeRef, catalog, resourceClass, policy |
| `PreferredWorkerDecision` | Explainable selection/admission result used by real fact and filing consumers |

The table names Swift fields; Rust uses native snake case and the implemented
Codable/serde wire mappings. HLC revisions retain full-width `physicalTime`,
`logicalCount`, `nodeID` fields through the established packed representation.
Issued/expiry times are UTC milliseconds, distinct from receipt arrival time.
Claims bind source correlation and a work digest; they do not carry source text.

| Swift / Rust | Public behavior |
|---|---|
| `PreferredWorkerConfiguration.load(directory:)` / `PreferredWorkerConfiguration::load` | Read `qualified-workers.json`; no weights loaded |
| `configurePreferredWorker`, `clearPreferredWorkerConfiguration` / `configure_preferred_worker`, `clear_preferred_worker_configuration` | Install/remove per-estate catalog and policy |
| `registerProvider` / `register_provider` | Validate/persist a capability registration |
| `refreshFactProviderRegistration`, `refreshLatticeProviderRegistration` / `refresh_fact_provider_registration`, `refresh_lattice_provider_registration` | Advertise the bound active provider only when its catalog identity matches |
| `setFeaturePreference(_:for:now:)`, `setDeviceExecutionPreference(_:for:now:)` / `set_feature_preference(handle, preference, now_ms)`, `set_device_execution_preference(handle, preference, now_ms)` | Persist task enablement and device policy as preferences-table rows (4.80.0). `setFeaturePreference` / `set_feature_preference` refuses a change of `enabled` for task `fact-extraction` before any write, an absent row counting as disabled, and stores a policy or profile edit that keeps `enabled` (ADR 0233; Swift `DerivationStoreError.invalid("feature_preference.fact-extraction is set only through setFactExtractionEnabled")`, Rust `Err` holding the display text of `DerivationStoreError::Invalid`, `"invalid derivation: feature_preference.fact-extraction is set only through set_fact_extraction_enabled"`; ADR 0230) |
| `setFactExtractionEnabled(_:for:now:)` / `set_fact_extraction_enabled(handle, enabled, now_ms)` | Swift `public func setFactExtractionEnabled(_ enabled: Bool, for handle: EstateHandle, now: Date) async throws`; Rust `pub fn set_fact_extraction_enabled(&self, handle: &EstateHandle, enabled: bool, now_ms: i64) -> Result<(), String>`. The one writer of `feature_preference.fact-extraction` (spec § FACT_EXTRACTION_DUTY, *The gate*): reads the stored row (absent reads as `FeaturePreference.absent(taskID:)` / `FeaturePreference::absent`), sets `enabled`, keeps `desiredQualityProfile` and `upgradePolicy`, and writes through the same path as `setFeaturePreference` (its validation, `estateNotOpen` on a close during the write, the same census marks). Callers: the fact-extraction permit test seam, and the `mootx01 preference set fact-extraction` opt-in (ADR 0230). Status: the opt-in command is not built, so only the test seam calls it |
| `featurePreference`, `workerPreferences` / `feature_preference`, `worker_preferences` | Read effective feature defaults and persisted dynamic controls; an absent `feature_preference.<taskId>` row reads as `FeaturePreference.absent(taskID:)` / `FeaturePreference::absent(task_id)` |
| `workerPreferenceJSON`, `setWorkerPreferenceJSON(key:value:for:now:)` / `worker_preference_json`, `set_worker_preference_json(handle, key, value, now_ms)` | Product preference get/set bridge (table rows, 4.80.0). The set refuses a change of `enabled` in key `feature_preference.fact-extraction` before any write, as `setFeaturePreference` does, and stores a value that keeps `enabled` (ADR 0230, ADR 0233); the get reads it |
| `preferredProducer` / `preferred_producer_status` | Read selection for exact work, shapes, persisted first-owed time and injected current time |
| `preferredWorkerContext` / `preferred_worker_context` | Obtain the consumer context; `status` reads selection, `admit` persists/rechecks the claim before local invocation |

Rust context methods `status_with_execution` and `admit_with_execution` add an
explicit execution request while preserving existing methods. Swift adds a
defaulted `executionRequest`. The proposed `claimDerivation`, `acceptDerivation`
and generic `derivationStatus` facade names are not public APIs. Current claiming
uses `PreferredWorkerContext.admit` and `PreferredWorkerStore`; acceptance uses
the receiver operations below. Fact duty status and filing reports retain owed,
deferred and waiting-resource counts/reasons even without a local extractor.

### Local resource interface

| Swift / Rust | Contract |
|---|---|
| `LocalExecutionInput` | resourceClass, thermal, power, lifecycle, lowPowerMode |
| `LocalExecutionRequest` | backgroundBatch or explicit foregroundSingleSource |
| `DutyEligibility` | runnable, deferredToProvider, waitingResource, disabled, unavailable; GLK-owned |
| `LocalExecutionReport` | eligibility, reason, maximumSources; computed runnable |
| `LocalExecutionAdmission.evaluate` / `local_execution_admission` | Pure input/request/mode → bounded resource report |
| `setLocalExecutionInputProvider(_:for:)` / `set_local_execution_input_provider` | Install/clear live per-estate input; close clears the slot |
| `localExecutionEligibility(for:taskID:request:)` / `local_execution_eligibility` | Feature/resource report; qualified selection remains another prerequisite |
| `localWorkerChoices(for:taskID:)` / `local_worker_choices` | Typed accepted local presets matching the installed active provider and budget |

Fact and filing batch APIs retain existing callers: Swift defaults the new
request to backgroundBatch; Rust offers additive `_with_execution` variants.
Consumers check policy and live inputs before calls, preserve debt on refusal,
and bound an explicitly selected foreground path to one source/chunk. App
composition supplies `PlatformLocalExecutionEligibility.snapshot`; headless
Apple composition supplies `ProcessLocalExecutionEligibility.snapshot`. Rust
provides injection/pure semantics, not OS telemetry. Preset discovery is an API,
not a GUI picker. Product preference discovery includes dynamic worker keys and
`runtime_memory_budget_bytes` in both ports; memory is a validated device-wide
runtime setting, not an estate allocation or received-result quality constraint.

### Transfer, configuration and receiver entry points

| Swift / Rust | Contract |
|---|---|
| `DerivationTransferTables.sourceAndArtifactTables`, `.tables`, `.manifest` / `source_and_artifact_tables`, `tables`, `manifest` | Explicit source/artifact and HLC coordination declarations |
| `DerivationSyncSession.install`, `.recover` / `install`, `recover` | Bind accepted-result recovery and read visibility to the supported sync path |
| `DerivationSyncStorage(wrapping:sourceAccess:reportFailure:)` / `with_source_access`, `with_failure_reporter` | The engine storage and outbound authorizer of the derivation sync path. Rust's `with_source_access` installs the default `eprintln` reporter; `with_failure_reporter` replaces it. The source-access check has no default in either port: every construction passes it. Inbound rows (`insertSync` / `upsertSync`, `insert_sync` / `upsert_sync`) pass through unchanged: drawer bits 27-29 and kg_facts bit 14 are recomputed beneath it at LocusKit's inbound seam (`InboundSyncStorage` in both ports, in Swift under `SensitivityFilteredStorage`), which the composition installs under it (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS). Local storage operations reach the base unchanged: both ports forward the two checkpoint brackets (`withBulkWrites` / `with_bulk_writes`, `withDeferredCheckpoints` / `with_deferred_checkpoints`), the on-demand WAL checkpoint `checkpointWAL(mode:)` / `checkpoint_wal` (the base's `WalCheckpointResult`, not the default `.noWAL` / `NO_WAL`), the options overload `withBulkWrites(options:_:)` / `with_bulk_writes_options` (so a caller's `BulkWriteOptions` reaches the base), `auditTableExists()` / `audit_table_exists`, `withIndicesDropped(_:_:)` / `with_indices_dropped`, `encryptionPending` / `encryption_pending`, `openExisting` / `open_existing`, `tableExists` / `table_exists`, `schemaLedgerVersion(for:)` / `schema_ledger_version_for`, and `hasNoTables()` / `has_no_tables` with explicit value and error transparency: a base `true` or `false` (Swift `Bool`, Rust `StorageResult<bool>`) returns unchanged, and a base error (Swift throw, Rust `Err`) propagates unchanged, once per call, with no catch, substitution, empty or false default, or `featureGated("hasNoTables")` fallback; Rust forwards `merge_shard`, `estimated_reclaimable_bytes` and `perform_maintenance`. Swift has no `mergeShard` on `Storage` and the Swift wrapper does not conform to `StorageMaintenance` (known gap). The outbound check (`sourceAccess` / `access`) receives the source id the row names (text as stored, in whichever UUID spelling; a typed UUID value as its lowercase text), and the first stored copy of that drawer found (the id as given first, then its uppercase, then lowercase form for UUID text); when both spellings are stored, every copy must pass the state, tier and tombstone checks (in Swift also the sync ceiling) before access is asked, in both ports. Observer failures never enter the stream; they go to the reporter as a `DerivationSyncFailure` (`.authorizerError` / `AuthorizerError`, `.retractionLookupFailed` / `RetractionLookupFailed`, `.retractionAbandoned` / `RetractionAbandoned`, shape under the table). Swift `reportFailure:` defaults to `DerivationSyncStorage.logFailure` (OSLog error, subsystem `com.mootx01.kit`, category `GeniusLocusKit`); Rust `new` and `with_source_access` install the default `eprintln!` reporter, and `with_failure_reporter` replaces it. An authorizer error on an observed insert or update withholds the change and is never a retraction; a failed retraction scan is retried in-stream, first after 50 ms, doubling, capped at 5000 ms. When the observed stream ends, by any exit path, each source id still pending is reported once as `.retractionAbandoned` / `RetractionAbandoned`; a scan that succeeded is not reported. Rust delivers that report through the reporter captured when the stream was opened, so it arrives after the wrapper is dropped. Swift `retractions(table:sourceID:emit:)` throws `CancellationError` when cancelled instead of returning a partial scan. Rust delivers `drawers` and derived-table streams through one process-wide driver thread. A panic in a stream's storage calls, access check or reporter ends only that stream and disconnects its consumer; abandonment reporting is panic-protected and best-effort if the reporter panics. A driver thread-start failure returns a storage backend error from `observe()` without leaving the registry marked as running. Swift's per-stream tasks already end on termination and are unchanged; no signature change. |
| `reconcileDerivedArtifacts` / `reconcile_derived_artifacts` | Bounded receiver pass (default 64), time and `DerivationReceiverPolicies` → report; the pass also runs one bounded page of the dangling-pointer scan, and `DerivationReceiverReport.restored` / `restored` counts work keys that accept a surviving result again. The acceptance cursor laps the table (a pass that finds no row after it starts the next at the first row), so a waiting or refused row is checked again once per lap, with no expiry. A fact result whose cited qualification receipt is not accepted yet counts as `waiting`, never `refused` (GLK SPEC § Transferred derivations). A row that raises `DerivationStoreError` invalid (an envelope, artifact or cited receipt that does not decode, or an acceptance pointer that does not match its result) counts as `invalid` and the pass moves on, in both ports; a fact refresh LocusKit's audit gate refuses counts as `refused` and the pass moves on; any other error (a storage failure, or another LocusKit refusal) ends the pass with that error and the cursor stays where it was. A fact copy that a source tightening contested after its result was accepted leaves the result `retained`; before acceptance a contested copy of an accepted artifact fact agrees (4.76.0, GLK SPEC Received fact rows); a quiesced or draining estate -> `estateQuiesced` (Rust: `EstateQuiesced`'s text), for any limit. Then a `limit` outside 1...256 -> `DerivationStoreError.invalid("invalid receiver limit")` / `Err("invalid receiver limit")`, even on a stale handle. Then a stale handle -> `estateNotOpen` / `Err("estate not open")` |
| `rewindDerivationAcceptance(_:)` / `rewind_derivation_acceptance(handle)` | Deletes the acceptance cursor, so the next receiver pass starts at the first received result. Writes no content, changes no acceptance, idempotent → whether a cursor was removed (`Bool`; Rust `Result<bool, String>`). A quiesced or draining estate -> `estateQuiesced`. Then a stale handle -> `estateNotOpen` / `Err("estate not open")`. Called by `mootx01 upgrade`'s derivation quality rank step |
| `acceptTransferredDerivation(_:resultID:policies:now:)` / `accept_transferred_derivation(handle, result_id, policies, now_millis)` | Result ID, receiver policy and this device's time (`now: Date` / `now_millis: i64`; it stamps the audit event of a fact refresh the acceptance applies) → disposition. A fact result commits through LocusKit `refreshTransferredFacts` / `refresh_transferred_facts` (GLK SPEC § Transferred derivations, Refreshed facts); a refresh LocusKit's audit gate refuses returns `refused`; a quiesced or draining estate -> `estateQuiesced`. Then a stale handle -> `estateNotOpen` / `Err("estate not open")` |
| `DerivationReceiverConfiguration.load`, `.decode` / `load`, `from_json` | Trusted receiver policy from the same local `qualified-workers.json` file |

Worker configuration uses `localDeviceId`, `language`, `authorizedScopeRef`,
`catalog`, `resourceClass`, `policy`. Receiver parsing also accepts
`receiverContracts` and `allowBaselineReceiverProfiles`. `DerivationReceiverContract`
binds taskId, semanticRecipeId, catalogId, targetPolicyRevision, qualityProfileId
and classifier-specific minimumScore/latticeDepth. Known fact contracts map from
trusted fact profiles; classifier contracts are explicit. Baseline rank zero is
not implicitly trusted. Product reload removes old configuration/trust when the
file disappears or is malformed. Trust configuration never installs weights.

Declared coordination tables are `model_provider_registrations` and
`derivation_work_claims`; immutable result/part tables remain `derivation_results`
and `derivation_result_parts`. Local acceptance/checkpoint state is not portable
completion authority. Estate 1.14 schema installation and the versioned manifest
carry this composition; ordinary synchronized fact rows remain hidden until
local validation permits them. Hardware and real CloudKit proofs
remain separately pending.

#### Internal Swift observer-end test support

```swift
internal init(wrapping base: any Storage,
              sourceAccess: @escaping SourceAccess,
              reportFailure: @escaping FailureReporter = DerivationSyncStorage.logFailure,
              observerDidEnd: (@Sendable () -> Void)?)
```

This overload belongs to `DerivationSyncStorage`. The callback fires once per
drawer or derived-table stream, after abandonment reporting and all four
observer tasks finish: the worker, the changes and sources feeds, and the retry timers with their child group. It does not fire merely
because cancellation was requested. The public initializer requires sourceAccess (no default) and installs no end signal; it
installs `nil` and retains the unawaited production cleanup path. This is internal test support only. Rust's process-wide driver
needs no matching seam: tests wait for the stream entry to release its reporter.

#### Derivation observer failure type: `DerivationSyncFailure`

The derivation observer reports through this type, in both ports. `detail` carries
the error's description: Swift `String(describing: error)`, Rust `format!("{e:?}")`.
`attempt` starts at 1 in both ports. `attempts` on the abandoned case counts the
source's failed scans so far, so it is at least 1; it is reported once per source
still pending when the stream ends. Swift's `Equatable` compares `detail` as a
`String`, not as `any Error`.

```swift
public enum DerivationSyncFailure: Sendable, Equatable {
    case authorizerError(table: String, rowKey: UUID?, event: StorageEvent, detail: String)
    case retractionLookupFailed(table: String, sourceID: String, attempt: Int, detail: String)
    case retractionAbandoned(table: String, sourceID: String, attempts: Int)
}
public typealias FailureReporter = @Sendable (DerivationSyncFailure) -> Void   // nested in DerivationSyncStorage
public static let logFailure: FailureReporter   // on DerivationSyncStorage
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivationSyncFailure {
    AuthorizerError { table: String, row_key: Option<uuid::Uuid>, event: StorageEvent, detail: String },
    RetractionLookupFailed { table: String, source_id: String, attempt: u32, detail: String },
    RetractionAbandoned { table: String, source_id: String, attempts: u32 },
}
pub type FailureReporter = dyn Fn(&DerivationSyncFailure) + Send + Sync;
impl DerivationSyncStorage {
    pub fn with_failure_reporter(self, reporter: Arc<FailureReporter>) -> Self;
}
```


## Wing lexicon query and recall

Swift `GeniusLocusKit` exposes the selected-signal neighbor reader and the
explicit expansion helpers:

```swift
public func queryWingLexicon(
    _ handle: EstateHandle, wingID: String, term: String, limit: Int = 32
) async throws -> SignalReadResult
public func expandWingLexiconQuery(
    _ handle: EstateHandle, query: String, wingID: String,
    maxExpansionTerms: Int = 8, maxUTF8Bytes: Int = 256
) async throws -> WingExpandedQuery
public func recallWithWingLexicon(
    _ handle: EstateHandle, request: GLKRecallRequest, wingID: String,
    maxExpansionTerms: Int = 0, maxUTF8Bytes: Int = 256, now: Date = Date()
) async throws -> GLKRecallResult
```

`now` on `recallWithWingLexicon`: the caller's instant (SPEC I-8); the recall runs at it. The `Date()` default is staged and goes when callers pass an instant.

Rust `EstateCoordinator` provides `query_wing_lexicon(handle, wing_id, term,
limit)`, `expand_wing_lexicon_query(handle, query, wing_id,
max_expansion_terms, max_utf8_bytes)`, and
`recall_with_wing_lexicon(handle, request, wing_id, max_expansion_terms,
max_utf8_bytes, now_millis)`. The selected query is limited to 1…32 neighbors.
Expansion is explicitly opt-in and preserves the caller's `GLKRecallRequest`
fields. Missing or dirty lexicons do not turn into a successful empty selected
read; the reader's receipt declares availability and generation. Wing lexicon query
does not change `recall` or any default preset.

The capture-time fold is internal: `installWingLexiconMutationObserver` /
`install_wing_lexicon_mutation_observer` (crate-internal) installs
`WingLexiconMutationObserver`, a LocusKit `DrawerSourceMutationObserver` /
`SourceMutationObserver` whose session collects per-wing `WingLexiconChange`s
and calls `WingLexiconStore.foldMutations` / `fold_mutations` once per wing at
finish. No public GLK signature changes.

`rebuildScopedWingLexicons(_:now:maxDocuments:)` rebuilds the lexicon of every
scoped-LSA wing and throws `estateNotOpen` for a handle not in the registry. Rust has
no aggregate verb.

## Explicit Arctic and container readers

Swift `GeniusLocusKit` exposes `rebuildContainerCentroids(_:now:maxSources:)`,
`queryContainerSignal(_:query:filter:limit:budget:)` and
`queryArcticSignal(_:query:filter:limit:budget:)`. Rust `EstateCoordinator`
exposes `rebuild_container_centroids`, `query_container_signal` and
`query_arctic_signal` with the matching handle, query, filter, limit and
optional budget; the rebuild takes time and maximum-source arguments.
The two direct readers validate limit and budget in 1…256. The default
candidate frontier is `min(max(limit × 4, 64), 256)`; the caller may select a
budget in that range. Q01 returns `sources` with `arctic-int8-span`; Q04
returns `containers` with `arctic-centroid-fp32` and representative source
evidence. Each receipt reports the actual model and serving generation when
applied. These additive methods do not install a default recall route or
promote the remaining generic signal kinds. On a frozen handle the container
reader returns no items, availability `missing` and reason
`frozen_checkpoints_unavailable` after the provider check; without a published
provider it returns `no_published_provider` first. Frozen fact checkpoints live
for the handle only, and no caller is told a checkpoint was persisted.

Container centroids are kept per (container, lane) in a lane checkpoint row that
holds sums, counts and order-independent digests only, with one member row per
(source, lane) beside it (`p05-container-members`, id `"<sourceID>|<lane key>"`).
`foldContainerCentroidSources(_:sourceIDs:freshlyEncoded:now:)` /
`fold_container_centroid_sources` / `fold_freshly_encoded_container_centroid_sources`,
`removeContainerCentroidSources` / `remove_container_centroid_sources` and the
rebuilds read and write only the rows their sources name, in one atomic checkpoint
commit per call. A commit that loses to a concurrent fold writes nothing and marks
the estate owed a rebuild (Swift `CancellationError`, Rust
`SignalReadError::CentroidCommitLost`); the fold re-reads, so a caller may retry.
A handle not in the registry (closed, never opened on this kit, or mid-close) throws
`estateNotOpen` before any lease, queue, cache or write, and marks nothing (Rust
`EstateNotOpen`; on the signal reads, `SignalReadError::Underlying` carrying its text).
An impatient capture retries its inline fold on that loss and, if every attempt
loses, returns the drawer with the estate owed a rebuild.

The lane updater forwards its filing instant unchanged to SynapseKit
`writeContainerVectors(_:now:)` / `write_container_vectors`: Swift `now` is a
`Date`; Rust `now_millis` is Unix epoch milliseconds. Publication and
stale-vector deletion batches receive the same instant. Stored
`vectors.filed_at` ISO8601 TEXT preserves it at millisecond precision.
No signature changes.

## Wing LSA production and selection

The Swift owner is `GeniusLocusKit`; Rust's is `EstateCoordinator`.

```swift
public func rebuildWingLSA(
    _ handle: EstateHandle, wingID: String, now: Date,
    maxDocuments: Int = 10_000_000
) async throws -> ScopedBuildReport
public func queryScopedLSA(
    _ handle: EstateHandle, query: String, wingIDs: [String],
    filter: LocusKit.Filter = .all([]), limit: Int = 10,
    budget: Int? = nil, expectedGeneration: String? = nil
) async throws -> SignalReadResult
```

```rust
pub fn rebuild_wing_lsa(
    &self, handle: &EstateHandle, wing_id: &str,
    now_millis: i64, max_documents: usize,
) -> Result<ScopedBuildReport, SignalReadError>;
pub fn query_scoped_lsa(
    &self, handle: &EstateHandle, query: &str, wing_ids: &[String],
    filter: &Filter, limit: usize, budget: Option<usize>,
    expected_generation: Option<&str>,
) -> Result<SignalReadResult, SignalReadError>;
```

`querySignal` / `query_signal` accepts the `dense` / `lsa` selector for a
wing or estate and forwards query, filter, limit and optional budget. Estate
selection requests the live wings; the direct method also accepts an explicit
multi-wing list. Each selected wing has its own frontier, bounded by `budget`
or `min(max(limit * 4, 64), 256)`; limit/budget validation remains 1…256.
`expectedGeneration` is available on the direct method only. Supplying it with
other than one wing, with no published generation or with a different digest
fails. It never selects a substitute basis.

`SignalReadReceipt` adds optional `scopeGenerations: [String: String]` (Rust
`Option<BTreeMap<String, String>>`, shared wire name `scopeGenerations`). Keys
are canonical wing IDs and values are basis digests. A single-wing receipt
also includes `resolvedModelID: lsa-v1/<wing>` and `generation`; multi-wing
receipts use estate scope and omit those single-space fields. Applied
representation is `lsa-fp32`; result kind is `sources`. Availability is `missing`
with `no_published_provider` when no selected wing has a read, otherwise
`available` with `bounded_candidate_frontier`. Coverage reports emitted count
and false completeness; it does not attest every requested wing.

### Derived-signal tail report

```swift
public struct OwedDerivedSignal: Codable, Sendable, Equatable {
    public var scopeID: String   // wing or room id
    public var lane: String      // "lsa" | "lexicon" | "topics"
    public var reason: String    // refusal reason or failure cause
}
public struct DerivedSignalRebuildReport: Codable, Sendable, Equatable {
    public var touchedWings, rebuiltWings, lexiconWings, topicRooms, owedTopicRooms: [String]
    public var currentLexiconWings: [String]   // touched wings whose lexicon was already current: not built, not owed
    public var owedSignals: [OwedDerivedSignal]
    public var completed: Bool
}
public static let wingLexiconMaxDocuments: Int   // 4,096, the default of each coordinator's wing-lexicon budget (`wingLexiconBudget`), which the census, the duty batch, the tail and the lexicon reads use
public static let importTailLexiconBuildLimit: Int   // 16, the wing lexicons an import tail builds inline
```

`rebuildDerivedSignals(handle:sourceIDs:wingID:lanes:topicsNow:lexiconBuildLimit:now:)`
takes `lexiconBuildLimit: Int? = nil`; Rust
`rebuild_derived_signals(handle, source_ids, wing_id, lanes, topics_now,
lexicon_build_limit: Option<usize>, now_millis)` and the associated constant
`EstateCoordinator::IMPORT_TAIL_LEXICON_BUILD_LIMIT` are the twins. Past the
limit a touched wing is reported owed with lane `lexicon` and reason
`deferredToDrain`, and the wing-lexicon duty drain builds it (SPEC § Import
derived-signal tail). `nil` / `None` builds every touched wing.

Rust `scoped_lsa::OwedDerivedSignal { scope_id, lane, reason }` and
`DerivedSignalRebuildReport.owed_signals` (serde camelCase, defaulted when
absent) are the twins; the budget's default is the crate-internal
`WING_LEXICON_MAX_DOCUMENTS`. `rebuildDerivedSignals` /
`rebuild_derived_signals` keeps its signature; refused and failed per-wing and
per-room builds are reported in `owedSignals` instead of thrown.

Discovery adds an `lsa` capability for each scoped model with a positive
published vector epoch, with supported scopes `wing`/`estate` and result kind
`sources`. It reads registry metadata without training or probing a query;
availability is not complete coverage or a promise of query hits. Existing
unscoped `reindexCorpus` keeps its signature and includes scoped rebuild reports
in completion. Generic reindex scope/lane APIs remain pending. The SPEC owns the
N/E, state-0…3 and source-revision admission contract.

## Derivation and fact-duty surface

Both ports expose `SourceRevision`, `WorkKey`, `DerivationIdentity`,
`DerivationCoverage`, `SourceByteRange`, `DerivationOutcome`, `DerivationResult`,
`DerivationArtifactRef`, `DerivationResultPart`, `DerivationSourceSnapshot` and
`DerivationAcceptancePolicy`. Serialized field names and digest domains are shared.
Policy supplies qualified profile ranks locally, and optionally this device's active
fact-extractor recipe: `activeProviderRecipeID: String?` (init parameter, default nil)
and `withActiveProviderRecipe(_:)` / `active_provider_recipe_id: Option<String>`
(`new` leaves it none) and `with_active_provider_recipe(Option<String>)`.
`PreparedDerivationAcceptance` carries it (`activeProviderRecipeID` /
`active_provider_recipe_id()`). `DerivationStore.commit` uses it between equal-rank
results (GENIUSLOCUSKIT_SPEC § Common identities and local acceptance).

`DerivationStore` stages immutable results/parts, reads results/accepted pointers,
prepares acceptance and commits a prepared result using the caller's domain
transaction row store. Preparation reports waiting, invalid, refused, retained or
ready; commit can accept or retain. Artifact validation is required for nonempty
artifacts. `discardUnaccepted(resultID:) -> Bool` (Rust
`discard_unaccepted(&self, result_id: &str) -> Result<bool, DerivationStoreError>`)
removes a staged result and its parts when no acceptance pointer names it and no
fact carries it; fact publication calls it after every attempt.
`acceptedWithQualityRank(workKey:) async throws -> (result: DerivationResult,
qualityRank: Int64)?` (Rust `accepted_with_quality_rank(&self, work_key: &WorkKey)
-> Result<Option<(DerivationResult, i64)>, DerivationStoreError>`) is `accepted`
with the pointer's `quality_rank` (this device's acceptance rank; 0 when unreadable);
`accepted(workKey:)` is its result. The fact duty's peer settle reads it. `commit` treats an
acceptance pointer whose result row is missing as no acceptance, and records the
rank it applied in `derivation_results.quality_rank` for an accepted or a
retained result (GeniusLocusKitDerivations v2, excluded from sync). No standalone
receiver/transport service is introduced.

`DerivationStore.commitReplacingInvalid(_:currentSource:rowStore:invalidResultID:) async throws -> DerivationDisposition`
/ `DerivationStore::commit_replacing_invalid(prepared, current_source, row_store, invalid_result_id: &str)
-> Result<DerivationDisposition, DerivationStoreError>`: `commit` for a result
that re-derives a work key whose accepted result `invalidResultID` failed artifact
validation. While the pointer names that result the ranking tiers are skipped and
the new result replaces it; a pointer naming any other result is ranked as `commit`
ranks it. The lattice worker uses it to replace an invalid accepted score.

Lattice score artifact: `LatticeSuggestionAdapter.artifactKind` /
`ARTIFACT_KIND` is `"fdc-score.v2"`, the only kind either port writes or accepts
(`artifactID` / `ARTIFACT_ID` stays `"fdc-score-v1"`). Rust
`DerivationIdentity::canonical_data_swift_numbers<T: Serialize>(value: &T) ->
Result<Vec<u8>, DerivationStoreError>` is `canonical_data` with every `f64` in Swift
`JSONEncoder`'s number form; the score artifact is
written and re-encoded through it. Swift's `DerivationIdentity.canonicalData` is that
form already.

The receiver's restore reads three `DerivationStore` methods:

| Swift / Rust | Contract |
|---|---|
| `acceptanceIsDangling(workKeyDigest:) async throws -> Bool` / `acceptance_is_dangling(&self, work_key_digest: &str) -> Result<bool, DerivationStoreError>` | Whether the work key's acceptance pointer names a result row that is gone |
| `restoreCandidates(workKeyDigest:limit:) async throws -> [String]` / `restore_candidates(&self, work_key_digest: &str, limit: usize) -> Result<Vec<String>, DerivationStoreError>` | At most `limit` result IDs for the work key: the ones this device ranked, best stored rank first, then the lower ID; then the unranked publications, lower ID first. Attempt records never count toward the limit. The ranked read is filtered, ordered and limited in the storage query; the unranked read pages by ID and decodes only partial rows' envelopes |
| `danglingAcceptances(after:limit:) async throws -> (dangling: [String], last: String?)` / `dangling_acceptances(&self, after_id: Option<&str>, limit: usize) -> Result<(Vec<String>, Option<String>), DerivationStoreError>` | One page of pointers in pointer-ID order after `after`: the work-key digests whose result is gone, and the page's last pointer ID (nil / None once the scan passes the last pointer) |

`FactDerivationAdapter.publish(estateID:source:recipeID:spec:facts:store:derivations:now:qualifiedProfile:onDiscardFailure:)`
takes `onDiscardFailure: (@Sendable (String) async -> Void)? = nil`; Rust
`publish_with_profile(..., qualified_profile, on_discard_failure: Option<&dyn Fn(&str)>)`
takes it as its last parameter (`publish` passes `None`). It receives the ID of a
staged result whose discard failed; the attempt's own outcome is unchanged. The
fact duty passes a callback that records the ID for its next run's retry
(GENIUSLOCUSKIT_SPEC § Local fact publication during inference).

Fact-result artifacts (GENIUSLOCUSKIT_SPEC § Transferred derivations, Fact-result
`filedAt`):

| Artifact ID / kind | Payload | Notes |
|---|---|---|
| `facts-v1` / `kg-facts.v1` | JSON array of `KGFact`, keys sorted | `filedAt: Double` Apple reference seconds (matching `Date.timeIntervalSinceReferenceDate`), `ms / 1000 - 978_307_200` from the stored milliseconds; `templateBitmap` omitted when 0. Swift `FactDerivationAdapter.factArtifactData`, Rust `fact_artifact_bytes` |
| `canonical-facts-v1` / `kg-canonical-facts.v1` | `{facts, canonicalValues, rejectionReasonCounts?}`, keys sorted | `facts[].filedAt` as for `facts-v1` |

A receiver refuses any received envelope or artifact in which some object names a key
twice. Keys are compared after unescaping, as exact scalars (GENIUSLOCUSKIT_SPEC §
Transferred derivations, Duplicated keys). It also refuses a non-ASCII key at a
declared dictionary position and containers nested past 64 levels, and Swift
refuses a leading byte-order mark, a raw control byte and a trailing comma
(GENIUSLOCUSKIT_SPEC § Transferred derivations, Dictionary keys and received text).
Both ports also refuse a key holding U+212A, U+037E or U+1FEF after unescaping at
any position, an invalid escape or unpaired surrogate escape in any string, a value
other than an Int64 integer literal (no fraction, exponent, leading zero or `-0`) at
an integer field, and a value other than an ASCII string at an identifier field
(GENIUSLOCUSKIT_SPEC § Transferred derivations, Confusable keys, escapes, identifiers
and integers). They refuse any JSON kind other than a string at a text field and
any other than a number literal at a real-number field, null included (§ Text and
number fields). The receive entry point is internal in both ports:
Swift `ReceivedJSON.decode(_:from:)` (for a type conforming to `ReceivedDocument`) /
`check(_:as:)` with the position lists `ReceivedJSON.dictionaryPositions(_:)`,
`identifierPositions(_:)`, `integerPositions(_:)`, `textPositions(_:)` and
`numberPositions(_:)` (steps `Step.key`, `.index`,
`.anyKey`, `.anyIndex`) and the constant `ReceivedJSON.confusableKeyScalars`, which
throw `DecodingError`, and Rust `derivations::received_json::from_slice` (for a type
implementing `ReceivedDocument`) / `check(bytes, document)` with the position lists
`dictionary_positions`, `identifier_positions`, `integer_positions`,
`text_positions` and `number_positions` (steps `Step::Key`, `Index`, `AnyKey`,
`AnyIndex`) and the constant `received_json::CONFUSABLE_KEY_SCALARS`, which return
`serde_json::Error`.

Write-time ASCII (no signature change):
- **Construction.** `DerivationResult.init(workKey:producerDeviceID:packageID:providerRecipeID:qualityProfileID:outcome:coverage:artifactRefs:createdAt:)`
  (throws) and `DerivationResult::new(...) -> Result<_, DerivationStoreError>` refuse a
  non-ASCII envelope identifier: the device, package, recipe and profile ids, the
  work-key and source-revision fields, the artifact reference ids, kinds and digests,
  and the requested shape ids. The error is `DerivationStoreError.invalid` / `Invalid`,
  with the message `non-ASCII identifier <wire key>`.
- **Configuration.** These refuse a non-ASCII setting with
  `GeniusLocusKitError.invalidManifest(key:detail:)` / `InvalidManifest { key, detail }`:
  - `configurePreferredWorker` / `configure_preferred_worker`, key `localDeviceId`;
  - `activateFactExtractor` / `activate_fact_extractor` (`modelID@modelVersion`), key
    `packageId`;
  - `activateLatticeScorer` / `activate_lattice_scorer`, key `packageId`;
  - `activateFactQualifier` / `activate_fact_qualifier`, key `packageId`.

  Since this interface's 4.61.0 (2026-10-05), also: `activateFactExtractor` keys `recipeId` (the recipe id) and
  `providerId` (the spec's provider id); `activateFactQualifier` keys
  `providerRecipeId` and `profileId` (the policy's); `activateLatticeScorer` keys
  `providerRecipeId` and `policyProfileId`.

  Since this interface's 4.62.0 (2026-10-06), also: `activateLatticeScorer` / `activate_lattice_scorer` keys
  `catalogId` and `policyRevision` (the policy's); Rust `activate_fact_qualifier` key
  `templateCatalogId` (`FactQualifier::template_catalog_id`, when it returns one; the
  Swift `FactQualifier` has no template catalog).

  Rust `configure_preferred_worker` and `activate_lattice_scorer` return `String`,
  which carries the error's Debug text.

Exclusion reasons (no public signature change). A typed fact result's
`coverage.reason` follows one grammar in both ports, defined in
GENIUSLOCUSKIT_SPEC § Exclusion-reason grammar: `qualified-exclusions-v2:` clauses
`digest[@start:end,...]=shape,...`, the read-only `qualified-exclusions-v1:` subset
(whole clauses only), and `qualified-routing-v3:` `[v2 reason or null, selections]`.
The parser and writer are internal: Swift `ExclusionReason.parse(_:)` /
`formatExclusions(_:)` (with the received documents `ReceivedRoutingBody` and
`ReceivedTemplateSelection`, `ReceivedJSON.Document.routingSelections` /
`.templateSelection`), Rust `derivations::exclusion_reason::parse` /
`format_exclusions` / `format_routing`. Both ports write v2 scoped clauses (a whole
clause only for a checkpoint key with no recorded range); Rust also writes the routing
form. Both receivers accept a peer's chunk
qualification and template selection under a policy derived from the configured
base classifier policy (internal Swift `DerivationCoverage.qualificationScope`,
`scopedQualificationPolicyRevision`, `templateSelectionScope`,
`templateSelectionPolicyRevision`; Rust `DerivationCoverage::qualification_scope`,
`scoped_qualification_policy_revision`, `template_selection_scope`,
`template_selection_policy_revision`, public). `DerivationStore.prepare` /
`prepare` returns `invalid` with reason `invalid_template_selection` for a
template-selection reason that does not hold one, in both ports.

Swift compares received text as UTF-8 bytes (internal `ReceivedText`), as Rust does.

`FactDerivationAdapter` maps the existing duty to task `fact-extraction`, semantic
recipe `extract-all-grounded-v1`, catalog `legacy-extract-all-v1`, policy
`fact-source-v1` and shape `legacy.extract_all`. It records attempts and performs
accepted publication. `acceptedFactDerivation` / `accepted_fact_derivation` exposes
the selected receipt for a source. `FactDerivationAdapter.localPublicationRank: Int`
/ `FactDerivationAdapter::LOCAL_PUBLICATION_RANK: i64` (1) is the rank this device's
publication carries without a qualified profile, and the floor of the duty's peer
settle (GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY). The existing fact-duty and fact-read surfaces
remain the real consumers.

`MigrationV1_10ToV1_11` / `migration-v1-10-to-v1-11` is registered in the compiled
migration catalog. Its fact-derivation capsule advances the estate format to
1.11 (its own target, not the current format). This section does not implement provider registration, worker selection or sync claims.

### Fact-derivation acceptance source (R-305)

GeniusLocusKit conforms to LocusKit's `FactDerivationAcceptanceSource`
(LOCUSKIT_INTERFACE § Acceptance source), so LocusKit's fact readers read no GLK
table. Swift `public struct GLKFactDerivationAcceptanceSource: FactDerivationAcceptanceSource`
with `public init(storage: any Storage)`; Rust module
`glk_fact_derivation_acceptance_source`, `pub struct GlkFactDerivationAcceptanceSource`
with `pub fn new(storage: Arc<dyn Storage>) -> Self`, implementing the trait. Both
ports answer from that storage:

| Swift / Rust | Answer |
|---|---|
| `carriesBindingProtocolByEstateFormat()` / `carries_binding_protocol_by_estate_format` | True iff the `GLKEstateFormat` ledger is above 0 and the registered format is 1.11 or later; false at ledger 0, even when a format row is readable. A missing or malformed format row is an error: Swift `StorageError.invalidQuery`, Rust `LocusKitError::InvalidContent` |
| `acceptancePointer(workKeyDigest:)` / `acceptance_pointer` | The raw `derivation_acceptance` row for the work-key digest (`resultID` / `result_id`, `sourceRevisionDigest` / `source_revision_digest`); nil / `None` when absent. No other check: it is not `acceptedWithQualityRank` / `accepted_with_quality_rank` |

Rust storage errors are `LocusKitError::DatabaseUnavailable`.

GeniusLocusKit installs the source on every estate it opens and every
`DrawerStore` it builds, before the first fact read. Swift: the `EstateCoordinator`
open (frozen included), the flat-layout migration's open, branch estates and GLK's
internal `DrawerStore` builds. Rust: the coordinator open, hydration's open and
branch estates; a store whose `storage()` is `None` keeps LocusKit's defaults and
gets no source. GLK's own protocol probes call
`hasProtocolSchema(storage:acceptanceSource:)` /
`has_protocol_schema_with_acceptance_source` with this source.


## § 1: Package layout

**Swift:** `packages/kits/GeniusLocusKit/`

- `Sources/GeniusLocusKit/`: 202 `.swift` files (recursive). The `GeniusLocusKit` actor and
  its registry (`GeniusLocusKit.swift`), the coordinator/verb/fan-out/
  federation/grant/branch/migration extensions, and the Brain layer under
  `Brain/`, `Matrix/`, `Training/`, `Audit/`.
- `Sources/GeniusLocusKitMigrations/` and one `GLKMigration*` target per
  capsule (see the floors paragraph below).
- `Tests/`: eleven Swift test targets (listed in § 5).
- `Package.swift`

**Rust:** `packages/kits/GeniusLocusKit/rust/`

- `src/`: one module per surface (`coordinator.rs` as the module root with one
  file per method under `coordinator/`, `handle.rs`,
  `fan_out.rs`, `verbs/`, `audit/`, `brain/`, `matrix/`, `training/`);
  crate `genius-locus-kit`, lib `genius_locus_kit`.
- `../rust/schema-migrations/`: crate `genius-locus-kit-migrations`, the Rust
  migration capsules behind cargo features.

Naming differs by port convention (Swift `glkDeriveBranch` /
`registerStandingSignal`; Rust `snake_case`). The two versions also differ
in *shape*: Swift is the `GeniusLocusKit` actor with `async` methods; the
Rust version is synchronous (the `EstateCoordinator` struct, which carries the
verbs as its own methods (`capture`, `recall`, `withdraw`,
`expunge`, …) returning `Result<…, VerbDispatchError>`, with the public
instant forms `reanchor_at(handle, row_id, to_room, to_wing, to_lattice, now: i64)` and
`mutate_at(handle, row_id, kind, payload, now: i64)` and
`duty_debt_at(handle, kind, now_millis: i64)` (epoch milliseconds; Rust has no clockless
`reanchor`, `mutate` or `duty_debt`), and
`SerialLaneScheduler`). Value-level results agree across the
whole surface (SPEC § 8, I-15).

### Shared-content composition surface (1.1 target)

GLK owns the adapter and the operating-mode selection between the standalone
kits:

```swift
// GeniusLocusKit-owned implementation; not a LocusKit or CorpusKit dependency.
struct LocusDrawerCorpusContentSource: CorpusContentSource { /* Estate-backed */ }
```

```rust
pub(crate) struct LocusDrawerCorpusContentSource { /* Estate-backed */ }
impl CorpusContentSource for LocusDrawerCorpusContentSource { /* ... */ }
```

The adapter overrides the batched read (`records(for:)` / `records_for`) with
one `Estate.getDrawers(ids:)` / `Estate::get_drawers` call: one indexed drawer
query per chunk of ids, the same record per id as the single read.

For each `.glk` or `.corpusOnly` estate, `open`/`provision` constructs this
adapter and opens CorpusKit in attached `.wholeContent` mode. The adapter
projects Drawer id, content, revision/digest, and change cursor. CorpusKit
persists only derived Drawer-keyed state. `registerCorpus` (Rust `register_corpus`)
refuses a `CorpusContentEngine` that is not attached and `.wholeContent` with
`corpusModeViolation(mode:indexUnit:)` (Rust `CorpusModeViolation { mode, index_unit }`),
before any registry write; a corpus already registered for the handle stays
registered. A passage engine is refused by the same check (the GLK build has no
passage policy). `CorpusContentConfiguration`'s initializer refuses attached
plus passages with `attachedModeViolation` (CorpusKit's standalone-passages build
only); LocusKit and CorpusKit remain
independently usable because neither imports the other.

The 1.0-to-1.1 conversion does not drop legacy `removed_sources` rows through a
GLK-owned ladder. It clears them with CorpusKit's public
`RemovedSourceStore.deleteAll()` (Rust `delete_all()`), reached through the
owner's published `CorpusKitRemovedSources` v1 `schemaDeclaration` on the
migration's storage, attached without a schema migration. An absent table is not
created and has nothing to clear. The emptied table is retained at its owner's v1;
an attached or composite GLK estate does not open it, while a later standalone
CorpusKit open registers the owner's v1 declaration. Re-clearing an empty table is
a no-op.

`GLKMigrationCatalog.admitStamp(_:floor:offlineUpgrade:chainReachesCurrent:) throws(GLKMigrationCatalogError) -> StampAdmission`
(Swift) and `admit_stamp(stamp, floor, offline_upgrade, chain_reaches_current) -> Result<StampAdmission, MigrationChainError>`
(Rust) decide admission without reading or writing the estate. A missing stamp is
refused. A current stamp returns `.current` / `StampAdmission::Current`. For any
other stamp the checks, in order, reject a future format, a format below the
compiled floor, a request outside offline upgrade, then a chain that cannot
reach current. Success returns `.historical(found:)` / `StampAdmission::Historical { found }`.
The catalog checks every required hop from the compiled floor to the current format
(`EstateFormatVersion.current` / `CURRENT`), not just the last hop; a test checks the
known-hop list against `CURRENT`.

`GLKMigrationCatalog.chainReachesCurrent(floor:compiledHops:) -> Bool` (Swift) and
`chain_reaches_current(floor, compiled_hops) -> bool` (Rust, at the
`genius-locus-kit-migrations` crate root) are pure. They answer false for a nil
floor; otherwise true when every known hop whose source format is at or above
`floor` is in `compiledHops`. The reach `admitStamp` / `admit_stamp` takes is
`chainReachesCurrent(floor: compiledFloor, compiledHops: compiledHops)`.

`GLKMigrationCatalog.compiledHops: Set<EstateFormatVersion>` (Swift) and
`compiled_hops() -> Vec<EstateFormatVersion>` (Rust, crate root) list the source
formats of the hops this build compiles: one per enabled migration trait (Swift)
or feature (Rust). Status: both are internal on develop; GeniusLocusKit's
stamp-reach change makes them public.

Legacy pre-1.1 layouts are converted only by the upgrade entry of the optional
`GeniusLocusKitMigrations` catalog (R-287); runtime opens must use the stamp-only
check instead. The consumer transition remains staged (see Estate format
admission check). The current GLK product exposes only opaque storage/Corpus host seams and
contains no concrete historical step. The current estate format is 1.19
(`EstateFormatVersion.current` = `v1_19`; Rust `EstateFormatVersion::CURRENT`
= `V1_19`). Swift consumers select one floor trait, `MigrationFloor1_0`
through `MigrationFloor1_18`; each enables every step trait from its floor up
to the `MigrationV1_18ToV1_19` step (the chain `MigrationV1_0ToV1_1`,
`MigrationV1_4ToV1_5`, `MigrationV1_5ToV1_6`, … `MigrationV1_15ToV1_16`,
`MigrationV1_16ToV1_17`, `MigrationV1_17ToV1_18`, `MigrationV1_18ToV1_19`). `MigrationFloor1_0` starts at the 1.0→1.1 step;
`MigrationFloor1_1` through `MigrationFloor1_4` all start at the 1.4→1.5 step
(nothing separates those stamps any more); every later floor `MigrationFloor1_N`
starts at the 1.N→1.(N+1) step. `MigrationFloor1_0` through
`MigrationFloor1_6` also enable the two layout traits; `MigrationFloor1_7` and
later omit them, because a format 1.7 estate was already produced by a build
that writes the catalog layout. The flat-layout adoption (`MigrationFlatLayoutToCatalog`,
compiled into the GeniusLocusKit target itself as `FlatLayoutMigration`) is a
filesystem step rather than a format step, and one that
`EstateCatalog.open()` runs (the frozen `openFrozen()` and
`openFrozen(selecting:)` never run it): the first open of a machine holding a
pre-catalog flat estate moves it into the default record's directory before
the open returns, so no caller can open the default estate, and create an
empty one at the catalog path, ahead of the adoption.
`FlatLayoutMigration.pending(configurationDirectory:)` reports whether a
flat `estate.sqlite` sits at the configuration directory (the commands that
own the daemon ask it BEFORE their catalog open and stop the resident);
`pending(configurationDirectory:record:)` adds that `record` is the
registered default. `run(configurationDirectory:into:admission:fileManager:relocateKey:)`
(Rust `FlatLayoutMigration::run(configuration_directory, into, admission)`)
returns `.refusedKeyConflict(destination:)` (Rust
`FlatLayoutOutcome::RefusedKeyConflict { destination }`, the record's database
path) when the key held for that path cannot be read, is not 32 bytes, or
differs from the flat estate's, or, with no flat key, when a database sits
beside it; the key is checked before any directory, key or file is touched,
equal keys go on with both copies kept, and a catalog database already there is
`.refused` first. Otherwise `run` renames the flat
files into the record's directory (siblings first, `estate.sqlite` last, so
an interrupted run resumes; a rename whose source another opener already
carried across is skipped) and returns `.nothingToMove`, `.moved(files:)`
or `.refused(flat:catalog:)` when both layouts hold a database, which the
open surfaces as `EstateCatalogError.twoDefaultEstates(flat:catalog:)`.
`reclaimDefaultSlot(configurationDirectory:record:admission:ownerIdentifier:now:fileManager:relocateKey:disposeKey:)`
(async; `now: Date`, required; `disposeKey: (URL) -> [any Error]` defaults to
`EstateOpenPosture.disposeKey(databaseURL:)`; Rust
`FlatLayoutMigration::reclaim_default_slot(configuration_directory, record,
admission, owner_identifier, now_ms, key_backup)`). A catalog key that cannot
be removed throws its first failure (Rust `Io`) before the move, with the
catalog estate's files already removed, and a key conflict from the move comes
back as `.moved(.refusedKeyConflict(destination:))` / `Moved(RefusedKeyConflict)`.
It resolves that case by first proving the catalog candidate through
`proveSeededOnly(record:ownerIdentifier:now:)` before any change. On
`.seededOnly`, it removes the record's owned files, disposes the Keychain key
of the catalog database path and runs the move, returning
`.reclaimed(retired:moved:)`; on refusal it returns
`.refused(flat:catalog:reason:)` with a `ReclaimRefusal` (`.userContent` /
`.unreadable`) and the candidate unchanged under S-228 Q1; a slot only one
layout claims is `.moved(Outcome)`.

The Swift-only `FlatLayoutMigration.CandidateProof` is `.seededOnly` or
`.refused(ReclaimRefusal)`. `proveSeededOnly(record:ownerIdentifier:now:) async ->
CandidateProof` (`now: Date`, required) reads the catalog candidate without activating it: it refuses
a non-SQLite record as `.unreadable`, applies the manifest gate, refuses a
`<db>-journal` beside the database as `.unreadable` before any open, and
refuses an absent or empty database as `.unreadable`. It uses plaintext or,
for ciphertext, only the existing key, never minting one. It opens through
`SQLiteStorage.admit(configuration:)` without activation, attaches LocusKit
in frozen posture with private in-memory fingerprint storage, checks that
every drawer has a default wing's fixed charter id, every fact and tunnel has
such a source id, the diary is empty and the only rooms are default wings'
hint rooms, then closes. It does not inspect the content of items bearing
those ids. Unchanged means the main file and any existing
`-wal` are byte-identical; an empty `-wal` or `-shm` may appear. A hot-journal
rollback after the journal check is SQLite crash recovery, not a change by
the proof (S-228, S-285). mootx01's `FlatLayoutStep` may call the proof
standalone (S-276 item 3). Rust's proof is
`FlatLayoutMigration::prove_seeded_only(record, owner_identifier, now_ms) ->
CandidateProof`.

The 1.7→1.8 step is `runFactExtractionSettingMigration(handle:now:)` (target
`GLKMigrationV1_7ToV1_8`), Rust
`FactExtractionSettingMigrationExt::run_fact_extraction_setting_migration(&self, &EstateHandle, now_millis) -> Result<(), FactExtractionSettingMigrationError>`;
it seeds `fact_extraction` `"off"` where absent, keeps a stored value, and
stamps `v1_8` / `V1_8` (spec I-27).

Every
capsule trait (both layout traits and every `MigrationV1_x` step) is also
the package's default trait set, so a consumer that selects no floor compiles
every capsule and the package's own test run (§ 5) runs every capsule test target with a
non-zero count; a consumer that names traits replaces that set with its floor. The
1.8→1.9 step is `runPreferenceSeedMigration(handle:now:)` (target
`GLKMigrationV1_8ToV1_9`), Rust
`PreferenceSeedMigrationExt::run_preference_seed_migration(&self, &EstateHandle, now_millis) -> Result<(), PreferenceSeedMigrationError>`;
it seeds the five non-fact-extraction preferences `"on"` where absent,
creates `recall_ratings` and stamps `v1_9` / `V1_9` as the step's last
write (spec I-28). Rust consumers enable the matching
`genius-locus-kit-migrations/migration-floor-1-0` through `-1-17` feature,
each enabling the step features from its floor to `migration-v1-17-to-v1-18`;
the crate's default feature set is the ten steps `migration-v1-8-to-v1-9`
through `migration-v1-17-to-v1-18`, so a plain test run builds their test
binaries; the
Rust port never wrote the flat layout and has no such capsule, but it does
carry one capsule Swift has no twin of, the Windows base-directory adoption
step (its own section below).
A Swift consumer that names traits but no floor, or a Rust consumer that turns
off default features and enables no floor, compiles no capsule. The Corpus lane
stays dark until redundant content/chunk rows are removed, derived state is
rebuilt from Drawers, and verification succeeds. This is a lifecycle gate, not
a new public migration verb.

> **Two-tier surface.** The Swift `GeniusLocusKit` target declares 360
> top-level public nominal types (plus 26 top-level public typealiases),
> counted as the declarations in `Sources/GeniusLocusKit/` that begin a line
> with `public` followed by `actor`, `class`, `final class`, `struct`,
> `enum` or `protocol` (nested types and the migration targets are not
> counted). Only a small part of that surface is imported by another package
> (the library consumers are listed in SPEC § 3, "Consumed by"); the consumed contract is the Tier 1 set below: the actor, the verb
> frames, the recall results, the fan-out/federation/grant/branch/audit/
> migration types. § 2 Tier 1 documents that contract in full. The Tier 2
> subsection at the end of § 2 is a table of contents for the rest: the
> Brain-layer scheduler, signal specs, matrix tier, training daemon, and
> grant/audit internals, public for intra-kit and conformance use but not
> yet a cross-package dependency.

## § 2: Public types

### Tier 1: consumed contract

#### `GeniusLocusKit`

The composition actor that coordinates N estates and runs the Brain layer
(SPEC § 1, I-1…I-5). Its verb, fan-out, federation, grant, branch, signal,
and migration methods are declared across sibling extensions.

```swift
public actor GeniusLocusKit {
    public init()
    public var openEstateCount: Int { get }
    public var handles: [EstateHandle] { get }

    // Lifecycle (GeniusLocusKit+open.swift, GeniusLocusKit+close.swift) — SPEC B-1:
    // federate: establish the estate's Ed25519 federation identity through
    // identityKeyStore (only a registered estate this machine owns federates; off by
    // default). frozen: a read-only open: LocusKit opens the store frozen with a
    // private in-memory fingerprint store and no root seed, and GLK refuses matrix
    // and calibration writes for the handle.
    // now: the instant the estate opens at. A first open stamps its manifest with it;
    // every open seeds the estate clock from it.
    public func open(
        storage: any Storage,
        owner: OwnerCredentials,
        identityKeyStore: (any EstateIdentityKeyStore)? = nil,
        federate: Bool = false,
        frozen: Bool = false,
        now: Date
    ) async throws -> EstateHandle
    public func close(_ handle: EstateHandle) async throws
    // close clears the recall settings slot when it names the closing handle: afterwards persistedRecallSettings / persisted_recall_settings read none and the setters refuse notPersisted / NotPersisted, and the settings in force return to unset (Swift and Rust).
    // `close` drops the registry entry before its first await. The handle is stale from the start of close
    // (`estateNotOpen`), and a write that resumes during close fails its open check. Rust close is synchronous.
    // `open` throws `duplicateEstate` while the estate's `close` is still running (Swift: the handle is in
    // `closingHandles`). Rust has no such window.
    // `open` throws `estateNotOpen` when a close of the same estate runs during its monitoring-only noun-count read; it
    // then writes nothing and returns no handle. Nothing awaits between registry admission and topology registration.
    // Rust `open` is synchronous.
    // `close` also drops the developer signal log (Swift `signalLogByHandle`, Rust `signal_logs`) on both paths.

    // Composition-aware provisioning and lifecycle (GeniusLocusKit+provision.swift, +quiesce.swift, +drain.swift, +destroy.swift):
    // provision() is the GLK-owned create+open+wire path. It seeds the manifest with the
    // kind-prefixed framework profile and zoom window, then wires sub-stores based
    // on EstateKind. Corpus is always attached to a LocusKit-backed content source
    // with .wholeContent; no Corpus content/chunk table is opened.
    // Creation only (R-3): newDatabase is the source's token, minted before the storage
    // was built (sqliteFile(at:) on a SQLite path; classify(storage:) on PostgreSQL or
    // InMemory). Before any write the source stamp is re-read and a token minted for
    // another database is refused; a distinct corpusStorage is checked against its own
    // token, or without one must classify as new or stamped current. Re-provisioning a
    // storage that holds an estate is refused with .underlyingEstateFailure (see
    // § Estate format admission check, "New and initialized databases").
    // .duplicateEstate is left for a genuine UUID clash. The Rust provision takes the
    // same token, as its first argument, and the same EstateBackingStorage.
    // quiesce/drain update EstateMountState; destroy tears down the derived sub-stores
    // (the Corpus recall index, then the whole VectorStore vector store with
    // destroyAllVectors, R-239) and closes the estate if still open. It disposes of no
    // key and rewrites no canonical row (R-217). Canonical Drawers are unaffected by
    // Corpus cleanup; broad destroyAllVectors is forbidden. destroy, which retires the
    // estate, is the one exception (R-239).
    // embeddingModels defaults to the canonical 1.0 five-signal recall ensemble
    // (CorpusEnsemble.defaultEnsemble(): random indexing). Every provisioned
    // estate gets the production multi-signal default; the trainable signals train and
    // persist on first ingest/reindex. Pass an explicit single-element list (e.g.
    // [.deterministic]) only when one signal is specifically wanted. The Rust
    // `provision` takes `embedding_models: Vec<EmbeddingModelConfig>` (no default
    // arg in Rust — the app caller supplies `default_ensemble()`) and, as its first
    // argument, `new_database: NewEstateDatabase`, minted for that store's database
    // before the store was built.
    // now: the estate's creation instant. The manifest is stamped with it; the format
    // stamp, settings-import mark and wing hints carry it.
    public func provision(
        newDatabase: NewEstateDatabase,
        storage: any Storage,
        // Optional physical store for Corpus DERIVED state only; never Drawer text.
        // Its newDatabase token is needed for a fresh SQLite backing. EstateBackingStorage
        // is a top-level public struct, declared in § Estate format admission check,
        // "Provisioning is creation only".
        corpusStorage: EstateBackingStorage? = nil,
        owner: OwnerCredentials,
        params: EstateProvisionParams,
        embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
        now: Date
    ) async throws -> EstateHandle
    // Rust only (R-219, R-14): EstateCoordinator::with_identity_folder(self, identity_folder:
    // PathBuf) -> Self sets the per-user identity folder once; the host calls it before any
    // federating open or provision. A federating open or provision passes the folder to LocusKit
    // as IdentityPosture::Federating{identity_folder}. A non-federating open uses
    // IdentityPosture::Off and never touches the key store. An in-memory backend needs no
    // folder. A durable backend with no folder fails at runtime with
    // GeniusLocusKitError::IdentityFolderRequired. A provision with the ephemeral lifetime uses
    // an in-memory key store in both ports, as Swift does, so it needs no folder. Swift needs no
    // folder: its key is in the Keychain, chosen inside LocusKit's Estate.open.
    // Recorded divergence (notes only): a federating reopen of an ephemeral durable estate with
    // no folder fails in Rust; Swift opens it and reports an absent key at signing.
    public func mountState(for handle: EstateHandle) -> EstateMountState?
    // mountState: nil for a handle with no mount state (closed, or never issued). During close the handle is
    // stale but reads `.draining` until close drops the state after its awaits.
    public func quiesce(_ handle: EstateHandle) async throws
    public func drain(_ handle: EstateHandle) async throws
    // drain: a stale handle is refused with estateNotOpen (Rust EstateNotOpen). The mount
    // state goes draining, then quiesced, with a telemetry transition for each. After it
    // quiesces, drain best-effort flushes the registered dense vector store's resident-array
    // sidecar, unless the estate was opened frozen (a handle in matrixFrozenHandles /
    // matrix_frozen_handles, or Swift open(... frozen: true)): a frozen estate performs no
    // sidecar write on drain.
    // destroy tears down the Corpus recall index and the VectorStore vectors (derived
    // state only), then closes the estate if still open. It clears the whole vector store
    // with destroyAllVectors because it retires the estate, the one composed caller
    // allowed; every other composed path is ownership-scoped (R-239). It disposes of no
    // key and rewrites no canonical row, in both ports (R-217). `mootx01 db delete` is the
    // elevated path that removes the estate's files and keys.
    // destroy() refuses a handle whose close is running with `estateNotOpen` before any step; a close admitted during
    // the recall-index teardown is refused before the vectors are destroyed; a handle open at entry that another call
    // closed during teardown is refused rather than reported destroyed. An already-closed handle is a no-op. Rust
    // `destroy` is synchronous.
    public func destroy(
        storage: any Storage,
        // Optional physical store for Corpus DERIVED state only.
        corpusStorage: (any Storage)? = nil,
        handle: EstateHandle
    ) async throws

    // Identity-key disposal (R-217, R-219). Swift: deletes the estate's Ed25519 identity key
    // from the Keychain (service com.mootx01.estate.identity, account = the estate UUID). It
    // disposes of the identity key only; the database key stays with
    // EstateOpenPosture.disposeKey(databaseURL:). It reads nothing, so it never mints a key.
    // A missing item is success. A store error is rethrown unchanged (LocusKit
    // EstateError.keychainError(status:)) after an OSLog error line; it is never only logged.
    // Rust twin: EstateCoordinator::dispose_estate_identity_key(estate_id, identity_folder),
    // an associated function. It deletes <identity_folder>/<estate UUID>.key and crash-left
    // temps through LocusKit's delete. It never loads or mints, a missing key is success, and
    // a store error is returned unchanged.
    // First production caller: mootx01 db delete (R-219 item 7).
    public static func disposeEstateIdentityKey(
        forEstateID estateID: UUID,
        store: any EstateIdentityKeyStore = KeychainEstateIdentityKeyStore()
    ) throws

    // Unified nine-verb surface (Verbs/GeniusLocusKit+<verb>.swift) — SPEC B-2/B-3:
    // Required caller clock (S-282): filedAt is frame.captureDate if set,
    // otherwise now; an explicit eventTime is preserved.
    public func capture(_ handle: EstateHandle, _ frame: CaptureFrame, now: Date) async throws -> Drawer
    // captureBatch: delegates to Estate.captureBatch — every drawer in ONE
    // transaction, in input order (DrawerStore.insertCaptureBatch: a gated
    // capture, or successor, supersedes tunnel and predecessor flip per
    // superseding drawer), all-or-nothing; LOCUSKIT_SPEC B-1a. One transaction
    // for the batch, so no per-item capture() opens a nested transaction on a
    // SQLite backend. A LocusKit refusal or a PersistenceKit StorageError from
    // the batch write is remapped as for capture, with verb "captureBatch"
    // (SPEC B-2, S-38), in both ports: a discipline violation throws
    // VerbError.disciplineViolation; a storage failure throws
    // VerbError.underlyingStorageFailure with its StorageErrorClass, and its
    // reason is PersistenceKit's StorageError text, the same bytes in both
    // ports (Rust VerbError::UnderlyingStorageFailure { verb, class, reason },
    // never UnderlyingEstateFailure). A transaction conflict has class
    // transactionConflict and reason "transaction conflict: <detail>". Callers
    // branch on the class, never on reason. A stale handle throws estateNotOpen
    // and a quiesced or draining estate estateQuiesced, before any write.
    // Divergence: the wing-lexicon fold after the commit is outside the remap;
    // Swift passes the fold's error through and Rust returns
    // VerbError::UnderlyingEstateFailure with "signal read failed: <inner>", so
    // the fold's class is not typed in Rust. In both, a fold failure leaves the
    // batch's drawers stored.
    // A refused batch writes no drawer, flip, tunnel or audit event;
    // wing and room nodes created on demand before the transaction stay, and
    // node creation is idempotent, so a caller may re-run the frames one at a
    // time. BM25/vector lanes remain dark until callers invoke moot_reindex /
    // moot_dream.
    @discardableResult
    // Required batch clock (S-282): each row is filed at its frame.captureDate
    // if set, otherwise at now; each explicit eventTime is preserved.
    public func captureBatch(_ handle: EstateHandle, _ frames: [CaptureFrame], now: Date) async throws -> [Drawer]
    // Rust (coordinator/capture_batch.rs:54): now is epoch milliseconds, narrowed
    // with substrate_types::epoch_millis::epoch_millis_from_secs (round to
    // nearest), as for the duty census cursor. An empty frames is a no-op.
    //   pub fn capture_batch(&mut self, handle: &EstateHandle, frames: Vec<CaptureFrame>,
    //                        now: i64) -> Result<Vec<Drawer>, VerbDispatchError>
    // Dual-Path Intake — mode-aware capture (EncodeIntake.swift). Stores the
    // Drawer row (same as the verb above) then indexes that canonical object in
    // Corpus per `mode`: .regular enqueues a revision/digest source change onto
    // the Corpus's own queue (CorpusContentEngine.enqueueChange(_:cursor:writeInstant:),
    // which mounts the queue on demand; bulk paths use enqueueChangeBatch); .impatient resolves
    // the Drawer through CorpusContentSource and indexes inline before
    // returning. The write mode is a verb execution option, NOT a CaptureFrame
    // field. `now` is the required capture and enqueue instant (S-282, S-187):
    // the row is filed at frame.captureDate if set, otherwise now, and the queued
    // job uses now rather than the row's filed date (S-202). A no-op encode when
    // no Corpus is registered (.locusOnly).
    //
    // LAYERING: the encode queue + drain + worker pool live in CorpusKit (a
    // Corpus self-drains — see CORPUSKIT_INTERFACE). GeniusLocusKit is the
    // orchestrator: at provision it mounts the Corpus ingest queue and sets the
    // Corpus `onEncoded` callback to roll up the touched LocusKit rooms; it
    // never owns the queue or performs the encode. The CorpusKit-internal payload
    // contains Drawer identity/revision/cursor only, never verbatim content.
    @discardableResult
    public func capture(_ handle: EstateHandle, _ frame: CaptureFrame, mode: WriteMode, now: Date) async throws -> Drawer
    // Dual-Path Intake — await-empty barrier (EncodeIntake.swift):
    //   awaitEncodeDrain  — block until the estate's Corpus ingest queue has
    //                       fully drained (every enqueued drawer ingested +
    //                       replied). Thin delegator to the estate's
    //                       CorpusContentEngine.awaitIngestDrain(timeout:).
    //                       Returns promptly when empty; no-op when no Corpus is
    //                       registered. The authoritative "encoding finished"
    //                       barrier for bulk callers. `timeout` is the no-progress
    //                       window, not a total deadline: the content engine re-arms
    //                       the wait on observed drain progress. A stalled drain
    //                       throws CorpusKitError.drainTimeout(pending:inFlight:)
    //                       unchanged (Rust: CorpusKitError::DrainTimeout
    //                       { pending, in_flight } inside the VerbDispatchError
    //                       that await_encode_drain returns; the queue does not
    //                       wedge under burst).
    //   (mountEncodeQueue was removed: the queue is mounted on the Corpus at
    //    provision via Corpus.mountIngestQueue, not on GLK. The Corpus runs a
    //    foreground ~15 ms poll drain worker on both ports.)
    public func awaitEncodeDrain(for handle: EstateHandle, timeout: Duration = .seconds(30)) async throws
    // Returns at most frame.limit rows, 50 when the frame sets no limit (Rust EstateCoordinator::recall, the same default).
    public func recall(_ handle: EstateHandle, _ frame: RecallFrame, now: Date) async throws -> [Drawer]
    // Clockless: reads Date() once and delegates. Serves CognitionKit RecipeEstateReads until it takes now.
    public func recall(_ handle: EstateHandle, _ frame: RecallFrame) async throws -> [Drawer]
    // now: the caller's instant (SPEC I-8), required. It stamps LocusKit's write and audit row and the derived-source fold.
    public func mutate(_ handle: EstateHandle, _ frame: MutateFrame, now: Date) async throws
    public func withdraw(_ handle: EstateHandle, _ frame: WithdrawFrame, now: Date = Date()) async throws
    public func expunge(_ handle: EstateHandle, _ frame: ExpungeFrame, now: Date = Date()) async throws -> ExpungeVerbOutcome
        // Throws: .expungeNotConfirmed | .crossKitVectorDeleteFailed (fail-closed, three-step).
        // §B-2a audit-seal ordering: success audit seals ONLY after Step 2
        // (cross-kit vector delete) succeeds. On Step-2 failure an
        // "expungeOrphan" substrate event is sealed and the throw fires —
        // the audit records the actual outcome, never a false success. If the orphan-seal
        // also fails, the seal error is logged at .fault level (Swift) or
        // folded into the CrossKitVectorDeleteFailed.reason string (Rust).
        //
        // The caller's unlock (4.85.0; LOCUSKIT_SPEC B-8c): frame.sensitivityCeiling
        // (default .elevated) goes to the storage tombstone, which reads each
        // record's tier, read up, inside its transaction. A record above it is
        // skipped and counted (skippedAboveUnlock), never an error; a skipped
        // target returns tombstonedCount 0, skippedAboveUnlock 1 and touches
        // nothing else. GLK does no level check of its own.
        // frame.exportableOnly (4.86.0, default false; the ARIA door passes its
        // context's) goes down with it: a record that is not public is skipped
        // and counted (skippedNotExportable) the same way.
        // Partial outcome (SPEC B-8b): the storage expunge refuses
        // some lineage siblings within the unlock (ever accepted (S-3), an id
        // that is not a UUID, or refused by the gate on a corrupt row) and
        // preserves them byte-identical.
        // Step 2 deletes vectors ONLY for members that were actually
        // scrubbed (LocusKit ExpungeOutcome.scrubbedIDs / scrubbed_ids, read in
        // the expunge's own transaction; 4.78.1) — a refused sibling
        // keeps its content AND its vector. The returned outcome names the
        // refused members; NOT @discardableResult: an expunge that refused
        // a sibling is not a success, and a caller that summarises it as
        // one is the defect. defragVagueItem / defrag_vague_item consume
        // this and raise .underlyingEstateFailure on a refusal or a skip.
        // Rust: EstateCoordinator::expunge(handle, row_id, reason, confirmation, now,
        //       sensitivity_ceiling, exportable_only) -> Result<ExpungeVerbOutcome, VerbDispatchError>.

    // ExpungeVerbOutcome: partial-expunge outcome carrier (SPEC B-8b).
    public struct ExpungeVerbOutcome: Sendable, Equatable {       // Rust: genius_locus_kit::ExpungeVerbOutcome
        public let refusedSiblingIDs: [String]                    // Rust: refused_sibling_ids: Vec<String>, walk order
        public let skippedAboveUnlock: Int                        // 4.85.0. Rust: skipped_above_unlock: usize; never named
        public let skippedNotExportable: Int                      // 4.86.0. Rust: skipped_not_exportable: usize; not public
                                                                  // under exportableOnly; never named
        public let tombstonedCount: Int                           // 4.85.0. Rust: tombstoned_count: usize; 0 when the
                                                                  // target was skipped
        public init(refusedSiblingIDs: [String], skippedAboveUnlock: Int,
                    skippedNotExportable: Int, tombstonedCount: Int)
    }

    // Expunge integrity sweep (Verbs/GeniusLocusKit+runExpungeIntegritySweep.swift) — SPEC B-2b:
    // Maintenance function (NOT a verb). Call AFTER all Corpus / VectorStore
    // instances have been registered for the estate. Detects tombstoned rows
    // with no "tombstone" or "expungeOrphan" audit (crash-window state),
    // re-attempts the cross-kit delete, and seals a synthetic "expungeOrphan"
    // audit for each. Returns partial-success result — per-row errors do not
    // abort the sweep.
    public func runExpungeIntegritySweep(_ handle: EstateHandle, now: Date) async throws
        -> ExpungeIntegritySweepResult
        // Throws: .underlyingEstateFailure when the orphan-set query fails.

    // ExpungeIntegritySweepResult: aggregate outcome of one sweep call.
    public struct ExpungeIntegritySweepResult: Sendable, Equatable {
        public var remediatedCount: Int     // re-delete + seal both succeeded
        public var orphanedCount: Int       // re-delete failed; seal succeeded
        public var perRowErrors: [String]   // rows where seal also failed
    }

    // now: the caller's instant (SPEC I-8), required. It stamps LocusKit's write and audit row and the derived-source fold.
    public func reanchor(_ handle: EstateHandle, _ frame: ReanchorFrame, now: Date) async throws    // .emptyReanchor
    // The tunnel is filed at the caller's required now (S-282).
    public func captureTunnel(_ handle: EstateHandle, _ frame: TunnelCaptureFrame, now: Date) async throws -> Tunnel
    public func settleTunnel(_ handle: EstateHandle, tunnelID: String, accept: Bool,
                             changedBy: String, reason: String? = nil, now: Date = Date()) async throws
    public func captureDatasetHandle(_ handle: EstateHandle, datasetId: UUID,
        columns: [DatasetColumnSummary], rowCount: Int, sourceDescription: String,
        wing: String? = nil, room: String, addedBy: String,
        sensitivity: AdjectiveSensitivity = .normal, udcCode: String, now: Date = Date()) async throws -> Drawer
    public func stampFDCRecalculationFloor(_ handle: EstateHandle, value: String) async throws
    public func reanchorAnchor(_ handle: EstateHandle, rowID: RowID, toLattice: LatticeAnchor,
        changedBy: String, reason: String = "anchor Q-ID resolved via enrichment-proposal acceptance",
        now: Date) async throws
    // Enrichment-proposal resolution (Brain/GeniusLocusKit+resolveEnrichmentProposal.swift; public
    // extension GeniusLocusKit; 8.3.0). Test callers only (R-227, a written
    // exception to R-151 item 5). Writes the Q-ID into the drawer's anchor, then
    // sets the enrichment status to qidCompleted: two writes, not one transaction.
    // Refused: estateNotOpen for a stale handle; underlyingEstateFailure(reason:)
    // for an absent drawer, before either write.
    public func resolveEnrichmentProposal(in handle: EstateHandle, rowID: RowID,
        wikidataQID: String, changedBy: String, now: Date) async throws
    // now: the caller's instant (SPEC I-8). It stamps LocusKit's write and audit row and the derived-source fold. The Date() default is staged and goes when outside callers adopt.
    public func learn(_ handle: EstateHandle, _ frame: LearnFrame, now: Date = Date()) async throws -> LocusKit.LearnedReference
    // `now` is the caller's instant and stamps the proposal's filedAt
    // (SPEC I-8); required. Rust twin: propose(handle, frame, now: i64).
    public func propose(_ handle: EstateHandle, _ frame: ProposeFrame, now: Date) async throws
    // System-state proposal (coordinator call, not a lexicon verb; SPEC § 9,
    // System-state proposals). Files a proposal whose target is a
    // system-state key, not a drawer, through LocusKit's DrawerStore proposal
    // writer: no drawer is looked up. Stored: id = frame.id, targetRowID =
    // frame.target, justification = frame.justification, candidateState 0,
    // latticeAnchor UDC "005", adjective State.pending, operational kind =
    // mapped frame.kind / target SystemState / confirmation human / generated
    // by DreamingDaemon / confidence High, provenance 0, filedAt = now.
    // Refused, nothing written: quiesced or draining -> estateQuiesced; stale
    // handle -> estateNotOpen; empty frame.id or frame.target ->
    // VerbError.underlyingEstateFailure(verb: "proposeSystemState", …); a
    // duplicate id -> VerbError.underlyingStorageFailure(verb:
    // "proposeSystemState", class: .duplicateKey, …).
    // Rust peer on EstateCoordinator:
    //   propose_system_state(&self, handle: &EstateHandle,
    //       frame: SystemStateProposeFrame, now: i64)   // epoch ms
    //       -> Result<locus_kit::proposal::Proposal, VerbDispatchError>
    //   EstateQuiesced / EstateNotOpen /
    //   Verb(VerbError::UnderlyingEstateFailure) for an empty id or target,
    //   Verb(VerbError::UnderlyingStorageFailure { class: DuplicateKey, .. })
    //   for a duplicate id.
    //   Status: the duplicate-id class is in GeniusLocusKit's zone, not yet on
    //   develop; until it lands a duplicate id is underlyingEstateFailure.
    @discardableResult
    public func proposeSystemState(_ handle: EstateHandle, _ frame: SystemStateProposeFrame,
                                   now: Date) async throws -> LocusKit.Proposal
    // `now` is the caller's instant and stamps the association's `filedAt`
    // (SPEC I-8); required. Rust peer on EstateCoordinator:
    //   associate(&self, handle: &EstateHandle, frame: AssociateFrame,
    //       now: i64) -> Result<Association, VerbDispatchError>
    public func associate(_ handle: EstateHandle, _ frame: AssociateFrame, now: Date) async throws

    // Association-graph read (Verbs/GeniusLocusKit+recallAssociations.swift) — the edges the structural
    // reasoning-lens recipes read; parallels `recall`, read-only. The default
    // keeps the Normal-tier sensitivity ceiling; includingRestricted is the
    // one sanctioned widening (the vault export's private-scope opt-in) and
    // secret-tier edges are excluded unconditionally either way:
    public func recallTunnels(_ handle: EstateHandle, wing: String,
                              includingRestricted: Bool = false) async throws -> [Tunnel]

    // KGFact verb surface (Verbs/GeniusLocusKit+captureKGFact.swift, +retireKGFact.swift, +acceptDeclineKGFact.swift):
    // captureKGFact files a triple into the estate; sourceDrawerID = "" is the
    // unanchored-fact sentinel for agent-asserted triples. A NON-EMPTY
    // sourceDrawerID must name a drawer in this estate: the fact inherits that
    // drawer's adjective and provenance bitmaps, and an id naming no drawer
    // throws GeniusLocusKitError.sourceDrawerNotFound rather than filing at the
    // Normal default. addedBy / foreignSourceKey / foreignRecordID carry the
    // filing host and any foreign-palace origin. A handle not in the registry
    // throws `estateNotOpen` before anything is filed. A PersistenceKit storage
    // failure in the source-drawer read, the KG store open, the fact insert or
    // the facts-published counter is VerbError.underlyingStorageFailure(verb:
    // "captureKGFact", …) in Swift. In Rust the source-drawer read and the insert
    // keep it; the facts-published counter read and write are
    // underlyingEstateFailure (`fact change counter: …`). Swift: a close, or a
    // close and reopen, during the call throws it too. Before the insert,
    // nothing is filed; during the insert, the row stays, owing its vectors. retireKGFact
    // transitions the row to State.withdrawn so it exits the active-recall filter.
    // recallKGFacts returns active facts only (state cluster < 7). It holds a
    //   foreground gate ticket for the whole call, for client calls; duty drains
    //   yield to it. recallKGFactsBackground is the same read without the gate,
    //   for background callers (governor tick, signals, dreaming, duty workers).
    // recallKGFactTimeline returns ALL facts — active and retired — for the
    //   full lifecycle history; optional entity filter narrows by subject/object
    //   substring (case-insensitive). Peer of Rust recall_kg_fact_timeline.
    func captureKGFact(_ handle: EstateHandle, id: String = UUID().uuidString,
                       subject: String, predicate: String, object: String,
                       sourceDrawerID: String = "", addedBy: String = "",
                       foreignSourceKey: String = "", foreignRecordID: String = "",
                       extraction: KGFactExtractionMetadata = .empty,
                       now: Date) async throws -> KGFact
    // Rust peer (no default arguments): add_kg_fact is the empty-origin entry
    // point, add_kg_fact_with_origin adds KGFactOrigin, and
    // add_kg_fact_with_id_and_origin additionally names the row. One
    // implementation reached through three spellings. Default id (K-278):
    // Swift mints `UUID().uuidString` (uppercase hyphenated); Rust
    // add_kg_fact_with_origin mints `Uuid::new_v4().to_string()` (lowercase
    // hyphenated). Reads match both spellings (LOCUSKIT_SPEC § ID binding,
    // B-11b), so the two defaults are interchangeable on read.
    func retireKGFact(_ handle: EstateHandle, rowID: String, changedBy: String, reason: String? = nil, now: Date) async throws
    func recallKGFacts(_ handle: EstateHandle) async throws -> [KGFact]
    func recallKGFactsBackground(_ handle: EstateHandle) async throws -> [KGFact]
    func recallKGFactTimeline(_ handle: EstateHandle, entity: String?) async throws -> [KGFact]

    // Read fan-out (GeniusLocusKit+estatesOverlapping.swift, GeniusLocusKit+fanOutRecall.swift) — SPEC B-4:
    public func estatesOverlapping(_ region: LatticeRegion) throws -> [EstateHandle]
    public func fanOutRecall(_ frame: RecallFrame, region: LatticeRegion) async throws -> [EstateRecallContribution]

    // Grant-gated federated read (CrossEstateFederation.swift) — SPEC B-7:
    public func federatedRecall(_ frame: RecallFrame, from source: EstateHandle,
                                requestedBy requester: EstateHandle, now: Date) async throws -> FederatedRecallResult

    // Grants (Verbs/GeniusLocusKit+issueGrant.swift, +revokeGrant.swift) — SPEC B-8:
    public func issueGrant(_ handle: EstateHandle, _ options: GrantOptions, now: Date) async throws -> IssueGrantResult
    // issueGrant / revokeGrant, Swift: a close, or a close and reopen, during the audit-stamp draw throws
    // `estateNotOpen` and appends no audit entry (the grant write itself is already done by then).
    // Writes before it reads (SPEC § Grant revocation order): counts the id
    // (absent -> grantNotFound, nothing written), drops the scope key, writes
    // revoked_at where it is NULL (already revoked: no second audit entry), then
    // reads the grant for the audit entry, best-effort; an unreadable grant is
    // audited with custody token "unreadable".
    public func revokeGrant(_ handle: EstateHandle, grantID: UUID, now: Date) async throws

    // Sensitivity-unlock audit seam (Verbs/GeniusLocusKit+recordSensitivity*.swift;
    // recordSensitivityReadUnderGrant in GeniusLocusKit+recordSensitivityReadUnderGrant.swift):
    // Used by AriaMcpKit's read-path callers; its future EstateUnlockAuditSink
    // will wire lifecycle and suppression events in the follow-up (SPEC B-8a).
    // All five are async throws and awaited (not fire-and-forget); a failed
    // durable append surfaces to the caller. AriaMcpKit's read callers treat any
    // thrown error as a failed audit and withhold the drawer.
    // Throws: GeniusLocusKitError.estateNotOpen for a stale handle;
    // GeniusLocusKitError.underlyingEstateFailure(reason:) with exact reason
    // "no durable storage for the sensitivity audit row" for an open handle
    // without retained storage. No row is appended on that failure.
    // GeniusLocusKitError.counterExhausted when the estate's audit-stamp
    // generator is exhausted (nothing appended).
    // Swift: a close, or a close and reopen, during the audit-stamp draw throws
    // estateNotOpen and appends nothing.
    // GeniusLocusKitError.malformedDrawerID(drawerID:) from
    // recordSensitivityReadUnderGrant (nothing appended).
    public func recordSensitivityGrantIssued(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        grantID: UUID,
        expiresAt: Date,
        now: Date
    ) async throws
    public func recordSensitivityGrantDenied(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        now: Date
    ) async throws
    // Existing sensitivityGrantDenied verb; fresh row UUID, tier token,
    // before null, after integer window-end epoch-ms (guarded EpochMillis.from).
    // Ordinary recordSensitivityGrantDenied retains null after.
    public func recordSensitivityGrantDenialsSuppressed(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        windowEndsAt: Date,
        now: Date
    ) async throws
    public func recordSensitivityGrantRevoked(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        grantID: UUID,
        now: Date
    ) async throws
    // drawerID: the drawer's UUID string (not a grant id). After the handle
    // check, a drawerID not in hyphenated 8-4-4-4-12 form (either case) throws
    // malformedDrawerID(drawerID:) and appends nothing. A valid drawer UUID
    // uses the same fail-closed durable append as above.
    public func recordSensitivityReadUnderGrant(
        _ handle: EstateHandle,
        tier: AdjectiveSensitivity,
        drawerID: String,
        now: Date
    ) async throws

    // Unified audit log (GeniusLocusKit+auditLog.swift, Verbs/GeniusLocusKit+verifyAuditChain.swift) — SPEC B-9/B-10:
    // auditLog pages _storagekit_audit with an HLC cursor (10,000 rows a page) on
    // every call and returns a value snapshot; nothing is accumulated in memory.
    public func auditLog(for handle: EstateHandle) async throws -> UnifiedAuditLog
    public func feedAuditLog(for handle: EstateHandle) async throws
    public func verifyAuditChain(_ handle: EstateHandle) async throws -> AuditChainReport

    // COW branching (Verbs/GeniusLocusKit+glkDeriveBranch.swift, +glkPromoteBranch.swift, +glkMergeDrawers.swift) — SPEC B-11:
    // Both derive forms require the caller's snapshot filing instant (S-282).
    // Snapshot copies are filed at now and keep their source eventTime.
    public func glkDeriveBranch(name: String, from handle: EstateHandle, now: Date) async throws -> any BranchHandle
    public func glkDeriveBranch(name: String, fromBranch parentBranch: any BranchHandle, now: Date) async throws -> any BranchHandle
    public func glkPromoteBranch(_ branch: any BranchHandle, replacing handle: EstateHandle, now: Date) async throws
    @discardableResult
    public func glkMergeDrawers(_ drawerIDs: [RowID], from branch: any BranchHandle, into handle: EstateHandle, now: Date) async throws -> MergeReport
    public func branchHandle(for branchID: BranchID) -> (any BranchHandle)?    // read accessor: resolve a tracked branch by id (stateless aria-mcp recipe callers)

    // Recall substrate registration (GeniusLocusKit.swift) — SPEC B-recall:
    // Wire the BM25/vector/matrix substrate lanes for a given estate. Call after
    // open(_:owner:) and before the first recall(_:GLKRecallRequest) that uses
    // corpusOnly, hybrid, or unionBest mode. The CorpusContentEngine must have been constructed
    // with this estate's LocusDrawerCorpusContentSource, attached mode and the
    // .wholeContent policy. registerCorpus refuses an engine that is not attached and
    // .wholeContent with corpusModeViolation(mode:indexUnit:), before any registry
    // write; a corpus already registered for the handle stays registered. Attached plus
    // passages is refused by CorpusContentConfiguration's initializer with
    // attachedModeViolation (CorpusKit's standalone-passages build only; the GLK build
    // has no passage policy, and registerCorpus's check refuses a passage engine too).
    // Re-registering replaces the existing entry for the handle.
    // Rust: EstateCoordinator::register_corpus(handle, Arc<CorpusContentEngine>) -> Result<(), GeniusLocusKitError>.
    public func registerCorpus(_ corpus: CorpusContentEngine, for handle: EstateHandle) async throws
    public func registerVectorStore(_ store: VectorStore, for handle: EstateHandle)
    // Span column seams (SpanRerankStage.swift, 2.21.0 — Encoder Rerank Program, contract
    // sheet §7/§8; 4.25.0 the column): the query-side encoder for the active
    // encoder_models row, the span-row reader (the estate's SynapseKit store), and
    // the registration's head size (encoder_head; default
    // SpanRerankStage.defaultEncoderHead = 30, informational: the column scores every
    // buffer row). Register after registerCorpus; absent ⇒ the `span` column stays
    // unscored. Dropped on close. Rust: EstateCoordinator::register_span_rerank(handle,
    // Arc<dyn SpanRerankEncoding>, Arc<dyn SpanVectorReading>, head).
    public func registerSpanRerank(_ encoder: any SpanRerankEncoding, spanVectors: any SpanVectorReading, head: Int = SpanRerankStage.defaultEncoderHead, for handle: EstateHandle)
    public func registerMatrixTier(_ tier: MatrixTier, for handle: EstateHandle)
    public func registerGraphCache(_ cache: some GraphCache, for handle: EstateHandle)   // recall cold-path seam
    public func registerPreferenceStore(_ store: some PreferenceStore, for handle: EstateHandle) // recall cold-path seam

    // Sync engine registration (GeniusLocusKit+registerSyncEngine.swift) — supplies the canonical
    // sync-state token read by moot_estate_status. Call after open(_:owner:).
    // Replaces any previously registered engine for the handle.
    // GLK imports only the base ConvergenceKit protocol module and does not drive
    // the engine's enable/disable/push/pull lifecycle; it reads engine.state lazily
    // on each syncStateToken call.
    // Callers that want local-only behaviour need NOT call registerSyncEngine;
    // syncStateToken returns "local-only" when no engine is registered.
    // Throws: GeniusLocusKitError.estateNotOpen for a stale handle.
    public func registerSyncEngine(
        _ engine: some SyncEngine,
        backendName: String,      // "none" | "cloudkit" | "federation"
        for handle: EstateHandle
    ) throws
    // Return the canonical sync-status token for moot_estate_status.
    // Reads the registered engine's state asynchronously and formats it.
    // Vocabulary (parity with Rust format_sync_state_token; the token "connected"
    // is NEVER returned):
    //   "local-only"                              — no engine registered
    //   "none (idle)"                             — NoSyncEngine, disabled
    //   "none (enabled, zone: <zone>)"            — NoSyncEngine, enabled
    //   "cloudkit (idle)"                         — CloudKit, disabled
    //   "cloudkit (enabled, zone: <zone>)"        — CloudKit, enabled
    //   "cloudkit (syncing, direction: <d>)"      — CloudKit, mid-sync
    //   "cloudkit (error: <e>)"                   — CloudKit, error
    //   "federation (idle)"                       — Federation, disabled
    //   "federation (in-process, zone: <zone>)"   — Federation enabled (v1.0 in-process)
    //   "federation (syncing, direction: <d>)"    — Federation, mid-sync
    //   "federation (error: <e>)"                 — Federation, error
    // Throws: GeniusLocusKitError.estateNotOpen for a stale handle.
    public func syncStateToken(for handle: EstateHandle) async throws -> String

    // Standing-signals API (Brain/GeniusLocusKit+<name>.swift / Brain/Signals/GeniusLocusKit+registerDefaultStandingSignals.swift) — SPEC B-5/B-6:
    public func registerStandingSignal(_ spec: SignalSpec, in handle: EstateHandle, now: Date) async throws -> SignalID
    @discardableResult
    // The six always-on signals register unconditionally (their closures default to
    // no-ops, except dreamingCycle: nil registers DreamingSignal.defaultSpec(), which
    // emits one dreaming-daemon.not-wired diagnostic per fire). Each preference-gated
    // closure below registers its signal ONLY when non-nil; the host passes it only
    // while the named estate preference is on (absent = on).
    public func registerDefaultStandingSignals(
        in handle: EstateHandle,
        vectorStore: VectorStore,
        // The cycle returns a proposal count, not frames; nil registers the diagnostic-only default.
        dreamingCycle: (@Sendable (Date) async throws -> Int)? = nil,
        huntCycle: @escaping @Sendable (Date) async throws -> (proposed: Int, borderline: Int) = { _ in (0, 0) },
        anomalyCycle: @escaping @Sendable (Date) async throws -> Int = { _ in 0 },
        spanEncodeCycle: @escaping @Sendable (Date) async throws -> Int = { _ in 0 },
        factExtractionCycle: @escaping @Sendable (Date) async throws -> Int = { _ in 0 },
        consolidationCycle: (@Sendable (Date) async throws -> ConsolidationSweepReport)? = nil,          // `consolidation`
        contradictionSweepCycle: (@Sendable (Date) async throws -> ConflictTunnelProposalReport)? = nil, // `contradiction_sweep`
        maintenanceCycle: (@Sendable (Date) async throws -> Int)? = nil,   // `maintenance` — tombstone grace ([.tombstone])
        decayCycle: (@Sendable (Date) async throws -> Int)? = nil,         // `maintenance` — quiet-row decay ([.decay])
        byReferenceCycle: (@Sendable (Date) async throws -> Int)? = nil,   // `maintenance` — by-reference drift ([.byReference])
        foldCycle: (@Sendable (Date) async throws -> Void)? = nil,         // `adaptive_recall` — runTemporalCausalityFold
        trainingCycle: (@Sendable (Date) async throws -> String)? = nil,   // `adaptive_recall` — runTrainingTick
        tournamentCycle: (@Sendable (Date) async throws -> TournamentReport)? = nil, // `adaptive_recall` — endOfDayTournament
        modelID: String = "minilm-v6",
        now: Date
    ) async throws -> [String: SignalID]
    public static var defaultStandingSignalNames: [String]           // the six always-on names, registration order
    public static var preferenceGatedStandingSignalNames: [String]   // the eight preference-gated names
    public func signalStatus(in handle: EstateHandle) async throws -> [SignalReport]
    public func signalTick(in handle: EstateHandle, now: Date) async throws                                     // throws GeniusLocusKitError.counterExhausted when an HLC refuses a stamp, and the estate failure when the audit-log fold, which runs before the owed-duty queue step reads the census, cannot read the log
    public func signalRequestFire(_ signalID: SignalID, in handle: EstateHandle, now: Date) async throws         // throws GeniusLocusKitError.counterExhausted when the scheduler's HLC refuses a stamp

    // Adaptive-recall cycles (Brain/AdaptiveRecallCycles.swift, Brain/GeniusLocusKit+endOfDayTournament.swift):
    // the closures the host wraps for registerDefaultStandingSignals under `adaptive_recall`.
    public func runTemporalCausalityFold(_ handle: EstateHandle, now: Date) async throws                 // rebuilds the derived accelerators (T population)
    public func runTrainingTick(_ handle: EstateHandle, now: Date) async throws -> String                // one TrainingDaemon.runOnce over the audit log, matrix tier and calibration registry
    public func endOfDayTournament(_ handle: EstateHandle, now: Date) async throws -> TournamentReport   // folds the day's recall traces into recall_ratings
    public struct TournamentReport: Sendable, Equatable { public let contests: Int; public let ratedDrawers: Int }

    // The paraphrase door (Verbs/GeniusLocusKit+similarRecall.swift): nearest drawers by whole-record LSA
    // vector from the corpus engine's default float slot, lane order preserved, hydrated
    // through `filter`; score.final = raw cosine in [−1, 1], score.dense = (cos + 1) / 2.
    // Superseded (16), tombstoned (33) and undeclared state raws never surface; declared
    // rejected (32) surfaces when `filter` admits it (the default frame stays Cluster A, 0-3).
    // No fusion, no rerank. Empty when no corpus engine is registered or the lane is dark.
    public func similarRecall(_ handle: EstateHandle, query: String, limit: Int, filter: LocusKit.Filter) async throws -> [RecallHit]
    @discardableResult
    public func signalSubscribe(_ signalID: SignalID, in handle: EstateHandle, callback: @escaping @Sendable (SignalEmission) -> Void) async throws -> SubscriptionID
    public func signalUnsubscribe(_ signalID: SignalID, subscription: SubscriptionID, in handle: EstateHandle) async throws
    public var openSchedulerCount: Int { get }
    // Read back a registered VectorStore. Swift: actor accessor (public).
    // Rust mirror: `EstateCoordinator::vector_store_for(&handle) -> Option<Arc<VectorStore>>`
    // is `pub` — the AriaMcpKit autonomic governor reads it to build the default
    // standing-signal specs at registration (mirrors the Swift resident's
    // `kit.registeredVectorStore(for:)` bootstrap; see ARIA_MCP_INTERFACE §2).
    public func registeredVectorStore(for handle: EstateHandle) -> VectorStore?

    // Hydration (GeniusLocusKit+openInMemory.swift, GeniusLocusKit+flush.swift):
    // Open an in-memory estate hydrated from a durable (SQLite) backend.
    // Schema gate: opens both backends with the composite GLK SchemaDeclaration
    // (version = the live sum of twelve component schema versions, identical in
    // both ports; standalone Corpus content schemas excluded) before calling
    // StorageReplicator.hydrate. Five phases, then registration:
    //   1. Schema open both sides. 2. One replication hydrate: rows and the
    //   _storagekit_audit events. 3. Estate open. 4. Audit replay inside the
    //   matrix refresh (transient log, not GLK-level). 5. Matrix tier: load the
    //   persisted active generation and fold forward (MatrixTier.fullRebuild
    //   when none exists); decayed C and T; publish unless frozen. Then Swift
    //   registers the tier for the handle.
    // flush reverses the direction: writes in-memory state to durable.
    public func open(inMemory: any Storage, owner: OwnerCredentials,
                     hydrateFrom durable: any Storage, now: Date) async throws -> EstateHandle
    public func flush(from inMemory: any Storage, into durable: any Storage) async throws -> ReplicationCursor

    // Migration (MigrationAPI.swift) — SPEC B-14. verifyMigration skips an entry whose content is blank after trimming (both ports). Mass ingestion is NOT a
    // GLK verb: retired per the data-movement contract Decision 1, superseded by
    // VaultKit's ExchangeAdapter → VaultBridge.importVault path.
    public func runParallel(source: EstateHandle, target: EstateHandle, mode: ParallelCaptureMode) async throws -> ParallelRunHandle
    public func verifyMigration(estate: EstateHandle, against corpus: ExternalCorpus, now: Date) async throws -> MigrationVerification

    // FCA and implication engine (GeniusLocusKit+mineFormalConcepts.swift, +formalConceptCoverDeltas.swift, +conceptImplications.swift) — SPEC § MX-3a:
    // Pure adapters; capability gating lives in CognitionKit recipes.
    public func mineFormalConcepts(estate: EstateHandle, miner: BoundedConceptMiner) async throws -> [FormalConcept]
    public func formalConceptCoverDeltas(estate: EstateHandle, miner: BoundedConceptMiner) async throws -> ConceptCoverDeltas
    public func conceptImplications(estate: EstateHandle, miner: BoundedConceptMiner,
                                    maxImplications: Int, maxPremiseSize: Int) async throws -> ConceptImplications

    // Association rule mining (GeniusLocusKit+mineAssociationRules.swift, +mineAprioriRules.swift) — SPEC § EstateAssociationRuleMining:
    // Hard ceiling on audit entries materialized for Apriori. The public surface
    // always passes this value; the internal variant mineAprioriRules(estate:thresholds:entryLimit:)
    // exists for tests that exercise the cap at small scale.
    // Rationale: 50,000 × ~175 bytes ≈ 10 MB allocation budget; real human-driven
    // estates are well under this (1,000 drawers × 10 mutations ≈ 10,000 entries).
    // Rust mirrors this as EstateCoordinator::MAX_APRIORI_AUDIT_ENTRIES (private const).
    public static let maxAuditEntriesForMining: Int = 50_000

    // Pairwise ARM: reads the estate's registered MatrixTier and delegates to
    // SubstrateML.mineAssociationRules(matrix:activeRowCount:thresholds:).
    // Returns [] (no error) when no MatrixTier is registered for the estate.
    // See SPEC § EstateAssociationRuleMining for documented approximations
    // (single-item support upper-bound; multi-bit/string/bytes skipped).
    // Swift-only: no Rust parity (the Rust port exposes mineAprioriRules only).
    public func mineAssociationRules(
        estate: EstateHandle,
        thresholds: MiningThresholds
    ) -> [AssociationRule]

    // Apriori: calls currentAuditLog(in:), bounds to the most-recent
    // maxAuditEntriesForMining entries (HLC-ascending tail), converts each
    // UnifiedAuditEntry.afterValue to a RowAuditEntry, builds RowAttributeView
    // rows, and delegates to AprioriMining.mine(rows:thresholds:).
    // Throws: GeniusLocusKitError.estateNotOpen when estate is unregistered;
    // any error from currentAuditLog. Returns rules sorted by lift DESC,
    // confidence DESC, evidenceCount DESC.
    public func mineAprioriRules(
        estate: EstateHandle,
        thresholds: AprioriThresholds
    ) async throws -> [AprioriRule]
}
public enum GeniusLocusKitError {
    case corpusModeViolation(mode: CorpusOperatingMode, indexUnit: CorpusIndexUnitPolicy)   // registerCorpus: engine not attached .wholeContent
}
// Rust: GeniusLocusKitError::CorpusModeViolation { mode: CorpusOperatingMode, index_unit: CorpusIndexUnitPolicy }
```
**Rust:** the surface is split across synchronous types, `EstateCoordinator`
(`open` / `close` / `handles` / `open_estate_count` /
`mount_state(&self, handle) -> Option<EstateMountState>` /
`quiesce(&mut self, handle) -> Result<(), GeniusLocusKitError>` (Swift
`quiesce(_:)`: `EstateNotOpen` for a handle not in the registry, idempotent on a
quiesced estate, otherwise sets `Quiesced` and emits the mount-state transition;
moot-mgr's estate admin calls it) /
`force_mount_state(&mut self, handle, state: EstateMountState)` (sets the state
with no check or telemetry; no Swift twin; only GeniusLocusKit's and NeuronKit's
integration tests call it), plus the
association-graph read `recall_tunnels(handle, wing) -> Result<Vec<Tunnel>, VerbDispatchError>`
and its `recall_tunnels_with_ceiling(handle, wing, including_restricted)` widening
(the vault export's private-scope opt-in; secret always excluded),
and the write-path methods):

`capture_tunnel(handle, frame, now) -> Result<Tunnel, VerbDispatchError>`,
`settle_tunnel(handle, tunnel_id, accept, changed_by, reason, now) -> Result<(), VerbDispatchError>`,
`capture_dataset_handle(handle, dataset_id, columns, row_count, source_description, wing, room, added_by, sensitivity_raw, udc_code, now) -> Result<Drawer, VerbDispatchError>`,
`stamp_fdc_recalculation_floor(handle, value) -> Result<(), VerbDispatchError>`, and
`reanchor_anchor_at(handle, row_id, to_lattice, changed_by, reason, now: i64) -> Result<(), VerbDispatchError>`
(`now` is epoch milliseconds; the method reads no clock),
the Rust twin of Swift `reanchorAnchor(_:rowID:toLattice:changedBy:reason:now:)`.
All five use the existing mounted/stale handle gate. The FDC stamp owns only the
literal `aria.fdc.recalced_data_version` key; the general manifest writer is
`set_meta` (§ Handle-scoped estate writes).

`resolve_enrichment_proposal(&self, handle: &EstateHandle, row_id: &str, wikidata_qid: &str, changed_by: &str, now: i64) -> Result<(), VerbDispatchError>` on `EstateCoordinator` is the Rust twin of `resolveEnrichmentProposal` (8.3.0, R-227). `now` is required and is epoch milliseconds. It writes the Q-ID into the drawer's anchor through LocusKit's `DrawerStore` `reanchor_gated`, keeping the UDC code, facets and secondary Q-IDs, then sets provenance bits 36-41 to `qidCompleted` (2) through `mutate_provenance`, keeping every other bit. A stale handle returns `VerbDispatchError::EstateNotOpen`. **BUG K-109.** A quiesced or draining estate returns `VerbDispatchError::EstateQuiesced`; the Swift method does not check mount state and writes on such an estate, an open divergence that 8.3.0 does not change. An absent drawer returns `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)` before either write. The two writes are not one transaction. Its callers are tests only: a written exception to R-151 item 5, granted by R-227 for this function alone.

`update_enrichment_status(&self, handle: &EstateHandle, row_id: &str, new_provenance: i64, changed_by: &str, now: i64) -> Result<(), VerbDispatchError>` on `EstateCoordinator` (`rust/src/brain/update_enrichment_status.rs`) is the Rust twin of `updateEnrichmentStatus(in:rowID:newProvenance:changedBy:now:)`. `now` is epoch milliseconds. It writes `new_provenance` through `mutate_provenance` with reason "maintenance: enrichment-status retry" and an audit row. A stale handle returns `VerbDispatchError::EstateNotOpen`. As in Swift, it makes no mount-state check (a quiesced or draining estate still writes) and bumps no recall generation. An absent row returns `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)`.

`insert_recall_traces_at(&self, handle: &EstateHandle, items: &[RecallTraceItem], now: i64) -> Result<(), VerbDispatchError>` on `EstateCoordinator` inserts recall-trace rows at the caller's instant `now` (epoch milliseconds), which stamps the source transaction's observer rows in LocusKit `Estate::insert_recall_traces_at`; each `recalled_at` is stored in the millisecond form (LOCUSKIT_SPEC I-7). Its use is maintenance and test seeding of the quiet clock. The staged `insert_recall_traces(&self, handle, items) -> Result<(), VerbDispatchError>` reads the clock once and delegates to it; it stays until its outside callers pass an instant (SPEC I-8). The background recall-trace writer also inserts through it.

The recall-trace writer (SPEC "Reward traces leave the reply path", ADR 0256), both ports:
- Swift `writeQueuedRecallTraces(_ handle: EstateHandle, now: Date) async throws -> RecallTraceWriteReport` on `GeniusLocusKit`; Rust `EstateCoordinator::write_queued_recall_traces(&self, handle: &EstateHandle, now_millis: i64) -> Result<RecallTraceWriteReport, VerbDispatchError>`. One writer pass under Calm scheduling's back-off; a stale handle is `estateNotOpen` / `EstateNotOpen`; a frozen handle writes nothing. It is public in both ports, because the host's registration closure calls it. Status: none of the writer is on develop yet, and in GeniusLocusKit's recall-trace change the Swift function is still internal.
- Rust `EstateCoordinator::pending_recall_trace_jobs(&self, handle: &EstateHandle) -> usize`: the jobs queued on the handle's `recall-trace` stream.
- `RecallTraceWriteReport` (Swift `public struct`, `Equatable`, `Sendable`; Rust `pub struct`, `Debug, Clone, PartialEq, Eq, Default`): `jobsWritten` / `jobs_written` (jobs whose rows are in `recall_trace` and that left the queue, written by the pass or found already written by id), `rowsWritten` / `rows_written`, `jobsHeld` / `jobs_held` (jobs that stay queued), `transactions` (one per batch of at most 8 jobs, plus one per job when a batch is retried job by job), `gaveWay` / `gave_way` (the pass stopped at a `ForegroundGate` check), `deferred` (the pass came before the back-off's next attempt and claimed nothing). Swift counts are `Int`, Rust `usize`.
- `RecallTraceWriteSignal.spec(writeCycle: @escaping @Sendable (Date) async throws -> RecallTraceWriteReport) -> SignalSpec` (Swift), `RecallTraceWriteSignal::spec<F>(write_cycle: Arc<F>) -> SignalSpec` (Rust): an interval signal named `recall-trace-write`, every 30 s, freshness 60 s, single concurrency, emitting `recall-trace-write.complete` or `recall-trace-write.error`. Not in the default set; the host registers it for each estate.
- The queued job (`RecallTraceJob` with `RecallTraceJobRow` rows, internal in both ports) carries the payload `{"rows":[...],"recalled_at_millis":N}`, rows first, each row every field `insertRecallTraces` writes.

`backfill_ssc_facts(&self, handle: &EstateHandle, now_ms: i64) -> Result<usize, VerbDispatchError>` on `EstateCoordinator` takes a required `now_ms`, the instant (epoch milliseconds) that stamps every facts write in the pass. Swift `backfillSSCFacts`, Rust `backfill_ssc_facts` and the facts-backfill duty read each page and compute its facts first; a drawer's facts are written only if it is still live and still has none when the page is written. Status: in GeniusLocusKit's duty-model-phases change.

Tunnel settlement delegates to LocusKit's atomic lifecycle-plus-canonical-ledger
write: `accept` selects Active and reject selects Withdrawn while `reviewedBy`
records the reviewer. `reason` and time remain caller inputs for compatibility
but are not persisted in the tunnel ledger.

`fileDataset(_ handle: EstateHandle, _ frame: DatasetFilingFrame, now: Date) async throws -> Drawer`
/ `file_dataset(handle, dataset_id,
schema, rows, columns, source_description, wing, room, added_by,
sensitivity_raw, udc_code, now)` is the governed dataset coordination seam.
Swift `now` is the caller's instant (SPEC I-8) and becomes LocusKit's capture
instant (`filedAt`); its `Date()` default is staged until outside callers pass an
instant. It creates the raw table, appends its rows, then captures the typed handle and
drops the new table if append or handle capture fails. Its UDC-only common
contract is intentional. Swift's lower LocusKit capture can represent a richer
anchor, while the Rust lower primitive cannot preserve facets or QIDs. The
post-filing dataset-signature computation patches the durable handle through
its existing governed mutation; a signature failure is recoverable and does not
roll back the table or handle.

```rust
// EstateCoordinator — write-path surface
pub fn add_kg_fact(
    &self, handle: &EstateHandle,
    subject: &str, predicate: &str, object: &str,
    source_drawer_id: &str, now: i64,
) -> Result<locus_kit::kg_fact::KGFact, VerbDispatchError>

pub fn withdraw_kg_fact(
    &self, handle: &EstateHandle, id: &str,
    changed_by: &str, reason: Option<&str>, now: i64,
) -> Result<(), VerbDispatchError>

// recall_kg_facts returns active facts only (state cluster < 7). It holds a
// ticket from the coordinator's foreground gate for the whole call, for client
// calls. recall_kg_facts_background is the same read without the gate, for
// background callers (governor tick, signals, dreaming, duty workers).
pub fn recall_kg_facts(
    &self, handle: &EstateHandle,
) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError>
pub fn recall_kg_facts_background(
    &self, handle: &EstateHandle,
) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError>

// recall_kg_fact_timeline returns ALL facts — active and retired — for the
// full lifecycle history; optional entity filter narrows by subject/object
// substring (case-sensitive at this layer — callers lower both sides).
// Peer of Swift recallKGFactTimeline(_:entity:).
pub fn recall_kg_fact_timeline(
    &self, handle: &EstateHandle, entity: Option<&str>,
) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError>

pub fn add_diary_entry(
    &self, handle: &EstateHandle,
    agent_name: &str, entry_text: &str, topic: &str,
    embedding_model_id: &str, now: i64,
) -> Result<locus_kit::diary_entry::DiaryEntry, VerbDispatchError>

pub fn add_whole_diary_entry(
    &self, handle: &EstateHandle, entry: &locus_kit::diary_entry::DiaryEntry,
) -> Result<(), VerbDispatchError>

pub fn diary_entries(
    &self, handle: &EstateHandle, agent_name: &str, last_n: usize,
) -> Result<Vec<locus_kit::diary_entry::DiaryEntry>, VerbDispatchError>
```

`add_kg_fact` allocates a UUID v4 id and returns the stored fact.
`add_diary_entry` sets `wing = "wing_<agent_name>"` and `room = "diary"`;
an empty `embedding_model_id` is substituted with `"no-embedding"`.
`add_whole_diary_entry` (`rust/src/coordinator/add_whole_diary_entry.rs`) is
the Rust counterpart of Swift `addDiaryEntry(in:_:now:)`. It takes `(handle, entry)`
and no instant, because the coordinator builds its stores at open. It stores the entry as given,
keeping its id and every field, and stores an empty `embedding_model_id` as
`"no-embedding"`. A stale handle returns `VerbDispatchError::EstateNotOpen`;
as in Swift, it makes no mount-state check. A duplicate id returns
`VerbDispatchError::Verb(..)`. The Rust twin takes no instant.
`withdraw_kg_fact` routes through `audit_gate::admit` (verb `Retract`),
transitions the fact's `adjective_bitmap` bits 0-5 to `State::Withdrawn`
(raw 18) preserving upper bits, and appends a sealed audit row in the same
transaction. `changed_by` must be non-empty. The parity surfaces are
`captureKGFact` / `.retireKGFact` (`Verbs/`) and `addDiaryEntry`
(`Brain/GeniusLocusKit+addDiaryEntry.swift`) / `.readDiaryEntries`
(`Brain/GeniusLocusKit+readDiaryEntries.swift`) in Swift.
Swift `readDiaryEntries(in handle: EstateHandle, agentName: String, lastN: Int = 10, now: Date = Date()) async throws -> [DiaryEntry]`
takes `now` only to seed the estate clock when the call builds the handle's diary store; Rust `diary_entries` has no clock. The verbs (methods on `EstateCoordinator`
returning `Result<…, VerbDispatchError>`), `LatticeRegion` + `EstateRecallContribution`
fan-out, `SerialLaneScheduler`, and the grant, federation, branch, and
migration surfaces are documented in SPEC § 8.

**Rust: sync engine registration:** `EstateCoordinator::register_sync_engine(&mut self, handle, engine: Box<dyn SyncEngine>, backend_name: &str) -> Result<(), GeniusLocusKitError>` and `sync_state_token(&self, handle) -> Result<String, GeniusLocusKitError>` are the direct Rust parallels. The Rust token vocabulary is identical; the single formatting function is `format_sync_state_token(state, backend_name)` in `coordinator/format_sync_state_token.rs`. The Rust method is synchronous (no `async`) because the Rust `SyncEngine` trait's `state()` method is also synchronous.

**Rust (sensitivity audit verbs):** `EstateCoordinator` exposes five parallel methods: `record_sensitivity_grant_issued(&mut self, handle, tier, grant_id: Uuid, expires_at_ms: i64, now_ms: i64)`, `record_sensitivity_grant_denied(&mut self, handle, tier, now_ms: i64)`, `record_sensitivity_grant_denials_suppressed(&mut self, handle, tier, window_ends_at_ms: i64, now_ms: i64)`, `record_sensitivity_grant_revoked(&mut self, handle, tier, grant_id: Uuid, now_ms: i64)`, `record_sensitivity_read_under_grant(&mut self, handle, tier, drawer_id: &str, now_ms: i64)`, all returning `Result<(), GeniusLocusKitError>`. Date is passed as epoch-milliseconds (`i64`) per the Rust synchronous convention rather than `Date`. All five validate the open handle; missing retained storage returns `GeniusLocusKitError::UnderlyingEstateFailure` with reason "no durable storage for the sensitivity audit row", and a missing DrawerStore with reason "no drawer store to stamp the sensitivity audit row" (any other stamp draw failure uses the same variant), with no in-memory append; an exhausted generator returns `GeniusLocusKitError::CounterExhausted` with nothing written. Each entry's stamp is drawn from the estate's DrawerStore (`draw_audit_stamp`), so entries in one millisecond stay distinct. The in-memory entry follows a successful durable write only. On an open handle, `record_sensitivity_read_under_grant` returns `GeniusLocusKitError::MalformedDrawerId { drawer_id }` for a drawer id not in hyphenated 8-4-4-4-12 form (either case), with nothing written. The suppression writer uses `SensitivityGrantDenied` with a fresh row UUID, the tier token, null before and integer window-end after; an ordinary denial keeps null after. The future AriaMcpKit `EstateUnlockAuditSink` will call the lifecycle and suppression writers in its follow-up.

**Rust: association rule mining:** `EstateCoordinator::mine_apriori_rules(&self, handle, thresholds: AprioriThresholds) -> Result<Vec<AprioriRule>, VerbDispatchError>` is the Rust parity for `mineAprioriRules`; the cap constant is `EstateCoordinator::MAX_APRIORI_AUDIT_ENTRIES = 50_000` (private). Pairwise ARM (`mineAssociationRules`) has no Rust parity: the Rust port exposes `mine_apriori_rules` only.

#### Dataset store access: `datasetStore(for:)` and `computeDatasetSignatures(...)`

Two public extension methods expose the below-belief raw-table layer (MX-TAB
feature series). The `DatasetStore` operates directly on backend tables (not on
drawers, tunnels, or KG facts) so this surface is outside the nine-verb model
(SPEC B-2 scope does not apply).

```swift
// DatasetStoreAccess.swift — MX-TAB-7 coordinator seam.
// The coordinator holds the storage registry; this is the correct seam to vend
// a DatasetStore rather than surfacing it through Estate (which owns the belief
// layer, not raw backend tables).
public extension GeniusLocusKit {
    /// Return the DatasetStore backing the given estate.
    /// - Throws:
    ///   `.estateNotOpen` when `handle` is not in the coordinator registry.
    ///   `StorageError.featureGated("datasetStore")` when the estate's Storage
    ///   backend does not implement the DatasetStore surface.
    func datasetStore(for handle: EstateHandle) throws -> any DatasetStore
}

// datasetSignatureSampleSize.swift — MX-TAB-5 layered content fingerprints.
// Public constant — callers use it to size the DatasetStore.queryRows limit call:
public let datasetSignatureSampleSize: Int = 128      // max sampled rows for tier-1

public extension GeniusLocusKit {
    /// Compute and persist layered SHA-256 signatures for a dataset handle drawer.
    ///
    /// Tier 1 (table): SHA-256 over the column schema (sorted asc by name) +
    /// up to `datasetSignatureSampleSize` (128) sampled rows. Domain tag 0x10.
    /// Tier 2 (per-column): SHA-256 over (name, declared type, value-distribution
    /// sketch — distinctCount, nullCount, min, max, top-20 most-frequent values).
    /// Domain tag 0x11.
    /// Both tiers are written into the handle's DatasetHandleContent JSON payload
    /// via `Estate.patchDatasetHandleSignatures`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   `LocusKitError.drawerNotFound` when the drawer does not exist;
    ///   `LocusKitError.invalidContent` on malformed content JSON.
    func computeDatasetSignatures(
        handle: EstateHandle,
        drawerId: String,
        columns: [DatasetColumnSummary],
        columnStats: [String: ColumnStats],
        sampledRows: [StorageRow],
        now: Date
    ) async throws -> Drawer
}
```

**Rust:** `compute_dataset_signatures(estate, drawer_id, columns, column_stats, sampled_rows, now)` is a free function in
`rust/src/dataset_signatures.rs`; `now` is epoch milliseconds and stamps the handle's container fingerprint. It takes
a `&Estate` reference directly: consistent with the Rust sync model, where the
tool layer can reach the estate without going through the coordinator. `EstateCoordinator` has two methods over it:
`compute_dataset_signatures(handle, drawer_id, columns, column_stats, sampled_rows)`, which reads the clock once at its
boundary and delegates, and `compute_dataset_signatures_at(handle, drawer_id, columns, column_stats, sampled_rows, now: i64)`,
which takes the caller's instant. The preimage
format and SHA-256 output are byte-identical between ports: the tier-1 table
preimage and tier-2 per-column preimage layouts (domain tags 0x10/0x11,
big-endian length prefixes, canonical-value-bytes type encoding) are locked by
cross-leg anchor test vectors in both test suites. Constants mirror Swift:
`DATASET_SIGNATURE_SAMPLE_SIZE = 128` and `DATASET_SIGNATURE_TOP_K = 20`.
There is no `datasetStore(for:)` equivalent on `EstateCoordinator`: the Rust
tool layer reaches `DatasetStore` through the estate directly.

#### `EstateHandle`

The value-type ticket addressing one estate (SPEC § 1, I-1). Carries a
cached manifest snapshot; not the live estate.

```swift
public struct EstateHandle: Sendable, Hashable {
    public let estateUUID: UUID
    public let zoomWindowLow: Int
    public let zoomWindowHigh: Int
    public let estateName: String
    // internal init(manifest:) — only the coordinator issues handles
}
```
**Rust:** `pub struct EstateHandle { estate_uuid, zoom_window_low,
zoom_window_high, estate_name }` with `pub fn new(...)`.

#### `WriteMode` (Dual-Path Intake)

The write-mode execution option on the mode-aware capture verb.

```swift
// EncodeIntake.swift — the write verb's execution mode.
public enum WriteMode: String, Sendable, Codable, CaseIterable {
    case regular     // enqueue onto the Corpus ingest queue; the drain encodes async
    case impatient   // encode inline before the write returns
}
```

**Rust:** the `WriteMode` intake type is present in the Rust port
(`rust/src/intake.rs`); see the additional-types concordance below.

> **Note: `EncodeJob` was removed.** The encode-queue payload formerly lived on
> GeniusLocusKit (`EncodeJob`, in `EncodeIntake.swift` / `intake.rs`). The encode
> pipeline relocated into CorpusKit: the queue, drain worker pool, retry, and the
> payload are now CorpusKit-internal (`IngestJob`, not part of any public
> surface). GeniusLocusKit's intake is pure orchestration:
> `capture(_:_:mode:now:)`, `awaitEncodeDrain`, and `reindexMissing` delegate to the
> estate's CorpusKit queue: `CorpusContentEngine.enqueueChange(_:cursor:writeInstant:)`
> / `enqueueChangeBatch` (the queue is mounted by `mountIngestQueue`, on demand
> or at provision) and `awaitIngestDrain`. See
> `CORPUSKIT_INTERFACE.md`.
>
> **Drain monitoring.** `drainStatuses(_ handle:, now: Date) async throws -> [DrainStatus]`
> (Rust `EstateCoordinator::drain_statuses_at(&self, handle, now_millis: i64) -> Result<Vec<DrainStatus>, GeniusLocusKitError>`, the same report at the caller's instant (epoch ms: the fact-extraction work status and the census lanes' ages are taken at it). Swift `drainStatuses(_:now:)` takes the caller's instant; neither port has a clockless form)
> reports every long-running background drain the estate runs, for AI/operator
> monitoring (the `moot_drain_status` tool). Read-only: it OBSERVES each drain's
> frontiers (via `Corpus.ingestQueueDepth`), never claiming or draining. The
> return is a LIST so additional drains surface without a reshape. A handle not in
> the registry throws `estateNotOpen` (Rust `Err(EstateNotOpen)`). Lanes, in
> report order: `corpus_encode` (pending + in-flight counts, draining/idle, where `pending` is the queue's pending depth plus `encodeUnqueuedOwed` / `encode_unqueued_owed`, the drawers with no index state and no job, and
> the live encoded-chunk count as detail; present only when a Corpus is
> registered), `corpus_encode_blocked` (`DrainStatus.corpusEncodeBlockedName` /
> `CORPUS_ENCODE_BLOCKED_NAME`; records the encode drain gave up on, which a
> terminal `.blocked` reply removed from both queue frontiers, and that still
> lack their index: `pending` is `CorpusContentEngine.ingestBlockedOwed()`;
> rendered only while non-zero; not part of `encodeSettled`), `dreaming` (present only while the queue is mounted),
> `subject_backfill` (row debt; present only while a subject producer is
> registered; detail `pipeline: <v>, refused: <n>`, ending
> `; blocked reason: <reason>` while a subject backfill wait is recorded, see
> below), `span_encode` (row debt: drawers whose bit 27 is clear;
> present whenever the estate's embedding provider is `encoder`, loaded or
> not, so a settle loop never reads an owed estate as idle; detail
> `model: <id>` when an encoder is registered, followed by ` on <unit>` when
> it reports its placement (`neural-engine` or `gpu (fallback: <reason>)`;
> Swift Core AI encoders only), then `; encode failing: <n> (<kind>)` while the
> newest drawer batch encoded no drawer and had a failed drawer encode (`<kind>`:
> `inference failed`, `load failed`, `engine refused` or `wrong vector count`;
> SPEC § Drain lane `facts.vectors`); otherwise, from the recorded
> active `encoder_models` row: `encoder not loaded` when a row is recorded
> and its model did not load, `encoder off: no active encoder recorded` when
> the registry holds no active row, `encoder off: active encoder record
> unreadable` when the registry read fails, `encoder off: <cause>` while the
> lane is dead (§ Span encoder activation, "Dead lane"; read first, it wins
> over every other value); both ports write the same strings; the `encoder off` values mean the lane is off and nothing
> is encoded, until an active encoder is recorded or, for a dead lane, the
> estate is reopened),
> `facts.vectors` (`DrainStatus.factVectorsName` / `FACT_VECTORS_NAME`; the
> lane name is the recall signal id; row debt:
> active kg-facts whose bit 14 is clear; rendered under exactly the
> `span_encode` condition, same detail), and `fact_extraction` (`DrainStatus.factExtractionName`
> / `FACT_EXTRACTION_NAME`; ALWAYS present; pending = ready + retrying +
> blocked + rejected sources, excluding leased in-flight sources and explicitly
> inapplicable records; detail carries outcome counts; pending 0, in flight 0
> and detail `fact_extraction off` while the fact-extraction gate
> refuses or the `fact_extraction` setting reads off), then the four
> derived-signal lanes, rendered while a Corpus is registered, none gating
> the encode barrier: `retrain_basis` (the LSA basis with RI; pending 1 while
> a retrain is owed, asked of the Corpus on each call; the retrain-basis
> duty's prerequisite is a registered corpus), `wing_lexicon` (the
> PPMI wing lexicon; wings owed), `room_topics` (the NMF room topics; rooms
> owed) and `lattice_score` (drawers owed plus provider upgrades). The last
> three are the duty queue's last census answer (`dutyDebt` / `duty_debt_at`
> on this open), never counted by the status call: `pending` is that count
> and the detail is the signal name plus `, census <N>s ago` (whole
> seconds), or `pending` 0 and `, census pending` before the queue has
> counted the duty on this open. An absent provider is
> blocked, not empty success. Rejected/blocked work stays visible for operator
> attention; callers must not spin on it waiting for extraction success.
> A bare estate with no Corpus reports only the
> always-present lane. `DrainStatus` is `Sendable`/`Equatable` (Swift) /
> `Clone+Debug+PartialEq` (Rust) with an `isDraining`/`is_draining` accessor.
>
> **Subject backfill and a stale handle.** A stale or mid-close handle throws
> `estateNotOpen` before the census mark and the producer check (both ports).
>
> **Subject backfill answers.** The subject backfill sweep reads the
> producer's `SubjectProducerError` per drawer. `.refused` / `Refused`: the
> sweep marks the drawer refused for the producer's pipeline; it leaves the
> debt and is not asked again. An answer the register still rejects after
> `subjectCutToContract` / `subject_cut_to_contract` (an empty one included)
> is marked refused the same way (`markSubjectRefused` /
> `mark_subject_refused`), with reason `inadmissible: <violations>`: the
> violations joined with `, `, each `empty`, `tooLong(<n>)`, `multiline`,
> `untrimmed` or `narrativeFrame("<prefix>")`, the same bytes in both ports.
> It counts in `refused`; `skippedInadmissible` / `skipped_inadmissible`
> reads 0. `.unavailable` / `Unavailable`: the service's
> moment. The sweep stops at that drawer and does not mark it (the drawers before it in the batch keep what they got), fails (Swift rethrows that error), and does not ask the
> producer again for 300 s (Swift `now: Date`; Rust `now` in epoch
> milliseconds); during that wait a sweep returns a zero report. The next sweep
> past the wait that is not answered unavailable clears the wait and its
> `; blocked reason:` suffix. The Apple producer (Swift only) answers
> `.unavailable` only for its own deadline passing before the model's first
> answer (default 60 s, see below), the task's cancellation, or a service
> moment matched by domain plus code on the thrown error or any error
> reachable from it through `NSUnderlyingErrorKey` or
> `NSMultipleUnderlyingErrorsKey`, typed or converted into `NSError`: rate
> limit (`FoundationModels.LanguageModelError` 1,
> `FoundationModels.LanguageModelSession.GenerationError` 6), timeout
> (`FoundationModels.LanguageModelError` 8), assets unavailable
> (`FoundationModels.SystemLanguageModel.Error` 0, `…GenerationError` 1),
> concurrent requests (`FoundationModels.LanguageModelSession.Error` 0,
> `…GenerationError` 7), or no Neural Engine resources
> (`com.apple.appleneuralengine` 54). The walk visits each distinct error
> once, and a graph of more than 256 distinct errors is answered
> `.unavailable`. Every other error for a drawer, typed or not, is `.refused`
> with the error's text as its reason.
>
> **Apple subject producer** (Swift only, `canImport(FoundationModels)`,
> macOS 26 / iOS 26; no Rust twin). `public struct MiniLLMSubjectProducer:
> SubjectProducer` with `public init(deadline: Duration = .seconds(60))`. The
> deadline bounds each model call: the first answer, and the one re-ask after
> an over-length answer, so one drawer waits at most two deadlines. When the
> model has not given its first answer by the deadline, `subject(forContent:)`
> throws `SubjectProducerError.unavailable` without waiting for the model; the
> late call is cancelled and its answer dropped, and the sweep backs off as for
> any `.unavailable` above. A deadline during the re-ask falls back to the
> first answer, as any other re-ask failure does; the late re-ask is cancelled
> and its answer dropped. The timer runs on a
> private serial Dispatch queue, so it fires while the Swift cooperative pool
> is held; the producer reads no wall clock.
> `enableAppleSubjectRider(for:) throws` registers it for the estate with the
> default deadline.
>
> **Encode speed.** `setEncodeSpeed(_ speed: EncodeSpeed, for handle:) async`
> (Rust `EstateCoordinator::set_encode_speed(&self, handle, speed)`) sets the
> estate corpus drain's embedding QoS: `EncodeSpeed.foreground` (embed across
> all cores) or `.background` (cap to ~`cores / 4`). No-op when no Corpus is
> registered. `EncodeSpeed` is re-exported from GeniusLocusKit (Swift: a GLK
> enum mapping to CorpusKit's; Rust: `pub use corpus_kit::corpus::EncodeSpeed`)
> so PalaceBridge / AriaMcpKit name it without a direct CorpusKit dependency.
> The import `mode` arg maps onto this; write strategy is size-gated separately.

#### Verb frames: `CaptureFrame`, `RecallFrame`, `LearnFrame`, `MutationKind`, `WithdrawFrame`, `MutateFrame`, `ExpungeFrame`, `ReanchorFrame`, `ProposeFrame`, `AssociateFrame`

The named-slot inputs to the nine verbs (SPEC § 2, B-2). `CaptureFrame`,
`RecallFrame`, `LearnFrame`, `MutationKind`, `LatticeAnchor`, `RowID`,
`RoomID`, and `Drawer` are re-exported `typealias` of the LocusKit types so
callers need only `import GeniusLocusKit`. The remaining frames are
GLK-native (LocusKit's verb signatures for these are positional).

```swift
public typealias CaptureFrame = LocusKit.CaptureFrame
public typealias RecallFrame  = LocusKit.RecallFrame
public typealias LearnFrame   = LocusKit.LearnFrame
public typealias MutationKind = LocusKit.MutationKind
public typealias LatticeAnchor = LocusKit.LatticeAnchor
public typealias RowID = LocusKit.RowID          // String
public typealias RoomID = LocusKit.RoomID         // String
public typealias Drawer = LocusKit.Drawer

public struct WithdrawFrame: Sendable, Equatable {
    public let rowID: RowID; public let reason: String?
    public init(rowID: RowID, reason: String? = nil)
}
public struct MutateFrame: Sendable {
    public let rowID: RowID; public let kind: MutationKind; public let payload: String?
    public init(rowID: RowID, kind: MutationKind, payload: String? = nil)
}
public struct ExpungeFrame: Sendable, Equatable {
    public let rowID: RowID; public let reason: String; public let confirmation: Bool   // transient input, not a stored Bool (I-10)
    public let sensitivityCeiling: AdjectiveSensitivity   // 4.85.0: the caller's unlock (LOCUSKIT_SPEC B-8c)
    public let exportableOnly: Bool                       // 4.86.0: the caller's exportable-only posture (transient input)
    public init(rowID: RowID, reason: String, confirmation: Bool,
                sensitivityCeiling: AdjectiveSensitivity = .elevated,
                exportableOnly: Bool = false)
}
public struct ReanchorFrame: Sendable, Equatable {
    public let rowID: RowID; public let toRoom: RoomID?; public let toLattice: LatticeAnchor?
    public init(rowID: RowID, toRoom: RoomID? = nil, toLattice: LatticeAnchor? = nil)
}
public struct ProposeFrame: Sendable, Equatable {
    public let target: RowID; public let kind: ProposalKind; public let justification: String?
    public init(target: RowID, kind: ProposalKind, justification: String? = nil)
}
public struct AssociateFrame: Sendable, Equatable {
    public let a: RowID; public let b: RowID; public let weight: Double
    public init(a: RowID, b: RowID, weight: Double)
}
```
**Rust:** `pub struct CaptureFrame`, `RecallFrame`, `LearnFrame`,
`WithdrawFrame`, `MutateFrame`, `ExpungeFrame`, `ReanchorFrame`,
`ProposeFrame`, `AssociateFrame`, `pub enum MutationKind`, `LatticeAnchor`
mirror these in the `verbs` module.

`SystemStateProposeFrame` (`Verbs/SystemStateProposeFrame.swift`) is the input
to the coordinator call `proposeSystemState`, not to a lexicon verb. Its
`target` is a system-state key (for example `audit-break-<tag>`), never a
drawer id; `id` is the caller's proposal id, since GLK mints none.

```swift
public struct SystemStateProposeFrame: Sendable, Equatable {
    public let id: String; public let target: String
    public let kind: ProposalKind; public let justification: String?
    public init(id: String, target: String, kind: ProposalKind, justification: String? = nil)
}
```
**Rust:** `verbs::SystemStateProposeFrame { pub id: String, pub target: String,
pub kind: brain::scheduler::api::ProposalKind, pub justification: Option<String> }`,
`#[derive(Debug, Clone, PartialEq)]`, re-exported from `verbs` beside `ProposeFrame`.

#### `ProposalKind`

Typed taxonomy for a proposal's `kind`, replacing a stringly-typed field
(SPEC § 9). Round-trips through Codable as its `rawValue`; decode is total
(unknown strings → `.other`).

```swift
public enum ProposalKind: Sendable, Hashable, Codable {
    case byReferenceDrift, tournamentUpdate, miningPattern, disciplineViolation, mutateCandidate
    case amend, testPropose
    case other(String)
    public var rawValue: String { get }
    public init(rawValue: String)
}
```
**Rust:** `pub enum SchedulerProposalKind` (re-exported under the scheduler
prefix) with the same raw strings.

#### `VerbError`

The verb-dispatch error surface (SPEC § 6). Distinct from
`GeniusLocusKitError`, which passes through unchanged.

```swift
public enum VerbError: Error, Sendable, CustomStringConvertible {
    case underlyingEstateFailure(verb: String, reason: String)
    /// A PersistenceKit storage failure that reaches the remap; `class` is its
    /// `StorageErrorClass` (PersistenceKit). Callers branch on the class, never
    /// on `reason`, which is the storage error's own text.
    case underlyingStorageFailure(verb: String, class: StorageErrorClass, reason: String)
    case notSupportedByEstate(verb: String)
    case rejectedByLexicon(verb: String, noun: String)
    case emptyReanchor(rowID: RowID)
    case expungeNotConfirmed(rowID: RowID)
    /// Raised when the LocusKit storage expunge succeeded but the cross-kit
    /// vector delete (Corpus.remove / VectorStore.deleteAllVectors) threw.
    /// Privacy contract: never swallow — a surviving vector embedding of content
    /// the user believed was irreversibly destroyed is a privacy breach.
    case crossKitVectorDeleteFailed(rowID: RowID, reason: String)
    /// The estate refused the verb because the drawer was ever accepted
    /// (LOCUSKIT_SPEC § S-3). Raised by the remap from LocusKit's
    /// disciplineViolation whose reason is exactly
    /// DrawerStore.everAcceptedExpungeRefusal; nothing was written.
    case everAcceptedRefused(verb: String)
    /// Raised by the remap from every other LocusKit disciplineViolation
    /// (R-205). `from` and `to` carry LocusKit's raw belief states unchanged;
    /// `verb` is the dispatching verb, named as SPEC B-2 Verb strings says:
    /// the Swift method name, one string in both ports. `reason` is for display only, and no
    /// caller classifies on it.
    case disciplineViolation(verb: String, from: Int, to: Int, reason: String)
}
```
**Rust:** `pub enum VerbError` mirrors all nine cases (`verbs/lexicon.rs`);
`UnderlyingStorageFailure { verb, class: persistence_kit::StorageErrorClass, reason }` is the Rust parallel of
`underlyingStorageFailure`, and `CrossKitVectorDeleteFailed { row_id, reason }`, `EverAcceptedRefused { verb }` and `DisciplineViolation { verb: String, from: i64, to: i64, reason: String }` are the Rust parallels. Callers
branch on `everAcceptedRefused` / `EverAcceptedRefused`, never on the refusal's text (4.79.0, the typed refusal). The Rust enum carries no `#[non_exhaustive]` (R-205 item 5), so an exhaustive match must name `DisciplineViolation`.
Rust `VerbError` and `VerbDispatchError` implement `Display`. The
text equals Swift's `description` per case (for `VerbDispatchError`, the matching `GeniusLocusKitError` case),
including `RecallLaneUnavailable { lane: RecallLane }`, which prints `recall lane '<raw>' is not available in this
version`. In this kit `RecallLaneUnavailable { lane: RecallLane::Corpus }` is raised only by the corpus-only refusal
(`CorpusOnly` under `FailClosed` with no Corpus registered, whatever VectorStore is). A storage failure that
reaches the remap is `Verb(UnderlyingStorageFailure)`, and its `reason` is PersistenceKit's `StorageError` text,
the same bytes in both ports (PERSISTENCEKIT_INTERFACE, StorageError text); a read a verb reports as text (the
tombstone and BM25 reads) stays `Verb(UnderlyingEstateFailure)`. Status: the storage case is on zone
GeniusLocusKit, not yet on develop. Pinned by `rust/tests/verb_dispatch_error_display_tests.rs`.

#### `LatticeRegion` / `EstateRecallContribution`

The fan-out region and per-estate result (SPEC § 2, B-4).

```swift
public struct LatticeRegion: Sendable, Equatable {        // closed interval [low, high]
    public let low: Int; public let high: Int
    public init(low: Int, high: Int)
}
public struct EstateRecallContribution: Sendable {
    public let handle: EstateHandle; public let drawers: [Drawer]
}
```
**Rust:** `pub struct LatticeRegion`, `EstateRecallContribution` (`fan_out.rs`).
The Rust contribution carries `drawer_ids: Vec<String>`: the id projection of
the Swift `drawers: [Drawer]`. Both ports route the supplied `RecallFrame`
through each overlapping estate's live recall and return real recalled rows per
contribution; the conformance unit is the per-estate id SET (`fan_out_recall`
takes `(frame, region, now)` in Rust to thread the recall frame the Swift
`fanOutRecall(_:region:)` already takes).

#### `FederatedRecallResult` / `FederatedReadRefusalReason` / `IssueGrantResult`

The grant-gated read outcome and the refusal vocabulary (SPEC § 2, B-7),
plus the grant-issue result (B-8). The refusal reason is the payload of
`GeniusLocusKitError.crossEstateReadRefused`.

```swift
public struct FederatedRecallResult: Sendable {
    public let drawers: [Drawer]        // the SOURCE estate's rows only
    public let withheldBySensitivity: Int
    public let grant: Grant             // the authorizing grant (advisory scope)
    public let sourceHandle: EstateHandle; public let requesterHandle: EstateHandle
    public init(drawers: [Drawer], withheldBySensitivity: Int = 0, grant: Grant, sourceHandle: EstateHandle, requesterHandle: EstateHandle)
}
public enum FederatedReadRefusalReason: Sendable, Equatable {
    case noActiveGrant      // no active non-revoked grant names the requester
    case grantExpired       // matching grant exists but lifetime elapsed
    case grantRevoked       // grant was revoked (normally excluded from active())
    case budgetExhausted    // inferenceRemainingBudget <= 0.0; debit quantum = 0.01
    case custodyRefused     // mode-1: vault no longer holds key; mode-3: shares past threshold K; mode-4: decayed to floor 0
}
public struct IssueGrantResult: Sendable {
    public let grant: Grant; public let scopeKey: Data?   // non-nil for handed-over / decay-derived / time-aging custody
}
```
**Rust:** `FederatedRecallResult`, `FederatedReadRefusalReason`, and `IssueGrantResult`
are all present in the Rust port (`coordinator/federated_recall_result.rs`, `coordinator/federated_read_refusal_reason.rs` / `grants::grant`). See the
Swift/Rust Concordance: grant access-control surface section for the full
cross-port concordance.

#### Grant model: `Grant`, `GrantOptions`, `GrantScope`, `GrantLifetime`, `CustodyMode`, `ReSharePermission`, `DriftRate`, `GrantError`

The unit of sharing and its options (SPEC § 2, B-8). A `Grant` is signed,
audited, and persisted; `GrantOptions` is the issue-time input.

```swift
public struct Grant: Sendable, Codable, Equatable {
    public let id: UUID; public let granteeEstateID: UUID
    public let scope: GrantScope; public let contentLevel: Int
    public let lifetime: GrantLifetime; public let custodyMode: CustodyMode
    public let reSharePermission: ReSharePermission; public let inferenceRemainingBudget: Double
    public let issuedAt: Date; public let signature: Data
    public init(...); public var signingPayload: Data { get }
}
public struct GrantOptions: Sendable {
    public let granteeEstateID: UUID; public let scope: GrantScope
    public let custodyMode: CustodyMode; public let lifetime: GrantLifetime
    public let contentLevel: Int; public let reSharePermission: ReSharePermission
    public init(granteeEstateID: UUID, scope: GrantScope, custodyMode: CustodyMode = .mediated,
                lifetime: GrantLifetime = .permanent, contentLevel: Int = 0,
                reSharePermission: ReSharePermission = .none)
}
public enum GrantScope: Sendable, Codable, Equatable {
    case wholeEstate, wing(String), room(String), latticeSubtree(udcCode: String), singleRow(UUID)
}
public enum GrantLifetime: Sendable, Codable, Equatable {
    case permanent, until(Date), decayWindow(seconds: Int)
    // func expiry(issuedAt:) -> Date?
}
public enum CustodyMode: Sendable, Codable, Equatable {
    case mediated, handedOver                                   // production
    case decayDerived(threshold: Int, totalShares: Int, driftRatePerDay: DriftRate,
                      experimentalIPClearanceConfirmed: Bool)   // mode 3 (gated)
    case timeAging(DecayPolicy)                                 // mode 4 (software time-aging decay)
}
// Mode-4 decay policy. Effective content level decays as
//   effective = max(floor, round(contentLevel · 0.5^((now − startedAt) / halfLifeSeconds)))
// computed against the injected `now`. Persists in the decay_half_life,
// decay_started_at, decay_floor columns. The legacy "physicalDecay" token
// decodes into timeAging; a legacy row with no decay fields defaults to a
// 30-day half-life, startedAt = issuedAt, floor 0.
public struct DecayPolicy: Sendable, Codable, Equatable {
    public let halfLifeSeconds: Int; public let startedAt: Date; public let floor: Int
    public static let defaultHalfLifeSeconds: Int   // 30 days
    // func effectiveLevel(baseLevel: Int, now: Date) -> Int
}
public enum ReSharePermission: Sendable, Codable, Equatable { case none, withAudit, free }
public enum DriftRate: Sendable, Codable, Equatable { case slow, moderate, fast }
public enum GrantError: Error, Sendable, Equatable {
    case grantRevoked(id: UUID), grantExpired(id: UUID), experimentalModeNotActivated
    case grantNotFound(id: UUID), scopeKeyUnavailable(id: UUID), keyDecayed
    case invalidCustodyParameters
    case legacyWireForm(column: String)   // pre-1.17 scope_json / lifetime_json, estate below 1.17 (R-42)
    case unconvertedWireForm(id: UUID, column: String)   // the same, estate already at 1.17 or later
}
extension GrantError: LocalizedError {
    public var errorDescription: String?   // legacyWireForm: the fix-it naming `mootx01 upgrade`;
                                           // unconvertedWireForm: the re-issue fix-it naming grant `id`; nil otherwise
}
// GrantScope and GrantLifetime Codable reads and writes the type-tagged wire
// form of the grants columns (SPEC I-9d), written out, not synthesized.
```
**Rust:** `pub struct Grant`, `GrantOptions`, `pub enum GrantScope`,
`GrantLifetime`, `CustodyMode`, `ReSharePermission`, `DriftRate`,
`GrantError` mirror these in the `grants` module. Rust `GrantError` adds
`StorageFailure(String)`, the storage error's text for a grant-store or
grant-audit failure, where Swift rethrows the store's own error, and
`CounterExhausted` for a refused audit stamp, where Swift throws
`GeniusLocusKitError.counterExhausted`. Rust
`GrantScope` and `GrantLifetime` serde writes and reads the same wire form
(SPEC I-9d). A pre-1.17 form refuses at read with
`GrantStoreError::LegacyWireForm { column: String, fix_it: String }`, the
twin of Swift `GrantError.legacyWireForm`; `pub fn legacy_wire_form_fix_it(column: &str) -> String`
(re-exported at the crate root) is the fix-it text, the same in both ports.
On an estate stamped 1.17 or later the store's reads refuse it instead with
`GrantStoreError::UnconvertedWireForm { id: Uuid, column: String, fix_it: String }`,
the twin of Swift `GrantError.unconvertedWireForm(id:column:)`;
`pub fn unconverted_wire_form_fix_it(id: &Uuid, column: &str) -> String`
(re-exported at the crate root) is its fix-it text, the same in both ports
(SPEC I-9d).

#### COW branching: `BranchHandle`, `BranchID`, `DrawerID`, `BranchStatus`, `MergeReport`, `BranchScore`, `DifferentialReport`

The branch surface (SPEC § 2, B-11; parent never modified, I-7). The handle
is a reference type; the kit tracks concrete branches internally.

```swift
public typealias BranchID = UUID
public typealias DrawerID = RowID
public protocol BranchHandle: Sendable, AnyObject {
    var branchID: BranchID { get }; var name: String { get }
    var status: BranchStatus { get }; var lineageDepth: Int { get }
    /// Nil unless disqualified. A marker orthogonal to `status`, not a status case.
    var disqualificationReason: String? { get }
    /// Computed: `disqualificationReason != nil`.
    var isDisqualified: Bool { get }
    /// Required caller clock (S-282): frame.captureDate overrides now for
    /// filedAt; an explicit eventTime is preserved.
    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer
    /// No `now` (GENIUSLOCUSKIT_SPEC I-8): stays while CognitionKit's test fakes FakeBranchHandle and LedgerBranch implement only this form; EstateBranch serves it by reading the clock once at this call and passing that instant to the branch's LocusKit recall.
    func recall(_ frame: RecallFrame) async throws -> [Drawer]
    /// Recalls the branch estate at the caller's instant (SPEC I-8). Conformers that read no clock get a default that calls their `recall(_:)`.
    func recall(_ frame: RecallFrame, now: Date) async throws -> [Drawer]
    /// Clears the disqualification marker along with the rows, and stamps the released branch's sentinel estates with `now`.
    func discard(now: Date) async throws
    /// Refuses a non-active branch (`branchNotActive`), an empty or whitespace-only
    /// reason (`emptyDisqualificationReason`), and an already-disqualified branch
    /// (`branchDisqualified`, carrying the original reason, which is kept).
    func disqualify(reason: String) async throws
    func compareToParent(over interval: DateInterval) async throws -> DifferentialReport
}
public enum BranchStatus: String, Sendable, Codable, Equatable { case active, won, merged, discarded }
public struct MergeReport: Sendable { public let merged, conflicts, skipped: [DrawerID]; public init(...) }
public struct BranchScore: Sendable { public let quality: Double; public let newDrawerCount: Int; public init(...) }
public struct DifferentialReport: Sendable {
    public let newInBranch, modifiedInBranch, withdrawnInBranch: [DrawerID]
    public let period: DateInterval; public init(...)
}
```
**Rust:** there is no `BranchHandle` trait. `pub struct EstateBranch`
(`rust/src/branches.rs`, the `branches` module) is the concrete branch, a
synchronous type with no async methods. `pub enum BranchStatus`,
`pub struct BranchScore`, `DifferentialReport` and `MergeReport` mirror the
Swift value types in the same module. The write verbs are coordinator methods
(`glk_promote_branch`, `glk_merge_drawers`, `glk_discard_branch`,
`glk_disqualify_branch`); the read accessors are
`EstateBranch::disqualification_reason()` and `EstateBranch::is_disqualified()`.

The coordinator also exposes a read accessor resolving a tracked branch by
id (a terminal branch releases its rows and keeps a status shell in the
registry until the kit is released; I-7):

```swift
public func branchHandle(for branchID: BranchID) -> (any BranchHandle)?
```
Returns nil when no branch with that id was derived by this kit instance.
Read-only: it neither mints nor mutates branch state; promotion / merge /
discard remain the write surface. Supports stateless callers (notably the
aria-mcp recipe surface, where a recipe's `run` and its human-confirmed
promotion arrive as two separate `tools/call` invocations against one
long-lived kit).
**Rust:** `EstateCoordinator::branch_handle_for(branch_id: BranchId) ->
Option<&EstateBranch>` (`branches.rs`).

**Disqualification (4.127.0, SPEC B-11):** Swift `disqualify(reason:)` is a
method on the handle, like `discard(now:)`, and performs no registry check. The
Rust verb is the coordinator method
`EstateCoordinator::glk_disqualify_branch(&mut self, branch_id: BranchId,
reason: &str) -> Result<(), BranchError>`, the same `glk_*_branch` pattern as
`glk_discard_branch`, because `branch_handle_for` returns `&EstateBranch`. An
untracked id gets `NotTracked` in Rust. The marker is orthogonal to
`BranchStatus`, which keeps its four cases: CognitionKit and AriaMcpKit match
`BranchStatus` exhaustively, so a fifth case would break them. Downstream,
CognitionKit's `discard_pass`
(`packages/kits/CognitionKit/rust/src/migration_live/discard_pass.rs:29`) calls
`glk_discard_branch` for each branch its migration report names as
disqualified. That caller is unchanged; discard clears the marker.

#### Unified audit log: `UnifiedAuditLog`, `UnifiedAuditEntry`, `UnifiedAuditValue`, `UnifiedAuditVerb`, `AuditTier`, `AuditChainReport`, `AuditChainVerifier`

The unified audit log value and its verifier (SPEC § 2, B-9/B-10; I-11/I-12).
`UnifiedAuditLog` is a grow-only set of entries keyed by content hash, so
`merge` is a G-Set union. The two ports hold the log differently (SPEC § 2,
B-9). Swift holds no log per estate: `auditLog(for:)` builds a fresh value on
each call by paging the estate's `_storagekit_audit` table with an HLC cursor,
and the caller owns the snapshot. Rust holds one `UnifiedAuditLog` per estate
in the coordinator's `audit_logs` registry. Four paths change it: opening an
estate (`open`/`open_with_policy`, and the crate-internal `register_estate`)
inserts an empty log; the hydrate-on-launch path installs the replayed durable
trail via the crate-internal `set_audit_log` (`coordinator/set_audit_log.rs`); the private
append helpers add one entry per event only after a successful durable write,
so a live session sees its own writes without a reopen
(`append_sensitivity_audit_entry` is called by `record_sensitivity_grant_issued`,
`record_sensitivity_grant_denied`, `record_sensitivity_grant_denials_suppressed`,
`record_sensitivity_grant_revoked` and `record_sensitivity_read_under_grant`;
`append_grant_audit_entry` is called by `issue_grant` and `revoke_grant`); and
`close` removes the estate's entry. All five sensitivity writers (the read-under-grant writer with a valid drawer id) fail with
`UnderlyingEstateFailure` and reason "no durable storage for the sensitivity audit row"
when retained storage is missing (or, with reason "no drawer store to stamp the
sensitivity audit row", when the DrawerStore is), without adding an in-memory entry;
an exhausted stamp generator returns `CounterExhausted` with nothing written. Each
entry's stamp is drawn from the estate's DrawerStore (`draw_audit_stamp`), so entries
in one millisecond stay distinct. The read
writer still appends nothing when the drawer id does not parse as a UUID.
One method reads the registry:
`EstateCoordinator::audit_log(&self, handle) -> Result<UnifiedAuditLog,
VerbDispatchError>` returns a clone of the stored log (`EstateNotOpen` when the
handle is not registered). Three other methods do not read the stored log; each
builds a transient log per call by walking every drawer's audit trail
(`all_drawers`, then `audit_trail` per drawer), and none of the three stores
that log in the registry:
`current_audit_log(&self, handle) -> Result<UnifiedAuditLog,
VerbDispatchError>` returns that log, `verify_audit_chain(&self, handle) ->
Result<AuditChainReport, VerbDispatchError>` runs `AuditChainVerifier::verify`
on it, and `verify_audit_chain_with_rejections(&self, handle) ->
Result<(AuditChainReport, usize), VerbDispatchError>` runs the same verifier
and also returns the log's ingress-rejected entry count (`rejected_count`) from
the same walk. Entries are stamped with the
shared hybrid logical clock `HLC` from SubstrateTypes in both ports (Swift
`HLC`: `physicalTime: Int64`, `logicalCount: Int32`, `nodeID: Int32`,
`Comparable`, `HLC.zero`; Rust `substrate_types::hlc::HLC`); GLK declares no
clock type of its own.

```swift
public struct UnifiedAuditLog: Sendable, Codable, Equatable {
    public private(set) var entries: [UnifiedAuditEntryKey: UnifiedAuditEntry]
    // Count of entries rejected on THIS log's ingress (content-hash
    // mismatch) since construction. AUDIT-ALERT-RESTORE (2026-07-09):
    // monotonic, excluded from `==` (structural equality compares
    // `entries` only — see SPEC C-4/C-12). Rust mirror: `rejected_count()`.
    public private(set) var rejectedEntryCount: Int
    public init(entries: [UnifiedAuditEntry] = [])
    public var count: Int { get }; public var isEmpty: Bool { get }
    public mutating func add(_ entry: UnifiedAuditEntry)
    public mutating func add<S: Sequence>(contentsOf seq: S) where S.Element == UnifiedAuditEntry
    public mutating func merge(_ other: UnifiedAuditLog)
    public var orderedEntries: [UnifiedAuditEntry] { get }
    public func entries(tier: AuditTier) -> [UnifiedAuditEntry]
    public func entries(forRow rowID: UUID, tier: AuditTier) -> [UnifiedAuditEntry]
    public func entries(since cutoff: HLC) -> [UnifiedAuditEntry]
    public func entries(asOf cutoff: HLC) -> [UnifiedAuditEntry]
}
public struct UnifiedAuditEntry: Hashable, Sendable, Codable {
    public let id: [UInt8]                 // 32-byte SHA-256 content hash
    public let tier: AuditTier; public let hlc: HLC; public let verb: UnifiedAuditVerb
    public let rowID: UUID; public let fieldPath: String
    public let beforeValue, afterValue: UnifiedAuditValue; public let originRowID: UUID?
    public init(tier:hlc:verb:rowID:fieldPath:beforeValue:afterValue:originRowID:)        // computes id
    public init(id:tier:hlc:verb:rowID:fieldPath:beforeValue:afterValue:originRowID:)     // trusts wire id
}
public enum UnifiedAuditValue: Hashable, Sendable, Codable { case null, bitmap(UInt64), integer(Int64), string(String), bytes([UInt8]) }
public enum UnifiedAuditVerb: String, Sendable, Codable, Hashable {
    case capture, recall, mutate, withdraw, expunge, reanchor, learn, propose, associate, migrate, dreamCompact
    case grantIssued, grantRevoked, keyDecayed, physicalKeyDecayed
}
public enum AuditTier: String, Sendable, Codable, Hashable, CaseIterable { case locus, rag }
public struct AuditChainReport: Sendable, Equatable {
    public let valid: Bool; public let entryCount: Int
    public let firstEntryAt, lastEntryAt: Date; public let firstBrokenAt: Date?
    public init(...)
}
public enum AuditChainVerifier { public static func verify(_ log: UnifiedAuditLog) -> AuditChainReport }
```
**Rust:** `pub struct UnifiedAuditLog`, `UnifiedAuditEntry`,
`pub enum UnifiedAuditValue`, `UnifiedAuditVerb`, `AuditTier` mirror these in
the `audit` module (`audit/log.rs`), with the shared
`substrate_types::hlc::HLC` as the entry clock; the chain verifier is
`AuditChainVerifier::verify` (`audit/verifier.rs`).

#### Migration: `ExternalCorpus`, `ExternalEntry`, `MigrationReport`, `MigrationVerification`, `MigrationDivergence`, `MigrationError`, `UnmappedConcept`, `MigrationWarning`, `ParallelCaptureMode`, `ParallelRunHandle`

The MemPalace migration API DTOs and the parallel-run handle (SPEC § 2,
B-14). `ParallelRunHandle` is an actor.

```swift
public struct ExternalEntry: Sendable, Codable, Equatable { public let id, content: String; public let tags: [String]; public init(...) }
public struct ExternalCorpus: Sendable, Codable, Equatable {
    public let name: String; public let entries: [ExternalEntry]; public init(...)
    // Construction: programmatic only — VaultKit's CorpusProjection ([NoteIR] → ExternalCorpus)
    // or inline (aria-mcp wire args). Export-JSON decode lives in VaultKit's ExchangeAdapter
    // (the data-movement contract Decision 1); the former load(from:) is retired.
    public func asRecallFrames() -> [LocusKit.RecallFrame]   // LocusKit content-match path; used by verifyMigration
    public func hybridRecall(via corpus: CorpusKit.CorpusContentEngine, limit: Int = 10, now: Date) async throws -> [[CorpusKit.CorpusContentHit]]  // one canonical-content-keyed BM25+vector RRF list per entry; empty entry → []
}
public struct MigrationReport: Sendable, Codable {
    public let rowsByNoun: [String: Int]; public let unmappedConcepts: [UnmappedConcept]; public let warnings: [MigrationWarning]
    public init(...)
}
public enum MigrationVerification: Sendable { case identical, diverged([MigrationDivergence]) }
public struct MigrationDivergence: Sendable { public let entryID, reason: String; public init(...) }
public struct UnmappedConcept: Sendable, Codable { public let entryID, reason: String; public init(...) }
public struct MigrationWarning: Sendable, Codable { public let message: String; public init(...) }
public enum ParallelCaptureMode: Sendable, Codable { case writeToTarget, readFromSource, mirrorBoth }
public actor ParallelRunHandle {
    public let source, target: EstateHandle; public let mode: ParallelCaptureMode
    public func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer    // throws MigrationError.parallelRunStopped after stop(); `now` is forwarded to every destination it writes
    public func stop()
}
public enum MigrationError: Error, Sendable, Equatable, CustomStringConvertible {
    case corpusUnreadable(reason: String), parallelRunStopped, targetEstateNotOpen
}
```
**Rust:** `pub struct ExternalCorpus` (+ `hybrid_recall(&self, corpus: &CorpusContentEngine, limit: usize, _now_millis: i64) -> CorpusKitResult<Vec<Vec<CorpusContentHit>>>`; the clock argument is unused), `ExternalEntry`,
`pub enum MigrationVerification`, `MigrationError`,
`pub struct ParallelRunHandle` mirror these in the `migration` module. Rust has no
`MigrationReport`, `UnmappedConcept` or `MigrationWarning`.

#### `GeniusLocusKitError`

The coordinator/lifecycle error surface (SPEC § 6). Carries the federated-
read refusal reason and the branch-promotion guards.

```swift
public enum GeniusLocusKitError: Error, Sendable, Equatable, CustomStringConvertible {
    case invalidManifest(key: String, detail: String)
    case estateNotOpen(estateUUID: UUID)
    case sourceDrawerNotFound(drawerID: String)   // `captureKGFact` named a non-empty `sourceDrawerID` that no drawer in the estate has
    case duplicateEstate(estateUUID: UUID)   // already open in the registry, or its `close` is still running
    case underlyingEstateFailure(reason: String)
    case invalidLatticeRegion(low: Int, high: Int)
    case schedulerSignalNotRegistered(SignalID)
    case schedulerNotStarted(estateUUID: UUID)
    case counterExhausted
    case branchNotTracked(branchID: BranchID)
    case invalidPromotionTarget(branchID: BranchID, expectedEstateUUID: UUID, actualEstateUUID: UUID)
    case branchNotActive(branchID: BranchID, status: BranchStatus)
    case branchDisqualified(branchID: BranchID, reason: String)
    case emptyDisqualificationReason(branchID: BranchID)
    case activeBranchQuotaExceeded(active: Int, maximum: Int)
    case crossEstateReadRefused(source: UUID, requester: UUID, reason: FederatedReadRefusalReason)
    case recallLaneUnavailable(RecallLane)   // the requested recall lane has no registered kit (`failClosed`)
    case estateQuiesced(estateUUID: UUID)   // the estate is `.quiesced` or `.draining`: no new work accepted
    case templateLibraryRefused(FactTemplateLibraryError)   // `activateFactExtractor`: the library contradicts the estate's recorded template bits
    case factNotProvisional(factID: String)   // `acceptKGFact` / `declineKGFact` named a fact that is not provisional
    case corpusModeViolation(mode: CorpusOperatingMode, indexUnit: CorpusIndexUnitPolicy)
    case malformedDrawerID(drawerID: String)
    case retrainBasisReasonRequired   // `enqueueDuty(.retrainBasis)`: the basis retrain is queued only through `enqueueRetrainBasis`
}
```
`retrainBasisReasonRequired` ("a basis retrain is queued only with a reason"; Rust
`RetrainBasisReasonRequired`, same text, `genius_locus_kit_error_text_vectors.json`)
is thrown by `enqueueDuty(_:in:now:)` / `enqueue_duty` for `retrainBasis`, which
queues nothing (§ duty enqueue, below).
`counterExhausted` ("HLC counter exhausted: the clock cannot mint a later
stamp") is GLK's own case, raised when SubstrateTypes' `HLCError.counterExhausted`
refuses a stamp draw, or when LocusKit's `LocusKitError.hlcCounterExhausted`
reports the estate's audit-stamp generator exhausted (R-295).
`StandingSignalScheduler.tick(now:)` and `requestFire(_:now:)`, and so
`signalTick` and `signalRequestFire`, throw it when a stamp is refused (`signalTick`
also throws the estate failure when the audit-log fold, which runs before the
owed-duty queue step reads the census, cannot read the log), as does
EstateMaintenance's physical-removal audit pass. The five sensitivity audit
writers, `issueGrant` and `revokeGrant` throw it when the estate's audit-stamp
generator is exhausted. `enqueueDuty(_:in:now:)` throws
it too when the stamp is refused: nothing is sent and the kind is not marked
queued. A handle not in the registry (closed, never opened on this kit, or mid-close)
throws `estateNotOpen` before any lease, queue, cache or write (Rust `EstateNotOpen`).
A close, or a close and reopen, during the census read throws `estateNotOpen`, even
for an estate owing nothing. A close during the work-status read answers `false` when nothing is
owed, and throws otherwise; a close after the census and before the send throws; a
close during the send returns `true` and leaves no mark.
`recordSensitivityReadUnderGrant` throws `malformedDrawerID` ("drawer id
'<drawerID>' is not a hyphenated UUID") for a drawer id not in hyphenated
8-4-4-4-12 form.

**Rust:** `pub enum GeniusLocusKitError` (`coordinator/genius_locus_kit_error.rs`) covers the
lifecycle, fan-out, federation-refusal (`CrossEstateReadRefused`) and
corpus-registration (`CorpusModeViolation { mode, index_unit }`) cases, and
`CounterExhausted`, which `enqueue_duty` and the five sensitivity audit writers
return when a stamp is refused; `issue_grant` and `revoke_grant` return
`GrantError::CounterExhausted` for the same refusal.
`MalformedDrawerId { drawer_id }` is returned by
`record_sensitivity_read_under_grant` for a drawer id not in hyphenated UUID
form. `RetrainBasisReasonRequired` is returned by `enqueue_duty` for
`DutyKind::RetrainBasis`.
It implements `Display`: its text equals Swift's `description` for every case
both ports have, pinned by
`packages/kits/GeniusLocusKit/Tests/Conformance/genius_locus_kit_error_text_vectors.json`.
UUIDs print uppercase and hyphenated, as Swift prints them, and a
`TemplateLibraryRefused` carries the inner error's own text, which the vector
pins in full.
Scheduler, branch, and grant failures are surfaced through module-specific
error types (`SchedulerError`, `VerbDispatchError`, `BranchError`) rather than
this single enum; the scheduler returns `SchedulerError::CounterExhausted`,
which carries the same text.

Rust adds `IdentityFolderRequired` (R-219, Rust only): a federating `open` or
`provision` of a durable backend with no identity folder set through
`with_identity_folder`. Swift has no such case, because its identity key is in
the Keychain (R-14).

**Rust `BranchError`** (`rust/src/branches.rs`) is the branch failure enum. Its
branch variants map onto the Swift cases: `NotTracked` to `branchNotTracked`,
`PromotionTargetMismatch` to `invalidPromotionTarget`, `NotActive` to
`branchNotActive`, `Disqualified` to `branchDisqualified`,
`EmptyDisqualificationReason` to `emptyDisqualificationReason`, and
`ActiveBranchQuotaExceeded` to `activeBranchQuotaExceeded`.

```rust
pub enum BranchError {
    Estate(EstateError),
    Locus(LocusKitError),
    EstateNotOpen,
    NotTracked { branch_id: BranchId },
    PromotionTargetMismatch { branch_id: BranchId },
    VerbDispatch(VerbDispatchError),
    NotActive { branch_id: BranchId, status: BranchStatus },
    Disqualified { branch_id: BranchId, reason: String },
    EmptyDisqualificationReason { branch_id: BranchId },
    ActiveBranchQuotaExceeded { active: usize, maximum: usize },
}
```
Meaning: SPEC § 6.

### Tier 2: broader surface (table of contents)

The following public types are part of the kit's surface, consumed by its
own pipeline and the cross-version conformance harness rather than another
package. They are public for intra-kit use, or are
Brain-layer machinery a consumer reaches only indirectly through the
`GeniusLocusKit` actor's methods. Recorded as a navigable index: name,
role, source file. Full signatures live in the cited file.

- **Standing-signal scheduler:** `StandingSignalScheduler` (actor, one per
  estate, owns the QueueKit serial lane, SPEC I-4/I-5), `SignalDispatcher`
  (the routing protocol the scheduler calls back through),
  `Brain/StandingSignalScheduler.swift`. (Consumers drive it through the
  `GeniusLocusKit` signal methods in Tier 1, not directly.)
- **Signal model:** `SignalSpec`, `SignalTrigger`, `ConditionPredicate`,
  `SignalContext`, `SignalEmission`, `SignalReport`, `SignalState`,
  `SignalRouteOutcome`, `ConcurrencyPolicy`, `ResourceCostEstimate`,
  `DiagnosticReport`, `ProposalFrame`, `AssociationFrame`, `SignalID`,
  `SubscriptionID` (one file each in `Brain/`). (`SignalSpec`,
  `SignalEmission`, `SignalReport`, `SignalID`, `SubscriptionID` are
  threaded through the Tier-1 signal methods; the rest are the
  emission/report vocabulary.)
- **Fourteen standing signals (architecture § 11.2; inventory in
  GENIUSLOCUSKIT_SPEC.md):** `DreamingSignal`, `MaintenanceSignal`,
  `VectorSimilaritySignal`, `ContradictionScoutSignal`, `DecaySweepSignal`,
  `ByReferenceValiditySignal`, `EndOfDayTournamentSignal`,
  `TemporalCausalitySignal`, `SpanEncodeSignal`, `TrainingSignal`,
  `ConsolidationSignal`, `AnomalySweepSignal`, `ContradictionSweepSignal`,
  `FactExtractionSignal`, each `Brain/Signals/*.swift`; registered together
  by `registerDefaultStandingSignals` (Tier 1). Always-on names
  (`defaultStandingSignalNames`): `dreaming-daemon`, `vector-similarity`,
  `contradiction-scout`, `anomaly-flag-sweep`, `span-encode`,
  `fact-extraction`. Preference-gated names
  (`preferenceGatedStandingSignalNames`, registered only when the host passes
  a live cycle because the estate preference is on): `consolidation-sweep`
  (`consolidation`), `contradiction-sweep` (`contradiction_sweep`),
  `maintenance-daemon`, `decay-sweep`, `by-reference-validity`
  (`maintenance`), `temporal-causality-fold`, `training-daemon`,
  `end-of-day-tournament` (`adaptive_recall`).
  `VectorSimilaritySignal.spec(vectorStore:modelID:proximityThreshold:probeLimit:corpus:corpusIndexState:edgeChecker:)`
  (Swift) / Rust
  `VectorSimilaritySignal::spec(vector_store: Arc<VectorStore>, model_id: String, proximity_threshold: i32, probe_limit: usize, corpus: Option<Arc<corpus_kit::CorpusContentEngine>>, index_state: Option<Arc<corpus_kit::CorpusIndexStateStore>>, edge_checker: Option<AssociationEdgeChecker>) -> SignalSpec`;
  `index_state` sits between `corpus` and `edge_checker`. With the Corpus's
  index state (`corpusIndexState` / `Some(index_state)`), a pass drops
  CorpusKit-tombstoned probes (`live_ids` over `recent_item_ids` in Rust)
  and neighbours (`LiveContentFilter::new(index_state)` in Rust). With
  `nil` / `None`, it filters nothing (GENIUSLOCUSKIT_SPEC § Tombstoned
  content leaves every vector read). The production factory captures
  `VectorStore` (and the estate's `Corpus`
  when registered), scans row embeddings via `findNearest` on each
  5-minute pass across two lanes, Drawer-keyed rows under `modelID`,
  and Corpus-derived rows already keyed by Drawer id (no chunk-owner map):
  and emits `AssociateFrames` carrying Drawer ids for pairs within Hamming
  threshold (default 64). `probeLimit` (default 50 via `defaultProbeLimit`)
  controls how many item IDs are sampled from the VectorStore on each pass;
  the probe window is one-sided (recency-sampled probes, whole-estate neighbor
  search). Rust: `probe_limit: usize` (`DEFAULT_PROBE_LIMIT = 50`).
- **Recall cold-path signals:** `GraphCache`,
  `PreferenceStore`, public protocols defined in `GeniusLocusKit.swift`.
  Registered via `registerGraphCache(_:for:)` and `registerPreferenceStore(_:for:)`.
  Populate the `graph` and `preference` buffer columns in `RecallDirector`
  step 5.7 via candidate-frontier lookups (no synchronous estate-wide analytics).
- **Matrix tier (architecture § 12):** `MatrixTier`,
  `MatrixFieldCell`, `MatrixValueCoord`, `MatrixCoOccurKey`,
  `MatrixTemporalKey` (the F/C/O/T coordinate model), `MatrixCalibrationCurve`/
  `MatrixCalibrationBucket`/`MatrixCalibrationOutcome`/`MatrixCalibrationRegistry`,
  `MatrixNMF`/`MatrixNMFFactorization`, `MatrixRecordStore`/`MatrixRecordError`,
  `MatrixRefreshLimits`/`MatrixRefreshStatus`: `Matrix/*.swift`.
- **Training daemon (architecture § 11):** `TrainingDaemon`,
  `TrainingThresholdGate`, `TrainingThresholdDecision`, `TrainingDaemonTick`,
  `TrainingDaemonReport`, `EnrichmentPipeline`, `EnrichmentPassResult`,
  `Training/*.swift`.
- **Audit projection / recovery:** `AuditProjectionFold`, `UnifiedProjection`
  (+ nested `Key`, the common-word measured hit), `UnifiedRowProjection`,
  `AuditRecovery`, `AuditRecoveryResult`, `AuditRecoveryDivergence`
  (+ nested `RowMismatch`), `UnifiedAuditEntryKey`: `Audit/*.swift`.
- **Grant custody internals:** `GrantStore` (actor, the `grants` table over
  the estate's storage; the table carries the the forward-compatible ext-slot contract `ext` JSON nullable
  forward-compat slot, the #11 custody-payload slot, inert in 1.0 and the
  migration-free home for any future federation/encryption custody metadata),
  `StoredGrant`, `ScopeKeyVault` (actor, mode-1 key
  custody and cryptographic clawback), `Grants/GrantStore.swift`,
  `Grants/ScopeKeyVault.swift`. (The Lagrange-decay key math
  (`DecayFieldElement`, `LagrangeDecayKey`, `DecayShareProvider`,
  `ReferenceDecayShareProvider`) is `internal`, not public, in
  `Grants/LagrangeDecayKey.swift`.)
- **Lexicon conformance:** `AriaLexiconConformance` (the data-only
  verb↔`AriaLexiconLib.Verb` mapping and the § 7.2 acceptance-matrix
  helpers, SPEC I-13), `Verbs/AriaLexiconConformance.swift`.

## § 3: Public functions

The principal Tier-1 entry points are the `GeniusLocusKit` actor methods
(§ 2): the lifecycle trio, the nine verbs, `fanOutRecall`/`federatedRecall`,
the grant pair, the audit trio, the four branch methods, the signal API,
and the two migration verbs. Standalone helpers:

```swift
LatticeAnchor.udc(_ code: String) -> LatticeAnchor      // re-exported from LocusKit
AuditChainVerifier.verify(_ log: UnifiedAuditLog) -> AuditChainReport
AuditProjectionFold.project(_ log: UnifiedAuditLog) -> UnifiedProjection         // Tier 2
MatrixTier.rebuild(from log: UnifiedAuditLog) -> MatrixTier                       // Tier 2
MatrixTier.rebuildTemporal(from log: UnifiedAuditLog) -> MatrixTier               // Tier 2 — T matrix
MatrixTier.fullRebuild(from log: UnifiedAuditLog) -> MatrixTier                   // Tier 2 — both passes (F/O/C + T)
TrainingThresholdGate.transitionCount(in log: UnifiedAuditLog) -> Int            // Tier 2
GeniusLocusKit.defaultStandingSignalNames -> [String]                            // static — the six always-on signals
GeniusLocusKit.preferenceGatedStandingSignalNames -> [String]                    // static — the eight preference-gated signals
```

### Rust twins: default signal set, adaptive-recall cycles, similar recall

`default_standing_signal_specs` forwards `index_state`, immediately after
`corpus`, to `VectorSimilaritySignal::spec`. With `Some`, tombstoned probes
and neighbours are dropped; with `None`, the pass filters nothing.
`EstateCoordinator::corpus_index_state_for` is Rust only, as with
`corpus_for`: Swift passes the index state inside the kit in
Brain/Signals/GeniusLocusKit+registerDefaultStandingSignals.swift. NeuronKit's autonomic governor
`register_default_standing_signals`
(`packages/kits/NeuronKit/rust/src/autonomic_governor.rs`) reads `corpus_for` and
`corpus_index_state_for` under one coordinator lock and passes
`coord.corpus_index_state_for(handle)` to `default_standing_signal_specs`.

```rust
// brain/signals/default_set.rs
pub fn default_standing_signal_names() -> [&'static str; 6];            // mirrors defaultStandingSignalNames
pub fn preference_gated_standing_signal_names() -> [&'static str; 8];   // mirrors preferenceGatedStandingSignalNames
// Every Option closure pushes its signal spec only when Some; the resident passes
// Some only while the named estate preference is on (absent = on). None for the
// first four falls back to the diagnostic no-op default_spec().
// The dreaming signal takes no Option: the default set always pushes
// DreamingSignal::default_spec() (dreaming-daemon.not-wired); a live daemon registers
// DreamingSignal::spec itself, with a closure of type Fn() -> Result<i64, String>.
pub fn default_standing_signal_specs(
    vector_store: Arc<VectorStore>,
    model_id: impl Into<String>,
    corpus: Option<Arc<corpus_kit::CorpusContentEngine>>,
    index_state: Option<Arc<corpus_kit::CorpusIndexStateStore>>,
    hunt_cycle: Option<Arc<dyn Fn() -> Result<(usize, usize), String> + Send + Sync>>,
    anomaly_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    span_encode_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    fact_extraction_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    consolidation_cycle: Option<Arc<dyn Fn() -> Result<ConsolidationSweepReport, String> + Send + Sync>>,       // `consolidation`
    contradiction_sweep_cycle: Option<Arc<dyn Fn() -> Result<ConflictTunnelProposalReport, String> + Send + Sync>>, // `contradiction_sweep`
    maintenance_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,   // `maintenance` — tombstone grace
    decay_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,         // `maintenance` — quiet-row decay
    by_reference_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,  // `maintenance` — by-reference drift
    fold_cycle: Option<Arc<dyn Fn() -> Result<(), String> + Send + Sync>>,           // `adaptive_recall` — run_temporal_causality_fold
    training_cycle: Option<Arc<dyn Fn() -> Result<String, String> + Send + Sync>>,   // `adaptive_recall` — run_training_tick
    tournament_cycle: Option<Arc<dyn Fn() -> Result<TournamentReport, String> + Send + Sync>>, // `adaptive_recall` — end_of_day_tournament
) -> Vec<SignalSpec>;

// coordinator/corpus_index_state_for.rs — EstateCoordinator
// Rust only: cheap Arc clone of the estate's registered Corpus index state.
// Lets NeuronKit's autonomic governor pass it beside corpus_for to the default signal set.
pub fn corpus_index_state_for(&self, handle: &EstateHandle) -> Option<Arc<corpus_kit::CorpusIndexStateStore>>;
pub fn run_temporal_causality_fold(&mut self, handle: &EstateHandle, now_millis: i64) -> Result<(), VerbDispatchError>;
pub fn run_training_tick(&mut self, handle: &EstateHandle, now_millis: i64) -> Result<String, VerbDispatchError>;
pub fn end_of_day_tournament(&self, handle: &EstateHandle, now_millis: i64) -> Result<TournamentReport, VerbDispatchError>;
// brain/end_of_day_tournament.rs
pub struct TournamentReport { pub contests: usize, pub rated_drawers: usize }

// similar_recall.rs — EstateCoordinator; twin of GeniusLocusKit.similarRecall
pub fn similar_recall(&self, handle: &EstateHandle, query: &str, limit: usize, filter: Filter, _now: i64)
    -> Result<Vec<RecallHit>, VerbDispatchError>;
```

## § 4: Errors

The behavioral meaning of each case is in SPEC § 6. `VerbError` has nine cases; `disciplineViolation` / `DisciplineViolation` is the typed carrier of a LocusKit discipline refusal (R-205). Each surface declares
its own error enum (Swift cannot add enum cases by extension, and both ports
keep one enum per surface). The counts below are the public enums conforming
to `Error` (Swift) and the `pub enum …Error` types (Rust) in each port's main
library; the migration capsules carry their own.

**Swift, `GeniusLocusKit` target (21):** `GeniusLocusKitError` (coordinator),
`VerbError` (verb surface), `GrantError`, `MigrationError`,
`MatrixRecordError` (keyed matrix storage and refresh), `SignalReadError`,
`ComposedRecallError`, `DerivationStoreError`, `FactPublicationRefusal`,
`SubjectProducerError`, `LatticeScoreError`, `DatasetFilingError`,
`EstateCatalogError`, `EstateFormatError`, `EstateOpenPosture.Error`,
`EstateSettingError`, `FactQualityLevelError`, `JevJudgeSettingError`,
`RecallSettingsError`, `EncoderComputeUnits.Refusal`,
`EstateOpenPosture.PostureMismatch` (a requested or declared posture that the
record, its database file or its key custody contradicts).

```swift
public enum GeniusLocusKitError: Error, Sendable, Equatable, CustomStringConvertible { /* § 2 */ }
public enum VerbError: Error, Sendable, CustomStringConvertible { /* § 2 */ }
public enum GrantError: Error, Sendable, Equatable { /* § 2 */ }
public enum MigrationError: Error, Sendable, Equatable, CustomStringConvertible { /* § 2 */ }
public enum MatrixRecordError: Error, Sendable, Equatable          // keyed storage and refresh
```

**Rust, `genius-locus-kit` (26):** `LatticeVerbError`
(`lattice_scoring`: why reviewing or applying active lattice scores failed),
`SpanRerankError` (`span_rerank`: an encoder or span-row read failure, which
degrades the rerank stage to lexical order), `EstatePostureMismatch` (the twin of Swift
`PostureMismatch`), `EstateDeclarationClearError` (why
`clear_plaintext_declaration` kept a manifest: the file contradicts it, or the
catalog refused or failed the removal), `GeniusLocusKitError` (coordinator),
`VerbDispatchError` (the error every `EstateCoordinator` verb method returns),
`VerbError` (`verbs::lexicon`, the lexicon acceptance check), `GrantError`,
`GrantStoreError`, `BranchError`, `MigrationError`, `SchedulerError`,
`SignalReadError`, `ComposedRecallError`, `DerivationStoreError`,
`SubjectProducerError`, `DatasetFilingError`, `HydrateError`,
`EstateCatalogError`, `EstateFormatError`, `EstateOpenPostureError`,
`EstateSettingError`, `FactQualityLevelError`, `JevJudgeSettingError`,
`RecallSettingsError`, `MatrixRecordError`. (`LiveReadError` is crate-private.)
Rust exposes `MatrixRecordError` (`matrix/record_store/matrix_record_error.rs`)
as Swift does: the Swift cases, plus `Storage(StorageError)` for a native
storage failure, and the Rust-only `Cancelled` (`matrix refresh cancelled`) and
`ThreadUnavailable(String)`. Rust `MatrixRecordMigrationError`
(`schema-migrations`) has `NotAdmitted`, `Storage(StorageError)` and
`Matrix(MatrixRecordError)`: a `MatrixRecordError::Storage` folds into
`Storage`, and every other matrix refusal the upgrade raises is `Matrix`.

**Migration capsules:** the Swift `GeniusLocusKitSchemaMigrations` target and
its capsules declare 20 more (named `<Capsule>Error`, or a nested `Error` on
the capsule or legacy-App type, plus `GLKMigrationCatalogError`,
`PreferenceTableMigrationError` and `RecallTimeConvergenceError`); the Rust
`genius-locus-kit-migrations` crate exports 29: `CanonicalPayloadConvergenceError`,
`DerivationCoordinationMigrationError`, `DerivationOutcomeSpellingError`,
`DerivationQualityRankBackfillError`, `DerivationQualityRankMigrationError`,
`FactCanonicalValueMigrationError`, `FactDerivationMigrationError`,
`FactExtractionSettingMigrationError`, `FlatLayoutMigrationError`,
`GeometryNormalizationError`, `GrantWireFormMigrationError`,
`IndexCompositionColumnDropMigrationError`, `ManifestRefreshError` (the manifest
writer's refusal: `NotAdmitted`, `Catalog` or `PostureMismatch`),
`MatrixRecordMigrationError`, `MigrationChainError`,
`PostureDeclarationStampMigrationError`, `PreferenceSeedMigrationError`,
`PreferenceTableMigrationError`, `RecallTimeConvergenceError`,
`SharedContentMigrationError`, `StorageLedgerKitIdMigrationError`,
`TemplateFactReprojectionError`, `TemplateMaskMigrationError`,
`TombstoneSharedRowsMigrationError`, `TypedFactRederiveError`,
`VacuumPendingError`, `WholeRecordFloatVacuumMigrationError`,
`WindowsBaseAdoptionError` and `WingLexiconMigrationError`. The capsule ones
exist when their migration feature is enabled. Meaning: SPEC § 6.

## § 5: Conformance test entry points

Run every suite through the repository `Makefile` from the repository root.

**Swift:**

```
make test-one DIR=packages/kits/GeniusLocusKit
```

(Eleven test targets, from `Package.swift`: `GeniusLocusKitTests`,
`GeniusLocusKitSyncTests`, `GeniusLocusKitMigrationsTests`,
`GLKMigrationV1_0ToV1_1Tests`, `GLKMigrationV1_4ToV1_5Tests`,
`GLKMigrationV1_5ToV1_6Tests`, `GLKMigrationV1_6ToV1_7Tests`,
`GLKMigrationV1_7ToV1_8Tests`, `GLKMigrationV1_8ToV1_9Tests`,
`GLKMigrationV1_9ToV1_10Tests`, `GLKMigrationAppContainerToCatalogTests`.
Every migration trait is in the package's default trait set, so each
capsule target reports a non-zero count. The integration target
`GeniusLocusKitIntegrationTests` is declared only under `GROUP=integration`:
`make test-one DIR=packages/kits/GeniusLocusKit GROUP=integration`.)

**Rust:**

```
make test-one DIR=packages/kits/GeniusLocusKit/rust
make test-one DIR=packages/kits/GeniusLocusKit/rust/schema-migrations
```

(The `genius-locus-kit` crate's unit test executable is
`tests/main.rs`, built with its `test-seams` and `developer` features; each suite is a `mod`
in it, among them `verb_parity`, `audit_parity`, `scheduler_parity`,
`standing_signals_parity`, `matrix_parity`, `training_parity`,
`composition_conformance_tests` and `theorems_tests`: the shared `glref`
vectors; SPEC § 8, C-12. The `genius-locus-kit-migrations` crate carries one
test program, `tests/main.rs`, whose capsule modules sit behind their capsule's feature.
The kit's integration group, `tests/integration/main.rs`, runs only with
`make test-one DIR=packages/kits/GeniusLocusKit/rust GROUP=integration`.)

## § 6: Examples

```swift
import GeniusLocusKit
import LocusKit
import PersistenceKit

let kit = GeniusLocusKit()
let storage = try await SQLiteStorage(/* … */)          // caller builds the backend
let handle = try await kit.open(storage: storage,          // identityKeyStore, federate, frozen default off
                                owner: OwnerCredentials(ownerIdentifier: "icloud:user"),
                                now: Date())

// One verb applied to one estate (SPEC B-2); the caller supplies its capture instant.
let captureInstant = Date(timeIntervalSince1970: 1_793_750_400)
let drawer = try await kit.capture(handle, CaptureFrame(
    content: "Carbon chemistry note.", channel: .typed, room: "chemistry",
    latticeAnchor: .udc("547"), addedBy: "user", embeddingModelID: "text-embedding-3-small"), now: captureInstant)
let rows = try await kit.recall(handle, RecallFrame(filterChain: [.inRoom("chemistry")]))

// Brain layer: register the default standing signals (the six always-on signals, plus
// each of the eight preference-gated signals whose cycle is supplied) and advance the
// serial lane (SPEC B-5).
// VectorSimilaritySignal requires an injected VectorStore.
let now = Date()
_ = try await kit.registerDefaultStandingSignals(in: handle, vectorStore: vectorStore, now: now)
try await kit.signalTick(in: handle, now: now)          // deterministic, FIFO, single lane (I-5)

// Verify the unified audit chain (SPEC B-10).
let report = try await kit.verifyAuditChain(handle)     // valid == true on a clean chain

// Grant-gated federated read between two locally-open estates (SPEC B-7).
let other = try await kit.open(storage: otherStorage, owner: OwnerCredentials(ownerIdentifier: "icloud:user"), now: now)
_ = try await kit.issueGrant(handle, GrantOptions(granteeEstateID: other.estateUUID, scope: .wing("chemistry")), now: now)
let federated = try await kit.federatedRecall(RecallFrame(filterChain: [.inWing("chemistry")]),
                                              from: handle, requestedBy: other, now: now)  // refuses absent a grant
```

---

## Swift/Rust Concordance: matrix rebuild surface

Both rebuild entry points exist in both languages. The Rust crate
depends on `substrate-ml` to access `temporal_causality_fold::fold`
(mirrors the Swift `import SubstrateML`, per
the temporal-matrix cadence).

| Swift | Rust | Notes |
|---|---|---|
| `MatrixTier.rebuild(from: UnifiedAuditLog) -> MatrixTier` | `MatrixTier::rebuild(log: &UnifiedAuditLog) -> MatrixTier` | Populates F, C, O; mirrors HLC-ordered bundle replay |
| `MatrixTier.rebuildTemporal(from: UnifiedAuditLog) -> MatrixTier` | `MatrixTier::rebuild_temporal(log: &UnifiedAuditLog) -> MatrixTier` | Populates T + temporal_watermark_hlc; delegates to TemporalCausalityFold |
| `MatrixTier.temporalWatermarkHLC: HLC` | `MatrixTier::temporal_watermark_hlc: HLC` | Persisted losslessly as physical-ms, logical-count and node-id integer columns in `matrix_generations`, independently of the count cursor |

**Conformance:** `matrix_parity` test target exercises both `rebuild` and
`rebuild_temporal` with the same canonical fixtures as the Swift `MatrixTierTests`
and `StandingSignalsTests`. The four new `rebuild_temporal_*` tests assert:
- T-matrix populated at correct lag bucket for intra-window pairs.
- `temporal_watermark_hlc` advances to the last entry's HLC.
- Idempotence: same log → same cells on second rebuild.
- Out-of-window entries produce no T pairs.
- Null after-value contributes no coordinate (watermark still advances).
- Non-capture/expunge verbs are filtered.

---

## Swift/Rust Concordance: scored recall type system

The twelve types below are present in the Rust port. They live in
`packages/kits/GeniusLocusKit/rust/src/recall.rs` and are re-exported from
the crate root. The Swift originals are in
`Sources/GeniusLocusKit/RecallDirector/`.

| Swift type | Rust type | Rust location | Notes |
|---|---|---|---|
| `GLKRecallMode` | `GLKRecallMode` | `recall::GLKRecallMode` | 5 variants (incl. `.nodeTreeNative`: see that concordance section below); `raw_value()` matches Swift rawValue strings |
| `GLKRecallScoring` | `GLKRecallScoring` | `recall::GLKRecallScoring` | 4 variants: `raw`, `rrf`, `matrixAware`, `discriminative` (M3) |
| `RecallEvidencePath` | `RecallEvidencePath` | `recall::RecallEvidencePath` | 10 variants; `raw_value()` matches Swift |
| `RecallFallbackPolicy` | `RecallFallbackPolicy` | `recall::RecallFallbackPolicy` | 2 variants |
| `RecallScoreVector` | `RecallScoreVector` | `recall::RecallScoreVector` | All 12 fields present (4.25.0: `span`, `cross`, raw and NaN when not scored, defaulted in the Swift init); `locus(_:)` → `locus(v: f32)` factory; `ZERO` constant |
| `RecallFormula` / `RecallRanker` | `RecallFormula` (public enum, 12 cases), `RecallRanker` (internal), `RecallRankContext`, `RankedRow` | `recall_ranker::{RecallFormula, RecallRows, RankContext, RankedRow, rank, score, parameters, normalised, LANE_RANK_KEYS, RANK_UTILITY_LANE_WEIGHTS, RankUtilityTerm, rank_utility_terms, EVIDENCE_BUCKETS, EVIDENCE_UNRANKED_BUCKET, evidence_bucket}` | 4.25.0: the one scoring site; `unionBestDefault(for:)` / `union_best_default`, `defaultParameters` / `default_parameters`, `readsCross(parameters:)` / `reads_cross(&parameters)` (4.30.0: parameter-aware); formula names are the wire contract (`rawValue` / `as_str`, `parse`); 4.30.0 adds `logAgreement`, `softOr`, `softAnd`, `evidence` and `RecallFormula.rankUtilityLaneWeights`; 4.34.0: `readsSpan(parameters:)` / `reads_span`, `rank(rows:context:techniques:select:)` / `rank(rows, ctx, techniques, select)`, `everyFormulaScores(rows:context:techniques:)` / `every_formula_scores(rows, ctx, techniques)`; the context no longer carries the manifest and Shape tables |
| Recall formula manifest keys | `GeniusLocusKit.recallFormulaMetaKey` (`recall_formula`), `.recallFormulaParamsMetaKey` (`recall_formula_params`); per wing `<key>.<wing>`; 4.34.0: `RecallFetchPlan.byDoorMetaKey` (`recall_formula_by_door`, per wing `<key>.<wing>`) | `coordinator::{RECALL_FORMULA_META_KEY, RECALL_FORMULA_PARAMS_META_KEY}`, `recall_plan::RECALL_FORMULA_BY_DOOR_META_KEY` | 4.25.0: read by `provisionedRecallFormula(estate:frame:)` / `provisioned_recall_formula`; unknown name or malformed JSON fails quiet. 4.34.0: the by-door word read by `provisionedRecallFormulaByDoor(estate:frame:)` / `provisioned_recall_formula_by_door`, parsed by `RecallFetchPlan.parseByDoorWord` / `recall_plan::parse_by_door_word` (decimal Int64 or `0x` hex), resolved by `RecallFetchPlan.byDoorFormula(_:door:)` / `by_door_formula(word, door)` (nibble 0 = default, 1–12 = the library in order, 13–15 refused) over `RecallFetchPlan.doorIndex` / `door_index` |
| Union-best plan and fetch (4.34.0) | internal: `RecallSignal`, `RecallCrossScope`, `RecallBodyRows`, `RecallNeeds` (`union`, `minus`), `RecallTechnique` (`proposes(_:in:)`, `everyFormula(manifest:shape:)`), `RecallFetchKey`, `RecallFetchPlan` (`Inputs`, `make`, `technique`, `cells`), `RecallFetched`, `RecallReadCounts`, `RecallFetchCache`; `GeniusLocusKit.planAndFetchUnionBest(_:_:frontierK:)`, `recallFetch(plan:request:sketch:estate:handle:laneWeight:)`, `fetchDelta`, `bumpRecallGeneration(_:)`, `lastRecallReadCounts` | `recall_plan::{RecallSignal, CrossScope, BodyRows, RecallNeeds, RecallTechnique, RecallFetchKey, PlanInputs, RecallFetchPlan, GRAPH_EXPANSION_PER_SOURCE_CAP, GRAPH_EXPANSION_TOTAL_CAP}`, `recall_fetch::{RecallFetched, RecallReadCounts, RecallFetchCache, FetchSeams, run, fetch_delta, fetch_span_rows}` (4.66.0: `RecallReadCounts::{tie_content_loads, body_reads}`, `RecallFetched::pool_load_succeeded`, `FetchSeams::force_pool_get_drawers_error`); `EstateCoordinator::plan_and_fetch_union_best(handle, request, now)`, `last_recall_read_counts(handle)` | SPEC 4.38.0 "Plan, fetch, compute, select": the needs table, the techniques and their proposal masks, the read-count contract, the fetch cache (key, two records, 30 s, the generation), the by-door selector. `SpanRerankStage.score(head:queryVector:rows:)` / `span_rerank::score(head, query_vector, rows)`: the span stage's arithmetic over rows already read |
| Union-best pool ceiling (4.61.0) | internal: `GeniusLocusKit.recallPoolCeiling` (65,536), `RecallPoolAdmission` (`admit(locus:graph:bm25:hamming:dense:ceiling:)`, `admits(_:)`, `admittedCount`, `dropped`, `logLine`), `GeniusLocusKit.buildRecallPool(locusSlice:graphHits:bm25Hits:vectorHits:denseHits:proposedBM25:proposedVector:frontierK:ceiling:)` (admits the lexical and Hamming lists before their caps, 4.66.0), `RecallFetched.poolCeilingDropped`; `RecallCandidateBuffer` is sized to the admitted count | `recall_plan::RECALL_POOL_CEILING` (`pub const`, 65,536), `recall_pool::{RecallPoolAdmission, admit_recall_pool}` (`admits`, `admitted_count`, `dropped`, `log_line`), `RecallFetched::pool_ceiling_dropped` | SPEC 4.64.0 § The Ranker, Rows: one slot per distinct proposal up to the denial-of-service ceiling; the drop at it walks locus, graph, bm25, hamming, dense (score lanes by score descending, ties by id) and logs one identical line in both ports |
| Keyword-only reindex (4.61.0) | `GeniusLocusKit.reindexKeywords(handle:) async throws -> CorpusContentEngine.KeywordReindexReport?` (nil: no corpus registered); CLI `mootx01 reindex --lane keyword [--db]` (`ReindexCommand`) | `EstateCoordinator::reindex_keywords(&self, &EstateHandle) -> Result<Option<corpus_kit::KeywordReindexReport>, VerbDispatchError>`; CLI `mootx01 reindex --lane keyword [--db]` (`commands::reindex`) | SPEC 4.64.0 § Keyword-only reindex; CORPUSKIT_SPEC B-27. Bumps the recall generation (a cached fetch never outlives the write) |
| `RecallWeights` | `RecallWeights` | `recall::RecallWeights` | 7 fields; `uniform` → `UNIFORM` constant |
| `RecallPlan` | `RecallPlan` | `recall::RecallPlan` | `effectiveMode` → `effective_mode`; `frontierK` → `frontier_k` |
| `RecallHit` | `RecallHit` | `recall::RecallHit` | `drawer: Drawer?` → `drawer: Option<Drawer>`; `sources: Set<RecallEvidencePath>` → `sources: Vec<RecallEvidencePath>`; `spanHit: SpanRerankHit?` → `span_hit: Option<SpanRerankHit>` (2.21.0: best span index, `bestSpanStart`/`bestSpanEnd` word bounds and cosine when the span rerank stage scored the hit; nil otherwise; 3.2.0 adds `bm25Rank` / `bm25_rank`, the item's 1-based lexical rank in the head the stage read) |
| Span text accessor | `RecallHit.spanText() -> String?`, `SpanText.cut(content:startWord:endWord:contentVersion:) -> String?` | `recall::RecallHit::span_text(&self) -> Option<&str>`, `span_content_version::span_text<'a>(content: &'a str, start_word: usize, end_word: usize, content_version: &str) -> Option<&'a str>` | The span's verbatim text, cut at CorpusKit's UTF-8 word ranges and widened to whole grapheme clusters; nil/None when the version is empty or stale, or the bounds are empty or outside the word list (SPEC § Rust parity stage map, the unionBest span rerank paragraph; S-493 item 3, S-495) |
| `SpanRerankEncoding` / `SpanVectorReading` | `SpanRerankEncoding`, `SpanVectorReading` (protocols) | `span_rerank::SpanRerankEncoding`, `span_rerank::SpanVectorReading` (traits) | 2.21.0 seams the lifecycle registers: `modelID` + `encodeQuery(_:) async throws -> [Float]` → `model_id()` + `encode_query(&str) -> Result<Vec<f32>, SpanRerankError>`; `spanVectors(itemIDs:modelID:) async throws -> [String: [SpanRerankVector]]` → `span_vectors(&[String], &str) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError>` |
| `SpanRerankVector` / `SpanRerankInput` / `SpanRerankHit` | same | `span_rerank::{SpanRerankVector, SpanRerankInput, SpanRerankHit}` | 2.21.0 value types: `index: UInt32, int8: [Int8], scale: Float, startWord, endWord` → `index: u32, int8: Vec<i8>, scale: f32, start_word, end_word`; `itemID, bm25Rank` → `item_id, bm25_rank`; `itemID, bestSpanIndex: UInt32, bestSpanStart, bestSpanEnd, cosine: Float, bm25Rank: Int` → snake_case twins (3.2.0 adds `bm25Rank` / `bm25_rank`); `contentVersion: String` on `SpanRerankVector` and `SpanRerankHit` (Swift init parameter, default `""`, last) → `content_version: String` on both: the best span row's content version, copied onto the hit by the stage (adding the Rust field breaks struct literals of either type; none exist outside the zone); Swift `SpanRerankHit` is also `Codable` (synthesized: the seven stored properties, keyed by their Swift names), so a decoded copy of a finite-cosine hit equals the original; a NaN or infinite `cosine` follows the encoder's non-conforming float strategy, with no special case: `JSONEncoder`'s default (`.throw`) throws `EncodingError.invalidValue`, and `.convertToString` writes the configured string. The Rust twin derives no `Serialize`/`Deserialize` (S-511: Rust needs nothing) |
| `SpanRerankStage` constants | `SpanRerankStage.lexicalDepth` (1000), `.defaultEncoderHead` (30) | `span_rerank::{LEXICAL_DEPTH, DEFAULT_ENCODER_HEAD}` | 2.21.0; 4.25.0 `rrfK` / `RRF_K`, `fuse` and `FusedLexicalEntry` removed with the fusion |
| `RecallShape` additions | 4.25.0 `formula: String?` / `formula: Option<String>`, `formulaParameters: [String: Float]` / `formula_parameters`, `resolvedFormula` / `resolved_formula`, Rust `with_formula`, `with_formula_parameters` (Codable-additive); `RecallShape.defaultWeight(for:)`, `SignalKey.encoder` (`signal:encoder`), `DenseSignal.encoder` (`dense:minilm-l6-v2-w60`), `DenseSignal.key(forModelID:)`; `DenseSignal.randomIndexing`, `DenseSignal.lsa` and `.all` (those two) in every build, no compile condition; NMF, PPMI and FDC are retired techniques (SPEC § ExternalCorpus hybrid recall, Embedding-provider selection; SPEC 3.32.0): no `ppmi`, `nmf` or `fdc` dense-signal key exists and none is selectable in either port, and no `MOOTX01_DENSE_FAMILIES` condition exists | `RecallShape::default_weight`, `::weight_or_default`, `SIGNAL_ENCODER`, `DENSE_ENCODER`, `dense_key_for_model`; `DENSE_RANDOM_INDEXING`, `DENSE_LSA` and `DENSE_SIGNALS` in every build; NMF, PPMI and FDC are retired: no `DENSE_PPMI`, `DENSE_NMF` or `DENSE_FDC` and no `dense-families` feature | 2.21.0; `weight(for:)` / `weight` fall back to the default (0 for `signal:vector`, 1.0 otherwise) |
| `GLKRecallRequest` | `GLKRecallRequest` | `recall::GLKRecallRequest` | All five behaviour-selecting parameters (`mode`, `scoring`, `limit`, `fallback`, `origin`) are required constructor arguments in both ports: no defaults, no overriding builders. The nil-defaulted optionals (`queryText`/`query_text`, `traceLimit`/`trace_limit`, `recallShape`/`recall_shape`, `frontierK`/`frontier_k`, `anomalousFilter`/`anomalous_filter`) stay optional and are set via defaulted init params (Swift) or chained builder methods (Rust). Optional `recallShape`/`recall_shape` carries the signed per-lane fusion steering. Optional `frontierK`/`frontier_k` is a per-call candidate-pool depth override with highest precedence (request > shape > engine formula), clamped to `[64, 256]`; `nil`/`None` defers to shape or engine. Optional `anomalousFilter`/`anomalous_filter` (Swift `Bool?` / Rust `Option<bool>`) is an admission gate applied BEFORE scoring: `nil` = passthrough, `true` = anomalous-only, `false` = exclude-anomalous (§11.18). Rust builder: `with_anomalous_filter(filter: bool) -> Self`. `subSpanScoring`/`sub_span_scoring` (Swift `GLKSubSpanScoring` `.off`/`.on`, Rust `GLKSubSpanScoring::{Off, On}`) switches the unionBest step 5.8 sub-span dense refinement; the request default is `.off`/`Off` (Swift defaulted init param, Rust `new()`), every internal caller sets it explicitly, and the ARIA surface does not expose it. Rust builder: `with_sub_span_scoring(GLKSubSpanScoring) -> Self`. `rerankDirective`/`rerank_directive` (3.17.0; Swift `RerankDirective?` defaulted to nil, Rust `Option<RerankDirective>` set by `with_rerank_directive`) is the cross-encoder directive (`CROSSENCODER_INTERFACE.md`); nil and `bypass` are byte-identical to no field. |
| `RecallShape` | `RecallShape` | `recall::RecallShape` | Signed per-lane fusion weights (`laneWeights`/`lane_weights`, keys `locus`/`bm25`/`hamming`, the aggregate `dense`, `dense:<encoder modelID>` for the span stage and `dense:<modelID>` per held whole-record signal with `antiSimilarLanes` and `floatMetric`, all compiled in every build of both ports, PLUS the matrix/graph/preference columns `fieldFit`/`coOccurrence`/`temporal`/`graph`/`preference`, PLUS the `signal:*` column-budget keys `signal:locus`/`signal:bm25`/`signal:vector`/`signal:fieldFit`/`signal:matrix`/`signal:graph`/`signal:preference`/`signal:agreement` (`SignalKey.*` / `SIGNAL_*`; 0 excludes the column AND redistributes its budget via `RecallSignalBudget`); missing key ⇒ 1.0) + `antiSimilarLanes`/`anti_similar_lanes` (dense lane keys that invert objective to FARTHEST) + optional clamped `frontierK`/`frontier_k`. `w>0` forward, `w==0` exclude, `w<0` suppress (demote). Steers the Hybrid + CorpusOnly RRF lanes AND the UnionBest lane (per-signal `dense:<modelID>` weights steer the dense consensus fold; `locus`/`bm25`/`hamming`/`dense` AND the five matrix/graph/preference keys steer the UnionBest `.matrixAware` weighted columns: the matrix keys are a no-op under `.raw`/`.rrf`, where those columns are dark). A `dense:<modelID>` key in `antiSimilarLanes` queries CorpusKit `floatFarthestPerSignal` for that lane: the dissimilar candidates become its voters (DISTINCT from a negative weight; the two compose). nil/absent ⇒ uniform nearest fusion |
| `GLKRecallResult` | `GLKRecallResult` | `recall::GLKRecallResult` | `.drawers()` convenience accessor; `withheldBySensitivity`/`withheld_by_sensitivity` is the count of primary rows excluded only by LocusKit's default sensitivity ceiling (zero when the request contains an explicit sensitivity filter; excluded rows never cross the LocusKit boundary); `degradedStages`/`degraded_stages` carries named stage failures, incl. the four `locus.*` recall internal-read stages merged from `RecallStream` (SPEC § degradedStages); `queryLatticeAnchor`/`query_lattice_anchor`: pre-computed §8.3 anchor, derived exactly once in the recall director (M4 single-derivation; `nil`/`None` for locusOnly and unanchorable queries) `crossEncoder`/`cross_encoder` (3.17.0; `CrossEncoderReport?` / `Option<CrossEncoderReport>`) reports what the cross-encoder stage did, nil when the request carried no directive; Swift `replacing(request:hits:degradedStages:withheldBySensitivity:crossEncoder:)`. |
| `FederatedRecallResult` | `FederatedRecallResult` | `coordinator::FederatedRecallResult` | `withheldBySensitivity`/`withheld_by_sensitivity` counts only primary candidates from the one source estate whose active grant, content level, and scope authorized the request, then applies the caller frame's default sensitivity ceiling; it never counts another or unauthorized estate. |
| `VagueRecallResult` | `VagueRecallResult` | `brain::consolidation_cycle::VagueRecallResult` | `withheldBySensitivity`/`withheld_by_sensitivity` counts only hop-1 primary vague candidates excluded by vague recall's default elevated sensitivity ceiling; hop-2 hydrated constituents do not contribute. |
| `RecallUnionProfile` | `RecallUnionProfile` | `recall::RecallUnionProfile` | 6 fields; `ZERO` constant |
| `RecallLane` | `RecallLane` (`RecallLane.swift`) | `recall::RecallLane` | cases `corpus`, `vector`, `matrix` with the raw names; Rust adds `raw_value()` (Swift `rawValue`). Carried by `RecallLaneUnavailable`. |

**Coordinator entry point:**

| Swift | Rust |
|---|---|
| `func recall(_ handle: EstateHandle, _ request: GLKRecallRequest, now: Date) async throws -> GLKRecallResult` | `fn recall_scored(&self, handle: &EstateHandle, request: GLKRecallRequest, now: i64) -> Result<GLKRecallResult, VerbDispatchError>` |
| `func recall(_ handle: EstateHandle, _ request: GLKRecallRequest) async throws -> GLKRecallResult` (reads `Date()` once and delegates; serves `RecipeEstateReads` until it takes `now`) | none (`recall_scored` always takes `now`) |

**Recall drop semantics (frame-faithful: GLK SPEC B-16):** the corpus/vector
hydration join honors the recall frame's state filter on BOTH ports. A
BM25/vector candidate the frame excludes (withdrawn under the default
`.currentlyBelieve`; tombstoned always) is DROPPED (never surfaced as a
`RecallHit` with `drawer == nil`) and SURFACES under a `.usedToBelieve` frame.
Rust derives the hydration `drawer_index` from a frame-filtered
`estate.recall(frame)` scan (`.filter(drawer_index.contains_key)`); Swift builds
the equivalent index via the LocusKit frame-aware by-id load
`getDrawers(ids:matchingFrame:hydrationLevel:)`. The drop is gated on by-id load
success so a not-yet-joined active drawer is degraded, not dropped.

**Scoring notes:**

The Rust `recall_scored` implements the locusOnly, hybrid, and matrixAware
scoring pipelines. The BM25 and vector sub-lanes read the estate's registered
Corpus through `bm25_top_k_by_source` / `bm25_top_k_by_source_within` for the
lexical lane and the scoped binary nearest read for the vector lane. Two paths
issue those reads: the `Hybrid` mode routes to
`recall_scored_multi_lane` (`coordinator/recall_scored_multi_lane.rs`, BM25 depth `plan.frontier_k`),
and `CorpusOnly` does too when a Corpus is registered; with no Corpus, `CorpusOnly` routes to
`recall_scored_corpus_only_without_corpus` (refused under `FailClosed`; the LocusOnly recall under a LocusOnly plan
under `AllowDegraded`). The `UnionBest` mode routes to the fetch stage `recall_fetch::run`
(`rust/src/recall_fetch/run.rs`, BM25 depth `span_rerank::LEXICAL_DEPTH`). With no Corpus, the BM25 and vector lane
lists of `Hybrid` and `UnionBest` are empty. A failed BM25 read returns `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)` with verb `recall` and names no degraded stage.

**`.rrf` scoring:** `score = 1 / (k + rank + 1)`, `k = 60`, tie-break by
`id` ascending. Matches Swift exactly.

**`.matrixAware` scoring (UnionBest mode):** Full Swift-parity weighted
pipeline. Consumes the registered `MatrixTier`
for the estate. Steps: query_coords from top locus candidate bitmap fields
(adjective, operational, provenance); fieldFit via `MatrixTier::field_fit`
(`MatrixTier::correlation()` per bit the candidate shares with the anchor);
coOccurrence and temporal via `MatrixTier` lookups; all columns
min-max normalised (NaN→0, all-zero→0.0, uniform→0.5, varying→min-max);
`RecallUnionProfile::compute()` → adaptive weights via `RecallWeights::adaptive()`;
final score formula matches Swift step 9, with every weight read from the
`RecallSignalBudget` resolved at step 8.5 (locus+bm25+vector+dense+fieldFit+
matrix*(coOccurrence+temporal)*0.5+graph+preference+
budget.agreement*0.05*popcount(sourceMask)/5).
No tier registered → all matrix columns zero (documented fallback matching Swift).
Parity is confirmed: a seeded tier produces an order different from RRF; the
no-tier fallback zeroes all matrix columns; the dense column is consumed.

**AriaMcpKit memory search:**

The AriaMcpKit Rust memory search (`execute_memory_search`,
`v2/core_memory.rs`) calls the estate adapter's `search_memories`
(`v2/estate_memory.rs`), which resolves the scoring by the front-door
precedence (explicit `door` > explicit `scoring` > the estate manifest's
per-corpus scoring > `matrixAware`), builds a `GLKRecallRequest` in
`UnionBest` mode with that scoring, and runs it through
`EstateCoordinator::recall_scored`.

---

## Swift/Rust Concordance: grant access-control surface

The grant subsystem is present in the Rust port. The Rust types live in
`packages/kits/GeniusLocusKit/rust/src/grants/` and are re-exported from
the crate root. The Swift originals are in
`Sources/GeniusLocusKit/Grants/`.

### Core grant types

| Swift type | Rust type | Rust module | Notes |
|---|---|---|---|
| `GrantScope` | `GrantScope` | `grants::grant` | 5 variants; `signing_token()` byte-identical to Swift `signingToken` |
| `GrantLifetime` | `GrantLifetime` | `grants::grant` | 3 variants; `Permanent`, `Until(f64)` (Unix seconds; the `until:` token is reference-date seconds, SPEC I-9c), `DecayWindow { seconds: i64 }` |
| `CustodyMode` | `CustodyMode` | `grants::grant` | 4 variants; Rust `DecayDerived` carries same 4 fields as Swift; `TimeAging(DecayPolicy)` is mode 4: `DecayPolicy { half_life_seconds: i64, started_at: f64, floor: i64 }` (`started_at` Unix seconds; the `start:` token is reference-date seconds), `effective_level()` bit-identical to Swift `effectiveLevel` |
| `ReSharePermission` | `ReSharePermission` | `grants::grant` | 3 variants; `signing_token()` byte-identical |
| `DriftRate` | `DriftRate` | `grants::grant` | 3 variants: `Slow`, `Moderate`, `Fast` |
| `GrantOptions` | `GrantOptions` | `grants::grant` | All 6 fields present; field naming snake_case |
| `Grant` | `Grant` | `grants::grant` | `issued_at: f64` Unix seconds in memory; `canonical_payload` / `signing_payload` write it as Apple reference-date seconds (Swift `timeIntervalSinceReferenceDate`), so the signing payload is byte-identical to Swift's (SPEC I-9c). `Grant::stored_instant(unix) -> f64` ↔ Swift `Grant.storedInstant(_:) -> Date`: the whole millisecond the grant store keeps for an instant; `issueGrant` takes `issuedAt`, `until` and the time-aging start to it before it signs; `issue_grant` issues at the same instants and signs with the estate's identity key loaded from LocusKit (R-22, R-219) |
| `IssueGrantResult` | `IssueGrantResult` | `grants::grant` | `scopeKey: Data?` → `scope_key: Option<Vec<u8>>`; Debug manually implemented: `scope_key` field is redacted as `"<REDACTED>"` |
| `StoredGrant` | `StoredGrant` | `grants::grant` | `revokedAt: Date?` → `revoked_at: Option<f64>` Unix seconds |
| `GrantError` | `GrantError` | `grants::grant` | Swift's cases other than `legacyWireForm` and `unconvertedWireForm` have matching Rust variants; Swift `legacyWireForm(column:)` is Rust `GrantStoreError::LegacyWireForm` and `unconvertedWireForm(id:column:)` is `GrantStoreError::UnconvertedWireForm` (R-42); Rust adds `StorageFailure(String)` for a store or audit-write failure, which Swift rethrows as the store's own error; Rust adds `SigningKeyUnavailable(String)` for a signing request with no identity key loaded (R-219), where Swift throws `GeniusLocusKitError.invalidManifest(key: ed25519_private_key_wrapped, detail:)` with the same text; Rust adds `CounterExhausted` for a refused audit stamp, where Swift throws `GeniusLocusKitError.counterExhausted` |

### Crypto primitive concordance

| Swift | Rust | Notes |
|---|---|---|
| `SubstrateKernel.SHA256.hash([UInt8])` | `substrate_kernel::sha256::hash(&[u8]) -> [u8;32]` | FIPS 180-4, in-repo, no CryptoKit |
| `SubstrateKernel.GrantHKDF.deriveKey(inputKeyMaterial:salt:info:outputByteCount:)` | `substrate_kernel::hkdf::derive_key(ikm:&[u8], salt:&str, info:&[u8], output_byte_count:usize)` | RFC 5869 HKDF-SHA256, in-repo |
| Fixed salt `"mootx01.grant.scope-key.v1"` | Same literal (`GRANT_SALT` constant) | Used for all grant scope-key and session-key derivations |
| `LagrangeDecayKey.key(fromSecret:) -> [UInt8]` | `LagrangeDecayKey::key_from_secret(secret: &DecayFieldElement) -> [u8;32]` | SHA-256 of the GF(p) secret's big-endian bytes |
| `LagrangeDecayKey.reconstruct(threshold:provider:now:) -> [UInt8]` | `LagrangeDecayKey::reconstruct(threshold:usize, provider:&dyn DecayShareProvider, now:f64) -> Result<[u8;32], GrantError>` | Lagrange at x=0 over GF(2^256-189); byte-identical |
| `LagrangeDecayKey.interpolateConstantTerm(points:) -> DecayFieldElement` | `LagrangeDecayKey::interpolate_constant_term(points:&[DecaySharePoint]) -> DecayFieldElement` | Schoolbook 4×4-limb GF(p) multiply, Fermat inverse |

### GF(p) field arithmetic concordance

Prime `p = 2^256 − 189` (largest prime below 2^256).
Limb layout: little-endian `[u64; 4]`, `limbs[0]` least significant.

| Swift | Rust | Notes |
|---|---|---|
| `DecayFieldElement` | `DecayFieldElement` | Identical limb layout and prime |
| `init(reducingBigEndian:)` | `DecayFieldElement::from_big_endian(&[u8])` | 32-byte BE input, reduces mod p |
| `bigEndianBytes()` | `DecayFieldElement::to_big_endian() -> [u8;32]` | 32 bytes, big-endian |
| `adding(_:)` | `add(&self, other: &DecayFieldElement)` | Carry-fold via 189 |
| `subtracting(_:)` | `sub(&self, other: &DecayFieldElement)` | Borrows p when needed |
| `negated()` | `neg(&self)` | `0 - self` |
| `multiplying(_:)` | `mul(&self, other: &DecayFieldElement)` | Schoolbook 4×4-limb, 8-limb product, then reduce |
| `inverse()` | `inv(&self)` | Fermat: `a^(p-2)` via 256-bit square-and-multiply |
| `DecaySharePoint` | `DecaySharePoint` | `x: DecayFieldElement`, `y: DecayFieldElement` |
| `ReferenceDecayShareProvider` | `ReferenceDecayShareProvider` | Seeded from SHA-256 coefficient derivation, same Horner evaluation |

### ScopeKeyVault / GrantStore concordance

| Swift | Rust | Notes |
|---|---|---|
| `ScopeKeyVault` actor | `ScopeKeyVault` struct | No async in Rust; coordinator serialises access; mediated keys stored as `Zeroizing<[u8;32]>`: zeroed on drop and revoke |
| `issue(grant:identityKeyRawBytes:[UInt8])` | `issue(grant:&Grant, identity_key_raw:&[u8]) -> Result<Option<Vec<u8>>, GrantError>` | Same 3-mode dispatch |
| `access(grant:now:)` | `access(grant:&Grant, now:f64) -> Result<Vec<u8>, GrantError>` | Session-key HKDF; `now` used for expiry only: NOT included in session info bytes |
| `revoke(grantID:)` | `revoke(grant_id:Uuid)` | Drops mediated key (Zeroizing ensures zero on remove), inserts into revoked set |
| `holdsScopeKey(for:)` | `holds_scope_key(id:Uuid) -> bool` | |
| `GrantStore` actor | `GrantStore` struct | Both ports persist through a PersistenceKit `Storage` (`GrantStore::new(storage: Arc<dyn Storage>) -> Result<Self, GrantStoreError>`) |
| `insert(_:)` | `insert(&self, grant:&Grant) -> Result<(), GrantStoreError>` | |
| `get(id:)` | `get(&self, id:Uuid) -> Result<Option<StoredGrant>, GrantStoreError>` | |
| `exists(id:) async throws -> Bool` | `exists(&self, id:Uuid) -> Result<bool, GrantStoreError>` | A SQL count keyed on the id; decodes no column (SPEC § Grant revocation order) |
| `@discardableResult revoke(id:at:) async throws -> Bool` | `revoke_at_unix(&self, id:Uuid, now_unix:f64) -> Result<bool, GrantStoreError>`; `revoke(&self, id:Uuid, now_iso8601:&str) -> Result<bool, GrantStoreError>` | Both write a native timestamp where `revoked_at` is NULL, so a second revoke keeps the first, and return whether they wrote (`false`: absent or already revoked); `revoke` refuses text the codec does not read (`InvalidRevocationTime`) |
| `active(at:)` | `active(&self, now:f64) -> Result<Vec<StoredGrant>, GrantStoreError>` | |

### HKDF info-string format (cross-port byte-identity requirement)

These exact UTF-8 strings are the HKDF `info` parameter for each derivation.
Any deviation produces a completely different key. Both Swift and Rust use
uppercase hyphenated UUID strings (`UUID.uuidString` / `.to_string().to_uppercase()`).

| Derivation | info bytes | Swift source |
|---|---|---|
| Mode-1 scope key (mediated) | `"scope\|{grantID.uuidString}"` | `ScopeKeyVault.info(grantID:grantee:nil)` |
| Mode-2 scope key (handed-over) | `"scope\|{grantID.uuidString}\|{granteeEstateID.uuidString}"` | `ScopeKeyVault.info(grantID:grantee:granteeEstateID)` |
| Session key (mode-1 access) | `"session\|{grant.id.uuidString}"` | `ScopeKeyVault.access(grant:now:)` info line |

**Mode-3 seed:** `Data(identityKeyRawBytes) + Data(grant.id.uuidString.utf8)` (68 bytes for a 32-byte key + 36-char UUID string). Passed **directly** to `ReferenceDecayShareProvider`: NOT hashed. The provider hashes it internally when deriving coefficients.

**`EstateEncryptionConfig` (PersistenceKit):** Debug manually implemented, `key` field is redacted as `"<REDACTED>"`. Protects against accidental key exposure in log output.

### EstateCoordinator grant entry points

| Swift | Rust |
|---|---|
| `func issueGrant(_ handle: EstateHandle, _ options: GrantOptions, now: Date) async throws -> IssueGrantResult` | `fn issue_grant(&mut self, handle:&EstateHandle, options:GrantOptions, now:f64) -> Result<IssueGrantResult, GrantError>` |
| `func revokeGrant(_ handle: EstateHandle, grantID: UUID, now: Date) async throws` | `fn revoke_grant(&mut self, handle:&EstateHandle, grant_id:Uuid, now:f64) -> Result<(), GrantError>` |
| `func grantStore(for handle: EstateHandle) async -> GrantStore?` | `fn grant_store(&self, handle:&EstateHandle) -> Option<&GrantStore>` |
| `func scopeVault(for handle: EstateHandle) async -> ScopeKeyVault?` | `fn scope_vault(&self, handle:&EstateHandle) -> Option<&ScopeKeyVault>` |

**Signing key (R-219):** Both ports sign. `issue_grant` loads the estate's identity key
from LocusKit (Rust `Estate::signing_key`; Swift `Estate.signingKey()`), signs
`Grant::canonical_payload`, and derives the scope keys from the same seed; Rust zeroizes
the seed after use. Signing needs a federating open. With no key loaded (the estate is not
federating, the key is absent, or it does not match the manifest) the call throws: Swift
`GeniusLocusKitError.invalidManifest(key: ed25519_private_key_wrapped, detail:)`, Rust
`GrantError::SigningKeyUnavailable(String)` carrying LocusKit's error text.

Recorded divergence (notes only): Swift verifies a grant against the public half of the
loaded private key; Rust verifies against the manifest's `ed25519_public_key`.

**Conformance gate:** `tests/grants_parity.rs` verifies bit-identical output for
GF(p) reconstruction, HKDF scope-key derivation, coordinator grant round-trips,
and Swift-pinned cross-port vectors.

Cross-port byte-identity vector inputs: `IKM=[0xAB;32]`, grant UUID
`12345678-1234-1234-1234-123456789ABC`, grantee UUID
`ABCDEF01-2345-6789-ABCD-EF0123456789`.

| Derivation | info / seed | Expected (hex) |
|---|---|---|
| Mode-1 scope key | `scope\|12345678-1234-1234-1234-123456789ABC` | `fd23318310153a0ce2d588d1d226a612b45eec75e50d71515472eb333075d8e8` |
| Mode-2 scope key | `scope\|12345678-...\|ABCDEF01-...` | `59daa03098c8d321ce970692bc4039c79f760a087c4c3746baac70bf098f4b8a` |
| Mode-3 scope key | seed=IKM++"12345678-...", NO SHA-256 | `910badf250681ddcd0be0c4e07126ad611d0658417f8b6ff2e1799552a1cc62b` |
| Session key | `session\|12345678-1234-1234-1234-123456789ABC` | `23d5883ce49e29115fd6ab209aeb1253d2863d8beff92308dce93952b4317d94` |

Cross-port byte-identity holds for all three custody modes and the session key.
The session key is invariant with respect to `now` (the timestamp does not
appear in the HKDF info string).

---

## Swift/Rust Concordance: `.nodeTreeNative` recall mode + `GLKNodeTopologyProvider` seam

The `GLKNodeTopologyProvider` protocol/trait, `registerNodeTopology`, the fifth
`GLKRecallMode` case, and the read-once-freeze seam in `recallTunnels` are
present in both ports.

### Asymmetry declaration

The Swift protocol is `async` (actor-friendly); the Rust trait is synchronous
(no async runtime in the Rust port). This asymmetry is sanctioned per the
NeuronKit policy-store precedent. Conformance is proved by edge-output equality
against a canonical fixed-edge test double: the call-shape difference does not
affect result correctness.

### `GLKNodeTopologyProvider` protocol / trait

The Swift protocol is async; the Rust trait is synchronous.

| Swift | Rust | Notes |
|---|---|---|
| `public protocol GLKNodeTopologyProvider: Sendable` | `pub trait NodeTopologyProvider: Send + Sync` | Swift async, Rust sync; GLK prefix resolves LocusKit naming collision |
| `func parentID(of nodeID: String) async -> String?` | `fn parent_id(&self, node_id: &str) -> Option<String>` | Non-recall use only: NOT called inside any deterministic recall path |
| `func childIDs(of nodeID: String) async -> [String]` | `fn child_ids(&self, node_id: &str) -> Vec<String>` | Non-recall use only: NOT called inside any deterministic recall path |
| `func treeEdges(scope: [String]?) async -> [(parent: String, child: String)]` | `fn tree_edges(&self, scope: Option<&[String]>) -> Vec<(String, String)>` | Called EXACTLY ONCE per `recallTunnels` call, result frozen |

**Boundary invariant (LOCKED):** The protocol/trait declares EXACTLY these
3 methods. No content accessor will ever be added. Node content routes through
CorpusKit, not this seam.

**Induced edge contract (LOCKED):** A pair `(parent, child)` is included in
`treeEdges(scope:)` if and only if BOTH parent and child are members of `scope`.
When `scope == nil` (Swift) / `scope == None` (Rust), the full forest is returned.

### Test doubles

| Swift | Rust | Purpose |
|---|---|---|
| `InstrumentedTopologyProvider` | `MemoryTopologyProvider` | Fixed-edge in-memory test double; canonical conformance |

The canonical test tree used by both ports:

```
root → A, root → B, A → C, B → D
```

Induced scope `{root, A, C}` → edges `{root→A, A→C}` only (B∉scope).

### `registerNodeTopology`: registration seam

```swift
// Swift (GeniusLocusKit actor extension)
func registerNodeTopology(_ provider: any GLKNodeTopologyProvider, for handle: EstateHandle)
```

```rust
// Rust (EstateCoordinator)
pub fn register_node_topology(
    &mut self,
    handle: &EstateHandle,
    provider: Arc<dyn NodeTopologyProvider>,
)
// Stored in coordinator.node_topology_providers: HashMap<EstateHandle, Arc<dyn NodeTopologyProvider>> (Rust retains the unprefixed trait name).
// Dropped on close. recall_tunnels reads tree_edges(None) EXACTLY ONCE, keeps
// the edges whose child is a room or chest of the queried wing by tree
// position (G5), and unions them as containment edges with stored tunnel edges.
```

**Rust parity status:** `register_node_topology` is wired to `EstateCoordinator`.
The `node_topology_providers` map is a field parallel to
`corpus_kits` / `vector_stores`; it is initialised empty in `new()` and dropped in
`close()`. `recall_tunnels` performs the read-once-freeze, the G5 wing filter and
the union identical to the Swift `recallTunnels(_:wing:)`; it reads the wing's
rooms and chests from the coordinator's NodeStore for the handle (`root_node`,
`child_nodes`), the twins of the Swift `NodeStore.rootNode` / `childNodes(parentId:)`
reads. Synthetic containment tunnel `filed_at` uses
`i64::MIN` (Rust parity of Swift `Date.distantPast`).

### `SubstrateNodeTopologyProvider`: auto-registered default adapter

| Swift | Rust |
|---|---|
| `public final class SubstrateNodeTopologyProvider: GLKNodeTopologyProvider, @unchecked Sendable` | `pub struct SubstrateNodeTopologyProvider` (implements `NodeTopologyProvider`) |

The substrate-native adapter (the node-integrity contract §10) bridges LocusKit's `NodeStore`
(UUID ids, async throws / `Result`) to `GLKNodeTopologyProvider` (String ids,
infallible). It constructs a separate read-only `NodeStore` from the estate's
`Storage` instance: the same database, different handle. All operations are
read-only; the adapter never writes to the nodes table.

**Auto-registration:** `EstateCoordinator.open` (Swift) and `Coordinator::open`
(Rust) automatically create and register a `SubstrateNodeTopologyProvider` for
every opened estate. Host callers of `.nodeTreeNative` recall mode get
substrate-native topology without supplying a provider.

**String↔UUID boundary:** incoming String ids are parsed to UUID; outgoing
UUIDs are formatted via `.uuidString` / `.to_string()`. Invalid strings return
`nil` / `None` / empty (the protocol is non-throwing).

**Tree walk:** BFS from root, collecting all active parent→child pairs. The
tree is fixed-depth (max depth 2: estate→wing→room per I-NT-2), so the walk
is bounded.

### `registerGraphCache` / `registerPreferenceStore`: recall-scoring seam

```swift
// Swift (GeniusLocusKit actor extension)
func registerGraphCache(_ cache: some GraphCache, for handle: EstateHandle)
func registerPreferenceStore(_ store: some PreferenceStore, for handle: EstateHandle)

protocol GraphCache: Sendable      { func graphScore(for drawerID: String) -> Float }
protocol PreferenceStore: Sendable { func preferenceScore(for drawerID: String) -> Float }
```

```rust
// Rust (EstateCoordinator + recall.rs traits)
pub trait GraphCache: Send + Sync      { fn graph_score(&self, drawer_id: &str) -> f32; }
pub trait PreferenceStore: Send + Sync { fn preference_score(&self, drawer_id: &str) -> f32; }

pub fn register_graph_cache(
    &mut self, handle: &EstateHandle, cache: Arc<dyn GraphCache>,
)
pub fn register_preference_store(
    &mut self, handle: &EstateHandle, store: Arc<dyn PreferenceStore>,
)
pub fn graph_cache(&self, handle: &EstateHandle) -> Option<&Arc<dyn GraphCache>>
// graph_cache: the cache registered for handle, None when none is; no Swift twin; read by
// NeuronKit's governor tests to check the graph-centrality duty registered one.
// Stored in coordinator.graph_caches / preference_stores:
//   HashMap<EstateHandle, Arc<dyn GraphCache | PreferenceStore>>.
// Initialised empty in new(), dropped on close(). The unionBest .matrixAware
// score loop reads them per candidate (col_graph[i] / col_preference[i]); both
// columns share the weights.graph budget slice (Swift parity). Absent ⇒ 0.0.
```

**Rust parity status:** the recall-CONSUMPTION surface is wired in both ports
(closing the recall-shape contract D-4). Trait,
registration, per-candidate lookup, and live `RecallScoreVector` columns mirror
Swift exactly. A constant cache (0.8 / 0.9) normalizes to `0.5` cross-port
(`recall_shape_matrix_steer_parity.rs` / `RecallShapeMatrixSteerTests.swift`).
The cache PRODUCERS (dreaming-cycle graph-centrality; Bradley-Terry preference
training) are absent in BOTH ports: separate future work.

### `GLKRecallMode.nodeTreeNative`: 5th case

| Swift raw value | Rust variant | Notes |
|---|---|---|
| `"nodeTreeNative"` | `GLKRecallMode::NodeTreeNative` | 5th case; `raw_value()` → `"nodeTreeNative"` |

**Behaviour:** `.nodeTreeNative` delegates to the `locusOnly` recall lane for
drawer retrieval. Tree-edge injection happens separately in `recallTunnels`
(the structural-lens path), not in the scored recall path. This preserves
B-1 layer discipline: CognitionKit recipes call `recallTunnels` and receive
the enriched edge set without importing `GLKNodeTopologyProvider`.

### Read-once-freeze in `recallTunnels`

`GeniusLocusKit.recallTunnels(_ handle:, wing:)` calls `provider.treeEdges(scope: nil)`
EXACTLY ONCE at the top of the method. The result is frozen into a local constant
before the estate tunnel read begins. No provider method is called again during
this `recallTunnels` call or by any consumer of the returned array.

**G5: Wing-scoped topology privacy:** After freezing the
full edge forest, the method retains only edges whose child is, by position in the
estate's own node tree, an active room of the requested `wing` (depth 2) or an active
chest under such a room (depth 3). The set is read from the estate's NodeStore: the
active root, its active children (the wings), the one whose display name is `wing`,
then that wing's rooms and their chests. The exclusion is structural: the root and
every wing node are never in the set, so root→wing edges are excluded by tree position
whatever the display names are (a wing named like the estate root keeps only its own
edges), and ids that are not nodes of the estate are excluded too. The provider's
edges are filtered, never trusted for shape, so a provider forest without the estate
root, or with several roots, is filtered the same way. This prevents foreign-wing node
IDs from appearing in another wing's tunnel stream. The NodeStore reads are separate
from the provider: G1 (treeEdges called exactly once) remains satisfied. Both ports
(Swift `recallTunnels`, Rust `recall_tunnels_with_ceiling`).

When no provider is registered, the method returns only stored tunnels:
identical to pre-`.nodeTreeNative` behaviour. The no-provider path is the
zero-cost baseline.

### Synthetic containment tunnel shape

Tree edges are surfaced as `Tunnel` values with:

| Field | Value |
|---|---|
| `id` | `"containment:<parent>:<child>"` |
| `label` | `"containment"` |
| `kind` | `.references` (TunnelKind has no `.containment` case; `label` is the discriminator) |
| `sourceDrawerId` | parent node id |
| `targetDrawerId` | child node id |
| `addedBy` | `"nodeTopologyProvider"` |
| `filedAt` | `.distantPast` (synthetic, not a real capture time) |

### Conformance gate

| Port | Test file | Coverage |
|---|---|---|
| Swift | `GLKNodeTopologyProviderTests+ContainmentEdges.swift` and `+RecallMode.swift` | auto-registered substrate adapter produces containment edges, registered provider adds containment edges, read-once enforcement, mode decode, recall delegation, scope-induced subset, call-count exactly one; `SubstrateNodeTopologyProviderTests`: parent/child/treeEdges/scope/invalid-UUID |
| Rust (trait) | `tests/node_topology_parity.rs` | parent_id, child_ids, full forest, induced scope, root/leaf behavior, empty scope |
| Rust (coordinator) | `src/coordinator/tests/topology_provider.rs`, `topology_provider_g5.rs` (unit tests) | no-provider unchanged, containment edges added, call-count exactly one per recall, close drops provider, unregistered estate unchanged, synthetic tunnel field values |
| Rust (existing) | `tests/recall_scored_parity.rs` | Asserts `GLKRecallMode::NodeTreeNative.raw_value() == "nodeTreeNative"` (5th raw value) |

---

## Swift/Rust Concordance: full public-surface table

This section gives the per-concept concordance for the entire top-level
public surface of GeniusLocusKit in both ports, one row per public concept.
Earlier sections above cover the matrix-rebuild, scored-recall, grant, and
node-topology sub-surfaces in depth; this table is the inventory of the
remaining concepts and re-anchors the ones already covered so there is a
single complete index. Shape rule states the sanctioned port difference, if
any. Test/vector binding names the conformance/parity test that proves
Swift==Rust (the `*_parity.rs` targets and their Swift twins; SPEC § 8,
C-12). "N/A (structural)" marks a pure shape with no independent behavior.

Idiom note (applies fleet-wide): Swift uppercases acronym suffixes
(`RowID`, `RoomID`, `BranchID`, `SubscriptionID`) while Rust uses
PascalCase (`RowId`, `RoomId`, `BranchId`); both are `String`/`Uuid`
aliases. Foundation `UUID` on the Swift side is a `[u8;16]` newtype alias
(`EstateUuid`) or a 16-byte newtype (`EntryUUID`) on the Rust side: same
128-bit value, different host type. These are sanctioned idiom, not drift.

### Verb surface, frames, and lexicon

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Capture frame | `CaptureFrame` (`Verbs/CaptureFrame.swift`, typealias of LocusKit) | `CaptureFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Recall frame | `RecallFrame` (`Verbs/RecallFrame.swift`) | `RecallFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Learn frame | `LearnFrame` (`Verbs/LearnFrame.swift`) | `LearnFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Mutate frame | `MutateFrame` (`Verbs/MutateFrame.swift`) | `MutateFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Withdraw frame | `WithdrawFrame` (`Verbs/WithdrawFrame.swift`) | `WithdrawFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Expunge frame | `ExpungeFrame` (`Verbs/ExpungeFrame.swift`) | `ExpungeFrame` (`rust/src/verbs/frames.rs`) | public / pub | `confirmation: Bool` is transient input, not stored (I-10) | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Reanchor frame | `ReanchorFrame` (`Verbs/ReanchorFrame.swift`) | `ReanchorFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Propose frame | `ProposeFrame` (`Verbs/ProposeFrame.swift`) | `ProposeFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| System-state propose frame | `SystemStateProposeFrame` (`Verbs/SystemStateProposeFrame.swift`) | `SystemStateProposeFrame` (`rust/src/verbs/system_state_propose_frame.rs`) | public / pub | identical fields; `justification` `String?` / `Option<String>` | `propose_system_state_tests.rs` / `ProposeSystemStateTests.swift` | Confirmed |
| System-state propose call | `GeniusLocusKit.proposeSystemState(_:_:now:)` (`Verbs/GeniusLocusKit+proposeSystemState.swift`) | `EstateCoordinator::propose_system_state` (`rust/src/coordinator/propose_system_state.rs`) | public / pub | `now` `Date` / epoch ms; same stored row and refusals | `propose_system_state_tests.rs` / `ProposeSystemStateTests.swift` | Confirmed |
| Associate frame | `AssociateFrame` (`Verbs/AssociateFrame.swift`) | `AssociateFrame` (`rust/src/verbs/frames.rs`) | public / pub | identical fields | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Mutation kind | `MutationKind` (`Verbs/MutationKind.swift`, typealias of LocusKit) | `MutationKind` (`rust/src/brain/scheduler/api.rs`) | public / pub | same variants; Rust `CorrectSensitivity(i64)` etc. A sensitivity, exportability or trust correction re-grades the source's facts in LocusKit (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE); on an active drawer, one naming the held value is a no-op, and on any other drawer it is refused | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Lattice anchor | `LatticeAnchor` (`Verbs/LatticeAnchor.swift`, typealias of LocusKit) | `LatticeAnchor` (`rust/src/verbs/frames.rs`) | public / pub | identical | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Row id | `RowID` (`Verbs/RowID.swift`, `= String`) | `RowId` (`rust/src/verbs/frames.rs`, `= String`); also `RowID` alias (`rust/src/brain/scheduler/api.rs`) | public / pub | idiom `RowID`/`RowId` | N/A (structural) | Confirmed |
| Room id | `RoomID` (`Verbs/RoomID.swift`, `= String`) | `RoomId` (`rust/src/verbs/frames.rs`, `= String`) | public / pub | idiom `RoomID`/`RoomId` | N/A (structural) | Confirmed |
| Hydration level | `LocusKit.HydrationLevel` (re-exported via frames) | `HydrationLevel` (`rust/src/verbs/frames.rs`) | public / pub | mirrors `LocusKit.HydrationLevel` | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Result ordering | `LocusKit.Ordering` (re-exported via frames) | `Ordering` (`rust/src/verbs/frames.rs`) | public / pub | mirrors `LocusKit.Ordering` | `verb_parity.rs` / `VerbSurfaceTests.swift` | Confirmed |
| Learned reference | `LearnedReference` (`Verbs/LearnedReference.swift`, typealias of LocusKit) | (LocusKit `LearnedReference`, re-exported) | public / pub | LocusKit-owned noun; GLK re-exports the Swift alias only | `verb_parity.rs` learn case / `VerbSurfaceTests.swift` | Confirmed |
| Recall trace item | `RecallTraceItem` (`Verbs/RecallTraceItem.swift`, typealias of LocusKit) | (LocusKit `RecallTraceItem`, re-exported) | public / pub | LocusKit-owned; GLK re-exports the Swift alias only | `RecallDirectorTests.swift` | Confirmed |
| Diary entry | `DiaryEntry` (`Verbs/DiaryEntry.swift`, typealias of LocusKit) | `locus_kit::diary_entry::DiaryEntry` (re-exported via write-path) | public / pub | LocusKit-owned noun; GLK re-exports the Swift alias only | `coordinator_write_path_test.rs` / `KGFactVerbTests.swift` | Confirmed |
| Adjective: sensitivity | `AdjectiveSensitivity` (`Verbs/AdjectiveSensitivity.swift`, typealias of LocusKit) | (LocusKit adjective; lexicon `Adjective`) | public / pub | LocusKit-owned adjective; Swift alias re-export | `parity.rs` lexicon / `VerbSurfaceTests.swift` | Confirmed |
| Adjective: exportability | `AdjectiveExportability` (`Verbs/AdjectiveExportability.swift`, typealias of LocusKit) | (LocusKit adjective; lexicon `Adjective`) | public / pub | LocusKit-owned adjective; Swift alias re-export | `parity.rs` lexicon / `VerbSurfaceTests.swift` | Confirmed |
| Proposal noun | `Proposal` (`Verbs/Proposal.swift`, typealias of LocusKit) | (LocusKit `Proposal`; lexicon `Noun::Proposal`) | public / pub | LocusKit-owned noun; Swift alias re-export | `parity.rs` lexicon | Confirmed |
| Association noun | `Association` (`Verbs/Association.swift`, typealias of LocusKit) | (LocusKit `Association`; lexicon `Noun::Association`) | public / pub | LocusKit-owned noun; Swift alias re-export | `parity.rs` lexicon | Confirmed |
| Verb dispatch error | `VerbError` (`Verbs/VerbError.swift`) | `VerbError` (`rust/src/verbs/lexicon.rs`) | public / pub | same 8 cases (added `crossKitVectorDeleteFailed` / `CrossKitVectorDeleteFailed`, then `everAcceptedRefused` / `EverAcceptedRefused`, then `disciplineViolation` / `DisciplineViolation`) | `verb_parity.rs` / `VerbSurfaceTests.swift` / `ExpungeVectorOrphanTests.swift` | Confirmed |
| Proposal taxonomy | `ProposalKind` (`Brain/ProposalKind.swift`) | `ProposalKind` (`rust/src/brain/scheduler/api.rs`) | public / pub | same raw strings; Rust re-exported as scheduler `SchedulerProposalKind` | `scheduler_parity.rs` / `StandingSignalSchedulerTests.swift` | Confirmed |
| ARIA lexicon conformance | `AriaLexiconConformance` (`Verbs/AriaLexiconConformance.swift`) | `verbs::lexicon` (`Verb`/`Noun`/`Adjective`/`Acceptance`) (`rust/src/verbs/lexicon.rs`) | public enum / pub mod | Swift: one `enum` namespace of data-only maps; Rust: discrete `pub enum`s + `Acceptance` matrix helper (I-13) | `parity.rs` lexicon acceptance matrix / `VerbSurfaceTests.swift` | Confirmed |
| Lexicon verb | (Swift uses `AriaLexiconLib.Verb` directly) | `Verb` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust mirrors `AriaLexiconLib.Verb` in-crate (no cross-crate enum re-export) | `parity.rs` lexicon | Confirmed |
| Lexicon verb flow | (Swift `AriaLexiconLib` flow data) | `VerbFlow` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust mirrors AriaLexiconLib flow classification | `parity.rs` lexicon | Confirmed |
| Lexicon noun | (Swift `AriaLexiconLib.Noun`) | `Noun` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust mirrors `AriaLexiconLib.Noun` in-crate | `parity.rs` lexicon | Confirmed |
| Lexicon noun role | (Swift `AriaLexiconLib` role data) | `NounRole` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust mirrors AriaLexiconLib noun-role classification | `parity.rs` lexicon | Confirmed |
| Lexicon adjective | (Swift `AriaLexiconLib.Adjective`) | `Adjective` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust mirrors `AriaLexiconLib.Adjective` in-crate | `parity.rs` lexicon | Confirmed |
| Lexicon acceptance matrix | (Swift `AriaLexiconConformance` § 7.2 helpers) | `Acceptance` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust: stateless helper struct over the verb↔noun matrix | `parity.rs` lexicon acceptance | Confirmed |
| Lexicon surface target | (Swift `AriaLexiconConformance` mapping result) | `SurfaceTarget` (`rust/src/verbs/lexicon.rs`) | n/a / pub | Rust: routing target struct for a (verb,noun) pair | `parity.rs` lexicon | Confirmed |

### Coordinator, handle, fan-out, federation

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Composition coordinator | `GeniusLocusKit` (actor, `GeniusLocusKit.swift`) | `EstateCoordinator` (`rust/src/coordinator.rs`) | public actor / pub struct | Swift async actor / Rust sync struct (no async runtime: sanctioned, cf. NeuronKit policy-store seam) | `composition_conformance_tests.rs` / `CompositionConformanceTests.swift` | Confirmed |
| Release without close | `GeniusLocusKit` (actor) has no `deinit` teardown: a `deinit` cannot await `CorpusContentEngine.dropIngestQueue()`, so the host calls `close` (`GeniusLocusKit+close.swift`), which awaits it before the drain worker's engine is released | `impl Drop for EstateCoordinator` (`rust/src/coordinator/estate_coordinator_drop.rs`): calls `drop_ingest_queue()` on every registered corpus engine on the dropping thread (stop, then join); a no-op for estates already closed | public actor / pub struct | Rust's synchronous `Drop` can join the worker; Swift's `deinit` cannot await (sanctioned port difference) | `drain_worker_ownership_tests.rs` / `DrainWorkerOwnershipTests.swift` (release without close leaves no engine; no teardown call to observe) | Confirmed |
| First-capture classifier warm-up | `GeniusLocusKit.fdcReadiness` (internal static `OffPoolOnceLoader`, `Intake/FDCReadiness.swift`): `ensureLoaded() async`, `isLoaded`; awaited by `open` | `first_capture_warmup` (`rust/src/first_capture_warmup.rs`): `start_once()` crate-internal; `has_started()`, `is_complete()` under `test-seams` | internal / pub(crate) + test seams | runs `EideticLib.warm()` / `eidetic_lib::warm` once per process at the first estate admission; Swift on a dedicated Dispatch queue with callers suspended, `open` waits; Rust on a dedicated named `std::thread`, the admission does not wait; missing artifacts terminate the process (SPEC B-1a) | `first_capture_warmup.rs` / `FirstCaptureWarmupTests.swift`, `FDCReadinessTests.swift` | Confirmed |
| Estate handle | `EstateHandle` (`EstateHandle.swift`) | `EstateHandle` (`rust/src/handle.rs`) | public / pub | identical fields | `composition_conformance_tests.rs` / `CoordinatorLifecycleTests.swift` | Confirmed |
| Estate uuid | Foundation `UUID` (`EstateHandle.estateUUID`) | `EstateUuid = [u8;16]` (`rust/src/handle.rs`) | (platform) / pub | Swift uses Foundation `UUID`; Rust uses a 16-byte alias: same 128-bit value, idiom | `composition_conformance_tests.rs` | Confirmed |
| Estate-handle id (scheduler) | (Swift `EstateHandle` used as key) | `EstateHandleID = String` (`rust/src/brain/scheduler/api.rs`) | n/a / pub | Rust: string key for per-estate scheduler maps; Swift keys on `EstateHandle` directly | `scheduler_parity.rs` | Confirmed |
| Lattice region | `LatticeRegion` (`LatticeRegion.swift`) | `LatticeRegion` (`rust/src/fan_out.rs`) | public / pub | identical closed interval | `composition_conformance_tests.rs` / `CrossEstateOverlapTests.swift` | Confirmed |
| Per-estate recall contribution | `EstateRecallContribution` (`EstateRecallContribution.swift`, `drawers: [Drawer]`) | `EstateRecallContribution` (`rust/src/fan_out.rs`, `drawer_ids: Vec<String>`: id projection) | public / pub | both carry real recalled rows from live per-estate recall; Rust projects to ids; conformance unit is the per-estate id SET | `parity.rs` (`fan_out_carries_real_drawer_ids_per_estate`) / `CrossEstateOverlapTests.swift` | Confirmed |
| Coordinator/lifecycle error | `GeniusLocusKitError` (`GeniusLocusKitError.swift`) | `GeniusLocusKitError` (`rust/src/coordinator/genius_locus_kit_error.rs`) | public / pub | Swift case set; Rust adds `IdentityFolderRequired` (R-219, Rust only, runtime) | `composition_conformance_tests.rs` / `GeniusLocusKitErrorTests.swift`; Rust-only folder error: `estate_identity_signing.rs::durable_federating_provision_requires_identity_folder` | Re-run after R-219 (two-port zone PASS); tested error behavior, not identical case sets |
| Federated read result | `FederatedRecallResult` (`Federation/FederatedRecallResult.swift`) | `FederatedRecallResult` (`rust/src/coordinator/federated_recall_result.rs`) | public / pub | Swift: async actor surface; Rust: sync struct. Custody gate + budget debit both enforced | `CrossEstateFederationTests.swift` / `grants_parity.rs` | Confirmed |
| Federated read refusal reason | `FederatedReadRefusalReason` (`Federation/FederatedReadRefusalReason.swift`) | `FederatedReadRefusalReason` (`rust/src/coordinator/federated_read_refusal_reason.rs`) | public / pub | 5 cases: noActiveGrant, grantExpired, grantRevoked, budgetExhausted, custodyRefused, parity across both ports | `CrossEstateFederationTests.swift` / `grants_parity.rs` | Confirmed |
| Estate kind (provision) | `EstateKind` (`EstateKind.swift`) | `EstateKind` (`rust/src/coordinator/estate_kind.rs`) | public / pub | same variants (`glk`/`corpusOnly`/`locusOnly` → `Glk`/`CorpusOnly`/`LocusOnly`); same raw-value strings via `rawValue`/`raw_value` | `provision_lifecycle_parity.rs` / `EstateProvisionLifecycleTests.swift` | Confirmed |
| Provision params | `EstateProvisionParams` (`EstateProvisionParams.swift`) | `EstateProvisionParams` (`rust/src/coordinator/estate_provision_params.rs`) | public / pub | identical fields (Swift `Int` → Rust `i64`; snake_case) | `provision_lifecycle_parity.rs` / `EstateProvisionLifecycleTests.swift` | Confirmed |
| Sync mode (provision) | `SyncMode` (`SyncMode.swift`) | `SyncMode` (`rust/src/coordinator/sync_mode.rs`) | public / pub | same variants (`none`/`cloudKit`/`federation` → `None`/`CloudKit`/`Federation`); same 0/1/2 storage-mode encoding | `provision_lifecycle_parity.rs` / `EstateProvisionLifecycleTests.swift` | Confirmed |
| Estate mount state | `EstateMountState` (`EstateMountState.swift`) | `EstateMountState` (`rust/src/coordinator/estate_mount_state.rs`) | public / pub | same variants (`mounted`/`quiesced`/`draining`/`unmounted` → `Mounted`/`Quiesced`/`Draining`/`Unmounted`) | `provision_lifecycle_parity.rs` / `EstateProvisionLifecycleTests.swift` | Confirmed |

### Grants (see also "grant access-control surface" above)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Issue-grant result | `IssueGrantResult` (`Verbs/IssueGrantResult.swift`) | `IssueGrantResult` (`grants::grant`) | public / pub | `scopeKey: Data?` → `scope_key: Option<Vec<u8>>`; Debug redacts | `grants_parity.rs` / `GRT01_GrantTests.swift` | Confirmed |

### COW branching

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Branch handle | `BranchHandle` (protocol, `Branches/BranchHandle.swift`) | `EstateBranch` (`rust/src/branches.rs`) + `branch_handle_for` accessor | public protocol / pub struct | Swift: protocol with async methods / Rust: concrete struct, sync (no async runtime: sanctioned) | `composition_conformance_tests.rs` branch / `GLK_COW_01_BranchTests.swift` | Confirmed |
| Branch id | `BranchID = UUID` (`Branches/BranchTypes.swift`) | `BranchId = Uuid` (`rust/src/branches.rs`) | public / pub | idiom `BranchID`/`BranchId` | N/A (structural) | Confirmed |
| Drawer id (branch alias) | `DrawerID = RowID` (`Branches/DrawerID.swift`) | (Rust uses `RowId` directly in branch APIs) | public / pub | Swift convenience alias of `RowID`; Rust uses `RowId` inline | N/A (structural) | Confirmed |
| Branch status | `BranchStatus` (`Branches/BranchStatus.swift`) | `BranchStatus` (`rust/src/branches.rs`) | public / pub | same 4 variants | `GLK_COW_01_BranchTests.swift` | Confirmed |
| Branch score | `BranchScore` (`Branches/BranchScore.swift`) | `BranchScore` (`rust/src/branches.rs`) | public / pub | identical fields | `GLK_COW_01_BranchTests.swift` | Confirmed |
| Differential report | `DifferentialReport` (`Branches/DifferentialReport.swift`) | `DifferentialReport` (`rust/src/branches.rs`) | public / pub | identical fields | `GLK_COW_01_BranchTests.swift` | Confirmed |
| Merge report | `MergeReport` (`Branches/MergeReport.swift`) | `MergeReport` (`rust/src/branches.rs`) | public / pub | identical fields | `GLK_COW_01_BranchTests.swift` | Confirmed |
| Branch error | (folded into `GeniusLocusKitError` cases on Swift side) | `BranchError` (`rust/src/branches.rs`) | n/a / pub | Rust splits branch failures into a dedicated enum; Swift carries them as `GeniusLocusKitError.branchNotTracked`, `.invalidPromotionTarget`, `.branchNotActive`, `.branchDisqualified`, `.emptyDisqualificationReason`, `.activeBranchQuotaExceeded` (Rust `NotTracked`, `PromotionTargetMismatch`, `NotActive`, `Disqualified`, `EmptyDisqualificationReason`, `ActiveBranchQuotaExceeded`) | `GLK_COW_01_BranchTests.swift` and `GLK_COW_02_DisqualifyTests.swift` (Swift) / `branches.rs` `mod tests` DQ1 to DQ9 (Rust) | Confirmed |

### Unified audit log, projection, recovery

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Audit entry | `UnifiedAuditEntry` (`Audit/UnifiedAuditEntry.swift`) | `UnifiedAuditEntry` (`rust/src/audit/log.rs`) | public / pub | byte-identical wire encoding | `audit_parity.rs` / `UnifiedAuditLogTests.swift` | Confirmed |
| Audit entry map key | `UnifiedAuditEntryKey` (`Audit/UnifiedAuditEntryKey.swift`) | (Rust keys `BTreeMap<[u8;32], …>` directly) | public / n/a | Swift needs a named `Hashable` dictionary key wrapping the 32-byte id; Rust uses the `[u8;32]` array as the map key directly: structural idiom | `audit_parity.rs` (entry dedup) / `UnifiedAuditLogTests.swift` | Confirmed |
| Audit value | `UnifiedAuditValue` (`Audit/UnifiedAuditValue.swift`) | `UnifiedAuditValue` (`rust/src/audit/log.rs`) | public / pub | same 5 cases; byte-identical `wireBytes`/`wire_bytes` | `audit_parity.rs` / `UnifiedAuditLogTests.swift` | Confirmed |
| Audit verb | `UnifiedAuditVerb` (`Audit/UnifiedAuditVerb.swift`) | `UnifiedAuditVerb` (`rust/src/audit/log.rs`) | public / pub | same raw strings | `audit_parity.rs` / `UnifiedAuditLogTests.swift` | Confirmed |
| Audit tier | `AuditTier` (`Audit/AuditTier.swift`) | `AuditTier` (`rust/src/audit/log.rs`) | public / pub | `{locus, rag}` | `audit_parity.rs` / `UnifiedAuditLogTests.swift` | Confirmed |
| Entry uuid (row id) | Foundation `UUID` (`UnifiedAuditEntry.rowID`) | `EntryUUID([u8;16])` (`rust/src/audit/log.rs`) | (platform) / pub | Swift Foundation `UUID`; Rust 16-byte newtype: same value, idiom | `audit_parity.rs` | Confirmed |
| Chain report | `AuditChainReport` (`Audit/AuditChainReport.swift`) | `AuditChainReport` (`rust/src/audit/verifier.rs`, re-exported from `audit`) | public / pub struct | identical report shape; returned by `AuditChainVerifier::verify` in both ports | `audit_parity.rs` chain / `UnifiedAuditLogIntegrationTests.swift` | Confirmed |
| Chain verifier | `AuditChainVerifier` (`Audit/AuditChainVerifier.swift`) | `AuditChainVerifier` (`rust/src/audit/verifier.rs`, re-exported from `audit`) | public enum / pub struct | Swift: caseless `enum` namespace with `static verify(_:)`; Rust: unit `pub struct` with associated `pub fn verify(log: &UnifiedAuditLog) -> AuditChainReport` | `audit_parity.rs` chain / `UnifiedAuditLogIntegrationTests.swift` | Confirmed |
| Projection fold | `AuditProjectionFold` (`Audit/AuditProjection.swift`) | `audit::projection` fold (`rust/src/audit/projection.rs`) | public / pub | Swift: caseless `enum` with `static project`; Rust: module fn | `audit_parity.rs` projection / `UnifiedAuditLogIntegrationTests.swift` | Confirmed |
| Unified projection | `UnifiedProjection` (`Audit/UnifiedProjection.swift`) | `UnifiedProjection` (`rust/src/audit/projection.rs`) | public / pub | identical | `audit_parity.rs` projection / `UnifiedAuditLogIntegrationTests.swift` | Confirmed |
| Projection key | `UnifiedProjection.Key` (nested, `Audit/UnifiedProjection.swift`) | `UnifiedProjectionKey` (`rust/src/audit/projection.rs`) | public / pub | Swift nested `UnifiedProjection.Key` / Rust flat `UnifiedProjectionKey` | `audit_parity.rs` projection | Confirmed |
| Row projection | `UnifiedRowProjection` (`Audit/UnifiedRowProjection.swift`) | `UnifiedRowProjection` (`rust/src/audit/projection.rs`) | public / pub | identical | `audit_parity.rs` projection | Confirmed |
| Audit recovery | `AuditRecovery` (`Audit/AuditRecovery.swift`) | `AuditRecovery` (`rust/src/audit/recovery.rs`) | public / pub | identical | `audit_parity.rs` recovery / `UnifiedAuditLogIntegrationTests.swift` | Confirmed |
| Recovery result | `AuditRecoveryResult` (`Audit/AuditRecoveryResult.swift`) | `AuditRecoveryResult` (`rust/src/audit/recovery.rs`) | public / pub | identical | `audit_parity.rs` recovery | Confirmed |
| Recovery divergence | `AuditRecoveryDivergence` (`Audit/AuditRecoveryDivergence.swift`) | `AuditRecoveryDivergence` (`rust/src/audit/recovery.rs`) | public / pub | identical | `audit_parity.rs` recovery | Confirmed |
| Recovery row mismatch | `AuditRecoveryDivergence.RowMismatch` (nested) | `RowMismatch` (`rust/src/audit/recovery.rs`) | public / pub | Swift nested `…Divergence.RowMismatch` / Rust flat `RowMismatch` | `audit_parity.rs` recovery | Confirmed |

### Standing-signal scheduler and signal model

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Standing-signal scheduler | `StandingSignalScheduler` (actor, `Brain/StandingSignalScheduler.swift`) | `SerialLaneScheduler<D: Dispatcher>` (`rust/src/brain/scheduler/serial_lane.rs`) | public actor / pub struct | Swift async actor owning a QueueKit serial lane / Rust sync generic over a `Dispatcher` (no async runtime: sanctioned) | `scheduler_parity.rs` / `StandingSignalSchedulerTests.swift` | Confirmed |
| Standing-signal lane mint | internal `ensureScheduler` (`Brain/GeniusLocusKit+ensureScheduler.swift`, no public Swift symbol) | `SerialLaneScheduler::for_estate(coordinator: &EstateCoordinator, handle: &EstateHandle, dispatcher: D) -> Result<Self, SchedulerError>` (`rust/src/brain/scheduler/serial_lane.rs`) | Swift internal / pub associated fn | Rust mints the estate's standing-signals lane. Non-frozen SQLite estate: durable queue at `queue_sibling("queue.sqlite")`, `"signals"` DrainLease Some, plus a private GC probe lease. Any other backend or frozen handle: transient in-memory queue whose store id is the estate id (configuration estate_id, falling back to the handle's estate UUID), lease None. Throws (R-271): on a SQLite estate, a failure in `queue_sibling`, `SqliteStorage::new` or `open_schema`, or a queue sibling whose backend is not SQLite, returns `SchedulerError::QueueOpenFailed { step: QueueOpenStep, detail: String }`, where `step` names the failed step and `detail` is the stringified source error. Nothing is minted in place of the SQLite lane; the 9.1.0 degrade to the transient lane is withdrawn. Swift: `ensureScheduler` throws the underlying PersistenceKit/QueueKit error to the public `registerStandingSignal` (no step named); nothing is cached in `schedulers` on failure. Production caller: NeuronKit's autonomic governor, which owns the lane; on a throw it logs the error and holds no lane, keeps registrations pending, and retries the mint on its next registration or on a tick while registrations are pending. HLC node id from the first four estate-UUID bytes. The lease owner string is process-local, not a cross-port value | `serial_lane_for_estate_tests.rs`: `for_estate_sqlite_builds_lane_at_queue_sibling_with_lease`, `for_estate_sqlite_enqueued_signal_job_survives_reminting_from_reopened_coordinator`, `for_estate_inmemory_lease_none`, `for_estate_sqlite_unopenable_queue_sqlite_fails_mint`; Swift `forEstateSqliteUnopenableQueueSqliteFailsMint` (throw parity, R-14) | Confirmed |
| Stale in-flight signals sweep | internal stale-in-flight sweep (`Brain/GeniusLocusKit+sweepStaleInFlightJobs.swift`, no public Swift symbol) | `SerialLaneScheduler::sweep_stale_in_flight(&self, now_epoch_secs: f64) -> usize` (`rust/src/brain/scheduler/serial_lane.rs`) | pub method | Returns stale in-flight `"signals"` rows to new when no live holder owns the signals lease (probe), returns the count, logs errors. A lane built with `new`, or on an in-memory backend, returns 0. The coordinator's `sweep_stale_in_flight_jobs` reclaims only `"dreaming"` (K-327). Production caller: NeuronKit's governor gc sweep, on its `for_estate` lane when one exists | `serial_lane_for_estate_tests.rs`: `k327_sweep_stale_in_flight_returns_stale_signals_row_to_new`, `k327_sweep_stale_in_flight_leaves_row_when_lease_held_by_live_owner`, `k327_sweep_stale_in_flight_on_lane_built_with_new_is_noop`, `k327_sweep_stale_in_flight_leaves_row_when_same_estate_sibling_holds_lease` (the Rust sibling case uses a second same-estate lane's drain lease); Swift twins in `SignalQueueSharedBackendTests.swift`: `k327SweepStaleInFlightReturnsStaleSignalsRowToNew`, `k327SweepStaleInFlightLeavesRowWhenLeaseHeldByLiveOwner`, `k327SweepStaleInFlightLeavesRowWhenSameEstateSiblingHoldsLease` (the Swift sibling case uses the scheduler's own drain lease, since Swift caches one scheduler per handle) | Confirmed |
| ISO-8601 timestamp formatter | n/a (Rust-only re-export) | `format_iso8601(ms: i64) -> String`, re-exported at the crate root (`rust/src/lib.rs`, `pub use persistence_kit::timestamp::format_iso8601`) | n/a / pub (re-export) | Must byte-match LocusKit I-7 timestamps. Follows the `event_lag_pairs` NeuronKit B-1 re-export precedent; NeuronKit's `recall_window_bound` uses it so NeuronKit drops its persistence-kit dependency | `serial_lane_for_estate_tests.rs`: `format_iso8601_reexported_from_glk_root`; Rust-only, no parity vector | Confirmed |
| Signal routing callback | `SignalDispatcher` (protocol, `Brain/SignalDispatcher.swift`): `func dispatchPropose(handle: EstateHandle, frame: ProposeFrame, now: Date) async throws` and `func dispatchAssociate(handle: EstateHandle, frame: AssociateFrame, now: Date) async throws`; both carry the drain's instant (`drainAll(now:)`), which stamps the filed row's `filedAt` | `Dispatcher` (trait, `rust/src/brain/scheduler/serial_lane.rs`) | public protocol / pub trait | same routing contract; idiom name `SignalDispatcher`/`Dispatcher` | `scheduler_parity.rs` / `StandingSignalSchedulerTests.swift` | Confirmed |
| No-op dispatcher | (Swift tests inject a closure dispatcher) | `NoopDispatcher` (`rust/src/brain/scheduler/serial_lane/noop_dispatcher.rs`) | n/a / pub | Rust ships a concrete no-op `Dispatcher` for unsubscribed lanes; Swift uses an inline closure | `scheduler_parity.rs` | Confirmed |
| Scheduler error | (folded into `GeniusLocusKitError` scheduler cases) | `SchedulerError` (`rust/src/brain/scheduler/schedule.rs`) | n/a / pub | Rust dedicated enum; Swift carries as `GeniusLocusKitError.schedulerSignalNotRegistered` / `.schedulerNotStarted` / `.counterExhausted` (Rust `CounterExhausted`, same text) | `scheduler_parity.rs` | Confirmed |
| Queue-open failure | n/a (Swift `ensureScheduler` throws the underlying PersistenceKit/QueueKit error, no step named; no GLK case) | `SchedulerError::QueueOpenFailed { step: QueueOpenStep, detail: String }` (`rust/src/brain/scheduler/schedule.rs`, variant of `SchedulerError`) and `QueueOpenStep` { `QueueSibling`, `SqliteStorageNew`, `OpenSchema` } (`rust/src/brain/scheduler/schedule.rs`, beside `SchedulerError`), both re-exported at the crate root beside `SchedulerError` (`rust/src/lib.rs`) | n/a / pub enum and variant | Returned by `SerialLaneScheduler::for_estate` on a SQLite estate's queue-open failure (R-271). `step` names the failed step; `detail` is the stringified source error. Nothing is minted in place of the SQLite lane | `serial_lane_for_estate_tests.rs`: `for_estate_sqlite_unopenable_queue_sqlite_fails_mint`; Swift `forEstateSqliteUnopenableQueueSqliteFailsMint` | Confirmed |
| Tick and fire on a refused stamp | `StandingSignalScheduler.tick(now:)` / `requestFire(_:now:)` throw `GeniusLocusKitError.counterExhausted` | `SerialLaneScheduler::tick(&mut self, now_nanos: i64) -> Result<(), SchedulerError>`; `request_fire` returns `Err(SchedulerError::CounterExhausted)` | public / pub | Both ports (R-295), on a refusal while signal X fires: the emission is not enqueued and no stamp is made up; X's emissions already enqueued stay; X's last-run time is not advanced, so an interval-triggered X is due again on the next tick, and X's state is put back to what it was before the fire, then the lane is drained (a drained emission sets X to last-ran as usual) and the error is returned | Swift `tickRefusesExhaustedHLCWithoutApplyingEmission` (`StandingSignalSchedulerHLCRefusalTests.swift`) / `scheduler_refusal.rs`: `tick_refused_stamp_throws_counter_exhausted` | Confirmed |
| Dreaming enqueue on a refused stamp | `enqueueDreamingItem` | `enqueue_dreaming_item` | internal / private | Returns `QueuedJobOutcome`. Best-effort (S-673): logs the refusal and withholds the item; the recall is unaffected. A failed dreaming-item enqueue stays a log line; only a failed recall-trace job enqueue is the `recall.trace_write_failed` stage | none | Implemented, untested |
| Duty enqueue on a refused stamp | `enqueueDuty(_:in:now:)` throws `GeniusLocusKitError.counterExhausted` | `enqueue_duty` returns `Err(GeniusLocusKitError::CounterExhausted)` | public / pub | Nothing is sent, the generator is unchanged and the kind is not marked queued, so a later call queues it | Swift `enqueueDutyRefusedStampThrowsCounterExhausted` (`DutyQueueRefusalTests.swift`) / `duty_queue_refusal_tests.rs`: `enqueue_duty_refused_stamp_throws_counter_exhausted` | Confirmed |
| Signal id | `SignalID` (`Brain/SignalID.swift`) | `SignalID(String)` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical newtype | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Subscription id | `SubscriptionID` (`Brain/SubscriptionID.swift`) | `SubscriptionID(String)` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical newtype | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal trigger | `SignalTrigger` (`Brain/SignalTrigger.swift`) | `SignalTrigger` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical variants | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Condition predicate | `ConditionPredicate` (`Brain/ConditionPredicate.swift`) | `ConditionPredicate` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Resource cost estimate | `ResourceCostEstimate` (`Brain/ResourceCostEstimate.swift`) | `ResourceCostEstimate` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Concurrency policy | `ConcurrencyPolicy` (`Brain/ConcurrencyPolicy.swift`) | `ConcurrencyPolicy` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical variants | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal spec | `SignalSpec` (`Brain/SignalSpec.swift`) | `SignalSpec` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical fields | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal context | `SignalContext` (`Brain/SignalContext.swift`) | `SignalContext` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal emission | `SignalEmission` (`Brain/SignalEmission.swift`) | `SignalEmission` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical variants | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Proposal frame (signal) | `ProposalFrame` (`Brain/ProposalFrame.swift`) | `ProposalFrame` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical; carries typed `ProposalKind` | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Association frame (signal) | `AssociationFrame` (`Brain/AssociationFrame.swift`) | `AssociationFrame` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Diagnostic report | `DiagnosticReport` (`Brain/DiagnosticReport.swift`) | `DiagnosticReport` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal state | `SignalState` (`Brain/SignalState.swift`) | `SignalState` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical variants | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal route outcome | `SignalRouteOutcome` (`Brain/SignalRouteOutcome.swift`) | `SignalRouteOutcome` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Signal report | `SignalReport` (`Brain/SignalReport.swift`) | `SignalReport` (`rust/src/brain/scheduler/api.rs`) | public / pub | identical | `scheduler_parity.rs` / `StandingSignalsTests.swift` | Confirmed |

### Fourteen standing signals

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Consolidation signal | `ConsolidationSignal` (`Brain/Signals/ConsolidationSignal.swift`) | `ConsolidationSignal` (`rust/src/brain/signals/consolidation.rs`) | public / pub | identical; daily; registered only with a live cycle (`consolidation` preference) | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Anomaly-flag-sweep signal | `AnomalySweepSignal` (`Brain/Signals/AnomalySweepSignal.swift`) | `AnomalySweepSignal` (`rust/src/brain/signals/anomaly_sweep.rs`) | public / pub | identical; hourly | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Span-encode signal | `SpanEncodeSignal` (`Brain/Signals/SpanEncodeSignal.swift`) | `SpanEncodeSignal` (`rust/src/brain/signals/span_encode.rs`) | public / pub | identical; 30 s | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Fact-extraction signal | `FactExtractionSignal` (`Brain/Signals/FactExtractionSignal.swift`) | `FactExtractionSignal` (`rust/src/brain/signals/fact_extraction.rs`) | public / pub | identical; 5 min; default closure inert | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Contradiction-sweep signal | `ContradictionSweepSignal` (`Brain/Signals/ContradictionSweepSignal.swift`) | `ContradictionSweepSignal` (`rust/src/brain/signals/contradiction_sweep.rs`) | public / pub | identical; hourly; registered only with a live cycle (`contradiction_sweep` preference) | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Dreaming signal | `DreamingSignal` (`Brain/Signals/DreamingSignal.swift`) | `DreamingSignal` (`rust/src/brain/signals/dreaming.rs`) | public / pub | weekly cadence (604 800 s), closure-injected daemon cycle (single-write invariant: the daemon's sink alone persists proposal rows, the signal emits one diagnostic); the Rust `DreamingSignal::spec` closure is `Fn() -> Result<i64, String>` and takes no `now`; no daemon wired: `defaultSpec()` / `default_spec()` emits `dreaming-daemon.not-wired`; the signal never emits `Propose`; BUG K-231 remains open: the weekly signal stays unwired in 1.1, with wiring on the 1.2 roadmap | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Maintenance signal | `MaintenanceSignal` (`Brain/Signals/MaintenanceSignal.swift`) | `MaintenanceSignal` (`rust/src/brain/signals/maintenance.rs`) | public / pub | identical | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Vector-similarity signal | `VectorSimilaritySignal` (`Brain/Signals/VectorSimilaritySignal.swift`) | `VectorSimilaritySignal` (`rust/src/brain/signals/vector_similarity.rs`) | public / pub | 1.1 target: identical; Hamming threshold default 64; both GLK and Corpus-derived lanes are keyed directly by Drawer id, so no chunk-owner translation exists | shared-content and standing-signal parity suites | Accepted target |
| Contradiction-scout signal | `ContradictionScoutSignal` (`Brain/Signals/ContradictionScoutSignal.swift`) | `ContradictionScoutSignal` (`rust/src/brain/signals/contradiction_scout.rs`) | public / pub | identical; daily cadence (86 400 s), closure-injected hunt cycle (single-write invariant: the hunt persists, the signal emits one diagnostic) | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Decay-sweep signal | `DecaySweepSignal` (`Brain/Signals/DecaySweepSignal.swift`) | `DecaySweepSignal` (`rust/src/brain/signals/decay_sweep.rs`) | public / pub | identical | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| By-reference validity signal | `ByReferenceValiditySignal` (`Brain/Signals/ByReferenceValiditySignal.swift`) | `ByReferenceValiditySignal` (`rust/src/brain/signals/by_reference_validity.rs`) | public / pub | identical | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| End-of-day tournament signal | `EndOfDayTournamentSignal` (`Brain/Signals/EndOfDayTournamentSignal.swift`) | `EndOfDayTournamentSignal` (`rust/src/brain/signals/end_of_day_tournament.rs`) | public / pub | identical | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |
| Temporal-causality signal | `TemporalCausalitySignal` (`Brain/Signals/TemporalCausalitySignal.swift`) | `TemporalCausalitySignal` (`rust/src/brain/signals/temporal_causality.rs`) | public / pub | identical spec factory; the T-matrix fold math itself lives in `MatrixTier::rebuild_temporal` (see matrix-rebuild concordance above) | `matrix_parity.rs` rebuild_temporal / `MatrixTierTests.swift`, `StandingSignalsTests.swift` | Confirmed |
| Training signal | `TrainingSignal` (`Brain/Signals/TrainingSignal.swift`) | `TrainingSignal` (`rust/src/brain/signals/training.rs`) | public / pub | identical | `standing_signals_parity.rs` / `StandingSignalsTests.swift` | Confirmed |

### Matrix tier (F/C/O/T model, NMF, calibration, persistence)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Field cell | `MatrixFieldCell` (`Matrix/MatrixFieldCell.swift`) | `MatrixFieldCell` (`rust/src/matrix/matrix.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Value coordinate | `MatrixValueCoord` (`Matrix/MatrixValueCoord.swift`) | `MatrixValueCoord` (`rust/src/matrix/matrix.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Co-occurrence key | `MatrixCoOccurKey` (`Matrix/MatrixCoOccurKey.swift`) | `MatrixCoOccurKey` (`rust/src/matrix/matrix.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Temporal key | `MatrixTemporalKey` (`Matrix/MatrixTemporalKey.swift`) | `MatrixTemporalKey` (`rust/src/matrix/matrix.rs`) | public / pub | identical | `matrix_parity.rs` rebuild_temporal / `MatrixTierTests.swift` | Confirmed |
| Calibration bucket | `MatrixCalibrationBucket` (`Matrix/MatrixCalibrationBucket.swift`) | `MatrixCalibrationBucket` (`rust/src/matrix/calibration.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Calibration outcome | `MatrixCalibrationOutcome` (`Matrix/MatrixCalibrationOutcome.swift`) | `MatrixCalibrationOutcome` (`rust/src/matrix/calibration.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Calibration curve | `MatrixCalibrationCurve` (`Matrix/MatrixCalibrationCurve.swift`) | `MatrixCalibrationCurve` (`rust/src/matrix/calibration.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Calibration registry | `MatrixCalibrationRegistry` (`Matrix/MatrixCalibrationRegistry.swift`) | `MatrixCalibrationRegistry` (`rust/src/matrix/calibration.rs`) | public / pub | identical | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| NMF factorization | `MatrixNMFFactorization` (`Matrix/MatrixNMFFactorization.swift`): `w:[Float32]`, `h:[Float32]`, `reconstructionError:Float32` | `MatrixNMFFactorization` (`rust/src/matrix/nmf.rs`): `w:Vec<f32>`, `h:Vec<f32>`, `reconstruction_error:f32` | public / pub | identical: f32 factors, RMS error metric; delegates to `SubstrateML.NMFAlternatingLeastSquares` | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| NMF engine | `MatrixNMF` (`Matrix/MatrixNMF.swift`): `factorize(o:[Double],…,tolerance:Float32)` | `MatrixNMF` (`rust/src/matrix/nmf.rs`): `factorize(o:&[f64],…,tolerance:f32)` | public / pub | identical: accepts f64 input for caller compat; converts to f32 internally before delegation | `matrix_parity.rs` / `MatrixTierTests.swift` | Confirmed |
| Record storage | `MatrixRecordStore` (`Matrix/MatrixRecordStore.swift`) | `MatrixRecordStore` (`rust/src/matrix/record_store.rs`) | public / pub | Same keyed tables; full-precision cursor components; independent calibration | Focused SQLite record and migration tests | Module qualification |
| Refresh owner | `MatrixRefreshWorker` (package actor) | `MatrixRefreshWorker` (native worker thread) | composed by GLK | One owner per estate; coalesce, cancel/join, publish complete generations | Serving paths release coordinator isolation before wait | Lifecycle review |
| Storage errors | `MatrixRecordError` | `MatrixRecordError` (`rust/src/matrix/record_store/matrix_record_error.rs`) | public / pub | Same cases and failure/defer meaning; Rust adds `Storage(StorageError)` (Swift throws the StorageError itself), `Cancelled`, `ThreadUnavailable` | Record/publication tests | Module qualification |

### Training daemon and enrichment

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Threshold decision | `TrainingThresholdDecision` (`Training/TrainingThresholdDecision.swift`) | `TrainingThresholdDecision` (`rust/src/training/gate.rs`) | public / pub | identical | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Threshold gate | `TrainingThresholdGate` (`Training/ThresholdGate.swift`) | `TrainingThresholdGate` (`rust/src/training/gate.rs`) | public / pub | identical | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Daemon tick | `TrainingDaemonTick` (`Training/TrainingDaemonTick.swift`) | `TrainingDaemonTick` (`rust/src/training/daemon.rs`) | public / pub | identical | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Daemon report | `TrainingDaemonReport` (`Training/TrainingDaemonReport.swift`) | `TrainingDaemonReport` (`rust/src/training/daemon.rs`) | public / pub | identical | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Training daemon | `TrainingDaemon` (`Training/TrainingDaemon.swift`) | `TrainingDaemon` (`rust/src/training/daemon.rs`) | public / pub | Swift async tick / Rust sync (no async runtime: sanctioned) | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Enrichment pass result | `EnrichmentPassResult` (`Training/EnrichmentPassResult.swift`) | `EnrichmentPassResult` (`rust/src/training/pipeline.rs`) | public / pub | identical | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Enrichment pipeline | `EnrichmentPipeline` (`Training/EnrichmentPipeline.swift`) | `EnrichmentPipeline` (`rust/src/training/pipeline.rs`) | public / pub | identical | `training_parity.rs` / `TrainingDaemonTests.swift` | Confirmed |
| Enrichment proposal resolution | `GeniusLocusKit.resolveEnrichmentProposal` (`Brain/GeniusLocusKit+resolveEnrichmentProposal.swift`) | `EstateCoordinator::resolve_enrichment_proposal` (`rust/src/brain/enrichment_resolve.rs`) | public / pub | Swift async, `now: Date`; Rust sync, `now: i64` in epoch milliseconds; required in both. **BUG K-109:** the Rust method refuses a quiesced or draining estate with `EstateQuiesced`; the Swift method does not check mount state | `EnrichmentAcceptanceTests.swift` / `enrichment_acceptance_tests.rs` | Test callers only (R-227) |
| Enrichment status write | `GeniusLocusKit.updateEnrichmentStatus(in:rowID:newProvenance:changedBy:now:)` (`Brain/GeniusLocusKit+updateEnrichmentStatus.swift`) | `EstateCoordinator::update_enrichment_status` (`rust/src/brain/update_enrichment_status.rs`) | public / pub | Swift async, `now: Date`; Rust sync, `now: i64` in epoch milliseconds. Both: no mount-state check, no recall-generation bump. Absent row: Rust `UnderlyingEstateFailure`; Swift throws the LocusKit storage error unremapped | `EnrichmentRetryReadsTests.swift` / `enrichment_retry_reads_tests.rs` | Swift: NeuronKit maintenance; Rust: tests |
| Manifest read | `GeniusLocusKit.meta(in:key:)` (`Verbs/GeniusLocusKit+meta.swift`) | `EstateCoordinator::meta` (`rust/src/coordinator/meta.rs`) | public / pub | Swift async; Rust sync, `GeniusLocusKitError`. Stale-only: a quiesced or draining estate still reads. A lower failure: Rust `UnderlyingEstateFailure`; Swift throws the LocusKit error unremapped | `HandleAccessTests.swift` / `handle_access_tests.rs` | Swift: NeuronKit, AriaMcpKit; Rust: tests |
| Manifest write | `GeniusLocusKit.setMeta(in:key:value:)` (`Verbs/GeniusLocusKit+setMeta.swift`) | `EstateCoordinator::set_meta` (`rust/src/coordinator/set_meta.rs`) | public / pub | Swift async; Rust sync, `GeniusLocusKitError`. Mounted write: `EstateQuiesced` for a quiesced or draining estate; `InvalidManifest` for an estate setting key | `HandleAccessTests.swift`, `EstateSettingTests.swift` / `handle_access_tests.rs` | Swift: NeuronKit, AriaMcpKit; Rust: tests |
| Whole diary entry write | `GeniusLocusKit.addDiaryEntry(in:_:now: Date)` (`Brain/GeniusLocusKit+addDiaryEntry.swift`) | `EstateCoordinator::add_whole_diary_entry` (`rust/src/coordinator/add_whole_diary_entry.rs`) | public / pub | Same behaviour: keeps the caller's id and every field; empty embedding model id stored as "no-embedding"; no mount-state check. Swift `now` is required and seeds the estate clock only when the call builds the handle's diary store; `filedAt` is stored as given and `now` is never seeded from it; Rust takes no instant. A store refusal (a duplicate id): Rust `VerbDispatchError::Verb`; Swift throws the LocusKit error unremapped | `DreamingWritesDiaryTests.swift` / `dreaming_writes_diary_tests.rs` | Swift: NeuronKit, VaultKit, AriaMcpKit; Rust: tests |
| Vague recall | `GeniusLocusKit.vagueRecall(_:query:hitLimit:constituentsPerHit:totalConstituents:now: Date)` (`Verbs/GeniusLocusKit+vagueRecall.swift`) | `EstateCoordinator::vague_recall(&self, handle, query, hit_limit, constituents_per_hit, total_constituents)` (`rust/src/coordinator/vague_recall.rs`) | public / pub | The Swift `now` is required and seeds the KG store only when the withheld count builds it. The Rust twin takes no instant and reads no clock | none | Swift: AriaMcpKit |
| Search projection backfill gateway | `KGFactSearchProjectionBackfillGateway.run(storage:now: Date)` (`Migration/KGFactSearchProjectionBackfillGateway.swift`) | n/a (Swift only) | public | Runs the search-projection backfill with FactExtractionKit's builder injected. `now` is required: the instant the backfill's store open runs at; it stamps a fresh estate's manifest there | none | Swift only |

### Migration (MemPalace import + parallel run)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| External entry | `ExternalEntry` (`Migration/ExternalEntry.swift`) | `ExternalEntry` (`rust/src/migration/mod.rs`) | public / pub | identical | `MigrationAPITests.swift` (Swift) / `migration_parity.rs` (Rust) | Confirmed |
| External corpus | `ExternalCorpus` (`Migration/ExternalCorpus.swift`) | `ExternalCorpus` (`rust/src/migration/mod.rs`) | public / pub | identical (+ `hybrid_recall`) | `MigrationAPITests.swift` (Swift) / `migration_parity.rs` (Rust) | Confirmed |
| Migration report | `MigrationReport` (`Migration/MigrationTypes.swift`) | (none: Rust has no migration report type) | public / pub | Swift only | `MigrationAPITests.swift` | Confirmed (Swift-only) |
| Unmapped concept | `UnmappedConcept` (`Migration/UnmappedConcept.swift`) | (none: Rust has no unmapped-concept type) | public / pub | Swift only; the DTO is a field of Swift `MigrationReport` | `MigrationAPITests.swift` | Confirmed (Swift-only) |
| Migration warning | `MigrationWarning` (`Migration/MigrationWarning.swift`) | (none: Rust has no migration-warning type) | public / pub | Swift only; the DTO is a field of Swift `MigrationReport` | `MigrationAPITests.swift` | Confirmed (Swift-only) |
| Parallel capture mode | `ParallelCaptureMode` (`Migration/ParallelCaptureMode.swift`) | (Rust `ParallelRunHandle` ctor arg / enum in `migration` mod) | public / pub | Rust threads the mode through `ParallelRunHandle`; Swift names the standalone enum | `MigrationAPITests.swift` | Confirmed |
| Migration verification | `MigrationVerification` (`Migration/MigrationVerification.swift`) | (Rust `MigrationVerification` in `migration` mod) | public / pub | identical variants | `MigrationAPITests.swift` | Confirmed |
| Migration divergence | `MigrationDivergence` (`Migration/MigrationDivergence.swift`) | (payload of Rust `MigrationVerification::Diverged`) | public / pub | Rust carries divergence as the verification payload; Swift names the DTO | `MigrationAPITests.swift` | Confirmed |
| Migration error | `MigrationError` (`Migration/MigrationError.swift`) | `MigrationError` (`rust/src/migration/mod.rs`) | public / pub | same cases | `MigrationAPITests.swift` | Confirmed |
| Parallel run handle | `ParallelRunHandle` (actor, `Migration/ParallelRunHandle.swift`) | `ParallelRunHandle` (`rust/src/migration/mod.rs`) | public actor / pub struct | Swift async actor / Rust sync struct (no async runtime: sanctioned) | `MigrationAPITests.swift` | Confirmed |

### Recall cold-path seams

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Graph cache | `GraphCache` (protocol) | none: Swift-only cold-path seam | public protocol /:| Cold-path candidate-frontier graph lookup; held in `GeniusLocusKit` actor state. Rust recall does not yet wire a graph cache (follow-up, parallels the node-topology register seam) | `RecallDirectorTests.swift`, `RecallAbsentSignalTests.swift` (Swift) | Swift-only |
| Preference store | `PreferenceStore` (protocol) | none: Swift-only cold-path seam | public protocol /:| Cold-path preference-buffer lookup; held in `GeniusLocusKit` actor state. Rust recall does not yet wire a preference store (same follow-up as `GraphCache`) | `RecallDirectorTests.swift` (Swift) | Swift-only |

**Swift-only surfaces.** Two public protocols are present in Swift but have no
Rust counterpart yet, by deliberate deferral:

- `GraphCache`, `PreferenceStore`: the recall cold-path seams. Swift-only
  protocols held in actor state; the Rust recall path (`recall_scored`)
  does not yet wire them. The `col_graph` and `col_preference` scoring columns
  read 0.0 in Rust (no cache registered).

The node-topology coordinator register seam (`register_node_topology` /
`recall_tunnels` merge) is now fully wired in both ports: see the
`registerNodeTopology` section above.

Every other public concept (on the audit, projection, recovery, scheduler,
signal, matrix, training, grant, branch, verb, frame, and lexicon surfaces)
has a confirmed, test-bound counterpart in both ports.

No Apple-platform-binding types (Metal/BNNS/CoreML/CloudKit/Keychain) are
exported at the top level of GeniusLocusKit; the grant crypto uses the
in-repo `SubstrateKernel` (no CryptoKit).

---

## Swift/Rust Concordance: hydrate-on-launch

Both ports expose estate hydration: open an in-memory estate rebuilt from
a durable (SQLite) backend at launch.

### GeniusLocusKitSchema / composite_schema

| Concept | Swift | Rust | Notes |
|---|---|---|---|
| Composite schema declaration | `GeniusLocusKitSchema.estateSchemaDeclaration: SchemaDeclaration` (`GeniusLocusKitSchema.swift`) | `composite_schema() -> SchemaDeclaration` (`hydration.rs`) | kitID / kit_id = "GeniusLocusKit". Version is the live sum of the twelve component schema versions, identical in both ports (SPEC I-16). The current declaration excludes standalone Corpus document/passage/chunk tables. Historical v7 conversion lives only in the optional floor-selected migration capsule, not this declaration or the core runtime. Component and composite cannot drift; conformance-tested by `CompositeSchemaVersionTests` / `composite_schema_signature_tests.rs`. |

### Hydrate-on-open surface

| Concept | Swift | Rust | Notes |
|---|---|---|---|
| Open with hydration | `GeniusLocusKit.open(inMemory: any Storage, owner: OwnerCredentials, hydrateFrom: any Storage, now: Date) async throws -> EstateHandle` (`GeniusLocusKit+openInMemory.swift`) | `open_hydrating(in_memory: Arc<InMemoryStorage>, durable: &dyn Storage, owner: OwnerCredentials, now: i64) -> Result<HydratedEstate, HydrateError>` (`hydration.rs`) | Phases 1-3 are the same in both ports: schema open both sides → one replication hydrate (rows + `_storagekit_audit` events) → Estate::open. Phase 4 and 5 differ. **BUG K-451:** Swift loads the persisted matrix generation and folds forward; Rust always runs `MatrixTier::full_rebuild` at open and persists nothing until a later refresh. **Swift** phase 4 is an audit replay inside the matrix refresh (a transient UnifiedAuditLog, no GLK-level log); phase 5 loads the persisted active matrix generation and folds the replayed log forward into it (MatrixTier.fullRebuild when no generation exists), recomputes decayed C and T, and publishes a new generation unless frozen; then registration stores the tier in `matrixTiers[handle]` and returns the handle. **Rust** phase 4 is the drawer-walk audit feed plus a synthetic-verb pass over `_storagekit_audit`, into a stored UnifiedAuditLog; phase 5 is `MatrixTier::full_rebuild`, both passes, always from the log, with no load of a persisted generation; `EstateCoordinator::open_hydrating` then registers the estate, log and tier (`register_matrix_tier`). The first subsequent matrix refresh (`request_matrix_refresh` / `MatrixRefreshWorker`) loads the persisted generation copied by hydrate and folds forward, or fully rebuilds when none exists. Rust's `open_hydrating` returns `HydratedEstate`. Its `now` is epoch milliseconds (K-607): it is passed to `InMemoryDrawerStore::with_storage`, which writes the manifest `created_at` and `last_modified` from it and seeds the HLC from it when no generator is injected. |
| Flush in-memory → durable | `GeniusLocusKit.flush(from: any Storage, into: any Storage) async throws -> ReplicationCursor` (`GeniusLocusKit+flush.swift`) | `glk_flush(in_memory: &dyn Storage, durable: &dyn Storage) -> Result<ReplicationCursor, ReplicationError>` (`hydration.rs`, re-exported as `glk_flush`) | Opens both backends with composite schema then calls replication::flush. |
| Hydrate result | `EstateHandle` (handle to actor-registered estate) | `pub struct HydratedEstate { pub estate: Estate, pub recall_store: Arc<dyn DrawerStore>, pub unified_log: UnifiedAuditLog, pub matrix_tier: MatrixTier, pub storage: Arc<dyn Storage> }` (`hydration.rs`) | Swift actor stores tier in `matrixTiers[handle]`. Rust `EstateCoordinator::open_hydrating` admits the estate through `open_estate_directly` and registers the log and tier. |
| Hydrate error | `GeniusLocusKitError` (Swift bubbles native errors) | `pub enum HydrateError { Replication(String), Estate(String), AuditFeed(String), Coordinator(String) }` (`hydration.rs`) | Rust stores `ReplicationError` as formatted string: `ReplicationError` only derives `Debug+PartialEq` (not `Clone+Eq`); formatting at boundary preserves full diagnostic while allowing `HydrateError: Clone+Eq`. |
| Register hydrated estate | `open(inMemory:owner:hydrateFrom:now:)` registers into actor; the tier is installed by `rebuildDerivedAccelerators(for:now:frozen:)`, where `now` is required with no default | `EstateCoordinator::open_estate_directly(&mut self, estate: Estate, storage: Arc<dyn Storage>, zoom_window_low: i64, zoom_window_high: i64) -> Result<EstateHandle, GeniusLocusKitError>` (`rust/src/hydration/estate_coordinator_open_estate_directly.rs`) | Used by the hydration path to admit an already-opened `Estate` without a second `Estate::open` call. Registers the backing storage and a grant store. The `storages[handle]` entry lets `request_matrix_refresh` / `MatrixRefreshWorker` load the copied persisted matrix generation and fold forward. Also available to tests. The Rust tier install is `EstateCoordinator::rebuild_derived_accelerators(&mut self, handle, now_millis: i64)`, documented below. |

### Derived accelerator rebuild

Swift: `GeniusLocusKit.rebuildDerivedAccelerators(for handle: EstateHandle, now: Date, frozen: Bool = false) async throws` (`GeniusLocusKit+rebuildDerivedAccelerators.swift`) installs the matrix tier for an open estate. It is called after either open: the hydrated `open(inMemory:owner:hydrateFrom:now:)`, which calls it itself, or a plain `open(storage:owner:)`, which production hosts follow with it. `now` is required with no default: it stamps the generation and is the clock for time-dependent decay. `frozen` defaults to false. The method bumps the recall generation at entry and exit and installs the matrix tier for the handle. A handle with registered storage has its matrix refresh requested at `now`, waits for its worker, and installs the resulting tier, decayed at `now` under the shared rule below; the refresh publishes a new generation unless the handle is frozen. A handle is frozen when `frozen` is true or it is in `matrixFrozenHandles` (an estate opened frozen). On a frozen handle the tier is still rebuilt and installed in memory, but no generation is published and the vector sidecar is not flushed. On an unfrozen handle the registered vector sidecar is flushed after the rebuild. A handle with no registered storage is not an error: no matrix worker can be created for it, so the tier is rebuilt in place from the handle's audit log and drawers, deterministic in `now`, as the Rust port does, and the frozen rule above applies to that rebuild as it does to the registered branch. `GeniusLocusKitError.estateQuiesced(estateUUID:)` is thrown when the handle is quiesced or draining, both at entry and after the refresh suspension (a handle that began draining while the refresh ran). `GeniusLocusKitError.estateNotOpen` is thrown only when the handle is not registered (stale), or when it was closed or its matrix worker was replaced while the refresh ran. After the refresh suspension the refusals are ordered: `estateNotOpen` first, then a refresh worker error, thrown as that error, then `estateQuiesced`, which is reported only for a refresh that succeeded. A refusal after the suspension does not undo a generation already published and installed, so `estateQuiesced` does not mean nothing happened.

Rust: `EstateCoordinator::rebuild_derived_accelerators(&mut self, handle: &EstateHandle, now_millis: i64) -> Result<(), VerbDispatchError>` (`rust/src/coordinator/rebuild_derived_accelerators.rs`). `now_millis` is required and is epoch milliseconds. It bumps the recall generation before it checks the handle. Both branches reach `estate_for_verb`, the registered-storage branch through `request_matrix_refresh` and the in-memory branch through `current_audit_log`: a stale handle, or a handle closed or whose matrix worker was replaced during the refresh, is refused with `VerbDispatchError::EstateNotOpen`; a quiesced or draining handle is refused with `VerbDispatchError::EstateQuiesced` at entry. An estate with registered storage gets a matrix refresh requested and waited on, and a refresh failure returns `VerbDispatchError::Verb`, mapped as in the matrix-errors paragraph (`UnderlyingEstateFailure`, or `UnderlyingStorageFailure` for a storage error); a bare in-memory estate is rebuilt in place from its audit log and drawers. On a frozen handle, one in `matrix_frozen_handles`, the tier is still rebuilt and installed in memory, but no generation is published and the vector sidecar is not flushed, on either branch. On any other handle the registered vector sidecar, if any, is flushed after the rebuild. Swift's per-call `frozen:` argument has no Rust counterpart: Rust takes the frozen state at open only, held in `matrix_frozen_handles`. The wait is not followed by a quiesce check: `&mut self` is held through `ticket.wait()`, so no quiesce can interleave there, and the wait error takes the same mapping.

Both ports keep the storage-backed result decayed at the caller's `now`. When the refresh joins a matrix pass already running at another `now` (its stamp, `decayedAsOfMs` / `decayed_as_of_ms`, differs), the rebuild waits for that pass, requests the refresh again through the same owner, and repeats until the installed tier's stamp equals this call's `now`. Each wait ends one pass, so the loop ends. The decayed C and T are recomputed at that `now`; the stamp is never assigned alone. A joined pass already decayed at this `now` is accepted as it stands. Standing temporal and training requests keep their coalescing unchanged. The stamp and `now` are epoch milliseconds in both ports; Swift's `now: Date` and Rust's `now_millis` name that clock. Neither signature changes.

The frozen rule also governs the sidecar flush that `drain` makes after quiescing (see the lifecycle block): a frozen estate performs no sidecar write on drain.

### Matrix rebuild concordance (full_rebuild)

Both passes must run in sequence for a fully-populated `MatrixTier`:

| Pass | Swift | Rust | What it populates |
|---|---|---|---|
| Pass 1 | `MatrixTier.rebuild(from:)` | `MatrixTier::rebuild(log)` | F, O, C matrices; `liveRowCount` / `live_row_count`; `lastHLC` / `last_hlc` |
| Pass 2 | `MatrixTier.rebuildTemporal(from:)` | `MatrixTier::rebuild_temporal(log)` | T matrix; `temporalWatermarkHLC` / `temporal_watermark_hlc` |
| Both | `MatrixTier.fullRebuild(from:eventTimes:) -> MatrixTier` (`Matrix/MatrixTier+fullRebuild.swift`) | `MatrixTier::full_rebuild(log: &UnifiedAuditLog, event_times: &HashMap<EntryUUID, i64>) -> Self` (`matrix/matrix/matrix_tier/full_rebuild.rs`) | Runs rebuild + rebuild_temporal and merges into one tier. Swift merges via `addT`/`temporalWatermarkHLC` (inside-type access). Rust merges via direct field assignment. |

A `temporalWatermarkHLC == .zero` / `temporal_watermark_hlc == HLC::ZERO` on
a hydrated tier is a correctness signal that `full_rebuild` skipped pass 2.
Both round-trip test suites assert this condition.

### Hydrate round-trip test coverage

| Test | Swift file | Rust file |
|---|---|---|
| Drawers + KGFacts recall equivalence | `HydrateRoundTripTests.hydrateRoundTripDrawersAndKGFacts` | `hydrate_parity::hydrate_round_trip_drawers_and_kg_facts` |
| Matrix tier state equivalence (two-pass rebuild) | `HydrateRoundTripTests.hydrateRoundTripMatrixTierEquivalence` | `hydrate_parity::hydrate_round_trip_matrix_tier_equivalence` |

### Hydrate sequence schema gate

The `replication::hydrate` / `StorageReplicator.hydrate` gate checks that
both source and destination report schema version ≥ `schema.version`. The
composite GLK schema must be opened on BOTH backends before calling hydrate or
flush. Its version is the live sum of twelve component schema versions, the same
sum in the same order in both ports: LocusKit, VectorStore, VectorRepresentationClaims,
attached Corpus, EstateFormatStore, grants, MatrixRecordStore, DerivationStore,
FactDerivationBindingStore, WingLexiconStore payload, FactCanonicalValueStore,
PreferredWorkerStore. The version is not restated as a number; the symbols are
`GeniusLocusKitSchema.version` (Swift) and `composite_schema().version` (Rust).

- **Swift**: `storage.open(schema: GeniusLocusKitSchema.estateSchemaDeclaration)` on both.
  For SQLite this is `CREATE TABLE IF NOT EXISTS` + version bump (idempotent).
  For InMemory this applies migrations only if `schema_version < schema.version`.
- **Rust**: `storage.open(&composite_schema())` on both (same idempotency rules).

---

---

## IntellectusLib Telemetry

### Dependency

GeniusLocusKit depends on `IntellectusLib` (the zero-dependency
telemetry leaf library). This dependency is additive and non-inverting:
`GeniusLocusKit` (composition layer) → `IntellectusLib` (floor).

- **Swift**: `Package.swift` target `GeniusLocusKit` declares
  `.product(name: "IntellectusLib", package: "IntellectusLib")` in both
  `target` and `testTarget` dependencies. Citation:
  `the package-dependency rule`.
- **Rust**: `Cargo.toml` declares
  `intellectus-lib = { path = "../../../libs/IntellectusLib/rust" }`.
  Citation: `the package-dependency rule` (Rust layering
  equivalent: no inversion rule).

### Swift surface

```swift
// In GLKMetricName.swift and glkEmit.swift:
enum GLKMetricName {
    static let mountStateTransition = "geniuslocus.estate.mount_state_transition"
    static let provision           = "geniuslocus.estate.provision"
    static let nounCount           = "geniuslocus.estate.noun_count"
    static let verbError           = "geniuslocus.estate.verb_error"
}

@inline(__always)
func glkEmit(name: String, value: Double, tags: [String: String], now: Date)

// Verbs/GeniusLocusKit+remap.swift — extended remap with estate_id (default ""):
internal func remap(verb: String, estateID: String = "", error: Error) -> Error
```

All emit sites inside `open`, `close`, `provision`, `quiesce`, `drain`,
and the ARIA verb `remap` call sites pass
`estateID: handle.estateUUID.uuidString`. The `remap` call sites are not
confined to `Verbs/GeniusLocusKit+remap.swift`: `Verbs/GeniusLocusKit+setMeta.swift`, `Verbs/GeniusLocusKit+setSubjectRepresentation.swift`,
`Verbs/GeniusLocusKit+setSSCFacts.swift`, `GeniusLocusKit+EncoderManifestKeys.swift` and `GeniusLocusKit+CrossEncoderLimits.swift` call it too.
The Swift `remap` emits before any return, so it emits for the
`NotSupported` and not-yet-implemented errors as well when `estateID` is
non-empty.

### Rust surface

```rust
// In telemetry.rs:
pub mod metric_names {
    pub const MOUNT_STATE_TRANSITION: &str = "geniuslocus.estate.mount_state_transition";
    pub const PROVISION:              &str = "geniuslocus.estate.provision";
    pub const NOUN_COUNT:             &str = "geniuslocus.estate.noun_count";
    pub const VERB_ERROR:             &str = "geniuslocus.estate.verb_error";
}
pub fn now_secs() -> f64;

// glk_emit! macro (rust/src/telemetry.rs):
glk_emit!(metric_names::MOUNT_STATE_TRANSITION, 1.0, { /* HashMap */ });

// coordinator/remap.rs — extended remap signature:
pub(crate) fn remap(verb: &str, estate_id: &str, error: LocusKitError) -> VerbError

// uuid_to_str helper:
fn uuid_to_str(bytes: &[u8; 16]) -> String
```

The ARIA verb `remap` call sites pass `&uuid_to_str(&handle.estate_uuid)`.
Utility method call sites (e.g. `add_kg_fact`, `recall_kg_facts`) pass `""`
(no metric emitted). The Rust `remap` returns the `NotSupported` and
not-yet-implemented `InvalidContent` errors, which map to
`NotSupportedByEstate`, before its emission, so for those two errors it
emits no metric. The Swift `remap` emits for them when `estateID` is
non-empty.

### Test isolation pattern

Both ports use a process-wide lock to prevent concurrent tests from
leaking metrics into each other's capturing sinks:

- **Swift**: `IntellectusTestMutex` (actor-based FIFO cooperative mutex)
  defined in `Tests/.../IntellectusTestMutex.swift`. Every test that
  touches the singleton calls `withIntellectusLock { ... }`.
- **Rust**: `static GLOBAL_LOCK: OnceLock<Mutex<()>>` with `into_inner()`
  poison recovery. Every test calls `global_lock()` first.

---

## Swift/Rust Concordance: topology graph surface (relocated to NeuronKit)

`graphTopology` and the `GraphTopology*` types moved to NeuronKit: analysis
is the algorithms layer's lane, and GLK gained no replacement symbols (the
caller, aria-mcp, reads the estate through GLK's existing raw surface and
hands plain descriptors to NeuronKit). See
`NEURONKIT_INTERFACE.md` § topology-analysis for the current
signatures in both legs, and `NEURONKIT_SPEC.md` § TOPOLOGY_ANALYSIS
for the contract.

---

## Estate read surface for NeuronKit

### Swift interface

```swift
// Temporal fingerprint forwarding (Brain/GeniusLocusKit+glkFingerprintsCaptured.swift, Brain/GeniusLocusKit+glkFingerprintBitSeries.swift) — NeuronKit B-1:
// Forward DrawerStore temporal reads through the GLK estate surface so
// NeuronKit never imports LocusKit directly. Uses the DrawerStore
// lazy-cache pattern (storages[handle] → DrawerStore cached in
// fingerprintStores[handle]).

/// Returns fingerprints of all non-tombstoned drawers captured in `window`.
/// Forwards to DrawerStore.fingerprintsCaptured(in:).
/// - Throws: `.estateNotOpen` for a stale handle; SQLite errors on failure.
public func glkFingerprintsCaptured(
    in handle: EstateHandle,
    window: ClosedRange<Date>
) async throws -> [Fingerprint256]

/// Returns a time-bucketed bit series for one fingerprint bit position.
/// Forwards to DrawerStore.fingerprintBitSeries(bit:bucketSeconds:bucketCount:endingAt:).
/// Result is `bucketCount` Bools, index 0 = oldest.
/// - Throws: `.estateNotOpen`; `.invalidContent` on bad parameters.
public func glkFingerprintBitSeries(
    in handle: EstateHandle,
    bit: Int,
    bucketSeconds: Int,
    bucketCount: Int,
    endingAt: Date
) async throws -> [Bool]

// Lag-pair derivation (Brain/GeniusLocusKit+glkEventLagPairs.swift) — NeuronKit B-1:
// Reads UnifiedAuditLog and returns entries in the TemporalCausalityFold
// input shape. Caller passes the result to TemporalCausalityFold.fold.

/// Returns HLC-ascending TemporalAuditEntry values filtered to `window`.
/// Only Capture and Expunge verbs produce non-empty field coordinates.
/// Returns [] rather than throwing if no audit log exists for the handle.
/// - Throws: `.estateNotOpen` for a stale handle.
public func glkEventLagPairs(
    in handle: EstateHandle,
    window: ClosedRange<Date>,
    lagBuckets: [Int] = MatrixTier.lagBuckets,
    // Non-nil: only entries whose rowID is in the set contribute (pass
    // glkDrawerIDsForEventTimeWindow(in:window:) to gate by drawer eventTime);
    // nil includes every drawer in the HLC window.
    allowedRowIDs: Set<String>? = nil
) async throws -> [TemporalAuditEntry]

// Calibration reads/writes (Brain/GeniusLocusKit+glkCalibrationCurve.swift) — NeuronKit B-1:
// Per-model 20-bucket calibration curve. Lazy decay applied at write time.

/// Returns the 20-bucket calibration curve for `modelID`, or nil if unknown.
/// - Throws: `.estateNotOpen` for a stale handle.
public func glkCalibrationCurve(
    for handle: EstateHandle,
    modelID: String
) async throws -> MatrixCalibrationCurve?

/// Record one LLM prediction outcome. Applies 30-day-half-life lazy decay
/// before recording. Persists the model's twenty buckets and timestamp atomically.
/// - Throws: `.estateNotOpen`; underlying persistence errors.
public func glkRecordCalibrationOutcome(
    for handle: EstateHandle,
    modelID: String,
    claimedConfidence: Float,
    succeeded: Bool,
    at now: Date
) async throws

```

**Source files:**
- `Sources/GeniusLocusKit/Brain/GeniusLocusKit+glkFingerprintsCaptured.swift`, `Sources/GeniusLocusKit/Brain/GeniusLocusKit+glkFingerprintBitSeries.swift`
- `Sources/GeniusLocusKit/Brain/GeniusLocusKit+glkEventLagPairs.swift`
- `Sources/GeniusLocusKit/Brain/GeniusLocusKit+glkCalibrationCurve.swift`
- `Sources/GeniusLocusKit/Matrix/MatrixCalibrationBucket.swift` and `MatrixCalibrationCurve.swift` (decay methods)

### Rust interface

```rust
// Per-window fingerprint read — mirror of glkFingerprintsCaptured.
// Forwards EstateCoordinator → Estate::fingerprints_captured_in →
// DrawerStore::fingerprints_captured_in. Returns the fingerprints of every
// non-tombstoned drawer captured in the closed epoch-seconds window
// [start_epoch, end_epoch], HLC-ascending. The Moment lens (CognitionKit)
// reads both its windows through this surface so aria-mcp/NeuronKit never
// touch the LocusKit store directly (B-1).
impl EstateCoordinator {
    pub fn glk_fingerprints_captured(
        &self,
        handle: &EstateHandle,
        start_epoch: i64,
        end_epoch: i64,
    ) -> Result<Vec<Fingerprint256>, VerbDispatchError>;
}

// Pure function mirroring glkEventLagPairs (brain/event_lag_pairs.rs).
// Caller supplies a pre-sorted (ordered_entries()) slice and ms window bounds.
pub fn event_lag_pairs(
    entries: &[UnifiedAuditEntry],
    lower_ms: i64,
    upper_ms: i64,
) -> Vec<TemporalAuditEntry>

// Decay-aware calibration record (matrix/calibration.rs).
// now_unix_secs is seconds since Unix epoch.
impl MatrixCalibrationRegistry {
    pub fn record_with_decay(
        &mut self,
        model_id: &str,
        claimed_confidence: f32,
        outcome: MatrixCalibrationOutcome,
        now_unix_secs: f64,
        half_life_days: f64,
    );
}

// Bucket and curve decay helpers.
impl MatrixCalibrationBucket {
    pub fn apply_decay(&mut self, factor: f64);
}
impl MatrixCalibrationCurve {
    pub fn apply_decay(&mut self, elapsed_days: f64, half_life_days: f64);
}
```

**Rust source files:**
- `rust/src/brain/event_lag_pairs.rs`
- `rust/src/matrix/calibration.rs`

**Conformance gate:** `tests/dormant_surfaces.rs`, 14 tests covering all
coord encodings, window filter, ordering, calibration round-trip, and 30-day
decay math. Same fixture constants as `GLKDormantSurfacesTests.swift`.

### Estate node tree (S-517)

The estate's node tree as NeuronKit reads it: wings, rooms and chests, with
live drawer counts and a hidden flag. One read, both ports.

```swift
public enum EstateTreeNodeKind: String, Sendable, Equatable, Codable { case wing, room, chest }

public struct EstateTreeDrawerGroup: Sendable, Equatable {
    /// Live drawers filed directly on the room (not in a chest).
    public let liveDrawerCount: Int
    /// True when none of those drawers is visible.
    public let isHidden: Bool
}

public struct EstateTreeNode: Sendable, Equatable {
    /// Lowercase hyphenated UUID.
    public let id: String
    /// Lowercase. A wing's parent is the estate root node.
    public let parentId: String
    /// 1 wing, 2 room, 3 chest.
    public let depth: Int
    public let kind: EstateTreeNodeKind
    /// Live drawers in the node's subtree.
    public let liveDrawerCount: Int
    /// True when no live drawer in the subtree is visible.
    public let isHidden: Bool
    /// The node's display name; nil when hidden, always nil for a chest.
    public let displayName: String?
    /// Rooms only; nil when no drawer is filed directly on the room.
    public let directDrawers: EstateTreeDrawerGroup?
}

public struct EstateNodeTree: Sendable, Equatable {
    public let rootId: String
    public let nodes: [EstateTreeNode]
}

extension GeniusLocusKit {
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle.
    public func estateNodeTree(in handle: EstateHandle) async throws -> EstateNodeTree
}
```

The value types have public memberwise initializers.

**Source files:**
- `Sources/GeniusLocusKit/NodeTree/EstateTreeNodeKind.swift`
- `Sources/GeniusLocusKit/NodeTree/EstateTreeDrawerGroup.swift`
- `Sources/GeniusLocusKit/NodeTree/EstateTreeNode.swift`
- `Sources/GeniusLocusKit/NodeTree/EstateNodeTree.swift`
- `Sources/GeniusLocusKit/NodeTree/GeniusLocusKit+EstateNodeTree.swift`

```rust
// Re-exported as genius_locus_kit::coordinator::{EstateNodeTree, EstateTreeNode,
// EstateTreeNodeKind, EstateTreeDrawerGroup}.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateTreeNodeKind { Wing, Room, Chest }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateTreeDrawerGroup {
    pub live_drawer_count: usize,
    pub is_hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateTreeNode {
    pub id: String,
    pub parent_id: String,
    pub depth: i32,
    pub kind: EstateTreeNodeKind,
    pub live_drawer_count: usize,
    pub is_hidden: bool,
    pub display_name: Option<String>,
    pub direct_drawers: Option<EstateTreeDrawerGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateNodeTree {
    pub root_id: String,
    pub nodes: Vec<EstateTreeNode>,
}

impl EstateCoordinator {
    // A stale handle returns GeniusLocusKitError::EstateNotOpen.
    pub fn estate_node_tree(&self, handle: &EstateHandle)
        -> Result<EstateNodeTree, GeniusLocusKitError>;
}
```

The fields mean what the Swift fields above say.

**Rust source files:**
- `rust/src/coordinator/estate_tree_node_kind.rs`
- `rust/src/coordinator/estate_tree_drawer_group.rs`
- `rust/src/coordinator/estate_tree_node.rs`
- `rust/src/coordinator/estate_node_tree.rs`
- `rust/src/coordinator/estate_node_tree_read.rs`

**Behaviour (both ports):**
- The tree holds the estate's active wings, their active rooms, and each
  room's active chests. An estate with no root node (Rust: no node store or
  no root node) returns an empty tree: `rootId` `""` and no nodes.
- A node's live count is the live (not tombstoned) drawers in its subtree. A
  chest counts its own drawers; a room counts its direct drawers plus its
  chests; a wing counts its rooms.
- A node is hidden when no live drawer in its subtree is visible. A drawer is
  visible when its sensitivity allows bulk export (normal or elevated). A node
  with no live drawer is hidden. The count and the hidden flag come from the
  same drawer rows.
- A hidden node has no display name. A chest never has a display name, hidden
  or not.
- A room with drawers filed directly on it carries a direct-drawers group: their
  live count and a hidden flag, set when none of them is visible. Counts are true counts: never
  capped at the chest capacity (500) and never split.
- Nodes come in pre-order: each wing, then each of its rooms, each room
  followed by its chests. Wings and rooms are in lookup-name order; chests in
  name order.
- Ids are lowercase in both ports.

**Tests:** Swift `EstateNodeTreeTests` (integration) and
`EstateNodeTreeAssemblerTests` (unit); Rust
`rust/tests/integration/estate_node_tree_tests.rs` and the assembler's unit
tests.

**Chest-held drawers in name resolution.** Rust
`EstateCoordinator::try_resolve_drawer_node_names` maps a drawer whose parent
is a chest to its room's (wing, room), as Swift `resolveNodeNames` does. It
never returns a chest's name. The Wing and Room grant scopes in `federated_recall`
apply the same chest rule, so those grants match the drawers held in the
room's chests.

**Topology change signature.** Swift
`topologyChangeSignature(for:)` and Rust `EstateCoordinator::topology_change_signature(&self, handle: &EstateHandle) -> Result<String, VerbDispatchError>` return eleven comma-separated counts, in this
order: audit rows, tunnels, KG facts, retired tunnels, endorsed tunnels,
contested tunnels, proposed tunnels, superseded tunnels, withdrawn tunnels,
node rows, tombstoned node rows. Tunnel and node counts include tombstoned
rows. A stale handle returns `"0,0,0,0,0,0,0,0,0,0,0"`, which does not
equal an empty open estate: that estate carries its root node. A single
tunnel review edit changes the signature: a retire, a first endorsement, an
objection after an endorsement (contested), or an objection with no
endorsement (withdrawn). So does a single node insert, node tombstone or
chest revival. Paired opposite edits on different tunnels or nodes can leave
the counts unchanged. Both ports produce equal strings for the same estate. Rust
returns `Ok` with the eleven-zero string when the handle is not open, and maps a
storage failure to `VerbDispatchError`. A quiesced or draining estate is refused:
Swift throws `GeniusLocusKitError.estateQuiesced`, Rust returns
`Err(VerbDispatchError)` carrying `EstateQuiesced`.

---

## Swift/Rust Concordance: additional public types

Types present in the GLK source but not yet covered by a named concordance
section above.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Write execution mode | `WriteMode` (`Intake/WriteMode.swift`) | `WriteMode` (`rust/src/intake.rs`) | public enum / pub enum | identical 2-case enum (regular/Regular, impatient/Impatient) | `EncodeIntakeTests.swift` / `encode_intake_parity` | Confirmed |
| Expunge sweep result | `ExpungeIntegritySweepResult` (`Verbs/ExpungeIntegritySweepResult.swift`) | `ExpungeIntegritySweepResult` (`rust/src/coordinator/expunge_integrity_sweep_result.rs`) | public struct / pub struct | identical 3-field struct (remediatedCount/remediated_count, orphanedCount/orphaned_count, perRowErrors/per_row_errors) | `ExpungeIntegritySweepTests.swift` / `expunge_integrity_sweep.rs` | Confirmed |
| Recall origin tag | `RecallOrigin` (`RecallDirector/RecallOrigin.swift`) | `RecallOrigin` (`rust/src/recall.rs`) | public enum / pub enum | identical 2-case enum (external/External, internal/Internal); `.external` is passed only at the ARIA_MCP boundary and queues recall-trace rows, `.internal` never does | `RecallDirectorTests.swift` / `recall_fetch_tests.rs`, `signal_only_recall_tests.rs` | Confirmed |
| Recall fusion steering | `RecallShape` (`RecallDirector/RecallShape.swift`) | `RecallShape` (`rust/src/recall.rs`) | public struct / pub struct | signed `laneWeights`/`lane_weights` (retrieval keys `locus`/`bm25`/`hamming`/`dense`/`dense:<modelID>` + matrix/graph/preference keys `fieldFit`/`coOccurrence`/`temporal`/`graph`/`preference` + column-budget keys `signal:*` (`RecallShape.SignalKey` / `RecallShape::SIGNAL_*`), missing ⇒ 1.0) + `antiSimilarLanes`/`anti_similar_lanes` (FARTHEST dense lanes) + optional clamped `frontierK`/`frontier_k`; `weight(for:)`/`weight()`, `isAntiSimilar(_:)`/`is_anti_similar()`, and `effectiveFrontierK`/`effective_frontier_k` accessors; `[64,256]` frontier envelope | `RecallShapeSignedWeightTests.swift` + `RecallShapeAntiSimilarTests.swift` + `RecallShapeMatrixSteerTests.swift` / `recall_shape_signed_weight_parity` + `recall_shape_anti_similar_parity` + `recall_shape_matrix_steer_parity` | Confirmed |
| Serial-lane dispatcher | n/a | `CoordinatorDispatcher` (`rust/src/brain/scheduler/serial_lane/coordinator_dispatcher.rs`) |/ pub struct | Rust-only internal dispatcher for the serial scheduling lane; no Swift parity (Brain scheduling is async actor lanes in Swift) | `coordinator_dispatcher_tests.rs` | Confirmed (Rust-only) |
| Serial-lane noop dispatcher | n/a | `NoopDispatcher` (`rust/src/brain/scheduler/serial_lane/noop_dispatcher.rs`) |/ test-only | Rust test stub gated `#[cfg(any(test, feature = "test-seams"))]`: compiled OUT of the production binary (not a shipped public symbol). Integration tests reach it via the `test-seams` feature. No Swift equivalent | scheduler/standing-signals/rag-wiring/coordinator-dispatcher parity tests | Confirmed (test-only) |
| Encode rider test seam | n/a | `run_encode_rider_seam` (`rust/src/run_encode_rider_seam.rs`) |/ test-only | Rust test seam gated `#[cfg(feature = "test-seams")]`: compiled OUT of the production binary. Forwards to the crate-private encode rider so the integration test can drive it with a recording fold and its own session id. No Swift equivalent (the Swift twin drives the rider through `wireCorpusRoomRollup` and a real drain) | `rust/tests/integration/encode_rider_tests.rs` | Confirmed (test-only) |
| Room-rollup burst hold test seam | n/a (Swift sets pendingRoomRollups through @testable) | pub fn hold_room_rollup_burst(&self, handle: &EstateHandle) -> bool (rust/src/coordinator/hold_room_rollup_burst.rs, #[cfg(feature = "test-seams")]) | test-only | holds a burst pending on the registered rollup watch; false when none | rust/tests/integration/wire_corpus_rollup_recovery.rs | Confirmed (test-only) |
| Root-rebuild step probe | `ForegroundGate.rootRebuildStepProbe` (`@TaskLocal`, DEBUG) | `brain::duty_queue::set_root_rebuild_step_probe` (`test` or `test-seams`) | test-only | Runs just before the duty checks the gate for each chest or room | Root-rebuild gate tests | Confirmed (test-only) |
| Fact write-chunk probe | `ForegroundGate.factWriteChunkProbe` (`@TaskLocal`, DEBUG) | `EstateCoordinator::set_fact_write_chunk_probe(probe: Option<Box<dyn Fn()>>)` (associated fn, thread-local, `test-seams`) | test-only | Runs just before fact encoding checks the gate for each write chunk of 8 facts (ADR 0255) | Fact-vector give-way tests | Confirmed (test-only) |
| Drawer-read counting test support | target `GeniusLocusKitTestSupport`: `CountingStorage` (`Tests/GeniusLocusKitTestSupport/CountingStorage.swift`, a `Storage` wrapper whose private row store counts `query` / `querySkipCorrupt` reads of the `drawers` table; counter in `reads`), `DrawerReads` and `DrawerReads.measure` (`Tests/GeniusLocusKitTestSupport/DrawerReads.swift`: calls and rows, counted only while the closure runs) | Rust module `test_support` (`rust/src/test_support.rs`): `CountingStorage` (a `Storage` wrapper whose row store counts reads of the `drawers` table), `DrawerReads` (the counter: calls and rows), `DrawerReads::measure` (counts reads only while the closure runs) and `cohort_records` (`rust/src/test_support/cohort_records.rs`, forwards to the crate-private `crate::cohort_records::cohort_records` for the integration program) | public / pub, test-only | Swift: a test-support target, never linked by product targets. Rust: gated `#[cfg(any(test, feature = "test-seams"))]`, compiled OUT of the production binary; `pub` because the `tests/` program is a separate crate and reaches it through the `test-seams` feature. Not product surface | `ImportTailCostTests.swift` + `DrainDutyCostTests.swift` + `Integration/GeniusLocusKitIntegrationTests/CohortRecordsTests.swift` / `rust/tests/import_tail_cost_tests.rs`, `rust/tests/drain_duty_cost_tests.rs`, `rust/tests/integration/cohort_records_tests.rs` | Confirmed (test-only) |
| Span-encoder install test seam | Swift `@_spi(Testing) public func installSpanEncoderForTesting(_:for:)` on `GeniusLocusKit` | Rust `pub fn install_span_encoder_for_testing` on `EstateCoordinator` under `#[cfg(any(test, feature = "test-seams"))]` | test-only | registers the encoder watched, as activation does, so a lane-fatal error from it makes the lane dead (§ Span encoder activation, "Dead lane"); does nothing while the lane is dead; the shipped build never calls it | `GeniusLocusKit+InstallSpanEncoderForTestingTests.swift` / `rust/tests/integration/install_span_encoder_for_testing_tests.rs`, `rust/tests/integration/span_encoder_dead_lane_tests.rs` | Confirmed (test-only) |
| Span-rerank head test seam | n/a | Rust `pub fn span_rerank_head_for_testing(&self, handle) -> Option<usize>` on `EstateCoordinator` under `#[cfg(any(test, feature = "test-seams"))]` | test-only | returns the registered span-rerank source's head; `None` when nothing is registered or the lane is dead; no Swift twin; the shipped build never calls it | `rust/src/brain/span_rerank_head_for_testing.rs` | Confirmed (test-only) |
| Lane-off log line count test seam | Swift internal `encoderLaneOffLines` (read through `@testable`) | Rust `pub fn encoder_lane_off_lines(&self) -> usize` on `EstateCoordinator` under `#[cfg(any(test, feature = "test-seams"))]` | test-only | the number of lane-off log lines the kit instance has written, so a test proves one line per handle per open; the shipped build never reads it | `rust/src/coordinator/encoder_lane_off_lines.rs`; the lane-off duty tests, both ports | Confirmed (test-only) |
| Fact-extraction permit test seam | Swift `@_spi(Testing) public func permitFactExtractionForTesting(for:now:)` on `GeniusLocusKit` | Rust `pub fn permit_fact_extraction_for_testing` on `EstateCoordinator` under `#[cfg(any(test, feature = "test-seams"))]` | test-only | sets the build permit of the kit (coordinator) instance, not of an estate, and stores the estate's `feature_preference.fact-extraction` enabled, so the build gate (§ Fact-extraction duty public surface) reads that row; the shipped build never calls it | the fact-extraction duty tests that switch extraction on, both ports | Confirmed |
| Receiver acceptance decision test seam | Swift `@_spi(Testing) public struct ReceiverAcceptanceDecision` (`stage: Stage`, `disposition: DerivationDisposition`, `reason: String?`; `Derivations/ReceiverAcceptanceDecision.swift`), read through `@_spi(Testing) public func receiverAcceptanceDecision(for:)` on `GeniusLocusKit` | Rust `pub(crate) struct ReceiverAcceptanceDecision` and `pub(crate) enum ReceiverAcceptanceStage` (`rust/src/derivations/receiver_acceptance_decision.rs`), read through `pub(crate) fn receiver_acceptance_decision` on `EstateCoordinator` under `#[cfg(test)]` | `@_spi(Testing)` / pub(crate), test-only | the gate that decided an estate's last `acceptTransferredDerivation` / `accept_transferred_derivation`, with the disposition it returned; Swift keeps it in debug builds only and `close` drops the estate's entry; Rust keeps it in test builds, where only `cfg(test)` code reads the stage or the reason (crate-private is the Rust form of `@_spi(Testing)`), while the disposition is read in every build; the shipped build never reads it | `DerivationQualityRankTests.swift`, `Tests/Integration/GeniusLocusKitIntegrationTests/AcceptanceDiagnosis.swift` / `rust/src/derivations/fact_adapter_sqlite_tests.rs` | Confirmed (test-only) |
| Wing-lexicon budget test seam | Swift internal `wingLexiconBudget` / `setWingLexiconBudgetForTests(_:)` (`Brain/GeniusLocusKit+WingLexiconBudget.swift`) | Rust `wing_lexicon_budget()` pub(crate) / `set_wing_lexicon_budget_for_tests` under `test-seams` (`rust/src/wing_lexicon_budget.rs`) | internal / test-only | per coordinator, default `wingLexiconMaxDocuments` (4,096); every wing-lexicon reader (census, duty batch, import tail, lexicon query, lexicon signal read) uses it; a budget below 3 traps (Swift `precondition`, Rust `assert!` panic) (the duty builds 3 to the budget sources); lowered only by tests, so default behaviour is unchanged; AriaMcpKit tests reach the Swift seam with `@testable import GeniusLocusKit` | `WingLexiconBudgetTests.swift`, `ImportTailCostTests.swift`, `WingLexiconBudgetSeamTests.swift` / `wing_lexicon_budget_tests.rs`, `import_tail_cost_tests.rs`, `rust/tests/integration/wing_lexicon_budget_seam_tests.rs` | Confirmed (test-only) |
| Reindex per-pass limit default | `GeniusLocusKit.reindexMaxJobsDefault` (`Intake/EncodeIntake.swift`) | `EstateCoordinator::reindex_max_jobs_cap()` (`rust/src/intake/reindex_limits.rs`) | public static / pub fn | 10,000 in both ports: the production default and the starting value of each coordinator's per-pass limit, never the per-coordinator value (see the seam row below); the public static `GeniusLocusKit.reindexMaxJobs` was removed (renamed to `reindexMaxJobsDefault`), so callers of the old name must use the new one | `EncodeIntakeTests.swift` (`reindexMissing_maxJobsCap_constantIs10000`) / `rust/tests/encode_intake_parity.rs` (`reindex_missing_max_jobs_constant_is_10000`, reads `EstateCoordinator::REINDEX_MAX_JOBS`, the constant `reindex_max_jobs_cap()` returns) | Confirmed |
| Lexical depth test seam | Swift internal `lexicalDepth` / `setLexicalDepthForTests(_:)` (`RecallDirector/GeniusLocusKit+LexicalDepth.swift`) | Rust `lexical_depth()` pub(crate) / `set_lexical_depth_for_tests` under `cfg(any(test, feature = "test-seams"))` (`rust/src/lexical_depth.rs`) | internal / test-only | per coordinator, default `SpanRerankStage.lexicalDepth` / `LEXICAL_DEPTH` (1,000); the plan's BM25 proposal depth, the lexical read and the fetch key all use it; a depth below 1 traps (Swift `precondition`, Rust panic); lowered only by tests, so default behaviour is unchanged | `LexicalDepthTests.swift`, `RecallFetchPlanTests.swift` / `rust/src/lexical_depth_tests.rs`, `rust/tests/recall_plan_tests.rs` | Confirmed (test-only) |
| Reindex per-pass limit test seam | Swift internal `reindexMaxJobs` / `setReindexMaxJobsForTests(_:)` (`Intake/GeniusLocusKit+ReindexMaxJobs.swift`) | Rust `reindex_max_jobs()` pub / `set_reindex_max_jobs_for_tests` under `cfg(any(test, feature = "test-seams"))` (`rust/src/reindex_max_jobs.rs`) | internal / test-only setter; Rust reader public | per coordinator, starting at the default 10,000 (previous row); `reindexMissing`'s per-pass slicing (Swift), and `plan_missing_drawers` and `collect_reindex_jobs` (Rust), read it; a limit below 1 traps (Swift `precondition`, Rust panic); lowered only by tests, so default behaviour is unchanged | `ReindexMaxJobsTests.swift` / `rust/tests/reindex_max_jobs_tests.rs`, `rust/tests/integration/reindex_max_jobs_seam_tests.rs` | Confirmed (test-only) |
| Missing-drawer plan | n/a | `MissingDrawerPlan` (`rust/src/intake/missing_drawer_plan.rs`) | pub struct | the missing drawers one `plan_missing_drawers` sweep found, queued one pass at a time and rolled up once; all fields are private to the crate's `intake` module; it borrows no coordinator, so a caller can drop its lock between passes | `rust/tests/integration/enqueue_missing_drawers_tests.rs` | Confirmed (Rust-only) |
| Plan the missing drawers | n/a | `EstateCoordinator::plan_missing_drawers(&self, handle: &EstateHandle, among: Option<&HashSet<String>>, write_instant_millis: i64) -> Result<Option<MissingDrawerPlan>, VerbDispatchError>` (`rust/src/intake/plan_missing_drawers.rs`) | pub fn | passes of at most `reindex_max_jobs()` jobs, the limit read at planning; `EstateNotOpen` for a handle not in the registry; `Ok(None)` with no Corpus or nothing missing | `rust/tests/integration/enqueue_missing_drawers_tests.rs` | Confirmed (Rust-only) |
| Queue the next pass | n/a | `EstateCoordinator::enqueue_missing_pass(&self, plan: &mut MissingDrawerPlan) -> Result<Option<usize>, VerbDispatchError>` (`rust/src/intake/enqueue_missing_pass.rs`) | pub fn | queues the pass's jobs, skipping drawers a live encode job already covers or that were indexed since the sweep, and returns the count it queued (0 when every drawer in the pass was covered), `None` when no pass is left (at most 1000 passes); `EstateNotOpen`, queuing nothing, when the estate was closed, or closed and reopened, since planning; a failed enqueue returns `VerbDispatchError::Verb` | `rust/tests/integration/enqueue_missing_drawers_tests.rs`, `rust/src/intake/reindex_passes_tests.rs` | Confirmed (Rust-only) |
| Roll up after the passes | n/a | `EstateCoordinator::finish_missing_drawers(&self, plan: MissingDrawerPlan) -> Result<usize, VerbDispatchError>` (`rust/src/intake/finish_missing_drawers.rs`) | pub fn | one rollup (the `among` drawers' rooms and wings and the estate root, else the whole tree) and returns the count the passes queued; `EstateNotOpen`, rolling up nothing, after a close or reopen; a failed rollup returns `VerbDispatchError::Verb` | `rust/tests/integration/enqueue_missing_drawers_tests.rs` | Confirmed (Rust-only) |
| Sub-span window budget test seam | Swift internal `subSpanWindowBudget` / `subSpanBudget` / `setSubSpanWindowBudgetForTests(_:)` (`RecallDirector/GeniusLocusKit+SubSpanWindowBudget.swift`) | Rust `sub_span_budget()` pub(crate) / `set_sub_span_window_budget_for_tests` under `cfg(any(test, feature = "test-seams"))` (`rust/src/sub_span_window_budget.rs`) | internal / test-only | per coordinator, starting at the CorpusKit `SubSpanBudget` default (1,024 windows, 16,384 record bytes; the seam changes the window count only); unionBest step 5.8 passes it to the sub-span engine; a budget below 1 traps (Swift `precondition`, Rust panic); lowered only by tests, so default behaviour is unchanged | `SubSpanWindowBudgetTests.swift`, `Tests/Integration/.../UnionBestBudgetStagesTests.swift`, `SubSpanScoringSwitchTests.swift` / `rust/src/sub_span_window_budget_tests.rs`, `rust/tests/union_best_budget_stages.rs`, `rust/tests/sub_span_scoring_switch.rs`, `rust/tests/integration/recall_golden_capture.rs` | Confirmed (test-only) |
| Grant-store error | n/a | `GrantStoreError` (`rust/src/grants/grant_store.rs`) |/ pub enum | Rust-only error enum for the grants persistence layer (`CorruptRow`, `CorruptIssuedAt`, `StorageFailure`, `InvalidRevocationTime` for `revoke` text the codec does not read, `LegacyWireForm` for a pre-1.17 `scope_json` / `lifetime_json`, Swift `GrantError.legacyWireForm`; `UnconvertedWireForm` for the same on an estate already stamped 1.17, Swift `GrantError.unconvertedWireForm`); Swift errors bubble as `GeniusLocusKitError` (no distinct grant-store type) | grant tests | Confirmed (Rust-only) |
| Sync-engine entry | n/a | `SyncEngineEntry` (`rust/src/coordinator/sync_engine_entry.rs`) |/ pub struct | Rust-only coordinator state record for the sync engine; no Swift parallel (sync lifecycle managed via actor state) | coordinator tests | Confirmed (Rust-only) |
| Training brain signal | `TrainingSignal` (`Brain/Signals/TrainingSignal.swift`, `public enum`) | `TrainingSignal` (`rust/src/brain/signals/training.rs`, `pub struct`) | public / pub | Swift enum namespace and Rust unit-struct namespace. Both expose `spec(trainingCycle:)`/`spec(training_cycle)` and `defaultSpec()`/`default_spec()`. Signal name `"training-daemon"`, hourly cadence (3 600 s). Wired per the brain-layer ownership contract F1. | `StandingSignalsTests.swift` ↔ `standing_signals_parity.rs` | Confirmed |
| Contradiction hunt pass | `GeniusLocusKit.huntContradictions(in:modelID:probeLimit:filedAfter:proximityThreshold:now:)` (`Brain/GeniusLocusKit+huntContradictions.swift`) | `EstateCoordinator::hunt_contradictions(handle, model_id, probe_limit, filed_after, proximity_threshold, now)` (`rust/src/coordinator/hunt_contradictions.rs`) | public / pub | identical pass: candidates from `recentItemIDs` newest-first probes mined on TWO lanes, Lane 1 drawer-keyed binary Hamming kNN under the caller's modelID (`getVector` → `findNearest` limit 5, proximity ≤ 64) for bespoke/test-planted vectors; Lane 2 (when a Corpus is registered, the ONLY lane production estates populate) LEXICAL via the corpus's persistent BM25 inverted index (`Corpus.bm25TopKBySource(query:limit:)`, `huntBM25CandidateK` = 20 per probe, query capped to `huntBM25QueryCharLimit` = 240 chars), which returns SOURCE drawer IDs directly. BM25 not vectors on the corpus lane: contradictions are lexically similar (the shared-term notion ConflictCue screens on), and the binary SimHash space is degenerate at estate scale (109k estate buried a true twin at rank #399) while a whole-partition float scan is ~3 s/probe. Both lanes dedupe on drawer-pair keys, then SubstrateML conflict-cue screen; strong cue (≥ 0.70) → `captureTunnel(_:_:now:)` with a `TunnelCaptureFrame(kind: .contradicts, lifecycle: .proposed, originClass: .derived)`, filed at the hunt's caller-supplied `now` (S-282); borderline (≥ 0.45) → returned with ≤ 160-char snippets, never persisted; durable dedup vs ALL contradicts tunnels incl. withdrawn; `filedAfter` watermark; `vectorStoreAvailable` status flag | `ContradictionHuntTests.swift` (incl. corpus-lane test) ↔ `coordinator/tests/hunt.rs` | Confirmed |
| Contradiction hunt report | `ContradictionHuntReport` / `ProposedContradiction` / `BorderlineContradiction` (`Brain/ContradictionHuntReport.swift`, `Brain/ProposedContradiction.swift`, `Brain/BorderlineContradiction.swift`) | `ContradictionHuntReport` / `ProposedContradiction` / `BorderlineContradiction` (`rust/src/coordinator/contradiction_hunt_report.rs`, `rust/src/coordinator/proposed_contradiction.rs`, `rust/src/coordinator/borderline_contradiction.rs`) | public / pub | identical field sets (vectorStoreAvailable/probesScanned/pairsScreened/proposed/borderline/deduplicated; borderline adds sourceSnippet/targetSnippet) | `ContradictionHuntTests.swift` ↔ `coordinator/tests/hunt.rs` | Confirmed |
| Contradiction-scout brain signal | `ContradictionScoutSignal` (`Brain/Signals/ContradictionScoutSignal.swift`, `public enum`) | `ContradictionScoutSignal` (`rust/src/brain/signals/contradiction_scout.rs`, `pub struct`) | public / pub | Swift enum namespace and Rust unit-struct namespace. Both expose `spec(huntCycle:)`/`spec(hunt_cycle)` (production wiring; the hunt persists its own writes, the signal emits one summary diagnostic) and `defaultSpec()`/`default_spec()`. Signal name `"contradiction-scout"`, daily cadence (86 400 s). Registered 3rd in `registerDefaultStandingSignals`. | `StandingSignalsTests.swift` ↔ `standing_signals_parity.rs` | Confirmed |
| Contradiction-scout lookback | `ContradictionScoutSignal.huntLookbackSeconds` (`Brain/Signals/ContradictionScoutSignal.swift`) | `ContradictionScoutSignal::HUNT_LOOKBACK_SECONDS` (`rust/src/brain/signals/contradiction_scout.rs`) | public / pub | identical: equal to the scout's cadence, 86 400 s; the window the scout screens when the host has no previous fire time (GENIUSLOCUSKIT_SPEC § Calm scheduling, Contradiction-scout lookback) | `ContradictionScoutSignalTests.swift` ↔ `contradiction_scout_lookback_tests.rs` | Confirmed |
| Fact change counter | `GeniusLocusKit.noteFactsPublished(in:)` (`Brain/GeniusLocusKit+noteFactsPublished.swift`), `CalmSchedule.factChangeCounterKey` (`Brain/CalmSchedule.swift`) | `EstateCoordinator::note_facts_published(&self, handle) -> Result<(), GeniusLocusKitError>` (`rust/src/brain/duty_queue/estate_coordinator_note_facts_published.rs`), `brain::calm_schedule::FACT_CHANGE_COUNTER_KEY` (`rust/src/brain/calm_schedule.rs`) | internal / pub | bumps the estate's persisted change counter, meta key `geniuslocuskit.duty.fact_change_counter`, by one; a fact publish writes no audit entry, so this counter is the change a change-gated queue reads for facts (GENIUSLOCUSKIT_SPEC § Calm scheduling, Change-gated queues). Rust is pub because AriaMcpKit's extraction cycle (`extraction_cycle.rs`) calls it after each publish; Swift has no caller outside the kit and keeps both internal | calm-gate tests in both ports | Confirmed |
| Tiered contradiction search | `GeniusLocusKit.tieredContradictionSearch(in:tier:topK:modelID:probeLimit:now:)` (`Brain/GeniusLocusKit+tieredContradictionSearch.swift`) | `EstateCoordinator::tiered_contradiction_search(handle, tier: Option<ContradictionTier>, top_k, model_id, probe_limit, now)` (`rust/src/coordinator/tiered_contradiction_search.rs`) | public / pub | one search verb, two modes: `tier` nil/None runs SYNTHESIS (all three lanes, promote-to-highest-tier dedup on the case-canonical pair key, over-fetch backfill K/2K/3K, sections always in tier order 1-2-3, never interleaved); a specific tier runs ONLY that lane with no cross-tier dedup (purpose-run answers its own question). Tier 1 = typed proving sweep (`conflictProjectionSweep`), ranked by endpoint-event recency (no lexical score: the absence is load-bearing); tiers 2/3 share ONE lexical retrieval pass (`lexicalTierScan` / `lexical_tier_scan`, the hunter's retrieval + ConflictCue screen factored out). `topK` clamped to `TieredContradictionCore.topKCeiling` / `TIERED_TOP_K_CEILING` = 50; non-positive → deterministic empty report. Tier-1 findings above the Elevated raw sensitivity ceiling are filtered and counted (`tier1CeilingFiltered`). Read-and-report ONLY: no writes. `now` unconsumed (signature stability). | `TieredContradictionSearchTests.swift` ↔ `tiered_contradiction_search.rs` tests | Confirmed |
| Tiered search report | `TieredContradictionReport` / `TierFinding` / `TierLaneCounts` / `TieredSearchDiagnostics` / `TieredSearchMode` / `ContradictionTier` (`Brain/TieredContradictionReport.swift`, `Brain/TierFinding.swift`, `Brain/TierLaneCounts.swift`, `Brain/TieredSearchDiagnostics.swift`, `Brain/TieredSearchMode.swift`, `Brain/ContradictionTier.swift`) | same names (`rust/src/brain/tiered_contradiction_search.rs`) | public / pub | identical shapes: per-tier sections tier1/tier2/tier3 + per-lane counts (fetched/returned/promotedAway/backfilled) + diagnostics (vectorStoreAvailable, probesScanned, sweepTruncatedBuckets, per-tier candidates, tier1CeilingFiltered). `ContradictionTier` raw values 1/2/3 = typedProven / lexicalStructural / lexicalValue (P1 `ConflictCueKind.contradictionTier` mapping: tier 2 = negation_asymmetry, marker_revision, word_exclusion; tier 3 = value_divergence). `TierFinding` is a flat tagged union: tiers 2/3 carry cueKind/score/snippets, tier 1 carries ruleID/resultID/coordinateDigest/sensitivityCeilingRaw. | `TieredContradictionSearchTests.swift` ↔ `tiered_contradiction_search.rs` tests | Confirmed |
| Conflict-tunnel proposal pass | `GeniusLocusKit.proposeConflictTunnels(in:registry:modelID:probeLimit:lexicalTopK:now:)` (`Brain/GeniusLocusKit+proposeConflictTunnels.swift`) | `EstateCoordinator::propose_conflict_tunnels(handle, model_id, probe_limit, lexical_top_k, now)` (`rust/src/coordinator/propose_conflict_tunnels.rs`) | public / pub | files PROPOSED `contradicts` tunnels at ALL tiers that survive the decline matrix: tier 1 from the typed sweep (label `dcp: <rule>@<version> result=<id>`), tiers 2/3 from the shared lexical pass (labels `tier2:<cue>@<cueVersion>` / `tier3:<cue>@<cueVersion>`, `conflictCueVersion` = 1 is the rejection-renewal key). Decline matrix (S-241, S-253): LocusKit history carries optional tiers; nil/None for an unknown label prefix is ignored. A rejection at a HIGHER tier class suppresses re-filing regardless of label; same tier suppresses only when the label equals the renewal identity or starts with that identity followed by a space (`renewalIdentity + " "`); a LOWER tier never suppresses. Swift `declineMatrixSuppresses(filingTier: UInt8, renewalIdentity: String, withdrawnRecords: [(tier: UInt8?, label: String)])`; Rust `decline_matrix_suppresses(u8, &str, &[(Option<u8>, String)])`. Live pairs (any label family) dedupe; `hunter:` labels sit outside the matrix. Proposed tunnels are filed at the caller's `now` (S-282). Report adds `proposedTier2IDs`/`proposedTier3IDs` + aggregated `suppressed` + `ceilingSkipped` (typed findings above Elevated, counted apart). Rust exposes `rejection_tier_of_label` pub; Swift keeps the mapping internal. | `TunnelReviewLadderTests.swift` + `ConflictTunnelLifecycle` tests ↔ `conflict_projection_sweep.rs` tests | Confirmed |
| Tunnel review ladder verbs | `GeniusLocusKit.endorseTunnel(in:tunnelID:endorserID:tierLens:now:)` / `objectToTunnel(in:tunnelID:reviewerID:tierLens:now:)` (`Brain/GeniusLocusKit+endorseTunnel.swift`, `Brain/GeniusLocusKit+objectToTunnel.swift`) → `TunnelEndorsementOutcome` / `TunnelObjectionOutcome` | `EstateCoordinator::endorse_tunnel(handle, tunnel_id, endorser_id, tier_lens, now) -> (new_endorser, distinct_endorsers, contested)` / `object_to_tunnel(...) -> (withdrawn, contested)` (`rust/src/coordinator/endorse_tunnel.rs`, `rust/src/coordinator/object_to_tunnel.rs`) | public / pub | model-reviewer half of the Rejected/Proposed/Endorsed/Accepted ladder. Endorse: one vote per distinct endorser (idempotent re-endorsement refreshes its timestamp), sets endorsed bit 14, contested bit 15 when the ledger also holds a model objection; lifecycle NEVER touched: there is deliberately no path from endorsements to `.active`; only the user activates via `Estate.respondToTunnel(accept: true)`. Object: no model endorsement → lifecycle `.withdrawn` (AI-rejected, reopenable: the ledger's objection entry is the record); endorsement exists → stays `.proposed`, contested bit set. Both throw/`Err` on not-found, not-proposed, empty reviewer id, corrupt ext ledger (fail-loud). | `TunnelReviewLadderTests.swift` ↔ `coordinator/tests/review_ladder.rs` | Confirmed |
| Review-queue ranking | `ReviewQueueRanking` (`Brain/ReviewQueueRanking.swift`) | `review_queue` (`rust/src/brain/review_queue.rs`) | public / pub | deterministic ordering for proposed-tunnel review queues: tier class first (1 before 2 before 3), contested-first within a tier band, endorser-diversity weight (model-family prefix before the first `-`/`:`), then recency. Endorsement weight feeds THIS ranking only: no vote total activates anything. | `TunnelReviewLadderTests.swift` ↔ `review_queue.rs` tests | Confirmed |
| Dataset store accessor | `GeniusLocusKit.datasetStore(for:)` (`DatasetStoreAccess.swift`) | n/a | public func / (none) | Swift-only coordinator seam added by MX-TAB-7. Returns `any DatasetStore` for an open estate handle; throws `.estateNotOpen` or `StorageError.featureGated("datasetStore")`. No counterpart on `EstateCoordinator`: raw-table access in Rust goes directly to the estate's storage backend. | `TypedWriteBoundaryTests.swift` (exercises `datasetStore(for:)`) | Swift-only |
| Dataset signature compute | `computeDatasetSignatures(handle:drawerId:columns:columnStats:sampledRows:now:)` (`Intake/GeniusLocusKit+computeDatasetSignatures.swift`) | `compute_dataset_signatures(estate, drawer_id, columns, column_stats, sampled_rows, now)` (`rust/src/dataset_signatures.rs`) | public func (GLK extension) / pub fn (free function) | Both ports: SHA-256 table signature (domain tag 0x10, sample size 128) + per-column signatures (domain tag 0x11). Rust is a free function taking `&Estate` directly, matching the Rust sync model; `now` is epoch milliseconds. The `EstateCoordinator` twins are in the next row. Byte-identical preimage format; cross-leg anchor hashes locked in both test suites. Constants: `datasetSignatureSampleSize`/`DATASET_SIGNATURE_SAMPLE_SIZE` = 128; Rust additionally exports `DATASET_SIGNATURE_TOP_K` = 20. | `DatasetSignatureTests.swift` ↔ the `#[cfg(test)]` unit tests in `rust/src/dataset_signatures.rs` and `rust/schema-migrations/tests/shared_content_migration_tests/mx_tabular.rs` (integration) | Confirmed |
| Dataset signature coordinator twins | n/a (Swift `computeDatasetSignatures(… now: Date)` takes the instant directly) | `EstateCoordinator::compute_dataset_signatures(handle, drawer_id, columns, column_stats, sampled_rows)` (clockless: reads the clock once, epoch ms, delegates) and `EstateCoordinator::compute_dataset_signatures_at(…, now: i64)` (`rust/src/coordinator/compute_dataset_signatures.rs`, `rust/src/coordinator/compute_dataset_signatures_at.rs`) | n/a | `_at` reads no clock; the clockless form keeps its signature for AriaMcpKit callers | none yet | Confirmed |
| Topology change signature | `topologyChangeSignature(for:)` (`GeniusLocusKit+topologyChangeSignature.swift`) | `EstateCoordinator::topology_change_signature` (`rust/src/coordinator/topology_change_signature.rs`) | public func / pub fn | eleven comma-separated counts in one order (audit, tunnels, kgFacts, retired, endorsed, contested, proposed, superseded, withdrawn, nodes, tombstonedNodes); raw counts including tombstoned rows; `"0,0,0,0,0,0,0,0,0,0,0"` when not open; a quiesced or draining estate refused with `estateQuiesced` / `EstateQuiesced`; Swift throws, Rust returns `Err(VerbDispatchError)` | `TopologyChangeSignatureTests*.swift`, `TopologyChangeSignatureTests+Refusal.swift` / `rust/tests/integration/topology_change_signature_refusal_tests.rs`, `topology_change_signature_tests.rs`, `topology_change_signature_components_tests.rs`, `topology_change_signature_review_tests.rs` | Confirmed |

---

## Selected conflict proposals (S-241, S-253, S-154)

`SelectedConflictProposal` carries selected endpoint identities and digests,
not copied memory bodies. The Swift value mirrors Rust
`SelectedConflictProposal` (`rust/src/coordinator/selected_conflict_proposal.rs`); Rust uses the
corresponding snake_case field names and `tier: u8`.

```swift
public struct SelectedConflictProposal: Sendable, Equatable {
    public let sourceDrawerID: String
    public let targetDrawerID: String
    public let pairKey: String
    public let tier: UInt8
    public let renewalIdentity: String
    public let label: String
    public let replayIdentity: String
    public let sourceDigest: String
    public let evidenceDigest: String
    public init(sourceDrawerID: String, targetDrawerID: String, pairKey: String,
                tier: UInt8, renewalIdentity: String, label: String, replayIdentity: String,
                sourceDigest: String, evidenceDigest: String)
}

public enum ConflictProposalBatchOutcome: Sendable, Equatable {
    case filed([FiledConflictProposalOutcome])
    case stale(index: Int, sourceDrawerID: String, targetDrawerID: String)
}

public extension GeniusLocusKit {
    func selectedConflictProposal(for finding: TierFinding, replayIdentity: String,
                                  in handle: EstateHandle) async throws -> SelectedConflictProposal?
    func fileSelectedConflictProposalBatch(_ proposals: [SelectedConflictProposal],
                                           in handle: EstateHandle, now: Date) async throws -> ConflictProposalBatchOutcome
}
```

`selectedConflictProposal(for:replayIdentity:in:)` freshly hydrates the full
stored endpoint drawers and binds `sourceDigest` and `evidenceDigest` through
`AtomicConflictProposalRequest.digests(source:target:tier:renewalIdentity:)`.
It sets `label` to the renewal identity. Missing endpoints or a finding without
its tier's required proof/cue identity return nil.

The batch verb files a whole selection list as one unit; it is the only filing
entry. Rust:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConflictProposalBatchOutcome {          // genius_locus_kit::coordinator
    Filed(Vec<locus_kit::drawer_store::FiledConflictProposalOutcome>),
    Stale { index: usize, source_drawer_id: String, target_drawer_id: String },
}
impl EstateCoordinator {
    pub fn file_selected_conflict_proposal_batch(&self, handle: &EstateHandle,
        selected: &[SelectedConflictProposal], now: i64) -> Result<ConflictProposalBatchOutcome, VerbDispatchError>;
}
```

`fileSelectedConflictProposalBatch(_:in:now:)` /
`file_selected_conflict_proposal_batch` file every selection through
LocusKit's `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` in
one serializable transaction, in input order. **Filed** returns one LocusKit
result per selection (created, existing, settled). The first stale selection
rolls back the whole batch and returns **stale** with its zero-based index and
its source and target drawer ids; nothing is filed. A duplicate pair later in
the same batch answers existing with the earlier selection's tunnel
(read-your-writes). An empty batch returns filed with no results and opens no
transaction. Storage faults stay errors (Swift throws; Rust
`VerbDispatchError`). `now` is the caller's filing instant, forwarded
(S-282; Rust epoch milliseconds). Twin tests:
`FileSelectedConflictProposalBatchTests.swift` ↔
`rust/tests/integration/file_selected_conflict_proposal_batch_tests.rs`
(`batchFilesAtomically` / `batch_files_atomically`, `staleInputFilesNothing` /
`stale_input_files_nothing`, `duplicatePairAnswersExisting` /
`duplicate_pair_answers_existing`, `emptyBatchFilesNothing` /
`empty_batch_files_nothing`).

The LocusKit-owned results in **filed** are **created**, **existing** and
**settled**. **Existing** answers a live (active or proposed, not tombstoned)
tunnel already on the pair: the exact replay identity's, or any other. **Settled**
answers a replay identity whose tunnel is tombstoned, withdrawn or superseded,
and a pair whose withdrawn or superseded history the decline matrix suppresses.
The batch is **stale** when a selection's bound stored material changes or an
endpoint drawer is missing or tombstoned.
An exact replay of a live tunnel retains the stored tunnel and its filing instant.

## Retired adornment orchestration

The active-minter registry and adornment pass are not part of the product.
The current span-encode duty runs in the REM-ALPHA scheduling slot.

## Span encoder activation (`embedding_provider = "encoder"`)

The `embedding_provider` manifest key accepts the value `"encoder"` on both
ports. At wire time (`wireSubstores` / `wire_substores` + `provision`) the
lifecycle leaves the Corpus ensemble exactly as configured and activates the
span encoder instead: at a writable open it seeds the active
`encoder_models` row from `EncoderModelSeed` when the registry holds none
(3.2.0), reads that row strictly (`activeEncoderModelRecord` /
`active_encoder_model_record`), resolves the model directory through the
installed `ModelDirectoryResolving`, and builds the encoder at the estate's
`encoder_batch` through the installed span encoder maker, or
`SpanEncoderFactory` when none is installed (§ Encoder and scorer makers).

**Lane off (4.18.0, both ports):** there is no substitute encoder. When the
registry holds no active row, or the record cannot be read (a closed or
stale handle included), activation registers no encoder, asks the resolver
for no model and encodes nothing under any model id; drawers and facts stay
owed. One lane-off log line per handle per open names the reason (`no active
encoder recorded` / `active encoder record unreadable (<error>)`), and the
`span_encode` / `facts.vectors` drain detail reads `encoder off: ...`.
Activation is retried at the next open and when the host installs a span
encoder maker or a model-directory resolver while an estate is open (rows
below), never by the span-encode duty or the fact-vector pass on their own
cycle. A retry passes `seedIfAbsent` / `seed_if_absent` false, so it never
records an encoder the estate did not have (GENIUSLOCUSKIT_SPEC § One
encoder, no substitute; ADR 0245).

**Dead lane (both ports):** CorpusKit
`EncoderError.deadlineExceeded` or `.modelDead`, classified by case, never
text, from the load at activation, the bulk lanes' own load, or any encode by
the recall rerank stage, the span-encode duty, the fact-vector pass, inline
fact filing or `factsNearest`, turns the lane off for the rest of the open.
The registered encoder is replaced by a dead-lane marker that refuses every
encode with `modelDead`, the span rerank stage is unregistered (recall runs
lexical-only), the bulk lanes' encoder is dropped, and one log line names the
model and the cause. Turning the lane off raises nothing. The call that met
the error throws it only where that call already propagates encoder errors
(`factsNearest`); recall, the duty, the fact-vector pass and inline filing
carry on as before (lexical-only, debt owed). Every later call sees the lane
off, and no encode call begun after the lane died reaches the model: a
watched encoder refuses it with `modelDead` and the lane's cause, the
span-encode duty and the fact-vector paths stop at a lane-fatal error with no
per-drawer or per-fact retry, and read no further page once the lane is dead,
leaving drawers and facts owed. No load is attempted
again until the estate is closed and reopened: a load that never returned
still holds the device, and the next open's factory load is a new live model
(CORPUSKIT_SPEC § 12.2, S-633). The duty and the fact-vector pass do not
retry activation; drawers and facts stay owed. While dead, `factsNearest`
with a text probe returns `[]`, `encoderPlacements` has no `span` reports,
and the drain detail reads `encoder off: <cause>`, the cause being `<step>
deadline exceeded (<text>)` or `<step> model dead (<text>)` with the step
`load`, `bulk lane load` or `encode`, the same text in both ports. Rust holds
the dead state in a per-open lane slot that the watched encoder and the
coordinator share (a reopen gets a fresh slot), and
`registered_span_encoder` returns a `DeadSpanEncoderLane` marker while the
lane is dead. In Swift a request that joins the bulk load waits until the
in-flight load ends, with no time bound; a failed load gives no encoder
(`nil`); no overrun makes the lane dead. Rust's bulk load is synchronous, so its callers wait on
the load itself: CorpusKit's own bound returns `DeadlineExceeded`, which
makes the lane dead.

**Span-encode batch types (both ports):** `SpanEncodeFailureKind` (Swift public
enum, `String` raw values `inference failed`, `load failed`, `engine refused`,
`wrong vector count`; `init?(error:)` is nil for `deadlineExceeded` /
`modelDead`; Rust `brain::span_encode_duty::SpanEncodeFailureKind` with
`of_error` and `label`). `SpanEncodeBatchResult.firstFailure:
SpanEncodeFailureKind?` (Swift, init default nil) / `first_failure:
Option<SpanEncodeFailureKind>` (Rust pub field: a struct literal must name it):
the first failed drawer encode's kind.
`SpanEncodeBatchResult.gaveWay: Bool` (Swift, default `false`) / `gave_way: bool`
(Rust) reports that the foreground gate stopped drawer encoding.
`SpanEncodeDuty.encodeBatch(estate:encoder:store:limit:gate:now:)` takes
`gate: ForegroundGate? = nil`; `encode_batch_with(context, encoder, writer, limit, gate)`
takes `Option<&ForegroundGate>`. Each group holds at most `limit` spans
(`encoder_batch` for the duty), except that a larger drawer goes alone.
Drawers never split across groups. The encoder checks the gate before each
group and between drawers in the per-drawer fallback. Only fully encoded
drawers can be committed. On interruption the log reads `N owed, gave way`;
`N` counts unprocessed drawer plans, excluding failures.

**Failure contract (both ports):** a `nil` / `None` directory, a vocabulary
hash mismatch or a load failure leaves the estate with no encoder for the
session, emits ONE log line (OSLog `GeniusLocusKit` category / stderr
`mootx01 encoder:`), and raises nothing to the caller. Recall runs
lexical-only. A load failure other than the two dead-lane errors keeps this
contract, and the duty retries activation. A dead-lane error makes the lane
dead instead (above), in both ports.

```swift
public protocol ModelDirectoryResolving: Sendable {
    func encoderModelDirectory(for modelID: String) -> URL?
}
public struct NilModelDirectoryResolver: ModelDirectoryResolving   // default: nil for every id

extension GeniusLocusKit {
    static var encoderProviderID: String     // "encoder"
    static var encoderHeadMetaKey: String    // "encoder_head"   (Int, default 30)
    static var encoderBatchMetaKey: String   // "encoder_batch"  (Int, default 16 on iOS, 64 elsewhere)
    static var defaultEncoderHead: Int
    static var defaultEncoderBatch: Int
    func registerSpanEncoder(_ encoder: any SpanEncoder, for handle: EstateHandle)   // stores the encoder and marks the span-encode census dirty; does nothing (no write, no census mark) while the lane is dead for this open
    func registeredSpanEncoder(for handle: EstateHandle) -> (any SpanEncoder)?   // the recall lane's; the dead-lane marker while the lane is dead
    /// Test seam: registers `encoder` watched, as activation does; does
    /// nothing while the lane is dead. The shipped build never calls it.
    @_spi(Testing) public func installSpanEncoderForTesting(_ encoder: any SpanEncoder, for handle: EstateHandle)
    /// The span encoder `lane` uses at `now`: the registered one for `.recall`, and for
    /// `.bulk` while the compute units match; otherwise the bulk lanes' own encoder on
    /// `encoder.bulk_compute_unit`, built on the first bulk request and held until close
    /// (no idle point releases it). A failed bulk load is logged once and recorded with a
    /// retry time: a bulk request before it returns nil without a load attempt, the first
    /// at or after it loads again; the wait starts at 30 s, doubles per consecutive failure
    /// and is capped at 30 min (the cross encoder's values); a successful load or a close
    /// clears it. The bulk encoder is handed out watched (a lane-fatal error from its load
    /// or its encodings makes the lane dead). Swift only: every request that joins the bulk
    /// load waits until the in-flight load ends, with no time bound; a cancelled waiter
    /// gets nil and changes nothing. Nil while the lane is dead or no encoder is registered.
    func spanEncoder(for handle: EstateHandle, lane: EncoderLane, now: Date) async -> (any SpanEncoder)?
    /// True while the span rerank stage is registered (encoder loaded and the
    /// estate's VectorStore registered); the ARIA discrimination cap reads it.
    func isSpanRerankRegistered(for handle: EstateHandle) -> Bool
    /// Install the model-directory resolver used by every later activation, then retry
    /// activation, without seeding, on every open estate whose span lane is off for want
    /// of an encoder and is not dead.
    func setModelDirectoryResolver(_ resolver: any ModelDirectoryResolving) async
    func provisionEncoderHead(_ head: Int, for handle: EstateHandle) async throws
    func provisionedEncoderHead(for handle: EstateHandle) async -> Int
    func provisionEncoderBatch(_ batch: Int, for handle: EstateHandle) async throws
    func provisionedEncoderBatch(for handle: EstateHandle) async -> Int
    /// The active `encoder_models` row, read strictly: nil when the registry
    /// holds no active row; throws `estateNotOpen` when the handle is not in the estate registry,
    /// and the registry error when the read fails. No substitute model.
    func activeEncoderModelRecord(for handle: EstateHandle) async throws -> EncoderModelRow?
    /// Build and register the span encoder from the active row. `seedIfAbsent`
    /// is true only at a non-frozen open (provision and serve); the retry at
    /// a span encoder maker or model-directory resolver install and a frozen
    /// open pass false and never seed. No active row, or an unreadable record: no
    /// encoder registered, nothing encoded, one lane-off log line per open.
    /// While the lane is dead (§ Span encoder activation, "Dead lane") it
    /// returns at once, and a lane-fatal load error makes it dead.
    func activateSpanEncoder(for handle: EstateHandle, seedIfAbsent: Bool) async
    /// `activateSpanEncoder` when the manifest's `embedding_provider` is
    /// `"encoder"`; a no-op otherwise. Same `seedIfAbsent` contract.
    func activateSpanEncoderIfProvisioned(for handle: EstateHandle, seedIfAbsent: Bool) async
    /// The bundled encoder (`EncoderModelSeed`) as an `encoder_models` row; the
    /// one construction site for the seed row.
    static func defaultEncoderModelRow(isActive: Bool) -> EncoderModelRow
    /// Seed the bundled encoder as the active row when `registry` holds none;
    /// true when written. `activateSpanEncoder` calls the handle form at open
    /// (`seedIfAbsent: true`);
    /// the upgrade backfill calls this form over a closed estate's storage.
    static func seedDefaultEncoderModel(in registry: EncoderModelStore) async throws -> Bool
    @discardableResult
    func seedDefaultEncoderModelIfAbsent(for handle: EstateHandle) async throws -> Bool
    /// Write `embedding_provider = "encoder"` when the estate names no provider;
    /// true when written. Called by `provision`, the product create paths and
    /// the upgrade span-encode step — never by a serve-time open.
    @discardableResult
    func provisionDefaultEncoderIfAbsent(for handle: EstateHandle) async throws -> Bool
}
```

```rust
pub trait ModelDirectoryResolving: Send + Sync { fn model_dir_for(&self, model_id: &str) -> Option<PathBuf>; }
pub struct NilModelDirectoryResolver;

impl EstateCoordinator {
    pub const ENCODER_PROVIDER_ID: &str = "encoder";
    pub const ENCODER_HEAD_META_KEY: &str = "encoder_head";
    pub const ENCODER_BATCH_META_KEY: &str = "encoder_batch";
    pub const DEFAULT_ENCODER_HEAD: usize = 30;
    pub const DEFAULT_ENCODER_BATCH: usize = 64;
    pub fn register_span_encoder(&mut self, handle: &EstateHandle, encoder: Arc<dyn SpanEncoder>);   // stores the encoder and marks the span-encode census dirty; does nothing (no write, no census mark) while the lane is dead for this open
    pub fn registered_span_encoder(&self, handle: &EstateHandle) -> Option<Arc<dyn SpanEncoder>>;   // the recall lane's; a DeadSpanEncoderLane marker while the lane is dead
    /// Twin of installSpanEncoderForTesting(_:for:), same behaviour; compiled
    /// only under cfg(any(test, feature = "test-seams")).
    pub fn install_span_encoder_for_testing(&mut self, handle: &EstateHandle, encoder: Arc<dyn corpus_kit::encoder::SpanEncoder>);
    /// Twin of spanEncoder(for:lane:now:); `now_millis` drives the bulk load's retry time.
    pub fn span_encoder_for_lane(&self, handle: &EstateHandle, lane: EncoderLane, now_millis: i64) -> Option<Arc<dyn SpanEncoder>>;
    pub fn is_span_rerank_registered(&self, handle: &EstateHandle) -> bool;
    /// Test-only, compiled only under cfg(any(test, feature = "test-seams")); no Swift twin.
    /// The head of the registered span-rerank source; None when nothing is registered or the lane is dead.
    pub fn span_rerank_head_for_testing(&self, handle: &EstateHandle) -> Option<usize>;
    /// Twin of setModelDirectoryResolver(_:): installs, then retries activation, without
    /// seeding, on every open estate whose span lane is off for want of an encoder and is
    /// not dead. A failed retry is logged as at open; the call returns nothing.
    pub fn set_model_directory_resolver(&mut self, resolver: Box<dyn ModelDirectoryResolving>);
    pub fn provision_encoder_head(&self, handle: &EstateHandle, head: usize) -> Result<(), VerbDispatchError>;
    pub fn provisioned_encoder_head(&self, handle: &EstateHandle) -> usize;
    pub fn provision_encoder_batch(&self, handle: &EstateHandle, batch: usize) -> Result<(), VerbDispatchError>;
    pub fn provisioned_encoder_batch(&self, handle: &EstateHandle) -> usize;
    /// Twin of activeEncoderModelRecord(for:): Ok(None) for no active row,
    /// EstateNotOpen when the storage is not retained, Verb(UnderlyingEstateFailure)
    /// when the registry read fails.
    pub fn active_encoder_model_record(&self, handle: &EstateHandle) -> Result<Option<EncoderModelRow>, VerbDispatchError>;
    /// Twin of activateSpanEncoder(for:seedIfAbsent:), dead lane included.
    pub fn activate_span_encoder(&mut self, handle: &EstateHandle, seed_if_absent: bool);
    pub fn default_encoder_model_row(is_active: bool) -> EncoderModelRow;
    pub fn seed_default_encoder_model_in(registry: &EncoderModelStore) -> Result<bool, LocusKitError>;
    pub fn seed_default_encoder_model_if_absent(&self, handle: &EstateHandle) -> Result<bool, VerbDispatchError>;
    pub fn apply_provisioned_embedding_provider(&mut self, handle: &EstateHandle);   // open-path activation, seeds when absent
    /// The read-preserving open's twin: activation never seeds.
    pub fn apply_existing_provisioned_embedding_provider(&mut self, handle: &EstateHandle);
    /// Twin of provisionDefaultEncoderIfAbsent(for:).
    pub fn provision_default_encoder_if_absent(&self, handle: &EstateHandle) -> Result<bool, VerbDispatchError>;
}
```

Manifest values are plain decimal text; an absent, malformed or non-positive
value reads as the default and never breaks an open. `close` drops the
encoder registration with the Corpus and VectorStore registrations. The Rust
kit compiles its encoders only under its `encoder` and `cross-encoder` Cargo
features, and each builds CorpusKit's ONNX Runtime encoders
(`corpus-kit-providers/onnx`) and nothing else: no feature builds a candle
encoder (ADR 0100). The product crate `apps/mootx01/rust` enables both by
default, and a build without them still honours the contract (model
unavailable, lexical-only).

## Encoder compute units (4.45.0)

```swift
/// The lane an encoder serves.
public enum EncoderLane: String, Sendable, Equatable, CaseIterable { case recall, bulk }

/// The compute unit each lane asks for: the estate settings' `encoder`
/// section in `config.json`.
public struct EncoderComputeUnits: Sendable, Equatable {
    public static let section: String              // "encoder"
    public static let computeUnitKey: String       // "compute_unit"       (recall lane)
    public static let bulkComputeUnitKey: String   // "bulk_compute_unit"  (bulk lanes)
    public let compute: ComputePlacement.Unit
    public let bulk: ComputePlacement.Unit
    public static let `default`: EncoderComputeUnits   // both .neuralEngine
    public init(compute: ComputePlacement.Unit, bulk: ComputePlacement.Unit)
    public func unit(for lane: EncoderLane) -> ComputePlacement.Unit
    public var sharesOneEncoder: Bool { get }          // compute == bulk
    public struct Refusal: Error, Equatable, CustomStringConvertible { public let description: String }
    /// The default when the file, the section or a key is missing.
    public static func read(settingsDirectory: URL) throws -> EncoderComputeUnits
    public static func parse(configData data: Data) throws -> EncoderComputeUnits
}
extension GeniusLocusKit {
    /// Installed before estates open; encoders built afterwards load on these units.
    public func setEncoderComputeUnits(_ units: EncoderComputeUnits)
}
```

```rust
pub enum EncoderLane { Recall, Bulk }                  // as_str(): "recall" | "bulk"
pub struct EncoderComputeUnits { pub compute: PlacementUnit, pub bulk: PlacementUnit }
impl EncoderComputeUnits {
    pub const DEFAULT: Self;                           // both PlacementUnit::NeuralEngine; also Default
    pub fn unit_for(&self, lane: EncoderLane) -> PlacementUnit;
    pub fn shares_one_encoder(&self) -> bool;
    pub fn read(settings_dir: &Path) -> Result<Self, String>;
    pub fn parse(bytes: &[u8]) -> Result<Self, String>;
}
pub const SECTION: &str = "encoder";                   // encoder_compute_units
pub const COMPUTE_UNIT_KEY: &str = "compute_unit";
pub const BULK_COMPUTE_UNIT_KEY: &str = "bulk_compute_unit";
pub fn unit_named(text: &str) -> Option<PlacementUnit>;   // "neural-engine" | "gpu" | "cpu"
impl EstateCoordinator {
    pub fn set_encoder_compute_units(&mut self, units: EncoderComputeUnits);
    pub fn encoder_compute_units(&self) -> EncoderComputeUnits;
}
```

Values are `neural-engine`, `gpu` and `cpu`; both keys default to
`neural-engine`. The read refuses, with the same text in both ports,
`encoder configuration is unreadable`, `encoder configuration must be an
object`, `encoder configuration repeats a key` and `encoder.<key> must be
neural-engine, gpu or cpu`; the product then installs the default and
prints `mootx01 encoder: <reason>; both lanes stay on neural-engine`
(Swift `EncoderSettings.install(on:settingsDirectory:)`, Rust AriaMcpKit
`runtime::encoder_compute_units_for(record)`, carried by
`EstateOpening::for_record` as `encoder_compute_units`, the in-memory serve
included). Every Rust opening constructor that serves an estate installs
the admission ledger (`set_runtime_accounting_context`;
`has_runtime_accounting_context()` reads it), and the factories charge it
before the model loads. Bulk-lane
consumers: the span-encode duty, the fact-vector pass and, under the
developer signal log, whole-pool cross scoring (`pairScorer(profile:for:lane:)`
/ `pair_scorer_for(handle, profile, lane)`, CROSSENCODER_INTERFACE). SPEC §
Encoder compute units and lanes.

## Encoder and scorer makers

The product installs the maker each lane's span encoder and pair scorer are
built through. With none installed, GeniusLocusKit builds them through
CorpusKitProviders' `SpanEncoderFactory` and `PairScorerFactory`. On every
path the kit asks its model-directory resolver (`ModelDirectoryResolving`)
for the directory first, and never calls a maker without one.

```swift
/// The lane's model spec, its unit, the resolved model directory, the encoder batch.
public typealias SpanEncoderMaker =
    @Sendable (EncoderModelSpec, ComputePlacement.Unit, URL, Int) async throws -> any SpanEncoder
/// The cross-encoder profile, the lane's unit, the resolved model directory.
public typealias PairScorerMaker =
    @Sendable (CrossEncoderProfile, ComputePlacement.Unit, URL) async throws -> any PairScorer
public extension GeniusLocusKit {
    /// nil returns to SpanEncoderFactory. Then retries activation, without seeding, on every
    /// open estate whose span lane is off for want of an encoder and is not dead.
    func installSpanEncoderMaker(_ maker: SpanEncoderMaker?) async
    /// nil returns to PairScorerFactory.
    func installPairScorerMaker(_ maker: PairScorerMaker?)
}
```

```rust
// Both at the crate root.
pub type SpanEncoderMaker = Box<dyn Fn(&EncoderModelSpec, PlacementUnit, &Path, usize)
    -> Result<Arc<dyn SpanEncoder>, EncoderError> + Send + Sync>;
pub type PairScorerMaker = Box<dyn Fn(&CrossEncoderProfile, PlacementUnit, &Path)
    -> Result<Arc<dyn PairScorer>, EncoderError> + Send + Sync>;
impl EstateCoordinator {
    /// None returns to SpanEncoderFactory. Then retries activation, without seeding, on every
    /// open estate whose span lane is off for want of an encoder and is not dead.
    pub fn install_span_encoder_maker(&mut self, maker: Option<SpanEncoderMaker>);
    /// None returns to PairScorerFactory.
    pub fn install_pair_scorer_maker(&self, maker: Option<PairScorerMaker>);
}
```

Both makers and both install calls are present in every build: the Swift
pair maker is not behind `MOOTX01_CROSS_ENCODER`, and the Rust ones are not
behind the `test-seams` or `cross-encoder` features.

One span maker serves every lane. The recall lane is built on
`encoder.compute_unit`; a bulk lane on another `encoder.bulk_compute_unit`
gets its own maker call with that unit, so its own encoder; lanes on one unit
share one encoder. A maker error is an ordinary load failure: no encoder for
that session, one log line, and the duty retries. Only `modelDead` and
`deadlineExceeded` make the lane dead, as for any encoder (§ Span encoder
activation, "Dead lane").

There is no test-only setter: Swift `setTestPairScorerMaker(_:)` and Rust
`set_test_span_encoder_maker`, `set_test_bulk_span_encoder_maker` and
`set_test_pair_scorer_maker` do not exist; tests install a maker through the
calls above.

## Encoder placement (4.45.0)

```swift
public struct EncoderPlacementReport: Sendable, Equatable {
    public enum Kind: String { case span, cross }
    public enum Unit: String { case neuralEngine = "neural-engine", gpu, cpu, notLoaded = "not-loaded" }
    public let kind: Kind
    public let lane: EncoderLane
    public let modelID: String
    public let requestedUnit: ComputePlacement.Unit   // the lane's setting
    public let unit: Unit
    public let fallbackReason: String?
    public init(kind: Kind, lane: EncoderLane, modelID: String, requestedUnit: ComputePlacement.Unit,
                unit: Unit, fallbackReason: String? = nil)
    /// `mootx01 encoder: estate <uuid> <model-id> <kind> <lane> on <unit>[/<provider>]`,
    /// plus ` (requested <unit>)` when the unit differs from the requested one and
    /// ` (fallback: <reason>)` when a reason is recorded; uuid lower-case. The
    /// `/<provider>` suffix appears only when the seam reports a provider; no
    /// Swift seam reports one, so the Swift line carries no suffix.
    public func serveLine(estateUUID: UUID) -> String
}
public extension GeniusLocusKit {
    func encoderPlacements(for handle: EstateHandle) async -> [EncoderPlacementReport]
}
```

```rust
pub enum EncoderPlacementKind { Span, Cross }            // as_str(): "span" | "cross"
pub enum EncoderPlacementUnit { NeuralEngine, Gpu, Cpu, NotLoaded } // as_str(): "neural-engine" | "gpu" | "cpu" | "not-loaded"
pub struct EncoderPlacementReport {
    pub kind: EncoderPlacementKind,
    pub lane: EncoderLane,
    pub model_id: String,
    pub requested_unit: PlacementUnit,
    pub unit: EncoderPlacementUnit,
    pub fallback_reason: Option<String>,
    pub provider: Option<String>,
}
impl EncoderPlacementReport {
    /// A loaded seam's compute_placement(): its unit, reason and provider, or cpu with no provider for None.
    pub fn from_placement(kind: EncoderPlacementKind, lane: EncoderLane, model_id: String, requested_unit: PlacementUnit, placement: Option<ComputePlacement>) -> Self;
    /// A lane with no encoder held (reason when its load failed); no provider.
    pub fn not_loaded(kind: EncoderPlacementKind, lane: EncoderLane, model_id: String, requested_unit: PlacementUnit, reason: Option<String>) -> Self;
    /// `mootx01 encoder: estate <uuid> <model-id> <kind> <lane> on <unit>[/<provider>]`, the
    /// `/<provider>` suffix only when `provider` is Some, then ` (requested <unit>)` when the
    /// unit differs from the requested one and ` (fallback: <reason>)` when a reason is recorded.
    pub fn serve_line(&self, estate_uuid: &[u8; 16]) -> String;
}
impl EstateCoordinator { pub fn encoder_placements(&self, handle: &EstateHandle) -> Vec<EncoderPlacementReport>; }
```

One report per encoder kind and lane: the span encoder's recall and bulk
reports when one is registered, then the cross encoder's when the build can
load one (Swift trait `CrossEncoder`, Rust feature `cross-encoder`) or a
scorer slot is held; empty when the estate has no encoder. A recall report
reads the registered seam's placement; a bulk report reads the recall
seam's while the two compute units match, the bulk lane's own encoder while
one is held, and is `not-loaded` otherwise. Swift reads
`computePlacement()` (the Core AI seam's requested unit, or the next unit
of neural-engine, gpu, cpu with the requested unit's refusal as
`fallbackReason`); a seam with no unit choice reports `cpu`. Rust reads
`compute_placement()`: its ONNX Runtime seams report the unit of the
provider list a session accepted and that provider, with the requested
unit's refusal off it. The provider is on the serve line only:
`moot_estate_status` `encoders` carries no provider. Both ports
CHECK the cross encoder's model at estate activation (`activateCrossEncoder`
/ `activate_cross_encoder`, after the span encoder, when the estate's
provider is the encoder) and load it at the first rerank, so a resident
scorer reports its unit; a checked-but-unloaded scorer reports `not-loaded`
with no reason (lane on, idle), a missing or mismatched model `not-loaded`
with `model_unavailable` (lane off), and a failed load `not-loaded` with
`temporarily_unavailable` (retry pending), all under the packaged
`ms-marco-minilm-l6-cross-v1`; a build without the trait or feature reports
no cross entry. Swift `crossEncoderLaneLine(for:)` (public) returns the
lane-state line the serve prints after the placement lines (Rust prints it
from the check). The read never loads a model. The serve prints
`serveLine` / `serve_line` once per report after encoder activation (Swift
`ServeCommand`, Rust `aria_mcp::runtime::run`), and `moot_estate_status`
carries the list as `encoders` (ARIA_MCP INTERFACE 5.30.0). The Rust
activation line reads `mootx01 encoder: estate <uuid> <model-id> batch <b>
threads <t> on <unit>` with ` (fallback: <reason>)` when one is recorded; a
Rust bulk-lane span encoder prints its `serve_line` when it loads. The
cross encoder prints `mootx01 cross encoder: estate <uuid> lane on|off
(...)` at open and its `serve_line` when it loads, the bulk lane's own
scorer included.

*End of GeniusLocusKit Interface.*


## Cross-encoder activation (`rerankDirective: .apply`, 3.17.0)

The cross-encoder stage checks `ms-marco-minilm-l6-cross-v1` at open
through the installed `ModelDirectoryResolving`, builds the scorer at the
first `apply` through the installed pair scorer maker, or `PairScorerFactory`
when none is installed (§ Encoder and scorer makers), releases it after 15 idle minutes
and rebuilds it at the next; a missing model is lane `off`, a failed build
`temporarily-unavailable` with a retry wait of 30 s doubling to 30 minutes
(`CROSSENCODER_SPEC.md` § 5.9 owns the lifecycle and the three constants). The manifest keys
`cross_encoder_pool`, `cross_encoder_head` (positive integers as text) set
the pool and head, up to the 512 ceiling, for a routed apply and for a column
scored for a formula alike (4.42.0); `cross_encoder_spans` lowers the
profile's spans; `cross_encoder_profile` is informational. Compile gate: Swift trait `CrossEncoder`
(`MOOTX01_CROSS_ENCODER`), Rust feature `cross-encoder`; off, an apply
degrades with `capability_off`. Full signatures, the stage's pure
functions and the report: `CROSSENCODER_INTERFACE.md`.

```swift
extension GeniusLocusKit {
    static var crossEncoderPoolMetaKey / crossEncoderHeadMetaKey / crossEncoderSpansMetaKey / crossEncoderProfileMetaKey: String
    static var packagedCrossEncoderProfiles: [String: CrossEncoderProfile]
    func registerPairScorer(_ scorer: any PairScorer, for handle: EstateHandle)
    func isPairScorerRegistered(for handle: EstateHandle) -> Bool
    func provisionCrossEncoderLimits(pool: Int, head: Int, spans: Int, for handle: EstateHandle) async throws
    func provisionedCrossEncoderLimits(profile: CrossEncoderProfile, effort: CrossEncoderEffort, for handle: EstateHandle) async -> CrossEncoderLimits
}
```

```rust
impl EstateCoordinator {
    pub const CROSS_ENCODER_POOL_META_KEY / CROSS_ENCODER_HEAD_META_KEY / CROSS_ENCODER_SPANS_META_KEY / CROSS_ENCODER_PROFILE_META_KEY: &str;
    pub fn packaged_cross_encoder_profile(profile_id: &str) -> Option<CrossEncoderProfile>;
    pub fn register_pair_scorer(&mut self, handle: &EstateHandle, scorer: Arc<dyn PairScorer>);
    pub fn is_pair_scorer_registered(&self, handle: &EstateHandle) -> bool;
    pub fn provision_cross_encoder_limits(&self, handle: &EstateHandle, pool: usize, head: usize, spans: usize) -> Result<(), VerbDispatchError>;
    pub fn provisioned_cross_encoder_limits(&self, handle: &EstateHandle, profile: &CrossEncoderProfile, effort: CrossEncoderEffort) -> CrossEncoderLimits;
    pub fn pair_scorer_for(&self, handle: &EstateHandle, now_millis: i64, lane: EncoderLane) -> Result<(Arc<dyn PairScorer>, bool), String>;
    pub fn activate_cross_encoder(&self, handle: &EstateHandle);
    pub fn release_idle_cross_encoders(&self, now_millis: i64);
}
```

## Estate preferences table (`EstatePreferenceTable.swift`; Rust `estate_preference_table.rs`, 4.72.0)

The estate's declared preferences table (SPEC § Estate preferences table):
`estate_preferences(key TEXT PK, value TEXT, keyID TEXT NULL, updated_at TEXT)`
under its own kit ID `GeniusLocusKitPreferences` v1, outside the composite
version. An absent table or row reads unset. The upgrade step that moves the
`config.json` preferences in is `PreferenceTableMigration`; the one that moves
an estate's manifest-held settings in is `ManifestPreferenceFold` (4.80.0).

```swift
public enum EstatePreferenceRow: String, Sendable, CaseIterable, Equatable {
    case recallEffort = "recall.effort", recallCandidatePick = "recall.candidate_pick"
    case factJudge = "fact_extraction.judge", factThresholdMode = "fact_extraction.threshold_mode"
    case factReceiptBypass = "fact_extraction.receipt_bypass"   // on | off, unset off (4.83.0); not a moved row
    case factExtractorUnit = "fact_extraction.extractor_unit"   // gpu | neural_engine, unset gpu (4.84.0); not a moved row
    case jevJudgeKey = "fact_judge_jev.key", jevJudgeSwitch = "fact_judge_jev.switch"   // the key is secret: never shown
    public static let movedFromSettings: [(row: EstatePreferenceRow, section: String, key: String)]  // the four JSON rows
    public static let jevRows: Set<EstatePreferenceRow>   // [.jevJudgeKey, .jevJudgeSwitch]: setJevJudge alone writes them (4.75.0)
}
public struct EstatePreferenceTable: Sendable {
    public static let tableName = "estate_preferences", kitID = "GeniusLocusKitPreferences"
    public static let schemaDeclaration: SchemaDeclaration
    public init(storage: any Storage, estateID: UUID? = nil)   // the estate audit events name; nil: the storage configuration's
    public var storesInClear: Bool                              // plaintext or Off mode, or PostgreSQL without row encryption (4.75.0; Off: ADR 0279)
    public static let jevAuditVerb = "preferenceChanged", jevAuditActor = "estate-preferences"
    public func ensure() async throws                                   // create when absent
    public func exists() async throws -> Bool
    public func values() async throws -> [EstatePreferenceRow: String]  // empty without the table; unknown keys skipped
    public func value(_ row: EstatePreferenceRow) async throws -> String?
    public func set(_ row: EstatePreferenceRow, to value: String, now: Date) async throws
    public func set(_ rows: [(EstatePreferenceRow, String)], now: Date) async throws   // one transaction; a Jev row throws jevRowNeedsJevSetter
    public func remove(_ row: EstatePreferenceRow) async throws   // a Jev row throws jevRowNeedsJevSetter (4.75.0)
    // The settings import marker, row `preferences.settings_imported` (4.74.0): no reader sees it.
    public func settingsImported() async throws -> Bool
    public func importSettings(_ rows: [(EstatePreferenceRow, String)], now: Date) async throws   // rows + marker, one transaction; a Jev row throws
    public func markSettingsImported(now: Date) async throws                                     // provision writes it
}
extension GeniusLocusKit {
    public func preferenceTable(for handle: EstateHandle) throws -> EstatePreferenceTable   // estateNotOpen for a stale handle; estateID = handle.estateUUID
}
// The Jev judge setting (4.73.0)
public enum JevJudgeSettingError: Error, Equatable, Sendable, CustomStringConvertible {
    case unknownSwitch, emptyKey, invalidKey, keyAndClear, nothingToChange   // texts shared with Rust; none carries the key
    case plaintextKeyRefused     // a key where the table stores in clear, without allowPlaintextKey (4.75.0)
    case jevRowNeedsJevSetter    // a Jev row through a generic setter (4.75.0)
}
public struct JevJudgeSettingState: Equatable, Sendable {
    public let judge: String                     // "on" / "off"
    public let origin: String                    // "setting" / "default" / "refused"
    public let keySet: Bool
    public var line: String                      // "jev_judge <on|off> (<origin>); key <set|not set>"
}
extension EstatePreferenceTable {
    public func jevJudgeState() async throws -> JevJudgeSettingState
    // One transaction: the rows, a key clear, and one `preferenceChanged` audit event per row written or cleared,
    // reason `<row>=<on|off|set|cleared>`, estate and row id `estateID`, no value (4.75.0).
    public func setJevJudge(judge: String?, key: String?, clearKey: Bool, allowPlaintextKey: Bool,
                            now: Date) async throws -> JevJudgeSettingState
}
// The per-kind quality levels, rows `fact_extraction.level.<kind>` (4.77.0)
public enum FactQualityLevelSetting {
    public static let keyPrefix = "fact_extraction.level."
    public static let levels = [95, 90, 85, 80, 75]   // strictest first
    public static let defaultLevel = 90                // an absent row
    public static let kinds: [String]                  // the 39 finder templates, name order
    public static func key(_ kind: String) -> String
    public static func level(named text: String) -> Int?   // the decimal digits only
}
public enum FactQualityLevelError: Error, Equatable, Sendable, CustomStringConvertible {
    case unknownKind(String)                          // "unknown fact kind '<kind>'"
    case invalidLevel(kind: String, value: String)    // "invalid level '<value>' for fact kind '<kind>'; allowed: 95, 90, 85, 80, 75"
}
extension EstatePreferenceTable {
    public func qualityLevelRows() async throws -> [String: String]   // known kinds as stored; empty without the table
    public func setQualityLevel(kind: String, level: String, now: Date) async throws   // the only writer; refusals write nothing
}
// The estate settings (4.80.0): rows under the key their own setter names; no reader reads the manifest.
public enum EstateSettingKeys {
    public static let factConfidenceFloor = "fact_confidence_floor", modesConfig = "modes_config"
    public static let featurePreferencePrefix = "feature_preference.", deviceExecutionPrefix = "device_execution."
    public static let exact: [String]      // the nine EstatePreferenceKey raw values, then the floor and the modes config
    public static let prefixes: [String]   // [featurePreferencePrefix, deviceExecutionPrefix]
    public static func contains(_ key: String) -> Bool   // visible ASCII only, byte-compared: exact, or a prefix plus at least one byte
}
public enum EstateSettingError: Error, Equatable, Sendable, CustomStringConvertible {
    case notASetting(String)          // "'<key>' is not an estate setting"; nothing written
    case writtenOnlyBySetter(String)  // a key only its own setter writes (feature_preference.fact-extraction:
                                      // setFactExtractionEnabled); nothing written (ADR 0233)
}
extension EstatePreferenceTable {
    public func setting(_ key: String) async throws -> String?                       // nil when unset, no table, or not a setting key
    public func settings(prefix: String) async throws -> [String: String]            // only the two family prefixes and rows whose key passes contains; else empty
    public func holdsRow(_ key: String) async throws -> Bool                         // a row exists, readable or not (the fold and the seed capsules)
    public func setSetting(_ key: String, to value: String, now: Date) async throws   // notASetting outside EstateSettingKeys;
                                                                                      // writtenOnlyBySetter for feature_preference.fact-extraction; a storage
                                                                                      // primitive: no value check, no recall-generation bump
    public func setSettings(_ rows: [(String, String)], now: Date) async throws       // one transaction; first refused key throws
}
// The upgrade's manifest fold (4.80.0): manifest-held settings into the table once; SQLite only.
public enum ManifestPreferenceFold {
    public struct Report: Equatable, Sendable { public let found, copied: [String]; public init(found: [String], copied: [String]) }   // sorted
    // copied never names feature_preference.fact-extraction: the fold removes that row from the manifest and never
    // copies it, so found can name a key copied does not (ADR 0228).
    public static func run(storage: any Storage, table: EstatePreferenceTable, now: Date) async throws -> Report
}
public enum PreferenceTableMigrationError: Error, Equatable, Sendable, CustomStringConvertible {   // GeniusLocusKitSchemaMigrations
    case migrationRequired(cause: MigrationRequiredCause)
    case unsupportedFuture(found: EstateFormatVersion, current: EstateFormatVersion)
    case unreadable, notAnObject, repeatsAKey, sectionNotAnObject(String), notAString(String), unwritten(String)
}
public enum PreferenceTableMigration {
    public struct Report: Equatable, Sendable { public let found, copied: [EstatePreferenceRow]; public let removedFromSettings: Bool }
    public static func movedValues(settingsDirectory: URL) throws -> [EstatePreferenceRow: String]
    public static func run(settingsDirectory: URL, table: EstatePreferenceTable, now: Date,
                           mayRemoveFromSettings: @Sendable () async -> Bool) async throws -> Report
    /// Copy once: nothing when the table holds the marker (4.74.0).
    public static func importInto(_ table: EstatePreferenceTable, values: [EstatePreferenceRow: String],
                                  now: Date) async throws -> [EstatePreferenceRow]
}
```

```rust
pub mod estate_preference_table {
    pub enum EstatePreferenceRow { RecallEffort, RecallCandidatePick, FactJudge, FactThresholdMode, JevJudgeKey, JevJudgeSwitch }
    // ALL, MOVED_FROM_SETTINGS, JEV_ROWS (JevJudgeKey, JevJudgeSwitch: only set_jev_judge writes them, 4.75.0), as_str(), parse()
    pub struct EstatePreferenceTable;   // TABLE_NAME, KIT_ID, schema_declaration(), new(Arc<dyn Storage>)
                                        // JEV_AUDIT_VERB = "preferenceChanged", JEV_AUDIT_ACTOR = "estate-preferences" (4.75.0)
    impl EstatePreferenceTable {
        pub fn with_estate(storage: Arc<dyn Storage>, estate_id: Uuid) -> Self;   // the estate audit events name (4.75.0)
        pub fn estate_id(&self) -> Uuid;                                          // new(): the storage configuration's
        pub fn stores_in_clear(&self) -> bool;    // plaintext or Off mode, or PostgreSQL without row encryption (4.75.0; Off: ADR 0279)
        pub fn ensure(&self) -> Result<(), StorageError>; pub fn exists(&self) -> Result<bool, StorageError>;
                                          // exists: ledger 0 is absent; a recorded table is attached with
                                          // open_existing (no DDL, no write) first; Swift exists() the same (13.1.0)
        pub fn values(&self) -> Result<BTreeMap<EstatePreferenceRow, String>, StorageError>;
        pub fn value(&self, row: EstatePreferenceRow) -> Result<Option<String>, StorageError>;
        pub fn set(&self, row: EstatePreferenceRow, value: &str, now_ms: i64) -> Result<(), StorageError>;
        pub fn set_all(&self, rows: &[(EstatePreferenceRow, String)], now_ms: i64) -> Result<(), StorageError>;
        pub fn remove(&self, row: EstatePreferenceRow) -> Result<(), StorageError>;
        // set / set_all / remove / import_settings refuse a Jev row with
        // StorageError::InvalidQuery { detail } carrying JevRowNeedsJevSetter's text (Swift throws the typed case).
        // The settings import marker (4.74.0): SETTINGS_IMPORTED_KEY = "preferences.settings_imported".
        pub fn settings_imported(&self) -> Result<bool, StorageError>;
        pub fn import_settings(&self, rows: &[(EstatePreferenceRow, String)], now_ms: i64) -> Result<(), StorageError>;
        pub fn mark_settings_imported(&self, now_ms: i64) -> Result<(), StorageError>;
    }
}
// In estate_preference_table (4.77.0):
pub struct FactQualityLevelSetting;   // KEY_PREFIX, LEVELS: [u8; 5] (FactExtractionKit's FACT_QUALITY_LEVELS),
                                      // DEFAULT_LEVEL: u8, KINDS: [&str; 39], key(kind), level_named(text)
pub enum FactQualityLevelError { UnknownKind(String), InvalidLevel { kind: String, value: String }, Storage(String) }   // Display: Swift's texts
impl EstatePreferenceTable {
    pub fn quality_level_rows(&self) -> Result<BTreeMap<String, String>, StorageError>;
    pub fn set_quality_level(&self, kind: &str, level: &str, now_ms: i64) -> Result<(), FactQualityLevelError>;
}
pub mod preference_table_migration {
    pub enum PreferenceTableMigrationError {
        NotAdmitted(SchemaUpgradeNotAdmitted), MigrationRequired { cause: MigrationRequiredCause },
        BelowCompiledFloor { found: EstateFormatVersion, floor: EstateFormatVersion },
        UnsupportedFuture { found: EstateFormatVersion, current: EstateFormatVersion },
        Unreadable, NotAnObject, RepeatsAKey, SectionNotAnObject(String), NotAString(String), Unwritten(String), Storage(String),
    }
    pub struct PreferenceTableMigrationReport { pub found: Vec<EstatePreferenceRow>, pub copied: Vec<EstatePreferenceRow>, pub removed_from_settings: bool }
    pub fn moved_values(settings_dir: &Path) -> Result<BTreeMap<EstatePreferenceRow, String>, PreferenceTableMigrationError>;
    pub fn run(settings_dir: &Path, table: &EstatePreferenceTable, now_ms: i64,
               may_remove_from_settings: &mut dyn FnMut() -> bool) -> Result<PreferenceTableMigrationReport, PreferenceTableMigrationError>;
    pub fn import_into(table: &EstatePreferenceTable, values: &BTreeMap<EstatePreferenceRow, String>, now_ms: i64)
        -> Result<Vec<EstatePreferenceRow>, StorageError>;   // 4.74.0
}
impl EstateCoordinator {
    pub fn preference_table(&self, handle: &EstateHandle) -> Result<EstatePreferenceTable, GeniusLocusKitError>;   // estate_id = the handle's
}
// In estate_preference_table, the estate settings (4.80.0):
pub struct EstateSettingKeys;   // FACT_CONFIDENCE_FLOOR, MODES_CONFIG, FEATURE_PREFERENCE_PREFIX, DEVICE_EXECUTION_PREFIX,
                                // PREFIXES: [&str; 2], exact() -> Vec<&str>, contains(key) -> bool
pub enum EstateSettingError { NotASetting(String), WrittenOnlyBySetter(String), Storage(String) }   // Display: Swift's text;
                                // set_setting / set_settings refuse feature_preference.fact-extraction with WrittenOnlyBySetter (ADR 0233)
impl EstatePreferenceTable {
    pub fn setting(&self, key: &str) -> Result<Option<String>, StorageError>;
    pub fn settings(&self, prefix: &str) -> Result<BTreeMap<String, String>, StorageError>;   // guarded as Swift's
    pub fn holds_row(&self, key: &str) -> Result<bool, StorageError>;
    pub fn set_setting(&self, key: &str, value: &str, now_ms: i64) -> Result<(), EstateSettingError>;
    pub fn set_settings(&self, rows: &[(String, String)], now_ms: i64) -> Result<(), EstateSettingError>;
}
pub mod manifest_preference_fold {
    pub struct ManifestPreferenceFoldReport { pub found: Vec<String>, pub copied: Vec<String> }   // Default; sorted;
                                // copied never names feature_preference.fact-extraction, as Swift's (ADR 0228)
    pub fn run(storage: &dyn Storage, table: &EstatePreferenceTable, now_ms: i64) -> Result<ManifestPreferenceFoldReport, String>;
}
// estate_preference_table, the Jev judge setting (4.73.0)
pub enum JevJudgeSettingError { UnknownSwitch, EmptyKey, InvalidKey, KeyAndClear, NothingToChange,
                                 PlaintextKeyRefused, JevRowNeedsJevSetter, Storage(String) }   // 4.75.0: the two new cases
pub struct JevJudgeSettingState { pub judge: &'static str, pub origin: &'static str, pub key_set: bool }   // line()
impl EstatePreferenceTable {
    pub fn jev_judge_state(&self) -> Result<JevJudgeSettingState, StorageError>;
    // One transaction: the rows, a key clear, and one `preferenceChanged` audit event per row written or cleared (4.75.0).
    pub fn set_jev_judge(&self, judge: Option<&str>, key: Option<&str>, clear_key: bool, allow_plaintext_key: bool,
                         now_ms: i64) -> Result<JevJudgeSettingState, JevJudgeSettingError>;
}
```

The extracted fact's judge source reaches its stored row: `GeniusLocusKit.factOperationalBitmap(kind:assertion:confidence:judgeSource:)`
(`judgeSource` defaults to `.local`) / `fact_operational_bitmap(kind, assertion, confidence, judge_source)` sets
KGFact bit 16 for `.jev`, and the duty builds each `ShapedFactRequest` with the source drawer's
`FactSourceAccess` (4.73.0).

## Recall settings (`RecallSettings.swift`; Rust `recall_settings.rs`, 4.47.0; table rows since 4.72.0)

The server's recall effort and candidate pick (SPEC § Recall settings): the
`recall.effort` and `recall.candidate_pick` rows of the estate preferences
table, held by the kit / coordinator and read once per recall. Unset effort is
low; unset pick is score.

```swift
public enum CrossEncoderCandidatePick: String, Sendable, Equatable, Hashable, CaseIterable {
    case score, legacy
    public static let spelledList: String                     // "score or legacy"
}
public enum RecallSettingsError: Error, Equatable, Sendable, CustomStringConvertible {
    case unknownEffort(String), unknownCandidatePick(String), notPersisted
}
public struct RecallSettings: Sendable, Equatable {
    public static var effortValues: [String] { get }         // low, medium, high, ultra
    public static var candidatePickValues: [String] { get }  // score, legacy
    public var effort: CrossEncoderEffort?                   // nil: unset
    public var candidatePick: CrossEncoderCandidatePick?     // nil: unset
    public static let unset: RecallSettings
    public init(effort: CrossEncoderEffort?, candidatePick: CrossEncoderCandidatePick?)
    public var effectiveEffort: CrossEncoderEffort { get }   // effort ?? .low
    public var effectivePick: CrossEncoderCandidatePick { get } // candidatePick ?? .score
    public static func effort(named: String) throws -> CrossEncoderEffort
    public static func candidatePick(named: String) throws -> CrossEncoderCandidatePick
    public static func from(rows: [EstatePreferenceRow: String]) throws -> RecallSettings
    public static func read(from table: EstatePreferenceTable) async throws -> RecallSettings
    public static func write(effort: CrossEncoderEffort, to table: EstatePreferenceTable, now: Date) async throws -> RecallSettings
    public static func write(candidatePick: CrossEncoderCandidatePick, to table: EstatePreferenceTable, now: Date) async throws -> RecallSettings
    // a write is refused, the table unchanged, while the other row is refused
    public static func bm25ListCap(effort: CrossEncoderEffort, frontierK: Int) -> Int   // max(frontierK, 64/128/256/512)
}
extension GeniusLocusKit {
    public var recallSettings: RecallSettings { get }                                // in force; unset again after close of the estate whose settings are installed
    public func setRecallSettings(_ settings: RecallSettings)                       // in memory, not persisted
    public func installRecallSettings(for handle: EstateHandle) async throws        // read once the estate is open; refused row installs unset
    public func persistedRecallSettings() async throws -> RecallSettings?          // what the rows hold now; nil without an estate or after its close (Rust Ok(None); the setters refuse notPersisted / NotPersisted)
    public func setRecallEffort(_ effort: CrossEncoderEffort, now: Date) async throws -> RecallSettings   // persist, install, read back
    public func setCandidatePick(_ pick: CrossEncoderCandidatePick, now: Date) async throws -> RecallSettings
}
```

```rust
pub mod recall_settings {
    pub enum CandidatePick { Score, Legacy }                 // ALL, SPELLED_LIST, as_str(), parse()
    pub enum RecallSettingsError { UnknownEffort(String), UnknownCandidatePick(String), NotPersisted, Storage(String) }   // Display: the Swift texts
    pub struct RecallSettings { pub effort: Option<CrossEncoderEffort>, pub candidate_pick: Option<CandidatePick> }
    impl RecallSettings {
        pub const UNSET: Self;
        pub fn effective_effort(&self) -> CrossEncoderEffort; pub fn effective_pick(&self) -> CandidatePick;
        pub fn effort_named(&str) -> Result<CrossEncoderEffort, RecallSettingsError>;
        pub fn candidate_pick_named(&str) -> Result<CandidatePick, RecallSettingsError>;
        pub fn from_rows(&BTreeMap<EstatePreferenceRow, String>) -> Result<Self, RecallSettingsError>;
        pub fn read(&EstatePreferenceTable) -> Result<Self, RecallSettingsError>;
        pub fn write_effort(CrossEncoderEffort, &EstatePreferenceTable, now_ms: i64) -> Result<Self, RecallSettingsError>;
        pub fn write_candidate_pick(CandidatePick, &EstatePreferenceTable, now_ms: i64) -> Result<Self, RecallSettingsError>;
    }
    pub fn bm25_list_cap(effort: CrossEncoderEffort, frontier_k: usize) -> usize;
}
impl EstateCoordinator {
    pub fn recall_settings(&self) -> RecallSettings;
    pub fn set_recall_settings(&mut self, settings: RecallSettings);
    pub fn install_recall_settings(&mut self, handle: &EstateHandle) -> Result<(), RecallSettingsError>;
    pub fn persisted_recall_settings(&self) -> Result<Option<RecallSettings>, RecallSettingsError>;
    pub fn set_recall_effort(&mut self, effort: CrossEncoderEffort, now_ms: i64) -> Result<RecallSettings, RecallSettingsError>;
    pub fn set_candidate_pick(&mut self, pick: CandidatePick, now_ms: i64) -> Result<RecallSettings, RecallSettingsError>;
}
```

The fetch key carries the BM25 list cap and the lexical depth:
`RecallFetchKey(... bm25ListCap:, lexicalDepth:, ...)` /
`RecallFetchKey::new(estate, request, frontier_k, bm25_list_cap, lexical_depth, ...)`, and the
Swift `planAndFetchUnionBest(_:_:frontierK:bm25ListCap:)` takes it (internal,
the fetch tests' entry; the Rust `plan_and_fetch_union_best` reads the
coordinator's setting). Both ports cut, and rank, only the lexical hits the
frame admits (SPEC § Plan, fetch): `RecallFetched.lexicalRankByID` /
`lexical_rank_by_id` and `bm25Hits` / `bm25_list` hold admissible rows only,
and so do `vectorHits` / `vector_list` (the Hamming list, cut at frontierK
after the frame decides). The Rust `RecallFetched.sorted_ids` holds the
compute stage's rows: the pool, every lane's distinct proposal before the
caps (SPEC § Pool ceiling), sorted by id, on every union-best recall,
filtered or not. Rust takes `sorted_ids` before the frame decides admission,
and its `drawer_index` after; the Swift merged buffer holds the admitted rows.
So under a filtering frame a frame-excluded row is in Rust `sorted_ids`, not in
Rust `drawer_index`, and not in the Swift buffer. The returned output agrees
across ports. Swift `vectorHits` merges the
structural fingerprint lane into the Hamming list by id at the higher score, as
Rust `vector_list` does. Rust `graph_score_map` and Swift `graphHits` hold only
the neighbours the frame admits, ranked in discovery order (SPEC § Plan, fetch). The Swift merged buffer (`RecallFetched.merged`) holds every pool
row, a row a cap cut with no source bit. Both ports decide admissibility and
the question's withheld count in their one pool load.

## Estate catalog (`EstateCatalog.swift`; Rust `estate_catalog.rs`)

The catalog surface every mootx01 command and daemon uses to find an
estate. Spec § ESTATE_CATALOG.

**Rust twin** (`genius_locus_kit::{EstateCatalog, EstateRecord,
EstateRecordKind, EstateBackend, EstateManifest, EstateManifestEncryption,
EstateCatalogError, EstateSelector, EstateCatalogNames}`): the same names in
snake case, `EstateCatalogNames::{CATALOG_FILE, DATABASES_FOLDER,
DEFAULT_ESTATE, MANIFEST, PID, DATABASE, …, LEGACY_ENCRYPTION_OPT_OUT}`;
`EstateRecord::{new(name, directory), with(name, directory, kind, backend),
manifest_path, pid_path, database_path, …, legacy_encryption_opt_out_path,
selector_argument, owned_file_paths}`; `EstateManifest::new(name,
schema_version, format_version, encryption, created)` with
`CURRENT_FILE_VERSION` and `ALLOWED_KEYS`; `EstateSelector::parse(value)`
with `name`, `path: Option<PathBuf>`, `directory()`;
`EstateCatalog::{configuration_directory, catalog_path,
initial_default_location, records, active, directory_for_bare_name, create,
load, open, open_selecting(value), open_frozen() -> Result<Self,
EstateCatalogError>, open_frozen_selecting(value: &str) -> Result<Self,
EstateCatalogError> (the frozen opens; they never write, as the Swift
`openFrozen` entries below), record_named, record_at_directory(&Path),
registered_record_selecting(value) -> Result<Option<&EstateRecord>, _>,
register(name, directory, backend), register_value(value), move_default,
relocate, rename, activate, remove, mounted() -> Vec<String>,
is_mounted(name) -> bool, mount(name), unmount(name), read_manifest,
verify_files_stay_inside, write_manifest, remove_manifest(&self, expected:
&EstateRecord) -> Result<(), EstateCatalogError>, is_valid_name}` and the
`default_location` field; `EstateCatalogError::CannotUnmountDefault(String)`,
`EstateCatalogError::DatabaseFilePresent { path: PathBuf }`,
`EstateCatalogError::NotSqliteEstate(String)`,
`EstateCatalogError::InsideInstallTree { path: PathBuf, tree: PathBuf }` and
`EstateCatalogError::RecordMismatch { name: String, expected_directory:
PathBuf, actual_directory: PathBuf }` (the Rust enum has no
`twoDefaultEstates` twin; that case is Swift only). Under the `test-seams`
feature, `EstateCatalog::set_configuration_directory_override(Option<PathBuf>)`
redirects the configuration directory for a dependant's tests, and
`EstateCatalog::set_install_tree_home_override(Option<PathBuf>)` sets the
`<home>` the install tree is taken from for the calling thread (`None`
restores the home rule). The configuration override
is per thread: it is visible only to the thread that set it, so tests that
each set their own run in parallel without a lock and never see each
other's catalog; `None` restores the platform directory for that thread. A
thread that never called the setter reads the most recent override any thread
set (a process-wide fallback that clearing never empties), so a worker
thread of a dependant's test never reaches the real catalog. The
configuration directory comes from the `moot-product-identity` crate
(`packages/libs/MootProductIdentity/rust`), which reads the same
`product_identity.json` fixture as the Swift module.

- `public enum EstateCatalogNames`: the fixed file names: `catalogFile`
  (`estatecatalog.json`), `databasesFolder` (`databases`), `defaultEstate`
  (`default`), `manifest` (`estate.json`), `pid` (`estate.pid`), `database`
  / `databaseWAL` / `databaseSHM` (`estate.sqlite`, `-wal`, `-shm`),
  `queue` / `queueWAL` / `queueSHM` (`estate.queue.sqlite`, `-wal`, `-shm`),
  `vectors` (`estate.vectors.vec`), `drainLease` (`encode.drain.lease`),
  `legacyEncryptionOptOut` (`no-encrypt`).
- `public enum EstateRecordKind: String, Sendable, Codable, Equatable { case
  registered, transient }`.
- `public enum EstateBackend: Sendable, Codable, Equatable { case sqlite,
  postgresql(connectionString: String) }` — `kindName: String` (`sqlite` /
  `postgresql`); encodes as `{"kind": ...}` plus `connectionString` for
  PostgreSQL, and decoding refuses a PostgreSQL entry without a non-empty
  connection string, a SQLite entry with one, or an unknown kind.
- `public struct EstateRecord: Sendable, Codable, Equatable`: `name`,
  `directory: URL`, `kind`, `backend: EstateBackend`
  (`init(name:directory:kind: = .registered, backend: = .sqlite)`);
  derived `manifestURL`, `pidURL`, `databaseURL`, `databaseWALURL`,
  `databaseSHMURL`, `queueURL`, `queueWALURL`, `queueSHMURL`, `vectorsURL`,
  `drainLeaseURL`, `legacyEncryptionOptOutURL`; `selectorArgument: String`
  (the name when registered, the directory path when transient);
  `ownedFileURLs: [URL]` (manifest, pid, database and its WAL/SHM, queue and
  its WAL/SHM, vectors, drain lease, in that order; the legacy marker is not
  an owned file).
- `public struct EstateManifest: Sendable, Codable, Equatable`:
  `currentFileVersion = 1`; `enum Encryption: String { encrypted, plaintext }`;
  `allowedKeys: Set<String>` (`fileVersion`, `name`, `schemaVersion`,
  `formatVersion`, `encryption`, `created`); stored `fileVersion`, `name`,
  `schemaVersion: Int`, `formatVersion: EstateFormatVersion`, `encryption`,
  `created: String`; `init(name:schemaVersion:formatVersion:encryption:created:)`.
- `public enum EstateCatalogError: Error, Sendable, Equatable,
  CustomStringConvertible` — `unreadableCatalog(url:detail:)`,
  `unwritableCatalog(url:detail:)`, `emptyCatalog(url:)`, `invalidName(_:)`,
  `duplicateName(_:)`, `unknownName(_:)`, `cannotRemoveActive(_:)`,
  `cannotRemoveLastRegistered(_:)` (Rust `CannotRemoveLastRegistered(String)`;
  the estate name; text "cannot remove '<name>': it is the only registered
  estate"),
  `cannotUnmountDefault(_:)`, `unregisteredWithoutPath(_:)`, `notAvailableInThisVersion(operation:)`,
  `unreadableEstateManifest(url:detail:)`, `twoDefaultEstates(flat:catalog:)`
  (Swift only; Rust has no twin), `databaseFilePresent(url:)` (something is
  at the estate's database path), `notSQLiteEstate(_:)` (the estate name;
  the record is not on SQLite) and `recordMismatch(name:expectedDirectory:
  actualDirectory:)` (the estate name and the two directories as stored, the
  inspected record's and the registered record's, not their comparison keys;
  never a backend or connection string; Rust `RecordMismatch { name,
  expected_directory, actual_directory }`); the last three are thrown by the
  manifest removal only (`removeManifest`, and `clearPlaintextDeclaration`,
  which removes through it or through the internal `unlinkManifest`); and `insideInstallTree(path:tree:)` (Rust
  `InsideInstallTree { path, tree }`; the estate directory and the install
  tree; text `refused: <path> is inside <tree>, which uninstall removes;
  choose a path outside it`, the same in both ports), thrown by `register`,
  `relocate` and `refuseInsideInstallTree` before any write.
- `public struct EstateCatalog: Sendable, Equatable`: statics `fileName`,
  `productIdentifier`, `defaultName`, `configurationDirectory: URL`,
  `catalogURL: URL`, `initialDefaultLocation: URL`; three test seams under
  `@_spi(Testing)`: `@TaskLocal static var scopedInstallTreeHome: URL?`,
  the `<home>` the install tree is taken from, visible only to that task and
  its child tasks; `@TaskLocal static var scopedConfigurationDirectory:
  URL?`, set with `$scopedConfigurationDirectory.withValue(url) { … }` and
  visible only to that task and its child tasks, and `static var
  configurationDirectoryOverride: URL?`, process-wide and lock-guarded, read
  when no scope is set (suites that assign it serialize among themselves);
  `configurationDirectory` resolves the scope, then the override, then the
  platform directory; stored `defaultLocation:
  URL`, `records: [EstateRecord]` (read-only outside the type), `active:
  EstateRecord` (index zero); `directory(forBareName:) -> URL`;
  `static create() throws`, `static load() throws`, `static open() throws`,
  `static open(selecting: String) throws` (asks `registeredRecord(selecting:)`
  first: a registered name, or a path whose canonical directory is a
  registered record's, moves that record to the front; only a path no
  registered record owns attaches a transient record; an unregistered bare
  name throws `unregisteredWithoutPath`; the selection itself writes
  nothing beyond what the underlying `open()` writes; S-139); `static openFrozen() throws -> EstateCatalog`
  and `static openFrozen(selecting value: String) throws -> EstateCatalog`,
  the frozen posture's opens (S-215, S-219), which never write anything: no
  catalog file, no directory, no Keychain change, no rename. With a catalog
  file present `openFrozen()` loads it as `open()` does; with none it returns
  the catalog `create()` would write (default location
  `<configuration>/databases`, one registered `default` record), in memory
  and never saved. `openFrozen(selecting:)` makes the same in-memory
  selection as `open(selecting:)` over that catalog (registered first,
  transient attach under the same manifest and symbolic link checks,
  `unregisteredWithoutPath` for a bare unregistered name). Under the
  `MigrationFlatLayoutToCatalog` trait neither runs the flat-layout adoption:
  a flat estate at the configuration directory is left where it is, and
  nothing is thrown for it. What each entry writes: `open()` and
  `open(selecting:)` create the catalog file on a first run (and, under that
  trait, run the flat-layout adoption); `openFrozen()` and
  `openFrozen(selecting:)` never write;
  `record(named:) -> EstateRecord?` (any kind: the first record of that name,
  a transient record at the head included);
  `record(atDirectory: URL) -> EstateRecord?` (the registered record whose
  directory has the same canonical path: the longest existing prefix with
  symbolic links resolved and its on-disk case, the absent tail as typed or,
  where the prefix directory itself looks names up case-insensitively and
  no dangling link begins the tail, compared with ASCII case folded using
  that directory's listing and no-follow identities (Unix device/inode;
  Windows volume serial number/full 128-bit file ID; unavailable evidence
  means exact comparison); so a registered directory that does not exist still matches
  through a link or a case variant; names compare by the target
  filesystem's identity (S-227): canonically equivalent Unicode spellings
  are one name in Swift on APFS and two in Rust on Linux and NTFS, the
  correct identity on each platform, and where they do not match the
  comparison is exact, which can attach a transient but never selects
  another directory's record; SPEC § ESTATE_CATALOG Registered lookup;
  never a transient); `registeredRecord(selecting: String) throws -> EstateRecord?`
  (the registered record a `--db <value>` names, by name or by canonical
  directory; nil when none; throws `invalidName` only; selects and attaches
  nothing);
  mutating `register(name:directory:backend: = .sqlite)`, `register(_ value: String)`,
  `moveDefault(to:)` (refuses with `notAvailableInThisVersion`),
  `relocate(name:to:)`, `rename(_:to:)` (a mounted estate stays mounted
  under its new name; when the record's directory holds an `estate.json`, on
  either backend, the same call rewrites the name in it, both ports: a manifest
  `readManifest` refuses throws `unreadableEstateManifest` before any write, and a
  failed catalog save writes the old manifest back and rethrows the save's error;
  no `estate.json`, no manifest step; a crash between the two writes is not
  repaired (GENIUSLOCUSKIT_SPEC, Mutation). Rust `rename(name, new_name)`, same
  behaviour. Status: the manifest rewrite is built in GeniusLocusKit's rename
  change, not yet on develop; on develop rename leaves `estate.json` naming the
  old name),
  `activate(name:)` (the stored mounted list is
  unchanged), `remove(name:)` (the estate leaves the mounted list). Every
  mutator and `registeredRecord(selecting:)` look up the registered record of a
  name only, a transient record never counting: `relocate`, `rename` and
  `activate` throw `unknownName` for a name only a transient record carries and
  save nothing; the duplicate-name check of `register` and `rename` counts
  registered records only; `remove` throws `cannotRemoveActive` only when the
  registered record is the head, and `cannotRemoveLastRegistered` when removing
  the record would leave the catalog with no registered record, whatever sits at
  the head and whatever transient records remain (checked after `unknownName` and
  `cannotRemoveActive`; nothing is saved); `checkRemove(name:) throws` (Rust
  `check_remove(&self, name: &str) -> Result<(), EstateCatalogError>`) reads the
  loaded catalog, saves nothing, and throws exactly the refusal `remove` would
  give for that name, in the same order; `remove` runs it first, and `mootx01 db
  delete` calls it before any destructive step (ADR 0310; Status: not built yet,
  names may change in GeniusLocusKit's change); `unmount` keeps its name-keyed default rule
  (GENIUSLOCUSKIT_SPEC, Mutation). Rust, same behaviour. Status: built in
  GeniusLocusKit's catalog change, not yet on develop;
  `mounted: [String]` (the default, index zero, first, then the stored
  list in mount order without the default; the default alone when the file
  has no `mounted`); `isMounted(name:) -> Bool` (true for the default);
  mutating `mount(name:)` and `unmount(name:)`, each saving the file:
  mounting an already-mounted estate or unmounting one that is not mounted
  changes nothing in the list, unmounting the default throws
  `cannotUnmountDefault`, and a name no registered record carries (a
  transient's included) throws `unknownName`; `load()` throws
  `unreadableCatalog` when `mounted` names an unregistered estate or
  repeats a name;
  `static readManifest(of:) throws -> EstateManifest`,
  `static verifyFilesStayInside(_:) throws`,
  `static writeManifest(_:to:) throws`, `static isValidName(_:) -> Bool`;
  `func removeManifest(of expected: EstateRecord) throws` (not mutating; Rust
  `remove_manifest(&self, expected: &EstateRecord)`), which deletes
  `estate.json` of the registered SQLite estate that `expected` matches when
  nothing is at its database path, and writes or touches nothing else. The
  caller passes the record it inspected. Checks validation refusals in order,
  before removal and without modifying the directory: no registered record
  of `expected.name`, a transient one not counting, throws `unknownName`; a
  record that is not registered, or whose normalised directory or full backend
  differs from the registered record of that name, throws `recordMismatch`
  before any filesystem inspection (directories compare lexically, a rooted `..`
  clamping at the root and leading relative `..` kept, exact bytes in Swift
  and path equality in Rust; PostgreSQL connection strings compare
  byte for byte; no alias, case or Unicode widening); a record not on SQLite
  throws `notSQLiteEstate`; anything at the database path, read
  without following links (a file, a directory, a dangling symbolic link),
  throws `databaseFilePresent(url:)` naming that path; a refusal of
  `verifyFilesStayInside` (a symbolic-linked estate directory, manifest or
  other owned file) throws its `unreadableEstateManifest`; then nothing at
  the manifest path, or no estate directory, is success and creates nothing;
  a manifest path that is not a regular file throws `unreadableEstateManifest`
  and is left in place; otherwise the file is removed without being read, and
  a failed removal throws `unwritableCatalog` naming the manifest. Only an
  lstat failing with "no such file" (ENOENT; Rust `NotFound`) shows a path
  absent; any other lstat failure of the database or manifest path throws
  `unreadableEstateManifest` and removes nothing. Only the database file is
  checked, not its sidecars or the queue, vectors and lease files. The
  intended caller is `mootx01 upgrade`'s repair step. The match reads the
  receiver's snapshot without reloading the catalog; the call is not atomic
  with the unlink and gives no protection against a same-tuple replacement
  (ABA) or a replaced directory.
- `public static func EstateCatalog.refuseInsideInstallTree(_ path: URL)
  throws(EstateCatalogError)` (Swift) and `pub fn
  EstateCatalog::refuse_inside_install_tree(path: &Path) -> Result<(),
  EstateCatalogError>` (Rust): refuses an estate directory at or inside the
  install tree with `insideInstallTree`, before any write; nothing is
  written on refusal.
- `EstateCatalog.installTree() -> URL?` (Swift) / `EstateCatalog::install_tree()
  -> Option<PathBuf>` (Rust): the install tree the refusal checks,
  `<home>/.mootx01` under the home rule (SPEC § ESTATE_CATALOG, Install
  tree); `nil` / `None` when no absolute home resolves. `mootx01 uninstall`
  prints and removes this tree.
- `public struct EstateCatalog.EstateSelector: Sendable, Equatable`:
  `init(_ value: String) throws`, `name`, `path: URL?`, `directory: URL?`.
  A bare `~` or a leading `~/` expands to the process home; `~user` is a
  literal component (both ports).

## Estate open posture (`EstateOpenPosture.swift`; Rust `estate_open_posture.rs`)

Spec § ESTATE_OPEN_POSTURE.

Database-key custody runs through the public protocol `GLKEstateKeyCustody`;
production uses the `KeychainEstateKeyCustody` conformer. The requested-posture
and legacy-path checks take a `custody:` argument; other forms have internal
overloads whose `custody:` defaults to the Keychain custody. Tests pass an
in-memory custody so no test saves to a Keychain (R-326, S-324).

**Rust twin** (`genius_locus_kit::{EstateOpenPosture, EstateOpenPostureKind,
EstateOpenPostureError}`): `EstateOpenPosture::resolve(&EstateRecord)` and
`resolve_file(database, registered, manifest: Option<EstateManifestEncryption>,
backup: Option<&InstallKeyBackup>)` return `(EstateOpenPosture,
EstateEncryptionConfig, Option<EstateManifestEncryption>)`: the posture, the
configuration to open with and the effective declaration. The configuration is
the one the posture decided (`EstateEncryptionConfig::plaintext()` for the two
plaintext postures, `EstateEncryptionConfig::off()` for an Off estate,
`full_database_with_key(key)` with the key read from custody for the two
encrypted postures; the key is read once, inside resolve). The order and labels
of the returned values are each port's own form (ADR 0304). The posture is (`kind:
EstateOpenPostureKind::{NewEncrypted, NewPlaintextDeclared,
ExistingEncrypted, ExistingPlaintext, Off}`, `encryption_pending: bool`,
`is_plaintext()`, `encryption_pending_notice() ->
Option<&'static str>`, the Rust posture carrying no manifest method (Swift
carries it as `EstateOpenPosture.declaredEncryption(for:)`; Rust
`EstateManifestEncryption::for_config`), the text `ENCRYPTION_PENDING_NOTICE`, "encryption
pending: run mootx01 upgrade", true only for a registered `ExistingPlaintext`
estate with something at its key path); the manifest word for an open config
is `EstateManifestEncryption::for_config(&EstateEncryptionConfig)` (`Off` gives
`off`, `Plaintext` gives `plaintext`, `RowEncryption` and `FullDatabase` give
`encrypted`), the posture carrying no manifest method; `resolve` passes `backup: None`,
which is `InstallKeyBackup::platform_default()`, resolved only when a key is
loaded or created; `manifest_encryption_of(&EstateRecord) ->
Result<Option<EstateManifestEncryption>, EstateOpenPostureError>` reads the record's
manifest declaration (`None` for an absent manifest) and is the manifest gate the
record form runs; `encryption_pending(record: &EstateRecord) -> Result<bool,
EstateOpenPostureError>` is the read-only pending probe, the twin of Swift
`encryptionPending(for:)` (the file header and an lstat of the key path, the
rule `resolve` applies to `encryption_pending`; false for a transient or
PostgreSQL record; never loads, restores or creates a key and never writes;
never returns `Err`; the `Result` matches Swift's throwing form); errors are `EncryptedEstateKeyMissing` (a key that cannot be loaded or
restored, `detail` the library's fix-it text; or a transient ciphertext
file), `KeyFileUnavailable` (any other custody failure, the library's text),
`InstallKeyRefusedBesideEncryptedEstate { key: PathBuf, estate: String, detail:
String }` (`create_install_key` refused a first key beside an encrypted estate,
R-78; `detail` is the library's fix-it text as given),
`EstateFileHasOtherLinks { database: PathBuf }` (a zero-length database file
with more than one link, R-55 and EstateEncryption Caller duty 9; returned
before any key call, for every record kind and in harness builds; unix only,
since Windows std has no stable link count),
`PreEncryptionOrphan { database: PathBuf, recovery: String }` (the canonical
estate file is absent or zero-length (R-38, T13) and the `.pre-encryption` aside
beside it is present,
R-93 and EstateEncryption Caller duty 12; returned before any key call, for
every record kind and in harness builds; `recovery` is the aside's path; the
text is EstateEncryption's refusal as given),
`EncryptedManifestWithoutKey { database: PathBuf, manifest: PathBuf }` (the record's
own manifest declares encryption, its file is absent or zero-length, no key exists,
and nothing to restore it from is present (Rust: no backup record at its path, so a
present record that cannot be used is `KeyFileUnavailable`, not this error); R-200; nothing is written;
the text is in SPEC § ESTATE_OPEN_POSTURE),
`DeclarationContradictsEncryptedFile { database: PathBuf, declared: EstateManifestEncryption }`
(a plaintext or off declaration over a ciphertext file; returned before any key
call or write, for every record kind and in harness builds),
`PlaintextDeclared { database: PathBuf }` (a key was asked for a file that is
not ciphertext under a plaintext declaration; none is made),
`EstateEncryptionOff { database: PathBuf }` (a key was asked for an estate
recorded off),
`BackendHasNoDatabaseFile`, `ManifestRefused(EstateCatalogError)` and
`NewEstateRefused(EstateCatalogError)` (an absent or empty estate whose
directory is at or inside the install tree; carries the catalog's
`InsideInstallTree`, and its text is that refusal's; nothing is written). Key
custody is the Rust port's `db.key` beside the database and its backup record
(`persistence_kit::load_install_key` loads it and restores a missing file
from the backup; `persistence_kit::create_install_key` makes the first key
for a registered new estate with nothing at the key path, and refuses it when
the estate's own directory holds an encrypted estate (R-78); `SqliteStorage`
loads it on open with the same backup location), created and consulted for a
registered record only; there is no
Keychain, so the Swift `provideKey` / `existingKey` / `relocateKey` /
`disposeKey` surface has no Rust form: the key file is created with the
estate and removed with its directory. The cargo feature `harness-keyfile`
(twin of `MOOTX01_HARNESS_KEYFILE`) consults the key file before the record's
kind for every record; off by default and enabled by no product crate. The
decision table is `Tests/Conformance/estate_open_posture_fixture.json`, read
by both ports' tests.

**Pre-encryption orphan (R-93).** Both ports. An absent or zero-length canonical
estate file (nothing at the path, or a zero-length regular file there; R-38)
whose `<canonical file name>.pre-encryption` aside is present beside it is refused before any key call, for every record kind and in
harness builds. The guard is EstateEncryption's: Swift
`EstateEncryptionMigrator.checkPreEncryptionOrphan(at:)`, Rust
`check_pre_encryption_orphan(path)`. It is read-only and not gated by the
harness, so a refusal writes nothing. Swift runs it at the top of
`resolveWithKeyOrigin(databaseURL:registered:manifest:)` and at the top of
`provideDeclaredKeyWithOrigin`, the provider the URL and record forms of
`provideKeyWithOrigin` reach, because a caller may reach the key without
resolving the posture; Rust runs it at the top of
`resolve_file_with_key_origin`. Every older form delegates to one of these, so
no entry point skips it. A zero-length canonical file beside the aside is
refused the same way (EstateEncryption ruling 1, T13); its refusal text still
says "missing" (T10). A symbolic link at the canonical path passes the guard
(SPEC § ESTATE_OPEN_POSTURE, known limits).

Caller duty (R-93, EstateEncryption Caller duty 12): a caller of GLK open gets
this refusal for an absent or zero-length canonical file beside its aside. It
reports the error text as given and stops. Do not create the estate at the canonical path, and do not
rename the aside; the user renames it back. A consumer that matches the posture
error exhaustively must name `preEncryptionOrphan` (Swift) or
`PreEncryptionOrphan` (Rust). The wording is identical across the two ports,
but the recovery path in it is each port's guard's own text. Both ports keep
`..` as written and drop `.` components, so an absolute path (the catalog's
record paths) prints the same path in both; for a relative path they can differ
(SPEC § ESTATE_OPEN_POSTURE, known limits). A caller passes each port's text
through unchanged.

**Encrypted manifest without a key (R-200).** Both ports.
A registered estate whose file is absent or a zero-length regular file, whose own
`estate.json` declares encryption, with no key at the key path and nothing to
restore, is refused. Rust's nothing-to-restore test is the directory backup record's
absence at its path: a present record that cannot be used, or cannot be inspected, is
`KeyFileUnavailable` and not this refusal. Under the Windows-only Registry custody this
refusal is not raised. A ciphertext file beside the database under another name does
not change this: the own manifest decides, whatever the sibling's name. Nothing is
written: no key, Keychain item, backup record or estate file, and the manifest bytes
are unchanged. Transient records are not refused.

Entry points. Rust raises `EstateOpenPostureError::EncryptedManifestWithoutKey` in
`resolve_file_with_key_origin`. `resolve_with_key_origin`, `resolve` and
`resolve_file` return that error unchanged. Swift constructs
`EstateOpenPosture.Error.encryptedManifestWithoutKey(database:manifest:)` in
`provideDeclaredKeyWithOrigin`, the provider the URL and record forms of
`provideKeyWithOrigin` reach. `provideKeyWithOrigin(for:)` reads the record's manifest
before custody for its off check only, which ignores a refusal; a refusal surfaces only at
mint, after every existing-key probe. The record forms of the resolve functions read it
before the decision, and the path forms take the declaration as a parameter (an absent one
is read from the file's own `estate.json` through the gate). `provideKey(for:)`,
`provideKey(databaseURL:manifest:)`, `resolveWithKeyOrigin(for:)`,
`resolveWithKeyOrigin(databaseURL:registered:manifest:)`, `resolve(for:)` and
`resolve(databaseURL:registered:manifest:)` pass it through unchanged. The encryption-pending probes
(`encryptionPending(for:)`, `encryptionPending(databaseURL:registered:)` and Rust
`encryption_pending`) never raise or propagate it. The five clauses, the states not
refused, the exact text and the K-229 ordering are in SPEC § ESTATE_OPEN_POSTURE. A
consumer that matches the posture error exhaustively must name
`encryptedManifestWithoutKey` (Swift) or `EncryptedManifestWithoutKey` (Rust). The text
tells the user to remove the estate and create it again; a caller reports it as given,
as for the pre-encryption orphan.

**Key origin (R-81 step 1).** Both ports offer forms that return the origin of
the key the decision used, as a value beside the posture. Rust:
`EstateOpenPosture::resolve_with_key_origin(&EstateRecord) -> Result<(EstateOpenPosture,
EstateEncryptionConfig, Option<EstateOpenPostureKeyOrigin>,
Option<EstateManifestEncryption>), EstateOpenPostureError>` (posture, config,
key origin, effective declaration) and
`resolve_file_with_key_origin(database, registered, manifest,
backup)`, with the parameters of `resolve_file` and the same four values; `EstateOpenPostureKeyOrigin
{ Minted, Existing, RecreatedFromBackup, RestoredFromBackup }` (`Debug, Clone,
Copy, PartialEq, Eq`). Swift: `EstateOpenPosture.KeyOrigin: Equatable, Sendable`
with `case minted, existing, recreatedFromBackup, restoredFromBackup`;
`resolveWithKeyOrigin(for:)` and `resolveWithKeyOrigin(databaseURL:registered:
manifest:)` return `(encryption:, posture:, keyOrigin: KeyOrigin?, declaration:
EstateManifest.Encryption?)`;
`provideKeyWithOrigin(for:)` and `provideKeyWithOrigin(databaseURL:manifest:)` return
`(key: Data, origin: KeyOrigin)`. For `provideKeyWithOrigin(databaseURL:manifest:)` and
`provideKey(databaseURL:manifest:)`, a nil manifest reads the directory's `estate.json`
through the catalog gate before any Keychain read (`off`: `estateEncryptionOff`; refused:
`manifestRefused`); a non-nil declaration is used as given, except that an `estate.json`
declaring `off` still throws `estateEncryptionOff` (ADR 0299). The origin is `nil` exactly for
`NewPlaintextDeclared` and `ExistingPlaintext`, and present for the two
encrypted postures, in both ports. Errors are unchanged by these forms.

The four cases: `Minted`, this call created the estate's first key; `Existing`,
a key already held was used (Rust `InstallKeySource::KeyFile`; Swift a Keychain
probe, the any-group read, or the `duplicateKey` fallback to `loadKey`; a Rust
harness build with a key file at the key path and an encrypted posture reports
`Existing`: the harness reads the key through its own load and reports that
load's origin); `RecreatedFromBackup`, Rust only, `db.key` absent and rewritten from the
backup record; `RestoredFromBackup`, Rust only, `db.key` present but unusable,
the key taken from the backup and the file left as found. Swift never returns
the two backup cases: Keychain custody keeps no backup record (R-12).

Caller duty (R-79): the kit prints nothing when it restores a key. A caller that
wants to state a restore does so itself, once, from the origin it receives.

The old forms, Rust `resolve` and `resolve_file` and Swift `resolve(for:)`,
`resolve(databaseURL:registered:manifest:)`, `provideKey(for:)` and
`provideKey(databaseURL:manifest:)`, return no key origin. The path forms changed
signature in 7.0.0: the plaintext flag became the manifest's declaration, so Rust
`resolve_file` takes `manifest: Option<EstateManifestEncryption>`, and Swift
`resolve(databaseURL:registered:manifest:)` and `provideKey(databaseURL:manifest:)`
take `manifest: EstateManifest.Encryption?`. Rust `resolve` and Swift `resolve(for:)`
and `provideKey(for:)` take the record and keep their signatures. They are removed in
R-81 step 3 once callers switch to the origin forms; they are not permanent.

- `public enum EstateOpenPosture`: `enum Posture: Equatable, Sendable {
  newEncrypted, newPlaintextDeclared, existingEncrypted, existingPlaintext, off }`;
  `enum Error: Swift.Error, CustomStringConvertible {
  encryptedEstateKeyMissing(databaseURL: URL, underlying: String),
  keychainUnavailable(String), malformedKey(count: Int), unsupportedPlatform,
  backendHasNoDatabaseFile(name: String, backend: String),
  manifestRefused(EstateCatalogError), estateFileHasOtherLinks(databaseURL: URL),
  preEncryptionOrphan(databaseURL: URL, recovery: String),
  encryptedManifestWithoutKey(database: URL, manifest: URL),
  newEstateRefused(EstateCatalogError), estateEncryptionOff(databaseURL: URL),
  declarationContradictsEncryptedFile(databaseURL: URL, declared: EstateManifest.Encryption),
  plaintextDeclared(databaseURL: URL), keyConflict(destination: URL) }`
  (`declarationContradictsEncryptedFile`, Rust `DeclarationContradictsEncryptedFile`:
  a plaintext or off declaration over a ciphertext file; thrown by the resolve
  forms before any key call or write, for every record kind and in harness
  builds; text: "the estate file at <path> is encrypted, but its manifest
  declares <word>. Nothing was opened, created or written. Run mootx01 upgrade
  to record the estate's encrypted posture in its manifest.");
  (`plaintextDeclared`, Rust `PlaintextDeclared`: the key provider refuses a
  plaintext declaration for a file that is not ciphertext before any custody
  read, with "the estate at <path> declares plaintext in its estate.json: it
  has no key, and none is made for it"; a ciphertext file still loads its
  existing key. A zero-length regular `estate.json` is no declaration;
  `EstateCatalog.manifestIsEmpty`);
  (`estateEncryptionOff`, Rust `EstateOpenPostureError::EstateEncryptionOff { database }`:
  a key call reached an estate whose `estate.json` declares encryption `off`; thrown before
  any Keychain, `db.key` or backup read; its description, the same in both ports, is "the
  estate at <path> records encryption off: it has no key, and none is read, made or restored
  for it"; ADR 0293, ADR 0299);
  (`keyConflict`: thrown by `relocateKey`; see below);
  (`newEstateRefused`: the estate file is absent or empty and its directory
  is at or inside the install tree; thrown by `resolveWithKeyOrigin` and
  `provideKeyWithOrigin` before any write, carrying the catalog's
  `insideInstallTree`; its description is that refusal's text, the same as
  the Rust `NewEstateRefused`);
  (`estateFileHasOtherLinks`: the database is a zero-length regular file with
  more than one link, R-55 and EstateEncryption Caller duty 9; thrown by both
  `resolve` forms before any key call, for every record kind and in harness
  builds; its description names the path and says it has other links, the
  same sentence as the Rust `Display`);
  (`preEncryptionOrphan`: the canonical estate file is absent or zero-length and the
  `.pre-encryption` aside beside it is present, R-93 and EstateEncryption Caller
  duty 12; thrown by `resolveWithKeyOrigin` and `provideKeyWithOrigin`, and by the
  older forms that delegate to them, before any key call, for every record kind
  and in harness builds; `recovery` is the aside's path; the description is
  EstateEncryption's refusal as given);
  (`encryptedManifestWithoutKey`: the record's own manifest declares encryption, its
  estate file is absent or a zero-length regular file, and no key exists for the path
  and nothing can be restored (Rust: no backup record at its path; R-200); thrown by
  `provideDeclaredKeyWithOrigin`, the provider behind `provideKeyWithOrigin(for:)` and
  `provideKeyWithOrigin(databaseURL:manifest:)`, passed through by the other forms
  that reach it, and nothing is written; its description is the shared text in SPEC § ESTATE_OPEN_POSTURE);
  `static let keyByteCount = 32`; `static var isKeyCustodyAvailable: Bool`;
  `typealias FileState = EstateEncryptionMigrator.EstateFileState`
  (`absent`, `empty`, `plaintext`, `ciphertext`); `static var plaintextSQLiteMagic: [UInt8]`;
  `static func fileState(at: URL) -> FileState`;
  `static func resolve(for: EstateRecord) throws -> (encryption: EstateEncryptionConfig, posture: Posture, declaration: EstateManifest.Encryption?)`,
  removed in R-81 step 3 once callers switch to `resolveWithKeyOrigin(for:)`
  (reads the record's manifest for the plaintext declaration and throws
  `manifestRefused` when the catalog refuses it, a symbolic link sits among
  the estate files, or the estate directory is itself a symbolic link; an
  absent manifest declares nothing; the record's kind
  decides whether a key may exist; a PostgreSQL record throws
  `backendHasNoDatabaseFile`);
  `static func resolve(databaseURL: URL, registered: Bool, manifest: EstateManifest.Encryption?) throws -> (encryption:, posture:, declaration:)`,
  removed in R-81 step 3 once callers switch to `resolveWithKeyOrigin(databaseURL:registered:manifest:)`,
  for estates that are not catalog records;
  `static func provideKey(for: EstateRecord) throws -> Data`,
  `static func provideKey(databaseURL: URL, manifest: EstateManifest.Encryption?) throws -> Data` (the existing key,
  or a first key minted through `KeychainKeyStore.createFirstKey()`, which takes
  no directory and runs no R-78 scan, for a file that is not ciphertext; a
  `duplicateKey` from that mint falls back to `loadKey`; a ciphertext file with
  no key throws `encryptedEstateKeyMissing`; `provideKey(for:)` and
  `provideKey(databaseURL:manifest:)` are removed in R-81 step 3 once callers switch to
  `provideKeyWithOrigin`),
  `static let encryptionPendingNotice: String` ("encryption pending: run mootx01
  upgrade"), `static func encryptionPending(for: EstateRecord) throws -> Bool`
  and `static func encryptionPending(databaseURL: URL, registered: Bool) throws -> Bool`
  (a registered plaintext file with a key; read-only; false for PostgreSQL;
  the Keychain probe asks for the item's attributes only, never its data,
  under an `LAContext` with `interactionNotAllowed`, so it never prompts and
  never reads key bytes, and throws `keychainUnavailable` on a Keychain
  failure, a locked Keychain included), `static func existingKey(databaseURL: URL) throws -> Data` (never
  mints; reads the `estate.json` in the file's own directory through the catalog gate
  before any custody read: `off` throws `estateEncryptionOff`, a refused manifest throws
  `manifestRefused`, so a record renamed without moving its directory is refused here; a
  caller holding a record reads its key through `resolveWithKeyOrigin(for:)` instead, ADR 0299),
  `@discardableResult static func relocateKey(from: URL, to: URL) throws -> Bool`
  (moves the key to the new path's account and returns true; returns false when
  the old path has no key, or when every key already held at the new path equals
  it, both copies staying; throws `keyConflict(destination:)` when a key at the
  new path cannot be read or differs from the old path's key, or, with no old
  key, when a key and a database file both sit at the new path; never
  overwrites or removes a key at the new path; no Rust form), `@discardableResult static func disposeKey(databaseURL: URL) -> [Swift.Error]`
  (both access groups, best effort, failures returned);
  under `MOOTX01_HARNESS_KEYFILE`, `static func harnessInstallKey(for: URL) throws -> Data?`
  (consulted before the record's kind for every record; honours the plaintext
  declaration on an absent file).
- `public static func EstateOpenPosture.declaredEncryption(for: EstateEncryptionConfig)
  -> EstateManifest.Encryption`: the manifest word for a requested open
  configuration, by `requested.mode`: `.plaintext` gives `.plaintext`, `.off`
  gives `.off`, `.rowEncryption` and `.fullDatabase` give `.encrypted` (the
  manifest records whether the file is encrypted, not which scheme). Rust:
  `EstateManifestEncryption::for_config(&EstateEncryptionConfig)`, the same
  mapping on the manifest enum. Distinct from
  `EstateManifestRefresh.declaredEncryption(_:)` / `declared_encryption`
  (`GeniusLocusKitMigrations`), which reads a record's manifest.
- **Requested-posture check.** Swift
  `requireRequestedPosture(_: EstateEncryptionConfig, for: EstateRecord, custody: any GLKEstateKeyCustody)`
  and `requireRequestedPosture(declared: EstateManifest.Encryption, for: EstateRecord, custody:)`,
  both `throws -> EstateManifest.Encryption` (they return the declared posture);
  Rust `EstateOpenPosture::require_requested_posture(&EstateRecord,
  EstateManifestEncryption) -> Result<(), EstatePostureMismatch>`. Off passes
  unchecked. A transient record refuses encrypted, before any file or key read,
  and passes plaintext. A registered non-SQLite record passes. Over the
  database file, plaintext is refused on a file that is not a plaintext
  database, and encrypted is refused on a plaintext file unless the estate's
  key is held (encryption pending). Swift asks the custody for the key and
  rethrows its error; Rust looks at the key file beside the database.
- **Legacy-path check.** Swift `requireLegacyPosture(declared:databaseURL:custody:)
  throws -> EstateManifest.Encryption`; Rust `require_legacy_posture(database: &Path,
  requested: EstateManifestEncryption) -> Result<(), EstatePostureMismatch>`.
  Reads only; callers run it before anything is resolved or relocated. An absent
  or empty database with a key held for it is refused
  (`keyHeldForAbsentLegacyDatabase`) whatever the posture; with no key it
  passes. Over any other file off passes, and the posture table above decides.
- **Clearing a stale plaintext declaration.** Swift
  `clearPlaintextDeclaration(of: EstateRecord, in: EstateCatalog) throws -> Bool`;
  Rust `clear_plaintext_declaration(&EstateCatalog, &EstateRecord) ->
  Result<bool, EstateDeclarationClearError>` (`Contradicted(EstatePostureMismatch)`,
  `Catalog(EstateCatalogError)`). It clears only for a registered SQLite estate
  with nothing at the `no-encrypt` marker path (lstat) whose manifest declares
  plaintext at a format below 1.19. Over a plaintext database the manifest is
  unlinked, and over an absent one it goes through `removeManifest` /
  `remove_manifest`; both return true. Over a ciphertext file it is refused with
  `plaintextDeclaredOnNonPlaintextFile` and the manifest is kept. An empty
  database, and every other case, returns false with nothing written.
- **Mismatch cases.** Swift `EstateOpenPosture.PostureMismatch`, Rust
  `EstatePostureMismatch`, with the same text in both ports:
  `plaintextRequestedOnNonPlaintextFile`, `encryptedRequestedOnPlaintextFile`,
  `plaintextDeclaredOnNonPlaintextFile`, `keyHeldForAbsentLegacyDatabase`,
  `encryptedDeclaredOnTransientEstate` and `encryptedEstateKeyMissing` (a
  plaintext declaration over a ciphertext file with no key held; distinct from
  the open's `Error.encryptedEstateKeyMissing`).
- `EstateCatalog.manifestIsEmpty(_:)` / `EstateCatalog::manifest_is_empty`:
  true only when the manifest path is a zero-byte regular file; a symbolic link
  is not followed.
- **Keys for a transient record.** Swift `provideKeyWithOrigin(for:)` (and
  `provideKey(for:)`) throws `encryptedEstateKeyMissing` for a transient record
  whose manifest declares encrypted, before any custody read. Rust
  `provide_new_estate_key(database, registered: bool, manifest:
  Option<EstateManifestEncryption>, backup: Option<&InstallKeyBackup>)`
  returns `EncryptedEstateKeyMissing` for `registered: false` with an encrypted
  declaration, before any key read.
- `MootProductIdentity.Keychain.estateKeyService` and `.sharedAccessGroup`
  (packages/libs/MootProductIdentity) are the strings every call uses.
- Package: GeniusLocusKit depends on `EstateEncryption` (packages/libs) for
  the header classification and the harness key file.

## Estate storage backend (`GeniusLocusKit.swift`; Rust `aria_mcp::EstateStorageBackend`)

- `public enum EstateStorageBackend: String, Sendable, Equatable { case sqlite
  = "SQLite", postgresql = "PostgreSQL", inMemory = "InMemory" }`, the raw
  values are the labels status surfaces print (moot-mgr's estate table).
- `GeniusLocusKit.storageBackend(for: EstateHandle) -> EstateStorageBackend?`:
  the PersistenceKit backend the open estate runs on; nil for a handle that
  is not open. AriaMcpKit's `/api/admin/estates` reads it.

## Estate format admission check (`EstateFormatStore`; Rust `genius_locus_kit::estate_format`)

The public stamp-only read that admits an estate to the runtime (R-287). It is
existing surface, not a new one, and no wrapper or facade is added for it.

- Swift `public actor EstateFormatStore` (`EstateFormatStore.swift`):
  `public init(storage: any Storage)`, `public func requireCurrent() async throws`,
  `public func readIfPresent() async throws -> EstateFormatVersion?`.
- Rust `pub struct EstateFormatStore` (`estate_format.rs`):
  `pub fn new(storage: Arc<dyn Storage>) -> Self`,
  `pub fn require_current(&self) -> Result<(), EstateFormatError>`,
  `pub fn read_if_present(&self) -> Result<Option<EstateFormatVersion>, EstateFormatError>`.
- `EstateFormatError`: `migrationRequired(current:cause:)` / `MigrationRequired { current, cause }`,
  `unsupported(found:current:)` / `Unsupported { found, current }`,
  `storage(reason:)` / `Storage(String)`.
- `EstateFormatError(catalogRefusal:)` (`GeniusLocusKitMigrations`) /
  `TryFrom<MigrationChainError> for EstateFormatError` maps `belowCompiledFloor`
  to `belowCompiledFloor`, `unsupportedFuture` to `unsupported(found:current:)`
  and `migrationRequired` to `migrationRequired(current:cause:)` at the current
  format with its cause. Every other refusal comes back as `nil` / `Err`.
- `MigrationRequiredCause`, both ports, carried by every `migrationRequired` /
  `MigrationRequired` case (`EstateFormatError` and `GLKMigrationCatalogError` /
  `MigrationChainError`): Swift `public enum MigrationRequiredCause { case unstamped; case
  storageLayout(stored: Int, required: Int); case formatStamp(stored: EstateFormatVersion,
  required: EstateFormatVersion); case kitSchema(kit: String, stored: Int, required: Int) }`;
  Rust `pub enum MigrationRequiredCause { Unstamped, StorageLayout { stored: i32, required: i32 },
  FormatStamp { stored: EstateFormatVersion, required: EstateFormatVersion }, KitSchema { kit:
  String, stored: i32, required: i32 } }` (with `Display`). `formatStamp` / `FormatStamp` is an
  older estate format stamp on a runtime open, with the stored and the current format;
  `kitSchema` / `KitSchema` is a kit's own refusal of an older store (LocusKit's or CorpusKit's
  `migrationRequired(stored:required:)`, or PersistenceKit's frozen-schema refusal), with that
  kit's ledger kit id and its stored and required version (ADR 0204). The cause has no
  default: every construction names it (ADR 0193). `EstateDatabaseState` carries no cause.
  Status: `formatStamp` and `kitSchema` are not built; the GeniusLocusKit firewall order adds them.

A consumer that links `GeniusLocusKitMigrations` / `genius-locus-kit-migrations`
runs the same check as `readIfPresent` / `read_if_present` followed by
`GLKMigrationCatalog.admitStamp(stamp, floor: MigrationCatalog.compiledFloor,
offlineUpgrade: false, chainReachesCurrent: false)` / `admit_stamp(stamp,
compiled_floor(), false, false)`, and reports the thrown verdict as its refusal:
`migrationRequired`, `unsupportedFuture` or `belowCompiledFloor`
(GENIUSLOCUSKIT_SPEC B-17, "Runtime open: the stamp-only check"); an older
stamp is `migrationRequired` with cause `formatStamp` (ADR 0204). With
`offlineUpgrade` false it never answers `.historical` / `Historical`. A
consumer without the catalog calls `requireCurrent` / `require_current`, whose
behaviour follows.

Behaviour of `requireCurrent` / `require_current`, both ports:

- The current stamp (`EstateFormatVersion.current` / `CURRENT`, 1.19) is accepted.
- An older stamp (1.17, 1.10 and so on) is refused with `migrationRequired`,
  cause `formatStamp(stored:required:)` / `FormatStamp { stored, required }`
  (ADR 0204). A newer one (9.9) is refused with `unsupported`, naming the found
  and the current format.
- An initialized substrate with no stamp (the format schema is unregistered and
  the singleton query fails or returns no row) is refused with
  `migrationRequired`, cause `unstamped` / `Unstamped`. Its text says the estate carries no
  format stamp. A store from before the ledger (layout 0 registered and stored) whose read
  finds no stamp row is this case.
- A store whose PersistenceKit layout is older, so that the `openExisting` /
  `open_existing` registration below meets PersistenceKit's typed
  `storageLayoutRequiresMigration` / `StorageLayoutRequiresMigration`, is refused with
  `migrationRequired` too, cause `storageLayout(stored:required:)` /
  `StorageLayout { stored, required }`. Its text reads "estate storage layout requires
  migration: persistence-kit-layout at <n>, current <m>; run mootx01 upgrade with the
  estate stopped", both ports, never the no-stamp text. GLK matches the typed case, never
  PersistenceKit's message.
- Before the singleton query, `readIfPresent` / `read_if_present` register the
  format table's own declaration (kit `GLKEstateFormat`) on the storage with
  `openExisting` / `open_existing`, at the version the ledger records (0 for an
  unregistered format schema): no DDL, no ledger, meta or audit row. The read is
  then declared on every storage instance, a reopened one included (S-205 item
  5, S-221 R3). With the format schema unregistered, a table that is absent or
  does not validate is the unstamped case below, not a storage failure.
- `readIfPresent` / `read_if_present` returning nil / `None` means only that no
  stamp row is there, not that the database is new: an initialized estate whose
  stamp row is missing reads nil too. Whether an unstamped database is new is
  decided before any store opens on it, by the classifier below.
- Schema registration zero alone does not mean no stamp: `readIfPresent` /
  `read_if_present` still query and decode the singleton. A readable current row
  is accepted even when the format schema is unregistered.
- A registered format schema whose table does not validate against its
  declaration, whose singleton row is missing, or a singleton whose major or
  minor is not an integer or lies outside `0...4294967295` (`UInt32` / `u32`),
  regardless of schema registration, is refused with `storage`; a number outside
  the range carries a reason reading "out of range". That is corruption or a
  backend failure, never an unstamped estate. A component of 4294967295 is in
  range: it decodes and is then refused as `unsupported`, not as `storage`.
- The check writes nothing. It does not stamp, normalize, run the migration
  chain, or park an error.

Wiring: Swift `wireSubstores` (`GeniusLocusKit+wireSubstores.swift`) for `.glk` and
`.corpusOnly`, and Rust `wire_substores`, `wire_glk_substores` and
`wire_glk_substores_readonly` on `EstateCoordinator`, run this check on the
backing storage before any substore opens, for every kind except `LocusOnly`.
Runtime consumers must call the check before any Locus or schema initialization on
their open path. The consumer kits' switch to this check is staged, and this
section does not claim that every consumer has switched.

A seam skips its own stamp read when its caller passes prepare's current verdict for the same storage in the same
open (spec § the wiring seams; ADR 0241, ADR 0249):

- `CurrentFormatVerdict`: Swift `public struct CurrentFormatVerdict: Sendable, Equatable` with an internal
  initializer; Rust `genius_locus_kit::estate_format::CurrentFormatVerdict` (`Debug, Clone, Copy, PartialEq, Eq`;
  a private `_sealed` field, a `pub(crate)` constructor). No caller outside GLK can build one.
- The mint: Swift `package func EstateFormatStore.readStampAndVerdict() async throws -> (stamp:
  EstateFormatVersion?, verdict: CurrentFormatVerdict?)`; Rust `pub fn EstateFormatStore::read_stamp_and_verdict(&self)
  -> Result<(Option<EstateFormatVersion>, Option<CurrentFormatVerdict>), EstateFormatError>`. The verdict is `Some`
  only for a current stamp. The Rust mint is public because Rust has no package visibility across GLK's crates; a
  verdict a caller mints from its own read before prepare is a caller error GLK does not detect.
- Swift `wireSubstores(for:kind:backingStorage:embeddingModels:frozen:currentVerdict:now:)` and
  `wireGLKSubstores(for:backingStorage:embeddingModels:frozen:currentVerdict:now:)` take `currentVerdict:
  CurrentFormatVerdict? = nil` before `now`. Rust `wire_substores`, `wire_glk_substores` and
  `wire_glk_substores_readonly` take `current_verdict: Option<CurrentFormatVerdict>` as their last parameter (a
  breaking change: every Rust caller passes it).
- With a current verdict the seam's check is skipped; with nil / `None` the seam reads the stamp as above.

The GLK wiring entry takes the caller's clock and reads none of its own: Swift
`wireGLKSubstores(for: EstateHandle, backingStorage: any Storage,
embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
frozen: Bool = false, now: Date) async throws` takes `now` last with no default
and hands it to `wireSubstores`; Rust
`wire_glk_substores(handle, backing_storage, embedding_models, now_millis)`
takes `now_millis: i64` (epoch milliseconds). The public Swift
`wireSubstores(for: EstateHandle, kind: EstateKind, backingStorage: any Storage,
embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
frozen: Bool = false, now: Date) async throws` takes `now` last with no default
and stamps provider reconciliation (skipped when `frozen`) and the born-empty centroid
token; it recomputes no roots. A non-frozen open whose `merkle_rollup_pending` meta
is 1 owes the root-rebuild duty. Rust `wire_corpus_on_encoded(&self, handle: &EstateHandle)`
takes no instant.

### New and initialized databases: the classifier and the creation entries

A creation stamp is only for S-195's new state (S-195, S-213, K-742; SPEC § B-17,
"New and initialized databases"). The first store open creates the PersistenceKit
ledger, so the fact is read before it, and only the classifier mints the proof. The
proof is bound to the database it was minted for, by an identity read from the
storage's `EstateConfiguration` (or the path, for `sqliteFile` / `sqlite_file`):
SQLite, the database path with its parent directory resolved through symbolic links
(`realpath` / `canonicalize`) joined with the file name; PostgreSQL, the connection
string exactly as configured; InMemory, the configured estate id. The identity type is
internal to GLK in both ports.

Swift (module `GeniusLocusKit`, `EstateDatabaseClassifier.swift`):

```swift
/// Proof that a database read as S-195's new state before any store opened on it,
/// bound to that database's identity. Two tokens are equal only when their databases are.
public struct NewEstateDatabase: Sendable, Equatable, Hashable {
    init(identity: EstateDatabaseIdentity)   // internal: only GLK mints it
    // package, for the creation entry in GeniusLocusKitMigrations; not a caller API.
    // Throws EstateFormatError.storage when storage's identity cannot be computed.
    package func isFor(_ storage: any Storage) throws -> Bool
}

public enum EstateDatabaseState: Sendable, Equatable {
    case new(NewEstateDatabase)        // PostgreSQL / InMemory with no tables at all (so no ledger); or an absent / zero-length SQLite file
    case notAnEstate                   // tables but no PersistenceKit ledger (R-1): refused, nothing written
    case migrationRequired             // ledger present, no glk_estate_format row
    case stamped(EstateFormatVersion)  // any stamp; compare with .current
}

public enum EstateDatabaseClassifier {
    public static func classify(storage: any Storage) async throws -> EstateDatabaseState
    public static func sqliteFile(at url: URL) throws -> NewEstateDatabase?
    public static func classifyExistingSQLite(storage: any Storage) async throws -> EstateDatabaseState
}
```

Rust (`genius_locus_kit::estate_database_classifier`; `NewEstateDatabase` and
`EstateDatabaseState` are re-exported at the crate root):

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NewEstateDatabase { /* private identity: only this crate mints it */ }
impl NewEstateDatabase {
    // #[doc(hidden)]: for create_current_layout in genius_locus_kit_migrations; not a caller API.
    // Err(Storage) when storage's identity cannot be computed.
    #[doc(hidden)]
    pub fn is_for(&self, storage: &dyn Storage) -> Result<bool, EstateFormatError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateDatabaseState { New(NewEstateDatabase), NotAnEstate, MigrationRequired, Stamped(EstateFormatVersion) }
pub fn classify(storage: &dyn Storage) -> Result<EstateDatabaseState, EstateFormatError>;
pub fn sqlite_file(path: &Path) -> Result<Option<NewEstateDatabase>, EstateFormatError>;
pub fn classify_existing_sqlite(storage: &dyn Storage) -> Result<EstateDatabaseState, EstateFormatError>;
```

`EstateDatabaseState` has one display text per case, the same bytes in both
ports (Swift `CustomStringConvertible`, Rust `Display`; ADR 0299). Refusal
reasons that name a state use it:

| Case | Text |
|---|---|
| `new` / `New` | `new` (the token is never printed) |
| `notAnEstate` / `NotAnEstate` | `not an estate (tables but no PersistenceKit ledger)` |
| `migrationRequired` / `MigrationRequired` | `estate format stamp missing; run mootx01 upgrade` |
| `stamped(v)` / `Stamped(v)` | `stamped <v>`, with `<v>` the version's own text, e.g. `stamped 1.17` |

The shared vector `Tests/Conformance/estate_database_state_display_vectors.json`
pins every case in both ports. Status: built in GeniusLocusKit's zone and not yet
on develop.

- `classify` (PostgreSQL, InMemory): on a storage no store has opened. With no
  ledger, a storage that holds no tables at all (PersistenceKit
  `Storage.hasNoTables()` / `has_no_tables`, PERSISTENCEKIT_SPEC B-34) is `new` and
  one that holds tables is `notAnEstate` (R-1), both decided before the stamp read; a
  present ledger is `migrationRequired` without a stamp row, `stamped(v)` with one.
  Read only. A `new` token carries the storage's identity, computed only when the
  token is minted.
- `classify` never answers `new` for a SQLite-backed storage: PersistenceKit's
  ordinary open writes page 1 (S-518). On SQLite it reads only the ledger and the
  stamp: no ledger is `notAnEstate` / `NotAnEstate`, a present ledger reads its stamp
  as above. A SQLite database is new only through `sqliteFile` / `sqlite_file`,
  before any storage is built.
- `sqliteFile` / `sqlite_file` (SQLite, before any storage is built): a token for an
  absent path or a zero-length regular file (R-38); nil / `None` for a non-empty
  regular file (open a storage, then `classifyExistingSQLite` /
  `classify_existing_sqlite`, which never mints a token: no PersistenceKit ledger is
  `notAnEstate`, otherwise the stamp is read as `classify` does). A directory, any
  symbolic link, any other non-regular file, and an uninspectable path throw /
  return `EstateFormatError.storage` / `Storage`, with no token and nothing written.
  After those, a new path whose parent directory cannot be resolved is refused the
  same way ("cannot resolve the parent directory of the database path …"); Rust also
  refuses a path with no parent or no file name. A token carries the path's identity.
- Every PersistenceKit failure, and an identity that cannot be computed, is
  `EstateFormatError.storage` / `Storage`, never new, except PersistenceKit's typed layout
  refusal at the stamp read: that is thrown as `EstateFormatError.migrationRequired` /
  `MigrationRequired` with cause `storageLayout` / `StorageLayout`, never `storage` and
  never new (ADR 0193).

Creation entries and refusals in the migration catalog (Swift
`GeniusLocusKitMigrations/MigrationCatalog.swift`; Rust `rust/schema-migrations/src/lib.rs`):

```swift
public static func createCurrentLayout(kit: GeniusLocusKit, handle: EstateHandle,
                                       newDatabase: NewEstateDatabase, now: Date) async throws -> GLKMigrationPreparation
// GLKMigrationCatalogError cases (among others):
case migrationRequired(cause: MigrationRequiredCause) // prepare on an unstamped or older-layout estate: nothing written
case notNewDatabase(found: EstateFormatVersion) // createCurrentLayout found a stamp: nothing written
case tokenForAnotherDatabase                    // createCurrentLayout: token minted for another database: nothing written
```

```rust
// MigrationChainExt method (among others):
fn create_current_layout(&mut self, handle: &EstateHandle, new_database: NewEstateDatabase, now_millis: i64)
    -> Result<MigrationChainReport, MigrationChainError>;
// MigrationChainError variants (among others):
MigrationRequired { cause: MigrationRequiredCause },
NotNewDatabase { found: EstateFormatVersion },
TokenForAnotherDatabase,                         // create_current_layout: token minted for another database: nothing written
```

- `prepare` (online and `offlineUpgrade: true`), `run_migration_chain` and
  `run_offline_migration_chain` refuse an unstamped estate with `migrationRequired` /
  `MigrationRequired`, cause `unstamped` / `Unstamped`, and write nothing. Displays: "estate is initialized but carries
  no format stamp; run mootx01 upgrade with the estate stopped", "estate format
  <v> is already stamped; only a new database takes the current layout" and "the
  new-database token was minted for another database", both ports. A store whose
  PersistenceKit layout is older is `migrationRequired` / `MigrationRequired` with cause
  `storageLayout(stored:required:)` / `StorageLayout { stored, required }`, and displays
  "estate storage layout requires migration: persistence-kit-layout at <n>, current <m>;
  run mootx01 upgrade with the estate stopped" instead of the no-stamp text, both ports
  (ADR 0193).
- `createCurrentLayout` / `create_current_layout`, before any write, in order: re-read
  the stamp (a stamp is `notNewDatabase` / `NotNewDatabase`, whatever database the
  token names); then check the token against the estate's migration storage (Swift
  `kit.migrationStorage(for:)`, Rust `migration_storage(handle)`): a token minted for
  another database is `tokenForAnotherDatabase` / `TokenForAnotherDatabase`, and an
  identity that cannot be computed throws `EstateFormatError.storage` (Swift) / is
  `MigrationChainError::Storage` (Rust). Each refusal writes nothing. Then they open
  the six current-layout schemas (the GLK
  composite, derivations, fact-derivation bindings, the wing-lexicon payload,
  canonical fact values, the preferred worker) and stamp current last. No capsule,
  no geometry normalization (R-4), no migration record; `migrated == false`.

Provisioning is creation only (R-3), with one contract in both ports (S-523):

```swift
// Swift (module GeniusLocusKit): a separate backing store for Corpus derived state,
// with the token for its database when that database is new.
public struct EstateBackingStorage {
    public let storage: any Storage
    public let newDatabase: NewEstateDatabase?
    public init(storage: any Storage, newDatabase: NewEstateDatabase?)
}
public func provision(newDatabase: NewEstateDatabase, storage: any Storage,
                      corpusStorage: EstateBackingStorage? = nil, owner: OwnerCredentials,
                      params: EstateProvisionParams,
                      embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
                      now: Date)
    async throws -> EstateHandle      // on actor GeniusLocusKit; now: the estate's creation instant
```

```rust
// Rust (genius_locus_kit):
pub struct EstateBackingStorage {
    pub storage: Arc<dyn Storage>,
    pub new_database: Option<NewEstateDatabase>,
}
// EstateCoordinator:
pub fn provision(&mut self, new_database: NewEstateDatabase, store: Arc<dyn DrawerStore>,
                 storage: Arc<dyn Storage>, corpus_storage: Option<EstateBackingStorage>,
                 owner: OwnerCredentials, params: EstateProvisionParams,
                 embedding_models: Vec<EmbeddingModelConfig>)
    -> Result<EstateHandle, GeniusLocusKitError>;
```

- Minting: the caller mints each token before the storage is built. A SQLite source
  or backing: `sqliteFile(at:)` / `sqlite_file` on its path (nil / `None` means the
  path holds a database: open it, do not provision it). PostgreSQL or InMemory:
  `classify` on a storage no store has opened. `classify` never answers `new` for
  SQLite.
- Source check, after parameter validation and before any write, in order: the
  source stamp is read (a failed read is "source database could not be classified:
  …", a stamp "source database is not new: stamped …"); Rust only, a store whose
  `storage()` is `None` is refused ("source database cannot be matched to the
  new-database token: the store exposes no storage"); a storage identity that cannot
  be computed is refused ("source database cannot be matched to the new-database
  token: …"); a token not minted for the source's database is refused ("the
  new-database token was minted for another database").
- Backing check, next, for a distinct backing (Swift: `corpusStorage` given, not the
  same instance as `storage`; Rust: the backing,
  `corpus_storage`'s storage or `storage` when it is `None`, not `Arc::ptr_eq` with
  `store.storage()`). With a token: the same checks, worded "backing database could
  not be classified: …", "backing database is not new: stamped …", "backing database
  cannot be matched to the new-database token: …" and "the backing new-database
  token was minted for another database"; the backing is then laid out and stamped
  as new. Without a token: `classify` decides; `new` (possible only on PostgreSQL and
  InMemory) is laid out as new, stamped current is attached with `openExisting`,
  anything else is refused ("backing database is neither new nor current: <state>",
  the state's display text above, e.g. `stamped 1.17`), and a
  failed read is "backing database could not be classified: …". A
  fresh SQLite backing therefore needs a `sqliteFile` / `sqlite_file` token. A
  backing that is the source is not checked again, and its token is not read.
- A refusal is `underlyingEstateFailure` / `UnderlyingEstateFailure` and writes
  nothing. Re-provisioning a store that holds an estate is refused this way;
  `duplicateEstate` / `DuplicateEstate` remains for a genuine UUID clash with an
  estate already open in the registry or whose `close` is still running.
- A token minted while its database was empty is still accepted if another process
  initializes that database before `provision` runs; the stamp read refuses it only
  once a stamp exists (SPEC § PROVISION, Invariants).

### Opening contract on an existing estate (S-197, S-205 item 5, S-225)

Every GLK read or write on an estate that already exists goes through a
declaration registered on that storage instance first, by `openExisting` /
`open_existing` (no DDL, no write) where the table already exists. Both ports:

- `open(storage:owner:...)` / `open_with_policy` (every open path), for every
  kind and for a frozen open, attaches each GLK source-store declaration whose
  ledger records exactly its version: preferred worker, derivations, fact
  bindings, wing-lexicon payload, canonical values and estate preferences, and
  first, by the same rule, the format table's own declaration (kit
  `GLKEstateFormat`), so the fact-derivation acceptance source, which reads
  `glk_estate_format` and `derivation_acceptance` through the same storage for
  LocusKit's fact readers, finds them declared. A declaration whose ledger reads 0 or
  another version is skipped. A recorded table that fails validation fails the
  open (`underlyingEstateFailure` / `EstateOpenFailed`).
- `EstatePreferenceTable.exists()` / `exists` attaches the preference
  declaration when the ledger records the table, before every reader and
  `remove`.
- `provision` over a distinct backing store stamped current attaches each
  declaration it requires there with `openExisting` in place of row-count probes,
  so a ledger other than the declaration's version is refused before wiring. Its
  source is always new (provisioning is creation only, below).
- `GLKMigrationCatalog.prepare` (current estate, and the end of the chain) and
  Rust `run_offline_migration_chain` attach the same declarations before they
  return, for the post-prepare passes that follow.
- The 1.13 -> 1.14 capsule registers the binding and derivation result tables at
  the versions their ledgers record (frozen derivations v1, or current), or the
  frozen 1.13 composite less the LocusKit tables when only the composite created
  them, at the composite version its ledger records (the built-in version when
  it records none). Any recorded composite version is admitted; the 1.13 layout
  check (`openExisting`) is the guard, not the number.
- The wire of a frozen-opened handle (Swift `wireSubstores(frozen: true)`, Rust
  `wire_glk_substores_readonly`) registers the composite for the stored ledger
  version with `openExisting`, the same selection in both ports. Only the
  estate open marks a handle frozen (its `frozen: true`); the wire never
  changes that state. A caller passes the wire the frozen flag it passed the
  open: wiring frozen over a handle opened non-frozen is a caller error, not
  checked, and its lazy stores stay writable.

Declarations (13.1.0): Swift `package` members of `GeniusLocusKitSchema`
(`derivationsV1Declaration`, `sourceStoreDeclarations`,
`attachRecordedSourceStoreDeclarations(on:)`); Rust public functions in
`genius_locus_kit::hydration`, used by the migrations crate:

```rust
pub fn derivations_v1_schema() -> SchemaDeclaration;          // GeniusLocusKitDerivations v1, no ladder
pub fn source_store_schemas() -> Vec<SchemaDeclaration>;      // the six source-store declarations
pub fn attach_recorded_source_store_schemas(storage: &dyn Storage) -> StorageResult<()>;
```

Swift `wireSubstores` propagates `EstateFormatError` at this seam (Swift
provisioning wraps errors separately). The Rust wrappers return the existing
`GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("{error:?}") }`
for a failed check; `require_current` itself retains its typed `EstateFormatError`.
The debug-formatted reason is not a stable parsing API. Both wiring checks
validate only the backing-storage argument, not a separately supplied source;
consumer kits must check the source before their own constructors. Successful
current wiring may still write runtime state; the whole startup is not claimed
read-only.

## Estate manifest refresh (`GeniusLocusKitSchemaMigrations/EstateManifestRefresh.swift`; Rust `rust/schema-migrations/src/estate_manifest_refresh.rs`)

**Rust twin** (`genius_locus_kit_migrations::{refresh_current_manifest,
ManifestRefreshOutcome, ManifestRefreshError, declared_encryption(record),
declares_plaintext(record), composite_schema_version(),
iso8601_utc(epoch_millis)}`): the same writes through the catalog; the wall
clock is passed in as epoch milliseconds.

- `public enum EstateManifestRefresh`:
  `@discardableResult static func refreshCurrent(estate: EstateRecord, encryption: EstateManifest.Encryption, declaration: EstateManifest.Encryption?, admission: SchemaUpgradeAdmission?, now: Date) throws -> ManifestRefreshOutcome`,
  `static func declaredEncryption(_: EstateRecord) throws -> EstateManifest.Encryption?`,
  `static func declaresPlaintext(_: EstateRecord) throws -> Bool`.
- Rust: `refresh_current_manifest(estate: &EstateRecord, admission: Option<&SchemaUpgradeAdmission>, encryption: EstateManifestEncryption, declaration: Option<EstateManifestEncryption>, now_millis: i64) -> Result<ManifestRefreshOutcome, ManifestRefreshError>`,
  `declared_encryption(&EstateRecord) -> Result<Option<EstateManifestEncryption>, EstateCatalogError>`,
  `declares_plaintext(&EstateRecord) -> Result<bool, EstateCatalogError>`.
- `refreshCurrent` / `refresh_current_manifest` is the public `estate.json`
  writer. It records the current schema and format through the catalog. A
  present admission (an upgrade) is checked first; `nil` / `None` is an
  install. `created` is preserved, and an absent or zero-length `estate.json`
  is a create. It returns `ManifestRefreshOutcome`: `written` / `Written`;
  `alreadyMatched` / `AlreadyMatched` (the manifest already matched, nothing
  written); or `pending` / `Pending` (encryption is pending and there is no
  declaration to keep, nothing written). `ManifestRefreshError` is
  `NotAdmitted`, `Catalog` or `PostureMismatch`.
- What it records. A transient record writes off for an absent, off or
  plaintext declaration, and refuses an encrypted one
  (`encryptedDeclaredOnTransientEstate` / `EncryptedDeclaredOnTransientEstate`)
  before anything is read or written. Otherwise an off request or an off
  declaration records off, and a non-SQLite record takes the requested
  posture. Under a plaintext declaration over a ciphertext file the requested
  posture decides: an encrypted request is recorded when the estate's key is
  held and refused with `encryptedEstateKeyMissing` /
  `EncryptedEstateKeyMissing` when it is not, and a plaintext request is
  refused (`plaintextRequestedOnNonPlaintextFile` /
  `PlaintextRequestedOnNonPlaintextFile`). Elsewhere a declaration the file
  contradicts is refused; a plaintext file whose key is held keeps its
  declaration; any other estate records the requested posture. A refusal
  writes nothing.
- A manifest that is present but refused by the catalog is never overwritten:
  the call throws the catalog's `EstateCatalogError` (Rust returns it) and the
  file is untouched; `declaredEncryption` and `declaresPlaintext` return the
  same refusal. The upgrade and provisioning openers call the writer after
  `GLKMigrationCatalog.prepare`; a runtime open must not call it (R-287).

## App-container layout capsule (`GLKMigrationAppContainerToCatalog`, Swift only)

Trait `MigrationAppContainerToCatalog` (define
`GLK_MIGRATION_APP_CONTAINER_TO_CATALOG`), enabled by `MigrationFloor1_0`
through `MigrationFloor1_6`; re-exported by `GeniusLocusKitMigrations`.

- `public enum AppContainerLayoutMigration`: `legacyFolder` (`mootx01`),
  `legacyDatabase` (`mootx01.sqlite`); `Outcome { nothingToMove, moved(files:
  [String]), refused(legacy: URL, catalog: URL) }`;
  `legacyDatabaseURL(applicationSupportDirectory:) -> URL`;
  `pending(applicationSupportDirectory:record:fileManager:) -> Bool`;
  `run(applicationSupportDirectory:into:fileManager:relocateKey:) throws -> Outcome`
  (`relocateKey: (URL, URL) throws -> Bool`, `EstateOpenPosture.relocateKey`
  by default; the key step runs before the record's directory is created, so a
  `keyConflict` throws with nothing created, and there is no outcome case for
  it). Move order: `mootx01.sqlite-wal` → `estate.sqlite-wal`,
  `mootx01.sqlite-shm` → `estate.sqlite-shm`, `mootx01.sqlite` →
  `estate.sqlite`; the emptied legacy folder is removed.

## Windows base-directory adoption capsule (`windows_base_directory_adoption`, Rust only)

No feature gate: compiled by every build of `genius-locus-kit-migrations`, as
geometry normalization is. The old base can hold an estate of any format, so a
migration floor is the wrong gate; it also runs before the catalog opens
rather than inside `run_migration_chain`.

Why it has no Swift twin: the Swift base directory is
`<Application Support>/com.mootx01.ce` before the estate catalog and after it.
The Rust base directory on Windows moved, from `%LOCALAPPDATA%\MOOTx01` (the
retired `core::paths::data_dir()`) to `%LOCALAPPDATA%\com.mootx01.ce`
(`APPLICATION_SUPPORT_FOLDER`). Linux is unaffected, both sides resolving
`${XDG_DATA_HOME:-~/.local/share}/mootx01` (`UNIX_DATA_FOLDER`).

- `pub const LEGACY_WINDOWS_BASE_FOLDER: &str`: `"MOOTx01"`.
- `pub enum WindowsBaseAdoptionOutcome { NothingToMove, Moved { entries:
  Vec<String> }, Refused { legacy: PathBuf, current: PathBuf } }`.
- `legacy_windows_base_directory_from(home: PathBuf, platform_variable: impl
  Fn(&str) -> Option<String>) -> PathBuf`: the path rule
  (`%LOCALAPPDATA%\MOOTx01`, `<home>\AppData\Local\MOOTx01` when
  `LOCALAPPDATA` is unset), computed on any host so it can be pinned.
- `legacy_windows_base_directory() -> Option<PathBuf>`: `Some` on Windows,
  `None` on every other host.
- `windows_base_adoption_pending(legacy_base: &Path) -> bool`: the old base
  holds at least one child.
- `run_windows_base_adoption(legacy_base: &Path, configuration_directory:
  &Path) -> Result<WindowsBaseAdoptionOutcome, std::io::Error>`, moves EVERY child of the old
  base into the new one, not a named subset: the estate root `databases`, the
  LatticeLib pool and merged table `lattice`, the moot-mgr store and the
  daemon port file all belong at the base. Refuses, touching nothing, when any
  child's destination already exists. Removes the emptied old base. Idempotent,
  and resumable between renames because each child is one atomic rename.

`mootx01` calls it through `core::estate_adoption::adopt_before_catalog_open()`,
which every command runs before its first catalog open: `install`, `upgrade`,
`db` (through its one `open_catalog`), `query`, `drain`, `dream` and
`codex-memory doctor`. Every command, not just the two that install software,
because on Windows the first run after an upgrade is a Scheduled Task firing
`serve` at logon, not a command the operator typed.

## Geometry normalization (`run_geometry_normalization`, Rust only)

Re-exported by `genius-locus-kit-migrations`, without a feature gate:

```rust
pub fn run_geometry_normalization(
    path: &Path,
) -> Result<GeometryNormalizationReport, GeometryNormalizationError>
```

A plaintext estate with a nonzero file-header reserve byte (byte 20) is copied
through a sibling `{stem}.geo_normalize_tmp.sqlite3` and renamed over the
estate. Reserve-zero and key-backed estates (marked by a `db.key` sibling)
return a no-op report. `GeometryNormalizationReport` carries `normalized: bool`
(whether the swap ran), `reserve_bytes_before: i32` (zero for a no-op), and
`duration_seconds: f64` (wall-clock seconds, zero for a no-op).

`GeometryNormalizationError` variants and their `Display` text are:

- `Io(std::io::Error)`: `geometry normalization I/O error: {e}`.
- `Sqlite(rusqlite::Error)`: `geometry normalization SQLite error: {e}`.
- `SchemaReplay { kind, name, error }`: `geometry normalization SQLite error replaying {kind} "{name}": {error}`.
  `kind` and `name` are the stored `sqlite_schema` type and name; this is raised
  when executing a stored table, index, view or trigger statement, adding a
  missing table column, or copying its rows fails. A schema or column metadata
  query that fails to prepare or start returns `Sqlite`; an undecodable
  metadata row is skipped, and a failed `sqlite_sequence` probe is treated as
  no `sqlite_sequence`.
- `SqliteInitialize(persistence_kit::StorageError)`: the `StorageError`'s
  `Display` unchanged, when SQLite initialization refuses the source or
  destination open.
- `SiblingReserveNonZero(i32)`: `geometry normalization: sibling reserve={v} after export (expected 0)`.

On destination-open or later failure, sibling removal is best effort and the
estate is not replaced; the source WAL checkpoint runs before the destination
open. Under R-287 normalization runs from `mootx01 upgrade` only; the AriaMcpKit
on-open call is one of the sites R-287 removes. Normalization replays stored DDL
without rewriting it, and DQS stays off on the connections (S-82). Swift normalizes through
PersistenceKit's `StorageMaintenance.normalizeGeometry()` from
`GeometryNormalizationCapsule.run(storage:)`; these Rust error variants have no
Swift twin.

Pinned by `rust/schema-migrations/tests/geometry_normalization.rs` tests
`stored_index_naming_a_missing_column_names_the_index` and
`source_open_initialize_refusal_is_passed_through`, and the
`destination_open_initialize_refusal_removes_the_sibling` unit test in
`rust/schema-migrations/src/geometry_normalization/run_geometry_normalization_tests.rs` (S-84).

## Fact-extraction duty public surface

Swift (`Brain/FactExtractionBatchResult.swift`, `Brain/GeniusLocusKit+activateFactExtractor.swift`, `Brain/GeniusLocusKit+unregisterFactExtractor.swift`, `Brain/GeniusLocusKit+runFactExtractionBatch.swift`):

```swift
public struct FactExtractionBatchResult: Sendable, Equatable {
    public let completedSources: Int
    public let factsFiled: Int
    public let candidatesRejected: Int
    public let skippedSources: Int
    public let failedSources: Int
    /// Sources refused because their access policy or provenance changed
    /// while the model ran (`FactPublicationRefusal.reason`).
    public var refusedSources: Int = 0

    public init(
        completedSources: Int, factsFiled: Int, candidatesRejected: Int,
        skippedSources: Int, failedSources: Int
    )
}

public extension GeniusLocusKit {
    @discardableResult
    func activateFactExtractor(
        _ extractor: any FactExtractor,
        recipeID: String,
        for handle: EstateHandle
    ) async throws -> Int

    func unregisterFactExtractor(for handle: EstateHandle)

    func registeredFactExtractor(for handle: EstateHandle) -> (any FactExtractor)?

    func runFactExtractionBatch(
        _ handle: EstateHandle,
        limit: Int = 16,
        now: Date
    ) async throws -> FactExtractionBatchResult
}

/// A fact publication refused because the source changed between inference
/// and publication (`Derivations/FactPublicationRefusal.swift`).
public enum FactPublicationRefusal: Error, Sendable, Equatable {
    case sourceChangedDuringExtraction
    public static let reason = "source_changed_during_extraction"
}
```

A source whose access adjectives or provenance change while the model runs is
refused on its own: `runFactExtractionBatch` / `run_fact_extraction_batch`
counts it in `refusedSources` / `refused_sources`, records the reason
`source_changed_during_extraction` in that source's checkpoint, keeps its
extraction debt and re-runs inference on the next run (a repeated refusal backs
off). The batch carries on with its other sources. `FactDerivationAdapter.publish` (Swift) /
`publish_with_profile` (Rust) surface the refusal as
`FactPublicationRefusal.sourceChangedDuringExtraction` /
`Err(FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION)`.

**The fact-extraction gate** (spec § FACT_EXTRACTION_DUTY, *The gate (off by default)*). Swift
`factExtractionPermitted(for:)` (internal) / Rust
`EstateCoordinator::fact_extraction_permitted` (crate-internal) opens only when the
estate's `feature_preference.fact-extraction` row is enabled. That row has one writer,
`setFactExtractionEnabled` / `set_fact_extraction_enabled`, called by the
`mootx01 preference set fact-extraction` opt-in and the test seam; the generic preference
writers refuse a change of its `enabled` (ADR 0230, ADR 0233). An absent row and a stored
`fact_extraction` `"on"` keep the gate shut (ADR 0224). There is no build permit. Status: the
setter is called by the test seam; the `mootx01 preference set fact-extraction` opt-in is not
built, so the shipped build never extracts. While the gate refuses,
`runFactExtractionBatch` / `run_fact_extraction_batch` returns a zero result
without invoking the extractor; `factExtractionWorkStatus` /
`fact_extraction_work_status` reports the debt `disabled`, `runnable` 0,
`workerReason` `"featureDisabled"`; the fact-extraction duty debt (provider
upgrades included) is 0; `localExecutionEligibility` /
`local_execution_eligibility` for `fact-extraction` is `disabled`; the
`fact_extraction` drain lane reads idle with detail `fact_extraction off`.
`activateFactExtractor` / `activate_fact_extractor` still registers the
extractor. Lattice scoring (`lattice-score`) is not gated.
`factExtractionWorkStatus` / `fact_extraction_work_status` on a handle not in the
registry throws `estateNotOpen` as itself. This public read returns the full
status regardless of the foreground gate. Only the internal census walk stops
for foreground work.

The permit is set only by the test seam (the test-seam table, *Fact-extraction
permit test seam*), which the shipped build never calls.

Rust twin (`rust/src/brain/fact_extraction_duty.rs`):

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FactExtractionBatchResult {
    pub completed_sources: usize,
    pub facts_filed: usize,
    pub candidates_rejected: usize,
    pub skipped_sources: usize,
    pub failed_sources: usize,
    /// Sources refused because their access policy or provenance changed
    /// while the model ran.
    pub refused_sources: usize,
}

impl FactDerivationAdapter {
    /// The per-source refusal reason (`rust/src/derivations/fact_adapter/publication_guard.rs`).
    pub const SOURCE_CHANGED_DURING_EXTRACTION: &'static str = "source_changed_during_extraction";
}

impl EstateCoordinator {
    pub fn activate_fact_extractor(
        &mut self,
        extractor: Arc<dyn FactExtractor>,
        recipe_id: &str,
        handle: &EstateHandle,
    ) -> Result<usize, GeniusLocusKitError>

    pub fn unregister_fact_extractor(&mut self, handle: &EstateHandle)

    pub fn registered_fact_extractor(
        &self,
        handle: &EstateHandle,
    ) -> Option<Arc<dyn FactExtractor>>

    pub fn run_fact_extraction_batch(
        &self,
        handle: &EstateHandle,
        limit: usize,
        now: i64,
    ) -> Result<FactExtractionBatchResult, GeniusLocusKitError>
}
```

The Swift batch is asynchronous, accepts `Date`, and defaults `limit` to 16.
The Rust twin is synchronous, accepts an `i64` time value, and requires the
caller to pass `limit`.

## Counted endpoint hydration

Swift: `GeniusLocusKit.hydrateWithSensitivityCount(_:ids:frame:hydrationLevel:)`
returns `GLKHydrationResult`. Rust:
`EstateCoordinator::hydrate_with_sensitivity_count(handle, ids, frame)` returns
`Result<GLKHydrationResult, VerbDispatchError>` (carrier in `coordinator`).
The carrier exposes `drawers` and `withheldBySensitivity: Int` /
`withheld_by_sensitivity: usize`, with no loaded or rejected IDs. It preserves
LocusKit's exact candidate-ID and frame semantics, including zero count for an
explicit sensitivity predicate. Only admitted hydration rows leave LocusKit.

## Handle-scoped estate reads

Consumers and tests outside GLK address an estate only by `EstateHandle` and
use these verbs. `estate(for:)` is a package-level GLK lifecycle and composition
implementation detail, not a consumer API. Each read resolves the handle,
delegates to the named lower operation, and returns its result. Argument labels
match the lower operation, with the handle as the leading `in:` argument, so a
drawer lookup uses `kit.getDrawers(in: handle, ids:hydrationLevel:)`. These
reads reject a stale handle with `GeniusLocusKitError.estateNotOpen` and do not
remap lower-operation errors. Four of them, `allDrawers(in:limit:)`,
`recallLearnedReferences(_:)`, `qidPendingDrawers(in:limit:)` and
`currentAuditLog(in:)`, also throw `GeniusLocusKitError.estateQuiesced` for a
quiesced or draining handle, without bumping the recall generation, by the
mount check Rust's `estate_for_verb` makes. The background and
connection reads `allDrawers` / `all_drawers`,
`allTunnels` / `all_tunnels`, `recallKGFacts` and `recallKGFactsBackground` /
`recall_kg_facts` and `recall_kg_facts_background`, the three `activeTunnels`
overloads / `active_tunnels`, `recallKGFactTimeline` /
`recall_kg_fact_timeline` and `kgFacts` refuse a quiesced or draining estate in
both ports: `GeniusLocusKitError.estateQuiesced` in Swift, `VerbDispatchError`
carrying `EstateQuiesced` in Rust. The refusal comes once the handle resolves (a
closed handle is `estateNotOpen`), before any read and before any early return
for an empty input, and does not bump the recall generation. Their Rust twins
`kg_facts` and `active_tunnels_from` (below) check the registry first
(`EstateNotOpen`), then refuse through `estate_for_verb`, for any input. The
same refusal, at the same point, holds for the composed-recall and lineage
reads `tunnelsAmong` / `tunnels_among`, `chainWalk` / `chain_walk`,
`applyRevisions` / `apply_revisions`, `boundRows` / `bound_rows`,
`spanScores` / `span_scores`, `occupiedLineageIDs` / `occupied_lineage_ids`
and `drawers(in:carryingLineages:)` / `drawers_carrying_lineages`: Swift checks
after the handle resolves and before any early return on empty input, and Rust
through `estate_for_verb`. The other reads impose no mounted-state gate.
Status: Rust refuses today, except that `occupied_lineage_ids` and
`drawers_carrying_lineages` check the mount state before the registry (a closed
handle still marked quiesced cannot occur today, because close clears both).
The Swift gate on these reads, `activeTunnels`, `recallKGFactTimeline`,
`kgFacts`, `tunnelsAmong`, `chainWalk`, `applyRevisions`, `occupiedLineageIDs`
and `drawers(in:carryingLineages:)` among them, and the Rust `kg_facts` and
`active_tunnels_from`, are in GeniusLocusKit's change, not yet on develop, and so
is the Swift refusal on `boundRows` and `spanScores`. (Swift;
`Verbs/GeniusLocusKit+<read>.swift`, `Brain/GeniusLocusKit+<read>.swift`,
`Brain/MaintenanceReads.swift`.)

```swift
public extension GeniusLocusKit {
    func listRooms(in handle: EstateHandle, wing: String? = nil) async throws -> [RoomSummary]
    func auditTrail(in handle: EstateHandle, rowID: RowID) async throws -> [AuditEvent]
    func allDrawers(in handle: EstateHandle) async throws -> [Drawer]
    func allDrawers(in handle: EstateHandle, limit: Int?) async throws -> [Drawer]
    func allDrawers(in handle: EstateHandle, hydrationLevel: HydrationLevel, limit: Int?) async throws -> [Drawer]
    func allTunnels(in handle: EstateHandle) async throws -> [Tunnel]
    func getDrawers(in handle: EstateHandle, ids: [String], hydrationLevel: HydrationLevel) async throws -> [Drawer]
    func getDrawers(in handle: EstateHandle, ids: [String], matchingFrame frame: RecallFrame,
                    hydrationLevel: HydrationLevel) async throws -> FrameFilteredDrawers
    func getTunnel(in handle: EstateHandle, id: String) async throws -> Tunnel?
    func activeTunnels(in handle: EstateHandle, from drawerId: String) async throws -> [Tunnel]
    func activeTunnels(in handle: EstateHandle, to drawerId: String) async throws -> [Tunnel]
    func activeTunnels(in handle: EstateHandle, kinds: Set<TunnelKind>, touching drawerIds: [String],
                       direction: TunnelReadDirection) async throws -> [Tunnel]
    func kgFacts(in handle: EstateHandle, subjectEq: String? = nil, sourceDrawerIDEq: String? = nil) async throws -> [KGFact]
    func meta(in handle: EstateHandle, key: String) async throws -> String?
    func resolveActiveDatasetHandle(in handle: EstateHandle, datasetId: UUID) async throws -> Drawer
    func countSubjectDebt(in handle: EstateHandle) async throws -> Int
    // Each id is matched in every stored spelling and answered under the spelling
    // supplied (LOCUSKIT_SPEC § ID binding).
    func resolveNodeNames(_ handle: EstateHandle, parentNodeIds: [String]) async throws -> [String: (wing: String, room: String)]
    // Which asked lineages any drawer row of any kind carries; an indexed lookup
    // of the asked lineages only (LocusKit Estate.occupiedLineageIDs(among:)).
    func occupiedLineageIDs(_ handle: EstateHandle, among lineageIDs: [UUID]) async throws -> LineageOccupancy
    // Every drawer row, fully hydrated and of any state, carrying one of the asked
    // lineages (LocusKit Estate.drawers(carryingLineages:)).
    func drawers(in handle: EstateHandle, carryingLineages lineageIDs: [UUID]) async throws -> [Drawer]
}
```

Rust carries the incoming-edge read, the node-name read and the row audit
trail read on `EstateCoordinator`:

```rust
impl EstateCoordinator {
    pub fn active_tunnels_to(&self, handle: &EstateHandle, drawer_id: &str)
        -> Result<Vec<locus_kit::tunnel::Tunnel>, VerbDispatchError>;
    // Twin of activeTunnels(in:from:): confirmed-active, non-retired,
    // non-tombstoned tunnels whose source is drawer_id, filed_at then id order.
    pub fn active_tunnels_from(&self, handle: &EstateHandle, drawer_id: &str)
        -> Result<Vec<locus_kit::tunnel::Tunnel>, VerbDispatchError>;
    // Twin of kgFacts(in:subjectEq:sourceDrawerIDEq:): currently believed facts,
    // oldest filed_at first; the source narrows to facts anchored to that drawer,
    // the subject keeps exact matches, both None read every active fact; no
    // sensitivity ceiling (callers gate).
    pub fn kg_facts(&self, handle: &EstateHandle, subject_eq: Option<&str>,
                    source_drawer_id_eq: Option<&str>)
        -> Result<Vec<KGFact>, VerbDispatchError>;
    pub fn try_resolve_drawer_node_names(&self, handle: &EstateHandle, node_ids: &[String])
        -> Result<HashMap<String, (String, String)>, VerbDispatchError>;
    // rust/src/coordinator/occupied_lineage_ids.rs; twin of occupiedLineageIDs(_:among:)
    pub fn occupied_lineage_ids(&self, handle: &EstateHandle, lineage_ids: &[uuid::Uuid])
        -> Result<locus_kit::drawer_store::LineageOccupancy, VerbDispatchError>;
    // rust/src/coordinator/drawers_carrying_lineages.rs; twin of drawers(in:carryingLineages:)
    pub fn drawers_carrying_lineages(&self, handle: &EstateHandle, lineage_ids: &[uuid::Uuid])
        -> Result<Vec<locus_kit::drawer::Drawer>, VerbDispatchError>;
    // rust/src/coordinator/audit_trail.rs
    pub fn audit_trail(&self, handle: &EstateHandle, row_id: &str)
        -> Result<Vec<substrate_lib::verbs::AuditEvent>, VerbDispatchError>;
}
```

`audit_trail` is the Rust twin of `auditTrail(in:rowID:)`: the row's sealed
audit events in HLC-ascending order, empty when there are none, read through
LocusKit `Estate::audit_trail` with no caller sensitivity filtering. A stale
handle (closed, or never opened in this coordinator) returns
`VerbDispatchError::EstateNotOpen`; a quiesced or draining estate still reads,
as Swift. A lower failure returns `VerbDispatchError::Verb`, remapped as
`audit_events` remaps it.

`try_resolve_drawer_node_names` is the Rust twin of `resolveNodeNames`. A stale
handle (closed, or never opened in this coordinator) returns
`VerbDispatchError::EstateNotOpen`, with no quiesce gate, as Swift
`resolveNodeNames` throws `estateNotOpen`. A node-store error from the parent
node read, a chest's room read or the room's wing read returns
`VerbDispatchError::Verb` (`UnderlyingEstateFailure`), as Swift's errors
propagate. An id not in the node tree is absent from the map. A room whose wing
row is absent maps with wing "". An open estate with no node store returns an
empty map.

`active_tunnels_to` returns the tunnels `activeTunnels(in:to:)` returns: target
drawer equal to `drawer_id`, not tombstoned, lifecycle active and not retired,
ordered by `filed_at` ascending (ties keep store order). A stale handle is the
same `VerbDispatchError` every handle-scoped read returns; store errors are
remapped as the other reads remap them. The Rust store has no target-keyed
query, so the verb filters `Estate::all_active_tunnels` in memory.

`EstateCoordinator::meta(&self, handle: &EstateHandle, key: &str) -> Result<Option<String>, GeniusLocusKitError>`
(`rust/src/coordinator/meta.rs`) is the Rust twin of `meta(in:key:)`, a
stale-only read: a stale handle returns `GeniusLocusKitError::EstateNotOpen`,
a quiesced or draining estate still reads, and a lower failure returns
`UnderlyingEstateFailure` (Swift `meta(in:key:)` throws the LocusKit error
unremapped).

`listRooms`, `auditTrail`, `kgFacts`, `meta`, and the plain drawer/tunnel reads
do not add caller sensitivity filtering. The frame form of `getDrawers` is the
read that applies its frame's sensitivity admission; the plain form loads
exactly the ids it receives. `kgFacts(in:subjectEq:sourceDrawerIDEq:)` applies
no sensitivity ceiling; a caller that emits facts gates them itself.

`activeTunnels(in:kinds:touching:direction:)` (4.64.0) is the batched
by-kind, by-direction tunnel read: `Estate.activeTunnels(kinds:touching:direction:)`
behind the handle (LOCUSKIT_SPEC § 5 B-12a: store-side tombstone, lifecycle
and retirement filters, each tunnel once, `filedAt` then id order). The Rust
twin is the coordinator method `active_tunnels_touching(&self, handle:
&EstateHandle, kinds: &[TunnelKind], drawer_ids: &[String], direction:
TunnelReadDirection) -> Result<Vec<Tunnel>, VerbDispatchError>`. CognitionKit
`ScopedRecall` reads its anchors' tunnels through it in both ports.

### Composed-recall atomics (4.65.0)

The atomics a composed recall is built from (SPEC § Composed recall atomics):
handle-scoped verbs that read the estate, and pure operators over what they
read. Swift: `Verbs/GeniusLocusKit+chainWalk.swift` and the other composed-recall verb files in `Verbs/` (verbs, an extension on the
actor, the handle as the leading unlabelled argument as in
`Verbs/GeniusLocusKit+hydrateWithSensitivityCount.swift` and `Verbs/GeniusLocusKit+factsNearest.swift`) and
`ComposedRecall/ComposedRecallOperators.swift` and the type files beside it (types and the
`ComposedRecallOperators` namespace). Rust: `composed_recall_verbs.rs` (an
`impl EstateCoordinator` block) and `composed_recall_operators.rs` (types and
free functions). Every verb refuses a stale handle (Swift
`GeniusLocusKitError.estateNotOpen`, Rust `VerbDispatchError::EstateNotOpen` /
`GeniusLocusKitError::EstateNotOpen`).

```swift
public extension GeniusLocusKit {
    func chainWalk(_ handle: EstateHandle, anchors: [String], kinds: Set<TunnelKind>,
                   direction: TunnelReadDirection, depth: Int,
                   ceiling: Int = ComposedRecallOperators.chainWalkCeiling) async throws -> [String]
    func boundRows(_ handle: EstateHandle, ids: [String], filter: Filter) async throws -> [ComposedRow]
    func tunnelsAmong(_ handle: EstateHandle, ids: [String], kinds: Set<TunnelKind>) async throws -> [Tunnel]
    func scoreUnitsBM25(_ handle: EstateHandle, units: [ComposedUnit], query: String,
                        aggregate: ScoreAggregate) async throws -> [ComposedUnit]?   // nil: no corpus
    func spanScores(_ handle: EstateHandle, ids: [String], query: String) async throws -> [String: Double]?  // nil: no span encoder
    func scoreUnitsSpan(_ handle: EstateHandle, units: [ComposedUnit], query: String,
                        aggregate: ScoreAggregate) async throws -> [ComposedUnit]?   // nil: no span encoder
    func scoreUnitsFact(_ handle: EstateHandle, units: [ComposedUnit], query: String,
                        aggregate: ScoreAggregate, now: Date = Date()) async throws -> [ComposedUnit]
    // `now`: the caller's instant (SPEC I-8), passed to `memoriesForFacts`. The `Date()` default is staged until outside callers pass an instant.
    func applyRevisions(_ handle: EstateHandle, units: [ComposedUnit]) async throws -> [ComposedUnit]
    func hydrateUnits(_ handle: EstateHandle, units: [ComposedUnit], frame: RecallFrame,
                      budgetChars: Int) async throws -> ComposedHydration
}

public enum ComposedRecallOperators {
    static let chainWalkCeiling: Int      // 65_536 = recallPoolCeiling
    static let factSeedDepth: Int         // 10
    static let factMatchesPerFact: Int    // 10
    static func order(_ rows: [ComposedRow], key: SequenceKey, tunnels: [Tunnel], newestFirst: Bool) -> [ComposedRow]
    static func split(_ rows: [ComposedRow], rule: SplitRule, tunnels: [Tunnel]) -> [ComposedUnit]
    static func orderUnits(_ units: [ComposedUnit], by: UnitOrder, newestFirst: Bool) -> [ComposedUnit]
    static func scoreUnits(_ units: [ComposedUnit], signal: ScoreSignal, memberScores: [String: Double],
                           aggregate: ScoreAggregate) -> [ComposedUnit]
    static func threshold(_ units: [ComposedUnit], ops: [UnitThreshold], asOf: Date?) throws -> [ComposedUnit]
    static func applyRevisions(_ units: [ComposedUnit], supersedes: [Tunnel],
                               drawers: [ComposedRevisionRow]) -> [ComposedUnit]
    static func pick(_ units: [ComposedUnit], mode: PickMode, limit: Int) -> [ComposedUnit]
}
```

```rust
impl EstateCoordinator {
    pub fn chain_walk(&self, handle: &EstateHandle, anchors: &[String], kinds: &[TunnelKind],
        direction: TunnelReadDirection, depth: usize, ceiling: usize) -> Result<Vec<String>, VerbDispatchError>;
    pub fn bound_rows(&self, handle: &EstateHandle, ids: &[String], filter: &Filter)
        -> Result<Vec<ComposedRow>, VerbDispatchError>;
    pub fn tunnels_among(&self, handle: &EstateHandle, ids: &[String], kinds: &[TunnelKind])
        -> Result<Vec<Tunnel>, VerbDispatchError>;
    // A failed CorpusKit BM25 read returns VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure).
    pub fn score_units_bm25(&self, handle: &EstateHandle, units: &[ComposedUnit], query: &str,
        aggregate: ScoreAggregate) -> Result<Option<Vec<ComposedUnit>>, VerbDispatchError>;
    pub fn span_scores(&self, handle: &EstateHandle, ids: &[String], query: &str)
        -> Result<Option<HashMap<String, f64>>, VerbDispatchError>;
    pub fn score_units_span(&self, handle: &EstateHandle, units: &[ComposedUnit], query: &str,
        aggregate: ScoreAggregate) -> Result<Option<Vec<ComposedUnit>>, VerbDispatchError>;
    pub fn score_units_fact(&self, handle: &EstateHandle, units: &[ComposedUnit], query: &str,
        aggregate: ScoreAggregate) -> Result<Vec<ComposedUnit>, GeniusLocusKitError>;
    pub fn score_units_fact_at(&self, handle: &EstateHandle, units: &[ComposedUnit], query: &str,
        aggregate: ScoreAggregate, now: i64) -> Result<Vec<ComposedUnit>, GeniusLocusKitError>;
    // `now` in epoch milliseconds; the clockless `score_units_fact` reads the clock once and delegates.
    pub fn apply_revisions(&self, handle: &EstateHandle, units: &[ComposedUnit])
        -> Result<Vec<ComposedUnit>, VerbDispatchError>;
    pub fn hydrate_units(&self, handle: &EstateHandle, units: &[ComposedUnit], frame: &RecallFrame,
        budget_chars: usize) -> Result<ComposedHydration, VerbDispatchError>;
}
// composed_recall_operators
pub const CHAIN_WALK_CEILING: usize;      // 65_536 = RECALL_POOL_CEILING
pub const FACT_SEED_DEPTH: usize;         // 10
pub const FACT_MATCHES_PER_FACT: usize;   // 10
pub fn order(rows: &[ComposedRow], key: SequenceKey, tunnels: &[Tunnel], newest_first: bool) -> Vec<ComposedRow>;
pub fn split(rows: &[ComposedRow], rule: SplitRule, tunnels: &[Tunnel]) -> Vec<ComposedUnit>;
pub fn order_units(units: &[ComposedUnit], by: UnitOrder, newest_first: bool) -> Vec<ComposedUnit>;
pub fn score_units(units: &[ComposedUnit], signal: ScoreSignal, member_scores: &HashMap<String, f64>,
    aggregate: ScoreAggregate) -> Vec<ComposedUnit>;
pub fn threshold(units: &[ComposedUnit], ops: &[UnitThreshold], as_of: Option<i64>)
    -> Result<Vec<ComposedUnit>, ComposedRecallError>;
pub fn apply_revisions(units: &[ComposedUnit], supersedes: &[Tunnel], drawers: &[ComposedRevisionRow]) -> Vec<ComposedUnit>;
pub fn pick(units: &[ComposedUnit], mode: PickMode, limit: usize) -> Vec<ComposedUnit>;
```

Types (both ports `Sendable`/`Equatable`, Swift `Codable`, Rust serde). `event_time` is epoch seconds: Swift keeps the stored `Date` and compares whole epoch seconds, floored toward minus infinity, at every split, order, unit-order and threshold (including `asOf`); `ComposedUnit` first/last times are whole seconds in both ports:

| Type | Swift | Rust |
|---|---|---|
| `ComposedRow` | `id: String`, `eventTime: Date`, `wing`, `room` | `id`, `event_time: i64` (epoch seconds, floored from the drawer's ms with `div_euclid(1000)`), `wing`, `room` |
| `ComposedUnit` | `members: [ComposedRow]`, `firstTime`, `lastTime: Date`, `scores: [String: Double]`, `replacedBy: Int?`; `init(members:)` | `members`, `first_time`, `last_time: i64`, `scores: BTreeMap<String, f64>`, `replaced_by: Option<usize>`; `ComposedUnit::new(members)` |
| `SequenceKey` | `.eventTime`, `.chainPosition(kind:)` | `EventTime {}`, `ChainPosition { kind }` |
| `SplitRule` | `.whole`, `.timeGap(seconds:)`, `.chainBreak(kind:)`, `.roomChange` | `Whole {}`, `TimeGap { seconds: i64 }`, `ChainBreak { kind }`, `RoomChange {}` |
| `UnitOrder` | `.firstTime`, `.lastTime` | `FirstTime`, `LastTime` |
| `ScoreSignal` | `.bm25`, `.span`, `.fact` (raw value = column name) | `Bm25`, `Span`, `Fact`; `name()` |
| `ScoreAggregate` | `.max`, `.sum`, `.mean` | `Max`, `Sum`, `Mean` |
| `UnitThreshold` | `.floor(signal:value:)`, `.topN(signal:n:)`, `.topBand(signal:fraction:)`, `.timeWindow(seconds:)`, `.lastUnits(k:)` | `Floor { signal, value }`, `TopN { signal, n: i64 }`, `TopBand { signal, fraction }`, `TimeWindow { seconds: i64 }`, `LastUnits { k: i64 }` |
| `PickMode` | `.latest`, `.trace`, `.change` | `Latest`, `Trace`, `Change` |
| `ComposedRevisionRow` | `id`, `lineage` (lowercased), `stateRaw: Int` | `id`, `lineage`, `state_raw: i64` |
| `ComposedMemberBody` | `id`, `content` | `id`, `content` |
| `ComposedUnitBody` | `unit`, `bodies: [ComposedMemberBody]`, `cutMemberID: String?` | `unit`, `bodies`, `cut_member_id: Option<String>` |
| `ComposedHydration` | `units: [ComposedUnitBody]`, `withheld: Int` | `units`, `withheld: usize` |
| `ComposedRecallError` | `.absentColumn(signal:)`, `.timeWindowWithoutAsOf` | `AbsentColumn { signal }`, `TimeWindowWithoutAsOf` |

The parameter enums (`SequenceKey`, `SplitRule`, `UnitOrder`, `ScoreSignal`,
`ScoreAggregate`, `UnitThreshold`, `PickMode`) encode to the same JSON in both
ports, Swift's synthesized Codable shape: `{"timeGap":{"seconds":43200}}`,
`{"whole":{}}`, `{"floor":{"signal":"bm25","value":1.5}}`, `"lastTime"`; a
`TunnelKind` is its raw integer, and an unknown kind is refused on decode.
`ComposedRow` and `ComposedUnit` carry each port's own time type and are not a
wire format. The threshold enum is `UnitThreshold`, not `ThresholdOp`, because
LocusKit already exports a public `ThresholdOp` (the bitmap comparison) that a
consumer importing both kits could not otherwise name.

## Independent signal read surface

The handle-scoped read checks the estate through the governed GLK boundary.
Estate RI FP32 source results are supported; reserved kinds/scopes remain explicit
unsupported results. The serialized value fields below use the same spellings in
both ports, including camelCase receipt fields and `resolvedModelID`.

```swift
public func signalCapabilities(_ handle: EstateHandle) async throws -> [SignalCapability]
public func querySignal(
    _ handle: EstateHandle, _ request: SignalReadRequest
) async throws -> SignalReadResult

public init(query: String, signal: SignalSelector, mode: String,
            filter: LocusKit.Filter = .all([]), limit: Int = 10,
            budget: Int? = nil) // SignalReadRequest
```

```rust
pub fn signal_capabilities(
    &self, handle: &EstateHandle,
) -> Result<Vec<SignalCapability>, SignalReadError>;
pub fn query_signal(
    &self, handle: &EstateHandle, request: SignalReadRequest, now: i64,
) -> Result<SignalReadResult, SignalReadError>;
```

The Swift owner is `GeniusLocusKit`; Rust's is `EstateCoordinator`. Rust's `now`
is unused: the read takes no wall-clock instant and writes no trace row, so the
instant has nowhere to go. It stays in the signature by the port's
explicit-instant convention. Swift `querySignal` takes no `now`. Elapsed query
time is observational telemetry, not identity.

| Value | Fields / meaning |
|---|---|
| SignalSelector | `kind`, `model`, `scope`; estate RI, explicit RI profiles, and `dense` / `lsa` wing or estate selection as specified above |
| SignalScope | Exactly one object member: `estate: true`, `wing: string`, or `room: string`; RI serves estate, LSA serves wing/estate; room remains a later reader |
| SignalReadRequest | `query`, `signal`, `mode`, `filter`, `limit`, optional `budget`; query/filter are typed domain inputs |
| SignalCapability | `kind`, `model`, `resolvedModelID`, `supportedScopes`, `resultKind`, `availability`, optional `reason` |
| SignalReadItem | Canonical source `id`, `room`, verbatim `content`, selected-lane `score` |
| SignalReadCoverage | Optional `eligible` and `indexed`; `returned`; optional `complete`; unmeasured counts are absent and `complete` reports false |
| SignalReadReceipt | `requestedSignal`, optional `appliedSignal`, `resolvedModelID`, `representation`, `generation`, optional `scopeGenerations`; `scope`, `candidateOrigin`, `coverage`, `availability`, optional `reason`, `fallback`, `elapsedMilliseconds`, `actualBudget` |
| SignalReadResult | `resultKind`, `items`, `readReceipt`; `resultKind` is `sources` |

`SignalKind` declares dense/centroid/topic/lexicon for typed decoding; declaration
is not evidence that a reader exists. Discovery advertises alias `ri`, resolved
`random-indexing-v1`, supported scope `estate` and source results. Applied reads
name the resolved model, `fp32` and actual provider basis digest. Optional receipt
fields are absent when no compatible provider was applied. `candidateOrigin` is
`selected_signal`; `fallback` is `none`.

`SignalReadError` distinguishes invalid mode, limit, budget and empty query.
Rust additionally wraps lower failures in `Underlying`; Swift propagates lower
errors. A stale handle on a signal read, a scoped-LSA rebuild or a wing-lexicon
rebuild is refused as `estateNotOpen` in Swift. Rust returns `SignalReadError::Underlying`
carrying the `EstateNotOpen` text, with no variant of its own. The provider-upgrade
String verbs return the literal "estate not open" in Rust. Limits/budgets are 1...256.
No selection failure enters legacy recall.
Available, missing, dirty, unsupported and blocked are the availability vocabulary;
Discovery does not imply that every future availability producer is implemented.

Both-port conformance must cover source admission and current-basis coverage
before top-k, generation-change refusal, protected source hydration, discovery
without inference and explicit unavailable outcomes.

## Handle-scoped estate writes

These writes first require a mounted handle, so stale, quiesced, and draining
handles are refused before any write reaches LocusKit. A lower-operation error
is remapped through the GLK verb boundary. They retain the lower operation's
semantics and do not provide a universal caller sensitivity filter.

```swift
public extension GeniusLocusKit {
    func setMeta(in handle: EstateHandle, key: String, value: String) async throws

    // `now` is the write's instant; a caller that holds one passes it. The default is the I-8 stage-1 default and is removed at stage 2.
    @discardableResult
    func setSSCFacts(in handle: EstateHandle, _ facts: String?, for drawerId: String, now: Date = Date()) async throws -> Int

    @discardableResult
    func setSubjectRepresentation(
        in handle: EstateHandle,
        drawerId: String,
        subject: String,
        pipelineVersion: String,
        at generatedAt: Date
    ) async throws -> Int
}
```

`EstateCoordinator::set_meta(&self, handle: &EstateHandle, key: &str, value: &str) -> Result<(), GeniusLocusKitError>`
(`rust/src/coordinator/set_meta.rs`) is the Rust twin of
`setMeta(in:key:value:)`. A quiesced or draining estate returns
`EstateQuiesced` and writes nothing. Past that check the recall generation is
bumped; then an estate setting key (`EstateSettingKeys::contains`) returns
`InvalidManifest` and writes nothing. A stale handle returns `EstateNotOpen`. A lower failure
returns `UnderlyingEstateFailure` and emits the verb_error metric.

## Dream sink: dreamed tunnels (R-284)

The REM-ALPHA tunnel writes for the dreaming daemon: create a dreamed tunnel
for a gated pair, or revive the pair's retired dreamed tunnel under the same
id; a declared tunnel is never touched. NeuronKit's `EstateDreamingSink` calls
this method for REM-ALPHA's passing pairs (Swift `DreamingDaemon.runCycle`; Rust
`run_cycle` in `dreaming_cycle.rs`).
Behaviour, ordering, audit events and errors: SPEC § 9, "Dreamed tunnels".

```swift
// Brain/DreamGateVerdict.swift
public enum DreamGateVerdict: Sendable, Equatable { case passed, notPassed }

// Brain/DreamedTunnelCandidate.swift
public struct DreamedTunnelCandidate: Sendable, Equatable {
    public let sourceDrawerID: String
    public let targetDrawerID: String
    public let gate: DreamGateVerdict
    public let newTunnelID: UUID          // the id a create writes
    public init(sourceDrawerID: String, targetDrawerID: String, gate: DreamGateVerdict, newTunnelID: UUID)
}

// Brain/DreamedTunnelOutcome.swift
public enum DreamedTunnelOutcome: Sendable, Equatable {
    case created(tunnelID: String)
    case revived(tunnelID: String)
    case dreamedTunnelPresent(tunnelID: String)
    case declaredTunnelPresent(tunnelID: String)
    case gateNotPassed
    case endpointMissing(drawerID: String)
    case boundReached
}

// Brain/DreamedTunnelReport.swift
public struct DreamedTunnelReport: Sendable, Equatable {
    public let outcomes: [DreamedTunnelOutcome]   // one per candidate, input order
    public init(outcomes: [DreamedTunnelOutcome])
}

// Brain/GeniusLocusKit+writeDreamedTunnels.swift
public extension GeniusLocusKit {
    func writeDreamedTunnels(
        in handle: EstateHandle,
        _ candidates: [DreamedTunnelCandidate],
        limit: Int,
        changedBy: String,
        now: Date
    ) async throws -> DreamedTunnelReport
}
```

```rust
// The four types: rust/src/dreamed_tunnel_sink/<type>.rs, re-exported by
// rust/src/dreamed_tunnel_sink.rs and at the crate root.

// rust/src/dreamed_tunnel_sink/dream_gate_verdict.rs
pub enum DreamGateVerdict { Passed, NotPassed }

// rust/src/dreamed_tunnel_sink/dreamed_tunnel_candidate.rs
pub struct DreamedTunnelCandidate {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
    pub gate: DreamGateVerdict,
    pub new_tunnel_id: Uuid,
}

// rust/src/dreamed_tunnel_sink/dreamed_tunnel_outcome.rs
pub enum DreamedTunnelOutcome {
    Created { tunnel_id: String },
    Revived { tunnel_id: String },
    DreamedTunnelPresent { tunnel_id: String },
    DeclaredTunnelPresent { tunnel_id: String },
    GateNotPassed,
    EndpointMissing { drawer_id: String },
    BoundReached,
}

// rust/src/dreamed_tunnel_sink/dreamed_tunnel_report.rs
pub struct DreamedTunnelReport { pub outcomes: Vec<DreamedTunnelOutcome> }

// rust/src/dreamed_tunnel_sink.rs
impl EstateCoordinator {
    pub fn write_dreamed_tunnels(
        &self,
        handle: &EstateHandle,
        candidates: &[DreamedTunnelCandidate],
        limit: usize,
        changed_by: &str,
        now_ms: i64,
    ) -> Result<DreamedTunnelReport, VerbDispatchError>;
}
```

The limit is `Int` in Swift (a negative limit allows no write) and `usize` in
Rust; `now` is a `Date` in Swift and `now_ms` is epoch milliseconds in Rust.
The same instant supplies a created tunnel's `filedAt` / `filed_at` and the
audit clock for creates and revivals. Both ports refuse a stale handle
(`estateNotOpen` / `EstateNotOpen`) and a quiesced or draining estate (`estateQuiesced` / `EstateQuiesced`) before any read. Creates
and revivals go through LocusKit's audited insert and unretire
(`addTunnelAudited` / `unretireTunnelAudited`, `add_tunnel_audited` /
`unretire_tunnel_audited`), each in one transaction with its audit event, so a
failed audit append writes nothing for that candidate. A LocusKit error follows
the `retireTunnel` / `retire_tunnel` seam: Swift throws it unchanged; Rust
remaps it under verb `writeDreamedTunnels`. Tests: Swift
`DreamedTunnelCreateTests.swift`, `DreamedTunnelReviveTests.swift`,
`DreamedTunnelReviveTieTests.swift`, `DreamedTunnelBoundTests.swift`, `DreamedTunnelAuditFailureTests.swift`,
`DreamedTunnelUntouchedTests.swift` and `DreamedTunnelRefusalTests.swift`
(shared setup `DreamedTunnelSinkSupport.swift`), Rust
`rust/tests/dreamed_tunnel_sink_tests.rs`, paired by name.

## Recall router

The recall director runs an ordered route list once per scored recall, before
the lane request is built. A route is one value with three parts; the list is
module-level and ordered; the apply function walks it and fires the first
route whose preference is on and whose predicate is true. The router is a pure
function over the request: the director resolves each route's preference from
the estate and passes the resolved map in.

Route 1's transform sets the degradable directive,
`RerankDirective.apply(reason: "route:cross_encoder_routing")` (Swift) /
`RerankDirective::apply(Some("route:cross_encoder_routing"))` (Rust), so the
cross-encoder stage reranks the head when it can run and otherwise reports its
degrade reason and leaves the lane order standing. The fail-closed
`.strictTranscript()` / `strict_transcript(..)` directive is built only by the
`moot_memory_recall_transcript` operation; the router never sets it.

**Swift:**
```swift
// RecallRoute.swift, crossEncoderRoute.swift, recallRoutes.swift, applyRecallRoutes.swift (internal):
struct RecallRoute: Sendable {
    let preferenceKey: String
    let predicate: @Sendable (String) -> Bool
    let transform: @Sendable (GLKRecallRequest) -> GLKRecallRequest
}
let crossEncoderRoute: RecallRoute          // Route 1, preferenceKey "cross_encoder_routing"
let recallRoutes: [RecallRoute]             // ordered; day one [crossEncoderRoute]
func applyRecallRoutes(
    _ request: GLKRecallRequest,
    preferences: [String: Bool]             // resolved on/off, keyed by preferenceKey
) -> (request: GLKRecallRequest, firedRouteKey: String?)

// Preference resolution on RecallDirector (internal), reading the preferences table (4.80.0):
static var crossEncoderRoutingKey: String        // crossEncoderRoute.preferenceKey
func provisionedRecallRoutePreferences(for handle: EstateHandle) async -> [String: Bool]
```

**Rust:**
```rust
// recall_router.rs (pub):
pub struct RecallRoute {
    pub preference_key: &'static str,
    pub predicate: fn(&str) -> bool,
    pub transform: fn(GLKRecallRequest) -> GLKRecallRequest,
}
pub const CROSS_ENCODER_ROUTE: RecallRoute;      // Route 1, preference_key "cross_encoder_routing"
pub const RECALL_ROUTES: &[RecallRoute];         // ordered; day one &[CROSS_ENCODER_ROUTE]
pub fn apply_recall_routes(
    request: GLKRecallRequest,
    preferences: &BTreeMap<String, bool>,        // resolved on/off, keyed by preference_key
) -> (GLKRecallRequest, Option<String>)

// Preference resolution on EstateCoordinator (pub), reading the preferences table (4.80.0):
pub const CROSS_ENCODER_ROUTING_KEY: &str;       // CROSS_ENCODER_ROUTE.preference_key
pub fn provisioned_recall_route_preferences(&self, handle: &EstateHandle) -> BTreeMap<String, bool>
```

Adding a route is appending an entry to `recallRoutes` / `RECALL_ROUTES`; the
apply function and the preference resolver do not change.

**`GLKRecallResult.route` / `route`:** `String?` / `Option<String>`. The
preference key of the route that transformed this request (`"cross_encoder_routing"`
for Route 1), or nil / `None` when no route fired or the recall path is not
scored. Updated `replacing` (Swift): `route: String?? = nil` (nil = keep,
`.some(nil)` = clear, `.some("key")` = set).

**Concordance table row** (see § CONCORDANCE: scored recall):

| Swift field | Rust field | semantics |
|---|---|---|
| `GLKRecallResult.route: String?` | `GLKRecallResult.route: Option<String>` | preference key of fired route; nil / None when no route fired |

## Estate preference API

The USER-OWNED switches of an estate share one generic accessor pair. Each key
is an estate setting: a preferences-table row named by the key's raw value,
holding its value's plain string (4.80.0; `EstateSettingKeys`). An absent or
unrecognised value reads as the key's default.

```swift
// EstatePreferenceKey.swift, EstatePreferenceValue.swift, Verbs/GeniusLocusKit+provisionPreference.swift (GeniusLocusKit module)
public enum EstatePreferenceKey: String, CaseIterable, Sendable {
    case factExtraction = "fact_extraction"
    case consolidation
    case contradictionSweep = "contradiction_sweep"
    case crossEncoderRouting = "cross_encoder_routing"
    case maintenance
    case adaptiveRecall = "adaptive_recall"
    case factExtractor = "fact_extractor"   // engine choice for fact extraction
    case chestContradictionCandidates = "chest_contradiction_candidates"   // on/off, default off (ADR-027 D2)
    case chestRecallDiversity = "chest_recall_diversity"                   // on/off, default off (ADR-027 D3)

    public var allowedValues: [EstatePreferenceValue]  // on/off for switches; nuextract/apple for factExtractor
    public var defaultValue: EstatePreferenceValue     // .off for factExtraction and the two chest switches, .on for the other switches; .nuextract for factExtractor
}
public enum EstatePreferenceValue: String, Sendable, Equatable, CaseIterable {
    case on, off, nuextract, apple
}

// Verb-surface accessor pair
func provisionPreference(_ key: EstatePreferenceKey, _ value: EstatePreferenceValue, for handle: EstateHandle, now: Date) async throws
// Throws GeniusLocusKitError.invalidManifest when value is outside key.allowedValues; `now` stamps the row.
func provisionedPreference(_ key: EstatePreferenceKey, for handle: EstateHandle) async throws -> EstatePreferenceValue
// Absent key, unrecognised value, value outside key.allowedValues, or storage error returns key.defaultValue.
```

```rust
// estate_preference.rs (genius_locus_kit; re-exported at the crate root)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstatePreferenceKey { FactExtraction, Consolidation, ContradictionSweep, CrossEncoderRouting, Maintenance, AdaptiveRecall, FactExtractor,
                                ChestContradictionCandidates, ChestRecallDiversity }
impl EstatePreferenceKey {
    pub const ALL: [Self; 9];
    pub fn as_str(self) -> &'static str;                             // the setting key
    pub fn from_str(s: &str) -> Option<Self>;
    pub fn allowed_values(self) -> &'static [EstatePreferenceValue]; // On/Off for switches; Nuextract/Apple for FactExtractor
    pub fn default_value(self) -> EstatePreferenceValue;             // Off for FactExtraction and the two chest switches, On for the other switches; Nuextract for FactExtractor
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstatePreferenceValue { #[default] On, Off, Nuextract, Apple }
impl EstatePreferenceValue {
    pub fn as_str(self) -> &'static str;          // "on" / "off" / "nuextract" / "apple"
    pub fn from_str(s: &str) -> Option<Self>;
}

// Accessor pair on EstateCoordinator
pub fn provision_preference(&self, handle: &EstateHandle, key: EstatePreferenceKey, value: EstatePreferenceValue, now_ms: i64) -> Result<(), VerbDispatchError>;
pub fn provisioned_preference(&self, handle: &EstateHandle, key: EstatePreferenceKey) -> Result<EstatePreferenceValue, VerbDispatchError>;
// Absent row, unrecognised value, or storage error returns the key's default.
```

| `EstatePreferenceKey` case (Swift / Rust) | setting key |
|---|---|
| `.factExtraction` / `FactExtraction` | `fact_extraction` |
| `.consolidation` / `Consolidation` | `consolidation` |
| `.contradictionSweep` / `ContradictionSweep` | `contradiction_sweep` |
| `.crossEncoderRouting` / `CrossEncoderRouting` | `cross_encoder_routing` |
| `.maintenance` / `Maintenance` | `maintenance` |
| `.adaptiveRecall` / `AdaptiveRecall` | `adaptive_recall` |
| `.chestContradictionCandidates` / `ChestContradictionCandidates` | `chest_contradiction_candidates` (default off) |
| `.chestRecallDiversity` / `ChestRecallDiversity` | `chest_recall_diversity` (default off) |

`provisionedRecallRoutePreferences(for:)` reads `cross_encoder_routing`
through `crossEncoderRoutingKey`, the same string as
`EstatePreferenceKey.crossEncoderRouting.rawValue`; the Rust recall router
reads the same string through the director's preference map.

## Rebuild visibility

```swift
/// One progress report from a running basis retrain (CorpusKit's type).
public typealias RebuildProgress = CorpusRetrainingProgress
public typealias RebuildProgressObserver = @Sendable (RebuildProgress) -> Void

extension GeniusLocusKit {
    /// True while any derived-rebuild span is open for `handle` (the
    /// `moot_reindex` backfill, the basis retrain).
    public func derivedRebuildActive(for handle: EstateHandle) -> Bool
    /// The running rebuild's latest report; nil when no span is open.
    public func derivedRebuildProgress(for handle: EstateHandle) -> RebuildProgress?
    /// Register (nil clears) the host's observer: called on the kit actor
    /// once per report. Hosts print; the kit never does.
    public func setRebuildProgressObserver(_ handle: EstateHandle, _ observer: RebuildProgressObserver?)
    /// Register (nil clears) the host's container-centroid rebuild observer:
    /// every 10,000 sources a full rebuild folds, and once at the end.
    public func setCentroidRebuildProgressObserver(_ handle: EstateHandle, _ observer: CentroidRebuildProgressObserver?)
}
/// Sources folded of the drawer row count (the true total in the closing report).
public struct CentroidRebuildProgress: Sendable, Equatable { public let done: Int; public let total: Int }
public typealias CentroidRebuildProgressObserver = @Sendable (CentroidRebuildProgress) -> Void
```

```rust
pub use corpus_kit::CorpusRetrainingProgress as RebuildProgress;
pub type RebuildProgressObserver = Arc<dyn Fn(&RebuildProgress) + Send + Sync>;
/// The receipt of one open span: the estate's span generation (private
/// field). Twin of the Swift kit's internal `DerivedRebuildSpanToken`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerivedRebuildSpanToken { /* generation: u64 */ }

impl EstateCoordinator {
    pub fn derived_rebuild_active(&self, handle: &EstateHandle) -> bool;
    /// Open a span; `&self`, so the retrain opens its own. Returns the token
    /// its close presents. On a handle that is not open no span opens and
    /// the token matches no later close (each open assigns a fresh span
    /// generation).
    pub fn open_derived_rebuild_span(&self, handle: &EstateHandle) -> DerivedRebuildSpanToken;
    /// Close the span `token` names; a token from an earlier open of the
    /// estate (`close` drops its span generation) is ignored.
    pub fn close_derived_rebuild_span(&self, handle: &EstateHandle, token: DerivedRebuildSpanToken);
    pub fn derived_rebuild_progress(&self, handle: &EstateHandle) -> Option<RebuildProgress>;
    pub fn record_rebuild_progress(&self, handle: &EstateHandle, progress: RebuildProgress);
    pub fn set_rebuild_progress_observer(&self, handle: &EstateHandle, observer: Option<RebuildProgressObserver>);
    pub fn set_centroid_rebuild_progress_observer(&self, handle: &EstateHandle, observer: Option<CentroidRebuildProgressObserver>);
}
pub struct CentroidRebuildProgress { pub done: usize, pub total: usize }   // Debug, Clone, Copy, PartialEq, Eq
pub type CentroidRebuildProgressObserver = Arc<dyn Fn(&CentroidRebuildProgress) + Send + Sync>;
```

`reindexCorpus` / `reindex_corpus` open the span and record every report;
see GENIUSLOCUSKIT_SPEC "Rebuild visibility". Swift: a handle not in the registry, or a close (or close and
reopen) during the retrain, throws `estateNotOpen` and records nothing.

```swift
/// How the process serving the estate was started; the host declares it.
public enum ServeTransport: String, Sendable, Equatable { case stdio, resident }

extension GeniusLocusKit {
    /// `.stdio` for a handle not in the registry.
    public func serveTransport(for handle: EstateHandle) -> ServeTransport
    /// On a handle not in the registry, stores nothing and returns without throwing.
    public func setServeTransport(_ handle: EstateHandle, _ transport: ServeTransport)
    /// A trainable slot never trained, or the corpus grown past the gate.
    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close) answers false without throwing and mounts no queue.
    public func basisRetrainOwed(for handle: EstateHandle) async throws -> Bool
    /// True if the resident sent a retrain job or knows one is queued.
    @discardableResult
    public func requestRetrainIfResident(_ handle: EstateHandle, now: Date) async -> Bool
    /// A retrain outside `reindexCorpus`: began before it, ended on every exit,
    /// the outcome recorded between them (see "Duty claims and the resident list").
    public func basisRetrainBegan(_ handle: EstateHandle)
    public func basisRetrainEnded(_ handle: EstateHandle)
    public func recordRetrainOutcome(_ handle: EstateHandle, completed: Bool)
    /// The budget `reindexCorpus` retrains under: the test seam's override, else the backstops.
    public func retrainingBudget() -> RetrainingBudget
    /// The recall mutation generation of `handle`; 0 before its first bump.
    public func recallGeneration(of handle: EstateHandle) -> UInt64
    /// `retrainTail` true only for `moot_reindex`; the import tails pass false.
    /// `among` limits the sweep to those drawer IDs (an import passes the IDs
    /// of its own seed records); nil sweeps the whole estate. A drawer is queued
    /// only when it has content, no index state, and no pending or claimed
    /// encode job. The wait on the encode queue ends when the outstanding count
    /// reaches zero or has not fallen for ten minutes (nobody is draining).
    /// With `among`, the closing Merkle rollup covers those drawers' rooms and
    /// wings and the estate root; nil keeps the full-tree recompute.
    /// `drainWaitBudget` nil retries a `drainTimeout` from the drain barrier
    /// until it drains; once a budget is spent, the last `drainTimeout` is rethrown.
    /// Swift-first port gap: Rust's `await_encode_drain` makes one drain call and
    /// returns its `DrainTimeout`; the Rust twin follows as `glk-rust-drain-retry`.
    public func reindexMissing(handle: EstateHandle, now: Date, retrainTail: Bool = true,
                               among: Set<String>? = nil,
                               drainWaitBudget: Duration? = nil) async throws -> Int
    // `reindexMissing` takes no `drain:` argument and no caller drains (SPEC § Calm scheduling,
    // ADR 0225): the gated worker drains each pass, a pass ends after `reindexStallWindow`
    // without progress, and a small delta awaits the encode drain barrier within `drainWaitBudget`.
    // A foreground call never calls it to wait: palace import and vault reconcile apply queue and reply.
    // ForegroundGate is CorpusKit's claim gate (CORPUSKIT_SPEC B-32, QUEUEKIT_SPEC B-11), both ports:
    // Swift `extension ForegroundGate: QueueClaimGate` with `mayClaim() async -> Bool`; Rust
    // `impl QueueClaimGate for ForegroundGate` with `may_claim(&self) -> bool`. It answers true only
    // while no foreground call is in flight. Every writable CorpusContentEngine and Corpus GLK builds
    // with a queue mounted takes it as its claim gate; a frozen (Swift) or `open_readonly` (Rust) engine
    // and an engine with no queue mounted take none, and the gate is never bound on the queue backend.
    // Status: the conformance is not on develop (ADR 0194).
    /// The enqueue-only entry (SPEC § Calm scheduling, ADR 0227): sweeps the drawers `among`
    /// names (nil sweeps the whole estate) for ones the Corpus has not indexed, queues their
    /// encode jobs in passes of at most `reindexMaxJobs`, rolls up the Merkle roots of those
    /// drawers' rooms and wings and the estate root (nil keeps the full-tree recompute), and
    /// returns a `MissingDrawersReport`. It never awaits the encode drain barrier, never drains,
    /// never retrains and writes no reindex-complete marker. A handle not in the registry throws
    /// `estateNotOpen`; an open estate with no Corpus, or nothing missing, returns both counts 0
    /// and rolls up nothing. A close, or a close and
    /// reopen, between passes or before the rollup also throws `estateNotOpen` (the shared
    /// `enqueueMissingInPasses`). Palace import and vault reconcile apply queue through it
    /// and reply.
    public func enqueueMissingDrawers(handle: EstateHandle, among: Set<String>?,
                                      now: Date) async throws -> MissingDrawersReport
    /// What `enqueueMissingDrawers` found and queued (ADR 0299). `missing`: the size of the
    /// missing set the sweep found (drawers with content, no index state and no live encode job
    /// at sweep time). `enqueued`: the jobs the passes queued, lower than `missing` when a
    /// concurrent sweep or the encode worker covered drawers between the sweep and a pass.
    public struct MissingDrawersReport: Sendable, Equatable {
        public let enqueued: Int
        public let missing: Int
        public init(enqueued: Int, missing: Int)
    }
    // Rust: `EstateCoordinator::enqueue_missing_drawers(&mut self, handle: &EstateHandle,
    // among: Option<&HashSet<String>>, write_instant_millis: i64) -> Result<MissingDrawersReport,
    // VerbDispatchError>`, the same contract (`EstateNotOpen` for a handle not in the registry,
    // both counts 0 with no Corpus or nothing missing). `MissingDrawersReport { pub enqueued: usize,
    // pub missing: usize }` (`rust/src/intake/missing_drawers_report.rs`), Debug, Clone, Copy,
    // PartialEq, Eq. There is no `enqueue_missing_drawers_report` and no wrapper keeping the
    // count return; AriaMcpKit and VaultKit read `enqueued`.
    // It is composed of `plan_missing_drawers`, `enqueue_missing_pass` and `finish_missing_drawers`;
    // a caller that drops its coordinator lock between passes calls those three.
    // No caller outside GeniusLocusKit takes CorpusKit's engine to queue drawer encode jobs.
    // Rust: `sweep_reindex_missing(handle, among, write_instant_millis: i64)` and
    // `collect_reindex_jobs(handle, write_instant_millis: i64)`. Both return job
    // tuples paired with the operation's write instant; the caller enqueues them.
    // Rust `sweep_reindex_missing` and Swift `reindexMissing`: a handle not in the registry (closed,
    // never opened, or mid-close with a Corpus still registered) throws `estateNotOpen` before anything
    // else. An open estate with no Corpus returns `None` (Rust) or 0 (Swift).
    // `collect_reindex_jobs` stops at the coordinator's `reindex_max_jobs()`;
    // `EstateCoordinator::reindex_max_jobs_cap()` is the production default (10,000),
    // not the per-coordinator value. `EstateCoordinator::is_small_reindex_delta(missing, indexed)`
    // classifies the whole missing count with no cap guard, as Swift's `reindexMissing`
    // does: small when `indexed > 0 && missing * 100 < indexed * 5`, so 10,000 missing of
    // 1,000,000 indexed is small, rides the encode stream and skips the full-retrain tail.
    // Swift helper behind the reindex sweep, public in the GeniusLocusKit extension:
    // each returned change is paired with `writeInstant`, the operation's `now`,
    // never the drawer's filed date. Collection alone does not enqueue a job.
    public func missingDrawerChanges(corpus: CorpusContentEngine, estate: Estate, among: Set<String>?, now: Date) async throws -> (changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)], scanned: Int, indexedCount: Int, alreadyQueued: Int)
    /// Drawers owed an index that neither index state nor a queue job covers:
    /// visible non-empty drawers, minus indexed content, pending and claimed
    /// jobs, and the records the drain gave up on. Three counts, no row reads.
    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close) answers 0 without throwing and mounts no queue. drainStatuses
    /// refuses such a handle with estateNotOpen. A close, or a close and reopen,
    /// during its counts caches nothing and answers 0.
    public func encodeUnqueuedOwed(_ handle: EstateHandle) async throws -> Int
}
```

```rust
pub enum ServeTransport { Stdio, Resident }
impl EstateCoordinator {
    // `serve_transport` answers `Stdio` for a handle not in the registry.
    pub fn serve_transport(&self, handle: &EstateHandle) -> ServeTransport;
    // On a handle not in the registry, `set_serve_transport` stores nothing and returns without throwing.
    pub fn set_serve_transport(&self, handle: &EstateHandle, transport: ServeTransport);
    // A handle not in the registry answers `Ok(false)` and mounts no queue.
    pub fn basis_retrain_owed(&self, handle: &EstateHandle) -> Result<bool, VerbDispatchError>;
    pub fn request_retrain_if_resident(&self, handle: &EstateHandle, now_millis: i64) -> bool;
}
```

`requestRetrainIfResident` / `request_retrain_if_resident` returns true when
the resident sends a retrain-basis job or has the kind marked queued. Finding a
pending job sets that mark. A busy gate skips the queue lookup, so only an
existing mark gives true. Stdio, an unregistered handle or a failed enqueue
(including stamp refusal) gives false.

See GENIUSLOCUSKIT_SPEC "Who asks for the retrain".

## Security repair contract

Production `reindexCorpus` / `reindex_corpus` and the resident dreaming retrain boundary load `corpus.lsa_retraining` settings once per attempt: `max_documents` defaults to 2048, `max_sweeps` to 30, and `timeout_milliseconds` to 30000. The content source admits at most the document cap plus one through a storage-level limited ID query before reading training bodies. Skipped training preserves the previous model and does not advance the dreaming vocabulary baseline. Rust runs the bounded engine outside the coordinator mutex; Swift training uses asynchronous provider jobs.

### Candidate accounting and signal removal

Scored recall consumes the count from its existing primary candidate
evaluation: the bounded locus stream for locusOnly/hybrid/unionBest, and the
query-derived frame-filtered IDs for corpusOnly. It performs no count-only
estate scan and does not sum overlapping lane populations.

Swift `signalUnregister(_:in:) async throws -> Bool` removes a standing signal
and subscriptions, returning false for an unknown signal or absent scheduler.
The estate handle is validated. Rust scheduler `unregister(&SignalID) -> bool`
and governor `unregister_standing_signal(&SchedulerSignalID) -> bool` have the
same idempotent removal semantics.

## Matrix record lifecycle: 4.0

The MATRIX_RECORDS specification replaces snapshot persistence and its
registration method. MatrixSnapshot,
MatrixPersistenceMode, MatrixPersistenceBackend and registerMatrixPersistence
leave the current runtime interface; decoding survives only in a floor-selected
migration capsule. Pure MatrixTier algorithms remain available.

Native operation pairs: requestMatrixRefresh / request_matrix_refresh
(accept/coalesce without waiting), matrixRefreshStatus / matrix_refresh_status
(read-only progress), and a capsule-owned offline migration that invokes
existing PersistenceKit maintenance after verified rebuilding.
Refresh phases are idle, queued, running, deferred and failed, carrying serving
generation, committed watermarks and an optional reason. Migration/reclamation
progress is separate from refresh execution.

glkRecordCalibrationOutcome persists the affected model's buckets and update
timestamp, not a matrix snapshot. Refresh cannot overwrite newer calibration.
Explicit rebuild callers await the same worker outside request-critical
coordination; close invalidates publication. Frozen access performs no writes.

Swift GLK: `requestMatrixRefresh(_:now:frozen:limits:) async throws ->
MatrixRefreshDisposition`; `matrixRefreshStatus(_:) async throws ->
MatrixRefreshStatus`. Rust: `request_matrix_refresh(&mut self, handle,
now_millis, limits, training_only)` returns disposition and
`MatrixRefreshTicket`; the host releases its mutex before `ticket.wait()`.
`matrix_refresh_status(&self, handle)` reads status without starting work.

Matrix refusals name the call that dispatched them. A refusal from the matrix
refresh path is a `VerbError` whose `verb` is the Swift method the caller
invoked, one string in both ports (SPEC B-2 Verb strings):
`requestMatrixRefresh` (Rust `request_matrix_refresh`), `runTrainingTick`
(`run_training_tick`), `runTemporalCausalityFold`
(`run_temporal_causality_fold`), `rebuildDerivedAccelerators`
(`rebuild_derived_accelerators`) and `matrixRefreshStatus`
(`matrix_refresh_status`). A full rebuild or a temporal fold refused while a
training pass is in flight names `rebuildDerivedAccelerators` or
`runTemporalCausalityFold`, never `runTrainingTick`. A refresh that is not a
training pass, requested while a training pass is in flight, refuses with
reason `matrix publication conflict`. A request that reaches a closed matrix
worker refuses with reason `matrix refresh cancelled`, except that Swift
`rebuildDerivedAccelerators` answers `estateNotOpen`. A corrupt matrix record
refuses with reason `corrupt matrix record: <detail>`. These reach the caller
as `underlyingEstateFailure`. A storage failure from the matrix store reaches
the caller as `underlyingStorageFailure` with its `StorageErrorClass`. A stale
or closed handle refuses with `estateNotOpen`, which names no verb. Rust
`ticket.wait()` returns `Result<Option<Arc<MatrixTier>>, MatrixRecordError>`.
A remapped refusal emits `geniuslocus.estate.verb_error` with `verb` and
`estate_id` tags when the estate id is non-empty, the cancelled one included.

`MatrixRefreshLimits` explicitly admits audit events, source rows and cells
(default 1,000,000 each). A pass stages all cells in batches of 256.
`MatrixRecordStore` persists `matrix_state`, `matrix_generations`,
`matrix_cells`, and `matrix_calibration`. Both HLC cursors use physical-ms,
logical-count and node-id integer columns; the compact HLC storage type is
not lossless for this purpose. Calibration timestamps are Unix seconds on disk.

Estate format is `v1_10` / `V1_10`. The new floor-selected capsule is
`GLKMigrationV1_9ToV1_10` / `migration-v1-9-to-v1-10`.
Swift `GLKMigrationCatalog.prepare(...offlineUpgrade: false)` refuses an older
estate unless the isolated upgrade owner passes true. Rust ordinary
`run_migration_chain` refuses it; `run_offline_migration_chain` is the
explicit upgrade entry. Both read the format stamp and refuse before any
write, an unstamped estate included (`migrationRequired` / `MigrationRequired`, cause
`unstamped` / `Unstamped`; an older stamp on the online path is cause `formatStamp` /
`FormatStamp`;
a new database takes the current layout through `createCurrentLayout` /
`create_current_layout`): a refused estate file, with its `-wal`, is byte for byte unchanged. Swift `prepare` runs geometry normalization only on an accepted
estate. Runtime opens must call neither entry; they must run the stamp-only check
(see § Estate format admission check). The capsule's `run` / `migrate_matrix_records`
preserves calibration, retires the legacy table, rebuilds, verifies, reclaims
and stamps the format. There is no separate new compaction implementation.

## Inline hydration rendering

Callers supply ContextDistillLib `ReferenceExpansionLimits` explicitly; neither
helper loads product settings or chooses shared default limits. The four
signatures are:

```swift
public extension GeniusLocusKit {
    static func distilledRendering(of content: String, limits: ReferenceExpansionLimits) -> String
}
public extension HydrationRepresentation {
    func resolve(for drawer: Drawer, limits: ReferenceExpansionLimits) -> String
}
```

```rust
// hydration_representation module
pub fn distilled_rendering(content: &str, limits: ReferenceExpansionLimits) -> String;
pub fn resolve_hydration_representation(
    selector: HydrationRepresentation, drawer: &Drawer,
    limits: ReferenceExpansionLimits,
) -> String;
```

`content` / `Content` returns the source column, and `contentTokenized` /
`ContentTokenized` token-compacts it. `distilled` / `Distilled` renders inline
under the supplied bounds; `distilledTokenized` / `DistilledTokenized` then
token-compacts that rendering. Distillation uses the active converter and
preserves the original text when complete-content reference expansion is
refused. Text is rendered by `distilledRendering(of:limits:)` /
`distilled_rendering`.

The structural fingerprint lane does not render text: it passes
`renderLimits: nil` / `None` to SubstrateML's pipeline. Consolidation's
structural analysis also skips pipeline rendering; its text comes from the
inline helper under the estate's `DutyLimits` policy, as described below.

## Duty lifecycle surface

Swift (`Brain/DutyLimits.swift`, `Brain/GeniusLocusKit+dutyLimits.swift`, `Brain/GeniusLocusKit+payDutyUntilSettled.swift`):

```swift
/// Duty batch limits, the fact source lease, and the consolidation render bound,
/// supplied by the host from settings. Defaults apply only without installation.
public struct DutyLimits: Sendable, Equatable {
    public var factExtractionBatch: Int        // default 16
    public var subjectBackfillBatch: Int       // default 32
    public var factSourceLeaseSeconds: Int     // default 120
    public var anomalySweepChests: Int         // default 8  (chests per anomaly batch; was anomalySweepRooms)
    public var chestRebinBatch: Int            // default 1  (rooms per re-bin batch)
    public var referenceExpansionLimits: ReferenceExpansionLimits // default (8_388_608, 64)
    public init(factExtractionBatch: Int = 16, subjectBackfillBatch: Int = 32,
                factSourceLeaseSeconds: Int = 120, anomalySweepChests: Int = 8, chestRebinBatch: Int = 1,
                referenceExpansionLimits: ReferenceExpansionLimits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
    /// From the settings module's `duties` and `context_distill` objects.
    public init(settings: MootProductIdentity.Settings)
}

public extension GeniusLocusKit {
    /// Install the limits for `handle`; absent, the defaults apply.
    func configureDutyLimits(_ limits: DutyLimits, for handle: EstateHandle)
    func dutyLimits(for handle: EstateHandle) -> DutyLimits

    /// The settle loop: enqueue and drain `kind` until it owes nothing or a
    /// batch pays nothing. `progress` sees every batch that ran. A report
    /// with `leaseHeld` (any kind: another live holder has the stream's claim
    /// lease, or fact extraction's drain lease) is waited out for a lease TTL,
    /// up to four times, before it reads as settled. A degraded retrain pays
    /// 0 units and stays owed. A handle not in the registry (closed, never
    /// opened on this kit, or mid-close) throws `estateNotOpen` before the
    /// first pass (Rust `EstateNotOpen`). `clock`, when given, supplies the
    /// instant of each pass after the first and of the fact-retry wait, so
    /// time a batch took counts toward a due retry; without one, the loop's
    /// instant advances by the waits it sleeps. A fact-extraction pass with
    /// no progress while a retry is scheduled within 120 s waits it out; a
    /// blocked provider is not waited for. Callers: `mootx01 drain` (with
    /// progress), `mootx01 upgrade`.
    @discardableResult
    func payDutyUntilSettled(_ kind: DutyKind, in handle: EstateHandle, now: Date,
                             progress: (@Sendable (DutyDrainReport) -> Void)? = nil,
                             clock: (@Sendable () -> Date)? = nil) async throws -> DutyDrainReport
}
```

`referenceExpansionLimits` / `reference_expansion_limits` is copied without
clamping from `context_distill.reference_expansion_max_bytes` and
`context_distill.reference_expansion_max_ratio` by `init(settings:)` /
`from_settings`. The fallback is `(8_388_608, 64)` only when the host has not
installed a policy (Rust derives it from `ProductSettings::default()`).
Each consolidation sweep snapshots the limits for its handle once, uses them
for both new-cluster and fold-in rendering, and threads them into constituent
rendering on the large-cluster path and final combined rendering on both paths.
Defrag regenerates through the same sweep and uses the handle's current
installed limits. Consolidation and defrag entry-point parameter types are
unchanged; the kit does not load settings.

**Rust consolidation clock (R-309).** The Rust instant is epoch milliseconds
(`i64`), named `now_ms`, under the Rust synchronous date convention stated for the
sensitivity audit verbs above. Three `EstateCoordinator` entry points take it:

```rust
pub fn consolidation_sweep(&self, handle: &EstateHandle, now_ms: i64,
    config: &brain::consolidation_cycle::ConsolidationConfig, limit: Option<usize>)
    -> Result<usize, VerbDispatchError>;
pub fn consolidation_sweep_report(&self, handle: &EstateHandle, now_ms: i64,
    config: &brain::consolidation_cycle::ConsolidationConfig, limit: Option<usize>)
    -> Result<brain::consolidation_cycle::ConsolidationSweepReport, VerbDispatchError>;
pub fn defrag_vague_item(&self, handle: &EstateHandle, vague_drawer_id: &str, now_ms: i64,
    config: &brain::consolidation_cycle::ConsolidationConfig)
    -> Result<brain::consolidation_cycle::ConsolidationSweepReport, VerbDispatchError>;
```

`consolidation_sweep` passes the instant to `consolidation_sweep_report` and
returns its act count. Defrag forwards the same instant to its expunge and to its
sweep. The configuration durations `minimum_age_seconds` and
`recall_quiet_seconds` stay seconds; the sweep converts them to milliseconds
before it forms the age cutoff and the recall-quiet window. The age gate admits
`filed_at <= now_ms - minimum_age_seconds * 1000`; the recall gate excludes targets
with traces in `[now_ms - recall_quiet_seconds * 1000, now_ms]`, inclusive at both
ends. Recall bounds are formatted directly from these millisecond instants,
with no further scaling. The distillation-lane vectors the sweep files take `now_ms` unchanged.
Swift takes a `Date` and is unchanged. No stored row is repaired by this contract.

A failed vector or tombstone read returns `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)` with verb
`vague_recall` / `consolidation_sweep_report`; Swift `vagueRecall` and `consolidationSweepReport` throw the store
error unremapped.

The census (`Brain/DutyCensus.swift`): `dutyDebt` / `duty_debt_at` records zero
when a prerequisite is absent. Otherwise a busy foreground gate returns the
held count (last count, then last reading, then zero) without recording a
reading, even for lane-off span encoding. With the gate free, the census reuses
a clean count unless the duty is root-rebuild. Audit events and a duty's own
batch can dirty its count.

The internal `countDutyDebt(_:in:now:)` / `count_duty_debt` returns an optional
count. Room, wing and source walks check the gate as they go. On `nil` / `None`
the census returns the held count without a new reading, leaves the duty dirty
and retains no partial scope list. `dutyBatchRan(_:in:)` marks the duty dirty;
`dutyBatchPaid(_:units:in:)`
(internal) is the span-encode drain's settle for a full batch: the cached count
drops by `units`, or the duty is marked when the drop would reach zero or the
count is already dirty. `DutyCensus`
(`cursor: HLC?`, `dirty: Set<DutyKind>`, `counts: [DutyKind: Int]`,
`readings`, `owedScopes: [DutyKind: [String]]`, `refusedScopes: [DutyKind:
Set<String>]`) with `DutyCensus.dutiesTouched(by: String) -> Set<DutyKind>`
is the state, held per handle and dropped in `close`. Chest re-bin, room topics and wing lexicon retain the scopes from a finished
count (`retainOwedScopes`). Each batch reads `dutyOwedScopes` and checks the
gate before every scope, including the first. Chest re-bin rechecks capacity
before re-binning a room. Room topics and wing lexicon settle their own counts
(`DutyKind.settlesOwnCensus`, `dutyScopePaid`, `dutyScopeRefused`); a paid
chest re-bin batch dirties its count. The Swift scope helpers, including
`roomTopicsOwedRooms` and `wingLexiconOwedWings`, are internal. Rust: the same fields
(`owed_scopes`, `refused_scopes`) on `DutyCensus`, `DutyKind::settles_own_census`,
and `pub(crate)` `retain_owed_scopes`, `duty_owed_scopes`, `duty_scope_paid`,
`duty_scope_refused`, `run_wing_lexicon_batch`. `dutyDebt` / `duty_debt_at` throws
`estateNotOpen` for a handle not in the registry before any count or prerequisite check, and writes no census.
Rust `pub fn duty_debt_at(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<usize, GeniusLocusKitError>`
(`brain/duty_census/estate_coordinator_debt.rs`): `now_millis` is epoch ms; it stamps the reading, seeds the first census cursor, and is passed to the per-kind count. 
Swift checks the open generation before storing a completed fresh count; a changed generation throws `estateNotOpen`.

The public debt read and the foreground gate (GENIUSLOCUSKIT_SPEC § Calm scheduling), both ports. AriaMcpKit's
resident duty drain and fact worker read them.

| Swift | Rust | Contract |
|---|---|---|
| `public extension GeniusLocusKit { func dutyDebtStatus(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> DutyDebtStatus }` (`Brain/GeniusLocusKit+dutyDebtStatus.swift`) | `pub fn duty_debt_status(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<DutyDebtStatus, GeniusLocusKitError>` on `EstateCoordinator` (`brain/duty_census/estate_coordinator_duty_debt_status.rs`) | Owed is `dutyDebt` / `duty_debt_at` for the same arguments, and its errors are theirs. Payable: 0 with the lane-off reason while the span-encode lane is off; the wing lexicon's owed less its held refusals (never below 0); owed otherwise. The stop reason is set only for span encoding with the lane off |
| `public struct DutyDebtStatus: Sendable, Equatable { owed: Int; payable: Int; stopReason: String?; init(owed:payable:stopReason:) }` (`Brain/DutyDebtStatus.swift`) | `pub struct DutyDebtStatus { pub owed: usize, pub payable: usize, pub stop_reason: Option<String> }`, `Debug, Clone, PartialEq, Eq` (`brain/duty_census/duty_debt_status.rs`, reached as `genius_locus_kit::brain::duty_census::DutyDebtStatus`) | A duty's debt: owed, payable now, and why nothing is payable |
| `public final class ForegroundGate: Sendable` with `init()` (`Brain/ForegroundGate.swift`) | `#[derive(Clone, Default, Debug)] pub struct ForegroundGate` (`brain/foreground_gate.rs`, re-exported at the crate root) | A count of foreground calls in flight and the latest instant one left. Rust clones share one state |
| `public nonisolated let foregroundGate: ForegroundGate` on `GeniusLocusKit` | `pub fn foreground_gate(&self) -> ForegroundGate` on `EstateCoordinator` (`brain/estate_coordinator_foreground_gate.rs`), a clone of the coordinator's own gate | The kit's one gate, per process; a host program's client lanes hold it |
| `public func enter()` | `pub fn enter(&self) -> ForegroundTicket` | A foreground call starts; the gate is busy until it leaves |
| `public func leave()` | dropping the `ForegroundTicket` | The call ends; the last-left time does not move |
| `public func leave(now: Date)` | `ForegroundTicket::leave(self, now_millis: i64)` (`brain/foreground_ticket.rs`); `#[derive(Debug)] pub struct ForegroundTicket`, re-exported at the crate root | The call ends at `now`; the last-left time becomes the later of its own and `now` |
| `public var lastLeftAt: Date?` | `pub fn last_left_millis(&self) -> Option<i64>` (epoch ms) | The latest instant a call left with a time; nil / `None` before any |
| `public var isBusy: Bool` | `pub fn is_busy(&self) -> bool` | True while enters exceed leaves (Swift) or a ticket is held (Rust) |

Rust twin (`rust/src/brain/duty_queue.rs`):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DutyLimits {
    pub fact_extraction_batch: usize,
    pub subject_backfill_batch: usize,
    pub fact_source_lease_seconds: u64,
    pub anomaly_sweep_chests: usize,
    pub chest_rebin_batch: usize,
    pub reference_expansion_limits: ReferenceExpansionLimits,
}
impl Default for DutyLimits { /* 16, 32, 120, 8, 1; render bounds from ProductSettings::default() */ }
impl DutyLimits { pub fn from_settings(settings: &moot_product_identity::settings::ProductSettings) -> Self; }

impl EstateCoordinator {
    pub fn configure_duty_limits(&mut self, handle: &EstateHandle, limits: DutyLimits);
    pub fn duty_limits(&self, handle: &EstateHandle) -> DutyLimits;
    // brain/duty_census.rs
    pub fn duty_batch_ran(&self, handle: &EstateHandle, kind: DutyKind);
    pub fn duty_batch_paid(&self, handle: &EstateHandle, kind: DutyKind, units: usize);
    pub fn duty_census(&self, handle: &EstateHandle) -> Option<DutyCensus>;   // read-only view
    pub fn pay_duty_until_settled(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64)
        -> Result<DutyDrainReport, GeniusLocusKitError>;
    pub fn pay_duty_until_settled_with(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64,
        progress: impl FnMut(&DutyDrainReport)) -> Result<DutyDrainReport, GeniusLocusKitError>;   // waits out lease_held as Swift does
    // pay_duty_until_settled_with is this call with clock None; a Some clock is read for each pass after the first and for the fact-retry wait
    pub fn pay_duty_until_settled_clocked(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64,
        clock: Option<&dyn Fn() -> i64>, progress: impl FnMut(&DutyDrainReport)) -> Result<DutyDrainReport, GeniusLocusKitError>;
    // brain/record_retrain_outcome.rs
    pub fn record_retrain_outcome(&self, handle: &EstateHandle, completed: bool);
    // brain/basis_retrain_began.rs, brain/basis_retrain_ended.rs: a retrain outside reindex_corpus
    pub fn basis_retrain_began(&self, handle: &EstateHandle);
    pub fn basis_retrain_ended(&self, handle: &EstateHandle);
    // brain/retraining_budget.rs: the test seam's override, else the backstops
    pub fn retraining_budget(&self) -> RetrainingBudget;
    // coordinator/recall_generation.rs: 0 before the first bump
    pub fn recall_generation(&self, handle: &EstateHandle) -> u64;
    // brain/duty_queue: the drain's phases; drain_duty composes them ("Duty drain phases" below)
    pub fn claim_duty(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64)
        -> Result<DutyClaim, GeniusLocusKitError>;
    pub fn commit_duty(&mut self, handle: &EstateHandle, output: DutyRunOutput, now_millis: i64)
        -> Result<DutyDrainReport, GeniusLocusKitError>;
    pub fn drain_duty(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64)
        -> Result<DutyDrainReport, GeniusLocusKitError>;
    // brain/estate_coordinator_foreground_gate.rs: a clone of the gate the duty drains yield to
    pub fn foreground_gate(&self) -> ForegroundGate;
}
pub enum DutyClaim { Settled(DutyDrainReport), Work(DutyWork) }
pub struct DutyWork { /* jobs, claim lease, owned estate and queue stores, model phase: private */ }
impl DutyWork {
    pub fn kind(&self) -> DutyKind;
    pub fn run(self, gate: &ForegroundGate) -> DutyRunOutput;   // no coordinator borrow
}
pub struct DutyRunOutput { /* private */ }   // dropped uncommitted: lease released, jobs left in flight
// brain/bounded_retraining.rs: reindex_with_settings_reporting under `budget`; Ok(false) when degraded
pub fn reindex_with_budget_reporting(engine: &CorpusContentEngine, now: i64, budget: &RetrainingBudget,
    progress: &dyn Fn(&corpus_kit::CorpusRetrainingProgress)) -> Result<bool, CorpusKitError>;
```

`DutyDrainReport` carries `refused` and `skippedInadmissible` (Swift
`public var`, default 0) / `refused` and `skipped_inadmissible` (Rust
`pub usize`): set from the drain's batch like `unitsPaid`, from the
subject backfill's `SubjectBackfillReport`, and 0 for every other duty.

Duty batch failures, both ports. A failed batch of span-encode (the batch,
the span debt count, the centroid rebuild), facts-backfill, room-topics,
lattice-score, wing-lexicon, retrain-basis or root-rebuild throws `underlyingEstateFailure`
/ returns `UnderlyingEstateFailure` with reason `duty <wire name>: <step>:
<detail>`; the steps are `span debt`, `centroid rebuild`, `room topics`,
`lattice batch` and `wing lexicon`, and the span-encode batch, facts-backfill,
retrain-basis and root-rebuild have none (`duty <wire name>: <detail>`). Subject-backfill,
fact-extraction, anomaly-sweep and chest-rebin batch failures, and the estate
lookup of a stale handle after a short span-encode batch, pass through as
thrown (a stale handle inside the batch itself is wrapped). The census count
(`countDutyDebt` / `count_duty_debt`) fails the same way, `duty <wire name>:
<step>: <detail>`, with the steps `debt count` (span-encode, subject-backfill),
`centroid debt` (span-encode), `upgrade debt` (fact-extraction), `room topic
debt`, `lattice debt` and `lattice upgrade debt` (lattice-score), `wing
lexicon debt`, `retrain debt` and `root rebuild debt`; so do the enqueue's `pending count`,
`payload` and `send`, and the drain's claim (`drain`), for any duty. The fact
extraction work status, the anomaly-sweep and chest-rebin owed counts, the
HLC stamp (`counterExhausted`, typed) and the estate lookup pass up as
thrown. A census count reached inside the room-topics or wing-lexicon batch
is wrapped twice, its census step inside the batch step. The detail is
the underlying error's text (Rust: its Debug text, except the span-encode
batch's string and the Display text of the lattice batch, `upgrade debt`,
`lattice debt`, `lattice upgrade debt` and `payload`; Swift:
`String(describing:)`), so the inner part differs between the ports. Swift
passes a `CancellationError` through unwrapped.

Duty claims and the resident list, both ports. Every duty claim is made
under the heartbeated stream lease `duty-claim-<kind>` (the queue checkpoint
store's drain lease; a no-op lease on an in-memory queue), held through the
claim, batch and replies (Rust: `claim_duty` holds it until `commit_duty`
returns, or until an uncommitted `DutyWork` or `DutyRunOutput` is dropped;
`claim_duty_jobs` holds it until `complete_duty_job`). A handle not in the registry (closed, never opened on this kit, or
mid-close) throws `estateNotOpen` before any lease, queue, cache or write (Rust
`EstateNotOpen`) in `drainDuty` / `drain_duty`. While another live holder has it, `drainDuty` claims
nothing and reports `jobsRun` 0, `unitsPaid` 0, the debt, and `leaseHeld` /
`lease_held` true, for every kind (Rust: `claim_duty` settles with
`lease_held` true; `claim_duty_jobs` returns an empty claim). A backend with no lease drains without one. Swift `drainDuty` and a failure
after the claim: before the batch, the claimed jobs get no reply, and the next mount's reclaim resets them;
a throw from inside the batch, or from the census mark after it, replies with concerns; a throw from the
count or the open check after the replies leaves them replied to as done. Once per mount of a
durable queue, each duty stream whose claim lease can be taken has its
in-flight jobs reset to new; a stream with a live holder is left alone.
`reclaimStaleDutyJobs(for:)` / `reclaim_stale_duty_jobs` runs the same
lease-aware reclaim and returns the count. `enqueueOwedDuties` /
`enqueue_owed_duties` folds the audit events written since the census cursor,
never counting, then queues every resident duty the census may owe. `DutyKind.residentDuties` /
`DutyKind::RESIDENT` (`[DutyKind; 10]`) ends with the retrain and the root
rebuild. The resident queues the retrain while the census says it is owed
(debt 1 while a basis retrain is owed), and skips it after a degraded retrain
on this open; it queues the root rebuild while its debt (below) is 1. A
completed retrain settles the retrain's census to 0 until a write dirties
it, once this open's census has been counted; before that, the next read
counts it. A retrain that reached a budget pays 0 units and stays owed.
`record_retrain_outcome` / `recordRetrainOutcome(_:completed:)` records a
basis retrain's outcome the way `reindex_corpus` / `reindexCorpus` do, for a
host that runs the retrain outside them (for example without holding the
coordinator lock). That host calls `basis_retrain_began` /
`basisRetrainBegan(_:)` before the retrain, retrains under
`retraining_budget()` / `retrainingBudget()` (Rust: pass it to
`bounded_retraining::reindex_with_budget_reporting`; the type need not be
named), records the outcome, and calls `basis_retrain_ended` /
`basisRetrainEnded(_:)` on every exit. On a handle not in the registry it records no
outcome and changes no census. The entry cursor `basisRetrainBegan` took is dropped on every call. Began and ended each bump the recall
generation (`recall_generation` / `recallGeneration(of:)`, 0 before the first
bump), so one `reindex_corpus` / `reindexCorpus` call raises it by exactly 2.
Completed settles the retrain's census as above and lets the resident queue
the retrain again once owed, except when a census fold ran while the retrain
worked (the census cursor moved since began): the retrain duty is then left
dirty and the next read counts it fresh. Degraded leaves it owed, and the
resident does not queue it again on this open.

Root-rebuild duty, both ports. Swift `DutyKind.rootRebuild` / Rust
`DutyKind::RootRebuild`: wire `root-rebuild`, stream `duty-root-rebuild`;
Rust `DutyKind::ALL` is `[DutyKind; 11]`. On an open with the room-rollup rider,
a fresh count reads `merkle_rollup_pending` directly (1 if set, otherwise 0).
A busy gate returns the held count instead. Without the rider the debt is zero.
A completed pass that clears the meta pays one. A pending burst leaves the
meta set and pays zero. A rollup that lands during recomputation discards the
pass without clearing the meta. Swift also discards the pass if a rollup is
still in flight at the finish.

Swift `package func rebuildPendingRoots(_:now:shouldContinue:) async throws -> RootRebuildFinish`
returns `.cleared`, `.notCleared` or `.discarded`. It passes
`shouldContinue: @Sendable () -> Bool` to `recomputeAllMerkleRootsUntil(now:shouldContinue:)`.
The duty tests `gate.rootRebuildMayContinue` before each chest and room;
offline preparation passes `{ true }`. Rust duty work calls
`recompute_all_merkle_roots_until(now, should_continue)` with the same gate
checks. A stop leaves completed roots in place and does not clear the meta
(Swift `.discarded`, Rust `DutyPaid { gave_way: true, .. }`). Rust's inline
`pub fn rebuild_pending_roots(&self, handle: &EstateHandle, now_millis: i64) ->
Result<bool, GeniusLocusKitError>` runs without the duty gate and returns true
only when it clears the meta. `GLKMigrationCatalog.prepare(offlineUpgrade:
true)` and Rust `run_offline_migration_chain` rebuild pending roots in line on
each successful return.

Duty drain phases (Rust). `drain_duty` is `claim_duty`, then `DutyWork::run`
against the coordinator's own foreground gate, then `commit_duty`. A host that
keeps the coordinator behind its own lock calls the three itself and runs the
middle one unlocked, passing the gate from `foreground_gate()`.
`claim_duty` throws `EstateNotOpen` for a handle not in the registry before
any lease or queue is taken. A claim that `duty_entry_stand_down` stands down
(busy gate, 30 s quiet or 600 s waiting, back-off on an unchanged estate, span
lane off, no runnable extraction) settles before the lease; a claim lease
another live holder has settles with `lease_held`; an empty claim settles as a
drain that ran nothing. Each returns `DutyClaim::Settled(report)`. Claimed jobs
return as `DutyClaim::Work(DutyWork)`, which owns the jobs, the claim lease and
what the model phase needs, and borrows no coordinator. `DutyWork::run` runs
the model phase of every duty that has one: span-encode, fact-extraction,
subject-backfill, retrain-basis, root-rebuild, facts-backfill, anomaly-sweep,
room-topics, wing-lexicon, chest-rebin and lattice-score; `commit_duty` writes
each outcome under the coordinator. Status: on develop only span-encode,
fact-extraction, subject-backfill, retrain-basis and root-rebuild run in
`DutyWork::run`, and the other duties' batches run in `commit_duty`; the rest
move with GeniusLocusKit's duty-model-phases change (GENIUSLOCUSKIT_SPEC, Duty
phases). If the gate is busy when model work starts, retrain-basis releases its
jobs unpaid at commit (`jobs_run` 0), fact-extraction returns zero units without
the flag, and every other kind returns `DutyPaid` with `gave_way: true` and zero
units. These
jobs are replied done, not released. A batch error replies with concerns and
is returned. A stale handle at commit throws
`EstateNotOpen` and leaves the jobs in flight for the next mount's reclaim. The
claim lease is released when `commit_duty` returns, or when a `DutyWork` or
`DutyRunOutput` is dropped uncommitted, which also leaves its jobs in flight.
Each phase runs with the estate and queue checkpoints deferred. Both ports
(`drainDuty` / `settle_duty_drain`) report held debt while the gate is busy
and read debt normally otherwise. A drain with jobs run settles calm only if
it did not give way and either paid units or found the gate free at settlement.
A root rebuild stopped by the gate or discarded by a rollup pays nothing,
takes no back-off and leaves the pending work for the owed-duty queue step.

Retrain-basis never requeues itself. For other duties a pass that gave way
requests a direct queue send if it made progress or is span-encode, even if
no drawer finished. The send bypasses the calm and debt checks. Otherwise,
with the gate free, progress and remaining debt trigger normal enqueue.
A pass without progress stops unless it is a span-encode give-way.

`enqueueDuty(_:in:now:)` / `enqueue_duty` refuses `retrainBasis` with
`GeniusLocusKitError.retrainBasisReasonRequired` /
`GeniusLocusKitError::RetrainBasisReasonRequired` ("a basis retrain is queued
only with a reason") before any other check, and queues nothing; the basis
retrain is queued only through `enqueueRetrainBasis` / `enqueue_retrain_basis`
(next paragraph). For every other kind it returns true only when it sends a
job. It returns false for a busy gate (before counting), an already queued or
pending job, a disabled span-encode lane or fact extraction with no runnable
source. Finding a pending job marks the kind queued. All kinds except
`factsBackfill` also return false if calm blocks the job or no debt is owed.

`enqueueRetrainBasis(reason:in:now:)` / `enqueue_retrain_basis(&self, handle,
reason, now_millis) -> Result<bool, GeniusLocusKitError>` queues the basis
retrain, one per estate. A handle not in the registry throws `estateNotOpen` /
`EstateNotOpen`. Otherwise it keeps `reason` for the next retrain claim even
when it sends nothing (`vocabularyDrift` wins over `censusDebt`), and returns
false, sending nothing, when the foreground gate is busy or a retrain is
already queued; otherwise it sends the job and returns true.
`RetrainBasisReason` (Swift `censusDebt`, `vocabularyDrift`; Rust
`CensusDebt`, `VocabularyDrift`): `censusDebt` retrains only while the duty
census owes one; `vocabularyDrift` always retrains. Callers: the finisher
(`mootx01 drain`, `censusDebt`), `requestRetrainIfResident` /
`request_retrain_if_resident` and the owed-duty queue step (`censusDebt`), and
NeuronKit's governor (the reason it holds). The drain report carries
`retrainOutcome` / `retrain_outcome`, a `DutyRetrainOutcome` (Swift
`completed`, `degraded`, `noRetrainRan`; Rust `Completed`, `Degraded`,
`NoRetrainRan`, the default): `completed` when the last retrain that ran
finished, `degraded` when a budget stopped it, `noRetrainRan` when no
retrain ran; a settle total keeps the last pass that ran a retrain.

Rust only: `drain_duty_split<T>(coord: &Mutex<EstateCoordinator>, gate:
&ForegroundGate, handle, kind, now_millis, after: impl FnOnce(&EstateCoordinator,
&DutyDrainReport) -> T) -> Option<Result<(DutyDrainReport, T),
GeniusLocusKitError>>` (`brain::duty_queue`) drains one batch of `kind`: it
claims under the coordinator lock, runs the work with the lock released while
giving way to `gate`, and commits under the lock. `after` reads the report
under the lock that settled or committed it and is not called on an error. A
close before the claim or during the run returns `EstateNotOpen`; a poisoned
lock returns `None`. Callers: NeuronKit's governor retrain duty, AriaMcpKit's
duty drain (`duty_drain_body.rs`) and dream runner (`pay_dream_duties.rs`,
`pay_model_batches.rs`). Swift has no twin; Swift hosts call `drainDuty`. Tests: Swift `RetrainBasisReasonTests` (`enqueueRetrainBasisReasonsDetermineDrain`,
`enqueueDutyRequiresRetrainBasisReason`); Rust `retrain_basis_reason_tests.rs`
(`retrain_basis_reason_rows`, `retrain_basis_enqueue_duty_is_refused`),
`retrain_outcome_tests.rs` (`drain_duty_reports_the_retrain_outcome`), and
`drain_duty_split_tests.rs` (`drain_duty_split_pays_and_reads_the_report_under_the_lock`,
`drain_duty_split_refuses_a_closed_estate`,
`drain_duty_split_uses_the_callers_gate_and_rejects_poison`).

`enqueueDuty` / `drainDuty` and their Rust twins read the installed limits;
the signature of neither changes. The span-encode batch stays an estate
manifest value. The resident's Signal 14 cadence is a host value
(`FactExtractionSignal.spec(cadenceSeconds:factExtractionCycle:)` /
`FactExtractionSignal::spec_with_cadence`), default 300 s; `AriaResident.ResidentConfig`
carries `factExtractionCadenceSeconds` and `dutyLimits`. See
[lifecycle contract](GENIUSLOCUSKIT_SPEC.md#-duty_lifecycle--two-kinds-of-work-one-coordinator-one-finisher).

## Chest surface (ADR-026, spec § CHESTS)

Swift (`Brain/ChestRebin.swift`, `Brain/AnomalyContainer.swift`, `Brain/DutyKind.swift`, `Brain/GeniusLocusKit+anomalyFlagSweep.swift`, `Brain/GeniusLocusKit+runAnomalySweepBatch.swift`, `Brain/GeniusLocusKit+anomalySweepOwedContainers.swift`, `Brain/GeniusLocusKit+markAnomalySweepContainerDirty.swift`):

```swift
public extension DutyKind { static let chestRebin: DutyKind }   // wire "chest-rebin", stream "duty-chest-rebin"

/// One unit of the anomaly sweep: a container (a chest, or a room holding drawers directly) and its room.
public struct AnomalyContainer: Sendable, Equatable, Hashable {
    public let nodeId: String; public let wing: String; public let room: String
}

public extension GeniusLocusKit {
    /// The rooms owed a re-bin: any container at or above `ChestPlacement.capacity`.
    func chestRebinOwedRooms(_ handle: EstateHandle) async throws -> [(wing: String, room: String)]?
    /// One re-bin batch: `limits.chestRebinBatch` owed rooms, each `Estate.rebinRoom` whole, retired
    /// roster rows deleted, standing containers marked owed. Returns rooms re-binned.
    func runChestRebinBatch(_ handle: EstateHandle, limit: Int, now: Date) async throws -> Int
    /// The whole-estate form: every container rescored whole, every roster replaced.
    func anomalyFlagSweep(handle: EstateHandle, threshold: Float32 = GeniusLocusKit.anomalySweepDefaultThreshold, now: Date) async throws -> Int
}

extension GeniusLocusKit {
    func anomalySweepOwedContainers(_ handle: EstateHandle, now: Date) async throws -> [AnomalyContainer]?
    /// Mark one container owed, keeping its roster (called by `reanchor` for both ends of a move).
    func markAnomalySweepContainerDirty(_ container: AnomalyContainer, for handle: EstateHandle, now: Date) async throws
    /// One anomaly batch: up to `limit` owed containers scored against their rosters; the pairwise
    /// work runs in a detached task with the actor suspended. Returns containers scored.
    func runAnomalySweepBatch(_ handle: EstateHandle, limit: Int, now: Date) async throws -> Int
}

// The sweep quantises with SubstrateML: CohesionRoster.quantise(ShingleSimilarity.similarity(a, b)),
// round(jaccard × 2^24); CohesionRoster (add / remove / flags) holds the per-container sums.
```

Both ports distinguish an interrupted listing (`nil` / `None`) from a completed
empty list. Chest re-bin checks before each room. The anomaly sweep checks
before each container in the audit fold and each room in the initial listing.
Only finished pages advance the cursor and contribute to the retained owed set;
an interrupted initial listing contributes no partial list.

A chest re-bin batch (`runChestRebinBatch` / `run_chest_rebin_batch`) that fails
partway pays no scope and owes no container for the anomaly sweep; rooms it has
already re-binned stay re-binned, and their containers' roster rows stay marked
dirty, so the next sweep listing owes them. In an anomaly sweep batch, scored
containers leave the owed set only after the whole batch has scored; a scoring
error leaves the owed set as it was. Status: both are in GeniusLocusKit's
duty-model-phases change.

No pre-image is written: no verb rewrites a drawer's content in place
(spec § CHESTS "No pre-image").

Chest leverage (ADR-027): `contradictionCandidatePairs` /
`contradiction_candidate_pairs` mine lane 3 (each probe's container-mates)
when `chest_contradiction_candidates` reads `on`. The unionBest MMR and the
hybrid-recall MMR take a container term first when chest-aware diversity is
in force: the recall request carries `chestDiversity: Bool?` (Rust
`chest_diversity: Option<bool>`), `nil` meaning "read
`chest_recall_diversity`", and the ARIA door sets it from the
`chest_diversity` modifier.

Rust twin (`rust/src/brain/anomaly_flag_sweep.rs`, `rust/src/brain/chest_rebin.rs`): `DutyKind::ChestRebin`;
`AnomalyContainer { node_id, wing, room }`;
`EstateCoordinator::{chest_rebin_owed_rooms(&self, handle) -> Result<Option<Vec<(String, String)>>, _>,
run_chest_rebin_batch(&self, handle, limit, now_millis) -> Result<usize, _>,
anomaly_sweep_owed_containers(&self, handle, now) -> Result<Option<Vec<AnomalyContainer>>, _>,
anomaly_sweep_prepare(&self, handle, limit, now) -> Result<AnomalySweepWork, _>,
anomaly_sweep_settle(&self, handle, &[AnomalyContainer], now) -> Result<usize, _>,
run_anomaly_sweep_batch(&self, handle, limit, now) -> Result<usize, _>}`;
`anomaly_flag_sweep::anomaly_sweep_score(&AnomalySweepWork, now) -> Result<Vec<AnomalyContainer>, _>` (free fn, no coordinator;
`AnomalySweepWork { estate, checkpoints, containers }`); `anomaly_flag_sweep::score_container(...)`;
`substrate_ml::cohesion_roster::CohesionRoster::quantise(shingle_similarity::similarity_sets(a, b))`.

## Fact vectors and fact reads (4.17.0)

GENIUSLOCUSKIT_SPEC § FACT_VECTORS.

**Swift** (`Verbs/GeniusLocusKit+factsNearest.swift` and the fact-vector read files beside it in `Verbs/`):

```swift
public enum FactProbe: Sendable, Equatable {
    case text(String)
    case vector([Float])
}
public enum FactHalf: String, Sendable, Equatable, Codable {
    case subject, body
}
public struct FactVectorMatch: Sendable, Equatable, Codable {
    public let factID, subject, predicate, object, sourceDrawerID: String
    public let score: Float
    public let half: FactHalf
}
public struct FactMemoryMatch: Sendable, Equatable, Codable {
    public let drawerID: String
    public let score: Float
    public let half: FactHalf
    public let spanIndex: UInt32
}
public struct FactLexicalMatch: Sendable, Equatable, Codable {
    public let factID, sourceDrawerID: String
    public let score: Double
}

public extension GeniusLocusKit {
    func factsNearest(_ handle: EstateHandle, probe: FactProbe, limit: Int) async throws -> [FactVectorMatch]
    func factsMatchingText(_ handle: EstateHandle, text: String, limit: Int) async throws -> [FactLexicalMatch]
    // now is passed to the drawer recall; these reads stamp no row with it.
    func memoriesForFact(_ handle: EstateHandle, factID: String, limit: Int, now: Date = Date()) async throws -> [FactMemoryMatch]
    // Batch form (4.18.0): one drawer pass for every fact; keyed by fact id,
    // each value what memoriesForFact returns for it; absent = not visible
    // or no rows under the active model. `now` is the caller's instant
    // (SPEC I-8), passed to the drawer recall; these reads stamp no row with it.
    func memoriesForFacts(_ handle: EstateHandle, factIDs: [String], limit: Int, now: Date) async throws -> [String: [FactMemoryMatch]]
    // Clockless form: reads the clock once and calls the `now:` form. It serves
    // CognitionKit's RecipeEstateReads requirement until that requirement takes
    // `now`, and is removed then. GLK code calls the `now:` form.
    func memoriesForFacts(_ handle: EstateHandle, factIDs: [String], limit: Int) async throws -> [String: [FactMemoryMatch]]
    func factsForMemory(_ handle: EstateHandle, drawerID: String, limit: Int, now: Date = Date()) async throws -> [FactVectorMatch]
    func factsLikeFact(_ handle: EstateHandle, factID: String, limit: Int) async throws -> [FactVectorMatch]
}

// The fact pass that ends the reindex and every import tail: sweeps retired
// facts still holding vectors, then encodes every owed fact in id order.
// Returns the number of facts whose vectors were written. Called by
// VaultKit's palace import. A handle not in the registry throws `estateNotOpen`
// (Rust `EstateNotOpen`) before anything is read, loaded or written.
extension GeniusLocusKit {
    public func encodeOwedFactVectors(_ handle: EstateHandle, now: Date) async throws -> Int
}

// DrainStatus -- the lane name is the recall signal id
public static let factVectorsName = "facts.vectors"

// RecallShape.SignalKey -- stage switch for the facts.vectors signal;
// no budget slice, not in `all`, default weight 1.0. No recall stage reads
// it yet: its consumer is the recall signal registry, which is not built.
public static let facts = "signal:facts"
```

**Rust:** `FactProbe::{Text(String), Vector(Vec<f32>)}`,
`FactHalf::{Subject, Body}` (serialised `"subject"` / `"body"`),
`FactVectorMatch { fact_id, subject, predicate, object, source_drawer_id:
String, score: f32, half: FactHalf }`, `FactMemoryMatch { drawer_id: String,
score: f32, half: FactHalf, span_index: u32 }`, `FactLexicalMatch { fact_id,
source_drawer_id: String, score: f64 }`; coordinator methods
`facts_nearest(handle, probe, limit)`, `facts_matching_text(handle, text,
limit)`, `memories_for_fact(handle, fact_id, limit)`,
`memories_for_facts(handle, fact_ids: &[&str], limit) ->
HashMap<String, Vec<FactMemoryMatch>>` (4.18.0, the batch form),
`facts_for_memory(handle, drawer_id, limit)`, `facts_like_fact(handle,
fact_id, limit)`, each returning `Result<_, GeniusLocusKitError>`; the three
reads that take an instant in Swift have public `_at` forms taking `now: i64`
(epoch milliseconds): `facts_for_memory_at(handle, drawer_id, limit, now)`,
`memories_for_facts_at(handle, fact_ids, limit, now)` and
`memories_for_fact_at(handle, fact_id, limit, now)`; the composed-recall fact column likewise has `score_units_fact_at(handle, units, query, aggregate, now)`, and the duty census has `duty_debt_at(handle, kind, now_millis)`; the clockless forms of
`facts_for_memory`, `memories_for_facts`, `memories_for_fact` and `score_units_fact` read the clock once and delegate;
`DrainStatus::FACT_VECTORS_NAME = "facts.vectors"`;
`RecallShape::SIGNAL_FACTS = "signal:facts"`. The fact-vector writes on the
coordinator: `FactVectorBatchResult { encoded, reclaimed, failed: usize, gave_way: bool }`
(Swift `gaveWay`, default `false`; `true` when the batch stopped at a
`ForegroundGate` check with owed facts left unpaid; ADR 0255),
`run_fact_vector_batch(handle, encoder: Option<&dyn SpanEncoder>, store:
&VectorStore, limit, now) -> Result<FactVectorBatchResult, _>`,
`encode_owed_fact_vectors(&mut self, handle, now) -> Result<usize, _>` (the
reindex and import-tail fact pass) and its paged steps for a caller that
shares the coordinator behind a lock:
`prepare_fact_vector_pass(&mut self, handle) -> Result<(), _>`,
`sweep_retired_fact_vector_page(&self, handle, after_fact_id: Option<&str>)
-> Result<RetiredFactSweepPage, _>` with `RetiredFactSweepPage { reclaimed:
usize, next_cursor: Option<String> }` (`None` = every retired holder is
walked),
`encode_owed_fact_vector_page(&self, handle, after_fact_id: Option<&str>,
now) -> Result<FactVectorPage, _>` with `FactVectorPage { encoded: usize,
next_cursor: Option<String> }` (`None` = the debt is walked); the
background import-tail fact pass the coordinator keeps (twin of the Swift
kit's internal `factVectorPasses` / `factVectorPassTask(for:)`):
`FactVectorPass { serial: u64, span: DerivedRebuildSpanToken, thread:
Option<JoinHandle<()>>, rerun: bool }`,
`begin_fact_vector_pass(&self, handle) -> Option<u64>` (registers a pass and
opens its derived-rebuild span, returning its serial; `None` when one runs,
which is marked to rerun), `attach_fact_vector_pass_thread(&self, handle,
serial, thread: JoinHandle<()>)`, `fact_vector_pass_should_rerun(&self,
handle, serial) -> bool` (after each walk: `true` = walk again; `false`
ends the pass, dropping its entry and closing its span when the serial is
still current), `take_fact_vector_pass_thread(&self, handle) ->
Option<JoinHandle<()>>` (to join the running pass),
`fact_vector_pass_is_current(&self, handle, serial) -> bool` (read by the
pass before each page of the sweep and of the encode; `false` once `close` dropped the entry, so the pass
ends); and `run_span_encode_batch_with(handle, encoder: Option<&dyn
SpanEncoder>, store: &Arc<VectorStore>, limit, now_millis) -> Result<i64,
String>` (twin of Swift `runSpanEncodeBatch(handle:encoder:store:limit:now:)`;
`run_span_encode_batch(handle, now_millis)` resolves the bulk lane's encoder
(`span_encoder_for_lane`), the store and `encoder_batch` and calls it; it builds
`pub struct EstateSpanContext<'a> { pub estate: &'a Estate, pub now_millis: i64 }`,
whose `now_millis` is the instant (epoch ms) that stamps every bit-27 mark in the batch;
nothing outside GLK builds it). A lane-fatal error stops further encoding;
completed drawer writes stand and unencoded drawers and facts stay owed.
Both ports watch the supplied encoder (`runSpanEncodeBatch(handle:encoder:store:limit:now:)` /
`run_span_encode_batch_with`), so a lane-fatal error makes the lane dead.
Neither starts a new encode on a dead lane. The paged fact pass (`encode_owed_fact_vector_page`, and so
`encode_owed_fact_vectors` and `end_deferred_fact_vectors`) also uses its
encoder watched: a lane-fatal error ends the pass with the facts it did not
pay owed. The three paged steps are Rust only (Swift has no paged fact-pass verbs). Each
refuses a handle not in the registry (closed, never opened, or mid-close) with `Err(EstateNotOpen)` before any read
or write. An open estate with no vector store, no encoder, or a dead lane keeps its empty page. Module
`genius_locus_kit::fact_vectors`, re-exported at the crate root.

Behaviour changes on existing surface, both ports:

- `captureKGFact` / `add_kg_fact_with_id_origin_and_extraction` (every Rust
  `add_kg_fact*` entry point delegates to it) writes the new fact's two span vectors
  and sets its bit 14 when a span encoder and vector store are registered;
  never fails because of vectors. The returned `KGFact` is the row as
  inserted (bit 14 clear); read the store for the indexing state.
- `retireKGFact` / `withdraw_kg_fact` deletes the fact's span vectors under
  every encoder lane after the withdrawal commits and clears bit 14; a
  failed delete is logged, not thrown.
- `runSpanEncodeBatch` / `run_span_encode_batch` returns drawers encoded +
  facts encoded + retired facts reclaimed. A busy gate stops drawer encoding
  at a group boundary or between fallback drawers. Completed writes stand.
  The retired-fact sweep and fact encoding each skip work if the gate is busy
  at their check. Swift checks the sweep after drawer encoding; Rust prepares
  the sweep before drawer encoding. Fact encoding checks the gate before its
  batch encode, before each 8th per-fact encode and before each write chunk
  of 8 facts, the first included; facts not reached stay owed (ADR 0255).
  The reindex and import fact passes take no gate.
- `reindexMissing` / AriaMcpKit `run_reindex_responsive` (the Rust reindex
  driver) runs the fact pass after the drawer pass; the return value is
  still the drawer count. The Rust driver runs it paged, the coordinator
  lock taken once per page.
- Every import tail ends with the fact pass: `reindexMissingDeferred` on its
  early exits too, the palace import (`encodeOwedFactVectors`), the Rust
  vault import (`encode_owed_fact_vectors`) and the Rust JSON import below
  the reindex cap.
- Swift `beginDeferredFactVectors(_:) throws` and Rust
  `begin_deferred_fact_vectors(&self, handle) -> Result<(), GeniusLocusKitError>` refuse a handle not in the registry
  with `estateNotOpen` / `EstateNotOpen` before the deferral depth is read or written. `endDeferredFactVectors` /
  `end_deferred_fact_vectors` refuse the same way before the depth is read. A nested close only decrements the
  depth. An outermost close on a quiesced or draining estate closes the deferral and returns `0` / `Ok(0)`: it reads
  no debt page, calls no encoder and leaves the facts owed. It does not throw, because the import callers' error
  paths pass the close's error on and would replace the import's own `estateQuiesced`. Status: in GeniusLocusKit's
  change, not yet on develop.
- The span-encode duty's fact batch reads after a per-estate cursor, so a
  fact that always fails cannot starve the facts behind it.
- `factsMatchingText` / `facts_matching_text` indexes the whole fact
  (`subject + " " + predicate + " " + object`) for a fact whose search
  projection is empty.
- `drainStatuses` / `drain_statuses_at` adds the `facts.vectors` lane after
  `span_encode`, under the same condition.

## Estate format 1.15 and template bits (ADR-037)

**Swift:**

```swift
extension EstateFormatVersion {
    public static let v1_15: EstateFormatVersion
}
// target GLKMigrationV1_14ToV1_15, trait MigrationV1_14ToV1_15 (every floor, default on); trait MigrationFloor1_14
public enum TemplateMaskMigration {
    public enum Error: Swift.Error, Sendable { case unsupportedFormat(EstateFormatVersion?) }
    package static func run(storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date) async throws
}
package extension GeniusLocusKit {
    func runTemplateMaskMigration(handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date) async throws
}
public enum GeniusLocusKitSchema {
    public static var preTemplateMaskEstateSchemaDeclaration: SchemaDeclaration   // frozen 1.14 composite, from the frozen 1.15 one
}
public enum GeniusLocusKitError {
    case templateLibraryRefused(FactTemplateLibraryError)   // activateFactExtractor refusal
}
```

**Rust:**

```rust
impl EstateFormatVersion { pub const V1_15: Self; }
// genius_locus_kit_migrations, feature migration-v1-14-to-v1-15 (every floor, default); feature migration-floor-1-14
pub fn migrate_template_mask(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, now_millis: i64)
    -> Result<(), TemplateMaskMigrationError>;
pub enum TemplateMaskMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted), UnsupportedFormat(Option<EstateFormatVersion>), Storage(String),
}   // From<SchemaUpgradeNotAdmitted>; Display: the refusal's text, the storage reason, or "unsupportedFormat(<found>)" / "unsupportedFormat(nil)"
pub fn hydration::pre_template_mask_composite_schema() -> SchemaDeclaration;   // frozen 1.14 composite
pub enum GeniusLocusKitError { TemplateLibraryRefused(FactTemplateLibraryError), /* ... */ }
```

Both ports check the admission first (`requireSchemaUpgradeAdmission` /
`require_schema_upgrade_admission`): with no `SchemaUpgradeAdmission` the
migration refuses with `SchemaUpgradeNotAdmitted` (Rust wrapped as
`NotAdmitted`) before it reads the stamp, and writes nothing. The admission is then
handed to LocusKit's schema climb to 22 and to the historical composite
record. A 1.15 stamp is a no-op; any stamp other than 1.14, or a LocusKit
schema below 21, is `unsupportedFormat` / `UnsupportedFormat`. The compiled
chain (`runCompiledChain` / `run_compiled_chain`) passes its admission to this
capsule.

`activateFactExtractor` / `activate_fact_extractor` keeps its signature. It
throws / returns `templateLibraryRefused` before any registry write when the
bits of the extractor's `templateLibrary` contradict the estate's recorded
bits, and records the library's table on the activated recipe otherwise.

## Estate format 1.16 and the per-result quality rank

**Swift:**

```swift
extension EstateFormatVersion {
    public static let v1_16: EstateFormatVersion
}
// target GLKMigrationV1_15ToV1_16, trait MigrationV1_15ToV1_16 (every floor, default on); trait MigrationFloor1_15
public enum DerivationQualityRankMigration {
    public enum Error: Swift.Error, Sendable { case unsupportedFormat(EstateFormatVersion?) }
    public static func run(storage: any Storage, now: Date) async throws
}
public extension GeniusLocusKit {
    func runDerivationQualityRankMigration(handle: EstateHandle, now: Date) async throws
}
public enum GeniusLocusKitSchema {
    public static var preQualityRankEstateSchemaDeclaration: SchemaDeclaration   // frozen 1.15 composite
}
// GeniusLocusKitMigrations (no trait; not a format capsule)
public struct DerivationQualityRankBackfillReport: Sendable, Equatable {
    public var examined, backfilled, current, missing: Int
}
public enum DerivationQualityRankBackfill {
    public static func run(storage: any Storage) async throws -> DerivationQualityRankBackfillReport
}
public extension GLKMigrationCatalog {
    static func backfillDerivationQualityRanks(kit: GeniusLocusKit, handle: EstateHandle) async throws
        -> DerivationQualityRankBackfillReport
}
// GeniusLocusKitMigrations, the stored outcome spelling (4.39.0; no trait)
public struct DerivationOutcomeSpellingReport: Sendable, Equatable { public var results, acceptances: Int }
public enum DerivationOutcomeSpellingBackfill {
    public static let rewrites: [(from: String, to: DerivationOutcome)]   // the three camelCase spellings
    public static func run(storage: any Storage) async throws -> DerivationOutcomeSpellingReport
}
public extension GLKMigrationCatalog {
    static func normalizeDerivationOutcomeSpellings(kit: GeniusLocusKit, handle: EstateHandle) async throws
        -> DerivationOutcomeSpellingReport
}
```

**Rust:**

```rust
impl EstateFormatVersion { pub const V1_16: Self; }
// genius_locus_kit_migrations, feature migration-v1-15-to-v1-16 (every floor, default); feature migration-floor-1-15
pub fn migrate_derivation_quality_rank(storage: Arc<dyn Storage>, now_millis: i64)
    -> Result<(), DerivationQualityRankMigrationError>;
pub enum DerivationQualityRankMigrationError { UnsupportedFormat(Option<EstateFormatVersion>), Storage(String) }
pub fn hydration::pre_quality_rank_composite_schema() -> SchemaDeclaration;   // frozen 1.15 composite
// genius_locus_kit_migrations (no feature; not a format capsule)
pub struct DerivationQualityRankBackfillReport { pub examined: usize, pub backfilled: usize,
    pub current: usize, pub missing: usize }
pub enum DerivationQualityRankBackfillError { Storage(String) }
pub fn backfill_derivation_quality_ranks(storage: Arc<dyn Storage>)
    -> Result<DerivationQualityRankBackfillReport, DerivationQualityRankBackfillError>;
// genius_locus_kit_migrations, the stored outcome spelling (4.39.0; no feature)
pub const DERIVATION_OUTCOME_REWRITES: [(&str, DerivationOutcome); 3];
pub struct DerivationOutcomeSpellingReport { pub results: usize, pub acceptances: usize }
pub enum DerivationOutcomeSpellingError { Storage(String) }
pub fn stored_outcome_spelling(outcome: DerivationOutcome) -> String;
pub fn normalize_derivation_outcome_spellings(storage: Arc<dyn Storage>)
    -> Result<DerivationOutcomeSpellingReport, DerivationOutcomeSpellingError>;
// genius_locus_kit_migrations, typed fact identity re-derivation (4.64.0; no feature; Rust only)
pub fn retired_typed_target_policy_revision() -> String;   // "fact-catalog-v1:<digest>:qualified-exclusions-v3"
pub struct TypedFactRederiveReport { pub examined: usize, pub marked: usize, pub already_owed: usize,
    pub current: usize, pub incomplete: usize, pub superseded: usize }
pub enum TypedFactRederiveError { Storage(String) }
pub fn rederive_retired_typed_fact_results(storage: Arc<dyn Storage>)
    -> Result<TypedFactRederiveReport, TypedFactRederiveError>;
```

The typed fact re-derivation clears operational bit 28 on each source whose
accepted typed fact result a Rust build before this interface's 4.64.0 (2026-10-06) filed under the retired
revision, when that result is complete (an accepted partial publication is left)
and for the source's current content and kind, no pointer under the current
revision (the source id in any spelling) names a stored result, and bit 29 is clear. The
fact-extraction duty then extracts the source again under
`fact-catalog-v1:<digest>:partial-facts-v1`, the revision both ports file. It
writes nothing else, and a second pass marks nothing. `mootx01 upgrade` runs it
in the rank backfill's step, after the outcome spellings and before the cursor
rewind. Swift never filed the retired revision and has no twin
(GENIUSLOCUSKIT_SPEC § Exclusion reasons, across ports).

The spelling pass rewrites `derivation_results.outcome` and
`derivation_acceptance.outcome` from `completeWithResults`, `completeEmpty` or
`filteredNegative` to the stored snake_case name; `mootx01 upgrade` runs it in
the rank backfill's step, after the ranks (GENIUSLOCUSKIT_SPEC § Stored outcome
spelling).

`DerivationStore.schemaDeclaration` / `schema_declaration()` is version 2:
`derivation_results` gains the nullable integer `quality_rank`, added by the
v1 → v2 migration step. `DerivationTransferTables` excludes the column from
sync. The capsule refuses a stamp other than 1.15 or 1.16. The backfill gives
each result an acceptance pointer names that pointer's rank; it is idempotent,
does nothing before derivations v2, and `mootx01 upgrade` runs it on every
invocation, after vector reclaim and before canonical payload convergence
(GENIUSLOCUSKIT_SPEC § Estate format 1.16).

## Estate format 1.17 and the grant wire-form hop

**Swift:**

```swift
extension EstateFormatVersion {
    public static let v1_17: EstateFormatVersion   // the stamp this hop writes; not current since 1.18
}
// target GLKMigrationV1_16ToV1_17, trait MigrationV1_16ToV1_17 (every floor, default on); trait MigrationFloor1_16
public enum GrantWireFormMigration {
    public enum Error: Swift.Error, Sendable, Equatable { case unsupportedFormat(EstateFormatVersion?) }
    public struct Report: Sendable, Equatable {
        public let converted: Int             // rows rewritten from a legacy form
        public let unreadableIDs: [String]    // ids of rows the hop cannot convert, left untouched
    }
    @discardableResult
    public static func run(storage: any Storage, now: Date) async throws -> Report
    package static func convertedScope(_ text: String) -> String?
    package static func convertedLifetime(_ text: String) -> String?
}
public extension GeniusLocusKit {
    @discardableResult
    func runGrantWireFormMigration(handle: EstateHandle, now: Date) async throws -> GrantWireFormMigration.Report
}
```

**Rust:**

```rust
impl EstateFormatVersion { pub const V1_17: Self; /* not CURRENT since 1.18 */ }
// genius_locus_kit_migrations, feature migration-v1-16-to-v1-17 (every floor, default); feature migration-floor-1-16
pub fn migrate_grant_wire_form(storage: Arc<dyn Storage>, now_millis: i64)
    -> Result<GrantWireFormMigrationReport, GrantWireFormMigrationError>;
pub struct GrantWireFormMigrationReport { pub converted: usize, pub unreadable_ids: Vec<String> }
pub enum GrantWireFormMigrationError { UnsupportedFormat(Option<EstateFormatVersion>), Storage(String) }
pub fn converted_scope(text: &str) -> Option<String>;
pub fn converted_lifetime(text: &str) -> Option<String>;
```

The hop rewrites every grants row whose `scope_json` or `lifetime_json` holds
the pre-1.17 Swift form or the pre-1.17 Rust form into the type-tagged form
(GENIUSLOCUSKIT_SPEC § Estate format 1.17, I-9d), stamps 1.17 last and refuses
a stamp other than 1.16 or 1.17. `convertedScope` / `converted_scope` and
`convertedLifetime` / `converted_lifetime` return the new-form text for a
column: the text itself when it is already the new form, the conversion of a
legacy form, or `nil` / `None` for text in neither form.
`GLKMigrationCatalog.prepare` with `offlineUpgrade: true` and
`run_offline_migration_chain` run it (upgrade only, R-287), for a stamp below
1.17, after the 1.15 → 1.16 capsule (run only for a stamp below 1.16); the
1.17 → 1.18 hop follows it. The ordinary `run_migration_chain` refuses every
stamp below current with `MigrationRequired`, cause `FormatStamp` (ADR 0204). The hop changes no signed
instant and re-signs nothing.

The chain carries the hop's `unreadableIDs` / `unreadable_ids` out in its
result, so `mootx01 upgrade` can name the grants to re-issue. The list is
empty when the hop did not run (a current estate, or a new one given the current
layout by `createCurrentLayout` / `create_current_layout`) or every row converted.

```swift
// GeniusLocusKitMigrations
public struct GLKMigrationPreparation: Sendable, Equatable {
    public let format: EstateFormatVersion
    public let migrated: Bool
    public let migrationState: String?
    public let grantUnreadableIDs: [String]   // the hop's unreadableIDs; [] when it did not run
    public let currentVerdict: CurrentFormatVerdict?   // set only when prepare admits the estate as current (ADR 0249)
    public init(format: EstateFormatVersion, migrated: Bool, migrationState: String?,
                grantUnreadableIDs: [String] = [], currentVerdict: CurrentFormatVerdict? = nil)
}
// GLKMigrationCatalog.prepare(kit:handle:now:offlineUpgrade:) -> GLKMigrationPreparation
//   refuses an unstamped estate with .migrationRequired, nothing written
// GLKMigrationCatalog.createCurrentLayout(kit:handle:newDatabase:now:) -> GLKMigrationPreparation
//   the creation entry; refuses a stamped estate with .notNewDatabase(found:), then a
//   token minted for another database with .tokenForAnotherDatabase; returns no currentVerdict
```

```rust
// genius_locus_kit_migrations
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationChainReport {
    pub grant_unreadable_ids: Vec<String>,                  // empty when the hop did not run
    pub current_verdict: Option<CurrentFormatVerdict>,      // Some only on a current admission; Default None (ADR 0249)
}
pub trait MigrationChainExt {
    fn run_migration_chain(&mut self, handle: &EstateHandle, now_millis: i64,
        models: Vec<EmbeddingModelConfig>) -> Result<MigrationChainReport, MigrationChainError>;
    fn run_offline_migration_chain(&mut self, handle: &EstateHandle, now_millis: i64,
        models: Vec<EmbeddingModelConfig>) -> Result<MigrationChainReport, MigrationChainError>;
    fn create_current_layout(&mut self, handle: &EstateHandle, new_database: NewEstateDatabase,
        now_millis: i64) -> Result<MigrationChainReport, MigrationChainError>;
}
// Both chain entries refuse an unstamped estate with MigrationRequired, nothing written;
// create_current_layout refuses a stamped one with NotNewDatabase { found }, then a token
// minted for another database with TokenForAnotherDatabase.
```

## Estate format 1.18 and the tombstone shared-rows hop

**Swift:**

```swift
extension EstateFormatVersion {
    public static let v1_18: EstateFormatVersion   // not current since 1.19
}
// target GLKMigrationV1_17ToV1_18, trait MigrationV1_17ToV1_18 (every floor, default on); trait MigrationFloor1_17
public enum TombstoneSharedRowsMigration {
    public enum Error: Swift.Error, Sendable, Equatable { case unsupportedFormat(EstateFormatVersion?) }
    public struct Report: Sendable, Equatable {
        public let marked: Int   // tombstones that gained bit 16
    }
    @discardableResult
    public static func run(storage: any Storage, now: Date) async throws -> Report
}
public extension GeniusLocusKit {
    @discardableResult
    func runTombstoneSharedRowsMigration(handle: EstateHandle, now: Date) async throws -> TombstoneSharedRowsMigration.Report
}
```

**Rust:**

```rust
impl EstateFormatVersion { pub const V1_18: Self; /* not CURRENT since 1.19 */ }
// genius_locus_kit_migrations, feature migration-v1-17-to-v1-18 (every floor, default); feature migration-floor-1-17
pub fn migrate_tombstone_shared_rows(storage: Arc<dyn Storage>, now_millis: i64)
    -> Result<TombstoneSharedRowsMigrationReport, TombstoneSharedRowsMigrationError>;
pub struct TombstoneSharedRowsMigrationReport { pub marked: usize }
pub enum TombstoneSharedRowsMigrationError { UnsupportedFormat(Option<EstateFormatVersion>), Storage(String) }
```

The hop gives every CorpusKit tombstone in `corpus_index_state` that lacks bit
16 (`sharedRowsRetained` / `shared_rows_retained`) the bit, through
`CorpusIndexStateStore.softRemove(contentID:now:sharedRowsRetained: true)` /
`soft_remove(id, now, true)`, so CorpusKit's release sweep deletes the
shared-family rows such a removal kept (GENIUSLOCUSKIT_SPEC § Estate format
1.18). It refuses a stamp other than 1.17 or 1.18 before any write, is a no-op
on 1.18, and stamps 1.18 last. `GLKMigrationCatalog.prepare` with
`offlineUpgrade: true` and `run_offline_migration_chain` run it after the
1.16 → 1.17 grant wire-form hop, which they run only for a stamp below 1.17,
and run it only for a stamp below 1.18; the 1.18 → 1.19 posture declaration
stamp hop follows it and is the chain's last capsule. The ordinary
`run_migration_chain` refuses older stamps rather than running this hop. Upgrade only (R-287): runtime opens must
not invoke it. The hop adds no field to `GLKMigrationPreparation` or `MigrationChainReport`.

## Estate format 1.19 and the posture declaration stamp hop

An estate stamped 1.19 declares its at-rest posture only by an owner's choice.
GLK reads no posture from the stamp; the format has no format-dependent posture
behaviour (GENIUSLOCUSKIT_SPEC § Estate format 1.19).

**Swift:**

```swift
extension EstateFormatVersion {
    public static let v1_19: EstateFormatVersion   // current
}
// target GLKMigrationV1_18ToV1_19, trait MigrationV1_18ToV1_19 (every floor, default on);
// trait MigrationFloor1_18 (enables this step alone); the trait defines GLK_MIGRATION_V1_18_TO_V1_19
public enum PostureDeclarationStampMigrationError: Swift.Error, Sendable, Equatable {
    case unsupportedFormat(EstateFormatVersion?)
}
public enum PostureDeclarationStampMigration {
    public struct Report: Sendable, Equatable { /* states whether the hop wrote the 1.19 stamp */ }
    @discardableResult
    public static func run(storage: any Storage, now: Date) async throws -> Report
}
public extension GeniusLocusKit {
    @discardableResult
    func runPostureDeclarationStampMigration(handle: EstateHandle, now: Date) async throws -> PostureDeclarationStampMigration.Report
}
```

**Rust:**

```rust
impl EstateFormatVersion { pub const V1_19: Self; /* CURRENT = V1_19 */ }
// genius_locus_kit_migrations, feature migration-v1-18-to-v1-19 (every floor, default); feature migration-floor-1-18
pub fn migrate_posture_declaration_stamp(storage: Arc<dyn Storage>, now_millis: i64)
    -> Result<PostureDeclarationStampMigrationReport, PostureDeclarationStampMigrationError>;
pub struct PostureDeclarationStampMigrationReport { /* states whether the hop wrote the 1.19 stamp */ }
pub enum PostureDeclarationStampMigrationError { UnsupportedFormat(Option<EstateFormatVersion>), Storage(String) }
```

The hop reads the stamp and refuses any stamp other than 1.18 or 1.19, and an
estate with no stamp, with `unsupportedFormat` / `UnsupportedFormat` before any
write. A 1.19 stamp is a no-op and performs no write. A 1.18 stamp is written as
1.19 and no other row changes; a refused estate is unchanged.
`GLKMigrationCatalog.prepare` with `offlineUpgrade: true` and
`run_offline_migration_chain` run it as the chain's last capsule, directly after
the 1.17 → 1.18 tombstone shared-rows hop, which they run only for a stamp below
1.18. The hop's write is the chain's last write. The ordinary
`run_migration_chain` refuses historical stamps rather than running this hop.
Upgrade only (R-287): runtime opens must not invoke it. A new estate is created
at 1.19, by `provision` or by `createCurrentLayout` / `create_current_layout`,
without running the hop.

Every existing floor trait (`MigrationFloor1_0` through `MigrationFloor1_17`) and
the default trait set include `MigrationV1_18ToV1_19`. Every existing Rust floor
feature (`migration-floor-1-0` through `migration-floor-1-17`) and `default`
include `migration-v1-18-to-v1-19`. `MigrationFloor1_18` and `migration-floor-1-18`
start at this step and enable it alone.

The runtime stamp-only check accepts only 1.19. A 1.18 estate opened at runtime
is refused (§ Estate format admission check) until the upgrade entry runs the hop.

## Canonical payload format convergence

`kg_fact_canonical_values.canonical_payload` has one format in both ports
(LOCUSKIT_SPEC § Canonical fact enumeration). This pass rewrites the rows an
earlier Rust build stored in its own encoding; `mootx01 upgrade` runs it on
every invocation, after the derivation quality rank backfill and directly
before template-fact re-projection
(GENIUSLOCUSKIT_SPEC § Re-projection).

**Swift:**

```swift
// GeniusLocusKitMigrations (no trait; not a format capsule)
public struct CanonicalPayloadConvergenceReport: Sendable, Equatable {
    public var examined, rewritten, current, unreadable: Int
}
public enum CanonicalPayloadConvergence {
    public static func run(storage: any Storage) async throws -> CanonicalPayloadConvergenceReport
}
public extension GLKMigrationCatalog {
    static func convergeCanonicalPayloads(kit: GeniusLocusKit, handle: EstateHandle) async throws
        -> CanonicalPayloadConvergenceReport
}
```

**Rust:**

```rust
// genius_locus_kit_migrations (no feature; not a format capsule)
pub struct CanonicalPayloadConvergenceReport { pub examined: usize, pub rewritten: usize,
    pub current: usize, pub unreadable: usize }
pub enum CanonicalPayloadConvergenceError { Storage(String) }
pub fn converge_canonical_payloads(storage: Arc<dyn Storage>)
    -> Result<CanonicalPayloadConvergenceReport, CanonicalPayloadConvergenceError>;
```

An estate without the `LocusKitCanonicalFactValues` table returns an empty
report. A storage failure stops the pass; rows already rewritten keep the
shared format and a rerun continues.

## Recall time convergence

`recall_trace.recalledAt` is the millisecond form in both ports
(LOCUSKIT_SPEC I-7). This pass rewrites the whole-second rows an earlier Rust
build wrote; `mootx01 upgrade` runs it on every invocation, directly after the
shared-content reclaim (GENIUSLOCUSKIT_SPEC § Re-projection, Recall time
convergence). SQLite only.

**Swift:**

```swift
// GeniusLocusKitMigrations (no trait; not a format capsule)
public struct RecallTimeConvergenceReport: Sendable, Equatable {
    public var examined, rewritten, unreadable: Int
}
public enum RecallTimeConvergence {
    // `storage`: SQLite, NOT opened with the LocusKit schema.
    public static func run(storage: any Storage) async throws -> RecallTimeConvergenceReport
}
public enum RecallTimeConvergenceError: Error, Equatable { case rowWithoutTextID(String), schemaOpenedStorage }
```

**Rust:**

```rust
// genius_locus_kit_migrations (no feature; not a format capsule)
pub struct RecallTimeConvergenceReport { pub examined: usize, pub rewritten: usize,
    pub unreadable: usize }
pub enum RecallTimeConvergenceError { Storage(String), SchemaOpenedStorage }
// `storage`: SQLite, NOT opened with the LocusKit schema.
pub fn converge_recall_trace_times(storage: Arc<dyn Storage>)
    -> Result<RecallTimeConvergenceReport, RecallTimeConvergenceError>;
```

The storage must not have been opened with the LocusKit schema, so the column
reads as the stored text: a text the reader refuses (PERSISTENCEKIT_SPEC I-3)
is counted `unreadable` and left, instead of failing the query. A storage
that decodes the column as a timestamp (opened with the schema) is a caller
error, `schemaOpenedStorage` / `SchemaOpenedStorage`, raised before any write. A non-SQLite
storage, or an estate without the LocusKit schema, returns an empty report. A
storage failure stops the pass; rows already rewritten keep the millisecond
form and a rerun continues.

## Template fact projection (CONTRACT C15)

**Swift:**

```swift
// GeniusLocusKitMigrations (no trait; not a format capsule)
public struct TemplateFactReprojectionReport: Sendable, Equatable {
    public var examined, rewritten, converted, unchanged, missingTemplate, unprojectable, missingFact, awaitingAcceptance: Int
}
public enum TemplateFactReprojection {
    public static func run(storage: any Storage, library: FactTemplateLibrary) async throws -> TemplateFactReprojectionReport
}
public extension GLKMigrationCatalog {
    static func reprojectTemplateFacts(kit: GeniusLocusKit, handle: EstateHandle,
                                       library: FactTemplateLibrary) async throws -> TemplateFactReprojectionReport
}
```

**Rust:**

```rust
// genius_locus_kit_migrations (no feature; not a format capsule)
pub struct TemplateFactReprojectionReport { pub examined: usize, pub rewritten: usize, pub converted: usize,
    pub unchanged: usize, pub missing_template: usize, pub unprojectable: usize, pub missing_fact: usize,
    pub awaiting_acceptance: usize }
pub enum TemplateFactReprojectionError { Storage(String) }
pub fn reproject_template_facts(storage: Arc<dyn Storage>, library: &FactTemplateLibrary)
    -> Result<TemplateFactReprojectionReport, TemplateFactReprojectionError>;
```

The storage guard's library comes from the active extractor
(`templateLibrary` / `template_library()`); the internal
`FactDerivationAdapter.validatesCanonical`, `TypedFactProgress.append` and
`publishTyped` / `publish_typed_with_profile` carry it. No public GLK
signature changes.

A rewrite whose subject, predicate or object changes also clears an active
fact's operational bit 14 (`factVectorsIndexed`), so the span-encode duty
re-encodes its stale vectors; a rewrite that leaves the triple unchanged, or a
retired fact's rewrite, keeps it
(GENIUSLOCUSKIT_SPEC § Template fact projection). Signatures unchanged.

## Fact review API (4.25.0, contract 2.0.0 C17)

```swift
// GeniusLocusKit (Verbs/GeniusLocusKit+provisionFactConfidenceFloor.swift, Verbs/GeniusLocusKit+acceptDeclineKGFact.swift)
public extension GeniusLocusKit {
    static let factConfidenceFloorKey: String                  // "fact_confidence_floor" (internal): a preferences-table setting (4.80.0)
    /// Throws invalidManifest unless finite in [0, 1]; writes factConfidenceFloorText(floor), `now` stamping the row.
    func provisionFactConfidenceFloor(_ floor: Double, for handle: EstateHandle, now: Date) async throws
    /// 0 when absent, unparseable, out of range or unreadable.
    func provisionedFactConfidenceFloor(for handle: EstateHandle) async throws -> Double
    /// nil only when the row is absent (unset); a present row that does not read, parse or validate reads 0.
    /// The extraction batch cuts at this, else the extractor's defaultConfidenceFloor, else 0.
    func storedFactConfidenceFloor(for handle: EstateHandle) async throws -> Double?
    static func factConfidenceFloorText(_ floor: Double) -> String   // String(floor): "0.0", "0.35", "1e-05"
    /// Clears KGFact.isProvisional (DrawerStore.acceptKGFact; audit verb mutate, reason "accepted").
    func acceptKGFact(_ handle: EstateHandle, rowID: String, changedBy: String, now: Date) async throws
    /// Retires through withdrawKGFact with reason declineReason(note:).
    func declineKGFact(_ handle: EstateHandle, rowID: String, changedBy: String, note: String? = nil, now: Date) async throws
    static func declineReason(note: String?) -> String         // "declined" or "declined: <note>"
}
public enum GeniusLocusKitError {
    case factNotProvisional(factID: String)                    // accept/decline of a non-provisional fact
}
```

```rust
// genius_locus_kit
pub const FACT_CONFIDENCE_FLOOR_KEY: &str;                     // "fact_confidence_floor"
pub fn fact_confidence_floor_text(floor: f64) -> String;       // Swift String(Double), character for character
impl EstateCoordinator {
    pub fn provision_fact_confidence_floor(&self, handle: &EstateHandle, floor: f64, now_ms: i64) -> Result<(), VerbDispatchError>;
    pub fn provisioned_fact_confidence_floor(&self, handle: &EstateHandle) -> Result<f64, VerbDispatchError>;
    pub fn stored_fact_confidence_floor(&self, handle: &EstateHandle) -> Result<Option<f64>, VerbDispatchError>;   // None: unset
    pub fn accept_kg_fact(&self, handle: &EstateHandle, id: &str, changed_by: &str, now: i64) -> Result<(), VerbDispatchError>;
    pub fn decline_kg_fact(&self, handle: &EstateHandle, id: &str, changed_by: &str, note: Option<&str>, now: i64)
        -> Result<(), VerbDispatchError>;
    pub fn decline_reason(note: Option<&str>) -> String;
}
pub enum VerbDispatchError { FactNotProvisional { fact_id: String }, /* unchanged variants */ }
```

The extraction batch reads the floor once per batch and applies it before
staging; every fact the duty stores carries `KGFact.provisionalMask`. The
rules are in the specification section "Fact review".

## Fact extraction source status and the Rust batch cancellation (4.43.0)

Rust `FactExtractionBatchWork::cancellation()` returns the batch's
`FactBatchCancellation`. Once it is cancelled, `run` stops before its next
retried discard, before each prefetch request's stage (so the prefetch calls no
further model) and before its next source, and returns
`GeniusLocusKitError::Cancelled`. A source whose extraction has already begun
finishes and is stored. Swift's batch reads its task's cancellation at the same
points, and also before each routed entry of a source, so a cancelled Swift
source stops mid-extraction and throws `CancellationError`. No product host
cancels a Rust batch today.

One source's state from the duty's checkpoint:

```swift
public struct FactExtractionSourceStatus: Sendable, Equatable {
    public let outcome: FactExtractionOutcome; public let reason: String; public let recipeID: String
}
public extension GeniusLocusKit {
    func factExtractionSourceStatus(_ handle: EstateHandle, sourceID: String) async throws -> FactExtractionSourceStatus?
}
```

```rust
pub struct FactExtractionSourceStatus { pub outcome: FactExtractionOutcome, pub reason: String, pub recipe_id: String }
impl EstateCoordinator {
    pub fn fact_extraction_source_status(&self, handle: &EstateHandle, source_id: &str)
        -> Result<Option<FactExtractionSourceStatus>, GeniusLocusKitError>;
}
impl FactExtractionBatchWork { pub fn cancellation(&self) -> FactBatchCancellation; }
pub enum GeniusLocusKitError { Cancelled, /* ... */ }
```

`activateFactExtractor` / `activate_fact_extractor` keeps its signature; a
recipe switch marks the fact-extraction census stale, so the reopened sources
are queued.
