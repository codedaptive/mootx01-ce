# LOCUSKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog


- 2026-10-16 — Test temp cleanup: every LocusKit test in both ports removes what it creates under the temp directory, pass or fail (Swift `.scratchDirectory` trait, Rust `ScratchDir` drop guard). Leftovers per suite run 1155 Swift / 80 Rust -> 0 / 0.

- 2026-10-16 — Comment-trim: comments across LocusKit Swift and Rust sources and tests now say what the code does and why (338 files, comment-only).
- 2026-10-18 — install-key-custody: InboundSyncStorage and SensitivityFilteredStorage forward encryption_pending / encryptionPending in both ports (3.84.0)
- 2026-10-19 — spotlight-parse-defects: undeclared state/trust/sensitivity raws decode to the most restrictive case in both ports and S-1 accept refuses an undeclared trust raw (SPEC/INTERFACE 3.85.0)
- 2026-10-19 — spotlight-parse-defects round 2: the access-field backfill and the source re-grade refuse an undeclared state raw instead of reading it as active, both ports (SPEC/INTERFACE 3.85.1)
- 2026-10-19 — linked-sqlite-engine: Rust test builds link the vendored SQLCipher 4.16.0 on SQLite 3.53.1 through rusqlite's sqlcipher feature; the manifest names no bundled* feature; an engine gate test asserts the linked versions (SPEC/INTERFACE 3.85.2)
- 2026-10-19 — spotlight-parse-defects round 3: cluster filters, sensitivity ceilings, countStatusDrawers and the accept floor read an undeclared state/sensitivity/trust raw the way the fail-closed accessors do, both ports (SPEC/INTERFACE 3.86.0)
- 2026-10-19 — spotlight-parse-defects round 4 (R-122 3b): every liveness reader (listing and counts, publication, identity inheritance, extraction source, encoder activate, inbound bits, fact query and derivation binding, living successor) treats an undeclared state raw as `.rejected`, both ports; fact-vector debt reads AND the declared Cluster A set onto the unchanged index WHERE, holder reads add the undeclared 4-15 range; no migration (SPEC/INTERFACE 3.87.0)
- 2026-10-19 — spotlight-parse-defects round 5 (R-128): read-up readers (expunge unlock, tunnel stamp, sensitivity repair) pinned fail closed per axis over all 64 raws, both ports; LOCUSKIT_SPEC § B-8c states the per-axis rule (SPEC/INTERFACE 3.88.0)
- 2026-10-19 — ee-path-citations (R-137): four comments naming the EE-only guardian tool now say maintainer tooling, no path; comment-only
- 2026-10-19 — tunnel lifecycle decode (R-126): an undeclared lifecycle raw (4-7) decodes as withdrawn, not active, in both ports; the tunnel leaves the active-edge view and traversal, and the decode never throws and never rewrites the stored bitmap (SPEC/INTERFACE 3.90.0)
- 2026-10-19 — R-139 step 1 (verb-clock-edge) taken back off exchange at Orc-Moot's request while GeniusLocusKit and apps wait on steps 2-3; it stays in the lane as tag hold-verb-clock-edge until the window opens (SPEC/INTERFACE stay at 3.90.0)
- 2026-10-20 — locus-automaton-agreement (c): fact identity refresh at lifecycle raws 1-3 pinned as known failures in both ports; the fix needs the SubstrateLib mutate self-loop edges
- 2026-10-19 — R-139 step 1 (verb-clock-edge) withdrawn while GeniusLocusKit and apps wait on steps 2-3 (SPEC/INTERFACE stay at 3.90.0)
- 2026-10-20 — contested-supersede-edge (R-150 item 1): with SubstrateLib 2.4.0 admitting contested → superseded via supersede, the validator tests flip to legal and pin pending → superseded refused, and an Estate supersede of a contested drawer succeeds with one audit row, both ports; no LocusKit guard existed; the capture and batch supersession cascades now flip a contested predecessor (tunnel + one audit row, tested both ports) and their comments and SPEC B-1a/B-2 name active or contested (SPEC/INTERFACE 3.91.0)
- 2026-10-21 — contested-supersede-flip pushed as contested-supersede-edge (R-150 item 1, SPEC/INTERFACE 3.91.0)
- 2026-10-21 — cascade-rollback: the capture and captureBatch supersession cascade is one source transaction with no compensating delete, all-or-nothing on failure, both ports; a named predecessor (CaptureFrame priorID, Rust prior_id) supersedes active, contested or accepted and refuses pending and other states with nothing written, and batch rollback covers named capture; implicit selection stays live state < 3 (active, pending, contested), refuses pending and skips accepted (SPEC/INTERFACE 3.92.0, MINOR under R-195)
- 2026-10-21 — cascade-rollback: capture cascade is all-or-nothing in both ports; CaptureFrame takes a named predecessor (R-150 items 2-4); SPEC/INTERFACE 3.92.0
- 2026-10-21 — cascade-rollback-fixup (K-236, K-238): Rust CaptureFrame and CaptureRequest are #[non_exhaustive], constructed through new plus optional-field assignment; CaptureRequest::new(drawer) defaults prior_id and lineage_id to None; SPEC/INTERFACE 3.92.0 booked MINOR under R-195.
- 2026-10-22 — fold-in-parity: fold-in (foldInTransactionally / fold_in_transactionally) is one source transaction in both ports; a refused prior flip or any later failure leaves no v2, tunnel or bit-21 mark (R-150 item 2); fold-in's prior is a named predecessor in both ports (R-210 item 1): an active, contested or accepted prior is superseded with exactly one `supersedes` tunnel from v2, and a pending or other-state prior is refused through the gate with `InvalidContent` and nothing written; accepted and refused-state tests are twinned across InMemory and SQLite (SPEC/INTERFACE 3.93.0)
- 2026-10-22 — db-create-cleanup-parity-2: Rust keeps the federation identity key in a per-estate file store bound to the manifest, and both ports refuse to overwrite a stored key (R-219 items 1-4, K-274); Rust open_with_federation and open_with_policy take an IdentityPosture, which breaks outside Rust callers (GeniusLocusKit); MAJOR 4.0.0 under R-201 item 2 because it breaks callers (RULINGS 0.186.2; SPEC/INTERFACE 4.0.0)
- 2026-10-22 — consolidation-txn-parity (R-222): consolidation and fold-in are each one serializable source transaction in both ports with the bit-30 floor read inside it, and their container coverage and telemetry follow the commit (K-255, K-256, K-257); a fold-in's supersede records reason `fold-in reconsolidation, vague lineage <id>` and the call's actor, and every audit row it writes ticks from the call's `now` (R-222 items 2, 3); the public Swift `DrawerStore.foldIn` is removed (K-281, R-201 item 3); MAJOR SPEC/INTERFACE 5.0.0
- 2026-10-22 — locus-supersede-discipline (R-231): when the state gate refuses a supersession's predecessor flip (capture cascade single and batch, implicit and named, and fold-in's prior), LocusKit raises `disciplineViolation` / `DisciplineViolation` with from = the predecessor's raw state and to = superseded (16), in both ports and every store, nothing written; a direct `mutate` the gate refuses and the successor and lineage refusals stay `invalidContent` (SPEC/INTERFACE 5.1.0, MINOR)
- 2026-10-23 — corpus-expunge-now (K-379): the EstateVerbs expunge doc comment names `corpus.removeContent(id:now:)`, CorpusKit's real signature; Swift comment only, no pair bump
- 2026-10-23 — locus-consolidation-followups (K-363, K-364, K-365, K-366, R-258): consolidation refuses a lineage holding a living drawer with the fixed `InvalidContent` text before constituent reads or any write, while historical-only lineages still capture with no predecessor; fold-in's supersedes tunnel carries the call's actor and `now`, with its id unchanged; capture telemetry reports committed captures whatever the coverage outcome (Rust now emits before coverage, as Swift already did); vault-floor tests raise bit 30 after the call starts (K-363, tests only); SPEC/INTERFACE 5.2.0 MINOR with _public copies
- 2026-10-23 — locus-consolidation-followups follow-up (K-395, R-258): Swift consolidation reports a missing constituent inside the source transaction after the living-lineage refusal, so a living lineage plus a missing constituent refuses with the fixed `InvalidContent` text in both ports (it returned `drawerNotFound` in Swift only, a divergence introduced by the locus-consolidation-followups change in the entry above); a clean lineage plus a missing constituent still throws `drawerNotFound`; twin tests both ports; no SPEC/INTERFACE change
- 2026-10-23 — db-create-cleanup-parity-2 (R-217 item 2, K-272): removes the unused Rust `Estate::wipe_all_content` and `DrawerStore::wipe_all_content`, their in-memory, SQLite and PostgreSQL implementations and the `Arc<dyn DrawerStore>` forwarder; Swift had no twin; B-17 adds the R-219 sentence on a post-link cleanup error failing the open with a live key that the next federating open adopts, never re-mints or overwrites; SPEC/INTERFACE 6.0.0 MAJOR with _public copies
- 2026-10-23 — changelog-k400 (K-400): the rows for db-create-cleanup-parity-2 and the K-395 locus-consolidation-followups follow-up no longer list R-207, a ruling the work merely follows
- 2026-10-23 — locus-b17-postlink-test (R-219): Rust-only test seam and tests pin complete-key publication on post-link cleanup errors and adoption on the next federating open without re-minting, including matching manifests; no SPEC/INTERFACE change (Swift has only Keychain/InMemory EstateIdentityKeyStore, no file-store twin)
- 2026-10-20 — locus-automaton-agreement (c): fact identity refresh at lifecycle raws 1-3 pinned as known failures in both ports; the fix needs the SubstrateLib mutate self-loop edges
- 2026-10-24 — test-migration-LocusKit (K-478): LocusKit tests now run in under 5 seconds each, or say why they take longer, with the same tests by name in both ports. Slow setups are cut to the smallest size that still crosses the 250-row chest fill and the 900-id read chunk, or are seeded by batch capture. The Rust telemetry and callback-history tests share one process lock. LOCUSKIT SPEC and INTERFACE 6.0.1 describe the telemetry test lock; no behaviour change.
- 2026-10-24 — substratelib-mutate-self-loops (K-520, K-521 open; S-40 share pending): SubstrateLib's row lifecycle now lets a pending, contested or accepted row be refreshed in place by a mutate, as LocusKit's fact refresh requires; an accepted row still refuses a mutate that would break its trust or sensitivity rules. LocusKit's fact identity refresh is now tested to keep each such fact's id, state and trust while rewriting its model version. SUBSTRATELIB SPEC and INTERFACE 2.5.0; LOCUSKIT SPEC and INTERFACE 6.0.2 (to be rewritten when the S-40 share lands).
- 2026-10-24 — substratelib-s1-accept-floor (R-122 item 2, S-34, S-41; K-504, K-505, K-507, K-508, K-520, K-528): An accepted record must now have canonical, derived or proposed trust in both ports. An accepted record already outside that range stays readable and can leave the accepted state, but cannot be edited while accepted, and `mootx01 upgrade` now reports on every run how many accepted drawers and facts are outside that range, without rewriting them. SubstrateLib SPEC and INTERFACE 3.0.0; LocusKit SPEC and INTERFACE 6.2.0; MOOTX01_CLI SPEC and INTERFACE 3.6.0; INSTALLER_INTERFACE 2.44.0.
- 2026-10-24 — capture-head-order (K-237, K-239; R-204, R-209, R-210, R-231): a capture without a named predecessor now always supersedes the newest filed memory in its lineage, with ties broken by id. A capture that names a predecessor also supersedes every other active or contested memory in that lineage, writing one supersedes link per memory it replaces; it refuses, with nothing written, while another memory in the lineage is still pending. Both ports give the same lineage-mismatch error text. LocusKit SPEC/INTERFACE 6.1.0.
- 2026-10-24 — substratelib-mutate-self-loops-2 (S-40, K-572): Correcting a memory's sensitivity, exportability or trust is again refused unless the memory is active, whatever value is asked for. The refusal is a discipline violation that names the memory's state, and nothing is written. Identity refresh on pending, contested and accepted memories still works. LOCUSKIT SPEC and INTERFACE 6.3.0.
- 2026-10-24 — locus-batch-capture-event (S-20, K-537): The Rust port now reports one capture event for each memory a batch capture stores, in input order and only after the batch commits, as the Swift port already did; a refused batch reports none. LocusKit SPEC and INTERFACE 6.1.1.
- 2026-10-24 — locus-event-ts-seconds (K-587): the Rust port now reports capture events and drawer capture metrics (ordinary capture, consolidation and fold-in) with timestamps in epoch seconds, as Swift does, where it used to send milliseconds. LocusKit SPEC and INTERFACE 6.3.1.
- 2026-10-24 — locus-cascade-reason-case: folded into locus-cascade-reason-case-2, and integrates only with it; no change of its own.
- 2026-10-24 — locus-state-contract-reanchor-accept (K-603; S-62): the LocusKit specification now states that moving a memory to another room or lattice anchor, and accepting a reviewed fact, are allowed on active, pending, contested and accepted rows and refused on every other state. A move changes placement only, and accepting a fact clears its review mark without changing its state. Tests in both ports cover each state. LOCUSKIT SPEC and INTERFACE 6.3.3.
- 2026-10-24 — locus-cascade-reason-case-2 (K-609; S-57): the Rust build now writes the lineage id in upper case in the audit reason it records when a newer memory supersedes an older one, matching the Swift build and the fold-in reason. Older Rust audit rows keep the lower-case spelling, and readers match the reason by its prefix. LOCUSKIT SPEC and INTERFACE 6.3.4.
- 2026-10-24 — regrade-through-gate (R-279, S-65): LocusKit source re-grade event admitted through AuditGate.admit on mutate in both ports; pair 6.3.5.
- 2026-10-24 — locus-test-twins-k587-k603 (K-587, K-603): LocusKit tests now check the metric timestamp on the consolidate and fold-in paths in both ports, and Rust gains the test that a reanchor of a withdrawn memory is refused and writes nothing. Test-only.
- 2026-10-24 — locus-sealed-label (K-571; S-60): the LocusKit specification now documents the `sealed` custody flag (adjective bit 27) and labels it a known gap. Nothing writes it yet in either port, so it always reads 0 until the custody seal writer lands. LOCUSKIT SPEC and INTERFACE 6.3.6.
- 2026-10-24 — sqlite-open-routing-LocusKit (R-261, R-272): LocusKit's tests now open SQLite only through PersistenceKit's single entry point in both ports, so a refused SQLite initialisation fails them with the typed error. No behaviour or document change.
- 2026-10-24 — locus-dreaming-recalc-label (S-87, K-628, K-637): LocusKit now documents the drawer's dreaming-recalc flag (adjective bit 26) in both ports and labels its known gap: expunge sets it, and nothing clears it yet. LOCUSKIT SPEC/INTERFACE 6.3.7 (after the K-637 rebook from 6.4.0).
- 2026-10-24 — locus-metric-ts-now (S-85): LocusKit's drawer capture metrics now carry the time the operation was given rather than a second clock reading, in both ports, so the same inputs produce the same metric timestamps. LOCUSKIT SPEC/INTERFACE 6.3.8.
- 2026-10-25 — locus-schema-fixture-columns (K-646): the LocusKit upgrade tests now build their old-version estates with the computed state and provenance columns those versions really had, so the upgrade tests pass with SQLite's quoted-name fallback turned off.
- 2026-10-25 — locus-metric-ts-other-emitters (K-645, S-92, S-93): LocusKit monitoring metrics now carry a real timestamp in both Swift and Rust: fact and link additions use the time the item was filed, and query metrics read the clock only when monitoring is on. LOCUSKIT_SPEC and LOCUSKIT_INTERFACE 6.3.9.
- 2026-10-25 — locus-floor-mark-old-form (S-132, S-122): During mootx01 upgrade, LocusKit now marks a fact's recorded access floor as final when the fact's source is empty or missing, keeping every field as strict as stored and auditing each mark; nothing is re-derived or relaxed. LocusKit SPEC and INTERFACE 6.4.0.
- 2026-10-26 — locus-floor-mark-pg-test (K-716): LocusKit tests cover upgrade floor marks on live PostgreSQL.
- 2026-10-26 — locus-schema-comment-v23 (K-709): a LocusKit comment now gives the schema version (v23) at which event time became required; comment only.
- 2026-10-26 — machinery-sweep-LocusKit (K-717): the LocusKit SPEC and INTERFACE no longer use team workflow terms, a test message says "security amendment 1", the event-time repair is labelled v22 to v23, and review attributions in the changelogs name the kind of review instead of a reviewer; SPEC and INTERFACE 6.4.2.
- 2026-10-26 — LocusKit-wave-labels (R-137): The LocusKit test for drawers with both vague-tier bits clear is now titled by the behavior it checks rather than by a development-phase label.
- 2026-10-27 — locus-pg-require-switch (S-168, K-716): LocusKit's live PostgreSQL upgrade test runs when a test database is configured, fails without one only when the PostgreSQL test cluster is marked required, and otherwise records a skip, so runs without PostgreSQL stay green.
- 2026-10-28 — locus-expunge-dead-key-params (S-204): LocusKit's expunge no longer accepts two key arguments it never used, and its comments credit the substrate package that supplies each piece of fingerprint math; behaviour is unchanged. LocusKit SPEC and INTERFACE 7.0.0 (a breaking change to a public Swift signature).
- 2026-10-29 — machinery-sweep-3 (K-754, K-766): Specification, interface and changelog histories no longer name team roles or review agents, with the recorded facts unchanged: SubstrateKernel's changelog, SubstrateLib (SPEC and INTERFACE 3.3.2), SubstrateML (SPEC 3.0.1), ARIA_MCP's 9.0.8 to 9.0.11 entries, which now state their version class plainly (SPEC and INTERFACE 9.0.12), and FactExtractionKit's test comments, fixture descriptions and 8.0.0 entry (SPEC and INTERFACE 8.0.1); LocusKit's agent guide states its current SPEC and INTERFACE version, 7.0.0.
- 2026-10-29 — s197-declared-reads (S-197, S-205, K-760): Storage readers declare their tables before use and report a failed read instead of treating it as empty or using defaults. QueueKit requires each connection to declare the queue table first and Swift reports storage failures as queue errors (QUEUEKIT 2.5.1); CognitionKit precise and connected recall and Rust grounded synthesis report failed estate reads, and Rust connected recall honours the caller's filter (COGNITIONKIT 5.1.0); ObserverSink's stats store refuses reads and writes outside open and declares its tables on open (OBSERVERSINK 1.8.2); ConvergenceKit refuses undeclared peer table names and declares its side tables, in both ports (CONVERGENCEKIT 4.1.1); AriaMcpKit reports a failed stats-store read and Rust recall refuses failed estate reads as Swift does (ARIA_MCP 9.0.14); LocusKit checks its erasure ledger by table existence, its wrappers forward the table and ledger checks, and its drawer store declares side tables, in both ports (LOCUSKIT 7.2.0); the app's QR pairing tests treat only a truly absent federation peers table as zero.


## Earlier entries, moved from LOCUSKIT_INTERFACE.md on 2026-11-11

### 9.3.3 -- 2026-11-09

PATCH (locus-comment-fix-k846; pair bump with LOCUSKIT_SPEC 9.3.3, VERSIONING § 5 rule 6). The Rust surface paragraph states that `propose` and `associate` are `pub fn` on `Estate`, matching the SPEC verb list.

### 9.3.2 -- 2026-11-08

PATCH (locus-eventtime-tie-all-levels; pair bump with LOCUSKIT_SPEC 9.3.2, VERSIONING § 5 rule 6). No INTERFACE content change.

### 9.3.1 -- 2026-11-07

PATCH (suite-reds; pair bump with LOCUSKIT_SPEC 9.3.1, VERSIONING § 5 rule 6). No INTERFACE content change.

### 9.3.0 -- 2026-11-06

MINOR (r334-step5, S-399; pair bump with LOCUSKIT_SPEC 9.3.0, VERSIONING § 5 rule 6). No interface, signature or behaviour change.

### 9.2.1 -- 2026-11-05

PATCH (tma-interface-path, Orc #9902; pair bump with LOCUSKIT_SPEC 9.2.1). The Drawer store row's Rust test citation names `apps/moot-mgr/rust/src/estate_admin.rs` (`estate_admin::tests`), where `sqlite_live_estate_is_caching` and `sqlite_cache_disabled_reverts_to_bare_store` now live; no API, signature or behaviour change.

### 9.2.0 -- 2026-11-04

MINOR (r305-derivation-reads-up, R-305; pair bump with LOCUSKIT_SPEC 9.2.0). Both ports, additive; existing signatures unchanged.

- `FactDerivationAcceptanceSource`, `FactDerivationAcceptancePointer`, the `DrawerStore` / `Estate` install pair, and the additive probe `hasProtocolSchema(storage:acceptanceSource:)` / `has_protocol_schema_with_acceptance_source`. The two Rust `DrawerStore` trait methods have default bodies.

### 9.1.0 -- 2026-11-04

MINOR (locus-rust-ceiling-outbound, S-290; pair bump with LOCUSKIT_SPEC 9.1.0). Both ports, additive.

- Rust `SensitivityFilteredStorage`: `observer()` filters outbound changes; new `pub fn retract_and_lower_ceiling(&self, new_ceiling: AdjectiveSensitivity, tables: &[&str]) -> Result<(), SensitivityRetractionError>` and `pub enum SensitivityRetractionError { MissingRowIdentifier, StreamTerminated, Storage }`; `sync_ceiling` and the row stores read the current, shared ceiling.
- Swift `SensitivityFilteredStorage`: no signature change; `retractAndLowerCeiling(to:tables:)` delivers each tombstone to every live drawers subscription (S-290), and a values-less update is judged by reading the row.
- Document the Rust observer's consumer-drop forwarding-thread limitation and the Swift termination contrast.
- Error list: `SensitivityRetractionError` is in both ports.

### 9.0.0 -- 2026-11-04

MAJOR (locus-floor-mark-push2, S-289; pair bump with LOCUSKIT_SPEC 9.0.0). VERSIONING § 3.3: the pair redefines the LOCUSKIT_SPEC 3.59.2 requirement that a recorded floor a write did not derive keeps its bit 36 as stored, and it narrows the SPEC's upgrade-repair statement to covered facts.

- KGFact operational bitmap: bit 36 also marks a stored whole floor recorded by a live write.
- Pair mirror: LOCUSKIT_SPEC 9.0.0 states the live-write rule, Never I-22 and the whole floors' provenance and upgrade-contract boundary.

### 8.1.0 -- 2026-11-03

MINOR (K-807, locus-seam-followups): pair bump with LOCUSKIT_SPEC 8.1.0. Both ports; documents the existing `hasNoTables` / `has_no_tables` forwarding of the two wrappers; no signature, schema or bit change.

- New public members: Swift `InboundSyncStorage.hasNoTables()` and `SensitivityFilteredStorage.hasNoTables()`; Rust `InboundSyncStorage` and `SensitivityFilteredStorage` implement `Storage::has_no_tables`, each forwarding to the base (the ceiling through its seam) rather than taking the protocol / trait default `featureGated` / `FeatureGated`. These members are already in the code at 8.0.0; 8.1.0 records them in this interface and adds no implementation.
- Pair mirror: LOCUSKIT_SPEC 8.1.0 states the same rule.

### 8.0.0 -- 2026-11-03

MAJOR: the contradiction-proposal request and its filers (S-241 with S-253 Q1-Q7 and Q9 option A), and the required capture `now` (S-282). Swift `fileAtomicConflictProposal(_:now:)` and `fileAtomicConflictProposals(_:now:)` take an explicit `now: Date`; Rust signatures are unchanged and keep `now: i64`. The Swift `AtomicConflictProposalRequest` drops `targetDigest`, `evidenceID`, `addedBy`, `filedAt`, `renewalKey` and `declinePolicy` (no aliases); its initialiser takes the ten fields in the order stated. The Rust request keeps its ten fields; `decline_suppresses` takes `Option<u8>` tiers. `AtomicConflictProposalRequest.digests` (Swift) and `conflict_proposal_digests` (Rust) are the shared digest helpers. Swift `capture(_:now:)`, `captureBatch(_:now:)` and the tunnel `capture(_:now:)` take a required `now` with no default and no old-signature overload (S-282); the Rust `capture`, `capture_batch` and `capture_tunnel` already took `now: i64` and are unchanged. Every Swift caller of `capture(_:)` moves to `capture(_:now:)` in the same promote.

- § Atomic contradiction-proposal filing (8.0.0): rewritten for the request, actor, clock, validation, filing order, decline history and outcomes.
- § Batch contradiction-proposal filing: the per-request rules point to § Atomic; the batch shares one `now`.
- § Telemetry: the tunnel add count from the batch carries the batch `now` in epoch seconds, the `filedAt` of each created tunnel; replay and settled answers emit nothing.
- Validation prose distinguishes missing drawer rows from empty renewal/replay identities and documents timestamp checks after both rows decode. Replay comparison is exact UTF-8 byte equality; history labels retain replay trailers.
- § Atomic contradiction-proposal filing: an installed observer's finish receives the filing's `now` after a successful body in both ports, for single and batch filing; stale or throwing bodies skip finish, and finish errors roll back. The supported endpoint-id case is stated, with no guaranteed cross-port parity outside it (R-315).
- § Estate verbs (S-282): the Swift capture entries take `now` and the Rust entries are named with it. Single capture, batch and tunnel capture stamp their instants from `now` as SPEC § B-1 "Capture clock" states; the batch `now` covers nodes, coverage, capture events and observer for every row, and a `captureDate` affects the row's filedAt, eventTime fallback, subjectAt, audit seed and gate-count timestamps. The audit HLC qualification (seed never rewinds the physical time) is stated.
- § Telemetry and § Source-mutation observer (S-282): capture latency uses monotonic uptime on Swift's `captureDrawer` path and `Instant` in Rust; Swift consolidation and fold-in still use `Date` differences. Capture metrics, events and observer sessions take the supplied `now`; batches emit no drawer capture metrics, and batch gate counts take each row's `filedAt` (`captureDate ?? now`).
- No schema change, no bit change and no rewrite of existing stored rows. Newly created labels use the v1 replay trailer. Pair bump with LOCUSKIT_SPEC 8.0.0.

### 7.6.2 -- 2026-11-03

PATCH: documentation correction only; the feature line stays MINOR (7.5.3 to 7.6.0). The batch chunking wording is scoped to the batch paths that expand before they chunk: the drawer by-id loads (900 expanded spellings) and the batched tunnel reads (128 terms). Swift name resolution is not changed by this line and keeps its own bound (450 caller ids per query, up to 1350 spelling values for distinct mixed-case input). No signature, schema or API change. Pair mirror: LOCUSKIT_SPEC 7.6.2 carries the same correction in § ID binding.

### 7.6.1 -- 2026-11-03

PATCH: documentation only. Bound ordinary UUID lookup claims to the finite spelling list, distinguish the new Rust association read from the existing Swift read, specify first-caller batch map keys, and distinguish physical-row batch loads from single-copy reads. No code, schema or API change. Pair mirror: LOCUSKIT_SPEC 7.6.1.

### 7.6.0 -- 2026-11-03

MINOR: drawer-id lookups by caller-held text probe exact text plus uppercase and lowercase UUID forms through the shared id lookup (`LocusID` / `id_binding`), in both ports. The covered reads are `getDrawer(id:)`, reads keyed on `drawers.id`, `kg_facts.sourceDrawerID`, tunnel endpoints, association endpoints and `recall_ratings` drawer references. Rows already written in the other spelling are found, with no upgrade step: stored bytes, schema and bits are unchanged. `activeTunnelsFrom(drawerIds:)` keys its result under the caller's spelling; `activeTunnels(kinds:touching:direction:)` and the batched by-id load chunk after spelling expansion. Adds `has_association_between_drawers` (Rust, a provided trait method with a storage-backed default), matching Swift's existing `hasAssociationBetweenDrawers`. No existing signature changes. The class is MINOR because the change finds more existing rows and adds one read, with no consumer action (VERSIONING § 1.2). Pair mirror: LOCUSKIT_SPEC 7.6.0 carries the same rules in § ID binding.

### 7.5.3 -- 2026-11-03

PATCH: clarify the subject-debt contract and fix its implementation in both ports on SQLite and InMemory; no API or schema change. `countMissingSubject(pipelineVersion:)` counts a NULL `subject_pipeline_version` as differing from every requested producer, so a live, non-empty-content drawer with a subject and no recorded version is counted. Pair mirror: LOCUSKIT_SPEC 7.5.3 carries the same clarification in B-21.

### 7.5.2 -- 2026-11-02

PATCH: implementation-safety, error and clock clarifications for the audited tunnel seam. No signature, schema or bit change, and no new capability.

- § Audited tunnel insert and unretire: the identity rule (complete stored text; a UUID matches in any letter case; a NUL suffix makes a distinct id) for the duplicate check and the unretire lookup.
- § Audited tunnel insert and unretire: unretire refuses `invalidContent` / `InvalidContent` before any write, event or no-op check when more than one live row holds the id under different UUID letter cases, and leaves those rows byte-identical. A missing or tombstoned id is still `tunnelNotFound`.
- § Audited tunnel insert and unretire: the non-empty checks cover `sourceWing`, `sourceRoom`, `targetWing`, `targetRoom`, `label` and `addedBy` as well as the id and `changedBy`.
- § Audited tunnel insert and unretire, Clock: the HLC tick comes once per call, after the non-empty checks and before the transaction; an empty-input refusal takes no tick; a refused or no-op call keeps its tick; a transaction retry reuses the stamp.
- Pair mirror: LOCUSKIT_SPEC 7.5.2 carries the same clarifications in § 5.

### 7.5.1 -- 2026-11-02

PATCH: documentation correction; no API, schema or behaviour change. State that an already-clear audited unretire appends no event in the audit-history summary. Pair bump with LOCUSKIT_SPEC 7.5.1.

### 7.5.0 -- 2026-11-02

MINOR: pair bump with LOCUSKIT_SPEC 7.5.0. Both ports; additive audited tunnel insert and unretire. No existing signature, schema or bit change.

- § Audited tunnel insert and unretire (new section): `addTunnelAudited` / `add_tunnel_audited` and `unretireTunnelAudited` / `unretire_tunnel_audited` on the store, `Estate` and the Rust forwarders, the single-transaction and clock rules, the insert and unretire outcomes and errors, the private tunnel vocabulary, and the scope.
- § Audit history: a sentence on the capture and mutate events the audited writes append.
- § Estate and store CRUD: the audited signatures beside `addTunnel`.
- § Telemetry: the audited insert joins the tunnel add count, after commit, in both ports.
- Pair mirror: LOCUSKIT_SPEC 7.5.0 adds the I-8 paragraph, the § 5 section and the telemetry lines.

### 7.4.0 -- 2026-11-02

MINOR: pair bump with LOCUSKIT_SPEC 7.4.0. Both ports; additive batch filer and outcome types; no existing signature, schema or bit change.

- § Batch contradiction-proposal filing (new section): `fileAtomicConflictProposals` / `atomic_file_conflict_proposals` on the store and on `Estate`, the batch outcome types (`AtomicConflictProposalBatchOutcome`, `FiledConflictProposalOutcome`), the all-or-nothing rule, `stale(index:)` / `Stale { index }`, the empty-input rule, the duplicate rule, and the Rust refusal default.
- § Atomic contradiction-proposal filing: the single filer is the one-element batch in both ports. Swift `AtomicConflictProposalOutcome` now conforms to `Equatable`. Rust's single method is a provided trait method and no implementation forwards it.
- § Telemetry: the tunnel add count comes from the committed batch, once per created tunnel, in both ports. The Rust gap line that said the atomic filer emits no tunnel count is removed, because Rust now emits it. Swift's count carries each created request's `filedAt`; Rust's carries the batch `now`.
- Pair mirror: LOCUSKIT_SPEC 7.4.0 adds the batch paragraph under § 5, the telemetry change under § 10, and the rebuild-race label (BUG (K-784)).

### 7.3.0 -- 2026-10-29

MINOR: pair bump with LOCUSKIT_SPEC 7.3.0. Both ports; no code, schema, bit or signature change.

- `Drawer.sealed` and `Drawer.dreamingRecalcRequired`: the known-divergence labels state what the code does (no LocusKit writer sets bit 27; expunge is the only LocusKit writer that sets bit 26 and no code path clears it; a drawer row received from a peer through the inbound seam keeps the bit 26 and bit 27 it carries, and a bitmap handed to a capture keeps its bit 26).
- § Source re-grade, `backfill_lax`, `LaxFactRegrade`, the vault-import rule, the tunnel stamp and the consolidation telemetry: rulings recorded only in work records are no longer cited; the rules stand as stated, with the LOCUSKIT_SPEC section cited where it carries them.
- Pair mirror: LOCUSKIT_SPEC 7.3.0 adds § 5 Liveness, Corpus scan order and Gated column writes, and corrects § 5 B-8a, § 8 KG-fact active filter, § FACT_VECTORS_BIT Debt predicates and § FACT_SOURCE_REGRADE Scope, Accepted facts (the inbound seam refuses a peer's trust raw above ambient).

### 7.2.0 -- 2026-10-29

MINOR (s197-declared-reads): pair bump with LOCUSKIT_SPEC 7.2.0. Both ports; one additive forwarding member per wrapper; no existing signature, schema or bit change.

- New public members: Swift `InboundSyncStorage.schemaLedgerVersion(for:)` and `SensitivityFilteredStorage.schemaLedgerVersion(for:)`; Rust `InboundSyncStorage` and `SensitivityFilteredStorage` implement `Storage::schema_ledger_version_for`, each forwarding to the base (the ceiling through its seam) rather than taking the protocol / trait default `featureGated` / `FeatureGated`.
- § `LocusKitSchema`, `DrawerStore` and manifest rows over a bare storage: per PersistenceKit's contract for `currentSchemaVersion(for:)` / `current_schema_version_for`, an absent ledger reads 0 and any other failure of the version call is an error that propagates; the 7.1.1 wording that a failure might read as 0 is replaced.
- Pair mirror: LOCUSKIT_SPEC 7.2.0 states the same.

### 7.1.1 -- 2026-10-28

PATCH: pair bump with LOCUSKIT_SPEC 7.1.1. Wording correction only; no behaviour, signature, schema or bit change.

- § `LocusKitSchema`, `DrawerStore`: the open rethrows an error that `currentSchemaVersion(for:)` / `current_schema_version_for` or `openExisting` / `open_existing` returns; the version is taken as the storage reports it, so a failed ledger read is detected only when the version call reports it as an error.
- Manifest rows over a bare storage: errors from the version call and from the manifest row reads and writes propagate; the guard is only as strict as the version call, and a failure that call reports as version 0 reads as no manifest.
- Pair mirror: LOCUSKIT_SPEC 7.1.1 states the same.

### 7.1.0 -- 2026-10-28

MINOR (s197-declared-reads): pair bump with LOCUSKIT_SPEC 7.1.0. Both ports; new forwarding members and the declared-read rules of settled rule S-205; no existing signature, schema or bit change.

- New public members: Swift `InboundSyncStorage.tableExists(_:)` and `SensitivityFilteredStorage.tableExists(_:)`; Rust `InboundSyncStorage` and `SensitivityFilteredStorage` implement `Storage::table_exists` and `Storage::open_existing`, each forwarding to the base (the ceiling through its seam) rather than taking the protocol / trait default `featureGated` / `FeatureGated`.
- § Inbound sync seam: a drawer erased here, Missing ledger table: the seam probes `tableExists("erasure_ledger")` / `table_exists` on its base once before any transaction opens and carries the answer in; absent reads as not ledgered with the tombstone check still run, present propagates every ledger query error, a failed probe refuses the `drawers` write or delete with nothing written. No error text is read; every backend, PostgreSQL included.
- § `LocusKitSchema`, `DrawerStore`: the Swift `init` signature is shown in full (`hlc:`, `frozen:`), and the open attaches the side declarations `LocusKitFactDerivations`, `LocusKitCanonicalFactValues` and `GLKRecallRatings` with `openExisting` / `open_existing` when the per-kit ledger holds the declaration's version (S-205 item 5); the recall ratings read notes the attachment.
- Manifest rows over a bare storage: `exists` reads the per-kit ledger; `values` and `remove` require LocusKit's declaration opened on the storage first (`open`, or `openExisting` of `LocusKitSchema`).
- `FactDerivationBindingStore.hasProtocolSchema` / `has_protocol_schema`: per-kit ledger, then `tableExists("fact_derivation_bindings")` with errors propagated, then the GLK estate format, the same in both ports.
- Pair mirror: LOCUSKIT_SPEC 7.1.0 states the same rules.

### 7.0.0 -- 2026-10-28

MAJOR (locus-expunge-dead-key-params): pair bump with LOCUSKIT_SPEC 7.0.0. A public Swift signature is narrowed (VERSIONING § 1.1); no behaviour, type, field, bit, schema or Rust change.

- Swift `DrawerStore.expungeGated` drops the parameters `commitmentKey: [UInt8]? = nil` and `commitmentKeyVersion: Int = 0`. No caller in either port passed them, and the function discarded them, so no keyed commitment was computed or stored and expunge behaves as before. The Rust `DrawerStore::expunge_gated` never had them. The signature summary in the Estate expunge block already lists the parameters the Swift method now takes (ending `exportableOnly: Bool = false` after `sensitivityCeiling`); its text is unchanged.
- Source comments in both ports name SubstrateTypes (FNV-1a, SimHash, `ORReduce`, `Fingerprint256`) and SubstrateKernel (`bit_field` popcount, Hamming distance and masked equality; the kernel dispatch) as the owners of fingerprint math where they credited SubstrateLib, and the Rust comments name the gate `audit_gate::admit`. The Rust comments on `bitmap_ops`, the drawer state validator and the forbidden-combination validator also state which code enforces state transitions and the forbidden combination (`audit_gate::admit`, not those validators, which no production path calls), what the S-5 tombstone check does, and that AuditGate admission lives in SubstrateLib while the HLC lives in SubstrateTypes. Comments only.
- Pair mirror: LOCUSKIT_SPEC 7.0.0 records the same signature change.

### 6.4.5 -- 2026-10-28

PATCH (locus-spec-substratelib-role): pair bump with LOCUSKIT_SPEC 6.4.5. Documentation wording only; no behaviour, signature, type, field, bit or schema change.

- The `EstateFingerprintFamilies` entry names SubstrateTypes `HyperplaneFamily` and `SimHash` as the per-drawer fingerprint source, in place of SubstrateLib.

### 6.4.4 -- 2026-10-28

PATCH (locus-spec-accepted-exits): pair bump with LOCUSKIT_SPEC 6.4.4. Documentation wording only; no behaviour, signature, type, field, bit or schema change.

- The S-41 comment in the drawer state block lists the exits from accepted both ports' lifecycle tables carry: contest, supersede, retract and decay (not reject or expunge, S-3).
- The `MutationKind.reject` comment states that the automaton admits reject from pending or contested, the edges both ports' lifecycle tables carry; it said pending only.

### 6.4.3 -- 2026-10-28

PATCH (locus-spec-section-citation): pair bump with LOCUSKIT_SPEC 6.4.3. Documentation wording only; no behaviour, signature, type, field, bit or schema change.

- No content change in this document; LOCUSKIT_SPEC 6.4.3 corrects a section citation in § 9.

### 6.4.2 -- 2026-10-26

PATCH (machinery-sweep-LocusKit-2, K-717, R-137): pair bump with LOCUSKIT_SPEC 6.4.2. Documentation wording only; no behaviour, signature, type, field, bit or schema change.

- The review attributions in the changelog entries that named a reviewer by a role name with a digit suffix (17 lines, 24 mentions) now say "correctness review", "design review" or "security review" for the review kind that raised the finding. Version numbers, dates, round numbers, finding labels (FAIL, finding, F, K, C, R, conditions, advisory, blocker) and every behaviour sentence are unchanged.

### 6.4.1 -- 2026-10-26

PATCH (machinery-sweep-LocusKit, R-137): pair bump with LOCUSKIT_SPEC 6.4.1. Documentation wording only; no behaviour, signature, type, field, bit or schema change.

- The 6.3.0 entry states its SubstrateLib dependency as a version fact (the change requires SubstrateLib 2.5.0) in place of a statement about where that release was integrated.
- § Inbound sync seam: device-local bits, the inbound sensitivity ceiling prose and the 3.85.0 and 1.26.0 entries cite their security amendment 1, review finding F1 and ruling 3002C59F by identifier and no longer name the reviewer.
- Review-process wording: the 1.22.0 audited subject write entry cites its finding as a review finding rather than by the review tool's name; the corrections-list heading of the 3.81.0 entry reads "Review corrections"; the ProposeFrame provenance and KGFact adjective-axis entries describe the removed deferral comments as deferring to a later change or later work. The finding id `cc90c5dcecb081918c159788e1ffb3d6` is unchanged.
- § LocusKitSchema and the Rust schema list: the `eventTimeRepairSQL` / `EVENT_TIME_REPAIR_SQL` comments name the v22 → v23 hop that runs it (they read v20 → v21). Verified against LocusKitSchema.swift (`Migration(fromVersion: 22, toVersion: 23` runs `eventTimeRepairSQL`) and schema.rs (`Migration { from_version: 22, to_version: 23` runs `EVENT_TIME_REPAIR_SQL`); the 20 → 21 hop adds only `derivation_result_id`.

### 6.4.0 -- 2026-10-25

MINOR (locus-floor-mark-old-form, S-132; push 1): pair bump with LOCUSKIT_SPEC 6.4.0. Additive populated-estate upgrade behaviour; no signature, type, field, bit or schema change.

- The `mootx01 upgrade` lax-fact re-grade (`backfill_lax` / `LaxFactRegrade.backfill`) also repairs a covered fact with no held source: one whose `sourceDrawerID` is empty, or names no drawer row, and whose floor is recorded whole (bit 17 set, bit 36 clear). Such a fact gets bit 36 and nothing else. Its stored floor is neither re-derived nor relaxed, and is kept even when it is not canonical. The write is one `regradeFromSource` event, actor `mootx01-upgrade`, reason `stored whole access floor marked per field without a source (sourceDrawerID: <ID>)`, admitted through the write gate. The run stays one serializable transaction, and a second run writes nothing and adds no audit event.
- The marker-only write counts in `regraded` alone. `fellBack` / `fell_back` and `trailCleared` / `trail_cleared` exclude it.
- No public symbol, `Counts` or `LaxRepair` field, constructor or signature is added: the write is private to `backfill` / `backfill_lax`, so Rust struct literals of `LaxRepair` are unchanged.

### 6.3.9 -- 2026-10-25

PATCH (locus-metric-ts-other-emitters, S-92, S-93, I-6): pair bump with LOCUSKIT_SPEC 6.3.9.

- The KG-fact add and tunnel add metrics (`locuskit.kgfact.add_count`, `locuskit.tunnel.add_count`) take `ts` from the inserted noun's `filedAt` in epoch seconds in both ports. Rust passed `0.0` for both before this change.
- The drawer-query and KG-fact-query metrics read the wall clock for `ts` inside the enabled-only emission body in both ports (S-93, R-139 telemetry exemption). Rust passed `0.0` for these before this change.
- The test documentation is corrected to the code. Swift has nine nested suites and 33 tests: § 7 holds seven, including the three S-85 `ts` twins, and § 9 holds the five timestamp twins. Rust has 29 tests, and its mirror list includes the five timestamp twins. The previous counts (25 Swift, 21 Rust) were stale; the baseline was 28 Swift and 24 Rust.
- The emit-site counts in the SPEC are corrected to seventeen Swift and fifteen Rust.
- No public signature, type, wire key or schema change. Metric names, tags and values are unchanged.

### 6.3.8 -- 2026-10-24

PATCH (capture-ts-threaded-now, S-85, I-6): pair bump with LOCUSKIT_SPEC 6.3.8.

- The capture metrics `locuskit.drawer.capture_latency_ms` and `locuskit.drawer.capture_count` take `ts` from the verb's threaded `now` in epoch seconds in both ports. Swift's `addDrawer` / `captureDrawer`, `consolidateTransactionally` and `foldInTransactionally` read the wall clock at emission before this change; they now match Rust.
- Latency is unchanged and stays on the wall clock in both ports.
- No signature, type, constant or wire key changed.

### 6.3.7 -- 2026-10-24

PATCH (locus-dreaming-recalc-label, S-87, K-628): documents `Drawer.dreamingRecalcRequired` / `Drawer::dreaming_recalc_required()` (adjective bit 26) as public surface in both ports, with its known-divergence label. Expunge is the only writer and no drain clears the bit yet.

- Documentation and comments only: no behaviour, test, signature, type or wire key changed.

### 6.3.6 -- 2026-10-24

PATCH (locus-sealed-label, S-60, K-571): documents `Drawer.sealed` / `Drawer::sealed()` (adjective bit 27) with its known-divergence label. No writer exists in either port, so the accessor reads 0.

- Documentation only: no code, test, signature, type or wire key changed.

### 6.3.5 -- 2026-10-24

PATCH (regrade-through-gate): pair bump with LOCUSKIT_SPEC 6.3.5.

- The source re-grade event (`regradeFromSource`) is admitted through `AuditGate.admit` on verb `mutate` in both ports, with the demotion vocabulary; the event id is the gate's content id, so the Swift and Rust ids agree. Refusals keep the prefix `fact re-grade rejected for {id}:`.
- No signature, type, constant or wire key changed.

### 6.3.4 -- 2026-10-24

PATCH (locus-cascade-reason-case-2, S-57): pair bump with LOCUSKIT_SPEC 6.3.4.

- The supersession cascade reason (`supersession cascade, lineageID <uuid>`) and the fold-in reason (`fold-in reconsolidation, vague lineage <id>`) write the lineage id uppercase hyphenated in both ports (Swift `uuidString`, Rust `uuid_text`). This withdraws the 6.3.2 lowercase direction, per S-57 (settled ruling: an id rendered as text is uppercase hyphenated in both ports, as Swift's `uuidString`).
- Rust supersession cascade reasons written before 6.3.4 carry lowercase ids, as do reasons either port wrote under 6.3.2. Swift cascade reasons and fold-in reasons written before 6.3.2 carry uppercase ids. No migration is run, because reasons are free text; readers match by prefix.
- Reason text only; no signature, receipt or schema change. The `uuid_text` fingerprint/id spelling and the § ID binding section are unchanged.

### 6.3.3 -- 2026-10-24

PATCH (reanchor-accept-contract; S-62): pair bump with LOCUSKIT_SPEC 6.3.3. Documentation only; no behaviour change.

- Placement section: `reanchorGated` / `reanchor_gated` states the admitted row states, the `invalidContent("reanchor rejected by gate: <reason>")` refusal, the placement-only writes (`parent_node_id`, lattice columns, `content_fingerprint`) and that a refused reanchor changes no column and appends no audit row (no node, except the Rust race in § 5).
- `acceptKGFact` (Swift doc comment) and `accept_kg_fact` (Rust trait doc) state that the accept clears bit 15 only, leaving every other operational bit unchanged. It leaves the fact's `adjectiveBitmap` / `adjective_bitmap`, and so its row state, unchanged; `KGFactReviewState.accepted` is the read filter.

### 6.3.2 -- 2026-10-24

PATCH (locus-cascade-reason-case): pair bump with LOCUSKIT_SPEC 6.3.2.

- The supersession cascade reason (`supersession cascade, lineageID <uuid>`) and the fold-in reason (`fold-in reconsolidation, vague lineage <id>`) write the lineage id lowercase hyphenated in both ports (Swift `uuidString.lowercased()`, Rust hyphenated Display). This overrides the earlier uppercase hyphenated spelling.
- Supersession cascade reasons written by Swift, and fold-in reasons written by either port, before 6.3.2 carry uppercase ids. No migration is run, because reasons are free text; readers match by prefix.
- Reason text only; no signature, receipt or schema change. The `uuid_text` fingerprint/id spelling and the § ID binding section are unchanged.

### 6.3.1 -- 2026-10-24

PATCH (capture-ts-seconds): pair bump with LOCUSKIT_SPEC 6.3.1.

- Rust capture events and drawer capture metrics report `ts` in epoch seconds (f64), as Swift does. The emit-surface table names the three drawer capture sites (`add_drawer_with_metadata`, `consolidate_transactionally`, `fold_in_transactionally`); the Swift and Rust `ts` prose states the unit.
- The Swift `emitDrawerCapture` site list now names its three callers: `captureDrawer(_:now:)` (the `addDrawer` / `Estate.capture` path), `consolidateTransactionally` and `foldInTransactionally`; their capture-metric timestamps read the wall clock at emission.
- No signature, type or wire key changed; the telemetry sites carry the same metric names.

### 6.3.0 -- 2026-10-24

MINOR (substratelib-mutate-self-loops-2; S-40): pair bump with LOCUSKIT_SPEC 6.3.0.

- S-40: `Estate.mutate` `.correctSensitivity` / `.correctExportability` / `.correctTrust` (Rust `CorrectSensitivity` / `CorrectExportability` / `CorrectTrust`) on a pending, contested or accepted drawer is refused again, whatever the value, in the correction path before `AuditGate.admit`: `disciplineViolation` / `DisciplineViolation` with `from` and `to` both the drawer's state raw and reason "adjective correction refused: the drawer is not active". Every other non-active state shows the same refusal in place of the gate's `invalidContent` text. Nothing is written.
- No signature, type or wire key changed. The `MutationKind` comment and the `Estate.mutate` prose state the refusal; an active drawer is unchanged.
- The change requires SubstrateLib 2.5.0.

### 6.2.0 -- 2026-10-24

MINOR (substratelib-s1-accept-floor; S-41, K-520): pair bump with LOCUSKIT_SPEC 6.2.0.

- K-520: Source re-grade states that S-1 admits only canonical, derived or proposed trust (raws 3-5); S-4 still refuses sensitivity above elevated. The primary `MutationKind.accept` listing documents S-41's readable accepted rows outside the floor and the refusal of a write that keeps them accepted without moving trust into 3-5.
- `AccessFieldRepair.Counts` / `access_field_repair::Counts` gain `acceptedOutsideFloorDrawers` / `accepted_outside_floor_drawers` and `acceptedOutsideFloorFacts` / `accepted_outside_floor_facts`. Swift's new initializer parameters default to 0; Rust derives `Default`. Every run counts declared accepted drawers and facts whose post-repair trust raw is outside 3-5; an undeclared state does not count. The fields are excluded from `total` / `total()`, repeat on a second run without further writes, and are logged as counts only (OSLog `LocusKit.AccessFieldRepair`, Rust stderr), never ids or content. No new repair write or upgrade step.

### 6.1.1 -- 2026-10-24

PATCH (locus-batch-capture-event, S-20): Rust `Estate::capture_batch` reports one `StatSample::event` (`EventKind::Capture`) per inserted drawer, in input order, after the batch commits, with `ts` = the batch `now` for every row, as Swift `Estate.captureBatch` does (not the frame's capture date). A refused or rolled-back batch reports no capture event. Telemetry only; no public name, receipt type or schema change. Twinned tests, same name in both ports: `capture_batch_emits_one_capture_event_per_row` and `capture_batch_refused_emits_no_capture_event`.

### 6.1.0 -- 2026-10-24

MINOR (capture-head-order; K-237a, K-239; R-204, R-209 item 1, R-210 item 2, R-222 item 2): implicit capture selection and the revive guard's living-successor read select one row by `filedAt` DESC, `id` DESC, on every backend and in both ports. A named capture supersedes its named prior and every active or contested lineage sibling in the same transaction; another accepted row stays. A pending lineage sibling (the new drawer and named prior excluded) refuses before any write with `DisciplineViolation`, from pending (1) to superseded (16), and exactly `cannot supersede a pending memory; confirm or reject it first (pending memory <id>)`; `<id>` is the first pending sibling by that total order. A pending named prior is instead refused by the state gate with `disciplineViolation` and the gate's text (R-231 item 1); the whole transaction rolls back and nothing is written. AriaMcpKit's memory-supersession reuses this text. Every capture, single or batch, writes exactly one `supersedes` tunnel from the new drawer to each row flipped, in the flip's transaction, and no other `supersedes` tunnel from that drawer: the outgoing active tunnels are the record GeniusLocusKit relies on (R-209). Fold-in applies the same sibling and pending-row rules; each sibling flip records verb `supersede`, reason `fold-in reconsolidation, vague lineage <id>` in the port's id spelling, the call's actor and a tick from the call's `now`, as the prior's flip does. K-239(b): a lineage mismatch is `InvalidContent` with exactly `capture lineage must match the named predecessor's lineage` in both ports. K-239(a)/(c) are tests only: the rollback twins pin the same storage fault, `BackendUnavailable`, in both ports; Rust tests a non-forwarding implementation's trait-default refusal of a named request, with no Swift twin because Swift has no protocol default. No public name, receipt type or schema change.

Gate twins (Swift / Rust):
- `implicitSelectionPicksNewestFiledAt` / `implicit_selection_picks_newest_filed_at`;
- `implicitSelectionBreaksFiledAtTieByID` / `implicit_selection_breaks_filed_at_tie_by_id`;
- `namedCaptureSupersedesLineageSiblings` / `named_capture_supersedes_lineage_siblings`;
- `namedCapturePendingSiblingRefuses` / `named_capture_pending_sibling_refuses`;
- `namedCaptureAcceptedSiblingStays` / `named_capture_accepted_sibling_stays`;
- `namedCaptureWritesOneSupersedesTunnelPerFlip` / `named_capture_writes_one_supersedes_tunnel_per_flip`;
- `captureBatchWritesOneSupersedesTunnelPerFlip` / `capture_batch_writes_one_supersedes_tunnel_per_flip`;
- `foldInSupersedesLineageSibling` / `fold_in_supersedes_lineage_sibling`;
- `namedCaptureLineageMismatchText` / `named_capture_lineage_mismatch_text`.

Rust-only gate: `trait_default_refuses_named_request`.

### 6.0.2 -- 2026-10-24

PATCH (SubstrateLib 2.5.0, mutate self-loops): pair bump with LOCUSKIT_SPEC 6.0.2. No signature, type, error or wire key moved. The `Estate.mutate` adjective corrections (`.correctSensitivity` / `.correctExportability` / `.correctTrust`, Rust `CorrectSensitivity` / `CorrectExportability` / `CorrectTrust`) state the gate's behavior on each state, in § Source re-grade and in the `MutationKind` listing of the verb frames: a value an active drawer already holds is a no-op, pending, contested and accepted are admitted through the `mutate` self-loop (a held value appends one event with the bitmap unchanged; S-1 and S-4 still apply on accepted), and every other state is refused. SPEC and INTERFACE carry one kit version. No behavior change.

### 6.0.1 -- 2026-10-24

PATCH (K-478; test-migration-LocusKit): the Rust telemetry test-suite paragraph names the shared process lock `crate::serial::global_lock()` (`rust/tests/serial.rs`) instead of the former per-file `GLOBAL_LOCK`, and states that every sample assertion, the disabled path included, filters by estate tag. No public surface change.

### 6.0.0 -- 2026-10-23

MAJOR (R-217 item 2, K-272; db-create-cleanup-parity-2): removes Rust `Estate::wipe_all_content` and the `DrawerStore::wipe_all_content` trait method, their in-memory, SQLite and PostgreSQL implementations, and the `Arc<dyn DrawerStore>` forwarder. No caller remained after GeniusLocusKit `destroy()` dropped the call (R-217 item 1). Content is protected by removing the estate's files and then its key (R-33), not by blanking rows. Swift had no twin. The B-17 custody contract clarifies the R-219 post-link failure case: if unlinking the temp or fsyncing the folder fails after publication, the store returns an error and the federating open fails even though the full key is live; the next federating open adopts that stored key and writes its public half because the manifest has no public key yet, never re-minting or overwriting it.

### 5.2.0 -- 2026-10-23

MINOR (locus-consolidation-followups; R-258 items 1-4; K-363, K-364, K-365, K-366): adds the Consolidation writes contract beside Fold-in writes: the vague capture and genesis audit, constituent `_consolidated_from` tunnels and bit-21 marks share one source transaction; no bit 20, a living drawer in the lineage (declared raws 0-3), or the vault floor refuses with `InvalidContent` and nothing written. The living-lineage check precedes constituent reads and every write inside the source transaction, with the fixed refusal text; historical-only lineages still capture with no predecessor, and consolidation never supersedes (K-364). Fold-in's `supersedes` tunnel carries the call's actor and `now`, with id `supersedes:<v2>:<prior>` unchanged; ordinary cascades retain the new drawer's actor and `filed_at` (K-365, R-222 item 3). Coverage and telemetry follow the commit; capture telemetry reports each committed single capture, consolidation and fold-in whatever the coverage outcome, Rust emitting before coverage as Swift already did (K-366). Vault-floor gate tests raise bit 30 after the call starts, for a consolidation constituent, a fold-in constituent and the fold-in prior (K-363; tests only). No public name or schema change.

### 5.1.0 -- 2026-10-22

MINOR (R-231 items 1 and 2, locus-supersede-discipline): no signature or schema change. When a successor supersedes a predecessor and the state gate refuses the predecessor's flip, the refusal is `LocusKitError.disciplineViolation(from:to:reason:)` / `DisciplineViolation { from, to, reason }` in both ports and every store, with `from` the predecessor's raw state, `to` = 16 (superseded) and `reason` the gate's English text for display. This covers the capture cascade (single and batch, implicit and named) and fold-in's prior; nothing is written. A direct `mutate` the gate refuses stays `invalidContent("state mutation rejected by gate: ...")`; a gate refusal of the successor, a lineage mismatch and a store without named-predecessor support stay `invalidContent`; an absent predecessor stays `drawerNotFound`. The `invalidContent` wording these statements replace had not shipped, and no consumer matches the old case or text, so the bump is MINOR (VERSIONING § 1.4).

### 5.0.0 -- 2026-10-22

MAJOR (R-201 item 3): the public Swift `DrawerStore.foldIn(constituentID:intoVagueDrawerID:addedBy:now:)` is removed (K-281); its callers move to `foldInTransactionally` / `fold_in_transactionally`. consolidation-txn-parity (K-255, K-256, K-257, K-281; R-222 items 2, 3 and 6): consolidation and fold-in are each one serializable source transaction in both ports, with the vault-class floor (bit 30) read and enforced inside it (K-257); container coverage and capture telemetry follow the commit in both ports, and a coverage failure is returned without rolling back the commit (K-255, K-256). A fold-in records its own supersede reason, `fold-in reconsolidation, vague lineage <id>`, with the call's actor, and every audit row a fold-in writes takes its tick from the call's `now`, in both ports (R-222 item 2); ordinary captures are unchanged (R-222 item 3). Corrected two stale sentences in the 4.0.0 (db-create-cleanup-parity-2) entry: "it was drafted as 4.0.0" now reads "it was drafted as 3.94.0", and "This ships as MINOR, not MAJOR, because R-217 item 2's MAJOR bump has not landed; the break is stated here so it is not silent." is removed, since the entry is ruled MAJOR because it breaks callers (R-219; R-201 item 2).

### 4.0.0 -- 2026-10-22

Both ports, with one Rust-only posture type. MAJOR 4.0.0 under R-219 and R-201 item 2 (RULINGS 0.186.2 rules it MAJOR because it breaks callers; it was drafted as 3.94.0) (db-create-cleanup-parity-2, K-274; R-219 items 1-4). Adds the identity key custody surface: Rust `EstateIdentityKeyStore` (trait, three operations), `FileEstateIdentityKeyStore::new(identity_folder)`, `InMemoryEstateIdentityKeyStore::new()`, `IdentityPosture` (Rust only; R-14 asymmetry, Swift keeps `federate:` and `identityKeyStore:`), `Estate::signing_key`, and the `SigningKey` re-export; Swift `Estate.signingKey()`, which replaces the removed `retrievePrivateSigningKeyData()`; errors `IdentityKeyExists` / `identityKeyExists(estateID:)` and `IdentityKeyUnavailable` / `identityKeyUnavailable(estateID:reason:)` in both ports, `IdentityKeyStore(String)` and `IdentityFolderRequired` in Rust only; and `IdentityKeyUnavailableReason`. BREAKING, RUST: `Estate::open_with_federation(store, owner, identity_posture: IdentityPosture)` and `Estate::open_with_policy(store, owner, identity_posture: IdentityPosture, frozen: bool)` take an `IdentityPosture` in place of the `federate: bool`. This breaks outside Rust callers: GeniusLocusKit `coordinator.rs` and `tests/fact_derivation_migration_tests.rs` are not migrated by this change. The Swift removal of `retrievePrivateSigningKeyData()` breaks GeniusLocusKit `VerbSurface.swift` the same way. A folder passed with an in-memory backend is ignored.

Amended within 4.0.0. The Rust `FileEstateIdentityKeyStore` publishes a key file atomically: the temp `.<estate UUID>.key.<16 lowercase hex>.tmp` is published as `<estate UUID>.key` by a hard link that never replaces an existing file. Only the temp-then-hard-link publish is shared with ESTATEENCRYPTION_SPEC § 8.3; the identity key store has no exclusive-create fallback. If the folder's filesystem cannot hold a hard link, the store fails with `IdentityKeyStore`, so the federating open fails. The temp is unlinked; the folder is fsynced on Unix only (no folder fsync on Windows). This amends R-219 item 2, which named an `O_CREAT|O_EXCL` create on the key name; exclusivity on the key name is kept through the link. `delete_private_key` also removes temps that a crash left behind; it inspects the key entry and every matching temp before deleting anything and refuses any non-regular key entry or temp (including a directory or symbolic link) with `IdentityKeyStore`, removing nothing. A first federating open that loses the race (`IdentityKeyExists`) adopts the other opener's key, and fails with `IdentityKeyUnavailable` (reason `Absent`) if the reload finds nothing. The host passes an identity folder whose parent the user owns; the store's folder checks do not cover ancestors. Cross-document references use bare filenames in both copies.

### 3.93.0 -- 2026-10-22

No signature or schema change. The Fold-in writes contract mirrors LOCUSKIT_SPEC § B-2: `foldInTransactionally` / `fold_in_transactionally` commit as one source transaction in both ports. Fold-in's prior is a named predecessor (R-210 item 1): an active, contested or accepted prior is superseded with exactly one `supersedes` tunnel from v2, and a pending prior or one in any other state is refused through the gate with `InvalidContent` and nothing written. InMemory and SQLite gate twins include `fold_in_accepted_prior_supersedes_atomically`, `fold_in_refused_flip_rolls_back` (pending), and `fold_in_superseded_prior_refused`.

### 3.92.0 -- 2026-10-21

Both ports. MINOR 3.92.0 under R-195. Additive. `CaptureFrame` gains `priorID: String?` (Swift; default
nil, the last initializer argument) and `pub prior_id: Option<String>` (Rust; `None` from the unchanged six-argument
`CaptureFrame::new`). Rust `CaptureFrame` and `CaptureRequest` are `#[non_exhaustive]`.
Rust `CaptureRequest` (`drawer_store.rs`) carries the store-level named predecessor; `CaptureRequest::new(drawer)`
sets `prior_id` and `lineage_id` to `None`, with optional fields set by assignment. `DrawerStore`
gains two trait methods with defaults, `add_drawer_with_metadata` and `insert_capture_batch_with_metadata`. The defaults
refuse a named request with `InvalidContent` before any write and otherwise delegate. Implemented on `DrawerStoreCore`; forwarded by
`InMemoryDrawerStore`, `SqliteDrawerStore`, `PostgresDrawerStore` and `Arc<dyn DrawerStore>` (§ DRAWER_STORE_FORWARDING). Rust `Estate::capture` and
`Estate::capture_batch` pass the frame's name through them. Behaviour: the single and batch supersession cascade runs in
one source transaction, all or nothing, with no compensating delete (LOCUSKIT_SPEC 3.92.0, § B-2). Errors:
`DrawerNotFound` (absent named predecessor), `InvalidContent` (lineage mismatch, a refused predecessor state, or a store
without named support). No new error case.

Documentation corrections in the same unreleased version: `Estate.addDrawerCovered(_:now:)` is public through
`public extension Estate`; frame-based Swift `capture` and `captureBatch` retain predecessor/lineage metadata
through `captureDrawerCovered` / `captureDrawer` and `insertPreparedCaptureBatch`, respectively. § 11.5 distinguishes
the atomic source transaction from post-commit coverage in both ports: a coverage error does not roll committed
source writes back. The supported Rust frame construction remains `CaptureFrame::new()` plus field assignment.
Rust capture-write clocks: a fresh single capture seeds from the
call's `now`, a cascade and every batch capture from `filed_at`, so the batch audit log equals one-at-a-time
`add_drawer` calls only when each `now` equals its drawer's `filed_at`. A named predecessor that is an earlier
request of the same batch is a store-level capability of `insert_capture_batch_with_metadata`; `Estate::capture_batch`
mints drawer ids inside the call. Gates: `CascadeRollbackTests.swift`, `cascade_rollback_tests.rs`.

- Front matter: `version` 3.92.0, `date` 2026-10-21.

### 3.91.0 -- 2026-10-20

Both ports. No signature, type, error or wire key moved. Behaviour: `MutationKind.supersede` /
`MutationKind::Supersede` admits a contested drawer (SubstrateLib 2.4.0, R-150 item 1); pending stays refused by the
lifecycle table (LOCUSKIT_SPEC 3.91.0). The `MutationKind` listing names contested among supersede's source states. The `captureBatch` listing and
`insert_capture_batch` contract now name the cascade's predecessor as active or contested; cascade tests
`capture_supersession_cascade_flips_contested_predecessor` and `capture_batch_supersession_cascade_flips_contested_predecessor`
(Swift `MutateMutationKindTests`, Rust `estate_verbs.rs`) pin the capture and batch paths;
`mutate_supersede_from_contested_becomes_superseded_with_one_audit_row` (both ports) pins the supersede edge.

- Front matter: `version` 3.91.0, `date` 2026-10-20.

### 3.90.1 -- 2026-10-20

Both ports. No signature, type, error or wire key moved. Private-document citations removed (R-137); this document named none, so the entry only carries the pair's shared version (LOCUSKIT_SPEC 3.90.1). SPEC and INTERFACE carry one kit version.

- Front matter: `version` 3.90.1, `date` 2026-10-20.

### 3.90.0 -- 2026-10-19

Both ports. No signature, type, error or wire key moved. The bitmap value enums paragraph now names `TunnelLifecycle` as the one operational enum with a fail-closed decode: an undeclared raw (4-7) decodes as `.withdrawn`, not `.active` (LOCUSKIT_SPEC § B-8c, 3.90.0, R-126). SPEC and INTERFACE carry one kit version.

- Bitmap value enums: the neutral-case sentence excepts `TunnelLifecycle`.
- Front matter: `version` 3.90.0, `description` 3.90.0 note.

### 3.88.0 -- 2026-10-19

Both ports. No surface changed: no signature, type, error or wire key moved. The per-axis read-up rule (LOCUSKIT_SPEC § B-8c, 3.88.0) is documented in the SPEC only; the B-8c references here already agree with it. Version and description only.

### 3.87.0 -- 2026-10-19

Both ports. The fact-vector debt and holder reads, the fact-extraction source, and the publication and identity readers agree with the fail-closed typed accessor. No signature change to an existing symbol. SPEC and INTERFACE carry one kit version.

- `factVectorDebtBatch` / `fact_vector_debt_batch` and `countFactVectorDebt` / `count_fact_vector_debt`: owed facts are the declared Cluster A raws (0-3) with bit 14 clear. A fact at an undeclared raw is not owed.
- `retiredFactVectorHolders` / `retired_fact_vector_holders` and `countRetiredFactVectorHolders` / `count_retired_fact_vector_holders`: holders are every fact outside the declared Cluster A raws with bit 14 set, undeclared raws 4-15 included. The page and the count agree.
- `Drawer.isFactExtractionSource` / `is_fact_extraction_source`: a source is a live row at a declared Cluster A raw or at superseded (16).
- `publishExtractedFacts` / `publish_extracted_facts`: a stored fact at an undeclared raw is retired for publication, is not a duplicate match, and is not refreshed.
- `countStatusKGFacts`, `allKGFacts`, `kgFacts(forDrawerID:)`, `kgFacts(subjectEq:sourceDrawerIDEq:)` and `livingSuccessorInLineage`: only declared Cluster A raws count as active. `allKGFactsIncludingRetired` returns every fact, active or retired, undeclared raws included. `kgFacts(subjectEq:sourceDrawerIDEq:)` is Swift-only: the Rust port has no twin that carries a state predicate, so this read has no Rust parity row; the Rust readers of the same rows (`kg_facts_for_drawer`, `all_kg_facts`) carry the same Cluster A membership.

### 3.86.0 -- 2026-10-19

Both ports. No recall filter admits an undeclared adjective raw that the typed accessor would exclude. No schema change and no signature change to an existing symbol. SPEC and INTERFACE carry one kit version.

- `CurrentlyBelieve`, `UsedToBelieve`, `KnewOnceAndErased` and `StateInCluster` admit only the declared state raws of their cluster (0-3, 16-19 and 32); an undeclared state raw matches none of them. `trustAtMost` refuses every undeclared trust raw. The exact `state`, `sensitivity` and `trust` filters match only their declared raws.
- `MutationKind.accept` (S-1 floor): the accept floor is the declared trust raws 3, 4 and 5 (canonical, derived, proposed), cookbook §9.5 and §2.6. Raws 0-2 (captures), 6 (ambient) and 7-63 (undeclared) are refused as `LocusKitError.invalidContent` with `accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)`, and the row is left byte-identical. The store-level S-1 check is SubstrateLib's, and this version does not change it.
- `countStatusDrawers` / `count_status_drawers`: a drawer counts only at sensitivity raw 0 or 16. An undeclared sensitivity raw reads as `.secret` and is not counted.
- Inbound sensitivity ceiling, both ports (`SensitivityFilteredStorage`): an off-tier sensitivity raw is above every ceiling below secret and is refused as above the ceiling; under the secret ceiling it is refused as an unfileable sensitivity. A tombstone keeps a held row of that kind under an elevated ceiling and deletes it under the secret ceiling.

### 3.85.2 -- 2026-10-19

Rust port, test builds only. Test binaries of this crate link the vendored SQLCipher 4.16.0 on SQLite 3.53.1, the engine
the Swift port links. No signature change, no schema change, no API change. SPEC and INTERFACE carry one kit version.

- `Cargo.toml` (dev-dependencies): rusqlite names the `sqlcipher`, `limits` and `modern_sqlite` features, persistence-kit's
  set, and the `sqlcipher` path crate. No `bundled*` feature is named. A `bundled-sqlcipher*` feature anywhere in the build
  makes libsqlite3-sys compile an older engine (SQLCipher 4.5.3 on SQLite 3.39.4) for every crate that links rusqlite.
  Plain `bundled` is overridden by `sqlcipher`.
- `tests/linked_sqlite_engine_tests.rs` (new): asserts `rusqlite::version_number()` is 3.53.1 and `PRAGMA cipher_version`
  starts with 4.16.0.

### 3.85.1 -- 2026-10-19

Both ports. The held re-grade write refuses an undeclared state raw, and `fileable` returns false for one. No schema
change and no signature change to an existing symbol. SPEC and INTERFACE carry one kit version.

- `fact_source_regrade::declared_state` (Rust, crate-private, `pub(crate)`) and `FactSourceRegrade.declaredState` (Swift, internal):
  the `RowState` for the declared state raws 0-3, 16-19 and 32-33, `None` otherwise; bits 0-5 only.
- `fact_source_regrade::write` and the Swift held write: read the written row's state through the helper and refuse
  `None` with the forbidden-combination refusal; nothing is written.
- `access_field_repair::fileable` and `AccessFieldRepair.fileable`: false for an undeclared state raw. The upgrade
  repair counts such a row in `forbidden_combinations` / `forbiddenCombinations` and writes it.

### 3.85.0 -- 2026-10-19

Both ports. An undeclared adjective raw now decodes fail closed on the accessors, not to the neutral case. No signature
change and no schema change. SPEC and INTERFACE carry one kit version.

- `Drawer`, `KGFact`, `Tunnel`, `Proposal`: `state` (bits 0-5) decodes an undeclared raw as `.rejected`; `trust` (bits
  18-23) as `.ambient`; `adjectiveSensitivity` (bits 6-11) as `.secret`. `exportability` (bits 12-17) stays `.private_`.
  The declared raws, `adjectiveSensitivityReadUp` and `from_raw_upward` are unchanged.
- Rust `from_raw` constructors for `State`, `Trust`, `AdjectiveSensitivity` and `AdjectiveExportability` return the same
  cases for an undeclared raw.
- `MutationKind.accept`: the pre-check refuses a row whose raw trust is not a declared `Trust` case (raw 0-6), in both
  ports.
- Recall divergence (not changed by this version): the `BitmapEvaluator` recall filters read the raw bits. For an
  undeclared state raw in 4-15, `CurrentlyBelieve` admits the row while `state` reads `.rejected`. Before 3.85.0
  `state` read it as `.active`, so the two agreed there; 3.85.0 is what splits them. Whether the cluster filters should
  also fail closed for undeclared raws is an open ruling. `Trustworthy` agrees with the trust reading. `trust(_)` and
  `trustAtMost(_)` read the exact or ceiling raw and can differ from it for an undeclared raw (SPEC § B-8c).
- Motivation: review finding F1 (spotlight-parse-defects). The permissive fallback made a corrupt or reserved row read as
  believed, normal and verbatim through the typed accessors. The recall filters were not changed.

### 3.84.0 -- 2026-10-18

Both ports. The inbound wrappers forward the encryption-pending report to their base. Additive: no existing signature
changes. SPEC and INTERFACE carry one kit version.

- Rust `InboundSyncStorage` and `SensitivityFilteredStorage` forward `encryption_pending() -> bool` to their base.
  `SensitivityFilteredStorage` forwards it through its seam.
- Swift `InboundSyncStorage` and `SensitivityFilteredStorage` forward `public var encryptionPending: Bool` (read-only) to
  their base. `SensitivityFilteredStorage` forwards it through its seam.
- The report is a read, not an inbound row: R-7, S-3, the device-local bits and the sensitivity ceiling do not apply to
  it.

### 3.83.0 -- 2026-10-15

Both ports. The inbound wrappers forward the local operations to their base. No signature changes. SPEC and
INTERFACE carry one kit version.

- Rust `InboundSyncStorage` and `SensitivityFilteredStorage` forward `Storage::merge_shard(shard_path, copy_sql)`,
  `with_bulk_writes` and `with_deferred_checkpoints` to their base. A bracket runs under the base's checkpoint policy.
- Swift `InboundSyncStorage` forwards `openExisting(schema:)`, `withBulkWrites` and `withDeferredCheckpoints(walPages:)`
  to its base. Swift `SensitivityFilteredStorage` forwards `openExisting(schema:)` through its seam to the base; its two
  brackets, forwarded to the seam, now reach the base through it. `openExisting` through either wrapper reaches the base instead of throwing
  `featureGated`.

- Over a SQLite base a merge through either wrapper copies the shard's rows. Over a base with no file to attach
  (InMemory) it returns the base's own `StorageError::FeatureGated { feature: "mergeShard" }`.
- The inbound rules (R-7, S-3, device-local bits) and the sensitivity ceiling do not apply to a merge: it copies this
  device's own shard file, not rows a peer sent.
- Swift has no shard merge on the `Storage` protocol: `mergeShard` is a method on `SQLiteStorage` (PersistenceKit). The
  merge forward is Rust only.
- § Inbound sync seam: device-local bits states the Rust forwards (`merge_shard`, both brackets) and the Swift
  `InboundSyncStorage` forwards (`openExisting`, both brackets). § Inbound sensitivity ceiling states the Rust forwards
  and the Swift `SensitivityFilteredStorage` forward (`openExisting`).

### 3.82.0 -- 2026-10-15

Both ports. R-7 at the inbound seam: new constants `InboundSyncStorage.erasedDrawerWriteRefusal` and
`InboundSyncStorage.eraseLedgerNoEstateRefusal` (Rust `inbound_sync::ERASED_DRAWER_WRITE_REFUSAL` and
`ERASE_LEDGER_NO_ESTATE_REFUSAL`). No signature changes. SPEC and INTERFACE carry one kit version.

- New § Inbound sync seam: a drawer erased here: the write refusal, peer erase ledgering, the ledgering of gone rows
  by `deleteSync` / `delete_sync`, the two refusals decided before a write, the missing-ledger rule per backend
  (PostgreSQL fails closed), and the known limits.
- § Inbound sync seam: device-local bits and § Inbound sensitivity ceiling name the R-7 rules the seam applies.
- The `erasure_ledger` table row notes that the seam reads and writes it.

### 3.81.0 -- 2026-10-14

From 3.81.0 LOCUSKIT_SPEC and this interface carry one kit version; this
document moves from 3.76.1 to 3.81.0 to join the specification. Version
numbers before 3.81.0 are not unique across the two documents, nor within
each (two development lines numbered some versions independently), so cite
an earlier change by its date and section name, not by its number.

Re-checked against the code in both ports; no signature changes.

- § 1 Package layout: platforms (macOS 27, iOS 27), products and targets,
  dependency lists from `Package.swift` and `Cargo.toml`, the Swift ↔ Rust
  file mapping where names differ, the Rust `DrawerStore` backends
  (in-memory, SQLite, PostgreSQL over `DrawerStoreCore`), the single Rust
  test executable, and the crate's membership of the root Cargo workspace.
- § 2: `Estate.reanchor` gains `toWing`, `Estate.learn` takes `now` and
  returns the `LearnedReference`, `Estate.tunnelsFromWing` shows
  `includingRestricted`, as the code declares them.
- § 4 Errors: `tunnelNoLongerProposed` / `TunnelNoLongerProposed`, Swift-only
  `EstateError.keychainError`, Rust-only
  `LocusKitError::CanonicalPayloadNeedsUpgrade`, the other public error
  enums; Rust `EstateError` lives in `estate_types.rs`.
- § 5: the `make` entry points, the test targets, and the four shared
  conformance vectors with the suites that read them.
- § 7: line numbers dropped from the concordance (files kept); schema rows
  for `source_catalog`, `nodes`, `erasure_ledger`, the snapshot tables,
  `encoder_models` and `fact_extractor_models`; `FrameFilteredDrawers` has
  three fields and is returned by `getDrawers(ids:matchingFrame:hydrationLevel:)`
  / `get_drawers_matching_frame`; the snapshot types are PersistenceKit's in
  both ports (Rust re-exports them from `merkle_rollup`); test-file names
  corrected.
- § Telemetry: what each port emits, per port; the Rust gaps are listed.
  Test suite counts corrected (Swift 23 tests in eight suites, Rust 19).
- Temporal Read APIs: Rust trait defaults fail loud; Rust suite has 10
  tests. Trace-reward write verbs: Estate forwards, Rust inline tests.
  Anomalous-flag write primitive: the Rust `set_anomalous_flag` (trait,
  backends, `Estate`) is documented.
- ID binding: UUID-text recognition is PersistenceKit's
  `RowKeyDerivation.uuid(fromText:)` / `parse_uuid_text`.
- SPEC sections are cited by name, not number; dangling section numbers
  dropped from the Temporal Read APIs, Trace-reward write verbs, Audit
  markers and Anomalous-flag write primitive headings.
- Front matter: the 3.8.0, 3.25.0 and 3.38.0 summaries corrected; 3.73.0,
  3.74.0, 3.75.0 and 3.81.0 added.
- Review corrections: `LocusKitSchema` declares `version = 23`,
  `supportedUpgradeFloor` and `upgradePath(storedVersion:)`; the
  `EstateError` and `LocusKitError` concordance rows name the one-port cases;
  the Swift metric `ts` is given per site; `LocusKitTests` lists
  IntellectusLib; leftover line-number and section-number cites dropped.

### 3.76.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 3.76.0 -- 2026-10-13

Both ports. `expungeGated` /
`expunge_gated`, Swift `Estate.expunge` / `expungeReturningUnsealedEvent` and Rust `Estate::expunge` take the
caller's exportable-only posture (`exportableOnly: Bool = false` / `exportable_only: bool`, every Rust caller
migrated). `DrawerStore.ExpungeOutcome` gains `skippedNotExportable` / `skipped_not_exportable` (LOCUSKIT_SPEC B-8c).

### 3.75.0 -- 2026-10-13

The rule is stated in LOCUSKIT_SPEC B-8c. `expungeGated` / `expunge_gated` check the target against `sensitivityCeiling` /
`sensitivity_ceiling`, the caller's unlock, inside the tombstone's transaction, with the tier read up; a target above
it is skipped with no error. `DrawerStore.ExpungeOutcome` gains `skippedAboveUnlock` / `skipped_above_unlock`; a
sibling above the unlock is counted there and no longer listed in `refusedSiblingIDs` / `refused_sibling_ids`. Rust
`ExpungeOutcome.event` becomes `Option<AuditEvent>`. New `Drawer.adjectiveSensitivityReadUp` /
`Drawer::adjective_sensitivity_read_up()`. Both ports.

### 3.74.0 -- 2026-10-12

Signatures unchanged. `activeCorpusContentIDs(limit:)` /
`active_corpus_content_ids_limited(limit)` compare the id key ASCII case folded, then by stored bytes, as the
unbounded intake list does, so the bounded read is a prefix of the unbounded one; still IDs only. Both ports.

### 3.73.1 -- 2026-10-12

Combines the entries of two development lines (one to 3.73.0, the other to 3.45.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. The source-mutation observer keeps the first line's session API; the second line's batched-call types and its Rust source batch are not carried: a capture batch is already one source transaction, one session, in both ports (B-1a).

Post-merge fix: the second line's `liveDrawerCount(containerNodeId:)` / `live_drawer_count` matched the container id in one stored spelling; both ports now match either spelling (SPEC § ID binding), and the doc comment says so.

### 3.45.0 -- 2026-10-10

Swift, debug builds only: `DrawerIDMint.withSequentialDrawerIDs(_ body:) async rethrows -> T` runs `body` with the captures its task makes minting the ids `00000000-0000-4000-8000-<12 hex>` counting from 1 (a task-local sequence, so parallel tests never share it); every Swift capture path (single, batch, dataset handle) takes its id from `DrawerIDMint`. Twin of the Rust `drawer_id_mint::set_sequential_drawer_ids` (test-seams only, per thread, 3.44.0). Absent from a release build. Production ids are unchanged: a fresh UUID.

### 3.44.0 -- 2026-10-10

Signatures unchanged. `Estate.activeTunnels(kinds:touching:direction:)` / `Estate::active_tunnels_touching` and their `DrawerStore` twins match each requested id in both UUID spellings, both ports (SPEC 3.41.0 § 5 B-12a). Rust, behind the `test-seams` feature only: `locus_kit::drawer_id_mint::set_sequential_drawer_ids(on: bool)`, which makes the calling thread's captures mint the ids `00000000-0000-4000-8000-<12 hex>` counting from 1 until turned off (GeniusLocusKit's recall golden builds its fixtures under it); absent from a normal build.

### 3.43.0 -- 2026-10-10

Signatures unchanged. Swift `Estate.getDrawers(ids:matchingFrame:hydrationLevel:)` and `Estate.hydrateWithSensitivityCount(ids:matchingFrame:hydrationLevel:)` return rows with `content == ""` at `.bitmapOnly`, also when a content predicate forced the `.full` load, as the Rust twins do (SPEC 3.40.0 § 5 B-12).

### 3.42.0 -- 2026-10-10

Rust `DrawerStore::get_drawers_at(ids, hydration_level)` (fail-loud default, core in `DrawerStoreCore`, forwarded by every store impl) and `Estate::get_drawers_at`: the batched by-id load at a hydration level, twin of Swift `DrawerStore.getDrawers(ids:hydrationLevel:)` / `Estate.getDrawers(ids:hydrationLevel:)` (SPEC 3.39.0 § 5 B-12). `get_drawers_matching_frame` and `hydrate_with_sensitivity_count` keep their signatures and load through it at the frame's level, `Full` under a content predicate.

### 3.41.0 -- 2026-10-10

`Estate.activeTunnels(kinds:touching:direction:)` / `Estate::active_tunnels_touching` and `DrawerStore` twins, both ports, and the new `TunnelReadDirection` (`outgoing` / `incoming` / `both`): the active tunnels of a kind subset touching a drawer list on one side or both, in one batched read, `filedAt` then id order (SPEC 3.38.0 § 5 B-12a). The Rust trait method has a fail-loud default and is forwarded by every store impl. The `#### Estate` listing also names the existing `activeTunnelsTo(drawerId:)`.

### 3.40.0 -- 2026-10-09

Additive, both ports: `Estate.liveDrawerCount(containerNodeId:) -> Int`; Rust `Estate::live_drawer_count(&str) -> Result<usize, LocusKitError>`. See SPEC 3.37.0.

### 3.39.0 -- 2026-10-09

Additive, both ports: `Estate.rollupContainers(forDrawers:) -> [UUID: Date]` and `Estate.rollupContainers(_:)`; Rust `Estate::rollup_containers_for_drawers(&[String]) -> Result<HashMap<Uuid, i64>, _>` and `Estate::rollup_containers(&HashMap<Uuid, i64>)`. See SPEC 3.36.0.

### 3.38.0 -- 2026-10-08

No signature change. `countSpanIndexDebt()`, `countFactVectorDebt()` and `countRetiredFactVectorHolders()` (and Rust twins) now read their partial indices alone on SQLite: each passes its predicate as `StoragePredicate.literal` (PERSISTENCEKIT_INTERFACE 1.28.0). Results are unchanged on every backend.

### 3.37.0 -- 2026-10-08

`LocusKitSchema.indices` / `schema::indices` gain four partial indices: `idx_drawers_span_debt` (`tombstonedAt`, `id`) and `idx_drawers_span_debt_count` (`tombstonedAt`, `operationalBitmap`) `WHERE "tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0`; `idx_kg_facts_vector_debt` (`id`) and `idx_kg_facts_vector_debt_count` (`g_state_cluster`, `operationalBitmap`) `WHERE "g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0`. `spanIndexDebtBatch`, `countSpanIndexDebt`, `factVectorDebtBatch` and `countFactVectorDebt` (and Rust twins) keep their signatures and results. Schema version unchanged (index-only).

### 3.36.0 -- 2026-10-08

`LocusKitSchema.indices` / `schema::indices` gain `idx_kg_facts_vector_holders` (`kg_facts` (`g_state_cluster`, `id`), partial, `WHERE "g_state_cluster" >= 16 AND ("operationalBitmap" & 16384) = 16384`). `retiredFactVectorHolders` / `countRetiredFactVectorHolders` signatures and results are unchanged; their cost on SQLite is the number of holders. Schema version unchanged (index-only).

### 3.73.0 -- 2026-10-07
`ManifestRows.remove` / `manifest_rows::remove` refuse a
`ManifestKey` (`invalidContent` / `InvalidContent`), nothing removed.

### 3.72.0 -- 2026-10-07
Both ports. Added `ManifestRows` (`exists(in:)`, `values(in:matching:)`,
`remove(_:from:)`) and Rust `manifest_rows` (`exists`, `values`, `remove`): manifest rows over a bare `Storage`, empty
without LocusKit's schema. The `Estate` metadata surface notes that user-owned preferences live in GeniusLocusKit's
preferences table. No signature changes to existing symbols.

### 3.71.1 -- 2026-10-07
2. The seam's S-3 check recognises a non-null
`tombstonedAt` as an erase marker as well as a tombstoned state, looks the held drawer up by every spelling of its id,
and skips a row already gone here by either marker. The `InboundSyncStorage` entries no longer say everything but
`insertSync` / `upsertSync` forwards. No signature changes.

### 3.71.0 -- 2026-10-07
Both ports. § Drawer ever-accepted bit 31: the seam's refusal
constant `InboundSyncStorage.everAcceptedEraseRefusal` / `inbound_sync::EVER_ACCEPTED_ERASE_REFUSAL`; the inbound
tombstone and a tombstoned drawer row refuse an ever-accepted drawer; every `operationalBitmap` writer reads inside
its transaction. No signature changes.

### 3.70.1 -- 2026-10-07
Review round 1: `updateTunnelAdjBitmap` / `stamp_tunnel_adjective_bitmap` keep the tunnel's stored tier as a floor.
No signature changes.

### 3.70.0 -- 2026-10-07
Both ports.
- Swift `DrawerStore.addTunnel` returns the tunnel as stored (`@discardableResult`); Swift tunnel capture returns it.
- New `AdjectiveSensitivity.upward(raw:)` / `AdjectiveSensitivity::from_raw_upward`.
- `ExpungeOutcome` gains `scrubbedIDs` / `scrubbed_ids`.
- Behaviour: one stamp-and-check for every tunnel writer (the higher of the caller's tier and the endpoint tiers); the
  expunge reads its lineage in its transaction and refuses a sibling without a UUID id while still erasing the target;
  the Swift orphan seal is one transaction. Other signatures are unchanged.

### 3.69.2 -- 2026-10-07
The front-matter description summarises 3.69.0 and 3.69.1 (correctness review r2 finding 4).

### 3.69.1 -- 2026-10-07
4: `demotion_event` refusals name neither the fact nor a value, and
the entry says why the function is public.

### 3.69.0 -- 2026-10-07
Rust `fact_source_regrade` gains `access_floor_slot`, `demotion_vocabulary`
and `demotion_event`: the source re-grade demotion is admitted by the write gate with its event name and reason.
Public signatures of the re-grade, mutation and inbound surfaces are unchanged.

### 3.68.1 -- 2026-10-07
Review round 1 (security review 1, design review F6b). In both ports the ceiling's tombstone guard reads every matched row. The
INTERFACE now says why `new` takes raw storage.

### 3.68.0 -- 2026-10-07
New § Inbound sensitivity ceiling, both ports:
- Rust gains `locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage` (`new`, `over`, `sync_ceiling`).
- Both ports' `insertSync` / `upsertSync` refuse an undeclared or I-22 `adjectiveBitmap` on every table.

§ Inbound sync seam: a Rust composition passes the ceiling over the seam.

### 3.67.0 -- 2026-10-07
Both ports. ID binding: Swift `LocusID`
(`spellings`, `key`) and `StoragePredicate.idEq` / `idIn`; Rust `locus_kit::id_binding` (`id_spellings`,
`text_id_spellings`, `texts_id_spellings`, `id_key`, `id_eq`, `text_id_eq`, `text_id_in`); the private Rust `uuid_eq`
is gone. `DrawerStore.resolveNodeNames(parentNodeIds:)`, `Estate.resolveNodeNames(parentNodeIds:)` and
`Estate.getDrawers(ids:matchingFrame:hydrationLevel:)` lose `preservePhysicalUUIDSpellings`; name resolution answers
under the caller's spelling in both ports. Both ports treat only an exactly 36-byte hyphenated UUID as a UUID.
Tunnel reads order by `filedAt`, then id. The parameter removal is source-compatible for every caller in the
repository (none passed it), so the bump is minor.

### 3.66.0 -- 2026-10-07
Both ports.
- Rust `pub fn drawer_fingerprint::uuid_text(id: &Uuid) -> String`: the uppercase hyphenated hash text (Swift
  `uuidString`) every Rust `EstateFingerprintFamilies::new` caller and the lineage hash use.
- New `DrawerFingerprintRefresh.backfill(storage:)` / `drawer_fingerprint_refresh::backfill(storage)`.
- `AccessFieldRepair.Counts` / `access_field_repair::Counts` lose `lineageFingerprints` / `lineage_fingerprints`; the
  refresh rewrites those fingerprints.

### 3.65.3 -- 2026-10-07
Review round 4: the `expungeGated` API comment also names the gate's refusal of a corrupt sibling.

### 3.65.2 -- 2026-10-07
Review round 3: the `expungeGated` API comment names ceiling and S-3 refusals of siblings.

### 3.65.1 -- 2026-10-07
Review round 1: `LocusKitVocabulary.everAcceptedSlot` / `vocabulary::ever_accepted_slot()` in the union;
`mutateOperational` / `mutate_operational` keep a held bit 31.

### 3.65.0 -- 2026-10-07
Both ports. § Drawer ever-accepted bit 31 and the S-3 expunge
refusal: `everAccepted` / `EVER_ACCEPTED`, `wasEverAccepted` / `was_ever_accepted`, the refusal reason constant, and
`expungeGated` / `expunge_gated` refusing a drawer that was ever accepted (target: `disciplineViolation`; sibling:
refused).

### 3.64.1 -- 2026-10-07
Review round 1. Swift `LocusInventorySnapshotInterpreter` and Rust `inventory_snapshot_decode::decode_drawer_row`
decode an empty lineage to the drawer's row key (Rust refused it, Swift drew a random UUID). Rust
`EstateVerbs::capture_tunnel` returns `LocusKitError::TunnelNotFound` when the store filed the tunnel and cannot read
it back. No signature change.

### 3.64.0 -- 2026-10-07
Both ports.
- Removed `readable_tunnel_adjective` / Swift internal `readableTunnelAdjective`; the tunnel seam calls
  `readable_adjective` / `readableAdjective`, which applies I-22.
- `AccessFieldRepair.declared(_:)` / `declared(bits)` lose the `i22` parameter. `Counts` gains `forbiddenCombinations` /
  `forbidden_combinations` and `lineageFingerprints` / `lineage_fingerprints`. New `fileable`.
- `addTunnel` / `add_tunnel`, `updateTunnelAdjBitmap` / `stamp_tunnel_adjective_bitmap` refuse an unfileable bitmap;
  Rust `add_tunnel` stamps the endpoint tier, and `capture_tunnel` returns the tunnel as filed.
- `drawerFromRow` / `drawer_from_row`: an empty lineage decodes to the row key.
- Rust `expunge_gated` and `reanchor_gated` read inside their transaction (no signature change).

### 3.63.0 -- 2026-10-07
Both ports. § Source re-grade: `LaxRepair` gains `trail_cleared`
and `trail_cleared_fields`, Swift `LaxFactRegrade.Counts` gains `trailCleared` and `trailClearedFields` (defaulted
init); new Rust `TRAIL_CLEARED_NOTE_PREFIX`, `trail_cleared_fields`, `trail_cleared_note` and Swift internal twins;
`LaxFactRegrade.reDerivedFloor` also returns the cleared fields.

### 3.62.1 -- 2026-10-07
Review round 1 (correctness review). `MutationKind.contest` lists accepted among its source states. No signature changes.

### 3.62.0 -- 2026-10-07
§ Source re-grade: the fact demotion passes the lifecycle table check.
Rust `demoted(adjective, operational, provenance) -> Result<i64, RowStateError>` (was `demoted(adjective) -> i64`);
Swift internal `FactSourceRegrade.demoted(_:operational:provenance:) throws`. No other signature changes. Behaviour:
the gate admits accepted to contested, superseded, withdrawn and decayed (LOCUSKIT_SPEC 3.64.0), so Estate contest,
supersede and withdraw, `withdrawKGFact` / `withdraw_kg_fact` and a decay through `mutateState` admit an accepted row.

### 3.61.0 -- 2026-10-07
ID binding: `TypedValue.idText(_:)`, public, in LocusKit. Every Swift
LocusKit id bind goes through it. Open exception: ConvergenceKit's sync row identity (LOCUSKIT_SPEC § ID binding).

### 3.60.4 -- 2026-10-07
Review round 4 (security review r4 finding 1). § Source re-grade: `SYNTHETIC_AUDIT_VERBS` / Swift `syntheticAuditVerbs`; an
event is skipped only when its actor and verb both match.

### 3.60.3 -- 2026-10-07
Review round 3 (security review r3 finding). § Source re-grade: `SYNTHETIC_AUDIT_ACTORS` / Swift `syntheticAuditActors`;
`source_access_at` skips those events.

### 3.60.2 -- 2026-10-07
Review round 2 (design review K1-K2, correctness review FAIL 2-3). § Source re-grade: `source_access_at` reads a first event after the
filing only when it has no before-bitmap; `FLOOR_READ_TODAY_NOTE` reads "; floor read against the source today: the
source's audit trail does not give its access at filing"; `LaxRepair.fell_back` names that cause.

### 3.60.1 -- 2026-10-07
Review round 1 (security review findings 1-3, design review C1-C3). § Source re-grade: `source_access_at` gains `today` and returns
`None` unless the trail replays to the row; with no event at or before the filing it reads the first event; new
`FLOOR_READ_TODAY_NOTE` / Swift `floorReadTodayNote`; Swift `sourceAccess(at:trail:today:)`; `filedMillis` reads
through `EpochMillis.from` and accepts an integer.

### 3.60.0 -- 2026-10-07
Both ports. § Source re-grade: `backfill_lax` returns
`LaxRepair { regraded, fell_back }` and Swift `LaxFactRegrade.backfill` returns `LaxFactRegrade.Counts { regraded,
fellBack }`; new Rust `source_access_at` and Swift internal `FactSourceRegrade.sourceAccess(at:trail:)` and
`LaxFactRegrade.filedMillis`; `LaxFactRegrade.reDerivedFloor` takes the source's trail. An unrecorded or whole floor
is read against the source's access at the fact's `filedAt`, falling back to the source today.

### 3.59.2 -- 2026-10-07
Review round 2 (correctness review FAIL and finding 1). `AccessFieldRepair.reason` / `access_field_repair::reason`; a drawer row
that does not decode is still repaired. The front-matter description lists 3.59.1 and 3.59.2.

### 3.59.1 -- 2026-10-07
Review round 1 (correctness review FAIL 1 and findings 3, 10). `AccessFieldRepair.declared` / `declared` take `i22`; the repair
refreshes a repaired drawer's fingerprint; the front-matter description lists 3.59.0.

### 3.59.0 -- 2026-10-07
Both ports. `addKGFact` / `add_kg_fact`
refuse an undeclared access value or I-22 with `invalidContent` / `InvalidContent`. § Source re-grade:
`TRUST_VALUES`, `TUNNEL_GOVERNED_COLUMNS`, `readable_tunnel_adjective`, `undeclared_access`, `unfileable_access`;
`readable_adjective` refuses a trust above 6; `refuse_case_variant_columns` covers tunnels; Swift twins. New public
`AccessFieldRepair` / `locus_kit::access_field_repair`, the upgrade's access-field repair.

### 3.58.0 -- 2026-10-07
`ContainerFingerprintStore` `orIn` / `andInOperational` (Rust `or_in` / `and_in_operational`): each row update is one
storage transaction (SPEC B-7b); no signature changes.

### 3.57.2 -- 2026-10-07
Review round 3 (correctness review finding 1). § Source re-grade: `recording_floor` sets bit 36 (since 3.57.1).

### 3.57.1 -- 2026-10-07
Review round 1 (design review C1-C2, security review F1, correctness review FAIL 1 and finding 5). KGFact `accessFloorPerFieldMask` /
`ACCESS_FLOOR_PER_FIELD_FLAG` (bit 36) and the mask's bits 17-36; Rust `apply` gains `landing`; `Outcome::summary`;
`without_trust`; the held-row upsert is raised to the held source's access; `backfill_lax` re-derives a whole floor
once and gives a demoted fact with no floor its whole access.

### 3.57.0 -- 2026-10-07
Both ports. § Source re-grade: Rust
`floor(operational, adjective, source)` gains `source`; new `LAXEST_ACCESS`, `stricter_fields`, `readable_floor`,
`floor_held`, `floor_recorded_reason`; `Outcome` gains `held_up`; the seam's new-row floor joins the sender's floor and
refuses a sent floor that is not a tier or is I-22; `backfill_lax` re-derives floors recorded whole;
`stored_access_agrees` no longer accepts a floor trust of raw 0. Swift twins (internal) listed. § Fact review: the
floor accessors return a per-field floor.

### 3.56.1 -- 2026-10-07
Review round 2 (correctness review FAIL 2). § Drawer vault-class bit 30, Grow-only: `mutateOperational` sets bit 30 on a stored row
the vault-import rule matches, and the consolidation floor reads vault-sourced.

### 3.56.0 -- 2026-10-07
Both ports. New § The vault-import rule
(`VaultImportRule`, `Drawer.matchesVaultImportRule`; Rust `vault_import_rule`, `Drawer::matches_vault_import_rule`).
§ Inbound sync seam: the seam sets bit 30 on a drawer the rule matches, incoming or as stored. `isVaultSourced` /
`is_vault_sourced`; the derived-drawer floor and `mutateOperational` / `mutate_operational` read it. § Drawer vault-class bit 30: Swift
`hasFeatureFlag` is a raw AND, as Rust's.

### 3.55.2 -- 2026-10-07
Review round 3 (correctness review). § Source re-grade: a held row with no recorded floor records its held access as the floor on the
first upsert that sends an adjective, and the sent access is raised to it.

### 3.55.1 -- 2026-10-07
Review round 1 (security review, correctness review). § Source re-grade: `readable_adjective` / `readableAdjective` refuse a secret and
public adjective (I-22); Rust `without_i22` and Swift `withoutI22`, applied by the floor helpers.

### 3.55.0 -- 2026-10-07
O4 A and O5 A. § Source re-grade: a re-grade raises each field
to the fact's filed-access floor; the seam records an arriving fact's floor; Rust `floor`, `recording_floor`,
`backfill_lax`, `lax_upgrade_node_id`, `lax_upgrade_clock`, Swift internal twins and public `LaxFactRegrade`;
`stored_access_agrees` / `KGFact.storedAccessAgrees` gain the floor. § Fact review: KGFact `accessFloorRecordedMask`
/ `ACCESS_FLOOR_RECORDED_FLAG`, `accessFloorShift`, `accessFloorMask`, `accessFloor` / `access_floor`.

### 3.54.1 -- 2026-10-07
Review round 1 (design review, security review). § Drawer vault-class bit 30: gated operational writes keep a held bit 30;
consolidation and fold-in refuse a vague drawer that lacks an input's bit 30; the `hasFeatureFlag` port difference is
recorded.

### 3.54.0 -- 2026-10-07
Both ports. New § Drawer vault-class bit 30:
`DrawerFeatureFlags.isVaultClass` / `IS_VAULT_CLASS`, `captureMask` / `CAPTURE_MASK`, `Drawer.isVaultClass` /
`is_vault_class()`, `Drawer.captureFeatureFlags` / `capture_feature_flags()`, and the `vault_class` vocabulary slot.
`CaptureFrame.featureFlags` is kept through the capture mask. Additive.

### 3.53.2 -- 2026-10-07
Review round 2 (security review). § Source re-grade: Rust `GOVERNED_COLUMNS` and `refuse_case_variant_columns`, Swift twins;
the inbound seam refuses a governed column sent under another letter case; `stricter` keeps the higher trust raw
uncapped.

### 3.35.0 -- 2026-10-07

`DrawerStore.drawers(carryingLineages:)` / `DrawerStore::drawers_carrying_lineages` (with
`Estate` forwards): the hydrated rows of the asked lineages, of any state, by indexed
bounded lookup; `Estate::kg_facts_for_drawer` (Rust) forwards the per-drawer active fact
read. Both ports.

### 3.34.0 -- 2026-10-07

`DrawerStore.occupiedLineageIDs(among:)` / `DrawerStore::occupied_lineage_ids` (with
`Estate` forwards) and `LineageOccupancy`, both ports: an indexed, bounded lookup of only
the asked lineages in place of an estate scan. A lineage is occupied when any row of any
kind carries it.
See the Rust `DrawerStore` note above.

### 3.53.1 -- 2026-10-06
Review round 1 (security review). § Source re-grade: Rust `stricter` and Swift `FactSourceRegrade.stricter`; a demoted
accepted fact takes the stricter of each access field, never the source's whole triple; `normalized_arrival` refuses a
non-text `id` or `sourceDrawerID` with `TypeMismatch`.

### 3.53.0 -- 2026-10-06
Both ports. § Source re-grade: a tightening contests the
accepted facts it reaches (`contestFromSourceRegrade` event), locally and at the inbound seam; new Swift public
`AcceptedFactRegrade` (`actor`, `backfill(storage:now:)`); Rust `DEMOTION_VERB`, `UPGRADE_ACTOR`, `is_accepted`,
`tightens`, `demoted`, `ArrivalDemotion`, `append_arrival_demotion`, `Outcome`, `demotion_reason`,
`backfill_accepted`, `upgrade_node_id`, `upgrade_clock`; `covered_facts` gains `including_accepted`, `apply` gains
`prior_source` and returns `Outcome`, `normalized_arrival` returns the demotion. `KGFact.storedAccessAgrees` /
`stored_access_agrees` accept a contested stored state against an accepted artifact.

### 3.52.1 -- 2026-10-06

Review round 1: the `MutationKind` comment says a correction re-grades when it changes its field.

### 3.52.0 -- 2026-10-06

§ Source re-grade: `triggers` fires on
any access field (bits 6-23), so `correctExportability` re-grades, locally and at the inbound seam; an identical
`correctExportability` on an active drawer is a no-op; `readable_adjective` / `readableAdjective` refuse a
sensitivity raw between the tiers (`ConstraintViolation`). Rust `TRIGGER_FIELDS` removed; `SENSITIVITY_TIERS` added
(Swift `sensitivityTiers`, internal).

### 3.51.0 -- 2026-10-06
Both ports. `KGFact.isJudgedByJev` / `is_judged_by_jev` over operational
bit 16 with its bit and mask constants; the extraction axes mask includes bit 16.

### 3.50.1 -- 2026-10-06

Compositions pass
`SensitivityFilteredStorage` to every engine (security amendment 1); `InboundSyncStorage` carries the rules beneath it.

### 3.50.0 -- 2026-10-06

Swift gains the public
`InboundSyncStorage(wrapping:)`, which carries LocusKit's inbound rules; `SensitivityFilteredStorage` is built over
it. Rust `DrawerStore` wrappers forward every defaulted method (§ DrawerStore forwarding).

### 3.49.1 -- 2026-10-06

`KGFact.storedAccessAgrees` described by its rule; a
non-canonical stored sensitivity agrees only as the artifact's own raw.

### 3.49.0 -- 2026-10-06

§ Source re-grade: Rust `sensitivity_rank`, `is_public`, `apply`
takes `merge`; `KGFact.storedAccessAgrees` accepts the held triple or a row at least as strict as the artifact.

### 3.48.0 -- 2026-10-06

§ Source re-grade: public `KGFact.storedAccessAgrees`; Rust
`arrived`, `stored_access_agrees`; arrival takes the stricter access; the write text names bits 6-23 and the
active, pending and contested scope.

### 3.47.0 -- 2026-10-06

§ Source re-grade: Rust `ACCESS_MASK`, `covers`,
`readable_adjective`, `normalized_arrival`; the no-op is for active drawers; the seams re-grade unheld drawers, file
arriving facts under their held source's access and refuse an unreadable `adjectiveBitmap`.

### 3.46.0 -- 2026-10-06

§ Source re-grade: `mutateAdjective` / `mutate_adjective` re-grade a
source's facts on a sensitivity or trust change; identical `correctSensitivity` / `correctTrust` are no-ops; the
inbound seams apply a peer's re-grade; Rust `locus_kit::fact_source_regrade`.

### 3.45.0 -- 2026-10-06

§ Peer-result settlement: `markFactExtractionSettled` /
`mark_fact_extraction_settled`, both ports and `Estate`; the Rust `Arc<dyn DrawerStore>` impl forwards both marks
and the rejected count.

### 3.44.0 -- 2026-10-06

§ Inbound sync seam: Rust `locus_kit::inbound_sync` (`DRAWER_MASK`,
`device_local_bits`, `InboundSyncStorage`); Swift `SensitivityFilteredStorage` applies the same rule to drawer bits
27-29 and kg_facts bit 14 and refuses an unreadable kg_facts bitmap.

### 3.43.1 -- 2026-10-06

The `mark_recall_traces_used` row says the TEXT
comparison is SQLite's. No signature changes.

### 3.43.0 -- 2026-10-06

The Rust `Estate` recall-trace verbs store and compare
every time in the millisecond form and refuse text that is not RFC 3339 with `InvalidContent` (SPEC I-7). The
Rust `DrawerStore::mark_recall_traces_used` row now states the `&str` bounds the trait always took.

### 3.42.0 -- 2026-10-06

The Rust `pub fn tunnel_review_ledger::iso8601_seconds` and
`iso8601_from_millis` are removed. Ledger times are written through PersistenceKit's public
`persistence_kit::timestamp::format_iso8601_whole_seconds` (LOCUSKIT_SPEC I-7). `TunnelReviewLedger` itself is
unchanged.

### 3.32.0 -- 2026-10-06

Rust `DrawerStore::get_drawers` (batch by-id load, one `IN` query per 900 ids in `DrawerStoreCore`, forwarded by every wrapper); `Estate::get_drawers` uses it instead of one `get_drawer` per id, same rows in the same order.

### 3.31.0 -- 2026-10-06

Source-mutation observer: `DrawerSourceMutationObserver` / `SourceMutationObserver` take the list of a transaction's changes (`DrawerSourceMutation` / `SourceMutation`) instead of one `(before, after)` pair per row; Rust `DrawerStore::source_batch` is added and `Estate::capture_batch` uses it.

### 3.41.0 -- 2026-10-05

`KGSourceAttributionProof.validatesFact`
documented with its receiver definition (GENIUSLOCUSKIT_SPEC 4.69.0, 2026-10-05) and the internal
`groundingTokens`; no signature change.

### 3.40.1 -- 2026-10-05

`Estate::set_ssc_facts_in` is
withdrawn before release; the GLK batch import writes each drawer's facts with
`set_ssc_facts`, as Swift does.

### 3.40.0 -- 2026-10-05

PERSISTENCEKIT_SPEC B-2a: every block writes through its own handle. Rust `Estate::set_ssc_facts_in(rows, drawer_id,
facts)`: `set_ssc_facts` through a caller's block row store. The Rust encoder
and fact-extractor model stores' multi-write units are `Storage::transaction`
blocks (the bracket API is gone). Swift `SensitivityFilteredStorage.transaction`
hands its block the ceiling filter over the transaction's own row store, so an
inbound sync write inside a block is gated like one through `rowStore`.

### 3.39.0 -- 2026-10-05

§ Batch writes:
the Rust `DrawerStore` trait carries one batch method, `insert_capture_batch`,
one source transaction in input order, all-or-nothing on every backend. It
replaces `find_active_predecessor` (now inherent), `insert_fresh_batch` and
`insert_superseding_batch`. Swift `insertCaptureBatch` replaces `insertFreshBatch`
and `insertSupersedingBatch`, and `findActivePredecessor` is private. A fresh
batch drawer's gate refusal now reads `capture rejected by gate: …` in both
ports. `captureBatch` comment updated.

### 3.38.1 -- 2026-10-05

§ Batch writes: the
non-empty field checks and the in-transaction no-predecessor re-check of
`insert_fresh_batch`; the predecessor-gone capture seeds from `filed_at`;
`capture_batch` routes in-batch lineages to the superseding group.

### 3.38.0 -- 2026-10-05

Rust `DrawerStore` gains
`find_active_predecessor`, `insert_fresh_batch` and `insert_superseding_batch`
(§ Batch writes); Swift `DrawerStore` gains the internal
`insertSupersedingBatch`. `captureBatch` / `capture_batch`: every frame
validated before any write, fresh drawers in one transaction, superseding
drawers in a second.

### 3.37.1 -- 2026-10-05

§ Source-mutation observer:
`finish` at most once per session, a fresh session per attempt of the
transaction closure, a nested source transaction gets its own session.

### 3.37.0 -- 2026-10-05

Both ports. The source-mutation observer is a
session factory: Swift `DrawerSourceMutationObserver` becomes a protocol with
`makeSession()`, and `DrawerSourceMutationSession` (`observe`, `finish`) is new;
Rust `SourceMutationObserver` becomes a trait with `session()`, and
`SourceMutationSession` is new. The install and has-observer accessors take and
report the new types. The per-row closure type is gone.

### 3.36.0 -- 2026-10-05

Both ports. Added `inheritStoredFactIdentities` /
`inherit_stored_fact_identities`, `refreshTransferredFacts` /
`refresh_transferred_facts`, `FactDerivationPublicationContext.canonicalValues` /
`canonical_values` and `KGFact.extractionAxesMask` / `EXTRACTION_AXES_MASK`.
Publication refreshes a stored machine fact naming the same claim in place (§
Publication transaction interface). The Rust context drops `Eq` (canonical values
carry `f64`); `PartialEq` stays.

### 3.35.0 -- 2026-10-02

Combines the entries of two development lines (one to 3.34.0, the other to 3.30.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 3.34.0 -- 2026-10-02

`encodedPayload` / `encoded_payload` refuse a template payload
confidence or finder confidence outside [0, 1], and `decodePayload` /
`decode_payload` return nil / `None` for one; `values` matches rows by the exact
stored `fact_id` text. Signatures unchanged; both ports.

### 3.33.0 -- 2026-10-01

Combines the entries of two development lines (one to 3.32.0, the other to 3.28.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 3.32.0 -- 2026-10-01

`identityColumnsMatch` / `identity_columns_match` also compare the temporal
precision column, and Swift compares by bytes as Rust does. The signatures are unchanged.

### 3.31.0 -- 2026-10-01

Canonical payload bytes. These change unreleased
3.30.0 surface:
- `decodePayload(_:)` / `decode_payload(bytes)` take no fact id and return an
  optional; they no longer throw.
- New: `earlierRustPayloadValue(_:)` / `earlier_rust_payload_value`,
  `identityColumnsMatch(_:_:)` / `identity_columns_match`, and
  `maximumPayloadNesting` / `MAXIMUM_PAYLOAD_NESTING`.
- The upgrade error is `FactQueryError.unconvertedCanonicalPayload` (a static
  value) / `LocusKitError::unconverted_canonical_payload()`, with fixed text
  and no fact id.
- `values` raises it only for a convertible earlier-encoding row with matching
  columns.
- Rust `KGFactCanonicalValue.payload_version` is `i64`. Every canonical-payload
  integer decodes as Swift's `Int` does, and a proof keeps only its fields.

### 3.30.0 -- 2026-10-01

Canonical payload bytes. New: Swift
`FactCanonicalValueStore.encodedPayload(_:)`, `decodePayload(_:factID:)`,
`FactQueryError.canonicalPayloadNeedsUpgrade(String)` and
`unconvertedCanonicalPayload(factID:)`. Rust gains
`FactCanonicalValueStore::encoded_payload`, `decode_payload`,
`LocusKitError::CanonicalPayloadNeedsUpgrade(String)`,
`LocusKitError::unconverted_canonical_payload` and serde for
`KGAssertionKind`. Changed (Rust): `KGFactCanonicalValue` serializes Swift's
Codable form; `assertion_kind` is `KGAssertionKind` (was `String`); the
string vocabulary fields decode only Swift's raw values; `values` returns
`LocusKitError` (was `StorageError`). The table rows for
`KGFactTemplatePayload` and `KGFactTemporalPrecision` now list every field and
case the code has.

### 3.29.0 -- 2026-10-01

`KGFact.normalizedAdjectiveBitmap(forSource:) -> Int64` / Rust
`KGFact::normalized_adjective_bitmap(adjective_bitmap: i64) -> i64` added:
the adjective rule of `normalizedForSource` on its own.

### 3.28.0 -- 2026-10-01

Swift `FactDerivationSourceGuard` gains `provenance: Int64` (and the matching
`init` parameter), filled by `publishExtractedFacts` from the drawer row inside
the publication transaction. Parity with the Rust guard's `provenance` field.
Swift `KGFact.normalizedForSource(adjectiveBitmap:provenance:)`
added, the twin of Rust `KGFact::normalized_for_source`.

### 3.27.0 -- 2026-10-01

Combines the entries of two development lines (one to 3.25.0, the other to 3.26.0). The two lines numbered some versions independently, so a version number can appear twice below.

The `isProvisional` listing names bit 14 as `factVectorsIndexed`. `KGFact.reviewBitsMask` / `REVIEW_BITS_MASK` added: the accept audit row's operational snapshots carry only the fact review bits. `FactQuery.eventAfter` / `eventBefore` (Rust `event_after` / `event_before`) added: an inclusive event-time window applied before paging.

### 3.25.0 — 2026-09-30

Fact review (contract 2.0.0 C17): `KGFact.isProvisional` / `is_provisional`
with its bit constants; `acceptKGFact` / `accept_kg_fact` (and Rust
`Estate::accept_kg_fact`); `KGFactReviewState` and `FactQuery.reviewState` /
`review_state`; `KGFactTemplatePayload.confidence` / `finderConfidence`
(`finder_confidence`). Rust structs carrying the payload drop `Eq`.

### 3.24.0 — 2026-09-30

Fact-extraction source rule: Swift `Drawer.isFactExtractionSource` and the new
Rust `Drawer::is_fact_extraction_source` are documented. The Rust store's
debt, publication and rejection guards admit superseded sources as Swift's
do; the rejected-source settlement text names the rule.


### 3.30.0 -- 2026-10-02

`KGFactStatusCounts` loses `activeExportable` / `active_exportable`; `active` is the status's fact count in both ports (SPEC 3.28.0).

### 3.29.0 -- 2026-10-02

Adds `DrawerStatusCounts`, `KGFactStatusCounts`, `countStatusDrawers()` / `count_status_drawers()` and `countStatusKGFacts()` / `count_status_kg_facts()` on the store and the estate, both ports (§ Status counts; SPEC 3.27.0 § STATUS_COUNTS).

### 3.28.0 -- 2026-09-30

`Estate.activeTunnelsFrom(drawerIds:)` / `Estate::active_tunnels_from_sources`: the active tunnels of every named source in one read (Swift: one query per 128 sources, grouped by source; Rust: one `In` query, `filed_at` order), so the unionBest graph lane reads its anchors' edges in one call instead of one round trip per anchor (Swift) or the whole tunnel table per recall (Rust). Measured before the change: the per-anchor round trips were 42% of one search on a 13,817-session estate.

### 3.27.0 -- 2026-09-29

`Estate.drawersIn(wing:)` / `Estate::drawers_in_wing(wing)`: every live drawer under a wing (rooms and chests) in one indexed query, the store's `drawersIn(wing:)` / `drawers_in_wing` lifted to the estate beside the room-scoped wrapper. GeniusLocusKit's wing lexicon cohort reads a wing through it (GENIUSLOCUSKIT SPEC 4.35.0).

### 3.26.0 -- 2026-09-28

Combines the event-time line's entries (to 3.25.0) with the derived-signals line's entries (to 3.23.3). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 3.25.0 (2026-09-28)

- Schema v23: `version` / `SCHEMA_VERSION` = 23; `upgradePath` /
  `upgrade_path` accepts 10, 19, 20, 21 and 22; `eventTimeRepairSQL` /
  `EVENT_TIME_REPAIR_SQL`; `idx_drawers_eventTime` in the declared index list.
  `drawerFromRow` / `drawer_from_row` and the inventory-snapshot decoders
  require `eventTime` (a missing value is `corruptStoredValue` /
  `CorruptStoredValue`, never a substitute).

### 3.24.0 (2026-09-28)

- `Ordering.byEventTimeDesc` / `.byEventTimeAsc` (Rust `ByEventTimeDesc` /
  `ByEventTimeAsc`) replace the capture-time cases; the frame default is
  `byEventTimeDesc`. `DrawerStore.allDrawers` and the `drawersIn` reads
  order by event time. Both ports.

### 3.23.0 (2026-09-28)

- Rust `InventorySnapshotDrawer.event_time: i64` decoded from the snapshot's
  `eventTime` column (creation time when the column is empty, as the Swift
  decode already did), so the memory-list projection carries it in both
  ports.

### 3.22.0 (2026-09-28)

- `KGFact.factVectorsIndexedFlag` / `FACT_VECTORS_INDEXED_FLAG` (operational
  bit 14) and `isFactVectorsIndexed` / `is_fact_vectors_indexed`.
- `DrawerStore` and `Estate`: `setFactVectorsIndexed(factID:indexed:)`,
  `factVectorDebtBatch(limit:afterFactID:)`, `countFactVectorDebt()`,
  `retiredFactVectorHolders(limit:afterFactID:)` (paged by id, like the debt
  batch, so the span-encode duty's retired-fact sweep can read after a
  cursor), `countRetiredFactVectorHolders()`, with Rust twins. Inserts mask bit 14; `withdrawKGFact` / `withdraw_kg_fact` and
  `publishExtractedFacts` / `publish_extracted_facts` set it on every fact
  they retire; `EncoderModelStore.activate` clears it on active facts.
  `SensitivityFilteredStorage` (Swift) writes an inbound synced `kg_facts`
  row with bit 14 clear when the row is active and set when it is retired
  (Cluster B or C), so a retired fact this device indexed is swept. See LOCUSKIT_SPEC § FACT_VECTORS_BIT (3.20.0). Both
  ports.

### 3.23.3 -- 2026-09-28

Combines the entries of two development lines (one to 3.21.0, the other to 3.23.2). The two lines numbered some versions independently, so a version number can appear twice below.

### 3.21.0 (2026-09-27)

- `Filter.idIn(Set<String>)` / `Filter::IdIn(Vec<String>)`: rows whose drawer
  id is in the set, compared case-insensitively. A chain naming it loads its
  candidates by id (LOCUSKIT_SPEC B-11b) instead of the bounded scan; both
  ports. `BitmapEvaluator.idScope(_:)` / `id_scope` reads the set a chain
  names (top level or inside an `all`).


### 3.23.2 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 3.23.1 — 2026-09-28

`KGFactTemplatePayload` listed with its optional `bit`; `recordTemplateBits`
merges into the recorded table and refuses a moved template or a reused bit.

### 3.23.0 — 2026-09-28

Schema v22 (ADR-037). `KGFact.templateBitmap` / `template_bitmap` with
`templateBits` and `templateBitmap(forBits:)`, `KGFactExtractionMetadata`
`templateBitmap`, the any-of `FactQuery.templateMask` / `template_mask`, and
`FactExtractorModelStore.recordTemplateBits` / `recordedTemplateBits` over the
registry `ext` column. The schema version statements now read 22 and the
ladder has four hops.

### 3.22.0 — 2026-09-23

Canonical query, source-history and coverage contracts. Existing APIs preserved.


### 3.20.0 (2026-09-22)

- No public surface change. `recall` loads a wing-scoped chain's candidates
  through `drawersIn(wing:)` / `drawers_in_wing` (and the wing-room read when
  a room is named), uncapped, before evaluating the chain; see LOCUSKIT_SPEC
  B-11a. Internal reader: `BitmapEvaluator.wingScope(_:)` / `wing_scope`.

### 3.19.0 (2026-09-19)

- Subject refusals: `DrawerStore.subjectRefusedMarker(for:)` ↔
  `subject_refused_marker`; `countSubjectDebt(includingPipelines:refusedBy:)`
  ↔ `count_subject_debt_for_producer`; `subjectDebtBatch(limit:includingPipelines:refusedBy:)`
  ↔ `subject_debt_batch_for_producer`; `countSubjectRefused(pipelineVersion:)`
  ↔ `count_subject_refused`; `markSubjectRefused(drawerId:pipelineVersion:reason:at:changedBy:)`
  ↔ `mark_subject_refused` (estate pass-through without `changedBy`, the
  manifest owner as actor). The tier-aware forms without `refusedBy` are
  unchanged.

### 3.18.0 (2026-09-18)

- Merkle per chest (ADR-027 D1): `computeChestMerkleRoot`, the room root as a
  fold over chest roots, `rollupMerkleRoots(containerNodeId:now:)`; Rust
  `compute_chest_merkle_root`, `rollup_merkle_roots(container_node_id, now)`.

### 3.17.0 (2026-09-18)

- `Estate.containers(in:room:)` and `Estate.drawersIn(containerNodeId:)`
  (Rust `containers_in`, `drawers_in_container`): the per-container reads
  the GeniusLocusKit anomaly sweep and re-bin duty run on; `DrawerStore.drawersIn(parentNodeId:)`.

### 3.16.0 (2026-09-18)

- Chests landed in LocusKit, both ports: `Estate.chests(in:room:)`,
  `Estate.rebinRoom(wing:room:now:)`, `Estate.chestRebinVerb`, `ChestRange`
  as built (chest node id, `MortonKey` low key, count); `NodeStore` chest
  surface (`chestDepth`, `findNode`, `activeChests`, `roomNode(forParent:)`,
  `placementParent`, `chestId`, `createChest`); `MortonKey.hex` /
  `init?(hex:)`; placement at capture, batch capture, dataset capture and
  reanchor; every room-meaning read resolves through the chest. LocusKit
  depends on EngramLib.

### 3.15.1 (2026-09-18)

- `ChestPlacement.key` is fed the drawer's content fingerprint
  (`ContentFingerprint`, SubstrateML), never the stored structural one.

### 3.15.0 (2026-09-18)

- Chests (ADR-026, spec § 12): `Drawer.parentNodeId` is the chest node; `Estate.chests(in:room:)`, `Estate.rebinRoom(wing:room:now:)`, `ChestPlacement.key(fingerprint:)`, `ChestRange`; `NodeStore` admits depth 3. `drawersIn(wing:room:)` returns the room's subtree. Rust twins named beside each.


### 3.14.0 (2026-09-17)

Rust `AtomicConflictProposalRequest` gains `pair_key` and
`AtomicConflictProposalOutcome` gains `Stale`, closing the parity gap with the
Swift filer: the Rust filer now answers `Stale` (nothing written) under the
same guards in the same order instead of aborting the transaction with an
error. The section above documents the filer in both ports.

### 3.13.0 (2026-09-16)

Additive: `markFactExtractionRejected` / `mark_fact_extraction_rejected`, `countFactExtractionRejected` / `count_fact_extraction_rejected`, `DrawerFeatureFlags.factsRejected` / `FACTS_REJECTED` (bit 29) and the `areFactsRejected` / `are_facts_rejected` accessor. Both ports.

### 3.11.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 3.10.0 -- 2026-09-14

Rust twin of the recall-rating surface documented: `RecallRating`
(`drawer_id`, `rating`, `contests`, `updated_at` ISO8601 TEXT),
`RECALL_RATINGS_TABLE`, `recall_ratings_schema()` (kit id `GLKRecallRatings`
version 1), and the `DrawerStore` / `Estate` pair `upsert_recall_ratings` /
`recall_ratings` implemented by the SQLite, PostgreSQL and InMemory stores.
Concordance row added.

### 3.9.0 -- 2026-09-14

Added `RecallRating` (drawerID, rating, contests, updatedAt) and the store/estate
pair `upsertRecallRatings(_:)` (one insert-or-replace per row keyed on `drawer_id`,
`updated_at` as ISO8601 TEXT) and `recallRatings(ids:)` (keyed result; ids without a
row are absent) over the `recall_ratings` table introduced by estate format 1.9.

### 3.6.0 -- 2026-09-13

Added the counted endpoint hydration API and admitted-rows-only result contract
for ranked topK keystones hydration.

Added public `BitmapEvaluationResult` / `BitmapEvaluationResult` and
`BitmapEvaluator.evaluateResult` / `BitmapEvaluator::evaluate_result`. The
result carries the admitted rows and the count withheld only by the
default-injected sensitivity ceiling; an explicit sensitivity filter yields a
zero count and withheld rows remain inside LocusKit.

### 3.5.0 -- 2026-09-13

`DrawerStore.expungeGated` / `DrawerStore::expunge_gated`,
`Estate.expunge`, and `Estate.expungeReturningUnsealedEvent` each accept a
new `sensitivityCeiling` / `sensitivity_ceiling` parameter
(`AdjectiveSensitivity`, default `.secret` / `Secret`). The lineage cascade
in `expungeGated` refuses any sibling whose sensitivity tier (bits 6–11 of
`adjective_bitmap`) strictly exceeds the ceiling, leaving it byte-identical
and appending its id to `ExpungeOutcome.refusedSiblingIDs` /
`refused_sibling_ids`. GeniusLocusKit's erase verb passes `.elevated` /
`Elevated`; all existing callers that do not pass the parameter receive
`.secret` / `Secret` (no behaviour change).

### 3.4.0 -- 2026-09-12

`withdrawKGFact` / `withdraw_kg_fact` signature widened. Both ports now
require `changedBy` / `changed_by` (non-empty string) and accept
`reason` / `reason` (optional string). Both route through
`AuditGate.admit` / `audit_gate::admit` (verb `Retract`) and emit a
sealed audit row in the same transaction as the bitmap update. The
`now` parameter (Swift `Date`, Rust `i64` millis) was already present.
All callers updated: `VerbSurface.retireKGFact` (and its widened
`retireKGFact(_:rowID:changedBy:reason:now:)` signature), both
`FactExtractionDuty` call sites, both `ToolDispatch` / `tool_dispatch`
stubs, and both `AriaV2KnowledgeJournal` / `knowledge_journal` stubs.

### 3.2.1 -- 2026-09-08

The `Estate.open` signature block reads `federate: Bool = false`, the
declared default since the environment read left in 3.2.0 (the block still
showed the earlier `Bool? = nil`). Wording only; no contract change.

### 3.2.0 -- 2026-09-08

`Estate.open`'s `federate` is the caller's declaration only; the
`MOOTX01_ESTATE_FEDERATE` environment read is gone from both ports. Rust
`Estate::open(store, owner)` is a non-federating open and
`Estate::open_with_federation(store, owner, federate)` the explicit form. (Superseded in 4.0.0: the explicit form takes an `IdentityPosture`, not a bool; see "Identity key custody".)

### 3.1.0 -- 2026-09-05

`ManifestKey.indexCompositionPolicy` (Rust `ManifestKey::IndexCompositionPolicy`)
removed from the enum and from the optional-key list, both ports; the
`index_composition_policy` string no longer parses to a key. The row is not
migrated: an estate that stored it opens and the value is ignored
(GeniusLocusKit spec 2.23.0).

### 3.0.0 -- 2026-09-05

Schema v19 (Encoder Rerank Program). Added `EncoderModelRow`, `Pooling`,
`EncoderModelStore` (`active`, `all`, `upsert`, `activate`), `Drawer.sscFacts`
/ `ssc_facts`, `setSSCFacts` / `set_ssc_facts`, `setSpanIndexed`,
`spanIndexDebtBatch`, `countSpanIndexDebt` (+ Rust twins),
`DrawerFeatureFlags.spanIndexed` / `SPAN_INDEXED`, `clearedOnContentWrite`,
`Drawer.isSpanIndexed`, `LocusKitSchema.supportedUpgradeFloor`,
`upgradePath(storedVersion:)` and `SchemaUpgradePath`. Removed the five
`distilled*` Drawer fields and initializer parameters,
`setDistilledRepresentation`, `countUndistilled`,
`roomsWithStaleDistilledRepresentations`, `drawersWithRepresentations`, the
whole normalized adornment storage API (`AdornmentDebt`,
`listAdornmentMinters`, `registerAdornmentMinter`, `setAdornmentMinterActive`,
`setActiveAdornmentMinters`, `adornmentDebtBatch`, `putAdornment`,
`adornments`, `activeAdornments`) and the AdornmentLib dependency (BREAKING;
MAJOR). The migration ladder is one hop, v10 → v19. Both ports.

### 2.5.0 -- 2026-09-04

- Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 2.4.0 -- 2026-09-03

`ManifestKey` gains the optional case `indexCompositionPolicy =
"index_composition_policy"` (Rust `ManifestKey::IndexCompositionPolicy`,
`as_str` / `from_str` round-trip): the estate's stored index composition
policy id, written once at creation or by the GeniusLocusKit 1.3→1.4
estate-format capsule and read by GeniusLocusKit at every open. Optional set
7 → 8, 26 cases in all; `ManifestValues` is unchanged. Both ports.

### 2.3.0 -- 2026-09-03

Schema v18 (both ports). `Drawer` gains `distilledSourceDigest: String?` /
`distilled_source_digest: Option<String>` (Codable key
`distilledSourceDigest`, decodeIfPresent). `setDistilledRepresentation`
gains `sourceDigest:` between `pipelineVersion:` and `tokenCount:` (Rust
`set_distilled_representation(drawer_id, distilled, pipeline_version,
source_digest, token_count, generated_at)`); an empty digest is rejected.
`drawersWithRepresentations` gains `pipelineVersion:` and returns only rows
current under it (Rust `drawers_with_representations(pipeline_version)`).
New Rust `DrawerStore::rooms_with_stale_distilled_representations(pipeline_version)`
and `Estate::rooms_with_stale_distilled_representations`, twins of the Swift
methods. `countUndistilled` / `count_undistilled` and the stale-rooms query
count a NULL digest as stale.

### 2.2.0 -- 2026-08-28

Federation opt-out: `Estate.open` gains `federate: Bool? = nil` (Swift) /
`Estate::open_with_federation` (Rust; superseded in 4.0.0, which takes an `IdentityPosture`). Default posture reads
`MOOTX01_ESTATE_FEDERATE`; the exact value "false" skips the Ed25519
identity step entirely: no keypair, no identity-key-store contact, no
manifest public key. Grant issuance throws on a non-federating instance.
Root cause: durable plaintext bulk estates (benchmark fleets) minted one
login-keychain identity entry per estate (53,222 observed 2026-08-28).

### 2.0.2 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 2.0.1 -- 2026-08-25

Subject-trio comment aligned to ARIA_MCP_SPEC 2.0.0 § 8 (canonical
candidate row replaces the retired dense-row spelling). No API change.

### 2.0.0 -- 2026-08-25

Replaced the scalar Drawer adornment API with permanent normalized minter and
adornment values and store methods. Added runtime minter registration and
activation, computed pair debt, per-pair writes, all-adornment reads, and
batched active-adornment projection. Retired the legacy backfill, scalar write,
and bits 27 through 30 from the target interface.

### 1.32.0 -- 2026-08-24

- **`AdornmentRequiredBackfill` / `adornment_required_backfill`.** New
  public backfill entry, run only by `mootx01 upgrade`:

  ```swift
  public struct AdornmentRequiredBackfillReport: Sendable, Equatable {
      public var scanned: Int   // live un-adorned rows examined
      public var backfilled: Int // rows where bit 27 was set
  }
  public enum AdornmentRequiredBackfill {
      public static func run(
          storage: any Storage
      ) async throws -> AdornmentRequiredBackfillReport
  }
  ```

  ```rust
  // locus_kit::adornment_required_backfill
  #[derive(Debug, Clone, Default, PartialEq, Eq)]
  pub struct AdornmentRequiredBackfillReport {
      pub scanned: usize,
      pub backfilled: usize,
  }
  pub fn run(
      storage: &dyn Storage,
  ) -> Result<AdornmentRequiredBackfillReport, LocusKitError>;
  ```

  Sets `adornmentRequired` (bit 27 of `operationalBitmap`) on every live,
  never-adorned drawer (`tombstonedAt IS NULL AND adornment IS NULL AND
  bitmaskNone(bit 27)`) so `AdornmentPass` processes pre-v16 drawers on the
  next dream cycle. Idempotent and re-runnable. Wired immediately after
  `KGFactIdentityBackfill` in both the up-to-date early-return path and the
  full convergence path of `mootx01 upgrade`. No injected resolver (unlike
  `KGFactIdentityBackfill`): all evidence is within the estate itself.

### 1.31.0 -- 2026-08-24

`DrawerStore` three-column ORDER BY.

All ordered scan methods in `DrawerStore` (Swift `DrawerStore` protocol and
SQLite implementation; Rust `DrawerStore` trait and `InMemoryDrawerStore`)
now use a three-column ORDER BY with `content` inserted between `filedAt`
and `id`. This makes scan results deterministic when multiple drawers share
the same `filedAt`. No callers change; the ordering change affects only the
position of equal-`filedAt` drawers within a single scan result.

### 1.30.0 -- 2026-08-23

- Drawer API §: `adornment: String?` stored column. Computed `Bool` accessors:
  `adornmentRequired` (bit 27 of `operationalBitmap`) and `adornmentBitmask`
  returning the 3-bit Int value from bits 28–30 (apple gen1=0b001, gen2=0b011,
  gen3=0b111; non-apple gen1=0b100, gen2=0b110, gen3=0b101; unadorned=0b000).
- New Estate API (Swift): `adornmentDebtBatch(limit:afterID:) async throws -> [Drawer]`,
  fetch up to `limit` active drawers with `adornmentRequired` set.
  `setAdornment(drawerId:adornment:bitmaskCode:) async throws -> Int`: write
  adornment field + bits 28–30 and clear bit 27 atomically; returns updated row count.
- Rust twins: `adornment_debt_batch(limit, after_id)` and
  `set_adornment(drawer_id, adornment, bitmask_code)` on `DrawerStore`.

### 1.29.0 -- 2026-08-20

- `CaptureFrame` gains three nil-defaulted fields (schema v1.2 import seam). `wing: String?`: when nil, `captureBatch` substitutes `defaultWing()` at capture time. `subject: String?`: when nil, the drawer is born as subject debt (B-21) pending backfill. `captureDate: Date?`: per-record ingest clock override; when non-nil, `captureBatch` uses this value as `filedAt` and as the HLC physical-time seed for that drawer (Rust: `pub capture_date: Option<i64>`, epoch milliseconds). When nil, batch wall-clock `now` applies (byte-identical legacy behavior). Cross-port golden pin: `"2026-01-15T10:00:00Z"` → `filedAt = 1768471200000 ms`. `CaptureFrame.init` updated with all three as optional parameters defaulting to `nil`.

### 1.28.0 -- 2026-08-20

- Bit 26 of `operationalBitmap` assigned as `isAnomalous` / `IS_ANOMALOUS`
  (§11.18). `DrawerFeatureFlags.isAnomalous` (Swift `OptionSet` member) and
  `DrawerFeatureFlags::IS_ANOMALOUS` (Rust const) define the mask. Computed
  accessor `Drawer.isAnomalous: Bool` / `Drawer::is_anomalous() -> bool`
  reads bit 26 directly from `operationalBitmap` (bit 26 is outside the
  feature-flags region 12–23). New write primitive
  `DrawerStore.setAnomalousFlag(drawerId:anomalous:)` /
  `Estate.setAnomalousFlag(drawerId:anomalous:now:)`: no audit event, no
  lifecycle touch, skip-write when unchanged. Bits 27–63 remain reserved.

### 1.27.0 -- 2026-08-20

- `RecallTraceItem` gains the lane-attribution trio (schema v15, W2.5
  Track R(a)): optional `door`, `composition`, `laneRanks` fields
  (Swift init parameters defaulted to nil; Rust `with_attribution`
  builder). New static `packLaneRanks(_:)` / `pack_lane_ranks` packs
  per-lane 1-based ranks into the canonical JSON string in the fixed
  `laneRankOrder` / `LANE_RANK_ORDER` (locus, bm25, hamming, dense):
  a cross-port byte-identical conformance surface. `DrawerStore`
  trace encode/decode and both used-mark rebuild paths carry the trio.

### 1.26.0 -- 2026-08-19

- New `Filter` cases `eventAfter(Date)` / `eventBefore(Date)` (Rust `EventAfter(i64)` / `EventBefore(i64)`, epoch milliseconds). `BitmapEvaluator` classifies these as the structured tier and evaluates them inclusively against `drawer.eventTime`.

### 1.25.0 -- 2026-08-13

- C3 reindex-completion marker (benchmark reset): `appendReindexCompleteMarker`
  / `append_reindex_complete_marker` (estate-anchored `reindexComplete`
  informational event, reason `session=<id> rows=<n>`: the CYCLE tier-3
  boundary) and the estate-wide audit page `auditEvents(after:limit:)` /
  `audit_events` (HLC-cursor pass-through to `AuditLog.iterate`, the C3/A6
  timing-derivation watermark-paging seam), both ports, with `Estate`
  pass-throughs.

### 1.24.0 -- 2026-08-13

- Audit markers (A2/A3, benchmark reset): `appendEncodeCompleteMarker`
  (one informational event per encode drain unit; verb `encodeComplete`,
  actor `encode_worker`, reason `session=<id> rows=<n>`) and
  `appendDreamCycleMarker` (`dreamStart`/`dreamEnd` estate-anchored cycle
  brackets), both ports, plus `Estate` pass-throughs. No schema change;
  markers close finding P2's missing encode-end timestamp so INGEST and
  CYCLE-dreamt become derivable from the audit log.

### 1.23.0 -- 2026-08-07

- Tunnel review state: `Tunnel.ext` JSON side-car column
  (review-ladder tenant `TunnelReviewLedger`; unknown tenants
  preserved), computed bit accessors `isEndorsed` (14) / `isContested`
  (15) with `withEndorsed()` / `withContested()` copies,
  `Estate.getTunnel(id:)`, `Estate.stampTunnelReview(id:operationalBitmap:ext:)`
  (one-update bitmap + ledger persistence behind the GLK endorse/object
  verbs), and `respondToTunnel` recording `changedBy` into the ledger's
  `reviewedBy` on every transition. Concordance rows added; Rust twins
  at parity across all drawer-store backends.

### 1.22.0 -- 2026-08-04

- Audited subject write (review finding cc90c5dcecb081918c159788e1ffb3d6):
  `setSubjectRepresentation` gains `changedBy:` and `reason:` parameters
  (defaulted, source-compatible) and now seals a `"setSubject"` custody
  audit event in the same transaction as the trio UPDATE. Rust twin
  `set_subject_representation` gains `changed_by: &str` and
  `reason: Option<&str>` (trait + all backend impls). The `Estate`
  passthrough keeps its 4-arg signature and supplies the manifest owner
  (or "estate") as actor with no note. `Estate::mutate`'s
  `SetSubject` arm now threads its mutate payload through as the audit
  reason in both ports.

### 1.21.0 -- 2026-08-04

- **`KGFactIdentityBackfill` / `kg_fact_identity_backfill`.** New
  public backfill entry, run only by `mootx01 upgrade`:

  ```swift
  public struct KGFactIdentityBackfillReport: Sendable, Equatable {
      public var scanned, localDrawerIDs, inheritanceApplied,
                 hostIdentities, foreignPalaceKeys, tripleIDs,
                 unclassified: Int
  }
  public enum KGFactIdentityBackfill {
      public static let knownHostIdentities: Set<String>
      public static func run(
          storage: any Storage,
          resolveForeignKey: @Sendable (String) -> UUID
      ) async throws -> KGFactIdentityBackfillReport
  }
  ```

  ```rust
  // locus_kit::kg_fact_identity_backfill
  pub struct KGFactIdentityBackfillReport { /* same seven counts */ }
  pub const KNOWN_HOST_IDENTITIES: [&str; 4];
  pub fn run(
      storage: &dyn Storage,
      resolve_foreign_key: &dyn Fn(&str) -> Uuid,
  ) -> Result<KGFactIdentityBackfillReport, LocusKitError>;
  ```

  Moves pre-1.18.0 `sourceDrawerID` values into `addedBy` /
  `foreignSourceKey` / `foreignRecordID` under a four-rule
  exactly-one-match classification; anything ambiguous stays put and is
  counted. Idempotent and re-runnable; opens through the substrate path so
  the v12 → v13 ladder adds the columns first. The foreign-key resolver is
  injected (VaultKit's `DrawerMapping.lineageID(forStableSourceKey:)` /
  `DrawerMapping::lineage_id`) because LocusKit does not depend on
  VaultKit.
- **Schema version 12 → 13** with a `Migration(fromVersion: 12,
  toVersion: 13)` adding the three identity columns (TEXT NOT NULL
  DEFAULT `''`): the ladder entry for the earlier declaration-only change was
  missing.

### 1.20.0 -- 2026-08-04

- **Estate wrappers return `ExpungeOutcome`.** Swift
  `Estate.expunge` and `expungeReturningUnsealedEvent` return
  `DrawerStore.ExpungeOutcome` instead of `AuditEvent?`
  (`@discardableResult` removed so a refusal cannot be silently
  discarded); Rust `Estate::expunge` returns `ExpungeOutcome` instead of
  `AuditEvent`. The 1.19.0 note that `Estate.expunge` keeps its bare-event
  contract is superseded. Also corrects the stale `sealAudit:` parameter
  shown on the Swift signature: the shipped surface is the two-method
  split (secfix/ws2-coredelete).

### 1.19.0 -- 2026-08-04

- `DrawerStore.expungeGated` / `DrawerStore::expunge_gated` now returns
  `ExpungeOutcome` (Swift: `auditEvent` + `refusedSiblingIDs`; Rust: `event` +
  `refused_sibling_ids`): gate-refused (accepted, S-3) lineage siblings are
  preserved byte-identical and reported, making a partial expunge detectable
  (SPEC B-8b). `Estate.expunge` signatures unchanged in both ports.

### 1.18.0 -- 2026-08-03

- **`KGFact` gains `addedBy`, `foreignSourceKey`, and `foreignRecordID`.**
 All three default to `""`, so existing call sites are
  unaffected. They give the filing host identity and a palace-imported
  fact's foreign origin their own homes, leaving `sourceDrawerID` to hold a
  local drawer id or nothing. The Rust port adds the peer struct
  `KGFactOrigin` because it has no default arguments.

### 1.17.0 -- 2026-08-02

- PR-10: tier-aware debt surface, `countSubjectDebt(includingPipelines:)`
  and `subjectDebtBatch(limit:includingPipelines:)` across the store
  stack, Rust twins `count_subject_debt_including` /
  `subject_debt_batch_including`.

### 1.16.0 -- 2026-08-02

- PR-09: new DrawerStore/Estate surface, `countSubjectDebt()` (NULL-only
  presence debt; the subject-backfill drain lane's pending) and
  `subjectDebtBatch(limit:)` (deterministic sweep enumerator), with Rust
  twins `count_subject_debt` / `subject_debt_batch` (trait defaults +
  core + all forwarders). New `SubjectRegister` validator
  (`subject_register.rs` twin): the shared producer gate with paired
  conformance vectors. New constant `subjectPipelineMiniLLMV1` ↔
  `SUBJECT_PIPELINE_MINILLM_V1`; provenance-tier table documented at the
  constants.

### 1.15.0 -- 2026-08-02

- Subject trio (progressive recall PR-01): documented the three new nullable
  `drawers` columns (`subject`, `subject_pipeline_version`, `subject_at`),
  the new `Drawer` stored fields and init parameters, and the new
  `DrawerStore` surface, `subjectLengthContract` (120 chars),
  `setSubjectRepresentation(drawerId:subject:pipelineVersion:at:)` (single
  atomic UPDATE), `countMissingSubject(pipelineVersion:)`, with `Estate`
  passthroughs and Rust twins (`SUBJECT_LENGTH_CONTRACT`,
  `set_subject_representation`, `count_missing_subject`).
- Brought the `Drawer` field listing current: added the previously
  undocumented distilled representation quad (`distilled`,
  `distilledPipelineVersion`, `distilledTokenCount`, `distilledAt`).
- Corrected the stale schema-version paragraph: both ports declare
  `version = 12` with a three-entry migration ladder (v9→v10, v10→v11,
  v11→v12), superseding the `version = 2` / empty-ladder claim.

### 1.14.0 -- 2026-07-20

- Documented the 1.1 GLK shared-content seam: LocusKit owns canonical Drawer
  content and identity while a GLK-owned adapter supplies it to CorpusKit.
- Clarified that `Drawer.chunkIndex` is provenance metadata, not CorpusKit RAG
  chunk storage or result identity.

### 1.13.0 -- 2026-07-16
Closed CRITICAL documentation gaps identified by the post-pass verifier:

- **Estate dataset-handle verbs added to Tier 1** (`DatasetHandle.swift` /
  `estate_verbs.rs`): `captureDatasetHandle`, `findDatasetHandles`,
  `resolveActiveDatasetHandle`, `patchDatasetHandleSignatures`, `drawerById`,
  `appendAuditEvent`, all are `public extension Estate` methods consumed by
  GeniusLocusKit and absent from both Tier 1 and the previous Tier 2 entry for
  dataset handles. Swift signatures, behavioral notes (SPEC B-13/B-14/B-15
  cross-references), and Rust counterparts (`estate_verbs.rs` / `dataset_handle.rs`)
  are now documented in the Estate code block and the Rust parity paragraph.
- **`LocusKitVocabulary` added to Tier 2** (`LocusKitVocabulary.swift` /
  `vocabulary.rs`): `public enum` namespace that declares `unionSlots: Set<FieldSlot>`
  and `frozen() -> Result<Vocabulary, VocabularyError>`, called at estate open to
  arm the `AuditGate`. Rust: module-level free functions `union_slots()` / `frozen()`
  in `vocabulary.rs`.
- **`DefaultWings` surface added to Tier 2** (`DefaultWings.swift` /
  `default_wings.rs`): `defaultWingName`, `hintRoom`, `hintUDCCode`, `hintAddedBy`,
  `WingDefinition`, `defaultWings`, the estate-provisioning constants and struct.
  Rust: `DEFAULT_WING_NAME`, `WingDefinition`, `DEFAULT_WINGS` in `default_wings.rs`.

### 1.12.0 -- 2026-07-16
MX-TAB-4 and HLC audit-model corrections:

- **Drawer struct**: `wing: String` and `room: String` fields replaced by
  `parentNodeId: String` (node-tree containment). Display names are
  resolved via `DrawerStore.resolveNodeNames(parentNodeIds:)` when needed; they
  are no longer stored on the struct. Init signature updated accordingly.
- **RecallFrame.asOf**: type changed from `Date?` to `HLC?` (§11 clock decision:
  state is keyed on HLC, not wall-clock). Init default updated.
- **Audit model**: `AuditRow`, `AuditActor`, and `BitmapColumn` replaced by
  `AuditEvent` from `SubstrateTypes` (G-Set CRDT audit row, cookbook §5.1).
  `Estate.auditTrail(rowID:)` return type is now `[AuditEvent]` (internal).
  The wall-clock range form `auditTrail(since:until:)` was dropped: HLC is the
  ordering axis. `Estate.bitmapState` parameter label changed `at:` → `asOf:`
  and type `Date` → `HLC`; reconstruction now uses `AuditLogFold.projectStateAt`
  rather than XOR-fold. `BitmapState.asOf` is `HLC`, not `Date`.
- **ContentKind.dataset = 7** added (MX-TAB-3).
- **LocusKitError.withdrawnDatasetHandle(datasetId: UUID)** added (MX-TAB-4);
  thrown by `Estate.resolveActiveDatasetHandle(datasetId:)`.
- **Dataset handle types** added to Tier 2: `DatasetColumnSummary`,
  `DatasetHandleContent`, `datasetHandleEmbeddingModelID` (`DatasetHandle.swift`
  / `dataset_handle.rs`).
- **SourceCatalogEntry concordance fields** corrected: was `displayName`,
  `addedAt`, `metadata`; actual fields are `latticeAnchor`, `firstSeen`, `addedBy`.
- **SourceKind concordance** corrected: was "4-case enum" omitting
  `.tierInheritance=4` and `.pairedEstate=5`; corrected to 6-case.

### 1.11.0 -- 2026-06-25
Added the `Estate` consumer metadata surface (`meta(key:)` / `setMeta(key:value:)`
Swift; `meta` / `set_meta` Rust): the public, durable, lowest-level key-value
primitive over the manifest table that upper layers persist their own state
through (resolves the "future verb surface" the manifest accessor anticipated;
see the daemon-state persistence contract). Additive, both ports.

### 1.10.0 -- 2026-06-23
Charter special-casing removed (the wing-organization contract §2 amendment). `WingDefinition`'s second
field renamed `charter` → `hint` on both ports; the seeded wing hint is now a
NORMAL drawer (filed into the `AI_Charter_Hint` room, normal embedding,
recallable, counted, user-deletable): no reserved room, no `added_by` sentinel,
no `embeddingModelID = "none"`, no recall/estate_map exclusion. Updated the
WingDefinition concordance row.

### 1.6.0 -- 2026-06-17
`DrawerStore.addDrawer` narrowed from `public` to `internal` in Swift (§11.5
Option B structural add-coverage guarantee). The only sanctioned verb-layer add
path is now `Estate.addDrawerCovered(_:now:)`, a private Estate method that
bundles `store.addDrawer` + `containerFP.orIn` atomically: ensuring every
capture maintains the per-container OR aggregate without a second call site. On
the Rust side, `DrawerStoreCore::add_drawer` folds the FP update inside itself;
`or_in_container_fingerprint` is now the rebuild/backfill path only. Two new
conformance tests added to both ports: `addCoverageGuaranteeAllThreeBitmaps`
asserts `aggregate & drawerBits == drawerBits` for all three bitmap fields at
both room and wing levels; `addCoverageTwoDrawersSameRoom` asserts the aggregate
covers both drawers after two captures into the same room. Both new tests pass
green in both ports.

### 1.5.1 -- 2026-06-17
`CaptureFrame` now exposes the `confirmation` (`Confirmation`, default
`.unconfirmed`) and `confidence` (`Confidence`, default `.null`) provenance
axes in both ports, joining the already-exposed `provenanceChannel`,
`sourceType`, and `provenanceSensitivity`. The `capture` verb writes them into
the provenance bitmap at bits 18–23 / 24–29 (cookbook §2.5): the exact windows
the drawer's `confirmation` / `confidence` read accessors decode. Additive and
behaviour-preserving: both defaults are raw 0, so an existing caller that omits
them produces the same provenance bytes as before the slots existed. A daemon
or agent capturing already-confirmed content with a known confidence band may
now record both at birth, instead of relying on a later `confirm` mutation or
enrichment pass (the test-only `_setProvenance` backdoor's "capture does not yet
expose this through CaptureFrame" comment is removed). Cross-port round-trip +
default-byte-identity conformance added (`EstateVerbTests.swift` ↔
`estate_verbs.rs` capture-provenance tests). Separately, corrected the stale
`BitmapEvaluator.evaluate` doc comments in both ports that claimed recall hands
in `allDrawers()` and that fingerprint pruning (§ 7.9.4 step 1) was deferred:
container OR-fingerprint pruning has shipped in the recall path (`liveRows` /
`container_survives`); the evaluator already receives the pruned candidate set.

### 1.4.0 -- 2026-06-17
`DrawerFingerprint`'s lattice-block `qidClosureHash` facet is now live in both
ports. When a drawer's `wikidataQID` has P31/P279 ancestors in
LatticeLib's pinned Q-ID closure snapshot, the block hashes `FNV.hash16` of the
sorted-numeric, `"|"`-joined transitive ancestor list
(`LatticeLib.QIDClosure.ancestors(of:)`); no QID or no ancestors → the
deterministic null 0 (preserving the prior behaviour for those rows). Adds a
`LocusKit → LatticeLib` package dependency (downstream → upstream, no cycle;
authority the package-dependency rule, required by the #7
feature). Removed the stale "Q-ID closure cache deferred (I-17)" comments. The
fingerprint output changes only for drawers whose `wikidataQID` has ancestors;
cross-port conformance preserved.

### 1.9.0 -- 2026-06-22
GLK_BATCH1: `Estate.captureBatch(_:)` added, inserts all frames in a single
`storage.transaction()`. Fresh drawers (no active lineage predecessor) go
through `DrawerStore.insertFreshBatch(_:now:)` for a one-lock, one-commit write;
drawers needing supersession cascade fall back to per-item `addDrawerCovered`.
Post-insert coverage (`containerFP.orIn` + `rollupMerkleRoots`) runs for
fresh-batch drawers. `DrawerStore.findActivePredecessor` visibility widened from
`private` to `internal` to support the batch split. Returns drawers in input
order. Callers must invoke `moot_reindex` / `moot_dream` to rebuild BM25/vector
lanes after batch import.

### 1.26.0 -- 2026-08-19
Ruling 3002C59F, Work Unit C: `SensitivityFilteredStorage` and `SensitivityCeilingError` re-homed from `MootProGateway/Sync/` to `LocusKit`, the cross-platform (macOS + iOS v26) kit that owns `AdjectiveSensitivity` and the `adjectiveBitmap` schema semantics. Both types are EE-only by usage policy (sync ceiling enforcement) but are defined in the open LocusKit module; daemon and app packages both import LocusKit and can reference the single implementation. `SensitivityFilteredStorage` is a public `final class` wrapping `any Storage` with a dynamic `AdjectiveSensitivity` ceiling; `SensitivityCeilingError` is the inbound-gate error (thrown when `adjectiveBitmap` sensitivity exceeds the ceiling). The internal `_retractionStream` test hook remains unexported. Swift-only: no Rust port required (sync ceiling enforcement is app/daemon-layer concern, not substrate).

### 1.8.0 -- 2026-06-21
NT-DOC-1: Added 5 the node-integrity contract concordance rows to § 7. Entities section gains `Node`
(tree node entity, 13 fields, ISO8601-TEXT date seam). Estate/store types gains
`NodeStore` (Swift actor / Rust struct, 7 verbs). Additional public types gains
`WingDefinition` (2-field provisioning struct, static string seam), plus
`SnapshotAttestation` and `SnapshotRecord` documented as Rust-only (LocusKit-homed)
with layering-mismatch notes pointing to the PersistenceKit Swift counterparts.

### 1.7.0 -- 2026-06-21
Schema v5 → v6 (the node-integrity contract §11): `TunnelKind.parent` (raw 9) adds typed parent edges to the tunnel graph for outline containment, orthogonal to the node-tree containment hierarchy. `Tunnel` gains `orderKey: Double?` (`order_key: Option<f64>` in Rust) for fractional-index sibling ordering. Schema adds `order_key REAL` nullable column and two new indices (`idx_tunnels_kind_source_drawer`, `idx_tunnels_kind_target_drawer`). Three new `DrawerStore` methods: `outlineChildren(of:)` (children sorted by order_key), `outlineAncestors(of:)` (root-first ancestor walk, 256-depth ceiling), `reparentDrawer(_:newParentId:orderKey:wing:room:addedBy:now:)` (tombstone + recreate). One-parent-per-child enforced in `addTunnel`. All three backends (InMemory, SQLite, Postgres). Rust `Tunnel` uses manual `PartialEq`/`Eq`/`Hash` via `f64::to_bits()` for the `order_key` field.

### 1.3.0 -- 2026-06-17
`ProposeFrame` now carries the three proposal provenance axes in both ports: `confirmation` (`ProposalConfirmationSource`, default `.human`), `generatedBy` (`ProposalGeneratedByClass`, default `.dreamingDaemon`), and `confidence` (`ProposalConfidenceBucket`, default `.null`). The `propose` verb wires all three into the proposal operational bitmap at bits 12–17 / 18–23 / 24–29, the exact windows the `confirmationSource` / `generatedByClass` / `confidenceBucket` read accessors (cookbook §2.4) decode, replacing the previous behaviour where those windows were hard-zeroed regardless of producer. Additive and behaviour-preserving: the three defaults reproduce the pre-wire bitmap byte-for-byte, so existing callers (NeuronKit daemon sinks, GLK boundary, scheduler) are unaffected. Daemon-emitted proposals may now set their true producer class so provenance reflects reality rather than the zero fallback. Cross-port round-trip + default-byte-identity conformance added (`ProposeProvenanceTests.swift` ↔ `estate_verbs.rs` propose-provenance tests). Removed the stale deferral comment, which said a later change would wire them through the Brain layer ProposalFrame, in both ports.

### 1.5.1 -- 2026-06-17
`SqliteDrawerStore` gains a second public constructor `from_path_with_config(EstateConfiguration, now, hlc)` that accepts a caller-supplied `EstateConfiguration` (including `cache_config`). When `cache_config.enabled` is true `SqliteStorage::row_store()` wraps the backing store in a `CachingRowStore` LRU hot tier: closing the InMemory/SQLite caching parity gap. The existing `from_path` constructor is unchanged. Updated the Drawer store row in the concordance table to document both constructors and the cache-enable predicate. moot-mgr's `make_storage` now calls `from_path_with_config` for the SQLite backend so the resolved cache config is threaded through (A-16).

### 1.2.0 -- 2026-06-17
`KGFact` now exposes all four adjective-bitmap axes in both ports. Added the `state` (bits 0–5), `adjectiveSensitivity` (bits 6–11), and `exportability` (bits 12–17) computed accessors alongside the existing `trust` (bits 18–23), matching the `Drawer` adjective layout and fail-closed defaults exactly (`.active` / `.normal` / `.private_` / `.verbatim`). Rust: `state()`, `adjective_sensitivity()`, `exportability()`. Additive surface; a fact can now be filtered by the same retrieval-layer predicates as its source drawer. Cross-port conformance added (shared-bitmap coexistence vector). Removed the stale comments that claimed these accessors were deferred to later work.

### 1.1.1 -- 2026-06-17
Rust `DrawerStore` brought to Swift parity on compile-enforcement: `all_drawers` and `room_level_fingerprints` are now required trait methods with NO default (a backend that forgets either fails to COMPILE, not at runtime). Documented the compile-required-reads exception alongside the existing fail-loud-default newtype-forwarding contract. No behaviour change for any production backend (all three already implement both); no signature change.

### 1.1.0 -- 2026-06-17
Schema v1 → v2 (the forward-compatible ext-slot contract): added the nullable `.json` `ext` forward-compat slot to the `keys` table, completing the one-`ext`-column-per-persistent-entity convention. Both ports; 1.0 writes NULL and never reads it. Updated the `LocusKitSchema.version` surface and the `keys`-table concordance row.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 3.1.1 -- 2026-09-06

Clarified that inline compression adds no stored Drawer representation.

### 3.3.0 -- 2026-09-11

Schema v20 (Fact Extraction Program). `KGFact` gains twelve stored fields:
`evidenceQuote`, `evidenceStart`, `evidenceEnd`, `evidenceStartUTF8Byte`,
`evidenceEndUTF8Byte`, `sourceDigest`, `extractorProviderID`,
`extractorModelID`, `extractorModelVersion`, `extractionSchemaVersion`,
`searchProjection`, and `searchProjectionVersion`; all carry defaults of
`""` / `-1` so pre-extraction rows are unchanged in behavior. Added
`KGFactExtractionMetadata` (convenience bundle), `FactExtractorModelRow`,
`FactExtractorModelStore` (`active`, `all`, `upsert`, `activate`),
`KGFactSearchProjectionBackfillReport`, `KGFactSearchProjectionBackfill.run`,
and `DrawerFeatureFlags.factsExtracted` / `FACTS_EXTRACTED` (bit 28).
`clearedOnContentWrite` now includes bit 28. `LocusKitSchema.version` /
`SCHEMA_VERSION` advances to 20; the migration ladder is now two hops
(v10 to v19 and v19 to v20); the pinning test is
`schema_version_is_twenty_with_fact_extraction_hop`. New "Fact extraction
registry and kg_facts columns (schema v20)" section documents the full API
surface. Both ports. No consumer action is required.

### 3.7.0 -- 2026-09-14

Subject contract unit corrected to grapheme clusters in two places: the
`Drawer.subject` field comment (line 308) and the `DrawerStore.subjectLengthContract`
doc comment. The cap is 120 grapheme clusters, counted identically by Swift's
`String.count` and by the Rust `locus_kit::drawer_store::subject_length` helper.

### 3.8.0 -- 2026-09-14

FACT_EXTRACTION_WIRE: estate format V1_8 is current; `Estate.meta(key:)` /
`Estate.setMeta(key:value:)` are used by GeniusLocusKit to store and read the
new `"fact_extraction"` raw manifest key (not a `ManifestKey` enum case: same
convention as `door_config`, `modes_config`, and other GLK-owned settings).
No LocusKit type signature changes; this entry records that the raw key
`"fact_extraction"` is a GeniusLocusKit-owned manifest key stored in the
estate via the existing meta surface.

### 3.21.0 — 2026-09-22

Publication transaction and common-identity contracts.

## Earlier entries, moved from LOCUSKIT_SPEC.md on 2026-11-11

### 9.3.3 -- 2026-11-09

PATCH (locus-comment-fix-k846; pair bump with LOCUSKIT_INTERFACE 9.3.3). The verb list states that `propose` and `associate` are `Estate` methods in both ports, and that `associate` never strengthens an existing association: a call whose natural key already exists leaves that row unchanged, and `AssociateFrame.weight` is not stored, so no signal source is recorded.

### 9.3.2 -- 2026-11-08

PATCH (locus-eventtime-tie-all-levels, S-427, S-432; pair bump with LOCUSKIT_INTERFACE 9.3.2). The bitmap evaluator orders `eventTime` ties by (`eventTime`, `content`, `id`) at every hydration level: a tied row handed to it without its body is ordered by its body, read in one batched read for the tied rows only. Returned content is unchanged (B-6). The corpus scan order paragraph states the read cost, and B-6 states that the order is computed from the body. No signature or schema change.

### 9.3.1 -- 2026-11-07

PATCH (suite-reds, S-399; pair bump with LOCUSKIT_INTERFACE 9.3.1). The corpus scan order paragraph names the bitmap evaluator's event-time orders, (`eventTime`, `content`, `id`) in the call's direction compared by UTF-8 bytes, and its room order, room name then `id`. No signature or schema change.

### 9.3.0 -- 2026-11-06

MINOR (r334-step5, S-399, R-338; pair bump with LOCUSKIT_INTERFACE 9.3.0). The outbound ceiling section states that PersistenceKit 11.1.0 closed K-481 and describes how SQLite updates and their values are handled. § INBOUND_DEVICE_LOCAL_BITS no longer cites a repository-wide InboundSyncSiteTests gate over every Swift `engine.enable` site: that test was removed under R-338, and InboundSyncSiteTests now exercises the source tracer on supplied examples. No code, signature or schema change.

### 9.2.1 -- 2026-11-05

PATCH (tma-interface-path; pair bump with LOCUSKIT_INTERFACE 9.2.1, VERSIONING § 5 rule 6). No SPEC content change.

### 9.2.0 -- 2026-11-04

MINOR (r305-derivation-reads-up, R-305; pair bump with LOCUSKIT_INTERFACE 9.2.0). Both ports, additive; no schema change and no migration.

- § Accepted derivation binding, Acceptance source: an installed `FactDerivationAcceptanceSource` answers the probe's format branch and the acceptance pointer, so LocusKit reads neither `glk_estate_format`, the `GLKEstateFormat` ledger nor `derivation_acceptance`; one read of the installed source per operation; source errors propagate.
- With no source installed the GLK tables are read directly, a transitional path removed after GeniusLocusKit adopts (R-305).

### 9.1.0 -- 2026-11-04

MINOR (locus-rust-ceiling-outbound, S-290; pair bump with LOCUSKIT_INTERFACE 9.1.0). Both ports, additive; no schema change and no migration.

- § INBOUND_DEVICE_LOCAL_BITS, Where the seam sits: Rust gains the outbound half of the sensitivity ceiling (the observer filter, tier-rise tombstones and `retract_and_lower_ceiling`). In both ports a values-less update on the six ceiling-scoped tables is judged by reading the row, and a ceiling-lowering retraction reaches every live drawers subscription (S-290). The section states what can still reach an outbox.
- The shared vector `sensitivity_ceiling_v1.json` gains the `outbound` and `retractionIDs` sections, read by both ports.
- The engine tripwire keeps its guard, renamed `no_rust_product_source_names_a_federation_engine_while_no_site_gate_traces_its_storage_to_the_ceiling`, with its new reason.
- Document the Rust consumer-drop forwarding-thread limitation and the observer API prerequisite for a Rust sync engine.
- FACT_STATE_SYNC, Outbound: the ceiling filters gate by `adjectiveBitmap`, which neither `kg_fact_states` nor `kg_fact_canonical_values` declares.

### 9.0.0 -- 2026-11-04

MAJOR (locus-floor-mark-push2, S-289; pair bump with LOCUSKIT_INTERFACE 9.0.0). VERSIONING § 3.3: the entry redefines the 3.59.2 requirement that a recorded floor a write did not derive keeps its bit 36 as stored, and it narrows the upgrade-repair statement to covered facts.

- § FACT_SOURCE_REGRADE, Floor: live writes mark stored whole floors, recording their fields through Never I-22; every write recording a floor sets bit 36.
- § FACT_SOURCE_REGRADE, Upgrade, Floors recorded whole: whole floors came only from dev builds, are outside the upgrade contract, and live writes mark them; the repair is unchanged.
- § KGFact operationalBitmap bits 17-36: bit 36 also marks whole floors met by live writes through Never I-22.

### 8.1.0 -- 2026-11-03

MINOR (K-807, locus-seam-followups): pair bump with LOCUSKIT_INTERFACE 8.1.0. Both ports; documents the existing `hasNoTables` / `has_no_tables` forwarding of `InboundSyncStorage` and `SensitivityFilteredStorage`; no schema, bit, signature or behaviour change.

- § INBOUND_DEVICE_LOCAL_BITS, Local operations, Catalog question: `InboundSyncStorage` and `SensitivityFilteredStorage` forward `hasNoTables()` (Swift) / `has_no_tables()` (Rust) to their base in both ports, so the base's own answer (whether the database holds no table) reaches a caller holding either wrapper rather than the `featureGated` / `FeatureGated` default. `SensitivityFilteredStorage` forwards it through its inbound seam. It is a catalog fact about the database, not an inbound row: it carries no row policy and no sensitivity ceiling.
- Pair mirror: LOCUSKIT_INTERFACE 8.1.0 lists the forwarding members and the same rule.

### 8.0.0 -- 2026-11-03

MAJOR (S-241 with S-253 Q1-Q7 and Q9 option A, and S-282; VERSIONING § 3.3, removes and redefines requirements of the 7.2.0 and 7.4.0 filer and makes `now` required on the Swift capture verbs). Consumers must act: GeniusLocusKit's `ConflictTunnelLifecycle` and AriaMcpKit's contradiction callers move to the new request in the same promote, every Swift caller of `capture(_:)` moves to `capture(_:now:)` with its own instant in the same promote, and mootx01 has no direct caller. Pair bump with LOCUSKIT_INTERFACE 8.0.0.

- § B-1, Capture clock (S-282, new paragraph): the capture family takes a required `now`: Swift `capture(_:now:)`, `captureBatch(_:now:)` and the tunnel `capture(_:now:)` with no default and no overload keeping the old signature; Rust `capture`, `capture_batch` and `capture_tunnel` already took `now: i64` and are unchanged. A single capture stamps filedAt, the default eventTime, subjectAt, on-demand wing and room nodes, the audit tick seed, coverage, telemetry and the observer from `now`. A batch takes one `now` for its nodes, coverage, capture events and observer; a row's `captureDate` sets its filedAt, eventTime fallback, subjectAt, audit seed and gate-count timestamps. A tunnel capture stamps filedAt and its metric and event with `now` and writes no genesis audit.
- § B-1, Capture clock: the audit HLC is seeded from `now`, but its physical time never moves backward, so an audit row need not equal the historical `now`; a far-future instant is claimed on InMemory only (SQLite's packed HLC has a 40-bit physical field, an existing limit not widened).
- § I-6 and § C-6: the all-verb determinism requirement is kept. The capture family meets it; the Swift forms of respond, recall, withdraw, expunge, mutate and reanchor still read `Date()` at the verb boundary, recorded as existing implementation gaps, not exemptions.
- § 8, Out of scope, Time: the capture family's Swift and Rust forms are named; the other verbs are unchanged.
- § 10: capture latency (`locuskit.drawer.capture_latency_ms`) uses monotonic uptime on Swift's `captureDrawer` path and `Instant` in Rust; Swift consolidation and fold-in still use `Date` differences. Capture metrics carry the call's `now`; batches emit no capture metrics. Capture events carry the call's `now`, including every row of a batch; batch gate counts use each row's `filedAt` (`captureDate ?? now`).
- § 12, Placement: reads existing chests and creates none, so it takes no timestamp.
- § Source-mutation observer sessions: a single capture's and a batch's observer observe and finish at the supplied `now`.
- § 5, Batch contradiction-proposal filing: the per-request rules are the new paragraph below; the batch adds no rule of its own. The batch takes one explicit `now`.
- § 5, Contradiction-proposal filing (new paragraph, authoritative for the filer):
  - Request shape: the ten fields aligned in both ports. Swift `renewalKey`, `targetDigest`, `evidenceID`, `addedBy`, `filedAt` and `declinePolicy` are removed, with no alias. The decline callback takes optional tiers.
  - Actor and clock: the actor is fixed to `aria-v2-contradiction`. `now` is explicit; a created tunnel's `filedAt` is `now`; replays are not restamped.
  - Validation: empty renewal or replay identities and unsupported timestamps are `invalidContent` with nothing written. Non-empty batches validate `now` before the transaction; drawer timestamps are checked once both rows are found and decoded. Missing drawer ids answer stale.
  - Digests: recomputed from the fresh rows in both ports, using Rust's length-prefixed drawer material with the covered fields enumerated. The shared vectors pin the bytes.
  - Replay: exact UTF-8 byte equality on a v1 hex-encoded replay field in the label, parsed from the rightmost marker. An empty decoded field cannot match a valid request. A legacy Rust final token requires a separating ASCII space and is matched exactly; a legacy Swift label carries no identity. No existing label is rewritten.
  - Tombstones: a tombstoned exact replay answers `settled`; a tombstoned tunnel is never a live edge.
  - Decline history: the same canonical-pair rows in both ports, including tombstones and raw lifecycles 4-7, ordered by `filedAt` then stored id, with `dcp: ` / `tier2:` / `tier3:` tiers and nil or None for unknown prefixes.
- § 10, tunnel add metric: the count from the batch carries the batch `now`, not each request's `filedAt`.
- § ID binding: the S-241 exemption for the conflict-proposal pair query is removed from the scan. The filer's pair history reads contradiction rows and compares canonical pairs in memory.
- § 5, contradiction-proposal filing: an installed observer's finish receives the filing's `now` after a successful body in both ports; stale or throwing bodies skip finish, and finish errors roll back. The supported endpoint-id case is stated (R-315), with history parity scoped to that case and no guaranteed cross-port parity outside it.
- No schema change, no bit change and no migration step. Existing rows are read in place without rewriting their bytes; newly created labels use the v1 replay trailer.

### 7.6.2 -- 2026-11-03

PATCH: documentation correction only; the feature line stays MINOR (7.5.3 to 7.6.0). The batch chunking claim in § ID binding is scoped to the batch paths that expand before they chunk: the drawer by-id loads (900 expanded spellings) and the batched tunnel reads (128 terms). Swift name resolution, which still chunks 450 caller ids before its spelling list is built, is stated as it is: up to 900 values for canonical UUID input and up to 1350 for distinct mixed-case spellings, with no claim that the 999 ceiling holds for every input. No code, schema or API change. Pair bump with LOCUSKIT_INTERFACE 7.6.2.

### 7.6.1 -- 2026-11-03

PATCH: documentation only. Bound ordinary UUID lookup claims to the finite spelling list, distinguish the new Rust association read from the existing Swift read, specify first-caller batch map keys and physical-row batch semantics, and state the narrow S-241 scan exception. No code, schema or API change. Pair bump with LOCUSKIT_INTERFACE 7.6.1.

### 7.6.0 -- 2026-11-03

MINOR: drawer-id lookups by text the caller holds probe exact text plus uppercase and lowercase UUID forms, in both ports, through the shared id lookup (§ ID binding). The covered reads are `getDrawer(id:)`, reads keyed on `drawers.id`, `kg_facts.sourceDrawerID`, tunnel endpoints, association endpoints and `recall_ratings` drawer references. Rows already written in the other spelling are found, with no upgrade step: stored bytes are unchanged and no schema or bit changes. Widened reads that write back key the write on the stored id text. Expunge, deleteForSource and the regrade passes widen every leg. The audited identity rule is unchanged. The non-UUID split is stated: B-11b's structured tier keeps its case-insensitive comparison, and the ordinary lookup matches non-UUID text exactly. New Rust read: `has_association_between_drawers`, matching Swift's existing `hasAssociationBetweenDrawers`, an endpoint lookup in both directions over non-tombstoned rows. The class is MINOR because the change finds more existing rows and adds one read, with no signature break and no consumer action (VERSIONING § 1.2). Pair bump with LOCUSKIT_INTERFACE 7.6.0.

### 7.5.3 -- 2026-11-03

PATCH: clarify the B-21 subject-debt contract and fix its implementation in both ports on SQLite and InMemory; no API or schema change. A NULL `subject_pipeline_version` differs from every requested producer, so `countMissingSubject` / `count_missing_subject` counts a live, non-empty-content drawer with a subject and no recorded version. Pair bump with LOCUSKIT_INTERFACE 7.5.3.

### 7.5.2 -- 2026-11-02

PATCH: implementation-safety, error and clock clarifications for the audited tunnel seam. No signature, schema or bit change, and no new capability.

- § 5, Audited tunnel insert and unretire: the identity rule (complete stored text; a UUID matches in any letter case; a NUL suffix makes a distinct id) for the duplicate check and the unretire lookup.
- § 5, unretire refusal: when more than one live row holds the id under different UUID letter cases, the call refuses `invalidContent` before any write, event or no-op check, and leaves those rows byte-identical. A missing or tombstoned id is still `tunnelNotFound`.
- § 5, insert: the non-empty checks cover the required location, label and `addedBy` fields (`sourceWing`, `sourceRoom`, `targetWing`, `targetRoom`, `label`, `addedBy`) as well as the id and `changedBy`. Optional endpoint ids and extension text are not checked.
- § 5, Clock (new bullet): the HLC ticks once per call, after the non-empty checks and before the transaction; an empty-input refusal takes no tick; a refused or no-op call keeps its tick; a transaction retry reuses the call's stamp.
- Pair mirror: LOCUSKIT_INTERFACE 7.5.2 carries the same clarifications in its audited-tunnel section.

### 7.5.1 -- 2026-11-02

PATCH: documentation corrections; no API, schema or behaviour change. Clarify that the tunnel's four operational axes occupy twelve bits, not six, and correct the I-8 section citation in the 7.5.0 entry. Pair bump with LOCUSKIT_INTERFACE 7.5.1.

### 7.5.0 -- 2026-11-02

MINOR: pair bump with LOCUSKIT_INTERFACE 7.5.0. Both ports; additive audited tunnel insert and unretire. The raw tunnel methods keep their signatures and behaviour. No schema, bit or existing signature change.

- § 4, I-8: a paragraph naming the audited tunnel seam (the `AuditLog` append in the mutation's transaction) and stating that the raw methods, review and the filers are not converted and are an open I-8 gap. The existing I-8 requirement and its `bitmap_audit` text are unchanged.
- § 5, Audited tunnel insert and unretire (new paragraph after the batch filer): the transaction, the explicit clock, insert and unretire rules, the private tunnel vocabulary, and the scope.
- § 10, tunnel add metric: `addTunnelAudited` / `add_tunnel_audited` emits `locuskit.tunnel.add_count` once, after commit, stamped with the stored `filedAt`. Unretire emits no metric. Both ports; the emit-site lists name three sites each.
- § 5, local tunnel writers: the audited insert joins the stamp-and-check writers.
- Pair mirror: LOCUSKIT_INTERFACE 7.5.0 adds the audited signatures, the section on their rules, and the telemetry line.

### 7.4.0 -- 2026-11-02

MINOR: pair bump with LOCUSKIT_INTERFACE 7.4.0. Both ports; an additive batch filer and two additive outcome types. The single filer keeps its signature and becomes the one-element batch. No schema or bit change.

- § 5, Batch contradiction-proposal filing (new paragraph after the tunnel lifecycle's fail-closed decode): one serializable transaction per batch, all-or-nothing, the first stale request's index, storage errors kept as errors, empty input opens no transaction, and the duplicate rule (the batch equals filing each request in turn inside one transaction).
- § 5, The tunnel lifecycle's fail-closed decode: a cross-reference to the batch paragraph; the rule itself is unchanged.
- § 10, tunnel add metric: the count comes from the committed batch, once per created tunnel, after commit, in both ports. Rust now emits it from the atomic contradiction-proposal filer (before, Rust emitted it from `add_tunnel` only). Swift's count carries each created request's `filedAt`; Rust's carries the batch `now`.
- § 5, the rebuild race paragraph (open defect): labelled BUG (K-784). The behaviour is unchanged and the fix is not in this version.
- Pair mirror: LOCUSKIT_INTERFACE 7.4.0 adds the batch filer signatures, the outcome types and the telemetry change.
- Clarify that empty-input success belongs to implementing stores; the Rust refusal default rejects even empty input. The per-port telemetry inventory describes the current emitters, not a 6.3.9 snapshot.

### 7.3.0 -- 2026-10-29

MINOR: pair bump with LOCUSKIT_INTERFACE 7.3.0. Both ports; no code, schema, bit or signature change.

- § 5, Liveness (new paragraph): a state raw is live only at the declared Cluster-A raws 0-3, and every liveness reader reads an undeclared raw as retired; the paragraph lists the readers.
- § 5, Corpus scan order (new paragraph): the full-corpus drawer scans order by (`eventTime`, `content`, `id`) in the call's direction, so descending is the exact reverse of ascending; content breaks an `eventTime` tie.
- § 5, Gated column writes (new paragraph, between B-8b and B-8c): every gated drawer column write reads the stored row inside its serializable transaction.
- § 5 B-8a: in both ports the sweep seal's read and its append share one serializable transaction.
- § 8, KG-fact active filter: the active predicate is the Cluster-A membership `g_state_cluster IN (0, 1, 2, 3)`, not `g_state_cluster < 16`.
- § FACT_VECTORS_BIT, Debt predicates: the debt reads AND the Cluster-A membership onto the index predicate, and the retired holders include the undeclared raws 4-15, read by a second query.
- § 4 and § 5, `Drawer.sealed` and `Drawer.dreamingRecalcRequired`: the known-divergence labels state what the code does. No LocusKit writer sets bit 27, and expunge is the only LocusKit writer that sets bit 26; a drawer row received from a peer through the inbound seam keeps the bit 26 and bit 27 it carries, and a bitmap handed to a capture keeps its bit 26.
- § FACT_SOURCE_REGRADE, Scope, Accepted facts: a trust raw above ambient (6) is refused from a peer by the inbound seam (Refusals) and written as ambient by the upgrade's access-field repair; the sentence that said the seam does not refuse one is corrected.
- § INBOUND_DEVICE_LOCAL_BITS: the Rust conformance test that refuses a Rust product source naming `FederationSyncEngine` is named.
- Rulings recorded only in work records are no longer cited in the body; each passage states the rule it relied on, or cites the section that states it. Open questions are no longer stated in the body as pending rulings.

### 7.2.0 -- 2026-10-29

MINOR (s197-declared-reads): pair bump with LOCUSKIT_INTERFACE 7.2.0. Both ports; one additive forward per wrapper; no schema, bit or existing-signature change.

- § INBOUND_DEVICE_LOCAL_BITS, Local operations: `InboundSyncStorage` and `SensitivityFilteredStorage` forward `schemaLedgerVersion(for:)` / `schema_ledger_version_for` to their base in both ports, so the base's ledger answer (absent, or the kit's version) reaches a caller holding either wrapper rather than the `featureGated` / `FeatureGated` default.
- § 2 Scope, side declarations and manifest rows over a bare storage: per PersistenceKit's contract for `currentSchemaVersion(for:)` / `current_schema_version_for`, an absent ledger reads 0 and any other failure of the version call is an error that propagates; the 7.1.1 wording that a failure might read as 0 is replaced.
- Pair mirror: LOCUSKIT_INTERFACE 7.2.0 lists the new forwarding members and the same rules.

### 7.1.1 -- 2026-10-28

PATCH: pair bump with LOCUSKIT_INTERFACE 7.1.1. Wording correction only; no behaviour, signature, schema or bit change.

- § 2 Scope, side declarations: the open fails on an error that `currentSchemaVersion(for:)` / `current_schema_version_for` or `openExisting` / `open_existing` returns; the ledger version is taken as the storage reports it, so a failed ledger read is detected only when the version call reports it as an error.
- § 2 Scope, manifest rows over a bare storage: errors from the version call and from the manifest row reads and writes propagate; the guard is only as strict as the version call, and a failure that call reports as version 0 reads as no manifest.
- Pair mirror: LOCUSKIT_INTERFACE 7.1.1 states the same.

### 7.1.0 -- 2026-10-28

MINOR (s197-declared-reads): pair bump with LOCUSKIT_INTERFACE 7.1.0. Both ports; additive forwards and the declared-read rules of settled rule S-205; no schema, bit or signature change to an existing symbol.

- § R-7, *A storage with no ledger table*: the inbound seam asks its base `tableExists("erasure_ledger")` / `table_exists` once, before any transaction opens (in `transaction`, and before the transaction a direct `drawers` write or delete opens), and carries the answer in. Absent: nothing reads as ledgered and nothing is recorded, the tombstone check still runs. Present: every ledger query error propagates. A failed probe refuses the `drawers` write or delete with its error, nothing written. No error text is read, and the rule is the same on every backend, PostgreSQL included.
- § INBOUND_DEVICE_LOCAL_BITS, Local operations: `InboundSyncStorage` and `SensitivityFilteredStorage` forward `tableExists(_:)` / `table_exists` to their base in both ports, and Rust's two wrappers forward `open_existing`.
- § 2 Scope: a `DrawerStore` open attaches LocusKit's side declarations (`LocusKitFactDerivations`, `LocusKitCanonicalFactValues`, `GLKRecallRatings`) with `openExisting` / `open_existing` when the per-kit ledger holds the declaration's version; 0 or another version attaches nothing; errors fail the open (S-205 item 5).
- § 2 Scope, manifest rows over a bare storage: the guard reads the per-kit ledger, and the caller opens LocusKit's declaration on the storage (`open`, or `openExisting` of `LocusKitSchema`) before calling.
- § Accepted derivation binding: `hasProtocolSchema` / `has_protocol_schema` reads the per-kit ledger, then `tableExists("fact_derivation_bindings")` (errors propagate), then the GLK estate format, the same in both ports.
- Pair mirror: LOCUSKIT_INTERFACE 7.1.0 lists the new forwarding members and the same rules.

### 7.0.0 -- 2026-10-28

MAJOR (locus-expunge-dead-key-params): pair bump with LOCUSKIT_INTERFACE 7.0.0. A public Swift signature is narrowed (VERSIONING § 1.1); no behaviour, schema, bit or Rust change.

- Swift `DrawerStore.expungeGated` no longer declares the parameters `commitmentKey: [UInt8]? = nil` and `commitmentKeyVersion: Int = 0`. No caller in either port passed them, and the function discarded them: no keyed commitment was computed or stored, so expunge behaves as before. The Rust `expunge_gated` never had them. The method's doc comment no longer describes an HMAC-SHA256 commitment step.
- Source comments in both ports name SubstrateTypes (FNV-1a, SimHash, `ORReduce`, `Fingerprint256`) and SubstrateKernel (`bit_field` popcount, Hamming distance and masked equality; the kernel dispatch) as the owners of fingerprint math where they credited SubstrateLib, and the Rust comments name the gate `audit_gate::admit`. The Rust comments on `bitmap_ops`, the drawer state validator and the forbidden-combination validator also state which code enforces state transitions and the forbidden combination (`audit_gate::admit`, not those validators, which no production path calls), what the S-5 tombstone check does, and that AuditGate admission lives in SubstrateLib while the HLC lives in SubstrateTypes. Comments only.
- Pair mirror: LOCUSKIT_INTERFACE 7.0.0 records the same signature change.

### 6.4.5 -- 2026-10-28

PATCH (locus-spec-substratelib-role): pair bump with LOCUSKIT_INTERFACE 6.4.5. Documentation wording only; no behaviour, schema, bit, signature or public symbol change.

- Front matter `relates_to` and `purpose`: SubstrateLib is named as the provider of the write gate (`AuditGate.admit`), the row-state automaton and `MerkleHash`; fingerprint math is named as SubstrateTypes' (`SUBSTRATETYPES_SPEC.md` is added to `relates_to`).
- § 2 and § 8 out-of-scope pointers: fingerprint, Hamming and SimHash math point to `SUBSTRATETYPES_SPEC.md` and `SUBSTRATEKERNEL_SPEC.md`, not `SUBSTRATELIB_SPEC.md`.
- § 3 dependencies: each substrate package is named with the part it provides (SubstrateTypes the fingerprint types and `RowState`, SubstrateLib the gate and `MerkleHash`, SubstrateKernel `BitField`, SubstrateML `ContentFingerprint` and `AuditLogFold`).
- The KG-fact active filter bullet, under `§ 8: Out of scope`: the active predicate's bound `RowState.activeClusterUpperBoundRaw` is sourced from `RowState` in SubstrateTypes, not from the row-state automaton.
- Pair mirror: LOCUSKIT_INTERFACE 6.4.5 names SubstrateTypes as the provider of `EstateFingerprintFamilies`' `HyperplaneFamily` and `SimHash`.

### 6.4.4 -- 2026-10-28

PATCH (locus-spec-accepted-exits): pair bump with LOCUSKIT_INTERFACE 6.4.4. Documentation wording only; no behaviour, schema, bit, signature or public symbol change.

- § 9 and § FACT_SOURCE_REGRADE: an accepted row outside trust 3-5 leaves accepted by contest, supersede, retract or decay, the edges both ports' lifecycle tables carry; the list named reject and expunge, which are not edges out of accepted (expunge of an accepted row is refused, S-3).
- Pair mirror: LOCUSKIT_INTERFACE 6.4.4 corrects the reject verb comment to from pending or contested.

### 6.4.3 -- 2026-10-28

PATCH (locus-spec-section-citation): pair bump with LOCUSKIT_INTERFACE 6.4.3. Documentation wording only; no behaviour, schema, bit, signature or public symbol change.

- § 9's `revive` paragraph cites § B-2, the supersession cascade that leaves one active or contested row per lineage, for its lineage-conflict rule; the citation named a section 6.2 the specification does not have.

### 6.4.2 -- 2026-10-26

PATCH (machinery-sweep-LocusKit-2, K-717, R-137): pair bump with LOCUSKIT_INTERFACE 6.4.2. Documentation wording only; no behaviour, schema, bit, signature or public symbol change.

- The review attributions in the changelog entries that named a reviewer by a role name with a digit suffix (28 lines, 49 mentions) now say "correctness review", "design review" or "security review" for the review kind that raised the finding. Version numbers, dates, round numbers, finding labels (FAIL, finding, F, K, C, R, conditions, advisory, blocker) and every behaviour sentence are unchanged.

### 6.4.1 -- 2026-10-26

PATCH (machinery-sweep-LocusKit, R-137): pair bump with LOCUSKIT_INTERFACE 6.4.1. Documentation wording only; no behaviour, schema, bit, signature or public symbol change.

- The 6.3.0 entry states its SubstrateLib dependency as a version fact (the change requires SubstrateLib 2.5.0) in place of a statement about where that release was integrated.
- The 4.0.0 entry says the GeniusLocusKit callers it does not migrate fail to compile until they are migrated.
- The 3.85.0 entry's motivation (review finding F1, spotlight-parse-defects) and the 1.22.0 `SensitivityFilteredStorage` entry (security amendment 1) cite their finding by identifier and no longer name the reviewer.
- Review-process wording: the entries that cited a finding by the name of the review tool that raised it (the 3.15.0 subject-debt and 3.14.0 chest-naming entries, 2.2.0, and the 1.18.0 audited-subject and 1.15.0 expunge entries) say "review finding"; the corrections-list heading of the 3.81.0 entry reads "Review corrections"; the work-order term used for a unit of work (the R-RB3-REBUILD deferral, the migration-refusal row, O3's lift, the 1.2 guard text, the grapheme-count change) is now "change" or "work". Finding id `cc90c5dcecb081918c159788e1ffb3d6`, ruling ids and dates are unchanged.

### 6.4.0 -- 2026-10-25

MINOR (locus-floor-mark-old-form, S-132; push 1): pair bump with LOCUSKIT_INTERFACE 6.4.0. Additive populated-estate upgrade behaviour; no schema, bit, signature or public field change.

- § FACT_SOURCE_REGRADE, Upgrade, the lax-fact re-grade: a covered fact (active, pending or contested) whose `sourceDrawerID` is empty, or names no drawer row, and whose floor is recorded whole (bit 17 set, bit 36 clear) gets bit 36 set and nothing else. The stored floor payload is kept as stored, even when it is not canonical; no field is re-derived or relaxed. Each such fact takes one `regradeFromSource` event through `AuditGate.admit` (verb `mutate`), actor `mootx01-upgrade`, the existing lax upgrade clock, anchored at `udcQid("", "")` (Rust `udc_qid("", "")`), reason `stored whole access floor marked per field without a source (sourceDrawerID: <ID>)`, where `<ID>` is the stored `sourceDrawerID`, possibly empty. Its before and after snapshots differ only in bit 36.
- A covered fact with no source and no recorded floor, or with bit 36 already set, is not written. Accepted and retired facts stay excluded. A fact with a held source is re-derived as before.
- The marker-only write counts in `regraded` and in no other counter; `fellBack` and `trailCleared` exclude it. The whole run is one serializable transaction, so an error rolls back every write it made. A second run writes nothing and adds no audit event.
- Bit 36 means the floor is final, treated per field and never re-derived, not that it was necessarily recorded per field. The marker is conservative (ruling S-132, option B item 1): a stored whole floor marked while its source is empty or absent keeps its fields as stored, even where a source would hold them less strictly. The Floor and operational-bit glosses describe both cases; bits 37–62 remain reserved.
- No new public symbol, field, signature or schema change. The write is private to the existing `backfill` / `backfill_lax` entry points.

### 6.3.9 -- 2026-10-25

PATCH (locus-metric-ts-other-emitters, S-92, S-93, I-6): pair bump with LOCUSKIT_INTERFACE 6.3.9.

- § 10 KG-fact and tunnel add metrics: `locuskit.kgfact.add_count` and `locuskit.tunnel.add_count` take `ts` from the inserted noun's `filedAt` in epoch seconds in both ports (Swift `KGFact.filedAt` / `Tunnel.filedAt`; Rust `filed_at` through `epoch_ms_to_secs`). Rust passed `0.0` for both before this change. The atomic conflict proposal's tunnel count already carried the request's `filedAt` in Swift and keeps it.
- § 10 drawer-query and KGFact-query metrics (`locuskit.drawer.query_latency_ms`, `locuskit.drawer.query_result_count`, `locuskit.kgfact.query_result_count`): `ts` is wall-clock epoch seconds read inside the enabled-only emission body in both ports (Rust `SystemTime::now()` in the `report!` body; Swift `Date()` in the `@autoclosure`). Rust passed `0.0` for these before this change. With monitoring off, no `ts` clock is read. The latency `start` and `end` reads are unchanged and still run when monitoring is off.
- § 10 off-path cost and per-port text separate the latency clock reads from the `ts` clock reads. The Swift enabled-gate description is corrected to acquire load ordering (`.acquiring`). The emit-call counts are corrected to seventeen Swift and fifteen Rust (6.3.8 read fifteen and thirteen).
- I-6 gains a sentence citing the R-139 telemetry exemption for telemetry timestamps and elapsed-time measurements.
- No public signature, type, wire key or schema change. Metric names, tags and values are unchanged.

### 6.3.8 -- 2026-10-24

PATCH (capture-ts-threaded-now, S-85, I-6): pair bump with LOCUSKIT_INTERFACE 6.3.8.

- § 10 capture metrics: `locuskit.drawer.capture_latency_ms` and `locuskit.drawer.capture_count` take `ts` from the verb's threaded `now` in epoch seconds in both ports. Swift's `addDrawer` / `captureDrawer`, `consolidateTransactionally` and `foldInTransactionally` read the wall clock at emission before this change; Rust already used `now` (`epoch_ms_to_secs(now)`). Swift now matches.
- Latency is unchanged and stays on the wall clock in both ports: Swift reads the start and end around the operation, Rust uses `Instant::now()` and `elapsed()`.
- No signature, type, wire key or schema change. Only the `ts` of the capture metrics moves. The § 10 off-path cost is corrected to the code (two unconditional `Date()` reads per Swift telemetry operation, at the six operations it names, not one), and the per-port heading reads 6.3.8.

### 6.3.7 -- 2026-10-24

PATCH (locus-dreaming-recalc-label, S-87, K-628): labels `Drawer.dreamingRecalcRequired` (adjective bit 26) with its known divergence. Expunge is the only writer in either port and no drain clears the bit yet.

- Documentation and comments only: no behaviour, test, signature, type or wire key changed.

### 6.3.6 -- 2026-10-24

PATCH (locus-sealed-label, S-60, K-571): labels `Drawer.sealed` (adjective bit 27) with its known divergence. No product writer exists in either port, so the accessor reads 0.

- Documentation only: no code, test, signature, type or wire key changed.

### 6.3.5 -- 2026-10-24

PATCH (regrade-through-gate): pair bump with LOCUSKIT_INTERFACE 6.3.5.

- § FACT_SOURCE_REGRADE, Verb, Refusal and Event id: the source re-grade event (verb `regradeFromSource`) is admitted through `AuditGate.admit` on verb `mutate`, against the demotion vocabulary (bits 17-36), in both ports. SubstrateLib registers `Mutate` -> `regradeFromSource` (SUBSTRATELIB_SPEC § 5.3). The gate's validate runs the I-22 check and refuses an access raw off its scale, such as a trust raw above 6. The writer's own copy of the I-22 check is gone.
- The event id is the gate's content id of the wire fields in both ports.
- LocusKit's declared-state guard runs before the gate. `setSubject` keeps its direct build (ruling K5 A); the access-field repair (`repairAccessField`) keeps its own builder.
- No signature, type, wire key or schema change. Refusals keep the prefix `fact re-grade rejected for {id}:`.

### 6.3.4 -- 2026-10-24

PATCH (locus-cascade-reason-case-2, S-57): pair bump with LOCUSKIT_INTERFACE 6.3.4.

- § Supersession cascade reason (`supersession cascade, lineageID <uuid>`) and the fold-in reason (`fold-in reconsolidation, vague lineage <id>`): the lineage id is written uppercase hyphenated in both ports (Swift `uuidString`, Rust `uuid_text`). This withdraws the 6.3.2 lowercase direction, per S-57 (settled ruling: an id rendered as text is uppercase hyphenated in both ports, as Swift's `uuidString`).
- Rust supersession cascade reasons written before 6.3.4 carry lowercase ids, as do reasons either port wrote under 6.3.2. Swift cascade reasons and fold-in reasons written before 6.3.2 carry uppercase ids. No migration is run, because reasons are free text; readers match by prefix.
- Audit-reason text only; no public name, receipt type, schema or id-binding change. The § ID binding section and `uuid_text` (fingerprint/id spelling) are unchanged.

### 6.3.3 -- 2026-10-24

PATCH (reanchor-accept-contract; S-62): pair bump with LOCUSKIT_INTERFACE 6.3.3. Documentation only; no behaviour change.

- § Reanchor states what the gate admits (active, pending, contested, accepted through the `mutate` self-loop; S-1 and S-4 still apply to accepted), that every other state is refused with `invalidContent("reanchor rejected by gate: <reason>")` in every store, and that a refused reanchor changes no column and appends no audit row (no node is created, except the Rust race in § 5).
- § Reanchor states the admitted writes: `parent_node_id`, the lattice columns when a lattice anchor is given, and `content_fingerprint` recomputed in the same transaction (both ports). The three bitmaps are unchanged; one `mutate` audit row.
- § acceptKGFact states that the review accept (bit 15) does not move the fact to `accepted` and leaves every other bit of `operationalBitmap` unchanged. It leaves the fact's `adjectiveBitmap`, and so its row state, unchanged; `KGFactReviewState.accepted` is the read filter, not a row state.

### 6.3.2 -- 2026-10-24

PATCH (locus-cascade-reason-case): pair bump with LOCUSKIT_INTERFACE 6.3.2.

- § Supersession cascade reason (`supersession cascade, lineageID <uuid>`) and the fold-in reason (`fold-in reconsolidation, vague lineage <id>`): the lineage id is written lowercase hyphenated in both ports (Swift `uuidString.lowercased()`, Rust hyphenated Display). This overrides the earlier uppercase hyphenated spelling.
- Supersession cascade reasons written by Swift, and fold-in reasons written by either port, before 6.3.2 carry uppercase ids. No migration is run, because reasons are free text; readers match by prefix.
- Audit-reason text only; no public name, receipt type, schema or id-binding change. The § ID binding section and `uuid_text` (fingerprint/id spelling) are unchanged.

### 6.3.1 -- 2026-10-24

PATCH (capture-ts-seconds): pair bump with LOCUSKIT_INTERFACE 6.3.1.

- Rust capture events (`EventKind::Capture` from `Estate::capture`, `capture_batch` and `capture_tunnel`) and the drawer capture metrics (`emit_drawer_capture` from `add_drawer_with_metadata`, `consolidate_transactionally` and `fold_in_transactionally`) report `ts` in epoch seconds (f64), as Swift does. The caller's epoch-millisecond `now` is divided by 1000 in one helper in `telemetry.rs`.
- § 10 Per port: the `ts = now` wording is corrected to epoch seconds in both ports, the Rust `emit_drawer_capture` site list names its three callers, and the heading's anchor reads 6.3.1.
- The Swift `emitDrawerCapture` site list now names its three callers: `captureDrawer(_:now:)` (the `addDrawer` / `Estate.capture` path), `consolidateTransactionally` and `foldInTransactionally`; their capture-metric timestamps read the wall clock at emission.
- Telemetry only; no public name, receipt type or schema change.

### 6.3.0 -- 2026-10-24

MINOR (substratelib-mutate-self-loops-2; S-40): pair bump with LOCUSKIT_INTERFACE 6.3.0.

- S-40: a drawer adjective correction (`correctSensitivity`, `correctExportability`, `correctTrust`) on a pending, contested or accepted drawer, admitted through the `mutate` self-loop since 6.0.2, is refused again, whatever the value. The refusal moves from the lifecycle table to LocusKit's correction path, before `AuditGate.admit`: `disciplineViolation` with `from` and `to` both the drawer's state raw, reason "adjective correction refused: the drawer is not active". Nothing is written: no drawer row, no audit event, nothing for sync.
- Every other non-active state (withdrawn, superseded, tombstoned and the rest) shows the same refusal in place of the gate's `invalidContent` text.
- An active drawer is unchanged: a correction naming the held value writes nothing; a changing one re-grades the drawer's facts in the same transaction.
- The `mutate` self-loops on active, pending, contested and accepted remain for identity refresh (raws 0-3 refresh in place) and the other mutate writes. Only the adjective correction is refused before the gate.
- The change requires SubstrateLib 2.5.0.

### 6.2.0 -- 2026-10-24

MINOR (substratelib-s1-accept-floor; S-41, K-520): pair bump with LOCUSKIT_INTERFACE 6.2.0.

- K-520: § 9 and § FACT_SOURCE_REGRADE state that S-1 admits only trust raws 3-5 (canonical, derived or proposed), at SubstrateLib's store check and the `accept` guard alike; S-4 still refuses sensitivity above elevated.
- S-41: § 9 and § FACT_SOURCE_REGRADE document readable accepted rows outside that trust set, including undeclared trust raws, their paths out of accepted, and the refusal of a write that keeps them accepted without moving trust into 3-5.
- § FACT_SOURCE_REGRADE, Upgrade: `AccessFieldRepair.Counts` / `access_field_repair::Counts` gain `acceptedOutsideFloorDrawers` / `accepted_outside_floor_drawers` and `acceptedOutsideFloorFacts` / `accepted_outside_floor_facts`. Every run counts declared accepted drawers and facts on their post-repair trust; an undeclared state does not count. The fields are excluded from `total`, repeat on a second run without further writes, and are logged as counts only (OSLog `LocusKit.AccessFieldRepair`, Rust stderr), never ids or content. No new repair write or upgrade step.

### 6.1.1 -- 2026-10-24

PATCH (locus-batch-capture-event, S-20): Rust `Estate::capture_batch` reports one `StatSample::event` (`EventKind::Capture`) per inserted drawer, in input order, after the batch commits, with `ts` = the batch `now` for every row, as Swift `Estate.captureBatch` does (not the frame's capture date). A refused or rolled-back batch reports no capture event. Telemetry only; no public name, receipt type or schema change. Twinned tests, same name in both ports: `capture_batch_emits_one_capture_event_per_row` and `capture_batch_refused_emits_no_capture_event`.

### 6.1.0 -- 2026-10-24

MINOR (capture-head-order; K-237a, K-239; R-204, R-209 item 1, R-210 item 2, R-222 item 2): implicit capture selection and the revive guard's living-successor read select one row by `filedAt` DESC, `id` DESC, on every backend and in both ports. A named capture supersedes its named prior and every active or contested lineage sibling in the same transaction; another accepted row stays. A pending lineage sibling (the new drawer and named prior excluded) refuses before any write with `DisciplineViolation`, from pending (1) to superseded (16), and exactly `cannot supersede a pending memory; confirm or reject it first (pending memory <id>)`; `<id>` is the first pending sibling by that total order. A pending named prior is instead refused by the state gate with `disciplineViolation` and the gate's text (R-231 item 1); the whole transaction rolls back and nothing is written. AriaMcpKit's memory-supersession reuses this text. Every capture, single or batch, writes exactly one `supersedes` tunnel from the new drawer to each row flipped, in the flip's transaction, and no other `supersedes` tunnel from that drawer: the outgoing active tunnels are the record GeniusLocusKit relies on (R-209). Fold-in applies the same sibling and pending-row rules; each sibling flip records verb `supersede`, reason `fold-in reconsolidation, vague lineage <id>` in the port's id spelling, the call's actor and a tick from the call's `now`, as the prior's flip does. K-239(b): a lineage mismatch is `InvalidContent` with exactly `capture lineage must match the named predecessor's lineage` in both ports. K-239(a)/(c) are tests only: the rollback twins pin the same storage fault, `BackendUnavailable`, in both ports; Rust tests a non-forwarding implementation's trait-default refusal of a named request, with no Swift twin because Swift has no protocol default. No public name, receipt type or schema change.

Gate twins (Swift / Rust):
- `implicitSelectionPicksNewestFiledAt` / `implicit_selection_picks_newest_filed_at`;
- `implicitSelectionBreaksFiledAtTieByID` / `implicit_selection_breaks_filed_at_tie_by_id`;
- `namedCaptureSupersedesLineageSiblings` / `named_capture_supersedes_lineage_siblings`;
- `namedCapturePendingSiblingRefuses` / `named_capture_pending_sibling_refuses`;
- `namedCaptureAcceptedSiblingStays` / `named_capture_accepted_sibling_stays`;
- `namedCaptureWritesOneSupersedesTunnelPerFlip` / `named_capture_writes_one_supersedes_tunnel_per_flip`;
- `captureBatchWritesOneSupersedesTunnelPerFlip` / `capture_batch_writes_one_supersedes_tunnel_per_flip`;
- `foldInSupersedesLineageSibling` / `fold_in_supersedes_lineage_sibling`;
- `namedCaptureLineageMismatchText` / `named_capture_lineage_mismatch_text`.

Rust-only gate: `trait_default_refuses_named_request`.

### 6.0.2 -- 2026-10-24

PATCH (SubstrateLib 2.5.0, mutate self-loops): § FACT_SOURCE_REGRADE states the `mutate` self-loop on every Cluster-A state (active, pending, contested, accepted) and clarifies that re-grade selection excludes Cluster-B/C facts. An accepted fact is demoted to contested before its re-grade event. Direct event construction remains ruling K5 A, not a table requirement. The `Estate.mutate` adjective corrections (`correctSensitivity` / `correctTrust` / `correctExportability`, in § 9 `MutationKind` and the § FACT_SOURCE_REGRADE No-op rule) state the gate's behavior on each state: a value an active drawer already holds writes nothing, pending, contested and accepted are admitted through the `mutate` self-loop (a held value appends one event with the bitmap unchanged; S-1 and S-4 still apply on accepted), and every other state is refused. § acceptKGFact names the `mutate` self-loop on each Cluster-A state and the refusal of a withdrawn or other Cluster-B/C fact. No behavior change.

### 6.0.1 -- 2026-10-24

PATCH (K-478; test-migration-LocusKit): version moves with the INTERFACE pair; the Rust telemetry tests now share the process lock `crate::serial::global_lock()` and filter every sample assertion by estate tag (see the INTERFACE). No behavior change.

### 6.0.0 -- 2026-10-23

MAJOR (R-217 item 2, K-272; db-create-cleanup-parity-2): removes Rust `Estate::wipe_all_content` and the `DrawerStore::wipe_all_content` trait method, their in-memory, SQLite and PostgreSQL implementations, and the `Arc<dyn DrawerStore>` forwarder. No caller remained after GeniusLocusKit `destroy()` dropped the call (R-217 item 1). Content is protected by removing the estate's files and then its key (R-33), not by blanking rows. Swift had no twin. The B-17 custody contract clarifies the R-219 post-link failure case: if unlinking the temp or fsyncing the folder fails after publication, the store returns an error and the federating open fails even though the full key is live; the next federating open adopts that stored key and writes its public half because the manifest has no public key yet, never re-minting or overwriting it.

### 5.2.0 -- 2026-10-23

MINOR (locus-consolidation-followups; R-258 items 1-4; K-363, K-364, K-365, K-366): § B-2 requires consolidation to refuse a vague drawer whose lineage already holds a living drawer (declared raws 0-3) with the fixed `InvalidContent` text before constituent reads or any write in the source transaction; historical-only lineages still capture with no predecessor, and fold-in is the only supersession of a vague item (K-364). Fold-in's `supersedes` tunnel takes the call's actor and `now`, with id `supersedes:<v2>:<prior>` unchanged; ordinary cascades retain the new drawer's actor and `filed_at` (K-365, R-222 item 3). Capture telemetry reports each committed single capture, consolidation and fold-in whatever the coverage outcome; Rust emits before coverage, matching Swift (K-366). Vault-floor gate tests raise bit 30 after the call starts, for a consolidation constituent, a fold-in constituent and the fold-in prior (K-363; tests only). No public name or schema change.

### 5.1.0 -- 2026-10-22

MINOR (R-231 items 1 and 2, locus-supersede-discipline): when a successor supersedes a predecessor and the state gate refuses the predecessor's flip, LocusKit raises `disciplineViolation` (Rust `DisciplineViolation`) in both ports and every store, with `from` the predecessor's raw state, `to` = superseded (16), and `reason` the gate's English text for display. This covers the capture cascade (single and batch, implicit and named) and fold-in's prior; nothing is written. A direct `mutate` the gate refuses stays `invalidContent("state mutation rejected by gate: ...")`; a gate refusal of the successor, a lineage mismatch and a store without named-predecessor support stay `invalidContent`; an absent predecessor stays `drawerNotFound`. The `invalidContent` wording these statements replace in the body had not shipped, and no consumer matches the old case or text, so the bump is MINOR (VERSIONING § 1.4). Corrected the §6 error row: expunge without confirmation is `invalidContent`, the `disciplineViolation` expunge case is the ever-accepted refusal (S-3), and the validator's illegal-transition case is restored.

### 5.0.0 -- 2026-10-22

MAJOR (R-201 item 3): the public Swift `DrawerStore.foldIn(constituentID:intoVagueDrawerID:addedBy:now:)` is removed (K-281); its callers move to `foldInTransactionally`. consolidation-txn-parity (K-255, K-256, K-257, K-281; R-222 items 2, 3 and 6): consolidation and fold-in are each one serializable source transaction in both ports, with the vault-class floor (bit 30) read and enforced inside it (K-257); container coverage and capture telemetry follow the commit in both ports, and a coverage failure is returned without rolling back the commit (K-255, K-256). Every supersede a fold-in writes records reason `fold-in reconsolidation, vague lineage <id>` and the call's actor, and every audit row a fold-in writes takes its tick from the call's `now`, in both ports (R-222 item 2); ordinary captures are unchanged (R-222 item 3). Corrected two stale sentences in the 4.0.0 (db-create-cleanup-parity-2) entry: "it was drafted as 4.0.0" now reads "it was drafted as 3.94.0", and "This ships as MINOR, not MAJOR, because R-217 item 2's MAJOR bump has not landed; the break is stated here so it is not silent." is removed, since the entry is ruled MAJOR because it breaks callers (R-219; R-201 item 2).

### 4.0.0 -- 2026-10-22

Both ports. MAJOR 4.0.0 under R-219 and R-201 item 2 (RULINGS 0.186.2 rules it MAJOR because it breaks callers; it was drafted as 3.94.0) (db-create-cleanup-parity-2, K-274; R-219 items 1-4). The private federation identity key is held outside the manifest by an identity key store, one 32-byte seed per estate. Rust `FileEstateIdentityKeyStore` keeps it at `<identity folder>/<estate UUID>.key` under the custody rules of § B-17 (0600 temp published by hard link, 0700 folder, `O_NOFOLLOW` load, no backup); `InMemoryEstateIdentityKeyStore` serves in-memory backends. The identity step is the same in both ports: a stored key must match the manifest `ed25519_public_key` (otherwise Mismatch, which signing refuses; open never re-mints); a first federating open adopts a stored key instead of minting over it; the private key is stored before the public key is written; a store never overwrites (`IdentityKeyExists`). Signing goes through Rust `Estate::signing_key()` and Swift `Estate.signingKey()`, which replaces the removed `retrievePrivateSigningKeyData()` and throws `IdentityKeyUnavailable` (NotFederating, Absent, Mismatch).

BREAKING, RUST: `Estate::open_with_federation` and `Estate::open_with_policy` take an `IdentityPosture` in place of the `bool` federate argument. This breaks outside Rust callers. GeniusLocusKit `coordinator.rs` (one call to `Estate::open_with_policy`) and `tests/fact_derivation_migration_tests.rs` (two calls) are not migrated by this change and fail to compile until they are migrated. The Swift removal of `retrievePrivateSigningKeyData()` likewise breaks GeniusLocusKit `VerbSurface.swift`.

Amended within 4.0.0. Publishing a key file is atomic: the temp `.<estate UUID>.key.<16 lowercase hex>.tmp` is published as `<estate UUID>.key` by a hard link that never replaces an existing file. Only the temp-then-hard-link publish is shared with ESTATEENCRYPTION_SPEC § 8.3; the identity key store has no exclusive-create fallback. If the folder's filesystem cannot hold a hard link, the store fails with `IdentityKeyStore`, so the federating open fails. The temp is unlinked; the folder is fsynced on Unix only (no folder fsync on Windows). This amends R-219 item 2, which named an `O_CREAT|O_EXCL` create on the key name; exclusivity on the key name is kept through the link. A first federating open that loses the race (`IdentityKeyExists`) adopts the other opener's key, and fails with `IdentityKeyUnavailable` (reason `Absent`) if the reload finds nothing. A host that passes an identity folder passes one whose parent the user owns. `delete_private_key` also removes temps that a crash left behind; it inspects the key entry and every matching temp before deleting anything and refuses any non-regular key entry or temp (including a directory or symbolic link) with `IdentityKeyStore`, removing nothing. Cross-document references use bare filenames in both copies.

### 3.93.0 -- 2026-10-22

§ B-2 Fold-in: fold-in is one source transaction in both ports (R-150 item 2): v2, its supersedes tunnel, the prior's flip, the _consolidated_from tunnels and the bit-21 marks commit together or not at all. Swift moves the prior's flip into the transaction; Rust moves the tunnels and marks into it. R-210 item 1: fold-in's prior is a named predecessor in both ports. An active, contested or accepted prior is superseded with exactly one `supersedes` tunnel from v2; a pending prior or one in any other state is refused through the gate with `InvalidContent` and nothing written. InMemory and SQLite gate twins include `fold_in_accepted_prior_supersedes_atomically`, `fold_in_refused_flip_rolls_back` (pending), and `fold_in_superseded_prior_refused`. No signature or schema change.

### 3.92.0 -- 2026-10-21

Both ports. MINOR 3.92.0 under R-195. Additive public input: `CaptureFrame` gains `priorID`
(Swift `public var priorID: String?`, default nil, the last initializer argument) and `prior_id: Option<String>`
(Rust; the unchanged six-argument `CaptureFrame::new()` sets it to `None`). It names the one predecessor a capture
supersedes and overrides implicit selection (§ B-2). It is input metadata, not a persisted field, so there is no
schema change and no migration. Behaviour: the supersession cascade of a single capture and of a capture batch
commits successor, genesis audit, `supersedes` tunnel and predecessor flip with its sealed audit in ONE source
transaction, all or nothing, with no compensating delete and no withdraw event. A named predecessor supersedes
active, contested and accepted; pending and every other state refuse through the state gate with `InvalidContent`
and write nothing; an absent predecessor gives `DrawerNotFound`; a mismatched explicit lineage gives `InvalidContent`.
Implicit selection is unchanged: a live predecessor (state < 3) is chosen, pending refuses with nothing written, and
accepted is skipped. Rust `DrawerStore::add_drawer_with_metadata` and `insert_capture_batch_with_metadata` refuse a
named predecessor with `InvalidContent` in any store that does not support it; `DrawerStoreCore` implements it, and
`InMemoryDrawerStore`, `SqliteDrawerStore`, `PostgresDrawerStore` and `Arc<dyn DrawerStore>` forward it (§ DRAWER_STORE_FORWARDING).

Rust `CaptureFrame` and `CaptureRequest` are `#[non_exhaustive]`, enforcing construction through their
constructors with optional fields set by assignment.

Documentation clarification in the same unreleased version: B-1a/B-2's atomicity covers the source transaction only;
container-fingerprint coverage follows commit, and a coverage error does not roll committed source writes back.
The paired INTERFACE documents public `Estate.addDrawerCovered`, the metadata-aware single/batch capture routes
and supported Rust `CaptureFrame::new()` plus field assignment. B-1a states the capture clocks (a fresh single
capture seeds from `now`, a cascade and every batch capture from `filedAt`) and holds batch-to-single equivalence
only when those agree, which a historical `captureDate` does not. A named predecessor that is an earlier drawer of
the same batch is a store-level capability (prepared drawers with fixed ids); `captureBatch` / `capture_batch` mint
ids inside the call. Gates: `CascadeRollbackTests.swift`, `cascade_rollback_tests.rs`.

- Front matter: `version` 3.92.0, `date` 2026-10-21.

### 3.91.0 -- 2026-10-20

Both ports. No signature, schema or wire change. Behaviour: SubstrateLib 2.4.0 (R-150 item 1) admits contested to
superseded via supersede in the lifecycle table that `AuditGate` and `DrawerStateValidator` read; pending to
superseded via supersede stays refused. LocusKit adds no guard of its own, so Estate `mutate(.supersede)` /
`MutationKind::Supersede` now moves a contested drawer to superseded with one audit row, and the supersession cascade
on capture now flips a contested predecessor to superseded where the flip was refused before (a pending predecessor
is still refused). § Estate verbs, State axis: `supersede` names its source states. B-1a and B-2 now name the
cascade's predecessor as active or contested; cascade tests `capture_supersession_cascade_flips_contested_predecessor` and
`capture_batch_supersession_cascade_flips_contested_predecessor` pin it in both ports (the same names in Swift and Rust).

- Front matter: `version` 3.91.0, `date` 2026-10-20.

### 3.90.1 -- 2026-10-20

Both ports. No code, schema or signature change. Private-document citations removed (R-137): the 3.54.0 and 3.56.0 changelog lines that named the locked-zone reservation by its private document now cite § operationalBitmap bit 18: isLockedZone, reserved. Entries and versions are unchanged.

- Front matter: `version` 3.90.1, `date` 2026-10-20.

### 3.90.0 -- 2026-10-19

Both ports. An undeclared tunnel lifecycle raw (4-7) decodes as `withdrawn`, never `active` (R-126). The decode never throws and never rewrites the stored bitmap. No schema change and no signature change to an existing symbol. SPEC and INTERFACE carry one kit version.

- § B-8c, the tunnel lifecycle's fail-closed decode (new paragraph): `Tunnel.lifecycle` / `Tunnel::lifecycle()` decode raw 4-7 as `TunnelLifecycle.withdrawn` (raw 3). The active-edge view and traversal exclude such a tunnel. The rejection-history readers read it like raw 3: a replay match settles, any other such tunnel joins the withdrawal history passed to the decline policy, and it is never `existing`. The direction, origin class and strength axes are unchanged.
- § C-1: the operational-axes sentence names the tunnel lifecycle as the one operational axis with a fail-closed decode.
- Front matter: `version` 3.90.0, `description` 3.90.0 note.

### 3.88.0 -- 2026-10-19

Both ports. No code, schema or signature change. § B-8c states the per-axis read-up rule. Sensitivity is read up, or by a raw threshold that matches it. State is an allow-list of declared states, never a deny-list. Trust has the declared floor 3-5 wherever a reader gates trust. The expunge unlock, the tunnel stamp and the sensitivity repair are pinned fail closed per axis over all 64 raws of each axis they gate, in both ports. The ARIA write, export and federation ceiling gates are stated as fail-closed downward decodes.

- § B-8c, the per-axis read-up rule (new paragraph, 3.88.0).
- § B-8c, the ceiling-gate sentence: the downward decode of the ARIA write, export and federation gates is stated in § B-8c as fail closed.
- § B-8c, the fileable note: the tunnel stamp and the sensitivity repair refuse an unfileable caller bitmap, including an undeclared trust raw, and neither applies the trust floor.
- Front matter: `version` 3.88.0, `description` 3.88.0 note.

### 3.87.0 -- 2026-10-19

Both ports. Every LocusKit liveness reader agrees with the fail-closed typed accessor: a state raw the accessor reads as `.rejected` (4-15, 20-31, 34-63) is retired in every reader, not active in some and retired in others. No schema change, no migration, no signature change to an existing symbol. The partial-index WHERE texts are unchanged.

- § B-8c, the state clusters: `BitmapEvaluator` reads the declared sets for `currentlyBelieve` (0-3), `usedToBelieve` (16-19), `knewOnceAndErased` (32-33) and `stateInCluster`. A tombstone (33) stays out of the live set through its own guards.
- § FACT_EXTRACTION, the fact-extraction source: a live row at a declared Cluster A raw or at superseded (16). An undeclared raw is not a source, in the predicate and in `Drawer.isFactExtractionSource`.
- Fact vectors owed: `factVectorDebtBatch` and `countFactVectorDebt` read the declared Cluster A raws (0-3) with bit 14 clear. The index WHERE still admits raws 4-15, so the reads AND the declared set onto it.
- Fact vector holders: `retiredFactVectorHolders` and `countRetiredFactVectorHolders` cover every fact outside the declared Cluster A raws with bit 14 set. Raws 4-15 are a second read, since the holder index's floor is 16. The page and the count agree.
- Publication: `publishExtractedFacts` retires a stored fact at an undeclared raw, does not match it as a duplicate, and does not refresh it.
- Identity inheritance: `assignStoredFactIdentities` lends a stored id only to a declared Cluster A raw or to withdrawn (18).
- § INBOUND_DEVICE_LOCAL_BITS: a kg_fact at an undeclared raw arrives with bit 14 set, as every non-A raw does.
- Counts and enumeration: `countStatusKGFacts`, `allKGFacts`, `kgFacts(forDrawerID:)`, `kgFacts(subjectEq:sourceDrawerIDEq:)` and `livingSuccessorInLineage` treat only declared Cluster A raws as active. `allKGFactsIncludingRetired` returns every fact, active or retired, undeclared raws included. `kgFacts(subjectEq:sourceDrawerIDEq:)` is Swift-only: the Rust port has no twin that carries a state predicate, so this read has no Rust parity row; the Rust readers of the same rows (`kg_facts_for_drawer`, `all_kg_facts`) carry the same Cluster A membership.

### 3.86.0 -- 2026-10-19

Both ports. No recall filter admits an undeclared adjective raw that the typed accessor would exclude. No schema change and no signature change to an existing symbol. SPEC and INTERFACE carry one kit version.

- § B-8c, the recall filters: `CurrentlyBelieve`, `UsedToBelieve`, `KnewOnceAndErased` and `StateInCluster` admit only the declared state raws of their cluster (0-3, 16-19 and 32), so an undeclared state raw matches none of them. `sensitivityAtMost` reads an undeclared sensitivity raw as secret. `trustAtMost` refuses every undeclared trust raw. The exact `state`, `sensitivity` and `trust` filters match only their declared raws.
- § accept, the S-1 floor: the accept floor is the declared trust raws 3, 4 and 5 (canonical, derived, proposed), cookbook §9.5 and §2.6. Raws 0-2 (captures), 6 (ambient) and 7-63 (undeclared) are refused as `invalidContent` with `accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)`, and the row is left byte-identical. The store-level S-1 check is SubstrateLib's, and this version does not change it.
- § ceiling, both ports: an off-tier sensitivity raw reads as secret, so it is above every ceiling below secret and is refused as above the ceiling (refusal 3). Under the secret ceiling it is refused as an unfileable sensitivity (refusal 4). A tombstone keeps a held row of that kind under an elevated ceiling and deletes it under the secret ceiling. The shared case list pins both.
- § STATUS_COUNTS: `countStatusDrawers()` / `count_status_drawers()` count a drawer only at sensitivity raw 0 or 16. An undeclared sensitivity raw is not counted, as `adjectiveSensitivity` reads it as `.secret`.

### 3.85.2 -- 2026-10-19

Rust port, test builds only. No behavior change, no signature change, no schema change. SPEC and INTERFACE carry one kit
version.

- Rust test builds link the vendored SQLCipher 4.16.0 on SQLite 3.53.1 through rusqlite's `sqlcipher` feature. LocusKit's
  manifest names no `bundled*` feature, so no test binary links an older engine. The engine gate test
  (`tests/linked_sqlite_engine_tests.rs`) asserts the linked versions. No section of this spec describes the test-build
  engine, so no section changes.

### 3.85.1 -- 2026-10-19

Both ports. The held re-grade write refuses an undeclared state raw, and `fileable` returns false for one. No schema
change and no signature change to an existing symbol. SPEC and INTERFACE carry one kit version.

- § B-8c, the declared-state guard (new paragraph): `FactSourceRegrade.declaredState` (Swift, internal) and
  `fact_source_regrade::declared_state` (Rust, crate-private, `pub(crate)`) return the `RowState` for the declared state raws 0-3,
  16-19 and 32-33, and nil otherwise. The held re-grade write refuses a nil with the forbidden-combination error;
  nothing is written.
- § FACT_SOURCE_REGRADE, Refusal and Upgrade: the write checks the state raw before the forbidden-combination check.
  `AccessFieldRepair.fileable` and `access_field_repair::fileable` return false for an undeclared state raw, so the
  repair counts the row in `forbiddenCombinations` / `forbidden_combinations` and writes it.

### 3.85.0 -- 2026-10-19

Both ports. An undeclared adjective raw now decodes fail closed on the accessors, not to the neutral case. No schema
change and no signature change. SPEC and INTERFACE carry one kit version.

- § B-8c, the adjective accessors' fail-closed decode (new paragraph): `state` (bits 0-5) decodes an undeclared raw as
  `State.rejected`; `trust` (bits 18-23) as `Trust.ambient`; `adjectiveSensitivity` (bits 6-11) as
  `AdjectiveSensitivity.secret`. `exportability` (bits 12-17) stays `AdjectiveExportability.private_`. The declared
  raws, `adjectiveSensitivityReadUp` and `from_raw_upward` are unchanged.
- § C-1 and § KG-fact adjective axes parity: the adjective axes fall to the fail-closed case above, not the neutral
  case. The operational and provenance axes keep their neutral case.
- § accept (SUBSTRATELIB_SPEC § 5.2 S-1): the accept pre-check refuses a row whose raw trust is not a declared Trust case
  (raw 0-6), in both ports.
- § FACT_SOURCE_REGRADE: the typed reader reads a raw trust above ambient (6) as `Trust.ambient`. The `Trustworthy`
  filter refuses such a raw too; the raw-field `trustAtMost` filter can differ from the typed reader for it (§ B-8c). A raw
  sensitivity outside the four tiers is read as secret. A re-grade still keeps the raw as the source had it (3.55.2).
- § STATUS_COUNTS: `countStatusDrawers()` / `count_status_drawers()` read the raw bits in SQL and are unchanged. An
  undefined sensitivity raw is counted visible while its accessor decodes it as secret, so the count and the accessor
  diverge for that row. The count is not changed by this version.
- Recall divergence (not changed by this version): the `BitmapEvaluator` recall filters read the raw bits. For an
  undeclared state raw in 4-15, `CurrentlyBelieve` admits the row while `state` reads `.rejected`. Before 3.85.0
  `state` read it as `.active`, so the two agreed there; 3.85.0 is what splits them. Whether the cluster filters should
  also fail closed for undeclared raws is an open ruling. `Trustworthy` agrees with the trust reading. `trust(_)` and
  `trustAtMost(_)` read the exact or ceiling raw and can differ from it for an undeclared raw (§ B-8c).
- Motivation: review finding F1 (spotlight-parse-defects). The permissive fallback made a corrupt or reserved row read as
  believed, normal and verbatim through the typed accessors. The recall filters were not changed.

### 3.84.0 -- 2026-10-18

Both ports. The inbound wrappers forward the encryption-pending report to their base. Additive: no schema change and no
existing signature change. SPEC and INTERFACE carry one kit version.

- § INBOUND_DEVICE_LOCAL_BITS, Where the seam sits: the encryption-pending report. Rust `InboundSyncStorage` and
  `SensitivityFilteredStorage` forward `encryption_pending()` to their base; Swift `InboundSyncStorage` and
  `SensitivityFilteredStorage` forward `encryptionPending` to their base, the latter through its inbound seam.
- The report is a read, not an inbound row: R-7, S-3, the device-local bits and the sensitivity ceiling do not apply to
  it. A pending encryption (a plaintext estate opened with a full-database key configured or present at the install key path) is reported through either
  wrapper rather than read as false.

### 3.83.0 -- 2026-10-15

Both ports. The inbound wrappers forward the local operations to their base. No schema change. SPEC and INTERFACE
carry one kit version.

- § INBOUND_DEVICE_LOCAL_BITS, Where the seam sits: Rust `InboundSyncStorage` and `SensitivityFilteredStorage` forward
  `merge_shard`, `with_bulk_writes` and `with_deferred_checkpoints` to their base. Over a SQLite base the merge copies
  the shard's rows and a bracket runs under the base's checkpoint policy; over InMemory the merge returns the base's
  own `FeatureGated { feature: "mergeShard" }`.
- Same section, Swift: `InboundSyncStorage` forwards `openExisting(schema:)`, `withBulkWrites` and
  `withDeferredCheckpoints(walPages:)`; `SensitivityFilteredStorage` forwards `openExisting(schema:)` through its
  inbound seam. A bracket entered through either wrapper runs under the base's checkpoint policy, and `openExisting`
  reaches the base instead of throwing `featureGated`.
- The inbound rules and the ceiling do not apply to any of these: they are local operations, not rows a peer sent.
- Swift has no shard merge on the `Storage` protocol: `mergeShard` is a method on `SQLiteStorage`. The merge forward
  is Rust only.

### 3.82.0 -- 2026-10-15

Both ports. R-7: a drawer erased on this device is never written again from a peer. No schema change.

- New § R-7: the inbound seam refuses an insert or upsert to `drawers` (direct, inside a caller's transaction
  block, and through the sensitivity ceiling) whose id, in any spelling, is in `erasure_ledger`, or whose local row
  is gone here (state tombstoned, or `tombstonedAt` set), independent of HLC. The refusal is a
  `constraintViolation` carrying `erasedDrawerWriteRefusal` / `ERASED_DRAWER_WRITE_REFUSAL`.
- An applied peer erase marker has its id, as sent, recorded in `erasure_ledger` in the write's transaction, also
  for an id with no local row. A peer's `deleteSync` / `delete_sync` on `drawers` records the stored id of every
  matched row already gone here, before the delete; live rows are deleted and not ledgered. An id the ledger
  already holds in any spelling gets no second entry and reads no `estate_uuid`.
- Two refusals before anything is written: a non-text, non-UUID id (`typeMismatch` on `id`), and an entry owed on an
  estate with no readable `estate_uuid` (`constraintViolation` carrying `eraseLedgerNoEstateRefusal` /
  `ERASE_LEDGER_NO_ESTATE_REFUSAL`).
- A storage with no `erasure_ledger` table: InMemory and SQLite treat only the exact unknown-table error as "no
  ledger"; PostgreSQL fails closed.
- § INBOUND_DEVICE_LOCAL_BITS names R-7 among the rules the seam applies and its place in the order.

### 3.81.0 -- 2026-10-14

The SPEC brought to the code; no behaviour change. SPEC and INTERFACE carry one kit version from 3.81.0. Version
numbers before 3.81.0 are not unique across the two documents, nor within each: merged development lines left
duplicate headers. Cite an earlier change by its date and the section name, not by its version number alone.

- Front matter: the schema labels follow `LocusKitSchema` (v21 derivation marker, v22 template mask, v23 event
  time, `version = 23`); the repeated 3.5.0 and 3.21.0 sentences appear once; the two 3.22.0 entries are told apart
  by date; 3.78.0, 3.79.0, 3.80.1 and 3.81.0 are added.
- § 1: `NodeStore` joins the actors that own a storage connection.
- § 2: the nouns are `Drawer`, `KGFact`, `DiaryEntry`, `Tunnel`, `Node`, `Proposal`, `Association` and
  `LearnedReference`, each a public type in both ports.
- § 3: the dependencies per `Package.swift` and `rust/Cargo.toml`, the consumers per the packages and crates that
  declare LocusKit, and the platforms (macOS 27, iOS 27).
- I-2: the pinned flag is `DrawerFeatureFlags.isPinned`, feature-flag bit 16; the anomalous-flag reference names the INTERFACE section.
- § 10: the gate admit and reject metrics (Swift only), the full query labels, and a *Per port* list of what each
  port emits; the emit-site count replaces "nine".
- Trace-reward write verbs moved from § 12 to § 16 (the SPEC carried two § 12 headings). Chests keeps § 12, which other documents and code cite.
- Review-process references removed from the body; the substance is kept.
- Review corrections: I-2 reads the pinned flag through `hasFeatureFlag` / `has_feature_flag`
  (there is no `Drawer.isPinned` accessor); § 10 gives the Swift `ts` per
  site, the capture events per port (Rust `Estate::capture_batch` reports none), and the PostgreSQL store among the
  `DrawerStoreCore` forwarders; the 3.37.0 front-matter symbols are marked as replaced.

### 3.80.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 3.80.0 -- 2026-10-13

Both ports.
B-8c: the tombstone takes the caller's exportable-only posture with its tier unlock (`expungeGated` /
`expunge_gated` and the Estate wrappers gain `exportableOnly` / `exportable_only`, default `false`). Under it a
record that is not public is skipped inside the transaction, counted in the new `ExpungeOutcome` field
`skippedNotExportable` / `skipped_not_exportable`, never named; a non-public target ends the operation with nothing
written.

### 3.79.0 -- 2026-10-13

New B-8c states Bob's
sensitivity rule once for every function: the caller must be unlocked to touch a record, records above the caller's
unlock are skipped, and the number skipped is reported back through the call. The tombstone (`expungeGated` /
`expunge_gated`) now checks the target against the caller's unlock itself, inside the transaction that writes the
tombstone, with the tier read up: an off-tier raw (40) counts as secret, and a tier raised before the transaction is
seen. A target above the unlock is skipped with no error and nothing written; a sibling above it is skipped and
counted, no longer listed in `refusedSiblingIDs` / `refused_sibling_ids`. `ExpungeOutcome` gains
`skippedAboveUnlock` / `skipped_above_unlock`; Rust `ExpungeOutcome.event` becomes `Option`. The Estate wrappers skip
the Merkle rollup when nothing was scrubbed. New accessor `Drawer.adjectiveSensitivityReadUp` /
`Drawer::adjective_sensitivity_read_up`. Both ports.

### 3.78.0 -- 2026-10-12

The bounded training-id read (`activeCorpusContentIDs(limit:)` /
`active_corpus_content_ids_limited`) compares the id key as the unbounded intake list and the room read do:
ASCII case folded, then the stored bytes. It was the stored bytes alone, so rows equal on filedAt and content
with ids in different cases came back in a different order from the two reads. The read stays IDs only: the
stores read the ids twice (id ascending and descending) to find the tied runs and re-sort each run in memory.
The Rust trait default sorts with the same key. Both ports; § Security repair contract.

### 3.77.4 -- 2026-10-12

The room read follows the 3.21.0 order in both ports:
event time, then content, then id. Swift `liveDrawerRows` (behind `drawersIn(wing:)`
and `drawersIn(wing:room:)`) and `drawersIn(parentNodeId:)` gain id as the last key;
Rust `Estate::drawers_in_container` ordered by saved time and now orders by event
time, as Swift's twin does. Content compares by its UTF-8 bytes in both ports (Swift
tests equality by bytes too, so NFC and NFD spellings of one word are distinct). Ids
compare case-insensitively in both ports (ASCII lower case, then UTF-8 bytes, then
the stored bytes between two spellings of one id): Swift stores ids upper case and
Rust lower case and one store can hold both (§ ID binding). The statement orders by
the stored bytes, since SQL ordering cannot fold case, and every room read is then
sorted in memory by that key (Swift `rowPrecedesInRoomReadOrder`, Rust
`room_read_id_cmp`).

### 3.77.3 -- 2026-10-12

Combines the entries of two development lines (one to 3.77.2, the other to 3.42.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. The source-mutation observer keeps the first line's session contract; the second line's batched-call contract and its Rust source batch are not carried, since a capture batch is already one source transaction in both ports (B-1a). § span debt keeps both lines' text: the second line's partial indices and the first line's bits 28-30.

Post-merge fix: the second line's live-drawer count (`liveDrawerCount` / `live_drawer_count`) and the InMemory parented-row read (`live_drawer_rows_parented_by`) matched ids in one stored spelling; both now match either spelling (§ ID binding), caught by the ID-binding source scan.

### 3.42.0 -- 2026-10-10

Swift capture mints drawer ids through one function (`DrawerIDMint`, a fresh UUID); a debug build may run a block under a task-local sequence for reproducible fixtures, the twin of the Rust test-seams switch (INTERFACE 3.45.0). No behaviour change in a release build.

### 3.41.0 -- 2026-10-10

§ 5 B-12a: `activeTunnels(kinds:touching:direction:)` / `active_tunnels_touching` match each requested drawer id in both UUID spellings, both ports, so a canonical lowercase id reaches the tunnels of a Swift-authored estate (uppercase endpoints) and an uppercase id those of a Rust-authored one; the tunnels keep their stored endpoint spelling. The ARIA `moot_recall_composed` door no longer resolves its chain anchors' stored spelling itself. Rust capture mints drawer ids through one function (`drawer_id_mint::mint_drawer_id`, a fresh v4 UUID); under `test-seams` a thread may opt into a fixed sequence for reproducible fixtures (INTERFACE 3.44.0).

### 3.40.0 -- 2026-10-10

§ 5 B-12 and Counted endpoint hydration: Swift `Estate.getDrawers(ids:matchingFrame:hydrationLevel:)` and `Estate.hydrateWithSensitivityCount(ids:matchingFrame:hydrationLevel:)` clear `content` on every admitted row after evaluation when the caller's level is `bitmapOnly` (B-6), as the Rust twins already did. A content predicate still forces the `full` load and is still evaluated against the real body; only what the `bitmapOnly` caller receives changes. Every other column is kept.

### 3.39.0 -- 2026-10-10

§ 5 B-12 and Counted endpoint hydration: the Rust port gains the batched by-id load at a hydration level (`DrawerStore::get_drawers_at`, `Estate::get_drawers_at`, INTERFACE 3.42.0), Swift's `getDrawers(ids:hydrationLevel:)` twin: one `IN` query per 900 distinct ids, the structured column projection (no body) at `Structured` and `BitmapOnly`, every column at `Full`. `get_drawers_matching_frame` and `hydrate_with_sensitivity_count` load through it at the frame's level instead of one full-row read per id, `Full` when the chain holds a content predicate, as Swift does; the body is still present before a content predicate is evaluated and still cleared after evaluation for a `BitmapOnly` frame. Callers that read the body from these loads ask for `Full`.

### 3.38.0 -- 2026-10-10

§ 5 B-12a: the batched active-tunnel read by kind subset and direction (`activeTunnels(kinds:touching:direction:)` / `active_tunnels_touching`, INTERFACE 3.41.0) and the `TunnelReadDirection` read parameter, both ports, with the lifecycle, retirement and tombstone filters in the store predicate in both. The Rust `active_tunnels_from_sources` moves its lifecycle and retirement filter from memory into the same store predicate, as Swift's `activeTunnelsFrom(drawerIds:)` already sent it. CognitionKit `ScopedRecall` reads its anchors' tunnels through the new read in both ports.

### 3.37.0 -- 2026-10-09

`liveDrawerCount(containerNodeId:)` / `live_drawer_count`, both ports: the live (not tombstoned) drawers filed directly under one container, by its stored id, through the indexed `drawers.parent_node_id` column. It is the per-container figure `containers(in:room:)` reports, read without listing the room's other containers; the GeniusLocusKit anomaly sweep's audit fold uses it to tell a container at capacity from one owed a scoring (GENIUSLOCUSKIT_SPEC 4.63.0). Rust `rollup_containers_for_drawers` reads its drawers in one batched by-id read (the store chunks it under SQLite's variable limit) instead of one read per id, as the Swift twin already did; an import's closing rollup passes every drawer it wrote. Same containers, same stamps.

### 3.36.0 -- 2026-10-09

The drained-batch rollup is split into its two halves, both ports, so a caller can coalesce several batches into one rollup: `rollupContainers(forDrawers:)` / `rollup_containers_for_drawers` (the containers and the `now` each stamps) and `rollupContainers(_:)` / `rollup_containers` (each room and wing once, the estate root once). `rollupRoomsForDrawers` / `rollup_rooms_for_drawers` is their composition, unchanged in effect. The roots stay the full recompute's.

### 3.35.0 -- 2026-10-08

The three debt counts read their partial index alone, both ports: `countSpanIndexDebt`, `countFactVectorDebt` and `countRetiredFactVectorHolders` (Rust twins) pass their predicate wrapped in `StoragePredicate.literal` (PERSISTENCEKIT_SPEC B-25), so the SQL carries the same literals the index's WHERE holds and SQLite evaluates no term against the table. Bound, SQLite still chose the index but re-read each owed drawer's `content` (span count) or each holder's bitmap (holder count) from its table row. Measured at 1M drawers and 1M facts, release, ms per count (Swift / Rust): span count 8% owed 7.7 / 7.7 → 1.3 / 1.4, 100% owed 84 / 101 → 15 / 15; holder count with 100k holders 49 / 48 → 1.2 / 1.3; fact count 100% owed 21 / 22 → 14 / 13. No index or schema change.

### 3.34.0 -- 2026-10-08

Span-encode debt indices, both ports. Four partial indices, each declared from the same predicate value its read is built from (`spanIndexDebtPredicate`, `factVectorDebtPredicate`): `idx_drawers_span_debt` (`tombstonedAt`, `id`) and `idx_drawers_span_debt_count` (`tombstonedAt`, `operationalBitmap`) over active, non-empty drawers with bit 27 clear; `idx_kg_facts_vector_debt` (`id`) and `idx_kg_facts_vector_debt_count` (`g_state_cluster`, `operationalBitmap`) over active facts with bit 14 clear. Each page index keeps id order, so `spanIndexDebtBatch` / `factVectorDebtBatch` read the page from the cursor and stop at the limit, never sorting the debt; each count index carries no id, so `countSpanIndexDebt` re-checks content in row order and `countFactVectorDebt` reads no table row. Without them, at 1,000,000 rows the drawer page and count each read every live drawer (about 65 to 90 ms whatever the debt) and, with no fact debt, the fact page walked the whole primary key (about 490 ms). With them both pages cost under 1 ms at any debt and both counts cost the number of owed rows; the drawer count at 100% debt stays an all-rows read (about 100 ms). Results unchanged; index-only (schema version 23, created on open and by `mootx01 upgrade`).

### 3.33.0 -- 2026-10-08

Retired-fact holder index, both ports: `kg_facts` gains the partial index `idx_kg_facts_vector_holders` on (`g_state_cluster`, `id`) `WHERE` the holder predicate (Cluster B/C and bit 14 set), declared from the same predicate value `retiredFactVectorHolders` and `countRetiredFactVectorHolders` query with. Without it SQLite answered the holder page's `ORDER BY id LIMIT n` by walking the whole primary-key index and testing every row's bitmap, a full kg_facts scan on every span-encode batch while holders are few, which is the steady state; with it both reads cost the number of holders. Index-only: no column changes, the schema version stays 23, and every open (`mootx01 upgrade` included) creates declared indices `IF NOT EXISTS`, so populated estates gain it on their next open. Results are unchanged.

### 3.77.2 -- 2026-10-07
Fact-state sync design revision 2.1 (accepted with conditions 1-4). Withdrawn heads the D3 order; a queued
row carries its newest audited event id; a revision reads both tables; the drain is one transaction; both deletes of
register rows are sync-tagged or refused without a tombstone; `retractions` returns at once for the table.

### 3.77.1 -- 2026-10-07
Fact-state sync design revision 2 (review conditions 1-11 applied). The carrier is a grow-only
set keyed by event id (appendOnly), not a remoteWins register; the seam stores every well-formed row and moves the fact
only where a lifecycle edge exists and the fact is under the sync ceiling; register rows leave only with their fact;
filing honours a held register; the writer set is closed and listed; the upgrade queues audited changes only; schema
skew stated. Open rulings R1 (filing state) and R2 (review bit 15).

### 3.77.0 -- 2026-10-07
Design. § FACT_STATE_SYNC: a fact's
state change travels as a `kg_fact_states` row with a revision; rows merge by (revision, state rank, event id) at the
inbound seam; the seam moves a held fact through the gate as `stateFromPeer` and never into accepted; the GLK receiver
agrees with a recorded state; existing SQLite estates queue their pre-build changes for publication.

### 3.76.0 -- 2026-10-07
`ManifestRows` / `manifest_rows` never removes a typed
`ManifestKey`: the call is refused with nothing removed.

### 3.75.0 -- 2026-10-07
Both ports. § Scope, the `Estate` metadata surface: `ManifestRows` (Swift) /
`manifest_rows` (Rust) read the manifest rows whose key a predicate accepts and remove a list of keys in one
transaction over a bare `Storage`; a storage without LocusKit's schema reads empty. User-owned preferences are not
manifest rows (GENIUSLOCUSKIT_SPEC 4.100.0). No schema change.

### 3.74.3 -- 2026-10-07
§ S-3, *At the sync seam*: only a refused tombstone leaves an
engine's skew queue; a transient replay failure keeps it queued.

### 3.74.2 -- 2026-10-07
§ S-3, *At the sync seam*: a non-null
`tombstonedAt` is an erase marker on its own; the held drawer is looked up by every spelling of the sent id; a row gone
here by either marker is skipped; tombstone arms delete in one transaction; the ceiling's silent guard comes first for
a drawer above the ceiling; a refused tombstone leaves the skew queue. § INBOUND_DEVICE_LOCAL_BITS names the S-3 step
in the seam's order and no longer says everything else forwards.

### 3.74.1 -- 2026-10-07
§ S-3, *At the sync seam*: the disagreement after a refused erase
lasts until the row is written again on the refusing device, not until the erasing peer upgrades; a CloudKit zone and a
freshly synced device never receive the kept row.

### 3.74.0 -- 2026-10-07
Both ports.
- § S-3 protects the row, *At the sync seam*: the inbound seam refuses a peer's tombstone or expunge of a drawer this
  device knows was ever accepted, inside the transaction that would apply it, with
  `InboundSyncStorage.everAcceptedEraseRefusal` / `inbound_sync::EVER_ACCEPTED_ERASE_REFUSAL`; the engines count it as
  a conflict. This replaces the per-device statement that a peer's tombstone is applied.
- § operationalBitmap bit 31: every writer of the column reads it inside the transaction that writes it back (the
  Swift consolidation writers; the Rust flag writers, dataset content patch, consolidation and fold-in).

### 3.73.1 -- 2026-10-07
The tunnel restamp keeps the tunnel's own stored tier
as a floor as well as the endpoints', so a repair never lowers a tunnel's tier.

### 3.73.0 -- 2026-10-07
Both ports.
- § FACT_SOURCE_REGRADE, the local tunnel writers: one stamp-and-check for every tunnel writer, storing the highest of
  the caller's tier and the endpoint tiers, an off-tier endpoint read up. The inline copies are gone, including the
  Rust fold-in's post-insert restamp of its supersedes tunnel. Swift `addTunnel` and tunnel capture return the stored
  tunnel.
- B-8b: the lineage chain is read inside the expunge transaction; a sibling without a hyphenated UUID id is refused
  and the target is still erased; a sibling's tier is decoded up at the ceiling; `ExpungeOutcome` gains
  `scrubbedIDs` / `scrubbed_ids`, which the Estate wrappers and GLK use instead of a second lineage read.
- The Swift orphan seal (`sealExpungeOrphanForSweep`) reads the row and appends its event in one serializable
  transaction, as Rust does.

### 3.72.2 -- 2026-10-07
The front-matter description summarises 3.72.0 and 3.72.1 (correctness review r2 finding 4).

### 3.72.1 -- 2026-10-07
The KGFact operational bits 17-36 note says a demotion's
event records the floor through the gate. § FACT_SOURCE_REGRADE: a refused arrival demotion refuses the whole inbound
row in both ports; the demotion's name is registered for `contest` in SubstrateLib; demotion refusals name no fact or
value on arrival.

### 3.72.0 -- 2026-10-07
The source re-grade demotion, on a held fact and on an arrival, is admitted
by `AuditGate.admit` with its event name `contestFromSourceRegrade` and reason, against a demotion vocabulary that
declares the floor bits 17-36 (§ FACT_SOURCE_REGRADE). The event bytes are unchanged apart from the Swift event ID,
now the content ID. The two direct demotion writers are gone. Every LocusKit gate caller passes its event reason
into `admit` (SUBSTRATELIB_SPEC 1.5.0).

### 3.71.1 -- 2026-10-07
Review fixes to 3.71.0.
- security review 1: in both ports the tombstone guard reads every row the tombstone matches, not one. Before, a normal
  twin of a key under another letter case could carry the delete onto a secret row.
- design review F1b: the precondition for syncing proposals, associations or learned_references.

### 3.71.0 -- 2026-10-07
Both ports.
- § INBOUND_DEVICE_LOCAL_BITS, Where the seam sits: Rust gains the inbound sensitivity ceiling,
  `locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage`, over `InboundSyncStorage`. It carries
  Swift's inbound refusals in Swift's order and the tombstone guard. Its outbound half is Swift only.
- § The ceiling, both ports: there are six tables. Both ceilings gain a fourth refusal, an undeclared value or I-22
  on every table, after the ceiling comparison. Before, Swift admitted such a row on proposals, associations and
  learned_references. The behaviour is pinned by the shared case list `sensitivity_ceiling_v1.json`.
- The Rust ceiling refusal is `ConstraintViolation` naming no value.

### 3.70.0 -- 2026-10-07
Both ports.
- B-7c: the accepted UUID text, exactly 36 bytes, hyphenated, either case, through one parser per port (Swift
  `RowKeyDerivation.uuid(fromText:)`, Rust `parse_uuid_text`) at the row key, the merkle node id, the drawer lineage
  decode and the id lookup; Rust refuses the simple, braced and urn forms, Swift a NUL-tailed UUID; no upgrade step.
- § Unset lineage on decode: "the id itself when it is UUID text (B-7c)".

### 3.69.0 -- 2026-10-07
Both ports.
- § ID binding: one public id lookup matching both stored spellings (Swift `LocusID`, `StoragePredicate.idEq` /
  `idIn`; Rust `locus_kit::id_binding`), used by every node-reference lookup in both ports, by GeniusLocusKit in both
  ports and by the daemon's `_fed_peers` reads and writes; writes keep each port's spelling. Name resolution answers
  under the caller's spelling; `preservePhysicalUUIDSpellings` is removed. Rust's earlier claim that its node reads
  matched both cases held for NodeStore only; its drawer-store, roll-up and container reads now match both too. The
  36-byte check, every leg of a widened query, the drawer-id lookups still exact (F-7), the id-scoped recall load.
- § ID binding: the source-scan gate (a `.uuid` / `TypedValue::Uuid` bind, a single-spelling node-reference or grant
  lookup) over LocusKit, GeniusLocusKit and the mootx01 app, both ports. `SensitivityFilteredStorage.retractAndLowerCeiling`
  names a TEXT row id by `RowKeyDerivation` and refuses only an empty id.
- Tunnel read order: `filedAt`, then id, both ports, gated by `TunnelReadOrderTests` / `tests/tunnel_read_order.rs`;
  `tunnelsTo(wing:)` keeps `filedAt` alone (no lens walks it). The scan also sees NodeStore's `col` shorthand and
  predicates split across lines, and names its limit (a table name held in a variable).

### 3.68.0 -- 2026-10-07
Both ports.
- B-7c (new): both ports hash the estate UUID (family seed, estate byte) and the lineage as Swift's uppercase
  `uuidString`; Rust `uuid_text`; the shared vector `drawer_fingerprint_v1.json` pins the bytes.
- § FACT_SOURCE_REGRADE, Upgrade: four transactions; the fingerprint refresh (`DrawerFingerprintRefresh` /
  `drawer_fingerprint_refresh`) rewrites every stale drawer fingerprint once; the access-field repair no longer
  rewrites unset-lineage fingerprints (`lineageFingerprints` / `lineage_fingerprints` removed).
- § Unset lineage on decode: the rewrite is the fingerprint refresh's.

### 3.67.4 -- 2026-10-07
Review round 6 (correctness review finding A). § S-3 protects the row: an already tombstoned sibling skips the check, as the
target does.

### 3.67.3 -- 2026-10-07
Review round 4 (correctness review finding 1). B-8b names the gate's third sibling refusal (a corrupt row) next to the ceiling and
S-3.

### 3.67.2 -- 2026-10-07
Review round 2 (correctness review finding 5). § operationalBitmap bit 31 names the real reason no capture sets the bit: every
capture seam keeps frame flags through `captureMask`.

### 3.67.1 -- 2026-10-07
Review round 1 (correctness review, security review, design review). Bit 31 goes through the gate: vocabulary slot `ever_accepted`, set as a
second write in the state move's admission, kept by gated operational writes. § S-3 protects the row states the
per-device boundary.

### 3.67.0 -- 2026-10-07
Both ports.
- § S-3 protects the row: `expungeGated` / `expunge_gated` refuses a drawer that was ever accepted, as target
  (`disciplineViolation` with reason `S-3: a drawer that was ever accepted is never expunged`) and as lineage sibling
  (refused, byte-identical). The test covers the current state, bit 31 and the audit trail.
- § operationalBitmap bit 31 `everAccepted`: set by the state writer on a move into or out of accepted. It is sticky,
  has no vocabulary slot, and is carried and kept by the inbound seam.
- B-8b: the second sibling check is S-3, not the gate's accepted edge.
- § FACT_SOURCE_REGRADE "Why contested": the open ruling K1 is resolved.

### 3.66.1 -- 2026-10-07
Review round 1 (correctness review FAIL 1-3 and finding 4; design review conditions). The inventory snapshot decodes an unset lineage to
the row key in both ports. A Rust reanchor the gate refuses creates no node. The Rust orphan seal reads the row once,
inside its transaction. Rust `capture_tunnel` errors when it cannot read back the tunnel it filed.

### 3.66.0 -- 2026-10-07
Both ports.
- § FACT_SOURCE_REGRADE, Refusals: the seam applies I-22 to tunnels (`readableTunnelAdjective` /
  `readable_tunnel_adjective` are removed; tunnels use `readableAdjective` / `readable_adjective`). The local tunnel
  writers refuse an unfileable bitmap, and Rust `add_tunnel` stamps the endpoint tier as Swift does.
- § FACT_SOURCE_REGRADE, Upgrade: the access-field repair writes a secret and public tunnel private, counts and logs
  the rows it writes into a forbidden combination, and rewrites stale unset-lineage fingerprints.
- B-8b: Rust `expunge_gated` reads, gates and writes in one transaction, and Rust `reanchor_gated` reads inside its
  transaction, as Swift does.
- Unset lineage on decode (new): an empty stored lineage decodes to the drawer's row key in both ports.

### 3.65.1 -- 2026-10-07
Review round 1 (security review findings 1 and 4). Upgrade, the trail-cleared note: it marks the facts whose floor the today
reading would have kept; a forged pair under a source tightened since clears a floor neither reading keeps, unmarked;
a later repair matches the note by actor, verb and suffix.

### 3.65.0 -- 2026-10-07
Upgrade, the lax-fact re-grade: when the floor read against the source at
filing clears a field the reading against the source today would have floored, the event reason carries the
trail-cleared note naming the fields, and the step counts those facts and fields (`Counts.trailCleared`,
`trailClearedFields` / `LaxRepair.trail_cleared`, `trail_cleared_fields`). R-5T B stays applicable later from these
notes.

### 3.64.1 -- 2026-10-07
Review round 1 (correctness review, design review). B-8b and § FACT_SOURCE_REGRADE: S-3 bars only the direct accepted to tombstoned edge;
a row that has left accepted is tombstoned from its new state (open ruling K1). The floor repair keys on
`contestFromSourceRegrade`; the derivation receiver's contested-agrees rule reads the stored state alone (O3). The
supersession cascade still skips accepted rows by its own predicate. An arrival demotion is checked again over the row
as written.

### 3.64.0 -- 2026-10-07
§ FACT_SOURCE_REGRADE, Why contested: the SubstrateLib lifecycle table
that `AuditGate` and `DrawerStateValidator` read carries accepted to contested, superseded, withdrawn and decayed, as
cookbook §9.3 and the §10 verb table do; accepted to tombstoned stays refused (S-3). Estate contest, supersede and
withdraw, `withdrawKGFact` / `withdraw_kg_fact` and a decay through `mutateState` now admit an accepted row. The fact
demotion, held and on arrival, passes the table check (`demoted` throws / returns the automaton's error); the
re-grade and `setSubject` events move no state and write directly.

### 3.63.0 -- 2026-10-07
§ ID binding. A LocusKit id binds as the text its TEXT column stores; Swift
binds through `TypedValue.idText(_:)` (uppercase, the bytes SQLite already held), so a Swift LocusKit estate opens and
runs on PostgreSQL. Rust GeniusLocusKit's wing-lexicon node walk drops its `TypedValue::Uuid` arm and probes both
text spellings only. Ids are not case-folded on write. ConvergenceKit's sync row identity is named as the open exception.

### 3.62.4 -- 2026-10-07
Review round 4 (security review r4 finding 1). Upgrade, the source at filing: an observability event is skipped only when
its actor and its verb are both GeniusLocusKit's, so an owner or agent named `grant-audit` is still read.

### 3.62.3 -- 2026-10-07
Review round 3 (design review advisory, security review r3 finding). Upgrade, the source at filing: the walk skips GeniusLocusKit's
observability events (`sensitivity-audit`, `grant-audit`), whose placeholder bitmaps would otherwise break the chain
for any drawer read under a grant; the clock-skew case names a replicated event of the same estate, since no peer sync
path delivers audit events.

### 3.62.2 -- 2026-10-07
Review round 2 (design review K1-K2, security review r2, correctness review FAIL 3). Upgrade, the source at filing: a first event after the
filing is read only when it is a capture; the trail reading's trust boundary is stated (it trusts the estate's audit
log; a consistent forged chain is not detected); the fallback note reads "the source's audit trail does not give its
access at filing".

### 3.62.1 -- 2026-10-07
Review round 1 (security review finding 1, design review C1-C4, correctness review finding 7). Upgrade, the source at filing: the drawer's audit
trail must replay to its row, or the floor is read against the source today; with no event at or before the filing
the first event is read; an event in the filing's millisecond counts as before it, and clock skew is bounded; a floor
read today is noted on its event (`floorReadTodayNote` / `FLOOR_READ_TODAY_NOTE`); the step never loosens a relaxed
fact, which follows its source from the next change.

### 3.62.0 -- 2026-10-07
Upgrade: the lax-fact re-grade reads the floor of a fact filed before
3.57.0, and a floor recorded whole, against the source's access at the fact's `filedAt`, taken from the source
drawer's audit trail (`sourceAccess(at:trail:)` / `source_access_at`); it falls back to the source today when the
trail holds no event that early, and counts the written facts that fell back (`LaxFactRegrade.Counts` /
`LaxRepair`). An unrecorded floor that differs from the today reading is recorded by the step. Floors carrying bit 36
are not re-derived. The live re-grade's reading is stated; PostgreSQL 1.1.x facts stay forward-only. The residues of
the 3.59 reading are removed except where the floor falls back.

### 3.61.3 -- 2026-10-07
Review round 3 (correctness review finding 3). Upgrade: the access-field repair logs the count of drawer rows it repaired but could
not decode, whose stored fingerprint it kept.

### 3.61.2 -- 2026-10-07
Review round 2 (correctness review FAIL and findings 1, 4; security review R2-1). Upgrade: the repair event's reason names its cause (an
undeclared value, or I-22 on a declared row); a drawer row that does not decode is still repaired and keeps its stored
fingerprint. The front-matter description lists 3.61.0-3.61.2.

### 3.61.1 -- 2026-10-07
Review round 1 (correctness review FAIL 1 and findings 3, 6, 7; security review findings 1, 3). Refusals: the Swift ceiling also refuses an
`adjectiveBitmap` sent as anything but an int or bitmap, on every table. Upgrade: the access-field repair refreshes a
repaired drawer's `content_fingerprint`, writes a declared secret-and-public drawer or fact private, and keeps a
tunnel's exportability. Refusals, tunnels: the local tunnel writers are named as writers that can file an undeclared
value (correctness review finding 4).

### 3.61.0 -- 2026-10-07
Both ports.
- § FACT_SOURCE_REGRADE, Refusals: the seam refuses an undeclared trust raw (above 6) on drawers and kg_facts, and
  refuses a tunnel with an `adjectiveBitmap` sent under another letter case, off the tiers or with an undeclared
  trust. `addKGFact` / `add_kg_fact` refuse a non-tier sensitivity, an undeclared trust and secret with public; the
  "unchecked, by convention" text is gone. The Swift ceiling refuses `adjectiveBitmap` under another letter case on
  every table. The local tunnel writers are listed.
- § FACT_SOURCE_REGRADE, Upgrade: the access-field repair runs first in the fact source re-grade repair.
- The Rust gated column write reads the stored row inside its transaction, as Swift does; no
  contract change.

### 3.60.1 -- 2026-10-07
- B-7b: the preconditions (never inside an open storage transaction; one fingerprint row per transaction, so no
  deadlock) and the open defect of a rebuild racing a live update (both unsafe directions; ruling R-RB3-REBUILD) are
  stated.

### 3.60.0 -- 2026-10-07
Both ports.
- B-7b (new): each container fingerprint OR-in and AND-in of one row is one storage transaction. The row's `updatedAt`
  is updated first, taking the PostgreSQL row lock; a missing row is INSERTed, and a duplicate-key race retries. Before,
  the update read the row and upserted it with no transaction, so a concurrent writer's bit could be lost.
- § DRAWER_STORE_FORWARDING: the Rust PostgreSQL `resolve_node_names` forward is no longer untested; the new live case
  reads wing- and room-scoped rows through it.

### 3.59.0 -- 2026-10-07
Both ports.
- § FACT_SOURCE_REGRADE, Floor: per field. A field is floored only where this device filed the fact stricter than its
  source (`stricterFields` / `stricter_fields`); a field with no floor holds its laxest value (`laxestAccess` /
  `LAXEST_ACCESS`). A locally filed fact follows its source both ways, so a source made public makes it public and a
  source's trust raised raises its trust. An unrecorded floor reads against the source before the write, and the
  first re-grade to read one holding a field records it, in a write of its own when the access is left equal.
- Arrived: the floor is the stricter of the sender's floor (validated, read only through this rule) and the fields
  filed stricter than the held source; with no held source the sender's, or unrecorded. New Convergence bullet with
  the one fail-safe divergent case. Device-local and Consequence bullets replaced.
- Count: `Outcome.heldUp` / `held_up`, logged with the demotion count.
- Audit: the floor-recorded reason. Receiver row check: a floor trust at its laxest excuses nothing.
- Upgrade: the floor of a fact filed before 3.57.0 is per field; floors recorded whole by 3.57.0-3.58.1 are re-derived
  per field, except a demoted fact's.
- § KGFact operationalBitmap bits 17-36 and the FACT_REVIEW bit list name the per-field floor.

### 3.59.2 -- 2026-10-07
Review round 2 (correctness review FAIL 1 and findings A-B, design review K3 and advisory). A live re-grade keeps a whole floor's missing
bit 36, so the upgrade repair still re-derives it; the future-writer rule covers writers out of contested; the
Convergence bullet names the mirror case and scopes the arrival-order agreement to a fact sent no floor; the sender's
floor trust is tied to open ruling R-6.

### 3.59.1 -- 2026-10-07
Review round 1 (design review C1-C4, correctness review FAIL 1-2 and findings 3-5, security review F1-F2): bit 36 marks a per-field floor, so
  the upgrade re-derives a whole floor once and never a per-field one; a demoted fact with no floor recorded takes its
  whole access in the repair; the landing derivation reads the fact as the arrival merge files it and the sender's
  floor trust is not taken, so both arrival orders record one floor; a held-row upsert is raised to its held source's
  access too; `Outcome.summary`; the future-writer rule covers writers out of accepted; both upgrade residues, the
  1.1.x consequence (ruling R-5) and the frequency of the divergent case are stated.

### 3.58.1 -- 2026-10-07
Review round 2 (correctness review finding 3). § operationalBitmap bit 30, *The vault-import rule*: the list of callers names the
consolidation builders, the derived-drawer floor and gated operational writes.

### 3.58.0 -- 2026-10-07
Both ports.
- § operationalBitmap bit 30: new *The vault-import rule*, a LocusKit predicate (`VaultImportRule` /
  `vault_import_rule`) with the importers' actors; the Jev gate refuses a drawer that matches it; the inbound seam sets
  bit 30 on a matching inbound drawer; the upgrade step marks the drawers it matches.
- § bit 18 and § bit 30 *Upgrade*: no upgrade step touches bit 18; the guard text for the 1.2 work is withdrawn.
- `hasFeatureFlag` is a raw AND in both ports.
- § INBOUND_DEVICE_LOCAL_BITS: the vault-import rule at the seam, read on the stored row as well as the incoming one.
- Gated operational writes set bit 30 on a vault-sourced stored row.
- *Derived drawers*: inheritance and LocusKit's floor read vault-sourced (bit 30 or the rule); the rule is for legacy
  rows; `importedFile` is reserved for the three VaultKit importers.

### 3.57.2 -- 2026-10-07
Review round 2 (correctness review FAIL 1). § FACT_SOURCE_REGRADE Floor: an upsert of a held row with no recorded floor records the
held access as the floor before it moves the access, so a tightened then relaxed peer upsert returns the fact to its
filed access.

### 3.57.1 -- 2026-10-07
Review round 1 (security review blocker 1 and findings 2 and 4, correctness review F1 and findings 1-2, design review conditions 3 and 5).
§ FACT_SOURCE_REGRADE: Refusals adds the I-22 refusal; Floor states that a floor never holds I-22, that an upsert of a
held row is raised to its floor, and the rule for future writers of a fact's access bits; gates listed.

### 3.57.0 -- 2026-10-07
O4 A and O5 A, both ports. § FACT_SOURCE_REGRADE:
- New Floor bullet: KGFact operational bits 17-35 record each fact's filed-access floor on this device; a re-grade
  sets each access field to the stricter of the source's and the floor's. Filed here, arrived and demoted floors;
  device-local; the consequence for a source made public or relaxed.
- Write, Trigger and Accepted facts state the floor; Arrival records it; the derivation receiver's trust agreement
  accepts the floor's trust.
- Upgrade: the step becomes the fact source re-grade repair, after the KGFact identity backfill, with the new
  lax-fact re-grade (`LaxFactRegrade.backfill` / `backfill_lax`); the floor of a fact filed before 3.57.0.
- New § KGFact operationalBitmap bits 17-35; the § FACT_REVIEW layout and the identity refresh's never-written list
  name them.

### 3.56.1 -- 2026-10-07
Review round 1 (design review C1-C3 and R-B, security review finding 4). § operationalBitmap bit 30:
- The grow-only contract: a gated operational write keeps a held bit 30, and the section now states the consequences
  (OR merges, no unmark in a synced estate, permanent marks, the upgrade's unaudited direct write).
- LocusKit consolidation and fold-in refuse a vague drawer that lacks an input's bit 30.
- The upgrade step's bit-18 clause must be deleted before 1.2 gives bit 18 a meaning.

### 3.56.0 -- 2026-10-07
Both ports.
- New § operationalBitmap bit 30: `isVaultClass` / `IS_VAULT_CLASS` is the vault-class mark (writers, capture seam
  `captureMask` / `CAPTURE_MASK`, the `vault_class` write-gate vocabulary slot, the Jev gate reader, lifetime, sync,
  upgrade).
- New rule, *derived drawers*: privacy marks inherit. A consolidation output carries the strictest sensitivity, is
  born private, and carries bit 30 when any input does. A branch, promote or merge copy keeps bit 30 through
  `captureFeatureFlags` / `capture_feature_flags()`.
- § bit 18 is reserved and inert again (§ operationalBitmap bit 18: isLockedZone, reserved); the 3.54.0 vault-class reading of bit 18 is withdrawn.
- § INBOUND_DEVICE_LOCAL_BITS: bit 30 is carried, and the seam keeps a held mark.
- § encoder span index: the "bits 28-30 stay free" line is corrected.

### 3.55.3 -- 2026-10-07
Review round 3 (correctness review finding 1). § FACT_SOURCE_REGRADE: the trust bullet records that the typed reader decodes a
raw above 6 as verbatim, while the filters read it as least trusted; a ruling is open.

### 3.55.2 -- 2026-10-07
Review round 2 (security review blocker and finding, correctness review findings 2 and 4-5). § FACT_SOURCE_REGRADE: the inbound seam
refuses a governed column sent under another letter case; `stricter` takes the higher trust raw uncapped, the order
`tightens` reads; the I-22 sentence names how `stricter` keeps it; gate wording.

### 3.32.0 -- 2026-10-07

§ Indexed lineage lookup: `DrawerStore.drawers(carryingLineages:)` /
`drawers_carrying_lineages` returns the fully hydrated rows of the asked lineages, of
every state, by the same indexed bounded `IN` lists as `occupiedLineageIDs(among:)`
(cost O(rows carrying the lineages)). The resumable JSON import reads the rows of the
lineages `occupiedLineageIDs(among:)` reported to tell a record already imported
unchanged from one that diverged. Both ports; no schema change.

### 3.31.0 -- 2026-10-07

§ Indexed lineage lookup: `DrawerStore.occupiedLineageIDs(among:)` /
`occupied_lineage_ids` reports which of a caller's lineages the estate already
carries without scanning the estate. A lineage is occupied when ANY drawer row
carries it (live, withdrawn, erased, absorbed constituent; every trust and
sensitivity level; whatever its bitmaps say), because reusing any existing lineage
would put two records under one identity. The cost is bounded by the rows carrying
the asked lineages (`idx_drawers_lineageID`, `IN` lists of at most 900 bound values),
never by estate size, and no row limit can truncate the answer. Both ports; no
schema change.

### 3.55.1 -- 2026-10-06
Review round 1 (security review 1-3, correctness review 3, design review). § FACT_SOURCE_REGRADE: a demoted accepted fact takes the stricter
of its own access and the source's on each field, never a wholesale copy, so a withheld relaxation never arrives
through a later tightening (live, inbound, upgrade). A `kg_facts` row whose `id` or `sourceDrawerID` is not text is
refused at the seam. The receiver agreement states that any contested copy agrees. The § 9 state axis points to the
accepted-to-contested edge.

### 3.55.0 -- 2026-10-06
Both ports. § FACT_SOURCE_REGRADE: a source write that tightens
access (sensitivity rank up, exportability leaves public, or trust raw up) contests each accepted fact it would
tighten (cookbook §9.3 accepted to contested), with its own `contestFromSourceRegrade` event before the
`regradeFromSource` event; a relaxation never touches accepted facts. The same holds at the inbound seam for a held
drawer, a drawer arriving after its facts, and an accepted fact arriving under a stricter held source. The derivation
receiver agreement accepts a contested copy of an accepted artifact fact. `apply` returns `Outcome`, and the demoted
count is logged. A `mootx01 upgrade` step (`AcceptedFactRegrade.backfill` / `backfill_accepted`) applies the rule
once to SQLite estates; PostgreSQL is forward-only.

### 3.54.0 -- 2026-10-06
New § operationalBitmap bit 18: `isLockedZone` / `IS_LOCKED_ZONE` is the
vault-class mark, written by vault import and by the upgrade backfill and read by the Jev judge's gate. The bit's
position is unchanged; its doc comment says what writes and reads it, both ports. The section records the open ruling
on its overlap with the 2026-07-30 read-only-lock reservation (§ operationalBitmap bit 18: isLockedZone, reserved).

### 3.53.1 -- 2026-10-06
Review round 1 (correctness review, security review). § FACT_SOURCE_REGRADE Refusals names who holds the tier rule (the gate on drawer
writes; convention for the public `addKGFact` / `add_kg_fact`) and that the Swift ceiling's own refusal names the raw;
the gates cover a pending fact and a raw above secret.

### 3.53.0 -- 2026-10-06
Both ports. § FACT_SOURCE_REGRADE: a
change to any access field (bits 6-23) re-grades the source's facts, so an exportability-only correction now does,
locally and at the inbound seam. An identical `correctExportability` on an active drawer writes nothing, as the
other two corrections. The inbound seam refuses a drawer or kg_facts row whose sensitivity field is not one of the
four tier raws, as a constraint violation naming the field and never the value.

### 3.52.0 -- 2026-10-06
Both ports. New § KGFact operationalBitmap bit 16 (`isJudgedByJev`):
set when the Jev judge decided the fact. The extraction axes (`extractionAxesMask` / `EXTRACTION_AXES_MASK`) are
bits 0-12 and 16, so an identity refresh rewrites the judge bit and its audit snapshot carries it; bits 17-62 are free.

### 3.51.1 -- 2026-10-06

Review fixes. § INBOUND_DEVICE_LOCAL_BITS: the
structural gate requires `SensitivityFilteredStorage` at every engine site (a bare `InboundSyncStorage` only by a
named, empty allow-list) and scans `packages/` alone when the app trees are absent. § DRAWER_STORE_FORWARDING: the
PostgreSQL `resolve_node_names` fix and the `operationalAND` healing on open are stated.

### 3.51.0 -- 2026-10-06

§ INBOUND_DEVICE_LOCAL_BITS: Swift
gains the public `InboundSyncStorage`, the twin of Rust's, which applies the device-local bit rule, the arrival rule
and a peer's source re-grade in the same order as Rust; `SensitivityFilteredStorage` keeps the ceiling only and is
built over it, so storage without a ceiling still applies the rules. The converse obligation is replaced by the
structural gate `InboundSyncSiteTests`, which requires the ceiling at every site. New § DRAWER_STORE_FORWARDING:
every Rust `DrawerStore` impl defines every defaulted method; `Arc<dyn DrawerStore>`, `SqliteDrawerStore` and
`PostgresDrawerStore` gain the forwards they lacked, with a source-reading gate. Visible fixes: the Rust subject duty
no longer refuses on SQLite and PostgreSQL estates; on PostgreSQL, `resolve_node_names` now resolves, so wing- and
room-scoped reads return rows (untested here: no PostgreSQL lane).

### 3.50.1 -- 2026-10-06

The receiver agreement refuses a non-canonical stored
sensitivity unless it is the artifact's own raw.

### 3.50.0 -- 2026-10-06

§ FACT_SOURCE_REGRADE:
- the merge decodes ranks (an unknown sensitivity ranks secret; exportability is public only when both sides are);
- a drawer arriving after its facts files them by the tighten-only merge;
- the receiver accepts the held source's whole triple or a row at least as strict as the artifact;
- the trust reason and the local-write race are stated.

### 3.49.0 -- 2026-10-06

§ FACT_SOURCE_REGRADE:
- arrival only tightens: the higher sensitivity, the more private exportability, and the held trust;
- `KGFact.storedAccessAgrees` / `stored_access_agrees` gives the receiver a field-by-field check;
- a drawer not held yet plans a re-grade only when its facts arrived first;
- the reads made before the transaction and the two audit trails are stated.

### 3.48.0 -- 2026-10-06

§ FACT_SOURCE_REGRADE:
- the scope is active, pending and contested, and accepted facts are untouched, so a tightening is never refused;
- the copy is bits 6-23;
- the identical-value no-op applies to active drawers only;
- the seam re-grades a drawer it did not hold, owns the transaction on a direct write, files an arriving fact under
  its held source's access, and refuses an unreadable `adjectiveBitmap`;
- the clock's wall-time read is stated.

### 3.47.0 -- 2026-10-06

New § FACT_SOURCE_REGRADE: a sensitivity or trust change on a
source re-derives the access half of its active-cluster facts, one `regradeFromSource` event per fact, in the source
write's transaction and, for a peer's re-grade, at the inbound seam; identical corrections write nothing. Both ports.
The Estate.mutate adjective axis names it.

### 3.46.1 -- 2026-10-06

§ INBOUND_DEVICE_LOCAL_BITS states the converse obligation: a Swift composition
without `SensitivityFilteredStorage` applies the rule itself; a Rust ceiling wrapper sits above `InboundSyncStorage`.

### 3.46.0 -- 2026-10-06

§ FACT_EXTRACTION: `markFactExtractionSettled` / `mark_fact_extraction_settled`
(bit 28 alone, under the reject mark's guards), both ports, with `Estate` pass-throughs; the Rust
`Arc<dyn DrawerStore>` impl now forwards the settle and reject marks and the rejected count (it reached the trait
defaults, which refuse).

### 3.45.0 -- 2026-10-06

§ INBOUND_DEVICE_LOCAL_BITS: one inbound rule for drawer bits 27, 28 and 29
and kg_facts bit 14, in LocusKit's sync seam in both ports (Swift `InboundDeviceLocalBits` in
`SensitivityFilteredStorage`, new Rust `inbound_sync::InboundSyncStorage`). Drawer bit 27 no longer passes from the
peer; the federation session path gets the rule; a kg_facts bitmap of an unreadable type is refused like a drawer's.
Existing estates are repaired by the span-encode upgrade step already shipped. § FACT_VECTORS_BIT sync text points
here; the bit-14 sync pins run in Rust too.

### 3.44.2 -- 2026-10-06

I-7 names which producers write the full millisecond and that
the GLK consolidation sweep's seconds clock gives a whole-second bound.

### 3.44.1 -- 2026-10-06

I-7: the TEXT comparison is the SQLite
one; the Rust bound producers write full-precision milliseconds, because normalising a whole-second upper bound
floors it and drops the traces earlier in that second.

### 3.44.0 -- 2026-10-06

- I-7: `recalledAt` and every bound compared against it are the millisecond form in both ports; the Rust
  `Estate` recall-trace verbs parse and re-format each time (`InvalidContent` for text that is not RFC 3339);
  `mootx01 upgrade` rewrites whole-second rows. The reader refuses the forms of PERSISTENCEKIT_SPEC I-3.
- § 12.1: the Rust signature takes `&str` bounds, as the code always did.

### 3.43.1 -- 2026-10-06

- I-7 names Swift's one remaining formatter, the ledger's `isoTimestamp`.
- `isoTimestamp` now clamps to 0001..9999 as the Rust codec does, so the ports agree outside
  that range. A NaN or infinite date no longer traps.

### 3.43.0 -- 2026-10-06

I-7: LocusKit Rust formats and parses its text dates through
the now-public PersistenceKit codec `persistence_kit::timestamp`, with no wrapper.
- Removed: the manifest helpers `format_iso8601` / `parse_iso8601` and their calendar functions, the recall
  `epoch_to_iso8601`, and the tunnel ledger's public `iso8601_seconds` / `iso8601_from_millis`.
- Rust GeniusLocusKit now calls the codec's `format_iso8601_whole_seconds` for ledger and recall-trace times.
- Stored text is unchanged for 0001-9999. Out-of-range instants now clamp, as Swift's do.
- Rust's recall date before 1970 is now correct; the old helper's truncating `%` was wrong there.
- No schema change.

### 3.42.0 -- 2026-10-06

I-7: Swift LocusKit reads and writes text dates through
PersistenceKit's `ISO8601`, and the private `LKISO8601` formatter is gone. Text dates before 1582-10-15 now read in
the proleptic Gregorian calendar, the one the writer uses; Foundation's formatter read them as Julian, days off.
The reader now also accepts the whole-second shape. No schema change.

### 3.29.0 -- 2026-10-06

§ Source-mutation observer: the observer is called once per source transaction with every drawer change in write order (`DrawerSourceMutation` / `SourceMutation` values), not once per row; Rust `capture_batch` opens a source batch so a capture batch costs one call in both ports. The observer had no section of its own; this one describes the shipped seam and its new batching.

### 3.41.2 -- 2026-10-05

The 3.41.1 entry states that Rust's
blank-subject refusal shipped in 3.41.0 and 3.41.1 added its test. No behaviour change.

### 3.41.1 -- 2026-10-05

The Swift query copy finds a
header's colon by Unicode scalar, as Rust does. Rust's blank-subject refusal (3.41.0)
gains its test. No schema change.

### 3.41.0 -- 2026-10-05

§ queryFacts: the stored
attribution proof is checked with the receiver's definition in both ports (byte quote
search and comparisons, White_Space blank subject and object, Rust's grounding tokens,
shared token fixture run in LocusKit); Swift `evidenceAvailable` compares bytes.
A fact the receiver accepted from a Rust peer is visible to `queryFacts`. No schema
change.

### 3.40.1 -- 2026-10-05

§ FACT_EXTRACTION, Identity refresh: the claim
match, the refresh's column comparisons and its canonical-value comparison compare text as UTF-8 bytes in
Swift (`DrawerStore.sameText` / `sameValue`), as Rust always has. Swift's `String ==` treated canonically
equivalent spellings as one claim. No schema change.

### 3.40.0 -- 2026-10-05

`SensitivityFilteredStorage` (Swift) gates an
inbound sync write made inside one of its transaction blocks as it gates one
through `rowStore`: the block's row store is its filter over the transaction's
own (PERSISTENCEKIT_SPEC B-2a). The Rust model-store writes are blocks that
write through their own handle.

### 3.39.0 -- 2026-10-05

B-1a: a plain write from another task or thread
while a capture batch is open waits for the batch and runs after it, instead
of joining it (PersistenceKit SPEC B-2a). The storage layer provides this
isolation in both ports; it is no longer a caller obligation.

### 3.38.1 -- 2026-10-05

B-1a: wing
and room nodes a batch creates on demand are created before its transaction and
stay after a rollback; Swift counts gate admits inside the transaction, Rust
emits none; on SQLite the batch holds the write lock for its whole length.

### 3.38.0 -- 2026-10-05

B-1a: a capture
batch is one source transaction, written in input order; the store decides fresh
or superseding per drawer inside it (Swift `DrawerStore.insertCaptureBatch`, Rust
`DrawerStore::insert_capture_batch`). The batch is all-or-nothing on every
backend; audit and HLC order equal input order. The per-group partial-commit
statements are gone. The Rust trait loses `find_active_predecessor`,
`insert_fresh_batch` and `insert_superseding_batch`; Swift loses
`insertFreshBatch` and `insertSupersedingBatch`. § Source-mutation observer
sessions: a batch is one session.

### 3.37.1 -- 2026-10-05

B-1a: a
drawer whose lineage appears earlier in the batch supersedes (two frames of one
new lineage leave one active head); batch captures seed their HLC tick from
`filedAt`; the fresh batch re-checks its no-predecessor precondition; partial
commit, per-group coverage, telemetry and PostgreSQL notes.

### 3.37.0 -- 2026-10-05

B-1a: a capture batch validates every frame
before any write, writes its fresh drawers in one transaction and its
superseding drawers in a second, in both ports. New Rust `DrawerStore` trait
methods `find_active_predecessor`, `insert_fresh_batch` and
`insert_superseding_batch`; new Swift `DrawerStore.insertSupersedingBatch`. The
superseding transaction holds each drawer's successor capture, tunnel and
predecessor flip (the single-drawer cascade, B-2, keeps its own transactions).
§ Source-mutation observer sessions: the open Rust ruling is resolved; a batch
is at most two sessions.

### 3.36.1 -- 2026-10-05

§ Source-mutation observer
sessions: the guarantees (fresh session per closure attempt, serialized
`observe`, `finish` at most once, a nested source transaction gets its own
session) and the open ruling on a Rust single-transaction batch.

### 3.36.0 -- 2026-10-05

Both ports. § Source-mutation observer
sessions: the observer makes one session per source transaction; rows are
reported to `observe`, and `finish` runs once on the transaction's own rows
before commit (skipped when the body throws). The row filter is unchanged.

### 3.35.0 -- 2026-10-05

§ FACT_EXTRACTION, Identity refresh: a re-extracted fact matching
a stored claim inherits the stored id before its artifact is digested and is
refreshed in place with one audit entry; the refresh write set, the preserved
fields (review state bit 15 among them), withdrawn rows staying withdrawn, and
`refreshTransferredFacts` / `refresh_transferred_facts` for transferred results.
Inheritance is scoped to the publication's work key. § Accepted derivation
binding: an existing id naming the same claim is the refresh; a different claim
still refuses. The Rust derivation arm's duplicate
retirement sets bit 14 as Swift and the other arm do. The refresh audit reason's
old result is the marker or the stale binding a repair moves; inheritance reads
bindings by the source's fact ids; § Identity refresh names the columns taken on
the producer's word. No schema change. Both ports.

### 3.34.1 -- 2026-10-02

§ STATUS_COUNTS: `countStatusKGFacts()` / `count_status_kg_facts()` counts every active fact that passes derivation acceptance, provisional or accepted (contract 2.0.0 C17's review state does not filter it); the text said "active accepted", which reads as non-provisional. Wording only, no behaviour change.

### 3.34.0 -- 2026-10-02

Combines the entries of two development lines (one to 3.33.0, the other to 3.28.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 3.33.0 -- 2026-10-02

§ Canonical fact enumeration, Stored payload format: a template
payload `confidence` or `finder_confidence` outside [0, 1] is not a canonical
value (readers skip, the upgrade counts it unreadable, the encoder refuses);
the vector gains the matching `rejected` rows and the accepted
`confidence-token-at-limit` row (a 1,024-byte confidence token). Rust reads
doubles correctly rounded through serde_json's `float_roundtrip` feature, which
replaces its re-read of the two confidences; `json_float_parse_v1.json` pins the
parse in both ports. `values` matches rows by the exact stored `fact_id` text;
B-11b names the case-insensitive `idIn` rule as a query-tier rule.

### 3.32.0 -- 2026-10-01

Combines the entries of two development lines (one to 3.31.0, the other to 3.26.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 3.31.0 -- 2026-10-01

§ Stored payload format. Every number token
must be at most 1,024 bytes long, because Swift's `Double(String)` refuses text
over 16,384 bytes (Rust's parser does not), and the bound also caps parse cost. Its magnitude must be
at most 1e308, since serde refuses values Foundation rounds to the largest
double. A zero must be written without an exponent, because Foundation refuses
some such forms where it decodes them. Both ports apply these rules
everywhere, pinned by `rejected` and `accepted` rows at each boundary.

### 3.30.0 -- 2026-10-01

§ Stored payload format. Both ports run one
strict RFC 8259 recogniser before decoding, so Foundation's extensions
(trailing commas, unchecked values it never reads) no longer make the ports
disagree. A number that overflows, underflows from a non-zero literal or is a
negative zero is refused. Rust reads confidences only under the template
payload key its decoder binds. The vector gains `rejected` rows, `accepted`
decoy rows and an `acceptedEarlier` table.

### 3.29.0 -- 2026-10-01

§ Canonical fact enumeration, Stored payload format. The shape both ports decode identically now also requires:
- valid UTF-8 with no raw NUL, starting with `{`, so no byte-order mark and no
  UTF-16;
- ASCII object keys, unique by bytes;
- plain Int64 integer literals for the integer keys;
- doubles read correctly rounded in both ports.

The identity columns include temporal precision and are compared by bytes in
both ports. The "no read fails after the upgrade" statement now names the rows
present at the pass.

### 3.28.0 -- 2026-10-01

§ Canonical fact enumeration, Stored payload format.
Readers raise the upgrade error only for an earlier-encoding row the upgrade
converts and whose identity columns match; every other row is skipped, so no
row makes a read fail after the upgrade. The error message is fixed text. Both
decoders now share integer, proof, nesting, duplicate-key and NUL rules, pinned by the
vector's `rejected` and `accepted` tables.

### 3.27.0 -- 2026-10-01

§ Canonical fact enumeration gains **Stored payload format**.
`canonical_payload` is Swift's `JSONEncoder` encoding in both ports, pinned by
the shared vector `Tests/Conformance/canonical_payload_v1.json`. Rust now writes
those bytes and decodes only Swift's vocabulary. A row in the earlier Rust
encoding is the typed error naming `mootx01 upgrade` (Swift
`FactQueryError.canonicalPayloadNeedsUpgrade`, Rust
`LocusKitError::CanonicalPayloadNeedsUpgrade`), not a skipped row.

### 3.26.0 -- 2026-10-01

§ Atomic generation publication: the normalization's adjective rule is public on
its own as `KGFact.normalizedAdjectiveBitmap` / `KGFact::normalized_adjective_bitmap`;
the GeniusLocusKit publication guard compares source bitmaps
through it.

### 3.25.0 -- 2026-10-01

§ Atomic generation publication: the derivation acceptance callback's source
guard carries the source's provenance bitmap in both ports (Swift
`FactDerivationSourceGuard.provenance` added), beside its
identity, content, content kind and adjective bitmap. Swift
`KGFact.normalizedForSource` added (the twin of Rust
`KGFact::normalized_for_source`); both ports store published facts in that form.

### 3.24.0 -- 2026-10-01

Combines the entries of two development lines (one to 3.23.0, the other to 3.23.0). The two lines numbered some versions independently, so a version number can appear twice below.

§ FACT_REVIEW and § FACT_VECTORS_BIT state the merged KGFact operational layout: bit 14 is `factVectorsIndexed`, bit 15 `isProvisional`, bits 16–62 free. The accept audit row records only the fact review bits (`KGFact.reviewBitsMask` / `REVIEW_BITS_MASK`): bit 14 and every other non-review bit are masked out of its operational snapshots; the stored row keeps them. § Event-time window: `FactQuery.eventAfter` / `eventBefore` (`event_after` / `event_before`) select facts by event time before paging and bind the cursor.

### 3.23.0 — 2026-09-30

Added § FACT_REVIEW (contract 2.0.0 C17): `KGFact.operationalBitmap` bit 15
`isProvisional` (bit 14 reserved for the 1.1.x line's `factVectorsIndexed`)
and the full bit layout; `acceptKGFact` / `accept_kg_fact`
through `AuditGate` (`mutate` on `feature_flags`, reason `accepted`); the
`FactQuery` review state; the template payload's `confidence` and
`finder_confidence`. No stored-data migration: a clear bit is accepted.

### 3.22.0 — 2026-09-30

§ FACT_EXTRACTION states the fact-extraction source rule both ports now apply:
a drawer owes and may publish extraction while it is not tombstoned and its
state is in the active cluster or is superseded. Debt enumeration, publication,
the rejection mark and the rejected count all use it; the Rust store admitted
the active cluster only and now matches Swift.


### 3.28.0 -- 2026-10-02

§ STATUS_COUNTS: `KGFactStatusCounts` carries `active` only. Both ports' estate status reports every active accepted fact (the Swift number), so the bulk-exportable fact count has no reader and is removed.

### 3.27.0 -- 2026-10-02

§ STATUS_COUNTS: the estate-status drawer and kg-fact counts are COUNT queries (`countStatusDrawers` / `count_status_drawers`, `countStatusKGFacts` / `count_status_kg_facts`, INTERFACE 3.29.0), so `moot_estate_status` reads no drawer row for its counts; a status on the 152,421-drawer membench-nofacts estate loaded every drawer to count them. Both ports.

### 3.26.0 -- 2026-09-30

Every tunnel read anchored on a drawer (`activeTunnelsFrom(drawerId:)`, `activeTunnelsFrom(drawerIds:)`, `activeTunnelsTo(drawerId:)`; Rust `active_tunnels_from_sources`) names every `TunnelKind` as its leading predicate so the planner seeks the compound `(kind_id, sourceDrawerId)` / `(kind_id, targetDrawerId)` indexes. The tunnels table has no single-column index on the drawer columns, so a read anchored on the drawer alone was a full table scan (101,443 rows per anchor on the MemBench estate; EXPLAIN QUERY PLAN, 2026-09-30). `TunnelKind` is `CaseIterable` in Swift and carries `TunnelKind::ALL` in Rust. No schema change; no row is excluded.

### 3.25.0 -- 2026-09-30

The association graph exposes an anchored active-tunnel read (`activeTunnelsFrom(drawerIds:)` / `active_tunnels_from_sources`, INTERFACE 3.28.0): a consumer with a list of source drawers reads their active edges in one call, never one round trip per source and never the estate's whole tunnel table.

### 3.24.0 -- 2026-09-29

The estate exposes the wing-scoped drawer read (`drawersIn(wing:)` / `drawers_in_wing`, INTERFACE 3.27.0) so a consumer never pages the whole estate to find one wing's drawers.

### 3.23.0 -- 2026-09-28

Combines the event-time line's entries (to 3.22.0) with the derived-signals line's entries (to 3.21.3). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 3.22.0 (2026-09-28)

- Schema v23 (event time, ruling 2026-09-28): `drawers.eventTime` is NOT
  NULL and indexed by `idx_drawers_eventTime`; the v22 → v23 hop repairs a
  NULL event time with the row's creation time, rebuilds the table to the
  constraint through PersistenceKit's `rebuildTable`, and adds the index.
  `upgradePath` / `upgrade_path` accepts 10, 19, 20, 21 and 22. The reader substitute
  (`eventTime ?? filedAt`) and the NULL branch of the fingerprint window
  predicate are gone in both ports.

### 3.21.0 (2026-09-28)

- Event time is the only clock recall orders by (ruling 2026-09-28): the
  frame orderings are `byEventTimeDesc` / `byEventTimeAsc` (renamed from
  the capture-time spellings, both ports, no alias), the bitmap evaluator
  and every drawers-table storage page order by `eventTime`, then content,
  then id. Saved time (`filedAt`) is read by the audit trail, the sweep
  watermarks, intake and journal order only.

### 3.20.0 (2026-09-28)

§ FACT_VECTORS_BIT: kg-fact operational bit 14 (`factVectorsIndexed`), the
fact twin of drawer bit 27, the debt signal for a fact's two span vectors
(GENIUSLOCUSKIT_SPEC § FACT_VECTORS). Every insert masks it off;
`setFactVectorsIndexed` sets or clears it; `factVectorDebtBatch` /
`countFactVectorDebt` read the owed set (active, bit clear);
`retiredFactVectorHolders` (paged by id) / `countRetiredFactVectorHolders`
read the retired facts whose rows are still to be deleted (bit set); every
retire in the store
(`withdrawKGFact`, the extraction publication's replacement retire) sets it on
the retired row; `EncoderModelStore.activate` clears it on every active fact
beside the drawer bit 27 clear and keeps it on retired holders;
`SensitivityFilteredStorage` writes an inbound synced `kg_facts` row with it
clear when the row is active and set when it is retired (Swift). No schema change. Both ports. Gate:
`KGFactVectorsIndexedTests.swift`.

### 3.21.3 -- 2026-09-28

Combines the entries of two development lines (one to 3.19.0, the other to 3.21.2). The two lines numbered some versions independently, so a version number can appear twice below.

### 3.19.0 (2026-09-27)

B-11b: `Filter.idIn` / `Filter::IdIn`, a structural-tier predicate naming an
explicit drawer-id set (case-insensitive), and the scope-first candidate load
under it: the recall reads exactly those rows by id, both spellings, no
bounded scan, then runs the chain over them. Both ports. Gate:
`IdScopedRecallTests.swift` / `rust/tests/id_scoped_recall.rs`.


### 3.21.2 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 3.21.1 — 2026-09-28

Template mask clarifications: the registry record of template bits merges and
never replaces (a retired template's bit stays reserved);
`KGFactTemplatePayload.bit` round-trips the extraction payload; an absent
template mask is left out of the cursor filter; a value carrying both a
template payload and an attribution proof is refused.

### 3.21.0 — 2026-09-28

Schema v22 (ADR-037): `kg_facts.template_bitmap` (Int64 template mask, bits
0–62, default 0), `KGFact.templateBitmap` with the encode/decode helpers,
`KGFactExtractionMetadata.templateBitmap`, and the any-of
`FactQuery.templateMask` filter; template facts (canonical payload version 3)
enumerate in both ports. The ladder section now records the existing
v20 → v21 hop (`derivation_result_id`) and the new v21 → v22 hop, and
`upgradePath` treats 21 as an upgrade and 22 as current.

### 3.20.0 — 2026-09-23

Add the canonical fact query, source-history and coverage contracts with Swift/Rust symbols and consumer boundaries.


### 3.18.0 (2026-09-22)

B-11: the scan bound counts admissible rows; the unscoped read widens its
newest-first window until the bound is met by rows the chain admits or the
estate is exhausted, both ports.
B-11a: the recall candidate load is scope-first under an `inWing` predicate
(the wing's own drawers, uncapped, through the store's wing and wing-room
reads) both ports. The estate-wide bounded scan applies only to unscoped
chains.

### 3.17.0 (2026-09-20)

The drained-batch Merkle rollup (`rollupRoomsForDrawers` /
`rollup_rooms_for_drawers`) folds each level once per batch: every touched
chest and room, then every touched wing, then the estate root once. It had
run the whole chain per container, rehashing the estate root over every
wing node once per container; on a wing-per-item estate of 20,137 wings
that was the encode drain's whole time. The single-write path
(`rollupMerkleRoots` / `rollup_merkle_roots`) is unchanged and the batch
path leaves the roots the full recompute produces. Both ports.

### 3.15.0 (2026-09-19)

§ subject debt: a producer's refusal of one drawer is recorded on the row
(`subject_pipeline_version` = `<pipeline>:refused`, subject NULL, `subject_at`
= now, one sealed custody event `subjectRefused`), and that producer's debt
predicate excludes the row while every other producer still counts it. Both
ports. Review finding 2026-09-19: the backfill lane retried the same refused
drawer every cadence and never moved.

### 3.14.0 (2026-09-19)

§ 12: chest names gain a `-hidden` class suffix and a `-<n>` ordinal suffix;
the re-bin deals visible and hidden (restricted, secret by adjective
sensitivity) drawers apart, names a further range at the same low key as its
own chest, and stores every chest's Merkle root and rolls the room up before
returning. Placement selects among chests of the drawer's class. Three review
findings of 2026-09-19: chests collapsed under identical content, hidden
drawers moved visible chest boundaries, and re-binned chests carried no root
so the live room root could omit their drawers. Both ports.

### 3.13.0 (2026-09-18)

- § 12 Chest Merkle roots (ADR-027 D1): a chest carries its own root; the
  room root folds its chests' roots and its direct drawers; a write rehashes
  one container.

### 3.12.1 (2026-09-18)

- § 12 Containers: the per-container reads the composition layer's duties
  run on.

### 3.12.0 (2026-09-18)

- § 12 as landed on both ports: the re-bin's audit marker (`chestRebin`, row
  id = the room node), derived chest ids and in-place revival, every
  room-meaning read resolving through the chest (Merkle subtree roots, the
  rollups, the contradiction endpoint, association labels, inventory
  ancestry, the wing read and the summaries), placement at every filing or
  moving verb.

### 3.11.0 (2026-09-18)

- § 12 placement key: fed the drawer's content fingerprint
  (`ContentFingerprint`, SubstrateML § 5.5d), never the stored structural
  `content_fingerprint`. The 3.10.0 entry's "per-room range table in the
  checkpoint store" was withdrawn before it shipped: § 12 stores no range
  table, a chest's node name is its low key.

### 3.10.0 (2026-09-18)

- § 12 Chests (ADR-026): depth-3 chest nodes below rooms, I-NT-2 max 3, `chestCapacity` 500 / `chestFill` 250, the Morton placement key with a pinned permutation, the per-room range table in the checkpoint store, the whole-room one-pass re-bin with one audit event, lazy chesting of existing estates, reanchor placement by key. Chests are internal; every address stays a room.


### 3.9.0 (2026-09-16)

Bit 29 `factsRejected`: a source the active recipe rejected is settled (bits 28 and 29 together) and forms the rejected corpus; `markFactExtractionRejected` / `mark_fact_extraction_rejected` and `countFactExtractionRejected` / `count_fact_extraction_rejected`; content writes and recipe activation clear bit 29 with bit 28. Both ports.

### 3.7.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 3.5.0 -- 2026-09-13

Added the counted endpoint hydration API and admitted-rows-only result contract
for ranked topK keystones hydration.

Added `BitmapEvaluationResult` / `BitmapEvaluationResult` and
`BitmapEvaluator.evaluateResult` / `BitmapEvaluator::evaluate_result`.
They preserve the admitted recall rows and report only the rows withheld by the
default-injected sensitivity ceiling; explicit sensitivity filters report zero
and never surface withheld rows.

### 3.4.0 -- 2026-09-13

`expungeGated` / `expunge_gated` adds a `sensitivityCeiling` /
`sensitivity_ceiling` parameter (`AdjectiveSensitivity`, default `.secret` /
`Secret`). During the lineage cascade the store reads `bits 6–11` of each
sibling's `adjective_bitmap` and refuses the sibling if its sensitivity tier
strictly exceeds the ceiling: leaving it byte-identical (no content write, no
state write, no audit append, no erasure-ledger entry) and appending its id to
`ExpungeOutcome.refusedSiblingIDs` / `refused_sibling_ids`. GeniusLocusKit's
erase verb passes `.elevated` / `Elevated` so the ceiling in GLK calls matches
the target-level check performed at step 0.5.

### 3.3.0 -- 2026-09-12

`withdrawKGFact` / `withdraw_kg_fact` widened to accept `changedBy` /
`changed_by` (non-empty string, required) and `reason` / `reason`
(optional string). Both ports now route through `AuditGate.admit` /
`audit_gate::admit` with verb `Retract`, writing a sealed audit row
(verb "retract", actor, reason, after-bitmaps with adjective bits 0-5
= 18 Withdrawn, lattice anchor derived from the source drawer or null
if absent) atomically with the bitmap update. The `now` parameter
(Swift `Date`, Rust `i64` millis) was already present and continues to
stamp the HLC.

### 3.1.0 -- 2026-09-08

B-17: the federation posture is the caller's declaration only. The
`MOOTX01_ESTATE_FEDERATE` environment read is gone from both ports; the
host decides from the estate catalog record (registered federates,
transient does not). Rust `Estate::open` is a non-federating open;
`Estate::open_with_federation(store, owner, federate)` carries the
explicit posture. (Superseded in 4.0.0: the Rust posture is the
`IdentityPosture` value, not a bool; see § B-17.)

### 3.0.0 -- 2026-09-05

Schema v19 (Encoder Rerank Program). Added `encoder_models` and
`EncoderModelStore` (`active`, `upsert`, `activate`), `operationalBitmap`
bit 27 `spanIndexed` with `setSpanIndexed` / `spanIndexDebtBatch` /
`countSpanIndexDebt`, and `drawers.ssc_facts` with `setSSCFacts`. Removed
the adornment tables, the adornment store API (§ ADORNMENT_STORE), the
`drawers.adornment` column, the five `distilled*` columns and their API
(`setDistilledRepresentation`, `countUndistilled`,
`roomsWithStaleDistilledRepresentations`, `drawersWithRepresentations`);
LocusKit no longer depends on AdornmentLib (BREAKING; MAJOR). The migration
ladder is one hop, v10 → v19, with `upgradePath(storedVersion:)` as the
refusal gate; bit 19 keeps its assignment with no writer. Both ports.

### 2.5.0 -- 2026-09-04

- Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 2.4.0 -- 2026-09-03

Schema v18 (both ports): `drawers` gains `distilled_source_digest` TEXT
nullable (the SHA-256 hex digest of the complete content the stored
representation was rendered from) as a table column and a v17 → v18
ladder entry (idempotent addColumn). The representation contract is now
five columns that are NULL together or populated together with bit 19:
`setDistilledRepresentation` / `set_distilled_representation` take the
digest and reject an empty one; every content-touching write NULLs all five.
`countUndistilled` and `roomsWithStaleDistilledRepresentations` treat a NULL
digest as stale; `drawersWithRepresentations(pipelineVersion:)` lists only
rows whose converter ID equals the argument and whose digest is present.
Rust gains `rooms_with_stale_distilled_representations`. The column reaches
populated estates through GeniusLocusKit's estate-format 1.3 capsule.

### 2.3.0 -- 2026-08-28

New behavioral contract B-17: federation identity opt-out.
`MOOTX01_ESTATE_FEDERATE=false` (or an explicit non-federating open)
skips the Ed25519 identity step entirely; grant issuance throws on such
an instance. Both ports. Motivated by durable plaintext bulk estates
minting one login-keychain identity entry each.

### 2.2.0 -- 2026-08-26

Sensitivity gate on `activeAdornments`: Restricted/Secret drawers
contribute no rows to the composition projection (review finding
2026-08-26: legacy-migrated adornments rendered for redacted rows).
Storage semantics unchanged; both ports; pinned by AdornmentStoreTests /
adornment_tests.

### 2.0.3 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 2.0.2 -- 2026-08-26

Vocabulary: the § 14 candidate-row citation now
defines SSC = Semantic Search Candle. Terminology only; no schema or
behavior change.

### 2.0.1 -- 2026-08-25

§ 14 wording aligned to ARIA_MCP_SPEC 2.0.0 § 8: the subject is the
second column of the seven-column canonical candidate row (the retired
five-field dense-row spelling with FDC/WikiQID columns removed from the
description). No behavioral change.

### 2.0.0 -- 2026-08-25

Moved adornment text out of Drawer rows into permanent normalized
`adornment_minters` and `adornments` tables. Added runtime zero/one/many
minter activation, computed per-Drawer/per-minter debt, composite-key storage,
and the legacy-column migration. Retired the adornment-required and
engine-family bits.

### 1.27.0 -- 2026-08-24

`AdornmentRequiredBackfill`, populated-estate bit 27 migration.

New idempotent, re-runnable backfill (`AdornmentRequiredBackfill` Swift /
`adornment_required_backfill` Rust) that sets `adornmentRequired` (bit 27 of
`operationalBitmap`) on live, never-adorned drawers written before the adornment
feature landed (v15 → v16). Estates predating v16 have bit 27 = 0 on every
existing row; `adornmentDebtBatch` therefore returns nothing and `AdornmentPass`
never mints adornment for them. This backfill closes that gap.

Predicate: `tombstonedAt IS NULL AND adornment IS NULL AND bitmaskNone(bit 27)`.
Tombstoned rows are skipped (adornmentRequired is intentionally not set on
expunge). Rows with existing adornment text are skipped (they were correctly
processed by AdornmentPass; their bit 27 state reflects the prior mint).
Rows already flagged are skipped (idempotence). Each qualifying row receives
one per-row UPDATE that ORs bit 27 into `operationalBitmap`, preserving all
other bits.

Run ONLY by `mootx01 upgrade`: the sole migration vehicle (Bob's ruling).
Wired immediately after `KGFactIdentityBackfill` in both the up-to-date
early-return path and the full convergence path.

### 1.26.0 -- 2026-08-24

DrawerStore ORDER BY three-column contract.

All `DrawerStore` scan methods that return ordered results now use a
**three-column ORDER BY**: `(filedAt, content, id)` in the ASC variant and
`(filedAt DESC, content DESC, id DESC)` in the DESC variant. This replaces
the prior two-column form `(filedAt, id)`. The `content` column is the
middle tiebreak, making the scan order deterministic even when multiple
drawers share the same `filedAt`. Both the Swift (SQLite backend,
`EstateVerbs.swift`) and Rust (`InMemoryDrawerStore`, `DrawerStore` trait
default) ports are updated. The stale `P4-secfix` comment on the SQLite
scan path was corrected to describe the three-column form.

### 1.25.0 -- 2026-08-23

- Schema §: `adornment` nullable TEXT column added to the drawer row
  (SPEC_ADORNMENT §1). Bit 27 of `operationalBitmap` assigned as
  `adornmentRequired`: set by body-mutating verbs and cleared by
  `AdornmentPass` after a successful write. Bits 28–30 assigned as the
  `adornmentBitmask` 3-bit engine-family × generation code
  (000 = unadorned; 001/011/111 = apple gen1-3; 100/110/101 = non-apple
  gen1-3). Migration: `addColumn("adornment", type: .text, nullable: true)`
  via `mootx01 upgrade` (PersistenceKit idempotent replay). Bit 27 was
  previously listed as free; bits 28-30 newly assigned.
- New estate API: `adornmentDebtBatch(limit:afterID:)` fetches active
  drawers with `adornmentRequired` set. `setAdornment(drawerId:adornment:
  bitmaskCode:)` writes the adornment field + bits 28–30 atomically and
  clears bit 27.

### 1.24.0 -- 2026-08-20

- Bit 26 of `operationalBitmap` assigned as `isAnomalous`: the low-cohesion
  outlier flag (§11.18). `DrawerFeatureFlags.isAnomalous` = `1 << 26`;
  `Drawer.isAnomalous: Bool` is a computed property reading bit 26 of
  `operationalBitmap` directly (bit 26 is above the feature-flags region
  12–23, so `featureFlags.contains(.isAnomalous)` is intentionally false;
  the accessor reads the raw bitmap). Bit 26 is set/cleared by the
  GeniusLocusKit room-cohesion anomaly-flag sweep; LocusKit owns the write
  primitive `Estate.setAnomalousFlag(drawerId:anomalous:now:)` (no audit
  event, no lifecycle field touched: derived-signal write). Bits 27–63
  remain reserved.

### 1.23.0 -- 2026-08-20

- Schema v15: `recall_trace` gains the lane-attribution trio, `door`
  (tool/recipe identity), `composition` (lane composition at trace
  time), `laneRanks` (the target's 1-based per-lane rank packed as a
  canonical JSON object, fixed lane order locus/bm25/hamming/dense).
  All TEXT nullable; NULL means the row was written without attribution
  (pre-v15 rows, plain locus-verb traces). No query text is stored
  (privacy ruling 2026-08-20). Migration ships as ladder entry
  v14 → v15 (addColumn ×3), delivered to populated estates through
  `mootx01 upgrade`. W2.5 Track R(a): the columns make used-trace rows
  attributable to lanes so the optimizer can aggregate per-lane reward
  (Bradley-Terry, cookbook §8.12) without re-deriving lane membership.

### 1.21.0 -- 2026-08-13

- C3 reindex-completion marker: a third informational audit event family,
  `reindexComplete` (estate-anchored like the dream brackets, actor
  `reindex_worker`, reason `session=<id> rows=<n>`), sealed when a
  full-corpus basis retrain finishes. This is the CYCLE tier-3 boundary
  (a row's own novel terms become recallable at the retrain that follows
  its capture). Same no-gate, before == after bitmap contract as A2/A3.
  Alongside it, the audit log gains a public estate-wide page read
  (`auditEvents(after:limit:)` both ports) so the C3/A6 timing derivation
  can scan incrementally from a caller-held watermark instead of
  re-reading an append-only log from zero. See LOCUSKIT_INTERFACE § 17.

### 1.20.0 -- 2026-08-13

- Audit markers (A2/A3): two informational audit event families join the
  trail, `encodeComplete` (one per encode drain unit, anchored on the
  unit's first drawer, actor `encode_worker`, reason
  `session=<id> rows=<n>`) and `dreamStart`/`dreamEnd` (estate-anchored
  dream-cycle brackets, actor `dreaming_daemon`, reason `session=<id>`).
  Both write `before == after` bitmaps and bypass `AuditGate` by the
  `setSubject` precedent (the gate governs bitmap mutations). The reason
  column carries the payload; no schema change. Closes the P2 gap: the
  audit log now records when background encode work ENDS, making INGEST
  time (write-ack to encode-idle) and CYCLE-dreamt derivable from audit
  rows alone. See LOCUSKIT_INTERFACE § 17.

### 1.19.0 -- 2026-08-07

- New § 15: Tunnel review state: `Tunnel.ext` JSON side-car
  column with the `TunnelReviewLedger` tenant (canonical byte-identical
  serialization, unknown tenants preserved, corrupt ledgers fail loud),
  operational bits 14 (`isEndorsed`) / 15 (`isContested`) as computed
  accessors, `Estate.getTunnel` / `Estate.stampTunnelReview` (one-update
  review-state persistence behind the GLK ladder verbs), and
  `respondToTunnel` recording reviewer identity on every transition.

### 1.18.0 -- 2026-08-04

- New invariant **B-26 (custody event)**: `setSubjectRepresentation` /
  `set_subject_representation` seal a `"setSubject"` audit event (actor,
  timestamp, caller's note as `reason`) in the same transaction as the
  trio UPDATE: column write and audit append succeed or fail together.
  Documents why the prior subject text is not carried on the event
  (shape has no text values; subject is content-derived; content is
  separately audited). Closes review finding
  cc90c5dcecb081918c159788e1ffb3d6.

### 1.17.0 -- 2026-08-04

- **v1.22.0 (2026-08-19)**, Filter gains eventAfter/eventBefore (EventAfter/EventBefore in Rust): structured-tier predicates over the drawer's eventTime (two-clock effective capture instant), INCLUSIVE at both edges, a [start, end] window is all([eventAfter(start), eventBefore(end)]). Distinct from the strict createdAfter/createdBefore pair, which reads filedAt. Enables date-indexed grabs (temporal_recall dated arm).

- **Schema v13: the kg_facts identity trio gains a migration ladder entry.**
 Schema v12 declared `addedBy` / `foreignSourceKey` /
  `foreignRecordID` on the `kg_facts` table but shipped no ladder entry, so
  populated v12 estates never gained the columns on open. v13 adds the
  three `.addColumn` operations (TEXT NOT NULL DEFAULT `''`) in both ports.
- **`KGFactIdentityBackfill` (Swift) / `kg_fact_identity_backfill` (Rust).**
  A deterministic, idempotent, re-runnable backfill that moves pre-KH
  `sourceDrawerID` values into the column each belongs in. Four evidence
  rules: local drawer id (`drawers.id` resolution; row kept, the v12
  sensitivity inheritance retro-applied to all-zero-bitmap rows), host
  identity (closed compiled-in set → `addedBy`), foreign palace key
  (injected lineage resolver against `drawers.lineageID` →
  `foreignSourceKey`), triple id (`temporal:*` subject co-import evidence →
  `foreignRecordID`). A value moves only when EXACTLY ONE rule matches;
  anything else is left in place and counted in the returned per-class
  report. Run only by `mootx01 upgrade` (the sole migration vehicle); the
  foreign-key resolver is injected by the app layer because LocusKit does
  not depend on VaultKit.

### 1.16.0 -- 2026-08-04

- **B-8b propagation:** the Estate wrappers no longer collapse
  `ExpungeOutcome` to a bare audit event. Swift `Estate.expunge` and
  `expungeReturningUnsealedEvent` return `DrawerStore.ExpungeOutcome`
  (`@discardableResult` removed); Rust `Estate::expunge` returns
  `ExpungeOutcome`. Binding invariant recorded: no layer reports success
  for an expunge that refused a sibling. B-8a reworded to describe the
  shipped two-method Swift seal surface (stale `sealAudit:` parameter
  claim corrected).

### 1.15.0 -- 2026-08-04

- New **B-8b**: the expunge lineage walk preserves gate-refused (accepted,
  S-3) siblings byte-identical (no content/state/audit/erasure-ledger
  writes) and reports them via the new `ExpungeOutcome` return of
  `expungeGated` / `expunge_gated` so a partial expunge is detectable
  (review finding).

### 1.14.0 -- 2026-08-03

- **`sourceDrawerID` holds a local drawer id or nothing.** The
  field had accumulated three kinds of value that are not drawer ids: the
  MCP host identity, a foreign palace's stable source key, and a palace
  triple's own id. Each now has its own `KGFact` field (`addedBy`,
  `foreignSourceKey`, `foreignRecordID`) and three matching `TEXT NOT NULL`
  columns on `kg_facts` in both ports. The binding invariant is that
  `sourceDrawerID` contains a local drawer id or the empty string, nothing
  else.
- **Rust accepts the empty `sourceDrawerID` sentinel.** `add_kg_fact` no
  longer rejects `""` via `validate_non_empty`, aligning it with Swift's
  `addKGFact`, which has always documented `""` as "not anchored to a
  specific drawer". Sourceless facts are supported in both ports.

### 1.13.0 -- 2026-08-02

Regeneration tiers (progressive recall PR-10). § 14 addition B-25: the
tier-aware debt predicate (subject NULL OR pipeline ∈ a producer's
regeneration list) enforces the trust ladder BY CONSTRUCTION: a
producer lists only tiers below itself, so ai-v1 rows are never
enumerated for the model rider and a producer's own tier is its settled
work. `countSubjectDebt(includingPipelines:)` /
`subjectDebtBatch(limit:includingPipelines:)` with Rust twins
`count_subject_debt_including` / `subject_debt_batch_including`;
zero-arg forms unchanged (NULL-only).

### 1.12.0 -- 2026-08-02

Subject pipeline harness (progressive recall PR-09). § 14 additions:
B-22 (presence debt vs regeneration debt: `countSubjectDebt` is the
NULL-only lane observable; `countMissingSubject(pipelineVersion:)`
remains the producer-contract regeneration count), B-23 (the sweep
enumerator `subjectDebtBatch(limit:)` is deterministic (filedAt ASC,
id ASC) and settled-work skip is structural), B-24 (the AI-facing
register is ONE shared testable gate, `SubjectRegister`: 1–120 chars,
single-line, trimmed, narrative-frame prefix lint; conformance pins
verdicts on both legs and NEVER model output text). Provenance tiers
documented at the pipeline-version constants (ai-v1, minillm-v1,
consolidation-v1, seed-v1).

### 1.11.0 -- 2026-08-02

Added § 14: Subject representation behavioral contracts (progressive
recall PR-01). Five new clauses: B-17 (subject is returned, never
searched/indexed/mathed), B-18 (120-character length contract, both
ports counting characters), B-19 (atomic trio set with pipeline-version
provenance), B-20 (content-write invalidation, the trio NULLs with the
distilled quad), B-21 (NULL subject = backfill debt; no presence bit,
`countMissingSubject` counts NULL + producer-version mismatch). Schema
v12 adds the three nullable `drawers` columns with a v11 → v12
addColumn migration.

### 1.10.0 -- 2026-07-20

- Defined LocusKit as the canonical Drawer content and identity owner in GLK.
- Added the dependency-inversion rule: GLK adapts LocusKit to CorpusKit's
  content-source protocol; neither kit imports the other.
- Added conformance coverage proving Drawer identity preservation and absence
  of duplicated Corpus content.

### 1.9.0 -- 2026-07-16
Added § 13: Dataset handle behavioral contracts. Three new behavioral clauses:

- **B-13 (authorized creation seam: FDC-classifier barring):** `contentKind == .dataset`
  drawers may only be created through `Estate.captureDatasetHandle`. The FDC classifier
  is barred from emitting this content kind; dataset handles are skipped during
  reclassification. The ordinary `capture(_:CaptureFrame)` verb is not a valid path for
  dataset drawers.
- **B-14 (sensitivity floor, v1):** rows in the backing dataset table are expected at or
  below the handle's sensitivity tier. Operator convention only: no per-row enforcement
  yet; MX-TAB-5 will add column-level gating.
- **B-15 (handle lifecycle: withdrawal vs. erase cascade):** withdrawal is belief-state
  only (backing table not dropped). Full erase routes through GLK VerbSurface.expunge,
  which reads `DatasetHandleContent` via `drawerById` BEFORE zeroing the blob, drops the
  backing table, then appends a supplementary `"datasetTableDrop"` audit event via
  `appendAuditEvent`. Contracts `drawerById` and `appendAuditEvent` as GLK-exclusive
  cascade methods.

### 1.8.0 -- 2026-07-16
- **B-9 corrected**: XOR-backward-fold description replaced with the shipped
  implementation, `AuditLogFold.projectStateAt` (SubstrateML, forward-fold
  in HLC order from genesis). `bitmapState` parameter label is `asOf:` (not
  `at:`), type is `HLC` (not `Date`). Wall-clock is not the ordering axis.
- **C-4 corrected**: "XOR-fold (B-9)" updated to "HLC-keyed forward-fold via
  `AuditLogFold.projectStateAt` (B-9)".
- **B-12 corrected**: removed `userConfirmed` from the B-4 default-insertions
  list; B-4 explicitly states no confirmation default is inserted.

### 1.7.0 -- 2026-06-25
Documented the `Estate` consumer metadata surface (`meta`/`setMeta`): the public,
durable, lowest-level key-value primitive over the manifest table that upper
layers (e.g. NeuronKit's dreaming/maintenance daemons) persist their own state
through, rather than reaching around the substrate to a host-owned store
(Interface Rules; resolves the "future verb surface" the manifest accessor
anticipated). See the daemon-state persistence contract and `LOCUSKIT_INTERFACE.md` 1.11.0. Additive, both ports.

### 1.6.0 -- 2026-06-22
GLK_BATCH1: Added `B-1a (batch capture — single transaction)` behavioral clause.
`Estate.captureBatch(_:)` writes all fresh-lineage drawers in a single
`storage.transaction(isolation: .serializable)` via `DrawerStore.insertFreshBatch`,
avoiding the nested-transaction conflict (`StorageError.transactionConflict`) that
arises when per-row `capture()` is called inside a `rowStore.beginTransaction()`
block on a SQLite backend. Frames with an active predecessor fall back to per-item
`addDrawerCovered`. Post-insert coverage and Merkle root rollup match the
single-item `capture` path.

### 1.5.0 -- 2026-06-17
Expanded contract B-1: `capture` now assembles the provenance bitmap (cookbook
§2.5) alongside the operational and adjective bitmaps, writing `confirmation`
(bits 18–23) and `confidence` (bits 24–29) from the two new `CaptureFrame` slots
in addition to the already-written `sourceType`, `provenanceChannel`, and
`provenanceSensitivity`. All five provenance slots default to raw 0, so an
existing caller produces byte-identical zero-provenance drawers; a daemon
capturing already-confirmed content with a known confidence band records both at
birth instead of relying on a later `confirm` mutation or enrichment pass.
Additive and behaviour-preserving; round-trip + default-byte-identity
conformance-gated in both ports (`EstateVerbTests.swift` ↔ `estate_verbs.rs`).
No invariant or recall-default change. (Separately: corrected stale
`BitmapEvaluator.evaluate` doc comments in both ports that claimed recall hands
in `allDrawers()` and that fingerprint pruning § 7.9.4 step 1 was deferred,
container OR-fingerprint pruning has shipped in the recall path and the
evaluator already receives the pruned candidate set; comment-only.)

### 1.4.0 -- 2026-06-17
Added contract B-7a: the per-drawer fingerprint's lattice-block `qidClosureHash`
facet is now live, hashing `FNV.hash16` of the sorted-numeric,
`"|"`-joined transitive P31/P279 ancestor closure of the drawer's `wikidataQID`
(`LatticeLib.QIDClosure`, a pinned offline Wikidata snapshot: runtime never
re-queries). No-QID / no-ancestor rows keep the deterministic null 0, so only
drawers whose QID carries ancestors change fingerprint. Both ports compute it
identically; cross-port conformance preserved. No schema change; no new
invariant: the facet was previously null-by-deferral and is now populated.

### 1.3.0 -- 2026-06-17
Documented that the `propose` verb now stamps genuine proposal provenance. `Estate.propose(_:now:)` wires the three previously hard-zeroed operational axes, `ProposalConfirmationSource` (bits 12–17), `ProposalGeneratedByClass` (bits 18–23), and `ProposalConfidenceBucket` (bits 24–29), from the new `ProposeFrame.confirmation` / `.generatedBy` / `.confidence` slots into the proposal operational bitmap, alongside the existing kind (0–5) and target-object-type (6–11) axes (cookbook §2.4). The bit windows match the read accessors exactly; the three frame defaults (`.human` / `.dreamingDaemon` / `.null`, all raw 0) reproduce the pre-wiring bitmap byte-for-byte. Additive and behaviour-preserving; round-trip + default-byte-identity conformance-gated in both ports. Added the "propose stamps genuine provenance" contract bullet to § 9.

### 1.2.0 -- 2026-06-17
Documented `KGFact` full adjective-axis parity with `Drawer`: `KGFact` now exposes `state`, `adjectiveSensitivity` (`adjective_sensitivity` in Rust), `exportability`, and `trust` accessors over the shared four-axis adjective bitmap (cookbook §2.3 / §5.5), each with the Drawer-matching fail-closed fallback. Added the "KG-fact adjective axes: full Drawer parity" contract paragraph and its shared-bitmap conformance requirement. Additive accessor surface; no schema change, no new invariant.

### 1.1.1 -- 2026-06-17
Clarified the store-backend posture: `all_drawers` and `room_level_fingerprints` are now compile-required `DrawerStore` reads (no trait default) on the Rust leg, matching the Swift surface; the rest of the read surface retains the fail-loud `DatabaseUnavailable` default. Updated the newtype-forwarding-contract paragraph accordingly. No behaviour change; no new invariant.

### 1.22.0 -- 2026-08-19
`SensitivityFilteredStorage` and `SensitivityCeilingError` added to LocusKit as their permanent cross-platform home. `SensitivityFilteredStorage` wraps `any Storage` with a dynamic `AdjectiveSensitivity` ceiling, gating outbound `TableChange` events and inbound sync writes. No new invariant; the security amendment 1 structural mandate (the wrapper must be the EXACT handle passed to `engine.enable()`) is enforced by `SyncController` and `DaemonSyncService` at their call sites. Swift-only: no Rust port required.

### 1.1.0 -- 2026-06-17
Added invariant I-12 (the `ext` forward-compat slot, the forward-compatible ext-slot contract): every persistent entity table carries one nullable `.json` `ext` column, inert in 1.0; `keys` gained it at schema v2. Pre-ship pre-provisioning during the 1.0.0 free-migration window.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 3.0.1 -- 2026-09-06

Removed the stored-distillation dependency from subject invalidation.

### 3.2.0 -- 2026-09-11

Schema v20 (Fact Extraction Program). The v19 to v20 migration hop adds twelve
columns to `kg_facts` (evidenceQuote, evidenceStart, evidenceEnd,
evidenceStartUTF8Byte, evidenceEndUTF8Byte, sourceDigest, extractorProviderID,
extractorModelID, extractorModelVersion, extractionSchemaVersion,
searchProjection, searchProjectionVersion; text columns default to the empty
string, integer columns to -1) and creates the `fact_extractor_models`
registry table. The migration ladder is now two hops: v10 to v19 and v19 to
v20; a v10 estate traverses both, a v19 estate receives only the second.
`upgradePath` accepts 10 or 19 as upgrade floors; 20 is current; all other
values are refused. Added `DrawerFeatureFlags.factsExtracted` (bit 28,
`1 << 28`), included in `clearedOnContentWrite` alongside bits 19 and 27.
Added `FactExtractorModelStore` (`active`, `all`, `upsert`, `activate`) and
`KGFactSearchProjectionBackfill.run` (idempotent projection backfill, caller-injected
projection function and version, run only by `mootx01 upgrade`). New
§ FACT_EXTRACTION section documents the full behavioral contract. Both ports.
No consumer action is required.

### 3.6.0 -- 2026-09-14

B-18 (length contract) restated: the subject cap is 120 grapheme clusters, not
120 characters (which could be read as Unicode scalars or code units). The unit
is grapheme clusters, counted identically by Swift's `String.count` and by the
Rust `locus_kit::drawer_store::subject_length` helper. The Swift port already
counted grapheme clusters through `String.count`. The Rust port counted Unicode
scalars at the capture verb, the storage boundary, and the violations reporter;
this change brought the Rust port to the Swift unit, changing LocusKit Rust
behavior and adding four LocusKit Rust tests that verify the new counting rule.

### 3.19.0 — 2026-09-22

Add accepted derivation binding and representation/scope values with Swift/Rust symbols.

## 9.3.4 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.

## 9.4.0 -- 2026-11-12

- 2026-11-12 — agent-acae8ebb61e8a1702 (PersistenceKit B-25, B-4): LOCUSKIT_SPEC and LOCUSKIT_INTERFACE name the byte-order id-paging indices, the three indices they replace and what an upgraded estate can hold. Documentation only; no code change.

## 10.0.0 -- 2026-11-12

- 2026-11-12 — agent-afb4ba11e139dc8a9 (S-490): LocusKit schema v24: a v23 to v24 hop drops the three uncollated debt indices the _bytes indices replaced, in both ports; the populated-estate proof is the integration test ordered after the v24 set promotes (S-490).
- 2026-11-12 — agent-a778154f3051dac7c (no K or R id cited): the LocusKit SPEC, INTERFACE and AGENTS say schema 24, the six-hop ladder with the v23 to v24 drop of the three uncollated debt indices, and 23 as an upgrade version.

## 10.0.1 -- 2026-11-12

- 2026-11-12 — agent-a874cafe0a0ce9499 (no K or R id cited): LocusKit AGENTS.md drift item 32 cites the real help lines (Makefile and scripts/moot-test) for the CARGO_TEST_ARGS form, and says that form reaches only the unit program; the crate's integration and validation programs land with agent-a3ca97d34357476ac.

## 10.1.0 -- 2026-11-13

- 2026-11-13 — agent-a5101118f7d926353 (R-361, LOCUSKIT_SPEC §12): the spec lets the topology snapshot report a room's chests as unnamed groups of at most chestCapacity drawers, hidden chests unnamed too; a chest is still never an address.

## 10.2.0 -- 2026-11-18

- 2026-11-18 — agent-a73ea0f60e7a7c4fc (I-28, S-167, S-637): LocusKit's DrawerStore draws one estate audit stamp from the store's own HLC generator (`drawAuditStamp(nowMillis:)` in Swift, `draw_audit_stamp` in Rust, both ports); the trait default refuses with DatabaseUnavailable. The SPEC text lands from an orc tree (lk-audit-tick-spec, R-369).
- 2026-11-18 — lk-audit-tick-spec (I-28, S-167, S-637, R-369): LOCUSKIT_SPEC gains the Estate audit stamp section: one stamp from the estate's drawer-store generator for an audit append by a caller outside LocusKit, the send, node id, monotonic and error rules, both ports. Lands from an orc tree, the lane's draft, per R-369.

## 10.2.1 -- 2026-11-19

- 2026-11-18 — lk-hlc-wrap-bound (S-662, R-369; requests #35670, #35673, #35694): LOCUSKIT_SPEC's estate audit stamp states that the stamp orderings hold while the HLC logical counter does not wrap, until the R-295 set lands. The matching INTERFACE bound was reverted from this work order because INTERFACE stays in the lane's own commits (R-369 item 3); the lane adds it in its own commit.

## 10.2.2 -- 2026-11-21

- 2026-11-20 — lk-forwarding-gate-spec (no K or R id): the LocusKit spec's forwarding gate says the named tests check two of the forwards the rule requires, and that their core is in-memory rather than a recording one.

## 10.3.0 -- 2026-11-21

- 2026-11-20 — lk-estate-audit-stamp-spec (S-676): The LocusKit specification states that Swift's estate handle exposes the audit stamp draw, forwarding to the store, for callers that hold only the estate. Rust callers hold the store and call the trait method.
- 2026-11-21 — agent-a85ae6c5ccac801ef (LocusKit, with lk-estate-audit-stamp-spec; no K or R id in the request): the estate exposes one audit stamp draw for a caller that holds only the Estate: `Estate.drawAuditStamp(nowMillis:)` in Swift passes through to the drawer store's generator, so GeniusLocusKit's Swift port stamps audit entries from the estate's one generator. Rust callers keep `DrawerStore::draw_audit_stamp`, now forwarded from its own module with unit tests. The store's comment says which stamps come from its generator and which from the node clock. The interface records the logical-counter bound until the R-295 set lands.

## 10.4.0 -- 2026-11-22

- 2026-11-21 — lk-model-rows-bitmap-spec (no K or R id recorded): the LocusKit SPEC records the is_active flag of the encoder and fact-extraction model registries as an Int64 bitmap whose bit 0 marks the active row; the stored 0 and 1 of earlier estates are unchanged.

## 11.0.0 -- 2026-11-22

- 2026-11-22 — lk-r305-transitional-read-spec (no K or R id recorded; Orc-Moot ruling #38419): the LocusKit SPEC's acceptance-source section states the transitional state: with an installed source LocusKit reads no GeniusLocusKit table; with none installed it reads two of them directly until GeniusLocusKit installs a source. The SPEC and its public twin only; no behaviour change.
- 2026-11-22 — agent-afa761f13b1bceb66 with agent-ae84a6a9545e3fe99 (lk-model-rows-bitmap; no K or R id recorded): LocusKit's encoder and fact-extractor model rows keep their active state in an Int64 state bitmap, with bit 0 as the active flag and computed accessors in Swift and Rust. The Swift stores read and write the bit; no column changes, and existing rows read correctly under bit 0. The Rust rows keep their `is_active` field as a transitional form until the ruling on it is made. The public interface document is updated in both copies (the public twin matches). Tests for the active bit are added in both ports, the store-level ones in the integration group.
- agent-ae84a6a9545e3fe99: agent-ae84a6a9545e3fe99 (Removed: let isActive (packages/kits/LocusKit/Sources/LocusKit/EncoderModelStore.swift), let isActive (packages/kits/LocusKit/Sources/LocusKit/FactExtractorModelStore.swift); Added: let activeFlag (packages/kits/LocusKit/Sources/LocusKit/EncoderModelRow+ActiveFlag.swift), let stateBitmap (packages/kits/LocusKit/Sources/LocusKit/EncoderModelStore.swift), let activeFlag (packages/kits/LocusKit/Sources/LocusKit/FactExtractorModelRow+ActiveFlag.swift), let stateBitmap (packages/kits/LocusKit/Sources/LocusKit/FactExtractorModelStore.swift))

## 12.0.0 -- 2026-11-28

- 2026-11-22 — qonnnuskqtuopsnrmmsyxpxytnxyrzoy (LocusKit, moves and cleanups): the four DrawerStore scanner cases that read the real source tree move to the integration group in Rust; the duplicate descending-order check is dropped in both ports, since the descending order is the reverse of the ascending order that the same test already checks; the fact-derivation acceptance source is split into one public symbol per file in both ports, with the same public names.
- ornqqsyuzwnrsvyuwnqqvvpoyzwnytuv: LocusKit: model registry rows keep a stored state bitmap in Rust, read at bit 0 in both ports (lk-model-rows-bitmap step C)
- wptpqyqypmnkyvsrukovouuwumzlxqqy: LocusKit: seam and backfill refuse an exhausted clock, proven through the public path in both ports (lk-seam-backfill-refusal-zit)
- xypryzqsknmvszzwmkkxwvvwnouymrqv: LocusKit Rust: storage failures reach callers typed. LocusKitError gains Storage(StorageError), raised wherever the cause is storage, so a caller can tell busy from unavailable; DatabaseUnavailable(String) stays for non-storage causes (poisoned locks, missing transaction result, no-storage builders). The map_storage_err, storage_unavailable, db_error and storage_error helpers are removed. Swift already passes StorageError through. Closes GLK K-534 on the LocusKit side (Orc #43079).
- zzonrrwqlvsunntxnmnsmwzlnmrsnkqt: LocusKit: one estate clock per estate uuid for every inbound regrade, audit stamp and holder install (Swift EstateClock, Rust estate_clock.rs); exhaustion refuses with the S-694 clock-exhausted constraint violation. Removes the seam-backfill clock seeds the first squash added.
- ztztqrpqysryzxsklqxqyvnlosoxpqnv: LocusKit: expunge records one erasure_ledger entry per drawer, read by every id spelling (Swift LocusErasureLedger, Rust record_erasure); LOCUSKIT_SPEC carries the R-295 HLC counter carry and refusal, the clock-exhausted seam text, and cites the Temperare rules that replaced retired review rules.
- lmpyssqlsmtykmllmkvuunskonxzmxyk: LocusKit: a verb's gate refusal reaches the caller as invalidContent or disciplineViolation, never as LocusKitError::Storage (Rust fact replacement, fact refresh, fact re-grade and guarded reanchor; Swift unchanged); expunge records the erasure_ledger entry under the stored row's id spelling in both ports.
- vpvyupqkssppxznonlkzqnpmrqtnouun: LocusKit: gate refusals keep detail, rebin, wrapper forwards, parity and erasure follow-ups
- onqmtrrlonvxzmmoumsqskzqpwwxqkvm: LocusKit: node row counts, id spellings from PersistenceKit, audit index comments
- svqomunwuuswxvqmosvksxrnxlvwyqxm: docs(orc): point LOCUSKIT_SPEC at tao.toml, name GLK's fold and marker attempts, regenerate three twins

## 12.1.0 -- 2026-11-29

- ykkmwyuqoupswszvrzvmuvysrsuzqtvl: LocusKit: wrapper storages forward the on-demand WAL checkpoint (Rust and Swift), with SPEC and INTERFACE

## 12.2.0 -- 2026-11-30

- wxxpomsmtzzrxqmovrqvrswyuumswkow: LocusKit: clearSelfAnchoredKGFactSources / clear_self_anchored_kg_fact_sources (both ports; sets sourceDrawerID to empty where a fact names itself and no drawer; no audit event) with SPEC § SELF_ANCHORED_SOURCES and INTERFACE entries; stale cite comments reworded

## 13.0.0 -- 2026-11-30

- nktomryssxoqlsxsmosmylulsulxztlp: LocusKit: remove clearSelfAnchoredKGFactSources / clear_self_anchored_kg_fact_sources (no caller; both ports, its tests, INTERFACE section, SPEC § SELF_ANCHORED_SOURCES, I-8 paragraph, D2 bullet, public twins)

## 13.1.0 -- 2026-12-09

- vynxmnmokmlrwplzrvluqltxpruvqpqk: land vynxmnmokmlrwplzrvluqltxpruvqpqk (zone/LocusKit)
- twkmutnyswsrykwkwylxplwkwokntkqr: land twkmutnyswsrykwkwylxplwkwokntkqr (zone/LocusKit)
- snlkqllwutsnxqrovrqyvzmpvurxrklt: land snlkqllwutsnxqrovrqyvzmpvurxrklt (zone/orc)
- mmzxuyopyxsrtvkkktsyzlkworozmmnu: land mmzxuyopyxsrtvkkktsyzlkworozmmnu (zone/LocusKit)
- qkzmrywmlkmlmxwykmxtoszzpzlkytws: land qkzmrywmlkmlmxwykmxtoszzpzlkytws (LocusKit)
- txtwtzuwymnkmwllnvurruqvwssnuwrz: land txtwtzuwymnkmwllnvurruqvwssnuwrz (LocusKit)
- myxrnwsuprmypknvtvqqxuzvzukqkxzx: land myxrnwsuprmypknvtvqqxuzvzukqkxzx (orc)

## 13.1.1 -- 2026-12-09

- wptoyunrwmkquwsrlolsvmttsyvqzkyq: land wptoyunrwmkquwsrlolsvmttsyvqzkyq (orc)

## 13.1.1 -- 2026-12-09

- ynuzywlrovlqoutonupxnwslytotmurs: orc: spec text for published code. GENIUSLOCUSKIT_SPEC states GeniusLocusKit's batch 2: the stale-handle exceptions under B-2 (the owed reads answer false and 0, the transport and queue mount do nothing, the owed vector encode and lexicon rebuild throw estateNotOpen) and in the error model, serve transport and census, derivation sync with only the access-taking constructor and no allow-all default, and provenance sensitivity read through LocusKit's fail-closed decode for the strict transcript pool and the persisted consolidation, branch and merge tiers. LOCUSKIT_SPEC names that persisted-tier use of the decode. SYNAPSEKIT_SPEC and SYNAPSEKIT_INTERFACE say substrate-types is a Rust dev-dependency used only by test code. Public copies regenerated.

## 14.0.0 -- 2026-12-10

- osxkxtlvyrvyxsxwouorxllwstvkzymw: LocusKit: DrawerStore.init takes now (stage 1 of 3); manifest stamp and clock seed come from the caller

## 14.1.0 -- 2026-12-10

- rpxkulyknmxmuukpwwzvrkrpmvmmxpxm: LocusKit: DrawerStore.init, Estate.create and Estate.open take now (stages 1 and 1b of 3); the open rebuilds fingerprints at the manifest time

## 15.0.0 -- 2026-12-10

- wlkpunrruyqwuksknxmszykrvpyxspry: LocusKit: every LocusKit call of DrawerStore.init, Estate.create and Estate.open passes now (stage 2, own part); the backfill runs and drawerCount take a trailing now (stage 1c)

## 16.0.0 -- 2026-12-10

- osrvkqostkxtnrqvlwvrpnxlmvxnsryp: LocusKit: schema 25, one ladder hop after v24 adds snapshot_registry physical_time, logical_count and node_id (int, not null, default 0, no backfill) in both ports; Rust drops its copy of the registry declaration for PersistenceKit's; tests for the three rpxkulyk findings
- srysztoulpnrqpkkvlsmtqukystruoyx: land srysztoulpnrqpkkvlsmtqukystruoyx (orc)

## 16.0.1 -- 2026-12-10

- qkxkurvomykmlxwqmslrsslnvwwurmzl: land qkxkurvomykmlxwqmslrsslnvwwurmzl (orc)

## 16.0.2 -- 2026-12-10

- uumlkslmsmtslvlssylwpkxxnqvtqsru: docs: LocusKit now stage 3: Estate.open/create, DrawerStore.init and the search-projection backfill take a required now in LOCUSKIT_INTERFACE and LOCUSKIT_SPEC; the fingerprint store's staged now defaults recorded as an open defect

## 17.0.0 -- 2026-12-10

- zpxzsrzuptnrysltlwxmuootslqxkxzu: lk-now-fingerprint: ContainerFingerprintStore rebuildRoom, rollUpWing, rebuildAll, orIn and andInOperational take a required now (no default), eight test calls pass TestInstant.now; LOCUSKIT_SPEC I-6 drops its open-defect sentence. Doc-Level: major (five public Swift signatures lose a default). Fixes sqxxtpquzqpzwkvvurqxzyqvqlzyyoon#2.

## 18.0.0 -- 2026-12-10

- sqnwlpxsnxmszzyvrrtkkorzyqssptos: lk-now-bundle-rollup: BundleMaterializer.rollUpWing(wing:now:) takes a required now (no default); its one test call passes TestInstant.now; the TestInstant doc list names it. Doc-Level: major (one public Swift signature loses a default). FIX-FORWARD: packages/kits/LocusKit/Sources/LocusKit/BundleMaterializer.swift:55 materializeRoom(wing:room:now:) keeps now: Date = Date() while its Rust twin materialize_room (bundle_materializer_methods.rs:41) requires now (sev 2, boundary; LOCUSKIT_SPEC I-6 names only ContainerFingerprintStore, designer to decide whether BundleMaterializer is under I-6).

## 18.0.1 -- 2026-12-10

- utrrpuoyxvquqrynsswylqrtxxsxpswx: land utrrpuoyxvquqrynsswylqrtxxsxpswx (LocusKit)

## 18.1.0 -- 2026-12-10

- qvunktxwrrrrxsvxsouxysloypynyorm: land qvunktxwrrrrxsvxsouxysloypynyorm (LocusKit)

## 18.1.1 -- 2026-12-10

- tzwtvqzyuwzmqmyzwsxpkrwsnxqytuqy: lk-adddrawer-now-required: DrawerStore.addDrawer takes a required now (its last staged Date() default is gone); 302 LocusKit test calls in 85 files pass the instant (TestInstant.now, the Integration target's own TestInstant, or the instant already in scope); LOCUSKIT_SPEC I-6 lists addDrawer among the verbs with a required now and AGENTS.md drops it from the staged defaults, public twin regenerated. Rust add_drawer already takes now: i64 with no default (its only clock read is capture-latency telemetry). Doc-Level: major (internal DrawerStore.addDrawer loses its now default). LOCUSKIT_INTERFACE :2341 is owed by Orc-Moot: internal func addDrawer(_ d: Drawer, now: Date) async throws.

## 18.1.2 -- 2026-12-10

- yupvsoupymslknynlrulorpxwxrwrszt: land yupvsoupymslknynlrulorpxwxrwrszt (orc)

## 19.0.0 -- 2026-12-10

- poqynktsrpwvykyvzyzvsxlqxrruumxk: lk-source-transaction-now: every Swift caller of the clockless DrawerStore.sourceTransaction passes the caller's instant to the now: overload and the clockless overload is removed; DrawerStore.setAnomalousFlag, setSSCFacts, both setFactsExtracted and internal updateDatasetContent take a required now; setSpanIndexed, markFactExtractionRejected, markFactExtractionSettled and insertRecallTraces (and the Estate pass-throughs insertRecallTraces, setSSCFacts, setSpanIndexed, setFactsExtracted) take a staged now: Date = Date(); Rust gains reanchor_anchor_at and patch_dataset_handle_signatures_at (now: i64) with the clockless forms delegating. Tests in both ports prove the instant reaches the row. SPEC I-6 and I-11, AGENTS.md updated with public twin. Doc-Level: major (public store methods gain a required now). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store_inmemory.rs:1770,2038,2068,2497,2536,2604 (sev 3, parity: the Rust twins of set_span_indexed, set_facts_extracted, mark_fact_extraction_rejected/settled, set_anomalous_flag take no now and stamp observer rows with source_mutation_now()). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store_inmemory.rs:2106,2214,2392,2761,2846,2891,2947,3099,4255,4396,6007,6243 and :3263,:3352,:1171,:1267 and gated_column_write.rs:56 (sev 3, parity: Rust twins that already hold a now open the clockless source_transaction, so observer rows read the wall clock; reanchor_anchor_at is met for the HLC only). FIX-FORWARD: packages/kits/LocusKit/rust/src/estate_verbs/drawer_flags.rs:15 (sev 4, parity: set_anomalous_flag discards now). FIX-FORWARD: packages/kits/LocusKit/rust/src/dataset_handle/estate_patch_dataset_handle_content.rs:29-80 (sev 4, parity: writes through plain storage.transaction with no observer while Swift updateDatasetContent observes). FIX-FORWARD: packages/kits/LocusKit/Sources/LocusKit/Estate+ContentDerivedColumns.swift:95 (sev 4: setFactsExtracted(drawerId:ifContentMatches:now:) is staged but has no outside caller; make it required). FIX-FORWARD: packages/kits/LocusKit/Sources/LocusKit/DrawerStore+insertRecallTraces.swift:35 (sev 4: staged, but only the Estate form has outside callers). FIX-FORWARD: packages/kits/LocusKit/Tests/LocusKitTests/CaptureNowTests+Forwarding.swift:38 (sev 4: uses a real SQLite estate, so by rule 11 a ZIT; the runner groups it unit).

## 19.0.1 -- 2026-12-10

- oqmpooqqtzmvwwtnruokpszsvmmlzmmq: land oqmpooqqtzmvwwtnruokpszsvmmlzmmq (orc)

## 19.0.2 -- 2026-12-10

- tnkwsxtvtovkqulntknmnzotutzlpmvq: docs: CORPUSKIT_SPEC and CROSSENCODER_SPEC describe the cross encoder's two-asset fp16 Core AI form (ADR 0026) apart from the one-asset span encoder, and what a directory missing one asset does; LOCUSKIT_INTERFACE labels insertRecallTraces(_:now:) as on DrawerStore and Estate. Doc-Level: major

## 20.0.0 -- 2026-12-11

- zxxtvvrrymwzkwwkynuxunyyxzyxkntn: lk-verb-now-stage2 and lk-source-transaction-now-rust: every Swift verb and store write takes a required now (recall, withdraw, mutate, reanchor, captureDatasetHandle, setSpanIndexed, markFactExtractionRejected/Settled, insertRecallTraces, setSSCFacts, both setFactsExtracted, Estate pass-throughs); Rust drops the clockless reanchor, reanchor_anchor and patch_dataset_handle_signatures; Rust in-memory store source transactions take the callers instant so observer rows carry it (set_ssc_facts, insert_recall_traces and update_dataset_content now observe as Swift does); staged clockless Rust forms with _at twins remain only where another zone still calls them; NEURONKIT_SPEC cites re-pointed; SPEC I-6, C-6, I-11 and AGENTS.md updated with public twin. Doc-Level: docs/reference/LOCUSKIT_SPEC.md major. FIX-FORWARD: packages/kits/LocusKit/rust/src (37 files, about 137 in-zone .mutate( lines, e.g. estate_verbs/tests/mutate_gates.rs:13, tests/fact_source_regrade_tests/support.rs:175) (sev 1, boundary: in-zone callers still use the clockless Rust mutate; move them to mutate_at so only AriaMcpKit rust/tests/aria_v2_withheld_tests.rs:80-81 keeps it). FIX-FORWARD: packages/kits/LocusKit/rust/src/estate_verbs/mutate.rs:20 (sev 3, boundary: the staged clockless mutate reads the clock against I-6 until AriaMcpKit passes now). FIX-FORWARD: packages/kits/LocusKit/Sources/LocusKit/LocusKitSchema+RecallTraceTable.swift:8, RecallTraceItem.swift:5-7, Tests/LocusKitTests/RecallPerfCorrectnessTests+RecallTrace.swift:64 (sev 3: trace persistence is NEURONKIT_SPEC 12.2, not 9 C-15). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store_inmemory/update_dataset_content.rs:24 (sev 3: comment lists bits 19, 27, 28 but CLEARED_ON_CONTENT_WRITE also clears 29). FIX-FORWARD: packages/kits/LocusKit/rust/tests/integration/source_transaction_now_fixture.rs:70-74 (sev 3: the wall-clock window 2023-2035 contains the fixture own 1.7e12 clocks; bound by SystemTime read before and after each call). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store.rs:1057-1058,1151-1152 (sev 4: trait doc says the clockless default delegates, it returns DatabaseUnavailable). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store_inmemory.rs:38-39 (sev 4: header should name source_transaction and source_transaction_at). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store_inmemory.rs:1771,2047 (sev 4: small-files, move the set_span_indexed_at and set_facts_extracted_at bodies to their own files). FIX-FORWARD: packages/kits/LocusKit/rust/src/estate_verbs/recall.rs:48-49 (sev 4: C-15 says only that the reward source reads used). FIX-FORWARD: packages/kits/LocusKit/rust/src/estate_verbs.rs:14-20 (sev 4: staged-form list could name the new pairs). FIX-FORWARD: packages/kits/LocusKit/Sources/LocusKit/Estate+Internals.swift:76,91 (sev 4: test helpers _setProvenance and _setAdjective call Date()). FIX-FORWARD: packages/kits/LocusKit/Sources/LocusKit/Estate+GetDrawers.swift:28 (sev 4: says recall(frame), should be recall(_:now:)). FIX-FORWARD: packages/kits/LocusKit/Tests/LocusKitTests/TestInstant.swift:4-11 (sev 4: setSpanIndexed listed twice). FIX-FORWARD: packages/kits/LocusKit/Tests/LocusKitTests/CaptureNowTests+Forwarding.swift:7-102 (sev 4: real SQLite file, a ZIT by rule 11; runner groups it unit). FIX-FORWARD: packages/kits/LocusKit/rust/src/drawer_store.rs (sev 4, parity: Rust Estate set_facts_extracted requires now while Swift Estate form was staged, Rust store set_facts_extracted is staged while Swift store form is required, Rust Estate mark_fact_extraction are staged while Swift are required; staging follows outside callers, decision for Orc-Moot).

## 20.0.1 -- 2026-12-11

- swoxtmtvmlnyoqrvmmvpvlxolmpsypus: docs: FactExtractionKit Arctic members read Int16 input_ids or Float16 input_hi/input_lo per length; a wrong-form finder member graph fails the load as assetMismatch (SPEC :1246 closes qrsvvtmm#1); Rust refuses a Core AI Arctic member folder as unsupportedPackage; the fp16 live check reports the load path. LocusKit INTERFACE: Swift verbs and store writes take a required now; Rust _at forms and the staged clockless list as the code has them; SPEC I-6 states the DrawerStore trait defaults return DatabaseUnavailable (zxxtvvrr#1 SPEC half). CROSSENCODER_SPEC names the two-asset packer.

## 20.0.2 -- 2026-12-11

- ruktrtmtprsqvqnmpqwvqyullpspqsoq: lk-clockless-mutate-remove: the clockless Rust Estate::mutate is removed (no caller in any zone; mutate_at remains); timestamp_units test passes the fixed MUTATE_NOW instead of the wall clock; recall-trace item docs say traces are opt-in via trace_limit and name the used-bit setters; comments that named mutate.rs now name mutate_at.rs; LOCUSKIT_SPEC I-6 and I-11 and AGENTS.md drop the clockless mutate from the staged forms, public twin matches. Doc-Level: docs/reference/LOCUSKIT_SPEC.md major (a public Rust method is removed). FIX-FORWARD: packages/kits/LocusKit/rust/src/estate.rs:9-10 (sev 3, comment: the nine verb methods list names mutate and reanchor, the methods are mutate_at and reanchor_at). FIX-FORWARD: docs/reference/LOCUSKIT_INTERFACE.md:1330,1633-1634,2033 (sev 2: still describe the clockless Rust mutate as staged; owed by Orc-Moot). FIX-FORWARD: packages/libs/SubstrateLib/rust/src/row_state/transitions.rs:63 (sev 4, another zone: says Estate::mutate, should say Estate::mutate_at).

## 21.0.0 -- 2026-12-11

- wtsysykmyorxyptkrrnklznwqtlnrmwy: land wtsysykmyorxyptkrrnklznwqtlnrmwy (LocusKit)

## 22.0.0 -- 2026-12-14

- rpwkmsztxynyvqsoorltzmokoyokulrx: land rpwkmsztxynyvqsoorltzmokoyokulrx (orc)
- oykymltnmorslknrmosxwtomtpmsxkty: land oykymltnmorslknrmosxwtomtpmsxkty (orc)
- ypwpwvvukqupywrzsplnqnwqrwvykmpk: land ypwpwvvukqupywrzsplnqnwqrwvykmpk (LocusKit)
- xuozrkpsyxtrokyvwyrvtlutovtwkmyn: LocusKit (lk-seam-handed-parity, Orc #65695; lk-inbound-seam-tests-move, Nagatha rider #65691 narrowed by Orc #65709): Swift SensitivityFilteredStorage takes Rust's new/over shape. New public init(over: InboundSyncStorage, ceiling:) uses the seam as handed and reads no clock; init(wrapping:ceiling:now:) is a convenience init that always builds its own InboundSyncStorage with now and delegates to init(over:ceiling:), so a handed seam no longer silently ignores now. The one in-zone caller that handed a seam (InboundDeviceLocalBitsTests+NoSensitivityCeiling.swift:44) uses over:. Rust unchanged: new already always builds a seam and over exists (rust/src/sensitivity_filtered_storage/sensitivity_filtered_storage_inherent.rs:4-11); no in-zone Rust caller hands a seam to new. New SensitivityFilteredStorageSeamTests.swift (red first, then green). ProviderCounter moves to its own file and the regrade setup in InboundSyncClockProviderTests is built once with every assertion kept (the test move to integration was dropped: the tests stay in unit beside their shared SQLite fixtures, rule 11). Chose: parity with Rust's new/over shape (Orc-Moot #65695); Chose: drop the test move, keep the two small-files items (Orc-Moot #65709). G1 proven (swift-LocusKit-unit 1633 tests, locus-kit-unit 1726); G4 PASS (swift-LocusKit-zone proven, Rust integration 85 stood). Outside the zone: no caller hands a seam to the wrapper (static check; the runtime type behind any Storage cannot be proven from source). Doc-Level: docs/reference/LOCUSKIT_INTERFACE.md minor (Swift init(over:ceiling:) added, init(wrapping:ceiling:now:) always builds a seam; Rust new takes three arguments, over described), LOCUSKIT_SPEC.md :3180-3182 Swift reuse sentence and :3194-3196 Rust new(base, ceiling, now) are the designer's. FIX-FORWARD: packages/kits/LocusKit/Tests/LocusKitTests/SensitivityFilteredStorageSeamTests.swift:9-16 (sev 2: the over test does not check that no clock is read; build the seam with a clock that counts calls and assert 0 after init(over:)). FIX-FORWARD: docs/reference/LOCUSKIT_SPEC.md:3180-3182 and :3194-3196 (sev 2, boundary, designer: the Swift reuse sentence is false and the Rust new line shows two arguments where the code has three). FIX-FORWARD: docs/reference/LOCUSKIT_INTERFACE.md:491-492, :565-567, :664 (sev 2, boundary: init(over:ceiling:), Rust new three arguments and over missing).
- pkwqmmrmptmnzqnmlpvoxyywvnotluxv: LocusKit: SqliteDrawerStore::from_path_with_install_key_backup (path constructor taking an optional InstallKeyBackup); from_path calls it with None; LOCUSKIT_INTERFACE row names three constructors, public twin regenerated. Doc-Level: LOCUSKIT_INTERFACE minor

## 22.1.0 -- 2026-12-21

- vnmmqolpvwlmwqrovknylkppllqnwxpy: land vnmmqolpvwlmwqrovknylkppllqnwxpy (LocusKit)

## 22.1.1 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 22.1.2 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 22.2.0 -- 2026-12-24

- vrsprtuxmuzwkpzywltqroxkmwktyunw: land vrsprtuxmuzwkpzywltqroxkmwktyunw (LocusKit)

## 22.2.1 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 23.0.0 -- 2026-12-24

- mwrruxktrwnyqoooqnmrntxntvyykkwl: land mwrruxktrwnyqoooqnmrntxntvyykkwl (LocusKit)

## 23.0.1 -- 2026-12-25

- koloktutlqzlyymrssltqvowltlqwyym: land koloktutlqzlyymrssltqvowltlqwyym (LocusKit)

## 24.0.0 -- 2026-12-28

- rqquvzknysvxknnxprxwmqpllwunvmxs: land rqquvzknysvxknnxprxwmqpllwunvmxs (LocusKit)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 24.0.1 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
