---
title: GeniusLocusKit Specification
version: 43.1.0
status: draft
date: 2026-12-28
description: "Behavioral specification for `GeniusLocusKit`. 2.0.0 makes dreaming and result composition consume the runtime-active minter set over `LocusKit`'s permanent normalized adornment store; 2.2.0 adds the engine-neutral neural-embed-v1 provisioned provider; 2.10.0 adds the estate format `V1_2` and the 1.1→1.2 migration capsule; 2.11.0 makes distillation convergence idempotent across mid-run process crashes; 2.12.0 activates intent-span v23.2 as the product converter, adds the source-digest half of the representation-currency rule, and adds estate format `V1_3` with the 1.2→1.3 migration capsule; 2.13.0 makes the index composition policy a stored estate setting and adds estate format `V1_4` with the 1.3→1.4 migration capsule; 2.14.0 adds estate format `V1_5` with the 1.4→1.5 storage-ledger kit-id migration capsule, which carries the `SynapseKit` kit ids into every populated estate's schema-version ledger; 2.15.0 gives the Rust union-best path the MMR stage; 2.16.0 gives the Rust `unionBest` pipeline the sub-span dense refinement step and hit provenance and explanation parity; 2.17.0 adds the signal:* column-budget key namespace and `RecallSignalBudget`; 2.18.0 excludes all-zero scoring columns and the locus column on text queries and gates matrix scoring on bitmap predicates; 2.19.0 keeps the `unionBest` MMR similarity term on the redistributed relevance scale; 2.20.0 adds `no_bm25` and `no_vector` ablation presets to the named preset roster, both ports; 2.21.0 adds the `unionBest` span rerank stage (Encoder Rerank Program): the lexical lane reads to depth 1000, an encoder reranks its head by best int8 span cosine and reciprocal-rank fusion reorders the lexical list, hits carry span evidence and a span: explain token, `no_encoder` joins the roster, the dense-family keys go behind the `DenseFamilies` switch, and the vector column leaves the default fused score. 2.23.0: the index composition policy setting and its two capsules retire; I-21 and I-23 are historical records. 2.24.0: span encoder activation runs after the estate's `VectorStore` is registered, so the rerank stage is installed whenever the model loads. 2.25.0: the span encoder is the default recall stage (provision and the upgrade migration write `embedding_provider` = encoder when an estate names no provider. 2.25.1: wording only) hedging vocabulary removed from the prose; no contract change. 3.0.0: corrected default provider wiring and standing-signal roster; replaced adornment orchestration with its retirement record. 3.1.0: estate format `V1_6` and the 1.5→1.6 capsule drop `corpus_index_state.composition_policy` (I-25); every Rust serve path wires through `wire_glk_substores`. 3.2.0: the answer:auto confidence gate reads the span rerank stage (m2 is the agreement between the lexical head order and the span order, m3 the span cosine spread) and the activation path seeds the active `encoder_models` row at open, both ports. 3.3.0: the Rust `unionBest` raw, rrf and discriminative path reports the normalised buffer columns and `buffer.final` on every hit and runs the full pipeline without a corpus, the same values Swift reports. 3.4.0: the Rust Hybrid and `CorpusOnly` raw path is the ordered list merge Swift performs, and the Rust `unionBest` `matrixAware` branch seeds the union profile's final column with the per-lane max, both ports. 3.5.0: a Hybrid or `CorpusOnly` hit carries per-signal lane columns (the locus ramp, the BM25 score, the Hamming similarity, 0 where a lane did not supply the hit) under every scoring, and the Hybrid path fuses the locus, BM25 and vector lanes and no graph lane, both ports. 3.6.0: expunge step 2 and the integrity sweep scrub the encoder span lanes (every `encoder_models` registry id plus the registered encoder) between the distillation and corpus-model lanes, and the `spanEncode` duty rechecks drawer liveness and content version before each span write, both ports. 3.8.0 adds estate format `V1_7` with the 1.6→1.7 whole-record float vacuum capsule (I-26) and moves LSA to its own switch. 3.9.0: the `unionBest` step 5.8 sub-span refinement and the step 9.5 shingle view run under fixed work bounds (a per-record byte cap and an aggregate window budget; a body cap and an aggregate shingle budget) with the stages `subSpan.budget` and `unionBest.mmrBudget` and the explainer token `subSpan:budget`, and the Rust migration chain reads the persisted estate format and refuses a stamp below the compiled floor or above the current format before any capsule runs, both ports. 3.10.0: the `unionBest` step 5.8 sub-span refinement runs only when the recall request turns it on (`GLKRecallRequest.subSpanScoring` / `sub_span_scoring`, off unless a caller sets it, not an ARIA argument), both ports. 3.11.0: the flat-layout capsule moves a pre-catalog Swift estate from the configuration directory into the catalog's default record directory before any migration step opens it; a layout step, not a format step, Swift only. 3.12.0: § `ESTATE_CATALOG` records the estate catalog: the configuration directory computed from the platform, the estate catalog file with its ordered records and default location, registered and transient records, the per-estate `estate.json` manifest with its closed key set, selection by --db, and the catalog's boundary (storage only, never the database, the daemon or the environment). 3.13.0: § `ESTATE_OPEN_POSTURE` records the one at-rest open decision and the key custody beneath it, moved into the kit beside the catalog; Swift only. 3.14.0: an estate record names its backend (SQLite in the directory, or PostgreSQL at a connection string) in the estate catalog file, the posture decision refuses a record with no database file, and the kit reports the backend each open estate runs on for status surfaces; Swift only. 3.15.0: the configuration directory's home is the process home (the container inside a sandbox, on macOS and iOS alike), and an estate's Keychain key follows its file: the layout capsules relocate the key to the new path's account before the database moves. 3.16.0: the app-container capsule moves a pre-catalog Apple app estate (<Application Support>`/mootx01/mootx01.sqlite` in the app's container) into the default record's directory under the catalog's names, key first; Swift only. 3.17.0: the configuration directory's home is the process family's, the user's home for the unsandboxed CLI family and the group container for the sandboxed app family (`DECISION_INSTALL_TAKEOVER_2026-09-08`). 3.19.0: the retrieval-time cross-encoder stage runs after the admission gate when a request carries an apply directive, scores the head of the pool with the packaged pair classifier and fuses by reciprocal rank, degrades with a reason otherwise, and the manifest keys `cross_encoder_pool`/head/spans clamp its maxima; both ports. 3.20.0: the open posture decision table is one table in both ports, pinned by a shared fixture: a transient ciphertext estate is refused whether or not a key exists for it, a manifest the catalog refuses refuses the open with a typed error, the harness key file is a compile condition in both ports (Swift `MOOTX01_HARNESS_KEYFILE`, Rust feature harness-keyfile) and honours the plaintext declaration; the manifest refresh never overwrites a manifest it could not read; the selector expands a bare ~ only; and the catalog answers whether a --db value names a registered estate by canonical directory. 3.21.0 adds the Windows base-directory adoption capsule, Rust only: the pre-catalog Windows base moves into the estate catalog's configuration directory on the first command that opens the catalog, and the novel-token pool directory is pinned in both ports. 3.22.0 to 3.23.0: recorded in the changelog below; this description line was not extended at the time. 3.24.0: the GLK retire verb carries `changedBy` and reason down to the `LocusKit` store verb, which emits the sealed audit row. 3.25.0: sensitivity ceiling enforced on expunge and `retireKGFact`/`withdraw_kg_fact`, rows and facts at `.restricted`/`.secret` are refused with the absent-row error; no existence oracle is provided to the caller. 3.26.0: defines the opt-in bounded fact-extraction duty in both ports. 3.28.0: adds estate format `V1_8`, the `FactExtractionSetting` type, the `fact_extraction` manifest key and accessor pair, and the 1.7 to 1.8 migration capsule (seeds `fact_extraction` = on when absent, I-27). 3.29.0: retires the explicit fact-first recall pre-stage; the fact layer moves to its own door (`moot_fact_search`). 3.30.0: Signal 14 activates live in the resident daemon behind the `fact_extraction` setting; the CoreAI NuExtract extractor is the daemon's extractor. 3.31.0: adds the recall router (§ `RECALL_ROUTER`): an ordered route list applied once per scored recall; route 1 is cross-encoder conversation routing behind the `cross_encoder_routing` preference; both ports. 3.32.0: the dense switches go; the whole-record float engine is in the default build with LSA as its provider; PPMI, NMF, FDC, MPNet, EmbeddingGemma and the MiniLM baseline are retired. 3.35.0: signal 7 (end-of-day-tournament) runs as `GeniusLocusKit.endOfDayTournament`, folding the day's recall traces into Bradley-Terry ratings in `recall_ratings`; Swift. 3.36.0: adds estate format `V1_9` and the 1.8 to 1.9 preference-seed migration capsule (seeds the consolidation, `contradiction_sweep`, `cross_encoder_routing`, maintenance and `adaptive_recall` preferences on when absent and creates `recall_ratings`, I-28); both ports. 3.38.0: Route 1 of the recall router applies the degradable apply directive (reason route:cross_encoder_routing), never the transcript operation's fail-closed strict directive; a routed ordinary question keeps its lane order when the stage cannot run. 3.39.0: every migration capsule trait is in the Swift package's default trait set. 3.40.0: adds `fact_extractor` preference key (allowed: nuextract, apple; default: nuextract; no seeding capsule; `fact_extraction` remains the on/off master switch); per-key `allowedValues`/`allowed_values` and `defaultValue`/`default_value`; both ports. 3.42.0: the drain report always carries the `fact_extraction` lane, drawers still owed extraction for the active recipe (bit 28 clear), in-flight 0, non-gating for the encode finisher and the benchmarker's encode barrier: so a caller settles an estate on product state; both ports. 3.43.0: I-3 names the access surface: `AriaMcpKit` reads drawers, tunnels, facts and meta through the handle-scoped read surface and holds no `LocusKit.Estate`. 4.21.0: § `FACT_VECTORS`: a kg-fact carried as two span vectors (subject, body) with kg-fact bit 14 as its debt, the `facts.vectors` drain lane (named by the recall signal id) and its signal:facts stage switch, and the five fact reads (`factsNearest`, `factsMatchingText`, `memoriesForFact`, `factsForMemory`, `factsLikeFact`) with their shared scoring; both ports. 4.22.0: no substitute encoder: an estate whose `encoder_models` registry holds no active row, or whose record cannot be read, has its encoder lane off (no encoder, nothing encoded under any model, one log line per open, drain detail encoder off: <reason>); seeding only at a writable open, duty and fact-pass retries never seed; both ports. 4.23.0: `memoriesForFacts` / `memories_for_facts`, the batch form of `memoriesForFact`: one drawer recall and one span read per call, every requested fact scored in one pass, per fact exactly the single read's result; `memoriesForFact` is that read with one id; both ports. `LocusKit.Estate`. 4.28.0: the Ranker (one scoring site for every scored recall, a formula library selected by the Shape), every recall signal an atomic column on every candidate row (span and cross columns, back-fill of bm25, Hamming and dense for every row), the span rerank fusion and the cross-encoder fusion retired, the manifest keys `recall_formula` / `recall_formula.<wing>` / `recall_formula_params`. 4.29.0: the `unionBest` `rrf` formula fuses every lane the rows carry a rank for; the signal log carries `raw` (the row's lane-max relevance) beside `final`; the `unionBest` binary lane and its back-fill read the Shape's binary metric (Jaccard through the brute-force engine and `EngramLib`), both ports. 4.30.0: the `fieldFit` column is per candidate, the correlation mass of the field values the candidate shares with the query anchor, both ports. 4.31.0: the weighted formula reads the span and cross columns through their own budget slices (signal:span, signal:cross; `RecallWeights` span / cross); an unscored column is absent and redistributes; both ports. 4.32.0: every hybrid and corpus-only recall goes through the Ranker with the formula resolved as `unionBest` resolves it (Shape, manifest, then the lane-list default: raw for `.raw` scoring, rrf otherwise); the raw formula on those lanes is the ordered list merge; both ports. 4.38.0: the union-best recall is plan, fetch, compute, select: one read per signal, the per-handle fetch cache, the by-door formula selector `recall_formula_by_door`. 4.26.0: Rust `active_tunnels_to`, the twin of Swift `activeTunnels(in:to:)`. 4.27.0: local fact publication admits a source superseded or moved inside the active cluster during inference, both ports; the Rust acceptance guard also refuses an access re-grade (recorded port divergence). 4.32.0: the Swift guard matches it, so both ports refuse an access or provenance re-grade during inference and stage facts carrying the source's access policy. 4.33.0: a refused publication is a per-source duty outcome that never ends the batch, and a state change during inference re-stages the artifact from a re-read checked against the inference snapshot. 4.34.0: inference spanning runs restarts when the source's access changes between runs. 4.35.0: the pin covers every checkpoint holding inference output. 4.36.0: the pin restart keeps the first-owed time. 4.37.0: unpublished attempts leave no staged result; one restart helper keeps the lease; one deferral order. 4.38.0: out-selected attempts are cleaned up too; a pointer to a missing result is replaced. 4.38.1: changelog correction. 4.38.2: the equal-rank tie-break names the lower result ID. 4.39.0: canonical payload format convergence runs directly before re-projection; the Rust receiver compares the converted artifact value. 4.40.0: readers and the convergence decide on the same rows; offset paging. 4.41.0: re-projection reads through the shared decoder and identity check. 4.42.0: combines two development lines; both changelogs kept. 4.43.0: fact coverage reads attempt records only; a failed discard is retried by the next duty run; the per-result quality rank (estate format 1.16, local, never synced) and the receiver restoring its best surviving result; the Swift receiver compares the stored template payload; Both ports. 4.43.1: an accepted partial publication is read first; a finished chunk leaves a partial attempt record; restore candidates include unranked survivors, a failing candidate is passed over and the restore at arrival runs after the arriving result validates; every failed-discard record is retried each run. 4.43.2: attempt records never count toward the restore candidate limit. 4.45.0: the subject-backfill sweep cuts an over-length answer at its last word boundary within 120 characters, both ports. 4.46.0: combines two development lines' changelogs, one carrying the Core AI and ONNX encoder work. 4.50.0: encoder compute units per lane from the estate settings (the estate settings file `encoder.compute_unit`, `encoder.bulk_compute_unit`, both neural-engine by default), the bulk lane's own encoder and its release, and the placement report per kind and lane. 4.59.0: a capture batch folds the wing lexicon once per wing per transaction (fresh, then superseding) in both ports. 4.60.0: a fact result's `filedAt` travels in reference-date seconds in both ports and both receivers compare it; Swift fact-artifact digests change once. 4.61.0: a capture batch is one source transaction in input order, all-or-nothing, so a mixed batch folds each wing once. 4.62.0: both receivers refuse received derivation bytes (envelopes, artifacts, `coverage.reason` bodies) that repeat a key in any object, compared as exact scalars after unescaping. 4.63.0: under a filtering frame both ports cut the Hamming lane on its admissible rows and build the compute stage's rows from the capped lane lists. 4.63.1: the Rust capped row set applies to every union-best recall whose lanes list more rows than their cuts, unfiltered included; the `frontierK` × 4 over-fetch limit of the filtered Hamming lane is stated. 4.63.2: § Recall settings limits the unfiltered claim to the fixture estates. 4.64.1: both receivers refuse a non-ASCII key at a declared dictionary position of received derivation bytes, and Swift refuses a byte-order mark, a raw control byte (UTF-16 or UTF-32 text) and a trailing comma. 4.65.0: the union-best row set is the same in both ports: Lane B merges into Lane A by id at the higher score, the graph lane ranks only the admitted neighbours in the frame's order, and the Swift buffer drops no row. 4.65.1: the graph lane ranks the admitted neighbours in discovery order in both ports; Lane B reads the Shape's binary metric in both. 4.65.2: tunnel filed-time ties break by tunnel id in the graph discovery order, both ports. 4.66.0: both receivers refuse a received key holding U+212A, U+037E or U+1FEF, a bad escape in any string, a non-integer at an integer field and a non-ASCII or non-string value at an identifier field. 4.66.1: C-1 states that a reopen on the same Storage waits for a storage block still running from the closed generation. 4.67.0: an integer field holds an Int64 literal (no leading zero, no -0, in range), checked in both scans; three open lines. 4.67.1: wording only, the 4.64.1 number-literal sentence names the integer-position rule. 4.70.0: one exclusion-reason grammar (qualified-exclusions-v2 with whole and scoped clauses, the read-only v1 subset, qualified-routing-v3) in both writers, receivers and coverage checks; Swift accepts chunk qualifications and template selections; the lattice policy `catalogId` and `policyRevision` and the Rust qualifier template catalog id are refused at activation unless ASCII. 4.70.1: the cross-port fixture proves the proof check, not exchange, with both identity splits named; multi-range clauses are parse-only; chunk scope numbers are canonical. 4.71.0: grant dates read through the `PersistenceKit` codec in both ports; an unreadable `revoked_at` reads as revoked, never live; Rust native grant timestamps are milliseconds. 4.72.0: Rust tunnel-ledger, recall-trace and conversation dates are written through the public `PersistenceKit` codec. 4.72.1: I-9a scopes the read rule to values a backend returns. 4.73.0: the receiver's acceptance cursor laps and its bound is stated, a missing cited qualification receipt waits instead of refusing, `mootx01 upgrade` rewinds the cursor, and the unreachable qualification arm of the received-artifact check is gone. 4.73.1: the dangling cited pointer, the received-artifact outcome, the re-check cost and the lap latency stated exactly. 4.74.0 makes the typed fact work key and the whole-source qualification work key (an injective JSON-array encoding) one value in both ports and adds the Rust upgrade pass that re-derives typed results filed under the retired Rust revision. 4.74.1 states the rules: complete results only, retired attempt records, provider-upgrade selection currency in both ports, mixed Rust builds. 4.80.0: the extraction recipe id digests one injective JSON array per port, drawer bits 28 and 29 are this device's on inbound sync, the Swift typed publisher checks its own receipts, and Rust counts a corrupt acceptance pointer invalid. 4.80.1: the inbound rewrite refuses an unreadable bitmap and clears the bits on a content change sent without it; the paths without the rule and drawer bit 27 are named. 4.91.0: copies keep the vault-class bit 30; consolidation inherits privacy marks (B-11a); the Jev gate input reads bit 30. 4.93.0: the Jev gate input is vault-class when bit 30 is set or the drawer matches `LocusKit`'s vault-import rule. 4.94.0: Received fact rows read a per-field floor; a floor trust of raw 0 excuses nothing. 4.94.1: the receiver-local floor bits are 17-36. 4.94.2: expunge refused siblings are ceiling- or S-3-refused (ever accepted); an ever-accepted target is refused before any vector delete (ruling K1 B). 4.94.3: refused siblings include the gate's refusal of a corrupt row. 4.95.0: the per-fact-kind quality level rows `fact_extraction.level.<kind>` of the estate preferences table. 4.96.0: I-9b, a grant id in both stored spellings reads as its stricter copy; GLK id lookups use the `LocusKit` id lookup. 4.97.0: a Rust sync composition installs `LocusKit`'s Rust `SensitivityFilteredStorage` beneath `DerivationSyncStorage`, as Swift does. 4.97.1: Rust `permits_outbound` does not read the ceiling yet. 4.97.2: that sentence states the tier rule exactly. 4.98.0 (`LOCUSKIT_SPEC` 3.73.0): the erase verb's derived-state deletes run over `ExpungeOutcome.scrubbedIDs` / `scrubbed_ids`, not a second lineage read; a sibling without a UUID id is refused and preserved. 4.98.1: the scrub-scope paragraph names `scrubbedIDs`. 4.100.0: the estate settings (the nine `EstatePreferenceKey` switches, `fact_confidence_floor`, `modes_config`, `feature_preference.<taskId>`, `device_execution.<deviceId>.<taskId>`) are rows of the estate preferences table, read there only; mootx01 upgrade folds an estate's manifest-held settings into the table once (`ManifestPreferenceFold`). 4.64.0: the `unionBest` pool holds every distinct proposal up to the denial-of-service ceiling 65,536 (`recallPoolCeiling` / `RECALL_POOL_CEILING`), with a deterministic logged drop at it; the keyword-only reindex (mootx01 reindex --lane keyword) rebuilds every drawer's BM25 document as text plus `ssc_facts` supplement; both ports. 4.65.0: under a named scope the `unionBest` Hamming, fingerprint and dense lanes rank only the scope's drawers before their top-k cut (scope-first semantic lanes, lanes 3 and 5); both ports.; a committed mutate/withdraw/reanchor is never reported as failed because its derived container-centroid fold lost a race: the fold is retried (`derivedCentroidFoldAttempts` / `DERIVED_CENTROID_FOLD_ATTEMPTS` = 3), then the estate keeps the durable repair marker; the SSC-fact write and corpus re-index of a content change run whatever the centroid outcome; both ports. 4.102.3: combines two development lines (both changelogs kept). 4.103.1: one line's 2026-10-05 4.64.0 entry is renumbered 4.64.1, so 4.64.0 names the other line's pool ceiling and keyword-only reindex alone. 4.104.0: the estate preferences table gains the row `fact_extraction.receipt_bypass` (on/off, unset off). 4.107.0: the expunge verb takes the caller's exportable-only posture (`ExpungeFrame.exportableOnly` / `exportable_only`) and `ExpungeVerbOutcome` counts `skippedNotExportable`; the community review tombstones under the owner's `.secret` unlock. 4.107.1: the community review passes the caller's real unlock, not `.secret`. 4.108.0: corrections only: the unified audit log stamps the shared HLC and is built from the estate's stored audit rows on each read, the default standing-signal set is fourteen signals, the dependency and consumer sets are the packages the manifests name, external-corpus recall runs through the canonical-content engine; SPEC and INTERFACE carry one kit version. 4.108.1: corrections only: the dense lanes and whole-record dense presets are built in every build of both ports, the roster lists `lsa_forward` and `anti_redundant_lsa`, `whole_record_baseline` is a known gap, `CorpusKit` claims lanes 0 and 1 in every build, the Rust lexicon mirror is a known gap. 4.109.0: I-9c, the grant signing token carries reference-date seconds in both ports (R-22); Rust converts at token build; the millisecond-rounding verification failure is a known gap. 4.110.0: issuance signs the stored millisecond (`Grant.storedInstant` / `Grant::stored_instant`), so a grant issued between milliseconds verifies after a store round trip and at federation (R-22). 4.111.0: the open posture decision classifies a zero-length file as empty and opens it as a new estate exactly as an absent one (R-38), both ports. 4.112.0: Rust `DerivationSyncStorage` forwards `merge_shard`, `estimated_reclaimable_bytes` and `perform_maintenance` to its base; the drain checkpoint note no longer names a Rust BM25 sidecar connection (the postings are estate tables). 4.113.0: the estate catalog records the mounted estates (`mounted`, omitted when empty); the default is always mounted and cannot be unmounted; mount and unmount save the file, both ports. 4.114.0: the configuration-directory test seam is scoped (Swift task-local scope over a lock-guarded process-wide override, Rust per thread), so parallel tests never share a catalog. 4.115.0: the Rust catalog test seam falls back to the most recent override for a thread that never set one, so a worker thread never reaches the real catalog. 4.117.0: estate format 1.17 and the 1.16→1.17 grant wire-form hop (R-42): `grants.scope_json` and `lifetime_json` hold one type-tagged form in both ports with an until deadline as ISO-8601 UTC millisecond text, pinned by shared vectors; a pre-1.17 form is refused at read with a fix-it naming mootx01 upgrade; the hop converts both legacy forms without re-signing. 4.118.0: I-26a, the 1.0→1.1 shared-content migration and the 1.6→1.7 vacuum take the estate storage's one `VectorStore` through the shared lookup and stop before any delete when its live store has another sidecar. 4.119.0: an unreadable grant row fails closed through the 1.17 hop; its report names the id for re-issue. 4.120.0: the migration chain carries that list out in its result (`GLKMigrationPreparation.grantUnreadableIDs` / `MigrationChainReport::grant_unreadable_ids`). 4.121.0: the open posture never makes a key over an existing encrypted estate, restores a missing Rust key file from its backup, reports encryption pending for a keyed plaintext estate, and `DerivationSyncStorage` forwards encryption pending. 4.122.0: the open posture refuses a zero-length estate file with other links before any key call, with the R-55 has-other-links text (`EstateOpenPosture.Error.estateFileHasOtherLinks` / `EstateOpenPostureError::EstateFileHasOtherLinks`). 4.123.0: on an estate already at format 1.17 a pre-1.17 grant row is refused with a fix-it that names the grant and tells the owner to re-issue it, since upgrade cannot convert it. 4.124.0: Rust `debit_budget` refuses a pre-1.17 grant row before debiting, as Swift `debitBudget` does, and writes nothing. 4.125.0: the Swift migration catalog reads the format stamp and refuses before any write, so a refused estate's file and -wal are left unchanged, as Rust already did. 4.126.0: the encryption-pending probe is read-only in both ports: Swift reads Keychain attributes only and never prompts, and Rust gains `encryption_pending`(&`EstateRecord`). 4.127.0: branch disqualification, a refusal marker orthogonal to branch status (B-11, I-7, C-9): a disqualified branch refuses promotion and merge until it is discarded; the marker is in-memory only, and the I-7 and C-9 parent-never-modified references are corrected to I-7. 4.128.0: the open posture reports the key origin beside the posture through new forms (`resolve_with_key_origin` and `resolve_file_with_key_origin` in Rust, `resolveWithKeyOrigin` and `provideKeyWithOrigin` in Swift) with four cases, Minted, Existing, `RecreatedFromBackup` and `RestoredFromBackup`, where Swift never produces the backup cases (R-12); the Rust refusal `InstallKeyRefusedBesideEncryptedEstate` is named (R-78); the old forms are removed in R-81 step 3; the mint-path text is corrected. 4.129.0: the open posture refuses an absent estate file whose `.pre-encryption` aside is beside it, before any key call, for every record kind and in harness builds (R-93), with the new Rust `PreEncryptionOrphan` and Swift `preEncryptionOrphan` errors; the guard is read-only and writes nothing. 4.130.0: the estate directory itself is refused when it is a symbolic link, at open and at delete, through the existing `UnreadableEstateManifest` / `ManifestRefused` cases. 4.132.0: every GLK read of the shared `VectorStore` drops `CorpusKit`-tombstoned content ids (`LiveContentFilter`, R-71), and estate format 1.18 with the 1.17 to 1.18 tombstone shared-rows hop gives pre-existing tombstones bit 16 so `CorpusKit`'s release sweep deletes their shared-family rows. 4.133.0: the tombstone failure rule is stated per arm; only the `unionBest` fetch sets the transient flag and is kept out of the fetch cache, while `corpusOnly`, hybrid, `locusOnly` and `nodeTreeNative` have no fetch cache and set no flag; the degraded-stage tables list `corpus.tombstones`; the centroid and arctic signal reads throw on a failed tombstone read. 6.0.0: `destroy()` tears down only the Corpus recall index and the `VectorStore` vectors before it closes the estate, disposes of no key and rewrites no canonical row, in both ports (R-217); the Rust `dispose_estate_keys` is removed and the Swift `disposeEstateKeys(for:storage:)` is replaced by `disposeEstateIdentityKey(forEstateID:store:)`; Rust `issue_grant` signs with the estate identity key `LocusKit` loads, and a federating open takes the identity folder set by `with_identity_folder` (R-219). 8.0.0: the interface's `runExpungeIntegritySweep(_:now:)` loses its `Date()` default (MAJOR, R-152 item 3, K-379); the removal steps of §B-2a and §B-2b stamp the corpus removal with the caller's instant in both ports. 8.1.0: the derivation observer reports its failures to an injected reporter (`DerivationSyncFailure`; Swift `reportFailure:`, Rust `with_failure_reporter`): an authorizer error on an observed insert or update withholds the change and never retracts it, a failed retraction scan is retried in-stream on a capped backoff and reported abandoned once if still pending when the stream ends, and both ports scan with the drawer's exact text id when the change carries one. 8.2.0: similar recall returns declared rejected (32) rows a frame admits and excludes undeclared raws; consolidation fold-in targets are active, accepted and contested (pending excluded), and the nearest vague item is chosen among fold targets only; Swift's qualification commit pins provenance; a lattice source snapshot's `authorized` is `true` (K-81, K-83, K-232, K83-SHADOW), both ports. 8.2.1: the Rust derivation observer delivers every stream from one process-wide driver thread, so the thread count no longer grows with `observe()` calls; the per-stream semantics are unchanged. 8.2.2: the EE-only tool path in the 2.2.0 entry is replaced with maintainer tooling, and the Rust provenance stderr line no longer names the private seam design; no behaviour change. 8.2.3: source comments and historical entries cite published contracts or state the facts inline instead of naming private documents; the lattice-region comment correctly says closed; no behaviour change. 8.2.4: the § 9 `DreamingProposalSink` adapter text names all six requirements and the Rust sink's construction-time now and coordinator delegation, corrected to the code; no behaviour change. 8.2.5: the Rust wire ordering is named at its real home (`EstateCoordinator` in the `coordinator.rs` module root, its methods one file each under `coordinator/`), the I-16 composite version is stated as the live sum of its twelve components, and the Port contract states the sanctioned Rust embedding-provider divergence; no behaviour change. 8.3.0: adds Rust enrichment-proposal resolution, `resolve_enrichment_proposal`, the twin of Swift's `resolveEnrichmentProposal` (R-227, K-285); the Rust method is public with test callers only, and no existing signature changes. 9.0.0 (R-202, K-231): the `DreamingSignal` contract reports one diagnostic per fire and never Propose, and the `dreamingCycle` default records not-wired in both ports; breaking signatures, see the changelog. 9.0.1: the I-16 heading names the live sum of component versions, matching its body; no behaviour change. 9.1.0: GLK mints each estate's standing-signal lane in the Rust port (`SerialLaneScheduler::for_estate`), and the signals stream is swept of stale in-flight rows (`sweep_stale_in_flight`, K-327); the crate-root `format_iso8601` re-export is added; no existing signature changes; Swift unchanged. 9.1.2: the SPEC is brought to the INTERFACE's version (the 9.1.1 INTERFACE bump had left it at 9.1.0); no behaviour change. 9.1.3: the model lab is named by role, not repository name; no contract change. 9.2.0: a `LocusKit` refusal inside `captureBatch` / `capture_batch` is remapped through the single-capture table with verb `captureBatch` (S-38), and a refused batch writes no drawer, flip, tunnel or audit event (on-demand wing and room nodes stay); no signature change. 9.2.1: the `captureBatch` storage-error divergence is labelled Known divergence (BUG K-534) in the capture batch paragraph; comments only, no behaviour change. 10.0.0: `SerialLaneScheduler::for_estate` returns `Result<Self, SchedulerError>` and throws `SchedulerError::QueueOpenFailed { step, detail }` on a SQLite queue-open failure instead of degrading to the transient lane (R-271); no GLK caller exists yet, so no governor behaviour changes. 11.0.0: the Swift hydrated open and `rebuildDerivedAccelerators` take a required `now` (no `Date()` default); BUG K-109 labels the Rust-only quiesced/draining refusal of enrichment resolution and BUG K-451 the hydrate-sequence divergence; the nil `dreamingCycle` default is production wiring; the Matrix T cadence is stated inline. 11.0.1: `NeuronKit`'s governor is named as the production caller of `for_estate` and `sweep_stale_in_flight`, with its R-271 failure handling; K-326 closed; governor citations by function; no contract change. 12.1.0: K-608 (S-79, S-100) settles `rebuildDerivedAccelerators` in both ports: a handle with registered storage publishes a new matrix generation unless frozen, and a handle with no registered storage is rebuilt in place from its audit log and drawers, deterministic in now; a frozen handle still installs its rebuilt tier in memory but publishes no generation and flushes no vector sidecar, on either branch; a quiesced or draining handle is refused with `estateQuiesced`; `estateNotOpen` remains for a stale, closed or replaced handle. K-607: the Rust `open_hydrating` now is epoch milliseconds. No signature change. 12.1.1: drain skips the vector-sidecar flush for an estate opened frozen, both ports; no signature change. 12.1.2: K-661 (S-106) makes the storage-backed `rebuildDerivedAccelerators` tier decayed at its own now in both ports, so a joined matrix pass at another now is waited on and requested again through the same owner until the installed stamp matches; K-659 (S-108) and K-660 (S-109) state the Swift refusal order after the refresh suspension (stale handle, then worker error, then `estateQuiesced` for a successful refresh only) and that a refusal after the suspension does not undo a generation already published and installed; no signature change. 12.1.3: R-287 (with R-286) requires every runtime open to use the stamp-only format check: B-17 states the runtime rule, the Rust `wire_substores_mode` guard is restored to Swift parity, I-24 to I-28 name the upgrade entry for historical conversion, geometry normalization is upgrade-only, manifest refresh remains for upgrade and explicit provisioning, and explicit provisioning stamps completed layouts before guarded wiring; consumer migration is staged; no signature change. 12.1.4: clarifies B-17 as an offline conversion gate and missing-stamp classification as singleton-based rather than registration-only; preserves upgrade and provisioning ownership in summaries; no public signature or production behavior change. 12.2.0: estate format 1.19 and the posture declaration stamp hop (1.18 to 1.19, stamp-only, the chain's last write); the 1.17 to 1.18 tombstone hop runs only for a stamp below 1.18; no data, schema or open-path change. 12.3.0: § `ESTATE_CATALOG` manifest removal: `removeManifest` / `remove_manifest` deletes a registered SQLite estate's `estate.json` only when nothing is at its database path, refusing before any removal, with no other effect; both ports. 12.3.1: the Rust `recallTunnels` twin applies the G5 wing filter (the 1.11.0 G5 invariant), so both ports return the same containment set; no signature change. 13.0.0: § `ESTATE_CATALOG` selection resolves a registered estate's directory to its record before any transient attach (S-139, booked MAJOR by K-761) and gains the frozen opens `openFrozen` / `open_frozen` and their selecting forms, which never write; with no catalog file they return the first-run catalog in memory; both ports. 13.0.1: `DerivationSyncStorage` forwards `openExisting` / `open_existing` and `tableExists` / `table_exists` to its base, both ports; no signature change. 13.0.2: the registered lookup's canonical-path comparison resolves the longest existing prefix (symbolic links, on-disk case) and matches an ASCII case variant of the absent tail where the prefix directory looks names up case-insensitively, both ports; the selector's name identity is the target filesystem's (S-227); no signature change. 13.1.0: the opening contract on an existing estate: B-17's `readIfPresent` / `read_if_present` registers GLK's own format declaration with `openExisting` / `open_existing` before the stamp read, with no DDL and no write, every B-17 outcome unchanged; every coordinator open, the estate preferences table, provision over an existing store, prepare / `run_offline_migration_chain`, the 1.13 -> 1.14 capsule and the frozen read-only GLK open attach the declarations they read; both ports. 13.1.1: `DerivationSyncStorage` forwards `schemaLedgerVersion(for:)` / `schema_ledger_version_for` to its base in both ports; no signature change. 13.2.1: `DerivationSyncStorage` forwards `hasNoTables()` / `has_no_tables` to its base in both ports, passing the base's value and error through unchanged; no signature change. 14.0.0: the public capture surfaces take the caller's write instant (Swift `capture(_:_:mode:now:)`, `ParallelRunHandle.capture(_:now:)`, `glkPromoteBranch` and `glkMergeDrawers` now:; Rust `collect_reindex_jobs` and `sweep_reindex_missing` `write_instant_millis`); each queued `CorpusKit` job is stamped with the write instant, and the drawer's filed date is source data only; the signature change is MAJOR. 16.1.0: dreamed-tunnel creates and same-id revivals use `LocusKit` audited writes in both ports; each write and audit event share one transaction, and audit failure leaves nothing written for that candidate."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - GENIUSLOCUSKIT_INTERFACE.md  (the API surface this spec contracts)
  - GENIUSLOCUS_ARCHITECTURE_SPEC.md  (§ 7.8 verb surface, § 11 standing signals, § 12 matrix tier, § 15 kit composition; invariants I-13, I-15)
  - LOCUSKIT_SPEC.md  (the single-estate tier GLK composes)
  - SYNAPSEKIT_SPEC.md  (the vector tier composed per estate)
  - CORPUSKIT_SPEC.md  (the standalone-capable RAG/index tier composed per estate)
  - QUEUEKIT_SPEC.md  (the serial-lane dispatch substrate the scheduler owns)
  - ARIALEXICONLIB_SPEC.md  (the verb/noun/adjective vocabulary the surface conforms to)
  - ARIA_MCP_SPEC.md  (the access surface that mediates cross-device federation, I-13)
  - SUBSTRATEML_SPEC.md  (the algorithm tier GLK composes for matrix/mining work)
purpose: |
  GeniusLocusKit is the composition and orchestration layer of the
  substrate. It coordinates N estates on one device behind one handle
  type, projects the unified nine-verb ARIA surface over each estate,
  unifies the per-tier audit streams into one G-Set CRDT log per estate,
  built from the estate's stored audit rows when it is read, and runs
  the Brain layer: the per-estate standing-signal scheduler (one QueueKit
  serial lane per estate), the fourteen default standing signals (six
  always on, eight preference-gated),
  the F/C/O/T matrix tier, and the threshold-gated training daemon. It
  also owns the device-local sharing primitives: grants, the scope-key
  vault, COW branches, and the MemPalace migration API: that the ARIA
  access surface builds federation on top of. GLK composes LocusKit,
  SynapseKit, CorpusKit, PersistenceKit, QueueKit, ConvergenceKit,
  FactExtractionKit, ModelRuntimeKit and the substrate libraries (§ 3
  lists them per port); it never reaches around them. The companion INTERFACE document carries
  the signatures.
---

# GeniusLocusKit Specification

## ADR-032/033 — implemented room topics, fact duties and worker coordination

This section records the implemented room-topics, fact-duties and worker-coordination
contracts. It does not qualify a model merely because its adapter executes. Existing
scoring defaults are unchanged.

### Room topics

`rebuildRoomTopics`, `runRoomTopicsBatch` and `queryRoomTopics` (Rust snake-case
counterparts) build and read room-local NMF generations through CorpusKit. A
batch defaults to one room. The current room/chest cohort admits Normal/Elevated,
state-0…3, non-tombstoned sources and requires three distinct sources. Publication
and reading bind the room's membership signature (id, chest, state and tier per
admitted drawer); rewrite, removal and re-bin cannot expose an obsolete
generation. A write that changes a drawer's content (a dataset rewrite, an
expunge) marks its room's topics owed when it lands. Sibling rooms remain
independent. No source-vector family or transferred topic factor is introduced.

The duty batch builds from the rooms the duty census counts owed, not from a
walk of every room, and reads each room's cohort once per build: the build's
still-current checks compare the room's admitted membership (id, chest, state
and tier per admitted drawer), from one projected room read that returns only
those fields and loads no text. Content is immutable per id except through a
write that marks the room owed. The basis stores that membership signature; a
basis stored before it is owed once, and that wave runs as ordinary duty
batches through the give-way safe points. Status: not built; the build still
compares source revision and content digest. A build the store refuses (over its work budget,
or an empty vocabulary) is reported, pays nothing and stays owed; the batch
does not attempt it again until the duty is next counted fresh, so it never
holds the rooms after it and the settle loop ends. The wing lexicon duty
batch follows the same rules for wings (§ DUTY_LIFECYCLE).

The direct reader returns container results, coherent topic labels and bounded
authorized representative source evidence. It filters access before ranking and
returns explicit unavailability when the current generation is absent; it does
not silently use another signal. Room-topic quality/default adoption is distinct
from the implemented build/read/lifecycle contract.

### Qualification, filing review and canonical facts

`activateFactQualifier` installs an optional source-exact qualifier and filtering
policy. Qualification runs within the existing extraction duty, not as another
source scan. Only a qualified, language-admitted, complete whole-source negative
with an accepted derivation suppresses extraction. A complete positive routes
admitted shapes and retains exclusion proof. Missing/unsupported/unqualified,
failed or incomplete classification falls back to the full shaped request.
Classifier output is not itself fact coverage.

`activateLatticeScorer` and `runLatticeScoreBatch` produce bounded learned filing
suggestions under the current source, label catalog and policy revision. The
normal batch limit is 32 sources. Accepted suggestions are exposed by
`reviewLatticeScores` / `reviewActiveLatticeScores`; only explicit
`applyLatticeScores` / `applyActiveLatticeScores` may change filing. Apply checks
current source/work and expected revisions and carries actor/audit identity.
On a handle not in the estate registry, apply throws `estateNotOpen`. On an
open estate with no active scorer, it refuses each request.
A negative or unsupported attempt is not a positive suggestion. There is no
automatic reanchoring from model output. The scores come from LatticeLib's
lattice classifier (LATTICELIB_SPEC § 11), which the scorer reaches through the
process's model runtime and the mootai child; GeniusLocusKit holds no model code
for it and shares no engine with fact extraction.

`queryFacts` and `factQueryCoverage` expose canonical source-backed facts and
coverage through LocusKit's structured `FactQuery`/`FactQueryPage`. Catalog, shape
and predicate IDs are validated before querying. Canonical values preserve exact
evidence, polarity, modality and attribution; missing date components are not
invented. Superseded sources remain queryable as historical evidence with source
context; supersession does not rewrite predicate meaning. Stable pagination is
bound to the query snapshot. Accepted complete-empty and filtered-negative
coverage are explicit; absence of fact rows never proves completion. Legacy
coverage stays distinguishable from accepted current work.
Coverage reads the accepted result first: an accepted complete result counts as
complete and an accepted partial publication as partial. For a source with no
accepted result, coverage reads the extraction duty's attempt records only (no
artifact, coverage not complete). Every chunk the duty processes except a
filtered-negative one writes one, the publishing chunk included (a chunk that
finished inference is recorded as partial, because the source is complete only
once a publication is accepted), and no discard removes them. Coverage never
reads a publication's staged result, which a discard may remove, so a source
whose publication was refused or out-selected and then discarded still reports
partial.

### Transferred derivations and local acceptance

`DerivationTransferTables` declares source/artifact and coordination transport;
`DerivationSyncSession` installs/replays the receiver path. `reconcileDerivedArtifacts`
and `acceptTransferredDerivation` validate immutable envelopes and bounded parts
without loading receiving-device weights. Validation requires current source
revision, access/lifecycle, task/catalog/policy compatibility, exact evidence,
coverage, hashes and a locally trusted provider profile. Missing source/parts
remain waiting. Duplicate and reordered delivery can be retried idempotently.

**The acceptance cursor and the waiting bound.** Each
`reconcileDerivedArtifacts` / `reconcile_derived_artifacts` pass checks at most
`limit` result rows (1-256, default 64) after the acceptance cursor (local
checkpoint stream `p14-derivation-acceptance`, job `cursor`, never synced), in
result-ID order, and moves the cursor to the last row it read whatever that row's
disposition. A pass that finds no row after the cursor writes an empty cursor, so
the next pass starts at the first row: the cursor laps the table. Every waiting
and every refused row is therefore checked again once per lap. That is the bound
on a waiting row in both ports: one check per lap, at most `limit` rows per pass,
and no expiry. A waiting row stays unaccepted until a lap finds it acceptable, or
it goes stale or is refused; it is never refused for having waited. An accepted
row costs a few row reads to check again (its result, the active fact-extractor
recipe for a fact result, the source drawer, the work key's acceptance pointer and
the result it names), then `retained`, with no artifact or qualification-proof
validation. A row whose policy is gone, whose source turned ineligible, or whose fact refresh
LocusKit's audit gate refuses reports refused, a changed source stale, a gone source waiting, and an unreadable source
row invalid, on each lap instead.

**An unreadable stored row is invalid, and the pass moves on.** A
`DerivationStoreError.invalid` / `DerivationStoreError::Invalid` raised while one
row is checked counts that row `invalid` and the pass continues to the next row, in
both ports. The cases: an envelope, artifact or cited qualification receipt that
does not decode (a cited receipt also when its identity or row digest does not match), and an acceptance pointer that does not match the result it names
(its result digest, work key or source revision; "accepted pointer mismatch", or a
pointer without its rank or result id). The cursor therefore passes such a row and
checks it again once per lap like any other. A storage failure, or another LocusKit refusal on the refresh path (source mismatch, identity collision, a transferred fact bound to another work key), still ends the pass
with an error, and the cursor stays where it was.

**Inbound drawer bits 27, 28 and 29 are this device's.**
Bit 27 (span indexed), bit 28 (facts extracted) and bit 29 (facts rejected) describe
work this device did, under its own encoder, active recipe and acceptance; a peer's
value means nothing here. The rule lives in LocusKit's inbound sync seam, not in GLK
(LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS): `InboundSyncStorage` in both ports.
In Swift it sits under `SensitivityFilteredStorage`, which every Swift sync
composition installs under the engine (the daemon sync composition and the app sync
controller beneath `DerivationSyncStorage`, the daemon federation session directly);
a Rust composition installs it, under LocusKit's Rust `SensitivityFilteredStorage`
(the inbound ceiling, LOCUSKIT_SPEC 3.71.0), beneath `DerivationSyncStorage` in the
same order. Rust `DerivationSyncStorage::permits_outbound` does not read that ceiling:
it refuses a source whose sensitivity raw is anything but normal (0) or elevated
(16), an off-tier raw such as 8 included. Swift refuses a tier above
`filtered.syncCeiling`. The two agree at the elevated ceiling for every tier
raw. No Rust product
path syncs; the Rust outbound ceiling is a pending ruling.
`DerivationSyncStorage` passes inbound rows through unchanged. In short: this device
keeps its own bits when it holds the row with the same content and content kind; a
new row, or one whose content or kind changed, arrives with the bits clear (owed
here); a content change sent without a bitmap clears the stored bits; a bitmap sent
as any type other than an integer is refused (the engines count and log the record
and move past it); the rewrite never ships back. So a peer's set bit never takes a
source out of local span-encode or extraction debt. A peer's result that this
device accepts does not set bit 28 in the receiver; this device's own duty settles
the source from it when it is the same configuration (§ FACT_EXTRACTION_DUTY, peer
settle), so the receiver's writes never echo.

**Table-presence fact is forwarded, never inferred.** `DerivationSyncStorage` forwards `hasNoTables()` / `has_no_tables` directly to its wrapped base in both ports. The answer is the base's: a `true` or `false` passes through unchanged, and an error the base raises reaches the caller unchanged, with the base called once per call. The wrapper catches no error, turns none into an empty or false answer, and derives the answer nowhere else: not from named tables, the schema ledger, a cache or a catalog query of its own. What counts as a table on each backend is PersistenceKit's contract (its storage fact, S-243 and S-252); GLK restates none of it. Gates: the Swift `DerivationSyncStorageForwardingTests` and the Rust `derivation_sync_storage_forwarding` module, each with a recording base.

**Derivation observer failures are reported, never retracted.** The outbound
observer on `DerivationSyncStorage` treats an authorizer error as neither a permit
nor a denial, as CONVERGENCEKIT_SPEC I-14a does. When the authorizer throws on an
observed insert or update of a derived table, the change is withheld: the observer
yields nothing for it, sends no delete, and retracts no row already exported. It
reports one `authorizerError` failure (table, row key, event and the error's
description) and does not retry the change. A permitted change passes unchanged,
and a denied update still becomes a body-free delete while a denied insert is still
withheld; an update whose known changed columns are all excluded from sync for its
table (`DerivationTransferTables`) is dropped before the authorizer runs, so it is
neither sent nor retracted, in both ports; deletes pass through as body-free deletes. The inbound delete path (`deleteSync` /
`delete_sync` through the wrapper's row store) does not swallow an authorizer error:
the error reaches the caller, the delete does not run, and the row stays, in both
ports. Nothing is reported to the failure reporter on that path.

**Derivation observer delivery threads.** In Rust, every `drawers` and derived-table `observe()` stream is delivered from one process-wide driver thread. The thread starts on the first `observe()` of `drawers` or a derived table and exits when no stream is registered, so the thread count no longer grows with `observe()` calls. Before this change each call started its own thread, polling every 50 ms, that lived until the owning storage dropped. Streams share that thread, so a slow source-access check or reporter on one storage delays delivery on every other storage in the process (head-of-line blocking, accepted). A panic in one stream's storage call, source-access check or reporter ends that stream only and disconnects its consumer; pending abandonment reports are attempted under panic protection, but are best-effort if the reporter panics. A driver thread-start failure returns a storage backend error from `observe()` without registering the stream or leaving the registry marked as running. Per-stream ordering and the withhold, report, retry and abandon semantics above are otherwise unchanged. The ports differ in how a dropped stream ends: Swift ends a dropped stream's base subscriptions at once through `onTermination`, which cancels the stream's tasks (no polling), while Rust notices a dropped consumer only on the next send to it, because std `mpsc` offers no other signal, so its registry entry lives until then or until the owner drops. Gates: Rust `derivation_observer_thread_bound_tests::observe_calls_leave_a_bounded_thread_count` (child process, OS thread count, at most 2 extra threads after 200 `observe()` calls); Swift `DerivationObserverThreadBoundTests.observeCallsLeaveABoundedThreadCount` (parity guard: base subscriptions end and no retry is pending; it passes from its first run because Swift never had a thread per stream).

**Per-stream delivery order.** A stream delivers a change that arrives while a
retraction scan is running only after the scan has sent all its deletes. The engine
stamps clocks in delivery order, so a stale delete delivered after a newer write
would win over that write on a peer. Swift runs one worker per `drawers` or
derived-table stream: it takes table changes, drawer source events and due retries
in the order they arrive, and finishes each one, a scan and every delete it sends
included, before it takes the next. Only the backoff wait before a retry runs beside
the worker; a retry that falls due joins the worker's queue. Rust gets the same order
by doing each stream's work on the driver thread above, one item at a time. The cost
is head-of-line blocking, accepted in both ports: a slow or stalled scan holds back
its stream's change delivery, and a new source event waits for the work ahead of it.
In Swift the delay stays within the one stream; in Rust it reaches every stream on
the driver thread.

**Failed retraction scans are retried in-stream.** A source-indexed retraction scan
that fails for a source id is reported as `retractionLookupFailed` with attempt 1,
and the source id is held pending for the stream. The first retry runs 50 ms after
the failure, the delay doubles with each further failure, and it is capped at 5000
ms (50, 100, 200, 400, 800, 1600, 3200, then 5000 ms for every later retry). Each
failed retry reports again with the next attempt number. A successful scan removes
the id from pending, and a new source event for a pending id runs the scan without
waiting for the backoff, after the work already queued ahead of it (per-stream
delivery order, above).
A scan succeeds only when it reads every page and the stream accepts every delete
it sends; a scan cut short by the stream ending leaves the id as it was. Pending ids
are held for the life of the stream. When the stream ends, by whatever path (the
consumer leaves, upstream finishes or disconnects, or in Rust the wrapper is
dropped), each id still pending is reported once as `retractionAbandoned` /
`RetractionAbandoned`, with the table, the source id and `attempts`, the number of
failed scans so far. An id that is not pending, including one whose scan succeeded,
is not reported. Swift reports from a task the stream's termination starts, once the
scans in flight have settled; its `retractions` throws `CancellationError` when
cancelled rather than return as if complete. Rust reports from the observer thread
as it exits, through the reporter captured when the stream was opened, so the report
arrives even after the wrapper is gone. No later stream rescans an abandoned id: the
report is the only signal that a peer may still hold facts derived from a source
that is now denied. A retried scan may send a delete that an earlier partial scan
already sent; the delete is idempotent.

**Swift observer-end test support.** An internal
`init(wrapping:sourceAccess:reportFailure:observerDidEnd:)` overload accepts an
optional synchronous `@Sendable () -> Void` callback. It fires once per drawer or
derived-table stream after abandonment reporting has finished and the worker, the
change and source feed tasks and the retry-timer task have exited, including the
retry-timer task's child group.
Cancellation alone does not fire it: an in-flight scan may still owe reporting.
Production construction installs no callback and keeps its unawaited cleanup
path. This is behavior-neutral test support, not a public lifecycle API. Rust's
process-wide observer driver needs no matching seam; its tests wait for the
stream entry to release its reporter.

**The failure reporter.** Every failure goes to the reporter the composition
injects, and no failure is thrown into the stream. In Swift the reporter is the
`reportFailure:` parameter of `init(wrapping:sourceAccess:reportFailure:)`, which
defaults to `DerivationSyncStorage.logFailure`: one OSLog error on subsystem
`com.mootx01.kit`, category `GeniusLocusKit`. In Rust, `with_failure_reporter`
replaces the reporter, and the default written by `with_source_access` is one
`eprintln!` line. `with_source_access(base, access)` is the only Rust constructor,
and the Swift initializer's `sourceAccess:` has no default: the caller always
supplies the access check, and neither port has an allow-all default. Both ports scan a changed drawer's retractions with the
drawer's exact text `id` when the change carries one, and otherwise with both UUID
spellings, uppercase and lowercase. Changes applied by sync are not scanned. The
suites `DerivationObserverFailureTests` (Swift) and `derivation_observer_failure_tests`
(Rust) cover these rules, including an uppercase text id that retracts, a failed
scan that is reported and retried, a pending scan reported abandoned once when the
stream ends (and a succeeded one not reported), and an authorizer error on an
inbound delete.

**A cited receipt not accepted yet waits.** A fact result's exclusion
reason is checked against the qualification receipts it cites (Swift
`validateQualificationProof`, Rust `validate_qualification_exclusions`, both
internal), with three outcomes: valid, waiting, refused. A cited digest with no
acceptance pointer here makes the result wait. This covers a receipt that has not
arrived and one whose ID sorts after the result's, so the same pass has not
reached it yet; the lap after the receipt is accepted accepts the result. A
dangling pointer (its result row is gone: the receipt was accepted here and later
discarded or retracted by sync; `derivation_acceptance` never syncs) also waits,
since the dangling-pointer scan may restore a survivor. Result IDs are content
digests, so about half of the fact results that cite a receipt sort before it;
each such result waits one lap, roughly (received results / `limit`) + 1 passes.
A pointer that names another source revision refuses, because the digest
covers the source revision. Every other
failed check refuses, and a refusal anywhere in the reason wins over a missing
receipt elsewhere in it. The local producer publishes only on valid, in both
ports: `FactDerivationAdapter`'s typed publication
runs the same check inside its guarded transaction, over that transaction's rows
and with no receiver policy, and refuses the publication otherwise, so a result
citing a receipt this device has not accepted is never published here.

**The upgrade rewind.** `mootx01 upgrade`, in its derivation quality rank
step (after the rank backfill and the outcome spellings, both ports), calls
`rewindDerivationAcceptance` / `rewind_derivation_acceptance`, which deletes the
acceptance cursor. The next receiver pass then starts at the first row and checks
every received row under the new build's rules, rather than at the end of the
current lap. It rewinds to the start, not to the first refused row, because no
disposition is recorded anywhere; the cursor holds only the last ID it read. The
rewind writes no content and runs no acceptance, and a second run changes nothing:
an accepted row is retained when it is checked again. To reach the cursor (it
lives in the estate's queue sibling) the Rust step opens an `EstateCoordinator`,
as the Swift step already opens the kit; that open does its usual drawer scan and
derived-row refresh.

**The received-artifact check reads artifacts only.** `prepare` calls the
receiver's artifact validator (Swift `validateReceivedArtifact`, Rust
`validate_artifact`) only when a result has artifacts. It checks fact-extraction
and lattice-score artifacts. Any other task's artifacts make `prepare` return
`invalid` (`artifact_contract_rejected`), which
includes a qualification receipt, since a valid receipt carries none.

**Fact-result `filedAt`.** A fact result's artifact (`facts-v1`,
`canonical-facts-v1`) carries each fact's `filedAt` in reference-date seconds,
seconds since 2001-01-01T00:00:00Z as a JSON double, computed from the stored
whole milliseconds as `ms / 1000 - 978_307_200` (Swift
`FactDerivationAdapter.factArtifactData` / `wireFiledAt`, Rust
`fact_artifact_bytes`). Every other derivation kind keeps
`DerivationIdentity.canonicalData`, which no other kind reaches with a date. A
receiver converts its stored row's `filedAt` by the same formula and requires the
two doubles to be equal. A row with no timestamp, a different millisecond, or an
artifact in another unit is refused (the result waits). A shared fixture pins both
ports' bytes (`Tests/Fixtures/adr032033/P14-fact-artifact-filed-at.json`).

**Duplicated keys.** Swift's `JSONDecoder` keeps a repeated key's first
value and serde_json keeps its last. So both receivers refuse received derivation
bytes in which any object, at any depth, names a key twice. Received bytes are a
result envelope, every artifact the receiver reads and the JSON bodies inside a
received `coverage.reason` (`qualified-routing-v3:` and `template-selection-v1:`).
Keys are compared after JSON string unescaping, as exact Unicode scalars with no
normalization: `"\u0061"` and `"a"` are one key, and a precomposed and a decomposed
`é` are two. A key the scan cannot decode refuses the bytes too. The scan is
FactExtractionKit's `FactJSONKeys.hasDuplicate` / `json_has_duplicate_keys`. It
runs on the received bytes before the typed decode, in one entry point per port
(Swift `ReceivedJSON`, Rust `derivations::received_json`). A refusal is that
port's ordinary decode error, so it takes each site's existing path:
- an envelope fails `DerivationStore.result` (Swift throws `DecodingError`, Rust
  returns `DerivationStoreError::Invalid`), and the receiver records the result
  `invalid` in both ports;
- an artifact fails the receiver's artifact check and is `invalid`;
- a restore candidate is skipped;
- sync admission names no source;
- coverage reports an error.

Envelopes are checked at every read, because the envelope column holds staged and
synced rows alike. Locally staged artifacts are not re-checked, because no local
encoder can write a key twice: `DerivationIdentity.canonicalData` and
`FactDerivationAdapter.factArtifactData` are `JSONEncoder`s, and Rust
`canonical_data` rebuilds a `serde_json::Map`. A shared fixture pins the refused
and accepted cases (`Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json`).

**Dictionary keys and received text.** Two more refusals run in the same
entry point, on the raw bytes before the typed decode:
- **A non-ASCII key at a dictionary position, both ports.** Swift's `[String: _]`
  decode compares keys with `String ==`, which treats canonically equivalent strings
  as equal (a precomposed and a decomposed `é`, `K` and the Kelvin sign U+212A), so
  Swift keeps one of two such keys where a Rust map keeps both. A key holding a
  scalar above U+007F, after unescaping, is refused inside an object at a declared
  dictionary position of the received document:
  - envelope: `coverage.coveredRangesByShape`;
  - `canonical-facts-v1`: `canonicalValues`, and `canonicalValues.*.template_payload.fields`;
  - `qualified-routing-v3:` body: element 1 (the selections map), and
    `[1].*.coveredRangesByShape`.

  `facts-v1`, `fdc-score.v2` and the `template-selection-v1:` body have no
  dictionary position. Every other object keeps exact-scalar keys, so a non-ASCII
  key in a struct position (a fact object) is accepted. The positions are one list
  per port (Swift `ReceivedJSON.dictionaryPositions`, Rust
  `received_json::dictionary_positions`), each received type names its document,
  and a test per port fails when a received type gains a dictionary field the list
  does not hold.
- **Nesting deeper than 64, both ports.** The scan refuses containers nested past
  64 levels (FactExtractionKit's `maximumNesting` / `JSON_MAXIMUM_NESTING`) before any
  per-container work, and holds no path per container, so its cost is linear in the
  received bytes. serde_json refuses nesting past 128 and Swift's `JSONDecoder` reads
  deeper, so the cap also removes that split.
- **Text both ports read alike, Swift only.** Swift's `JSONDecoder` reads a leading
  byte-order mark, UTF-16 and UTF-32 text, and a comma before `}` or `]`; serde_json
  refuses all three. Swift refuses bytes that start with a BOM, hold a raw byte below
  0x20 other than tab, line feed and carriage return (every UTF-16 or UTF-32 JSON
  text holds a NUL), or put a comma before a closer. Rust needs no rule. Outside
  integer positions number literals are not bounded; at an integer position an
  Int64 literal is required, so a 19-digit Int64 bitmap inside the range is
  accepted in both ports.

The refusals take each site's existing rejection path, as for a duplicated key.
The shared fixture names the rule each case tests.
The receiver's `fdc-score.v2` reads in the lattice suggestion path (Swift
`LatticeScoring`, Rust `lattice_scoring`) decode through the same entry point.

**Confusable keys, escapes, identifiers and integers.** Four more refusals
run in the same scan, in both ports:
- **A confusable scalar in any key.** Swift's struct decode matches a field name
  under canonical equivalence, so a key spelled with U+212A KELVIN SIGN reads as a
  field whose name holds `K` (`workKey`, `foreignSourceKey`, `scoreKind`), where
  serde_json matches exact bytes and ignores it. A key holding U+212A KELVIN SIGN,
  U+037E GREEK QUESTION MARK or U+1FEF GREEK VARIA after unescaping is refused at
  any position. These are the only scalars whose canonical decomposition is all
  ASCII, so they are the only way a non-ASCII key equals an ASCII field name. They
  are one named constant per port (Swift `ReceivedJSON.confusableKeyScalars`, Rust
  `received_json::CONFUSABLE_KEY_SCALARS`). This is the one exception to the
  no-Unicode-tables rule, and a Swift test derives the set over every scalar and
  pins it. Non-ASCII keys elsewhere keep exact-scalar comparison.
- **A bad escape in any string.** Every string, key or value, named by the type or
  not, holds only `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, or `\u` with four hex digits, and
  a surrogate escape is a high one followed by a low one. Swift's `JSONDecoder`
  skips a value the type does not name without reading its escapes. serde_json
  refuses a bad escape letter anywhere and an unpaired surrogate in a
  `serde_json::Value`, but skips the surrogate in an ignored value.
- **An integer position holds an Int64 literal.** At each integer field of a
  received type the value is an optional minus and `0` or a digit 1 to 9 followed
  by digits: no fraction, no exponent, no leading zero, no `-0`, no other JSON kind,
  and between -9223372036854775808 and 9223372036854775807. Swift's `JSONDecoder`
  reads `1.0` and `1e2` into an integer field. Rust reads fact integers from a
  `serde_json::Value`, where a float, a string, `-0` or an out-of-range literal
  reads as no integer and the fact read stores 0, so the range is checked in the scan,
  not left to a decoder. A 19-digit Int64 bitmap inside the range is accepted.
- **An identifier position holds an ASCII string.** At each identifier field of a
  received type (fact ids, digests, extractor and schema names; the envelope's
  ids, `qualityProfileId`, work-key and source-revision fields, artifact ids and
  kinds, requested shape ids; the canonical value's catalog, shape and predicate
  ids, template names and string enums; the lattice score's ids, codes and enums)
  the value is a string that is ASCII after unescaping, and no other JSON kind.
  Swift compares ids with `String ==` and Rust compares bytes, so a Kelvin-sign id
  would match an ASCII `K` id in Swift only. Text fields (a fact's subject,
  predicate, object, evidence quote and search projection; a canonical value's
  normalized value, attribution, speaker, conversation date and template field
  values; `coverage.reason`) are not identifiers.

The integer and identifier positions are one list each per port (Swift
`ReceivedJSON.integerPositions` and `identifierPositions`, Rust
`received_json::integer_positions` and `identifier_positions`), beside the
dictionary list. A test per port fails when a received type gains an integer field
the integer list does not hold, or a string field that neither the identifier list
nor the text list holds. Stored envelopes are read through the same entry
point. Every identifier an envelope carries is written as ASCII (ids, digests,
`content-kind:N`, catalog, recipe and package names), so populated estates are
unaffected. The three splits left open here are ruled and closed in 4.68.0 (2026-10-05)
(below).

**Text and number fields, ASCII at write time, byte comparison, fdc-score keys.**
The three rules, plus the `fdc-score.v1` key fix:
- **A text position holds a string; a number position holds a number, both
  ports.** At each text field of a received type the value is a JSON string of any
  content, and at each real-number field a JSON number literal; any other JSON
  kind, null included, is refused in the same scan. Rust reads facts from a
  `serde_json::Value`, where a non-string `subject`, `predicate`, `object`,
  `evidenceQuote` or `searchProjection` read as "" and a non-number `filedAt` as
  0. Swift's typed decode refused most of these, but read a null `evidenceQuote`
  or `searchProjection` as "". Text positions:
  - a fact's five text fields (`facts-v1`, and `canonical-facts-v1` `facts[*]`);
  - envelope `coverage.reason`;
  - a canonical value's `normalized_value` and `attribution`;
  - its `template_payload.conversationDate`, `speaker` and `fields.*`;
  - its `sourceAttributionProof.speaker`;
  - the `qualified-routing-v3:` body `[1].*.reason`.

  Number positions:
  - `filedAt` in both fact documents;
  - `template_payload.confidence` and `finder_confidence`;
  - `fdc-score.v2` `scores[*].rawScore`.

  The routing body's element 0 is not a text position. A writer writes null
  there for "no exclusion reason", and the reason grammar checks its form
  (§ Exclusion-reason grammar). A Bool field is
  unscanned. The lists are Swift `ReceivedJSON.textPositions` and
  `numberPositions`, Rust `received_json::text_positions` and `number_positions`.
  The completeness test per port now equates every string field with the
  identifier plus text lists, and every real-number and date field with the
  number list. A fact key that is absent is not a wrong kind; since this specification's 4.69.0 (2026-10-05) both
  ports refuse a fact missing `id`, `subject`, `predicate`, `object`,
  `sourceDrawerID` or `filedAt` (below).
- **Envelope identifiers are ASCII when written, both ports.**
  - `DerivationResult` init / `DerivationResult::new` refuses a non-ASCII value at
    every envelope identifier field:
    - the producer device, package, provider recipe and quality profile ids;
    - the work-key and source-revision fields;
    - each artifact reference's id, kind and digest;
    - each requested shape id;
    - each `coverage.coveredRangesByShape` key (a dictionary position).

    The refusal is `DerivationStoreError.invalid` / `Invalid`, naming the wire key
    (`"non-ASCII identifier producerDeviceId"`).
  - The configuration that supplies these values is refused when it is set,
    with `GeniusLocusKitError.invalidManifest(key:detail:)` /
    `InvalidManifest { key, detail }` naming the setting:
    - `configurePreferredWorker` / `configure_preferred_worker` checks
      `localDeviceId`, so a device named "Bob’s Mac" is refused there;
    - three activations check `packageId`: `activateFactExtractor` /
      `activate_fact_extractor` (`modelID@modelVersion`), `activateLatticeScorer`
      / `activate_lattice_scorer` and `activateFactQualifier` /
      `activate_fact_qualifier`.

    Rust's configure and lattice activation return `String` and carry the
    error's Debug text.
  - A drawer whose udc code or parent id is not ASCII makes the lattice
    `contextRevision` non-ASCII. The lattice worker defers that one source before
    the scorer runs (Swift `WorkKey.identifiersAreASCII`, Rust
    `identifiers_are_ascii`). It no longer fails the envelope build and the
    whole pass. Before this specification's 4.68.0 (2026-10-05) that envelope was written and every receiver
    refused it.
- **Received text compares as UTF-8 bytes, Swift.**
  - Swift's `String ==` treats canonically equivalent spellings as equal; Rust
    compares bytes. Every Swift comparison that takes received text now compares
    UTF-8 bytes (GLK `ReceivedText`, LocusKit `DrawerStore.sameText` /
    `sameValue`):
    - the receiver's claim and column checks against the stored row, including
      `searchProjection`;
    - `predicate_id` against `predicate`, and the shape's predicate list;
    - the received canonical value against its normalization, and the stored
      canonical value against the expected one (whole values: `==` plus the bytes
      of every string they hold);
    - FactExtractionKit's attribution proof: quote search, header and speaker,
      token sets, attribution;
    - LocusKit's identity inheritance, refresh and retirement;
    - the exclusion reason, in the receiver's qualification proof and the
      fact-coverage check. It is split on bytes with empty pieces kept, as Rust's
      `split` / `split_once`. A `Character` split would read U+037E GREEK QUESTION
      MARK as `;` and drop an empty clause or shape id that Rust refuses. Since
      4.70.0 (2026-10-06) both ports read it through one grammar (§ Exclusion-reason grammar).
  - Separately (a proof-strength rule, not a comparison): for a whole clause the
    receiver's qualification proof requires of the cited qualification no artifact
    refs, a valid coverage, and each excluded shape requested and covered over the
    whole source, in both ports.
  - The canonical normalizer's own text processing (grapheme counts, lowercasing,
    month-name lookups) is unchanged; it is not a comparison of received fields.
- **`fdc-score.v1` keys are Swift's in both ports.** Rust's `LatticeScoreResult`
  renames `packageId`, `providerRecipeId`, `catalogId`, `policyProfileId` and
  `coverage.coveredLabelIds` to `packageID`, `providerRecipeID`, `catalogID`,
  `policyProfileID` and `coveredLabelIDs` (LATTICELIB_INTERFACE 1.9.0). Before
  this, neither port decoded the other's artifact. The Rust identifier list follows
  the new keys. A shared fixture (`Tests/Fixtures/adr032033/P10-fdc-score-artifact.json`)
  decodes in both ports and re-encodes to its own bytes, which the receiver's
  artifact check requires. The number split and the stored old-spelling
  artifacts this left are closed in 4.69.0 of 2026-10-05 (`fdc-score.v2` and re-scoring, below).

**Exclusion-reason grammar.** A typed fact result that skipped shapes on a
qualifier's word, or routed a chunk to a template subset, says so in
`coverage.reason`. Both writers, both receivers and both coverage checks use one
grammar (Swift `ExclusionReason`, Rust `derivations::exclusion_reason`):

```text
reason     = exclusions / legacy / routing
exclusions = "qualified-exclusions-v2:" clause *( ";" clause )
legacy     = "qualified-exclusions-v1:" whole *( ";" whole )   ; read only
routing    = "qualified-routing-v3:" JSON [ (exclusions-string / null), selections ]
clause     = whole / scoped
whole      = digest "=" shapes
scoped     = digest "@" range *( "," range ) "=" shapes
range      = uint ":" uint                    ; start < end
uint       = "0" / ( %x31-39 *DIGIT )         ; fits a signed 64-bit integer
digest     = 64( DIGIT / %x61-66 )            ; a work-key digest, lowercase hex
shapes     = shape *( "," shape )
shape      = 1*( %x61-7A / DIGIT / "_" / "-" )
selections = JSON object, at least one member, each key a digest and each
             value a DerivationCoverage
```

- **Meaning.** A whole clause cites a whole-source qualification
  (`filteredNegative`, base classifier policy) that covers each named shape over
  `[0, N)`. A scoped clause cites a chunk qualification (reason
  `qualification-scope-v1:<start>:<end>`, its work key derived from the base key,
  the shapes and the scope) whose scope is the clause's one range. A routing
  reason adds template-selection receipts (`completeEmpty`, reason
  `template-selection-v1:[catalog, ids, scope]`), each of which must be accepted
  with exactly the coverage named. Element 0 of the routing body is a v2 reason or
  null; never v1, never routing again.
- **Parse.** On bytes in both ports. Every separator is ASCII, so U+037E GREEK
  QUESTION MARK is never a separator, and it is not a shape byte, so a clause
  holding it is refused. Any other prefix, an unknown version included, is
  refused. Shared fixture: `Tests/Fixtures/adr032033/P14-exclusion-reasons.json`
  (44 cases with their parses). A scoped clause may list several ranges, but no
  receiver or coverage check accepts one: each requires exactly one range, the
  cited chunk's scope, and Rust files one key per chunk. Multi-range clauses are
  parse-only. A chunk receipt's `qualification-scope-v1:` numbers are read with
  the same canonical `uint` (no sign, no leading zero) in both ports.
- **Writers.** Rust writes v2 (scoped clauses) or the routing form, as before. A
  Rust checkpoint key with no recorded range (written before ranges were recorded,
  when every exclusion cited a whole-source qualification) is written as a whole
  clause; before this specification's 4.70.0 (2026-10-06) it was written `digest@=shapes`, which no reader parsed.
  Swift writes v2 the same way: a complete positive plan files a chunk
  qualification for exactly the shapes it did not route, over the chunk's UTF-8
  byte span (`publishExclusions`, the twin of Rust `publish_exclusions`), and the
  fact result cites it with a scoped clause; a receipt that is not accepted is not
  cited, and every shape is extracted. A Swift checkpoint key with no recorded
  range is written as a whole clause, as in Rust. A checkpoint whose cited chunk
  qualifications are not the current qualifier's, or are not accepted here as
  negatives, restarts in both ports. Swift writes no routing form (its qualifier
  makes no template selection) and files no chunk negative for a negative plan
  over part of a source.
- **Stored v1 reasons read as current.** A v1 body is a v2 body whose clauses are
  all whole, with the same meaning in both ports, so it parses to the same value
  (a `@` under v1 is refused). Nothing stored is re-derived. Neither port writes v1.
- **Receivers.** Both ports accept chunk qualifications and template selections
  from a peer: the receiver policy derives the chunk or selection policy from the
  trusted base classifier policy (`scopedQualificationPolicyRevision`,
  `templateSelectionPolicyRevision`), never one configured per chunk, and a chunk
  never occupies the base whole-source key; `prepare` accepts a scoped negative or
  a template selection on its own scope rules and refuses a template-selection
  reason that does not hold one (`invalid_template_selection`). Swift gained these
  in 4.70.0 (2026-10-06); Rust had them.
- **Coverage.** A clause is current when its digest is the work key the current
  qualifier would file it under: the current base key for a whole clause, the
  scoped key derived from the base key, its shapes and its one range for a scoped
  clause. A clause whose shapes the query does not ask for does not matter. Every
  template selection must be the base key under its selection policy, whatever
  the query asks for. With no filtering qualifier, an overlapping clause or any
  selection is not current. Before this specification's 4.70.0 (2026-10-06) both checks read v1 only, so every Rust
  result with exclusions counted as not current in Rust's own coverage.
- **Across ports: exchange.**
  `Tests/Fixtures/adr032033/P14-exclusion-cross-port.json` holds each port's
  receipts and fact result as it writes them, the classifier's identity inputs and
  a receiver's `qualified-workers.json`. With a receiver configured from that
  file, in either port, the other port's typed fact result passes the policy step
  (trusted profiles and the typed revision), `prepare`, the qualification proof
  check and the derivation commit, is read as the local current typed result, and
  counts its exclusions current against the base key the receiver computes
  itself. The tests drive those steps at the derivation store; they do not run a
  mounted estate's received fact-row validation or the LocusKit fact commit, whose
  inputs these identities do not change. Both identities are one value in both
  ports:
  - **Typed fact work key.** Task `fact-extraction`, recipe
    `canonical-shaped-grounded-v1`, the shape catalog, and target policy revision
    `fact-catalog-v1:<shape catalog digest>:partial-facts-v1`
    (`typedTargetPolicyRevision` / `typed_target_policy_revision`). Each receiver
    configuration names that one revision. A Rust build before this specification's 4.74.0 filed
    `fact-catalog-v1:<digest>:qualified-exclusions-v3`; `mootx01 upgrade`
    re-derives those results (§ Estate format 1.16, typed fact identity).
  - **Whole-source qualification work key.** Task `fact-qualification`, recipe
    `shape-classifier-v1`, the shape catalog, and target policy revision = the
    SHA-256 (lowercase hex) of the exact bytes of one JSON array of twelve parts,
    in this order: the qualifier's package id, provider recipe id, task recipe id
    and execution identity; the shape catalog digest; the policy's profile id,
    mode (`shadow` / `filter`) and qualified-for-filtering (a JSON boolean); the
    languages (a JSON array sorted by UTF-8 bytes); the language hint; the
    positive and negative thresholds' IEEE-754 bit patterns in lowercase hex. A
    missing execution identity or hint is `null`, distinct from `""`. The bytes
    are each port's canonical JSON (`DerivationIdentity.canonicalData` /
    `DerivationIdentity::canonical_data`: no `/` escaping, non-ASCII as UTF-8),
    pinned by `Tests/Fixtures/adr032033/P14-qualification-work-key.json`, with
    cases holding `|`, `,`, `/`, `"`, `\`, control characters, two spellings of
    one letter, missing and empty values. JSON string escaping makes the encoding
    injective, which the `|` join both ports used before this specification's 4.74.0 was not. No production qualifier exists in either port, so no
    stored qualification negative carries an earlier key.
  - The scoped (chunk) and template-selection keys derived from the base key are
    unchanged: their joins carry the hex base, integer ranges and shape ids from
    the `[a-z0-9_-]` alphabet, so they were already injective.
  - **The typed revision no longer versions the reason grammar.** One revision
    now covers producers that write different reason forms (both ports scoped v2
    clauses, and a whole clause for a checkpoint key with no recorded range; only
    Rust `qualified-routing-v3:` and template selections), so compatibility rests
    on the reason prefixes. Rule: a new reason
    form or artifact shape inside a typed fact result ships with its reader in
    both ports before either port writes it, or it bumps
    `typedTargetPolicyRevision` / `typed_target_policy_revision` in both ports.
  - The extraction recipe identity (`providerRecipeId`) differs by port by
    design: Rust's names three behaviours Swift does not
    have and its qualifier's template catalog. Both ports encode it the same way
    (§ FACT_EXTRACTION_DUTY, the host recipe id). A receiver names the producer's
    recipe id in its catalog; typed-result currency does not read it.
- **Activation.** `activateLatticeScorer` / `activate_lattice_scorer` refuse a
  non-ASCII policy `catalogId` or `policyRevision`, and Rust
  `activate_fact_qualifier` a non-ASCII `templateCatalogId` (the qualifier's
  template catalog, when it has one), with `invalidManifest` naming the setting.
  Swift's qualifier has no template catalog.

**Re-scoring, fdc-score.v2, activation ids, missing keys, query proof.**
- **An invalid accepted score is re-scored, both ports.** The lattice worker and
  its owed count (`runLatticeScoreBatch` / `run_lattice_score_batch_with_execution`,
  `latticeScoreOwedCount` / `lattice_score_owed_count`) treat a work key's
  accepted result as settling its source only when it is readable. A complete
  result whose `prepare` with the score validator is `invalid` (any
  `fdc-score.v1` artifact, Rust's spelling before 4.68.0 (2026-10-05), a malformed artifact) does
  not: the source is owed, scored again, and the new result replaces that
  pointer through `DerivationStore.commitReplacingInvalid` /
  `commit_replacing_invalid`, whatever the stored rank or result-ID order. The
  provider-upgrade path replaces it the same way. Parts still arriving
  (`waiting`) or a profile no longer qualified (`refused`) is not invalid. The
  validator also applies the current policy and catalog (`valid_score`), and the
  per-profile minimum score is not part of the work key: raising a threshold
  without bumping `policyRevision` makes accepted results below it invalid, so each
  such source is scored once more (a refused re-score settles as filtered-negative
  and keeps the old pointer; an accepted one replaces it). There is no reader for
  any old artifact form. A re-score that comes back negative or
  unsupported settles the source through the existing attempt check; one whose
  result is invalid again is scored again on the next pass. Each accepted source
  costs one `prepare` per scan (part reads, digest, decode), at most 4 096
  sources per owed count.
- **`fdc-score.v2`, both ports.** Both ports write and accept only the kind
  `fdc-score.v2` (Swift `LatticeSuggestionAdapter.artifactKind`, Rust
  `ARTIFACT_KIND`); the artifact id stays `fdc-score-v1` and the reference's
  `contractVersion` stays 1, since the kind carries the format version. The
  bytes are the `LatticeScoreResult` canonical encoding with every `rawScore` in
  Swift `JSONEncoder`'s number form: `Double.description` without a trailing
  `.0`. The digits are the shortest that read back to the value; when two
  such strings are equally close, the one with the even last digit
  (0.5 + 2^-17 is `0.5000076293945312`; Rust's own formatter takes the other).
  Decimal for zero and 1e-4 <= |x| <= 2^53 (`0`, `-0`, `1`, `0.0001`,
  `9007199254740992`), exponential otherwise with a sign and at least two exponent
  digits (`9.99e-05`, `1e-07`, `5e-324`, `9.007199254740994e+15`, `1e+16`). Rust
  writes it through `DerivationIdentity::canonical_data_swift_numbers`; both
  receivers' re-encode checks use the same form, so one score has one byte form
  and one digest. The shared fixture `Tests/Fixtures/adr032033/P10-fdc-score-numbers.json`
  pins 27 values (the nine ruled edge values, the boundaries and four exact ties)
  in both ports,
  and `P10-fdc-score-artifact.json` holds a v2 artifact with an integral and a
  sub-1e-4 score that both ports write byte for byte. A v1 artifact fails
  validation and is re-scored (above).
- **Recipe and profile ids are refused at activation, both ports.** With the
  package id, each activation refuses a non-ASCII value that becomes an
  envelope `providerRecipeId` or `qualityProfileId`, with
  `GeniusLocusKitError.invalidManifest(key:)` naming the setting:
  - `activateFactExtractor` / `activate_fact_extractor`: `recipeId` (the recipe
    id, which roots `providerRecipeId`) and `providerId` (the spec's provider id,
    part of `qualityProfileId` `provider:model:version`);
  - `activateFactQualifier` / `activate_fact_qualifier`: `providerRecipeId` and
    `profileId` (the policy's profile id);
  - `activateLatticeScorer` / `activate_lattice_scorer`: `providerRecipeId` and
    `policyProfileId`.

  Since this specification's 4.70.0 (2026-10-06) the lattice policy's `catalogId` and `policyRevision` and the Rust
  qualifier's template catalog id are refused too (§ Exclusion-reason grammar,
  activation). The qualifier's task recipe id is hashed into the work key and never
  reaches an envelope as text.
- **A received fact missing a required key is refused, Rust.** Swift's typed
  `KGFact` decode requires `id`, `subject`, `predicate`, `object`,
  `sourceDrawerID` and `filedAt`. Rust reads received facts from a
  `serde_json::Value` and took a missing key as "" or 0; it now refuses such a fact
  in the artifact check (both fact artifacts) and in the fact read
  (`received_kg_facts`). Optional keys keep their defaults in both ports. The
  typed received documents (envelope, coverage, canonical values, template
  payloads, proofs, score) already refuse a missing non-optional field in both
  ports. Shared fixture: `Tests/Fixtures/adr032033/P14-missing-key-artifacts.json`.
  The other way round, Rust now reads the optional bitmaps as Swift does: an
  absent `adjectiveBitmap`, `provenanceBitmap` or `operationalBitmap` is 0 in the
  artifact and row checks, and assertion raws 4-7 (reserved) read as asserted;
  contradicted (3) is checked as inferred in the artifact check and refused in the
  row check, in both ports.
- **The query proof matches the receiver's.** LocusKit's `Estate.queryFacts`
  checks a stored fact's attribution proof (LOCUSKIT_SPEC 3.41.0); its Swift copy
  now has the receiver's definition, so a fact accepted from a Rust peer is
  visible to a query and a fact the receiver refuses is not shown.

**Refreshed facts.** Each transferred fact must be grounded and declared
by its result: the evidence bytes are the quote, the Unicode-scalar offsets name
the same span, the extraction schema is non-empty and the extractor model and
version are those of the result's package (`model@version`; Swift
`validEvidence`, Rust `fact_evidence`). The receiver's row check then compares
each artifact fact with the stored row of the same id. The claim (source,
subject, predicate, object, source digest, evidence quote) must match. A
withdrawn machine row agrees and is never written. A row whose marker and binding
both name the arriving result must equal the artifact on every compared column
(history fields, extractor and schema, projection, evidence offsets, bitmaps,
template mask, binding, canonical value and `filedAt`, in both ports) except operational bits 14 (span vectors), 15 (the review state) and 17-36 (the filed-access floor, 4.92.0; bit 36, its per-field mark, 4.94.1). Those belong to each device (Swift
`receiverLocalOperationalBits`, Rust `RECEIVER_LOCAL_OPERATIONAL_BITS`): sync is
append-only, so a review reaches a peer only inside a row's first arrival, and the
floor is recorded by each device on arrival (from the sender's floor and the fields
filed stricter than the held source, 4.94.0) and on its first re-grade
(LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor). A row
whose marker or binding names another result, with a binding of the same work
key, is a producer's identity refresh, which never arrives itself because
`kg_facts`, bindings and canonical values sync append-only and each arrives on
its own: it agrees when it is an active-cluster machine row, and a fact result
commits through LocusKit `refreshTransferredFacts` / `refresh_transferred_facts`,
which refreshes and rebinds those rows (actor `derivation-receiver`) in the same
transaction as the commit, so a marker and a binding from different refresh
generations are repaired. A row bound to another work key is never taken over.
A result that is not accepted writes nothing. `acceptTransferredDerivation` /
`accept_transferred_derivation` take this device's `now` (the reconcile pass
passes its own), which stamps the refresh's audit event; a peer's `createdAt`
never moves this device's clock.

A durable local acceptance/ready projection gates protocol-bound facts, including
ordinary fact reads. A receipt or an independently synced fact row cannot bypass
that gate. Accepted pointers, QueueKit leases, debt and checkpoints remain local.
Manual/unbound facts retain their existing semantics. Source withdrawal, expunge
and access changes revoke visibility independently of receipt arrival; stale or
lower-ranked late results cannot restore it. Receiver policy comes from the
local `qualified-workers.json` catalog and explicit classifier contracts, not a
remote advertised rank; equal-rank fact results are separated by this device's
active fact-extractor recipe (§ Common identities and local acceptance). Matching includes package, provider recipe, contract,
language and shapes as well as quality-profile identity.

**Per-result quality rank.** Each device records in
`derivation_results.quality_rank` the rank its own acceptance gave a result:
`DerivationStore.commit` writes it for an accepted or a retained result, and a
row the device never ranked stays NULL. The rank is receiver policy, so the
column is excluded from sync (`DerivationTransferTables`: `excludedColumns` /
`with_excluded_columns`). A peer's rank never arrives, this device's never
leaves, and an update that changes only the rank enqueues no outbound change in
either port's federation engine.

**Restoring the best survivor.** When an acceptance pointer names a result whose
row is gone (a discard or retraction that arrived by sync), the receiver
restores the best surviving result for that work key. The candidates
(`DerivationStore.restoreCandidates` / `restore_candidates`, at most 64) are the
results this device ranked, best stored rank first, then the lower result ID;
then, while the limit allows, the publications it never ranked (rows retained
before format 1.16 and rows it has not evaluated), lower result ID first. Only
publications count toward the limit: the duty's attempt records can never be
accepted, so they are skipped however many there are. The ranked read runs its
filter, order and limit in the storage query; the unranked read pages in
result-ID order, the query drops the outcomes no acceptance takes (rejected,
failed, unsupported), and only a partial row's envelope is decoded to tell an
attempt record from a partial publication. Each candidate goes through the full receiver acceptance
again, so a stored rank only orders the candidates and never admits one, and
`commit`'s order picks the best of those that still validate. A candidate whose
acceptance fails with an error is passed over like one that does not validate,
so one broken survivor never blocks the others, the arriving result or the
pointer scan. The restore runs in two places:
- on arrival: once a result arriving for a work key whose pointer dangles has
  passed its own validation, and before its commit, so it is ranked against
  the restored survivor, not against an empty pointer, and a result that never
  validates costs no restore;
- in a bounded pointer scan that every `reconcileDerivedArtifacts` pass runs
  behind its own cursor (checkpoint stream `p14-derivation-dangling`, which
  wraps to the first pointer after the last page).

`DerivationReceiverReport.restored` / `restored` counts the work keys that
accept a result again. A pointer with no surviving candidate stays dangling;
`commit` treats it as empty, so the next result for that work is accepted.

**Received fact rows.** Both receivers compare each received fact's stored
canonical value whole with the artifact's value as the publisher stores it
(`FactDerivationAdapter.storedCanonicalValue` / `stored_canonical_value`, with
the fact's assertion kind): the template payload with its confidences, and the
attribution proof, are compared with the other fields. A stored value that
differs keeps the result waiting; it is never accepted. The adjective bitmap is
checked by LocusKit `KGFact.storedAccessAgrees` / `stored_access_agrees`. Outside the state field (bits 0-5) and the
access fields (bits 6-23) it must equal the artifact's.

**State (4.90.0).** The state field agrees when it is equal, or when the stored state is contested
and the artifact's is accepted.
- **Why.** A fact filed from an accepted source is filed accepted, and its artifact carries that state. A tightening
  of the source on this device contests its copy (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE). Without this rule, the
  result would be refused on every lap.
- **Before acceptance.** Such a result is accepted when the copy's access agrees by the rule below.
- **After acceptance.** The receiver retains the result on every lap, because an accepted row is re-checked without
  reading its fact rows. A copy contested after acceptance never disturbs it.
- **The cursor** is keyed on result IDs, not fact state, so it is unchanged.
- **Any contested copy agrees (4.90.1).** The rule does not ask what contested the copy. Today only a source
  tightening contests a fact, and the access rule still applies. A fact re-review verb would make it accept a result
  over a copy a user contested, which is an open ruling (DECISION_SOURCE_REGRADE_CASCADE_TO_FACTS).

The access fields agree when all three equal those of the source this
device holds (a source re-grade copied them), or when each is at least as strict
as the artifact's: the sensitivity rank at or above it, the exportability private
or the artifact's public, and the trust the artifact's, the held source's (the
tighten-only merge, LOCUSKIT_SPEC § FACT_SOURCE_REGRADE) or the stored row's recorded
filed-access floor's (4.92.0: a re-grade keeps the stricter of the floor and the
source, so the trust can be the floor's; the receiver reads the floor from the stored
row's operational bits 17-36). Since 4.94.0 the floor is per field, and a floor trust
at its laxest (raw 0) is no floor and excuses nothing (LOCUSKIT_SPEC 3.59.0). The artifact keeps the
access it was published under, so such a row is accepted rather than left waiting
for good; a mix laxer than the artifact keeps the result waiting, and so does a
stored sensitivity outside the four tiers unless it is the artifact's own raw.

Estate format 1.14 includes the coordinated schema migration from 1.13 and
fresh/source/backing schema installation. `model_provider_registrations` and
`derivation_work_claims` use HLC revision handling; immutable `derivation_results`
and `derivation_result_parts` retain digest validation. Claims include `source_id`
for source-aware disclosure. The declared manifest protects source-associated
payloads, uses table-scoped record identities and full-width HLCs, and stamps
local changes with the corresponding row clocks/outbox entries. Unknown source
correlation fails closed. This is implemented transport/acceptance behavior;
real CloudKit device/container proof remains pending.

### Local fact publication during inference

The extraction model runs with the coordinator released, so a source can
change between inference and publication. Publication re-admits the source
inside its transaction under the LocusKit fact-extraction source rule (live;
active cluster or superseded) and gives the new facts the source's current
access metadata. A source superseded, or moved inside the active cluster,
during inference therefore still publishes, in both ports. The acceptance
guard (the `FactDerivationAdapter` publication closures, untyped and typed)
refuses, in both ports, when the source's identity or content kind changed,
when its adjective bitmap outside the state field (bits 0-5; Swift
`FactDerivationAdapter.stateFieldMask`, Rust `STATE_FIELD_MASK`) changed, which
covers sensitivity, exportability, trust and the flag bits 24-27, or when its
provenance changed since inference. Both ports stage the facts with the
source's access policy, provenance and state (Swift
`KGFact.normalizedForSource`, Rust `KGFact::normalized_for_source`), the same
representation the store writes, so the artifact records that policy, the
derivation receiver's row check matches it, and the guard keeps a stale one out.
The committed artifact is staged from the source row the publication
transaction guards: when only the state field moved during inference (a
Contest, a supersession), the closure declines, the adapter re-reads the source
and re-stages from it (at most `stateMoveAttempts` / `STATE_MOVE_ATTEMPTS` = 3
attempts), so the staged facts and the new rows the store writes agree bit for
bit, state field included, and a receiver accepts the transfer. A fact that
refreshes a stored row (§ FACT_EXTRACTION_DUTY) agrees with it on the claim and
the refreshed columns; the row keeps its own review state, access bits,
provenance and operational bit 13. Access bits move only with a source re-grade
(a change to any access field of the source; LOCUSKIT_SPEC
§ FACT_SOURCE_REGRADE), never with a refresh. The re-read is checked
against the snapshot inference ran on and may differ from it only in the state
field: edited content or content kind skips the source (as a stale-source miss
does), a changed access half or provenance is the refusal below.

A refusal rolls that publication transaction back, so no fact is filed. It is
the source's own outcome, never the batch's: the duty counts it in
`refusedSources` / `refused_sources`, records the reason
`source_changed_during_extraction` (Swift `FactPublicationRefusal.reason`, Rust
`FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION`) in the source's
checkpoint, drops the facts staged under the old policy, keeps the extraction
debt and carries on with the batch's other sources. The next run re-runs
inference on the source from byte zero under its current access policy; a
source refused again backs off as a failed attempt does (30 s doubling, capped
at an hour; checkpoint `sourceChangeRefusals`), so a source re-graded under
every inference costs bounded model time. Its partial-pass bound carries over,
and a successful publication clears the refusal count. If the checkpoint moved
under the duty, the source counts as skipped.

Inference that spans runs (a source wider than one model window, a staged
checkpoint carried into a later run, or a typed partial-pass retry that rewinds
the cursor but keeps its candidates and coverage) is pinned to the access policy
it began under: the checkpoint records the source's adjective bitmap outside the
state field and its provenance while it holds no inference output
(`sourceAccess`, `sourceProvenance`). A later run that finds output held under a
different pin, or held with no pin at all (a checkpoint written before the pin
existed), restarts inference at byte zero before anything inferred under the old
policy can be published, in both ports. The partial-pass bound, the refusal
count, the backoff (`nextAttemptAt`), the lease and the first-owed time carry
over the restart, so it neither re-infers early, takes another worker's lease
nor re-queues the source as newly owed.

Every restart at byte zero in the duty goes through one helper in each port
(Swift `FactExtractionProgress.restart`, Rust `Progress::restart`), and every
restart keeps the lease, so no restart takes over a source another worker holds.
A restart for the same work (an access change, a refusal, a qualification or
template-library change, a filtered-negative re-run) also keeps the partial-pass
bound, the backoff, the first-owed time and the refusal count; a restart for new
work (other content, recipe, content kind or extraction mode, or a completed
source run again) starts those over, because the partial-pass bound holds until
the source or recipe changes. Both ports defer a source at its partial-pass bound
before the provider-upgrade and filtered-negative steps (Swift's order), so a
settled upgrade checkpoint at the bound leaves its ticket pending.

After every publication attempt the staged result is removed
(`DerivationStore.discardUnaccepted` / `discard_unaccepted`) unless an
acceptance pointer or a filed fact names it, so a declined (state moved),
refused, failed, stale or out-selected publication leaves no staged result; a
published result is kept. The duty's attempt records are not publications and
are never removed: every chunk except a filtered-negative one writes one, the
publishing chunk included, and fact coverage reads them.

A discard that fails never changes the attempt's outcome. It is reported
(`onDiscardFailure` / `on_discard_failure`), and the duty records the result ID
in its local checkpoint stream `fact-extraction-undiscarded` (record ID
`fact-undiscarded:<resultID>`, never synced). The first work of every duty run
retries every recorded ID through `discardUnaccepted` / `discard_unaccepted`,
so the same keep rules hold. A record goes once its discard completes, whether
the row was removed or kept; a record whose discard fails again waits for the
next run and never holds back the others. The retry selects no result rows by
age or source, so it never touches an attempt record or a peer's in-flight
result (a delete that reaches a peer by sync skips the keep rules).

Results and parts are sync-transferred, so the removal reaches peers. A peer
whose acceptance pointer names a removed result restores its best surviving
result (§ Transferred derivations and local acceptance).

### Estate format 1.15 — template mask (ADR-037)

Estate format 1.15 carries LocusKit schema v22 (`kg_facts.template_bitmap`,
LOCUSKIT_SPEC § TEMPLATE_MASK). The 1.14 → 1.15 capsule
(`TemplateMaskMigration.run(storage:now:)` in the `GLKMigrationV1_14ToV1_15`
target / `migrate_template_mask`) applies the LocusKit ladder, re-stamps the
composite schema at the frozen 1.15 composite and stamps 1.15 last; it rewrites no fact
(existing facts keep 0). It is idempotent and refuses any stamp other than
1.14 or 1.15. `mootx01 upgrade` runs it directly before the 1.15 → 1.16
capsule. The frozen 1.14 composite (`preTemplateMaskEstateSchemaDeclaration` /
`pre_template_mask_composite_schema`) is the frozen 1.15 composite without
`template_bitmap` and one version lower; every older frozen composite
derives from it. A frozen estate opens with the frozen declaration whose
version matches its ledger.

### Estate format 1.16 — per-result quality rank

Estate format 1.16 carries GeniusLocusKitDerivations schema v2
(`derivation_results.quality_rank`, a nullable integer excluded from sync;
§ Transferred derivations and local acceptance). The 1.15 → 1.16 capsule
(`DerivationQualityRankMigration.run(storage:now:)` in the
`GLKMigrationV1_15ToV1_16` target / `migrate_derivation_quality_rank`) applies
the derivation ladder (the v1 → v2 hop adds the column, NULL on every existing
result; no result is rewritten), calls LocusKit's access-field repair with the
upgrade admission it was given (LOCUSKIT_SPEC, Gating; format 1.16 and the
write gate the repair enforces landed together, so only an estate below 1.16 can
need it), re-stamps the composite schema at the current sum and stamps 1.16
last. It is the repair's one gate: LocusKit's repair carries no stamp of its own.
On an estate already at 1.16 the capsule reads only the stamp: it runs no hop,
calls no repair and reads no row (ADR 0203 item 4). It refuses any stamp other
than 1.15 or 1.16. Status:
on develop the access-field repair is a separate `mootx01 upgrade` step that
runs on every SQLite estate; the firewall orders move it into this capsule
(ADR 0204). `mootx01 upgrade` runs it directly before the 1.16 → 1.17
hop. The frozen 1.15 composite (`preQualityRankEstateSchemaDeclaration` /
`pre_quality_rank_composite_schema`) is the current composite without
`quality_rank`, lower by the LocusKit hops after v22 and the derivation hops
after v1.

### Estate format 1.17 — grant wire form (R-42)

Estate format 1.17 changes no schema. It fixes the text of the `grants`
table's `scope_json` and `lifetime_json` columns to the one type-tagged form
both ports write and read (I-9d). The 1.16 → 1.17 grant wire-form hop
(`GrantWireFormMigration.run(storage:now:)` in the `GLKMigrationV1_16ToV1_17`
target, trait `MigrationV1_16ToV1_17`, kit entry
`runGrantWireFormMigration(handle:now:)`; Rust `migrate_grant_wire_form` in
`genius_locus_kit_migrations`, feature `migration-v1-16-to-v1-17`) rewrites
every grants row whose columns hold a pre-1.17 form:

- the pre-1.17 Swift form, the synthesized `Codable` of `GrantScope` and
  `GrantLifetime` (`{"wing":{"_0":"…"}}`, `{"latticeSubtree":{"udcCode":"…"}}`,
  `{"singleRow":{"_0":"<uppercase UUID>"}}`, `{"until":{"_0":<seconds since
  2001-01-01>}}`, `{"permanent":{}}`, `{"decayWindow":{"seconds":N}}`);
- the pre-1.17 Rust form, the type-tagged form with the `until` deadline as a
  number of Unix seconds.

A legacy deadline is taken to its millisecond by its writer's rule (Swift's
codec rule on reference-date seconds, `ISO8601.epochMilliseconds`; Rust
`epoch_millis_from_secs` on Unix seconds), then printed as the codec's
canonical text. A pre-1.17 Rust deadline outside the codec's round-trip range
is clamped to it (0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z), as
`Grant::stored_instant` clamps, in both ports. A row already in the new form
is left byte for byte. A row the hop cannot convert (a column in neither form,
or a legacy-shaped column whose payload does not convert, such as a
`singleRow` id that is no UUID) is left untouched and named by id in the
report (`unreadableIDs` / `unreadable_ids`), so `mootx01 upgrade` names each
one and tells the owner to re-issue that grant. The hop still stamps 1.17: an
unreadable grant stays untouched and refused, so it fails closed and never
grants access; the read path refuses it, a legacy-shaped one with the
re-issue fix-it that names the grant, because the estate is then at 1.17
(I-9d). Each rewrite is conditional on the row still
holding the text that was read. The hop stamps 1.17 last, so an interrupted
run repeats the same idempotent pass. It refuses any stamp other than 1.16 or
1.17 (`unsupportedFormat` / `UnsupportedFormat`). `mootx01 upgrade` runs it
directly before the 1.17 → 1.18 hop. The chain carries the hop's list out in its
result, `GLKMigrationPreparation.grantUnreadableIDs` (Swift) and
`MigrationChainReport::grant_unreadable_ids` (Rust), so `mootx01 upgrade` can
print it; the list is empty when the hop did not run (a fresh or current
estate) or every row converted.

Signatures survive the hop without re-signing. The signing token is built
from the decoded instants (I-9c), never from the JSON text, and issuance
signs the stored millisecond (`Grant.storedInstant` / `Grant::stored_instant`),
so a legacy deadline written by either issuer is already a whole millisecond
and converts to exactly the instant that was signed. A deadline its issuer
did not take to the millisecond (a grant written by hand, not through
`issueGrant` / `issue_grant`) moves to its nearest millisecond; its token then
differs from the signed one and federation refuses the grant
(`invalidGrantSignature` / `InvalidGrantSignature`). The hop never widens
access. Gates: Swift `GrantWireFormMigrationTests` (vectors, the 1.16 estate
pass, both legacy forms signed before the hop and verified after it, the
off-grid refusal, and federated recall through `issueGrant` over a converted
grant); Rust `grant_wire_form_migration_tests` (the same, verifying with the
`convergence_kit::verify_signature` call federation makes).

### Estate format 1.18 — tombstone shared rows (R-71)

Estate format 1.18 changes no schema. Every CorpusKit tombstone in
`corpus_index_state` carries bit 16 (`sharedRowsRetained` /
`shared_rows_retained`) when its removal may have left vector rows in a
representation family another consumer claims. A tombstone written before
CorpusKit recorded the bit cannot say whether its removal kept rows, so its
shared-family rows were never swept. The 1.17 → 1.18 tombstone shared-rows hop
(`TombstoneSharedRowsMigration.run(storage:now:)` in the
`GLKMigrationV1_17ToV1_18` target, trait `MigrationV1_17ToV1_18`, floor
`MigrationFloor1_17`, kit entry `runTombstoneSharedRowsMigration(handle:now:)`;
Rust `migrate_tombstone_shared_rows` in `genius_locus_kit_migrations`, feature
`migration-v1-17-to-v1-18`, floor `migration-floor-1-17`) marks every such
tombstone with the bit, through CorpusKit's own call,
`CorpusIndexStateStore.softRemove(contentID:now:sharedRowsRetained: true)` /
`soft_remove(id, now, true)`, which keeps the row a tombstone and its applied
cursor; the bit is CorpusKit's, never a GLK constant. Live rows and tombstones
that already carry the bit are not written. Each tombstone the hop marks has its
`updated_at` rewritten by that call; nothing orders or purges
`corpus_index_state` by `updated_at`, so the rewrite has no other effect.
CorpusKit's release sweep
(`releaseRetainedSharedRows`, run by `reconcileConfiguredProviders` on every
open) then deletes whatever rows each marked tombstone's exact keys still name
in every family no longer shared, and clears the bit once no shared family
remains; a tombstone whose rows were all deleted at removal costs one
exact-key delete that matches nothing. Until the sweep runs, recall in both
kits drops tombstoned ids (§ Tombstoned content leaves every vector read).

The hop reads the stamp and refuses any stamp other than 1.17 or 1.18
(`unsupportedFormat` / `UnsupportedFormat`) before any write; a 1.18 stamp is a
no-op. It declares CorpusKit's checkpoint schema first (CREATE TABLE IF NOT
EXISTS), so an estate that never wired a Corpus reads an empty table, and
stamps 1.18 last, so an interrupted run repeats the same idempotent pass. It
reports the tombstones it marked (`Report.marked` / `marked`). The migration
chain (`GLKMigrationCatalog.prepare`, `run_offline_migration_chain`) runs it
directly after the 1.16 → 1.17 grant wire-form hop, which runs only for a stamp
below 1.17, and runs it only for a stamp below 1.18; the 1.18 → 1.19 posture
declaration stamp hop follows it and is the chain's last capsule. A build whose
chain does not compile the 1.17 → 1.18 hop cannot serve an estate stamped below
1.18; a build without the 1.18 → 1.19 hop cannot serve any historical estate.
The 1.17 → 1.18 hop is in the default trait and feature sets and in every floor
below 1.18. Gates: Swift
`TombstoneSharedRowsMigrationTests`, Rust `tombstone_shared_rows_migration_tests`
(a legacy tombstone gains the bit and joins the sweep's list, live and marked
rows are untouched, other stamps are refused with no row written, and the
chain runs it only for a stamp below 1.18).

### Estate format 1.19 — posture declaration stamp

Estate format 1.19 changes no schema and no data. The stamp states what an
estate's at-rest posture declaration means. An estate stamped 1.19 declares its
at-rest posture only by an owner's choice. A stamp below 1.19 may carry a
plaintext declaration that an earlier build wrote for a database file that did
not exist yet. The marker exists so that `mootx01 upgrade` can tell those two
estates apart; the repair of such a declaration is that upgrade step's, not
GLK's. GLK reads no posture from the stamp and has no format-dependent posture
behaviour: the open posture decision is the same at every format.

The posture declaration stamp hop (`PostureDeclarationStampMigration.run(storage:now:)`
in the `GLKMigrationV1_18ToV1_19` target, trait `MigrationV1_18ToV1_19`, floor
`MigrationFloor1_18`, kit entry `runPostureDeclarationStampMigration(handle:now:)`;
Rust `migrate_posture_declaration_stamp` in `genius_locus_kit_migrations`, feature
`migration-v1-18-to-v1-19`, floor `migration-floor-1-18`) writes the 1.19 stamp and
nothing else. Its contract is the same in both ports:

- A 1.19 stamp is a no-op: the hop performs no write.
- A 1.18 stamp is written as 1.19, and no other row changes.
- Any other stamp, and an estate with no stamp, is refused with
  `unsupportedFormat` / `UnsupportedFormat` before any write; the estate is
  unchanged.

The migration chain (`GLKMigrationCatalog.prepare` with `offlineUpgrade: true`,
`run_offline_migration_chain`) runs the hop directly after the 1.17 → 1.18
tombstone shared-rows hop, which it runs only for a stamp below 1.18, and runs
it only for a stamp below 1.19; the 1.19 → 1.20 corpus index hop (§ Estate
format 1.20) follows it and is the chain's last capsule. Upgrade only (R-287):
runtime opens must not invoke it.

The trait `MigrationV1_18ToV1_19` is in the Swift default trait set and in every
existing floor trait, `MigrationFloor1_0` through `MigrationFloor1_17`. The Rust
feature `migration-v1-18-to-v1-19` is in `default` and in each existing Rust floor
feature, `migration-floor-1-0` through `migration-floor-1-17`. `MigrationFloor1_18`
(`migration-floor-1-18`) starts at this step and enables it alone; it is the floor
for an app that supports 1.18 estates. The trait defines
`GLK_MIGRATION_V1_18_TO_V1_19`.

The runtime stamp-only check (R-287) accepts only the current stamp, 1.20
(§ Estate format 1.20). A 1.18 or 1.19 estate opened at runtime is refused
(B-17, "Runtime open: the stamp-only check") until the upgrade entry runs the chain. Fresh estates are
provisioned at the current format without running the hop.

The rank of each result an acceptance pointer names is filled by a separate
upgrade step: `GLKMigrationCatalog.backfillDerivationQualityRanks(kit:handle:)`
(`DerivationQualityRankBackfill.run(storage:)`) /
`genius_locus_kit_migrations::backfill_derivation_quality_ranks(storage)`.
Pointers are paged in pointer-ID order. Each pointer's result gets the rank the
pointer records; a result that already carries a rank is left alone; a pointer
whose result row is gone is counted as missing. The report
(`DerivationQualityRankBackfillReport`, the same name in both ports) counts the
pointers examined and the results backfilled, current and missing. A second
pass backfills nothing, and an estate before derivations v2 has nothing to do.
A result this device only retained before 1.16 has no recorded rank and stays
NULL; the receiver still tries it as a restore candidate, after the ranked
ones. `mootx01 upgrade` runs the step on
every invocation, directly after vector reclaim (the 1.1.x line's last step)
and before canonical payload convergence.

**Stored outcome spelling (4.44.0).** Both ports store a derivation outcome in
`derivation_results.outcome` and `derivation_acceptance.outcome` as
`DerivationOutcome`'s snake_case name: `complete_with_results`,
`complete_empty`, `filtered_negative`, `partial`, `rejected`, `failed`,
`unsupported`. (`ShapedFactOutcome`'s camelCase names, FACTEXTRACTIONKIT_SPEC,
belong to the extractor's result, not to these columns.) A row stored as
`completeWithResults`, `completeEmpty` or `filteredNegative`, which no reader
decodes, is rewritten by the rank backfill's upgrade step, directly after the
ranks: `GLKMigrationCatalog.normalizeDerivationOutcomeSpellings(kit:handle:)`
(`DerivationOutcomeSpellingBackfill.run(storage:)`) /
`genius_locus_kit_migrations::normalize_derivation_outcome_spellings(storage)`.
It writes only the `outcome` column of the rows it rewrites, through the row
store, so a synced row carries its rewritten spelling to peers; the report
(`DerivationOutcomeSpellingReport`) counts the results and acceptances
rewritten. A second pass rewrites nothing, and an estate without the derivation
tables has nothing to do.

**Typed fact identity (Rust only).** A Rust build before this specification's 4.74.0 filed every
typed fact result under `fact-catalog-v1:<digest>:qualified-exclusions-v3`; both ports
now file `fact-catalog-v1:<digest>:partial-facts-v1` (§ Exclusion reasons, across
ports). Such a source already counts as not current, because no result is accepted
under the current key, but operational bit 28 keeps it out of the extraction debt.
The rank backfill's upgrade step therefore runs
`genius_locus_kit_migrations::rederive_retired_typed_fact_results(storage)` after the
outcome spellings and before the cursor rewind. For each acceptance pointer naming a
typed fact result under the retired revision whose source revision is the drawer's
current content digest and content kind, with no pointer under the current revision
naming a stored result (the source id in any spelling), and with bit 28 set and bit 29 clear, it clears bit 28 only. The duty then extracts
the source again and files the result under the current key. The pass writes no fact, no derivation row and no pointer; the retired results
stay as history. A second pass marks nothing (`TypedFactRederiveReport` counts
marked, already owed, already current, incomplete and superseded results). Swift
never filed the retired revision and has no such step.

Only a complete result (`complete_with_results`, `complete_empty`) is marked: its
checkpoint ended `Completed` or `CompletedEmpty`, which the duty restarts as new work
once bit 28 is clear. An accepted partial publication is left (`incomplete`): its
checkpoint is partial work the duty resumes, or defers for good at its partial-pass
bound, so clearing bit 28 would not re-derive it.

Two more effects of the retired revision:
- **Attempt records.** Fact coverage classifies a source with no accepted result by
  the duty's attempt records under the current typed key. A Rust source whose
  attempts were filed under the retired revision has none there: a source settled as
  rejected (bits 28 and 29) reads `legacy_unknown` rather than `rejected`, and the
  pass leaves it, because the duty does not restart a rejected checkpoint; a failed
  or partial source reads `deferred` until its next attempt files one. A source
  whose accepted partial publication is under the retired revision and whose
  checkpoint is at the partial-pass bound files no further attempt, so it reads
  `deferred` (or `legacy_unknown` with bit 28 set) where it read `partial`, until
  its content or the recipe changes (both shifts await a ruling).
- **Provider-upgrade selections.** A fact-extraction work key selected for a provider
  upgrade is current only as the legacy or typed key the source has now
  (`providerUpgradeSourceIsCurrent` / `provider_upgrade_source_is_current`, both
  ports): a key under the retired revision, like a key for edited content, is
  neither owed nor prepared.

Two consequences an operator sees:
- **Rust peers on mixed builds.** A Rust peer still on a build before this specification's 4.74.0 keeps
  filing results under the retired revision; upgraded peers refuse those results and
  hold no pointer for them. Bits 28 and 29 are each device's own (§ Transferred
  derivations, inbound drawer bits), so the peer's set bit no longer settles those
  sources on an upgraded peer: they stay owed there, and an upgraded peer with an
  active extractor extracts them itself.
- **Installed qualification receiver contracts.** A `qualified-workers.json`
  `fact-qualification` contract whose `targetPolicyRevision` was computed with the
  pre-4.74.0 `|` join no longer matches any received qualification. Recompute it with
  the encoding above. No production qualifier exists, so no shipped configuration
  carries one.

**Template bits at activation.** `activateFactExtractor` /
`activate_fact_extractor` asks the extractor for `templateLibrary` /
`template_library()`. When present, its bits are checked against
`FactExtractorModelStore.recordedTemplateBits()` (the union of every
registered recipe's table) with `FactTemplateLibrary`'s recorded-bit rules
BEFORE any registry write; a contradiction refuses the activation with
`GeniusLocusKitError.templateLibraryRefused(FactTemplateLibraryError)` /
`TemplateLibraryRefused` and leaves the registry, bit 28 and the registered
extractor unchanged. On success the table is recorded on the activated
recipe's row (also when the recipe was already active).

**Template bits on stored facts.** The extraction workflow sets
`KGFact.templateBitmap` from the typed candidate's template payload: the
payload's `bit` becomes the single-bit mask; a candidate without a template
payload or bit stores 0. The derivation artifact carries the mask (written
only when non-zero) and the receiver compares it (absent = 0), both ports.

### Estate format 1.20 — corpus index v5

Estate format 1.20 carries the CorpusKit index component at v5 (the shared-rows
index; CORPUSKIT_SPEC, the index version step) and GLK's composite schema at 59.
Every populated estate is stamped 1.19, and the catalog returns at once for a
current stamp, so the CorpusKit index step reaches a populated estate only
through a format hop. A re-stamp alone would record composite 59 over a v4
index that never migrated.

The 1.19 → 1.20 corpus index hop (Swift trait `MigrationV1_19ToV1_20`, floor
`MigrationFloor1_19`, define `GLK_MIGRATION_V1_19_TO_V1_20`; Rust feature
`migration-v1-19-to-v1-20`, floor `migration-floor-1-19`) runs these steps in
this order, in both ports:

1. `Corpus.migrate` (Swift `migrate(storage:models:now:)`, Rust
   `migrate(storage, models, now)`, each also taking the upgrade admission the
   chain was given, CORPUSKIT_SPEC), which runs the CorpusKit index step; it is
   idempotent;
2. the `CorpusIndexStateStore` hop 4 → 5, then the composite hop 58 → 59;
3. the 1.20 stamp, last, so an interrupted run repeats the same idempotent
   pass.

The hop is gated on its version and runs only inside the admitted upgrade
routine (ADR 0203, ADR 0204): a populated 1.19 estate is refused at every
runtime open with `migrationRequired`, cause `formatStamp`, until `mootx01 upgrade` has run the hop.
A 1.20 stamp is a no-op: the hop performs no write. Any other stamp than 1.19
or 1.20, and an estate with no stamp, is refused with `unsupportedFormat` /
`UnsupportedFormat` before any write; the estate is unchanged. A CorpusKit
refusal reaches the caller as `corpusStoreUnavailable(reason:)` /
`CorpusStoreUnavailable { reason }` with CorpusKit's text, and the hop stamps
nothing. Both ports declare the frozen 1.19 composite (58), the hop's starting
point.

The migration chain (`GLKMigrationCatalog.prepare` with `offlineUpgrade: true`,
`run_offline_migration_chain`) runs the hop as its last capsule, directly after
the 1.18 → 1.19 posture declaration stamp hop, which it runs only for a stamp
below 1.19. The hop's write is the chain's last write, so a chain run that
reaches it leaves the estate stamped 1.20. Upgrade only (R-287): runtime opens
never invoke it.

The trait `MigrationV1_19ToV1_20` is in the Swift default trait set and in every
existing floor trait, `MigrationFloor1_0` through `MigrationFloor1_18`. The Rust
feature `migration-v1-19-to-v1-20` is in `default` and in each existing Rust
floor feature, `migration-floor-1-0` through `migration-floor-1-18`.
`MigrationFloor1_19` (`migration-floor-1-19`) starts at this step and enables it
alone; it is the floor for an app that supports 1.19 estates.

The runtime stamp-only check (R-287) accepts only the current stamp, 1.20. A
1.19 estate opened at runtime is refused (B-17, "Runtime open: the stamp-only
check") until the upgrade entry runs the hop. Fresh estates are provisioned at 1.20 without running the
hop.

### Template fact projection (CONTRACT C15)

A template fact's stored subject, predicate and object come from its
template's `projection` block in the template library
(FACTEXTRACTIONKIT_SPEC § Template projection), never from code.

**Storage guard.** `FactDerivationAdapter.validatesCanonical` /
`validates_canonical` checks a template value against the active extractor's
`templateLibrary` / `template_library()`, passed down by the extraction
workflow through `TypedFactProgress.append` and `publishTyped` /
`publish_typed_with_profile`. Without a library a template value is refused.
The guard requires the payload's library digest. A typed checkpoint that is
not settled and holds a candidate projected under a library other than the
active extractor's (a re-exported selector package) restarts at byte zero
before any chunk runs or any publication is attempted, so its source is
re-extracted under the active library; settled checkpoints are left alone.
A value without a template payload keeps the canonical-normaliser check.

**Re-projection.** `GLKMigrationCatalog.reprojectTemplateFacts(kit:handle:library:)`
(`TemplateFactReprojection.run(storage:library:)` in `GeniusLocusKitMigrations`)
/ `genius_locus_kit_migrations::reproject_template_facts(storage, library)`
re-projects every stored template fact against the installed selector
package's library. For each `kg_fact_canonical_values` row whose canonical
value carries a template payload, a payload whose fields are v3 names (some
key is not a field of its installed template) is first converted to v4 fields
through the template's `slot_map`, `fixed` map and extras
(`FactTemplateDefinition.convertedFields` / `converted_fields`, equal to
the model lab's reference implementation in `shared/common/shapes.py` `to_v4`, FACTEXTRACTIONKIT_SPEC § Template library v4); a
payload already in v4 fields is kept. The step then recomputes subject,
predicate, object, shape and normalised value from the payload's fields and,
when anything differs, rewrites in one serializable transaction the
`kg_facts` subject, predicate, object and `searchProjection`
(`FactSearchProjection.build` with no aliases; the version token is
unchanged) and the canonical row's shape, normalised value and canonical
payload, whose template payload carries the converted fields and the
installed library's digest: it now holds that library's fields, and the
storage guard checks the digest against the active library. A payload only
re-projected, with no field change, keeps its digest. The payload's other keys
(template, variant, parent, bit, provenance) are kept. When the subject,
predicate or object of an active fact (row state in cluster A) changes, the
same transaction clears `kg_facts` operational bit 14 (`factVectorsIndexed`):
the fact's two span vectors encode
that text and are now stale, so the span-encode duty owes and re-encodes them
(§ FACT_VECTORS, Debt: kg-fact bit 14). A rewrite that changes only the search
projection or the canonical row keeps bit 14, a retired fact keeps it (there
it marks vector rows the retired-fact sweep still has to delete), and every
other operational bit is kept. Fact ids, evidence and the template mask are never touched;
derivation artifacts,
result envelopes and bindings are digested append-only history and are not
rewritten. A fact whose template the library lacks, whose fields project to
nothing, or whose `kg_facts` row is gone is left unchanged (its payload
unconverted) and counted (`TemplateFactReprojectionReport`, the same name in
both ports: examined, rewritten, converted (the rewritten facts whose fields
were converted), unchanged, missing template, unprojectable, missing fact,
awaiting acceptance). A second pass rewrites nothing: a converted payload's
keys are all fields of its template, so it is not converted again.

Only facts whose derivation result is accepted in this estate
(`derivation_acceptance` names the fact's `derivation_result_id`) are
re-projected. Re-projection reads each stored payload through
`FactCanonicalValueStore.decodePayload` / `decode_payload` and
`identityColumnsMatch` / `identity_columns_match`, as readers do. A row
readers skip, including one whose columns disagree with its payload, is left
exactly as it is.

The derivation receiver accepts a transferred fact result only
while the stored `kg_facts` rows and canonical values equal the result's
artifact, so a fact a peer synced ahead of its result is left as the artifact
recorded it and counted as awaiting acceptance; the first upgrade after the
result is accepted re-projects it. A result accepted earlier is `Retained` by
the receiver before any row comparison, so its re-projected rows never stall
acceptance on this device.

One path remains and is recorded rather than closed: the upgrade runs with the
daemon quiesced, so the rewrite itself is never sent to peers, but a later
synced change to a re-projected `kg_facts` row (a tombstone or bitmap update)
carries the whole current row. A peer that already holds the row keeps its
own copy (append-only); a peer that does not yet hold it stores the
re-projected triple, and its receiver then waits on that fact's result, whose
artifact holds the original triple. Its own upgrade counts the fact as
awaiting acceptance. Closing it needs the receiver to compare against the
artifact re-projected under the installed library.

It is not a format capsule: the installed library changes independently of
the estate format. `mootx01 upgrade` runs it on every invocation, as the last
data step, after every step of the 1.1.x line (the schema ladder, the
backfills, dense pooling convergence, span encode and vector reclaim) and
after canonical payload convergence (below), when
the estate's settings name a selector package
(`fact_extraction.selector_package`; the settings directory `serve` reads).
Because span encode has already run, the bit-14 debt a rewrite leaves is paid
by the next span-encode pass (the resident duty or the next upgrade), not by
the same run.
`kg_facts` and `kg_fact_canonical_values` sync append-only, so a rewrite does
not propagate; each device re-projects its own copy on its own upgrade,
deterministically from payload and library.

**Canonical payload convergence: removed (ADR 0203).** The earlier Rust encoding of
`kg_fact_canonical_values` never shipped (EE only, no product release in its window), so no estate
holds such a row. The pass (`convergeCanonicalPayloads` / `converge_canonical_payloads`,
`CanonicalPayloadConvergence`) and the readers' `unconvertedCanonicalPayload` refusal are removed in both
ports; readers decode the one shared format (LOCUSKIT_SPEC § Canonical fact enumeration).

**Recall time convergence.** `RecallTimeConvergence.run(storage:)` (in
`GeniusLocusKitMigrations`) /
`genius_locus_kit_migrations::converge_recall_trace_times(storage)` rewrites
every `recall_trace.recalledAt` an earlier Rust build wrote in the
whole-second form `YYYY-MM-DDTHH:MM:SSZ` into the millisecond form both ports
write and every recall window compares in (LOCUSKIT_SPEC I-7).
- **Why.** On SQLite the window reads compare the column as TEXT, and `...:00Z` sorts
  after every `...:00.fffZ` of its second. Such a row behaves as if recalled
  at the end of its second: a window ending at that second's start leaves it
  out, and a prune cutoff inside that second keeps it.
- **How.** The caller hands the pass a SQLite storage NOT opened with the
  LocusKit schema, so `recalledAt` reads as the stored text. The pass selects
  candidates with `LIKE '____-__-__T__:__:__Z'` (twenty characters; LIKE
  ignores ASCII case and `_` matches any character, so this is a superset of
  the whole-second shape and never the millisecond form), parses each text
  with the shared codec, and writes each one that parses back by primary key
  as a timestamp value, which the SQLite writer prints in the millisecond
  form. A text the reader refuses (PERSISTENCEKIT_SPEC I-3: a lowercase
  `t`/`z`, hour 24, not a date) is left unchanged and counted, so one such row
  never fails the step; no writer produces one. A storage that decodes the
  column as a timestamp (opened with the schema) is a caller error, raised
  before any write, never a report that rewrote nothing. No other column changes; a
  row-store update writes no audit record. The report
  (`RecallTimeConvergenceReport`, both ports) counts the recall-trace rows
  examined, the rows rewritten and the rows unreadable; a second pass
  rewrites nothing.
- **Where.** SQLite only. PostgreSQL stores the column as a native
  TIMESTAMPTZ with no text form, and its fixes are forward-only; on it, and in
  memory, the pass reports nothing done. An estate without the LocusKit
  schema reports nothing done.
- **When.** Not a format capsule: a peer on an earlier Rust build can still
  write a whole-second row, so `mootx01 upgrade` runs the pass on every
  invocation, directly after the shared-content reclaim.
- Gates: Rust `recall_time_convergence_tests.rs`, Swift
  `RecallTimeConvergenceTests`, each on a fixture SQLite estate, including a
  refused text beside a valid one.

The Rust GLK recall trace write (`recall_scored`) and the end-of-day
tournament window format their times with `format_iso8601` at the full
millisecond, matching Swift, and so do the Rust dreaming, governor and
reward-mark windows (NeuronKit `recall_window_bound`, AriaMcpKit
`epoch_secs_to_iso8601` and `note_usage`): an upper bound truncated to the
second would drop the traces recalled earlier in that second, which Swift's
full-precision `Date` bound keeps. The tournament's clock is also the
`recall_ratings.updated_at` it writes, so that is the millisecond form too, as
Swift's `.timestamp(rating.updatedAt)` is. The consolidation sweep's recall
bound is in the millisecond form too: its Rust clock is epoch milliseconds
(`now_ms: i64`, R-309), so the bound is the caller's full instant, as Swift's
`Date` keeps it.

### Qualified worker selection and truthful debt

GLK owns coordination and acceptance; the process owner supplies the shared
ModelRuntimeKit manager. Existing NeuronKit scheduling and QueueKit local leases
remain in use. The provider executes its own synchronized source; there is no
per-source inference RPC or distributed exactly-once promise.

Selection admits task/language/shape/scope-qualified profiles from the local
catalog, orders their qualified rank before resource suitability, and preserves
an eligible equal owner. A device cannot raise its quality by advertising an
arbitrary rank. Feature enable/disable is independent of worker configuration;
disable is consumed even without a `qualified-workers.json` file. Device modes
are auto/local/defer, with explicit local budget, remote wait and fallback.
Received result quality is independent of receiving-device RAM/package limits.
Eligible mobile-only work may proceed locally without a remote provider.

Registrations are lazy-ready capability records; idle unloading does not mean
withdrawal. Claims are persisted before invocation and renewed at bounded work
boundaries. Expiry, bounded future skew and deterministic ownership permit
reevaluation/takeover, while eventual synchronization can still permit duplicate
execution. `CoordinationPolicy` defaults to 24-hour registration age, 60-minute
claims, a 20-minute renewal window and five-minute future skew. The device
preference defaults to a 24-hour remote wait; indefinite defer is explicit. An
advertisement interval is not a field of this policy. First-owed time is persisted
and reused; repeated status reads do not restart the wait.

Fact extraction and learned FDC consume selection, claims, feature/device policy
and live local admission before provider invocation. Deferral preserves debt,
including before a local extractor is registered. Fact status reports selected
device, reason and waiting/deferred work; filing reports waiting-resource counts
and reasons. Resource refusal is not a provider failure, rejection or completion.
The shared runtime's resource reservation remains authoritative. Product
`runtime_memory_budget_bytes` is validated, device-wide and opt-in; the default
4 GiB process ceiling remains, and reductions below accounted bytes are rejected.

### Local lifecycle and resource admission

GLK's `LocalExecutionInput` and `LocalExecutionReport` describe thermal state,
power, lifecycle, Low Power Mode and bounded eligibility. Serious/critical or
unknown thermal state and Low Power Mode wait. Mobile ordinary batches require
actual foreground state and known external power. An explicit
`foregroundSingleSource` request additionally requires local mode and real
foreground telemetry, admits at most one source/chunk, and cannot bypass disable
or defer. For mobile requests, unknown power never means charged. A local
preference alone does not turn a background duty into this fast path. Legacy
hosts without telemetry retain default background admission; this compatibility
case is not evidence of measured platform eligibility.

The Apple app adapter reuses the existing power source, `ProcessInfo` thermal/
power-mode data, `UIApplication` state and scene lifecycle. Headless Apple
composition reports power as unknown. Rust implements matching pure input
rules and an injectable provider; no Rust OS telemetry adapter is claimed.
Provider slots clear on estate close. Both fact and filing duties resample before
calls and retain debt if resources change. Existing iOS refresh work does not
authorize model inference: background model execution remains closed.

`localWorkerChoices` provides typed discovery of accepted profiles matching the
installed active provider and local budget. Unsupported/uninstalled presets are
not offered. This is not a GUI picker. Dynamic `feature_preference.<taskId>` and
`device_execution.<deviceId>.<taskId>` controls are exposed by product preference
list/get/set alongside the memory budget.

## Wing lexicon reads and opt-in recall expansion

The explicit wing lexicon reader admits the current Normal/Elevated cohort,
checks that the selected lexicon generation matches its membership revision,
and returns term neighbors with a selected-signal receipt. Rewrite, move,
deletion, membership or privacy changes make potentially contaminated reads
unavailable until the wing is rebuilt. Public expansion reads neighbors for
the query's keyword seeds from one compatible generation and enforces maximum
added-term and UTF-8-byte limits. With zero expansion terms, an empty query, no
current generation or no usable neighbors, the query text is not changed. The
expanded recall overload preserves the original request's filters, scope,
origin, scoring and limits. Ordinary recall remains unchanged.

### Capture-time wing lexicon fold

When the Corpus shares the estate's storage, GLK installs the wing lexicon
observer on LocusKit's source transaction (installWingLexiconMutationObserver /
install_wing_lexicon_mutation_observer). Each source transaction gets one
session. Per drawer row the session resolves the old and new wing on the
transaction's rows and builds the old and new documents (Normal/Elevated, state
0…3, live), then appends one change per affected wing (source id, previous
document, current document) in arrival order. The wing is resolved when the row
is written, so a later node move in the same transaction cannot change it. At
finish the session calls CorpusKit `foldMutations` / `fold_mutations` once per
wing, in sorted wing order, so a transaction pays one counts-row read and one
write per wing however many rows it writes. With an observer installed the
non-atomic `foldWingLexiconMutation` / `fold_wing_lexicon_mutation` path does
nothing. A capture batch (`captureBatch` / `capture_batch`, so every json,
palace and vault import) is one source transaction in both ports, written in
input order and all-or-nothing (LOCUSKIT_SPEC B-1a). The caller supplies the
batch's required `now`: each row is filed at its frame's `captureDate` if set,
otherwise at `now`, and each explicit `eventTime` is preserved (S-282).
An import or a re-import that supersedes a corpus, or a batch mixing both, folds each touched
wing once, not once per drawer. The imported drawers' SSC facts are written
after that transaction commits, one write per drawer, in both ports; a drawer
whose write fails is logged and skipped. A quiesced estate takes no part of the
batch. A LocusKit refusal inside the batch is remapped through the B-2 table
with verb `captureBatch`, as a single capture is: a discipline violation
surfaces as `VerbError.disciplineViolation` carrying LocusKit's raw from and to
belief states and reason; an ever-accepted refusal (S-3) surfaces as
`everAcceptedRefused`, the S-3 check running first; `NotSupported`, or an
`InvalidContent` whose detail says "not yet implemented", surfaces as
`notSupportedByEstate`; any other LocusKit error surfaces as
`underlyingEstateFailure`. The batch is one transaction, so a refused batch
writes no drawer, flip, tunnel or audit event, not even for the valid frames
before the refusal. Wing and room nodes LocusKit creates on demand before the
transaction opens stay (LOCUSKIT_SPEC B-1a); node creation is idempotent, so a
caller that meets the refusal can re-run the frames one at a time. A
PersistenceKit `StorageError` from the batch write is remapped as for
`capture`, in both ports: it surfaces as `underlyingStorageFailure` with its
`StorageErrorClass`, and its `reason` is PersistenceKit's `StorageError` text,
the same bytes in both ports. Callers branch on the class, never on the
reason. A `GeniusLocusKitError` (`estateNotOpen`, `estateQuiesced`) passes
through unchanged.

Divergence: the wing-lexicon fold after the commit is outside the remap.
Swift passes the fold's error through; Rust returns `UnderlyingEstateFailure`
text, so the fold's class is not typed in Rust.

## Arctic and container reads

Q01 directly searches the registered Arctic encoder's existing serving span
rows, without using BM25's shortlist or encoding documents again. Source
filter, current content version, sensitivity and liveness are admitted before
span ranking. The source result uses the maximum eligible span score and
hydrates authorized evidence from LocusKit. Its receipt identifies the encoder
model, `arctic-int8-span` representation and serving generation.

Q04 folds current admitted spans for room and wing containers. Three distinct
eligible sources are required to publish a centroid; unequal child span counts
weight parent means. GLK checkpoints cohort revision and span generation.
Rewrite, expunge, re-bin and membership changes retire affected evidence;
refused siblings retain their contributions. The container query checks the
checkpoint and current admitted sources before nearest ranking, then returns
authorized representative sources. The result kind is `containers`, with
`arctic-centroid-fp32` representation. Both readers are explicit and leave
default recall unchanged. The broader automatic aggregate maintenance and
other container/topic routing proposals remain pending.

On a frozen handle (`matrixFrozenHandles` / `matrix_frozen_handles`, or a
Swift open with `frozen: true`), `queryContainerSignal` / `query_container_signal`,
also reached through `querySignal` / `query_signal`, cannot see published
checkpoints in the estate's durable queue, which the frozen open never opens.
After the provider check it returns no items, availability `missing` and reason
`frozen_checkpoints_unavailable`, without touching a file. With no published
provider it returns `no_published_provider` first.

The centroid lane updater forwards its filing instant unchanged to SynapseKit's
container-vector batches: Swift `now` is a `Date`, and Rust `now_millis` is
Unix epoch milliseconds. The stored `vectors.filed_at` ISO8601 TEXT retains
that instant at millisecond precision, including a nonzero millisecond part.
The same instant is passed to publication and stale-vector deletion batches.

## Estate node tree and node names through chests

**Estate node tree (S-517).** `estateNodeTree(in:)` / `estate_node_tree(handle)` returns every active wing
(depth 1), room (depth 2) and chest (depth 3) of an open estate, in pre-order: wings and rooms in lookup-name
order, each room followed by its chests in key order. Ids are lowercase. Each node carries its parent id, depth,
kind, live drawer count (non-tombstoned drawers in its subtree), a hidden flag and an optional display name. A node
is visible exactly when it holds at least one non-tombstoned drawer at `normal` or `elevated` (the estate map's
sensitivity rule; the node counts every state, S-584); otherwise it is hidden and no name crosses the read plane. A node with no live drawer is hidden. The flag and
the count are read from the same drawers. A chest never carries a name, hidden or not (R-361). A room's directly
filed drawers are reported as one group with their own count and hidden flag (LOCUSKIT_SPEC § 12 "Containers").
Every count is the true count: a group over `chestCapacity` is reported as it is, never split or capped, and waits
for its re-bin. A stale handle fails with `estateNotOpen`; an estate with no root returns an empty tree.

**Node-name resolution resolves through the chest (S-582).** In both ports, drawer node-name resolution maps a
drawer whose parent is a chest to its room's (wing, room) (LOCUSKIT_SPEC § 12, "Every read that means the room resolves through the chest"). This holds for Rust
`EstateCoordinator::try_resolve_drawer_node_names` and every per-room computation over it, which fail when a node read
fails. The Wing and Room grant scopes in `federated_recall` resolve through the chest the same way, and a node read
that fails fails the recall: Swift throws from `resolveNodeNames` (`CrossEstateFederation.swift`).

BUG (Rust port gap, fix-forward glk-fedrecall-node-read-fails): Rust `federated_recall` builds its grant-scope map
with the infallible `build_node_name_map` (`coordinator/build_node_name_map.rs`). A failed room or chest read, or a malformed parent id,
leaves the drawer out; a failed wing read keeps the drawer with an empty wing name. Rust is to fail the recall as
Swift does.

A Wing grant discloses its own wing's drawers, chest-held ones included, and never a
same-named room in another wing. A Room grant names its room by name alone (signed token `room:<name>`), so it
matches that room name in every wing.

**Topology change signature.** `topologyChangeSignature(for:)` / `topology_change_signature` returns eleven
comma-separated counts: audit events, tunnels, KG facts, then tunnels that are retired, endorsed, contested, proposed,
superseded and withdrawn, then node rows and tombstoned node rows. A tunnel review edit (retire, endorse, contest or
withdraw), a node insert, a node tombstone or a chest revival changes it. A closed handle returns eleven zeros.
Opposite edits on two different tunnels or nodes can leave every count unchanged. A quiesced or draining estate is
refused with `estateQuiesced` / `EstateQuiesced`, in both ports, as the other background reads are (`allDrawers`,
`allTunnels`, `recallKGFactsBackground`, the three `activeTunnels` overloads, `kgFacts` and `recallKGFactTimeline`;
`kgFacts` and `activeTunnels(from:)` have no Rust coordinator twin). Each of those reads refuses once the handle
resolves, at entry, before any early return for an empty input, since the refusal depends on the estate and not the
input; a closed or closing handle gives them `estateNotOpen` (C-1), and no refusal bumps the recall generation
(ADR 0268). The reason: a quiesced estate takes no new work (§ EstateMountState), and the signature is read only to decide whether a maintenance duty runs. Status: Rust refuses through
`estate_for_verb`; Swift's no-limit `allDrawers(in:)`, `allTunnels`, `recallKGFactsBackground`, `activeTunnels`,
`kgFacts` and `recallKGFactTimeline` do not refuse yet, and Swift's `tunnelsAmong`, `chainWalk` and `applyRevisions`
return early for an empty input before they refuse. NeuronKit's Rust topology snapshot duty dirty-checks its own
fingerprint over the drawers, tunnels and KG facts it reads (`topology_inputs_token.rs`), and graph centrality keeps
a count watermark over the same three inputs; neither reads node rows.

## Wing LSA admission and Q03 reads

GLK reads each wing's current cohort through one indexed wing read
(`drawersIn(wing:)` / `drawers_in_wing`, the same admitted cohort the wing
lexicon reads), never a walk of every active drawer in the estate, so a wing
build costs that wing's rows whatever the estate holds. Admission requires
Normal/Elevated sensitivity (stored encodings 0 or 16), state codes 0 through 3,
no tombstone, resolved membership in that wing and a canonical Corpus source
record. Historical state codes and Restricted/Secret or unknown sensitivity
encodings do not enter this cohort. Source revision, digest and effective dense
text come from the canonical source. Revalidation detects edit, move, deletion
or admission changes before the replacement generation is published.

`rebuildWingLSA` rebuilds one selected wing. Existing `reindexCorpus` now includes
the scoped builds for live wings after its existing corpus reindex and reports completion
only when both complete. The generic all/dense scope overload and new
drift/duty settings are not part of this contract. An incomplete or cancelled shadow
build preserves the old paired basis/vector generation. Query admission still
requires each returned source's current revision/digest, coverage and filter.

Q03 uses `queryScopedLSA` directly or `querySignal` with `kind: dense`, model
alias `lsa`, and wing or estate scope. Estate selection enumerates live wings;
room scope is not supported. Each wing is projected and ranked in its own
space. GLK adds reciprocal-rank scores `1 / (60 + rank + 1)` and breaks fused
ties by source ID, then rechecks access during full source hydration. There is
no lexical, RI, MiniLM or default-recall fallback.

The result limit and optional budget are 1…256. The default frontier is
`min(max(limit * 4, 64), 256)` **per wing**, not a global scan/work budget.
Receipts use `lsa-fp32`, `candidateOrigin: selected_signal`, `fallback: none`
and a wing-ID-to-basis-digest `scopeGenerations` map. A single-wing read also
names its resolved model and `generation`; a multi-wing read has no fabricated
shared basis digest. Returned coverage is measured; completeness is false and
unmeasured eligible/indexed counts stay absent. Missing published wings do not
cause another provider to run. Optional expected-generation checks are a
single-wing direct-query guard.

Defaults and sync behavior are unchanged. The current contract describes the
implemented source/cohort checks, not the wider aggregate invalidation and
automatic maintenance proposals.

## Import derived-signal tail

`rebuildDerivedSignals` / `rebuild_derived_signals` is the tail an import (and
`moot_reindex`) runs after the caller's rows are durable. It reads each wing's
admitted cohort once and treats a wing as touched when that cohort holds a
selected source. For each touched wing:

- **LSA** is built from the cohort already read (the build's revalidations are
  indexed wing reads). A refusal (`work_budget`,
  `full_vocabulary_matrix_budget`, `changed_or_cancelled`, …) or a failed build
  is reported owed with its reason; the loop continues. The estate-scope
  reclaim of `lsa-v1` (CorpusKit `reclaimEstateLSA` / `reclaim_estate_lsa`) is
  owed, never thrown, when it does not finish: a shadow-busy refusal,
  recognised with `isShadowMutationBusy` / `is_shadow_mutation_busy` and never by
  its text, is reported owed as `{estate scope, lsa, shadowMutationBusy}`, and any
  other refused or failed reclaim is owed with its cause. The maintenance pass's
  `maintainScopedLSA` returns `completed` false on that refusal and the next pass
  retries; its other errors are unchanged (ADR 0306). Both ports. Status: the four
  callers' busy handling is GeniusLocusKit's change and is not on develop yet.
- **Lexicon** follows the duty's own guard: a wing of 3 to the coordinator's
  wing-lexicon budget of admitted sources (default 4,096:
  `wingLexiconMaxDocuments` / `WING_LEXICON_MAX_DOCUMENTS`; a test seam lowers
  it per coordinator) is rebuilt; a larger wing is skipped and reported owed as `budgetExceeded`, the
  census's reason; a rebuild that fails `workLimit` holds that wing refused until its content or the budget
  changes. The hold keeps the wing's cohort revision and the budget it was refused at, and no other cause:
  `workLimit` is the only refusal it holds. Each fresh wing-lexicon count drops the hold of a wing whose cohort
  revision has changed, so a content change makes that wing payable again (§ Owed and payable: the wing
  lexicon's payable is its owed count less its held refusals). Status: the drop at a fresh count is
  GeniusLocusKit's change in flight and is not on develop yet. Any other failed rebuild (`changedCohort`,
  `invalidCohort`, a storage error) is reported owed with its cause. An import
  tail passes `lexiconBuildLimit` (`importTailLexiconBuildLimit` /
  `IMPORT_TAIL_LEXICON_BUILD_LIMIT`, 16): it builds that many wing lexicons
  and reports every further touched wing owed as `deferredToDrain` instead of
  building it. A build reads its whole wing and rewrites the wing's payload in
  one transaction, and a part that touches hundreds of wings (one wing per
  person) rebuilt every one of them, per part, queued ahead of the next part's
  writes. A deferred wing's counts are already folded and dirty from the
  import's own writes, so the wing-lexicon duty census counts it and the drain
  (`runWingLexiconBatch` / `run_wing_lexicon_batch`, one wing a batch) builds
  it. A manual reindex passes no limit and builds every touched wing.
  A wing whose lexicon is already current is neither built nor owed: the
  census's own test (`isCurrent` / `is_current`: the stored membership
  revision equals the revision of the cohort just read, and the checkpoint is
  not dirty) runs on that cohort before the limit is consulted, so a current
  wing does not spend the limit, and the wing is listed in the report's
  `currentLexiconWings` / `current_lexicon_wings`. A resumed estate's reindex
  therefore rebuilds only the wings whose membership changed.

Room topics visit only the rooms of the touched wings, one child read per
wing; a room's size and selection are checked on its drawer rows before any
source text is read, so a room under three sources costs one indexed query. A
room whose topic build is refused or fails is owed in `owedTopicRooms` and in
the owed list with its cause.

The report's `owedSignals` lists every owed signal as `{scopeID, lane, reason}`
(lane `lsa`, `lexicon` or `topics`); `completed` is false whenever it is not
empty. Only a failure to read the estate itself (the wing list, a cohort) or
cancellation ends the tail with an error; the ARIA lower turns that into an
incomplete receipt, never a refusal (ARIA_MCP_SPEC § Import tails). Both ports.

Wing lexicon counts are folded at write time by the source-mutation observer,
once per source transaction (Rust: once per `capture_batch`, which opens a
LocusKit source batch): the observer groups the transaction's changes by wing
and folds each touched wing once through CorpusKit `foldMutations` /
`fold_mutations`, so a capture batch of N drawers into a wing costs one fold,
not N. The stored counts equal folding one capture at a time.

## Common identities and local acceptance

`SourceRevision` binds estate/source IDs, exact content digest and semantic context
revision. `WorkKey` adds task, semantic recipe, catalog and target-policy revision;
producer/device identity is kept outside the shared work identity. Supersession
alone does not change this key. Canonical sorted-key JSON, domain-separated SHA-256
and deterministic result IDs have shared Swift/Rust fixture coverage.

Immutable results and parts are staged durably. Acceptance verifies current source,
local qualified-profile policy, coverage, part completeness/digests and artifact
contract. Missing parts wait. Complete-with-results and complete-empty are eligible;
filtered-negative, partial, rejected and failed remain distinguishable attempts.
Selection order (4.51.0): qualified rank; then a complete result over a partial one;
then the active recipe; then partial coverage; then the lower result ID. The active
recipe is this device's active fact-extractor recipe (LocusKit's active
`fact_extractor_models` row): between results of equal rank and completeness, the one
whose `providerRecipeID` is that recipe is selected, whichever result ID is lower and
whichever arrives first. The drain sets it to the recipe it publishes under; the
receiver (and its survivor restore) reads it from the registry for fact-extraction
results (`DerivationAcceptancePolicy.activeProviderRecipeID` /
`active_provider_recipe_id`). With an active recipe set, a replay (same package,
recipe, quality profile, outcome, coverage and artifact references; only the producer
device and `createdAt`, and so the result ID, differ) is retained: the pointer is not
written and no fact is republished. The selected facts are then the same whichever of
the two is held, so the replay rule is the one place the pointer depends on arrival
order. Without an active recipe (lattice and qualification acceptance, or an estate
with no active extractor row) the order is rank, completeness, coverage, lower result
ID, independently of arrival order. The active recipe is local policy: the pointer and
the rank stay unsynced, and devices on different recipes may select different results.
Rank, read from the local `qualified-workers.json`, is the only tier that converges
devices running different recipes: until a new recipe's profile carries a higher rank
than the one it replaces, a mixed fleet keeps each device's own recipe's result. The
drain ranks its own publication 1 when it has no qualified profile, so on one device
the active recipe alone selects; without the file the receiver has no policy and
accepts no transferred result. No product step writes the file today: it is
operator-provided, so a mixed fleet converges on a new recipe only once its
profile carries a higher rank than the one it replaces. Which product step
should write it (an install step, or a qualification step that measures a
package's quality and writes its rank) is an open decision.
The accepted pointer commits in the guarded fact transaction. Complete-empty is a
successful result with no artifacts; rejection is not empty success.

Candidate-level rejection is separate from source processing completion. A
finished extraction containing valid and rejected candidates saves the valid
facts, with bounded `rejectionReasonCounts` in the canonical fact artifact and
typed progress. The accepted result remains `completeWithResults`. Rejected
candidates never become fact rows, and an all-rejected result is not empty
success. Receivers preserve the same artifact metadata and accepted facts.

The existing extraction duty uses `FactDerivationAdapter`, records attempts,
publishes grounded Tiny output through acceptance and resumes with recipe-scoped
checkpoints. Retained valid results settle debt without replacing stronger results.
Source/access checks remain live on publication and reads. A covered stored RI
`SignalSpace` is the other implemented identity consumer.

Estate format 1.11 adds `derivation_results`, `derivation_result_parts`,
`derivation_acceptance` and `fact_derivation_bindings`. Historical upgrades use the
1.10→1.11 elevator capsule; it verifies declarations/tables and stamps last.
Runtime opening runs the stamp-only check (B-17, "Runtime open: the stamp-only
check") and converts nothing; creation (provision, or `createCurrentLayout` /
`create_current_layout` on a database classified new) creates the current layout
separately. Old fact rows are not retroactively bound.


## Typed write boundary

GLK exposes typed tunnel capture and settlement, dataset-handle capture, the
fixed FDC recalculation-floor stamp, and explicit audited anchor reanchoring in
both ports. Each operation resolves through the existing mounted/stale estate
gate before it reaches LocusKit. Settlement preserves the existing atomic
lifecycle and canonical review-ledger update: accept makes a proposed tunnel
Active, reject makes it Withdrawn, and `reviewedBy` records the actor. The
existing `reason` and clock inputs are forwarded but are intentionally not
persisted in tunnel `ext`; no migration or new ledger keys are introduced.

Governed dataset filing creates the backend table, appends rows, and captures
its typed handle as one sequence. An append or handle failure drops the new
table. The subsequent signature computation is the existing governed
dataset-signature patch, after the handle is durable; failure leaves a
recoverable `signatures: pending` result and does not erase the loaded dataset.
The common Swift/Rust capture and filing contract accepts a UDC code only.
Swift's lower LocusKit call can construct a richer anchor, but facets and QIDs
are deliberately outside the shared route because the Rust lower primitive
cannot retain them.

The current ARIA v2 link/review callers and GLK conflict
proposal/supersession filers use the typed tunnel verbs. Their existing
suppression, unresolved-endpoint, and nonfatal caller result behavior remains
unchanged.

The FDC seam owns exactly `aria.fdc.recalced_data_version`. It is a fixed typed
operation, not a metadata broker, and emits no synthetic audit event, signal, or
index. Dataset capture remains the existing typed LocusKit handle path.

Enrichment-proposal resolution (`resolveEnrichmentProposal` / `resolve_enrichment_proposal`, R-227) completes an accepted enrichment proposal for one drawer. It reads the drawer, writes the supplied Q-ID into its lattice anchor through the audited reanchor, keeping the UDC code, facets and secondary Q-IDs, and then sets the drawer's enrichment-status field (provenance bits 36-41) to `qidCompleted`, keeping every other provenance bit as the read left it. The status write does not check the current status. A stale handle is refused with the estate-not-open error. An absent drawer is refused with the underlying-estate-failure error before either write. **BUG K-109.** The Rust method also refuses a quiesced or draining estate with the estate-quiesced error; the Swift method does not check mount state, an open divergence this version does not change. The two writes are not one transaction: each is atomic and audited, but if the status write fails after the anchor write has committed, the anchor stays written and the status is unchanged. Neither port has a caller outside tests; the route that accepts an enrichment proposal and calls the method is planned for 1.2. This is a written exception to the rule that a surface lands with its caller (R-151 item 5), granted by R-227 for this function only.

## § 1: What this package is

GeniusLocusKit is the layer where one estate becomes a substrate. Where
`LocusKit.Estate` is exactly one estate's structured-memory tier, the
`GeniusLocusKit` actor coordinates N estates on one device: it admits
each estate into a registry behind an opaque `EstateHandle`, projects
the unified nine-verb surface (`capture`, `recall`, `mutate`, `withdraw`,
`expunge`, `reanchor`, `learn`, `propose`, `associate`) over the
addressed estate, and runs the Brain layer that the architecture spec
§ 11–12 defines: the standing-signal scheduler, the fourteen default
standing signals (six always on, eight preference-gated; § Standing-signal
inventory update), the matrix tier, and the training daemon.

GLK is the composition root. Everything a reasoning layer (NeuronKit,
CognitionKit) or an access surface (aria-mcp) needs from the substrate
flows through the `GeniusLocusKit` actor: the verb surface, the
lattice-scoped read fan-out, the grant-gated federated read, the unified
audit log, COW branching, and the migration API. The composed kits
(LocusKit, SynapseKit, CorpusKit) are reached only through this layer's
surface; consumers above GLK do not import them directly (B-1).

This package is a **Kit**: it manages state and lifecycle. The
`GeniusLocusKit` actor owns the estate registry, one
`StandingSignalScheduler` actor per estate (each holding one QueueKit
serial lane), the per-estate `GrantStore`/`ScopeKeyVault`, and the
in-memory COW branch registry. The Swift actor holds no audit log: each
`auditLog(for:)` call builds a fresh `UnifiedAuditLog` value from the
estate's `_storagekit_audit` rows (B-9). The Rust coordinator keeps one
`UnifiedAuditLog` per estate in its registry beside the per-call build
(B-9). The
value types it moves (frames, reports, grants, audit entries) are
immutable `Sendable` structs and enums.

## § 2: Scope

This specification defines:

- The multi-estate lifecycle: `open(storage:owner:)`, `close(_:)`, internal
  registry resolution, `handles`, `openEstateCount`, and the duplicate-UUID
  refusal.
- The unified nine-verb surface and how each verb dispatches to its
  estate body, governed by the lexicon's § 7.2 acceptance matrix.
- The `similarRecall` verb (`Verbs/GeniusLocusKit+similarRecall.swift`; Rust
  `EstateCoordinator::similar_recall`): the paraphrase door. It probes the
  corpus engine's default float slot (the whole-record LSA lane) for the
  `limit` nearest drawers, keeps the lane's nearest-first order, hydrates the
  drawers through the frame filter (tombstone exclusion, the default
  sensitivity ceiling), excludes superseded, tombstoned and undeclared state
  raws (declared rejected rows return when the frame admits them), and returns `RecallHit`s whose
  `score.final` is the raw cosine similarity in [−1, 1] and `score.dense` its
  [0, 1] normalisation. No fusion, no rerank. Empty when no corpus engine is
  registered, when the lane is dark for the query, or when nothing passes
  the filter. CognitionKit's `similar_recall` recipe and ARIA's
  `moot_recall_similar` wrap it.
- The lattice-scoped read fan-out (`fanOutRecall`, `estatesOverlapping`)
  and its zoom-window overlap rule: a device-local read router, not
  federation (I-13).
- The grant-gated federated read (`federatedRecall`), the grant model
  (`Grant`, `GrantStore`, `ScopeKeyVault`, custody modes, the
  Lagrange-decay key), and the fail-closed A-versus-C refusal.
- The Brain layer: the per-estate `StandingSignalScheduler` and its
  single-serial-lane contract, the four emission classes, the fourteen
  default standing signals, the F/C/O/T matrix tier, and the threshold-gated
  training daemon.
- The unified per-estate audit log (a G-Set CRDT value over both storage
  tiers, built from the estate's stored audit rows when it is read),
  its projection, asOf reconstruction, recovery rebuild, and chain
  verification.
- COW branching: derive, promote, cherry-pick merge, disqualification (a
  refusal marker that blocks promotion and merge until the branch is
  discarded), and the parent-never-modified invariant (I-7).
- The MemPalace migration API: import, parallel-run, and zero-loss
  verification.
  - The Swift ⇄ Rust conformance obligation and the documented port gap.
- The shared-content composition contract: LocusKit owns each canonical Drawer,
  while CorpusKit indexes that same content through a GLK-owned adapter.

This specification does NOT define:

- API signatures: those live in `GENIUSLOCUSKIT_INTERFACE.md`.
- Single-estate nouns, bitmaps, the recall pipeline, container pruning,
  or the per-kit bitmap-audit trail: see `LOCUSKIT_SPEC.md`.
- Embeddings and ANN search: see `SYNAPSEKIT_SPEC.md`.
- CorpusKit's standalone document/passage storage policy: see
  `CORPUSKIT_SPEC.md`. GLK uses CorpusKit's attached-content mode.
- The job-queue mechanics the scheduler dispatches over: see
  `QUEUEKIT_SPEC.md`.
- Cross-device federation, the MCP wire protocol, and answer-assembly
  scope filtering: see `ARIA_MCP_SPEC.md`. GLK enforces the binary
  read gate locally; the wire boundary is the access surface's job
  (I-13).
- The hybrid-recall, dreaming, Bradley-Terry, and reward algorithms a
  standing signal's `emit` closure may call: those live in NeuronKit.
  GLK provides the scheduler and the emission contract, not the
  algorithms.
- The ARIA grammar the verbs realise: see `ARIALEXICONLIB_SPEC.md`.

## § 3: Position in the kit family

```
  composed kits                      substrate libraries
  LocusKit  SynapseKit  CorpusKit    SubstrateTypes  SubstrateKernel
  PersistenceKit  QueueKit           SubstrateML  EideticLib  LatticeLib
  ConvergenceKit  FactExtractionKit  ContextDistillLib  IntellectusLib
  ModelRuntimeKit                    MootProductIdentity  (+ port-specific, below)
         \                                   /
          +---------------------------------+
                          |
                    GeniusLocusKit       ← N estates, Brain layer,
                          ▲                 grants, branches, migration
                          │ composed by
                          ├── NeuronKit, CognitionKit, VaultKit
                          ├── AriaMcpKit   (the aria-mcp access surface;
                          │                 cross-device federation)
                          └── apps, tools and examples (listed below)
```

**Depends on (Swift).** The package manifest declares eighteen in-repo
packages, and the `GeniusLocusKit` target links a product from each:

- Kits: `LocusKit` (the single-estate tier and its nouns, frames, recall
  stream, manifest, schema), `SynapseKit` and `CorpusKit` (the per-estate
  vector and RAG tiers; products `CorpusKit`, `CorpusKitProviders` and
  `CorpusKitWholeRecordDense`, with the package's `AppleEncoders` trait
  forwarded to CorpusKit), `PersistenceKit` (products `PersistenceKit`,
  `PersistenceKitInMemory`, `PersistenceKitReplication` and
  `PersistenceKitSQLite`), `QueueKit` (the serial-lane dispatch substrate
  the scheduler owns one of per estate), `ConvergenceKit`,
  `FactExtractionKit` and `ModelRuntimeKit`.
- Libraries: `AriaLexiconLib` (the verb/noun/adjective vocabulary and
  acceptance matrix), `SubstrateTypes`, `SubstrateKernel`, `SubstrateML`,
  `EideticLib`, `LatticeLib`, `ContextDistillLib`, `IntellectusLib`,
  `MootProductIdentity` and `EstateEncryption`.

The `GeniusLocusKitMigrations` product (the migration capsules) depends on
`GeniusLocusKit`, `LocusKit`, `PersistenceKit`, `FactExtractionKit` and
`MootProductIdentity`.

**Depends on (Rust).** The `genius-locus-kit` crate declares the same kits
(`locus-kit`, `synapsekit`, `corpus-kit` with `corpus-kit-providers`,
`persistence-kit`, `queuekit` with its `persistencekit` feature,
`convergence-kit`, `fact-extraction-kit`, `model-runtime-kit`) and the
libraries `substrate-types`, `substrate-kernel`, `substrate-lib`,
`substrate-ml`, `engram-lib`, `eidetic-lib`, `lattice-lib`,
`context-distill-lib`, `intellectus-lib` and `moot-product-identity`, plus
the external crates `uuid`, `serde`, `serde_json`, `unicode-segmentation`,
`zeroize` and `base64`. The Rust port has no `aria-lexicon-lib` dependency:
it mirrors the lexicon in its own `verbs::lexicon` module
(`rust/src/verbs/lexicon.rs`). This is a known gap, not design:
AriaLexiconLib is the single source of truth for the vocabulary and neither
port leads, so the private Rust copy of the verbs, nouns and acceptance matrix
can drift from it. `rust/tests/verb_parity.rs` limits that drift; the fix is
the `aria-lexicon-lib` crate dependency. It has no `EstateEncryption`
counterpart dependency, and it depends on `substrate-lib` and `engram-lib`,
which the Swift target does not. The `genius-locus-kit-migrations` crate
depends on `genius-locus-kit`, `locus-kit`, `persistence-kit`, `synapsekit`,
`corpus-kit`, `corpus-kit-providers`, `fact-extraction-kit`,
`moot-product-identity`, `serde`, `serde_json`, `rusqlite` and `sqlcipher`
(the SQLCipher engine crate, named directly so the crate's engine gate test
links it). Metal is not used here.

**Consumed by (Swift, fourteen packages; twelve from library targets, two
from test targets only):** the kits `NeuronKit` (the
heaviest consumer: owns the `GeniusLocusKit` actor, drives verbs, reads
the unified audit log, authors signal `emit` closures, derives branches),
`CognitionKit`, `VaultKit` and `AriaMcpKit` (the `aria-mcp` access
surface: drives verbs and the grant-gated federated read over the wire);
the Apple packages `MootFoundationModelsKit` and `MootIntentKit`, test-only
(only their test targets declare the `GeniusLocusKit` product; their library
targets do not import it); the apps
`mootx01`, `Mootx01-App`, `moot-mgr`, `aria-mcp-server` and
`moot-math-speedtest`; the tools `moot-pump` and `estate-surgery`; and the
`SidecarDemo` example.

**Consumed by (Rust, eight crates):** `neuron-kit`, `cognition-kit`,
`vault-kit`, `aria-mcp` (AriaMcpKit), `mootx01-cli`, `aria-mcp-server`,
`moot-mgr` and `moot-math-speedtest`. `mootx01-cli` and `aria-mcp` also
depend on `genius-locus-kit-migrations`.

## § 4: Invariants

**I-1 (one handle, one estate):** an `EstateHandle` addresses exactly one
estate, keyed by its manifest `estate_uuid`. The handle is a value-type
ticket carrying a cached manifest snapshot (UUID, zoom window, name); it
holds no reference to the live `LocusKit.Estate` actor. A handle whose
registry entry has been closed is stale and every lookup of it raises
`GeniusLocusKitError.estateNotOpen`.

**I-2 (estate isolation):** estates are isolated by construction. Each
has its own injected `Storage`; the coordinator never shares a storage
across estates and the registry is keyed by handle, so no verb, read
fan-out, grant, or branch operation can cross an estate boundary except
through the explicit grant-gated `federatedRecall` path. A duplicate
`open` of the same estate UUID is refused (`duplicateEstate`) rather than
shadowing the live entry.

**I-3 (substrate access flows through the verb surface: B-1 of the
architecture):** the composed kits (LocusKit, SynapseKit, CorpusKit) are
reached only through GLK's estate verb surface. NeuronKit and CognitionKit
MAY import LocusKit to name read-only value types (e.g. `Drawer`,
`ContentKind`) in their inputs and outputs, but never call a LocusKit,
SynapseKit, or CorpusKit estate/verb/storage surface directly; all substrate
access is a verb applied to an `EstateHandle`. This is the structural form
of the architecture's layering rule and is the reason the verb surface, not
the composed kits, is GLK's consumed contract. Every consumer and test outside
GLK uses verbs and handle-scoped APIs only; `estate(for:)` is package-level to the
GeniusLocusKit package and is never a public consumer surface. The incoming-edge
read `activeTunnels(in:to:)` / `active_tunnels_to` returns the same tunnels in
both ports: target drawer equal to the argument, not tombstoned, lifecycle
active and not retired, oldest `filedAt` / `filed_at` first.

**I-4 (queue authority):** GLK holds exactly one QueueKit instance per
estate for the standing-signal lane, inside that estate's
`StandingSignalScheduler`. On a non-frozen SQLite estate that instance is a durable
queue mounted at the estate's `queue_sibling("queue.sqlite")` file; on any
other backend or a frozen handle it is a transient in-memory queue. On a frozen
handle the dreaming queue is also transient, neither queue opens that sibling,
and the fact checkpoint store skips its durable-queue requirement. A pending
count or drain status of 0 on a frozen handle says nothing about the durable
backlog. NeuronKit and CognitionKit
never import QueueKit. The scheduler is the only owner of the dispatch lane;
signal work reaches the substrate only by being enqueued and drained on that
lane. The Rust port's NeuronKit half is met: the Rust governor mints its lane through
`SerialLaneScheduler::for_estate` and has no production QueueKit or PersistenceKit
dependency (K-326 closed).

**I-5 (single serial lane per estate):** each estate's scheduler drains
its queue through a single drainer at `.serializable` isolation
(the standing-signal scheduling contract). Exactly one job is
claimed at a time, FIFO; two signals' emissions against one estate never
interleave at job grain. There is no per-signal queue and no
cross-estate lane.

**I-6 (federation is mediated at the access surface: I-13):** the
substrate does not communicate with other substrates. GLK's
"federated read" is strictly device-local: both the source and the
requester are estates already open in the same kit instance. GLK opens
no socket, performs no handshake, and exposes no `federateWith(remote:)`
API; crossing the device boundary is aria-mcp's concern. What GLK
enforces is the binary read gate (B-7), not the wire.

**I-7 (parent never modified):** a COW branch is a logical copy of
its parent at derivation time. No branch operation (capture, promote,
merge, disqualify, discard) ever writes the parent estate. Promotion and
merge re-capture branch content into the parent as new rows; they never
mutate the parent in place. Disqualify sets a marker on the branch only.
Terminal branches release their rows and keep an O(1) status shell in the
branch registry, so a won, merged, or discarded branch still reports its
status.

**I-8 (determinism: `now` passed in):** every engine computation is a
pure function of its inputs. Wall-clock time enters only as an explicit
parameter: `now: Date` on the scheduler `tick`, the grant `issueGrant`/
`revokeGrant`, `federatedRecall`, the Recall Director entry points
`recall(_:_:now:)` (the `GLKRecallRequest` and `RecallFrame` overloads), whose
one instant feeds the idle cross-encoder release, the lanes, the trace rows'
`recalledAt` and the dreaming enqueue, every migration verb, the signal
`SignalContext`, and the estate entries `open(…, now:)`, `provision(…, now:)`,
`FlatLayoutMigration.proveSeededOnly(…, now:)`, `reclaimDefaultSlot(…, now:)` and the Swift
projection backfill `KGFactSearchProjectionBackfillGateway.run(…, now:)` (the Rust backfill takes
no `now`, LOCUSKIT_SPEC § KGFactSearchProjectionBackfill).
The settle loop `payDutyUntilSettled(…, now:, clock:)` /
`pay_duty_until_settled_clocked` takes an optional caller clock and, when one is
given, reads it for each pass after the first and for the fact-retry wait;
without one its instant advances by the waits it sleeps. It never reads the
system clock. The fact-extraction run reads its caller's clock the same way,
once per source claim, for that source's lease and retry deadline (§ Batch
limits and the source lease).
The capture routes also require the caller's instant:
row-only capture, tunnel capture, batch capture, branch capture, both
branch-derive forms (S-282), and the branch release `BranchHandle.discard(now:)`.
A drawer's explicit `captureDate` overrides that
instant for its filed time; snapshot copies file at the derive instant and
keep their source `eventTime`. No scheduler, matrix-tier fold, training-daemon
pass, grant store, or verifier reads the system clock internally; the one
exception is the signal drain lease, which the scheduler takes and heartbeats
on the wall clock because the lease is infrastructure, not the engine instant.
Telemetry timestamps, elapsed-time measurements and log lines are not engine
results and may read the wall clock, as in LOCUSKIT_SPEC I-6 (the R-139
telemetry exemption): the `ts` of a verb metric, such as `remap`'s verb-error
metric, is such a read, and none of them reaches a return value or a stored row.
A public verb or handle method that lets its caller omit `now` (a `now: Date =
Date()` default, as on `expunge`, `settleTunnel`,
`runRoomTopicsBatch`, `setSSCFacts(in:_:for:now:)`,
`withdraw`, `learn`, `captureDatasetHandle`, `factsForMemory`,
`memoriesForFact`, `readDiaryEntries` and `recallWithWingLexicon`, or the
clockless `memoriesForFacts(_:factIDs:limit:)` beside the
required-`now` form, which serves CognitionKit's `RecipeEstateReads`
requirement until that requirement takes `now`, or the clockless `recall(_:_:)`
forms beside the required-`now` forms, which serve CognitionKit's
`RecipeEstateReads` the same way)
reads the system clock once, at its own boundary, and passes that instant down;
no engine below it reads the clock. Each such verb is due a required `now`.
Swift `drainStatuses(_:now:)` takes the caller's instant; there is no
clockless form. The Rust ports pair a `_at` form that takes `now: i64` (epoch
milliseconds) and reads no clock with a clockless form that reads the clock
once and delegates (`compute_dataset_signatures_at`, `facts_for_memory_at`,
`memories_for_facts_at`, `memories_for_fact_at` and
`insert_recall_traces_at`); the clockless forms go when their outside callers
pass an instant. `reanchor_at`, `mutate_at`, `reanchor_anchor_at`,
`duty_debt_at(handle, kind, now_millis)` and
`drain_statuses_at(handle, now_millis)` have no clockless form;
`drain_statuses_at` reads a monotonic clock for its owed-encode cache TTL,
and that read is never written or reported.
Branch discard has no such form: `BranchHandle.discard(now:)` is the only
discard requirement, and no branch discard reads the clock. `propose`,
`addDiaryEntry(in:_:now:)`, `vagueRecall` and `associate(_:_:now:)` take a
required `now: Date`: every caller, inside GeniusLocusKit or outside it,
passes its own instant. The Rust twins `add_whole_diary_entry` and
`vague_recall` take no instant, because the Rust coordinator builds their
stores at open.
`associate` passes its instant to `Estate.associate`, which stamps it as the
association's `filedAt`. The standing-signal scheduler passes the drain's
instant (`drainAll(now:)`) to every routed emission: propose, mutate candidate
(routed as propose) and associate.

**I-9 (dates stored as TEXT ISO8601):** the only date column GLK declares
is the `grants` table (`issued_at`, `revoked_at`); both are
PersistenceKit `.timestamp`, which maps to TEXT ISO8601, never REAL.
Rationale: human readability, string sortability, timezone correctness.
- **Writer.** Both ports write `issued_at`, `revoked_at` and
  `decay_started_at` as native timestamps: Swift `.timestamp(date)`, Rust
  `TypedValue::Timestamp` with the millisecond from `epoch_millis_from_secs`.
  The backend applies the PersistenceKit clamp: SQLite stores the canonical
  millisecond text, PostgreSQL a TIMESTAMPTZ (PERSISTENCEKIT_SPEC I-3).
- **Rust `revoke(id, text)`.** It reads its text through
  `timestamp::parse_iso8601` and refuses text it does not read with
  `GrantStoreError::InvalidRevocationTime`, writing nothing.
  `revoke_at_unix` writes the instant directly.
- **Rust failures.** A grant-store failure (the insert in `issue_grant`, the
  existence count and the revoke in `revoke_grant`) or a grant-audit write
  failure is `GrantError::StorageFailure` carrying the storage error's text
  (Swift rethrows the store's error). It is never reported as `GrantNotFound`.
  An exhausted audit-stamp generator is `GrantError::CounterExhausted` (Swift
  `GeniusLocusKitError.counterExhausted`): no stamp is drawn and the grant-audit
  entry is not written; the grant row or the revocation written before it
  stands.

**I-9b (a grant id in both spellings):** a grant id is looked up in both
stored spellings (LOCUSKIT_SPEC § ID binding): Swift writes `grants.id`
uppercase, Rust lowercase, so a grant both ports wrote is two rows. `get`
answers with the stricter copy (a revoked copy if any copy is revoked,
otherwise the smallest remaining budget), `debitBudget` / `debit_budget`
debits from the smallest budget and writes the result to every copy, so no
copy's budget rises, and `revoke` and `exists` act on every copy. Swift
`GrantStore.strictest`, Rust `GrantStore::strictest`.

**I-9a (grant date reads; the revocation read rule):** both ports read
the grant dates (`issued_at`, `revoked_at`, `decay_started_at`) through
the PersistenceKit codec: stored text through Swift `ISO8601.date(from:)`
/ Rust `timestamp::parse_iso8601`, which accept the canonical
millisecond form and the whole-second form. A native timestamp value is
the instant itself; in Rust it is epoch milliseconds, divided by 1000 into
the grant subsystem's f64 Unix seconds. `revoked_at` fails closed:
- NULL or an absent column reads as live (`revokedAt == nil` /
  `revoked_at == None`);
- a value that reads as a date reads as revoked at that instant;
- any other value (text that is not ISO-8601, empty text, a value of
  another type) still reads as revoked, at 0001-01-01T00:00:00.000Z
  (the PersistenceKit write floor; Swift
  `GrantStore.unreadableRevocationInstant`, Rust
  `UNREADABLE_REVOCATION_UNIX_SECS`). It never reads as live.
- The rule applies to the value the backend hands back. A backend that
  refuses corrupt timestamp text at read raises its storage error instead,
  which also grants nothing. SQLite and PostgreSQL do this in both ports
  (`corruptStoredValue` / `CorruptStoredValue`). The sentinel is reached for
  values a backend returns as written: InMemory, and the Rust text-dict
  `decode_row`.
- Active-grant lists filter on `revoked_at IS NULL` in storage, so any
  non-NULL value is already excluded there. The read rule makes `get`
  agree with that filter.
- The ports' parsers may disagree on exotic text, such as an offset form
  before 1582-10-15 or lowercase markers. Such a value then reads as
  revoked in both ports, at different instants; it never reads as
  revoked in one port and live in the other.
- An `issued_at` that does not read as a date still throws
  `corruptIssuedAt` / `CorruptIssuedAt`.
- On PostgreSQL, in both ports, a `revoked_at` the reader cannot decode is a
  storage error from `get`, never NULL (PERSISTENCEKIT_SPEC I-3a), so it
  never reads as live. The grant store treats it as any read failure: `get`,
  `active` and `expired` rethrow it (Swift `StorageError.corruptStoredValue`;
  Rust `GrantStoreError::StorageFailure` carrying `CorruptStoredValue`).
  Gates: Swift `PostgreSQLStrictReadTests` (live) and Rust
  `grant_store_postgres_live`; `GrantStoreUnreadableValueTests` pins the
  store's rethrow, which this rule relies on.

**I-9c (the grant signing token epoch, R-22):** the signing payload
(`grant-v1|…`) is the cross-port contract. It carries `issuedAt`, the
`until:` instant and the decay `start:` as Apple reference-date seconds
(seconds since 2001-01-01T00:00:00Z), printed in Swift's `String(Double)`
form, in both ports. Swift signs `timeIntervalSinceReferenceDate`. Rust holds
these instants as Unix seconds (I-9a) and converts when it builds a token
(`grants::grant` `reference_date_seconds`): a whole-millisecond instant is
rebuilt from its milliseconds as whole reference seconds plus `ms / 1000`,
the arithmetic of Swift `ISO8601.date(from:)`, so a stored instant prints the
same digits in both ports; an instant that is not a whole millisecond is
shifted by 978,307,200 s. A signature made in either port verifies in the
other. Stored grants carry dates and a signature, never an epoch number, so
the epoch needs no migration. Shared vectors: `Tests/Fixtures/grant_signing_tokens.json`
(Swift `GrantSigningTokenVectorTests`, Rust `grant_signing_token_vectors`).
- Signed instants are stored instants (R-22): the grant store keeps
  `issued_at` and `decay_started_at` in timestamp columns at millisecond
  precision (PERSISTENCEKIT_SPEC I-3), so issuance takes `issuedAt` and the
  time-aging start to that millisecond before the grant is signed (Swift
  `Grant.storedInstant`, the codec's own round trip; Rust
  `Grant::stored_instant`, `epoch_millis_from_secs` clamped and read back as
  `ms / 1000`; Rust `issue_grant` issues at the same instants and signs the
  canonical payload with the estate's key loaded from LocusKit). The `until`
  instant is taken to the millisecond as
  well and stored in `lifetime_json` as the codec's millisecond text (I-9d),
  so every signed instant is a whole millisecond. A grant issued at a `now` with digits below
  the millisecond therefore verifies after it is stored and read back, and at
  the federation boundary (Swift `GrantMillisecondRoundTripTests`, through
  `issueGrant` on SQLite and federated recall; Rust
  `grant_millisecond_round_trip`, through `issue_grant` and the grant store,
  which writes milliseconds on every backend, and federated recall, with a
  SQLite round trip for an aligned instant).
  Each port rounds as its own store writes (Swift: half up on the Unix
  millisecond; Rust: half away from zero), so the two can pick different
  milliseconds only for an exact tie before 1970; a grant read back from the
  store carries the millisecond its writer chose, in either port.
- Known gap (open, PersistenceKit): Swift's PostgreSQL backend decodes a
  TIMESTAMPTZ through PostgresNIO (Unix-offset seconds plus microseconds /
  1e6), not through the timestamp codec. For some instants outside about
  2018 to 2027 the decoded `Date` differs from the codec's in the last bit,
  which prints different token digits, so a Swift grant with such an
  `issuedAt` or time-aging start does not verify after a PostgreSQL round
  trip. SQLite and InMemory are not affected.
- Re-signing grants signed before this rule over a sub-millisecond instant
  awaits a ruling. No caller in this repository issues signed grants outside
  tests (Swift `issueGrant` is public API with no production caller here;
  Rust `issue_grant` signs in the same way).

**I-9d (the grant wire form, R-42):** `grants.scope_json` and
`grants.lifetime_json` hold one type-tagged JSON form in both ports, from
estate format 1.17:

    {"type":"wholeEstate"}
    {"type":"wing","name":"…"}             {"type":"room","name":"…"}
    {"type":"latticeSubtree","udc_code":"…"}
    {"type":"singleRow","id":"<lowercase hyphenated UUID>"}
    {"type":"permanent"}
    {"type":"until","deadline":"YYYY-MM-DDTHH:MM:SS.fffZ"}
    {"type":"decayWindow","seconds":N}

- Both ports write the same bytes: keys in this order, no whitespace,
  strings escaped as serde_json escapes them (Swift `GrantWireForm.json`,
  written out by hand; Rust's serde writer). The `until` deadline is
  ISO-8601 UTC text at millisecond precision through the PersistenceKit
  codec, never a number.
- The readers are strict and agree: an unknown or extra key, a missing
  payload, an unknown tag, a deadline that is not the codec's canonical text,
  a `singleRow` id that is not the lowercase hyphenated spelling, or a
  non-integer `seconds` does not decode, and the read reports a corrupt row.
- A pre-1.17 form (the Swift synthesized form, or the Rust form with a
  numeric deadline) is refused at read, and the grant is never read in the
  old form. The fix-it depends on the estate's format stamp, which the
  grant store reads from its own storage only when it refuses a row:
  - Below 1.17, unstamped, or with a stamp that does not read: the 1.16 ->
    1.17 hop has not run, so the fix-it names `mootx01 upgrade`. Swift
    `GrantError.legacyWireForm(column:)`, whose `errorDescription` is the
    fix-it; Rust `GrantStoreError::LegacyWireForm { column, fix_it }`. The
    text is "grants.<column> holds a grant written before estate format
    1.17; run `mootx01 upgrade` to convert it" in both ports.
  - At 1.17 or later: the hop has already run and left this row as it was
    (it could not convert it, or an older binary wrote it afterwards), so
    rerunning upgrade does nothing. The grant stays refused, which fails
    closed (R-42), and the owner re-issues it. Swift
    `GrantError.unconvertedWireForm(id:column:)`, whose `errorDescription`
    is the fix-it; Rust
    `GrantStoreError::UnconvertedWireForm { id, column, fix_it }`. The text
    is "grant <id>: grants.<column> holds a wire form from before estate
    format 1.17 that `mootx01 upgrade` cannot convert, because this estate
    is already at format 1.17; the estate owner must re-issue it: revoke
    grant <id> and issue a new grant in its place" in both ports, with the
    id in lowercase hyphenated form. Revoking comes first because the
    active-grant read decodes every unrevoked row, so the unreadable row
    keeps that read refusing until it is revoked; revoke reads no column,
    so it works on this row.
  - The budget debit (Swift `GrantStore.debitBudget`, Rust
    `GrantStore::debit_budget`) decodes every copy of the grant before it
    writes, so it gives the same refusal, with the same fix-it, and leaves
    `inference_budget` unchanged on every copy.
  The column readers alone (Swift `GrantWireForm.scope(fromColumn:)` /
  `lifetime(fromColumn:)`, Rust `GrantStore::decode_storage_row` and
  `decode_row`) read no stamp and always give the upgrade fix-it.
- Shared vectors: `Tests/Conformance/grant_wire_form_vectors.json` pins every
  scope and lifetime case, the legacy forms with their conversions and
  signing tokens, the refused texts, the upgrade fix-it (`fix_it`) and the
  re-issue fix-it for an example grant id (`unconverted_fix_it`) (Swift
  `GrantWireFormVectorTests`, `GrantWireFormMigrationTests`; Rust
  `grant_wire_form_vectors`, `grant_wire_form_migration_tests`).

**I-10 (no Bool stored properties on entities):** GLK's persisted entity
is the `Grant`; its lifecycle state is carried in the unified audit log's
`before`/`after` `.bitmap` values (active-bit transition on issue/revoke),
not as a stored `Bool`. The `Bool` fields that appear on value types
(`ExpungeFrame.confirmation`, `UnifiedRowProjection.withdrawn`/`expunged`,
`TrainingThresholdDecision.isActive`) are transient frame inputs or
computed projection results, not stored entity columns.

**I-11 (unified audit log is a G-Set CRDT):** a `UnifiedAuditLog` value
(the per-estate log `auditLog(for:)` builds, B-9) is a grow-only set keyed
by each entry's SHA-256
content hash over its wire encoding. `add` is idempotent; `merge` is set
union and therefore commutative, associative, and idempotent. Entries
are immutable; two replicas producing the same logical mutation produce
identical IDs and dedupe on merge. Ingress (`add`, and therefore every
path that routes through it) unconditionally rejects an entry whose
stored id does not match its recomputed content hash: never re-admits
it, never overwrites a valid entry with the same id (a477800,
ce-audit-content-id 5101e112). The rejection is counted
(`rejectedEntryCount` / Rust `rejected_count()`), monotonic and excluded
from structural equality, so a log's ingress history is observable
without weakening the defence (AUDIT-ALERT-RESTORE, 2026-07-09;
NeuronKit SPEC § 9 C-4/C-12).

**I-12 (HLC total order across tiers):** every unified audit entry is
stamped with the shared `HLC` type from SubstrateTypes (Swift
`SubstrateTypes.HLC`, Rust `substrate_types::hlc::HLC`); GLK defines no HLC
type of its own. `HLC` is totally ordered over
`(physicalTime, logicalCount, nodeID)`. The audit projection, asOf
reconstruction, matrix rebuild, and chain verification all sort by HLC,
so they are order-independent given the HLC stamps.

**I-13 (verb-noun vocabulary is the lexicon's):** GLK's nine verb methods
map one-to-one onto `AriaLexiconLib.Verb`, in the same names. The
`(verb, noun)` legality the surface targets is the lexicon's § 7.2
acceptance matrix, checked as data through `AriaLexiconConformance`, not
re-derived.

**I-14 (transition gate excludes reads and grant events):** the training
daemon's admission gate counts only state-changing verbs (`capture`,
`mutate`, `withdraw`, `expunge`, `reanchor`). Read verbs (`recall`,
`propose`, `associate`, `learn`, `dreamCompact`, `migrate`) and the
federation grant/key verbs (`grantIssued`, `grantRevoked`, `keyDecayed`,
`physicalKeyDecayed`) do not advance the count. This is the same
partition the matrix rebuild uses to decide which entries feed F/O.

**I-15 (cross-version parity):** the Swift and Rust versions are
conformance-gated against shared test vectors across the whole surface,
the verb vocabulary, the audit log/projection/recovery, the scheduler
emission ordering, the matrix tier, the training daemon, and the grant,
federation, branch, and migration surfaces. Value-level results must
agree; neither version leads.

**I-16 (composite schema version is the live sum of its component versions):** the GLK
composite schema version is the live sum of twelve component schema versions,
the same sum in the same order in both ports (`GeniusLocusKitSchema.version` in
Swift, `composite_schema()` in Rust): LocusKit, SynapseKit's VectorStore and
VectorRepresentationClaims, the CorpusKit attached profile, EstateFormatStore,
grants (a fixed 1), MatrixRecordStore, DerivationStore, FactDerivationBindingStore,
WingLexiconStore payload, FactCanonicalValueStore, and PreferredWorkerStore. The
version is never restated as a number. CorpusKit's standalone content,
passage/chunk, and removed-source schemas are not component declarations in a
GLK composite. Any component bump advances the composite and therefore the
replication schema gate. Historical version 7 described the 1.0
layout; the 1.1 migration advances it rather than pretending that the old
`BundleStore` remains part of GLK.

The composite owns no tables (ADR 0290). Every table in a GLK estate belongs to
the one component declaration that lists it under its own kit ID, and that
declaration creates it. The `GeniusLocusKit` declaration that GLK passes to
`open(schema:)` and to the admitted schema entry lists no tables: it records
only the composite version, the replication schema gate. A new estate opens
each component's declaration first and then the composite, which PersistenceKit
takes as a kit new to an existing store (PERSISTENCEKIT_SPEC, Who runs the
ladder). An existing estate's composite row at the current sum runs no DDL.
Every open of an existing estate opens each component declaration under its own
kit ID with `openExisting` (PERSISTENCEKIT_SPEC B-27: read-only registration,
which refuses as every other open does), then the tableless composite for the
version gate. `openExisting` is an open, so a declaration that is never opened
that way is never checked. The
table list that `StorageReplicator.flush` and `hydrate` copy is the union of the
component declarations' tables, a value of its own that is never opened, with
`openExisting` or any other call. A
hydrate into a new in-memory store opens each component's declaration there
before the copy, as provision does. Both ports. Status: on develop the composite
declaration still lists every component's tables; GeniusLocusKit's change
removes them.

**I-17 (one canonical content row):** LocusKit owns the canonical Drawer row and
`Drawer.id` in every GLK estate. GLK injects a LocusKit-backed
`CorpusContentSource` into CorpusKit. CorpusKit persists only derived retrieval
state keyed by that Drawer id and never stores Drawer text in a document,
passage, chunk, queue payload, or metadata copy.

**I-18 (passage chunking is dark in GLK):** GLK always selects
`CorpusIndexUnitPolicy.wholeContent`. Passage production and standalone chunk
compatibility types are unreachable from GLK and MOOTx01. Corpus BM25, vector,
provider-basis, counts, and checkpoints operate at Drawer identity; recall
returns that identity without a chunk-to-Drawer translation join.

**I-19 (migration preserves canonical state):** upgrading a legacy estate may
delete only redundant Corpus content/chunk rows and Corpus-derived indexes.
Canonical Drawers, their audit/history relationships, and unrelated
Drawer-keyed vector lanes are preserved. CorpusKit's derived BM25/vector and
provider basis/count state is rebuilt from Drawers before the Corpus lane is
made available.

**I-20 (historical migration is optional build baggage):** current-format GLK
runtime and attached CorpusKit composition contain no concrete historical
migration implementation. Each historical step is a separate capsule selected
at build time by a declared minimum estate-format floor. A consumer that starts
with fresh/current estates compiles no capsules; a consumer that supports floor
1.0 compiles the 1.0-to-1.1 and 1.4-to-1.5 capsules, followed by every
retained later hop through 1.19-to-1.20 (current format 1.20), and refuses
estates below that floor before any destructive transition; floors 1.1, 1.2,
1.3, and 1.4 skip 1.0-to-1.1 and start at 1.4-to-1.5, followed by the
same later hops through 1.19-to-1.20. None of these floors compiles the
retired 1.1-to-1.2, 1.2-to-1.3, or 1.3-to-1.4 capsules, because nothing
separates those stamps any more: the 1.1-to-1.2 step added a column CorpusKit's own
ladder adds, the 1.2-to-1.3 step added a LocusKit column that schema v19
removed, and the 1.3-to-1.4 step seeded a setting that retired (I-21, I-23).

**I-21 (estate format V1_2: composition-policy column present; historical
record):** as of V1_2, `corpus_index_state` carries the `composition_policy`
column (TEXT NOT NULL DEFAULT ''). CorpusKit's checkpoint ladder (v2→v3)
adds it at open, so the 1.1→1.2 capsule that once stamped V1_2 no longer
exists; a 1.1-stamped estate proceeds straight to the 1.4→1.5 capsule. The
column was neither written nor read once the composition policy retired
(CorpusKit spec 1.28.0), and the 1.5→1.6 capsule drops it (I-25).

**I-22 (estate format V1_3: distilled-source-digest column, schema 1–18
only):** as of V1_3, `drawers` carried the `distilled_source_digest` column
(TEXT NULL, LocusKit schema v18). Schema 19 (Encoder Rerank Program)
removed this column and the other stored-distillation columns; V1_3 estates
reaching schema 19 via upgrade no longer carry it. This invariant is retained
as a record for the V1_3/schema-18 era.

**I-23 (estate format V1_4: the index composition policy was a stored
estate setting; historical record):** between V1_4 and GeniusLocusKit 2.22.0
the estate manifest carried `index_composition_policy`, an
`IndexCompositionPolicy.id` (`lex=<source>;dense=<source>`) naming which text
each search index lane was built from, seeded at creation and by the 1.3→1.4
capsule. Since schema 19 every id composed the same document, so the setting
retired with the policy (2.23.0): nothing reads the key, nothing writes it,
no capsule seeds it, and `mootx01 db composition` is gone. An estate that
stored the key still opens; the value is ignored and is not rewritten. Every
Corpus indexes the one composition: the content plus its `ssc_facts`
supplement.

**ssc_facts generation per port (the ports differ by design):**

- Swift (`EnrichmentStage.facts(forContent:)`): Swift is Apple-ecosystem code,
  so `ssc_facts` is generated with NLTagger `.nameType` (people, places,
  organisations) as its primary path. The word-class path is a convenience
  fallback for someone building the Swift code on a platform without
  NaturalLanguage (the `#if canImport(NaturalLanguage)` guard), and it also
  runs when NLTagger finds no named entity.
- Rust (`enrichment_stage::facts`): only the word-class path exists today.
  Rust needs a crate that does what Apple's NLTagger does (named-entity
  tagging); that is future work.
- The two ports will never agree on this value. That is a deliberate product
  design choice: NLTagger is too useful to replace, and the difference affects
  product speed and size more than search results. Where identical values are
  needed, a Swift build without NaturalLanguage runs only the word-class path,
  the same path Rust runs.

**I-24 (estate format V1_5: the schema-version ledger carries the SynapseKit
kit ids):** as of V1_5 the PersistenceKit schema-version ledger
(`_storagekit_migrations` on SQLite; the `schema_version:<kitID>` keys of
`_storagekit_meta` on PostgreSQL) records the vector tier under the kit ids
`SynapseKit` (the vector store, schema v6) and `SynapseKitClaims` (the
representation-claims ledger, schema v1). Estates written before V1_5 carry the
same two rows under `VectorKit` and `VectorKitClaims`, the kit's name before
it was renamed (that name collided with Apple's MapKit VectorKit framework).
The `StorageLedgerKitIDMigration` capsule (the 1.4→1.5 capsule) moves each row
to its new id through `Storage.renameSchemaKit(from:to:)` (PERSISTENCEKIT_SPEC
I-7a), keeping the row's version and applied-at instant, then stamps V1_5. The
rewrite is idempotent: an estate with no row under an old id is left as it is,
and a row already present under the new id is never overwritten (the old row
is then left in place and the capsule reports the conflict). The rewrite runs
before every other capsule in the chain, because the 1.0→1.1 capsule opens the
vector store, and before `wireSubstores`, because the store's own schema
ladder looks its version up by kit id: a store that finds no row treats the
estate as version 0 and replays its ladder from the start against the v6
layout, whose v5→v6 step rebuilds `vectors` through a copy table that folds
every row's generation to 0 (and fails outright when a serving and a shadow
row share a key) and leaves a duplicate ledger row under the old id. The
V1_5 stamp is the last write of this hop,
after every older capsule has stamped its own format, so a crash mid-chain
never leaves an estate stamped V1_5 with an older capsule's work undone. The
stamp is also what protects a migrated estate from a pre-rename runtime: that
runtime reads a format newer than its own and refuses the open
(`unsupportedFuture`) instead of opening the vector store under the old id and
replaying. The rewrite runs in `GLKMigrationCatalog.prepare` (Swift, with
`offlineUpgrade: true`) and `run_offline_migration_chain` (Rust), reached only
through the upgrade entry (`mootx01 upgrade`, and `upgrade --backfill-only`); runtime
opens must not invoke it (R-287). Fresh estates are provisioned under the new ids
from the start and are stamped at the current format (V1_20) without running
the capsule.

**I-25 (estate format V1_6: the composition-policy column is gone):** as of
V1_6, `corpus_index_state` carries no `composition_policy` column. CorpusKit's
checkpoint ladder drops it at schema v4 (CORPUSKIT_SPEC 2.1.0), but a
populated estate opens CorpusKit only through the composite estate
declarations, which carry no migrations, so the ladder never runs at serve
open. The `IndexCompositionColumnDropMigration` capsule (the 1.5→1.6 capsule)
replays the checkpoint ladder on the estate storage through
`Storage.migrate(to: CorpusIndexStateStore.schemaDeclaration)` and stamps
V1_6. The replay is correct on every estate shape: a ledger row at v3 replays
v3→v4 (the drop); no ledger row (the composite shape every provisioned estate
has) replays from version 0, where `addColumn` skips the columns already
present and the v3→v4 step drops the column; and a second run finds the
column gone and passes through, because PersistenceKit `dropColumn` is
idempotent (PERSISTENCEKIT_SPEC I-7b). Every checkpoint row survives with its
other fields intact. The capsule runs after the 1.4→1.5 stamp and before the
later capsules, so a crash mid-chain never leaves an estate stamped V1_6 with an
older capsule's work undone; it runs before `wireSubstores`, which opens the
engine over the migrated table. Reached only through the upgrade entry
(`prepare` with `offlineUpgrade: true` in Swift, `run_offline_migration_chain` in
Rust), which `mootx01 upgrade` calls; runtime opens must not invoke it (R-287). Fresh
estates are created at
checkpoint schema v4 without the column and are stamped at the current format (V1_20) without
running the capsule.

**I-26 (estate format V1_7: the whole-record float rows are gone):** as of
V1_7 a populated estate carries, for the slots the capsule released, none of
the retired whole-record dense lane's `vectors` rows (the float32 payload at
`vector_index` 1 that lane read, 3.7.0; wing-scoped LSA rows, `lsa-v1/<wing>`,
are outside this, S-507)
and no `hnsw_graph` row (the float lane's approximate index), its binary
sidecar (`<estate>.vectors.vec`) is rebuilt from the surviving rows so its
live count and generation match the serving table, and the CorpusKit
consumer holds no representation claim on `vector_index` 1 for the slots the
capsule released; a provider added to the estate later gains lane 1 and its
rows (CORPUSKIT_SPEC I-21). The
`WholeRecordFloatVacuumMigration` capsule (the 1.6→1.7 capsule) does the
work through `VectorStore.reclaimWholeRecordFloatRows` /
`reclaim_whole_record_float_rows` (SYNAPSEKIT_SPEC), releases the lane-1
claims of the `corpus` consumer and stamps V1_7. Kind 0 (binary
fingerprints) and kind 2 (Arctic spans) are never touched, so the binary
lane returns the same ordered neighbours before and after. The CorpusKit
engine claims lane 0 and lane 1 (`claimedLanes` / `CLAIMED_LANES` is
`[0, 1]`) in every build of both ports; there is no build switch for the float
lane (CORPUSKIT_SPEC I-21). Every CorpusKit engine writer desires lane 1 only
for a slot that holds it or whose model has no coverage row (`desiredClaims` /
`desired_claim_keys`; CORPUSKIT_SPEC I-21, S-505). Reconcile
(`reconcileConfiguredProviders(now:)` / `reconcile_configured_providers`)
never re-creates the released claim; the index, drain and prepare paths
(through `registerDesiredClaims` / `register_desired_claims`, which
`registerClaims(now:)` / `register_claims` also calls) and the public
`backfillProviderCoverage` / `backfill_provider_coverage` register only that
set and write a slot's float row only while it holds the slot's lane-1 key;
`recomposeDenseVector(id:)` / `recompose_dense_vector` registers no claim and
writes float rows only for that set. A released estate's next ingest therefore
neither re-claims lane 1 nor writes a kind-1 row. The capsule leaves an audition
estate's rows in place when the manifest's `embedding_provider` names a
whole-record provider (present, non-empty, not `encoder`), stamping V1_7
without deleting anything. Idempotent: a second run deletes nothing,
releases nothing and rewrites an identical sidecar. The capsule runs after the
1.5→1.6 stamp and before the later capsules, so a crash mid-chain never leaves
an estate stamped V1_7 with an older capsule's work undone; it runs before
`wireSubstores`. Reached only through the upgrade entry (Swift `prepare` with
`offlineUpgrade: true`, Rust `run_offline_migration_chain`), which `mootx01
upgrade` calls (its whole-record vacuum step is the first estate open of the
sequence and reports the reclaimed rows and bytes in one line, both ports); runtime
opens must not invoke it (R-287). Fresh estates are born without the rows and are
stamped at the current format (V1_20) without running the capsule.

**I-26a (the capsules use the storage's one VectorStore):** the two capsules
that write the `vectors` table, the 1.0→1.1 shared-content migration (its
`legacyDerivedCleared` exact-key deletes) and the 1.6→1.7 whole-record float
vacuum, take their store with `VectorStore.shared(for:sidecarURL:)` /
`VectorStore::shared_for` (SYNAPSEKIT_SPEC § 11), never by constructing one.
The lookup is keyed on the storage object the coordinator holds for the estate
(the storage given to `open`, the one `migrationStorage(for:)` /
`migration_storage` returns), with the conventional sidecar
(`defaultSidecarURL(for:)` / `default_sidecar_path`), so a store another opener
already holds on that storage is the store the capsule writes through. When
that live store was opened with a different sidecar the lookup refuses and the
capsule stops before deleting anything: the shared-content migration with
`SharedContentMigrationError.storageFailure` / `StorageFailure` at
`legacyInventoryCaptured`, its reason naming the shared VectorStore lookup; the
vacuum with `WholeRecordFloatVacuumMigrationError.vacuumFailed` /
`VacuumFailed`, its reason carrying `storeConfigurationMismatch`. Both ports.

**I-27 (estate format V1_8: the fact-extraction setting is present):** as of
V1_8 a populated estate carries a `fact_extraction` setting whose value is the
plain string `"on"` or `"off"`. The capsule seeds it as a row of the estate
preferences table (§ Estate preferences table, *The estate settings*). An
estate that already carried the setting before the capsule ran keeps its stored
value unchanged: a row in the table, or a manifest row an older build wrote,
which `mootx01 upgrade`'s manifest fold then carries into the table (4.100.0);
only a setting held in neither is seeded with `"off"`. The
`FactExtractionSettingMigration` capsule (the 1.7→1.8 capsule) does the
seeding through `GeniusLocusKit.runFactExtractionSettingMigration` /
`run_fact_extraction_setting_migration` and stamps V1_8. Idempotent: a
second run finds the key already present, skips the write, and re-stamps
V1_8 as a no-op. Reached only through the upgrade entry (Swift `prepare` with
`offlineUpgrade: true`, Rust `run_offline_migration_chain`), which `mootx01
upgrade` calls; runtime opens must not invoke it (R-287). A fresh estate is created at the current
format and carries no `fact_extraction` row until one is provisioned. The
accessor reads an absent or unrecognised row as `"off"`, so the setting reads
the same on a fresh estate as on a seeded one. The setting does not decide
whether extraction runs: the fact-extraction gate does, and no value of
this setting opens it (§ FACT_EXTRACTION_DUTY, *The gate (off by default)*). Inside
GeniusLocusKit only the drain status and the 1.7→1.8 capsule's held-value
check read the setting.

**Chest preferences (ADR-027).** `chest_contradiction_candidates` and
`chest_recall_diversity` are `on` / `off` switches whose default is `off`.
No capsule seeds them: an absent row reads `off`, so an estate carries no
row until one is provisioned, and a fresh estate reads the same as a seeded
one. The 1.1 benchmark measures each against one artifact set, off (the
default) and on.

**I-28 (estate format V1_9: the five remaining preferences are present and
the rating table exists):** as of V1_9 a populated estate carries a setting
for each of `consolidation`, `contradiction_sweep`, `cross_encoder_routing`,
`maintenance` and `adaptive_recall` whose value is the plain string `"on"` or
`"off"` (seeded as preferences-table rows, held as I-27 says), and carries the `recall_ratings` table
(`drawer_id TEXT PRIMARY KEY NOT NULL, rating REAL NOT NULL, contests
INTEGER NOT NULL, updated_at TEXT NOT NULL`, schema ladder kit id
`GLKRecallRatings` version 1). An estate that already carried a setting
before the capsule ran (a table row, or a manifest row an older build wrote)
keeps its stored value unchanged; only a setting held in neither is seeded
with `"on"`; the capsule never overwrites. A storage error on the
read propagates rather than reading as absent. The `PreferenceSeedMigration`
capsule (the 1.8→1.9 capsule) does the seeding through
`GeniusLocusKit.runPreferenceSeedMigration` / `run_preference_seed_migration`,
creates the table through the storage schema ladder and stamps V1_9.
Idempotent: a second run finds every key present and the ladder at version
1, skips both writes, and re-stamps V1_9 as a no-op. Reached only through
the upgrade entry (Swift `prepare` with `offlineUpgrade: true`, Rust
`run_offline_migration_chain`) as the 1.8→1.9 hop, which runs after the 1.7→1.8
capsule and before the 1.9→1.10 capsule; runtime opens must not invoke it
(R-287). A fresh estate is created at the current
format and carries no preference rows until one is provisioned; the accessor
reads an absent row of these five as `"on"` (an absent `fact_extraction` reads
`"off"`, I-27).

## § 5: Behavioral contracts

**B-1 (open composes then registers):** `open(storage:owner:)` opens a
`LocusKit.Estate` over the supplied storage, reads its manifest, derives
the `EstateHandle` (validating the UUID and the zoom window), refuses a
duplicate UUID, constructs a GLK-owned LocusKit-to-`CorpusContentSource`
adapter, and opens CorpusKit in attached whole-content mode over that adapter.
It then registers the estate and retains its storage for the grant surface.
The Swift actor mints no audit log (the log is read from storage on each
call, B-9); the Rust coordinator inserts an empty `UnifiedAuditLog` into its
per-estate audit registry. Opening attached CorpusKit must not register
standalone content/passage schemas. Swift
`open(storage:owner:identityKeyStore:federate:frozen:now:)` passes the caller's
`now` to `LocusKit.Estate.open`, which stamps a first open's manifest with it
and seeds the estate clock from it; Rust `open` takes a store the caller has
already built, so the instant enters at that store's constructor. `close(_:)` flushes
the estate and drops the registry entry and the grant surface (and, in
Rust, the estate's audit registry entry); a refusing flush still drops the
entry so a dead handle never lingers.

**B-1a (open warms the FDC classifier, once per process):** the first estate
admission in a process runs LatticeLib's one-time FDC load through
`EideticLib.warm()` (Rust `eidetic_lib::warm`). A capture of unclassified content (anchor
`"000"`) classifies through FDC, and without the warm-up the first such
capture pays the load inside the request: about 2 s idle and 30 to 58 s under
heavy load.

- Swift: `open(storage:owner:identityKeyStore:federate:frozen:now:)` awaits the
  internal process-wide gate `GeniusLocusKit.fdcReadiness`
  (`OffPoolOnceLoader`, `Intake/FDCReadiness.swift`) before it opens the
  estate, so `provision` and the hydrate path, which admit through `open`,
  await it too. The gate runs `warm()` once, on a dedicated Dispatch queue
  outside the cooperative pool. Callers that arrive while it runs suspend
  and hold no cooperative-pool thread; calls after it finished return at
  once. The first open therefore returns only after the load, and the first
  capture after it does not pay it. Code that reaches FDC with no estate
  open (a direct EideticLib or LatticeLib call) still builds the bundle on
  its own thread.
- Rust: both registry admissions, the private `open_with_identity_posture`
  (reached by `open` and `open_with_federation` through public
  `open_with_policy`, and called directly by `provision`) and the
  crate-internal `register_estate` (the hydrate path), call
  `first_capture_warmup::start_once()`, which runs `warm()` once per process
  on a dedicated named `std::thread` and returns without waiting. The
  coordinator is synchronous, so an admission called from an async
  executor's worker (a tokio worker, for example) never blocks on the FDC
  `OnceLock` for the warm-up. A capture that arrives while the load still
  runs waits on LatticeLib's own one-time guard and does not load twice.
- Missing FDC artifacts fail loud at the first estate open, not at the first
  capture. There is no availability pre-check: `warm()` itself terminates
  the process (Swift `fatalError`; Rust panics, and the warm-up thread
  aborts the process, since a panic on a spawned thread would otherwise end
  only that thread).
- The warm-up reads no caller term, records no novel token and changes no
  estate data.

Gates: `FDCReadinessTests.swift` (awaiters leave the pool free; the load runs
once; provision awaits the gate), `FirstCaptureWarmupTests.swift` and
`rust/tests/first_capture_warmup.rs` (open starts the warm-up; after it, the
first unclassified capture costs at most 5x the median of five later
captures plus 1 s). The timing bound discriminates only when the suite runs
alone in its process, since the bundle is process-wide.

**B-2 (verb dispatch and error normalisation):** each verb resolves the
handle through GLK's internal registry first (so a stale handle raises
`estateNotOpen` regardless of substrate state), then dispatches to the
estate body. The two owed reads are the exception. For a handle not in the
registry (closed, never opened on this kit, or mid-close), `basisRetrainOwed`
answers `false` and `encodeUnqueuedOwed` answers `0`, without throwing and
without mounting a queue. `setServeTransport` stores nothing and
`mountDreamingQueue` mounts nothing. `encodeOwedFactVectors`,
`rebuildScopedWingLexicons`, `beginDeferredFactVectors` and
`endDeferredFactVectors` (and the Rust-only paged steps
`prepare_fact_vector_pass`, `sweep_retired_fact_vector_page` and
`encode_owed_fact_vector_page`) throw `estateNotOpen` before any deferral
depth or page is read or written. An outermost `endDeferredFactVectors` /
`end_deferred_fact_vectors` on a quiesced or draining estate closes the
deferral and returns 0 with no page read and no encode, and the facts stay
owed. It does not throw, so an import that met `estateQuiesced` keeps that
error. The pass checks the mount state again at each page, so a quiesce that
lands during the pass stops it before the next page is read. A page already being read when the quiesce lands
finishes its encode and write, and no later page starts. Status: the quiesced
close and the Swift per-page check are in GeniusLocusKit's change, not yet on
develop (Rust cannot interleave a quiesce with the pass). `capture`, `recall`, `withdraw`, `mutate`, `expunge`,
`reanchor`, and `learn` dispatch to their `LocusKit.Estate` bodies.
`propose` and `associate` dispatch through the `Proposal` and
`Association` noun stores. `expunge` with `confirmation == false` and
`reanchor` with neither target raise `VerbError.expungeNotConfirmed` /
`.emptyReanchor` at the boundary before dispatch. A `(verb, noun)` pair
the § 7.2 acceptance matrix rejects raises `VerbError.rejectedByLexicon`.
An estate refusal of a drawer that was ever accepted (LocusKit's S-3
`disciplineViolation` whose reason is exactly
`DrawerStore.everAcceptedExpungeRefusal`, compared whole) becomes the typed
`VerbError.everAcceptedRefused(verb:)` / `EverAcceptedRefused { verb }`, so no
caller reads the refusal's text (4.99.0). The S-3 check runs first. Every other
LocusKit `disciplineViolation(from:to:reason:)` becomes the typed
`VerbError.disciplineViolation(verb:from:to:reason:)` /
`DisciplineViolation { verb, from, to, reason }` (R-205): `verb` is the
dispatching verb, and `from` and `to` carry LocusKit's raw belief states
unchanged. `reason` is for display only; no caller classifies on it. A
PersistenceKit storage failure that reaches the remap becomes
`VerbError.underlyingStorageFailure(verb:class:reason:)` /
`UnderlyingStorageFailure { verb, class, reason }`, carrying PersistenceKit's
`StorageErrorClass`; its `reason` is PersistenceKit's `StorageError` text, the
same bytes in both ports, and no caller classifies on it. A read a verb
reports as text (the tombstone and BM25 reads) stays
`underlyingEstateFailure`. Any other estate error becomes
`VerbError.underlyingEstateFailure`; a `GeniusLocusKitError` passes through
unchanged. `captureBatch` / `capture_batch` takes the same remap with verb
`captureBatch`, in both ports. Status: `underlyingStorageFailure` is in
GeniusLocusKit's zone, not yet on develop; until it lands a storage failure
becomes `underlyingEstateFailure`, and Swift's `captureBatch` passes a
`StorageError` through unchanged.

Verb strings: the `verb` every `VerbError` case carries is one string per verb,
the same in both ports. It is the base name of the Swift GeniusLocusKit method
that dispatched the call, with no argument labels and Swift's casing
(`captureTunnel`, `acceptKGFact`, `occupiedLineageIDs`, `captureBatch`); the
lexicon verbs keep their own names (`capture`, `recall`, `withdraw`, `mutate`,
`expunge`, `reanchor`, `learn`, `propose`, `associate`). A Rust function with no
Swift twin uses its own name in lowerCamelCase with Swift's acronym casing
(`insert_recall_traces` is `insertRecallTraces`). Rust functions that serve one
Swift method carry that method's name (`add_diary_entry` and
`add_whole_diary_entry` are both `addDiaryEntry`; the consolidation-sweep entries
are all `consolidationSweepReport`; `withdraw_kg_fact` is `retireKGFact`). The
verb is part of the error's display text, so the two ports give the same text for
the same failure. Status: the Rust verb strings move to these names in
GeniusLocusKit's change, which is not yet on develop; until it lands, several
Rust verbs are snake_case.

**B-2a (expunge cross-kit vector delete: fail-closed privacy contract with
deferred audit seal):**
`expunge` is a three-step operation at the GLK boundary, with the success
audit sealed only after ALL steps complete (§B-2a audit-seal ordering
invariant):

Step 1 (LocusKit storage; Swift `estate.expungeReturningUnsealedEvent(...)`,
Rust `estate.expunge(..., seal_audit: false)`): validates the confirmation
flag and S-3 state gate, tombstones the gate-admitted lineage members, and
zeroes their content blobs, atomically. The gate produces an `AuditEvent`
(the substrate record) but does NOT append it to the audit log yet. The call
returns the full `ExpungeOutcome` (LOCUSKIT_SPEC B-8b): the unsealed event;
`skippedAboveUnlock`, the records whose tier, read up inside the storage
transaction, is above the caller's unlock (LOCUSKIT_SPEC B-8c), counted and
never named; `skippedNotExportable`, the records skipped as not public under
the caller's exportable-only posture, counted and never named;
`refusedSiblingIDs`, the lineage members within the unlock refused
and preserved byte-identical: ever accepted (LOCUSKIT_SPEC § S-3 protects the
row), with an id that is not a UUID, or refused by the gate (a corrupt row
only); and `scrubbedIDs`, the target and every member it
scrubbed, from the lineage its own transaction read (LOCUSKIT_SPEC 3.73.0). A target that was ever accepted is refused outright, before
any vector is touched. Every derived-state delete below (the fact-extraction
checkpoints, the container centroids, the wing lexicon, the corpus and vector
lanes) runs over `scrubbedIDs` / `scrubbed_ids` and never over a second
lineage read, so a sibling filed after the expunge committed keeps its vectors
with its row. The wing-lexicon fold reads each member's content before step 1;
a member filed between that read and step 1's transaction is erased without a
snapshot, so its lexicon terms are not folded out (an open ruling).

Step 2 (GLK orchestration, derived-state delete): when a `Corpus` is registered
for the estate, call `Corpus.remove(sourceID: rowID)` to purge Drawer-keyed BM25,
Corpus vector, provider, and checkpoint state. When an independent GLK
`VectorStore` lane is registered, delete only rows for the exact Drawer id and
lane/model ownership, in this order: the distillation fingerprint lane
(`deleteAllVectors` / `delete_all_vectors` under `distillation-features-v1`),
the encoder span lanes (`deleteSpanVectors` / `delete_span_vectors` under
every `encoder_models` registry row's model id plus the encoder registered
for the session: the `spanEncode` duty writes its int8 span rows under the
encoder's own `<model>-w<window>` id, which is neither of the other two
lanes), then the corpus model lane (`deleteAllVectors` under the corpus
model id). The first two lanes are unconditional on the corpus handle. A
broad `destroyAllVectors` call is forbidden here. Canonical content was
already zeroed by LocusKit in step 1; CorpusKit has no verbatim copy to
scrub. With no Corpus or vector lane (`.locusOnly`), step 2 is a no-op.

The `spanEncode` duty re-reads the drawer immediately before each span
write and skips the write (bit 27 stays clear) when the drawer is missing or
tombstoned, or when its current content no longer hashes to the content
version stamped on the spans, so an encode that was in flight when the erase
landed cannot recreate span rows for the erased drawer.

**Scrub scope:** the step-2 fan-out covers the storage outcome's
`scrubbedIDs` / `scrubbed_ids` (the target and every member the expunge
scrubbed, read in its own transaction), so vectors are deleted only for
members the storage expunge actually scrubbed. A refused sibling's content survives, so its
vector must survive with it; deleting it would produce a third inconsistent
state (a row readable by id but invisible to search).

Step 3 (audit seal):
- **On success (steps 1+2 both complete):** GLK calls
  `estate.sealExpungeAudit(event)`, which appends the gate-produced event
  to the substrate audit log as `verb = "tombstone"`. The audit record states the
  actual outcome: the full expunge (storage + cross-kit delete) succeeded.
- **On step-2 failure:** GLK calls `estate.sealExpungeOrphanAudit(...)`,
  which appends an `"expungeOrphan"` event to the substrate audit log, then
  throws `VerbError.crossKitVectorDeleteFailed`. The audit record states the
  actual outcome: the storage half succeeded but the cross-kit vector delete did not. The
  caller must NOT report the row as fully deleted.

The `"tombstone"` and `"expungeOrphan"` substrate verb strings both map to
`UnifiedAuditVerb.expunge` in the unified log (via `AuditBridge`/`verb_from_str`).
Consumers needing to distinguish a clean expunge from a partial one must read
the substrate audit trail directly (the verb string is preserved there as-is).

**The caller's unlock (4.106.0; LOCUSKIT_SPEC B-8c):** the verb takes the caller's unlock, Swift
`ExpungeFrame.sensitivityCeiling` (default `.elevated`, the posture of a caller
with no explicit unlock: the consolidation defrag; the community review passes
the caller's real unlock, 4.107.1) and Rust
`EstateCoordinator::expunge(..., sensitivity_ceiling, exportable_only)`, and
passes it to the storage tombstone. The other half of the unlock is the
caller's exportable-only posture (4.107.0), Swift `ExpungeFrame.exportableOnly`
(default `false`; the ARIA door passes its context's) and Rust `exportable_only`
(the Rust ARIA door has no exportable-only setting and passes `false`): under
it a record that is not public is skipped and counted in
`skippedNotExportable` / `skipped_not_exportable`, never named. GLK does not check the target's level itself: the step 0.5
pre-read decodes the dataset handle and decides nothing about access. The
storage tombstone reads each record's tier, read up, inside its transaction. A
target above the unlock is skipped: the verb returns zero tombstoned and one
skipped, with no error, and touches no vector, checkpoint, centroid, lexicon or
dataset table and seals no audit. A sibling above the unlock is skipped and
counted while the target is tombstoned.

**Partial outcome:** the verb returns `ExpungeVerbOutcome`
(`refusedSiblingIDs` / `refused_sibling_ids`, `skippedAboveUnlock` /
`skipped_above_unlock`, `skippedNotExportable` / `skipped_not_exportable`,
`tombstonedCount` / `tombstoned_count`; Swift not
`@discardableResult`, Rust `Result<ExpungeVerbOutcome, VerbDispatchError>`).
Binding invariant: **no layer reports success for an expunge that refused or
skipped a record.** ARIA's `moot_erase_memory` reports a partial expunge as
partial, naming the refused count and ids and reporting the counts in its
envelope meta (ARIA_MCP_SPEC). GLK-internal consumers that cannot represent
partiality in their return shape (`defragVagueItem` / `defrag_vague_item`, under
the `.elevated` unlock) raise `VerbError.underlyingEstateFailure` on any refusal
or skip instead of summarising the partial cascade as success.

**Consolidation levels (4.106.0; LOCUSKIT_SPEC B-8c):** consolidation reads every
adjective level up, through `Drawer.adjectiveSensitivityReadUp` /
`adjective_sensitivity_read_up`, wherever the level decides who may read a
derived drawer: the maximum tier a new vague drawer inherits from its
constituents, the fold-in's maximum over the enlarged set and the prior vague
item, and the repair prologue's maximum. An off-tier constituent (raw 40) counts
as secret, never as normal. The repair prologue compares that maximum with the
vague item's stored raw, so an off-tier vague item is restamped at its read-up
tier. The vague recall hop-1 gate (`.elevated` and below) reads the vague item's
tier up too. Provenance sensitivity is read through LocusKit's fail-closed
decode (`Sensitivity.failClosed(provenance:)` /
`Sensitivity::from_provenance_fail_closed`): an undeclared raw reads as
`.secret`, never as `.normal`. The decoded tier decides admission to the strict
transcript pool (`.normal` and `.elevated` only), and it is the tier that
consolidation maxima and the branch and merge copies persist, so an undeclared
stored raw is kept as secret (48); stored raws are not restamped. Elsewhere in
GLK provenance decides no access: the judge's source access passes the raw
capture provenance to FactExtractionKit's `permits_leaving_device`, which admits
a provenance raw of 0 or 16 only, and only for a source that is also exportable
(32), has an adjective sensitivity of 0 or 16, and is not vault-class.

The state axis is independent of sensitivity. Hop 1 (including its withheld
candidate count) admits only currently believed drawers through LocusKit's
public typed state decode: declared Cluster A, active (0), pending (1),
contested (2), accepted (3). Superseded (16), decayed (17), withdrawn (18),
expired (19), rejected (32), tombstoned (33) and every undeclared raw do not
surface as hop-1 hits. Undeclared state raws decode to rejected, never to live.

Both consolidation target-selection paths (a vague item in the sweep's pool and
a vague item resolved off the pool) admit only the fold-in targets R-150
permits as a supersede source: active (0), accepted (3) and contested (2).
Pending (1) is excluded, because R-150 refuses pending to superseded: a pending
vague item is never a fold-in target, and a sweep over an estate holding one
completes without an illegal-transition error and leaves the item unchanged.
Superseded (16), decayed (17), withdrawn (18), expired (19), rejected (32),
tombstoned (33) and every undeclared raw are not fold-in targets either. A
contested target is still attempted, and LocusKit's supersede validation
decides the write. The nearest vague item for a fold-in is chosen among fold
targets only, so a nearer vague item that is not a fold target (for example
pending) never shadows a farther fold target; a farther target beyond the
ceiling counts as a fold-in rejection.

The other state readers use the same typed boundary in both ports. Composed
revisions, template-fact reprojection and fact-vector retention treat only
Cluster A as live. Fact-extraction source snapshots, adapter guards and
qualification receipts admit Cluster A plus superseded (16), subject to their
tombstone and access rules; qualification commits pin adjectiveBitmap and
provenance equality in both ports, so a changed adjective or a changed
provenance after inference refuses the receipt. A lattice source snapshot's
`authorized` is `true` (lattice scoring has no authorization step; sensitivity
and state are enforced by `eligible`), while a fact-extraction snapshot's
`authorized` equals its `eligible`. Fact-query coverage counts Cluster A as
current and 16 as superseded, skipping all other
raws. Derivation outbound authorization permits only declared nonterminal
states (0, 1, 2, 3, 16, 17, 18, 19); tier, ceiling and tombstone rules still
apply. Receiver identity refresh requires Cluster A, with the unchanged
withdrawn-machine-row exception; same-result artifact agreement is not a
liveness filter. Similar recall excludes superseded (16), tombstoned (33) and
every undeclared state raw; it returns declared rejected (32) rows, and the
historical states 17-19, whenever the caller's frame admits them, as recall does.
A frame that names state suppresses the default CurrentlyBelieve filter, so such
a frame is what admits 17-19 and 32; with no state-naming filter the default
frame stays Cluster A (0-3). An undeclared raw is never confused with the
rejected sentinel that the typed decode maps it to.

Direct LocusKit callers (bypassing GLK) use Swift `estate.expunge(...)` /
Rust `estate.expunge(..., seal_audit: true)` and retain the historical
single-call atomic contract (the audit is sealed inside the call, as before)
receiving the same `ExpungeOutcome`.

Both Swift and Rust ports implement this contract. Orphan-seal failures are
propagated: in Swift, a `sealExpungeOrphanAudit` failure is logged at `.fault`
level (OSLog) before rethrowing the step-2 error; in Rust, the seal-failure
string is folded into the `CrossKitVectorDeleteFailed.reason` field so callers
receive both failure descriptions from a single typed error.

**B-2b (expunge integrity sweep: crash-window remediation):**
`runExpungeIntegritySweep(_:now:)` is a maintenance function (not a verb) that
closes the crash-window audit gap for a single estate. The crash-window arises
when step 1 (LocusKit storage expunge) ran but the process crashed before step
3 (audit seal) and the orphan-seal recovery path also did not complete: leaving
the row tombstoned and content-zeroed but with no "tombstone" or "expungeOrphan"
audit event.

The sweep must be called AFTER all per-estate Corpus and VectorStore instances
have been registered (they are registered after `open`, not during it). Calling
it at application startup or on a periodic maintenance timer is sufficient.

Algorithm:
1. Query for tombstoned rows with no "tombstone" or "expungeOrphan" audit event
   (`tombstonedRowsWithoutExpungeAudit` on the underlying estate). A query
   failure is fatal (the orphan set is unknown; returns `GeniusLocusKitError`
   / `GeniusLocusKitError::UnderlyingEstateFailure` in Rust).
2. If the set is empty, return immediately (no-op; the common case on a healthy
   estate).
3. For each orphaned row:
   a. Re-attempt the cross-kit vector+corpus delete (same logic and lane
      order as §B-2a step 2: corpus removal, the distillation fingerprint
      lane, the encoder span lanes, the corpus model lane).
   b. Seal a synthetic "expungeOrphan" audit via `sealExpungeOrphanAuditSynthetic`
      / `seal_expunge_orphan_audit_synthetic`. Both the re-delete success and
      failure paths seal this event: the original gate event was lost in the
      crash window and cannot be reconstructed.
   c. On re-delete success + audit seal success: increment `remediatedCount`.
   d. On re-delete failure + audit seal success: increment `orphanedCount`.
   e. On audit seal failure: append a per-row error string (do NOT abort the
      sweep: continue to the next row).
4. Return `ExpungeIntegritySweepResult` (Swift) /
   `ExpungeIntegritySweepResult` (Rust) with the aggregate counts and any
   per-row error strings.

The "expungeOrphan" verb on a sweep-sealed event is indistinguishable from a
live-expunge orphan by verb string alone. Sweep events carry `beforeBitmaps:
nil` / `before_bitmaps: None` (the pre-tombstone snapshot was lost in the crash
window), while live-expunge orphan events carry the gate-computed before-bitmaps.
Consumers that need to distinguish sweep-sealed from live-sealed events can check
for the nil/None before-bitmaps field.

**B-3 (recall drains to an array):** the GLK `recall` verb drains
LocusKit's `RecallStream` fully and returns a materialized `[Drawer]`,
matching the shape of `fanOutRecall` and `federatedRecall` so the three
recall surfaces compose predictably. Callers needing a narrower materialized
read use the available bounded handle-scoped reads; GLK exposes no public
page-stream surface.

**B-4 (fan-out routes by zoom-window overlap):** `fanOutRecall(_:region:)`
consults exactly the open estates whose closed zoom-window interval
intersects `region` (`low <= h.zoomWindowHigh && high >= h.zoomWindowLow`),
runs the same frame against each, and returns one
`EstateRecallContribution` per contributing estate tagged with its
handle. An inverted region raises `invalidLatticeRegion`. An estate
closed mid-fan-out is skipped, not faulted. This is a local read router;
it performs no grant check (contrast B-7).

**B-5 (scheduler tick is deterministic, serial, FIFO):** `tick(now:)`
evaluates due signals in `SignalID.rawValue` order, invokes each due
signal's `emit(context)`, enqueues every returned emission on the estate's
single QueueKit lane with a monotonic HLC stamp, then drains the lane to
empty, one job at a time, FIFO, at `.serializable` isolation (I-5).
Interval triggers fire from `tick`; event and condition triggers fire
through `requestFire`. Same inputs in, same emission ordering out (I-8).

**B-6 (emission routing):** the drainer routes each emission by class
(architecture § 11.1): `propose` and `associate` dispatch through GLK's
verb surface, `mutateCandidate` is rewritten to a `propose` of kind
`mutateCandidate`, and `diagnostic` is recorded on the signal's report
without a verb call. A routed emission records `routed` in
`signalStatus` once its verb dispatch returns.

**Lane minting and the signals sweep (K-327, R-271):** GLK mints each
estate's standing-signal lane. In the Rust port, `SerialLaneScheduler::for_estate`
gives a non-frozen SQLite estate a durable queue beside its database (`queue.sqlite`), with
the `signals` drain lease held and a private garbage-collection probe lease. Any
other backend or frozen handle gets a transient in-memory queue whose store id is the estate id,
with no lease. The constructor returns `Result<Self, SchedulerError>`. On a
SQLite estate, a failure in `queue_sibling`, `SqliteStorage::new` or
`open_schema`, or a queue sibling whose backend is not SQLite, returns
`SchedulerError::QueueOpenFailed { step, detail }`: `step` is a `QueueOpenStep`
(`QueueSibling`, `SqliteStorageNew` or `OpenSchema`) naming the failed step, and
`detail` is the source error as text. Nothing is minted in place of the SQLite
lane; the transient lane is not substituted on a failure (R-271).
`SerialLaneScheduler::new` remains public for injecting an explicit queue. In
the Swift port, the lane is minted internally by `ensureScheduler`, which throws
the underlying PersistenceKit or QueueKit error to its caller, the public
`registerStandingSignal`. No step is named in Swift, and no scheduler is cached
on failure. NeuronKit's autonomic governor is the production caller of
`for_estate` and owns the lane it mints. When the mint throws, the governor logs
the error and holds no lane (nothing transient is substituted); registrations
made while it has no lane are held pending and replayed in registration order on
a later mint, and a governor tick retries the mint only while registrations are
pending. `sweep_stale_in_flight(now_epoch_secs)` returns
stale in-flight `signals` rows to new when no live holder owns the signals
lease, and returns the count; it returns 0 for a lane built with `new` or on
an in-memory backend. The coordinator's `sweep_stale_in_flight_jobs` reclaims
only `dreaming` rows. NeuronKit's governor calls the sweep from its gc sweep, on
its `for_estate` lane when one exists, beside the coordinator's
`sweep_stale_in_flight_jobs`. The Swift port mints its lane internally and exposes no
public constructor for it.

**B-7 (federated read is fail-closed, grantee-scoped, content-level-gated):**
`federatedRecall` resolves both handles (stale either side →
`estateNotOpen`), consults the **source** estate's grant store, keeps
active grants naming the requester as grantee (none →
`crossEstateReadRefused(.noActiveGrant)`), requires at least one
unexpired at `now` (all expired → `.grantExpired`), and only then reads
the source estate. Before returning, drawers whose `adjectiveSensitivity`
(bits 6–11 of `adjectiveBitmap`, scale-gapped raw values 0/16/32/48 for
normal/elevated/restricted/secret) exceeds `grant.contentLevel` are
excluded: this is the GLK-layer primary content-level enforcement. A
default grant (`contentLevel: 0`) exposes only normal-sensitivity rows.
A revoked grant is already dropped from `active()`, so a read after
revocation lands on `.noActiveGrant`.

GLK is the primary enforcer of the content-level gate regardless of
which caller invokes `federatedRecall`: callers that bypass the ARIA
access surface still receive sensitivity-narrowed results. Scope-subtree
narrowing (wing/room/lattice/singleRow) is NOT applied here; `grant.scope`
rides back as advisory metadata for the ARIA surface to apply as
defense-in-depth secondary per DECISION §10.

**CustodyMode recall-path enforcement:**
Each federated read enforces custody semantics BEFORE estate access:

| Mode | Recall-path rule |
|------|-----------------|
| `.mediated` (mode 1) | Vault must hold the scope key (`ScopeKeyVault.holdsScopeKey`). If no key is present (estate restarted, key revoked) → `.custodyRefused`. Spec B.1: "every read is a live request to the substrate." |
| `.handedOver` (mode 2) | No vault check. Expiry gate (step 4) covers the offline window. |
| `.decayDerived` (mode 3) | Grant lifetime field is the proxy for decay viability (known limitation: threshold/totalShares/driftRate are NOT persisted in the grants schema, so source-side share reconstruction is not possible). Lifetime expiry gate (step 4) covers the decay window. |
| `.timeAging` (mode 4) | The grant's **effective content level** attenuates over time per its `DecayPolicy`. The recall path computes `effective = max(floor, round(contentLevel · 0.5^(elapsed / halfLifeSeconds)))` where `elapsed = max(0, now − startedAt)`, using the injected `now` (deterministic, no wall clock). A grant whose effective level reaches `0` (only when `floor == 0`) has aged out of all access and is refused with `.custodyRefused`; otherwise the read proceeds and the **attenuated** level (not the grant's raw `contentLevel`) gates the content-level sensitivity filter (step 8). The decay policy persists in the dedicated `decay_half_life`, `decay_started_at`, and `decay_floor` columns. |

**Mode 4: time-aging decay.**
The original Appendix B mode 4 modelled physical SRAM decay (a
hardware-retention decay technique): a grant whose capability attenuates over
time the way data retention in an unpowered SRAM cell decays. SRAM hardware is
not available as a substrate surface, so the shipped policy is a deterministic
**software** time-aging model with the same semantics: capability attenuates
over time. The
mode is named `timeAging` for that semantics, but the mode-4 discriminant slot
and the legacy `"physicalDecay"` token both decode into it: the slot was never
retired. `DecayPolicy` carries `halfLifeSeconds` (every half-life of elapsed
time halves the surviving above-floor level), `startedAt` (the decay-clock
origin, persisted separately from `issuedAt`), and `floor` (the residual
capability that never ages away). The half-life form reuses the
matrix-calibration decay constant family (math treatise §8). A legacy mode-4 row
with no decay columns receives documented defaults: a 30-day half-life
(`DecayPolicy.defaultHalfLifeSeconds`), `startedAt = issuedAt`, and `floor = 0`:
it migrates cleanly, never faulting as a corrupt row. Mode 4 requires no IP
clearance (it is a shippable software policy) and derives a handed-over scope
key like mode 2; the decay is a content-level attenuation, not a key mechanic.

If a mode is not handled above, fail-closed wins: refuse with `.custodyRefused`.

**InferenceRemainingBudget debit:**
Each federated read that succeeds the custody gate DEBITS the grant's
`inferenceRemainingBudget` by a fixed quantum (0.01 per read, yielding
~100 reads on a fresh 1.0 budget). The debit is:

- **Re-read before check**: the current stored budget is fetched from
  the grant store immediately before the guard, capturing any prior
  debits from the same session.
- **Atomic with the read**: the debit is written to the store BEFORE
  estate content is returned. No read succeeds without consuming budget.
- **Persisted**: Swift debits via SQLite UPDATE on the `grants` table.
  Rust debits via `Storage::transaction(Serializable)` → `RowStore::update`
  on the grants table; durable when the `SqliteStorage` backend is used,
  in-process when `InMemoryStorage` is used. Both verticals persist the
  debit before returning content. The Rust `GrantStore` is backed by
  `Arc<dyn Storage>` so the backend is injected at construction time:
  production code passes `SqliteStorage`; tests pass `InMemoryStorage`.
- **Fail-closed on zero**: `inferenceRemainingBudget <= 0.0` → refuse
  with `.budgetExhausted`. The refusal carries no content.
- **Clamp at zero**: debit amount is clamped so budget cannot go negative
  (`max(0.0, current - quantum)`).

Spec §6 is silent on the debit quantum. Chosen rule (fail-closed wins):
**0.01 per read** (~100 reads on a full 1.0 budget). This rule is
documented here as the enforced canonical value; future spec revisions
that change it must also update `GeniusLocusKit.budgetDebitPerRead`
(Swift) and `EstateCoordinator::BUDGET_DEBIT_PER_READ` (Rust).

**Rust concurrency model: double-spend prevention:**
Swift serialises all grant mutations through the actor's isolated
executor. Rust achieves the equivalent guarantee via `Mutex<EstateCoordinator>`:
`EstateCoordinator` is `!Sync`, so all concurrent callers contend on the
`Mutex` before reaching `federatedRecall`. The `debit_budget` call inside
the coordinator therefore never executes concurrently for the same estate:
the per-call `Storage::transaction(Serializable)` is a second defence
layer for the `SqliteStorage` backend. Together these two layers guarantee
that concurrent federated reads cannot drive budget below zero or
double-grant the last quantum in either vertical.

**Rust decode fail-closed contract:**
Grant rows read back from storage via `decode_storage_row` must fully
decode every field or return an error, permissive defaults (e.g.
`WholeEstate`, `Permanent`) are prohibited on real read-back. Any
corrupt or missing required field (`id`, `grantee_id`, `issued_at`,
`scope_json`, `lifetime_json`) produces `GrantStoreError::CorruptRow` or
`GrantStoreError::CorruptIssuedAt` rather than a silently degraded grant; a
pre-1.17 `scope_json` or `lifetime_json` produces
`GrantStoreError::LegacyWireForm`, or `GrantStoreError::UnconvertedWireForm`
on an estate already stamped 1.17 (I-9d).
The epoch-0 substitution pattern is explicitly prohibited.

**§B-7 budget issuance rule:**
`issue_grant` (both Swift and Rust) defaults `inference_remaining_budget`
to `0.0` (fail-closed production default). This is correct for the storage
read-back decode path, but means a freshly issued grant has zero budget and
will be refused immediately at the `federatedRecall` budget gate.

**Callers that issue grants for federated access MUST call
`grantStore.setInferenceBudget(id:value:)` (Swift) /
`grant_store_mut().set_budget(id, value)` (Rust) immediately after
`issue_grant` to assign an explicit budget.** The canonical full budget is
`1.0` (~100 reads at the 0.01 quantum). Callers that need a narrower
budget set a smaller value. The 0.0 production default is intentional and
must never be changed to a permissive default in `issue_grant` itself: the
fail-closed contract applies at the issuance call site, not the
`issue_grant` implementation.

Test fixtures must follow the same rule: issue the grant, then set budget
explicitly. A test that calls `issue_grant` without a subsequent
`set_budget` will fail with `BudgetExhausted` on the first federated read:
this is the correct behavior exposing that the fixture is incomplete.

**B-8 (grant issue/revoke is signed, persisted, audited, custody-gated):**
`issueGrant` gates the custody mode first (mode 3 requires confirmed IP
clearance via `experimentalIPClearanceConfirmed: true`, else raises
`experimentalModeNotActivated`), loads the estate's Ed25519 identity,
builds and signs the grant over a canonical pipe-delimited payload,
persists it to the estate's `grants` table, derives the scope key per
custody mode (mode 1 retains in the vault and returns nil; modes 2 and 3
return the key and retain nothing), and appends a `grantIssued` audit
entry. `revokeGrant` writes the revocation
record, drops any mode-1 vault key (cryptographic clawback), and appends
a `grantRevoked` entry. Both append HLC-stamped entries that sort cleanly
and cannot break the chain.

**Grant revocation order (B-8):** a revoke writes its effect before it reads
the grant, in both ports (`revokeGrant` / `revoke_grant`), so a grant with a
stored value that does not decode is still revoked and cannot come back live
when that value is repaired.
1. `GrantStore.exists(id:)` / `exists(id)` counts rows keyed on the id with a
   SQL count, decoding no column. An absent id is `GrantError.grantNotFound` /
   `GrantNotFound`, and nothing is written or audited.
2. The scope key leaves the vault, before and independent of the storage
   write.
3. `GrantStore.revoke` writes `revoked_at` where it is NULL, so revoking twice
   keeps the first revocation instant, and returns whether it wrote. The
   conditional update's own affected-row count decides it, in both ports and
   on every backend (PERSISTENCEKIT_SPEC B-5), so of two revokes of one grant
   in flight together only the one whose update matched the pending row
   reports a write. A non-NULL value that does not read already reads as
   revoked (I-9a) and is left in place. When nothing was written (already
   revoked, or another revoke won) the revoke ends there and writes no second
   audit entry: two revokes of one grant write one audit entry.
4. The grant is read for the audit entry's custody token on a best-effort
   basis. If the read fails for any reason, the `grantRevoked` entry is still
   written, with the grant id in `rowID` and the custody token `unreadable`
   (`GeniusLocusKit.unreadableGrantCustodyToken` /
   `EstateCoordinator::UNREADABLE_GRANT_CUSTODY_TOKEN`), which is not a
   custody-mode column token.

A failure of the existence count, the revocation write or the audit append
surfaces to the caller (Swift rethrows; Rust `StorageFailure`).

**B-8a (sensitivity-unlock audit seam):** Five public methods on
`GeniusLocusKit` (`Verbs/GeniusLocusKit+recordSensitivity*.swift`) provide the audit write
surface for AriaMcpKit's read-path callers and its future `EstateUnlockAuditSink`.
The sink's lifecycle and suppressed-denial calls follow in a later
AriaMcpKit change; they are not wired by this kit change. The seam
records grants, denials, manual revocations, and reads served under an active
grant in the UnifiedAuditLog with tier, grant id, and timestamps:
- `recordSensitivityGrantIssued(_:tier:grantID:expiresAt:now:)`: a
  `sensitivityGrantIssued` audit entry with `afterValue = .integer(expiresAt_epochMs)`.
  `grantID` (a fresh caller-minted UUID) occupies `rowID` as the grant's
  synthetic identity; correlates with the matching revocation entry.
- `recordSensitivityGrantDenied(_:tier:now:)`: a `sensitivityGrantDenied`
  entry; a fresh UUID is minted for the denial event (no grant to correlate),
  and `beforeValue` / `afterValue` are both `.null`.
- `recordSensitivityGrantDenialsSuppressed(_:tier:windowEndsAt:now:)`: the
  suppressed-denials report row of ARIA_MCP_SPEC § 12.4, using the existing
  `sensitivityGrantDenied` verb with a fresh row UUID, `beforeValue = .null`
  and `afterValue = .integer(windowEndsAt_epochMs)`. The tier token names the
  tier of the refusal that starts the window; no new verb is introduced.
- `recordSensitivityGrantRevoked(_:tier:grantID:now:)`: a
  `sensitivityGrantRevoked` entry; `grantID` is the SAME id used in
  `recordSensitivityGrantIssued`, allowing the two entries to correlate by
  `rowID`. `beforeValue = .integer(1)`, `afterValue = .null`.
- `recordSensitivityReadUnderGrant(_:tier:drawerID:now:)`: a
  `sensitivityReadUnderGrant` entry; `rowID` here is the DRAWER's own UUID
  (not a grant id), because this event is about a specific row. On an open
  handle, a `drawerID` that is not a UUID in the hyphenated 8-4-4-4-12 form
  (either letter case) is refused with
  `GeniusLocusKitError.malformedDrawerID(drawerID:)` in Swift or
  `GeniusLocusKitError::MalformedDrawerId { drawer_id }` in Rust, and nothing
  is appended; braced, URN and unhyphenated spellings are refused too, so both
  ports accept one spelling. A valid UUID follows the same fail-closed policy
  as the other writers.

All five use the four sensitivity-unlock verbs (not the federation-reserved
`grantIssued` / `grantRevoked`), appended via `storage.auditLog.append(event)`
(awaited, `async throws`: a failed durable append surfaces to the caller).
Every writer first validates the open handle against the registry, in both
ports: a stale or mid-close handle throws `estateNotOpen` before any storage
check. In Swift, a close, or a close and reopen, during the stamp draw also
throws `estateNotOpen` and appends nothing. An open handle with no retained durable storage fails
with `GeniusLocusKitError.underlyingEstateFailure(reason:)` in Swift or
`GeniusLocusKitError::UnderlyingEstateFailure` in Rust, with the exact reason
"no durable storage for the sensitivity audit row". No durable row or in-memory
entry is appended on that failure. An exhausted audit-stamp generator fails
with `GeniusLocusKitError.counterExhausted` in Swift or
`GeniusLocusKitError::CounterExhausted` in Rust; the stamp is drawn before the
durable append, so nothing is appended then either. Rust adds the in-memory
entry only after a successful durable write. The read writer has no
exception: every failure, the malformed-id refusal included, reaches the
caller, and AriaMcpKit then does not serve the drawer (ARIA_MCP_SPEC § 12.4).
The `fieldPath` slot carries the `AdjectiveSensitivity` tier token
(`"restricted"` or `"secret"`), making entries self-describing. Entries are
readable through `auditLog(for:)` via `AuditBridge`'s synthetic-verb decode
path (no new storage schema needed). Rust parity: `EstateCoordinator` exposes
the five methods under snake_case names with `now_ms: i64` (epoch-ms) in place
of `now: Date`; the suppression writer takes `window_ends_at_ms: i64` in place
of `windowEndsAt: Date`. Swift converts dates with guarded `EpochMillis.from`.

**Status.** In progress (ADR 0007): until GeniusLocusKit's change lands, the
read writer skips a malformed `drawerID` without an error or an append.

**B-9 (audit feed, projection, recovery):** `auditLog(for:)` (exposed to
NeuronKit as `currentAuditLog(in:)`) reads `_storagekit_audit` in
HLC-ascending pages of 10,000 rows (`AuditLog.iterate(after:rowID:limit:)`
with an HLC cursor advanced past each page's last row, until a short or
empty page), bridges the rows to `UnifiedAuditEntry` values through
`AuditBridge`, and folds them into a freshly-built `UnifiedAuditLog` via
`add(contentsOf:)` (idempotent by content hash, I-11): replacing the
former N+1-per-drawer `feedAuditLog(for:)` walk into a persistent
registry under the storage-residency rule; the returned
log is a value-type snapshot, not accumulated state. The Rust port builds
its log differently: `EstateCoordinator::current_audit_log`,
`verify_audit_chain` and `verify_audit_chain_with_rejections` build a
transient log on each call by walking every
drawer's audit trail (`all_drawers`, then `audit_trail` per drawer), and
`EstateCoordinator::audit_log` returns the coordinator's per-estate stored
log, which the hydrate-on-launch path fills from the durable trail (the
drawer walk plus the synthetic grant and sensitivity entries in
`_storagekit_audit`) and the grant and sensitivity append helpers extend.
`AuditProjectionFold.project`
folds the HLC-ordered log into per-row state; the asOf variant folds only
entries at or before a cutoff HLC. `AuditRecovery.rebuild` replays the
log into a `UnifiedProjection` and `verify` compares a rebuilt projection
against an expected one field-by-field. All are order-independent given
HLC (I-12).

**B-10 (chain verification):** `verifyAuditChain(_:)` reads the log (B-9), then
runs `AuditChainVerifier.verify`, returning an `AuditChainReport` per the
NeuronKit § 3.5 contract: `valid == true` and `firstBrokenAt == nil` on a
clean chain (including an empty one); on the first entry whose stored ID
does not match its recomputed content hash or whose HLC reverses,
`valid == false` with `firstBrokenAt` set to that entry's timestamp.
Because ingress (I-11) rejects a content-hash-mismatched entry before it
can ever reach this walk, `valid` alone cannot surface ingress-level
tampering: the snapshot's `rejectedEntryCount` (I-11) is the
complementary signal; NeuronKit's maintenance daemon reads both (SPEC §
9 C-4).

**B-11 (branch derive/promote/merge preserve the parent):** `glkDeriveBranch`
snapshots the parent's (or parent branch's) current rows into a fresh
in-memory branch estate at `lineageDepth` one greater than the parent's.
Both derive forms take the caller's required `now`; every snapshot copy is
filed at that instant and keeps its source `eventTime` (S-282). The snapshot
IDs are recorded. `glkPromoteBranch` re-captures the
branch's post-derivation rows into the parent and marks the branch
`.won`; `glkMergeDrawers` cherry-picks named rows and marks it `.merged`,
returning a `MergeReport`. Both take the caller's write instant (`now: Date` in Swift, `now: i64` epoch milliseconds in Rust) and forward it to every row they re-capture or merge, so those queue jobs are stamped with it (S-187). Both assert the destination is the branch's
parent estate (`invalidPromotionTarget` otherwise) and reject a branch not
tracked by this kit (`branchNotTracked`). The parent is never modified in
place (I-7). Every copy (derive, promote, merge) builds its frame from the
row's `captureFeatureFlags` / `capture_feature_flags()`, so a copied
vault-class drawer keeps LocusKit operational bit 30 (4.91.0).

`disqualify(reason:)` marks an active branch as disqualified. The
`BranchHandle` method stores the reason verbatim in `disqualificationReason`
and derives `isDisqualified` from it; the Rust coordinator verb
`glk_disqualify_branch` does the same through `EstateBranch`
(`disqualification_reason()`, `is_disqualified()`). The marker is orthogonal
to `BranchStatus`: there is no disqualified status case, the branch stays
`.active`, keeps its rows, and still counts toward the active-branch quota
(`activeBranchQuotaExceeded`). Disqualify refuses a non-active branch with
`branchNotActive`, an empty or whitespace-only reason with
`emptyDisqualificationReason` (the branch is left unchanged), and a second
call with `branchDisqualified` carrying the original reason, which is kept.
The Rust verb refuses an untracked branch with `NotTracked`; the Swift handle
method has no registry check. `glkPromoteBranch` and `glkMergeDrawers` refuse
a disqualified branch with `branchDisqualified` after the `branchNotActive`
guard and before the promotion-target check, so a terminal branch still
reports `branchNotActive`. `discard(now:)` accepts a disqualified branch: it
sets `.discarded`, releases the rows, stamps the sentinel estates with the
caller's instant, and clears the marker. The marker is kept in
the in-memory branch registry only; it is not persisted and needs no schema
change, so it survives a close and reopen of the parent only on the same kit or
coordinator instance (4.127.0).

**B-11a (consolidation inherits privacy marks, ruling V3 A, 4.91.0):** the
consolidation sweep's vague drawer, on the new-cluster and the fold-in path,
carries the highest adjective and capture-time sensitivity of its inputs (a
fold-in's prior vague item included), is born private (exportability raw 0),
and carries the vault-class bit 30 when any input is vault-sourced (bit 30 or
LocusKit's vault-import rule, `isVaultSourced` / `is_vault_sourced`, 4.93.0;
LOCUSKIT_SPEC § operationalBitmap bit 30, derived drawers). Vague drawers built earlier are
not re-marked; they are born private, so the Jev gate already refuses them.

**B-12 (training daemon is threshold-gated):** the daemon counts
state-changing transitions in the unified log (I-14) and, below the
manifest-set threshold (default 500), runs no enrichment and moves no
matrix cells: it surfaces a dormant diagnostic only, leaving its
watermark at `.zero` so the first open-gate tick folds the full backlog.
At or above threshold it runs the enrichment pipeline over entries past
its watermark, advances the watermark, and returns a `TrainingDaemonTick`.

**B-13 (matrix tier: incremental equals rebuild):** the F/C/O/T tier
accumulates counts incrementally on the capture path (`applyCapture`,
opposite sign on expunge) and can be fully rebuilt by replaying the
HLC-ordered unified log (`MatrixTier.rebuild`); the two paths produce a
cell-equal tier. C is derived as F / live-row-count. O and T decay lazily
by half-life; F and C do not decay (population statistics are stable).

**B-14 (migration orchestration; ingestion retired to VaultKit):** GLK
ships two migration verbs. `verifyMigration` issues one content-match
recall per corpus entry and returns `.identical` only when every entry
is recallable, else `.diverged` with the missing entries. Both ports skip
an entry whose content is empty or only whitespace and newlines (Swift
trims `.whitespacesAndNewlines`, Rust uses `str::trim`), issue no recall
for it and never list it as missing: a blank entry has nothing to recall.
`runParallel`
returns a `ParallelRunHandle` that routes captures per
`ParallelCaptureMode` until `stop()`. Each `ParallelRunHandle.capture(_:now:)` forwards one `now` to every destination it writes, so a mirrored capture stamps both estates' queue jobs with the same write instant. Mass data ingestion is NOT a GLK
verb: per the data-movement contract Decision 1 the flat import verb is
retired, superseded by VaultKit's adapter → bridge path
(`ExchangeAdapter` → `VaultBridge.importVault`), which provides
idempotent re-import, link reconstruction, and per-entry provenance
(`.importedFile` channel, `imported` source type). The reference corpus
`verifyMigration` consumes is fed by VaultKit's `CorpusProjection` from
the same adapter pipeline. The zero-loss invariant (C-13) is enforced on
the VaultKit path: skipped notes and dropped fields are recorded in
`ImportReport`, never silent.

**B-15 (Rust write-path surface):** the Rust
`EstateCoordinator` exposes five methods (four writes and the `diary_entries`
read) that mirror the Swift
`captureKGFact` / `retireKGFact` (`Verbs/`) and `addDiaryEntry`
(`Brain/GeniusLocusKit+addDiaryEntry.swift`) / `readDiaryEntries`
(`Brain/GeniusLocusKit+readDiaryEntries.swift`) surfaces. These methods are required because
`locus_kit::Estate::store` is `pub(crate)`, so GeniusLocusKit must reach the
store through `estate_verbs` pass-throughs (B-1/I-3). Contracts:

- `add_kg_fact` allocates a UUID v4 `id`, writes the fact with
  `adjective_bitmap = 0` (State::Active), and returns the stored struct. The
  returned fact appears in `recall_kg_facts` (`g_state_cluster 0 < 7`).
- `withdraw_kg_fact(handle, id, changed_by, reason, now)` routes through
  `audit_gate::admit` with verb `Retract`, sets bits 0-5 of the fact's
  `adjective_bitmap` to `State::Withdrawn` (raw 18) preserving bits 6+
  (sensitivity, exportability, trust, flags), and appends a sealed audit row
  in the same transaction. After withdrawal `g_state_cluster = 18 ≥ 7`, so
  the fact is excluded from the `recall_kg_facts` active filter. The row is
  never deleted. `changed_by` must be non-empty. The Swift `retireKGFact`
  pass-through carries the same `changedBy` and `reason` parameters.
- `add_diary_entry` sets `wing = "wing_<agent_name>"` and `room = "diary"`;
  an empty `embedding_model_id` is substituted with `"no-embedding"` (mirrors
  the Swift `addDiaryEntry` guard (`Brain/GeniusLocusKit+addDiaryEntry.swift`) for autonomous diary writes
  that carry no embedding). A UUID v4 `id` is allocated and the stored entry
  is returned.
- `add_whole_diary_entry(handle, entry)`, the Rust counterpart of Swift
  `addDiaryEntry(in:_:now:)` (Swift requires the caller's `now`; the Rust
  function takes none, because the coordinator builds its stores at open),
  stores a caller-built entry whole: it keeps the
  caller's `id` and every field, stores an empty `embedding_model_id` as
  `"no-embedding"`, and allocates no id. A duplicate id is refused.
- `diary_entries` delegates to `DrawerStore.read_diary`; results are ordered
  and capped by `last_n`.

All five methods return `VerbDispatchError::EstateNotOpen` on an unregistered
handle, `VerbDispatchError::Verb(...)` wrapping an underlying `VerbError` on
store failures. Every write that takes no caller id (`add_kg_fact`,
`add_diary_entry`) allocates a fresh UUID so no two calls in the same
coordinator share an id (deterministic with respect to inputs; UUID v4 entropy
is acceptable here as the id is opaque to callers).

**B-16 (recall drop is frame-faithful: both ports):** the RecallDirector's
corpus/vector hydration join honors the recall frame's state filter. A
BM25/vector-lane candidate whose drawer the frame EXCLUDES (e.g. a `.withdrawn`
drawer under the default `.currentlyBelieve`, or any tombstoned row) is DROPPED
from the result: it must NOT surface as a `RecallHit` with `drawer == nil`
(no nil-drawer phantom). The SAME candidate SURFACES when the frame overrides
the state axis (e.g. `.usedToBelieve`): the drop is the frame's, not a constant.
Both ports agree for the default frame and any override.

- **Rust** derives the hydration `drawer_index` from a frame-filtered
  `estate.recall(frame)` scan and drops fused candidates absent from it via
  `.filter(|(id,..)| drawer_index.contains_key(id))`.
- **Swift** builds the equivalent `drawerIndex` via the LocusKit frame-aware
  by-id load `getDrawers(ids:matchingFrame:hydrationLevel:)` (LOCUSKIT_SPEC
  B-12), across all three emit sites (`unionBest` step 5.5/11, `corpusOnly`
  hydrateHits, `hybrid` extra-IDs hydration).

Both ports build the Hybrid and CorpusOnly candidate index the same way
(4.69.0). Hybrid: every row the locus scan admitted (the ranked locus lane is
its frontierK head), then the lane candidates the scan did not return, loaded
by id through the frame. CorpusOnly with a Corpus: no locus scan (the frame
is scanned only to scope the lexical read under a named wing); every
candidate is loaded by id through the frame. With no Corpus, the
`corpusOnly.degraded` path runs the LocusOnly scan. Both read the Hamming and fingerprint lanes at
frontierK (the 4× over-fetch belongs to the union-best fetch), and order
score ties in the lane lists by the candidates' bodies, read through the
frame at `.full` whatever the request's level (the locus lane's ranked rows
key on the content they carry). CorpusOnly removes frame-excluded candidates
from its lane lists before the fusion (they would take a rank slot); Hybrid
fuses the lists as read and drops a frame-excluded candidate at the hit
build, so a Hybrid result may hold fewer rows than its limit.

The drop is GATED on by-id load success: an id that loaded but failed the frame
filter is dropped; an id that did NOT load (a transient/partial read; the
by-id load threw or returned a partial set) is degraded gracefully (kept) so
a valid ACTIVE drawer that is merely not-yet-joined is never dropped. The
forced-`getDrawers`-failure degradation contract (query survives on lane
signals, stage recorded in `degradedStages`) is preserved.

**B-17 (legacy Corpus-to-Drawer migration):** explicit offline upgrade of a
pre-1.1 GLK layout runs the following conversion gate before the Corpus lane
becomes queryable. Runtime opens only check the format stamp and refuse an older
layout; they do not enter this conversion gate:

1. Validate that every active legacy Corpus source maps to an existing
   canonical Drawer and record any mismatch as a migration failure; do not
   synthesize Drawers from chunks.
2. Drop legacy GLK-only copied content/chunk tables, chunk-source maps, and
   stale Corpus-derived BM25/vector/provider state. The copied content and
   chunk tables drop through the "CorpusKit" v4 retirement. Legacy removed-source
   rows are cleared, not dropped: the migration attaches CorpusKit's published
   `CorpusKitRemovedSources` v1 schema without migration on the same storage
   and calls the owner's public `RemovedSourceStore.deleteAll()` (Rust
   `delete_all()`). An absent table is not created and has nothing to clear.
   The emptied table stays with its owner at v1; the attached Corpus and the
   composite do not open it (I-16), and a later owner open registers the same
   v1. A retry is idempotent. Preserve Drawers, Drawer audit/history, tunnels,
   facts, diary rows, and vector rows outside CorpusKit's declared ownership
   scope.
3. Open CorpusKit in attached `.wholeContent` mode, rebuild BM25, Corpus-scoped
   vectors, provider basis/counts, and checkpoints from the Drawer source.
4. Verify canonical-id coverage and sample recall/hydration. Only then advance
   the schema/checkpoint and make the Corpus lane non-dark. Failure leaves
   LocusKit recall available and Corpus recall explicitly degraded/dark.

**Schema migrations and the upgrade firewall (ADR 0203).** GeniusLocusKit's
capsules stay in GeniusLocusKit, in its schema-migrations target: Swift
`GeniusLocusKitSchemaMigrations` (today the `GeniusLocusKitMigrations` product),
Rust `GeniusLocusKit/rust/schema-migrations/`. The
GeniusLocusKit library does not link that target; only `mootx01 upgrade` and
GeniusLocusKit's public upgrade routine do. The routine takes PersistenceKit's
`SchemaUpgradeAdmission` (PERSISTENCEKIT_SPEC I-7, ADR 0204), the one admission
value every kit's routine takes, so no caller without one reaches a capsule. Each
capsule that moves a kit's store calls that kit's public routine with the same
admission: LocusKit's upgrade routine, never `migrate(to: LocusKitSchema)`;
`Corpus.migrate` for the corpus; LocusKit's access-field repair from the
1.15 → 1.16 capsule. `GLKAdmittedEstate` / `AdmittedEstate` (below) stays the
per-storage stamp verdict and is not the admission. An SDK consumer upgrades an estate by calling
that routine from an install step of its own; a consumer that starts with
fresh estates links nothing of it. No open runs a capsule: a runtime open (serve,
dream, the daemon, the apps, every reader) runs only the stamp check below and
refuses a non-current estate with `migrationRequired` (R-287 item 1). The
on-open sites that still migrate are removed by the ADR 0203 conversion: `dream`'s
`prepare` call, geometry normalization at open, and the kit stores'
`open(schema:)` ladders. Every capsule runs only when the stamp is below its
target and writes its target last, so a current estate runs none and reads no
row. A capsule changes the schema and moves only the data the change needs;
values it leaves blank are recomputed by the owning kit's queue duties, never by
the capsule. The routine takes one estate and holds nothing process-wide. Each
subsequent migration declares its source/target versions and joins the same
contiguous catalog, so raising the compiled floor (in 2.x, never in 1.x) removes
all lower capsules.

Upgrade entry gate (both ports, Rust since 3.9.0; upgrade only, R-287). The
catalog reads the persisted estate format, and refuses, before any write, and
dispatches from it:
an unstamped estate is refused (`migrationRequired` / `MigrationRequired`, cause
`unstamped` / `Unstamped`) online and offline, with nothing written: the catalog never infers that a database is new
(a new one takes the current layout through `createCurrentLayout` /
`create_current_layout`, below "Who moves the stamp"); a current estate returns at once on the online path, and
on the upgrade path takes geometry normalization (below) and then returns; a stamp above the current
format is refused (`unsupportedFuture` / `UnsupportedFuture`); a stamp below
the compiled floor is refused (`belowCompiledFloor` / `BelowCompiledFloor`);
a historical stamp on the online path (Swift `prepare` with `offlineUpgrade:
false`, Rust `run_migration_chain`) is refused (`migrationRequired` /
`MigrationRequired`, cause `formatStamp(stored:required:)` / `FormatStamp { stored,
required }`, ADR 0204, ADR 0205;
`offlineUpgradeRequired` / `OfflineUpgradeRequired` is removed, so every runtime
open refuses every non-current estate with the one `migrationRequired`); a historical stamp in a build whose chain does not
reach the current format is refused (`noHistoricalMigrationsCompiled` /
`NoHistoricalMigrationsCompiled`). Both ports decide admission with the pure
`GLKMigrationCatalog.admitStamp` / `admit_stamp`, which reads and writes
nothing: the caller has only read the stamp. It takes the stamp, the compiled
floor (`MigrationCatalog.compiledFloor` / `compiled_floor()`), whether the run
is the offline upgrade, and whether the chain reaches the current format, and
answers `StampAdmission`: `.current` / `Current` for a current stamp, or
`.historical(found:)` / `Historical { found }` for a stamp the offline upgrade
carries forward. The chain-reach check requires
every hop from the compiled floor to the current format to be compiled, not
only the last one, so a build missing any hop refuses before a migration write.
A refusal writes nothing: the estate file
and its `-wal` are byte for byte unchanged (the `-shm` WAL index is not estate
content; any reader updates it). Geometry normalization, which can rewrite
the file, is upgrade-only (R-287). `mootx01 upgrade` runs, for a current
estate and a historical one alike, in this order: stamp read and admission;
PersistenceKit's audit chronology repair (MOOTX01_CLI_SPEC § 5.5); the storage
layout upgrade (`upgradeStorageLayout()` / `upgrade_storage_layout`); the schema
step's open; geometry normalization at the matrix step; the migration chain
(capsules and schema opens); `Corpus.migrate`; ConvergenceKit's upgrade routine
(`upgradeConvergenceKitSchema`, which touches only ConvergenceKit's side tables
and needs only admission and the layout upgrade before it); wiring. A hop that needs the
corpus current calls `Corpus.migrate` itself: the 1.0 → 1.1 shared-content hop
after its step 5 and before its drawer rebuild, which uses the corpus engine,
and the 1.19 → 1.20 hop first (§ Estate format 1.20). The `Corpus.migrate`
after the chain serves an estate the chain did not move; on a current corpus it
writes nothing. Every `Corpus.migrate` call in the upgrade, the chain's and the
one after it, is GeniusLocusKit's: `continueUpgrade` takes the caller's QueueKit
handle and passes it to `Corpus.migrate` (CORPUSKIT_SPEC, counts invalidation),
and `mootx01 upgrade` passes the handle to `continueUpgrade` and calls no
CorpusKit upgrade routine itself, because GeniusLocusKit composes CorpusKit
(ADR 0218). Status: `continueUpgrade` is not on develop yet.
**Component rows the old composite never wrote.** An estate whose composite
declaration once listed every table (before ADR 0290) has component tables with
no ledger row of their own. GLK's upgrade routine adopts them before it calls
PersistenceKit's entry for that component (PERSISTENCEKIT_SPEC, Who runs the
ladder: a kit whose older stores lack its row writes that row in its own upgrade
routine). For each component declaration with no ledger row whose declared tables
and columns all exist (the `openExisting` check), it writes the row at the version
those tables are at, then runs the entry. Once the chain has made the estate
current, that is the component's declared version; for a capsule (the 1.13 → 1.14
derivation-coordination hop), it is the version that capsule's frozen source
declaration gives. Adoption is keyed on the ledger, not on the stamp, and is
idempotent, so a current-stamp estate provisioned in the old composite shape is
adopted too. A component with only some of its tables is refused, never created
over. A runtime open adopts nothing: it refuses a component with no row with the
frozen-schema refusal, which reaches callers as `migrationRequired` with cause
`kitSchema`, and writes nothing. Both ports. Status: adoption is not built in
either port; GeniusLocusKit's change waits on a PersistenceKit call that writes a
ledger row. Until it lands, `GrantStore` and `MatrixRecordStore` refuse such an
estate on its first open, and the 1.13 hop refuses an estate with no
GeniusLocusKit row.
Nothing is written before the refusal decision. The order is the order of what happens to
each store, not a list of separate calls. One step may run inside another step's function: `continueUpgrade`
may run the storage layout upgrade itself. The order holds as long as nothing is written before admission and
no store is opened or migrated before its layout upgrade. The layout upgrade is idempotent, so a caller that
ran it before `continueUpgrade` finds nothing left to do. The admitted token (`GLKAdmittedEstate` /
`AdmittedEstate`) carries the verdict for the storage it was read from, and the caller continues on that same
storage. Continuing on another storage is a caller error that GLK does not detect. Admission comes before any
store opens on the storage, `kit.open` included, because a store open can write (it creates the PersistenceKit
ledger). Each storage a step opens is admitted once, before anything opens on it, and the step continues on that
storage: the Rust matrix step opens a fresh storage after normalization replaces the file, admits it, and
continues on it. Normalization follows the audit repair because a rebuilt
index can name `physical_time`, which only that repair adds, and it runs at the
matrix step because Rust normalization replaces the file, so no earlier step may
hold it open. Swift `prepare` normalizes only on the upgrade path
(`offlineUpgrade: true`), after admission and before the capsules. Rust runs
`run_geometry_normalization` on the database path, outside the chain, from the
matrix step. An upgrade stamp read never refuses on an older storage layout;
only an online open does. An online open never normalizes, a current estate's
included, and the runtime check never runs it; the access-surface call is one of
the on-open sites the consumer kits remove (R-287 item 3). A Rust normalization failure executing stored DDL names the
schema object's type and name, so an index naming a missing column can be diagnosed
(see [Geometry normalization](GENIUSLOCUSKIT_INTERFACE.md#geometry-normalization-run_geometry_normalization-rust-only)).
Pinned by `GeometryNormalizationTests` ("A refused estate is left byte for
byte unchanged") and `fact_derivation_migration_tests.rs`
(`v1_10_requires_offline_upgrade_and_retry_preserves_manual_facts`). The capsules
then run only for the stamps below their target: the shared-content capsule
for a stamp below 1.1, the ledger-id capsule for a stamp below 1.5, the
column-drop capsule for a stamp below 1.6, the whole-record float vacuum
capsule for a stamp below 1.7. Rust reports the refusals through
`MigrationChainError`; pinned by `rust/schema-migrations/tests/migration_chain_tests.rs`
under any floor above 1.0.

**Who moves the stamp (S-210).** Each migration hop writes its own target, and the
chain calls a hop only when the stamp it found is below that target. The shared-content
step writes 1.1 only from a stored stamp below 1.1 and writes nothing for a missing
stamp. A creation stamp is written only for a new database, S-195's empty state (a
PostgreSQL or InMemory database that holds no user table in any schema, so no schema-version ledger either, or an
absent or zero-length SQLite file), not for an initialized
database whose stamp row is merely missing; that one is `migrationRequired`, cause
`unstamped`. The
creation stamp has exactly two writers, and each needs proof that the database is new
(see "New and initialized databases" below): `createCurrentLayout` /
`create_current_layout` in the migration catalog, which takes a `NewEstateDatabase`
token and refuses one minted for another database, and `provision`. `prepare` and both chain entries never stamp an unstamped
estate: they refuse it with `migrationRequired` / `MigrationRequired`, cause `unstamped` /
`Unstamped`, and write nothing
(K-742, S-213).
`EstateFormatStore.stamp(_:)` / `EstateFormatStore::stamp` itself does not refuse a
lower value, so the rule that a stamp is never lowered is carried by its callers; a
caller that must move a stamp backwards (a test that fakes an older estate) does so
knowingly.

**New and initialized databases (S-195, R-1, K-742).** The stamp read cannot tell a
new database from an initialized one whose stamp row is missing: both read nil, and
the first store open (LocusKit's `DrawerStore.init` / `DrawerStoreCore::new`, reached
from `Estate.create`, `kit.open` and every Rust drawer-store constructor) creates the
PersistenceKit ledger before GLK reads anything. So "new" is read before any store
opens on the database, by `EstateDatabaseClassifier` (Swift) /
`estate_database_classifier` (Rust), which alone mints the `NewEstateDatabase` token.
The token is bound to the database it was minted for, by an identity read from the
storage's `EstateConfiguration` (or, for `sqliteFile` / `sqlite_file`, from the path):

- SQLite: the database path with its parent directory resolved through symbolic links
  (Swift `realpath`, Rust `std::fs::canonicalize`), joined with the file name. The file
  name itself is not resolved; the file need not exist.
- PostgreSQL: the connection string, exactly as configured.
- InMemory: the configured estate id.

A wrapper storage forwards its base's configuration, so it has its base's identity. Two
tokens are equal only when their identities are. The classifier computes the identity
only when it mints a token. Each creation entry compares the token's identity with its
own storage's (Swift `NewEstateDatabase.isFor(_:)`, `package`; Rust
`NewEstateDatabase::is_for`, `#[doc(hidden)] pub` for the migration catalog's crate)
after its stamp read and before its first write.

S-195's "new" means EMPTY:

- PostgreSQL and InMemory: `classify(storage:)` / `classify(&dyn Storage)` on a
  storage no store has opened. A database is `new` only when it holds no user table
  in any schema (PersistenceKit `Storage.databaseHasUserTables()` /
  `database_has_user_tables` reads false; it skips the system schemas, and on SQLite
  and InMemory it reads the whole store) and has no PersistenceKit ledger
  (`schemaLedgerVersion(for:)` / `schema_ledger_version_for` reads `.absent`). The
  estate-schema check `hasNoTables` is not enough on PostgreSQL: a database whose
  estate schema is empty but which holds tables in another schema is not new. A
  database with a user table in any schema but no ledger is `notAnEstate` (R-1: refused, never created over, nothing written). Both are
  decided before the stamp read, so not even the stamp table's declaration is
  registered. A present ledger is
  `migrationRequired` without a stamp row and `stamped(v)` with one. The read writes
  nothing. A `new` token carries the storage's identity. Every PersistenceKit failure,
  and an identity that cannot be computed, is `EstateFormatError.storage`, never `new`, except
  PersistenceKit's typed layout refusal at the stamp read: that is `migrationRequired` with
  its layout cause, thrown, never `storage` and never `new`. `EstateDatabaseState` itself
  carries no cause (ADR 0193). Each state has one display text, the same bytes in both
  ports, which every refusal reason that names a state uses: `new` (never the token),
  `not an estate (tables but no PersistenceKit ledger)`, `estate format stamp missing;
  run mootx01 upgrade` and `stamped <v>` (INTERFACE, New and initialized databases;
  ADR 0299). Status: built in GeniusLocusKit's zone and not yet on develop.
- `classify` never answers `new` for a SQLite-backed storage: PersistenceKit's ordinary
  open writes page 1 (S-518), so an opened SQLite storage cannot show that it was empty.
  On SQLite it reads only the ledger and the stamp: no ledger is `notAnEstate`, a
  present ledger reads its stamp as above.
- SQLite: `sqliteFile(at:)` / `sqlite_file(&Path)`, on the path, before any storage is
  built, is the only way a SQLite database is `new`. An absent path, or a zero-length regular file with no non-empty `-wal` or
  `-journal` sibling (R-38), mints the token. A non-empty regular file returns nothing:
  the caller opens a storage on it and calls `classifyExistingSQLite(storage:)` /
  `classify_existing_sqlite`, which never mints a token: a file with no PersistenceKit
  ledger is `notAnEstate` (R-1: refused, never created over), and a file with the ledger
  reads its stamp as `classify` does. A directory, any
  symbolic link (to a directory, to a regular file, or dangling), anything else that is
  not a regular file, and a path that cannot be inspected (any `lstat` failure but
  not-found) are refused as `storage`, with no token and nothing written.
  PersistenceKit opens no database through a link, so a link is neither new nor
  opened, and a dangling one would have SQLite create a file at its target. After
  those refusals, a new path whose parent directory cannot be resolved is refused as
  `storage` ("cannot resolve the parent directory of the database path …"), since the
  token would have no identity; Rust also refuses a path with no parent or no file
  name (`/`, `..`, or a bare file name, whose empty parent does not resolve). A minted
  token carries the path's identity.

A crash between the store open and the creation stamp leaves a ledger with no stamp:
`migrationRequired`, cause `unstamped`, refused, never stamped, recovered by `mootx01 upgrade` (its 1.0
pre-stamp, then the chain). No geometry normalization runs on creation: a database
this build creates has zero reserved bytes per page (R-4; pinned by
`GeometryNormalizationTests.newEstateNeedsNoGeometryNormalization` and
`geometry_normalization::a_new_estate_needs_no_geometry_normalization`).
Pinned by `EstateDatabaseClassifierTests` / `estate_database_classifier_tests.rs`
(SQLite never `new`:
`EstateDatabaseClassifierTests.aSQLiteStorageWithNoTablesIsNotAnEstateNeverNew` and
`estate_database_classifier_tests::a_sqlite_storage_with_no_tables_is_not_an_estate_never_new`),
`CreationEntryTests` / `creation_entry_tests.rs` and
`ProvisionCreationOnlyTests` / `provision_creation_only_tests.rs`.

**Runtime open: the stamp-only check (R-287).** Every runtime open must run the
stamp-only check on the estate's storage before any Locus or schema
initialization on its open path. The check reads the format stamp and nothing
else, and it has two forms:

- A consumer that links the migration catalog (`GeniusLocusKitMigrations` /
  `genius-locus-kit-migrations`) reads the stamp with
  `EstateFormatStore(storage:).readIfPresent()` /
  `EstateFormatStore::new(storage).read_if_present()` and decides with
  `GLKMigrationCatalog.admitStamp(stamp, floor: MigrationCatalog.compiledFloor,
  offlineUpgrade: false, chainReachesCurrent: false)` / `admit_stamp(stamp,
  compiled_floor(), false, false)` (the upgrade entry gate, under B-17 above). The verdict it
  throws is the refusal the open reports: no stamp is `migrationRequired` /
  `MigrationRequired`, and so is a store whose PersistenceKit layout is older
  (PersistenceKit's typed layout refusal, matched by case, never by text), which
  carries that cause and says so in its text rather than claiming no stamp (ADR 0193);
  a newer stamp `unsupportedFuture` / `UnsupportedFuture`, a
  stamp below the compiled floor `belowCompiledFloor` / `BelowCompiledFloor`, and
  any other older stamp `migrationRequired` / `MigrationRequired`, cause
  `formatStamp(stored:required:)` / `FormatStamp { stored, required }` (ADR 0204,
  ADR 0205). A kit's own refusal of an older store (LocusKit's or CorpusKit's
  `migrationRequired`, or PersistenceKit's frozen-schema refusal) reaches the caller as
  GLK's `migrationRequired`, cause `kitSchema(kit:stored:required:)` / `KitSchema { kit,
  stored, required }` with that kit's ledger kit id; PersistenceKit's layout refusal is
  cause `storageLayout`. Each is matched by case, never by text. With
  `offlineUpgrade` false, `admitStamp` never answers `.historical` /
  `Historical`, so a runtime open never continues past admission; only
  `mootx01 upgrade` does.
- A consumer without the catalog calls `EstateFormatStore(storage:).requireCurrent()`
  (Swift) or `EstateFormatStore::new(storage).require_current()` (Rust); GLK's own
  wiring seams (below) are such consumers.

Status: `admitStamp` / `admit_stamp`, `chainReachesCurrent` / `chain_reaches_current` and
`compiledHops` / `compiled_hops` are public in both ports. The Swift runtime opens of mootx01
serve and aria-mcp-server call `admitStamp`; the Rust runtime opens call `require_current`, and
AriaMcpKit's Rust `admit_estate_stamp` is not on develop. Both forms give an older stamp the
same `migrationRequired` with cause `formatStamp`. `offlineUpgradeRequired` /
`OfflineUpgradeRequired` no longer exists in either port.

Both forms, in both ports:

- the current stamp (1.20) opens;
- an older stamp is refused with `migrationRequired`, cause
  `formatStamp(stored:required:)` / `FormatStamp { stored, required }`, through
  `requireCurrent` / `require_current` and through `admitStamp` alike (ADR 0205); a
  newer stamp is refused with `unsupported(found:current:)` / `Unsupported { found,
  current }` through `requireCurrent` and `unsupportedFuture` through `admitStamp`.
  Status: on develop `requireCurrent` refuses an older stamp with `unsupported`; the
  GeniusLocusKit firewall order moves it;
- an initialized substrate with no stamp (the format schema is unregistered and
  the singleton query fails or returns no row) is refused with
  `migrationRequired(current:cause: .unstamped)` / `MigrationRequired { current, cause:
  Unstamped }`; a store from before the ledger whose read finds no stamp row is this case;
- a store whose PersistenceKit layout is older is refused with `migrationRequired`, cause
  `storageLayout(stored:required:)` / `StorageLayout { stored, required }`, and its own text
  (ADR 0193);
- before the singleton query, `readIfPresent` / `read_if_present` register
  GLK's own format declaration (kit `GLKEstateFormat`) on the storage with
  `openExisting` / `open_existing`, at the version the ledger records (0 for an
  unregistered format schema), with no DDL and no write (S-221 R3). The stamp
  read is therefore declared on every storage instance, a reopened one
  included. With the format schema unregistered, a table that is absent or does
  not validate is the unstamped case above;
- schema registration zero alone does not mean no stamp: `readIfPresent` /
  `read_if_present` still query and decode the singleton. A readable current row
  is accepted even when the format schema is unregistered;
- a registered format schema whose table does not validate against its
  declaration, whose singleton row is missing, or a singleton whose major or
  minor is not an integer or lies outside `0...4294967295` (`UInt32` / `u32`),
  regardless of schema registration, is refused with `storage(reason:)` /
  `Storage(reason)`; a component outside the range carries a reason reading
  "out of range". That is corruption or backend failure, never an unstamped
  estate. A component of 4294967295 is in range: it decodes and is then refused
  as `unsupported`, not as `storage`.

A refusal converts nothing, normalizes nothing, stamps nothing, runs no chain and
parks no error. The check writes nothing itself, and the online prepare of an estate
that passes it at the current stamp writes nothing either: it normalizes no
geometry, upgrades no storage layout and runs no capsule, all of which run only
under `mootx01 upgrade`. For a refused estate the estate
file's main file and `-wal` bytes are unchanged; the `-shm` WAL index is excluded
because any reader updates it. PersistenceKit connection setup (permissions, the
WAL pragma) is not migration and is outside that guarantee. The check is the GLK
public surface; no wrapper or facade is added.

The wiring seams run the same check first, on the backing storage: Swift
`wireSubstores` for `.glk` and `.corpusOnly`, and Rust `wire_substores`,
`wire_glk_substores` and `wire_glk_substores_readonly` for every kind except
`LocusOnly`, which has no substores. A seam skips only its own read when its caller passes the current
verdict that `GLKMigrationCatalog.prepare` (or the Rust prepare the zone's callers use) returned for that same
storage in the same open. The verdict is `CurrentFormatVerdict`, a GLK-minted value with no public initializer, in
both ports, so only a stamp read GLK made can stand in for the seam's read. It is minted by the stamp read
`EstateFormatStore.readStampAndVerdict()` / `read_stamp_and_verdict`, and prepare carries it as
`GLKMigrationPreparation.currentVerdict` / `MigrationChainReport.current_verdict`, set only when prepare admits the
estate as current. In Swift the parameter defaults to nil and the mint is `package`; Rust has no package
visibility across GLK's crates, so its mint is public and every Rust caller passes `Some(verdict)` or `None`
explicitly. With nothing passed, or with any verdict other than current, the seam reads the stamp as above. A
classification made before prepare (the app's own classifier, a consumer's `requireCurrent`) is never passed in its
place. Passing a verdict read from another storage, or one a caller minted from its own read before prepare, is a
caller error that GLK does not detect, as for the admitted upgrade token above. The new-database path
(`createCurrentLayout` / `create_current_layout`) and the historical chain return no verdict, so a seam after them
reads the stamp. This keeps one GLK stamp read on a runtime open that runs prepare and then wires; the consumer's
own reads before prepare are its own (ADR 0241, ADR 0249). Status: until the consumers pass prepare's verdict
(AriaMcpKit, mootx01, aria-mcp-server, the app), their seams still read the stamp. Successful current runtime wiring may write
(encoder seeding at a writable open, provider reconciliation), so this contract
does not claim the whole startup is read-only. Each consumer kit tests its own
constructors through the check.

Swift `wireSubstores` propagates `EstateFormatError` at this seam (Swift
provisioning wraps errors separately). The Rust wrappers return
`GeniusLocusKitError::UnderlyingEstateFailure { reason }` for a failed check, where
`reason` is the `EstateFormatError`'s display text: Rust's `EstateFormatError`
`Display` renders the same bytes as Swift's `EstateFormatError` description, case
for case. `require_current` itself retains its typed `EstateFormatError`.
Every reason GLK builds from another error, in both ports (wiring, provisioning
and the migrations), carries that error's display text: Swift `description`,
Rust `Display`, never Rust `Debug` and never Swift reflection; a storage error
reads as PersistenceKit's shared text (PERSISTENCEKIT_SPEC, StorageError text) (ADR 0272, ADR 0296).
The reason is not a parsing API. Status: Rust wrappers and GLK's own reasons still
format with `Debug`, and Rust `EstateFormatError` has no `Display`, until GLK's
reason fix and its migrations wave are on develop. Both wiring checks
validate only the backing-storage argument, not a separately supplied source;
consumer kits must check the source before their own constructors.

Explicit provisioning and the catalog's creation entry (`createCurrentLayout` /
`create_current_layout`) are the paths that stamp a new estate. Provisioning is
creation only (R-3), with one contract in both ports (S-523): `provision` takes the
`NewEstateDatabase` token for its source, because the caller builds the storage (and
so, on SQLite, writes page 1) first. Before any write it re-reads the source stamp,
refuses the token unless it was minted for the source's database, and checks a
distinct backing store: one with its own token is checked the same way and laid out
as new; one without a token is classified with `classify`, and must be new (possible
only on PostgreSQL and InMemory) or stamped current (attached with `openExisting`).
A fresh SQLite backing therefore needs a `sqliteFile(at:)` / `sqlite_file` token. Any
refusal is `underlyingEstateFailure` and writes nothing. Provisioning then stamps the
completed layouts (source, then a new backing) before the guarded wiring. The caller
mints each token before the storage is built: on a SQLite path with `sqliteFile(at:)`
/ `sqlite_file` (nil / `None` means the path holds a database: open it, do not
provision it), and on PostgreSQL or InMemory with `classify` on a storage no store has
opened. Creating an estate is not opening one.

**Opening contract on an existing estate (S-197, S-205 item 5, S-220, S-225).**
Declarations are per storage instance, and a reopened estate's instance has
none until a kit registers them. So every GLK read or write on an estate that
already exists goes through a declaration registered on that instance first,
with `openExisting` / `open_existing` (no DDL, no write) where the table
already exists. Both ports:

- every coordinator open (Swift `open(storage:owner:...)`, Rust
  `open_with_policy` and the opens through it), for every kind (`.glk`,
  `.corpusOnly`, `.locusOnly`) and for a frozen open, attaches each GLK
  source-store declaration whose ledger records exactly its version: preferred
  worker, derivations, fact bindings, wing-lexicon payload, canonical values and
  estate preferences, and first, by the same rule, the format table's own
  declaration. A ledger of 0 (not created yet) or another version (the
  format gate, a capsule or the frozen composite owns that case) is skipped; a
  recorded table that fails validation fails the open. The storage the open
  hands LocusKit therefore has `glk_estate_format` and `derivation_acceptance`
  declared, which LocusKit's fact readers read and cannot declare;
- the estate preferences table attaches its own declaration whenever its
  ledger records the table, before every read and `remove`, so a reopened
  estate's preferences read their stored values, not defaults;
- provision over an existing (stamped) source or backing attaches every
  declaration it requires with `openExisting`, which refuses a ledger other than
  the declaration's version and a missing table or column;
- `GLKMigrationCatalog.prepare` (a current estate, and the end of a historical
  chain) and Rust `run_offline_migration_chain` attach the same declarations
  before they return, so the post-prepare passes (quality rank and outcome
  spelling backfills, canonical payload convergence, template fact
  re-projection) read declared tables;
- the 1.13 -> 1.14 capsule registers the binding and derivation result tables
  at the versions their ledgers record (the frozen GeniusLocusKitDerivations v1,
  or current), or, when only the frozen 1.13 composite created them, that
  composite less the LocusKit tables at the composite version its ledger
  records (the built-in version when it records none). Any composite version
  the ledger records is admitted, with no fixed list of historical numbers; the
  guard is the layout check (`openExisting` validates the frozen 1.13 tables
  and columns), not the number;
- the frozen read-only GLK open registers the composite for the stored ledger
  version (the 1.14 and 1.15 composites before the current one, the older
  frozen composites below them) with `openExisting`, the same selection in both
  ports.

A GLK estate is opened only through GeniusLocusKit (S-225); a process that
opens one with LocusKit alone gets no GLK declarations.

The migration streams active Drawers in the intake's training order, the
order `activeContentIDs()` / `active_content_ids` return: `filedAt`, then
content by UTF-8 bytes, then id with ASCII case folded, then the stored id
bytes. Pure tokenization and stateless embedding compute run in bounded
parallel batches; all durable writes remain ordered/serial and the cursor
advances only after the batch commit. The cursor is the last id of the last
committed batch. A resumed run finds that id, byte for byte, in the same
ordered list and continues with the next id; a batch that committed before its
cursor was saved is walked again, and the indexer skips every Drawer whose
index state is already current (same revision, digest and index version), so
that repeat changes nothing. A cursor that is not in the list (its Drawer was
retired or emptied between the interruption and the resume) has no position,
so the run walks the whole list. A resumed run then walks the ids before its
resume point through the same indexer before it records `drawerIndexRebuilt`:
a no-op for the Drawers already indexed, and it indexes any a cursor written
under another list order marked done. The cursor is a hint for where to
continue, never the proof of coverage; no Drawer is skipped. Trainable bases commit atomically
before per-model backfill. A crash either restarts basis training from zero or
resumes deterministic upserts from the last durable cursor. Before the first destructive state, the five-signal rebuild
checks a conservative working-set requirement (`2 GiB + 320 KiB × active
content`) against 80% of physical RAM, or the lower operator-supplied
`MOOT_MIGRATION_MEMORY_BUDGET_BYTES`, and refuses when it cannot complete
safely. It must not retain copied passage text as a compatibility cache.
Selective deletion is mandatory; an unqualified `destroyAllVectors` is a
migration defect.

Migration verification also covers MX-TAB: dataset-handle Drawers and their
backing typed tables are excluded from CorpusKit and must retain canonical rows,
schema/index declarations, statistics, signatures, and handle identity.

## § 6: Error model (conceptual)

| Category | Trigger | Recovery posture |
|---|---|---|
| `GeniusLocusKitError.estateNotOpen` | a handle is stale or was never issued by this kit | surface; the addressed estate is closed: the caller reopens or abandons. The two owed reads do not raise it: `basisRetrainOwed` answers `false` and `encodeUnqueuedOwed` answers `0` (B-2) |
| `GeniusLocusKitError.duplicateEstate` | `open` of an estate UUID already in the registry, or whose `close` is still running (I-2, C-1) | surface; almost always the same database opened twice |
| `GeniusLocusKitError.invalidManifest` | the opened estate's manifest is malformed (bad UUID, inverted zoom window) | surface; the estate's on-disk manifest is wrong |
| `GeniusLocusKitError.IdentityFolderRequired` (Rust only) | a federating `open` or `provision` of a durable backend when no identity folder was set with `with_identity_folder` (R-219) | surface at runtime; the host sets the folder once before the federating call. Swift has no such case: its identity key is in the Keychain (R-14) |
| `GeniusLocusKitError.underlyingEstateFailure` | a composed `LocusKit.Estate` lifecycle call failed | surface; wraps the underlying diagnostic without leaking LocusKit's taxonomy |
| `GeniusLocusKitError.invalidLatticeRegion` | a fan-out region has `low > high` | surface; a programmer error, distinct from an empty result |
| `GeniusLocusKitError.schedulerSignalNotRegistered` / `.schedulerNotStarted` | a signal handle or the scheduler itself is referenced before registration | surface; an ordering fault, not an empty response |
| `GeniusLocusKitError.branchNotTracked` / `.invalidPromotionTarget` | a branch was not derived by this kit, or promotion targets a non-parent estate | surface; protects the parent-never-modified and per-estate-key boundaries (I-7) |
| `GeniusLocusKitError.branchNotActive` | promote, merge, or disqualify addresses a branch that is no longer `.active` (won, merged, or discarded) | surface; terminal branches are read-only history |
| `GeniusLocusKitError.branchDisqualified` | promote or merge addresses a disqualified branch, or disqualify addresses one already disqualified (carries the original reason) | surface; a disqualified branch can only be discarded |
| `GeniusLocusKitError.emptyDisqualificationReason` | `disqualify` is given an empty or whitespace-only reason | surface; the branch is left unchanged |
| `GeniusLocusKitError.activeBranchQuotaExceeded` | derive would exceed `maxActiveBranches` active branches | surface; discard or promote a branch before deriving another (disqualified branches still count) |
| `GeniusLocusKitError.crossEstateReadRefused` | the source holds no valid grant naming the requester (B-7) | surface, never silently empty: the executable A-versus-C refusal |
| `VerbError.rejectedByLexicon` | a `(verb, noun)` pair the § 7.2 acceptance matrix rejects | surface; the verb is not legal on the addressed noun |
| `VerbError.emptyReanchor` / `.expungeNotConfirmed` | a frame fails a boundary precondition before dispatch | surface; a deliberate two-step / non-no-op protocol guard |
| `VerbError.crossKitVectorDeleteFailed` | LocusKit storage expunge succeeded but the cross-kit vector delete (Corpus.remove / VectorStore.deleteAllVectors / VectorStore.deleteSpanVectors) threw | surface immediately, never swallow: a surviving embedding of content the user believed was irreversibly destroyed is a privacy breach; the row's verbatim content is already zeroed but the caller must NOT report the row as fully deleted |
| `VerbError.everAcceptedRefused` | the estate refused the verb because the drawer was ever accepted (LOCUSKIT_SPEC § S-3); nothing was written | surface as a stated reason the caller can act on (the ARIA erase's `gate_refused`; community duplicate resolution keeps the drawer); never retry, and never read the text to recognise it |
| `VerbError.disciplineViolation` | the estate refused the verb with a LocusKit discipline violation other than the S-3 constant; `from` and `to` are LocusKit's raw belief states and `verb` is the dispatching verb (R-205), named as B-2 Verb strings says | surface as a typed refusal; the caller classifies on the case and the belief states, never on `reason`, which is for display only |
| `GrantError` | a gated custody mode, an expired/revoked/decayed grant, an absent grant id, (Rust `SigningKeyUnavailable`) no identity key loaded for signing, or (Rust `StorageFailure`) a grant-store read or write failure or a grant-audit write failure, or (Rust `CounterExhausted`) an exhausted audit-stamp generator (Swift: `GeniusLocusKitError.counterExhausted`) | surface; mode 3 is gated behind IP clearance, mode-3 decay past threshold is unrecoverable (no partial recovery); mode 4 (time-aging) ships ungated and attenuates on the recall path |
| `GeniusLocusKitError.invalidManifest(key: ed25519_private_key_wrapped, detail:)` (Swift signing path) | `issueGrant` with no identity key loaded: the estate is not federating, the key is absent, or it does not match the manifest | surface; the Swift twin of Rust `GrantError::SigningKeyUnavailable`, carrying the same text |
| `MigrationError` | an unreadable corpus, a capture on a stopped parallel run, or a closed target estate | surface; a migration-surface fault isolated from the estate error space |
| `MatrixRecordError` | corrupt records, admission limit, publication conflict, changed source, or unavailable maintenance (Rust also `Storage`, which reaches the verb as `underlyingStorageFailure`; `Cancelled` for a closed worker; `ThreadUnavailable` for a refresh thread that cannot start) | retain the serving generation and report failure/defer; offline upgrade retries retirement/reclamation |

All categories are programmer/protocol or substrate-fault conditions, not
silent fallbacks. `GeniusLocusKitError` is the coordinator/lifecycle
surface; `VerbError` is the verb-dispatch surface; `GrantError`,
`MigrationError`, and `MatrixRecordError` are the additive
sub-surfaces (declared standalone because Swift cannot add enum cases by
extension).

Each `GeniusLocusKitError` case both ports define renders the same text:
Swift `description`, Rust `Display`. Each shared case's text is pinned by
`Tests/Conformance/genius_locus_kit_error_text_vectors.json`. UUIDs render
uppercase with hyphens; nested enums render their Swift case name. A case
that wraps another kit's error (template library refused) pins the whole text,
including the inner text, which FactExtractionKit pins in its own vector.

## § 7: Conformance requirements

**C-1 (lifecycle + isolation):** `open`/`close` and internal registry
resolution admit, remove, and resolve estates by handle; a duplicate UUID is refused
(`duplicateEstate`); a stale handle resolves to `estateNotOpen`; no
operation crosses an estate boundary except `federatedRecall` (I-1, I-2,
B-1). `open` after `close` on the same Storage waits for any storage block
still running from the closed generation (its schema open is a gated write,
PERSISTENCEKIT_SPEC B-2a); a long wait shows in the 30 s stall report.
Only the registry answers whether a handle is open. A handle is stale
from the start of its `close`. From then on every verb, read and write resolves it to
`estateNotOpen`, including a write that resumes during one of close's own
suspensions, so nothing recreates state for the closed estate. Until `close`
returns or throws, an `open` of the same estate is refused with
`duplicateEstate`, as for an estate still open (I-2): close's teardown would
otherwise clear the new open's state. Rust's `close` runs to its end without
yielding, so neither window can be seen there. In both ports, an `open` that
races a `close` of the same estate is either refused or opens after the close.

**C-2 (verb surface + lexicon conformance):** the nine verbs dispatch per
B-2, normalising boundary errors to the documented `VerbError`
cases; every GLK verb maps to its `AriaLexiconLib.Verb` and every surface
`(verb, noun)` target is accepted by the § 7.2 matrix
(`AriaLexiconConformance.everySurfaceTargetIsAccepted`) (I-13, B-2).

**C-3 (fan-out overlap):** `fanOutRecall` consults exactly the
zoom-window-overlapping estates, returns one contribution each, raises on
an inverted region, and performs no grant check (B-4).

**C-4 (scheduler serial lane):** a tick evaluates due signals in ID order
and drains FIFO through one `.serializable` lane; two signals' emissions
never interleave at job grain; identical inputs produce identical drain
order (I-5, I-8, B-5, B-6).

**C-5 (audit CRDT + projection + recovery):** `UnifiedAuditLog` `add` is
idempotent and `merge` is commutative/associative/idempotent on every
shared vector; the projection, asOf reconstruction, and recovery rebuild
are order-independent given HLC; `verifyAuditChain` reports per the § 3.5
shape (I-11, I-12, B-9, B-10).

**C-6 (matrix incremental == rebuild):** for any capture/expunge sequence,
`MatrixTier.rebuild` from the log produces a cell-equal tier to the
incremental path; C = F / live-row-count; O/T decay by half-life while
F/C do not (B-13).

**C-7 (training gate):** the daemon is dormant below the threshold (no
enrichment, watermark unmoved) and active at or above it; the transition
count excludes read and grant/key verbs (I-14, B-12).

**C-8 (grants fail-closed):** `federatedRecall` refuses absent a valid
grantee-named grant and never returns silently empty; `issueGrant` signs,
persists, and audits; `revokeGrant` clamps mode-1 keys and audits; mode 3 is
gated behind IP clearance before any key work; mode-3 decay past threshold
raises `keyDecayed`; mode 4 (time-aging) attenuates the effective content
level over time and refuses with `.custodyRefused` once it decays to the floor
of 0 (B-7, B-8).

**C-9 (COW branch isolation):** derive/promote/merge never modify the
parent in place; promotion/merge re-capture into the parent and reject a
non-parent destination or an untracked branch; promotion/merge also refuse
a disqualified branch, and disqualify writes only the branch's marker;
terminal branches release their rows (I-7, B-11).

**C-10 (migration zero-loss):** every corpus entry lands as a drawer or an
unmapped concept (counts sum to corpus size); `verifyMigration` is
`.identical` iff every entry is recallable (B-14).

**C-11 (determinism):** running any tick, grant issue, federated read,
matrix fold, training pass, or migration twice with identical inputs and
the same injected `now` produces identical results; no engine reads the
system clock (I-8).

**C-12 (cross-version parity, I-15):** the Swift and Rust versions produce
identical value-level results across the whole gated surface, C-2 (verb
vocabulary), C-4 (scheduler ordering), C-5 (audit/projection/recovery),
C-6 (matrix), C-7 (training), and the grant, federation, branch, and
migration surfaces, against the shared `glref` vectors.

**C-13 (shared content and migration):** a black-box suite runs the same
capture/change/remove/rebuild/recall cases against standalone CorpusKit and the
GLK attached adapter. For GLK it additionally asserts one verbatim Drawer row,
zero Corpus document/passage/chunk rows, Drawer-id results, passage policy dark,
and survival of unrelated vectors across legacy migration (I-17…I-19, B-17).



---

## § 8: DreamingSubstrateReader adapter (EstateDreamingReader)

`EstateDreamingReader` is the production adapter that binds
NeuronKit's `DreamingSubstrateReader` protocol seam to the live
GeniusLocusKit estate surface. It is declared in NeuronKit
because that is the only package that can import both the protocol
(NeuronKit) and the estate surface (GeniusLocusKit) without creating
a circular package dependency.

GeniusLocusKit supports the adapter through three new public
extension methods (`Brain/GeniusLocusKit+recentRecallTraces.swift`, `+allTunnels.swift`, `+allDrawers.swift`) that follow the same
handle-resolution pattern as `recallTunnels`:

```swift
func recentRecallTraces(in handle: EstateHandle, since: Date, now: Date)
    async throws -> [RecallTraceItem]
func allTunnels(in handle: EstateHandle) async throws -> [Tunnel]
func allDrawers(in handle: EstateHandle) async throws -> [Drawer]
```

The adapter holds an `EstateHandle` and a `GeniusLocusKit` reference
and delegates the three `DreamingSubstrateReader` requirements:

1. `recentRecallTraces(since:now:)` → `GeniusLocusKit.recentRecallTraces(in:since:now:)` → `Estate.recentRecallTraces` → `DrawerStore.recentRecallTraces`: windowed reward-window query.
2. `coOccurrenceObservations()` → `GeniusLocusKit.allDrawers(in:)` → v1 room-grouping algorithm: drawers sharing a room are emitted as co-occurrence pairs.
3. `existingTunnels()` → `GeniusLocusKit.allTunnels(in:)` → `Estate.allTunnels` → `DrawerStore.allTunnels`: estate-wide tunnel set for duplicate suppression.

The Rust port implements the same adapter over a synchronous
`DrawerStore` trait reference; reads are snapshotted at construction
time to match the Rust `DreamingSubstrateReader` trait's sync method
signatures.



---

## § 9: DreamingProposalSink adapter (EstateDreamingSink)

`EstateDreamingSink` is the production adapter that binds NeuronKit's
`DreamingProposalSink` protocol seam to the live GeniusLocusKit estate
write surface. It is declared in NeuronKit
for the same circular-dependency reason as `EstateDreamingReader`: a
conforming type must import NeuronKit, and GLK cannot import NeuronKit
without inverting the layering.

GeniusLocusKit supports the adapter through two new public extension
methods, in `Brain/GeniusLocusKit+addDiaryEntry.swift` and
`Brain/GeniusLocusKit+readDiaryEntries.swift`:

```swift
func addDiaryEntry(in handle: EstateHandle, _ entry: DiaryEntry, now: Date) async throws
func readDiaryEntries(in handle: EstateHandle, agentName: String, lastN: Int = 10, now: Date = Date()) async throws -> [DiaryEntry]
```

The `addDiaryEntry` method builds a `DrawerStore` lazily from the estate's
retained `Storage` and caches it per handle, following the GrantStore pattern.
It substitutes `"no-embedding"` for an empty `embeddingModelID`
so autonomous daemon diary entries (which carry no vector) satisfy the
storage layer's non-empty invariant without modifying the daemon.

The `GeniusLocusKit` actor gains one internal property:
`diaryStores: [EstateHandle: DrawerStore]`, dropped in `close`.

The adapter implements all six `DreamingProposalSink` requirements, each
delegating through the GLK seam:

1. `propose(_:now:)` → `GeniusLocusKit.propose(_:_:now:)` → `Estate.propose` → `DrawerStore.addProposal`: creates a real `Proposal` row, stamped with the caller's `now`. The sink passes its cycle `now`, so the row and the sink's think event carry the same instant.
2. `recordCycleDiary(_:now:)` → `GeniusLocusKit.addDiaryEntry(in:_:now:)` → `DrawerStore.addDiaryEntry`: creates a real `DiaryEntry` row. `now` is the caller's instant and is never seeded from `entry.filedAt`; `filedAt` is stored as given.
3. `pruneRecallTraces(olderThan:)` → `GeniusLocusKit.pruneRecallTraces(in:olderThan:)`.
4. `retireTunnel(id:changedBy:now:)` → `GeniusLocusKit.retireTunnel(in:id:changedBy:now:)`.
5. `dreamCycleWillStart(sessionID:now:)` and `dreamCycleDidEnd(sessionID:now:)` → `GeniusLocusKit.appendDreamCycleMarker(in:phase:sessionID:now:)` with phase `.start` and `.end`. Best-effort: a marker failure is logged and does not fail the cycle. The protocol gives these two requirements default no-ops, which the adapter overrides.

The dreaming daemon emits real proposals
and diary entries through `EstateDreamingSink` over a live GLK estate.

**DreamingSignal cold-path.** `DreamingSignal.spec(daemonCycle:)` accepts a
`@Sendable (Date) async throws -> Int` closure that returns the number of
proposals the cycle emitted. The signal reports that count and nothing else:
it never emits `Propose` and never persists a proposal. The daemon persists each
proposal through `EstateDreamingSink`, the only proposal-row writer for the
cycle; the scheduler must not write those proposals a second time (the
single-write invariant). The caller constructs a `DreamingDaemon` (NeuronKit)
with production adapters (`EstateDreamingReader` + `EstateDreamingSink`) and
passes a closure whose body is
`daemon.triggerDreamingCycle(now:sessionID:).proposalsEmitted.count`. The Swift
closure receives the scheduler's `now`; the caller supplies the session id. The
Rust closure is `Fn() -> Result<i64, String>` and takes no `now`; the caller
captures what it needs. GeniusLocusKit cannot import NeuronKit (circular package
dependency), so the caller supplies the cycle through this closure injection
point. A zero count (no proposals) is correct for an estate with no co-occurrence
candidates. Each fire emits exactly one diagnostic:
`dreaming-daemon.cycle.complete` with detail `proposals emitted this cycle: <n>`
when the cycle returns, or `dreaming-daemon.cycle.error` carrying the error text
when it fails. A cycle error therefore surfaces on the signal's record and does
not silence the signal. `DreamingSignal.defaultSpec()` (Rust
`DreamingSignal::default_spec()`) emits one `dreaming-daemon.not-wired` diagnostic
per fire, with detail `no dreaming daemon is wired to this signal; no cycle ran`.
`registerDefaultStandingSignals` takes `dreamingCycle:` as
`(@Sendable (Date) async throws -> Int)? = nil`; nil registers `defaultSpec()`,
so registration without a live daemon remains possible and reports that no
cycle ran, rather than reporting a zero-proposal cycle. Production registers nil
too: the resident serving host (AriaMcpKit) passes no `dreamingCycle` argument,
because the governor's `dreaming.pump` drives the dreaming cycle and the weekly
`DreamingSignal` must not double-drive it.

**BUG K-231 (open production-wiring gap).** The weekly signal stays unwired in
1.1; wiring it is a 1.2 roadmap item. Scheduled dreaming remains a specified
feature. The former Rust `DreamingSignal` double write is repaired: it emitted a
`Propose` for each proposal the cycle returned, and the scheduler wrote it after
the daemon had already persisted the same proposal through `EstateDreamingSink`.
The Rust signal now follows the single-write contract above; the
production-wiring gap remains open.

The Rust port implements the same six-method seam in
`estate_dreaming_sink.rs` over a `&EstateCoordinator` and the estate handle,
with a construction-time `now` in epoch milliseconds. `propose` calls
`EstateCoordinator::propose`, which passes `now` to the proposal row;
`record_cycle_diary` calls `add_diary_entry` with the same `now` and the
`no-embedding` placeholder. `prune_recall_traces` and `retire_tunnel` call their
coordinator verbs; both bracket methods call `append_dream_cycle_marker`, with
the caller's `now` converted to epoch milliseconds at the I/O edge. The trait
methods are infallible: write failures accumulate in `write_errors`.

**System-state proposals.** Some proposals name a system-state key, not a
drawer: the maintenance audit-integrity keys (`audit-break-<tag>`,
`audit-rejected-<n>`) and by-reference drift keys. `propose` cannot file them,
because LocusKit's propose refuses a target that is not a drawer. Swift
`proposeSystemState(_:_:now:)` and Rust
`EstateCoordinator::propose_system_state(handle, frame, now)` file them, with
the same behaviour in both ports:

1. The estate is gated exactly as `propose` is: quiesced or draining is
   refused with `estateQuiesced` / `EstateQuiesced`. Nothing is written when
   refused.
2. A stale or closed handle is refused with `estateNotOpen` / `EstateNotOpen`.
3. An empty `frame.id` or `frame.target` is refused with the verb error
   (`underlyingEstateFailure` / `UnderlyingEstateFailure`, verb
   `proposeSystemState` / `propose_system_state`). Nothing is written.
4. The row is written through LocusKit's `DrawerStore` proposal writer, with no
   drawer looked up, created or changed: id = `frame.id` (the caller's id; GLK
   mints none), target = `frame.target`, justification as given, candidate
   state 0, lattice anchor UDC `005`, adjective state pending, operational
   kind = the mapped `frame.kind`, target object type SystemState,
   confirmation human, generated by DreamingDaemon, confidence High;
   provenance 0; filed at the caller's `now` (Swift `Date`, Rust epoch
   milliseconds). No clock is read.
5. A duplicate id is refused with the same verb error; the first row is
   unchanged.
6. The call returns the stored proposal, the same value a read by id returns.

`proposeSystemState` is a coordinator call, not one of the nine verbs.

**Dreamed tunnels (R-284).** The dream sink in GeniusLocusKit owns the two
REM-ALPHA tunnel writes, because NeuronKit cannot reach an estate (B-1). Swift
`writeDreamedTunnels(in:_:limit:changedBy:now:)` in `Brain/GeniusLocusKit+writeDreamedTunnels.swift`
and Rust `EstateCoordinator::write_dreamed_tunnels(handle, candidates, limit,
changed_by, now_ms)` in `rust/src/dreamed_tunnel_sink.rs` take a list of
`DreamedTunnelCandidate`s (two endpoint drawer ids, the daemon's § 12.5
`DreamGateVerdict`, and the id a create writes) and return a
`DreamedTunnelReport` with one `DreamedTunnelOutcome` per candidate, in input
order. Both ports do the same thing per candidate:

1. A `notPassed` candidate is skipped (`gateNotPassed`); nothing is written for it.
2. The pair's non-tombstoned tunnels, in either direction, decide the rest, in
   this order (earliest `filedAt`, then smallest id, within a class): a declared
   tunnel (provenance bit 0 clear) is left untouched and blocks the write
   (`declaredTunnelPresent`); a dreamed tunnel that is not retired means the
   pair is linked (`dreamedTunnelPresent`); a retired dreamed tunnel is revived.
3. Revival clears the retired bit (operational bit 13) through LocusKit's
   audited unretire (`unretireTunnelAudited` / `unretire_tunnel_audited`) under
   the same tunnel id and writes no new row. LocusKit appends one `mutate` event
   in the same transaction, with before and after bitmaps differing only in
   retired bit 13 (`revived`).
4. An unlinked pair gets one tunnel under the candidate's id: kind `references`,
   label `co-recall`, origin class `derived`, lifecycle `active`, dreamed
   provenance bit 0 set, placed in the two drawers' wings and rooms, through
   LocusKit's audited insert (Swift `Estate.addTunnelAudited`, Rust
   `Estate::add_tunnel_audited`). LocusKit appends one `capture` event with no
   before bitmaps in the same transaction (`created`). An endpoint that is
   absent, tombstoned or has no resolvable wing and room writes nothing
   (`endpointMissing`).
5. Creates and revivals count against the caller's `limit` together (B-2
   bounded housekeeping). Once `limit` writes are made, a later candidate that
   would write reports `boundReached`. A Swift negative limit allows no write.

Each event is LocusKit's, with actor `changedBy` / `changed_by`, a stamp from
the estate's HLC using caller `now` (a Swift `Date`) or `now_ms` (epoch
milliseconds in Rust; see LOCUSKIT_INTERFACE § Audited tunnel insert and
unretire). A created tunnel's `filedAt` / `filed_at` uses the same instant.
The call reads the estate's tunnels once, before the first candidate, and
classifies every pair
against that view; tunnels written earlier in the call count for later
candidates, so a pair repeated in one call is written once. The method assumes
one dream-sink caller per estate at a time (the dreaming daemon's cycle): a
tunnel another caller writes during the call is not seen. A stale handle
(`estateNotOpen`) and a quiesced or draining estate (`estateQuiesced`) are
refused before any read, in both ports. Each write and its audit event commit
in one LocusKit transaction; if the audit append fails, nothing is written for
that candidate (no row for a create, the retired bit stays set for a revival)
and the error is raised. As in `retireTunnel`, Swift throws
the LocusKit error unchanged and Rust remaps it to `VerbDispatchError::Verb`
(verb `writeDreamedTunnels`). Writes made before an error stay written.
NeuronKit's `EstateDreamingSink` routes REM-ALPHA's passing pairs to this
method (Swift `DreamingDaemon.runCycle`; Rust `run_cycle` in `dreaming_cycle.rs`).

## § DISTILLATION: Active converter and representation currency

> **Schema 19 (Encoder Rerank Program):** the stored distillation
> columns (`distilled`, `distilled_pipeline_version`, `distilled_token_count`,
> `distilled_at`, `distilled_source_digest`) and the drain lane
> (`moot_redistill`, `mootx01 redistill`, `distillItemsSweep`) are removed.
> Distillation is now inline at read time:
> `GeniusLocusKit.distilledRendering(of:limits:)` calls
> `ContextDistiller(referenceExpansionLimits:)` per request; no representation is stored.
> `bit 19` (`hasCurrentRepresentation`) is retired alongside the columns.
> The section below is retained as a spec record for schema versions prior to 19.

**Inline rendering bounds (12.0.0).** The public Swift helpers are
`GeniusLocusKit.distilledRendering(of: String, limits: ReferenceExpansionLimits) -> String`
and `HydrationRepresentation.resolve(for: Drawer, limits: ReferenceExpansionLimits) -> String`.
Their Rust twins in `hydration_representation` are
`distilled_rendering(content: &str, limits: ReferenceExpansionLimits) -> String`
and `resolve_hydration_representation(selector: HydrationRepresentation, drawer: &Drawer, limits: ReferenceExpansionLimits) -> String`.
Every call supplies its bounds; these helpers do not read settings or select
a global policy. The distilled selectors render under those bounds, then the
tokenized selector token-compacts the result. Source-content selectors remain
unchanged. A refused complete-content reference expansion preserves the source
text.

The fingerprint lane computes structural results only and passes
`renderLimits: nil` / `None` to SubstrateML. Consolidation likewise skips
pipeline text rendering and renders its composition through the inline helper.
It snapshots `dutyLimits(for: handle).referenceExpansionLimits` /
`duty_limits(handle).reference_expansion_limits` once per sweep: both new-cluster
and fold-in regeneration use that value for each large-cluster constituent
rendering and the final combined rendering. Defrag re-enters that same sweep,
so changing the policy installed for the handle changes its regeneration too.
No consolidation or defrag entry-point parameter type changes; the Rust instant
parameter is named `now_ms` (R-309, below).

**Consolidation clock (R-309).** The Rust sweep takes its instant as epoch
milliseconds (`i64`): `consolidation_sweep` and `consolidation_sweep_report` on
`EstateCoordinator` take `now_ms` in the position `now` held, and
`defrag_vague_item` takes `now_ms` the same way. Defrag forwards that instant to
its expunge and to its sweep. The configuration durations `minimum_age_seconds`
and `recall_quiet_seconds` stay seconds: the sweep converts them to milliseconds
before it forms the age cutoff and the recall-quiet window. The age gate admits
`filed_at <= now_ms - minimum_age_seconds * 1000`; the recall gate excludes targets
with traces in `[now_ms - recall_quiet_seconds * 1000, now_ms]`, inclusive at both
ends. Recall bounds are formatted directly from these millisecond instants,
with no further scaling. The distillation-lane vectors the
sweep files take `now_ms` unchanged. Swift takes a `Date` and is unchanged. No
stored row is repaired by this contract.

## § MATRIXT_HOURLY: T-matrix population signal

`TemporalCausalitySignal` is wired as signal 7 in the default
standing-signal set.

### Standing-signal inventory update (§11.2)

The default standing-signal set is fourteen signals, more than §11.2 of the
architecture spec lists: six always-on signals and eight preference-gated
signals. There is no stored-distillation signal. The current
registration order (`registerDefaultStandingSignals` / `default_standing_signal_specs`) is:

| # | Signal name | Cadence | Estate preference | Purpose |
|---|------------|---------|-------------------|---------|
| 1 | dreaming-daemon | 86 400 s (nightly) | always on | NMF, eigenvalue, T-matrix cold-path |
| 2 | vector-similarity | 3 600 s (hourly) | always on | HNSW proximity clustering |
| 3 | contradiction-scout | 86 400 s (daily) | always on | Content-conflict pass: BM25 lexical candidates (corpus lane) + drawer-keyed Hamming kNN (lane 1) + ConflictCue screen → proposed contradicts tunnels |
| 4 | consolidation-sweep | 86 400 s (daily) | `consolidation` | One bounded consolidation sweep (`consolidationSweepReport` / `consolidation_sweep_report`) |
| 5 | anomaly-flag-sweep | 86 400 s (daily) | always on | Enqueues the anomaly-sweep duty (§ DUTY_LIFECYCLE); the duty worker scores only rooms touched since their last scoring, `anomaly_sweep_rooms` per batch, and sets/clears bit 26 (isAnomalous) via char-3-shingle Jaccard z-scores |
| 6 | span-encode | 30 s | always on | Index content spans and set spanIndexed (bit 27) after successful storage. The pending drawers are the store's own work-item query (`spanIndexDebtBatch` / `span_index_debt_batch`: active, non-empty, bit 27 clear, id order, filtered in storage), never a walk of every active drawer. One batch gathers the spans of every pending drawer it read (`encoder_batch` drawers) and encodes them in drawer-aligned groups of at most `encoder_batch` spans (a drawer with more spans goes alone; no drawer is split across groups), dealing the vectors back per drawer; a drawer whose spans fail is stamped alone (ADR-028 E1). A drawer whose encode fails with an error that does not end the lane stays owed (bit 27 clear). The lane stays live and the drawer is retried on the signal's cadence, under the back-off of § Calm scheduling. Both ports log each failure: a Swift OSLog warning, and in Rust a `mootx01 span encode: ...` stderr line. A drawer whose encode returns a vector count other than its span count is counted as a failure in both ports. Only `deadlineExceeded`/`DeadlineExceeded` and `modelDead`/`ModelDead` turn the lane off. When no encoder is registered the cycle first attempts activation (a model that arrived after the estate opened is picked up on the next cycle; a failed attempt is a clean skip). A dead lane (§ Span encoder activation, "Dead lane") is never re-activated by the cycle, in both ports: nothing is encoded and the debt stays owed until the estate is reopened. The one-shot `dream` finisher runs one bounded batch per pass. |
| 7 | fact-extraction | 3 600 s (hourly) | always on (registered on every estate; the fact-extraction gate refuses the duty's batches on an estate that has not opted in, § FACT_EXTRACTION_DUTY) | Bounded fact extraction over bit-28 debt; the default closure is inert until the extractor recipe is activated |
| 8 | contradiction-sweep | 86 400 s (daily) | `contradiction_sweep` | Tiered conflict-tunnel proposer (`proposeConflictTunnels` / `propose_conflict_tunnels`): files `contradicts` tunnels with lifecycle `.proposed` |
| 9 | maintenance-daemon | 21 600 s (6 h) | `maintenance` | Tombstone grace: `MaintenanceDaemon.triggerMaintenanceCycle(now:categories: [.tombstone])` / `run_cycle_scoped(…, tombstone)`; the closure returns `tombstoneCandidates` |
| 10 | decay-sweep | 86 400 s (daily) | `maintenance` | Quiet-row decay: the same call with `[.decay]`; returns `decayCandidates` |
| 11 | by-reference-validity | 604 800 s (weekly) | `maintenance` | By-reference drift: the same call with `[.byReference]`; returns `byReferenceDrifts` |
| 12 | temporal-causality-fold | 21 600 s (6 h) | `adaptive_recall` | T-matrix population pass (`runTemporalCausalityFold(_:now:)` / `run_temporal_causality_fold`) |
| 13 | training-daemon | 21 600 s (6 h) | `adaptive_recall` | Training-daemon tick (`runTrainingTick(_:now:)` / `run_training_tick`; the daemon's threshold gate decides whether to enrich) |
| 14 | end-of-day-tournament | 86 400 s (daily) | `adaptive_recall` | `GeniusLocusKit.endOfDayTournament(_:now:)` / `EstateCoordinator::end_of_day_tournament` (`Brain/GeniusLocusKit+endOfDayTournament.swift`, `brain/end_of_day_tournament.rs`, `coordinator/end_of_day_tournament.rs`): recall traces in `[now − 24h, now]` grouped by minute of `recalledAt`; in each group with two or more distinct UUID targets the first-listed drawer beats the rest (one `PreferenceObservation`); a `SubstrateML.BradleyTerryEstimator` seeded from the stored `recall_ratings` rows observes the batch and the resulting Bradley-Terry strengths are upserted into `recall_ratings` with `contests` carried forward; returns `TournamentReport(contests:ratedDrawers:)` |

A preference-gated signal is registered only when its estate preference is
on (absent = on for each of these preferences): the host reads the preference and hands
`registerDefaultStandingSignals` / `default_standing_signal_specs` the live
cycle closure only then; with no closure the signal does not exist on the
scheduler, so an opted-out estate carries no such signal at all. The
governor tick no longer pumps the maintenance daemon: the three
maintenance-family signals are the maintenance engine's only cadence.
`defaultStandingSignalNames` / `default_standing_signal_names` lists the six
always-on names; `preferenceGatedStandingSignalNames` /
`preference_gated_standing_signal_names` lists the eight gated names.
Status: the cadences in this table are not built in either port. The signals' default constants still carry
the earlier values: dreaming-daemon 604 800 s, vector-similarity 300 s, contradiction-scout,
contradiction-sweep and anomaly-flag-sweep 3 600 s, maintenance-daemon, temporal-causality-fold and
training-daemon 3 600 s, and fact-extraction 300 s (the `duties.fact_extraction_cadence_seconds` default in
MootProductIdentity is 300 too).

### Calm scheduling

Background work never competes with a client and never spins. These rules hold in both ports for every
standing signal, the governor tick, dreaming and every duty worker (ADR 0163).

- **Foreground and background.** A foreground call answers a client through the daemon: an MCP `tools/call`, over stdio or
  HTTP, or a CLI command that reaches the estate through the daemon's dispatcher. Protocol requests that touch no
  estate (`ping`, `initialize`, `tools/list`) are not foreground calls and hold no ticket. Only a foreground call holds the
  `ForegroundGate`, which is per process. `moot_dream` and `moot_reindex` are the exceptions: each is a duty run a client asked for, so
  neither holds a ticket. Everything else is background: the governor tick, the standing signals, dreaming and the duty
  workers, CorpusKit's encode and import drain loops included. Background work never takes the gate and does not
  count as foreground activity. GLK binds the `ForegroundGate`, as QueueKit's claim gate, on each CorpusKit engine
  and `Corpus` it builds for writing (CORPUSKIT_SPEC B-32), never on their PersistenceKit queue backend, so a CorpusKit drain loop
  claims nothing while the gate is held. A frozen engine gets no gate: it writes nothing. An engine or `Corpus` GLK
  builds with no queue mounted (the shared-content migration's engine) gets no gate either: it runs no drain loop,
  so it has nothing to gate. One that mounts a queue takes the gate (ADR 0194). A foreground call never awaits the
  encode drain barrier, which would wait on its own ticket, and never drains. `moot_palace_import` and
  `moot_vault_reconcile` apply write their drawers, queue their encode jobs and reply at once, in both ports (Bob,
  2026-12-23; ADR 0225). They queue through GeniusLocusKit's one enqueue-only entry, Swift
  `enqueueMissingDrawers(handle:among:now:)`, Rust `EstateCoordinator::enqueue_missing_drawers(handle, among,
  write_instant_millis)` (ADR 0227): it sweeps the drawers `among` names (every drawer when `among` is absent) for
  ones the Corpus has not indexed, queues their encode jobs in passes of at most `reindexMaxJobs`, rolls up the
  Merkle roots of the rooms and wings those drawers live in (the whole tree when `among` is absent), and returns a
  `MissingDrawersReport { enqueued, missing }` in both ports: `missing` is the size of the missing set the sweep found
  (drawers with content, no index state and no live encode job at sweep time) and `enqueued` is the jobs the passes
  queued, lower than `missing` when a concurrent sweep or the encode worker covered drawers between the sweep and a
  pass. Callers read `enqueued` for what this call queued (ADR 0299). A multi-pass enqueue holds the coordinator for one pass at a time (in Rust, a caller that drops its
  lock between passes drives `plan_missing_drawers`, `enqueue_missing_pass` and `finish_missing_drawers`). A close or
  reopen between passes ends it with `estateNotOpen` / `EstateNotOpen` and no further pass. The rollup runs once, at
  the end; the passes and the scope are the same as for one uninterrupted call, and so is the total when no concurrent
  sweep or encode worker covers drawers between passes. It never awaits the
  barrier, never drains, never retrains and writes no reindex-complete marker. A
  never-opened or closing handle throws `estateNotOpen`; an open estate with no Corpus, or nothing missing, returns
  both counts 0 and rolls up nothing. No caller outside
  GeniusLocusKit takes CorpusKit's engine to queue drawer encode jobs itself. Batch capture (`captureBatch` /
  `capture_batch`) queues nothing, so an import that files through it queues through this entry after its last
  batch. AriaMcpKit's bounded derived-signal tail (wing lexicon and LSA) runs before the reply: it encodes nothing.
  The gated workers encode the queued jobs in the background. Their progress shows as the estate's pending count in
  the encode lane (`span_encode`) of `moot_drain_status`, estate-wide and not per import; `moot_rebuild_status`
  reports the basis retrain, not these jobs (ADR 0299).
  `reindexMissing` takes no `drain:` argument. Status: Swift `moot_vault_reconcile` apply, through VaultKit's
  `importNotes` (the in-reply tail), still drains before it replies, and Rust VaultKit's in-reply vault tails
  (`ImportTail::InReply`) encode the owed fact vectors before they reply (ADR 0229 moves both after the reply).
  A caller holding no ticket (`moot_reindex`, `reindexMissingDeferred`,
  `mootx01 drain`, a launched import such as `moot_vault_import`, and the Rust background drawer pass) awaits the
  barrier: the gated worker drains each pass, a pass ends after `reindexStallWindow` without progress, and a small
  delta awaits the barrier within `drainWaitBudget`. So that drain gives way while any client's ticket holds the gate.
  No caller, holding a ticket or not, keeps a drain loop of its own. Status: CorpusKit's drain loops are ungated
  on develop. A duty drain, `moot_dream`'s
  included, gives way while the gate is held. It checks the gate before each batch and, inside a batch, at its safe
  points:
  - span-encode before each drawer-aligned encode group and between drawers of the per-drawer fallback, committing
    only drawers whose every span is encoded;
  - every duty that loops over rooms or wings (chest re-bin, room topics, wing lexicon) before each room or wing,
    the first included;
  - the root rebuild before each chest and each room;
  - the census walks over rooms, wings and sources, and the anomaly sweep's audit fold and first listing;
  - the retired-fact sweep at its own check, and fact encoding before each encode group and each write chunk of
    eight facts (ADR 0255).

  What it did not pay stays owed, its job stays queued (released, never replied; § Duties run through QueueKit), its
  census count stays dirty, and its log line gives the reason `gave way`; span-encode logs `N owed, gave way`, where
  `N` counts the drawers it did not reach, failures excluded. Writes completed before the stop stand. This holds for
  every duty kind, the root rebuild included: a root rebuild that gives way keeps the roots it wrote, its job
  queued and `merkle_rollup_pending` at `1`. A batch that finds the gate held before its first unit pays nothing that
  pass, and a finisher such as `mootx01 drain` runs its next duty pass. Upgrade's offline preparation rebuilds pending
  roots without the gate. Status: the safe-point checks inside a batch are built on GeniusLocusKit's root-rebuild
  squash and are not yet on develop. Recall and fact search have a background
  entry, `recallKGFactsBackground` / `recall_kg_facts_background`; the client form is a gate ticket around it.
- **Change-gated queues.** A signal or worker that builds a work queue queues nothing when the estate has not changed
  since its last run. The clock alone never queues new work on an unchanged estate; a back-off retry of debt already owed (below) is
  not new work. A change is an advance of the census
  audit cursor or of the estate's persisted change counter, which every fact publish bumps (a fact publish writes no
  audit entry). The scans (vector-similarity, contradiction-scout, contradiction-sweep, temporal-causality-fold,
  training-daemon and maintenance-daemon) build no work queue: they run on their cadence alone.
- **Back-off on no progress.** A pass that pays nothing doubles its wait, up to 1 hour, and returns to its base
  cadence after a write or an encoder registration. No pass repeats at its base cadence while it pays nothing.
  Two endings are not "pays nothing": a pass that gives way to a foreground call, whether or not it paid first, and a
  root rebuild thrown away because a rollup landed while it ran. Neither settles the duty's calm entry nor changes the
  wait; the job stays queued and the duty runs again at the next idle start.
  Under steady ingest `merkle_rollup_pending` can therefore stay `1` and the roots stale until the estate goes
  quiet; `mootx01 drain` and `mootx01 upgrade` finish the rebuild on demand.
- **Idle start.** A duty batch starts only when no foreground call has run for 30 seconds. A batch that has waited
  10 minutes starts at the next moment no foreground call is in flight; no batch starts during one.
- **Counts from the census.** A debt count answers from the duty census (§ DUTY_LIFECYCLE, The census) and is counted again only
  when its duty is dirty. The governor tick and the workers rescan no rooms to learn that nothing changed. The root
  rebuild is the one exception: its debt is the `merkle_rollup_pending` meta, read fresh on every count (one meta
  read), because the encode rider writes that meta on the drain thread, which cannot reach the census. While the gate
  is held, a count that has passed its prerequisite check returns the held count (the last count, else the last
  reading, else 0), the root rebuild's included, and records no reading. A count walk the gate stops keeps no partial
  scope list and leaves its duty dirty. The public debt reads (`latticeScoreOwedCount` / `lattice_score_owed_count`,
  `factExtractionWorkStatus` / `fact_extraction_work_status`) answer the full debt whatever the gate.
- **Owed and payable.** Every gate reads payable debt. A duty's log line prints its owed count and, when payable is
  below owed, the reason in the same words in both ports (for example `13961 owed, lane off: no encoder`), or
  `, N payable` when the stop carries no reason. The dream
  gate reads the dreaming queue depth.
- **The public debt read and gate.** A host program reads a duty's debt through `dutyDebtStatus(_:in:now:)` /
  `EstateCoordinator::duty_debt_status(handle, kind, now_millis)`, which returns `DutyDebtStatus`: owed is the census
  count above; payable is 0, with the stop reason `no encoder`, while the span-encode lane is off, the
  wing lexicon's owed less its held refusals, and owed for every other duty. A host program's own client lanes hold
  the kit's one `ForegroundGate` (Swift `GeniusLocusKit.foregroundGate`, Rust `EstateCoordinator::foreground_gate()`,
  whose clones share one state): a call enters at its start and leaves with the instant it ended, and the gate keeps
  the latest such instant as its last-left time, which idle start reads. A leave with no instant (Swift `leave()`, a
  Rust ticket dropped) ends the call and leaves the last-left time as it was.
- **Duty phases.** A duty batch is claimed, run and committed (`claim_duty`, `run`, `commit`). No model call runs
  under the coordinator. Apart from the run-time writers named below, every drawer-level row write (span row, bit-27
  mark, subject) happens at commit, and commit
  reads the drawer again first, so a drawer tombstoned during the run receives none of them. Lattice score has a
  model phase, its scorer: the run scores, and its derivation rows are drawer-level writes at commit. A scorer error
  fails the run and writes no score rows; the one write left is the failing item's provider-upgrade ticket, finished
  as rejected. A score that does not match its request (source revision, catalog, package, provider recipe or
  policy profile) is a scorer error: the run checks it right after the score, before the next source is scored.
  Status: in GeniusLocusKit's duty-model-phases change both ports still make that check at commit, so items before
  the mismatch are written; moving it into the run is GeniusLocusKit's (ADR 0276). Facts backfill's `ssc_facts` is a drawer-level write at commit too. Status: Swift writes lattice score
  rows and `ssc_facts` during the run; moving both writes to commit is GeniusLocusKit's (ADR 0268). A run that fails
  commits nothing for its batch. Five duty kinds write derived rows during their run, one step at a time, each
  through its own kit's call and with no model call: the root rebuild (each root it computes is written on its own,
  and its commit clears the `merkle_rollup_pending` meta), room topics (CorpusKit's room-topic build, one room per
  step), wing lexicon (CorpusKit's wing-lexicon rebuild, one wing per step), chest re-bin (LocusKit's room re-bin,
  one room per step) and anomaly scoring (its roster rows and flags). Two of them write drawer-level rows during the
  run: chest re-bin's moves and anomaly scoring's bit-26 anomalous flag. The commit-time re-read does not apply to
  them; like the other run-time rows they are derived, as below. Rows a step has written stand when a later
  step fails or the batch gives way. A failing step writes only what its kit call commits: nothing for room topics
  and wing lexicon, whose build is one transaction, and the moves already applied for chest re-bin. A failed run's
  commit does not run: its claimed jobs complete with concerns (a failed duty batch, below) and its duty stays dirty,
  so the census enqueues it again at its next pass under the no-progress back-off (ADR 0268). These rows are derived: a change made while
  the run is in progress advances the census, and the next pass rebuilds them. A host's duty worker holds the
  coordinator for one step at a time, never across a whole batch: the claim, each step of the run between two safe
  points (one room, wing, chest, encode group or census page, as listed under the give-way above) and the commit each
  take it and release it. In Rust the worker takes the `Arc<Mutex<EstateCoordinator>>` lock per step; Swift's actor
  already yields at each `await`. So a foreground call waits on a duty for at most one step, and the gate check at
  the next safe point makes the batch give way. In Rust every kind with a model phase runs it in `DutyWork::run`
  with the coordinator released, and `commit_duty` writes each outcome under the coordinator; the run-time writers
  (anomaly scoring, room topics, wing lexicon, chest re-bin) write their rows in that run, beside the root rebuild.
  Status: on develop the Rust host worker takes the claim, the run and the commit in separate lock scopes, but only
  span-encode, fact extraction, subject backfill, retrain-basis and the root rebuild run in `DutyWork::run`; facts
  backfill, wing lexicon, room topics, chest re-bin, the anomaly sweep, lattice score, and fact extraction when no
  batch was prepared still run their whole batch inside `commit_duty`, under the lock. They move with
  GeniusLocusKit's duty-model-phases change (ADR 0238, ADR 0276).
- **Duties run through QueueKit.** Every duty batch is a QueueKit job on the estate's duty stream, not a marker.
  The duty worker claims it through a drain gated by QueueKit's claim gate (QUEUEKIT_SPEC B-11), which the program
  binds to the `ForegroundGate`, so no batch is claimed while a foreground call holds the gate. The batch's progress
  is kept in QueueKit's checkpoint store under the job's id. When the batch gives way at a safe point, it commits
  what is fully done, writes its checkpoint and releases the job (QUEUEKIT_SPEC B-12); it never replies to a job it
  did not finish. A finished batch replies done. The next claim goes on from the checkpoint. Foreground calls never
  enter the queue. Status: not built; today each duty queues a marker job and runs its batch directly. On a give-way
  today only the retrain-basis job is released unpaid. Every other duty replies its job done. A span-encode
  give-way, and any other give-way after progress, sends a fresh job at once, past the calm and debt checks. A
  give-way with no progress leaves the debt owed, and the resident's next owed-duty step queues it. The retrain-basis
  duty never queues itself again.
- **Workers with no signal.** Chest-rebin, room-topics, wing-lexicon, lattice-score and subject-backfill run on
  their workers' 300-second cadence under these rules; `duties.fact_extraction_cadence_seconds` (MootProductIdentity)
  sets the fact-extraction worker's period only.
- **Contradiction-scout lookback.** The scout screens the drawers filed since its previous fire, when the host has that
  time, and otherwise those filed in the last cadence (86,400 seconds), so every drawer is screened once against
  all its neighbours, a late fire included. Container centroids have no cadence and never run at open:
  the span-encode duty settles them in the background, from its short batch, once the drawer span debt is zero.
- **Dreaming.** On the resident, the dreaming-daemon row is the nightly REM pass; the REM-ALPHA timer
  (NEURONKIT_SPEC § 12) drains the co-recall queue every 300 seconds.
- **Root rebuild at a serve open.** An estate whose `merkle_rollup_pending` meta is `1` (a process stopped in the
  middle of a rollup burst) needs every room, wing and estate root computed again. A serve open never does this
  before it answers: the serve listens first, and the rebuild runs as a background duty under these rules, giving
  way while the gate is held. The duty is `DutyKind.rootRebuild` / `DutyKind::RootRebuild` (wire name
  `root-rebuild`); its debt is 1 while the meta is `1` and 0 otherwise. It runs only on an open that installed the
  encode rider (the room rollup; an estate with a registered Corpus), the only opens that roll rooms up. Until it ends the meta stays `1` and the
  roots are stale; a process stopped during the rebuild leaves the meta at `1`, and the next open starts the
  rebuild again. The duty checks the gate before each chest and each room; a pass the gate stops keeps the roots it
  wrote, leaves the meta at `1`, pays nothing and takes no back-off, and the rest stays owed for the next queue
  step. `mootx01 drain` pays it (§ DUTY_LIFECYCLE, the finisher), and the maintenance open of
  `mootx01 upgrade` runs the rebuild in line, without the gate, before it returns (ARIA_MCP_SPEC § 6.6).

(Table rows are ordered as `registerDefaultStandingSignals` registers them;
the # column is registration order, not the historical signal number.)
`TemporalCausalitySignal` is registered through `spec(foldCycle:)` only when
the host passes `foldCycle:`; there is no default registration for it.
`ContradictionScoutSignal` is wired live by the resident
daemon via `huntCycle:` around `GeniusLocusKit.huntContradictions` (see
`Brain/GeniusLocusKit+huntContradictions.swift`: BM25 lexical candidate mining on the
corpus lane (drawer-keyed Hamming kNN on lane 1), SubstrateML
`ConflictCue` screen, strong cues captured as `contradicts` tunnels with
lifecycle `.proposed` / originClass `.derived`, borderline pairs returned
for BYOAI adjudication, durable dedup against every existing contradicts
tunnel including withdrawn ones). `AnomalySweepSignal` (signal 5, P3a) is
wired via its live `spec(anomalyCycle:)` factory; the resident's `anomalyCycle`
closure enqueues the `anomalySweep` duty and returns 0, so the daily fire
costs the tick nothing and the scoring runs on the duty worker (see
§ DUTY_LIFECYCLE, anomaly sweep). `kit.anomalyFlagSweep(handle:threshold:now:)`
remains the whole-estate form for tests and operator tooling. The no-op `defaultSpec()`
is appropriate for `registerDefaultStandingSignals` when no live sweep context
is yet available; production callers re-register with the live factory at daemon
wiring time. Both Swift and Rust ports
have a tested sweep implementation.

### Cadence decision

Cookbook §6.4 specified a weekly T-matrix update on the dreaming daemon pass.
This was superseded: Matrix T is a standing signal on a
21,600-second (6 h) cadence, independent of the slower dreaming work. It reads the audit
stream off the capture hot path and takes temporal relationships from `eventTime`,
while HLC remains the fold order.

### MatrixTier additions

`MatrixTier` gained:
- `temporalWatermarkHLC: HLC`: HLC of the last audit entry processed by
  `rebuildTemporal`. Current persistence uses three lossless integer columns
  in `matrix_generations` (see MATRIX_RECORDS); historical snapshots are retired.
- `rebuildTemporal(from: UnifiedAuditLog) -> MatrixTier`: static method that
  calls `TemporalCausalityFold.fold` (SubstrateML) at the GeniusLocusKit
  boundary and applies deltas via `applyTemporalEvent`. Separate from
  `rebuild(from:)` because T crosses pairs of rows, not individual rows.

`lagBucket(forMinutes:)` on MatrixTier now delegates to
`TemporalCausalityFold.lagBucket(forMinutes:)` so the canonical bucket
function lives in SubstrateML (the single authoritative definition for conformance vectors).

### Package dependency

GeniusLocusKit/Package.swift gained a dependency on SubstrateML to access
`TemporalCausalityFold`. Layering is correct: GeniusLocusKit (composition) →
SubstrateML (algorithms). Justified by
the temporal-matrix cadence.

## § RAG_WIRING: RAG and vector seams

Both seams are wired in Swift and Rust.

### ExternalCorpus hybrid recall

`ExternalCorpus.hybridRecall(via: CorpusContentEngine, limit: Int = 10,
now: Date) async throws -> [[CorpusContentHit]]` routes recall through the
estate's CorpusKit `CorpusContentEngine`. Each external entry's content is
used as the query to `corpus.recall(entry.content, limit:, now:)`, which
fuses BM25 keyword hits and binary-vector kNN hits on the default signal via
Reciprocal Rank Fusion and aggregates them to canonical content IDs. The
result is one `[CorpusContentHit]` list per entry, index-aligned with the
entries; an entry whose content is empty after trimming whitespace yields an
empty list. Each hit is keyed by canonical content ID (the GLK `Drawer.id`)
and carries its fused `score` with optional `keywordScore` and
`vectorScore`. `ScoredChunk` is not part of this GLK path. The Rust twin is
`ExternalCorpus::hybrid_recall(&self, corpus: &CorpusContentEngine,
limit: usize, _now_millis: i64) -> CorpusKitResult<Vec<Vec<CorpusContentHit>>>`,
which calls `corpus.recall(&entry.content, limit)`; the Rust content engine's
recall takes no clock, so the `now_millis` argument is unused.

The existing `asRecallFrames()` method is preserved for the
LocusKit-only content-match path used by `verifyMigration` (estate
existence checking, not hybrid retrieval).

**Corpus construction:** GLK constructs one `LocusDrawerCorpusContentSource`
adapter over the open LocusKit Estate and injects it into CorpusKit's attached
constructor with `.wholeContent`. The storage supplied to CorpusKit contains
only derived retrieval state; it does not contain another copy of Drawer
content. `CorpusEnsemble.defaultEnsemble()` in Swift and `default_ensemble()`
in Rust return random indexing in every build. Its fingerprints serve
dreaming and consolidation. The span encoder supplies the learned rerank stage.

**Embedding-provider selection:** `wireSubstores` reads `embedding_provider`
at wire time. The value `encoder` selects the registered span encoder in both
ports. The retired record-vector providers (NMF, PPMI and FDC) are not
selectable: on the aggregate evaluation corpus the combined whole-record arm
scored 0.311 nDCG@10 against 0.432 with its vector column excluded, at a
higher storage cost than the span index. The tested platform span encoders
did not improve the lexical baseline; the platform embedding adapters stay
behind the `AppleEncoders` package trait.

**Span encoder activation order:** when the key is `"encoder"`, the
ensemble is returned unchanged and the encoder is activated by
`wireSubstores` only after the Corpus and, on a GLK estate, the shared
VectorStore are registered. `activateSpanEncoder` installs the rerank stage
against that store; activating earlier would register the duty-side encoder
and silently leave recall lexical-only. Rust `EstateCoordinator` (`coordinator/wire_substores_mode.rs`) orders
`register_vector_store` → `wire_corpus_on_encoded` →
`apply_provisioned_embedding_provider` for the same reason.

**Registry seeding at open (3.2.0):** `activateSpanEncoder` /
`activate_span_encoder` seeds the bundled encoder (`EncoderModelSeed`,
`arctic-embed-s-w60`) as the active `encoder_models` row before it reads the
registry, whenever the manifest names the encoder and the registry holds no
active row. A freshly provisioned or served estate is therefore
encoder-active from its first open; the span rows themselves stay with the
span-encode standing signal and drain in the background, so the open stays
fast. An estate that already carries an active row keeps it (a later
audition winner is a row swap, never a reseed). A seed failure is logged
and activation reads the registry as it stands. Upgrade keeps schema
migration and `--backfill-only`; its backfill builds the same row through
the same seam over a closed estate. Ruling 2026-09-04: upgrade never
creates content; seeding belongs to provision and serve.

**One encoder, no substitute (4.22.0):** the span encoder is built only
from the recorded active `encoder_models` row, read strictly
(`activeEncoderModelRecord` / `active_encoder_model_record`). The rules,
both ports:

- No active row, or a record that cannot be read (a storage that is not
  open included): the estate's encoder lane is OFF. No span encoder is
  registered, the model resolver is asked for no model, and nothing is
  written under any model id, the floor model included. Drawers keep bit 27
  and facts keep bit 14 clear: the debt stays owed until an active encoder
  is recorded.
- Seeding happens only at a writable open (provision and serve:
  `activateSpanEncoder(for:seedIfAbsent: true)` /
  `activate_span_encoder(handle, true)` from `wireSubstores`). A frozen or
  read-preserving open passes `false`.
- Activation is retried only at open and when the host installs, while an
  estate is open, a span encoder maker (`installSpanEncoderMaker` /
  `install_span_encoder_maker`) or a model-directory resolver
  (`setModelDirectoryResolver` / `set_model_directory_resolver`). It is
  never retried on a timer, and never by the span-encode duty or the
  fact-vector pass on their own cycle. The install retries activation on
  every open estate whose span lane is off for want of an encoder and is not
  dead, always with `seedIfAbsent` / `seed_if_absent` false: a retry reads
  the record as it stands and never creates one. These two installs are the
  only in-process events that change what activation finds. GeniusLocusKit
  watches neither the model folders nor the `encoder_models` table, and
  nothing polls. A model that another process places is picked up at the
  next open. The install and upgrade model step runs while the agent hold has
  the daemon stopped, before the services restart (INSTALLER_INTERFACE § The
  install routine, steps 2 and 6; MOOTX01_CLI_SPEC § Agent hold), so the
  restarted serve's open activates. With no agent hold (`--no-restart`, or
  Rust without per-user systemd) a running serve keeps its lane off until its
  next open, as it keeps running the image it started with (ADR 0245).
- The lane-off reason is logged once per handle per open (OSLog
  `GeniusLocusKit` / stderr `mootx01 encoder:`), not on every retry; a
  close clears it so the next open logs again.
- The `span_encode` and `facts.vectors` drain lanes report the lane as off
  (see § Drain lane `facts.vectors`).
- Dead lane (both ports). CorpusKit
  `EncoderError.deadlineExceeded` (a Core AI prediction overran its 30 s
  bound; a load and an entrypoint lookup are never timed, ADR 0086, so a
  load ends on its answer or its error) or `.modelDead` (the loaded model is
  marked dead, final for that model), classified by case, never text, turns
  the lane off for the rest of the open. `modelDead` counts from the load at
  activation, the bulk lanes' own load, or any encode by the recall rerank
  stage, the span-encode duty, the fact-vector pass, inline fact filing or
  `factsNearest`; `deadlineExceeded` only from an encode. The registered encoder is replaced by a dead-lane marker
  that refuses every encode with `modelDead`, the span rerank stage is
  unregistered (recall runs lexical-only), the bulk lanes' encoder is
  dropped, and one log line names the model and the cause. Turning the lane
  off raises nothing. The call that met the error throws it only where that
  call already propagates encoder errors (`factsNearest`); recall, the duty,
  the fact-vector pass and inline filing carry on as before (lexical-only,
  debt owed). Every later call sees the lane off. No load is attempted again
  until the estate is closed and
  reopened: a load that never returned still holds the device, and the next
  open's factory load is a new live model (CORPUSKIT_SPEC § 12.2, S-633).
  The duty and the fact-vector pass do not retry activation for a dead lane;
  drawers and facts stay owed. While dead, `factsNearest` with a text probe
  returns `[]`, `encoderPlacements` has no `span` reports, and the drain
  detail reads `encoder off: <cause>`. Any other load failure leaves no
  encoder registered, with one log line; activation is tried again only at
  the points the retry rule above names (the next open, a span encoder maker
  or model-directory resolver installed), never by the duty or the
  fact-vector pass on their own cycle (ADR 0210).
  The cause is `encode deadline exceeded (<text>)` or `<step> model dead
  (<text>)`, the model-dead step being `load`, `bulk lane load` or `encode`;
  both ports write the same text. Swift holds the dead state on the kit for the open
  and watches each encoder through a closure back into the kit. Rust holds
  it in a per-open lane slot that the watched encoder and the coordinator
  share, so a reopen gets a fresh slot; `registered_span_encoder` returns a
  `DeadSpanEncoderLane` marker while the lane is dead. A span-encoder watch
  belongs to the lane of the open that made it: watching an encoder that
  already is this open's watch returns it unchanged, and a watch made for an
  earlier open or another estate is watched again for this one (both ports).

**Default provisioning (2.25.0):** the span encoder is the default recall
stage. The two paths that bring an estate to the current format write
`embedding_provider = "encoder"` when the manifest names no provider:
`provision` (and every product create path) right after the open and before
`wireSubstores`, so the first open activates the encoder; and the
`mootx01 upgrade` span-encode step, so a migrated CE 1.0.x estate activates on
its next open. A named provider (the encoder or any other id) is never
overwritten, and a serve-time open of an existing estate never writes the
key, so an operator who cleared it keeps a lexical-only estate. Both ports:
`provisionDefaultEncoderIfAbsent(for:)` / `provision_default_encoder_if_absent`.

**Absent-key guarantee:** if the estate has no `embedding_provider` key
(or the value is nil/empty), the ensemble is byte-identical to the
pre-1.44.0 default. No migration required; no side effects.

**Unknown-ID fallback:** if the stored model ID is not in the
recognized set, an `OSLog.warning` is emitted (message includes the
unrecognised ID and estate UUID) and the ensemble is returned unchanged.
This prevents a silently-ignored selection from mislabeling benchmark arms.

**Port contract:** both ports activate the registered encoder. A provider
identity that is unavailable leaves the configured ensemble unchanged and
records the absence. The sanctioned divergence is the pair of Apple-platform
providers `apple-nl-v1` and `neural-embed-v1` (`embedding_provider` manifest
key, read at wire time). Swift selects either id only when built with the
`AppleEncoders` package trait (off by default; Swift define `APPLE_ENCODERS`)
on a platform with NaturalLanguage, and then appends its provider to the
ensemble; on any other build or platform it logs the id and leaves the
ensemble unchanged. Rust selects only the registered encoder: for either Apple
id, and for any other non-empty id, it records provenance to stderr and
selects nothing, because NaturalLanguage is unavailable on the Linux and
Windows targets. Rust never modifies the ensemble for those ids.

**Import domain:** `ExternalCorpus.swift` imports `CorpusKit`. RAG
retrieval always routes through CorpusKit per the kit-roles doctrine.

### Encoder compute units and lanes (4.50.0)

Every encoder serves one of two lanes (`EncoderLane`: `recall`, `bulk`),
and each lane loads on the compute unit the estate's settings name, an
operator opt-out from the Neural Engine. The units are not manifest
preferences (§ Estate preferences): they are the `encoder` section of the
estate settings `config.json`.

| `config.json` key | lane | values | default |
|---|---|---|---|
| `encoder.compute_unit` | recall: query encoding in every recall, the applied rerank's pair scoring, inline fact vectors at filing | `neural-engine`, `gpu`, `cpu` | `neural-engine` |
| `encoder.bulk_compute_unit` | bulk: the span-encode duty (span and fact vectors), the fact-vector pass (`encodeOwedFactVectors` / `encode_owed_fact_vector_page`), the `upgrade --backfill-only` span encoder, whole-pool cross scoring under the developer signal log | `neural-engine`, `gpu`, `cpu` | `neural-engine` |

`EncoderComputeUnits.read(settingsDirectory:)` / `parse(configData:)`
(Rust `EncoderComputeUnits::read(settings_dir)` / `parse(bytes)`) read them
through the fact-extraction settings' well-formed check: the file must be
well formed (`FactJSONKeys.wellFormed` / `json_is_well_formed`), parse,
repeat no key (`FactJSONKeys.hasDuplicate` / `json_has_duplicate_keys`) and
be an object; `encoder` must be an object; each key is a string naming a
unit. A missing file, section or key is the default
(`EncoderComputeUnits.default` / `DEFAULT`). A refusal names the key, with
the same text in both ports: `encoder configuration is unreadable`,
`encoder configuration must be an object`, `encoder configuration repeats a
key`, `encoder.<key> must be neural-engine, gpu or cpu`. The settings
directory is the estate's own directory for a transient estate and the
product configuration directory for a registered one. The product installs
the units before the estate opens (`setEncoderComputeUnits(_:)` /
`set_encoder_compute_units`; Swift `EncoderSettings.install(on:settingsDirectory:)`
in `serve`, `drain`, `dream` and the community daemon, Rust
`runtime::encoder_compute_units_for(record)` through
`EstateOpening::for_record`); a refused setting keeps both lanes on the
engine and prints `mootx01 encoder: <reason>; both lanes stay on
neural-engine` on stderr. `serve --in-memory` reads the active record's settings directory in both ports. Every opening constructor that serves an estate (in-memory, SQLite, PostgreSQL) installs the process admission ledger before the open in both ports, so each encoder program, the bulk lanes' own included, is charged before it loads. Encoders built afterwards load on those units;
a unit the runtime cannot honour falls back in the order neural-engine,
gpu, cpu and is reported (CORPUSKIT_SPEC § 12.2, § 12.5a).

**Where the lanes' models run (ADR 0157).** GeniusLocusKit holds no model.
It builds each lane's span encoder and pair scorer through the maker the
product installs, and through CorpusKitProviders' factories when none is
installed. A product process with a `mootai` child (`mootx01`,
`mootx01-daemon`, both ports) installs one that builds CorpusKitProviders'
encoder and scorer over that child (CORPUSKIT_SPEC § 12.4), so every lane
encodes and scores in a `mootai` child
(MODELRUNTIMEKIT_SPEC § The mootai child, The product's encoders), whose
model the install compiles in `mootai`. A lane's unit is the unit its model's
child starts at. Lanes on one unit share one child, as they share one
encoder, and a bulk lane on another unit has its own child of the same
model. The lane's unit stays an opt-out there: the child never places the
model above it, and after an idle exit the model starts on it again
(ADR 0158). The child moves the model between units, so such an encoder's
placement is the child's load state for it, and its engine re-attempt does
nothing. Its failures are the `EncoderError`s CorpusKit's client maps the
child's answers to, and none of them makes the lane dead (§ Span encoder
activation, "Dead lane"): the child, not this process, holds the model. A
product process with no `mootai` child registers no span encoder that
session, with one log line, as for any other load failure; activation is
tried again only at the points § Span encoder activation names. A product that links the kits and has no child (an iOS
app) builds its encoders in process. Status: no product installs a maker
yet. `mootx01` and `mootx01-daemon` build every lane's encoder and scorer in
process through CorpusKitProviders' factories, outside any compile-ahead
capture, so a Swift lane skips its Neural Engine and GPU rungs on every load
(`compiled entry missing; not compiled at use`) and runs on the CPU, and its
engine re-attempt answers `stayed`.

The recall encoder (the registered span encoder) is built on
`compute_unit`. `spanEncoder(for:lane:now:)` / `span_encoder_for_lane` returns
it to the bulk lanes while the two units match, so one program serves both.
When they differ, the bulk lanes get their own encoder of the same model on
`bulk_compute_unit`, built on the first bulk request (a concurrent Swift
request awaits the same load) and held until close, as the bulk cross
scorer is: an idle lane keeps it, because every Core AI load leaves its
payload and an engine thread behind in the process, so a reload per idle
point costs more than one held copy (ADR 0210). Close drops it; a lane
still running keeps its reference until it returns. A failed bulk load is
logged once and recorded with a retry time: a bulk request before that
time gets `nil` / `None` without a load attempt, and the first one after
it tries again. The wait starts at 30 seconds, doubles with each
consecutive failure and is capped at 30 minutes, the cross encoder's
values (CROSSENCODER_SPEC § Load failure, "The three timing values"),
read from the same named constants; a successful bulk load or a close
clears it. `nil` / `None` too when no recall encoder is registered.
Status: built in both ports in GeniusLocusKit's glk-span-encoder-failed-load
(dc361eb4f9), not yet on develop, where both ports still release the bulk
encoder at each idle point and retry a failed bulk load on the next cycle. A lane-fatal
error from the bulk lanes' own load or their encodings makes the lane dead
(§ Span encoder activation, "Dead lane"), in both ports. In Swift every
request that joins the bulk load waits until the in-flight load ends, with
no time bound; a failed load gives no encoder (`nil`); no overrun makes the
lane dead,
and a cancelled waiter gets `nil` and changes nothing. Rust's bulk load is synchronous, so its callers wait on the
load itself. `nil` / `None` while the lane is dead. The cross encoder
follows the same rule through `pairScorer(profile:for:lane:)` /
`pair_scorer_for(handle, profile, lane)` (CROSSENCODER_SPEC § 5.9); its
bulk scorer is held until close, because the whole-pool scoring lane is a
developer-log run of many recalls with no queue to release at.

Placement report. `encoderPlacements(for:)` / `encoder_placements` returns
one `EncoderPlacementReport` per encoder kind (`span`, then `cross`) and
lane (`recall`, then `bulk`), each with its `requestedUnit` /
`requested_unit` (the lane's setting), the `unit` it runs on
(`neural-engine`, `gpu`, `cpu` or `not-loaded`) and the fallback reason
when one is recorded. A bulk lane that shares the recall encoder reports
the recall encoder's placement; a bulk lane with its own encoder reports
it, or `not-loaded` while none is held. The read never loads a model. The
serve prints one stderr line per report after encoder activation,
`mootx01 encoder: estate <uuid> <model-id> <kind> <lane> on <unit>[/<provider>]`.
The `/<provider>` suffix appears only when the encoder's seam reports the
provider it runs on: today the Rust ONNX Runtime seams report `directml`,
`coreml` or `cpu`, and no Swift seam reports one (ADR 0061). The line
continues with ` (requested <unit>)` when the unit differs from the requested
one and ` (fallback: <reason>)` when a reason is recorded. Both ports follow
this one rule, so the line is byte-identical wherever their seams report alike.
`moot_estate_status` carries the list as `encoders` (ARIA_MCP INTERFACE
5.30.0), with no provider.

### VectorSimilaritySignal real SynapseKit queries

`VectorSimilaritySignal.spec(vectorStore:modelID:proximityThreshold:probeLimit:corpus:corpusIndexState:edgeChecker:)`
produces the production signal spec. The emit closure captures the
`VectorStore`, the estate's `Corpus` when registered, and the Corpus index
state when supplied. Supplied index state filters CorpusKit-tombstoned
probes and neighbours; absent state filters nothing. On each five-minute fire:

1. Calls `VectorStore.recentItemIDs(limit: probeLimit)` (default 50) to
   sample the most recently filed candidate item IDs (newest-first: new
   captures are what need association screening; the earlier
   ascending-item_id enumeration was a static UUID-ordered window new
   content rarely entered on a large estate).
   **One-sided probe window:** probes are recency-sampled while neighbors
   are searched across the whole estate. Two dormant old items will never
   pair unless one was probed while recent. This is the documented
   limitation the `probeLimit` / `probe_limit` parameter exists to
   relieve: callers such as the dream associate step and benchmark
   protocol v2 can widen the window when a full-estate sweep is warranted.
2. Lane 1: Drawer-keyed rows: for each candidate, retrieves its engram
   via `VectorStore.getVector(itemID:modelID:)` under the caller's
   `modelID` and calls `VectorStore.findNearest(probe:modelID:limit:5)`
   to find nearby rows.
3. Lane 2: Corpus-derived rows (when `corpus` is supplied): the same probe is
   mined under CorpusKit's model IDs. Those rows are already keyed by
   `Drawer.id`; no `sourceIDs(forChunkIDs:)` map, chunk-owner join, or
   same-Drawer passage collapse exists in GLK 1.1.
4. Lane 3: Chest-mates (ADR-027 D2), only while the estate preference
   `chest_contradiction_candidates` reads `on` (default `off`): each probe
   drawer is paired with every live drawer of its own container (its chest,
   or the room when the room holds it directly; LocusKit
   `drawersIn(containerNodeId:)`). Bounded at 500 pairs per probe by the
   chest capacity; the canonical-pair deduplication and the tiered search's
   caps apply after it unchanged. Off, the pass is byte-for-byte lanes 1 and
   2.
4. Deduplicates pairs across both lanes on Drawer-pair keys and emits one
   `AssociateFrame` per pair whose Hamming distance ≤
   `proximityThreshold` (default 64 = 25% of 256 bits).
   Weight = 1 − distance / 256. Every emitted frame carries drawer ids:
   the `associate` verb rejects anything else (`drawerNotFound`).
5. Always emits a scan-summary `DiagnosticReport` with the candidate
   pair count.

The sentinel-only `defaultSpec()` factory is removed. The production
factory requires an injected `VectorStore` and `modelID`.

`GeniusLocusKit.registerDefaultStandingSignals(in:vectorStore:
modelID:now:)` forwards the VectorStore, the estate's registered Corpus
(`corpusKits[handle]`) and its index state (`corpusIndexStates[handle]`)
to `VectorSimilaritySignal.spec` (Brain/Signals/GeniusLocusKit+registerDefaultStandingSignals.swift:185-187).
The Rust governor must pass `EstateCoordinator::corpus_for` and
`EstateCoordinator::corpus_index_state_for` through
`default_standing_signal_specs(vector_store, model_id, corpus, index_state, …)`;
`index_state` immediately follows `corpus` and is forwarded to the signal.

**Import domain:** `VectorSimilaritySignal.swift` imports `SynapseKit`.

### GLK content and indexing lifecycle

Capture writes one Drawer through LocusKit. After that write commits, GLK
enqueues a `CorpusContentChange` containing Drawer id, revision/digest, and
cursor: never content text. CorpusKit resolves the Drawer through the injected
source, updates Drawer-keyed BM25/vectors/provider state, and advances its
checkpoint. Supersession, withdrawal, and expunge follow the same identity.
This change-driven index is rebuildable in full from LocusKit Drawers.

**Write instant and source date (S-187, S-202).** A captured drawer is filed at the caller's capture instant unless its frame supplies `captureDate`; an explicit `eventTime` is preserved (S-282). The queue stamp uses the operation's write instant as its HLC clock input, not the drawer's filed date. Swift `enqueueChange(_:cursor:writeInstant:)` and `enqueueChangeBatch`, and Rust `enqueue_change(job, write_instant_millis)`, supply that input for each job; the HLC retains its monotonic ordering when the input does not advance. A regular capture passes its own `now`. A reindex or sweep passes the operation's `now` (Rust `collect_reindex_jobs` and `sweep_reindex_missing` take `write_instant_millis`), so a drawer filed long ago and reindexed now is queued at the reindex instant. The Swift sweep helper `missingDrawerChanges(corpus:estate:among:now:)` returns each change with its `writeInstant`. The filed date travels as source data: the content record's `CorpusContentRecord.filedAt` (Rust `filed_at_millis`) is `drawer.filedAt` (Rust `drawer.filed_at`) on the single-id and batched paths alike, through one shared constructor. CorpusKit writes Corpus-owned vectors with that record date on reindex and drain. No queue job carries text or a second filed date. Inline vector, fingerprint, centroid and training timestamps are unchanged by this rule.
GLK may orchestrate SynapseKit directly for non-RAG vector work per the
kit-roles doctrine; row-similarity is Brain math, not RAG.

**Rust parity:** `VectorSimilaritySignal::spec(vector_store, model_id,
proximity_threshold, probe_limit, corpus, index_state, edge_checker)` mirrors
the Swift factory. `probe_limit: usize` (default `DEFAULT_PROBE_LIMIT = 50`)
is the fourth positional parameter after `proximity_threshold`.
`index_state: Option<Arc<corpus_kit::CorpusIndexStateStore>>` is sixth,
between `corpus` and `edge_checker`. `default_standing_signal_specs` passes
`DEFAULT_PROBE_LIMIT` and forwards `index_state` to keep the registered
default behavior identical to Swift.
`ExternalCorpus::hybrid_recall` routes through `corpus_kit::CorpusContentEngine::recall`.

## § RECALL_GRAPH: Graph cache + preference store cold-path signals

Graph and preference columns are wired in RecallDirector.

### Overview

Two new registration protocols extend the recall substrate's cold-path
signal set. Both follow the pre-built-cache pattern established by
`MatrixTier`: caches are built offline by the dreaming/training cycle and
registered before recall; the director performs candidate-frontier lookups
only, never synchronous estate-wide analytics (spec §15).

### GraphCache protocol

`public protocol GraphCache: Sendable`: exposes one method:

```swift
func graphScore(for drawerID: String) -> Float
```

Returns a pre-computed graph centrality score for the drawer (e.g. from
random-walk stationary distributions or eigenvalue centrality built by the
dreaming cycle). Returns 0.0 when the drawer is not in the cache. The
caller must not perform any synchronous estate-wide graph traversal.

Registered via `registerGraphCache(_:for:)`. The `graph` buffer column in
`RecallCandidateBuffer` is populated in step 5.7 of `recallUnionBest`.
Column remains 0.0 when no cache is registered: correct, not an error.

### PreferenceStore protocol

`public protocol PreferenceStore: Sendable`: exposes one method:

```swift
func preferenceScore(for drawerID: String) -> Float
```

Returns a pre-trained preference weight for the drawer (e.g. from
Bradley-Terry or RecallTrace models built by the training daemon). Returns
0.0 when the drawer is not in the store. Must not trigger any synchronous
preference model update.

Registered via `registerPreferenceStore(_:for:)`. The `preference` buffer
column is populated in step 5.7. Column remains 0.0 when absent.

### Scoring

Both signals are scored under `RecallWeights.graph` weight (the
RecallWeights struct has no dedicated preference field; sharing the graph
budget gives each cold-path signal equal weight within that slice). The
scoring formula in `.matrixAware` mode is:

```
scores[i] += weights.graph * buffer.graph[i]
           + weights.graph * buffer.preference[i]
```

The unionBest `.matrixAware` matrix term also carries the end-of-day
tournament: `ratingWeight` (0.1; Swift `RecallDirector.ratingWeight`, Rust
`RATING_WEIGHT`) × the drawer's `recall_ratings.rating`, read through
`recallRatings(ids:)` / `recall_ratings` for every candidate in the buffer,
is added to the matrix signal. A drawer with no rating row contributes zero,
so an estate that has never run a tournament scores byte-identically to one
that has.

**Rust parity.** The Rust port mirrors this surface exactly: `pub trait GraphCache: Send + Sync` /
`pub trait PreferenceStore: Send + Sync` (per-drawer `graph_score` /
`preference_score`), `EstateCoordinator.register_graph_cache` /
`register_preference_store`, and the per-candidate `col_graph[i]` /
`col_preference[i]` lookups in the unionBest `.matrixAware` score loop. Both
columns share the `weights.graph` slice as in Swift, and read 0.0 when no cache
is registered. The cache PRODUCERS (dreaming-cycle graph-centrality; Bradley-
Terry preference training) are absent in both ports: separate future work.

### The Ranker: one scoring site, a formula library (4.28.0)

Ruling 2026-09-29: no similarity signal is fused into another lane before
ranking; every signal comes back atomic on every candidate row; one Ranker
scores; the Shape is a formula selector into a library of scoring functions.

**Rows.** The unionBest buffer (`RecallCandidateBuffer`; Rust `RecallRows`)
holds one slot per candidate any lane proposed (locus, graph, BM25, Hamming,
dense; the source mask records the proposals) and every signal column for
every slot: `locus`, `bm25`, `vector` (Hamming similarity), `dense` (the
whole-record float providers' max normalised cosine), `span` (the span
encoder's best span cosine, raw), `cross` (the pair classifier's best logit,
raw), `fieldFit` (the correlation mass of the bitmap field values the slot
shares with the query anchor, 4.30.0), `coOccurrence`, `temporal`, `graph`,
`preference`, plus each lane's 1-based rank per slot (`laneRank`, keys `locus`, `graph`, `bm25`,
`hamming`, `dense`, `span`, `cross`). `span` and `cross` read NaN where they
were not scored; the log writes `null` for them, never 0.

**Pool ceiling (4.64.0, both ports).** The pool is never sized from
`frontierK`: it holds every distinct proposal of every lane, bounded only by
`recallPoolCeiling` / `RECALL_POOL_CEILING` = 65,536. The ceiling is a
denial-of-service guard, not a ranking knob, and never binds in normal use:
with `frontierK` at most 256 the widest pool either port proposes is 256
(locus) + 512 (graph) + 1000 (lexical depth) + 1024 (Hamming, 4 × frontierK)
+ 1024 (fingerprint, 4 × frontierK) + 256 per dense signal, 5,864 at eight
dense signals. Should it bind, the drop is deterministic and identical in both
ports (`RecallPoolAdmission` / `recall_pool::admit_recall_pool`): lanes are
walked locus, graph, bm25, hamming, dense; locus and graph in rank order, the
other three by score descending (IEEE total order), ties by id ascending; the
first 65,536 distinct ids are admitted and the rest dropped in walk order. The
drop is logged (one line, the same text in both ports: `unionBest pool ceiling
reached: <n> distinct proposals, ceiling <c>, <d> dropped (walk order locus,
graph, bm25, hamming, dense; first dropped <id>)`) and counted on the fetch
(`RecallFetched.poolCeilingDropped` / `pool_ceiling_dropped`), never silent.

**Back-fill, step 5.85 (unionBest, both ports).** A lane's top-`frontierK`
list PROPOSES candidates; a row one lane proposed used to carry 0 in the other
lanes' columns, which every formula read as "low similarity" when it meant
"not fetched". Each column is now measured for every row the lane could not
have listed: `bm25` from the depth-1000 lexical read (the row's lexical rank
is its position in that list; the pool cap bounds proposals, never the depth
the score is read to); `vector` from the row's stored engram under the corpus
model, every unfilled row's engram in ONE batched read
(`VectorStore.vectors(forItemIDs:modelID:vectorIndex: 0)`, SYNAPSEKIT_SPEC
B-4a), `(256 − distance) / 256`; `dense` from
`CorpusContentEngine.floatSimilarityPerSignal(queryVectors:contentIDs:metric:)`
/ `float_similarity_per_signal_embedded` (CORPUSKIT_SPEC 2.27.0) against the
query embedding the dense lane already made, one payload batch per signal,
folded exactly as the lane folds its hits (forwarding signals only, never an
anti-similar lane, max over signals, `(cosine + 1) / 2`, 2 dp). The source mask still records proposals
(the agreement bonus counts proposals) and the ranks the lanes report stay
list positions; the `bm25` rank on the rows is the depth-1000 position.

**The Ranker.** `RecallRanker.rank(rows:context:techniques:select:)` /
`recall_ranker::rank(rows, ctx, techniques, select)` is the one place a score
is computed: it switches on
the context's formula, scores every slot, hands the scores to the caller's
selector (the unionBest MMR with its tie window; the hybrid and corpus-only
sort), writes the recall signal log when configured, and returns each
selected slot with its 1-based final rank. No recall path computes a `final`
of its own; every hybrid and corpus-only recall goes through the Ranker too
(`fuseLaneLists` / the Rust hybrid rows): the `rrf` formula over the lane
ranks by default, the `raw` formula as the ordered list merge (each row's
`final` the score of the first list that holds it, the lane-priority order as
the selector) under `.raw` scoring, or the formula a Shape or the manifest
names (4.32.0).

**The formula library** (`RecallFormula` / `recall_ranker::RecallFormula`; the
names are the wire contract with the fit script): `weighted` (the weighted
column score below; since 4.31.0 it also reads the span and cross columns,
min-max normalised over the pool, through the `signal:span` and `signal:cross`
budget slices),
`raw` (the lane-max `final` column), `discriminative` (`raw` × the dense
discrimination factor), `rrf` (`Σ_lane w_lane / (60 + rank)`, f64
accumulation, over the lanes the caller names: the hybrid and corpus-only
list lanes, or on unionBest every lane the rows carry a rank for, locus,
graph, bm25, hamming, dense, span and cross, each at its Shape weight),
`lexical` (`bm25` alone), `logBlend` (`ln(1 + vector + dense +
span) − bm25Penalty × bm25`, span min-max normalised over the scored rows;
parameter `bm25Penalty` 0.55), `rankConsensus` (each lane awards `1 / (k +
rank)` plus a bonus per lane that placed the row in its top 5 / 10 / 20;
parameters `k` 60, `bonusTop5` 0.05, `bonusTop10` 0.02, `bonusTop20` 0.01),
`crossRerank` (scored rows by their logit, lifted by 1000 above every unscored
row's `final`), and the four rank-utility formulas of the 2026-09-29 formula
research (4.33.0), which read the lanes' ORDERS, never their magnitudes: the
rank utility is `u = (N − rank + 0.5) / N` over the pool of N rows, the
participating lanes and their relative weights are the parameters `w_locus`
0, `w_graph` 0, `w_bm25` 1, `w_hamming` 0, `w_dense` 1, `w_span` 1,
`w_cross` 1 (weight 0 = not participating; Hamming off because it is the
same signal family as `dense`), a participating lane that did not rank the
row drops out of that row's sum (`missing` 0) or counts at the worst utility
`0.5 / N` (`missing` 1), and a row no participating lane ranked scores as one
lane at the worst utility, the floor every ranked row clears. `logAgreement`:
`Σ (w / Σw) × ln u`, the weighted geometric mean's order (a poor rank costs a
lot; one excellent lane cannot carry several poor ones). `softOr`:
`(Σ (w / Σw) × u^p)^(1/p)`, `p` 2, the strongest lane deciding as `p` grows.
`softAnd`: `1 − (Σ (w / Σw) × (1 − u)^p)^(1/p)`, `p` 2, the weakest lane
deciding. `evidence`: `Σ w_lane × e_lane_bucket(rank)`, the bits a lane's rank
bucket carries for relevance (`log2 P(bucket | relevant) / P(bucket |
irrelevant)`, learned offline per estate or wing by the fit script over the
signal log and carried by the manifest `recall_formula_params` as
`e_<lane>_<bucket>`; buckets 0…6 are ranks 1, 2–3, 4–5, 6–10, 11–20, 21–50,
51+, bucket 7 unranked; a lane without an entry for the row's bucket
contributes nothing). The rank-utility formulas accumulate in f64 in the
`laneRankKeys` order and narrow once per row, so both ports and the fit
script's replay agree. They request the cross column (a pair inference per
head row) only at a positive `w_cross` (`readsCross(parameters:)` /
`reads_cross(&parameters)`). A formula is a function over the columns, not a
weight vector: two formulas may transform the same column differently. Both
ports pin every formula on the same rows (`RecallRankerTests.swift` with `RecallRankerTests+RankUtility.swift` and `+Selection.swift`,
`recall_ranker_tests.rs`).

**Selection.** A `rerankDirective` of `apply` whose stage applied selects
`crossRerank`; else the Shape's `formula` (`RecallShape.formula` /
`formula`, an unknown name degrades to none); else the estate manifest:
`recall_formula.<wing>` when the frame names a wing, then `recall_formula`;
else the scoring strategy's default (`.matrixAware` → `weighted`, `.raw` and
`.rrf` → `raw`, `.discriminative` → `discriminative`). Parameters: the
formula's defaults, then the manifest `recall_formula_params` (a JSON object
of numbers; `recall_formula_params.<wing>` per wing), then the Shape's
`formulaParameters`. The hybrid and corpus-only lanes resolve the same way,
their last resort being the lane-list default (`.raw` → `raw`, every other
strategy → `rrf`; `.matrixAware` and `.discriminative` record their degraded
stage, as before). An estate tunes each wing's scoring to the kind of
information the wing holds through those keys; the math stays in code.

### Post-hydration shingle MMR

The MMR similarity term in step 10 is character-3-gram shingle Jaccard over
the candidate bodies hydrated at step 9.5 (a `.full` recall). The kernel is
SubstrateML `ShingleSimilarity`, which sits below GeniusLocusKit in the kit
graph; GeniusLocusKit carries no shingle math of its own.

Each hydrated body is shingled ONCE, right after step 9.5 fills
`mmrContentByID`, into `mmrShinglesByID`. Both MMR phases (the 2N working
view and the conditional 4N widening) compare precomputed sets through the
set overload `ShingleSimilarity.similarity(_:_:)` (`Set<String>` arguments).
The set overload is the same |∩| / |∪| the string overload computes, so the
selection order is identical to shingling per pair; only the cost changes.
Rebuilding both sets on every pairwise call measured 35 to 40 s of a 36 to
46 s `moot_memory_search` over a 13,817-drawer wing (about 410 hydrated
candidates, about 16,000 pairwise calls per query).

Container term (ADR-027 D3). When chest-aware diversity is in force for
the query, two candidates whose `parentNodeId` is the same container score a
similarity of 1.0 before any shingle compare: they are one topic by
construction. Every other pair uses the shingle term below. In force means:
the recall request's `chestDiversity` override when the caller set one
(the ARIA `chest_diversity` modifier), else the estate preference
`chest_recall_diversity` (default `off`). Off, the term is byte-for-byte the
shingle term.

Fallback rule, unchanged: when either side of a pair has no shingle set
(bitmapOnly or structured hydration, an empty body, a candidate absent from
the pool, or a degraded step 9.5), that pair uses `glkSourceMaskJaccard`
over the two source-lane bitsets.

Shingle budget (3.9.0, both ports). The view is built under two constants:
a body cap of 4,096 scalars (`unionBestMMRBodyCapScalars` /
`UNION_BEST_MMR_BODY_CAP_SCALARS`, so a set holds at most 4,094 3-grams and
every step 10 intersection is bounded) and an aggregate budget of 1,000,000
shingled scalars per query (`unionBestMMRShingleBudgetScalars` /
`UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS`). The budget is split evenly: every
non-empty body is shingled over the same prefix, the cap or the budget
divided by the number of non-empty bodies, whichever is shorter. When the
share is below the cap and at least one body is longer than the share, the
stage `unionBest.mmrBudget` is recorded; the cap alone shortening a body is
the measure, not a truncation. The even split keeps one similarity measure
for the whole pool: a body left without a set among bodies with sets would
fall to the sourceMask proxy, which reads a same-lane neighbour as an exact
duplicate and a cross-lane neighbour as unrelated, and the MMR would then
drop the lane's real hits for the unrelated-looking ones. One million
scalars is 244 full-cap bodies, or about 600 scalars per body across the
widest fused pool the lanes can supply (the lexical, locus and fingerprint
lanes at the 256 frontier ceiling plus the 4x over-fetched dense lanes), so
a `moot_memory_search` at its 500 hard ceiling stays inside it and the
shingle memory and the step 10 work are a constant of the build, not of the
estate. The helper is `GeniusLocusKit.unionBestMMRShingles(bodies:)` (the
RecallDirector extension) / `recall::union_best_mmr_shingles`, pinned by
`UnionBestBudgetStagesTests.swift` and `rust/tests/union_best_budget_stages.rs`;
the existing MMR pins are far inside both constants and do not move.

Similarity scale. Each pick is the argmax of
λ·score − (1−λ)·ρ·maxSim, where ρ is the step 8.5 redistribution factor
(`RecallSignalBudget.redistribution` / `redistribution`) under `.matrixAware`
and 1.0 under every other scoring strategy, whose relevance term
(`buffer.final`, the normalised fused score) no budget touches. A
`.matrixAware` score with columns excluded is ρ× the score the same columns
produced before exclusion, while maxSim is a Jaccard in [0, 1] whatever the
budget did; an unscaled penalty therefore shrinks by ρ relative to relevance
exactly when columns drop out, and the MMR drifts toward relevance. Measured on
the MMR-2 fixture (12 bodies, limit 3, 2N view 6, ρ = 2.67 with locus, fieldFit,
matrix, graph and preference excluded): the unscaled penalty admitted two
near-duplicates of the query into the three hits; scaled, the working view is
the one the MMR selected on the pre-exclusion scale and the near-duplicates stay
out. With nothing excluded ρ is exactly 1.0 and the selection is byte-identical
to the pre-2.17.0 pipeline. Both ports: Swift `similarityScale`, Rust
`union_best_mmr_select(.., similarity_scale, ..)`.

Rust: `recall_union_best` runs the same stage for every UnionBest
scoring strategy (`union_best_mmr_select`, with `union_best_mmr_lambda` and
`union_best_mmr_bodies`): the same λ formula from `RecallWeights::adaptive`,
the same argmax and total-order tie-break (higher MMR score, then lower body
text, then id), the same 2N working view and conditional 4N widening, the
same three tie outcomes. The kernel is SubstrateML
`shingle_similarity::shingles` / `similarity_sets`, the conformance-gated
twin of the Swift set overload. Two port-specific facts:

- Body source. The Rust frame-admissible pool (`drawer_index`) is loaded
  through LocusKit `get_drawers_matching_frame`, which returns full rows for
  `Structured` and `Full` and strips the body for `BitmapOnly` only, so the
  bodies Swift reads at step 9.5 are already in hand; Rust builds the shingle
  sets from `drawer_index` for a `Full` recall and makes no second by-id
  read. The view is gated on `Full` exactly as Swift: a `Structured` or
  `BitmapOnly` recall runs MMR on the sourceMask proxy in both ports.
- Raw / rrf / discriminative. Swift runs the same candidate buffer for
  every scoring strategy: step 6 min-max normalises every column, `final`
  included (`final` is the max over the per-lane finals: locus ramp, graph
  0.5, BM25 score, Hamming similarity, dense cosine plus consensus boost);
  step 7 computes the union profile and step 8 the adaptive weights, so
  step 10 takes λ from `weights.diversity` regardless of scoring; step 9
  scores `.raw` and `.rrf` from the normalised `final` and `.discriminative`
  from the dense discrimination factor times it; step 10 feeds that score to
  MMR as the relevance term (similarity scale ρ = 1.0, no budget touches
  it); step 11 reports the normalised columns (locus, bm25, vector, dense)
  and the step 9 score on every hit. The Rust rrf/raw branch builds the
  same rows (`effective_locus_raw` carries the graph max), normalises the
  same columns, feeds the same score to MMR and writes the normalised
  columns and score onto the hit, so a unionBest hit reports the same
  `RecallScoreVector` in both ports under every scoring strategy. The
  returned `union_profile` for these scorings stays
  `RecallUnionProfile::ZERO`. UnionBest has no no-corpus fallback: with no
  query text, or with neither a corpus nor a vector store, the pipeline runs
  over the locus and graph lanes alone, as Swift does. Hybrid and CorpusOnly
  `.raw` is the ordered list merge in both ports: the locus list, then the
  BM25 list, then the vector list (BM25 then vector for CorpusOnly), dedup by
  id, cut at `limit`, with the entering list's score as each hit's `final`;
  their `.rrf` is the weighted reciprocal-rank fusion. Under every scoring a
  Hybrid or CorpusOnly hit carries per-signal lane columns: `locus` is the
  locus ramp `(frontierK - rank) / frontierK` when the locus lane supplied
  the hit, `bm25` the BM25 score when the BM25 lane supplied it, `vector` the
  Hamming similarity `(256 - distance) / 256` when the vector lane supplied
  it, and each column is 0 where its lane did not supply the hit; `final`
  alone carries the fused or merged score and the ranking reads `final`
  alone (`RecallHybridShapeTests` / `recall_hybrid_shape_parity`). Hybrid
  fuses the locus, BM25 and vector lanes and no other: the tunnel-expansion
  graph lane (step 4.35) belongs to unionBest, so a drawer only a tunnel
  would reach is not a Hybrid candidate, appears in no Hybrid `laneRanks`
  entry, and no Hybrid hit carries `locusGraph`, in both ports. CorpusOnly
  runs the BM25 and vector lanes alone. The unionBest
  `.matrixAware` branch seeds the `final` column the step 7 profile reads with
  the same per-lane max in both ports (Rust `col_final`), so the profile's
  top 16 is the same set Swift's `buffer.final` selects.

Cross-port pin: `Tests/Conformance/union_best_mmr_fixture.json` (four
near-duplicate bodies, eight diverse bodies, limit 3, `.full`,
`.matrixAware`), asserted verbatim by both ports; the expected order was
produced by the Swift build.

## § EstateAssociationRuleMining: Apriori + pairwise ARM

Adds two mining entry points to the public `GeniusLocusKit` surface via
a `public extension GeniusLocusKit` (same pattern as `MaintenanceReads`,
`RecallDirector`, etc.; gives access to `internal var matrixTiers` and
`internal var auditLogs`).

### Pairwise ARM entry point

```swift
func mineAssociationRules(
    estate: EstateHandle,
    thresholds: MiningThresholds
) -> [AssociationRule]
```

Reads the registered `MatrixTier` for the estate and delegates to
`SubstrateML.mineAssociationRules(matrix:activeRowCount:thresholds:)`.
Returns an empty array (no error) when no `MatrixTier` has been registered.

**MatrixTier → MatrixO adaptation** (private helper `adaptToMatrixO`):
1. Build vocabulary: sorted unique fieldPaths from `coOccurrence` keys,
   capped at 64.
2. Project each `MatrixValueCoord` to `(field: UInt8, value: UInt8)`:
   - `.integer(n)` → value = `UInt8(n & 0x3F)` (low 6 bits; safe for the
     `CooccurrenceKey` 6-bit value constraint).
   - `.bitmap(v)` where `v.nonzeroBitCount == 1` → value = bit position.
   - Multi-bit `.bitmap`, `.string`, `.bytes`, `.null` → skipped (no lossless
     6-bit encoding; intentionally omitted).
3. Emit both directed cells `(a,b)` and `(b,a)` from each upper-triangle entry.
4. Add diagonal `O[A,A] = liveRowCount` for each observed item (conservative
   upper-bound approximation for single-item support; full correctness requires
   future work that stores diagonal counts in `MatrixTier`).

### Apriori entry point

```swift
func mineAprioriRules(
    estate: EstateHandle,
    thresholds: AprioriThresholds
) async throws -> [AprioriRule]
```

Calls `currentAuditLog(in:)` to refresh the audit log, maps each
`UnifiedAuditEntry.afterValue` to a `RowAuditEntry` (SubstrateML-native),
calls `RowAttributeView.from(auditEntries:)`, and delegates to
`AprioriMining.mine(rows:thresholds:)`. Throws `estateNotOpen` when the
estate is unregistered; surfaces any error from `currentAuditLog`.

**Value mapping** (private helper `toRowAuditEntry`):
- `.bitmap(v)` → `.bitmap(v)` (pass-through; `RowAttributeView` expands bits).
- `.integer(n)` → `.integer(n)` (pass-through; `RowAttributeView` uses low byte).
- `.string`, `.bytes`, `.null` → `.null` (no categorical Item encoding).

### CognitionKit recipe wiring

`CognitionKit/AssociationRules.swift` gains a new `AprioriRules` recipe
struct alongside the existing `AssociationRules` recipe. `AprioriRules.run`
delegates to `kit.mineAprioriRules(estate:thresholds:)` with no math
duplication. Both recipes gate on the `associationRuleMining` capability.

---

## § EstateFormalConcepts: Bounded FCA + Implication Basis

Thin wrapper (`GeniusLocusKit+mineFormalConcepts.swift`, `+formalConceptCoverDeltas.swift`, `+conceptImplications.swift`) that wires
bounded Formal Concept Analysis, cover-delta computation, and the D-G
canonical basis to live estates. All three entry points read the estate's
audit log via `currentAuditLog(in:)`, convert entries to `RowAuditEntry`,
build `RowAttributeView` rows (the shared row-replay shape), materialise a
`FormalContext`, and delegate to the provided `BoundedConceptMiner`.

```swift
// public extension GeniusLocusKit

/// Mine bounded formal concepts from the estate's audit log.
/// Returns [] for a fresh estate (silent, not an error).
func mineFormalConcepts(
    estate: EstateHandle,
    miner: BoundedConceptMiner
) async throws -> [FormalConcept]

/// Derive cover deltas (structural lens over the concept order) over the
/// mined concept set. Same pipeline as mineFormalConcepts; additionally
/// calls ConceptCoverDeltas.covering(concepts:). Returns empty cover
/// deltas for a fresh estate.
func formalConceptCoverDeltas(
    estate: EstateHandle,
    miner: BoundedConceptMiner
) async throws -> ConceptCoverDeltas

/// Derive the bounded Duquenne–Guigues canonical basis from the estate's
/// audit log. Every emitted implication is universally sound: every row
/// carrying all attributes in `premise` also carries all in `conclusion`.
/// Returns an empty basis for a fresh estate. `isTruncated` is true when
/// `maxImplications` terminated enumeration early.
func conceptImplications(
    estate: EstateHandle,
    miner: BoundedConceptMiner,
    maxImplications: Int,
    maxPremiseSize: Int
) async throws -> ConceptImplications
```

**Cover-delta contract**: the set returned is structural (cover-relation
lens, not Duquenne–Guigues canonical). It holds within the emitted
concept set but is not universally sound across all context rows: a
cover delta does NOT assert that every row carrying `lowerIntent` also
carries `addedAttributes`. See SUBSTRATEML_SPEC.md § 5.21 for the
full contract.

**Implication contract**: `conceptImplications` returns the bounded
Duquenne–Guigues canonical basis (SUBSTRATEML_SPEC.md § 5.21,
FormalConceptAnalysis). Every
emitted implication is sound and minimal. The basis may be incomplete when
`maxImplications` or `maxPremiseSize` bind.

**Multi-seed access**: pass a `BoundedConceptMiner` constructed with
`seedMode: .multi` to activate the 2-attribute-pair seed pass. The
wrapper does not gate or modify the miner: it delegates unchanged.

**Capability gating** belongs at the CognitionKit recipe layer
(`FormalConcepts.swift`), not here. This wrapper is a pure adapter.

### CognitionKit recipe wiring

`CognitionKit/FormalConcepts.swift`'s `FormalConcepts` recipe includes
`coverDeltas: ConceptCoverDeltas` and `implications: ConceptImplications`
in its `Output` type. Cover deltas are computed via
`ConceptCoverDeltas.covering(concepts:)` over the mined concept set.
Implications are computed via `ConceptImplications.conceptImplications`
with the bounding parameters from `Input.maxImplications` (default 200)
and `Input.maxPremiseSize` (default 4). Multi-seed is accessible by
constructing the `Input.miner` with `seedMode: .multi`. The recipe gates
on `.formalConceptAnalysis` (unchanged).

## § PROVISION: Composition-aware estate provisioning and lifecycle

### Overview

The `provision` method is the GLK-owned create+open+wire path for new estates.
It replaces the three-step caller pattern (`Estate.create` + `GLK.open` +
`registerCorpus`/`registerVectorStore`) with a single coordinated call that:

1. Seeds the LocusKit manifest with the kind-prefixed framework profile and
   zoom window.
2. Opens the estate through the standard coordinator path (issues an `EstateHandle`).
3. Wires sub-stores according to `EstateKind`; every Corpus is attached to the
   LocusKit-backed content source with whole-content indexing.

### EstateKind

| Kind          | LocusKit | Corpus | VectorStore |
|---------------|----------|--------|-------------|
| `.glk`        | yes      | yes    | yes         |
| `.corpusOnly` | yes      | yes    | no          |
| `.locusOnly`  | yes      | no     | no          |

### Framework profile encoding

The `frameworkProfile` parameter is stored in the manifest as
`"<kind.rawValue>:<frameworkProfile>"` (e.g. `"GLK:KnowledgeWork"`). This
encoding allows the estate kind to be inferred from the manifest after a process
restart without requiring a separate manifest key.

### EstateMountState

All open estates carry an `EstateMountState`:

| State       | Meaning                                           |
|-------------|---------------------------------------------------|
| `.mounted`  | Open and accepting new work.                      |
| `.quiesced` | Not accepting new work; estate still open.        |
| `.draining` | Finishing in-flight work; transitions to quiesced. Also held while `close` runs. |
| `.unmounted`| Never stored by either port: `close` drops the estate's mount state. The name is the `state` tag of close's `mount_state_transition` metric. |

`mountState(for:)` returns the current state, or `nil` for a handle with no
mount state (closed, or never opened). While `close` runs it answers
`.draining`, even though the handle is already stale to every verb (C-1).

### Lifecycle sequence

The expected admin-plane teardown sequence is:
```
provision → (operate) → quiesce → drain → destroy
```

In Swift, `destroy()` refuses a handle whose close is still running with
`estateNotOpen` before any step, as `drain()` refuses a stale handle, and checks
again before the vector teardown: when a close of the estate was admitted during
the recall-index teardown, it refuses before the vectors are torn down, and when
a close shuts the estate before destroy's own close step, it refuses rather than
report the estate destroyed. Rust's `destroy` takes the coordinator mutably for
its whole run, so no close can run during it and it has no such refusal. In
both ports a handle already closed is a no-op. Otherwise `destroy()` tears down
its derived sub-store state first, then calls `close`. The Corpus recall index
goes first:
`Corpus.destroyRecallIndex()` clears BM25, Corpus-scoped vectors, provider
basis/counts, and checkpoints. Then the VectorStore vectors go: `destroy` clears the estate's whole vector
store with `destroyAllVectors` because it retires the estate (R-239); every
other composed path must use ownership-scoped deletion. `destroy()` tears down
only derived, rebuildable state. It
disposes of no key and rewrites no canonical row, in both ports (R-217). The
canonical LocusKit Drawer store is never touched by `destroy()`. The explicit
estate-destruction policy is the elevated `mootx01 db delete`, which removes the
estate's files and keys (R-13, R-33, R-217).

`drain()` refuses a stale handle with `estateNotOpen` (Rust `EstateNotOpen`),
sets the mount state to `draining`, then to `quiesced`, and emits a telemetry
transition for each. After it reaches `quiesced` it makes a best-effort flush of
the registered dense vector store's resident-array sidecar, so a graceful
shutdown leaves the sidecar current; the `vectors` table stays the source of
truth. The flush runs only when the estate was not opened frozen. An estate
opened frozen (a handle in `matrixFrozenHandles` / `matrix_frozen_handles`, or
opened with Swift `frozen: true`) performs no sidecar write on drain, the same
frozen rule `rebuildDerivedAccelerators` follows (see Refresh ownership).

### Invariants

- `provision` is creation only (R-3): before any write the source must read as a
  new database (§ B-17, "New and initialized databases"), and a distinct backing
  store as new or stamped current. Both ports take the `NewEstateDatabase` token as
  the proof of the source's newness, because the caller has already built its storage.
  Step 0 runs after parameter validation and before any write, in order: the source
  stamp is read ("source database could not be classified: …" when the read fails; a
  stamped source is "source database is not new: stamped …"); in Rust, a store whose
  `storage()` is `None` is refused ("source database cannot be matched to the
  new-database token: the store exposes no storage"); a storage identity that cannot
  be computed is refused ("source database cannot be matched to the new-database
  token: …"); a token minted for another database is refused ("the new-database token
  was minted for another database").
- A distinct backing store (Swift: `corpusStorage` given, not the same instance as
  `storage`, for every kind; Rust: a backing, `corpus_storage`'s
  storage or `storage` when it is `None`, that is not `Arc::ptr_eq` with
  `store.storage()`) is checked next. With a token (`EstateBackingStorage.newDatabase`
  / `new_database`), the same checks run, worded "backing database could not be
  classified: …", "backing database is not new: stamped …", "backing database cannot
  be matched to the new-database token: …" and "the backing new-database token was
  minted for another database"; the backing is then laid out and stamped as new.
  Without a token it is classified with `classify`: `new` (possible only on
  PostgreSQL and InMemory) is laid out as new, stamped current is attached with
  `openExisting`, and anything else is refused ("backing database is neither new nor
  current: …"; a failed read is "backing database could not be classified: …"). A backing that is the source is not checked again, and its token is
  not read.
- Each refusal is `underlyingEstateFailure` and writes nothing.
- The identity binding does not close one case at the entries that take a token
  (`provision` in both ports, `createCurrentLayout`, `create_current_layout`): a token
  minted from a database while it was empty is still accepted if another process
  initializes that same database before the entry runs. The identity matches, and the
  stamp read refuses it only once a stamp exists.
- Re-provisioning a storage that already holds an
  estate is refused with `underlyingEstateFailure` and writes nothing;
  `.duplicateEstate` is left for a genuine UUID clash with an estate already open
  in the registry.
- Sub-store wiring failures in `provision` roll back by closing the handle before
  re-throwing, so no half-wired zombie estates are left in the registry.
- `quiesce` is idempotent: calling on an already-quiesced estate is a no-op.
- The existing `open` + `registerCorpus` + `registerVectorStore` caller path is
  migrated to require an attached whole-content Corpus. Registration rejects a
  standalone Corpus or any passage-enabled policy for a GLK estate.

---

## § ROLLUPS: Per-Estate Rollup Telemetry

### Overview

GeniusLocusKit emits per-estate rollup metrics through `IntellectusLib`
at the estate-coordination and lifecycle boundaries. All metrics are in
the `geniuslocus.estate.*` namespace to distinguish them from per-kit
metrics emitted by LocusKit (`locus.*`), SynapseKit (`vector.*`), and
CorpusKit (`corpus.*`).

### Off-path cost

Telemetry is gated by a single `Atomic<Bool>.load(.acquiring)` +
branch in `Intellectus.report(_:)`. When monitoring is disabled
(the default), the payload `@autoclosure` is never evaluated: zero
allocation, no lock, ~1 ns. Results are byte-identical whether
monitoring is on or off.

### Metric namespace

| Metric name | Description | Tags |
|---|---|---|
| `geniuslocus.estate.mount_state_transition` | Estate lifecycle state change | `estate_id`, `state` |
| `geniuslocus.estate.provision` | Estate provisioned (create + open + wired) | `estate_id`, `kind` |
| `geniuslocus.estate.noun_count` | Drawer count snapshot at admission | `estate_id` |
| `geniuslocus.estate.verb_error` | Verb error at estate boundary (remap) | `estate_id`, `verb` |

`state` values: `mounted`, `quiesced`, `draining`, `unmounted`.

`kind` values: `GLK`, `CorpusOnly`, `LocusOnly`.

### Emit sites

| Method | Metric emitted | Condition |
|---|---|---|
| `open()` | `mount_state_transition` (state=mounted) + `noun_count` | After registry insert |
| `close()` | `mount_state_transition` (state=unmounted) | After registry cleanup |
| `provision()` | `provision` (kind tag) | On wiring success only |
| `quiesce()` | `mount_state_transition` (state=quiesced) | After mount state update |
| `drain()` | `mount_state_transition` (state=draining) then (state=quiesced) | Both transitions emitted |
| `remap(verb:estateID:error:)` | `verb_error` | Every `remap` call with a non-empty `estateID`; the Rust port skips the emission for its `NotSupported` and not-yet-implemented stubs |

`EstateNotOpen` routing errors (stale handle at `close`, `quiesce`,
`drain`) do NOT emit `verb_error`: those are routing errors, not
verb-surface errors. Only errors that pass through `remap` emit.

### Conformance

Swift and Rust implementations are parity-gated. The telemetry test
suites verify:
- §1 Disabled gate: no metric emitted when monitoring is OFF.
- §2 Mount-state transitions: open emits mounted, close emits unmounted.
- §3 Provision: provision metric with correct kind tag.
- §4 Lifecycle: quiesce emits quiesced; drain emits draining then quiesced.
- §5 Noun count: open emits noun_count=0 for fresh estates.
- §6 Verb error: stale handle at close does NOT emit verb_error.
- §7 Conformance: estate coordination results identical with monitoring ON vs OFF.

## § TOPO_REAL_GRAPH: Topology graph surface (relocated to NeuronKit)

The topology snapshot (`graphTopology`) originally shipped here as
`GeniusLocusKit.graphTopology(for:now:)`, calling SubstrateML directly to
work around the NeuronKit→GLK package cycle. That placement put analysis in
the composition layer: GLK's job is composing LocusKit/SynapseKit/CorpusKit
and coordinating estates, not running algorithms.

The analysis now lives in NeuronKit as the pure function
`NeuronKit.graphTopology(drawers:tunnels:facts:)` (Swift) /
`neuron_kit::topology_analysis::graph_topology` (Rust). The package cycle is
resolved by inverting the orchestration: the caller (aria-mcp, which depends
on both kits) performs the estate reads and tombstone-instant resolution,
then hands plain descriptors to NeuronKit. GLK contributes only its existing
raw read surface (`allDrawers` / `allTunnels` / `allKGFacts` via the estate)
and gained no new symbols for this feature.

See `NEURONKIT_SPEC.md` § TOPOLOGY_ANALYSIS for the full contract and
`ARIA_MCP_SPEC.md` for the `/api/graph` wire surface.

## § DORMANT_SURFACES: Estate read surface for NeuronKit

### Overview

This section specifies five estate-surface methods added to `GeniusLocusKit`
so NeuronKit can reach the substrate without bypassing the composition layer
(NeuronKit B-1 constraint). All five are actor-isolated `public` methods;
callers `await` each.

### B-1 constraint reminder

NeuronKit reads substrate data exclusively through the GeniusLocusKit estate
surface. It must not import LocusKit directly. The five methods in this
section are the B-1-mandated entry points for the two temporal-read
forwarding paths, the lag-pair derivation path, and the calibration
read/write paths.

### Method contracts

**glkFingerprintsCaptured(in:window:)**

Forwards to `DrawerStore.fingerprintsCaptured(in:)` for the estate identified
by `handle`. Uses the DrawerStore lazy-cache pattern established by
`GeniusLocusKit+ensureDiaryStore.swift`: the store is built from `storages[handle]` (not
`Estate.store`, which is internal to LocusKit) and cached in
`fingerprintStores[handle]`. Returns `[Fingerprint256]` in HLC-ascending
order within the window. Throws `.estateNotOpen` for a stale handle.

The Rust port mirrors this as `EstateCoordinator::glk_fingerprints_captured(
handle, start_epoch, end_epoch)`, which forwards through
`Estate::fingerprints_captured_in` to `DrawerStore::fingerprints_captured_in`
(windows are `(start, end)` epoch-seconds pairs rather than `ClosedRange<Date>`).
The Moment lens (CognitionKit) reads both its primary and comparison windows
through this surface in both ports: neither aria-mcp nor NeuronKit touches the
LocusKit store directly (B-1).

**glkFingerprintBitSeries(in:bit:bucketSeconds:bucketCount:endingAt:)**

Forwards to `DrawerStore.fingerprintBitSeries(bit:bucketSeconds:bucketCount:
endingAt:)` via the same lazy-cache pattern. Returns `[Bool]` of length
`bucketCount`, index 0 = oldest bucket. Throws `.estateNotOpen`, or
`.invalidContent` on invalid parameter values.

**glkEventLagPairs(in:window:lagBuckets:allowedRowIDs:)**

Reads the estate's `UnifiedAuditLog` through `auditLog(for:)` (B-9) and
returns all entries whose HLC physicalTime falls inside `window` as a
HLC-ascending `[TemporalAuditEntry]` in the shape `TemporalCausalityFold`
consumes. Conversion rules:

| `UnifiedAuditValue` | `TemporalFieldCoord.valueRepr` |
|---|---|
| `.bitmap(v)` | `"bitmap:\(v)"` |
| `.string(s)` | `"string:\(s)"` |
| `.integer(v)` | `"integer:\(v)"` |
| `.bytes(b)` | `"bytes:\(b.count)"` |
| `.null` | empty coord list |

Only `.capture` and `.expunge` verbs contribute field coordinates; all other
verbs produce an empty coord list (watermark advance, no causal pairs).
Returns `[]` rather than throwing if no audit log exists for the handle.
Throws `.estateNotOpen` for a stale handle.

The `lagBuckets` parameter is passed through to the caller; it does not
change which entries are returned but signals to the caller which lag-bucket
boundaries to use when feeding the result to `TemporalCausalityFold.fold`.

`allowedRowIDs: Set<String>? = nil` filters by row: when non-nil, only
entries whose `rowID` is in the set are returned (pass
`glkDrawerIDsForEventTimeWindow(in:window:)` to gate by drawer event time);
`nil` returns entries from every drawer in the HLC window.

**glkCalibrationCurve(for:modelID:)**

Returns the `MatrixCalibrationCurve` for `modelID` from independent keyed
calibration records, or `nil` if no observations have been
recorded for that model. Throws `.estateNotOpen` for a stale handle.

**glkRecordCalibrationOutcome(for:modelID:claimedConfidence:succeeded:at:)**

Records one LLM prediction outcome against the calibration curve for
`modelID`. Applies 30-day-half-life lazy decay (math treatise §8) before
recording: the curve's bucket counts are multiplied by
`0.5^(elapsedDays / 30)` computed from the stored `updateTimestamps[modelID]`
and the supplied `now`. One transaction reads and writes the model's twenty
buckets and timestamp. Matrix refresh never writes calibration.
Throws `.estateNotOpen` for a stale handle; frozen estates refuse writes.
The separate persistence-registration API is retired.

### Decay rule (math treatise §8)

Decay is lazy and multiplicative. It is applied at write time by
`MatrixCalibrationRegistry.recordWithDecay`. The factor is
`0.5^(elapsedDays / halfLifeDays)` where `halfLifeDays = 30.0`. Decay is
skipped for sub-day intervals to suppress floating-point noise on rapid
successive calls. Only bucket `count` is decayed; `successRate` is a ratio
and does not change.

### Rust mirror

The Rust port provides a pure function `genius_locus_kit::event_lag_pairs`
and the `record_with_decay` / `apply_decay` methods on
`MatrixCalibrationRegistry` / `MatrixCalibrationCurve`. These are tested
against the same five-event fixture and calibration round-trip as the Swift
port.

### Plan, fetch, compute, select (4.38.0)

Both ports. The union-best recall runs in four stages with one
data structure between fetch and compute, so every signal is read once per
question and a second call of the same question can share the first's reads.

**Plan** (`RecallFetchPlan.make` / `recall_plan::RecallFetchPlan::make`; pure).
The request's TECHNIQUE is its formula under the formula's resolved
parameters plus the lanes it proposes from. One request carries one
technique; under the developer signal log it carries every formula of the
library (the selected one at `selected`). Each technique carries a NEEDS
TABLE (`RecallNeeds`): signals × {propose, fill}, the cross scope (`off`, the
manifest budget slice, the whole pool under the log) and the body rows (tied
rows, cross rows, the MMR rows under a `.full` frame, the returned rows unless
`.bitmapOnly`); the plan's table is the union over its techniques. The cells:
- the frame scan PROPOSES only without a question (ruling 2026-09-28); under a
  question it runs only when the frame names a scope (`.inWing` / `.idIn`),
  whose rows the lexical lane ranks, and proposes nothing;
- `bm25` (depth `SpanRerankStage.lexicalDepth`), `dense` (frontierK per held
  signal), Hamming and the structural fingerprint (frontierK) propose under
  their existing gates; the graph lane proposes from its anchors (depth the
  expansion's total cap);
- the `bm25`, Hamming, `dense`, matrix, graph-score and preference columns are
  FILLED for every pool row: they are min-max normalised over the pool and
  printed in every returned hit's explanation, and the matrix column moves the
  union profile and with it the MMR's λ;
- `span` is filled for every pool row only when something reads the whole
  column: the formula (`readsSpan(parameters:)` / `reads_span`: `weighted`,
  `logBlend`, `rrf`, `rankConsensus`, and the rank-utility formulas at a
  positive `w_span`), the developer log, `.matrixAware` scoring (span presence
  sets the budget's redistribution, the MMR's similarity scale), or the cross
  column (the `legacy` candidate pick orders the cross pool by best lane rank,
  span included);
  otherwise the returned rows alone are scored after selection, for their
  evidence. `signal:encoder` at 0 turns the cell off;
- ratings are read for `weighted` and under the developer log;
- the cross column is scored under a directive of `apply`, under the log (the
  whole pool), or when the formula reads it (`readsCross`).
A Shape lane weight does not turn a proposal off: a `dense:<modelID>` signal at
weight 0 still lists its rows (its fold contributes nothing), as it always has.

**The by-door selector** (manifest key `recall_formula_by_door`, and
`recall_formula_by_door.<wing>` for a frame naming that wing). An Int64 of
sixteen 4-bit nibbles, nibble `d` (bits `4d … 4d+3`) for door index `d`: value
0 = the default, 1 to 12 = the formula library in declaration order (1
`weighted`, 2 `raw`, 3 `discriminative`, 4 `rrf`, 5 `lexical`, 6 `logBlend`, 7
`rankConsensus`, 8 `crossRerank`, 9 `logAgreement`, 10 `softOr`, 11 `softAnd`,
12 `evidence`), 13 to 15 reserved. The door indexes are fixed and never
reassigned: 0 `memory_search`, 1 `recall_shaped`, 2 `recall_precise`, 3
`recall_temporal`, 4 `recall_walk`, 5 `recall_connected`, 6
`recall_distilled`, 7 `recall_vague`, 8 `recall_similar`, 9 `recall_scoped`,
10 `memory_recall_transcript`, 11 `synthesize`, 12 `recall_composed`
(4.68.0); 13 to 15 reserved, and a seventeenth door opens `recall_formula_by_door_2` with the same layout. The
manifest value is a decimal Int64 or a `0x` hex word (its 64-bit pattern); a
malformed value is absent. Resolution: the Shape's formula, else the door's
nibble when non-zero, else `recall_formula` (per wing, then estate), else the
scoring strategy's default. A request with no door or an unlisted door takes
no nibble. A reserved nibble is refused: the plan records the stage
`recall_formula_by_door` and the next source applies. The by-door selector
applies to the union-best lane; the hybrid and corpus-only lanes resolve as
before.

**Fetch** (`recallFetch` / `recall_fetch::run`). Every read the cells name,
once, into `RecallFetched`: the frame scan (when planned); the lexical read at
depth 1000; the query engram and the Hamming lane; the fingerprint lane; the
query embedded once per dense signal (`embedQueryPerSignal`) and the dense
nearest lane with those embeddings; one batched tunnel read and one
frame-matched neighbour load; the lexical lane's admissibility; the content
tie-break; the pool; the fills.
The lane arithmetic that decides the rows (the dense consensus fold, the
admissibility filter, the content tie-break sort, the caps, the merge) runs
in the fetch because the pool read depends on it. Both ports build one pool,
in one order (4.69.0):
1. The pool is every distinct proposal of every lane before the
   presentation caps (§ Pool ceiling): the locus slice, the graph
   neighbours, the lexical list to its depth, the Hamming and fingerprint
   lists over-fetched 4× frontierK, the dense lane, admitted by
   `RecallPoolAdmission` / `admit_recall_pool` under the 65,536 ceiling.
2. The pool is loaded once by id through the frame, without bodies (Swift
   at the frame's level, `.full` under a `.full` frame; Rust at
   `Structured`, its bodies read late). The load decides admissibility
   before the lanes are ranked: a frame-excluded row leaves the lexical and
   Hamming lists, so it takes no lane rank and no cap slot. A row that did
   not load is degraded, never dropped (B-16): after a failed load
   (`pool.getDrawers`, counter `glk.recall.pool.getDrawers_degraded`) no
   list is filtered, every pool row enters the MMR and the rows it was for
   are returned without a drawer.
3. The content tie-break orders each lane list's score ties by body: only
   the TIED rows' bodies are read (a row whose lane score equals another
   row's in the same list), through the frame at `.full`, in one load; a row
   whose body is unknown is keyed by its id. The locus slice's rows key on
   the content they carry.
4. The lexical list to its depth gives every row's lexical score and rank;
   then the caps: BM25 and Hamming to frontierK, the dense lane as its read
   capped it.
5. The merge: one buffer slot per pool row; the capped lists' rows carry
   their lanes' source bits, a row a cap cut carries none, and every column
   a lane did not supply is back-filled (the lexical score, the stored
   engram, the stored dense payloads).
Both ports apply the same lane rules on that load:
- Lane B merges into the Lane A list by id at the higher of the two scores
  (Swift keeps the whole hit of the higher score, its distance included), so a
  row both lanes list takes one place in the frontierK cut and one `hamming`
  rank. Both ports read Lane B with the Shape's binary metric and score it
  `1 − d/256` from the distance clamped to 0…256.
- The graph lane ranks only the tunnel neighbours the frame admits, densely,
  in discovery order: the anchors in order (the lexical list under a
  question, the browse slice without one), each anchor's tunnels in filed
  order with ties broken by tunnel id (the fetch sorts them, both ports),
  within the per-anchor (32) and total (512) caps. A frame-excluded
  neighbour holds no `graph` rank and shifts no admitted neighbour's rank;
  the order does not depend on the frame's ordering or on the order a
  frame-matched load returns rows in. Swift ranks them from its own
  frame-matched neighbour load, Rust from the pool load; a failed load ranks
  no neighbour. The rank feeds the result's lane ranks
  (`GLKRecallResult.laneRanks["graph"]`), the legacy pick and the signal log;
  the graph score is a fixed 0.5, so the score pick reads no graph order.
The bodies a later stage reads come late, for its rows only: the cross
column's pool under a non-`.full` frame, the MMR's working view under a
`.full` frame (Rust: one `get_drawers_at(…, Full)` read of the admissible
pool, failure `pool.hydrateBodies.mmr`), and the returned rows under
`.structured` (one read of the selected rows, failure
`pool.hydrateBodies.return`); under `.full` the returned rows reuse the MMR
view, under `.bitmapOnly` no body is read.
Read-count contract per question: at most one pool load, one tie-content load,
one batched engram read, one payload batch per dense signal, one
span-row read, one ratings read, one body read per late use (`.structured`
cross rows, `.structured` returned rows); zero per-id vector reads, zero
per-id payload reads. Each count is recorded at its call site
(`RecallReadCounts` / `recall_fetch::RecallReadCounts`, the last recall's on
the handle); LocusKit and SynapseKit hand GLK concrete stores with no seam to
wrap.

**Compute** (`recallUnionBest` / `EstateCoordinator::recall_union_best`). The
column stages read the fetched record and write the rows: back-fill (5.85),
matrix (5.6), graph and preference (5.7), sub-span (5.8), span (5.9), cross
(5.95), normalisation, profile, adaptive weights, budget; then the Ranker.
**Select.** The Ranker scores under the selected technique; under the log
every technique is scored over the same rows and each technique's rows
outside its proposal set rank 0 (`everyFormulaScores(rows:context:techniques:)`
/ `every_formula_scores(rows, ctx, techniques)`; a row is in a technique's set
when its rank in any lane the technique proposes from is within that lane's
depth). The MMR, the tie window, the explanation and the hydration of the
returned rows are unchanged.

**The fetch cache** (§ 8.1). Each open estate keeps the last two fetched
records (`RecallFetchCache` / `recall_fetch::RecallFetchCache`). A record
serves a later call whose FETCH KEY is equal (estate, query text, the frame
but its trace limit, frontierK, the BM25 list cap (`RecallSettings.bm25ListCap`
/ `recall_settings::bm25_list_cap`) and the lexical depth, the Shape's binary
and float metrics, its anti-similar lanes and its `dense:<modelID>` weights) while the estate's
recall mutation generation is unchanged and no more than 30 seconds of the
call's `now` have passed; the call then fetches only the cells the record
lacks (span rows, ratings) and computes from the union. Every write verb, duty
run, registration a recall reads through, and manifest provision bumps the
generation (`bumpRecallGeneration` / `bump_recall_generation`), which drops
the estate's cache; the Swift verb gate `requireMounted` bumps for every verb
but the reads. A record is kept only when no read failed in it, the
generation did not move during the call, and the corpus encode drain was idle
at fetch time (a queued job lands its vectors without a write verb). A call
with a single-use test seam armed neither reads nor writes the cache. Closing
the estate drops the cache and the generation.

**Under a question the newest rows never shape the result** (ruling
2026-09-28, both ports). The frame scan does not run under a question unless
the frame names a scope, and when it runs it supplies only the scope: no row
of it takes a `locus` lane rank, the matrix columns take no anchor from its
first row, and its projection never keys a content tie (every tied row's
content comes from the frame-matched load). `withheldBySensitivity` under a
question with no named scope counts the default-sensitivity exclusions among
the question's candidates, every lane's uncut ids each counted once (the pool
load's count in both ports, § Pool ceiling; 0 when the pool load failed), the rule
the corpus-only lane already
follows; the frame scan's count stands for a browse and for a named scope.

## § FAIL_LOUD: Recall-Director Degradation Contract

### Background

The Recall Director is non-throwing by design (spec §7.8.1, LocusKit's
`RecallStream` contract). Before this section was written, recoverable errors
inside lane helpers (store failures, embedding errors, frontier-load errors)
were silenced with `try? ... ?? []`, making it impossible for callers to
distinguish an empty result set from a degraded one. Matrix, graph, and
preference scoring columns silently zeroed when the structured pool load
failed; the query appeared healthy.

### Degradation contract

A Recall Director stage is classified as one of two failure modes:

**Estate-unavailable failure**: the estate handle is stale or the estate is
not open. This throws `GeniusLocusKitError.estateNotOpen` before any lane
runs. No degradation path; the caller must handle the throw.

**Recoverable stage failure**: a store call, vector search, or embedding
call throws while the estate is alive. The query survives on whatever signals
remain. The stage name is appended to `GLKRecallResult.degradedStages` and
a telemetry counter is emitted so per-estate health dashboards can surface
persistent degradation.

### `GLKRecallResult.degradedStages`

A new `[String]` field on `GLKRecallResult`. Empty when every attempted
stage succeeded. Each element is a stage identifier of the form
`<lane>.<operation>`:

| Stage identifier | Trigger | Downstream effect |
|---|---|---|
| `vectorHamming.findNearest` | `VectorStore.findNearest` threw | Vector column absent from hit scores |
| `corpus.embed` | `corpus.embed` threw during sketch compile | Vector lane dark (no engram); same as above |
| `corpus.tombstones` | a CorpusKit tombstone read (`removed(among:)`, `corpus_index_state`) threw in a lane: the frame scan, a candidate lane, or the locusOnly / nodeTreeNative drain | That lane contributed no candidates, so no tombstoned id is served; named once per query |
| `pool.getDrawers` | `estate.getDrawers` threw in step 5.5 of `recallUnionBest` | Matrix/graph/preference columns zero for this query |
| `pool.hydrateBodies.mmr` | `estate.hydrateBodies` threw in step 9.5 | MMR used sourceMask Jaccard proxy instead of content shingles |
| `subSpan.budget` | the step 5.8 aggregate sub-span window budget stopped before every candidate was scored | The unscored candidates keep their stored dense signal; their hits carry the explainer token `subSpan:budget` |
| `unionBest.mmrBudget` | the step 9.5 aggregate shingle budget shortened every body's shingled prefix below the body cap | The MMR compares shorter openings; every body still carries a set |
| `recall.cross_encoder_degraded` | an `apply` rerank directive could not run after the full unionBest pipeline (3.19.0; the reason is on `GLKRecallResult.crossEncoder.reason`) | The incoming order stands; the report says `degraded` |
| `pool.hydrateBodies.return` | `estate.hydrateBodies` threw in step 10.5 | Returned hits carry empty `content` for `.structured` recall |
| `hybrid.getDrawers` | `estate.getDrawers` threw in `recallHybrid` frontier load | BM25/vector-only hits absent; locus-indexed hits unaffected |
| `corpusOnly.getDrawers` | `estate.getDrawers` threw in `hydrateHits` | Result set empty (all fused candidates need this load) |
| `locus.liveRows.readFailed` | LocusKit `recall` bounded corpus scan failed (surfaced via `RecallStream.degradedStages`) | Locus lane contributed no rows for a reason OTHER than empty estate |
| `locus.roomFingerprints.readFailed` | LocusKit `recall` fingerprint-pruning room-fingerprint enumeration failed | as above (pruning path) |
| `locus.roomDrawerRead.readFailed` | LocusKit `recall` surviving-room drawer read failed | as above (pruning path) |
| `locus.bitmapEval.failed` | LocusKit `recall` bitmap evaluator threw | as above |

The four `locus.*` stages originate at the LocusKit `recall` boundary (LOCUSKIT
SPEC § 5 B-3): a failed internal read names the stage on `RecallStream`, and the
RecallDirector merges `stream.degradedStages` into `GLKRecallResult.degradedStages`
in every locus-draining lane (`locusOnly`, `hybrid`, `unionBest`, and the
CorpusOnly no-corpus degrade, which runs the `locusOnly` lane). This is how a FAILED locus recall is
distinguished from a GENUINE-EMPTY estate (which records nothing).

#### Scoring-fallback stages

A second class of `degradedStages` identifier names a SCORING FALLBACK: the
caller requested a scoring strategy that is not a distinct implementation in
the active lane, so the director applied a simpler combiner. The query
succeeds; the stage is recorded so the caller can tell the requested scoring
was not the one applied (replacing what was previously a silent downgrade).
The genuinely-implemented combos record nothing: `unionBest` + `matrixAware`
is the full weighted pipeline; `unionBest` + `discriminative` is RRF scaled
by the dense saturation discount (a real implementation); `hybrid` /
`corpusOnly` + `rrf` is real RRF fusion; `locusOnly` / `hybrid` /
`corpusOnly` + `raw` is the raw merge.

| Stage identifier | Trigger | Applied fallback |
|---|---|---|
| `locusOnly.matrixAware` | `matrixAware` requested on `locusOnly` (no matrix pass) | raw bitmap-evaluator ordering |
| `corpusOnly.matrixAware` | `matrixAware` requested on `corpusOnly` (no matrix pass; with a Corpus; with none, see `corpusOnly.degraded`) | RRF fusion of BM25 + vector |
| `hybrid.matrixAware` | `matrixAware` requested on `hybrid` (no matrix pass) | three-way RRF fusion |
| `unionBest.rrf` | `rrf` requested on `unionBest` (no distinct RRF fusion across lane scores) | raw (`buffer.final`) lane-normalised score |
| `locusOnly.discriminative` | `discriminative` requested on `locusOnly` (no dense lane) | raw bitmap-evaluator ordering |
| `corpusOnly.discriminative` | `discriminative` requested on `corpusOnly` (no discrimination pass; with a Corpus; with none, see `corpusOnly.degraded`) | RRF fusion of BM25 + vector |
| `hybrid.discriminative` | `discriminative` requested on `hybrid` (no discrimination pass) | three-way RRF fusion |
| `corpusOnly.degraded` | `corpusOnly` requested with no Corpus under `allowDegraded` (under `failClosed` the call refuses with `recallLaneUnavailable(.corpus)`) | the LocusOnly recall under a LocusOnly plan, listed first; its LocusOnly scoring stages are renamed `corpusOnly.*` |

Both ports emit the identical stage strings. The no-corpus paths keep the
requested mode's stage name: `corpusOnly` with no Corpus under
`allowDegraded` runs the LocusOnly recall, records `corpusOnly.degraded`
first and renames its scoring stages to `corpusOnly.*`; `hybrid` with no
Corpus fuses its locus lane alone under its Shape weight (a VectorStore alone
changes nothing) and records the `hybrid.*` stage for the scoring requested.
`unionBest` + `matrixAware` never records a fallback even on an estate with
no corpus/vector: the weighted pipeline runs with zero
matrix columns, a real path, not a degrade. `unionBest` + `discriminative`
is also a real implementation: when no dense lane runs the factor is 1.0 and
the result is byte-identical to `rrf`, but no fallback stage is recorded.

#### Signed-weight fusion steering

`GLKRecallRequest.recallShape` (optional `RecallShape`) makes the RRF fusion
STEERABLE without changing the fusion algorithm. The fused score becomes
`fused(id) = Σ_L w_L · 1/(k + rank_L(id) + 1)` with `k = 60`, where each lane
`L` carries a SIGNED weight `w_L` from `RecallShape.laneWeights` keyed by a
stable lane identifier (`locus`, `bm25`, `hamming`, and `dense:<modelID>` for
each held whole-record signal; the dense keys are compiled in every build of
both ports). A lane whose key is absent defaults to `1.0`.

| Weight | Name | Effect |
|---|---|---|
| `w > 0` | FORWARD | the lane votes; larger `w` amplifies its rank mass (`1.0` neutral) |
| `w == 0` | EXCLUDE | the lane contributes nothing; an id whose only source is the excluded lane is dropped |
| `w < 0` | SUPPRESS | the lane's rank mass is SUBTRACTED, demoting a candidate it ranks high |

EXCLUSION (`w==0`) and SUPPRESSION (`w<0`) are DISTINCT operations and are
conformance-tested as such; neither is anti-similarity retrieval (which would
change which candidates the store returns: deferred to the per-signal anti-similarity lane, `floatFarthestPerSignal`).
Steering applies to the lanes that route through the weighted RRF combiner,
`hybrid` (locus/bm25/hamming) and `corpusOnly` (bm25/hamming), AND to the
`unionBest` lane, which is the only lane where the per-signal dense float
signals fuse (the fold below is compiled in every build of both ports: neither
package declares a `WholeRecordDense` trait or a `whole-record-dense` feature;
the Swift target links CorpusKit's `CorpusKitWholeRecordDense` product and
imports it unconditionally, and the Rust crate calls `corpus-kit`'s float
query surface with no `cfg` gate):

- **UnionBest dense consensus fold.** Each per-signal dense list, tagged by its
  `modelID`, is scaled by `w = weight("dense:<modelID>")`. `w==0` excludes the
  signal entirely (leave-one-out: no reciprocal-rank term, and its cosine is
  withheld from the aggregate `dense` column); `w<0` subtracts the signal's rank
  mass (demotion); only forwarding `w>0` signals raise the aggregate `dense`
  cosine. The consensus boost `max(0, total − best)` is computed over the SIGNED
  weighted terms; at all-1.0 it reduces exactly to the unweighted fold. An
  excluded signal no longer claims per-hit `denseSignals:` provenance; a
  suppressed signal still does (it contributed subtracted mass).
- **UnionBest weighted-column score.** The fixed lanes `locus`/`bm25`/`hamming`
  and the aggregate `dense` key additionally scale their column contributions on
  top of `RecallWeights.adaptive`: `w==0` zeroes a lane's column, `w<0` subtracts
  it. The matrix/graph/preference columns are ALSO shape-steerable:
 `fieldFit`, `coOccurrence`, `temporal`, `graph`,
  and `preference` each scale their column with the same signed semantics, also
  composed on top of `RecallWeights.adaptive`. The combined matrix term
  `weights.matrix · (coOccurrence + temporal) · 0.5` is split so `coOccurrence`
  and `temporal` steer independently (each carries half the matrix budget); the
  neutral 1.0/1.0 path preserves the exact pre-steer combined expression, so a
  nil/all-ones shape is byte-identical. These five matrix keys are active ONLY in
  the `.matrixAware` weighted score: a NO-OP under `.raw`/`.rrf`, which read the
  lane-normalised rank score directly and never run the weighted formula. (Both
  ports populate `graph`/`preference` from a registered `GraphCache` /
  `PreferenceStore`; with a cache registered, steering those keys moves the live
  columns identically cross-port. Absent a cache the columns read 0.0 on both
  ports: the correct fresh-estate behaviour. The cache PRODUCERS remain absent
  in both ports.) See the recall-shape contract D-4 for the full cross-port boundary.
- **UnionBest column-budget keys (`signal:*`).** Where the per-lane keys
  above SCALE a column's term, the `signal:` namespace steers the column's
  BUDGET: `signal:locus`, `signal:bm25`, `signal:vector` (the Hamming + dense
  pair), `signal:span` and `signal:cross` (4.31.0: the span and cross columns,
  absent and redistributed on a recall that scored no row), `signal:fieldFit`,
  `signal:matrix` (the coOccurrence + temporal pair), `signal:graph`,
  `signal:preference`, and `signal:agreement`; `signal:encoder` (2.21.0) is the
  span column switch: `0` leaves the column unscored, it has no budget slice; `signal:facts` (4.21.0) is the `facts.vectors` signal's stage
  switch, likewise without a budget slice, read by no stage until the recall
  signal registry is built (§ FACT_VECTORS). Since 2.21.0 an ABSENT key resolves through
  `RecallShape.defaultWeight(for:)` / `RecallShape::default_weight`: `1.0` for
  every key except `signal:vector`, whose default is `0`, the whole-record
  vector column (Hamming + dense) is out of the fused score unless a shape sets
  the key (Encoder Rerank Program ruling: the span rerank stage carries the
  semantic signal), so a nil shape, an empty shape and `no_vector` fuse
  identically. A key at `0`
  EXCLUDES the whole column: its `RecallWeights.adaptive` budget leaves the
  included total and the remaining included columns are scaled by
  ρ = `total / includedTotal`, so the included columns keep summing to the total
  the optimizer assigned instead of standing as a zero term that silently
  inflates the fixed agreement and pinned bonuses (0.05). ρ is carried on the
  resolved budget as `redistribution` (1.0 when nothing is excluded) and step 10
  multiplies the MMR similarity term by it (see "Post-hydration shingle MMR"):
  exclusion changes the score's magnitude, never the relevance-versus-diversity
  balance the MMR admits candidates on. `1.0`/absent is neutral (the
  resolved budget is byte-identical to `RecallWeights`), `<0` suppresses and
  other positive values scale, neither triggering redistribution. Preference
  draws the graph slice (RecallWeights has no preference field), and
  `signal:agreement` has no budget slice: excluding it removes the bonus and
  redistributes nothing. The resolution is the pure function
  `RecallSignalBudget.resolve` (Swift) / `RecallSignalBudget::resolve` (Rust),
  pinned by seven shared f32 vectors on both ports. The keys are active ONLY in
  the `.matrixAware` weighted score.
- **Empty-store exclusion (automatic).** Independently of any
  shape, a column whose signal store is empty for the recall is excluded with
  its budget redistributed, exactly as a `signal:*` key at `0` would do. Absence
  is read from the normalised buffer columns (an all-zero column is "no
  measurement"; a non-zero uniform column normalises to 0.5 and is NOT absent):
  `fieldFit`/`matrix` when no MatrixTier is registered or it produced no
  measurement, `graph` when no candidate has a graph score, `preference` when
  no candidate carries a mark, `span` and `cross` when no candidate was scored
  (the columns read NaN throughout). Two columns are absent by construction:
  - `locus` whenever the request carries query text. The locus column is the
    candidate's rank in the frame's `filedAt DESC` slice, and the pool is
    frame-filtered at step 5.5, so for a text query the column measures recency,
    not relevance. Without query text the recency rank is the requested
    ordering (a structured browse) and the column stays.
  - the matrix columns whenever the frame carries no bitmap predicates. The
    matrix anchor (`queryCoords`) is the top locus row's field signature, which
    is a QUERY signature only when predicates constrain that row; without
    predicates it is the newest drawer, and step 5.6 does not run.
  Measured on the aggregate ConvoMem wing (13,817 imported drawers, 120 seeded
  queries): excluding the locus column alone lifted nDCG@10 by 0.138 against
  its control, while excluding fieldFit, matrix, graph or preference moved it
  by at most 0.0005; the locus recency rank is the column that made
  `.matrixAware` (0.318) lose to `.raw` (0.431). The matrix anchor rule is
  correctness, not the measured cause.

A `nil` shape (or an all-1.0 shape) is BYTE-IDENTICAL to the prior uniform
fusion in EVERY lane including `unionBest` (the back-compat contract, proven by
conformance on both ports). `RecallShape` may also override the candidate-pool
depth via `frontierK`, clamped to the engine's `[64, 256]` envelope. Both ports
implement the identical signed formula and clamp.

#### Per-call frontier-K override (`GLKRecallRequest.frontierK`)

`GLKRecallRequest.frontierK` (Swift `Int?` / Rust `Option<usize>`) is a
per-call candidate-pool depth override with the HIGHEST precedence in the
three-level resolution order:

  1. `request.frontierK`: per-call, set directly on the request (highest).
  2. `recallShape.frontierK`: shape-level pool override.
  3. Engine formula: `min(max(limit × 4, 64), 256)` (lowest).

Like the shape-level override, the per-call value is clamped to
`[RecallShape.frontierKFloor, RecallShape.frontierKCeiling]` = `[64, 256]`
before the plan is built; a value outside the envelope degrades to the
nearest bound rather than failing. A `nil` value (the default) falls through
to the shape or engine formula. Use this when a recipe drives the pool size
from a runtime parameter but does not need to steer lane weights.

Both ports apply the same three-level resolution in the same order.

#### Anomalous-flag admission gate (`GLKRecallRequest.anomalousFilter`: §11.18)

`GLKRecallRequest.anomalousFilter` (Swift `Bool?` / Rust `Option<bool>`) is an
optional admission filter applied to recall hits BEFORE scoring:

- `nil` (default): no filter; all hits pass through (passthrough gate).
- `true`: admit only hits whose hydrated drawer has `isAnomalous == true`
  (bit 26 of `operationalBitmap` set). Hits without a hydrated drawer
  (`hit.drawer == nil`, e.g. bitmapOnly hydration) pass through unconditionally.
- `false`: exclude hits whose hydrated drawer has `isAnomalous == true`.
  Same nil-drawer passthrough as above.

The gate is applied centrally in `recall(_:_:now:)` / `recall_scored` after all
lane results are collected, before trace writes and the dreaming enqueue. A
new `GLKRecallResult` is built with the filtered hit list; `laneRanks` and
all other result fields are preserved verbatim. External-origin recall on a
frozen handle writes no reward-cycle recall traces and enqueues no dreaming
work, so frozen recalls feed no reward-cycle traces (see maintenance below).

`anomalousFilter` does NOT interact with `frontierK`, `recallShape`, scoring,
or any other request parameter. It is purely an admission gate on the final
pre-scoring candidate list.

Rust: `with_anomalous_filter(filter: bool) -> Self` builder method.

**Behavioral contract:** when `anomalousFilter == nil`, the result is
byte-identical to an identical request with no filter set, the code path
skips the filter block entirely. Tests must verify this passthrough property.

#### Reward traces leave the reply path

A recall's reply never waits on the estate's transaction gate for its reward
traces, in both ports (ADR 0222). An external-origin recall on a non-frozen
handle builds its trace rows as before (LOCUSKIT_SPEC B-10, B-10a), each stamped
`recalledAt` = the recall's `now`, and puts them on the per-estate queue as one
QueueKit job under `stream_id="recall-trace"`, beside the dreaming item
(NEURONKIT_SPEC § 12.2), before it replies. The job's payload is the recall's
full `RecallTraceItem` rows exactly as the inline path built them, every field
`insertRecallTraces` writes, so the writer inserts the same rows the inline path
would have. The trace job is not under the dreaming item's two-distinct-ids
guard: a one-row recall still queues its trace. A failed trace-job enqueue is the
`recall.trace_write_failed` stage on that reply; a failed dreaming-item enqueue
stays a log line, not a stage.

GLK's background writer (`writeQueuedRecallTraces` / `write_queued_recall_traces`)
moves queued jobs into `recall_trace` through `insertRecallTraces`, up to 8
recalls per transaction. It is background work under § Calm scheduling: it reads
the `ForegroundGate` before each transaction and, while the gate is held, gives
way with no write that pass. A batch that fails is retried one job per
transaction, so only the failing recall stays queued; its job is released at the
end of the pass and the writer logs the failure. A row whose id is already in
`recall_trace` counts as written and its job is acked, so a replay after a commit
whose ack was lost does not stick. A job whose `recalledAt` is not ISO 8601 text
is replied `Blocked` and writes no row. The writer's driver is the standing
signal `RecallTraceWriteSignal` (`recall-trace-write`, every 30 s), which is not
in the default set: the host registers it for each estate. A pass that writes
nothing while jobs are pending backs off as § Calm scheduling says: 60 s first,
doubling to 1 h, and back to 30 s after a write; a pass that gives way keeps its
wait (ADR 0256).

Queued traces count as written:
- `markRecallUsed` covers the traces of every recall whose reply came before it,
  written or still queued;
- every reader of `recall_trace` (the end-of-day tournament, the reward sweep, the
  REM cycles, `consolidationSweepReport` and `pruneRecallTraces`) first drains the
  `recall-trace` stream.

Status: built in both ports in GeniusLocusKit's recall-trace change, not yet on
develop; on develop the recall still inserts its traces in a serializable
transaction before the reply. AriaMcpKit does not register
`RecallTraceWriteSignal` yet, so until it does the queued traces are written
when a reader drains them.

#### Anti-similarity steering

The field, the hook and the presets that use them compile in every build of
both ports; there is no `WholeRecordDense` trait or `whole-record-dense`
feature.
`RecallShape.antiSimilarLanes` (Swift) / `anti_similar_lanes` (Rust) is a set of
DENSE lane keys (`dense:<modelID>`) whose OBJECTIVE flips from nearest to
FARTHEST. In the `unionBest` dense lane, a lane in this set queries CorpusKit's
`floatFarthestPerSignal` instead of `floatNearestPerSignal`: it surfaces the
most DISSIMILAR sources ("find things UNLIKE this") and forwards them as that
signal's voters in the SAME N-way RRF/consensus fold. This is DISTINCT from a
negative weight:

- **Anti-similarity** changes WHICH candidates the store returns (the farthest),
  then forwards them: a drawer the lane never retrieved under nearest can now
  carry dense provenance.
- **A negative weight** keeps the NEAREST candidates and SUBTRACTS their rank
  mass (demotes the similar): it never retrieves a far drawer.

The two compose: a lane can be anti-similar AND signed (forward the dissimilar at
any strength, or suppress the dissimilar). An EMPTY set (or a `nil` shape) keeps
every lane nearest and is BYTE-IDENTICAL to the pre-antisim fusion (back-compat,
proven on both ports). Only `dense:<modelID>` keys are honoured (the fixed lanes
have no farthest variant). The distinctness invariant (anti-similar+positive ≠
nearest+negative) is conformance-gated on both ports.

#### Named preset roster (RecallShape.preset)

`RecallShape.preset(_:)` (Swift) / `RecallShape::preset` (Rust) resolves a roster
NAME to a documented signed-weight shape, so a recipe or an AI can pick a
deterministic steering vector by name instead of constructing one. `presetNames` /
`PRESET_NAMES` is the discoverable roster for the compiled build; `presetDescription` /
`preset_description` is the one-line emphasis text the ARIA tool surfaces.

A preset is a WEIGHT VECTOR over the existing fusion: it introduces NO new
substrate math, and every key it sets is a key the fusion already reads (the
signed-weight semantics above). `"balanced"` and any unknown name resolve to
`nil`/`None` (the uniform, unsteered fusion) so the resolution of "balanced" and
of an unknown name are deliberately the same (run with no steering). The roster:

- `balanced`: uniform (nil).
- `precise`: bm25 + dense up with a narrow frontier.
- `broad`: all retrieval lanes up, frontier widened to the ceiling.
- `lexical`: bm25 up with dense + hamming excluded.
- `not_lexical`: bm25 excluded.
- `fast`: hamming only, dense excluded.
- `jaccard`: binary lane scores Jaccard set-overlap/union instead of Hamming
  (length-normalized); all other lanes neutral.
- `structural`: locus up.
- `temporal` / `connection` / `field` / `preference`: the matrix/graph/preference
  column up (matrixAware scoring only).
- `anti_redundant`: bm25/hamming at -0.5 with a narrow frontier.
- `session_hybrid`: hybridRecall scoredLane path with temporal-window + speaker-
  aware post-processing; bm25 + dense + temporal amplified.
- `temporal_connection`: temporal 1.5 + coOccurrence 1.5; both matrix columns
  amplified together (matrixAware scoring only).
- `field_preference`: fieldFit 1.5 + preference 1.5; field match and user
  preference compound (matrixAware scoring only).
- `no_locus` / `no_field_fit` / `no_matrix` / `no_graph` / `no_preference` /
  `no_agreement` / `no_bm25` / `no_vector`: column-exclusion ablation presets:
 each sets exactly one `signal:*` key to `0`, excluding that
  column of the matrixAware weighted score with its budget redistributed.
  Candidates from the excluded lane still enter the pool; only the scoring
  column is excluded and its budget redistributed. They exist so a harness arm
  can measure ranking WITHOUT a column through the ARIA verb that carries a shape
  (`moot_recall_shaped` takes a preset name, not an inline shape). Since 2.21.0
  `no_vector` names the default explicitly (the vector column is out unless a
  shape asks for it).
- `no_encoder` (2.21.0; 4.28.0): `signal:encoder` at `0`: the span column is
  left unscored. The column is fused into nothing, so the `weighted` order
  equals `no_vector`'s either way; the ablation removes the column's data
  (no `span` on any hit, null in the log). The name `cross_encoder` is RESERVED
  for the cross-encoder hook and is deliberately absent from the roster
  (unresolvable, so the tool rejects it as unknown) until an implementation lands.
- Whole-record dense presets, in the roster of every build of both ports (no
  `WholeRecordDense` trait or `whole-record-dense` feature exists). Swift
  `RecallShape.presetNames` and Rust `RecallShape::PRESET_NAMES` hold the same
  nine: `conceptual` (the whole-record distributional lanes up and bm25 down),
  `associative` (RI up with a wider frontier), `consensus` (every held
  whole-record signal up, narrow frontier), `ri_forward` (the random-indexing
  lane up, the other distributional signals excluded), `lsa_forward` (the LSA
  lane up, the other distributional signals excluded), `anti_redundant_ri`
  (the anti_redundant suppression with the RI lane inverted to farthest),
  `anti_redundant_lsa` (the anti_redundant suppression with the LSA lane
  inverted to farthest), `float-l2` and `float-dot` (the whole-record float
  lane scores L2 distance or negative dot product instead of cosine).
- `whole_record_baseline` (every held whole-record signal at 1.0 over the
  default frontier; the audition arm the harness measures the span stage
  against): known gap. It is documented, not in either port's roster; an
  unknown-preset request is rejected.

The weights are SENSIBLE, DEFENSIBLE starting points the quality optimizer tunes
later: they are NOT canon. A preset's contract is its DIRECTION (which lanes it
forwards/excludes/suppresses/inverts and how it bounds the frontier), not the
literal float. Leave-one-out ablation is reachable WITHOUT a dedicated preset:
take any forward shape and zero one `dense:<modelID>` key. The dense per-signal
keys are surfaced as `RecallShape.DenseSignal.*` / `RecallShape::DENSE_*`
constants so a provider-id typo is a build error, not a silent no-op. Roster
resolution is conformance-gated on both ports (`RecallShapePresetTests+*.swift` /
`recall_shape_presets.rs`).

### Telemetry counters

Each degraded stage emits a `glk.recall.<stage>_degraded` counter tagged
with `estate_id` (and `lane` where a stage spans multiple lanes). Metric
names are constants on `GLKMetricName`:

- `glk.recall.vectorHamming.findNearest_degraded`
- `glk.recall.corpus.embed_degraded`
- `glk.recall.pool.getDrawers_degraded`
- `glk.recall.pool.hydrateBodies.mmr_degraded`
- `glk.recall.pool.hydrateBodies.return_degraded`
- `glk.recall.hybrid.getDrawers_degraded`
- `glk.recall.corpusOnly.getDrawers_degraded`

Scoring-fallback counters (same `estate_id` tag):

- `glk.recall.locusOnly.matrixAware_degraded`
- `glk.recall.corpusOnly.matrixAware_degraded`
- `glk.recall.hybrid.matrixAware_degraded`
- `glk.recall.unionBest.rrf_degraded`
- `glk.recall.locusOnly.discriminative_degraded`
- `glk.recall.corpusOnly.discriminative_degraded`
- `glk.recall.hybrid.discriminative_degraded`

With no Corpus, `corpusOnly` + `matrixAware` or `discriminative` emits the
`locusOnly.*_degraded` counter in both ports.

### Test seam protocol

Each stage has a single-use `_testForce*Error` property on the `GeniusLocusKit`
actor, injected via `_inject(…:)` convenience methods visible to
`@testable import GeniusLocusKit`. Each seam is consumed (set to nil) on
the first recall call that reaches that stage's code path, so subsequent
calls behave normally.

### Relationship to `denseLaneStatus`

`denseLaneStatus` (Step 4.5, dense float lane) predates this section and
follows the same pattern but is specific to the dense float lane's
`FloatLaneOutcome` type. `degradedStages` generalises the pattern to all
remaining class-B sites. Both fields are present on `GLKRecallResult`;
they describe independent failure surfaces.

### Rust parity stage map

The Rust recall paths (`recall_union_best` over `recall_fetch::run` for
UnionBest, `recall_scored_multi_lane` for Hybrid and CorpusOnly) are the
twins of Swift's: the same pool, reads and stages (4.69.0). Where each Swift
stage identifier is raised in the Rust port:

| Swift stage ID | Rust present? | Rust disposition |
|---|---|---|
| `vectorHamming.findNearest` | YES | Both paths push the stage ID and emits the `VECTOR_HAMMING_DEGRADED` counter on `VectorStore::find_nearest` failure |
| `corpus.embed` | YES | Both paths push the stage ID and emits the `CORPUS_EMBED_DEGRADED` counter on embed failure |
| `corpus.tombstones` | YES | A lane whose tombstone read fails contributes no candidates and the stage is pushed once per query: the Hamming and fingerprint lanes of `recall_scored_multi_lane` (on `LiveReadError::Tombstones`; the Hamming arm does not name `vectorHamming.findNearest` for it), the `recall_scored_locus_only` drain, and the union-best fetch's reads (`recall_fetch::run`, `note_tombstone_failure`, which also sets `transient_failure`). The BM25 lane names no stage on a failed read in either port; both surface an error out of recall |
| `pool.getDrawers` | YES | The union-best fetch loads its pool (every lane's proposals before the caps) by id through the frame (`get_drawers_matching_frame`, `Structured`); a failed load pushes the stage and emits `POOL_GET_DRAWERS_DEGRADED` (`glk.recall.pool.getDrawers_degraded`), no lane list is filtered, every pool row enters the MMR and the rows it was for are returned without a drawer, as in Swift |
| `pool.hydrateBodies.mmr` | YES | Under a `Full` frame the MMR working view is one late `get_drawers_at(…, Full)` read of the frame-admissible pool's bodies (the pool loads body-free); a failed read pushes the stage, emits `POOL_HYDRATE_BODIES_MMR_DEGRADED`, and the MMR runs on the sourceMask proxy |
| `pool.hydrateBodies.return` | YES | Under a `Structured` frame the returned rows' bodies are one late `get_drawers_at(…, Full)` read of the selected rows; a failed read pushes the stage, emits `POOL_HYDRATE_BODIES_RETURN_DEGRADED`, and the hits carry empty content. Under `Full` the returned rows reuse the MMR view; under `BitmapOnly` no body is read |
| `hybrid.getDrawers` | YES | The Hybrid path loads the lane candidates its locus scan did not return by id through the frame; a failed load pushes the stage, emits `HYBRID_GET_DRAWERS_DEGRADED`, and those candidates are kept without a drawer (B-16) |
| `corpusOnly.getDrawers` | YES | The CorpusOnly path loads every candidate by id through the frame (no locus scan); a failed load pushes the stage, emits `CORPUS_ONLY_GET_DRAWERS_DEGRADED`, and the candidates are kept without a drawer (B-16) |

**Hit provenance and explanation (both ports, 2.16.0).** For every hit
the scored path returns, `sources` names the candidate-SUPPLY lanes only:
locusBitmap, locusGraph, corpusBM25, vectorHamming, vectorDense, with an
empty set falling back to locusBitmap. The matrix, graph, and preference
columns are scoring signals; they travel in the score vector, never in
`sources`. `explanation` is filled per mode: UnionBest hits carry the
`RecallExplainer` block (Swift `RecallExplainer`, Rust
`recall_explainer::explain`) of four lines, `sources: <sorted raw values |
none>`, `score: <every column to two decimals> agreement=… final=…[ span:<best
span index>:<cosine to 3 dp>]` (the trailing `span:` token only on a hit the
span rerank stage scored, 2.21.0), `mode:
<effective mode> | scoring: <request scoring>`, `why: <content query |
bitmap filter match>[; BM25 and vector weighted high][; dense float cosine
match][; MatrixO cluster preserved][; temporal pattern matched][; graph
coherence signal active]`, followed by `denseSignals: vectorDense:<id>, …`
when the dense lane voted for the hit; Hybrid and CorpusOnly hits carry
the sorted source raw values; the locus-only fallbacks carry
`["locusBitmap"]`. The lines are what `moot_memory_search` prints under
each row for `explain: true`, and both ports assert them against
`Tests/Conformance/recall_explainer_fixture.json`.

**Scope-first lexical read, lane 2 (both ports, 4.17.0; identity scopes
4.20.0).** When the recall frame's filter chain carries an `inWing` predicate
at any depth, or an `idIn` / `IdIn` identity set (LOCUSKIT_SPEC B-11b), the
unionBest lexical lane ranks the scope's own drawers: the admitted rows the locus lane
read under the whole chain are the candidate set, and the lexical call is
`bm25TopKBySource(query:limit:within:)` / `bm25_top_k_by_source_within` at
`lexicalDepth` (CORPUSKIT_SPEC B-16a). Without a wing the lane reads exactly as
before. The rule exists because a wing-scoped recall over an estate of thousands
of small wings was filtering the estate-wide top 1,000 after the cut: a generic
query's 1,000 best drawers lay in other wings and the scope returned nothing,
and the two ports broke the cut's ties differently (2026-09-22). A wing is
scoped like a file of its own; the ports agree on the scoped order because the
scoped read is the exact scan.

**Scope-first semantic lanes, lanes 3 and 5 (both ports, 4.65.0).** Under the
same named scope (`inWing` at any depth, or `idIn` / `IdIn`) the Hamming lane
(Lane A, the query engram at 4× frontierK under the Shape's binary metric),
the structural fingerprint lane (Lane B) and the dense lane (nearest per
signal, and farthest for an anti-similar signal, at frontierK) rank ONLY the
scope's drawers, the admitted rows of the frame scan, and take their top-k
from those. The scope is applied before each lane's cut, never after it: the
lanes previously took their top-k from the whole estate and dropped the
out-of-scope rows only when the pool loaded, and a generic question's
estate-wide head lies in other wings, so a wing-scoped recall kept few or no
semantic candidates while BM25 and the graph lane already read within the
scope. The binary lanes read the scope's stored engrams (vector index 0) in
one batched `VectorStore.vectors(forItemIDs:modelID:vectorIndex:)` /
`vectors_for_item_ids` call per lane, the read the Hamming back-fill makes,
and rank them in GLK (`scopedBinaryNearest` / `scoped_binary_nearest`):
Hamming by popcount distance, Jaccard by `EngramLib` similarity carried as the
match's score with `distance = round((1 − score) × 256)`, the values the
back-fill writes; nearest first, ties by drawer id ascending, cut at the
lane's limit; a stored payload that is not an engram is skipped. The dense
lane calls CorpusKit's scoped reads (`floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:within:)`
/ `float_nearest_per_signal_with_discrimination_within`, and the farthest
twins; CORPUSKIT_SPEC B-16c). Every later step (the content tie-break, the
caps, the consensus fold, the pool, the fills) is unchanged, and each lane
still makes one read (`RecallReadCounts` counts the scoped read where it
counted the estate-wide one). Without a named scope the lanes read exactly as
before. Both ports produce the same candidates in the same order for the same
input: the same scope, the same per-row values, the same sort. Cost: each
scoped read is linear in the scope, the order of the frame scan that produced
the scope; there is no size threshold that switches a large scope back to the
estate-wide index, because the estate-wide nearest read above the HNSW
threshold is approximate, so no over-fetch of it filtered to the scope is
guaranteed to equal the scope's exact top-k.

**Span column, step 5.9 (both ports; 2.21.0 Encoder Rerank Program, as ruled
2026-09-29 in 4.28.0).** The unionBest lexical lane runs its internal BM25 call
at depth 1000 (`SpanRerankStage.lexicalDepth` / `span_rerank::LEXICAL_DEPTH`),
never at a multiple of `frontierK`: the `[64, 256]` clamp bounds the candidates
the lane proposes, and the depth-1000 read back-fills every row's `bm25`
column and lexical rank (step 5.85). After the merge, when the lifecycle has
registered a span encoder for the estate
(`registerSpanRerank(_:spanVectors:head:for:)` / `register_span_rerank`), the
query has text, and `signal:encoder` is not `0`, the stage encodes the query
ONCE, reads the serving-generation int8 span rows of EVERY buffer row under
the encoder's registry model id, and scores each row by the best
`Σ u_i × q_i × scale` over its spans (no renormalisation; the lowest span
index wins an exact tie). That cosine is the row's `span` column, an atomic
column fused into no other lane; a row with no span rows under the active
model stays not scored. Each scored row's returned hit carries `spanHit` /
`span_hit` (best span index, word bounds, cosine, and the row's lexical rank,
`Int.max / 2` when the lexical read did not list it) for the composer's
evidence snippet, the explainer's `span:` token and the packager's
lane-agreement signal. The hit also carries its best span row's
`contentVersion` / `content_version`. `RecallHit.spanText()` / `span_text()`
gives that span's verbatim text, on demand, for a rendered row only, never in
the stage: the content from the first character of word `bestSpanStart` to the
last character of word `bestSpanEnd - 1`, cut from the unprojected
`drawer.content` at CorpusKit's UTF-8 word ranges and widened outward to whole
extended grapheme clusters. There is no text (the caller falls back) when the
version is empty or differs from `SpanContentVersion.fnv1a64(content)` /
`span_content_version(content)` (bitmap-only hydration included, whose content
is empty), or when the bounds are empty or fall outside the content's word list. Generic
ranking still ignores the version. Parity: the shared vector
`packages/kits/GeniusLocusKit/Tests/Fixtures/span_text_vectors.json` (S-493
item 3, S-495). A stage failure (encoder or row read) leaves the column
unscored, records `spanRerank` on `degradedStages`, and surfaces no error
(sheet §7 failure contract). `no_encoder` leaves the column unscored. Parity:
the shared fixture `SynapseKit/Tests/Fixtures/encoder/span_rerank_parity.json`
(50 dim-8 span rows, 20 queries, one list of 30 items, the span order with
each item's best span and cosine; ties within 1e-4 cosine are the ruled
tolerance) is asserted by `SpanRerankParityTests.swift` and
`rust/tests/span_rerank_parity.rs`; the column-in-lane behaviour by
`SpanRerankStageTests.swift` and `rust/tests/span_rerank_stage_parity.rs`.

**Cross column, step 5.95 (both ports; 3.19.0 stage, as ruled 2026-09-29 in
4.28.0; `CROSSENCODER_SPEC.md`).** The pair classifier's best logit per row is
an atomic column fused into no other lane. It is scored when the request
carries a `rerankDirective` / `rerank_directive` of `apply` (Route 1 of the
recall router, or the transcript operation's own), when the recall signal log
is configured, or when the selected formula reads the column; otherwise the
column stays not scored and no scorer loads. An apply with a packaged profile
still widens the lanes' presentation cut to `limits.pool` (the lane request's
limit; `frontierK` is unchanged) and the hits are re-cut to the caller's
limit after the lane. The pool is the frame-admissible rows of the candidate
buffer in the server's candidate pick order (§ Recall settings), cut at
`limits.pool`; the first `limits.head` of them are paired with up to
`cross_encoder_spans` span texts (their stored span rows ranked by cosine
against the query when a span source is registered, else Spanner windows of
the content, read for the pool only) and scored by the packaged classifier
(`scoreCrossColumn` / `score_cross_column`). A directive of `apply` whose
stage applied selects the Ranker's `crossRerank` formula, so the scored rows
lead by logit and the unscored rows keep their order below. The strict
transcript recipe admits only eligible transcript rows to the pool and the
returned page carries no other row. The limits are the server's recall effort
level (§ Recall settings; low is the profile's 50 / 30 / 3), each replaced by
the manifest key when present: `cross_encoder_pool` and `cross_encoder_head`
(raised up to 512 so an estate scores its whole pool, or lowered, which bounds
every level) and `cross_encoder_spans` (clamped to the profile's 3). The same
limits bound the column when it is scored for a formula with no caller
directive (4.45.0): a formula's slice widens through `cross_encoder_pool` /
`cross_encoder_head` exactly as a routed apply's does, so a deepening pass can
score the whole pool under the formula without a directive. Strict
transcript keeps the profile's own 50 / 30 / 3 whatever the setting, and the
developer log's whole-pool scoring keeps its own limits. The report
(`CrossEncoderReport`) records `effort` and `candidatePick` /
`candidate_pick` when the director resolved the limits from the setting (nil
for bypass and strict transcript); `summaryLine` prints them only away from
low and legacy. Both ports widen a strict-transcript apply to the profile's
pool whatever the manifest. A nil directive with
nothing reading the column is
byte-identical to no field; a `bypass` attaches a report only; every failure
(no runtime, unknown profile, no query text, scorer failure) leaves the column
unscored, reports `degraded` with its reason on `GLKRecallResult.crossEncoder`,
records `recall.cross_encoder_degraded`, and the resolved formula ranks. A
directive on a lane other than unionBest reports `lane_unsupported`. The
explainer's `score:` line carries `cross:<logit to 3 dp>` for a scored hit.
Parity: `CrossEncoderStageTests.swift`, `CrossEncoderStageDirectorTests*.swift` and `rust/tests/cross_encoder_stage_tests.rs`.

**Estate preferences table (both ports, 4.86.0; Bob R1, 2026-10-06).** The
estate's server preferences are rows of a declared table in the estate
database, `estate_preferences(key TEXT PRIMARY KEY, value TEXT, keyID TEXT
NULL, updated_at TEXT)` (`EstatePreferenceTable` / `estate_preference_table`),
under its own kit ID `GeniusLocusKitPreferences` v1. The rows:
`recall.effort`, `recall.candidate_pick`, `fact_extraction.judge`,
`fact_extraction.threshold_mode`, `fact_extraction.extractor_unit`
(4.105.0: `gpu` or `neural_engine`, unset is `gpu`; the Tiny extractor's preferred compute unit,
FACTEXTRACTIONKIT_SPEC § The compute ladder; never in `config.json`), `fact_judge_jev.key` and
`fact_judge_jev.switch` (`EstatePreferenceRow`); an absent row is unset, and an
estate without the table reads every row unset. A stored `fact_extraction.receipt_bypass` row, retired with the
receipt gate (ADR 0161), is ignored. The settings `config.json`
keeps only what a server needs to boot: device paths (model packages, the
daemon's stats store, the signal log), compute placement (`encoder.*`, read
before the estate opens and specific to this device's silicon) and daemon
cadence (`duties.*`, `context_distill.*`); `runtime-memory-budget.json` stays a
device file. Nothing reads a moved key from `config.json`.

- *Schema.* The table is outside the GLK composite version, so adding it needs
  no schema ladder hop. Provision creates it; `mootx01 upgrade` creates it in an
  existing estate; every write creates it when absent (`ensure`). Writes use the
  plain row store: no audit event carries a row value. No sync manifest names
  the table, so no row leaves the device through federation.
- *The quality level rows* (4.95.0).
  Beside the closed rows, a keyed family `fact_extraction.level.<kind>` holds
  one row per fact kind the user set: its quality level, a Jev confidence
  level written as `95`, `90`, `85`, `80` or `75`; an absent row is 90
  (`FactQualityLevelSetting` / `FactQualityLevelSetting`: the key prefix, the
  levels, the default, and the 39 kinds, the shipped finder router's templates,
  pinned to `kgf_router_config_v2.json` by a test in both ports; a static list,
  so a level can be set before a finder package is installed and from the MCP
  surface, which cannot see the package). `setQualityLevel` /
  `set_quality_level` is the only writer: an unknown kind (`unknown fact kind
  '<kind>'`) or level (`invalid level '<value>' for fact kind '<kind>';
  allowed: 95, 90, 85, 80, 75`) is refused with nothing written
  (`FactQualityLevelError`). `qualityLevelRows` / `quality_level_rows` reads
  the rows of known kinds as stored; `values()` skips them, as it skips any key
  that names no closed row. They raise no audit event and are not in
  `config.json`, so the settings import has nothing to move. The fact chain
  reads them when it builds its extractor (FACTEXTRACTIONKIT_SPEC § Finder
  router, Quality levels); a stored value that names no level leaves fact
  extraction off with `fact_extraction.level.<kind> must be 95, 90, 85, 80 or
  75`. Read and set by `mootx01 preference` (INSTALLER_INTERFACE) and the MCP
  setting (ARIA_MCP_SPEC § 8.5.3). The kind list moves with the finder router:
  a release that changes the router's templates updates it in both ports in
  the same change (FACTEXTRACTIONKIT_SPEC § Finder router, the kind list).
- *The estate settings* (4.100.0). The user-owned preferences that each have their own setter are
  rows under the key their setter names (`EstateSettingKeys`, both ports): the
  nine `EstatePreferenceKey` switches (§ Estate preferences),
  `fact_confidence_floor` (§ Fact review), `modes_config` (the user-owned
  modes-preference config `ModesManifest`, JSON with `sticky_enabled` and
  `coaching_calls`, written by `provisionModesConfig(_:for:now:)` /
  `provision_modes_config` and read once per MCP session by
  `provisionedModesConfig(for:)` / `provisioned_modes_config`) and
  the preferred-worker families `feature_preference.<taskId>` and
  `device_execution.<deviceId>.<taskId>`. `setting` / `settings(prefix:)`
  read them (an absent row or table reads unset); `setSetting` / `setSettings`
  (`set_setting` / `set_settings`) write them in one transaction, stamped by
  the caller's `now`, and refuse any other key with nothing written
  (`EstateSettingError.notASetting`, text `'<key>' is not an estate setting`;
  a bare family prefix names nothing), so the closed rows, the quality level
  rows and the audited Jev rows keep their own setters. They also refuse
  `feature_preference.fact-extraction` with nothing written
  (`EstateSettingError.writtenOnlyBySetter` / `WrittenOnlyBySetter`): its one
  writer is `setFactExtractionEnabled` / `set_fact_extraction_enabled`
  (§ FACT_EXTRACTION_DUTY, *The gate (off by default)*; ADR 0233). A setting key is
  visible ASCII (0x21-0x7E) only, compared byte for byte in both ports (a
  shared key vector pins one verdict per key). The reads are guarded as the
  writes are: `setting` reads nothing for a key outside the set, and
  `settings(prefix:)` lists only the two family prefixes, and only rows whose
  key passes the guard, so no Jev, closed or level row reads through this
  surface. The seed capsules count a table row as held whether or not its
  value reads, as the fold does. `setSetting` / `set_setting` is a
  storage primitive: it checks the key, not the value, and bumps no recall
  generation; the product writers are the verbs named above and the upgrade
  fold. The handle-scoped manifest writer, Swift `setMeta(in:key:value:)` and
  Rust `set_meta`, refuses a setting key (`invalidManifest` / `InvalidManifest`).
  `values()` skips a setting, as it skips every key that names no closed row.
  No reader of a setting reads the estate manifest. They raise no audit event, are not in
  `config.json`, and are protected as every row of the table is.
  *Upgrade.* An older build stored these settings as rows of the LocusKit
  manifest (`estate_meta`) under the same key strings. `mootx01 upgrade`'s
  preference step runs `ManifestPreferenceFold.run` /
  `manifest_preference_fold::run` first, inside the resident daemon's pause:
  it reads the manifest rows whose key is a setting (LocusKit `ManifestRows` /
  `manifest_rows`), copies each value byte for byte into the table in one
  transaction except a key the table already holds a row for, readable or not
  (`holdsRow` / `holds_row`: a value this build wrote after it was installed,
  the newer choice; a row sealed under another key ID still counts) and except
  `feature_preference.fact-extraction`, which it never copies, since neither
  install nor upgrade writes that row (§ FACT_EXTRACTION_DUTY, *The gate (off
  by default)*; ADR 0224), and only after that commits
  removes every setting row from the manifest in one transaction,
  `feature_preference.fact-extraction` included, whatever its value: an opt-in
  an older build stored is dropped at upgrade, so the gate stays shut. A second run
  finds no setting row and writes nothing, the table included. A failed
  removal leaves the rows for the next run, which skips what it copied. SQLite
  estates only: a PostgreSQL estate is forward-only (Bob 2026-10-06) and keeps
  any such manifest rows unread. Between installing a build and running the
  upgrade, an estate's manifest-held settings read as unset (their defaults);
  the installer runs the upgrade.
- *The Jev rows* (4.89.0, rulings J1 B, J3 B, J4 B). `fact_judge_jev.switch`
  and `fact_judge_jev.key` are written only by `setJevJudge` /
  `set_jev_judge`; the generic setters, `remove` and `importSettings` refuse
  them (`jevRowNeedsJevSetter`, nothing written; Rust returns
  `StorageError::InvalidQuery` with the same text). Each row it writes, and a key clear, appends one audit
  event in the same transaction as the row: verb `preferenceChanged`, actor
  `estate-preferences`, estate and row id the estate's UUID (the handle's,
  through `preferenceTable(for:)`), before and after bitmaps equal and zero
  (an informational event no unified entry or training lane reads), reason
  `<row>=<action>` with action `on`, `off`, `set` or `cleared`. No event names
  a value. The other rows still raise no audit event. A key is refused
  (`plaintextKeyRefused`, nothing written, the switch included) where the table
  stores in clear (`storesInClear` / `stores_in_clear`: an encryption mode of
  plaintext or Off, in-memory and transient estates included, or a PostgreSQL
  estate without row encryption; Off is plaintext at rest, ADR 0279) unless the
  caller passes `allowPlaintextKey`; the
  refusal says why and names the CLI's `--allow-plaintext-key`, never the key.
  Turning the judge off or clearing the key never needs the opt-in. Setting
  the key and turning the judge on are the CLI's alone (`mootx01 jev-judge`);
  the MCP surface can only stop egress (ARIA_MCP_SPEC § 8.5.2).
- *Protection* follows the estate's at-rest mode, never a table switch. A
  full-database estate (SQLCipher, every registered SQLite estate unless its
  manifest declares plaintext) holds the table inside the encrypted file. A
  row-encryption estate (Mode 2) seals `value` per row under the estate key:
  PersistenceKit's protected-columns map lists `estate_preferences.value`, which
  is why the table declares `keyID` (PERSISTENCEKIT_SPEC B-12a). A plaintext
  estate (a transient estate, a registered one whose manifest declares
  plaintext, a PostgreSQL estate without row encryption) holds the rows in the
  clear: this is the unencrypted mode benchmarking uses. It is chosen by the
  estate's open posture (`EstateOpenPosture`), which never opens an encrypted
  estate plaintext, so an encrypted estate's table is never downgraded: the
  posture is the guard, for full-database and row encryption alike (a
  row-encryption file opened with a plaintext configuration would read sealed
  values as unset, and the posture never opens it so).
- *Migration* (`PreferenceTableMigration` / `preference_table_migration`, run by
  `mootx01 upgrade`, INSTALLER_INTERFACE § Preference table migration): the
  four moved values are read from `config.json` with the readers' rules (well
  formed, no repeated key, objects, string values; anything else refuses and
  changes nothing) and copied exactly into the rows the table does not hold,
  once per estate: the copy and the import marker row
  (`preferences.settings_imported`, which names no preference, so no reader
  sees it) commit in one transaction (`importInto` / `import_into`), and an
  estate holding the marker takes nothing (4.88.0). Provision writes the marker,
  so an estate born after the move never takes the stale values the shared
  file may still keep, and a row cleared after the import stays cleared. The
  keys leave the file only after the copy commits and only when no other estate
  still needs them: a transient estate's file is its own; for the shared file
  of the registered estates, the same run imports every other registered
  estate that opens, and the keys stay while any one (a missing database, a
  refused open) has not taken them. A second run is a no-op.
  PostgreSQL estates get the table forward only, through the same step.
- *Jev judge setting (4.87.0).* The `fact_judge_jev.switch` (`on` / `off`) and
  `fact_judge_jev.key` (the user's TypeSafe API key) rows turn on the optional
  cloud fact judge (FACTEXTRACTIONKIT_SPEC § Jev judge). Off by default: an
  unset switch is off, and the judge runs only when the switch is `on` and a
  key is set. A switch row that names nothing reads off with origin `refused`
  (the host logs it and keeps Jev off). `EstatePreferenceTable.jevJudgeState()`
  / `jev_judge_state()` reports the switch, its origin (`setting`, `default`
  or `refused`) and whether a key is set, never the key.
  `setJevJudge(judge:key:clearKey:allowPlaintextKey:now:)` / `set_jev_judge` checks every
  argument before writing (a switch other than on or off, an empty key, a key
  outside visible ASCII, a key with a clear, a change naming nothing: each a
  typed `JevJudgeSettingError` with the same text in both ports, none carrying
  the key), stores the key trimmed, writes the given rows in one transaction,
  removes the key row on a clear, and returns the state read back. The key row
  is protected as every row is (above); where the table would hold it in the
  clear it is stored only with `allowPlaintextKey` (*The Jev rows*, 4.89.0).
  `mootx01 jev-judge` (INSTALLER_INTERFACE; the only surface that sets the key
  or turns the judge on) and the MCP tools `moot_jev_judge_status` /
  `moot_jev_judge_set` (ARIA_MCP_SPEC; status, off and clear only) are the
  surfaces. Turning the judge off or clearing the key stops it at once in a
  running server (the judge reads the key in force before each request);
  turning it on takes effect when the server next builds its fact extractor.

**Recall settings: recall effort and candidate pick (both ports, 4.52.0; table rows since 4.86.0).**
Two server settings, not request arguments: no recall verb, `RerankDirective`
or recall tool argument carries them. They are the `recall.effort` and
`recall.candidate_pick` rows of the served estate's preferences table; a row
whose text names no value is a typed refusal (`RecallSettingsError` in both
ports, with the same texts, e.g. `recall.effort must be low, medium, high or
ultra`). The kit (`GeniusLocusKit.recallSettings`) and the coordinator
(`EstateCoordinator::recall_settings`) hold the values in memory; every recall
reads them once at its start. Closing the estate whose settings are
installed clears them back to unset (effort low, candidate pick score) and ends
persisting (the setters refuse `notPersisted`), in both ports; settings put in
force with no installed estate are not touched by close. The product installs them once the served
estate is open (`installRecallSettings(for:)` / `install_recall_settings`; a
refused row leaves them unset and prints `mootx01 recall: <reason>; effort
low, candidate pick score`); a host that asks for none (the aria-mcp dev
server, either port) installs nothing. `setRecallEffort` / `setCandidatePick`
(the MCP tools) read the rows with the new value in place and refuse, writing
nothing, while the other row is refused; otherwise they write the row, install
the value and return the settings read back; without an installed estate they
refuse (`notPersisted`). `persistedRecallSettings()` /
`persisted_recall_settings` reads what the rows hold now, which a command may
have changed since serve start. The `mootx01 recall-effort` / `candidate-pick`
commands write the row only, so a running server takes them at its next
start.

- **Effort** (CorpusKit `CrossEncoderEffort`; unset means low): the cross
  stage's pool / head / spans and the BM25 lane's list cap.

  | level  | pool | head | spans | BM25 list cap |
  |--------|------|------|-------|---------------|
  | low    | 50   | 30   | 3     | 64            |
  | medium | 100  | 60   | 3     | 128           |
  | high   | 150  | 100  | 3     | 256           |
  | ultra  | 512  | 300  | 3     | 512           |

  The BM25 list cap is `max(frontierK, level cap)` (`bm25ListCap` /
  `bm25_list_cap`), so low keeps frontierK, the cap before the setting; it
  cuts the depth-1000 lexical read on every unionBest fetch, after the frame's
  admissibility in both ports (the admissible hits only; § Plan, fetch),
  enters the fetch key, and the candidate buffer holds every pool row, a
  row a cap cut with no source bit (§ Plan, fetch).
  Without director limits (the column wanted by the formula or the log, no
  apply directive) the stage runs the level's own limits.
- **Candidate pick** (`CrossEncoderCandidatePick` / `CandidatePick`; unset
  means score): the order the pool takes the frame-admissible buffer rows in
  (`CrossEncoderStage.poolOrder` / `cross_encoder_stage::pool_order`, a total
  order in both ports). `score`: the raw score (`final` before step 6
  normalisation) descending, ties by id ascending (the Ranker's rule), a NaN
  below every number. `legacy`: the best 1-based rank over every lane that
  listed the row (locus, graph, hamming and dense their list positions, `bm25`
  the depth-1000 lexical rank, `span` the span column's order), ties by id
  ascending; the cross lane has no rank yet. The Rust port reads the same
  lanes (span and the lexical rank included) and builds the raw score as the
  max of the per-lane finals the `final` column is built from. Both fetches
  rank and cut the admissible lexical hits only (§ Plan, fetch; the
  accepted decision ranks lexical hits after the frame's admissibility
  filter, so a frame-excluded row never takes a lane rank or a place in the
  cut), so a frame that excludes some lexical hits gives the same `bm25`
  rank and the same BM25 cut in both ports. Both also cut the Hamming lane on
  its admissible rows and pick from the same pool, every lane's proposals
  before the caps (§ Pool ceiling; Bob's ruling M-R1 B, 2026-10-12), so a live
  Hamming lane under such a frame gives the same `hamming` ranks and the same
  pool in both ports (within the limits § Plan, fetch states). Pinned by
  the shared fixtures `Tests/Conformance/recall_fetch_filtered_frame_fixture.txt`
  (the lexical lane; `RecallFetchOrderTests+FrameGates.swift`, `recall_fetch_order_tests.rs`)
  and `Tests/Conformance/recall_fetch_hamming_filtered_fixture.txt` (a live
  Hamming lane; `RecallFetchHammingTests+Cuts.swift`, `recall_fetch_hamming_tests.rs`),
  both picks at low and high. On the unfiltered fixture estates (every lane
  within its cut) each port's output equals the transcript it recorded before
  the change (`Tests/Fixtures/recall_fetch_order_unfiltered_{swift,rust}.txt`).

Legacy pick with the effort unset or low is byte-identical to the output
before the settings existed (`RecallEffortByteIdentityTests.swift`, a
transcript recorded before the settings existed); both picks are pinned on the shared
fixture `Tests/Conformance/cross_encoder_pool_pick_fixture.json`
(`CrossEncoderPoolPickTests.swift`, `rust/tests/recall_settings_tests.rs`).

**Sub-span dense refinement, step 5.8 (both ports, 2.16.0; bounded 3.9.0;
switched 3.10.0).** The step runs only when the request turns it on:
`GLKRecallRequest.subSpanScoring == .on` / `sub_span_scoring == On`. The
request default is off (sub-span scoring is an additive-cost stage, and
additive-cost features default off, ruling 2026-09-07); every internal
caller names the value at the call site, and the ARIA surface does not
expose it. With the switch off the dense column keeps whatever the dense
lane produced and no `subSpan.budget` stage can be recorded. With the switch
on, on the unionBest matrixAware pipeline, after the graph and preference
columns (step 5.7) and before column normalisation (step 6), when a
CorpusContentEngine is registered and the request carries query text, the
director scores the candidates in the buffer at sub-span granularity
(`CorpusContentEngine.scoreSubSpans` / `score_sub_spans`: transient
sentence-window vectors from the default signal's provider, max cosine
against the query, normalised `(cosine + 1) / 2`) and takes
`max(dense[i], subSpanMaxCosine[i])` as the dense column. The blend can only
raise the column. This is what gives a dense score to locus- and
BM25-supplied candidates the dense lane never ranked; a port that skips it
leaves those candidates with a zero dense column, lower fused scores, and
score ties at the presentation cut. An empty outcome (no float lane, source
unavailable) leaves the column unchanged; the step never throws.

The work is bounded by the CorpusKit `SubSpanBudget` (CORPUSKIT_SPEC: a
per-record byte cap of 16,384 bytes cut on a scalar boundary and an
aggregate budget of 1,024 sub-span embedding calls per query), not by the
candidate pool or the corpus. The director hands the candidates over in
priority order (BM25 score descending, then Hamming similarity descending,
then id ascending, a port-independent tie-break) so the lexical and
fingerprint evidence the refinement exists to rescue is scored before
recency-only supply, and both ports reach the same candidates. When the
aggregate budget stops the walk, the stage `subSpan.budget` is recorded,
the candidates it left without a window keep their stored dense signal,
and the explainer marks their hits with the score-line token
`subSpan:budget`. Pinned by `UnionBestBudgetStagesTests.swift` and
`rust/tests/union_best_budget_stages.rs` (switch on); the switch itself is
pinned by `SubSpanScoringSwitchTests.swift`, `rust/tests/sub_span_scoring_switch.rs`
and the shared fixture `Tests/Conformance/sub_span_scoring_switch_fixture.json`.

**Rust test seam protocol:** `inject_vector_hamming_error` and `inject_embed_error`
on `EstateCoordinator`, gated behind `#[cfg(any(test, feature = "test-seams"))]`.
The `test-seams` Cargo feature enables the seams for integration tests. The
force-tests cover the two present stages and the seam-not-applicable
(locusOnly) case.

## § DATASET_STORE_ACCESS: Raw dataset table surface

Dataset tables are raw backend tables stored below the belief layer
(drawers, tunnels, KGFacts). They are not part of the nine-verb ARIA
surface and carry no decay, audit, or provenance machinery: they are
opaque tabular payloads the host imports and owns.

GLK's role is narrow: providing a type-safe accessor seam so callers
can reach the estate's `DatasetStore` without touching the storage
backend directly. The behavioral contract for `DatasetStore` itself
(schema, query, import, expunge) lives in `LOCUSKIT_SPEC.md §
DATASET_STORE`.

### Accessor

`GeniusLocusKit.datasetStore(for: EstateHandle) throws -> any DatasetStore`

Returns the `DatasetStore` for the named estate. Throws `.estateNotOpen`
if the estate is not open; throws `StorageError.featureGated("datasetStore")`
if the estate's storage backend does not support the dataset tier. This
seam is Swift-only; the Rust port accesses the estate's storage backend
directly.

### Layered content fingerprints (MX-TAB-5)

`computeDatasetSignatures(handle:drawerId:columns:columnStats:sampledRows:now:)`
annotates the drawer that backs a dataset table with two SHA-256 fingerprints:

- **Tier 1 (table):** SHA-256 over the schema and a deterministic sample
  of up to 128 rows (domain tag 0x10). Detects schema drift and gross
  content changes.
- **Tier 2 (per-column):** SHA-256 per column over name, type, and a
  value-distribution sketch (domain tag 0x11). Detects per-column drift
  even when the row count is stable.

Both fingerprints are stored as vector slots on the drawer. The preimage
format is byte-identical between Swift (`Intake/DatasetSignatureComputer.swift`, with its
`+tableSignaturePreimage` and `+columnSignaturePreimage` extensions)
and Rust (`rust/src/dataset_signatures.rs`); cross-leg anchor hash
vectors are locked in both test suites. See
`GENIUSLOCUSKIT_INTERFACE.md § Dataset store access` for the full API
surface.

## § 16: Retired adornment orchestration

Schema 19 removed adornment storage and the active-minter orchestration APIs.
The REM-ALPHA duty now indexes content spans. Stored adornments were retired
because the retrieval variants built on them did not improve the recorded
lexical baselines (silo precision@1 0.200; peer-list nDCG@10 0.073 and 0.033
on the aggregate corpora); removing the store removed the purpose of the
product minter pass, which the span-encode duty over source content
replaces.

## § TIERED_CONTRADICTION: Tier taxonomy, tiered search, candidate filing, and the review ladder

### Tier taxonomy

Every contradiction finding carries one of three epistemic classes
(`ContradictionTier`, raw values 1/2/3, from the SubstrateML
`ConflictCueKind.contradictionTier` mapping):

- **Tier 1: typed proof** (`typedProven`): a `conflictProjectionSweep`
  ProvenContradiction. Constraints proved the conflict; no lexical
  score exists: the tier-1 lane ranks by endpoint-event recency, and
  the absence of a score is load-bearing (nothing may fold tiers into
  one ranked list by comparing across it).
- **Tier 2: structural lexical cue** (`lexicalStructural`):
  negation_asymmetry, marker_revision, word_exclusion.
- **Tier 3: value divergence** (`lexicalValue`): same claim shape,
  different value (value_divergence).

Tiers are epistemic classes, not score bands: a strong tier-3 lexical
cue never outranks a weak tier-1 typed proof.

### Tiered search (`tieredContradictionSearch` / `tiered_contradiction_search`)

One read-only search verb, two modes:

- **Synthesis** (`tier` nil/None): all three lanes run, then the
  assembler applies promote-to-highest-tier dedup on the
  case-canonical unordered pair key, backfills lower tiers from their
  over-fetch (fetch budgets K / 2K / 3K), and returns the three
  sections in tier order 1-2-3: never interleaved.
- **Single tier**: ONLY that lane runs, with no cross-tier dedup, a
  purpose-run answers its own question, so a pair that is also a
  tier-1 proof still appears in a tier-3 run.

Retrieval runs ONCE per search: tiers 2/3 share one lexical pass (the
hunter's retrieval + ConflictCue screen, factored as
`lexicalTierScan` / `lexical_tier_scan`); tier 1 reads the typed
sweep. `topK` is clamped to 50 (`TieredContradictionCore.topKCeiling`
/ `TIERED_TOP_K_CEILING`); non-positive returns a deterministic empty
report. Tier-1 findings whose raw sensitivity ceiling exceeds
Elevated are filtered out and counted (`tier1CeilingFiltered`): the
verb is an ungranted read surface. The search files nothing and
writes nothing.

### Candidate filing (`proposeConflictTunnels` / `propose_conflict_tunnels`)

One typed sweep plus the SAME shared lexical pass files PROPOSED
`contradicts` tunnels at every tier that survives the decline matrix,
filing each tunnel at the pass's caller-supplied `now` (S-282). The lexical
hunter also files its proposed tunnels at the hunt's `now`.
Labels are tier-keyed: `dcp: <rule>@<version> result=<id>` (tier 1),
`tier2:<cue>@<cueVersion>` and `tier3:<cue>@<cueVersion>` (lexical
tiers; `conflictCueVersion` = 1 is the rejection-renewal key: a
version bump renews a rejected pair, the new engine is new evidence).
`lexicalTopK` (clamped like the search verb; 0 disables lexical
filing) budgets the lexical lanes. Typed findings above the Elevated
raw ceiling are never proposed and are counted apart
(`ceilingSkipped`).

**Decline matrix** (suppression of re-filing after rejection; S-241, S-253):
LocusKit passes the whole canonical-pair decline history to the caller's
policy, assigning an unknown label prefix nil (Swift) or None (Rust), not
dropping that record: see LOCUSKIT_SPEC § 5, "Contradiction-proposal filing:
request, digests, replay and history", *Decline history*. GLK ignores a
nil/None tier; it never suppresses a filing. Paired tests pin that rule:
Swift `TunnelReviewLadderTests.declineMatrixIgnoresUnknownTier` and
`ConflictTunnelLifecycleTests.selectedProposalDeclineHistoryIgnoresUnknownTier`;
Rust `brain::conflict_projection_sweep::tests::decline_matrix_ignores_unknown_tier`
and `coordinator::tests::selected_proposal_decline_history_ignores_unknown_tier`.

- a rejection at a HIGHER tier class (numerically lower) suppresses
  regardless of label: the rejected proof damns the maybe;
- a rejection at the SAME tier suppresses only when its label equals the
  renewal identity or starts with that identity followed by a space
  (`renewalIdentity + " "`); `rule@1` does not match `rule@10`;
- a rejection at a LOWER tier class never suppresses.

Live pairs (any label family) always dedupe. `hunter: `-labeled
tunnels sit outside the matrix label families.

**Selected-proposal filing (S-241, S-253, S-154).** A selection carries endpoint
IDs, the pair key, tier, renewal identity, label, exact replay identity, and
source/evidence digests, not copied memory bodies. Swift
`selectedConflictProposal(for:replayIdentity:in:)` binds those digests through
`AtomicConflictProposalRequest.digests` over freshly hydrated full stored
drawers, setting the label to the renewal identity. Swift
`fileSelectedConflictProposalBatch(_:in:now:)` and Rust
`file_selected_conflict_proposal_batch(handle, &[SelectedConflictProposal], now)`
are the only filing entry; they pass the selections and the caller's filing
instant to LocusKit's serializable atomic filer (S-282). That boundary re-reads both endpoints and pair history
before deciding or writing; selection-time state alone cannot authorize a
filing. Outcomes are created, existing for a live exact replay, settled for
a withdrawn, superseded or tombstoned exact replay or decline-matrix
suppression, and stale when bound stored material changes
or a drawer is missing or tombstoned. Exact replay retains the stored tunnel
and its filing instant.

**Batch selected-proposal filing (S-154).** Swift
`fileSelectedConflictProposalBatch(_:in:now:)` and Rust
`file_selected_conflict_proposal_batch(handle, &[SelectedConflictProposal], now)`
file a whole selection all or nothing. Every selection becomes the LocusKit
request `SelectedConflictProposal.atomicRequest` / `atomic_request` builds, and
the list goes to
LocusKit's `fileAtomicConflictProposals` / `atomic_file_conflict_proposals`
once, inside one serializable transaction, in input order. The result is
`ConflictProposalBatchOutcome`: **filed**, one LocusKit result per selection in
input order (created; existing for a live exact replay or a live edge on the
pair; settled for a withdrawn, superseded or tombstoned exact replay or
decline-matrix suppression); or **stale**, the first
stale selection's zero-based index with its source and target drawer ids,
where the whole batch rolls back and nothing is filed, including the
selections before it. A pair that appears twice in one batch answers existing
for the later selection, naming the tunnel the earlier one created, because
the batch equals filing each selection in turn inside one transaction
(read-your-writes, S-154 R4). An empty batch returns filed with no results and
opens no transaction. Stale is a returned value; storage faults stay errors
(Swift throws; Rust returns `VerbDispatchError`) (S-154 R2). Created edges
carry the caller's `now` (Rust epoch milliseconds); an exact replay keeps its
stored tunnel and filing instant.

### Review ladder (Rejected / Proposed / Endorsed / Accepted)

Model (AI) reviewers may ENDORSE (`endorseTunnel`) and OBJECT
(`objectToTunnel`). ONLY the user ACCEPTS: there is deliberately no
path from endorsements to lifecycle `.active`, edge activation stays
human-authoritative through `Estate.respondToTunnel(accept: true)`,
and no vote total activates anything.

- **Endorse**: one vote per distinct endorser (idempotent
  re-endorsement refreshes its timestamp only), sets the endorsed bit
  (14), sets the contested bit (15) when the ext ledger also holds a
  model objection. Lifecycle untouched.
- **Object**: with NO model endorsement on record the proposal
  WITHDRAWS (the AI-rejected path: the ledger's objection entry
  makes it reopenable; the decline matrix suppresses re-proposal at
  this tier and below, never above). With a model endorsement present
  the tunnel STAYS `.proposed` and the contested bit is set: genuine
  model disagreement is the most user-worthy queue position.

Both verbs fail loud on not-found, not-proposed, empty reviewer
identity, and corrupt ext ledgers. Reviewer identity is recorded on
every transition (including user accept/reject through
`respondToTunnel`).

**Review-queue ranking** (`ReviewQueueRanking` / `review_queue`):
tier class first, contested-first within a tier band, endorser
diversity weight (model family = the prefix before the first `-` or
`:`), then recency. Endorsement weight feeds this ranking only.

State lives on the tunnel (LocusKit): operational bits 14/15 and the
`ext` review ledger, see LOCUSKIT_SPEC.md § tunnel review state.

## § ESTATE_CATALOG: Estate catalog, records and manifests

The catalog is how every command and daemon finds an estate. It replaces
data-directory and database-path environment values: nothing reads a path
from the environment to locate an estate, and no process passes, stores or
moves the configuration directory.

**Configuration directory.** Computed from the platform and the product
identity (`<home>/Library/Application Support/<product folder>`, the folder
name from MootProductIdentity), fixed for the life of the install. The home
is the process family's, decided by a fact about the running process and
never by a build flag or an operator's environment value: the user's home
for an unsandboxed process (the CLI, its resident, moot-mgr, the direct
provider shell), the group container named by the process's own signed
entitlement for a sandboxed one (the Community or Pro app and its nested
helper), and the process's own container for a sandboxed process signed
without the group. Each family shares one catalog and cannot see the
other's; moving an install between families is the takeover recorded in
DECISION_INSTALL_TAKEOVER_2026-09-08. iOS follows the same rule.
It holds configuration files only: `estatecatalog.json` and, after the
flat-layout adoption has run, no estate content. Production code cannot
point the catalog anywhere else; a test seam redirects it and nothing else
does. The seam is scoped so parallel tests stay apart: in Swift a
task-local scope (`$scopedConfigurationDirectory.withValue`) binds the
directory for one task and its children, and wins over a process-wide
override that suites assigning it must serialize; in Rust the override is
per thread, so a test sees only the directory its own thread set, and a
thread that never set one (a worker the code under test spawns) reads the
most recent override any thread set, so it never reaches the real catalog.

**Catalog file.** `estatecatalog.json`, file version 1, JSON with sorted
keys, written atomically. Three fields and one optional field: `version`,
`defaultLocation` (an absolute path; `<configuration>/databases` on a fresh
install), `estates`, an ordered list of `{name, path, backend?}` entries
with absolute paths, and `mounted?`, the names of the registered estates
mounted beside the default, in mount order. `mounted` is omitted when it
is empty, so a catalog with no mounts is byte for byte the file written
before the field existed, and a file without it mounts the default alone.
Every `mounted` name must be an `estates` name and appear once; a file
that names an unregistered estate or repeats a name is refused with the
file. The list may name the current default; the default is mounted
whether or not it is listed. Both ports write the keys in sorted order
(`defaultLocation`, `estates`, `mounted`, `version`) and each reads the
other's file. `backend` is `{"kind": "sqlite"}` or `{"kind": "postgresql",
"connectionString": "..."}` and is omitted for SQLite, so a file written
before the field existed reads as every estate on SQLite. A `postgresql`
entry without a non-empty connection string, a `sqlite` entry carrying one,
or an unknown kind is refused with the file. The configuration directory is
never recorded in the file; it is where the file is. A file that is missing, malformed, of another version, empty, or
whose default location is relative is refused with a named error. The
first entry is the active estate.

**Records.** An `EstateRecord` is a name, a directory, a kind and a
backend. A registered record is one the file lists. A transient record is
one `--db <path>/<name>` attached for a single invocation; transient records
never reach the file, never touch the Keychain, and are always SQLite. The
backend says where the database is: SQLite keeps `estate.sqlite` and its
sidecars inside the directory; PostgreSQL keeps the database at the
record's connection string and the directory holds only the manifest and
the process marker. Rename and relocate keep the backend; registering
names it once. Every file the estate owns is
derived from the record's directory by fixed names: `estate.json`,
`estate.pid`, `estate.sqlite` with its `-wal` and `-shm`,
`estate.queue.sqlite` with its `-wal` and `-shm`, `estate.vectors.vec`,
`encode.drain.lease`. The legacy `no-encrypt` marker is a derived name too,
read only by the upgrade that folds it into the manifest. The list of owned
files is the one list deletion, copy and inventory walk. A record's
selector argument, the value that names it again in another process, is
its name when registered and its directory path when transient.

**Selection.** `open()` loads the catalog and creates it on first run with
one registered record, `default` at `<defaultLocation>/default`. `open(selecting:)`
makes `--db <value>` the active estate for the invocation. It asks the
registered records first, through `registeredRecord(selecting:)` (below),
before any transient attach (S-139): a registered name, or a pathname whose
canonical `path/name/` is a registered record's directory, moves that record
to the front, exactly as the name does, so a registered estate opens under
its registered posture however it is named; only a pathname no registered
record owns attaches a transient record at `path/name/`; an unregistered
name without a path is refused. The selection writes nothing. So `open()`
and `open(selecting:)` write only the first-run catalog file. A catalog open
that finds a pre-catalog flat estate not yet adopted refuses with
`migrationRequired` naming `mootx01 upgrade` and creates nothing: no catalog
file, no directory and no empty estate beside the flat one. The adoption
(`FlatLayoutMigration`, Swift only, under the flat-layout trait) runs only in
GeniusLocusKit's admitted upgrade routine, which `mootx01 upgrade` calls (ADR
0204). Status: on develop `EstateCatalog+open.swift` runs
`FlatLayoutMigration.run` on every catalog open; the GeniusLocusKit firewall
order moves it into the routine. The
frozen posture opens through `openFrozen()` and `openFrozen(selecting:)`
(Rust `open_frozen`, `open_frozen_selecting`), which never write anything
(S-215, S-219): no catalog file, no directory, no Keychain change, no
rename. A present catalog file loads as `open()` loads it. With no catalog
file they return the catalog the first run would write, `default` at
`<configuration>/databases/default`, in memory and never saved, so the
selection still works and the frozen caller's own refusal of a missing
estate stays in charge. `openFrozen(selecting:)` makes the selection above,
unchanged. The Swift frozen opens never run the flat-layout adoption: a flat
estate stays where it is and nothing is thrown for it. A selector splits on the last path separator, expands a
bare `~` or a leading `~/` to the process home and nothing else (`~user` is
a literal component in both ports; the Rust port follows Linux conventions
and has no user-database lookup), and takes a relative pathname relative to
the working directory. The split reads a path separator as the filesystem
reads it: the Unicode scalar `/`, and in the Rust port on Windows also `\`.
An estate name is one path component: non-empty, not `.` or `..`, and holding
neither the scalar `/` nor the scalar `\`, on every platform and in both
ports, so a name means the same estate on every operating system (ADR 0119).
Off Windows a `\` does not split a selector, and the component that holds it
is refused as an invalid name. A scalar is found whatever follows it, so a
slash followed by a combining mark still separates in the split and is still
refused in a name.

**Flat-layout reclaim proof.** Swift `FlatLayoutMigration.reclaimDefaultSlot`
shall prove the catalog candidate with `proveSeededOnly` before retirement,
key disposal or the move. The read-only proof shall refuse a non-SQLite
record as `.unreadable`, apply the manifest gate, refuse a `<db>-journal` as
`.unreadable` before any open, and refuse an absent or empty database as
`.unreadable`. It shall use plaintext or, for ciphertext, only the existing
key, never mint one; open with `SQLiteStorage.admit(configuration:)` without
activation; attach LocusKit frozen with private in-memory fingerprint storage;
check the seeded-only criteria; and close. Those criteria require every drawer
to have a default wing's fixed charter id, every fact and tunnel to have such
a source id, an empty diary, and only default wings' hint rooms. The check does
not inspect the content of items bearing those ids. Refusal
returns `.refused(flat:catalog:reason:)` with the candidate unchanged; only
`.seededOnly` permits retirement, key disposal and the move. Under S-228 Q1,
unchanged means the main file and any existing `-wal` are byte-identical; an
empty `-wal` or `-shm` may appear. A hot-journal rollback after the journal
check is SQLite crash recovery, not a change by the proof (S-228, S-285).
mootx01's `FlatLayoutStep` may call the proof standalone (S-276 item 3). Rust
has no twin because it never wrote the flat layout (S-219 R1).

**Registered lookup.** `registeredRecord(selecting:)` (Rust
`registered_record_selecting`) answers whether a `--db <value>` names a
registered estate without selecting or attaching anything: a bare name is
looked up by name, a pathname by the canonical path of `path/name/`, so a
registered estate reached through a linked volume, an alias or another letter
case resolves to its record, whether or not its directory exists. The
canonical path is the same rule in both ports: the path is made absolute
against the working directory and standardised lexically (`.` and `..`),
then split at its longest existing prefix; that prefix has its symbolic links
resolved and, where the filesystem reports it, its on-disk case; the absent
components after it are kept as typed. Two paths name the same directory when the forms are
equal, or when the prefixes are equal, the absent tails have the same length
and differ only in the case of ASCII letters (per component; a non-ASCII case
variant compares exactly, since a volume's folding of other letters need not
match any lowercasing), the first absent component is not a dangling symbolic
link (behind one lies another directory with its own case rule), and the
prefix directory itself looks names up case-insensitively. That last question
is asked of that directory, never assumed from the platform or from a parent
(Linux ext4 and Windows can assign case rules per directory): the first name
in its listing holding an ASCII letter is swapped in ASCII case; when the
listing also holds the swapped name, the directory keeps two names differing
only in case and is case-sensitive (even when they are hard links to one
file); otherwise it is case-insensitive when the swapped name looks up the
same file without following a final link. Identity is the device and inode on
Unix, or the volume serial number and full 128-bit file ID on Windows. The
Windows probe requires complete enumeration and queries metadata-only,
no-follow handles, retaining both handles through the identity comparison;
an enumeration or identity-query failure gives no evidence. It never creates
probe files or assumes Windows directories are insensitive. A directory
listing no eligible name also gives no answer, and no answer compares the
tail exactly, which can miss a registered record but never selects one for a
different directory. So on macOS's default
case-insensitive APFS a case variant of an absent registered directory selects
the record when its existing parent holds a name to probe, and on a
case-sensitive volume (Linux ext4 by default) it does not, in both ports.
Name identity, Unicode normalisation (S-227): the selector's name identity is
the target filesystem's. Swift, on APFS, compares names with `String` equality
and composes them before the ASCII fold, so a precomposed and a decomposed
spelling of the same absent component (`café` as U+00E9 or as `e` plus U+0301)
are one name, as APFS treats them. Rust, on Linux and NTFS, compares the bytes,
so they are two names and the decomposed spelling attaches a transient, as
those filesystems store them as two names. Each is the correct identity on its
platform, so this is the rule, not a port difference. The fallback is safe in
both ports: where the identity does not match, the comparison is exact, which
can attach a transient but never selects another directory's record.
`record(atDirectory:)` (Rust
`record_at_directory`) is the directory form. Transient records are never
matched. `open(selecting:)` asks this question before any transient attach
and attaches only where it answers nil; a guard that must protect registered
estates may ask it on its own.

**Manifest.** Each estate directory carries `estate.json`, file version 1,
with exactly six keys: `fileVersion`, `name`, `schemaVersion`,
`formatVersion`, `encryption` (`encrypted`, `plaintext` or `off`; § ESTATE_OPEN_POSTURE, Encryption off) and `created`
(ISO8601 UTC, passed in; the catalog never reads the clock). A manifest
with any other key is refused before anything opens: a path, a redirect or
an unknown field could hide a rogue database under a manifest that looks
right. A manifest whose name is not the directory's name is refused, so a
directory renamed by hand is not adopted under a new name. Every owned file
that exists must be a regular file resolving inside the estate directory; a
symbolic link among them is refused. The estate directory itself must not be a
symbolic link either (checked with lstat, a trailing separator dropped), so a
hand-linked estate directory is refused at open (a transient attach, a manifest
read, or the open-posture manifest gate), not only at `mootx01 db delete`. A
directory that does not exist is not refused. The manifest is the one file the
catalog writes inside an estate, and the one file it removes there (manifest
removal, below). The refresh the upgrade and provisioning openers run after the
migration catalog's prepare step (`EstateManifestRefresh`, both ports; a runtime
open must not run it, R-287) rewrites the manifest when it is missing or its recorded versions differ and
preserves `created`; a manifest that is present but refused is never
overwritten: the refusal goes to the caller, because replacing the file
would erase the evidence and reset `created`. The writer (Swift
`refreshCurrent`, Rust `refresh_current_manifest`) returns one of three
results: written (`written` / `Written`), already matched with nothing written
(`alreadyMatched` / `AlreadyMatched`), or pending with nothing written
(`pending` / `Pending`: encryption is pending and there is no declaration to
keep). For a transient record it writes off for an absent, off or plaintext
declaration, and refuses an encrypted one (`encryptedDeclaredOnTransientEstate`
/ `EncryptedDeclaredOnTransientEstate`) before anything is read or written.

**Manifest removal (S-198, S-199).** `removeManifest(of:)` (Rust
`remove_manifest(&self, expected: &EstateRecord)`) takes the record the
caller inspected, not a name. It deletes the manifest of that estate when its
database file is absent, and has no other effect: it writes nothing, does not
save the catalog, and touches no other file. The one intended caller is the
`mootx01 upgrade` repair step. It refuses, before any removal and leaving
everything as it was:

1. a name no registered record carries, `unknownName`; a transient record
   of the same name does not count (the lookup is kind-filtered, because
   after `open(selecting:)` a transient record sits first). This is the first
   check;
2. a record that does not match the registered record of its name,
   `recordMismatch(name:expectedDirectory:actualDirectory:)` (Rust
   `RecordMismatch { name, expected_directory, actual_directory }`). A record
   matches only when it is registered and its directory and full backend equal
   the registered record's: for SQLite the directory alone, for PostgreSQL the
   directory and the connection string byte for byte. This check runs before any
   filesystem inspection, so a mismatch is refused even where the database path
   is absent. The error carries the name and the two directories as stored (the
   inspected record's and the registered record's, not the normalised keys the
   check compares) and never a backend or a connection string. Its message reads "estate
   '<name>' does not match the inspected record (expected directory:
   <expected>, registered directory: <actual>); the manifest is kept";
3. a record not on SQLite, `notSQLiteEstate` (Rust `NotSqliteEstate`): a
   PostgreSQL estate keeps its data behind a connection string, so no file
   in its directory shows whether it holds any;
4. anything at the estate's database path (`estate.sqlite`), read without
   following links, so a regular file, a directory and a symbolic link,
   dangling or not, all count: `databaseFilePresent(url:)` (Rust
   `DatabaseFilePresent { path }`) naming that path. Only the database file
   is checked; its WAL and SHM sidecars and the queue, vectors and drain-lease
   files are not;
5. whatever `verifyFilesStayInside` refuses (a symbolic-linked estate
   directory, manifest or other owned file), with its
   `unreadableEstateManifest`, so a link cannot make the call delete a file
   outside the estate directory.

The directory comparison is lexical. Each directory is normalised by its text
alone, without any filesystem lookup (Swift `lexicalDirectoryPath`, Rust
`lexical_directory_key`): `.` segments are dropped; a `..` cancels the normal
segment before it; a `..` directly under the root is dropped, because `/..`
names `/`; a `..` at the start of a relative path, or after another `..`, stays.
The two results are then compared exactly: Swift by UTF-8 bytes, Rust by path
equality. Symbolic-link aliases, case variants and Unicode canonical
equivalence do not match. This is narrower than the canonical-path comparison
of `registeredRecord(selecting:)`, and it never widens that one. The match reads
the receiver's in-memory snapshot: it does not reload the catalog, and nothing
binds the lookup to the unlink. The call gives no protection against a
same-tuple replacement (ABA) of the estate or against a replaced directory.

Then nothing at the manifest path, or no estate directory at all, is
success and creates nothing; a manifest path holding something other than a
regular file is refused with `unreadableEstateManifest` and left in place;
otherwise the file is removed without being read, and a failed removal is
`unwritableCatalog` naming the manifest. Only an lstat failing with "no such
file" (ENOENT; Rust `NotFound`) shows a path absent. Any other lstat failure
of the database or manifest path (for example "not a directory" when the
estate directory path is a regular file, or "permission denied") proves
neither presence nor absence and is refused with `unreadableEstateManifest`,
nothing removed. Current-version code: no migration capsule, trait or
floor. Both ports agree on every state.

**Mutation.** Register (a bare name lands under the default location, a
pathname at `path/name/`), relocate (records only; the caller has moved the
files), rename, activate (move to the front) and remove (never the active
record; never touches files) each save the file. Rename keeps a mounted
estate mounted under its new name, in the same place in the list. When the
record's directory holds an `estate.json`, on either backend (a PostgreSQL
record's directory holds the manifest too), rename also rewrites the name in it
in the same call, in both ports. It reads the manifest first, so a manifest
`readManifest` refuses stops the rename before anything is written; it then
writes the manifest under the new name and saves the catalog, and when the
catalog save fails it writes the old manifest back and throws the save's error.
A record with no `estate.json` gets none, and no directory is created.
`readManifest` keeps refusing a manifest that names another estate. A crash
between the two writes, or a failed write-back, is not repaired: the manifest
names the new name and the catalog the old, so every later open and refresh,
and the same rename tried again, refuse the estate on the manifest's name check,
and a hand edit of `estate.json` back to the catalog's name is the way out. No
repair step exists, because no caller outside GeniusLocusKit's tests renames a
record today. Status: the manifest rewrite is built in GeniusLocusKit's rename
change, not yet on develop; on develop rename leaves `estate.json` naming the old
name.
Every mutator and the `--db` selector look up the registered record of a name
only, through one registered-by-name lookup per port; a transient record never
counts, though after `open(selecting:)` with a pathname no registered record owns
a transient record sits first. Relocate, rename and activate refuse a name only a
transient record carries with `unknownName` and write nothing. A transient record
that shares a registered record's name is never moved, renamed or activated, and
never saved into `estatecatalog.json` as registered. The duplicate-name check of
register and rename counts registered records only: a name only a transient record
carries is free, and the transient record and its `estate.json` stay as they are.
Remove refuses `cannotRemoveActive` only when the registered record is the head, so
a registered record behind a transient head of the same name can be removed.
Remove also refuses when it would leave the catalog with no registered record,
whatever sits at the head and whatever transient records remain:
`cannotRemoveLastRegistered` (Rust `CannotRemoveLastRegistered(String)`), text
"cannot remove '<name>': it is the only registered estate", nothing saved. The
checks run in the order `unknownName`, `cannotRemoveActive`, then this one
(ADR 0305). Status: the last-registered refusal is not yet on develop.
The three checks have one home, the catalog's remove check: Swift
`checkRemove(name:) throws`, Rust `check_remove(&self, name: &str) ->
Result<(), EstateCatalogError>`. It reads the loaded catalog, saves nothing, and
throws exactly the refusal remove would give for that name, in the same order.
Remove runs it before it changes anything. A caller that must destroy data before
it removes a record (`mootx01 db delete`) calls it first, so no refusal of remove
can come after the data is gone (ADR 0310). Status: the check is not built yet;
its names may change in GeniusLocusKit's change.
Unmount keeps its name-keyed default rule (below). `registeredRecord(selecting:)`
uses the same lookup; `record(named:)` answers any kind, a transient record
included (ADR 0303). Status: the registered-only lookups are built in
GeniusLocusKit's catalog change, not yet on develop. Remove
takes the estate out of the list; activate leaves the stored list
unchanged, so the new default is mounted because it is first and the old
default stays mounted only if the list names it. `mounted` (Rust
`mounted()`) is the default (index zero) first, then the stored list in
mount order without the default. `isMounted(name:)` (Rust `is_mounted`) is
true for the default and for every listed name. `mount(name:)` adds a
registered estate to the end of the list and `unmount(name:)` removes it;
each saves the file. Mounting an estate already mounted, the default
included, changes nothing in the list, and unmounting a registered estate
that is not mounted changes nothing. Unmounting the default is refused
with `cannotUnmountDefault` (Rust `CannotUnmountDefault`); mounting or
unmounting a name no registered record carries, a transient record's
included, is refused with `unknownName`. The list is keyed by name and the
default is whatever record is first: a transient record at the head
(`open(selecting:)` with a pathname no registered record owns) stands in for its name for that
invocation, so a registered estate of the same name reads as the default
and cannot be unmounted through that catalog. Every mutator saves the
registered records in their current order, so mutating a catalog returned
by `open(selecting:)` with a registered name also saves that selection as
the activation; a caller that must not change the default mutates a plain
`open()` catalog. Changing the default
location is declared and refused in this version; the command that will
expose it runs over stdio only and refuses while any server is running.

**Install tree.** The install tree is `<home>/.mootx01`. `<home>` is `HOME`
(`USERPROFILE` on Windows, Rust port) when it is set, non-empty and absolute
and the process is not sandboxed (`APP_SANDBOX_CONTAINER_ID` unset);
otherwise the password-database home (`getpwuid(getuid())`), or on Windows
(Rust port) the profile directory of the process token
(`GetUserProfileDirectoryW`), never the environment. A relative `HOME`
counts as unset. Register, relocate, and an open or key provision of an
absent or empty estate refuse an estate directory at or inside the tree
with `insideInstallTree(path:tree:)` (Rust `InsideInstallTree { path, tree }`)
before any write; the path is the estate directory (the open names the
directory, not the database file); the real path is taken through the
nearest existing ancestor, and a symbolic link on the rest of the path is
followed to its target whether or not the target exists (a relative target
is read from the link's folder; a chain past the system link limit is not
followed), case folded on macOS and Windows; an estate already there still
opens.

**Boundary.** The catalog is pure storage over two JSON files. It never
opens a database and never stops a daemon. It reads the environment only to
find the install-tree home (`HOME`, `USERPROFILE` on Windows in the Rust
port, `APP_SANDBOX_CONTAINER_ID`) and otherwise never reads it. Its
registry operations never touch an estate's files; the exceptions are the
manifest calls, `writeManifest` writing an estate's `estate.json` and
`removeManifest` deleting it under the refusals above, and rename, which
rewrites the name in an existing `estate.json`. Which
estates may be encrypted, and where keys live, is decided by the host from
the record's kind: registered estates may hold a key; transient estates are
plaintext. Both ports: the Rust twin is `genius_locus_kit::estate_catalog`
(`EstateCatalog`, `EstateRecord`, `EstateSelector`, `EstateManifest`) over
the same two JSON files, byte-compatible with the Swift writer (sorted keys).

## § ESTATE_OPEN_POSTURE: The at-rest open decision and key custody

One decision, beside the catalog, for every process that opens an estate:
the posture the estate's file requires and the key that goes with it.
serve, drain, dream, upgrade, db, the resident daemon and the app route
through it, so they cannot drift apart on encryption.

Database-key custody runs through the public protocol `GLKEstateKeyCustody`;
production uses the `KeychainEstateKeyCustody` conformer. The requested-posture
and legacy-path checks take a `custody:` argument; other forms have internal
overloads whose `custody:` defaults to the Keychain custody. Tests pass an
in-memory custody so no test saves to a Keychain (R-326, S-324).

**The rule.** The decision is about a database file, so a record whose
backend keeps the database elsewhere (PostgreSQL) is refused with a named
error and the caller opens that backend directly; no key is minted for it.
An existing plaintext estate must keep opening; migration to encryption is
a separate user-initiated step (`mootx01 upgrade`), never implicit. The
file's header decides the posture, never the key's presence (R-32). For a
registered estate: file absent and the manifest declares plaintext, open
plaintext and create plaintext; file absent otherwise, load the existing key
(Rust: restoring a missing key file from its backup) and create the first key
only when there is none, then create encrypted, except that a file absent or
empty, whose record's own manifest declares encryption, with no key and nothing
to restore (Rust: no backup record at its path), is refused and nothing is written (the encrypted manifest refusal
below, R-200); file present and ciphertext,
load the EXISTING key and fail closed with the custody's fix-it text when it
cannot be loaded or restored; file present and plaintext, open plaintext, and
when a key exists for it report "encryption pending: run mootx01 upgrade",
which encrypts it with that key. For a transient estate: plaintext only, and ciphertext is
refused whether or not a key exists for the path (a Keychain item in Swift,
a `db.key` beside the database in Rust): a transient estate has no custody
to use a key with. The ciphertext branch never mints a key:
minting would hand the database a wrong key for a file already encrypted
under another, and a caller that read the failed open as "no estate" could
create a plaintext file over the top. The absent branch and the ciphertext
branch therefore use different key calls.

**The at-rest posture invariant (S-139, S-172).** Three parts. (1) A NEW
SQLite at-rest posture (a file an upgrade or an open creates, or a manifest
declaration for a file that does not exist) is written plaintext only by a
path that carries the owner's explicit choice (a flag or a recorded marker,
such as the manifest's plaintext declaration above); it is never derived
from file absence, file state or record kind, and is encrypted otherwise.
(2) An existing SQLite file's posture is observed and recorded as it is: an
existing plaintext header stays plaintext and nothing is newly chosen. (3)
A non-file backend (PostgreSQL) has no at-rest file posture and is outside
the invariant (S-163). The transient arm above applies only to a directory
no registered record owns: every selector that attaches by directory checks
the registered records by canonical path first, so `open(selecting:)` given
a registered estate's directory returns that registered record (§
ESTATE_CATALOG, Selection) and the open takes the registered branch, never
the transient one.

**The pending probe.** Whether a record is encryption pending can be asked
without the decision: Swift `encryptionPending(for:)`, Rust
`EstateOpenPosture::encryption_pending(&EstateRecord)`. It answers with the
decision's own rule (a registered record, a plaintext header, a key for the
path) and is read-only in both ports: it never loads, restores or creates a
key, creates no directory and writes no backup record, so a listing that
asks it cannot mint a key the way a following `resolve` of an absent file
would. Swift asks the Keychain for the item's attributes only, never its
data, with an authentication context that forbids user interaction, so the
probe never raises a Keychain prompt and never reads key bytes; a Keychain
failure (a locked Keychain included) throws rather than answering false.
Because it reads no bytes it cannot check the key's length: a malformed item
reports pending, and the open or `mootx01 upgrade` that loads it reports the
malformation.
Rust lstats the key path, as the decision does. A transient record and a
PostgreSQL record answer false.

**The manifest gate.** The record form of the decision reads the record's
`estate.json` for the plaintext declaration. A manifest the catalog refuses
(an unknown key, a foreign name, a symbolic link among the estate files, an
estate directory that is a symbolic link) refuses the open with a typed error
(`manifestRefused`, carrying the catalog's refusal; Rust `ManifestRefused`)
rather than being read as "no declaration". An absent manifest declares
nothing, but the estate files are still required to be regular files inside
the directory, and the estate directory is still required not to be a symbolic
link. The record forms judge the record's own `estate.json` under the record's
name, never the directory's manifest under the directory's name, so a record
renamed without moving its directory is not refused. A caller that holds a
record and needs its encryption or key reads it through the record form
(`resolveWithKeyOrigin(for:)`), not through a URL key call (ADR 0299). For a
URL form given a declaration other than `off`, a refused `estate.json` beside
the file does not refuse the open: the given declaration decides, and the
refusal is read as not `off`.
A caller that reads a record's declaration uses
`EstateManifestRefresh.declaredEncryption(_:)` (Rust `declared_encryption`).
The manifest word for a requested open configuration is the public Swift
`EstateOpenPosture.declaredEncryption(for:)` (Rust
`EstateManifestEncryption::for_config`): `.plaintext` gives plaintext, `.off`
gives off, and `.rowEncryption` and `.fullDatabase` give encrypted.

**Encryption off (ADR 0287, ADR 0293).** An estate whose own manifest's
`encryption` is `off`, registered or transient, is an estate whose owner chose PersistenceKit's
`EncryptionMode` Off (PERSISTENCEKIT_SPEC, "The file decides"). It is the
owner's explicit choice in the sense of the at-rest posture invariant, part
(1). For such a record, in both ports:
- The decision answers Off (for a record, and for a URL form given no
  declaration or `off`): the open, and every shard the estate opens, is
  built with `EstateEncryptionConfig` Off. No reader of the record loads,
  mints or restores a key, and none looks at a Keychain item, a `db.key` or a
  backup record for it.
- The key calls refuse: `provideKey`, `provideKeyWithOrigin` and
  `existingKey(databaseURL:)`, and their Rust twins, return the public refusal
  `estateEncryptionOff` (Rust `EstateEncryptionOff`) for an `off` estate,
  before any Keychain, `db.key` or backup read, whether the file is absent,
  empty, plaintext or ciphertext. No caller reaches them for an `off` estate
  (`mootx01` calls no key provider for one, MOOTX01_CLI_SPEC). The URL key
  calls read the directory's `estate.json` through the catalog gate before
  any custody read: `off` refuses with `estateEncryptionOff`, a refused
  manifest with `manifestRefused`.
- A URL form given a declaration other than `off` decides the posture from
  that declaration, as given. When the `estate.json` beside the file declares
  `off`, every key effect of that decision refuses before any custody,
  `db.key` or backup read, harness builds included: a ciphertext file with
  `encryptedEstateKeyMissing` carrying the off text, and an absent or empty
  file that would mint with `estateEncryptionOff`. A manifest the catalog
  refuses is not `off` for this test, so a renamed record passing its own
  declaration is not refused for its directory's name.
- The declared value is read by one public reader, `declaredEncryption`
  (both ports), which returns the manifest's `encryption` (`encrypted`,
  `plaintext` or `off`) or none when the manifest declares nothing, and
  throws `manifestRefused` for a manifest the catalog refuses (ADR 0299).
  `declaresPlaintext` answers true only for `plaintext` and is computed from
  it, so the field has one reading; it throws as `declaredEncryption` does
  (Rust returns a `Result`). A new file under an `off` declaration is
  created Off by those forms: no key is minted and the manifest stays `off`.
- An absent or empty file is created plaintext under Off. A plaintext file
  opens under Off. A ciphertext file is refused before any key call or write
  (a declaration the file contradicts, below; ADR 0315); nothing is written.
- The pending probe answers false and reads no key presence. The signatures
  of `encryptionPending(for:)` and `encryption_pending` do not change.
- Every reader of the at-rest posture reads `off` as plaintext: the preference
  table's `storesInClear`, the manifest posture display, and `mootx01`'s open
  posture and `UNENCRYPTED` notice. The declaration readers above are not
  posture readers: `declaredEncryption` returns `off` and `declaresPlaintext`
  answers false for it.
- A manifest whose name is not its directory's is a foreign name, which the
  manifest gate below refuses; it is never read as `off` and never as no
  declaration, in the URL form of the pending probe as in the record form.
- The manifest refresh writes `off` for an estate opened Off, never
  `encrypted`.

A manifest that says `plaintext` keeps the rule above unchanged: a key for
the path still reports encryption pending, so `plaintext` never means Off.
Every opener of an estate (the apps, `moot-mgr`, `mootx01`, `AriaMcpKit`)
reads the declaration through this decision. Status: the `off` value, the
refresh and the Off decision are in GeniusLocusKit's, `mootx01`'s and
`moot-mgr`'s encryption-off changes, not yet on develop; today the refresh
writes `encrypted` for an Off open. The key-call refusal, `declaredEncryption`
and the transient reading are in GeniusLocusKit's encryption-off change too,
with the URL key calls' directory read, the given-declaration rule and
`provideDeclaredKeyWithOrigin` (ADR 0299); `mootx01`'s move of its two record
callers onto `resolveWithKeyOrigin(for:)` rides the same set.

**A declaration the file contradicts.** A plaintext or off declaration over a
ciphertext file is refused before any key call or write, for every record kind
and in harness builds (Swift
`EstateOpenPosture.Error.declarationContradictsEncryptedFile`, Rust
`EstateOpenPostureError::DeclarationContradictsEncryptedFile`). The text names
the file and the declared word and gives the fix, `mootx01 upgrade`.

**The table.** The decision table, one row per combination of record kind,
declaration, file state and key presence, is
`Tests/Conformance/estate_open_posture_fixture.json`, read by both ports'
posture tests; a row cannot change in one port without failing in the other.
The manifest rows (ids containing `manifest`) pin the manifest's declaration:
encrypted, plaintext or explicitly absent. Three refused rows expect
`encryptedManifestWithoutKey`:
`registered-absent-encrypted-manifest-no-key-refused`,
`registered-empty-encrypted-manifest-no-key-refused` and
`harness-registered-absent-encrypted-manifest-no-key-refused`. Two adopted rows
with a key expect `newEncrypted`: `registered-absent-encrypted-manifest-key-adopted`
and `registered-empty-encrypted-manifest-key-adopted`. Three plaintext rows expect
`newPlaintextDeclared` (`registered-absent-plaintext-manifest-key-declared` and
`registered-absent-plaintext-manifest-no-key-declared`) or, for
`registered-plaintext-plaintext-manifest-key-pending`, `existingPlaintext` with
encryption pending. The transient row `transient-absent-encrypted-manifest-no-key`
expects `newPlaintextDeclared`. Three explicit-absent rows (`registered-absent-explicit-absent-manifest-mints`,
`registered-empty-explicit-absent-manifest-mints` and
`transient-absent-explicit-absent-manifest`) pin an absent declaration: the two
registered rows expect `newEncrypted`, the transient row `newPlaintextDeclared`.
The fixture has no sibling input, so the combined
case (an own encrypted manifest beside a ciphertext file that sorts before
`estate.json`) has no row: the driver tests of both ports must pin it.

**Classification.** The file's state (absent, empty, plaintext, ciphertext)
is read from its header, never inferred from an attempted encrypted open.
An empty file is a zero-length regular file at the path itself (never
through a link) with no `-wal` or `-journal` holding anything: it holds no
data and SQLite opens it as a fresh database, so the decision treats it
exactly as an absent file in every branch (R-38). A truncated file that is
not zero-length is ciphertext, not absent, so no caller is invited to
overwrite a file it did not understand.

**Other links (R-55).** A zero-length regular file with more than one link
(another name reaches the same file) is not empty: EstateEncryption
classifies it ciphertext (R-55), and its classification carries no reason
(EstateEncryption INTERFACE, Caller duty 9). The decision checks the link
count itself, with `lstat` on the path, and refuses such a file before any
key call, for a registered or a transient record, declared plaintext or not,
and in harness builds too: Swift throws `estateFileHasOtherLinks(databaseURL:)`
and Rust returns `EstateFileHasOtherLinks { database }`, and both say, with
the path, "the estate file at <path> has other links: it is empty and
another name reaches the same file. Refusing to open it as a new estate,
because its contents would also reach that other name. Remove the other links
or the empty file, then open again." Without the refusal a registered estate
with a key would open the file as an existing encrypted estate, and SQLite
would create a keyed estate in a file the other name also reaches. Nothing is
loaded, created or written: the file and the key stay as they are. Rust
checks the link count on unix only; Windows std has no stable link count, so
there the file classifies empty and opens as a new estate, as EstateEncryption
documents. A `-wal` or `-journal` sibling with other links also makes the file
ciphertext; it is not refused with this text (the sibling is not the estate
file Caller duty 9 names) and takes the ciphertext branch. A link made after
the check and before the SQLite open is the race EstateEncryption SPEC § 12
records as a residual (R-55 follow-up P3); the decision adds no check for it.

**Pre-encryption orphan (R-93, T13).** A canonical estate file that is absent or
zero-length is refused when its `<canonical file name>.pre-encryption` aside is
present beside it. "Absent" means nothing at the path (lstat ENOENT); a
zero-length regular file at the path counts as absent too (EstateEncryption
ruling 1, T13). Any other entry at the path passes the guard, so the refusal
applies only when the path holds nothing or an empty regular file. The R-55
check runs first, so a zero-length file with other links is refused as
`estateFileHasOtherLinks`, not as an orphan. The aside, of any entry kind (a
dangling link included), is the recovery file of a swap that did not finish
(ESTATEENCRYPTION_SPEC § 4.1). The guard is EstateEncryption's:
Swift `EstateEncryptionMigrator.checkPreEncryptionOrphan(at:)`, Rust
`check_pre_encryption_orphan(path)`. It is read-only and not gated by the
harness. The posture runs it before any key is loaded, restored or created,
for every record kind, declared plaintext or not, and in harness builds too,
so a refusal writes nothing. Without the refusal the absent or zero-length path
would open as a new estate beside the aside, which holds the estate as it was before
encryption. Swift runs the guard at the top of
`resolveWithKeyOrigin(databaseURL:registered:manifest:)`, beside the
R-55 check and before the harness branch, and at the top of
`provideDeclaredKeyWithOrigin`, the provider the URL and record forms of
`provideKeyWithOrigin` reach, because a caller may reach the key
without resolving the posture. Rust runs it at the top of
`resolve_file_with_key_origin`, beside the R-55 check and before the harness
block. Every older form delegates to one of these, so no entry point skips it.

The refusal is Swift `EstateOpenPosture.Error.preEncryptionOrphan(databaseURL:
recovery:)` and Rust `EstateOpenPostureError::PreEncryptionOrphan { database,
recovery }`, where `recovery` is the aside's path. Its wording is EstateEncryption's
refusal as given and identical across the two ports: "the estate file is
missing and <recovery> holds the estate as it was before encryption. MOOTx01
will not create a new estate in its place. Nothing was written. Rename
<recovery> back to the estate's own name, without the .pre-encryption suffix,
then start again." The recovery path is each port's guard's own text. Both ports keep `..` as
written and drop `.` components, so an absolute path (the catalog's record
paths) prints the same path in both ports; for a relative path they can differ
(known limits below). The caller reports the
text and stops. It does not create the estate and does not rename the aside
(EstateEncryption Caller duty 12).
The shared posture fixture's file states `orphaned` and `emptyOrphaned` name this
case: five rows each expect `preEncryptionOrphan`, four shipping and one harness.
The fixture's `emptyLinkedOrphaned` row (one) expects `estateFileHasOtherLinks`,
the R-55 refusal that runs first.

**Known limits (R-93).** EstateEncryption ruling 1 (a zero-length canonical file
beside an aside is refused, T13) and ruling 5 (path normalisation: `.` components
dropped, `..` kept as written, in both ports) have landed. The shared fixture
pins the zero-length rows, and the GLK `.empty` new-estate case is guarded in
both ports. Three residuals remain:

- The refusal text still says "missing" for a zero-length canonical file,
  because the text is EstateEncryption's as given (T10).
- A symbolic link at the canonical path passes the guard, whether dangling or
  pointing at a zero-length file (T15), even with the aside present: the guard
  reads the link itself (lstat), not the file behind it. A directory at the
  canonical path passes for the same reason. GLK inherits this and states
  nothing further.
- For a relative path the recovery text can differ between the ports. Rust joins
  the current directory first; Swift takes the path text its `URL` gives.
  Absolute paths print the same text in both ports. GLK passes each port's text
  through unchanged.

**Encrypted manifest without a key (R-200).** A
registered record is refused with the discriminator "encrypted manifest without
a key" when all five clauses hold:

1. the record is registered. A transient record is untouched and stays
   `newPlaintextDeclared`;
2. the estate file is absent or a zero-length regular file, so the open would
   create a new estate under the rules above. The R-55 other-links and R-93
   orphan refusals run first and keep their own errors;
3. the record's own manifest, `estate.json` beside the database file, is present
   and declares encryption;
4. nothing is at the key path and no custody key exists for it. Rust: nothing at all
   is at `db.key`, a link included, and a path that cannot be inspected counts as
   occupied. Swift: no Keychain item for the path and no harness key file;
5. there is nothing to restore. Rust: the directory backup record that
   `load_install_key` names for this directory is ABSENT, meaning nothing at all is at
   its path, a link included. A usable record restores the key (R-79) and is not
   refused. A record that is present but cannot be used (damaged, another directory's,
   not a regular file, or a dangling link) is not refused here: `create_install_key`
   refuses it with `InstallKeyExists`, which the posture reports as
   `KeyFileUnavailable`. A record path that cannot be inspected is also
   `KeyFileUnavailable`. The record check is for directory custody, the only custody
   on the Rust port's targets (Linux and macOS). The Windows-only Registry custody
   (`cfg(windows)`) does not reach this clause: with a present record,
   `create_install_key` refuses with `InstallKeyExists`; with none, its R-78 scan
   refuses with `InstallKeyRefusedBesideEncryptedEstate` when it finds an encrypted estate beside, or reports
   `KeyFileUnavailable` when it cannot read a direct `estate.json` (not a regular file, over the size limit, or unreadable). Either way nothing is written.

A ciphertext file beside the database under another name does not change these
clauses. When clause 3 holds, the refusal names the record's own manifest whatever
a sibling's name is: a sibling that sorts before `estate.json`, such as
`estate.bak.sqlite`, does not displace the refusal and does not change clause 4,
which asks only about the key. When clause 3 is false, this refusal is not raised.

The estate this describes was created manifest-first: its manifest was written
before its key, so the manifest declares encryption and no key was ever made for
the file. MOOTx01 will not make a key for an estate whose manifest already
declares encryption, so the open refuses and reports the damage. The case is Rust
`EstateOpenPostureError::EncryptedManifestWithoutKey { database: PathBuf,
manifest: PathBuf }` and Swift `EstateOpenPosture.Error.encryptedManifestWithoutKey(
database: URL, manifest: URL)`. The outcome name in the shared fixture and the
test drivers is `encryptedManifestWithoutKey`. Both ports print the same text, with
the paths as each port prints a path elsewhere in its enum:

> the estate at <database> cannot be opened: its manifest <manifest> declares it
> encrypted, but its database file holds no data and no key was ever made for it.
> An estate left this way was created manifest-first, before its key. MOOTx01 will
> not make a key for an estate whose manifest already declares encryption. The
> estate holds no data: remove it and create it again.

Tests may assert the stable phrases "no key was ever made for it" and "created
manifest-first". Nothing is written on refusal: no key, no Keychain item, no backup
record and no estate file is created, and the manifest bytes are unchanged.

Not refused. The five clauses separate the refusal from these states:

- a fresh `db create`: both ports provide the key before they write the manifest,
  so clause 3 is false and the create mints as before;
- a completed create on first open: the manifest declares encryption and the key is
  present, so clause 4 is false and the open is `newEncrypted`, origin `existing`;
- the R-200 states: a plaintext declaration with a key beside the file, the file
  absent or empty, opens `newPlaintextDeclared`; a plaintext file with a key opens
  `existingPlaintext` with encryption pending (R-32). A key minted before a failed
  manifest write is kept and reused (R-200), so clause 4 is false for that estate;
- Rust only: an encrypted manifest with no `db.key` and a usable backup record
  opens `newEncrypted`, origin `recreatedFromBackup`; a present record that cannot be
  used is `KeyFileUnavailable` (clause 5), not this state;
- another ciphertext estate in the directory with no manifest (the c1b case): Rust
  keeps `InstallKeyRefusedBesideEncryptedEstate`; Swift keeps minting, which is the
  R-102 point 1 gap and out of scope here.

Port reach. Both ports apply the five clauses directly, and the order of directory
entries does not decide whether the refusal applies. Rust raises it in
`resolve_file_with_key_origin`; Swift raises it in
`provideDeclaredKeyWithOrigin`, the provider the URL and record forms of
`provideKeyWithOrigin` reach, and the resolve forms pass it through.
`provideKeyWithOrigin(for:)` reads the record's manifest before custody for its off
check only, which ignores a refusal; a refusal surfaces only at mint, after every
existing-key probe. The record forms of the resolve functions read it before the
decision. The path forms take the declaration as a parameter: an absent one is read
from the file's own `estate.json` through the gate; a given one decides the posture,
and key effects still refuse when that `estate.json` declares `off`.
Where clause 3 is false this refusal is not raised, and the existing outcomes stand: Rust's
`InstallKeyRefusedBesideEncryptedEstate` for another ciphertext estate in the
directory with no manifest (c1b, R-78), and Swift's minting in that case (R-102
point 1, out of scope here).

Ordering. The Swift `install` in mootx01 (K-229) writes this shape, a manifest that
declares encryption before its key, until its fix lands. This refusal ships with or
after K-229.

**A transient estate that declares encrypted.** A transient estate carries no
key and is never encrypted. The requested-posture check (Swift
`requireRequestedPosture`, Rust `require_requested_posture`) and the manifest
writer refuse its encrypted declaration before any file or key read
(`encryptedDeclaredOnTransientEstate` / `EncryptedDeclaredOnTransientEstate`);
plaintext and off pass. The record key call (Swift `provideKeyWithOrigin(for:)`,
`encryptedEstateKeyMissing`) and the Rust mint (`provide_new_estate_key` with
`registered: false`, `EncryptedEstateKeyMissing`) refuse it before any key
read. The resolve decision itself still opens a transient absent file plaintext
under that declaration, so callers run the posture check first.

**Custody.** Apple platforms hold the key as a Keychain generic-password
item under the product's estate key service, scoped per estate by a hash of
the estate's standardized path. Because the account is the path, a key
follows a moved file: a capsule that moves an estate relocates the key to
the new path's account first (store under the new account, never
overwriting an item already there, then remove the old), so a run
interrupted at any point resumes with the key in place; a plaintext estate
has no key and nothing moves. The flat-layout adoption does this before its
database rename. A new key is minted into the shared access
group on macOS, so the app and a separately spawned server read one item,
and into the default group on iOS, which has no spawned peer and no
shared-group entitlement. Lookups probe the shared group and then the
default group, where estates keyed before the shared group existed keep
their key. Every key call returns exactly 32 bytes or throws; nothing
returns nil and nothing falls back to plaintext for a file that is not
plaintext. Only a registered estate may hold a Keychain key. Disposal
removes the item from both groups and is best effort: a missing item is not
an error, and a Keychain failure is reported, never allowed to stop a
teardown. The service and access-group strings are the product identity's,
spelled once.

**Identity key custody (R-14, R-219).** Each estate's Ed25519 identity key is
held per port. Swift holds it in the Keychain under service
`com.mootx01.estate.identity`, and LocusKit's `Estate.open` chooses that store;
an ephemeral estate holds it in an in-memory store. Rust holds it in one file
per estate, `<identity folder>/<estate UUID>.key`, a 32-byte seed with no backup
record. The identity folder is the host's per-user `identity` folder. The host
sets it once on the coordinator with `with_identity_folder`. A federating open
or provision passes it to LocusKit; a non-federating open never touches the key
store. A Rust federating open or provision of a durable backend with no folder
fails at runtime with `GeniusLocusKitError.IdentityFolderRequired`. An in-memory
backend needs no folder, and a provision with the ephemeral lifetime uses an
in-memory key store in both ports. Swift needs no folder, because its key is in
the Keychain. Grant signing loads the key from LocusKit in both ports; with no
key loaded it fails with `invalidManifest` in Swift and with
`GrantError::SigningKeyUnavailable` in Rust. Disposal of the identity key
removes it and treats a missing key as success: Swift
`disposeEstateIdentityKey(forEstateID:store:)`, Rust
`EstateCoordinator::dispose_estate_identity_key(estate_id, identity_folder)`.
Destroy disposes of no key (R-217).

Recorded divergences, notes only. Swift verifies a grant against the public half
of the loaded private key; Rust verifies against the manifest's public key. A
federating reopen of an ephemeral durable estate with no folder fails in Rust
with `IdentityFolderRequired`; Swift opens it and reports an absent key at
signing.

**Harness builds.** Under the Swift compile condition
`MOOTX01_HARNESS_KEYFILE`, and under the Rust feature `harness-keyfile`, a
key file beside the database is consulted before the record's kind on every
branch and for every record, so a harness run never reaches Keychain custody
and may serve a converted transient estate. The file's state and the
manifest's declaration still decide as above: a declared-plaintext estate is
created plaintext, key file or not. Absent from every shipping binary in
both ports; no product crate or target enables either.

**Boundary.** The decision never prompts and never migrates; serve runs
under launchd with no TTY. Two estates that are not catalog records, the
resident daemon's and the app container's, take the URL form of the
decision with the machine's ownership stated by the caller. Both ports take
the same decision (`genius_locus_kit::EstateOpenPosture::resolve(record)` /
`resolve_file(database, registered, manifest, backup)`); key
custody differs by platform. Swift holds the key in the Keychain:
`KeychainKeyStore.loadKey` reads it, and `provideKey` mints a first key with
`KeychainKeyStore.createFirstKey()`, which takes no directory and so runs no
R-78 scan. A `duplicateKey` from that mint falls back to `loadKey`.
`createFirstKey(inDirectory:)` carries the R-78 scan, but `provideKey` does not
call it, so the R-78 refusal is not in force on the Swift mint path (R-102
point 1 is open). The Rust port keeps `db.key` beside the database with its
backup record: `load_install_key` reads it, and `create_install_key` makes a
first key only when the estate's own directory holds no encrypted estate
(R-78). Both are re-exported by PersistenceKit. The Rust key is created for a
registered estate only and consulted for a registered estate only.

**Key origin (R-81 step 1).** Each decision can also report how the key it
used came to be. The origin is a value beside the posture, never a field of
it. The new forms are `resolve_with_key_origin` and `resolve_file_with_key_origin`
in Rust, and `resolveWithKeyOrigin` and `provideKeyWithOrigin` in Swift. The
resolve forms return the posture with a `keyOrigin`; `provideKeyWithOrigin`
returns `(key:, origin:)`. The four cases:

- `Minted`: this call created the estate's first key.
- `Existing`: a key already held was used. Rust reads `db.key`; Swift reads the
  Keychain item, through a probe, the any-group read, or the `duplicateKey`
  fallback to `loadKey`. In a Rust harness build (feature `harness-keyfile`),
  a key file at the key path with an encrypted posture reports `Existing`,
  meaning custody was found at the key path. The harness reads the key through
  its own load and reports that load's origin (ADR 0304).
- `RecreatedFromBackup` (Rust only): `db.key` was absent and was rewritten from
  its backup record.
- `RestoredFromBackup` (Rust only): `db.key` was present but unusable, the key
  was taken from the backup record, and the file was left as found.

The invariant, both ports: the origin is present exactly when the posture is
`newEncrypted` or `existingEncrypted`, and absent for `newPlaintextDeclared`
and `existingPlaintext`. Swift never produces `RecreatedFromBackup` or
`RestoredFromBackup`, because Keychain custody keeps no backup record (R-12).
The four cases stay distinct: the mootx01 CLI prints a different notice for
each restore outcome, and the resident host refuses on one of them and
proceeds on the other.

Caller duty (R-79): the kit prints nothing when it restores a key. A caller
that wants to state a restore does so itself, once, from the origin it
receives.

The old forms, Rust `resolve` and `resolve_file` and Swift `resolve(for:)`,
`resolve(databaseURL:registered:manifest:)`, `provideKey(for:)` and
`provideKey(databaseURL:manifest:)`, return no key origin. Every resolve form, old
and new, returns the open config the posture decided beside the posture, the key
read from custody once inside resolve: Swift as the labelled tuple `(encryption:,
posture:)` (with `keyOrigin:` on the new forms), Rust as `(posture, config)` (with
the origin third on the new forms). The order is each port's own form. A Rust
posture carries no manifest method; the manifest word for a config is
`EstateManifestEncryption::for_config`, which gives `off` for an Off config
(ADR 0304). The path forms changed
signature in 7.0.0: the plaintext flag became the manifest's
declaration, so Rust `resolve_file` takes `manifest: Option<EstateManifestEncryption>`,
and Swift `resolve(databaseURL:registered:manifest:)` and
`provideKey(databaseURL:manifest:)` take `manifest: EstateManifest.Encryption?`.
Rust `resolve` and Swift `resolve(for:)` and `provideKey(for:)` take the record and
keep their signatures. They are removed in R-81 step 3 once callers switch to the
origin forms. They are not permanent.

Rust refusal (R-78): `create_install_key` refuses a first key beside an
encrypted estate, and `EstateOpenPostureError::InstallKeyRefusedBesideEncryptedEstate
{ key, estate, detail }` carries that refusal, with `detail` the EstateEncryption
fix-it text as given. Every other provide failure stays `KeyFileUnavailable`.
Swift has no equivalent error. Its mint takes no directory and runs no scan, so
the refusal cannot occur on the Swift path. This is a current port difference,
and it stays one until R-102 point 1 is closed. The R-78 refusal beside another
encrypted estate with no manifest is that difference: Rust refuses, Swift mints.

The encrypted manifest refusal above is not part of this difference. Both ports
refuse that shape with the same five clauses and the same text.

## § FACT_EXTRACTION_DUTY: Bounded source-grounded extraction

**Vocabulary (ruling 2026-09-16).** Four words, used exactly:

- **Extractor**: the model behind the `FactExtractor` interface: NuExtract-tiny
  in the CoreAI worker (Swift) and the ONNX Runtime worker (Rust), Apple
  Foundation Models on Apple platforms.
  Different extractors suit different kinds of data.
- **Formula**: the extraction shape handed to the model: its input form and
  its output form (prompt, chunking, grounding and applicability policy). One
  formula per extractor today; others may be tried.
- **Recipe**: an extractor plus a formula. The recipe ID is
  `provider:model:version` extended with `|fact-workflow-v2|` and the digest
  of the formula (the "host recipe ID" below). A recipe change clears bit 28
  estate-wide. Two recipes exist today: NuExtract with its formula, Apple FM
  with its formula.
- **Extractor chain**: an ordered list of recipes tried in turn, with a
  selector choosing by data type (for example Apple FM after a NuExtract
  rejection). Future work; a chain is not a recipe.

**Peer settle.** Before the duty claims a source
for local extraction (non-upgrade sources only; an upgrade ticket keeps its own
path), it settles the source from a peer result this device already accepted, when
all of these hold:
- this device's acceptance pointer for the source's current work key (the typed key
  when the host extractor is shaped, the legacy key otherwise) names a complete
  result (`completeWithResults` or `completeEmpty`);
- that result's `providerRecipeID` equals this device's active recipe (the full
  host recipe id), so bit 28 keeps meaning "settled under the active recipe";
- the pointer's rank (`DerivationStore.acceptedWithQualityRank` /
  `accepted_with_quality_rank`, this device's own acceptance rank, never synced) is
  at least the rank this device's own publication of a non-upgrade source carries,
  `FactDerivationAdapter.localPublicationRank` / `LOCAL_PUBLICATION_RANK` (1), so a
  rank-0 baseline receiver profile never settles a source.

The settle is LocusKit `markFactExtractionSettled` / `mark_fact_extraction_settled`
(bit 28 alone, guarded on live source, same content and active recipe in one
transaction); the source counts as skipped and the extractor is not called. A
pointer that fails to read never settles: the source stays owed and the duty
extracts it. Another recipe, or a lower rank, leaves the source owed. The rule does
not ask who produced the result, so after a switch away from a recipe and back,
a source whose accepted result is still that recipe's (the other recipe never
re-extracted it) is settled without re-extraction too. The equality is on the
full host recipe id, which differs by build, port, qualifier and policy, so the
settle fires only between devices on the same build, port, qualifier and policy;
a Swift device and a Rust device never settle from each other's results. A move to
matching on recipe root plus package must change this equality in the
same change. The receiver writes nothing
for this, so nothing echoes; the duty's bit-28 write is a local write like any
other settle, and a peer's inbound seam ignores the bit. Both ports.

Fact extraction is experimental. A source the active recipe REJECTS is
SETTLED for that recipe: the workflow sets LocusKit bits 28 and 29 together
(`markFactExtractionRejected`), the row leaves the debt, and the rejected set
is a corpus for analysis. The drain lane's `pending` is runnable plus
retrying plus blocked; `rejected` is reported beside it and never owed.
Each source's checkpoint row keeps the outcome, the reason and the
rejected-candidate count, keyed by recipe. A settle loop whose batch made no
progress while something is retrying waits out the earliest scheduled retry
(at most 120 s) instead of stopping; a blocked provider is not waited for.

GeniusLocusKit defines fact extraction as standing Signal 14,
`fact-extraction`. The signal fires every 3,600 seconds when the estate changed, has a 7,200-second
freshness target, and uses single concurrency.

**Activation contract (FACT_EXTRACTION_WIRE §2).** At estate open the
resident daemon resolves Signal 14's live state through a single decision
function (`resolveFactExtractionCycle` in Swift, equivalent in Rust) that
reads the estate's `fact_extraction` setting and the provisioned extractor and
applies one of three mutually exclusive cases:

1. **Setting is `.off`:** Signal 14 stays inert. The operator has disabled
   extraction for this estate. No activation call is made.
2. **Setting is `.on` and an extractor is available:** Signal 14 is live. The
   daemon calls `activateFactExtractor(_:recipeID:for:)` /
   `activate_fact_extractor` with the extractor and its recipe ID, then passes
   the live cycle closure as `factExtractionCycle:` /
   `fact_extraction_cycle`. Each tick claims a `duty-fact-extraction` queue job
   before running a bounded batch.
3. **Setting is `.on` but no extractor is available:** Signal 14 stays inert.
   This is the common case in a fresh install where no model assets are
   installed. It is logged and treated as a normal operating condition, not an
   error: the daemon continues serving.

In every case the gate below decides whether a tick extracts anything;
on an estate that has not opted in it refuses, so a live Signal 14 runs no
extraction.

**The gate (off by default).** Fact extraction is off by default until it has
been tested on our private estate (Bob, 2026-12-23; ADR 0224). One gate decides
whether it runs, in both ports: Swift `GeniusLocusKit.factExtractionPermitted(for:)`
(internal), Rust `EstateCoordinator::fact_extraction_permitted` (crate-internal).
It opens only when the estate's `feature_preference.fact-extraction` row is
enabled. Only a deliberate opt-in writes that row: `mootx01 preference set
fact-extraction on|off` (MOOTX01_CLI_SPEC), or the test seam (Swift
`@_spi(Testing) permitFactExtractionForTesting(for:now:)`, Rust
`permit_fact_extraction_for_testing` under
`#[cfg(any(test, feature = "test-seams"))]`). There is no build permit.
GeniusLocusKit holds that rule itself: the row's one writer is Swift
`setFactExtractionEnabled(_:for:now:)` / Rust `set_fact_extraction_enabled`,
which both opt-in paths call. It changes only the row's `enabled` and keeps its
other fields. The generic preference writers (`setWorkerPreferenceJSON` /
`set_worker_preference_json`, `setFeaturePreference` / `set_feature_preference`)
refuse a change of `enabled` for task `fact-extraction` before any write, an
absent row counting as disabled, so no other caller can open the gate; a policy
or profile edit that keeps `enabled` is stored. The table's setting writers
(`setSetting` / `set_setting`, `setSettings` / `set_settings`) refuse the key
with `writtenOnlyBySetter` / `WrittenOnlyBySetter` (ADR 0230, ADR 0233). An
absent row keeps the gate shut. A stored `fact_extraction` `"on"` never opens
it: CE 1.1.4 to 1.1.6 estates hold one, and so does any estate an install
provisioned. Neither install nor upgrade writes the row. A later release flips the default,
and `mootx01 upgrade` then asks the user to turn extraction on, as it offers
encryption; until that release the default is off. Status: the one-writer
setter and the generic-writer refusal are built; the opt-in command is not
built, so the shipped build never extracts.
When the gate refuses:

- `prepareFactExtractionBatch` / `prepare_fact_extraction_batch` returns no
  batch and the extractor is not invoked, so `runFactExtractionBatch` /
  `run_fact_extraction_batch` returns a zero result;
- `factExtractionWorkStatus` / `fact_extraction_work_status` reports the debt as
  `disabled`, `runnable` 0, `workerReason` `"featureDisabled"`;
- the fact-extraction duty debt is 0, provider-upgrade debt included;
- local-execution eligibility for task `fact-extraction` is `disabled`;
- the `fact_extraction` drain lane reads idle (pending 0, in flight 0) with
  detail `fact_extraction off`.

`activateFactExtractor` / `activate_fact_extractor` still registers an
extractor: registration is not extraction. An absent
`feature_preference.<taskId>` row reads as `FeaturePreference.absent(taskID:)` /
`FeaturePreference::absent(task_id)`: disabled for `fact-extraction`, enabled
for every other task. The gate covers task `fact-extraction` only: lattice
scoring (task `lattice-score`, the GLiClass FDC classification) and the other
feature preferences keep their defaults, and lattice scoring runs on an estate
whose fact extraction is off.

The host recipe ID is the recipe root (the configured id up to any
`|fact-workflow-v2|` marker, so re-wrapping an id is a no-op), the marker
`|fact-workflow-v2|`, and the SHA-256 (lowercase hex) of the recipe source
(`factWorkflowRecipeSource` / `workflow_recipe_source`, 4.80.0). The source is one canonical JSON array (sorted keys inside an object,
no slash escaping), in this order:
1. provider id, model id, model version, schema version;
2. maximum input characters and maximum facts per source, as JSON integers;
3. the extractor's execution identity;
4. its shape capabilities, an array (`null` when the extractor is not shaped; a
   shaped extractor with none is `[]`);
5. the qualifier: Swift `[package id, provider recipe id, task recipe id, execution
   identity]`, Rust the same plus the qualifier's template catalog id;
6. the qualification policy: `[mode, profile id, qualified-for-filtering (a JSON
   boolean), languages (sorted by UTF-8 bytes), positive threshold, negative
   threshold]`, each threshold its IEEE-754 bit pattern in lowercase hex;
7. the qualification language hint;
8. the port's behaviour tokens in a fixed order. Both ports carry
   `original-overlap-v2`, `array-prompt-v2`, `partial-facts-v1`,
   `source-word-boundary-v1`, `source-attribution-v2`, `canonical-association-v2`,
   `source-value-recovery-v1`, `grounding-v1` and `eligibility-v1`; Rust adds
   `qualified-exclusions-v2`, `evidence-scope-v4-current-employer` and
   `completed-chunk-aggregation-v2`.

Every missing value is `null`, never `""`. JSON string escaping makes the encoding
injective: two different inputs never give one id. The two ports' ids for one
configuration differ by design (the Rust behaviours and template catalog). The
shared fixture `P14-fact-workflow-recipe.json` pins each port's bytes over one set of
inputs, and the inputs that gave one id under the earlier encoding give different
ids: a `|` inside a spec field (both ports), and in Swift a `,` inside a language, a
missing versus an empty qualifier execution identity, and an unshaped extractor
versus one with no capabilities.

Changing this generation clears bit 28 estate-wide; reattaching the unchanged
generation is a no-op. The 4.80.0 encoding changed every recipe id once, so the
first activation on a build carrying this specification's 4.80.0 is a recipe switch through this path: in every
provider-upgrade mode except `selectedSources` it clears bits 28 and 29 on every
source and the duty re-extracts each source once, refreshing stored facts in place
and re-scoring them; under `selectedSources` the activation keeps
completed sources and only the selected ones run. No upgrade step is needed. A
`qualified-workers.json` fact-extraction profile carrying a literal host recipe id
computed before this specification's 4.80.0 no longer matches; no shipped configuration carries one.

**Operator trust matches the full host recipe id.**
A `qualified-workers.json` preferred-worker catalog entry and a receiver profile
that name a fact-extraction recipe match the full host recipe id, never its root.
That id is a digest over the build's spec, execution identity, capabilities,
qualifier, policy, hint and behaviour tokens, so it changes with any build,
qualifier or policy change, and it differs between the Swift and Rust ports. After
an upgrade that changes any of these, regenerate these files from the recipe id the
upgraded host reports; until then the entry no longer names the host's recipe.
Matching on recipe root plus package is a design question left open.

**Provider selection in product hosts.** `fact_extraction` is the host's on/off
switch; the gate above still decides whether a batch extracts. When it is
on, `fact_extractor` chooses exactly one provider:

1. **`apple`:** Apple Foundation Models on macOS and iOS when the system model
   reports available. The Rust product has no Apple provider and stays inert
   with one diagnostic line.
2. **`nuextract`:** CoreAI NuExtract in the hidden Swift child process on
   macOS, or ONNX Runtime NuExtract in the sibling Rust worker on Linux. iOS has no
   NuExtract provider and stays inert with one diagnostic line.

The Apple product builds `MootFoundationModelsKit` unconditionally and the
`apps/mootx01` package floor is macOS 27. NuExtract first resolves settings
module path overrides, then the pinned model staged beside the product binary;
a transient estate reads only its own optional settings directory and does not
depend on the user's install-wide `config.json`. `serve`, `dream` and `drain`
use the same provider builder and activation recipe. `dream` pays one bounded
batch per pass; `drain` pays the settle loop (§ DUTY_LIFECYCLE). Deferred and
rejected work does not spin.

That cycle calls `runFactExtractionBatch` / `run_fact_extraction_batch`; the
batch returns a zero result when the limit is non-positive, no extractor
recipe is registered in the running coordinator, or the gate refuses.

**Conversation date (4.50.3).** For an extractor that selects its own
templates, the shaped request carries the source drawer's `eventTime` as
`sourceContext` `{"conversation_date": …}`, which the extractor keeps in the
canonical payload. Both ports write it as ISO 8601 UTC with a millisecond
fraction and `Z` (`2025-04-07T18:20:00.000Z`):
`FactQualificationWorkflow.conversationDate` /
`fact_qualification_workflow::conversation_date`, pinned to the same strings by
one test per port. The Rust function is PersistenceKit's
`timestamp::format_iso8601`, which clamps to 0001..9999.

**Fact extraction batch prefetch (4.44.0).** Before its per-source loop, a
batch whose extractor selects its own templates (`selectsTemplates`) hands it
the batch's requests (`ShapedFactExtractor.prefetch`), each owed source's
first-chunk request as `route` builds it (`FactQualificationWorkflow.shapedRequest`
/ `fact_qualification_workflow::shaped_request`), and ends the prefetch once
the loop is done (`endPrefetch` / `end_prefetch`), also when the loop throws.
The selected extractor runs the requests stage by stage (FACTEXTRACTIONKIT_SPEC
§ Stage-ordered prefetch), so each model serves the batch before the next
loads. Only work this device runs itself is prefetched: none when the batch has
a coordination context or upgrade tickets, or when local execution is not
eligible now; no structural or empty source; no source whose checkpoint (same
digest and recipe) is already past its first chunk or ready to publish. The
loop is unchanged: it extracts every source as before and reads what the
prefetch kept.

**Fact extraction batch cancellation (4.47.0).** A cancelled batch stops
before its next retried discard, before each prefetch request's stage (so the
prefetch calls no further model; FACTEXTRACTIONKIT_SPEC § Stage-ordered
prefetch) and before its next source, and ends as cancelled. Swift reads its
task's cancellation at those points and also before each routed entry of a
source, and throws `CancellationError`, so a source mid-extraction stops and is
not stored. A Rust batch carries a `FactBatchCancellation` flag
(`FactExtractionBatchWork::cancellation`) checked at the batch's points and
returns `GeniusLocusKitError::Cancelled`; a source whose extraction has begun
finishes and is stored, because `extract_shaped` takes no cancellation. No
product host cancels a Rust batch today.

**A recipe switch re-queues extraction (4.47.0).** `activateFactExtractor` /
`activate_fact_extractor` with a changed recipe clears bit 28 on every source,
a bitmap write the audit log does not carry; it marks the fact-extraction
duty's census count stale (§ DUTY_LIFECYCLE census), as a batch does, so the
next `enqueueDuty` counts the reopened debt and the duty queues the
re-extraction. Before 4.47.0 the census kept answering the debt it had
counted before the switch, and a host that had already settled extraction in
the same process re-extracted nothing.

**One source's state (4.47.0).** `factExtractionSourceStatus(_:sourceID:)` /
`fact_extraction_source_status` read the duty's checkpoint for one source: its
outcome, the reason it recorded (empty when none) and the recipe it was
extracted under; nil / `None` when the duty has not visited it.

Each batch reads a bounded, drawer-ID-ordered selection of active, nonempty,
non-tombstoned bit-28 debt. A retained sweep cursor advances past deferred or
rejected records and wraps at the tail. Each selected source gets at most one
bounded original-body chunk per batch. The Distiller is not involved. Scalar
and UTF-8 offsets, accumulated grounded candidates, retry time, attempts and a
CAS lease are retained in the existing per-estate QueueKit database.

Outcomes distinguish `pending`, `partial`, `completed`, `completedEmpty`,
`notApplicable`, `needsSubdivision`, `rejected`, `retryScheduled` and
`blockedProvider`. Fingerprint-only and dataset handles, and whitespace-only
content, are inapplicable under policy v1; prose, conversations, code, JSON and
mixed text remain eligible. This is not a claim that all eligible types have
been benchmark-qualified. Content, content-kind or generation changes reopen
their evaluation.

NuExtract requests an array of facts. A valid explicit empty collection/template
is empty success; malformed JSON or wholly rejected grounding is not. The latter
receives one smaller-window corrective retry after 30 seconds, then remains
visibly rejected without setting bit 28. Context/output-budget exhaustion halves
the chunk window down to 128 scalars, then rejects explicitly. A full candidate
budget also requests subdivision. Runtime failures back off from 30 seconds to
one hour; provider-unavailable work waits five minutes. A retry time belongs to
one source and cannot block later sources. No source-wide candidate cap silently
drops tail facts. NuExtract trust metadata is host-owned, not calibrated model
certainty; case-normalized evidence may select an exact source line containing
both endpoints, but grounding still does not prove semantic correctness.

`factExtractionWorkStatus` reports ready/running/partial/retry/blocked/rejected,
inapplicable and valid-empty counts (all debt `disabled` while the gate
refuses), and (4.54.0) `blockedReason`, the recorded
reason of the first source the provider blocked, appended to the detail as
`; blocked reason: R` (a finder member that loaded on no unit of its compute ladder reads
`finder member: ` and the typed failure of the last rung it tried, `unavailableBackend` only for a Swift
load error that carries no typed reason (R-169); such a source retries after 300 s; 4.105.0: a refused Neural Engine
is a recorded fallback, FACTEXTRACTIONKIT_SPEC § The compute ladder, never a blocked source). The drain lane reports unresolved work
separately from in-flight work, with outcome counts in detail. Inapplicable work
is not successful extraction and does not count as runnable debt.

The native NuExtract provider runs inside the supervised mootai child
(`mootai serve`, MODELRUNTIMEKIT_SPEC § The mootai child); the long-lived host
owns the `FactExtractor` client and the private pipe, never the model or KV
cache. Swift and Rust parents speak worker protocol 6 with the same four-byte
big-endian length plus JSON envelopes and optional typed `errorCode`; a child
that answers in another protocol version is a protocol fault. A classification
or generation waits for its deadline plus the grace. The Tiny's extraction
waits for its client's request timeout (60 s by default); only its shaped prompt
follows the budget's deadline plus the grace, with that timeout as the fallback.
A request past its watchdog fails `timedOut` and the child is killed, since it
may be wedged on the engine; only its other requests in flight are resent, as
after a death (MODELRUNTIMEKIT_SPEC § The mootai child, Watchdogs and Failures).
Many requests are in flight at once; the child is recycled after its request cap,
exits after its idle time, and is released when nothing is left to host
(Lifecycle and limits). Swift does not invoke Rust code.
Apple FM remains a native, system-owned provider with a request timeout and
context-window errors mapped to subdivision. Its cancellation depends on the
system framework. Rust runs prepared inference outside the resident coordinator
mutex. Persistent extraction holds and heartbeats QueueKit's stream drain lease
before reclaiming a previous process's claimed jobs.

Accepted candidates become source-anchored KGFacts with the evidence quote,
Unicode-scalar and UTF-8 byte offsets, source digest, extractor provider/model/schema
metadata, current search projection and version, and operational bitmap. The
duty stages candidates until the whole source completes. Publication may retire
only positively replaced duplicate machine assertions; absence from output is
not retraction. Empty, failed, partial and rejected passes retire nothing.
Manual and imported facts are preserved. The KGFacts, extractor registry, projection fields,
and bit-28 store contract remain owned by
[LOCUSKIT_SPEC § FACT_EXTRACTION](LOCUSKIT_SPEC.md#-fact_extraction-fact-extractor-registry-kg_facts-evidence-and-projection-columns-factsextracted-bit-schema-v20).

Activation and settlement are idempotent. Reattaching the unchanged active
recipe creates no debt and returns zero; changing recipes clears bit 28 through
the LocusKit registry transaction. Fact IDs are deterministic within a source
generation; existing retired IDs are not resurrected. The minted id
(`distilledFactID` / `distilled_fact_id` over `factSemanticKey` /
`candidate_semantic_key`, which carry the recipe and schema) is the fallback: the
fact adapter replaces it, after normalizing the facts to the source and before
keying canonical values by id or digesting the artifact, with the id of a stored
fact naming the same claim and bound to the same work key (LocusKit
`inheritStoredFactIdentities` / `inherit_stored_fact_identities`, LOCUSKIT_SPEC
§ FACT_EXTRACTION, Identity refresh): a typed and an untyped result never take
each other's rows, and a legacy unbound machine fact (no binding) is not matched,
so re-extraction files the claim under a new row beside it and the positive
replacement rule retires the legacy row. Within those bounds a recipe switch
refreshes an identical fact in place, keeping
its id, tunnels, history and review state and taking the new confidence and
recipe metadata, with one audit entry; a withdrawn row stays withdrawn; a replay
of the same recipe stages the same artifact and is retained without a write. The
typed canonical values travel to LocusKit in the publication context
(`canonicalValues` / `canonical_values`), which writes them with the facts. LocusKit publishes facts,
audit-gated duplicate retirement and bit 28 in one transaction only if the source
body is unchanged and active and the recipe is still active. A stale generation
publishes nothing. Checkpoint staging precedes publication, and a crash after
publication is harmless because bit 28 fences replay. Queue/domain transactions
are separate; no estate or queue schema migration is introduced.

## Sensitivity-withheld recall count

Every GLK-owned recall carrier (`GLKRecallResult`, `FederatedRecallResult`, and
`VagueRecallResult`) carries `withheldBySensitivity` / `withheld_by_sensitivity`.
It is the number of primary drawers that LocusKit's default-injected sensitivity
ceiling excluded while every other predicate in that carrier's request frame
admitted them. An explicit sensitivity predicate disables that default and
reports zero. Federated recall counts only the successfully grant-authorized
source estate's content-and-scope-admitted candidates; vague recall counts only
hop-1 primary vague candidates, never hydrated constituents. The count is
calculated from LocusKit's persisted candidate set; excluded drawers do not cross
the LocusKit boundary. Recall hits, scoring, ordering, and defaults are otherwise
unchanged. The union-best recall's primary candidates under a question with no
named scope are the question's candidates (every lane's uncut ids, each once,
counted by the pool load in both ports); a browse, or a
question over a named scope, counts the frame scan's (4.38.0; 4.56.0).

## Counted endpoint hydration

`hydrateWithSensitivityCount` / `hydrate_with_sensitivity_count` forwards the
exact supplied candidate IDs and frame to LocusKit and returns
`GLKHydrationResult`: admitted drawers and the sensitivity-only count. GLK
performs no sensitivity classification or loaded-minus-admitted subtraction.
No rejected drawer or rejected-ID list crosses this API. For ARIA keystones,
the supplied population is the ranked topK endpoint IDs presented for hydration,
not all graph endpoints. Ranking and later provenance projection are unchanged.

## § SIGNAL_READ — Independent stored-signal reads

`signalCapabilities` / `signal_capabilities` and `querySignal` / `query_signal`
provide a handle-scoped independent read. The first supported selector is
`{kind: dense, model: ri, scope: {estate: true}}`; `random-indexing-v1` is the
accepted resolved model spelling. Its representation is FP32 and its result
kind is `sources`. RI representations and wing/estate LSA reads are specified
in the sections above. Other syntactically
valid model/kind/scope combinations outside these implemented readers return
`unsupported` without resolving hidden nodes or falling back to RI.

Select this provider before any candidate/scoring computation. Candidates come
from its stored vectors, without lexical, Hamming, matrix, graph, preference,
MiniLM, routing or other-provider execution. An ID/access admission read through
LocusKit is permitted and is not a candidate-ranking lane. Apply the authorized
request filter and current-basis coverage before the candidate cap; recheck
current source access while hydrating the resulting evidence. Bodies come from
LocusKit, never from a vector payload.

`mode` must equal `only`; query text must be nonempty. Result limit and optional
candidate budget are each 1...256. The default candidate budget is
`min(max(limit * 4, 64), 256)`. This budget bounds the selected candidate frontier;
it is not a count of hidden source rows. Discovery reads registered provider and
published-basis metadata without model inference. Available discovery does not
promise that a particular query has vocabulary hits or indexed rows.

Every result carries a read receipt naming requested/applied selector, actual
resolved model, representation, basis generation, scope, availability and reason,
selected candidate origin, coverage, elapsed milliseconds and applied budget.
Wing reads add optional `scopeGenerations` for separate wing basis digests; no common
coordinate space is implied. `fallback` is `none`. Returned count and
`coverage.complete = false` are reported for bounded reads;
unmeasured eligible/indexed counts stay absent. A bounded query cannot attest
whole-estate completion. Usable current rows may be returned with
`reason = incomplete_generation`; an unpublished generation or wholly uncovered
admitted cohort remains explicit rather than successful empty coverage.

Missing producer/float rows/query vocabulary and unsupported selectors remain
observable. Store failures and a basis changing during the read fail; no error
is converted into balanced recall. Existing named presets and score defaults
retain their contracts. This independent reader is distinct from setting a
fusion lane's weight to zero.

## § RECALL_ROUTER: Recall router and Route 1 (cross-encoder conversation routing)

The recall director runs an ordered route list once per scored recall, before
the lane request is built and before `rerankDirective` / `rerank_directive` is
read. A request that already carries a directive is never re-routed.

### Route structure

Each route has three parts:

| part | type | Route 1 |
|---|---|---|
| preference key | estate setting, a preferences-table row (`"on"` / `"off"`, default `"on"`) | `cross_encoder_routing` |
| predicate | `(queryText: String) → Bool` | `isConversationQuestion(query)`: quoted speech, a speaker cue (said, told, asked, replied, mentioned), the "what did X say" form, or a conversation / transcript / chat / session / meeting / call reference; case-insensitive; the cue list is shared with Rust `CONVERSATION_CUES` |
| transform | `GLKRecallRequest → GLKRecallRequest` | set `rerankDirective = .apply(reason: "route:cross_encoder_routing")` (Swift) / `rerank_directive = RerankDirective::apply(Some("route:cross_encoder_routing"))` (Rust): the degradable directive: the stage reranks the head when it can run and, when it cannot, reports the degrade reason and leaves the ordinary lane order standing. The fail-closed `.strictTranscript()` / `strict_transcript` directive (empty strict pool → zero rows) belongs to the `moot_memory_recall_transcript` operation alone; the router never sets it, so a routed ordinary question never loses results |

The director applies the first route whose preference is `"on"` (or absent:
absent defaults to `"on"`) and whose predicate is true, then stops. It does
not apply multiple routes to one request.

### `GLKRecallResult.route` / `route`

`String?` (Swift) / `Option<String>` (Rust). The preference key of the route
that transformed this request, or nil / `None` when no route fired. It is nil
for every non-scored recall path. Both ports expose it on `GLKRecallResult`
beside the existing `crossEncoder` / `cross_encoder` field.

### Preference `cross_encoder_routing`

Estate setting (a preferences-table row, § Estate preferences table). Values
`"on"` / `"off"`. An absent row defaults to `"on"` (the product default). The
director resolves every route's preference before calling the router,
`RecallDirector.provisionedRecallRoutePreferences(for:)` (Swift) /
`EstateCoordinator::provisioned_recall_route_preferences` (Rust), one table
read per route in the list, using the same fail-quiet plain-string
read pattern as `fact_extraction`, and passes the resolved map keyed by
preference key. The router itself never reads the estate. The key the read
uses and the key the result reports are the route value's single
`preferenceKey` / `preference_key`.

Off means: the router returns the request unchanged. The cross-encoder stage,
the model, and the transcript operation are untouched by the preference.

### Implementation coordinates

| port | file | route value / list / apply | call site |
|---|---|---|---|
| Swift | `RecallRoute.swift`, `crossEncoderRoute.swift`, `recallRoutes.swift`, `applyRecallRoutes.swift` | `RecallRoute` (preferenceKey, predicate, transform); `crossEncoderRoute`; `recallRoutes: [RecallRoute]`; `applyRecallRoutes(_:preferences:)` walks the list | `RecallDirector/GeniusLocusKit+recall.swift` before `let directive = routedRequest.rerankDirective` |
| Rust | `recall_router.rs` | `RecallRoute` (preference_key, predicate, transform); `CROSS_ENCODER_ROUTE`; `RECALL_ROUTES: &[RecallRoute]`; `apply_recall_routes(request, &preferences)` walks the list | `coordinator/recall_scored.rs` `recall_scored`, before the directive is read |

Adding a route is appending an entry to `recallRoutes` / `RECALL_ROUTES` with
its own preference key, predicate and transform. The apply function does not
change.

No manifest or dependency change required; `ContextDistillLib` was already a
dependency in both ports.

## Estate preferences

Every USER-OWNED estate switch is one `EstatePreferenceKey`, stored as an
estate setting: a row of the estate preferences table named by the key's raw
value, holding the plain string `"on"` or `"off"` (§ Estate preferences table,
*The estate settings*). `provisionPreference(_:_:for:now:)` writes
`value.rawValue` through `EstatePreferenceTable.setSetting`, `now` stamping
the row; `provisionedPreference(_:for:)` reads `setting(_:)` and returns the
key's default for an absent row, an unrecognised string, or a storage error.
Rust: `EstateCoordinator::provision_preference(handle, key, value, now_ms)`
writes `value.as_str()` through `set_setting`; `provisioned_preference(handle,
key)` reads `setting(key.as_str())` and returns the default under the same
three conditions. Neither reads the estate manifest. ON is the ruled product default for the five keys
I-28 seeds and OFF for `fact_extraction`, which I-27 seeds; the
seeding capsules write the value explicitly (never overwriting a value already stored) so a later
default change cannot silently flip an estate already in use.

| `EstatePreferenceKey` case (Swift / Rust) | setting key | allowed values | default |
|---|---|---|---|
| `.factExtraction` / `FactExtraction` | `fact_extraction` | on, off | off |
| `.consolidation` / `Consolidation` | `consolidation` | on, off | on |
| `.contradictionSweep` / `ContradictionSweep` | `contradiction_sweep` | on, off | on |
| `.crossEncoderRouting` / `CrossEncoderRouting` | `cross_encoder_routing` | on, off | on |
| `.maintenance` / `Maintenance` | `maintenance` | on, off | on |
| `.adaptiveRecall` / `AdaptiveRecall` | `adaptive_recall` | on, off | on |
| `.factExtractor` / `FactExtractor` | `fact_extractor` | nuextract, apple | nuextract |

`fact_extractor` selects the engine the fact-extraction duty uses when the duty fires;
`fact_extraction` (on/off) is the host's switch. Neither opens the fact-extraction gate
(§ FACT_EXTRACTION_DUTY, *The gate (off by default)*). Absent or unrecognised
values read as `nuextract`. No seeding capsule: absent reads as the default on every estate without a
migration step.

The encoder compute units (`encoder.compute_unit`, `encoder.bulk_compute_unit`) are not
`EstatePreferenceKey` cases: they live in the estate settings `config.json`, read through its <!-- external -->
well-formed check (§ Encoder compute units and lanes).

## Handle-scoped consumer access

All consumers and tests outside GLK address an estate only with an
`EstateHandle`. The stale-only read set is `listRooms(in:wing:)`,
`auditTrail(in:rowID:)`, `meta(in:key:)`, and the existing drawer, tunnel,
fact, and node-name reads. These reads preserve lower semantics; no universal
caller sensitivity filter is implied. The frame-filtered drawer read applies
its frame admission rule.

The mounted write set is `setMeta(in:key:value:)`,
`setSSCFacts(in:_:for:now:)`, and
`setSubjectRepresentation(in:drawerId:subject:pipelineVersion:at:)`, and the
three receiver verbs `reconcileDerivedArtifacts` / `reconcile_derived_artifacts`,
`acceptTransferredDerivation` / `accept_transferred_derivation` and
`rewindDerivationAcceptance` / `rewind_derivation_acceptance`.
Each rejects stale, quiesced, or draining handles before the lower write and
remaps lower-operation errors through GLK's verb boundary. The receiver verbs
check the mount state first: a quiesced or draining estate is refused with
`EstateQuiesced`; otherwise the recall generation is bumped. Then reconcile
checks its `limit` (1...256), then the handle (`estateNotOpen`). SSC-fact and
subject writes return their updated-row counts. `expunge` remains the existing
`ExpungeVerbOutcome`-returning verb; no archive-specific expunge twin exists.

Rust: `EstateCoordinator::meta` is the stale-only twin of `meta(in:key:)`,
`audit_trail` the stale-only twin of `auditTrail(in:rowID:)`, and `set_meta`
the mounted-write twin of `setMeta(in:key:value:)`; it also refuses
an estate setting key with `InvalidManifest`. The enrichment-status write
`updateEnrichmentStatus(in:rowID:newProvenance:changedBy:now:)` /
`update_enrichment_status` rejects only a stale handle: in both ports a
quiesced or draining estate still writes, and no recall generation is bumped.

## Rebuild visibility

The basis retrain (`reindexCorpus` / `reindex_corpus`) opens the
derived-rebuild span for its whole length and closes it on every exit path,
on both ports, so `moot_rebuild_status` reads `running` from the first
training pass to the publish. A driver that waits on that status before
stopping a serve therefore never stops it mid-retrain. Before 2026-09-25 only
the Swift retrain opened the span; on Rust only the `moot_reindex` backfill
did, and the benchmark importer stopped every Rust wing-estate build with the
retrain a few hundred documents in, leaving a shadow generation `building`.
The Rust NeuronKit theta and growth-probe paths, which run the retrain with
the coordinator lock released, bracket it with the same span under short
locks. The Swift paths retrain through `drainDuty`, whose batch runs
`reindexCorpus`, which opens the span itself.

The retrain reports its progress: once when training starts, once per
re-embed batch, once before publish (`CorpusRetrainingProgress`: phase,
model ids, documents done of total; CORPUSKIT_SPEC B-24). The kit keeps the
latest report per estate while the span is open (`derivedRebuildProgress` /
`derived_rebuild_progress`, the `data.progress` of `moot_rebuild_status`) and
hands each report to the estate's host observer
(`setRebuildProgressObserver` / `set_rebuild_progress_observer`). Hosts
print; kits never do: the resident daemon and the drain command log one
stderr line per report in the duty lines' format
(`mootx01 reindex: re-embedding lsa-v1,random-indexing-v1 — 64500/152696`).
Closing the last span drops the report. Every span is closed with the token
its open returned (`openDerivedRebuildSpan` / `open_derived_rebuild_span`);
the token carries the estate's span generation, which each estate open
assigns fresh and `close` drops, so a run that outlives an estate close cannot
close a span the reopened estate opened. A span opened on a handle that is not
open opens nothing, and its token matches no later close.
Gate: `RetrainSpanTests.swift` and
`rust/tests/retrain_span_parity.rs`.

### Who asks for the retrain (Bob, 2026-09-25)

A stdio serve is stateless and does only what it is asked. An import tail
(`moot_json_import`, `moot_palace_import`, the vault import) writes its
drawers, queues their encode jobs and replies; the background workers encode
every drawer to full coverage (§ Calm scheduling, ADR 0225). It never
retrains the basis on its own.
The serving transport decides what happens next (`ServeTransport`, declared
by the host: `setServeTransport` / `set_serve_transport` (a handle not in the
registry stores nothing, as a span opened on a handle that is not open opens
nothing), `.stdio` until the
resident runtime says `.resident`):

- **resident**: the tail queues the retrain-basis duty
  (`requestRetrainIfResident` / `request_retrain_if_resident`) only when the
  import queued at least one drawer for encode (the report's
  `enqueuedForEncode` / `enqueued_for_encode` is above 0; an import that
  queued nothing asks for nothing), and the
  resident's own duty worker pays it, under the span, with progress. The
  request queues only when no foreground call holds the gate, and returns true
  when it sent a job or the resident already has the kind marked queued
  (finding a pending job sets that mark). With the gate held and no mark it
  queues nothing and returns false; the resident's duty cadence queues the
  retrain once the corpus owes one (CORPUSKIT_SPEC B-25), and the import's
  growth counts toward it.
- **stdio**: nothing is queued. The caller asks: `mootx01 drain`, the
  finisher, asks the corpus whether a retrain is owed
  (`basisRetrainOwed` / `basis_retrain_owed`: a trainable slot never
  trained, or the indexed corpus grown past max(25, 10%) of the trained
  count; CORPUSKIT_SPEC B-25) and pays the retrain-basis duty when it is;
  or `moot_reindex`, a caller asking for the full backfill, retrains as
  before (`reindexMissing(handle:now:retrainTail:)` /
  `run_reindex_responsive(.., retrain_tail)`, true only there).

Before this rule the Swift tail retrained every large import inline and the
Rust tail retrained only imports over the 10,000-job cap, in a thread with no
span; the two ports built different estates from the same seed. Gate:
`RetrainSpanTests.transportDecidesTheRequest`,
`rust/tests/retrain_span_parity.rs` (transport test), the CorpusKit owed
tests.

Swift's `reindexMissing` retries a `drainTimeout` from the encode drain
barrier, which is not an outage (`CORPUSKIT_SPEC.md:1250`, § 6,
`drainTimeout`); any other error surfaces at once, `CancellationError`
included. Cancellation is checked between attempts, so a cancelled task throws
before the next one. A close does not end the wait by itself: the next attempt
returns early on a closed estate's barrier, and that ends it. With `drainWaitBudget` set, the last
`drainTimeout` is rethrown once the wait reaches it (the check runs between
30 s waits, so the last wait can overrun it). The public `awaitEncodeDrain` / `await_encode_drain` still
pass `drainTimeout` up.

Port gap (Swift-first): Rust has no drain-retry wait. `await_encode_drain`
makes one `await_ingest_drain` call and returns its `DrainTimeout` as an
error. The Rust twin follows as fix-forward `glk-rust-drain-retry`.

## Security repair contract

Production `reindexCorpus` / `reindex_corpus` retrain over every document with a hardcoded backstop budget (10,000,000 documents, 24 hours, 30 sweeps) and cooperative cancellation; there is no settings key. A provider skipped at a backstop keeps its serving basis and is logged at error level as LSA-degraded; the calls return normally. The retrain, the span backfill, the subject backfill, the SSC facts backfill and fact extraction each have a queued form on the per-estate QueueKit queue (`duty-*` streams, DutyQueue): the standing-signal tick queues owed duties and drains them as claimed jobs, the `dream` finisher and `upgrade` enqueue and drain to settlement, and a job reclaimed after a crash re-runs its idempotent batch. A retrain duty batch pays 1 unit when it completed and 0 when a backstop was reached, so a degraded retrain leaves the debt owed (`remainingDebt` 1).

### Bounded accounting and dynamic signals

A scored recall's sensitivity-withheld count is candidate-relative, derived
from the retrieval work already performed. It is not a total estate count.
Each mode selects one primary candidate evaluation, so overlapping lanes do
not double count. Standing signals support idempotent removal together with
their subscriptions, enabling runtime preference reconciliation.

## § MATRIX_RECORDS: Matrix persistence, refresh, and retirement

This contract replaces whole-estate snapshot persistence. Pure matrix math,
temporal ordering, backdated-event handling, and the full-recompute decay rule
remain unchanged. GLK owns the schema and lifecycle; PersistenceKit owns row
I/O, transactions, caching, and physical maintenance. Hosts call GLK.

### Record storage and publication

Counts and decayed projections are independently keyed records: field/bit,
co-occurrence pair, and directed temporal pair/lag bucket. Calibration uses
per-model bucket records and update timestamps independent of refresh
generations. Metadata records hold serving generation, watermarks, and
restartable progress. No current runtime writes an estate-wide serialized
matrix, calibration registry, or migration inventory into a BLOB or file.

Every refresh stages a complete generation in batches of 256 bounded cell
records; publication atomically advances its checkpoint only after all cells
are verified. The count math folds forward; decayed projections are recomputed
in full. Readers never combine generations. Calibration outcomes arriving
during a refresh must not be overwritten by that refresh. Hydrate/flush includes
every new matrix table and its calibration state.

### Refresh ownership

One refresh owner per estate coalesces repeated requests. Full computation and
persistence do not hold request-serving coordinator isolation or the Rust
coordinator mutex. The preceding complete generation remains readable until
the new one is published; publication deletes it in the same transaction.
With no generation, matrix scores remain zero and refresh
status identifies the missing generation; unrelated recall remains usable.
Required event-time metadata is read without
hydrating Drawer bodies. Working-memory admission and row-batch limits are
explicit: defaults admit 1,000,000 audit events, source rows and matrix entries
per pass. Audit replay and the pure math still use an in-memory working set;
this is not a streaming-math rewrite. Exceeding an admission limit defers work
without replacing a valid generation.

The hourly temporal signal requests work, rather than awaiting a complete
rebuild inside the governor tick. Explicit dream/maintenance callers may await
the same work outside request-critical coordination. Close and cancellation
fence late publication. An accepted request is not a completed refresh.

Installing the matrix tier for an open estate (`rebuildDerivedAccelerators`,
both ports) follows the same ownership rule, under one contract in both ports.
A handle with registered storage has its matrix worker refresh the tier, and a
new generation is published unless the handle is frozen. A handle with no
registered storage has no matrix worker, so its tier is rebuilt in place from
the handle's audit log and drawers, deterministic in the injected `now`. A
frozen handle (one in `matrixFrozenHandles`, or named by Swift's `frozen: true`)
still has its tier rebuilt and installed in memory, but no generation is
published and the vector sidecar is not flushed, on either branch. An unfrozen
handle has its registered vector sidecar flushed after the rebuild. A quiesced
or draining handle is refused with `estateQuiesced`, at entry in both ports and
after the refresh suspension in Swift. `estateNotOpen` is the refusal for a
stale, closed, or replaced handle only. Swift's per-call `frozen:` argument has
no Rust counterpart: Rust takes the frozen state at open only. The sidecar flush
that `drain()` makes after quiescing follows the same frozen rule (see Lifecycle
sequence).

A storage-backed rebuild returns a tier decayed at its own `now` in both ports.
When the refresh joins a matrix pass already running at another `now` (its
decayed-as-of stamp, `decayedAsOfMs` / `decayed_as_of_ms`, differs), the rebuild
waits for that pass, requests the refresh again through the same owner, and
repeats until the installed tier's stamp equals its `now`. Each wait ends one
pass, so the loop ends. The decayed contributions are recomputed at that `now`;
the stamp is never assigned alone. A joined pass already decayed at the caller's
`now` is accepted as it stands. Standing temporal and training requests keep
their coalescing unchanged. Both branches are deterministic in the injected
`now`. The stamp and `now` are epoch milliseconds in both ports.

After the Swift refresh suspension the refusals are ordered. A stale, closed, or
replaced handle reports `estateNotOpen` first. A refresh worker error is then
thrown as that error. `estateQuiesced` is reported only for a refresh that
succeeded. A refusal after the suspension does not undo a generation already
published and installed, so `estateQuiesced` does not mean nothing happened. Rust
holds `&mut self` through the wait, so no quiesce can interleave there; it has no
post-wait quiesce check, and its wait error keeps its existing mapping.

### Migration and storage recovery

Historical migration belongs in a floor-selected GLK migration capsule, not
the current runtime or ordinary estate open. Fresh estates create only the
record representation. Migration preserves canonical Drawers, audit/history,
KGFacts, unrelated indexes, calibration buckets and update timestamps.

Install/upgrade is offline: normal estate use stops until the upgrade succeeds.
Create the record tables, preserve and verify calibration, drop matrix_snapshot,
regenerate F/O/T and decay from authoritative records, verify,
then reclaim space before advancing the estate format. A 10–15 minute rebuild
is acceptable; no legacy-matrix conversion, dual serving representation, or
online migration handover is required. An interrupted rebuild restarts safely.

The durable phases are rebuilding, reclaimPending and complete. An unreadable
calibration payload is a blocking migration error, never an empty registry.
Only the historical capsule retains the legacy calibration decoder. Existing
snapshot writers, loaders and registration APIs leave the current runtime.
Unknown sidecar paths are never swept.

Rebuild and physical reclamation are distinct. Persist reclaimPending
until existing PersistenceKit maintenance has run under exclusive estate
access, or the backend explicitly reports reclamation inapplicable. Failure
retries reclamation, not the completed rebuild. Report actual file/WAL sizes
and measured bytes returned, never the deleted BLOB length. Zero bytes after
successful maintenance is valid.

Frozen/read-only access performs no migration, schema creation, persistence,
or reclamation. iOS uses the native embedded upgrade owner and restartable stages;
neither a command-line executable nor a child process is required.

### Acceptance

Required module gates cover record/calibration round-trip, incomplete publication,
calibration preservation, migration retry and selective retirement, and measured
reclamation. Refresh ownership and close fencing also require lifecycle review.
Real-estate latency and iOS suspension
qualification remain separate evidence requirements; a module test does not
claim either.

## § DUTY_LIFECYCLE: Two kinds of work, one coordinator, one finisher

The Brain layer carries two kinds of background work with budgets four orders
of magnitude apart. The lifecycle keeps them apart so neither can hold the
other, a host tick, or an estate.

**Class A: recall-driven queue work.** The REM cycles read the `dreaming`
stream that recall verbs fill. Event-driven, subsecond, and dependent on
nothing below.

**Class B: model-bound row-debt sweeps.** Span encode (bit 27 clear), subject
backfill (NULL subject) and fact extraction (bit 28 clear). Each is a count of
owed rows, each is paid in bounded batches as a claimed job on its own
`duty-*` stream, and each calls an external model per row at seconds per call.
The debt is bursty at import and at a format upgrade and near zero in steady
state, where one capture creates one owed row that the next tick pays. Class B
never blocks Class A, never blocks a host tick, and never runs on an estate
unless a host asked for it.

**Batch limits and the source lease.** Every Class B duty has a batch limit,
and fact extraction has a per-source inference lease that fences a source
while a model call is in flight. Both are supplied by the host from the
settings module, never read at the call site.

A source's lease and its retry deadline count from the instant the run
claims that source, not from the run's start. The fact-extraction run takes
the caller's clock beside its `now` and reads it once at each source claim;
that one reading starts the source's lease and, after a failed or refused
attempt, its retry deadline. A source claimed late in a long run therefore
gets a whole lease. The run's `now` still stamps the run itself (its
checkpoint sequence and settle marks). Tests pass a fixed or stepped clock;
no engine reads the system clock (I-8). Both ports. Status: not built; both
ports count from run start today (Swift
`FactExtractionBatchWork+runSources.swift`, Rust `run_sources.rs`), and the
change rides the fact-extraction fix-forward after 1.2 ships fact extraction.

The recall signal log (4.27.0; 4.28.0 written by the Ranker) is the one other
setting the director reads through the host: `config.json` top-level key
`signal_log`, an absolute path. When present, the Ranker appends one JSON
line per scored candidate on every scored recall (INTERFACE §
configureSignalLog for the line: the formula name, its score `final`, the
row's lane-max relevance `raw`, every atomic column with `span` and `cross`
null when not scored, the lane ranks, the final rank), so
the values behind each score can be analysed across searches offline and a
formula designed from the evidence. Absent or empty, nothing is written; the
log never ranks. The file a recall writes is named by the request's door
(`GLKRecallRequest.door`, the tool or recipe that issued it): no door or
`memory_search` writes the configured file itself; every other door writes
the sibling `<door>-<basename>` in the same directory (`recall_precise-…`,
`recall_temporal-…`), so a harness that asks one question through two doors
reads each door's rows from its own file and the replay never tells them
apart by row. The recall recipes name their door on every request they
issue (CognitionKit SPEC 2.11.0); the general door names `memory_search`.

Developer mode scores every formula on one retrieval (ADR-034, 4.37.0).
With a log configured, the Ranker scores the pool under every formula in
the library, each with its own resolved parameters (its defaults, then the
manifest `recall_formula_params` table, then the Shape's), and writes each
formula's score and its rank in that formula's own order (score descending,
id ascending) on every row (`formulaScores`, `formulaRanks`; the header
lists `formulas`). The formula the Shape or manifest names is still the one
whose order the call returns: the others are the same retrieval's answers
under the other arithmetic, so one logged pass yields every formula's
figure and a benchmark runs the retrieval once. The extra scorings are
arithmetic over columns already on the rows; the cross column is scored for
the whole pool under the log as before. Without a log nothing extra runs.

| key (`config.json` `duties` object) | default | meaning |
|---|---|---|
| `fact_extraction_batch` | 16 | sources per fact batch |
| `subject_backfill_batch` | 32 | rows per subject sweep (sized so one batch of ~10 s Apple calls fits the cadence) |
| `fact_source_lease_seconds` | 120 | per-source in-flight fence; must exceed the extractor's request timeout |
| `fact_extraction_cadence_seconds` | 3600 | resident duty-worker cadence (Signal 14 fires on it too, enqueue only) |
| `anomaly_sweep_chests` | 8 | chests scored per anomaly-sweep batch (a chest is at most 500 drawers; a first scoring is at most 250 000 pairs, every later write is linear) |
| `chest_rebin_batch` | 1 | rooms re-binned per chest-rebin batch (a re-bin is one sort and one transaction; ADR-026) |

The kit exposes them as `DutyLimits` / `configureDutyLimits(_:for:)` (Rust
`configure_duty_limits`); its batch, lease and size defaults equal the values above. It carries no cadence: the
host reads `fact_extraction_cadence_seconds` from MootProductIdentity's settings. It also
carries `referenceExpansionLimits: ReferenceExpansionLimits` (Rust
`reference_expansion_limits`) for consolidation and defrag rendering. Swift's
trailing initializer parameter defaults to `(maxBytes: 8_388_608, maxRatio: 64)`;
Rust `Default` derives the same value from `ProductSettings::default()`.
These fallbacks apply only when no host installs limits for the handle.
`init(settings:)` / `from_settings` copy the host's
`context_distill.reference_expansion_max_bytes` and
`context_distill.reference_expansion_max_ratio` through
`ReferenceExpansionLimits(settings:)` / `ReferenceExpansionLimits::from_settings`,
without clamping. The host already installs `DutyLimits` per estate; the kit
performs no settings I/O. Consolidation snapshots that handle's render policy
once and threads it through both composition paths and fold-ins; defrag uses
the same regeneration path. The span-encode
batch is not a settings key: it is an estate manifest value
(`provisionedEncoderBatch` / `provisioned_encoder_batch`). A transient
estate reads its own optional settings directory; a registered estate reads
the product configuration directory. A pass fits inside its cadence: the batch
sizes are chosen so one batch completes well before the next tick.

**Subject length (4.45.0).** A subject is at most 120 characters (grapheme
clusters, `DrawerStore.subjectLengthContract` / `SUBJECT_LENGTH_CONTRACT`). The
subject-backfill sweep cuts a producer's answer over that length before the
register gate sees it (`subjectCutToContract` / `subject_cut_to_contract`, both
ports): at the last whitespace character among the first 121, with the
whitespace before the cut dropped, or at 120 characters when that window holds
no whitespace. A character is whitespace when its first scalar has the Unicode
White_Space property, in both ports, so the ports cut at the same place. An
answer within the length is unchanged. Length never refuses a drawer: a
producer that gave text leaves the drawer with a subject unless the register
rejects it for another rule, which marks it refused (below). The Apple subject
rider asks once more when its first answer is over the length, stating the
limit and the answer's length; it returns that answer, or its first one when
the second is empty, and the sweep cuts whatever still overruns.

**Subject backfill: failures (S-607, S-608, S-620).**
- A producer answer of `.refused` / `Refused` marks the drawer refused for the
  producer's pipeline: it leaves the debt and that pipeline never asks it again;
  a later producer pipeline sees it as debt.
- An answer the register still rejects after the cut
  (`SubjectRegister.violations` / `subject_register::violations` non-empty; an
  empty answer is `empty`) is marked refused the same way, with reason
  `inadmissible: <violations>`: the violations joined with `, `, each `empty`,
  `tooLong(<n>)`, `multiline`, `untrimmed` or `narrativeFrame("<prefix>")`,
  the same bytes in both ports.
  It counts in `refused`; nothing is stored as its subject, and
  `skippedInadmissible` / `skipped_inadmissible` reads 0.
- The Apple producer answers `.unavailable` only for the service's moment: rate
  limit, concurrent requests, timeout, assets unavailable, the task's
  cancellation, or the Neural Engine having no resources (S-620). Every moment
  but cancellation is matched by domain plus code, on the thrown error or any
  error reachable from it through `NSUnderlyingErrorKey` or
  `NSMultipleUnderlyingErrorsKey`, so it counts whether it arrives typed or
  converted into `NSError`:
  - `FoundationModels.LanguageModelError` 1 (rate limit) and 8 (timeout);
  - `FoundationModels.SystemLanguageModel.Error` 0 (assets unavailable);
  - `FoundationModels.LanguageModelSession.Error` 0 (concurrent requests);
  - `FoundationModels.LanguageModelSession.GenerationError` 6 (rate limit),
    1 (assets unavailable) and 7 (concurrent requests);
  - `com.apple.appleneuralengine` 54 (no Neural Engine resources).

  The framework pairs are the ones the typed cases carry as `NSError` in the
  SDK. The walk visits each distinct error once, so a shared or cyclic error
  graph ends; a graph of more than 256 distinct errors, where a service moment
  cannot be ruled out, is answered `.unavailable`. Every other error for a
  drawer (a typed `LanguageModelError` or `GenerationError` case other than
  those moments, a SensitiveContentAnalysis failure whose graph carries none of
  those pairs, any unrecognised error) is `.refused` with the error's text as
  reason (S-608).
- On `.unavailable` the sweep stops at that drawer and fails: that drawer is
  not marked, and the drawers before it in the batch keep what they got (a
  subject written or a refusal marked). The lane does not ask the producer
  again for five minutes. During the wait a sweep returns a zero report.
- While a wait is recorded, the `subject_backfill` drain lane's detail ends
  `; blocked reason: R`. The first sweep past the wait that is not answered
  unavailable clears it.
- The wait is held in memory per estate and dropped at close. The Rust lane has
  no producer and the same wait and reporting.

**The census.** What a duty owes is a count over the estate (the chest
re-bin census counts the drawers of every chest, the subject census every
drawer, the fact-extraction census folds every source), and the tick asks
for it on every pass. On a large estate a count taken every tick is the tick:
measured on a 152k-drawer estate (2026-09-20, both ports), the resident spent
its whole budget recounting debts that had not changed and the span encode
got one batch per 42 seconds with the encoder idle. So the count is taken
only when something that can change it was written. Per open estate the kit
keeps the audit cursor it last folded, the set of duties whose count may have
changed, and the last count per duty; `dutyDebt` folds the audit events
written since the cursor before it answers. A verb that only flips a flag
dirties the duty that flag feeds (`setSubject` and `subjectRefused` feed the
subject backfill; `encodeComplete` and `reindexComplete` feed none); every
other verb is a structural write and dirties every duty. A duty's own batch
dirties that duty, because a batch's writes are bitmap and column updates
the audit log does not carry and the drain's "remaining" must be fresh. The
span-encode duty is the first exception: a batch that paid a full encoder
batch (`encoder_batch` units or more) read full debt pages, so debt is still
owed, and its count drops by the units paid instead of being taken again;
a short batch is the signal the work is done and is counted fresh, and a
drop that would reach zero, or a count already dirty, is counted fresh too,
so the drain never stops on a subtracted count. The same short batch is the
only one that counts the drawer debt to decide whether the container
centroids settle. The two scope-list duties are the other exception. The room topics and the wing
lexicon owe a list of rooms or wings; their fresh count keeps that list, and
their batch pays from it: a scope it builds leaves the list and the count
drops by one, and a scope whose build is refused (over budget, fewer than
three sources, no vocabulary) stays owed and counted and is set aside until
the duty is next counted fresh. Their writes land in CorpusKit tables only,
so the scopes a batch did not build cannot have changed; recounting after
every batch loaded every room's or wing's cohort once per batch, and a
refused first room was retried without end (a 4,986-drawer LifeBench
estate ran 5,678 room-topic batches in fifteen minutes with the debt fixed
at five, sampled 2026-10-06). An audit write still dirties them. The
anomaly sweep is the third exception: its count is its retained owed set
(below), and its batch, inline or the resident's split settle, drops the
count by the containers it scored instead of dirtying it; a batch that
scored none is counted fresh. A structural verb other than `capture` also
marks the container centroids owed a full rebuild: a captured drawer has no
vectors until it is encoded, and its encode folds it into the lanes by key.
A write marks its duty when it lands: a batch that writes in pages marks after each page that wrote, and every span-encoder registration on an open estate marks the span encode; a handle not in the registry marks nothing.
A clean duty answers from its last count; a dirty one is counted again. The
cursor starts at the first census of an open, at the last instant of the
previous millisecond, so a long audit history is never folded from its
first event; the fold is bounded per call, and a burst past the bound
dirties everything rather than trusting a partial fold. A duty whose
producer or extractor is absent answers zero
without caching, so a prerequisite that arrives later gets a real count.
A span-encode or fact-vector duty with no encoder (the dead-lane marker counts as none) is lane off: its debt
stays owed at its last census reading with the stop reason `no encoder` (the bare words; a host's duty line adds `lane off: ` before them), and it is not counted again, queued or drained
until an encoder registers. A gate that waits on debt does not wait on lane-off debt.
A handle not in the estate registry is refused with `estateNotOpen` before
any count and before the prerequisite check, and writes no census. A close,
or a close and reopen, during the count is refused the same way, so no
census is inherited by the next open.
Both ports (`Brain/DutyCensus.swift`, `brain/duty_census.rs`).

**The status reads the census.** Every answer `dutyDebt` / `duty_debt_at`
gives (counted fresh, answered from the last count, or zero for an absent
prerequisite) is kept per open estate and duty with the instant it was
given. The drain status reports the `wing_lexicon`, `room_topics` and
`lattice_score` lanes from that reading and never counts them itself:
those counts load every wing's or room's cohort, and a status call on a
152,421-drawer estate spent over ten seconds there (sampled 2026-10-02).
`pending` is the reading's count and the detail appends `, census <N>s
ago` (whole seconds, floored, never negative); before the duty queue has
counted the duty on this open the lane reads `pending` 0 and `, census
pending`. The duty queue's own counting, scheduling and dirty-marking are
unchanged, and `close` drops the readings with the census. The census refuses
a handle not in the registry with `estateNotOpen` before any count is taken.
A census write from a call begun before a close, or a close and reopen, is
refused by that call's open check, so no census is recreated for a closed
estate or inherited on reopen. The
`retrain_basis` lane is read from the Corpus on each call (one read of its
index-state rows and its basis row), not from a census reading.
The retrain duty's own census count is 1 while `basisRetrainOwed` / `basis_retrain_owed`
is true, else 0.

**The retrain's outcome.** A basis retrain's outcome is recorded once per
retrain, on this open. Completed: the `DutyKind.retrainBasis` /
`DutyKind::RetrainBasis` census settles to 0 until a write dirties it (once
this open's census has been counted; before that, the next read counts it),
and the resident may queue the retrain again once it is owed. Degraded (a
backstop was reached and the serving basis was kept): the census is left
owed and the resident does not queue the retrain again on this open.
`reindexCorpus` / `reindex_corpus` record it themselves. A host that runs
the bounded retrain outside them brackets it with `basisRetrainBegan` /
`basis_retrain_began` and `basisRetrainEnded` / `basis_retrain_ended` (on
every exit) and records it with `recordRetrainOutcome` /
`record_retrain_outcome`, which `enqueue_owed_duties` reads. Both ports bump
the recall generation at the retrain's start and at its end. A census fold
while the retrain works (Swift: another call on the kit while
`reindexCorpus` awaits the corpus; Rust: a host retraining without the
coordinator lock) may take writes the retrain never trained on, so a
completed retrain whose census cursor moved since it began leaves the
retrain duty dirty, counted fresh at the next read, instead of settled.
In Swift, a close, or a close and reopen, during the retrain throws
`estateNotOpen` and records nothing. In Rust, `reindex_corpus` borrows the
coordinator for its whole run and `close` takes it mutably, so no close can run
during it. A host that drains the retrain-basis duty through
`drain_duty_split` (NeuronKit's governor, AriaMcpKit's duty drain and dream
runner) runs the retrain with the coordinator lock released, so a close can
land during it; the commit then returns `EstateNotOpen` and records nothing. `recordRetrainOutcome` / `record_retrain_outcome` on a
handle not in the registry records no outcome and changes no census, and
still drops the entry cursor.

**Hosts.**

- **Resident (`serve --http`)** is the product's cadence. The governor tick
  and the standing signals only ENQUEUE owed duties; they never pay a batch
  inline, so the tick returns in milliseconds whatever the model is doing.
  One worker PER DUTY per estate, its own task or thread, pays ONE bounded
  batch per cadence off the tick, span encode every 30 s (the span signal's
  cadence), fact extraction every `fact_extraction_cadence_seconds`, the
  anomaly sweep daily and the other workers every 300 s (§ Calm scheduling), so a fast lane never waits behind a
  slow one; the duty queue carries the remainder forward (a
  batch that paid something and left debt requeues, a batch that paid nothing
  stops; single occupancy is durable). The worker holds the coordinator only
  around the queue claim and the row write, never across a model call.
  The resident's enqueue list includes the basis retrain. It is queued while
  its census count says it is owed, and not again on an open whose last
  retrain degraded. Explicit requests (`requestRetrainIfResident`, upgrade,
  drain, the theta hook) queue it ungated. A retrain job never carries itself
  forward.
- **`mootx01 dream` is the coordinator, not the worker.** It takes the
  `dreaming` lease and heartbeats it for its whole life, runs the due REM
  cycles, then for each Class B duty whose lease is free and whose debt is
  non-zero enqueues and pays ONE batch, and exits. It never loops until
  settled. One invocation, one bounded pass. Three failures end the command
  with exit 1 in both ports and run no later step: a duty stamp the HLC
  refuses (`counterExhausted`), printed as `mootx01 dream: <duty> duty
  refused: …`; a lattice-score failure other than a refusal; and an estate
  that is not open. Any other duty enqueue or drain failure prints a line
  (Swift: `mootx01 dream warning: …`; Rust: `mootx01 dream: <duty>
  error: …` or `… enqueue error: …`) and the pass goes on; the command
  exits 0. MOOTX01_CLI_SPEC § 5.2 gives each port's lines.
- **`mootx01 drain` is the finisher.** It runs attached to its caller, holds
  the encode lease as before, and additionally pays the settle loop for every
  Class B duty in the order root rebuild, span encode, subject backfill, fact
  extraction, then the other Class B duties in their existing order (chest
  re-bin before the anomaly sweep), the same in both ports: enqueue and drain
  until the lane reads idle or a batch pays nothing. A later pass (the
  span-encode rollup, a chest re-bin) can set `merkle_rollup_pending` back to
  `1`, so before its settled line the drain reads the meta again: at `1` it
  runs the root rebuild once more, and if the meta is still `1` it prints
  `mootx01 drain: roots still owed for <estate>` on stderr instead of the
  settled line and exits 1. When it cannot read the meta on an estate that is
  open (a meta read error; in Rust also a poisoned lock), it never prints the
  settled line: it prints `mootx01 drain: cannot read roots state for
  <estate>: <error>` on stderr and exits 1. Status: not built; today that case
  refuses as roots still owed and does not print the cause.
  Fact extraction runs under its heartbeated stream lease; span encode and
  subject backfill are exclusive through their claimed queue job (single
  occupancy per estate and duty). One progress line per batch
  goes to stderr (`mootx01 drain: <duty> — <paid> paid, <remaining> remaining`)
  and, for an estate that keeps one, to the estate log. Before its last line
  (`mootx01 drain: duties settled for <estate> …`) it closes every estate it
  opened, so each SQLite write-ahead log is checkpointed into its database and
  no `*-wal` / `*-shm` sidecar is left in the estate directory; a caller may
  stop the process on that line. A sidecar another process keeps alive is
  named on stderr. When `drain` exits, every lane it owns reads idle or has no
  runnable work, and nothing it started is still running.
- **A stdio `serve` spawns nothing.** No startup dreamer, no exit dreamer, no
  periodic dreamer, no exit drainer. A caller that wants debt paid runs
  `drain` (settle) or `dream` (one pass) itself. This is the scripting and the
  sandbox contract: when a stdio serve exits, no process it started is
  running on the estate.
- **`mootx01 upgrade`** pays the settle loop for the facts backfill. It never
  forces a basis retrain because facts were written: the retrain runs only when
  one is owed from an earlier run (its debt record) or the CorpusKit B-25 gate
  says so (MOOTX01_CLI_SPEC § 5.3).

**The settle loop is the bulk path.** `payDutyUntilSettled` /
`pay_duty_until_settled` is the settle loop: enqueue and drain until the duty
owes nothing or a batch pays nothing. Its callers are `drain` and `upgrade`;
a caller passes `clock` so a due fact retry is judged at the real pass instant
after batch time.
The word *impatient* names exactly one thing in this substrate, the write
mode (`WriteMode.impatient`: encode one record inline before the write
returns). No duty method is impatient and no bulk path may carry the word.

**Lease rule.** A `DrainLease` TTL bounds crash takeover, never work. Any
holder that can run longer than the TTL heartbeats it for as long as it holds
it. Two holders of one stream lease on one estate is a defect, not a
concurrency mode.

**Duty claims and reclaim.** Every claim of a duty's jobs (`drainDuty` /
`drain_duty`, Rust `claim_duty_jobs` until `complete_duty_job`) is made under
the heartbeated stream lease `duty-claim-<duty>`. It is taken through the
queue checkpoint store with one token per acquire and held until the claimed
jobs are replied; an empty claim drops it at once. While another live process
holds it, a drain claims nothing and reports `leaseHeld` / `lease_held`, for
every duty, and the settle loops wait out up to four lease TTLs. A backend
with no checkpoint store claims without a lease.

**A drain cut short by a close.** For a `drainDuty` interrupted by a close:
claimed jobs get no reply before the batch runs, and the next mount's
reclaim resets them; a throw from inside the batch, or from the census mark
after it, replies with concerns; a throw from the count or the open check
after the replies leaves them replied to as done (Swift).

**A failed duty batch.** A duty batch that fails in span-encode (the batch,
the span debt count or the centroid rebuild), facts-backfill, room-topics,
lattice-score, wing-lexicon or retrain-basis fails its drain with the
underlying estate failure (`underlyingEstateFailure` /
`UnderlyingEstateFailure`), reason `duty <wire name>: [<step>: ]<detail>`, in
both ports; the claimed jobs complete with concerns and the failure is
logged. Subject-backfill, fact-extraction, anomaly-sweep and chest-rebin
failures pass up unchanged: the drain adds no `duty <wire name>:` prefix and
returns the error its step gave. Swift rethrows the thrown error as it is
(a storage failure stays the storage error); Rust returns the step's
`GeniusLocusKitError`, where a LocusKit failure is already
`UnderlyingEstateFailure` carrying its text. The prefix is the contract;
`<detail>` is each port's own error text.

**A failed done reply.** A duty batch that succeeded but whose done reply to the
queue fails is not itself a drain failure, in both ports: the failure is logged,
the job is counted in `jobsRun` / `jobs_run` and its batch is paid. The job stays claimed
until the next durable mount reclaim resets it, and the idempotent batch re-runs.
A batch that failed still replies with concerns and fails the drain as above.

**A failed duty census or queue call.** A duty census count, its enqueue and
its drain claim fail the same way, `duty <wire name>: <step>: <detail>`, in
both ports. The census steps are debt count (span-encode, subject-backfill),
centroid debt, upgrade debt (fact-extraction), room topic debt, lattice debt,
lattice upgrade debt, wing lexicon debt and retrain debt. The queue steps, for
any duty, are pending count, payload, send and drain. The fact-extraction work
status, the anomaly-sweep and chest-rebin owed counts, the estate lookup and
the HLC stamp `counterExhausted` pass up unchanged; `counterExhausted` stays
typed. A count reached inside a room-topics or wing-lexicon batch is wrapped
twice, the census step inside the batch step.

**Reclaim at mount.** At the first durable SQLite mount of an open's duty
queue, each duty stream whose claim lease this process can take has its
in-flight jobs reset to new under that lease. A stream another live process
holds is left alone. Batches are idempotent, so a re-run converges; that
includes a claim from a binary older than the lease. The reclaim is
non-fatal: a stream it cannot ask about or reset is logged and skipped.
Frozen and in-memory queues skip it. `reclaimStaleDutyJobs` /
`reclaim_stale_duty_jobs` run the same reclaim. Gate:
`Tests/Integration/GeniusLocusKitIntegrationTests/DutyStreamReclaimTests.swift`
(`reclaimDutyClaimAtMount`, `residentQueuesOwedRetrain`,
`degradedRetrainStaysOwed`); `rust/tests/integration/duty_stream_reclaim_tests.rs`
(`reclaim_at_mount_dead_holder`, `reclaim_at_mount_live_holder`,
`resident_list_runs_owed_retrain`, `degraded_retrain_stays_owed`).

**Anomaly sweep is a Class B duty, per container.** `DutyKind.anomalySweep` /
`DutyKind::AnomalySweep` (wire name `anomaly-sweep`, stream
`duty-anomaly-sweep`). Its unit is the **container**: a chest, or the room
itself while drawers are filed directly on it (every room never re-binned;
LocusKit `Estate.containers(in:room:)`). Its debt is the set of containers
owed a scoring: a container is owed until it has been scored once, and
again whenever a write touches any of its drawers. The change signal is the
estate's audit log: the debt read folds every audit event since a
checkpointed cursor into per-container dirty marks, kept in the queue
checkpoint store on stream `anomaly-sweep-checkpoints` (the `cursor` row;
one roster row per container, see § CHESTS); a room's `chestRebin` event
dirties every container of that room, and `reanchor` dirties the container
a drawer left and the one it joined. A container at or above
`ChestPlacement.capacity` is not scored; its room is owed a re-bin instead.
The fold reads each touched container's own live count
(`Estate.liveDrawerCount`), not its room's listing. An estate with no cursor
in which no roster row is clean starts its cursor at the last instant before
the first debt read instead of folding its audit history: the listing below
owes every container that is dirty or has no row, which is every container
that history could name (on a 1.17M-drawer import, 2.35M capture events,
16,000 folded per read, each re-owing containers already scored). A clean
row (the whole-estate sweep writes them and no cursor) is not owed by the
listing, so an estate that has one folds its history, and a write after the
whole-estate sweep is owed.
The owed set is retained per open estate: the first debt read of an open
lists the tree once (every container that is dirty or never scored, under
capacity) into the set, the audit fold and every dirty mark add to it, and
a scored container leaves it once its roster row reads clean after the
scoring (a write that dirtied the row while it was being scored keeps it
owed). No later debt read lists the tree again in that open; `close` drops
the set. A batch scores at most `anomaly_sweep_chests` owed containers; a
scored container's roster row is written clean by the scoring itself; the
retained set carries the remainder forward. A container with no drawers and
no roster row (retired by a re-bin after it joined the set) is skipped
without a write. The first listing checks the gate before each room and the
audit fold before each container; only finished pages advance the fold's
cursor and add to the set, and a listing the gate stops adds nothing, so no
partial list is retained. Signal 5 enqueues only. The scoring runs with
the coordinator released on both ports (Swift: the actor suspends around
the detached pairwise loop inside `runAnomalySweepBatch`; Rust: `claim_duty`
lists the owed containers (`anomaly_sweep_listed_work`), `DutyWork::run`
scores them (`anomaly_sweep_score`), and `commit_duty` settles them
(`anomaly_sweep_settle`); `anomaly_sweep_prepare` serves
`run_anomaly_sweep_batch`). Status: on develop a sweep drained through
`drain_duty` still scores inside `commit_duty` (Duty phases, above).

**Chest re-bin is a Class B duty.** `DutyKind.chestRebin` /
`DutyKind::ChestRebin` (wire name `chest-rebin`, stream `duty-chest-rebin`).
Its debt is the set of rooms holding a container at or above capacity. One
batch re-bins `chest_rebin_batch` rooms whole (`Estate.rebinRoom`), deletes
the roster rows of the containers the re-bin retired and marks every
container still standing owed. The batch works from the owed-room list a
finished count retained; it checks the gate before every room, the first
included, and checks the room's capacity again before re-binning it. A paid
batch dirties the duty's count. The resident, `dream` and `drain` pay it
like every other Class B duty; `drain` settles it before the anomaly sweep
so a finished estate has no oversized container.

## § CHESTS: Incremental cohesion per container (ADR-026)

**Statistic.** Unchanged: per drawer, the mean character 3-shingle Jaccard
similarity to every other drawer in its container; z-score against the
container; anomalous (bit 26) at z ≤ −2; a container under 3 members flags
nothing. Restricted and secret drawers are outside the cohort and never
carry a roster entry.

**Roster row.** One row per container on stream `anomaly-sweep-checkpoints`,
keyed by the container node id (lowercase): `{container, wing, room, dirty,
roster: {entries: [{id, digest, sum}]}}`. `digest` is the SHA-256 of the
content the drawer was scored with; `sum` is the exact Int64 sum of its
quantised similarities to every other entry; `dirty` is the owed mark.
Written by compare-and-swap; the row is the truth and every pass is a
reconcile. Both ports write the same keys.

**Quantised similarity.** `CohesionRoster.quantise(ShingleSimilarity.similarity(a, b))`
= `round(jaccard × 2²⁴)` (SubstrateML § 5.5c). Sums are `Int64`. Exact and
order-independent, so the incremental path, the batch path, Swift and Rust
agree bit for bit.

**Pass.** For a container: load the roster and the container's live
`(id, digest, content)` (LocusKit `Estate.drawersIn(containerNodeId:)`);
derive removed (in the roster, not live or a digest that differs) and added
(live, not in the roster); apply removed then added, by drawer id, each
against the roster as it then stands:

- add: similarity to every entry; each entry's `sum += q`; the drawer enters
  with `Σq`.
- remove: the departed drawer's old content is read back by id (a
  tombstoned drawer keeps its content); `sum −= q` for each entry; the
  drawer leaves.
- then flags: `CohesionRoster.flags` from the sums; bit 26 written only
  where it flips. Flags are derived; a crash between sums and flags costs
  nothing.
- fallback: a departed member whose old content cannot be read back with
  the digest it was scored under (expunged content is zeroed; a drawer
  whose digest moved) rescores the container whole (at most 250 000 pairs)
  and replaces the roster.

**No pre-image.** No verb rewrites a drawer's content in place: the
`moot_update_memory` path is `mutate` (state and confirmation axes plus a
note), supersession files a new drawer, expunge zeroes and tombstones. A
digest can therefore differ from its entry only for a drawer that is gone,
which the remove and fallback cases cover, so no pre-image stream is
written. If a content-rewrite verb is ever added it must write a pre-image
before the drawer, or the sweep pays the whole-container fallback.

**First scoring** of a container with no roster is the add procedure
applied to each drawer in id order, paid by the duty on its cadence; never
inside `mootx01 upgrade`. `anomalyFlagSweep` (the whole-estate form)
rescores every container whole and replaces every roster.

## Fact review: confidence floor and provisional facts (contract 2.0.0 C17)

**Confidence floor.** The estate-wide fact confidence floor is an estate
setting: the preferences table's `fact_confidence_floor` row (Swift
`GeniusLocusKit.factConfidenceFloorKey`, Rust `FACT_CONFIDENCE_FLOOR_KEY`;
§ Estate preferences table, *The estate settings*), holding `factConfidenceFloorText(floor)` /
`fact_confidence_floor_text`: Swift's shortest round-trip `String(Double)`
(`0.0`, `0.35`, `1.0`, and `1e-05` below 1e-4), which the Rust function
writes character for character. It is not an `EstatePreferenceKey`, because
those are enumerated switches.

- `provisionFactConfidenceFloor(_:for:now:)` / `provision_fact_confidence_floor(handle,
  floor, now_ms)` writes the row, `now` stamping it, and refuses a value that is not a finite number in [0, 1] (Swift
  `invalidManifest`, Rust `VerbError::UnderlyingEstateFailure`, as each port's
  preference write refuses a disallowed value) and writes nothing.
- `provisionedFactConfidenceFloor(for:)` / `provisioned_fact_confidence_floor`
  returns the floor, or 0 when the row is absent, does not parse, lies outside
  [0, 1], or cannot be read (fail-quiet, like `provisionedPreference`). No
  migration seeds it: an absent row is the ruled default 0.
- The extraction batch reads it once, before the drain lease, and applies it
  where a source's chunk result is staged (FACTEXTRACTIONKIT_SPEC
  § Confidence floor): a typed result through `FactConfidenceFloor.apply` /
  `apply_confidence_floor` (its `<template>:below_floor` reasons go into the
  checkpoint's rejection counts), an untyped response through the response
  form. Each dropped candidate counts in `candidatesRejected` /
  `candidates_rejected`. A source whose every fact was dropped settles as
  rejected, like one whose every fact the parser refused. A floor change takes
  effect from the next batch and never touches stored facts.

**Judge switch.** The floor cuts the judge's confidence, and the judge stage
runs only when the effective switch is on: the settings key
`fact_extraction.judge` when set, else the installed judge package manifest's
`default_switch`, else `off` (FACTEXTRACTIONKIT_SPEC § Judge stage, Stage
switches; both ports). With it off, an installed judge package
stays installed and unused, every candidate keeps confidence 0.5, and the
floor applies to that 0.5 (the default floor 0 keeps every candidate).
`mootx01 models install` never writes the switch. The switch is a
settings-directory key, read by the activation, not by this kit.

**Unset floor and the judge's default cut.** The floor is unset while the
preferences table has no `fact_confidence_floor` row (`storedFactConfidenceFloor(for:)`
/ `stored_fact_confidence_floor` answer nil / `None`; a row present but
unreadable, unparseable or outside [0, 1] counts as set and reads as 0). The
extraction batch cuts at the stored floor when set, else at the active
extractor's `defaultConfidenceFloor` / `default_confidence_floor` (the running
judge package's `default_cut`), else at 0. A floor the estate sets, 0
included, always wins over the package's cut, and `provisionedFactConfidenceFloor`
/ `provisioned_fact_confidence_floor` still answer the stored floor or 0.
`mootx01 status` prints the floor (`(unset)` when the row is absent) and,
beside it, each stage switch with its effective value and source; the judge
line names a package's default cut (`Fact judge: on (package; default cut 0.2
while the floor is unset)`).

**Provisional facts.** `factOperationalBitmap` / `fact_operational_bitmap`,
the one writer of an extracted fact's operational bitmap, sets
`KGFact.provisionalMask` (bit 15, LOCUSKIT_SPEC § FACT_REVIEW) on every fact
the duty stores, beside the extractor class, assertion kind and confidence
band. The band now follows the judge's confidence. When the Jev judge decided
the fact (the typed candidate's `judgeSource` / `judge_source` is `jev`, 4.87.0)
it also sets `KGFact.judgedByJevMask` (bit 16, LOCUSKIT_SPEC); the typed
progress checkpoint carries the judge source per candidate (key `judgeSource`,
written only when `jev`, so a local checkpoint encodes as before and an absent
key reads local). The duty hands the extractor each source's access posture
(`ShapedFactRequest.sourceAccess`, built from the drawer's raw adjective
sensitivity and exportability fields, its capture-time sensitivity (provenance
bits 30-35, 4.88.0) and whether it is vault-class: LocusKit operational bit 30
or LocusKit's vault-import rule (`Drawer.isVaultSourced` /
`is_vault_sourced`, 4.93.0), so an unmarked vault drawer is refused
(`FactSourceAccess.vaultClass` / `vault_class`, 4.91.0; bit 18, the reserved
locked zone, is not read)) for the Jev judge's sensitivity gate; qualification routing keeps it. Manual facts
(`captureKGFact` / `add_kg_fact`) never pass through it and are not
provisional.

- `acceptKGFact(_:rowID:changedBy:now:)` / `accept_kg_fact` clears the bit
  through `DrawerStore.acceptKGFact` (audit verb `mutate`, reason `accepted`).
- `declineKGFact(_:rowID:changedBy:note:now:)` / `decline_kg_fact` retires the
  fact through the retire path (`withdrawKGFact`, state withdrawn), recording
  the decline as the audit reason `declined`, or `declined: <note>`
  (`declineReason(note:)` / `decline_reason`). The bit stays set, so the
  retired row shows it was never accepted.
- Both share `retireKGFact`'s sensitivity ceiling (a restricted or secret
  fact is the absent-fact error) and refuse a fact that is not provisional
  with `GeniusLocusKitError.factNotProvisional(factID:)` /
  `VerbDispatchError::FactNotProvisional { fact_id }`, writing nothing.

**Vectors.** `Tests/Conformance/fact_review_v1.json` pins the duty's
operational bitmap for extractor, assertion and confidence combinations (bit
15 always set), the accept arithmetic through the store, and the floor text.
`FactReviewFloorTests` / `fact_review_floor_tests.rs` run the floor, the
judge confidence and accept / decline through the duty in both ports.

## § FACT_VECTORS: A fact carried as two span vectors, and its relations as reads

A fact is carried as two span vectors, a subject half and a body half, and
its relations to memories and to other facts are reads over those vectors,
not stored rows. Both ports; Swift `Brain/GeniusLocusKit+encodeFactVectors.swift` and
the fact-vector read files in `Verbs/` (`GeniusLocusKit+factsNearest.swift` and its siblings).

### Storage

Every active kg-fact owns two rows in SynapseKit's `vectors` table under the
ACTIVE span encoder's model id, written through the existing span API
(`writeSpanVectors` / `write_span_vectors`; no SynapseKit change, no new
table):

| column | value |
|---|---|
| `item_id` | the fact id |
| `vector_index` 0 | the SUBJECT half: `fact.subject` |
| `vector_index` 1 | the BODY half: `fact.predicate + " " + fact.object` |
| `ext` start / end word | 0 / the word count of the half's text (`Spanner.words`) |
| `ext` content version | the fact's source drawer id (`""` when unanchored) |

Each half is encoded as ONE whole span with `encodeSpans` / `encode_spans`
(the encoder's document prefix applies), no spanner in front, and quantised
with `Int8Vec.quantize` like a drawer span. The content-version slot carries
the source drawer id beside the vectors; it has no staleness role, because a
fact's subject, predicate and object never change under one id. Every read of
drawer span rows passes an explicit list of drawer ids, so fact rows never
surface as memory spans.

### Debt: kg-fact bit 14

The fact twin of drawer bit 27 (LOCUSKIT_SPEC § FACT_VECTORS_BIT). Bit 14
set = both rows exist under the active model.

- Filing. `captureKGFact` / `add_kg_fact_with_id_origin_and_extraction` is
  the verb seam (MCP facts, the knowledge journal, meeting decisions, the
  vault importers); every other Rust `add_kg_fact*` entry point delegates to
  it, and Rust has no `capture_kg_fact` name. After the
  row is stored, when the estate has a registered span encoder and a vector
  store, both halves are encoded and written and the bit set. With no
  encoder, or when encoding or writing fails, the fact files anyway and owes
  its vectors: filing never fails because of vectors. The extraction
  publication (`publishExtractedFacts`) files through LocusKit directly; its
  facts are owed. A bare kg_facts insert writes no audit event, so both
  filing paths mark the span-encode duty census dirty.
- Paying. The span-encode duty (`runSpanEncodeBatch` / `run_span_encode_batch`,
  and the encoder-supplied form `runSpanEncodeBatch(handle:encoder:store:limit:now:)`
  / `run_span_encode_batch_with`) runs a fact batch (`runFactVectorBatch` /
  `run_fact_vector_batch`) after its drawer batch: first the retired-fact sweep
  (below), then up to `encoder_batch` owed facts. The sweep and the fact
  encoding each give way at a gate check and leave the rest owed; Swift checks
  the sweep after drawer encoding, Rust prepares it before drawer encoding.
  Fact encoding checks the gate before each encode group (the batch call, and
  every 8th fact of the per-fact fallback) and before each write chunk of eight
  facts, the first included, and a batch that stops at a check reports
  `gaveWay` / `gave_way` (ADR 0255). Each port encodes a chunk's facts, then
  writes them. The reindex and import fact passes take no gate. Status: the
  per-group and per-chunk checks are built in GeniusLocusKit's fact-vector gate
  change, not yet on develop; on develop fact encoding checks once, before it
  encodes, and the Rust cursor moves to the last id read. Owed facts are
  active with the bit clear, in id order; both halves of every fact go in one
  `encodeSpans` call, falling back
  to one call per fact when the batch call fails (other than lane-fatally,
  "Dead lane") or miscounts; a failed fact
  stays owed. The owed facts are read after a per-estate in-memory cursor
  (`factVectorCursors` / `fact_vector_cursors`, dropped on close), which
  moves to the last fact attempted, written or failed, and never past a fact a
  give-way left unattempted, and wraps to the lowest
  id when a read comes back short of the batch (the end of the debt); an
  empty read after the cursor restarts at the lowest id in the same batch.
  So a fact that always fails cannot starve the facts behind it. The
  retired-fact sweep reads its holders (retired, bit set, in id order, up to
  `encoder_batch`) after a second per-estate in-memory cursor of the same
  shape (`retiredFactSweepCursors` / `retired_fact_sweep_cursors`, dropped
  on close), so a holder whose delete always fails cannot starve the holders
  behind it either. The duty's debt (`countDutyDebt(.spanEncode)`) is drawers owed
  + facts owed + retired facts still holding vectors; its units paid are
  drawers encoded + facts encoded + facts swept.
- Dead lane (both ports). While the
  lane is dead (§ Span encoder activation, "Dead lane"), neither the duty nor
  the fact-vector pass re-activates it, and filing, the duty and the pass
  encode nothing: every fact stays owed until the estate is reopened.
- Reindex. `reindexMissing` / AriaMcpKit `run_reindex_responsive` (the Rust
  reindex driver; the reindex lives outside the Rust coordinator) runs a fact
  pass (`encodeOwedFactVectors` / `encode_owed_fact_vectors`) after its
  drawer pass, on every exit of the drawer pass (no Corpus, nothing to
  index, done): walk the retired holders once in id order, `encoder_batch`
  per page, deleting their rows, then walk the whole fact debt once in id
  order, `encoder_batch` facts per encoder call; each walk resumes after the
  last id of each page, so a holder whose delete fails or a fact whose
  encode fails stays in its set without holding back the ones behind it. Its return value
  stays the drawer count. Fact rows, like drawer span rows, are written at
  the model's serving generation; no shadow generation is involved. The
  Rust driver runs the pass in its paged form (`prepare_fact_vector_pass`,
  then `sweep_retired_fact_vector_page` until its `next_cursor` is `None`,
  then `encode_owed_fact_vector_page` until its `next_cursor` is `None`), taking
  the coordinator lock once per page and releasing it between pages, as the
  drawer pass does; `encode_owed_fact_vectors` runs the same steps under one
  borrow.
- Import tails. Every import tail ends with the fact pass, both ports. Vault
  import: Swift `VaultBridge.importNotes` through `reindexMissing`; Rust
  `VaultBridge::import_notes` calls `encode_owed_fact_vectors` after its
  drawer sweep. JSON seed import: Swift `reindexMissingDeferred` runs the
  pass through `reindexMissing` on its detached backfill and, on its two
  early exits (no Corpus, no drawer missing), on a detached task of its own;
  Rust runs `run_reindex_responsive` in the background when the first pass
  filled the cap, and otherwise the paged fact pass on a background thread.
  Each JSON seed import background run (the backfill and the early-exit or
  below-cap fact pass, both ports) opens a derived-rebuild span before the
  import returns and closes it when it ends, so `moot_rebuild_status`
  reports it. The early-exit fact pass (Swift task, Rust thread) is kept per
  estate (`factVectorPasses` / `fact_vector_passes`): it can be awaited
  (Swift `factVectorPassTask(for:)`, internal) or joined (Rust
  `take_fact_vector_pass_thread`); one runs per estate, and a tail arriving
  while it runs marks it to walk the debt once more before it finishes, so
  facts a later import filed are not missed behind its cursor; `close` drops
  it (Swift cancels the task, which checks for cancellation before each
  fact's row write, after the fact's vectors are in hand from the batch call
  or from the fact's own encode, so it writes no further row, sets no bit and
  runs no reclaim, and stops before its next page; the Rust thread checks
  before each page, of the retired-holder sweep and of the owed-fact encode,
  that its serial is still the registered pass,
  `fact_vector_pass_is_current`, and ends at its next page when it is not),
  and a run that outlives a close touches neither the entry nor the span of
  a later open (each run carries a serial), nor walks a reopened estate's
  debt beside that estate's own pass. Every derived-rebuild span is closed
  with the token its open returned (Swift `openDerivedRebuildSpan` /
  `closeDerivedRebuildSpan`, Rust `open_derived_rebuild_span` /
  `close_derived_rebuild_span`); the token carries the estate's span
  generation, which `close` drops, so a close from a run that outlived an
  estate close (the drawer backfill, the fact pass, the retrain) is ignored
  and a reopened estate's spans keep their count. The depth saturates at 0
  in both ports, so a token closed twice leaves the next open's span
  reported.
  Palace import: the fact pass runs in the background after the import
  replies, both ports (ADR 0225, ADR 0229), under a derived-rebuild span as
  the JSON seed import's background runs are. Swift `PalaceBridge.importPalace`
  queues through `enqueueMissingDrawers(handle:among:now:)`, files its receipt,
  and calls `reindexMissingDeferred(handle:now:among:)`, which finds nothing
  left to queue and so runs only `payOwedFactVectorsDetached`. Rust
  `import_palace` runs no fact pass; AriaMcpKit's `moot_palace_import` starts
  `spawn_fact_vector_pass` after it returns. A failed pass is logged and its
  facts stay owed; the receipt stands. Status: on develop Swift
  `PalaceBridge.importPalace` calls `encodeOwedFactVectors` after its
  knowledge-graph triples, and Rust VaultKit `import_palace` runs
  `palace_fact_pass` (`import_palace.rs:357-360`), each before it replies.
- Re-projection. Template-fact re-projection (§ Template fact projection)
  clears the bit on an active fact whose subject, predicate or object it
  rewrites, in the rewrite's own transaction, so the next span-encode batch
  re-encodes both halves under the active model; a rewrite that leaves the
  triple unchanged keeps the bit, and so does a retired fact's rewrite. Both
  ports.
- Retiring. Every LocusKit retire sets the bit on the retired row
  (LOCUSKIT_SPEC § FACT_VECTORS_BIT), so a retired fact is swept whatever
  the bit read before. `retireKGFact` / `withdraw_kg_fact`, after the
  withdrawal commits, deletes the fact's rows under every encoder lane
  (`encoderLaneModelIDsStrict` / `encoder_lane_model_ids_strict`: every
  registry model plus the registered encoder) and clears the bit. The bit is
  cleared only after rows were deleted under every lane the estate's encoder
  registry names: when the registry cannot be read, the estate's storage is
  gone, or no lane is named, the delete fails before the bit is touched. A
  failed delete does not fail the retirement; the bit stays set. The extraction publication's replacement retire cannot reach
  the vector store and leaves the bit set. Either way the duty's
  retired-fact sweep deletes the rows of every retired fact with the bit set
  and clears it; the sweep needs no encoder. Each retirement is swept at
  most once: the sweep reads only retired facts with the bit set.
- A retire racing a write. Every write (inline filing, the duty batch, the
  fact pass) reads the fact as active, encodes, then writes the rows and sets
  the bit. In Swift a retire can land in that gap (actor reentrancy), and
  the verb's own delete and bit clear are separate awaits, so a write can
  land between them. In Rust the whole write runs under the coordinator
  lock, which the retire verb also needs, but a retire through the LocusKit
  store from another thread (the extraction publication) can land in it.
  So every write, after setting the bit, re-reads the fact
  (`reclaimIfRetiredAfterWrite` / `reclaim_if_retired_after_write`): a fact
  retired by then has the rows just written deleted and the bit cleared by
  the writer; a failed delete leaves the bit set for the sweep. A retire
  committed after that re-read deletes the rows itself. Either way no rows
  outlive the retire. Both ports.
- Activation. `EncoderModelStore.activate` clears the bit on every active
  fact, so the duty re-encodes every fact under the new model. The fact's
  rows under the replaced model stay until it retires; the retire rule above
  deletes them then, so an activation followed by a retire leaves no rows.
- Sync. A synced active `kg_facts` row arrives with the bit clear, so the
  receiving device's duty encodes it; a synced retired row arrives with the
  bit set, so the receiving device's sweep deletes any rows it holds for the
  fact (LOCUSKIT_SPEC § FACT_VECTORS_BIT).

### Drain lane `facts.vectors`

The fact-vector work is one recall signal, id `facts.vectors`; the drain
lane reporting its debt carries that id as its name, so a recall signal
registry can address the signal by the same id without a rename.
`drainStatuses` / `drain_statuses_at` reports `facts.vectors`
(`DrainStatus.factVectorsName` / `FACT_VECTORS_NAME`) directly after
`span_encode`, under exactly the condition `span_encode` is rendered (an
encoder registered, or the embedding provider provisioned as `encoder`):
`pending` = active facts with bit 14 clear, `in_flight` 0, `detail` the same
as `span_encode`'s. The shared detail: `model: <id>` when an encoder is
registered, followed in both ports by the bulk lane's unit, the lanes
these two drains run on: ` on <placement>` of the recall encoder while the
two compute units match, or of the bulk lane's own encoder while one is
held (`neural-engine`, `gpu` or `cpu`, with ` (fallback: <reason>)` off
the requested unit, CORPUSKIT_SPEC § 12.2), ` on <bulk unit> (bulk lane,
not loaded)` while none is held, and nothing for an encoder that reports
no placement. While an encoder is registered and the newest span-encode
drawer batch encoded no drawer and had a failed drawer encode, that value is
followed by `; encode failing: <n> (<kind>)`. `<n>` is that batch's failed
count, store-side failures included. `<kind>` is the kind of the batch's first
failed drawer encode:
- `inference failed`: `inferenceFailed`, and in Swift an encode error that is
  not an `EncoderError`;
- `load failed`: `loadFailed`, `modelUnavailable`, `tokenizerMismatch`;
- `engine refused`: `engineRefused`;
- `wrong vector count`: the encode returned a vector count other than the
  drawer's span count.

Every drawer batch replaces the record, so the suffix is gone after a batch
that encodes a drawer, or one with no failed drawer encode. A batch whose only
failures are in the store (liveness read, span write, bit 27) has no kind and
adds no suffix. The record lives in memory for the open, and a close drops it.
These drawers stay out of `corpus_encode_blocked`. `encoder off: <cause>` still
wins while the lane is dead. Otherwise, from the recorded active `encoder_models` row,
`encoder not loaded` (a row is recorded, its model did not load),
`encoder off: no active encoder recorded` (no active row), or
`encoder off: active encoder record unreadable` (the registry read failed),
or `encoder off: <cause>` while the lane is dead (§ Span encoder
activation, "Dead lane"), which is read first and wins over every other
value. Both ports write the same strings. The
`encoder off` values mean the lane is off and nothing is encoded.
Non-gating for `encodeSettled`.

### Signal key `signal:facts`

`RecallShape.SignalKey.facts` / `RecallShape::SIGNAL_FACTS` = `"signal:facts"`
is the `facts.vectors` signal's stage switch in the `signal:*` key family.
Like `signal:encoder` it is a stage switch, not a scoring column: no budget
slice, never redistributes, not in `SignalKey.all`; an absent key resolves to
`1.0` through `defaultWeight(for:)`. No recall stage reads it: its consumer
is the recall signal registry, which is not built.

### Reads

Public verbs on the kit, `async throws` (Rust: coordinator methods returning
`Result`):

| Swift | Rust | probe → against |
|---|---|---|
| `factsNearest(_:probe:limit:) -> [FactVectorMatch]` | `facts_nearest` | a `FactProbe` → every fact's two halves |
| `factsMatchingText(_:text:limit:) -> [FactLexicalMatch]` | `facts_matching_text` | text, BM25 → every fact with a positive BM25 score on its search projection (CORPUSKIT_SPEC B-2) |
| `memoriesForFact(_:factID:limit:now:) -> [FactMemoryMatch]` | `memories_for_fact_at` | the fact's two halves → every visible span-indexed drawer's spans |
| `memoriesForFacts(_:factIDs:limit:now:) -> [String: [FactMemoryMatch]]` | `memories_for_facts_at` | each fact's two halves → every visible span-indexed drawer's spans, one pass |
| `factsForMemory(_:drawerID:limit:now:) -> [FactVectorMatch]` | `facts_for_memory_at` | the drawer's spans → every fact's two halves (the weaker direction) |
| `factsLikeFact(_:factID:limit:) -> [FactVectorMatch]` | `facts_like_fact` | the fact's two halves → every other fact's halves |

`memoriesForFacts` (4.22.0) reads the visible span-indexed drawer set and its
span rows once (the span store's chunks of 900 ids) and scores every
requested fact against them in the same pass; keyed by fact id, each value
is exactly what `memoriesForFact` returns for that fact at the same `limit`.
A fact that is not visible, or has no rows under the active model, is
absent, as is every fact for `limit <= 0`; repeated ids are read once.
`memoriesForFact` is `memoriesForFacts` with one id. The scoped recall's
fact-match stage calls it once for all its seed facts, so the drawer scan is
paid once per recall. The composed recall's `fact` score composes
`factsMatchingText` and `memoriesForFacts` the same way (§ Composed recall
atomics).

Types: `FactProbe` (`.text(String)` / `.vector([Float])`; Rust `Text(String)`
/ `Vector(Vec<f32>)`), `FactHalf` (`subject` / `body`, raw strings
`"subject"` / `"body"`), `FactVectorMatch` (fact id, subject, predicate,
object, source drawer id, `Float` / `f32` score, half), `FactMemoryMatch`
(drawer id, `Float` score, half, `UInt32` span index), `FactLexicalMatch`
(fact id, source drawer id, `Double` / `f64` score).

Scoring, bit for bit across the ports:

1. A stored row used as a probe is dequantised: `u_i = Float(q_i) * scale`.
   A `.vector` probe is used as given; a `.text` probe is `encodeQuery` of
   the registered span encoder. With no encoder a `.text` probe returns `[]`.
2. Every score is `SpanRerankStage.dotQuery(u, q:, scale:)`:
   `Σ (u_i × q_i) × scale`, Float32 accumulation in index order.
3. A target row whose dimension differs from the probe's is skipped; a fact
   row whose `vector_index` is not 0 or 1 is not a half and is skipped.
4. Pairs are visited fact-half-major: for each fact half in `vector_index`
   order, for each drawer span (or other fact's half) in index order. For
   `factsLikeFact` the probe fact's half is the outer loop. A pair replaces
   the running best only when strictly greater, so the lowest fact half, then
   the lowest span index, wins a tie. `factsForMemory` and `factsNearest`
   report the matched fact's half; `factsLikeFact` reports the RETURNED
   fact's half; `memoriesForFact` reports the fact half and the span index.
5. Results sort by score descending, then id ascending in the byte order of
   the stored id string (a fact id, or a drawer id for `memoriesForFact`);
   then the first `limit`. `limit <= 0` returns `[]`.

The lexical read builds CorpusKit's BM25 (`BM25Index` / `bm25_index`,
default parameters k1 1.5, b 0.75, the canonical keyword tokenizer) at read
time over every visible fact's `searchProjection`, the whole fact
(`subject + " " + predicate + " " + object`) standing in when the projection
is empty, so a hand-filed fact with no extraction metadata is found by its
subject as well as its predicate and object; it queries every document,
and orders by score descending then fact id. No SQLite FTS5: the SQLite
backend encrypts content at rest (an FTS table would hold plaintext tokens)
and the InMemory and PostgreSQL backends have no FTS.

Visibility reuses the existing reads: a fact is visible when
`recallKGFacts` / `recall_kg_facts` returns it (active facts); a drawer is
visible when the estate's default LocusKit recall returns it (currently
believed, the default sensitivity ceiling: normal and elevated visible,
restricted and secret withheld), read at bitmap hydration with no bound. A
drawer's spans count only while its bit 27 is set. A degraded drawer read
throws rather than score a partial set. The rows read are the registered
span encoder's model's, or, with no encoder registered, the active
`encoder_models` row's; no active model reads `[]`.

### Conformance pins

- `Tests/Conformance/fact_vector_nearest_fixture.json`,
  `fact_vector_lexical_fixture.json`,
  `fact_vector_memories_for_fact_fixture.json`,
  `fact_vector_facts_for_memory_fixture.json`,
  `fact_vector_facts_like_fact_fixture.json`: facts, drawers, int8 rows and
  scales written straight through `writeSpanVectors`, the probe, and the
  expected ordered ids, scores and halves. Both ports load the same files.
  Swift gate: `FactVectorReadsCrossPortFixtureTests.swift`; Rust gate:
  `rust/tests/fact_vector_reads_parity.rs`.
- Lifecycle: a fact filed with no encoder owes two vectors (`facts.vectors`
  pending 1, no rows) until the duty runs with an encoder (pending 0, exactly
  rows 0 and 1 under the model id); a fact filed with an encoder has both
  rows at once; retiring removes the rows; a retirement outside the verb is
  swept by the next duty batch; activating a new model puts every fact back
  in debt; `reindexMissing` pays every owed fact; a fact with an empty
  search projection is found by `factsMatchingText` for a query naming only
  its subject. Swift gate: `FactVectorLifecycleTests+*.swift`; Rust gate:
  `rust/tests/fact_vector_lifecycle.rs`.

## Keyword-only reindex (4.64.0)

`mootx01 reindex --lane keyword [--db <name>|<dir>/<name>]` (both ports) rebuilds
an estate's keyword (BM25) index in place and exits. Every drawer with a live
corpus index checkpoint has its keyword document re-tokenised from its verbatim
text plus its `ssc_facts` supplement (CORPUSKIT_SPEC B-27,
`GeniusLocusKit.reindexKeywords(handle:)` / `EstateCoordinator::reindex_keywords`
over `CorpusContentEngine.reindexKeywords` / `reindex_keywords`). No drawer is
re-imported, no vector is re-encoded, and no index checkpoint, coverage row or
vector row changes; a second run writes the same documents. `keyword` is the only
`--lane`; the full derived rebuild stays with `moot_reindex` and `mootx01 upgrade`.

The estate opens as an upgrade maintenance step opens it (migration chain,
corpus wired, nothing seeded) inside the resident quiesce: a resident serving the
estate holds the keyword index's RAM mirror, so it is stopped for the pass and
restarted after it. It is the repair for estates whose keyword documents were
built without the supplement: the Swift encode drain and both ports' bulk
reindex tokenised the text alone before 4.64.0 (CORPUSKIT_SPEC 2.44.0). Such
estates are repaired by this command, never by re-importing. `mootx01 upgrade`
rebuilds keyword documents only when its ssc-facts step writes facts or keyword
work is owed from an earlier run (its debt record, MOOTX01_CLI_SPEC § 5.3), so an
estate that already carries its facts and owes nothing is repaired by the command,
not by upgrade.

## Derived state after a committed mutation (4.65.0)

`mutate`, `withdraw` and `reanchor` commit the canonical change first, then
fold derived state (`foldDerivedSourceMutation` / `fold_derived_source_mutation`):
the wing lexicon dirty mark, the drawer's container-centroid lanes, and, for a
content change, the SSC facts and the corpus re-index. The centroid fold is an
optimistic commit fenced by the lane rows it read, so it loses to a concurrent
fold, typically a span-encode drain folding a sibling drawer in the seconds
after an import. A lost fold is not a failed mutation, and not a failed
impatient capture (Swift `capture(_:_:mode:now:)` / Rust `capture_with_mode`,
whose inline fold follows the first two bullets below):

- The centroid fold is retried up to `derivedCentroidFoldAttempts` /
  `DERIVED_CENTROID_FOLD_ATTEMPTS` (3) times. Each attempt re-reads, so a
  retry is exact. The lost race is Swift `CancellationError` (when the calling
  task is not itself cancelled) and Rust `SignalReadError::CentroidCommitLost`.
- If every fold attempt loses, the estate keeps the durable centroid repair marker
  (the refresh token is dirty, so the drawer is owed a fold that the next
  rebuild settles) and the verb returns success. The marker is written by
  compare-and-swap. A swap lost to another dirty token leaves the estate owed,
  and the verb succeeds; a swap lost to a settle's clean is tried again, up to
  four marker attempts. The verb fails only if the marker cannot be read or
  written, or every marker attempt loses to a settle's clean.
- The SSC-fact write and the corpus re-index of a content change run whatever
  the centroid outcome, so a centroid failure cannot leave a content change
  half-applied. A centroid failure that is not a lost race is still raised,
  after they run.

## Composed recall atomics (4.68.0)

The atomics `moot_recall_composed` is built from
(DECISION_REVISION_TRACE_RECALL § 3), both
ports, each tested alone. Verbs read the estate (Swift
`Verbs/GeniusLocusKit+chainWalk.swift` and the other composed-recall verb files, Rust `composed_recall_verbs.rs`); pure
operators compute over what the verbs read (Swift
`ComposedRecall/ComposedRecallOperators.swift`, Rust
`composed_recall_operators.rs`). Signatures and types: INTERFACE §
Handle-scoped estate reads, Composed-recall atomics.

Rules every atomic keeps:

- Deterministic. No clock is read; `asOf` / `as_of` is a parameter. Ties
  break by id ascending in UTF-8 byte order.
- Drawer ids compare case-insensitively (Swift-authored estates store
  uppercase UUID spellings, Rust-authored ones lowercase); a returned id keeps
  the spelling it arrived with.
- Gather never ranks; a score only decides membership. `threshold` keeps a
  subset in the order it was given; `pick` reads the sequence's order.
- No body is read before `hydrateUnits`. Every other atomic works on ids,
  event times, placements, tunnel ends and indexed signal reads. In the Rust
  port two LocusKit reads the verbs compose (`get_drawers_matching_frame`
  under `bound_rows`, `get_drawers` under `apply_revisions`) load whole rows
  inside the store, which has no body-free by-id load; the verbs read no body
  field and return none.
- Every signal column is written by name (`bm25`, `span`, `fact`) and never
  fused with another.

### Gather and bound

**Chain walk** (`chainWalk` / `chain_walk`). Breadth first from the anchors
along active tunnels of the named kinds, to `depth` steps, one batched tunnel
read per step (`activeTunnels(in:kinds:touching:direction:)` /
`active_tunnels_touching` over the step's frontier). `outgoing` follows a
tunnel from source to target, `incoming` from target to source, `both`
either way. A step's new ids are sorted ascending and appended; an id already
reached and every anchor are never returned; a room-level end is not
followed; of two spellings of one id the first read (in the read's `filedAt`
then id order) is kept. `ceiling` (default `chainWalkCeiling` /
`CHAIN_WALK_CEILING` = 65,536, the recall pool's `recallPoolCeiling`) is a
denial-of-service guard: the walk stops when the result holds `ceiling` ids,
keeping the first `ceiling` in step order. `depth` 0, `ceiling` 0 or no kinds
read nothing.

**Bound** (`boundRows` / `bound_rows`). The rows of `ids` the filter admits, in
the order of `ids` (a repeated id is read once), as `ComposedRow` (id, event
time, wing, room). One frame-aware by-id load at `.structured` with the frame
`[filter]`, so the evaluator's defaults apply as on every recall
(currently-believed rows, the default sensitivity ceiling), then one node-name
read for the placements. The `as_of` bound arrives as `Filter.eventBefore`
inside the filter.

**Tunnels among** (`tunnelsAmong` / `tunnels_among`). The active tunnels of the
named kinds whose two ends are both in `ids`, in `filedAt` then id order: one
outgoing batched read over `ids`.

### Sequence

**Order** (`order`). The rows are a set (a repeated id is kept once, at its
first occurrence). `eventTime`: oldest first, or newest first; ties by id
ascending either way. `chainPosition(kind)`: a `kind` tunnel among the rows
puts its target before its source. Chains start at heads, the rows no in-set
`kind` tunnel names as a source, taken in event-time order (ties by id); from
each head the walk is depth first with the successors in event-time order, a
row already placed skipped. A row on no chain is a head with no successors,
so it falls in by event time. Rows left unplaced (rows on a cycle) start
further walks in event-time order. Newest first reverses the result. Tunnels
of other kinds, self-loops and tunnels with an end outside the rows are
ignored.

**Split** (`split`). Rows arrive oldest first; each unit keeps them in order.
`whole`: one unit. `timeGap(seconds)`: a new unit when a row's event time is
more than `seconds` after the previous row's (a gap equal to the bound keeps
the unit). `chainBreak(kind)`: a new unit when no `kind` tunnel, in either
direction, has the row and the previous row as its ends. `roomChange`: a new
unit when the wing or the room differs (a room name is unique within its
wing). A unit's `firstTime` and `lastTime` are its least and greatest member
event times. Event times are compared in whole epoch seconds in both ports:
Swift floors a row's `eventTime` toward minus infinity to the whole second
where a split, a unit's `firstTime`/`lastTime` or an order compares it,
matching Rust's `i64` epoch seconds. No rows, no units. Only what moot stores splits: an import's
source ids are never a split key.

**Order units** (`orderUnits` / `order_units`). By first or last time, oldest
or newest first; ties by first member id ascending, then position.

### Select

**Score columns.** Each score verb reads one signal per member and writes one
column per unit through `scoreUnits` / `score_units`: a member's value from the
signal (0 when the signal does not reach it), aggregated in member order by
`max`, `sum` or `mean` (0 for an empty unit). The units keep their order and
every other column.

- `bm25` (`scoreUnitsBM25` / `score_units_bm25`): one CorpusKit BM25 read
  scoped to every member id (`bm25TopKBySource(query:limit:within:)` /
  `bm25_top_k_by_source_within`), limit the member count. Absent (nil /
  `None`) when the estate has no corpus registered.
- `span` (`spanScores` / `span_scores`, `scoreUnitsSpan` / `score_units_span`):
  the registered span encoder's query vector, the members' span rows under
  its model in one read, and the span stage's arithmetic
  (`SpanRerankStage.score` / `span_rerank::score`): the best span cosine per
  member, the reads and math the union-best span column uses. A member with
  no rows under the model scores 0. Absent when no span encoder is
  registered.
- `fact` (`scoreUnitsFact` / `score_units_fact`): `factsMatchingText` for the
  query (the first `factSeedDepth` = 10), then `memoriesForFacts` over the
  matched facts (`factMatchesPerFact` = 10 per fact). A member that is one of
  those memories has value 1, any other 0: `max` says some member states a
  matched fact, `sum` counts such members, `mean` is their share. Always
  present; it reads 0 for every member when no fact matches.

**Threshold** (`threshold`). Ops apply in order, each keeping a subset; the
order never changes. `floor(signal, value)`: score at least `value`.
`topN(signal, n)`: the `n` best by score (ties by first member id, then
position). `topBand(signal, fraction)`: score at least `fraction` × the best.
`timeWindow(seconds)`: last time at most `seconds` before `asOf` and not after
it. `lastUnits(k)`: the `k` latest by last time (same ties). An op naming a
column some unit does not carry is refused (`absentColumn`); `timeWindow`
with no `asOf` is refused (`timeWindowWithoutAsOf`). The enum is
`UnitThreshold` (LocusKit already exports a `ThresholdOp`).

**Revisions** (`applyRevisions` / `apply_revisions`). A unit's `replacedBy`
becomes the index of a unit that revises it: (1) an active `supersedes` tunnel
whose target is a member and whose source is a member of another unit
(`supersedes` runs from the newer drawer to the one it replaced); (2) a
member in state superseded and a member of another unit in the same lineage
in a declared Cluster-A state through the public typed decode. The lowest index wins; a unit no rule
names has none. The verb reads one batched active `supersedes` read with the
members as targets and one structured by-id load for lineage and state; a
tombstoned member takes no part.

**Pick** (`pick`). Units arrive newest first. `latest`: the first units with
no `replacedBy`, up to `limit`. `trace`: every unit reversed to oldest first,
then the first `limit`. `change`: the latest unit and the unit it replaced
(the lowest-index unit whose `replacedBy` is the latest's index, else the next
older unit), in arrival order, then the first `limit`. A limit of 0, or no
living unit for `change`, picks nothing.

### Return

**Hydrate** (`hydrateUnits` / `hydrate_units`). The only body read: one
counted hydration (`hydrateWithSensitivityCount` /
`hydrate_with_sensitivity_count`, full) of every member under the caller's
frame with its `limit` cleared. Each unit lays its members' bodies in order
into `budgetChars`, counted in Unicode scalars (Rust `chars().count()`) so
both ports cut at the same member; a body is taken whole while it fits, and
the first that does not is the unit's cut member and ends the unit. A member
the frame did not admit (withheld, not currently believed, or not loaded) has
no body and spends nothing. `withheld` is the gate's sensitivity-only count
over the members.

### Door index

`recall_composed` is door index 12 of the by-door selector (§ Plan, fetch,
compute, select); 13 to 15 stay reserved.

### Conformance pins

`Tests/Conformance/composed_recall_vectors.json`, read unchanged by both
ports: two people, each a profile and three sessions a day apart (two
exchanges each), the exchanges of a session joined by `respondsTo`, every
exchange `parent` to its profile; an active `supersedes` pair whose target is
superseded; a superseded drawer whose lineage continues in a later session
with no tunnel; a tombstoned `parent` edge from one person to the other's
profile; a cross-wing `references` edge; a restricted drawer. Drawers carry
fixed ids; span rows are exact powers of two so every cosine is exact.
Operator cases give their own tunnels; enum parameters are written in the
cross-port Codable shape. Every expected list is exact and ordered, and the
BM25 and fact columns pinned from one port are asserted in the other. Swift
gates: `ComposedRecallOperatorTests.swift`, `ComposedRecallVerbTests.swift`;
Rust gates: `rust/tests/composed_recall_operators.rs`,
`rust/tests/composed_recall_verbs.rs`. Door index: `RecallFetchPlanTests`
("door index: thirteen doors …") and `recall_plan_tests.rs`
(`door_index_thirteen_doors_recall_composed_at_twelve`).

## Tombstoned content leaves every vector read (R-71)

CorpusKit's remove path tombstones the content in `corpus_index_state` and
deletes its vector rows, except in a representation family another consumer
claims: those rows stay until the last claim is released (bit 16,
`sharedRowsRetained` / `shared_rows_retained`), and CorpusKit's own recall
verbs drop tombstoned ids (CORPUSKIT_SPEC I-25). GLK reads the same shared
`VectorStore` directly, so it applies the same rule itself: every GLK read
that takes item ids from the shared store drops the content ids CorpusKit has
tombstoned before any ranking or cut. A GLK item id is a content id: every row
GLK reads there is keyed by drawer id (the estate's Corpus indexes whole
content).

The rule lives in one helper per port, `LiveContentFilter` (Swift
`RecallDirector/LiveContentFilter.swift`, Rust `live_content_filter.rs`). It
reads the tombstones through CorpusKit's public batched lookup,
`CorpusIndexStateStore.removedContentIDs(among:)` /
`CorpusIndexStateStore::removed_content_ids`, once per pass, over the index
state of the Corpus the estate opened (registered at open beside the Corpus,
on the storage the Corpus was opened over). An estate without a Corpus has no
index state and its reads pass through unchanged, with no extra read.

- **Nearest reads widen.** A nearest read asks the store for `limit` first;
  when tombstoned rows leave fewer than `limit` live matches and the read came
  back full, `k` doubles and the store is read again, until `limit` live
  matches remain or a short read shows the lane exhausted. Starting at
  `limit` keeps the read unchanged on an estate with no tombstones.
- **Scoped reads never widen.** A named scope loses its tombstoned members
  before its rows are read (the unionBest scoped binary lanes), as in
  CorpusKit's scoped float reads.
- **Probe samples and pools** read from the store (`recentItemIDs` /
  `recent_item_ids`, the consolidation pool's fingerprints) lose their
  tombstoned members before they are used.

Census of every GLK read of the shared VectorStore, both ports unless named.
Filtered:

- Swift `RecallDirector` Hamming and fingerprint reads: four
  `liveContentFilter(for:).nearest` calls, cut at `frontierK`. The scoped binary
  lanes filter before their rows are read (Swift `RecallFetch` `binaryLaneNearest`,
  Rust `binary_lane_nearest`).
- Scan lane (locus): both ports filter the scan before the browse cut
  (`frontierK`) and before the named scope: Swift `RecallFetch` (unionBest frame
  scan) and Rust `run` (`recall_fetch.rs`, frame scan).
- LocusOnly, and NodeTreeNative, which routes to it in both ports. Swift
  `recallLocusOnly` drops tombstoned drawers page by page before the
  `request.limit` cut. Rust `recall_scored_locus_only` checks its scan ids with
  `removed_among` before the result is built.
- Graph lane: tunnel targets are filtered before the per-source and total caps
  (`GRAPH_EXPANSION_PER_SOURCE_CAP` / `GRAPH_EXPANSION_TOTAL_CAP`), in both ports.
- Rust `run` also checks the candidates of every lane (locus, neighbours, BM25,
  vector, dense) in one union pass after the lanes are built (`recall_fetch.rs`).
  A failed check there clears the lanes it covers. Swift's fetch has no such
  pass: it filters at the scan, the graph targets and the binary lanes, and its
  BM25 and dense hits are filtered only by the CorpusKit reads that produce them.
- Composed span scoring (Swift `boundRows`, Rust `span_scores`) and the
  span-indexed drawer read (Rust `span_indexed_readable_drawer_ids`) filter their
  ids before they are scored.
- `findNearestDistilled` / `find_nearest_distilled`; vague recall's nearest
  read; the consolidation sweep's pool and neighbour reads; the contradiction
  hunt's probe sample, lane 1 neighbours and tiered lexical scan
  (`contradictionCandidatePairs` / `contradiction_candidate_pairs`); the
  associate sweep's probe sample and neighbour lanes (Swift `associateSweep`,
  Rust `associate_sweep` and `proximity_scan_candidates`).
- Container cohorts feeding `nearestContainers` (`containerCohorts` /
  `container_cohorts`) and the arctic span read (`queryArcticSignal` /
  `query_arctic_signal`), filtered in both ports.
- Centroid fold, the same in both ports. A fold or rebuild drops tombstoned
  sources before it adds them. A removal subtracts the contributions it is given
  without filtering, because the lane holds them from before the tombstone
  (Swift `GeniusLocusKit+CentroidArctic.swift`, Rust `centroid_arctic.rs`).
- `VectorSimilaritySignal` filters its probes and neighbours in both ports
  when the Corpus index state is supplied: Swift `spec(...corpusIndexState:)`,
  Rust `spec(..., corpus, index_state, edge_checker)`. The default signal set
  forwards it; `nil` / `None` filters nothing.

Unfiltered, with the reason:

- Fact-keyed reads: `factsNearest` / `facts_nearest`, `factsLikeFact` /
  `facts_like_fact`, and the fact halves of `memoriesForFacts` /
  `memories_for_facts` and `factsForMemory` / `facts_for_memory`. Their keys are
  fact ids, not content ids, so a CorpusKit tombstone does not apply. The
  drawer halves of those reads are filtered.
- Swift's fetch does not filter BM25 or float hits a second time. It relies on
  the tombstone drop inside CorpusKit's reads (`bm25TopK`, and the float read in
  `CorpusContentEngine+FloatLane`). Rust's union pass filters them again in GLK.
  On a failed BM25 read both ports surface an error out of recall, as below.
- The dense fill (Swift `RecallFetch`, `floatSimilarityPerSignal`) scores only
  ids the pool already holds and is not a candidate source. Its tombstone drop
  is inside CorpusKit's float read. Its failure path in GLK is not traced.

Failure rule. When a GLK recall candidate filter's CorpusKit tombstone read
fails, the lane whose candidates could not be filtered contributes no candidates,
and the recall names the degraded stage `corpus.tombstones` once per query. The
failed filter does not serve unfiltered rows. What else the failure does depends on the arm:

- unionBest (Rust `recall_union_best`, Swift `recallUnionBest`): the unionBest
  fetch names the stage and sets `transient_failure` (Swift `transientFailure`),
  so the fetch is not stored in the fetch cache (`RecallFetchCache`). The next
  call with the same key reads again. This is the only arm that sets the flag.
- corpusOnly and hybrid (Rust `recall_scored_multi_lane`, Swift `RecallDirector`):
  no fetch cache and no transient flag. The Hamming and the fingerprint lane each
  name the stage on their own failed read, and the name is recorded once.
- locusOnly and nodeTreeNative (Rust `recall_scored_locus_only`, Swift
  `recallLocusOnly`): no fetch cache and no transient flag. A failed read empties
  the locus candidates and names the stage once.

The BM25 lane names no stage on a failed read; both ports surface an error out
of the recall.

Signal reads on a failed tombstone read. The centroid and arctic signal reads
do not empty a lane: the failure throws. Swift `containerCohorts`,
`queryArcticSignal` and `updateLaneCentroids` call `removed(among:)` with `try`
and do not swallow the error. Rust `container_cohorts`, `query_arctic_signal`
and `update_lane_centroids` return `SignalReadError::Underlying` through `?`.
On a fold or a remove, both ports mark the container centroids dirty when the
lane update fails, then surface the error (Swift `try?` then rethrow; Rust
`is_err`). On a rebuild-all, Rust marks dirty and Swift
`rebuildAllContainerCentroidLanes` does not; that port difference is open.

BM25 failures. A failed keyword load or tombstone read surfaces out of recall
and `scoreUnitsBM25` / `score_units_bm25` without naming a degraded stage. Swift
GLK uses a bare `try` (`RecallFetch`, `RecallDirector`, `scoreUnitsBM25`).
Rust CorpusKit's `bm25_top_k_by_source` and `bm25_top_k_by_source_within` return
`CorpusKitError::StoreUnavailable`; GLK returns
`VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, .. })`, with
`verb` set to `recall` or `score_units_bm25` respectively. Neither port serves
unfiltered rows.

The `vector-similarity` signal is the exception to the rule above that names
`corpus.tombstones` once per query: in both ports, a failed probe-filter
tombstone read emits exactly one `vector_similarity.scan.summary` diagnostic
whose detail starts "probe-source scan failed:" and no frames, while a failed
neighbour-filter read silently empties that probe's neighbour lookup in that
lane, without naming `corpus.tombstones`. The pass's other probe and lane
lookups still yield pairs, and the success summary counts only those (zero in
the one-probe regression fixture: probe limit 1, no Corpus).

Brain sweeps record no marker (open). A failed tombstone or probe read gives the
sweep an empty result, not a degraded one. Swift `associateSweep` reads a failed
neighbour fetch as an empty lane (`try?`). Swift `huntContradictions` (through `contradictionCandidatePairs`) skips a
candidate whose vector or BM25 read fails (`try?`, then `continue`). Rust
`associate_sweep` and `hunt_contradictions` turn a failed probe read into an
empty probe set, which returns a zero-probe report with
`vector_store_available` true and no degraded field. Rust
`hunt_contradictions` skips a probe whose BM25 read fails, as Swift does.

Rust `VectorSimilaritySignal::spec` takes
`index_state: Option<Arc<corpus_kit::CorpusIndexStateStore>>` between `corpus`
and `edge_checker`. With `Some`, the pass drops CorpusKit-tombstoned probes
with `live_ids` over `recent_item_ids` and neighbours with
`LiveContentFilter::new(index_state)`; `None` filters nothing.
`default_standing_signal_specs` accepts the same parameter immediately after
`corpus` and forwards it to the signal. The Rust-only
`EstateCoordinator::corpus_index_state_for(&self, handle: &EstateHandle) -> Option<Arc<corpus_kit::CorpusIndexStateStore>>`
returns a cheap Arc clone of the registered index state, beside `corpus_for`.
NeuronKit's autonomic governor `register_default_standing_signals`
(`packages/kits/NeuronKit/rust/src/autonomic_governor.rs`) reads `corpus_for` and
`corpus_index_state_for` under one coordinator lock and passes
`coord.corpus_index_state_for(handle)` to `default_standing_signal_specs`, beside
the Corpus. Swift passes the state inside the kit
(Brain/Signals/GeniusLocusKit+registerDefaultStandingSignals.swift:185-187), as it does the Corpus.

A tombstone written straight to `corpus_index_state`, past GLK's verbs, does
not move GLK's recall generation, so a unionBest fetch cached before it can be
served until the generation moves or the entry ages out; a removal through a
GLK verb moves the generation. The expunge integrity sweep does not bump the
generation in either port (Rust `run_expunge_integrity_sweep`, Swift
`runExpungeIntegritySweep`). The Rust `expunge` makes the bump call. The Swift
`expunge` verb makes none directly; whether a helper it calls bumps is not
traced (open).

Gates: Swift `RecallTombstoneFilterTests`, Rust `recall_tombstone_filter`
(each recall lane, `findNearestDistilled` widening at `limit 1`, vague recall,
the associate sweep, the contradiction hunt and the consolidation sweep, each
after a tombstone written as CorpusKit's remove path writes it with bit 16).
The vector-similarity pass is gated through the default signal set in each port:
Swift through `registerDefaultStandingSignals` on an estate with a registered
Corpus and index state, Rust through `default_standing_signal_specs` with the
index state. A tombstoned drawer is neither probe nor neighbour. With a nil index
state the tombstoned pair still emits; both ports pin that as current behaviour.
