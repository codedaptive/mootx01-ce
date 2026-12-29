# GENIUSLOCUSKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from GENIUSLOCUSKIT_INTERFACE.md on 2026-11-11

### 16.2.0 -- 2026-11-09

- 2026-11-08 — v2-reland-GeniusLocusKit (R-284, K-833, K-834): GeniusLocusKit gains the dream sink in both ports: a gated REM-ALPHA co-recall pair becomes a dreamed tunnel, or revives its retired dreamed tunnel under the same id, through LocusKit audited writes in one transaction each, within a bound of creates plus revivals; a declared tunnel is never touched.

Added: enum DreamGateVerdict (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), struct DreamedTunnelCandidate (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), let newTunnelID (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), init init (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), enum DreamedTunnelOutcome (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), struct DreamedTunnelReport (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var created (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var revived (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var housekeepingWrites (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), enum DreamGateVerdict (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), struct DreamedTunnelCandidate (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), enum DreamedTunnelOutcome (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), struct DreamedTunnelReport (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn created (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn revived (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn housekeeping_writes (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn write_dreamed_tunnels (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), mod dreamed_tunnel_sink (packages/kits/GeniusLocusKit/rust/src/lib.rs).

### 16.1.0 -- 2026-11-08

The dream sink writes dreamed tunnels (create and same-id revival) in both ports through LocusKit’s audited insert and unretire. Each write and its audit event share one transaction; an audit failure leaves nothing written for that candidate (R-284).

### 16.0.1 -- 2026-11-07

PATCH: the Rust integration test executable's required features are test-seams and developer, so a workspace check with test-seams on and developer off skips it. No interface or behaviour change.

### 16.0.0 -- 2026-11-07

- MAJOR (S-428): the standing-signal lane mint (`SerialLaneScheduler::for_estate`) gives the durable queue at `queue_sibling("queue.sqlite")` only to a non-frozen SQLite estate, where before every SQLite estate got it. A frozen handle gets the transient in-memory queue whose store id is the estate id, with lease None. That redefinition of an existing entry is booked here as the MAJOR step.
- On a frozen handle, also: the container reader returns no items, with availability `missing` and reason `frozen_checkpoints_unavailable`. This is checked after the provider check, so a handle with no published provider still gets `no_published_provider` first. Frozen fact checkpoints live for the handle only.
- MINOR in the same release: `reclaimDefaultSlot` first proves the catalog candidate through the Swift-only `FlatLayoutMigration.proveSeededOnly(record:ownerIdentifier:)` -> `CandidateProof` (`.seededOnly` / `.refused(ReclaimRefusal)`). The proof reads the candidate without activating it (S-228, S-276 item 3). Rust has no twin.
- MINOR in the same release: new section: geometry normalization (`run_geometry_normalization`, Rust only), with its metadata-read diagnostics.
- Pair version with the SPEC.

### 15.3.0 -- 2026-11-06

- Documents the internal Swift `DerivationSyncStorage.init(wrapping:sourceAccess:reportFailure:observerDidEnd:)` overload (S-324): a synchronous end callback after completed abandonment reporting and observer-task/retry-group exit. The public initializer remains unchanged and installs no callback; Rust's process-wide driver needs no new seam. Pair version with the SPEC.

### 15.2.0 -- 2026-11-06

- Notes the internal `EstateKeyCustody` seam: internal EstateOpenPosture overloads take a `custody:` parameter defaulting to the Keychain custody (R-326, S-324). No public signature changes.

### 15.1.0 -- 2026-11-05

- MINOR (D-38, BM25 half): Rust UnionBest, Hybrid and CorpusOnly recall and `score_units_bm25` return `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)` when CorpusKit's `bm25_top_k_by_source{,_within}` fails (CorpusKit 9.0.0), matching Swift's throw; no degraded stage is named. Rust `hunt_contradictions` skips a probe whose BM25 read fails, as Swift does. No signature change; the error case is new on these verbs. The Brain-sweep half of D-38 stays open.

### 15.0.1 -- 2026-11-05

- PATCH: documents how the 1.0-to-1.1 conversion clears legacy `removed_sources` rows. It uses CorpusKit's public `RemovedSourceStore.deleteAll()` (Rust `delete_all()`) through the owner's `CorpusKitRemovedSources` v1 `schemaDeclaration`, attached without a schema migration. An absent table is not created, the emptied table is retained at its owner's v1, and re-clearing is a no-op. Both ports.
- Pair version with the SPEC. No public surface change.

### 15.0.0 -- 2026-11-04

- MAJOR (S-282): Swift row-only `capture(_:_:now:)`, `captureTunnel(_:_:now:)`, `captureBatch(_:_:now:)`, `BranchHandle.capture(_:now:)`, and both `glkDeriveBranch(name:from:now:)` / `glkDeriveBranch(name:fromBranch:now:)` forms require the caller's `now: Date`. Existing callers must supply the argument, so the bump is MAJOR (VERSIONING.md 1.1). A drawer files at its frame's `captureDate` if set, otherwise at the caller's instant; branch snapshot copies file at the derive instant and retain their source `eventTime`. Hunter and proposal-pass tunnels file at their pass's `now`.
- PATCH behaviour (S-241, S-253): the decline matrix accepts LocusKit's optional-tier history and ignores nil/None tiers. Same-tier suppression requires equality with the renewal identity or that identity followed by a space, so `@1` does not match `@10`. The SPEC cites LOCUSKIT_SPEC § 5, *Decline history*, for the whole canonical-pair history and unknown-prefix nil/None tier, with paired pure-matrix and selected-proposal tests pinning GLK's non-suppression rule.
- Added Swift `SelectedConflictProposal`, `selectedConflictProposal(for:replayIdentity:in:)`, and `fileSelectedConflictProposal(_:in:now:)` beside Rust `SelectedConflictProposal` and `file_selected_conflict_proposals(handle, selected, now)`. Fresh full stored drawers bind the source/evidence digests; LocusKit's serializable atomic filer decides created, exact replay existing, settled, or stale with the caller's filing instant (S-241, S-253, S-282). Swift files one proposal per call; Rust files a slice and stops at the first stale outcome.
- Pair version with the SPEC. Queue write instants and source filed dates remain distinct (S-187, S-202). The retirement paragraph states its scheduling contract without a private-document link. No schema, migration or stored-data repair change.

### 14.0.0 -- 2026-11-03

- MAJOR (S-187 item 4, S-188 item 6): the public capture surfaces take the caller's write instant as a required argument; every existing parameter is kept. Swift `capture(_:_:mode:now:)` (was `capture(_:_:mode:)`), `ParallelRunHandle.capture(_:now:)` (was `capture(_:)`), `glkPromoteBranch(_:replacing:now:)` and `glkMergeDrawers(_:from:into:now:)` take `now: Date`. Rust `collect_reindex_jobs(handle, write_instant_millis)` and `sweep_reindex_missing(handle, among, write_instant_millis)` take a trailing `write_instant_millis: i64`. A required argument breaks source for existing callers, so the bump is MAJOR (VERSIONING.md 1.1). The seventh public shape is `missingDrawerChanges(corpus:estate:among:now:)`: it takes a required `now: Date` (the pre-fix signature had no clock argument) and returns its change tuples labelled `writeInstant: Date` (pre-fix `capturedAt: Date`); `scanned`, `indexedCount` and `alreadyQueued` stay `Int`. The Rust capture, mirror and branch entries already took `now` and are unchanged. `ParallelRunHandle` forwards one instant to every destination a mirrored capture writes.
- PATCH behaviour (S-187): each queued CorpusKit job is stamped with the write instant of the operation that enqueued it (Swift `writeInstant:`, Rust `write_instant_millis`). The regular enqueue and the reindex sweep previously stamped the drawer's filed date, so a drawer filed long ago and reindexed now was queued at that old instant.
- PATCH data (S-202): the content record's filed date (`filedAt` / `filed_at_millis`) is `drawer.filedAt` (`drawer.filed_at`) on the single-id and batched paths, through one shared constructor. Corpus-owned vectors keep the source date on reindex and drain. No queue job carries text or a second filed date.
- Pair version with the SPEC. No schema, migration or stored-data change.

### 13.2.1 -- 2026-11-03

- PATCH: `DerivationSyncStorage` forwards `hasNoTables()` / `has_no_tables` directly to its wrapped base in both ports. The base's `true` or `false` returns unchanged and its error propagates unchanged, once per call; the wrapper no longer inherits the PersistenceKit `featureGated("hasNoTables")` default. No catch, substitution, inference, signature, schema or repair change. Paired coverage: Swift `DerivationSyncStorageForwardingTests` and Rust `derivation_sync_storage_forwarding`. Citations S-243, S-252. Pair version with the SPEC.

### 13.2.0 -- 2026-11-02

- MINOR (R-309): the Rust consolidation clock is epoch milliseconds. `consolidation_sweep`, `consolidation_sweep_report` and `defrag_vague_item` name the instant `now_ms: i64` in place of the seconds-valued `now`; the parameter types and positions are unchanged. The sweep converts `minimum_age_seconds` and `recall_quiet_seconds` (still seconds) to milliseconds: the age gate compares `filed_at` with the inclusive age cutoff, while the recall gate excludes targets with traces inside the inclusive recall-quiet window. Recall bounds are formatted directly from millisecond instants. Previously the Rust sweep read the instant as seconds, so its age gate and recall-quiet window were wrong for the production caller, which passes milliseconds. Swift is unchanged. No row repair, schema, migration or AriaMcpKit change. Also corrects the 13.1.2 entry (K-789) below. Pair version with the SPEC.

### 13.1.3 -- 2026-11-02

- PATCH: `EstateFormatStore` reads (`readIfPresent` / `read_if_present`) refuse a stored format major or minor outside `0...4294967295` (Swift `UInt32`, Rust `u32`) with `storage` whose reason reads "out of range", in both ports, whether or not the format schema is registered. A stored 4294967295 decodes and `requireCurrent` / `require_current` refuses it as `unsupported`. No signature, error case, schema or repair change. Pair version with the SPEC. Citations S-126, K-680.

### 13.1.2 -- 2026-11-01

- PATCH: the centroid lane updater's container-vector batches file the caller's actual instant. Rust divided the instant by 1000 and passed the seconds to SynapseKit's epoch-milliseconds filing parameter, so container vectors were stored as if they were milliseconds, dated near 1970-01-20 (a seconds-as-milliseconds defect, not a sub-second truncation). Rust now passes the caller's instant unchanged; Swift already forwarded its `Date`. Stored as ISO8601 TEXT at millisecond precision. Existing Rust rows keep the value they were stored with until their next write; no reader depends on that value. Paired stored-text regressions pin the complete caller instant. No API, schema, timestamp guard or upgrade repair change. Pair version with the SPEC.

### 13.1.1 -- 2026-10-29

- PATCH: `DerivationSyncStorage` forwards `schemaLedgerVersion(for:)` / `schema_ledger_version_for` to its base in both ports, so the wrapped backend's ledger read (absent, or version n) answers instead of the PersistenceKit default `featureGated("schemaLedgerVersion")`; the row names it. No signature change. Pair version with the SPEC.

### 13.1.0 -- 2026-10-29

- MINOR: the opening contract on an existing estate (S-197, S-205 item 5, S-220, S-221 R3, S-225), both ports. `readIfPresent` / `read_if_present` register the format table's own declaration with `openExisting` / `open_existing` at the ledger's version (0 when unregistered) before the singleton read, with no DDL and no write; the B-17 outcomes are unchanged, and a registered table that does not validate is `storage`. `EstatePreferenceTable.exists()` / `exists` attaches the preference declaration when the ledger records the table. Every coordinator open attaches the format declaration and the GLK source-store declarations the estate records, so the storage LocusKit receives has `glk_estate_format` and `derivation_acceptance` declared; provision over an existing store, `GLKMigrationCatalog.prepare` and `run_offline_migration_chain`, and the 1.13 -> 1.14 capsule attach what they read; the Rust frozen GLK open registers the composite for the stored ledger version with `open_existing`, as Swift does, in place of its row-count probes. Adds Rust `hydration::derivations_v1_schema`, `source_store_schemas` and `attach_recorded_source_store_schemas` (Swift `package` twins on `GeniusLocusKitSchema`). No existing signature changes. Pair version with the SPEC.

### 13.0.2 -- 2026-10-29

- PATCH: `record(atDirectory:)` / `record_at_directory` (and so `registeredRecord(selecting:)` and `open(selecting:)`) compare by one canonical-path rule in both ports: the longest existing prefix resolved (symbolic links, on-disk case), the absent tail appended, and an ASCII case variant of the absent tail (not behind a dangling link) matched where the prefix directory itself looks names up case-insensitively (S-139 item 1). Names differing only in Unicode normalisation compare by the target filesystem's identity (S-227): one name in Swift on APFS, two in Rust on Linux and NTFS, with the exact-compare fallback in both ports, which can attach a transient but never selects another directory's record (SPEC § ESTATE_CATALOG Registered lookup). The `record(atDirectory:)` entry states both. Behaviour fix, no signature change. Pair version with the SPEC.

### 13.0.1 -- 2026-10-29

- PATCH: `DerivationSyncStorage` forwards `openExisting` / `open_existing` and `tableExists` / `table_exists` to its base in both ports (Rust forwarded neither, Swift only `openExisting`), so the wrapped backend answers instead of the PersistenceKit default `featureGated`; the row names both. No signature change. Pair version with the SPEC.

### 13.0.0 -- 2026-10-29

- MAJOR (K-761): `EstateCatalog.open(selecting:)` / `EstateCatalog::open_selecting` were redefined at 12.3.5 (S-139): a pathname that names a registered estate's directory, compared by canonical path, selects that registered record instead of attaching a transient one. The signatures are unchanged; the result for a registered directory is not. That redefinition is booked here as the MAJOR step.
- MINOR in the same release: adds the frozen catalog opens (S-215, S-219): Swift `EstateCatalog.openFrozen() throws -> EstateCatalog` and `openFrozen(selecting value: String) throws -> EstateCatalog`, Rust `EstateCatalog::open_frozen() -> Result<Self, EstateCatalogError>` and `open_frozen_selecting(value: &str) -> Result<Self, EstateCatalogError>`. They never write: no catalog file, no directory, no Keychain change, no rename. A present catalog file loads as `open()` loads it; with none they return the catalog `create()` would write, in memory and never saved. The selecting forms make the same in-memory selection as `open(selecting:)` / `open_selecting`. The Swift frozen opens do not run the flat-layout adoption. The Estate catalog section states what each open writes. `open()` and `open(selecting:)` are unchanged. Both ports. Pair version with the SPEC.

### 12.3.6 -- 2026-10-28

- PATCH: the parity tables name the Swift audit and migration test files and types by what they test (`UnifiedAuditLogIntegrationTests.swift`, `MigrationAPITests.swift`); team workflow labels are removed from the kit's tests, comments and fixtures; no signature or behaviour change. Pair version with the SPEC.

### 12.3.5 -- 2026-10-28

- PATCH: `EstateCatalog.open(selecting:)` / `open_selecting` ask `registeredRecord(selecting:)` / `registered_record_selecting` first, in both ports (S-139 item 1, K-693): a path whose canonical directory is a registered record's selects that registered record, and only a path no registered record owns attaches a transient record. The `open(selecting:)` entry says so. Behaviour fix, no signature change. Pair version with the SPEC.

### 12.3.4 -- 2026-10-28

- PATCH: G5 in `recallTunnels` / `recall_tunnels` is structural in both ports (K-743): an edge is kept only when its child is an active room of the queried wing or an active chest under one, by tree position read from the estate's NodeStore; root→wing edges are excluded whatever the display names, so a wing named like the estate root no longer keeps the other wings' root edges. The G5 paragraph no longer states a name dependence. No signature change. Pair version with the SPEC.

### 12.3.3 -- 2026-10-28

- PATCH: no interface change. Pair version with the SPEC, which now states the creation-stamp condition as S-195's new state (no ledger) and names the sites still open under K-742 / S-213.

### 12.3.2 -- 2026-10-28

- PATCH: the shared-content migration step (the 1.0→1.1 capsule's runner, not public surface) no longer lowers the estate format stamp: it writes 1.1 only from a stored stamp below 1.1 and nothing for a missing stamp; no public signature changes. `EstateFormatStore.stamp` / `stamp` still accepts any value, and callers carry the never-lower rule (SPEC § Estate format, S-210). The G5 paragraph states that the root-to-wing exclusion matches by display name in both ports. Pair version with the SPEC.

### 12.3.1 -- 2026-10-28

- PATCH: Rust `recall_tunnels` / `recall_tunnels_with_ceiling` applies the G5 wing filter as Swift `recallTunnels` does: the frozen `tree_edges(None)` edges are kept only when the child resolves to the queried wing through `Estate::resolve_drawer_node_names`, so a provider's foreign-wing, root→wing and unresolvable edges no longer appear in a wing's tunnels. The Rust parity paragraph of `registerNodeTopology` and the G5 paragraph are stated to match (a chest under a room of the wing counts as the wing's, as in both ports' LocusKit resolver). No signature change.

### 12.3.0 -- 2026-10-28

- MINOR: adds the owner call `EstateCatalog.removeManifest(name:)` (Rust `EstateCatalog::remove_manifest(&self, name: &str) -> Result<(), EstateCatalogError>`) and the error cases `databaseFilePresent(url:)` / `DatabaseFilePresent { path }` and `notSQLiteEstate(_:)` / `NotSqliteEstate(String)` (S-198, S-199). The call deletes `estate.json` of a registered SQLite estate only when nothing is at its database path, refuses an unregistered name (a transient record does not count), a non-SQLite record, anything at the database path including a dangling symbolic link, and a symbolic-linked estate directory or owned file, before any removal; an absent manifest or estate directory is success that creates nothing, and only "no such file" shows a path absent (any other lstat failure of the database or manifest path is refused with `unreadableEstateManifest`). The Swift error-case list now also names the existing Swift-only `twoDefaultEstates(flat:catalog:)`. The catalog's boundary statement changes from "never touches an estate" to name the two manifest calls as the exception; that is a description, the new call is the added requirement. Both ports; no existing signature changes. Current-version code: no migration capsule, trait or floor.

### 12.2.0 -- 2026-10-28

- MINOR: estate format 1.19 and the posture declaration stamp hop (S-186). `EstateFormatVersion.v1_19` / `V1_19` is the current format. The stamp-only 1.18 to 1.19 hop (Swift `PostureDeclarationStampMigration.run(storage:now:)`, `PostureDeclarationStampMigrationError`, kit entry `runPostureDeclarationStampMigration(handle:now:)`, target `GLKMigrationV1_18ToV1_19`, trait `MigrationV1_18ToV1_19`, floor `MigrationFloor1_18`, define `GLK_MIGRATION_V1_18_TO_V1_19`; Rust `migrate_posture_declaration_stamp`, `PostureDeclarationStampMigrationReport`, `PostureDeclarationStampMigrationError`, feature `migration-v1-18-to-v1-19`, floor `migration-floor-1-18`) writes the 1.19 stamp and nothing else. A 1.19 stamp is a no-op; any other stamp, and no stamp, is refused with `unsupportedFormat` / `UnsupportedFormat` before any write. The 1.17 to 1.18 tombstone hop runs only for a stamp below 1.18, and the new hop is the chain's last write. The runtime stamp-only check accepts only 1.19. No data, schema or open-path change. Both ports; no existing signature changes.

### 12.1.8 -- 2026-10-26

- PATCH: wording only, keeping the SPEC and INTERFACE family at 12.1.8. The wiring text and changelog name consumer kits, and entries that attributed a ruling or review finding to a team role, an agent, a request name or a delivery batch state the ruling and change directly, and references to a unit of work read as the change or as future work. R-, K- and S- identifiers, version numbers and behavior are unchanged. No interface or behavior change.

### 12.1.7 -- 2026-10-25

- PATCH: pair version only, keeping the SPEC and INTERFACE family at 12.1.7 for the SPEC I-20 correction: floor 1.0 includes 1.0→1.1, floors 1.1 through 1.4 start at 1.4→1.5, and all continue through 1.17→1.18 (current format 1.18), with retired early capsules skipped. No interface, behavior, floor selection or upgrade-step change.

### 12.1.6 -- 2026-10-25

- PATCH: the live format statements name the current format as 1.18 (`v1_18` / `V1_18`) and the retained chain's last hop as the 1.17 → 1.18 tombstone shared-rows hop. The 1.8→1.9 step's stamp is that step's last write, its Rust feature range is `migration-floor-1-0` through `-1-17` with the ten default steps through `migration-v1-17-to-v1-18`, the 1.11 capsule advances the format to its own target, and the 1.17 snippet annotations no longer call 1.17 current.
- PATCH: the reader comments in both ports (`EstateFormatStore.readIfPresent` / `read_if_present`) distinguish zero schema registration with an absent or unreadable table, or no singleton row (unstamped, nil), from a registered table whose singleton row is missing (storage error). Comment-only; no behavior change.
- PATCH: documentation only; no signature, behavior, upgrade-step or report change.

### 12.1.5 -- 2026-10-25

- PATCH: documents the existing Swift wiring propagation of `EstateFormatError` and Rust wrappers' `UnderlyingEstateFailure` envelope with a debug-formatted reason, not a stable parsing API; the core check remains typed and Swift provisioning wraps errors separately.
- PATCH: limits the wiring check to its backing-storage argument, leaving a separately supplied source to the consumer kit's pre-constructor check; successful current wiring may write runtime state. Documentation only; no new public surface or behavior change.

### 12.1.4 -- 2026-10-25

- PATCH: the 1.16→1.17 grant and final 1.17→1.18 capsule callers are `prepare` with `offlineUpgrade: true` and Rust `run_offline_migration_chain`. The ordinary `run_migration_chain` refuses historical stamps; both public signatures and the upgrade reports remain unchanged pending staged retirement.
- PATCH: missing-stamp refusal is scoped to an initialized substrate with no singleton readable under an unregistered format schema. Registration zero alone is not absence: the readers still decode an existing row and accept a current stamp. Registered missing rows and malformed integer fields remain storage errors; no parser change.
- PATCH: the description preserves manifest refresh for upgrade and explicit provisioning, not runtime opens. Runtime caller migration remains staged; no wrapper, new public surface, upgrade-step removal or production behavior change.

### 12.1.3 -- 2026-10-25

- PATCH: documents the existing public `EstateFormatStore` admission check (Swift `requireCurrent`, Rust `require_current`, and `readIfPresent` / `read_if_present`) with its three refusals, in a new section before the manifest refresh. No wrapper or facade is added. No signature change.
- PATCH: the migration-catalog introduction, the manifest-refresh caller text and the 1.10 and 1.18 capsule entries name the upgrade entry as the only conversion path, with the runtime open limited to the stamp-only check (R-287). The new section states which wire seams run that check. No signature change.
- PATCH: corrects the current estate format to 1.18 (`v1_18` / `V1_18`) and the Swift floor list to `MigrationFloor1_0` through `MigrationFloor1_17`, the values the source and the SPEC already carry.

### 12.1.2 -- 2026-10-25

- PATCH: K-661 (S-106) makes the storage-backed `rebuildDerivedAccelerators` / `rebuild_derived_accelerators` return a tier decayed at its own `now` in both ports. A joined matrix pass at another `now` is waited on, requested again through the same owner, and repeated until the installed stamp matches; the decayed C and T are recomputed at that `now`. Standing temporal and training requests coalesce unchanged. No signature change.
- PATCH: K-659 (S-108) states for `rebuildDerivedAccelerators` that a Swift refusal after the refresh suspension does not undo a generation already published and installed, and that `estateQuiesced` does not mean nothing happened. Rust cannot interleave there. Documents existing behaviour; no code change for this item.
- PATCH: K-660 (S-109) states the Swift refusal order after the suspension: stale handle, then refresh worker error, then `estateQuiesced` for a successful refresh only. Documents existing behaviour; no code change for this item.

### 12.1.1 -- 2026-10-25

- PATCH: drain skips the vector-sidecar flush for frozen-opened estates, both ports. `drain` still refuses a stale handle with `estateNotOpen` (Rust `EstateNotOpen`) and still moves the mount state `draining` to `quiesced` with its telemetry. After quiescing it flushes the registered dense vector store's resident-array sidecar only when the estate was not opened frozen (a handle in `matrixFrozenHandles` / `matrix_frozen_handles`, or Swift `open(... frozen: true)`). A frozen estate performs no sidecar write on drain, matching the frozen rule for `rebuildDerivedAccelerators`. No signature change; both ports.

### 12.1.0 -- 2026-10-25

- MINOR: K-608 (S-79, S-100) settles `rebuildDerivedAccelerators` in both ports. A handle with registered storage has its matrix refresh publish a new generation unless the handle is frozen. A handle with no registered storage is rebuilt in place from its audit log and drawers, deterministic in `now`. On a frozen handle (Swift `frozen: true` or a handle in `matrixFrozenHandles`; Rust a handle in `matrix_frozen_handles`) the tier is still rebuilt and installed in memory, but no generation is published and the vector sidecar is not flushed, on either branch; an unfrozen handle flushes its registered vector sidecar after the rebuild. A quiesced or draining handle is refused with `estateQuiesced` (Rust `EstateQuiesced`) at entry, and in Swift also after the refresh suspension; `estateNotOpen` (Rust `EstateNotOpen`) is the refusal for a stale, closed, or replaced handle. Swift's per-call `frozen:` argument has no Rust counterpart: Rust takes the frozen state at open only. K-607: the Rust `open_hydrating` `now` is epoch milliseconds. No signature change; both ports.

### 12.0.0 -- 2026-10-24

- MAJOR: documents the now-required `ReferenceExpansionLimits` on Swift `distilledRendering(of:limits:)` / `HydrationRepresentation.resolve(for:limits:)` and Rust `hydration_representation::distilled_rendering` / `resolve_hydration_representation`, and removes the `compactionRendering` / `compaction_rendering` forwarding surface. Adds `DutyLimits.referenceExpansionLimits` / `reference_expansion_limits`, its settings-copy and fallback defaults, and the per-handle consolidation/defrag rendering contract. The fingerprint lane and consolidation's structural pipeline explicitly skip text rendering (`renderLimits: nil` / `None`). Both ports; no persisted-schema change.

### 11.0.1 -- 2026-10-24

- PATCH: governor lane documentation — NeuronKit's autonomic governor is the production caller of `SerialLaneScheduler::for_estate` and of `sweep_stale_in_flight`; the lane-mint and sweep rows state the governor's R-271 handling (a failed mint is logged and mints no lane; pending registrations replay on a later mint; a tick retries only while registrations are pending). The NeuronKit governor citations name functions instead of line numbers. No behaviour, signature or wire change.

### 11.0.0 -- 2026-10-24

- MAJOR: removing the `Date()` default from Swift `rebuildDerivedAccelerators(for:now:frozen:)` and adding a required `now` to the hydrated `open` breaks source for existing callers (ruling 2026-10-23); documents the required Swift `now: Date` on `open(inMemory:owner:hydrateFrom:now:)` and on `rebuildDerivedAccelerators(for:now:frozen:)`, matching Rust `open_hydrating` and `EstateCoordinator::rebuild_derived_accelerators(&mut self, handle, now_millis: i64)`; the Swift code change lands in the same change. Adds the Swift and Rust rebuild entry as a new subsection. K-109 is labelled on the Rust quiesced/draining refusal of the enrichment resolution (Swift does not check mount state) in the prose and the mapping row; K-451 is labelled on the hydrate-sequence divergence in the open-with-hydration row.
### 10.0.0 -- 2026-10-24

- MAJOR: fallible lane mint (R-271, K-456, K-458) — `SerialLaneScheduler::for_estate(coordinator, handle, dispatcher)` now returns `Result<Self, SchedulerError>`, not `Self`; 9.1.0 published it as infallible, so this is a breaking signature change. On a SQLite estate a failure in `queue_sibling`, `SqliteStorage::new` or `open_schema`, or a queue sibling whose backend is not SQLite, returns the new `SchedulerError::QueueOpenFailed { step, detail }`, where `step` is the new public enum `QueueOpenStep` (`QueueSibling`, `SqliteStorageNew`, `OpenSchema`) and `detail` is the stringified source error; nothing is minted in place of the SQLite lane (the 9.1.0 "infallible, degrading to the transient lane" statement is superseded). Non-SQLite backends and an absent estate still get the transient in-memory lane. `QueueOpenStep` is re-exported at the crate root beside `SchedulerError`. Swift's lane-mint behaviour is unchanged: `ensureScheduler` already throws the underlying PersistenceKit/QueueKit error to the public `registerStandingSignal`, with no step named, and caches nothing on failure. `for_estate` has no GLK production caller; NeuronKit's governor is its planned first caller, and on HEAD it still builds its lane with `SerialLaneScheduler::new`. Test rows: the lane-mint row adds `for_estate_sqlite_unopenable_queue_sqlite_fails_mint` and Swift `forEstateSqliteUnopenableQueueSqliteFailsMint`; the sweep row adds the three Swift twins of the K-327 sweep tests.

### 9.2.1 -- 2026-10-24

- PATCH: capture batch storage-error divergence (K-534) — the `captureBatch` / `capture_batch` storage-error divergence is labelled Known divergence (BUG K-534) in both the SPEC capture batch paragraph and this document's captureBatch contract comment. The INTERFACE comment states the type-shape difference's behaviour consequence: Rust's Display reason lacks `TransactionConflict`, so AriaMcpKit supplies no `storage_busy` code or `retryable` flag where Swift callers get both. The Rust comment names the exact reason text and the absent storage-error type and variant name. Recorded against R-159 item 10 and pattern R-164. No behaviour, signature or wire change.

### 9.2.0 -- 2026-10-24

- MINOR: capture batch refusal mapping (S-38) — `captureBatch` / `capture_batch` maps a LocusKit failure through the single-capture remap with verb `captureBatch`: a discipline violation surfaces as `VerbError.disciplineViolation` (raw from, to and reason), an ever-accepted refusal surfaces as `everAcceptedRefused`, `NotSupported` (or an `InvalidContent` whose detail says "not yet implemented") surfaces as `notSupportedByEstate`, and any other LocusKit error surfaces as `underlyingEstateFailure`. In Swift a `StorageError` and a `GeniusLocusKitError` pass through unchanged on that verb. A refused batch writes no drawer, flip, tunnel or audit event; wing and room nodes created on demand before the transaction stay. Both ports; behaviour change only, no signature change.

### 9.1.3 -- 2026-10-24

- PATCH: wording: the model lab is named by role, not repository name; no contract change. The INTERFACE carried no repository name; the version moves with the SPEC, which shares it.

### 9.1.2 -- 2026-10-24

- PATCH: the migrations crate's test program (`tests/main.rs`) gates only the capsule modules behind their capsule's feature. The earlier wording said all of its modules were gated, and is corrected. The SPEC and INTERFACE are brought to one version: the 9.1.1 bump left the SPEC at 9.1.0. No interface or behaviour change.

### 9.1.1 -- 2026-10-24

- PATCH: the Rust migration capsule tests of `genius-locus-kit-migrations` build as one test program, `tests/main.rs` (`autotests = false`), not one test binary per capsule; each capsule's modules are `#[cfg(feature)]`-gated and the moot-test floor enables them. Test names and assertions are unchanged; no interface or behaviour change.

### 9.1.0 -- 2026-10-23

- MINOR: standing-signal lane mint and stale sweep — new public Rust `SerialLaneScheduler::for_estate(coordinator, handle, dispatcher)`, by which GLK mints the per-estate standing-signals lane (a durable queue on a SQLite estate, a transient in-memory queue on any other backend; infallible, degrading to the transient lane on a SQLite open failure); new public `SerialLaneScheduler::sweep_stale_in_flight(now_epoch_secs)`, which returns stale in-flight `"signals"` rows to new when no live holder owns the signals lease (K-327; the coordinator's sweep reclaims only `"dreaming"`); and the crate-root re-export `format_iso8601`, which NeuronKit's recall window bound uses so that NeuronKit drops its persistence-kit dependency. `SerialLaneScheduler::new` stays public for injecting an explicit queue. The three new rows in the standing-signal scheduler block now bind to the Rust tests in `serial_lane_for_estate_tests.rs` rather than reading "Rust-only; no parity vector" alone, including `k327_sweep_stale_in_flight_leaves_row_when_same_estate_sibling_holds_lease`, which protects a same-estate sibling lane's live in-flight row using its actual drain lease. Swift is unchanged. No existing signature changes.

### 9.0.1 -- 2026-10-23

- PATCH: K-440 (hydration wording follow-up) — the hydrate-on-open phase list is stated per port: Swift phase 4 is the audit replay inside the matrix refresh and phase 5 loads the persisted active generation and folds forward (MatrixTier.fullRebuild when none exists), then registration; Rust phase 5 is MatrixTier::full_rebuild with both passes, always from the log, and EstateCoordinator::open_hydrating registers; the first later matrix refresh loads the copied persisted generation and folds forward (full rebuild when none exists). The "common to both ports" wording is removed; the Swift/Rust divergence is described, not changed. The composite version row is the live sum of the twelve component versions (SPEC I-16). HydratedEstate fields, open_estate_directly and the fullRebuild / full_rebuild signatures are matched to the code. Comment-only change in both ports. No signature or behaviour change.

### 9.0.0 -- 2026-10-23

- MAJOR: dreaming signal count and diagnostics — `registerDefaultStandingSignals` changes `dreamingCycle:` from `@escaping @Sendable (Date) async throws -> Int = { _ in 0 }` to `(@Sendable (Date) async throws -> Int)? = nil`. nil registers `DreamingSignal.defaultSpec()`, which emits one `dreaming-daemon.not-wired` diagnostic per fire instead of reporting a zero-count cycle. The non-nil-only registration rule applies to preference-gated closures, not `dreamingCycle`.
- The Rust `DreamingSignal::spec` closure is `Fn() -> Result<i64, String>` and takes no `now`; `DreamingSignal::default_spec()` is the Rust twin of `defaultSpec()` and is always registered by the Rust default set. The dreaming row states the single-write invariant: the daemon's sink alone persists proposal rows, the signal emits one diagnostic per fire and never `Propose`. BUG K-231 remains open for production wiring: the weekly signal stays unwired in 1.1, with wiring on the 1.2 roadmap. Pair version kept in step with GENIUSLOCUSKIT_SPEC 9.0.0.
- K-278: the `captureKGFact` block states both default ids, Swift's uppercase `UUID().uuidString` and Rust's lowercase `Uuid::new_v4().to_string()` minted by `add_kg_fact_with_origin`, with LOCUSKIT_SPEC § ID binding for the both-spellings read rule. Documentation only.
- The DefaultStandingSignals.swift (227-229) and autonomic_governor.rs (1384-1385, 1396) line anchors in the corpus index-state wiring paragraph were refreshed to the current source.

### 8.3.0 -- 2026-10-23

- MINOR (R-227, K-285): the enrichment-proposal resolution gains a Rust twin, so the Rust port adds a public method and the bump is MINOR. Swift `resolveEnrichmentProposal(in:rowID:wikidataQID:changedBy:now:)` (public extension GeniusLocusKit, Brain/EnrichmentRetryReads.swift) is already public and its signature is unchanged. Rust adds `EstateCoordinator::resolve_enrichment_proposal(&self, handle: &EstateHandle, row_id: &str, wikidata_qid: &str, changed_by: &str, now: i64) -> Result<(), VerbDispatchError>`; `now` is required, in epoch milliseconds. Both ports write the Q-ID into the drawer's lattice anchor with the UDC code, facets and secondary Q-IDs kept, then set provenance bits 36-41 to `qidCompleted` (2) with every other bit kept. A stale handle returns `estateNotOpen` (Rust `VerbDispatchError::EstateNotOpen`); an absent drawer returns `underlyingEstateFailure(reason:)` (Rust `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)`) before either write. The two writes are not one transaction. The Rust method refuses a quiesced or draining estate with `EstateQuiesced`; the Swift method does not check mount state, and that divergence is unchanged by this bump. The Swift doc comment now names the underlying-estate-failure error, not `LocusKitError.drawerNotFound`, and states both caveats; no Swift behaviour changes. Callers are tests only: a written exception to R-151 item 5, granted by R-227 for this function alone. The route that calls the method is planned for 1.2. Pair version kept in step with GENIUSLOCUSKIT_SPEC 8.3.0.

### 8.2.5 -- 2026-10-23

- PATCH: hydration sequence and composite-version wording — the hydration sequence is stated as five phases common to both ports (Swift also registers the tier; Rust adds a synthetic-verb pass in the audit-log feed) in place of the "six-step" wording; the composite schema version is stated as the live sum of twelve component versions in both ports rather than a fixed number; the 1.53.0 historical entry's pointer names the published SPEC section (§ ExternalCorpus hybrid recall, Port contract) in place of an unpublished design reference; the historical text is otherwise unchanged. Companion code-comment change in the same change: GLK source comments no longer cite private specs or agent guides, and the Rust embedding-provider stderr tail no longer calls unknown ids Apple-platform (prefix unchanged). No signature or behaviour change.

### 8.2.4 -- 2026-10-23

- PATCH: proposal sink adapter text — pair version only; the SPEC § 9 DreamingProposalSink adapter text is corrected to the code (six requirements, Swift proposal stamp, Rust EstateCoordinator seam). No interface or behaviour change.

### 8.2.3 -- 2026-10-23

- PATCH: published-contract citations — source comments cite published contracts or state the facts inline; hydration ordering remains stated inline, with the concordance pointer limited to the surface and schema gate. The 1.53.0 historical entry names the Rust seam design without a private filename, preserving its version and content. No signature or behaviour change.

### 8.2.2 -- 2026-10-23

- PATCH: the 2.2.0 and 1.53.0 entries name the engine-neutral Rust backend as a standalone maintainer-tooling crate instead of the EE-only tool path; the Rust provenance stderr line in the provisioned-provider seam no longer names the private seam design or the tool path. The stderr prefix and its records-provenance-but-selects-nothing behaviour are unchanged. No behaviour change.

### 8.2.1 -- 2026-10-23

- PATCH: the Rust `DerivationSyncStorage` observer delivers every `drawers` and derived-table `observe()` stream from one process-wide driver thread, instead of one polling thread per call, so the thread count no longer grows with calls. A stream's storage, access-check or reporter panic ends only that stream; abandonment reporting is panic-protected and best-effort if the reporter panics. Driver thread-start failures propagate through `observe()` as storage backend errors without leaving the registry marked as running. Swift already ends a dropped stream's tasks on termination and its production code is unchanged. Internal Rust restructure; no public signature change in either port.

### 8.2.0 -- 2026-10-23

- MINOR (K-81, K-83 under R-150): version aligned with GENIUSLOCUSKIT_SPEC 8.2.0. No signature change. `similarRecall` / `similar_recall` now returns declared rejected (32) rows whenever the caller's frame admits them and still excludes superseded (16), tombstoned (33) and undeclared state raws; the default frame stays Cluster A (0-3). The consolidation sweep's fold-in targets are active (0), accepted (3) and contested (2), on both target-selection paths; a pending (1) vague item is not a target, and the sweep completes and leaves it unchanged. Swift's qualification commit pins `provenance` equality, matching Rust.

### 8.1.0 -- 2026-10-23

- MINOR (K-357): new public `DerivationSyncFailure` in both ports, with `authorizerError` / `AuthorizerError`, `retractionLookupFailed` / `RetractionLookupFailed` and `retractionAbandoned` / `RetractionAbandoned`, and the reporter seam: Swift `init(wrapping:sourceAccess:reportFailure:)` (`reportFailure:` after `sourceAccess:`, default `DerivationSyncStorage.logFailure`), `FailureReporter` nested in `DerivationSyncStorage`; Rust `with_failure_reporter(Arc<FailureReporter>)`. `new` and `with_source_access` keep their signatures and install the default reporter. The `DerivationSyncStorage` row and the failure-type shape block are added.
- Behaviour, both ports: an authorizer error on an observed insert or update withholds the change and reports it; it does not retract an export. A failed retraction scan is reported and retried in-stream; a source id still pending when the stream ends is reported once as `retractionAbandoned` / `RetractionAbandoned` (table, source id, failed attempts), and one whose scan succeeded is not. The Swift `retractions(table:sourceID:emit:)` throws `CancellationError` when cancelled. The inbound `deleteSync` / `delete_sync` on a derived row propagates an authorizer error to the caller and leaves the row in place; the Rust port now does so as Swift does (it previously kept the row silently).

### 8.0.0 -- 2026-10-23

- MAJOR (R-152 item 3, K-379): `runExpungeIntegritySweep(_:now:)` loses its `Date()` default. The Swift signature is `public func runExpungeIntegritySweep(_ handle: EstateHandle, now: Date) async throws -> ExpungeIntegritySweepResult`; a call that omits `now` no longer compiles, and removing a default from a public signature is MAJOR (VERSIONING.md § 1.1, § 3.3). The removal the sweep and the `expunge` verb make runs through `CorpusContentEngine.removeContent(id:now:)` in Swift and `remove_content(id, now_millis)` in Rust, with the verb's or the sweep's `now`, so the corpus index-state tombstone's removal stamp is the caller's instant in both ports. Rust `expunge` and `run_expunge_integrity_sweep` pass their `now` (epoch milliseconds). The `expunge` verb's own `now` default is unchanged. Pair version kept in step with GENIUSLOCUSKIT_SPEC 8.0.0.

### 6.0.0 -- 2026-10-22

- MAJOR (R-217, K-272): the lifecycle comments and the `destroy` entry state that `destroy` tears down only the Corpus recall index and the VectorStore vectors, then closes the estate if it is still open, and that it disposes of no key and rewrites no canonical row, in both ports. Rust `dispose_estate_keys` is removed (its identity-key twin is `dispose_estate_identity_key`, R-219), and Rust `destroy` drops its `wipe_all_content` step. Swift `disposeEstateKeys(for:storage:)` is replaced by `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)`, a `public static` throwing surface that deletes the estate's identity key only, treats a missing item as success and rethrows a store error unchanged. Its first production caller is `mootx01 db delete`, which lands separately; until then only tests call it. Both removals take public names, so the bump is MAJOR (VERSIONING § 3.3). Pair version kept in step with GENIUSLOCUSKIT_SPEC 6.0.0.
- R-239: `destroy` is the one composed caller of `destroyAllVectors` / `destroy_all_vectors`; retiring the estate is exclusive ownership of its vector store. The lifecycle and destroy comments and both ports' destroy docs say so; every other composed path stays ownership-scoped. Docs and comments only.
- R-219 (K-274): Rust `issue_grant` signs as Swift does, with the estate's identity key loaded from LocusKit, and drops its `identity_key_raw` argument; `GrantError` gains `SigningKeyUnavailable`, with the Swift `invalidManifest` parity row. `EstateCoordinator::with_identity_folder` sets the identity folder once for a federating open or provision; a durable backend without it fails with `IdentityFolderRequired`. Rust `dispose_estate_identity_key(estate_id, identity_folder)` is the twin of `disposeEstateIdentityKey(forEstateID:store:)`. The I-9c divergence note on K-274 is removed. The coordinator/lifecycle error row records post-R-219 two-port test coverage, including the Rust-only identity-folder assertion, without claiming identical error case sets.

### 7.0.0 -- 2026-10-22

- MAJOR (R-205, R-200), two reasons. (1) The open posture gains the refusal `EncryptedManifestWithoutKey { database, manifest }` (Rust) and `EstateOpenPosture.Error.encryptedManifestWithoutKey(database:manifest:)` (Swift), for a registered estate whose file is absent or empty, whose own manifest declares encryption, and which has no key and nothing to restore. Nothing is written. The refusal is decided from the record's own manifest, not from the R-78 scan. Rust's nothing-to-restore test is the directory backup record's absence at its path (SPEC § ESTATE_OPEN_POSTURE, clause 5): a present record that cannot be used, or cannot be inspected, is `KeyFileUnavailable`, and the Windows-only Registry custody does not raise the refusal. A new case on a public error enum means every exhaustive switch must add an arm (R-205). The surface names the entry points that raise or propagate it in both ports and states the consumer duty to name it in an exhaustive switch. (2) The path forms' signatures change, because the plaintext flag is replaced by the manifest's tri-state declaration: Rust `resolve_file` and `resolve_file_with_key_origin` take `manifest: Option<EstateManifestEncryption>` (Rust `manifest_declares_plaintext` is replaced by `manifest_encryption_of`); Swift `resolve(databaseURL:registered:manifest:)`, `resolveWithKeyOrigin(databaseURL:registered:manifest:)`, `provideKey(databaseURL:manifest:)` and `provideKeyWithOrigin(databaseURL:manifest:)` take `manifest: EstateManifest.Encryption?` (Swift `manifestDeclaresPlaintext` is replaced by `manifestEncryption`). `EstateManifestRefresh.declaresPlaintext` and Rust `manifest_refresh::declares_plaintext` are unchanged. The refusal ships with or after K-229, the Swift install fix in mootx01. Pair version kept in step with GENIUSLOCUSKIT_SPEC 6.0.0.

### 5.0.0 -- 2026-10-22

- MAJOR (R-205, K-248): `VerbError` gains `disciplineViolation(verb:from:to:reason:)` (Swift) and `DisciplineViolation { verb, from, to, reason }` (Rust); the Rust enum carries no `#[non_exhaustive]`. The listing and the § 4 overview name eight cases, and the verb-parity row reads 8 cases. Exhaustive `VerbError` switches must add an arm, so the bump is MAJOR. The Swift `remap` narrows from `public` to `internal` (it sat in a `public extension`), matching the Rust `pub(crate)`. Pair version kept in step with GENIUSLOCUSKIT_SPEC 5.0.0.

### 4.136.4 -- 2026-10-22

- The awaitEncodeDrain / await_encode_drain entry names its owner, CorpusContentEngine.awaitIngestDrain(timeout:) / CorpusContentEngine::await_ingest_drain, and its error, CorpusKitError.drainTimeout(pending:inFlight:) / CorpusKitError::DrainTimeout { pending, in_flight }, in place of the legacy Corpus owner and QueueError.drainTimeout. The timeout is a no-progress window, not a total deadline (CorpusKit 3.20.0, K-228). No signature change; the doc comments at EncodeIntake.swift and intake.rs say the same.

### 4.136.3 -- 2026-10-21

- Pair version kept in step with GENIUSLOCUSKIT_SPEC 4.136.3, which restates the DreamingSignal cold-path closure (`(Date) async throws -> Int` over `triggerDreamingCycle(now:sessionID:).proposalsEmitted.count`) and the mootai Tiny-extraction timeout (K-223). No interface text or public signature changes; the DefaultStandingSignals.swift citation in the signal wiring paragraph moves from :222 to :223 after the doc-comment edit above it.

### 4.136.2 -- 2026-10-21

- Pair version kept in step with GENIUSLOCUSKIT_SPEC 4.136.2, which restates the mootai child paragraph (K-219). No interface text or public signature changes.

### 4.136.1 -- 2026-10-21

- Rust twins paragraph states the NeuronKit autonomic governor's current
  behaviour: `register_default_standing_signals` reads `corpus_for` at
  `autonomic_governor.rs:1330` and `corpus_index_state_for` at :1331, and passes
  the index state to `default_standing_signal_specs` at :1342-1343. The earlier
  "must pass" statement is replaced. No public signature changes.

### 4.136.0 -- 2026-10-21

- Add `recordSensitivityGrantDenialsSuppressed` and
  `record_sensitivity_grant_denials_suppressed`: the existing denied verb with
  a fresh row UUID, null before and integer window-end after. Ordinary denials
  retain null after; no new verb or schema is introduced.
- All five writers fail closed without retained durable storage, using
  `underlyingEstateFailure` with exact reason
  "no durable storage for the sensitivity audit row". Rust adds the in-memory
  entry only after durable success. Preserve stale-handle errors and the
  read writer's malformed-drawer-UUID no-op; document the future AriaMcpKit
  `EstateUnlockAuditSink` caller without claiming that follow-up is wired.

### 4.135.0 -- 2026-10-20

- Rust `VectorSimilaritySignal::spec` gains
  `index_state: Option<Arc<corpus_kit::CorpusIndexStateStore>>` between `corpus`
  and `edge_checker`; `default_standing_signal_specs` gains the same parameter
  immediately after `corpus` and forwards it. With `Some`, the pass drops
  CorpusKit-tombstoned probes and neighbours, matching Swift; `None` filters
  nothing.
- Add Rust-only `EstateCoordinator::corpus_index_state_for(&self, handle: &EstateHandle) -> Option<Arc<corpus_kit::CorpusIndexStateStore>>`
  for NeuronKit's `register_default_standing_signals`; Swift passes index state
  inside the kit. SPEC records the signal's failure-rule exception: one
  `vector_similarity.scan.summary` diagnostic whose detail starts
  "probe-source scan failed:" and no frames on probe-filter read failure;
  on neighbour-filter read failure, that probe's lookup in that lane is empty,
  with no failure diagnostic or `corpus.tombstones` marker, and the other
  lookups still pair.

### 4.134.0 -- 2026-10-19

- Version aligned with GENIUSLOCUSKIT_SPEC 4.134.0 (state axis, R-128). No
  signature change. Every state-raw reader decodes through LocusKit's public
  typed state, except the lattice adapter's eligibility, which admits raws 0-3
  (exactly Cluster A) by value; an undeclared raw is never live. The
  observable behaviour that became stricter or aligned:
  - `similarRecall` / `similar_recall` (Similar): superseded, rejected,
    tombstoned and undeclared raws never surface; decayed, withdrawn and
    expired still do.
  - Fact query coverage (Rust): only Cluster A (current) and 16 (superseded)
    count; the undeclared raws 4-15 no longer count as current.
  - Derivation receiver source snapshot: the fact task admits A16 (Cluster A
    plus superseded 16); the lattice task admits Cluster A only, through
    `LatticeSuggestionAdapter.eligible`. Both ports agree for both tasks.
  - Derivation sync outbound permit: the declared states 0-3 and 16-19 only
    (both ports no longer permit the undeclared raws 4-15 and 20-31).
  - The receiver's identity-refresh gate, vague recall, the consolidation
    sweep, composed revisions, template-fact reprojection, the fact-vector
    reclaim, the fact adapter guards and fact qualification use the typed
    decode in both ports.

### 4.133.0 -- 2026-10-19

- Version aligned with GENIUSLOCUSKIT_SPEC 4.133.0. The tombstone failure rule
  is restated per arm (only the unionBest fetch sets `transient_failure`). No
  signature change.
- The Rust `degraded_stages` doc comment (`recall.rs`) lists `corpus.tombstones`:
  a CorpusKit tombstone read failed in a lane, that lane contributed no
  candidates, and the stage is named once per query. No signature change.
- The centroid and arctic signal reads (`queryContainerSignal`,
  `queryArcticSignal`, the centroid rebuild and lane update) throw on a failed
  tombstone read rather than emptying a lane; SPEC § Signal reads on a failed
  tombstone read states each port. No signature change.

### 4.132.1 -- 2026-10-19

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports. Estate format 1.18 and
the tombstone shared-rows hop (new): `EstateFormatVersion.v1_18` / `V1_18` is
current; `TombstoneSharedRowsMigration` with `Report` (`marked`) and `Error`,
`GeniusLocusKit.runTombstoneSharedRowsMigration(handle:now:)` (target
`GLKMigrationV1_17ToV1_18`, trait `MigrationV1_17ToV1_18`, floor
`MigrationFloor1_17`, in the default set and every older floor); Rust
`migrate_tombstone_shared_rows`, `TombstoneSharedRowsMigrationReport`,
`TombstoneSharedRowsMigrationError` (feature `migration-v1-17-to-v1-18`, floor
`migration-floor-1-17`, in `default` and every older floor). Swift
`VectorSimilaritySignal.spec` gains `corpusIndexState: CorpusIndexStateStore? =
nil`, which the default signal set passes, so the Swift pass drops
CorpusKit-tombstoned probes and neighbours. The Rust counterpart's `index_state`
parameter and default-set forwarding are documented in 4.135.0; both ports now
drop those probes and neighbours when index state is supplied
(GENIUSLOCUSKIT_SPEC § Tombstoned content leaves every vector read).
Every other GLK read of the shared
VectorStore drops CorpusKit-tombstoned content ids with no signature change. A
failed tombstone read empties its lane and records degraded `corpus.tombstones`
(the vector-similarity signal's exception is documented in 4.135.0), except on
the BM25 lane: Swift's BM25 read throws out of the recall, and Rust's
empties the lane with no stage (open; needs a CorpusKit change). The Brain
sweeps skip on a failed read with no marker (open). The centroid fold filters
tombstoned sources on fold and rebuild only, in both ports; a removal subtracts
the contributions it is given. The expunge integrity sweep does not bump the
recall generation in either port.

### 4.132.0 -- 2026-10-19

- Pre-encryption orphan guard: GLK open refuses a zero-length canonical estate
  file beside its .pre-encryption aside (EstateEncryption T13, rulings 1 and 5
  landed); fixture rows emptyOrphaned/emptyLinkedOrphaned; known-limit text
  updated.
- The version matches GENIUSLOCUSKIT_SPEC.md (4.132.0).

### 4.131.1 -- 2026-10-19

- Version aligned with GENIUSLOCUSKIT_SPEC.md 4.131.1 (Rust dependency list
  corrected). No interface change.

### 4.131.0 -- 2026-10-19

- FactExtractionKitProviders text corrected: the
  Rust inline extractor is `NuExtractInline::new(spec, engine)`;
  `NuExtractInline::load` was removed by FactExtractionKit. No GeniusLocusKit
  signature changes.
- The version matches GENIUSLOCUSKIT_SPEC.md (4.131.0).

### 4.130.0 -- 2026-10-19

- Estate catalog and open posture, estate directory symbolic link (SPEC
  § ESTATE_CATALOG and § ESTATE_OPEN_POSTURE).
  `verifyFilesStayInside` / `verify_files_stay_inside` refuses an estate
  directory that is itself a symbolic link (lstat, trailing separator dropped)
  with the existing `unreadableEstateManifest` / `UnreadableEstateManifest`
  case, detail `'<dir>' is a symbolic link, not an estate directory`; no new
  error case. A directory that does not exist is not refused. The check runs at
  a transient attach through `open(selecting:)` / `open_selecting`, at a manifest
  read, at the open-posture manifest gate (`manifestRefused` /
  `ManifestRefused`), and at `db delete`; a registered name returns before it in
  `open_selecting`. Both ports.
- The version matches GENIUSLOCUSKIT_SPEC.md (4.130.0).

### 4.129.0 -- 2026-10-19

- Estate open posture, pre-encryption orphan guard (SPEC § ESTATE_OPEN_POSTURE,
  R-93; EstateEncryption Caller duty 12). Both ports. New error case, no
  signature change: Swift `EstateOpenPosture.Error.preEncryptionOrphan(databaseURL:
  recovery:)`, Rust `EstateOpenPostureError::PreEncryptionOrphan { database,
  recovery }`. Returned by the origin forms and by the older forms that delegate
  to them, before any key call, when the canonical estate file is absent and its
  `.pre-encryption` aside is present; nothing is written. Adding a case is
  source-breaking for an exhaustive `switch` or `match` over the error; such a
  consumer must name the new case.
- Caller duty (R-93): report the error text as given and stop. Do not create the
  estate at the canonical path and do not rename the aside.
- The shared posture fixture gains the file state `orphaned` and five rows that
  expect `preEncryptionOrphan` (four shipping, one harness); both ports' table
  tests read it.
- Known limit (R-93): EstateEncryption ruling 5 (path normalisation) has not
  landed in Rust. The wording is identical across the two ports; the recovery
  path text can differ for a path with `.` or `..` components or a relative
  path (SPEC § ESTATE_OPEN_POSTURE, known limits).
- The version matches GENIUSLOCUSKIT_SPEC.md (4.129.0).

### 4.128.0 -- 2026-10-18

- Estate open posture, key origin (SPEC § ESTATE_OPEN_POSTURE, R-81 step 1).
  New forms beside the old: Rust `resolve_with_key_origin` and
  `resolve_file_with_key_origin` returning `Option<EstateOpenPostureKeyOrigin>`;
  Swift `resolveWithKeyOrigin(for:)`, `resolveWithKeyOrigin(databaseURL:
  registered:declaresPlaintext:)`, `provideKeyWithOrigin(for:)` and
  `provideKeyWithOrigin(databaseURL:)`, with `EstateOpenPosture.KeyOrigin`
  (`minted`, `existing`, `recreatedFromBackup`, `restoredFromBackup`). Swift
  never returns the backup cases (R-12). The old forms keep their signatures
  and are removed in R-81 step 3.
- Rust `EstateOpenPostureError::InstallKeyRefusedBesideEncryptedEstate { key,
  estate, detail }` (R-78) carries the first-key refusal beside an encrypted
  estate. Swift has no equivalent error yet, because its mint takes no
  directory; this is a current port difference, held open by R-102 point 1.
- The mint-path text is corrected in both ports: the Swift `provideKey` entry
  names `createFirstKey()` and its `duplicateKey` fallback, and the Rust
  `create_install_key` entry names the R-78 refusal.
- Front matter description extended to 4.128.0.

### 4.127.0 -- 2026-10-18

- COW branching, disqualification (SPEC B-11, I-7, C-9). Swift
  `BranchHandle` gains `disqualificationReason`, `isDisqualified` and
  `disqualify(reason:)`; `GeniusLocusKitError` gains `branchDisqualified` and
  `emptyDisqualificationReason`. The documented case list now also names
  `branchNotActive` and `activeBranchQuotaExceeded`, which predate this change
  and were already in code. Rust gains the coordinator verb
  `glk_disqualify_branch`, `EstateBranch::disqualification_reason()` and
  `is_disqualified()`, and the `BranchError` variants `Disqualified` and
  `EmptyDisqualificationReason`. The marker is orthogonal to `BranchStatus`
  (no new case) and in memory only.
- Corrected the Rust drift: there is no `BranchHandle` trait in Rust; the
  concrete type is `EstateBranch` in `branches.rs`, and the write verbs are
  coordinator methods.
- The Branch error parity row is confirmed by the DQ1 to DQ9 run (Swift 1604
  passed, Rust 1466 passed).
- Corrected the registry note: the citation is I-7, not I-15 (I-15 is
  cross-version parity), and a terminal branch releases its rows and keeps a
  status shell.
- The COW branching parity row names the full refusal set in both ports.

### 4.126.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. New Rust function
`EstateOpenPosture::encryption_pending(record: &EstateRecord) ->
Result<bool, EstateOpenPostureError>`, the read-only twin of Swift
`encryptionPending(for:)`: true for a registered record whose file is
plaintext with something at its key path (lstat), false otherwise and for
transient and PostgreSQL records; it never calls `load_install_key`,
`create_install_key` or `ensure_install_key` and never writes. Swift
`encryptionPending(for:)` and `encryptionPending(databaseURL:registered:)`
keep their signatures; the probe behind them now reads Keychain attributes
only (no key bytes) and fails rather than prompts, so a malformed item
reports pending where it threw `malformedKey` before. No Swift signature
changes.

### 4.125.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports; no signature change.
`GLKMigrationCatalog.prepare(kit:handle:now:offlineUpgrade:)` reads the
format stamp and decides every refusal before any write, so a refused estate
is byte for byte unchanged; geometry normalization runs only on an accepted
estate (current, fresh, or historical with `offlineUpgrade: true`). A Swift
build whose chain does not reach the current format refuses a historical
estate with `noHistoricalMigrationsCompiled` before normalization. Rust
`run_migration_chain` already refused first; unchanged.

### 4.124.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Rust only, port parity. Rust
`GrantStore::debit_budget(id, amount) -> Result<f64, GrantStoreError>` joins
the grant store's refusing reads: a pre-1.17 `scope_json` or `lifetime_json`
returns `GrantStoreError::UnconvertedWireForm` on an estate stamped 1.17 or
later and `GrantStoreError::LegacyWireForm` below, before anything is
written, as Swift `debitBudget` already did. The refusing reads are now Swift
`get`, `active`, `expired`, `debitBudget`; Rust `get`, `active_stored`,
`active_grants`, `active`, `expired`, `set_budget`, `debit_budget`. No
signature change.

### 4.123.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports, additive. Swift: new
case `GrantError.unconvertedWireForm(id: UUID, column: String)`, whose
`errorDescription` is the re-issue fix-it (package helper
`GrantWireForm.unconvertedFixIt(id:column:)`). Rust: new variant
`GrantStoreError::UnconvertedWireForm { id: Uuid, column: String, fix_it:
String }` and `pub fn unconverted_wire_form_fix_it(id: &Uuid, column: &str)
-> String`, re-exported at the crate root. The grant store's reads (Swift
`get`, `active`, `expired`, `debitBudget`; Rust `get`, `active_stored`,
`active_grants`, `active`, `expired`, `set_budget`) give the new refusal on
an estate stamped 1.17 or later; below that, `legacyWireForm` /
`LegacyWireForm` and their upgrade fix-it are unchanged. No signature
changes. The shared vectors gain `unconverted_fix_it`.

### 4.122.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports. New error case, no
signature change: Swift `EstateOpenPosture.Error.estateFileHasOtherLinks(databaseURL: URL)`,
Rust `EstateOpenPostureError::EstateFileHasOtherLinks { database: PathBuf }`,
returned by `resolve` / `resolve_file` for a zero-length database file with
more than one link (R-55, EstateEncryption Caller duty 9), before any key
call. Adding a case is source-breaking for an exhaustive `switch` / `match`
over the error; there is none outside this kit. The `FileState` listing
gains the `empty` case it already had.

### 4.121.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports. Rust
`EstateOpenPosture::resolve_file` gains a fourth parameter `backup:
Option<&InstallKeyBackup>` (`None` is `InstallKeyBackup::platform_default()`;
breaking for direct callers of `resolve_file`, none outside the crate);
`EstateOpenPosture` gains `pub encryption_pending: bool` and
`encryption_pending_notice() -> Option<&'static str>`; new
`ENCRYPTION_PENDING_NOTICE`. `EncryptedEstateKeyMissing.detail` carries the
library's fix-it text. Swift: new `EstateOpenPosture.encryptionPendingNotice`,
`encryptionPending(for:) throws -> Bool` and
`encryptionPending(databaseURL:registered:) throws -> Bool`; `provideKey`
throws `encryptedEstateKeyMissing` for a ciphertext file with no key.
`DerivationSyncStorage` forwards `encryption_pending` / `encryptionPending`.

### 4.120.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports. Swift
`GLKMigrationPreparation` gains `grantUnreadableIDs: [String]` (init parameter
defaults to `[]`, additive). Rust `MigrationChainExt::run_migration_chain` and
`run_offline_migration_chain` return `Result<MigrationChainReport,
MigrationChainError>` (was `Result<(), _>`); new `MigrationChainReport {
grant_unreadable_ids: Vec<String> }`. Both carry the 1.17 grant hop's
unreadable ids out of the chain; empty when the hop did not run.

### 4.119.0 -- 2026-10-17

The version matches GENIUSLOCUSKIT_SPEC.md. Wording only: the grant
wire-form hop report's `unreadableIDs` / `unreadable_ids` names grants the
owner must re-issue. No signature changes.

### 4.118.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports, no signature change.
`runSharedContentMigration(handle:now:embeddingModels:)` /
`run_shared_content_migration` and `runWholeRecordFloatVacuumMigration(handle:now:)`
/ `run_whole_record_float_vacuum_migration` obtain their VectorStore with
`VectorStore.shared(for:sidecarURL:)` / `VectorStore::shared_for` on the
estate's storage (SPEC I-26a). New failure: when the storage already has a live
store opened with a different sidecar, the shared-content migration throws
`SharedContentMigrationError.storageFailure` / returns `StorageFailure` at
`legacyInventoryCaptured`, and the vacuum throws
`WholeRecordFloatVacuumMigrationError.vacuumFailed` / returns `VacuumFailed`,
both before any row is deleted.

### 4.117.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. Both ports, R-42. § Estate format
1.17 and the grant wire-form hop (new): `EstateFormatVersion.v1_17` /
`V1_17` is current; `GrantWireFormMigration` with `Report`, `Error`,
`run(storage:now:)`, `convertedScope`, `convertedLifetime` and
`GeniusLocusKit.runGrantWireFormMigration(handle:now:)` (target
`GLKMigrationV1_16ToV1_17`, trait `MigrationV1_16ToV1_17`, floor
`MigrationFloor1_16`; every older floor and the default trait set gain the
step); Rust `migrate_grant_wire_form`, `GrantWireFormMigrationReport`,
`GrantWireFormMigrationError`, `converted_scope`, `converted_lifetime`
(feature `migration-v1-16-to-v1-17`, floor `migration-floor-1-16`; every older
floor and the default feature set gain the step). `GrantScope` and
`GrantLifetime` `Codable` (Swift) and serde (Rust) read and write the
type-tagged wire form with the `until` deadline as ISO-8601 millisecond text.
`GrantError.legacyWireForm(column:)` with `GrantError: LocalizedError`
(Swift), `GrantStoreError::LegacyWireForm { column, fix_it }` and
`legacy_wire_form_fix_it` (Rust) refuse a pre-1.17 form with the fix-it
naming `mootx01 upgrade`. The § Grant model listing also names the existing
`invalidCustodyParameters` case.

### 4.116.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. Estate open, both ports (SPEC
§ 5 B-1a): the first estate admission in a process runs `EideticLib.warm()`
(Rust `eidetic_lib::warm`) once. Swift: internal `OffPoolOnceLoader` and the
static gate `GeniusLocusKit.fdcReadiness` (`Intake/FDCReadiness.swift`),
awaited by `open(storage:owner:identityKeyStore:federate:frozen:)`. Rust:
module `first_capture_warmup` (`rust/src/first_capture_warmup.rs`),
crate-internal `start_once` called from `open_with_policy` and
`register_estate`, plus the `test-seams` probes `has_started()` and
`is_complete()`. Missing FDC artifacts terminate the process at the first
open. No existing signature changes; no new public call outside the test
seams.

### 4.115.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. Rust
`EstateCatalog::set_configuration_directory_override` keeps its signature; a
thread that never called it now reads the most recent override any thread
set instead of the platform directory. No signature changes.

### 4.114.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. Estate catalog test seams, both
ports: Swift adds `@_spi(Testing) @TaskLocal static var
scopedConfigurationDirectory: URL?`, which wins over
`configurationDirectoryOverride` and is visible only to the task that binds
it; `configurationDirectoryOverride` keeps its name and type and is now
lock-guarded rather than `nonisolated(unsafe)`. Rust
`set_configuration_directory_override(Option<PathBuf>)` keeps its signature
and becomes per thread. Additive in Swift; no signature changes in either
port.

### 4.113.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. Estate catalog, both ports
(MULTI_ESTATE_SERVE_SPEC): `EstateCatalog` gains `mounted`,
`isMounted(name:)`, `mount(name:)` and `unmount(name:)` (Rust `mounted()`,
`is_mounted`, `mount`, `unmount`), and `EstateCatalogError` gains
`cannotUnmountDefault` (Rust `CannotUnmountDefault`). `rename`, `remove`
and `load` keep or check the stored mounted list. Additive: no existing
signature changes.

### 4.112.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. The `DerivationSyncStorage` row
names the `Storage` members the wrapper forwards to its base. Rust adds the
`merge_shard`, `estimated_reclaimable_bytes` and `perform_maintenance`
forwards; the trait defaults answered for the base before. No signature
changes. Swift has no `mergeShard` on `Storage` and the Swift wrapper does not
conform to `StorageMaintenance` (known gap).

### 4.111.0 -- 2026-10-16

The version matches GENIUSLOCUSKIT_SPEC.md. `EstateOpenPosture.resolve(databaseURL:registered:declaresPlaintext:)`
(Swift) and `EstateOpenPosture::resolve_file` (Rust) accept the `empty` file
state that EstateEncryption added (R-38) and resolve it as they resolve an
absent file. No signature changes; the decision table fixture gains the
`empty` file state.

### 4.110.0 -- 2026-10-15

The version matches GENIUSLOCUSKIT_SPEC.md. Adds `Grant.storedInstant(_:)`
(Swift, public) and `Grant::stored_instant` (Rust, pub): the whole millisecond
the grant store keeps for an instant. `issueGrant` / `issue_grant` now issue a
grant's `issuedAt`, `until` and time-aging start at that instant (Swift signs
over them; Rust leaves signing to its caller), so the signature verifies after
a store round trip (SPEC I-9c, R-22). No other signature change.

### 4.109.0 -- 2026-10-15

The version matches GENIUSLOCUSKIT_SPEC.md. Grant concordance rows corrected
to the code and to R-22: Rust `Grant.issued_at`, `StoredGrant.revoked_at`,
`GrantLifetime::Until` and `DecayPolicy.started_at` hold Unix seconds in
memory; the signing payload carries them as Apple reference-date seconds in
both ports (SPEC I-9c), so a signature made in either port verifies in the
other. No signature change.

### 4.108.1 -- 2026-10-14

Corrections only, to the code in both ports; the version matches
GENIUSLOCUSKIT_SPEC.md. `RecallShape`: the whole-record dense keys
(`DenseSignal.randomIndexing`, `.lsa`, `.all`; Rust `DENSE_RANDOM_INDEXING`,
`DENSE_LSA`, `DENSE_SIGNALS`), `antiSimilarLanes` and `floatMetric` are
compiled in every build, with no compile condition in either port. NMF,
PPMI and FDC are retired techniques (SPEC § ExternalCorpus hybrid recall, Embedding-provider
selection; SPEC 3.32.0): no `ppmi`, `nmf` or `fdc` dense-signal key exists
and none is selectable in either port.

### 4.108.0 -- 2026-10-14

Synced to the code, both ports; the version now matches GENIUSLOCUSKIT_SPEC.md,
the shared kit version. No code change.

- `open(storage:owner:identityKeyStore:federate:frozen:)` carries its three
  defaulted parameters, with what `federate` and `frozen` do.
- `captureKGFact` carries `extraction: KGFactExtractionMetadata = .empty`.
- `auditLog(for:)` is `public` and `async throws`; it pages `_storagekit_audit`
  with an HLC cursor on every call and holds no log per estate.
- The unified audit log section names the shared `HLC` (SubstrateTypes;
  Rust `substrate_types::hlc::HLC`) as the entry clock; GLK declares no clock
  type of its own.
- `glkEventLagPairs` carries `allowedRowIDs: Set<String>? = nil`.
- The Rust verbs are `EstateCoordinator` methods returning
  `Result<…, VerbDispatchError>`; the Rust mount-state read is
  `mount_state(&self, handle) -> Option<EstateMountState>`.
- Regular-mode capture names the CorpusKit queue API it uses:
  `CorpusContentEngine.enqueueChange(_:cursor:capturedAt:)` /
  `enqueueChangeBatch`, `mountIngestQueue`, `awaitIngestDrain`.
- Package layout: 202 Swift source files in the main target; the migration
  floors run `MigrationFloor1_0` … `MigrationFloor1_15` and the Rust
  `migration-floor-1-0` … `-1-15` features through the 1.15→1.16 step; the
  current estate format is 1.16; the crate's default features are the eight
  steps 1.8→1.9 … 1.15→1.16; the public type count is restated with how it
  is counted.
- § 4 lists every public error enum in both ports, `VerbDispatchError`
  included.
- § 5 runs the suites through `make test-one` and lists the eleven Swift
  test targets.
- The standing-signal count is fourteen (six always-on, eight
  preference-gated).
- The Rust scored-recall notes state that the BM25 and vector lanes read the
  registered Corpus and that AriaMcpKit's Rust memory search runs through
  `recall_scored`.
- `RecallOrigin` has the cases `external`/`External` and `internal`/`Internal`.
- `ExternalCorpus.hybridRecall(via:limit:now:)` takes a `CorpusContentEngine` and
  returns `[[CorpusContentHit]]`; the Rust `hybrid_recall` signature is stated.
- Concordance test cells name the test files that exist; the expunge-sweep
  row names `ExpungeIntegritySweepTests.swift`.
- The unified audit log section states each port's model: Swift holds no log
  and builds one per `auditLog(for:)` call; Rust keeps one stored log per
  estate (inserted empty on open, installed by hydration, appended to by
  `append_sensitivity_audit_entry` from the four `record_sensitivity_*`
  methods and by `append_grant_audit_entry` from `issue_grant` and
  `revoke_grant`, removed by `close`) read only by `audit_log`, while
  `current_audit_log`, `verify_audit_chain` and
  `verify_audit_chain_with_rejections` build a transient log from a drawer
  walk and store none of it in the registry.
- The Tier 1 preamble points to SPEC § 3 for the importing packages.
- The Rust chain verifier is `pub struct AuditChainVerifier` with
  `pub fn verify`, returning `pub struct AuditChainReport`
  (`audit/verifier.rs`); there is no free `audit::verify` function.
- The Rust lexical lane is read by both `recall_scored_multi_lane`
  (`Hybrid`, `CorpusOnly`) and `recall_fetch::run` (`UnionBest`).

### 4.86.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 4.86.0 -- 2026-10-13
Both ports. `ExpungeFrame` gains
`exportableOnly` (default `false`); Rust `EstateCoordinator::expunge` gains an `exportable_only` parameter, every
caller migrated (the Rust ARIA door passes `false`: it has no exportable-only setting). `ExpungeVerbOutcome` gains
`skippedNotExportable` / `skipped_not_exportable`, and its init takes all four fields.

### 4.85.0 -- 2026-10-13
Both ports.
`ExpungeFrame` gains `sensitivityCeiling` (default `.elevated`); Rust `EstateCoordinator::expunge` gains a
`sensitivity_ceiling` parameter, every caller migrated. The verb's own level pre-check is gone; the storage
tombstone skips and counts records above the caller's unlock (LOCUSKIT_SPEC B-8c). `ExpungeVerbOutcome` gains
`skippedAboveUnlock` / `skipped_above_unlock` and `tombstonedCount` / `tombstoned_count`, and its init takes all
three fields.

### 4.84.0 -- 2026-10-13
Both ports. `EstatePreferenceRow` gains
`factExtractorUnit` (`fact_extraction.extractor_unit`; Rust `FactExtractorUnit`, `ALL` now eight), `gpu` or
`neural_engine`, unset `gpu`; not a moved row. Behaviour: GENIUSLOCUSKIT_SPEC 4.105.0 § Estate preferences table.

### 4.83.0 -- 2026-10-12
Both ports. `EstatePreferenceRow` gains `factReceiptBypass` (`fact_extraction.receipt_bypass`;
Rust `FactReceiptBypass`, `ALL` 6 → 7). `movedFromSettings` / `MOVED_FROM_SETTINGS` unchanged (GENIUSLOCUSKIT_SPEC 4.104.0).

### 4.82.2 -- 2026-10-12

GENIUSLOCUSKIT_SPEC renumbered its 2026-10-05 4.64.0 entry
to 4.64.1 (SPEC 4.103.1), because the other development line also carries a SPEC 4.64.0. The 4.58.1 and 4.58.0
entries, which cite that SPEC entry, carry the new number in brackets. This interface's own 4.64.0 entries and
the SPEC 4.64.0 citations of the pool ceiling and keyword-only reindex are unchanged. No signature change.

### 4.82.1 -- 2026-10-12

Combines the entries of two development lines (one to 4.82.0, the other to 4.67.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: encoder placements report per lane over the second line's cross-encoder lifecycle states; union-best recall rows follow the second line's pool.

Under ruling M-R1 B the Rust `sorted_ids` is the pool taken before admission and `drawer_index` the admitted rows, while the Swift merged buffer holds admitted rows; the fetch passage states the difference, and the returned output agrees across ports.

### 4.67.0 -- 2026-10-12

Cross-encoder lifecycle surface (CROSSENCODER_INTERFACE 1.6.0): Rust `activate_cross_encoder`, `release_idle_cross_encoders`, `cross_encoder_lane_state`, `set_cross_encoder_timings`; `pair_scorer_for(handle, now_millis)`; Swift `activateCrossEncoder(for:)` replaces `activateCrossEncoderIfProvisioned(for:)`, `releaseIdleCrossEncoders(now:)`. Encoder placement reads the lane state through the existing unit and reason fields. Supersedes 4.40.0.

### 4.66.0 -- 2026-10-10

Both ports (SPEC 4.69.0, § Plan, fetch, compute, select and § Rust parity stage map). One recall pool and one read order in both ports. Swift (module-internal): `buildRecallPool` gains `proposedBM25:` / `proposedVector:` (default nil), the lane lists before their caps, so the pool admits every lane's proposals and a row a cap cut takes a slot with no source bit. Rust: `RecallReadCounts` gains `tie_content_loads` and `body_reads`; `RecallFetched` gains `pool_load_succeeded`; `FetchSeams` gains `force_pool_get_drawers_error`; `EstateCoordinator::inject_pool_get_drawers_error(msg)` (test-seams only, twin of Swift `_inject(poolGetDrawersError:)` / `_inject(hybridGetDrawersError:)` / `_inject(corpusOnlyGetDrawersError:)`); telemetry `metric_names::{POOL_GET_DRAWERS_DEGRADED, HYBRID_GET_DRAWERS_DEGRADED, CORPUS_ONLY_GET_DRAWERS_DEGRADED, POOL_HYDRATE_BODIES_MMR_DEGRADED, POOL_HYDRATE_BODIES_RETURN_DEGRADED}` (Swift `GLKMetricName` names). The crate-internal `pool_load_frame` is gone. No public signature changes.

### 4.65.0 -- 2026-10-10

Both ports (SPEC 4.68.0). Adds the composed-recall atomics (§ Handle-scoped estate reads, Composed-recall atomics): the verbs `chainWalk` / `chain_walk`, `boundRows` / `bound_rows`, `tunnelsAmong` / `tunnels_among`, `scoreUnitsBM25` / `score_units_bm25`, `spanScores` / `span_scores`, `scoreUnitsSpan` / `score_units_span`, `scoreUnitsFact` / `score_units_fact`, `applyRevisions` / `apply_revisions`, `hydrateUnits` / `hydrate_units`; the pure operators `order`, `split`, `orderUnits` / `order_units`, `scoreUnits` / `score_units`, `threshold`, `applyRevisions` / `apply_revisions`, `pick`; the types `ComposedRow`, `ComposedUnit`, `SequenceKey`, `SplitRule`, `UnitOrder`, `ScoreSignal`, `ScoreAggregate`, `UnitThreshold`, `PickMode`, `ComposedRevisionRow`, `ComposedMemberBody`, `ComposedUnitBody`, `ComposedHydration`, `ComposedRecallError`; the constants `chainWalkCeiling` / `CHAIN_WALK_CEILING`, `factSeedDepth` / `FACT_SEED_DEPTH`, `factMatchesPerFact` / `FACT_MATCHES_PER_FACT`. `RecallFetchPlan.doorIndex` / `door_index` gains `recall_composed` at 12.

### 4.64.0 -- 2026-10-10

Both ports (SPEC 4.67.0). Adds the handle-scoped batched tunnel read `activeTunnels(in:kinds:touching:direction:)` / `active_tunnels_touching`, delegating to `Estate.activeTunnels(kinds:touching:direction:)` / `Estate::active_tunnels_touching` (LOCUSKIT_INTERFACE 3.41.0).

### 4.63.0 -- 2026-10-09

Both ports (SPEC 4.66.0). No signature change to `mutate`, `withdraw` or `reanchor`; their contract narrows: a derived container-centroid fold that loses its race no longer fails the verb (§ Derived state after a committed mutation in the SPEC). Additive: Rust `signal_read::SignalReadError::CentroidCommitLost`, returned by `fold_container_centroid_sources`, `fold_freshly_encoded_container_centroid_sources` and `remove_container_centroid_sources` when the fenced checkpoint commit loses (it was `Underlying("centroid checkpoint changed")`); Swift keeps `CancellationError`. Constants: Swift `GeniusLocusKit.derivedCentroidFoldAttempts` (internal), Rust `EstateCoordinator::DERIVED_CENTROID_FOLD_ATTEMPTS` (`pub`), both 3. Test seams: Swift `forceCentroidCommitLossesForTests(_:)` (internal, `@testable`) and Rust `force_centroid_commit_losses_for_tests(usize)` (`test-seams`) treat the next N centroid commits as lost.

### 4.62.0 -- 2026-10-09

Both ports (SPEC 4.65.0, scope-first semantic lanes). Additive public surface (Rust): `recall_fetch::scoped_binary_nearest(probe, payloads, model_id, metric, limit) -> Vec<VectorMatch>`, the binary lanes' ranking of a scope's stored engrams (nearest first, ties by item id). Module-internal (Swift): `GeniusLocusKit.binaryLaneNearest(store:probe:modelID:limit:metric:scope:)` and `static scopedBinaryNearest(probe:payloads:modelID:metric:limit:)`; (Rust, private) `binary_lane_nearest`. Behaviour change without a signature change: under an `inWing` or `idIn` filter, `planAndFetchUnionBest` / `plan_and_fetch_union_best` and every unionBest recall fill the Hamming, fingerprint and dense lanes (`RecallFetched.vectorHits` / `denseHits`, Rust `vector_list` / `dense_list`) from the scope's drawers only; the read counts are unchanged. The dense lane calls CorpusKit's `within:` reads (CORPUSKIT_INTERFACE 2.43.0).

### 4.61.0 -- 2026-10-09

Both ports (SPEC 4.64.0). Additive public surface: `GeniusLocusKit.reindexKeywords(handle:now:)`, `EstateCoordinator::reindex_keywords`, Rust `recall_plan::RECALL_POOL_CEILING` and module `recall_pool` (`RecallPoolAdmission`, `admit_recall_pool`), `RecallFetched::pool_ceiling_dropped`; CLI `mootx01 reindex --lane keyword`. Module-internal (Swift): `recallPoolCeiling`, `RecallPoolAdmission`, `buildRecallPool`, `RecallFetched.poolCeilingDropped`. Contract change without a signature change: `RecallCandidateBuffer` no longer drops merges silently; its callers size it exactly and a merge past capacity is an asserted caller error.

### 4.60.0 -- 2026-10-09

No public signature change (SPEC 4.63.0). `reindexMissing(handle:now:retrainTail:among:)` with `among` rolls up only those drawers' rooms and wings and the estate root. `DutyKind.settlesOwnCensus` / `settles_own_census` (module-internal) includes `.anomalySweep`; the sweep's batch reports its pay-down to the census. Test seams, both ports: `setDutyCheckpointWALPages(_:)` (internal, `@testable`) and `EstateCoordinator::set_duty_checkpoint_wal_pages(i64)` (`test-seams`), which lower the WAL bound duty batches defer checkpoints to (default `dutyCheckpointWALPages` / `DUTY_CHECKPOINT_WAL_PAGES`, unchanged); Rust `with_deferred_duty_checkpoints` (crate-internal) takes the bound as a parameter.

### 4.59.0 -- 2026-10-09

Additive, both ports: `beginDeferredFactVectors(_:)` and `@discardableResult endDeferredFactVectors(_:now:) async throws -> Int` on `GeniusLocusKit` (public); Rust `EstateCoordinator::begin_deferred_fact_vectors(&self, &handle)` and `end_deferred_fact_vectors(&self, &handle, now) -> Result<usize, GeniusLocusKitError>`. The deferral and the coalesced room rollup's pending set are dropped on close; the manifest key `merkle_rollup_pending` ("1" / "0") is new. See SPEC 4.62.0.

### 4.58.0 -- 2026-10-09

Additive, both ports: `CentroidRebuildProgress` (`done`, `total`), `CentroidRebuildProgressObserver`, and `setCentroidRebuildProgressObserver(_:_:)` (Swift, on `GeniusLocusKit`) / `EstateCoordinator::set_centroid_rebuild_progress_observer(&handle, Option<observer>)` (Rust); the observer is dropped on close. `rebuildAllContainerCentroidLanes` / `rebuild_all_container_centroid_lanes` keep their signatures; `maxSources` now fails at the page that passes it rather than before any work (rows already written are inert). See SPEC 4.61.0.

### 4.57.0 -- 2026-10-08

`drainDuty(_:in:now:)` / `drain_duty` run whole inside the deferred-checkpoint bracket (replies and re-enqueue included); signature unchanged. New census settle `dutyBatchPaid(_:units:in:)` (Swift, internal) / `EstateCoordinator::duty_batch_paid` (Rust, `pub`, beside `duty_batch_ran`). `runSpanEncodeBatch(handle:now:)` / `run_span_encode_batch` no longer mark the span-encode census dirty; the drain settles it. See SPEC 4.60.0.

### 4.56.0 -- 2026-10-08

Duty batches and span-encode batches run with the estate and queue WAL checkpoints deferred to a bounded log (SPEC 4.59.0). New constants `GeniusLocusKit.dutyCheckpointWALPages` (Swift) and `brain::duty_queue::DUTY_CHECKPOINT_WAL_PAGES` (Rust), 32,768. Signatures unchanged.

### 4.55.0 -- 2026-10-08

`runSpanEncodeBatch` / `run_span_encode_batch_with` keep their signatures and results; a batch's span rows are written in one SynapseKit transaction (see SPEC 4.58.0). The internal `SpanVectorWriter` seam gains a batch write (`writeSpanVectors(_:)` / `write_span_vectors_batch`) whose default writes the drawers one by one.

### 4.54.0 -- 2026-10-08

The container-centroid fold (`foldContainerCentroidSources`, `removeContainerCentroidSources`, the rebuilds, and the Rust twins) writes its container vectors through SynapseKit `writeContainerVectors` / `write_container_vectors`: one transaction of upserts before the checkpoint commit and one of deletes after it. Signatures unchanged.

### 4.53.0 -- 2026-10-08

`foldContainerCentroidSources(_:sourceIDs:freshlyEncoded:now:)`, `removeContainerCentroidSources`, `rebuildAllContainerCentroidLanes` and the Rust twins keep their signatures; their cost is the batch and its memberships, never the size of a container or the number of containers, and their checkpoint layout changes (lane rows plus per-source member rows in `p05-container-members`, one atomic commit per fold; see SPEC 4.56.0). The container and lane revisions are order-independent digests. Test seams: Swift `centroidCheckpointRowsRead` now counts lane and member rows, plus `centroidCheckpointBytesRead` / `centroidCheckpointBytesWritten`; Rust `centroid_checkpoint_bytes() -> (usize, usize)` beside `centroid_checkpoint_rows_read()` (`test-seams`).

### 4.82.0 -- 2026-10-07
SPEC 4.102.0, Swift. Exclusion reasons: Swift writes v2 scoped clauses citing the chunk
qualification its positive route files; no public signature change.

### 4.81.1 -- 2026-10-07
The inline comments say `settings(prefix:)` lists only rows whose key
passes `contains`, and that `holdsRow` serves the fold and the seed capsules. Wording only.

### 4.81.0 -- 2026-10-07
Both ports. `EstateSettingKeys.contains` is visible-ASCII and byte-compared;
`setting` / `settings(prefix:)` are guarded; added `holdsRow` / `holds_row`; `setSetting` documented as a storage
primitive.

### 4.80.0 -- 2026-10-07
SPEC 4.100.0, both ports. Added: `EstateSettingKeys`, `EstateSettingError`,
`EstatePreferenceTable.setting` / `settings(prefix:)` / `setSetting` / `setSettings` (Rust `setting`, `settings`,
`set_setting`, `set_settings`), `ManifestPreferenceFold` / `manifest_preference_fold`. Changed: the writers
`provisionPreference(_:_:for:now:)`, `provisionFactConfidenceFloor(_:for:now:)`, `provisionModesConfig(_:for:now:)`,
`setFeaturePreference(_:for:now:)`, `setDeviceExecutionPreference(_:for:now:)`, `setWorkerPreferenceJSON(key:value:for:now:)`
and the Rust twins (a trailing `now_ms: i64`) write table rows; every reader reads the table only;
`provisionedRecallRoutePreferences(estate:)` becomes `(for:)`; `crossEncoderRoutingMetaKey` / `CROSS_ENCODER_ROUTING_META_KEY`
become `crossEncoderRoutingKey` / `CROSS_ENCODER_ROUTING_KEY`, and `modesConfigMetaKey` / `MODES_CONFIG_META_KEY`
become `modesConfigKey` / `MODES_CONFIG_KEY`. Removed: the internal Swift `provisionedModesConfig(estate:)`. The Rust
`EstatePreferenceKey` listing names all nine cases (`ALL: [Self; 9]`).

### 4.79.0 -- 2026-10-07
The typed refusal, both ports. `VerbError`
gains `everAcceptedRefused(verb:)` / `EverAcceptedRefused { verb }`. The remap returns it for LocusKit's S-3
`disciplineViolation` / `DisciplineViolation` whose reason equals `DrawerStore.everAcceptedExpungeRefusal` /
`drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL`, compared whole; every other estate error is still
`underlyingEstateFailure`.

### 4.78.1 -- 2026-10-07
The `expunge` entry names the scrubbed set as LocusKit `ExpungeOutcome.scrubbedIDs` /
`scrubbed_ids` and the id refusal. No signature changes.

### 4.78.0 -- 2026-10-07
`getDrawers(in:ids:matchingFrame:hydrationLevel:)` and
`resolveNodeNames(_:parentNodeIds:)` lose `preservePhysicalUUIDSpellings`: every id lookup matches both stored
spellings and name resolution answers under the caller's spelling (LOCUSKIT_SPEC § ID binding). GLK's own id
lookups (the wing-lexicon walk, the anomaly sweep's drawer read, `grants.id`) use the LocusKit id lookup in both ports.

### 4.77.0 -- 2026-10-07
Both ports. § Estate preferences table: `FactQualityLevelSetting`,
`FactQualityLevelError`, `qualityLevelRows` / `quality_level_rows`, `setQualityLevel` / `set_quality_level` (the rows
`fact_extraction.level.<kind>`; SPEC 4.95.0).

### 4.76.1 -- 2026-10-07
The expunge verb's refused siblings are those above the ceiling,
ever accepted (S-3), or refused by the gate on a corrupt row.

### 4.52.0 -- 2026-10-07

`DerivedSignalRebuildReport.currentLexiconWings` (Rust `current_lexicon_wings`,
serde-defaulted when absent): the touched wings whose lexicon was current and
therefore not rebuilt by `rebuildDerivedSignals` / `rebuild_derived_signals`
(GENIUSLOCUSKIT_SPEC 4.55.0). Both ports.

### 4.51.0 -- 2026-10-07

A drawer is never left unindexed and unqueued. `reindexMissing` gains `among: Set<String>? = nil` (Rust `sweep_reindex_missing(handle, among: Option<&HashSet<String>>)`): the sweep considers only those drawer IDs, and it skips a drawer a pending or claimed encode job already covers (CORPUSKIT_INTERFACE 2.36.0 `liveEncodeContentIDs`). Its wait on the encode queue ends on a stall (ten minutes with no fall in the outstanding count) instead of waiting forever on jobs nobody is draining. `reindexMissingDeferred` takes the same `among`. New `encodeUnqueuedOwed(_:)` / `EstateCoordinator::encode_unqueued_owed`: visible non-empty drawers minus indexed content minus pending and claimed jobs minus the records the drain gave up on; the `corpus_encode` lane's `pending` is the queue depth plus this count and its detail reads `unqueued: N` while it is non-zero, so `encodeSettled` is false while a drawer is unindexed and unqueued. The `mootx01 drain` finisher runs the sweep when the count is non-zero. AriaMcpKit (Rust) gains `queue_unqueued_encode_owed(coord, handle, now)` for that call. Both ports.

### 4.50.0 -- 2026-10-07

`drawers(in: handle, carryingLineages: [UUID]) async throws -> [Drawer]` (Swift,
`public extension GeniusLocusKit`) and `EstateCoordinator::drawers_carrying_lineages(&self,
handle, lineage_ids: &[Uuid]) -> Result<Vec<Drawer>, VerbDispatchError>` (Rust): the B-1
passthrough to `Estate.drawers(carryingLineages:)`, the hydrated rows of the asked
lineages of any state, by indexed lookup of only those lineages (LOCUSKIT_INTERFACE
3.35.0). VaultKit's resumable JSON import reads already-present records through it.

### 4.49.0 -- 2026-10-07

`occupiedLineageIDs(_ handle:, among:) async throws -> LineageOccupancy`
(Swift, `public extension GeniusLocusKit`) and `EstateCoordinator::occupied_lineage_ids(&self,
handle, lineage_ids: &[Uuid]) -> Result<LineageOccupancy, VerbDispatchError>` (Rust): the
B-1 passthrough to `Estate.occupiedLineageIDs(among:)`, the indexed lookup of only the
asked lineages; a lineage is occupied when any drawer row carries it (LOCUSKIT_INTERFACE
3.34.0). VaultKit's JSON import resume check reaches the store through it.

### 4.47.0 -- 2026-10-07

`rebuildDerivedSignals` / `rebuild_derived_signals` gains `lexiconBuildLimit` /
`lexicon_build_limit` (Rust: a new positional argument before `now_millis`),
and `GeniusLocusKit.importTailLexiconBuildLimit` /
`EstateCoordinator::IMPORT_TAIL_LEXICON_BUILD_LIMIT`; owed reason
`deferredToDrain` (SPEC 4.50.0).

### 4.46.0 -- 2026-10-07

`drainStatuses` / `drain_statuses` gains the `corpus_encode_blocked` lane (`DrainStatus.corpusEncodeBlockedName` / `CORPUS_ENCODE_BLOCKED_NAME`): the records the encode drain replied `.blocked` that still lack their index, rendered only while non-zero. `encodeSettled` / `encode_settled` still keys on `corpus_encode` alone.

### 4.76.0 -- 2026-10-06

`reconcileDerivedArtifacts` / `reconcile_derived_artifacts`
row: a fact copy contested by a source tightening leaves an accepted result retained, and before acceptance a
contested copy of an accepted artifact fact agrees. No signature change.

### 4.75.0 -- 2026-10-06

J4 B, both ports. `EstatePreferenceTable` gains `init(storage:estateID:)`
(Rust `with_estate`, `estate_id`), `storesInClear` / `stores_in_clear`, `jevRows` / `JEV_ROWS` and the audit
constants; `setJevJudge(judge:key:clearKey:allowPlaintextKey:now:)` / `set_jev_judge(.., allow_plaintext_key, ..)`
audits each Jev row written and refuses a clear-text key without the opt-in; the generic setters, `remove` and
`importSettings` refuse the Jev rows;
`JevJudgeSettingError` gains `plaintextKeyRefused` and `jevRowNeedsJevSetter` (Rust `PlaintextKeyRefused`,
`JevRowNeedsJevSetter`; the Rust generic setter returns `StorageError::InvalidQuery` with the same text).

### 4.74.1 -- 2026-10-06

The Mutation kind row: an exportability correction
re-grades the source's facts too, and an identical one on an active drawer is a no-op.

### 4.74.0 -- 2026-10-06

Both ports. The settings import marker on `EstatePreferenceTable`
(`settingsImported`, `importSettings`, `markSettingsImported` / snake-case twins) and
`PreferenceTableMigration.importInto` / `import_into`.

### 4.73.0 -- 2026-10-06

Both ports. `JevJudgeSettingError`, `JevJudgeSettingState`,
`EstatePreferenceTable.jevJudgeState` / `jev_judge_state` and `setJevJudge` / `set_jev_judge`; the fact duty's
judge-source bit and source access posture.

### 4.72.0 -- 2026-10-06

New § Estate preferences table: `EstatePreferenceRow`,
`EstatePreferenceTable`, `GeniusLocusKit.preferenceTable(for:)` / `EstateCoordinator::preference_table`, and the
upgrade step's `PreferenceTableMigration` (both ports). § Recall settings: the two settings are table rows; the file
reader and writer (`read(settingsDirectory:)`, `parse(configData:)`, `write(...settingsDirectory:)`, `SECTION` /
`EFFORT_KEY` / `CANDIDATE_PICK_KEY`) and the file refusals (`notAnObject`, `repeatsAKey`, `unreadable`, `unwritten`)
are gone; install takes the estate handle, the setters take `now`, Rust adds `RecallSettingsError::Storage`.

### 4.71.2 -- 2026-10-06

The `DerivationSyncStorage` row names LocusKit's Swift inbound seam as
`InboundSyncStorage` (under `SensitivityFilteredStorage`).

### 4.71.1 -- 2026-10-06

The Mutation kind row: the held-value no-op applies to
active drawers; any other drawer is refused.

### 4.71.0 -- 2026-10-06

The Mutation kind row: a sensitivity or trust correction re-grades
the source's facts in LocusKit; one naming the held value is a no-op. No GLK signature change.

### 4.70.0 -- 2026-10-06

`DerivationStore.acceptedWithQualityRank` / `accepted_with_quality_rank` and
`FactDerivationAdapter.localPublicationRank` / `LOCAL_PUBLICATION_RANK`, both ports, for the fact duty's peer settle.

### 4.69.0 -- 2026-10-06

The `DerivationSyncStorage` row: inbound rows pass through; the device-local
drawer and kg_facts bits are recomputed at LocusKit's inbound seam beneath it.

### 4.68.1 -- 2026-10-06

The `DerivationSyncStorage` row: an inbound `operationalBitmap` that is
not an integer or bitmap is refused with a type-mismatch storage error, a row that changes content without
sending it has the stored bits 28 and 29 cleared, and the rule applies only where the wrapper is installed.

### 4.68.0 -- 2026-10-06

New `DerivationSyncStorage` row: inbound drawer bits 28 and
29 are this device's. The `reconcileDerivedArtifacts` row states that an invalid stored row, a corrupt acceptance
pointer included, counts `invalid` and the pass moves on in both ports (Rust returned the error before). No
signature changes: the recipe id encoding (SPEC § FACT_EXTRACTION_DUTY) and the Swift publisher's receipt check
are internal.

### 4.67.0 -- 2026-10-06

`revokeGrant` / `revoke_grant` write before they read (SPEC § Grant
revocation order). New `GrantStore.exists(id:)` / `exists(id)`; `revoke` writes only a NULL `revoked_at`, so a
second revoke keeps the first, and returns whether it wrote (`Bool` / `bool`). New constants `GeniusLocusKit.unreadableGrantCustodyToken` (internal) and
`EstateCoordinator::UNREADABLE_GRANT_CUSTODY_TOKEN` (`"unreadable"`).

### 4.66.2 -- 2026-10-06

§ Recall time convergence: a schema-opened storage is the
caller error `schemaOpenedStorage` / `SchemaOpenedStorage` instead of a report that rewrote nothing.

### 4.66.1 -- 2026-10-06

§ Recall time convergence: the report gains `unreadable`,
the storage must not be opened with the LocusKit schema, the Swift error is `rowWithoutTextID`, and
`GLKMigrationCatalog.convergeRecallTraceTimes` is withdrawn.

### 4.66.0 -- 2026-10-06

New § Recall time convergence: `RecallTimeConvergence.run(storage:)`,
`RecallTimeConvergenceReport`, `RecallTimeConvergenceError` and `GLKMigrationCatalog.convergeRecallTraceTimes`
(Swift); `converge_recall_trace_times`, `RecallTimeConvergenceReport` and `RecallTimeConvergenceError` (Rust).

### 4.65.0 -- 2026-10-06

Rust `GrantError::StorageFailure(String)` (new): a grant-store or grant-audit
failure in `issue_grant` / `revoke_grant` no longer reports `GrantNotFound`. Rust
`GrantStoreError::InvalidRevocationTime { text }` (new): `revoke` refuses text the codec does not read. The
Rust grant writer stores native timestamps (SPEC I-9). § Grant concordance: the Rust `GrantStore` rows give
the real signatures (storage-backed, `Result<_, GrantStoreError>`), replacing an in-memory description.

### 4.64.1 -- 2026-10-06

`TypedFactRederiveReport` gains `incomplete`
(complete retired results only are marked); a dangling current pointer does not count
as current. `providerUpgradeSourceIsCurrent` / `provider_upgrade_source_is_current`
count a fact-extraction selection current only as the source's legacy or typed key.

### 4.64.0 -- 2026-10-06

Added the Rust-only upgrade
pass `rederive_retired_typed_fact_results`, its report and error, and
`retired_typed_target_policy_revision` in `genius_locus_kit_migrations`; `mootx01
upgrade` runs it in the derivation quality rank step. No public signature changes in
the kit: the typed fact work key's revision (Rust `typed_target_policy_revision`) and
the whole-source qualification work key change value in Rust, and the qualification
key in Swift. `providerUpgradeSourceIsCurrent` / `provider_upgrade_source_is_current`
(internal / public, unchanged signature) now count a fact-extraction selection current
only as the source's legacy or typed key (GENIUSLOCUSKIT_SPEC 4.74.0).

### 4.63.1 -- 2026-10-06

The 4.63.0 entry records that Swift
`validateQualificationProof`, public by default before, is now `internal`, with its
three-state result. No other change.

### 4.63.0 -- 2026-10-06

Added
`rewindDerivationAcceptance(_:)` (Swift, public) and
`EstateCoordinator::rewind_derivation_acceptance` (Rust), which `mootx01 upgrade`
calls in its derivation step. The `reconcileDerivedArtifacts` row states the
acceptance cursor's lap and that a fact result waiting on a cited qualification
receipt counts as `waiting`. The qualification proof check (Swift
`validateQualificationProof`, Rust `validate_qualification_exclusions`) returns
valid, waiting or refused; the Swift function, public by default in its `public
extension` and never listed here, is now `internal` (GENIUSLOCUSKIT_SPEC 4.73.0).

### 4.62.0 -- 2026-10-06

The exclusion-reason grammar paragraph: one internal parser and writer per port,
the two `coverage.reason` bodies as Swift received documents, Swift acceptance of
chunk qualifications and template selections, and the `invalid_template_selection`
preparation reason in Swift. The lattice scorer activation refuses a non-ASCII
policy `catalogId` or `policyRevision`, and Rust `activate_fact_qualifier` a
non-ASCII `templateCatalogId`, with `invalidManifest` naming the setting. No public
signature change.

### 4.45.0 -- 2026-10-06

`foldContainerCentroidSources(_:sourceIDs:freshlyEncoded:now:)` gains `freshlyEncoded: Bool = false`; `true` reads only the lane checkpoints the batch touches (SPEC 4.48.0). Rust adds `fold_freshly_encoded_container_centroid_sources(handle, source_ids, now_millis)` beside `fold_container_centroid_sources`, which keeps the full read. `container_centroid_fold_callback` folds the encoded batch by key. No other signature changes; `factExtractionWorkStatus` / `fact_extraction_work_status` return the same figures.

### 4.44.0 -- 2026-10-06

`DutyCensus` / `DutyCensus` gain `owedScopes` / `owed_scopes` and `refusedScopes` / `refused_scopes`; the internal scope-list census methods and the Rust `run_wing_lexicon_batch` are documented. `runRoomTopicsBatch` / `run_room_topics_batch` works from the census's owed rooms and its limit counts completed builds (SPEC 4.47.0). `LocusDrawerCorpusContentSource` overrides the batched read. No public signature changes.

### 4.43.0 -- 2026-10-06

`DerivedSignalRebuildReport` gains `owedSignals: [OwedDerivedSignal]` (`scopeID`, `lane`, `reason`); Rust `owed_signals` / `OwedDerivedSignal`. Swift `GeniusLocusKit.wingLexiconMaxDocuments` (4,096) is public, the default of `rebuildWingLexicon` and `rebuildScopedWingLexicons`.

### 4.61.0 -- 2026-10-05

Added
`DerivationStore.commitReplacingInvalid` / `commit_replacing_invalid`,
`LatticeSuggestionAdapter.artifactKind` / `ARTIFACT_KIND` (`fdc-score.v2`) and Rust
`DerivationIdentity::canonical_data_swift_numbers`. The fact extractor, fact
qualifier and lattice scorer activations refuse a non-ASCII recipe id or profile id
with `GeniusLocusKitError.invalidManifest`, naming the setting. No signature change
to an existing symbol.

### 4.60.0 -- 2026-10-05

Internal receive entry point: the
position lists add `textPositions` / `numberPositions` (Rust `text_positions` /
`number_positions`). Behaviour added with no signature change:
- `DerivationResult` construction refuses a non-ASCII envelope identifier with
  `DerivationStoreError.invalid` / `Invalid`.
- `configurePreferredWorker` and the fact extractor, lattice scorer and fact
  qualifier activations refuse a non-ASCII `localDeviceId` or `packageId` with
  `GeniusLocusKitError.invalidManifest`, in both ports.

### 4.59.2 -- 2026-10-05

No signature change. Rust
`capture_batch` writes each imported drawer's SSC facts on its own after the
batch commits, exactly as Swift `captureBatch` does.

### 4.59.1 -- 2026-10-05

No signature change. Rust `capture_batch` writes
the imported drawers' SSC facts in one block after the batch commits (the
order Swift `captureBatch` already had); the Rust 1.13→1.14 migration marker
write is a `Storage::transaction` block. Both follow PERSISTENCEKIT_SPEC B-2a
(every block writes through its own handle).

### 4.59.0 -- 2026-10-05

The receive
entry point gains, in both ports, the position lists Swift
`ReceivedJSON.identifierPositions(_:)` / `integerPositions(_:)` and Rust
`received_json::identifier_positions` / `integer_positions`, the step
`anyIndex` / `AnyIndex`, and the constant `confusableKeyScalars` /
`CONFUSABLE_KEY_SCALARS`. It refuses a key holding a confusable scalar, a bad
escape, a non-Int64 literal at an integer field and a non-ASCII or non-string
value at an identifier field (GENIUSLOCUSKIT_SPEC 4.67.0). Internal surface; no
public signature changes.

### 4.58.4 -- 2026-10-05

The `captureBatch` contract comment no longer names
`rowStore.beginTransaction()`, which Swift PersistenceKit removed (PERSISTENCEKIT_INTERFACE
2.0.0). The 1.13→1.14 derivation-coordination migration writes its markers in a
`storage.transaction` block. No signature change.

### 4.58.3 -- 2026-10-05

Rust `graph_score_map` and Swift
`graphHits` rank the admitted neighbours in discovery order (GENIUSLOCUSKIT_SPEC
4.65.1). No signature change.

### 4.58.2 -- 2026-10-05

The fetch record's lane lists: Swift `vectorHits`
merges Lane B by id at the higher score; Rust `graph_score_map` holds the admitted
neighbours only, in the frame's order; the Swift merged buffer drops no row. All
internal to the fetch tests' entry point; no public signature change
(GENIUSLOCUSKIT_SPEC 4.65.0).

### 4.58.1 -- 2026-10-05

The receive entry point paragraph lists the refusal of
containers nested past 64 levels in both ports (GENIUSLOCUSKIT_SPEC 4.64.0 [4.64.1]). No
signature change.

### 4.58.0 -- 2026-10-05

Derivation and fact-duty surface: the internal receive entry point
takes the received document. Swift `ReceivedJSON.requireUniqueKeys(_:)` is
`check(_:as:)`, `decode(_:from:)` requires `ReceivedDocument`, and the position list
is `dictionaryPositions(_:)`; Rust `require_unique_keys` is `check(bytes, document)`,
`from_slice` requires `ReceivedDocument`, and the list is `dictionary_positions`. No
public signature changes (GENIUSLOCUSKIT_SPEC 4.64.0 [4.64.1]).

### 4.57.1 -- 2026-10-05

Correction: Rust `sorted_ids` holds the capped lane lists' ids on every
union-best recall, unfiltered frames included (GENIUSLOCUSKIT_SPEC 4.63.1).
No signature change.

### 4.57.0 -- 2026-10-05

The fetch record's lane lists: Swift
`vectorHits` holds admissible rows only, as Rust `vector_list` does; Rust
`RecallFetched.sorted_ids` is the capped lane lists' ids (the compute stage's
rows), no longer every lane's uncut ids. Both are internal to the fetch tests'
entry point; no public signature changes (GENIUSLOCUSKIT_SPEC 4.63.0).

### 4.56.0 -- 2026-10-05

Derivation and fact-duty surface: a received envelope or artifact
that repeats a key is refused in both ports, through the internal receive entry
point (Swift `ReceivedJSON`, Rust `derivations::received_json`). No public
signature changes (GENIUSLOCUSKIT_SPEC 4.62.0).

### 4.55.0 -- 2026-10-05

`captureBatch` comment: every drawer is one
`insertCaptureBatch` transaction, in input order and all-or-nothing.

### 4.54.0 -- 2026-10-05

Derivation and fact-duty surface: the fact-result artifact rows
(`facts-v1`, `canonical-facts-v1`) state the `filedAt` unit, which is Apple
reference seconds in both ports, as the `Grant` row states `issued_at`. Swift fact
artifacts change from milliseconds since 1970 to this form, so their digests change
once (GENIUSLOCUSKIT_SPEC 4.60.0).

### 4.53.1 -- 2026-10-05

`captureBatch` comment: superseding drawers
are one `insertSupersedingBatch` transaction, not per-item `addDrawerCovered`.

### 4.53.0 -- 2026-10-05

The wing lexicon observer is a LocusKit
session observer that folds each wing once per source transaction (§ Wing
lexicon query and recall); no public signature change.

### 4.52.0 -- 2026-10-05

Both ports. `acceptTransferredDerivation` / `accept_transferred_derivation`
take the time the table already named (`now: Date` / `now_millis: i64`); `reconcileDerivedArtifacts`
/ `reconcile_derived_artifacts` pass their own. Every caller passes it; no default.

### 4.51.0 -- 2026-10-05

Correction (SPEC 4.56.0): the internal Swift count is
`laneAdmissibilityLoads` (the load reads every lane's uncut ids and gives the question's withheld count);
the internal test seam `_inject(laneAdmissibilityError:)`. No public signature change.

### 4.50.0 -- 2026-10-05

The lexical lane is ranked and cut after the frame's admissibility in both ports (SPEC
4.55.0): `lexicalRankByID` / `lexical_rank_by_id` and `bm25Hits` / `bm25_list`
hold admissible rows only; the internal Swift `RecallReadCounts.lexicalAdmissibilityLoads` counts the
load that decides it. No signature change.

### 4.49.0 -- 2026-10-05

Additive: `FactExtractionWorkStatus.blockedReason: String?` / `blocked_reason: Option<String>`, the
first blocked-provider source's reason (a compile the Neural Engine refused, say); `detail` ends with
`; blocked reason: R` when it is set. Both ports.

### 4.48.0 -- 2026-10-04

`persistedRecallSettings()` / `persisted_recall_settings`; `RecallSettings.write` / `write_effort` / `write_candidate_pick` refuse a file the reader refuses and leave it unchanged.

### 4.47.0 -- 2026-10-04

§ Recall settings: `CrossEncoderCandidatePick` / `CandidatePick`, `RecallSettings`, `RecallSettingsError`, `bm25ListCap` / `bm25_list_cap`, and the kit / coordinator accessors `recallSettings`, `setRecallSettings`, `installRecallSettings`, `setRecallEffort`, `setCandidatePick` (snake case in Rust); `provisionedCrossEncoderLimits` / `provisioned_cross_encoder_limits` take the effort; `RecallFetchKey` carries the BM25 list cap. Additive except the limits signature and the fetch key.

### 4.46.0 -- 2026-10-04

`DerivationAcceptancePolicy.activeProviderRecipeID` / `active_provider_recipe_id` with `withActiveProviderRecipe` / `with_active_provider_recipe`, and `PreparedDerivationAcceptance.activeProviderRecipeID` / `active_provider_recipe_id()`. Additive: existing initializers keep their signatures.

### 4.45.2 -- 2026-10-03

The in-memory serve reads the active record's encoder settings; the Rust factories charge the admission ledger before the model loads.

### 4.45.1 -- 2026-10-03

`has_runtime_accounting_context()` (Rust); the SQLite and PostgreSQL opens install the admission ledger; the Rust factories charge it before the model loads.

### 4.45.0 -- 2026-10-03

Encoder compute units, both ports: `EncoderLane`,
`EncoderComputeUnits` (`read(settingsDirectory:)` / `read`,
`parse(configData:)` / `parse`, the `config.json` `encoder` keys
`compute_unit` and `bulk_compute_unit`, both `neural-engine` by default),
`setEncoderComputeUnits(_:)` / `set_encoder_compute_units`;
`spanEncoder(for:lane:)` / `span_encoder_for_lane` and
`releaseBulkSpanEncoder(for:)` / `release_bulk_span_encoder` for the bulk
lanes' own span encoder. `EncoderPlacementReport` gains `lane` and
`requestedUnit` / `requested_unit`; one report per kind and lane; Rust
`from_placement` and `not_loaded` take the lane and the requested unit;
the serve line names the lane and, off the requested unit,
` (requested <unit>)`.

### 4.44.0 -- 2026-10-03

- `storedFactConfidenceFloor(for:)` / `stored_fact_confidence_floor`: the floor as stored, nil / `None` while unset;
  an unset floor takes the active extractor's default (a judge package's `default_cut`) in the extraction batch.

### 4.43.1 -- 2026-10-03

- The 4.43.0 contract moves to its own section; the 3.43.0 entry is restored.

### 4.43.0 -- 2026-10-03

- `factExtractionSourceStatus` / `fact_extraction_source_status` and `FactExtractionSourceStatus` (both ports).
- Rust `FactExtractionBatchWork::cancellation` and `GeniusLocusKitError::Cancelled`.
- `activateFactExtractor` / `activate_fact_extractor` keeps its signature; a recipe switch now marks the
  fact-extraction census stale.
- Section "Fact extraction source status and the Rust batch cancellation".

### 4.42.0 -- 2026-10-02

Combines the entries of two development lines (one to 4.39.0, the other to 4.41.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 4.39.0 -- 2026-10-02

- `DerivationOutcomeSpellingBackfill` / `normalize_derivation_outcome_spellings` and their report.
- The fact extraction batch calls `ShapedFactExtractor.prefetch` / `endPrefetch` for a stage-ordered extractor
  (GENIUSLOCUSKIT_SPEC § Fact extraction batch prefetch).

### 4.42.0 -- 2026-10-02

- Manifest `cross_encoder_pool` / `cross_encoder_head` bound the cross column scored for a formula with no directive, as they do a routed apply (SPEC 4.45.0). No signature changes.

### 4.38.2 -- 2026-10-01

`restoreCandidates` / `restore_candidates` count publications
only; the duty's attempt records are skipped. Signatures unchanged.

### 4.38.1 -- 2026-10-01

Both ports: `DerivationStore.rankedResults` /
`ranked_results` is replaced by `restoreCandidates` / `restore_candidates`,
which lists the ranked results and then the unranked ones and runs its filter,
order and limit in the storage query. The name never appeared in a
release.

### 4.38.0 -- 2026-10-01

Both ports. § Estate format 1.16 and the per-result quality rank
added: `EstateFormatVersion.v1_16` / `V1_16` current, the 1.15 → 1.16 capsule
(`DerivationQualityRankMigration`, `runDerivationQualityRankMigration`;
`migrate_derivation_quality_rank`), the frozen 1.15 composite
(`preQualityRankEstateSchemaDeclaration` / `pre_quality_rank_composite_schema`),
and the rank backfill (`DerivationQualityRankBackfill`,
`GLKMigrationCatalog.backfillDerivationQualityRanks`;
`backfill_derivation_quality_ranks`). `DerivationStore` schema v2 and the new
reads `acceptanceIsDangling`, `rankedResults`, `danglingAcceptances` (Rust
`acceptance_is_dangling`, `ranked_results`, `dangling_acceptances`).
`DerivationReceiverReport.restored`. `FactDerivationAdapter.publish` takes
`onDiscardFailure`; Rust `publish_with_profile` takes `on_discard_failure`.

### 4.37.0 -- 2026-10-01

Combines the entries of two development lines (one to 4.31.0, the other to 4.36.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 4.31.0 -- 2026-10-01

§ Canonical payload format convergence added:
`CanonicalPayloadConvergence.run(storage:)`, `CanonicalPayloadConvergenceReport`
and `GLKMigrationCatalog.convergeCanonicalPayloads(kit:handle:)`; Rust
`converge_canonical_payloads`, `CanonicalPayloadConvergenceReport` and
`CanonicalPayloadConvergenceError`. The Rust derivation receiver compares a
stored canonical value with the artifact's value converted as the publisher
stores it; no public signature changes there.

### 4.30.0 -- 2026-10-01

`DerivationStore.commit` / `commit`: an acceptance pointer whose result row is
missing selects nothing and is replaced. Fact publication discards the staged
result after every attempt (an accepted or filed one is kept). Signatures unchanged.

### 4.29.0 -- 2026-10-01

`DerivationStore.discardUnaccepted(resultID:)` / `discard_unaccepted` added:
a declined, refused, failed or stale fact publication leaves no
unaccepted staged result.

### 4.28.0 -- 2026-10-01

§ Fact-extraction duty public surface: a refused source re-runs
inference on the next run and a repeated refusal backs off (30 s doubling,
capped at an hour); signatures unchanged.

### 4.27.0 -- 2026-10-01

§ Fact-extraction duty public surface: `FactPublicationRefusal`
(Swift) and `FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION` (Rust);
`FactExtractionBatchResult.refusedSources` / `refused_sources`. A refused
publication is a per-source outcome and never ends the batch.

### 4.26.0 -- 2026-10-01

Combines the entries of two development lines (one to 4.25.0, the other to 4.22.0). The two lines numbered some versions independently, so a version number can appear twice below.

§ Template fact projection: a rewrite that changes an active fact's triple
clears its operational bit 14; signatures unchanged.

### 4.25.0: 2026-09-30

Fact review (contract 2.0.0 C17): the fact confidence floor accessors and
text form, `acceptKGFact` / `declineKGFact` (Rust `accept_kg_fact` /
`decline_kg_fact`), `declineReason`, `GeniusLocusKitError.factNotProvisional`
and `VerbDispatchError::FactNotProvisional`.

### 4.24.0: 2026-09-30

`TemplateFactReprojectionReport.converted` / `converted`: the rewritten facts
whose stored v3 payload fields were converted to v4 fields (contract 2.0.0
C1b). The listing also names `awaitingAcceptance` / `awaiting_acceptance`,
which the report already carried.

### 4.23.0: 2026-09-30

Rust `EstateCoordinator::active_tunnels_to(handle, drawer_id)`, the twin of
Swift `activeTunnels(in:to:)`: same filter and `filed_at` ascending order. The
ARIA v2 knowledge journal reads successor edges through it.

### 4.22.0: 2026-09-29

Template fact projection (CONTRACT C15): `TemplateFactReprojection`,
`TemplateFactReprojectionReport` and `GLKMigrationCatalog.reprojectTemplateFacts`;
Rust `reproject_template_facts`, `TemplateFactReprojectionReport` and
`TemplateFactReprojectionError`.


### 4.41.0 -- 2026-10-02

Rust `encoder_placements` reads each seam's `compute_placement()`
(`EncoderPlacementReport::from_placement(kind, model_id, placement)`): the
ONNX Runtime encoders report their provider's unit, candle reports `cpu`;
the activation and cross-encoder load lines print the same unit and
fallback reason.

### 4.40.0 -- 2026-10-02

`activateCrossEncoderIfProvisioned(for:)` (internal, Swift): the packaged
cross encoder loads when the estate's substores are wired, after the span
encoder, instead of at the first rerank; `encoderPlacements(for:)` then
reports its unit at serve start. The Rust port keeps its first-rerank load
(its encoders move to ONNX).

### 4.39.0 -- 2026-10-02

Adds `countStatusDrawers(in:)` / `count_status_drawers(handle)` and `countStatusKGFacts(in:)` / `count_status_kg_facts(handle)`, the handle-scoped forms of LocusKit's status counts (LOCUSKIT INTERFACE 3.29.0), both ports; `moot_estate_status` takes its memory, fact and subject counts from them.

### 4.38.0 -- 2026-10-02

Adds `EncoderPlacementReport` (with `Kind` / `Unit`; Rust
`EncoderPlacementKind` / `EncoderPlacementUnit`), `serveLine(estateUUID:)` /
`serve_line`, and `encoderPlacements(for:)` / `encoder_placements`, both
ports (§ Encoder placement). `drainStatuses` / `drain_statuses` report the
`wing_lexicon`, `room_topics` and `lattice_score` lanes from the duty
queue's last census, with `, census <N>s ago` or `, census pending` in the
detail (SPEC 4.41.0). No other signature changes.

### 4.37.0 -- 2026-10-01

Swift only (SPEC 4.40.0): the `span_encode` / `facts.vectors` detail of a
registered encoder that reports a `ComputePlacement` reads `model: <id> on
<unit>`. No signature changes in this kit.

### 4.36.0 -- 2026-10-01

SPEC 4.39.0. `RecallRanker.rankUtilityTerms` / `rank_utility_terms` bound a lane rank to the pool size before the utility. `RecallSignalLog.num` / `recall_signal_log::num` print `null` for a non-finite value, so `final`, `formulaScores` and every numeric field of a row stay JSON; a reader treats `null` as not scored.

### 4.35.0 -- 2026-10-01

Removed: `SpanRerankStage.spanRerank(head:query:encoder:store:)` / `span_rerank::span_rerank`, the composite encode-read-score entry no production path called once the union-best fetch encodes the query and reads the span rows itself; `SpanRerankStage.score(head:queryVector:rows:)` / `span_rerank::score` is the stage's only entry and the span parity suites call it with the fixture's query vector and rows. Parity fix: the Rust Hybrid and CorpusOnly lanes read the lexical list at `frontier_k`, as the Swift lanes do; the depth-`LEXICAL_DEPTH` read belongs to the union-best fetch alone. The Rust fetch cache field is initialised in every build (it was gated behind the test seams).

### 4.34.0 -- 2026-10-01

SPEC 4.38.0, both ports. Added: the union-best plan and fetch types (see the table row "Union-best plan and fetch"), `GeniusLocusKit.planAndFetchUnionBest(_:_:frontierK:)` / `EstateCoordinator::plan_and_fetch_union_best(handle, request, now)`, `last_recall_read_counts(handle)` (Rust), `SpanRerankStage.score(head:queryVector:rows:)` / `span_rerank::score`, `RecallFormula.readsSpan(parameters:)` / `reads_span`, the manifest key `recall_formula_by_door` (`RecallFetchPlan.byDoorMetaKey` / `RECALL_FORMULA_BY_DOOR_META_KEY`) with `provisionedRecallFormulaByDoor(estate:frame:)` / `provisioned_recall_formula_by_door`, `parseByDoorWord` / `parse_by_door_word`, `byDoorFormula(_:door:)` / `by_door_formula`, `doorIndex` / `door_index`. Changed: `RecallRanker.rank(rows:context:techniques:select:)` / `recall_ranker::rank(rows, ctx, techniques, select)` and `everyFormulaScores(rows:context:techniques:)` / `every_formula_scores(rows, ctx, techniques)` take the techniques the log scores (each formula's resolved parameters and its proposal mask); `RecallRankContext` / `RankContext` drop `manifestParameters` / `shapeParameters` (`manifest_parameters`, `shape_parameters`). Removed: the single-function union-best path (`recallUnionBest` before SPEC 4.38.0, the union-best arms of Rust `recall_scored_multi_lane`, which now serves Hybrid and CorpusOnly). `GLKRecallResult` is unchanged; `withheldBySensitivity` under a union-best question with no named scope counts the question's candidates.

### 4.33.0 -- 2026-10-01

Developer mode (SPEC 4.37.0, ADR-034). `RecallRankContext` / `RankContext` gain `manifestParameters` and `shapeParameters` (`manifest_parameters`, `shape_parameters`: the raw manifest and Shape tables the request resolved; defaulted empty in Swift, set at every construction in Rust). `RecallRanker.everyFormulaScores(rows:context:)` / `recall_ranker::every_formula_scores(rows, ctx)` score the pool under every `RecallFormula` with `parameters(for:manifest:shape:)` and return each formula's scores and ranks. The signal log header gains `formulas` (the library in order); each row gains `formulaScores` {name: score} and `formulaRanks` {name: 1-based rank}, written in library order. `RecallSignalLog.header`/`line` and `recall_signal_log::header`/`line` take the new arguments. `resolveLaneListFormula` returns the manifest table as a third element; `fuseLaneLists` takes `manifestParameters:`/`shapeParameters:`. Developer builds only.

### 4.32.0 -- 2026-09-30

Developer mode (SPEC 4.36.0). `GeniusLocusKit.developerLogPath(for:door:)` (internal) replaces `developerLogPath(for:)`: the configured signal log path for the request's `door`, door-prefixed for every door but `memory_search`; `RecallSignalLog.doorPath(_:door:)` / Rust `recall_signal_log::door_path(path, door)` and `EstateCoordinator::developer_log_target_for_door(handle, door)` name the file (`<dir>/<door>-<basename>`, the configured path for `nil`, empty or `memory_search`). The three Ranker context sites (corpusOnly, hybrid, unionBest) pass `request.door`. Developer builds only; the Rust helpers exist under the `developer` feature.

### 4.31.0 -- 2026-09-29

Developer mode (SPEC 4.34.0). `configureSignalLog(_:runID:for:)` / `configure_signal_log(handle, path, run_id)` (the run id `config.json` `signal_log_run` names; the path form keeps its default), `RecallSignalLogTarget`, `GeniusLocusKit.developerLogPath(for:)` / `developerLogRunID(for:)` (internal; Rust `developer_log_target`) exist only under the package trait `Developer` (`MOOTX01_DEVELOPER`) / the Rust feature `developer`; `RecallSignalLog` / `recall_signal_log` likewise. `RecallRankContext.logRunID` / `RankContext.log_run_id`; `RecallCandidateBuffer.magnitudes` / `RecallRows.magnitudes` and `magnitudeKeys` / `MAGNITUDE_KEYS` (developer builds). The log schema: a query header line per scored recall (`kind`, `runId`, `query`, `formula`, `scoring`, `pool`, `denseFactor`, `parameters`, `budget`, `laneWeights`; `RecallSignalLog.header` / `recall_signal_log::header`, `laneWeightKeys` / `LANE_WEIGHT_KEYS`) and `magnitudes` on every row line. `GLKRecallScoring.log_name` (Rust; the Swift raw value). The product settings gain `signal_log_run` (Rust `ProductSettings.signal_log_run`; Swift `SignalLogBuilder.target(settingsDirectory:)` replaces `path(settingsDirectory:)`). Package manifests: GeniusLocusKit trait `Developer` (default-on for the kit's own build), apps/mootx01 trait `Developer` forwarding it; Cargo features `developer` on GeniusLocusKit, AriaMcpKit and the product crate. `RecallFormula.readsSpan` / `reads_span` were removed in 4.30.0.

### 4.30.0 -- 2026-09-29

`RecallFormula` gains `logAgreement`, `softOr`, `softAnd` and `evidence` (Rust `LogAgreement`, `SoftOr`, `SoftAnd`, `Evidence`; `ALL` is 12; the raw values are the wire names) with their `defaultParameters` (`w_<lane>` over `laneRankKeys`, `missing`, `p` for the power means; `RecallFormula.rankUtilityLaneWeights` / `RANK_UTILITY_LANE_WEIGHTS`). `readsCross` becomes `readsCross(parameters:)` / `reads_cross(&HashMap)`: the rank-utility formulas request the cross column only at a positive `w_cross`. `readsSpan` / `reads_span` removed (nothing read them). Internal helpers `RecallRanker.rankUtilityTerms(rows:parameters:)`, `RankUtilityTerm`, `evidenceBuckets`, `evidenceUnrankedBucket`, `evidenceBucket(rank:)` and their public Rust twins `rank_utility_terms`, `RankUtilityTerm`, `EVIDENCE_BUCKETS`, `EVIDENCE_UNRANKED_BUCKET`, `evidence_bucket`. SPEC 4.33.0.

### 4.29.0 -- 2026-09-29

`RecallDirector.fuseLaneLists(_:formula:parameters:laneWeight:query:scoring:limit:contentKeyMap:logPath:)` (internal; `formula` and `parameters` added; the `raw` formula selects the ordered list merge, every other formula the score sort). `RecallFormula.laneListDefault(for:)` / `RecallFormula::lane_list_default(scoring)` (`raw` for `.raw`, `rrf` otherwise). `RecallDirector.resolveLaneListFormula(estate:request:)` (private) resolves the hybrid and corpus-only formula as step 5.45 does; the Rust hybrid block's `lane_formula` / `lane_parameters` are its twin, and the Rust hybrid rows carry `final_score` = the entering list's score. SPEC 4.32.0.

### 4.28.0 -- 2026-09-29

`RecallWeights` gains `span` and `cross` (Swift `init(locus:bm25:vector:span:cross:matrix:fieldFit:diversity:graph:)`; Rust struct fields; `uniform` / `UNIFORM` 0.25 each). `RecallSignalBudget.Column` / `SignalColumn` gain `span` and `cross` after `vector` (`BUDGETED` is nine columns; `all` / `allCases` ten keys), with the effective budgets `span` / `cross`. `RecallShape.SignalKey.span` / `.cross` (`signal:span`, `signal:cross`) and `RecallShape::SIGNAL_SPAN` / `SIGNAL_CROSS`. `RecallFormula.readsSpan` / `reads_span` is true for `weighted`. The Rust `absent_signal_columns` takes `span_scored` and `cross_scored`. SPEC 4.31.0.

### 4.27.0 -- 2026-09-29

`RecallMatrixScorer.fieldFit(queryCoords:candidateCoords:matrix:)` (internal; was `fieldFit(queryCoords:matrix:)`) and the new Rust `MatrixTier::field_fit(query_coords, candidate_coords) -> f32`: the correlation mass of the bitmap field values a candidate shares with the query anchor (SPEC 4.30.0). RecallDirector step 5.6 and the Rust matrix-aware branch call them per candidate.

### 4.26.0 -- 2026-09-29

The signal log line (both ports, byte-identical) gains `raw` between `final` and `locus`: the row's lane-max relevance (`buffer.final` after step 6), the input the `raw`, `discriminative` and `crossRerank` formulas read; `RecallSignalLog.line(query:id:selectedRank:formula:final:raw:...)` / `recall_signal_log::line(..., final_score, raw, ...)`. The unionBest lane's `RecallRankContext.rrfLanes` / `RankContext.rrf_lanes` is `RecallCandidateBuffer.laneRankKeys` / `LANE_RANK_KEYS` (was empty). The Swift unionBest binary supplier calls `findNearest(probe:modelID:limit:metric:)` with the Shape's binary metric and reads `VectorMatch.score` when present; the step 5.85 back-fill measures the Shape's metric (EngramLib `jaccardSimilarities` / `jaccard_similarities` under Jaccard). No public signature changes beyond the internal log line.

### 4.25.0 -- 2026-09-29

The Ranker (SPEC 4.28.0), both ports. `RecallFormula` (public enum: `weighted`, `raw`, `discriminative`, `rrf`, `lexical`, `logBlend`, `rankConsensus`, `crossRerank`; `defaultParameters`, `unionBestDefault(for:)`) and the internal `RecallRanker.rank(rows:context:select:)` / `recall_ranker::rank(rows, ctx, select)` with `RecallRankContext` / `RankContext` and `RankedRow`; Rust `RecallRows` (`record_lane`, `record_lane_order`), `LANE_RANK_KEYS`. `RecallShape.formula` / `formula` and `formulaParameters` / `formula_parameters` (Codable-additive; `resolvedFormula` / `resolved_formula`; Rust `with_formula`, `with_formula_parameters`). Manifest keys `recall_formula`, `recall_formula.<wing>`, `recall_formula_params`, `recall_formula_params.<wing>` (`recallFormulaMetaKey` / `RECALL_FORMULA_META_KEY`, `recallFormulaParamsMetaKey` / `RECALL_FORMULA_PARAMS_META_KEY`). `RecallScoreVector.span` / `cross` (raw; NaN when not scored; Swift init defaults). The signal log line, written by the Ranker on every scored recall: `query`, `id`, `selectedRank`, `formula`, `final`, `raw` (4.26.0: the row's lane-max relevance), `locus`, `bm25`, `vector`, `dense`, `span` (null when not scored), `cross` (null when not scored), `fieldFit`, `coOccurrence`, `temporal`, `graph`, `preference`, `sources`, `ranks` ({lane: 1-based rank} in `laneRankKeys` order), `denseSignals`; keys in that order, numbers with six decimals, both ports byte-identical. `scoreCrossColumn(handle:request:directive:profile:limits:candidates:)` / `score_cross_column` returns the best logit per scored id, the strict-eligible set, the report and the degraded flag (the stage no longer reorders). Removed: `rrfFuseN`, `mergedLaneWeights`, `SpanRerankStage.fuse`, `FusedLexicalEntry`, `SpanRerankStage.rrfK` / `RRF_K`, `CrossEncoderStage.fuse`, `CrossEncoderStage.reorder`, `runCrossEncoderStage` and their Rust twins; the fixture `cross_encoder_parity.json`; `span_rerank_parity.json` no longer carries `order`, `span_weight`, `rrf_k`. New reason `CrossEncoderStage.Reason.laneUnsupported` / `reason::LANE_UNSUPPORTED`. The explainer's `score:` line gains `cross:<logit>` for a scored hit. CorpusKit `floatSimilarityPerSignal` and SynapseKit `FloatMetric.distance` are the reads the back-fill uses (their own interfaces).

### 4.24.0 -- 2026-09-29

`configureSignalLog(_:runID:for:)` / `configure_signal_log(handle, path, run_id)` (developer builds only since 4.31.0): set or clear the recall signal log path for an estate. With a path set, every union-best matrix-aware recall appends one JSON line per scored candidate in the fused buffer (not only the returned rows) (4.25.0: written by the Ranker on every scored recall, with `formula`, `span`, `cross` and `ranks`; see 4.25.0): `query`, `id`, `selectedRank` (1-based rank in the returned list, 0 when not returned), `final`, the eight buffer columns `locus`, `bm25`, `vector`, `dense`, `fieldFit`, `coOccurrence`, `temporal`, `graph`, `preference`, the source mask `sources`, and `denseSignals` (each voting dense provider's normalised cosine by model id, kept beside the fused `dense` column). Keys in that order, numbers with six decimals, both ports byte-identical. The log never affects ranking; a write failure is logged and swallowed. The host reads the path from `config.json` key `signal_log` at serve open.

### 4.23.0 -- 2026-09-29

`drainStatuses` / `drain_statuses` render four derived-signal lanes while a Corpus is registered: `retrain_basis` (LSA basis with RI), `wing_lexicon` (PPMI), `room_topics` (NMF) and `lattice_score`, each the duty queue's debt count; none gates `encodeSettled`. New `reclaimStaleDutyJobs(for:)` / `reclaim_stale_duty_jobs` resets claimed ("cur") jobs on every duty stream to "new" for a finisher that is the estate's only process; `mootx01 drain` calls it before its settle passes. The drain's settle loop and the dreaming pass now pay the `wing-lexicon` and `room-topics` duties (both ports for the drain; the Swift dreaming pass).

### 4.22.0 -- 2026-09-28

Combines the event-time line's entries (to 4.20.0) with the derived-signals line's entries (to 4.21.2). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 4.20.0 -- 2026-09-28

- `Ordering` mirror renamed to `ByEventTimeDesc` / `ByEventTimeAsc` (Rust
  `verbs::frames`); no signature changes. See SPEC 4.24.0 for the ranking
  rule.

### 4.19.0 -- 2026-09-28

- `memoriesForFacts(_:factIDs:limit:) -> [String: [FactMemoryMatch]]` /
  `memories_for_facts(handle, fact_ids, limit) -> Result<HashMap<String,
  Vec<FactMemoryMatch>>, GeniusLocusKitError>`: the batch form of
  `memoriesForFact`, one drawer pass for every requested fact; per fact the
  single read's exact result; `memoriesForFact` delegates with one id.
  GENIUSLOCUSKIT_SPEC 4.22.0. Both ports.

### 4.18.0 -- 2026-09-28

- No substitute encoder (ruling 2026-09-28: only one encoder is ever on).
  `activeEncoderModelSpec(for:)` / `active_encoder_model_spec`, which
  answered the floor model for a registry with no active row or a closed
  storage, is removed. `activeEncoderModelRecord(for:)` /
  `active_encoder_model_record` is the strict read: nil / `Ok(None)` for no
  active row, an error when the storage is not open or the read fails
  (Rust returns `Result<Option<EncoderModelRow>, VerbDispatchError>`).
- `activateSpanEncoder(for:seedIfAbsent:)` / `activate_span_encoder(handle,
  seed_if_absent)` and `activateSpanEncoderIfProvisioned(for:seedIfAbsent:)`
  / `activate_span_encoder_if_provisioned(handle, seed_if_absent)` take the
  seed flag with no default. Seeding runs only at a writable open
  (provision and serve); the span-encode duty and fact-vector pass retries
  and a frozen open never seed. Swift's `frozen:` parameter and Rust's
  `activate_existing_span_encoder` are folded into the flag.
- An estate with no active `encoder_models` row, or an unreadable record,
  has its encoder lane off: no encoder registered, the resolver is asked
  for no model, nothing is written under any model id, drawers and facts
  stay owed, one lane-off log line per handle per open.
- `span_encode` and `facts.vectors` drain detail: `model: <id>`,
  `encoder not loaded`, `encoder off: no active encoder recorded`, or
  `encoder off: active encoder record unreadable`. Both ports.

### 4.17.0 -- 2026-09-28

- Fact vectors and fact reads: `FactProbe`, `FactHalf`, `FactVectorMatch`,
  `FactMemoryMatch`, `FactLexicalMatch`; `factsNearest`,
  `factsMatchingText`, `memoriesForFact`, `factsForMemory`, `factsLikeFact`
  (Rust `facts_nearest`, `facts_matching_text`, `memories_for_fact`,
  `facts_for_memory`, `facts_like_fact`); `DrainStatus.factVectorsName` /
  `FACT_VECTORS_NAME` (`"facts.vectors"`, the recall signal id);
  `RecallShape.SignalKey.facts` / `SIGNAL_FACTS` (`"signal:facts"`, the
  signal's stage switch, read by no stage until the recall signal registry
  is built). `captureKGFact`, `retireKGFact`, `runSpanEncodeBatch`,
  `reindexMissing` and `drainStatuses` gain the fact-vector behaviour;
  `encodeOwedFactVectors` is public, and every import tail ends with it.
  Rust adds the paged fact pass (`FactVectorPage`, `RetiredFactSweepPage`,
  `prepare_fact_vector_pass`, `sweep_retired_fact_vector_page`,
  `encode_owed_fact_vector_page`) and the kept background fact pass
  (`FactVectorPass`, `begin_fact_vector_pass`,
  `attach_fact_vector_pass_thread`, `fact_vector_pass_should_rerun`,
  `take_fact_vector_pass_thread`, `fact_vector_pass_is_current`). Rust
  `derived_rebuild_span(handle, open)` becomes `open_derived_rebuild_span`,
  returning a `DerivedRebuildSpanToken`, and `close_derived_rebuild_span`,
  which ignores a token from an earlier open of the estate (Swift, internal:
  `openDerivedRebuildSpan` / `closeDerivedRebuildSpan`); each estate open
  assigns a fresh span generation, and a span opened on a handle that is not
  open opens nothing and returns a token no later close matches. Every fact write re-reads the fact after
  setting bit 14 and deletes the rows of a fact retired meanwhile. The duty's retired-fact sweep and its
  owed-fact batch each read after a per-estate in-memory cursor, so a holder
  whose delete keeps failing, or a fact whose encode keeps failing, cannot
  starve the ones behind it. See
  GENIUSLOCUSKIT_SPEC 4.21.0 § FACT_VECTORS. Both ports.


### 4.21.2: 2026-09-28

Removed `rebuildScopedLSA` / `rebuild_scoped_lsa` from the wing LSA surface; neither port had a caller, and `rebuildDerivedSignals` / `rebuild_derived_signals` covers the rebuild.

### 4.21.1: 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 4.21.0: 2026-09-28

ADR-037: `EstateFormatVersion.v1_15` / `V1_15` current, the 1.14 → 1.15
`TemplateMaskMigration` capsule (trait `MigrationV1_14ToV1_15` / feature
`migration-v1-14-to-v1-15`, floor 1.14), `preTemplateMaskEstateSchemaDeclaration`
/ `pre_template_mask_composite_schema`, and
`GeniusLocusKitError.templateLibraryRefused` / `TemplateLibraryRefused`.

### 4.20.0: 2026-09-26

Combine the signal, fact, filing, receiver and worker interfaces with the other development line's rebuild progress and serve-transport/retrain ownership interfaces.

### 4.19.0 — 2026-09-23

Publish actual room-topic, qualifier, filing, canonical-query, receiver, worker preference/status/discovery and local-resource APIs; replace proposed facade assumptions with current names.

### 4.16.0 -- 2026-09-25

- `ServeTransport`, `serveTransport(for:)` / `serve_transport`,
  `setServeTransport` / `set_serve_transport`, `basisRetrainOwed(for:)` /
  `basis_retrain_owed`, `requestRetrainIfResident` /
  `request_retrain_if_resident`; `reindexMissing` gains `retrainTail`
  (public). See GENIUSLOCUSKIT_SPEC 4.19.0.

### 4.15.0: parallel branch records

This version number was used independently on the two branches.

**One line (2026-09-22):**

Add signal discovery, selected read values/operations and receipt/error semantics for estate RI FP32.

**Other line (2026-09-25):**

- `derivedRebuildProgress(for:)` / `derived_rebuild_progress`,
  `setRebuildProgressObserver(_:_:)` / `set_rebuild_progress_observer`,
  `RebuildProgress`, `RebuildProgressObserver`; Rust `derived_rebuild_span`
  takes `&self` and `record_rebuild_progress` is public. See
  GENIUSLOCUSKIT_SPEC 4.18.0.


### 4.14.0 -- 2026-09-22

- No public surface change. Under an `inWing` filter the unionBest lexical
  lane calls CorpusKit's scoped read (`bm25TopKBySource(query:limit:within:)`
  / `bm25_top_k_by_source_within`) with the locus lane's admitted rows; see
  GENIUSLOCUSKIT_SPEC 4.17.0, lane 2.

### 4.13.0 -- 2026-09-20

- FactExtractionKitProviders: `CoreAINuExtractInlineFactExtractor`
  (Swift; `init(configuration:)` loads on first request, `init(spec:run:)`
  is the host seam) and `NuExtractInline<B: NuExtractBackend>` built by
  `NuExtractInline::new(spec, engine)` (Rust, `inline` feature;
  `NuExtractRuntimeBackendFactory::load` builds the engine it hosts).
  Selected by `FactExtractorBuilder` and `build_fact_extraction_cycle` under
  the compile-time define and feature (ADR-031). Worker default unchanged.

### 4.12.0 -- 2026-09-20

- `EstateSpanContext.pendingSpanEncodeBatch` / `pending_span_encode_batch`
  is `Estate.spanIndexDebtBatch` / `span_index_debt_batch` mapped to the
  duty's items; the 200-row walk of `activeDrawersAfter` is gone. Internal
  seam, both ports.
- `activateSpanEncoder` / `activate_span_encoder` log one line naming the
  model, `encoder_batch` and `MOOTX01_ENCODE_THREADS` (Rust passes the
  thread count to `SpanEncoderFactory.make_with_batch`; Swift records it).

### 4.11.0 -- 2026-09-20

- `SpanVectorWriter.beginBatch()` / `endBatch()` (Rust `begin_batch` /
  `end_batch`, default no-ops); the production writer maps them to
  `VectorStore.beginDeferredIndex` / `publishResidentIndex`, and the duty
  calls them around its write loop. Internal seam, both ports.

### 4.10.0 -- 2026-09-20

- The duty census, both ports: `DutyCensus` / `DutyCensus` with
  `dutiesTouched(by:)` / `duties_touched_by`, `dutyBatchRan(_:in:)` /
  `duty_batch_ran`, `countDutyDebt(_:in:now:)` / `count_duty_debt`, the Rust
  `duty_census(&handle)` view; `dutyDebt` / `duty_debt` answer from the
  census. `enqueueDuty` reads the fact-extraction status fold only when debt
  is owed.

### 4.9.0 -- 2026-09-19

- `FlatLayoutMigration` moves from the `GLKMigrationFlatLayoutToCatalog`
  target into GeniusLocusKit (same trait, target and umbrella entry gone);
  `EstateCatalog.open()` runs it; `EstateCatalogError.twoDefaultEstates(flat:catalog:)`;
  `FlatLayoutMigration.pending(configurationDirectory:)`,
  `reclaimDefaultSlot(configurationDirectory:record:ownerIdentifier:)`,
  `ReclaimOutcome`, `ReclaimRefusal`. Swift only; the Rust port never wrote
  the flat layout.

### 4.8.0 -- 2026-09-19

- `SubjectProducerError` (`refused(reason:)` / `unavailable(reason:)` ↔
  `Refused(String)` / `Unavailable(String)`); Rust
  `SubjectProducer::subject_for_content` returns `Result<String, SubjectProducerError>`;
  `SubjectBackfillReport.refused` ↔ `refused`; the `subject_backfill` drain
  row's detail gains `, refused: <n>`.

### 4.7.0 -- 2026-09-18

- ADR-027: `EstatePreferenceKey.chestContradictionCandidates` / `.chestRecallDiversity` (default off); lane 3 in `contradictionCandidatePairs`; the recall request's `chestDiversity` override.

### 4.6.0 -- 2026-09-18

- Chest surface as landed, both ports: `AnomalyContainer`, `anomalySweepOwedContainers`, `markAnomalySweepContainerDirty`, `chestRebinOwedRooms`, `runChestRebinBatch`; `DutyLimits.anomalySweepChests` / `chestRebinBatch` (settings `anomaly_sweep_chests`, `chest_rebin_batch`); the pre-image and the Swift prepare/score/settle triple are withdrawn (the Swift batch detaches its pairwise loop inside `runAnomalySweepBatch`).

### 4.5.0 -- 2026-09-18

- Chests (ADR-026): `DutyKind.chestRebin`; `DutyLimits.anomalySweepChests` (renamed from the shipped `anomalySweepRooms`) and `chestRebinBatch`; `anomalySweepPrepare/Score/Settle` and the Rust `anomaly_sweep_*` triple; `ShingleSimilarity.quantised`; the pre-image write on the content-rewrite verb. Chest surface section added.


### 4.4.0 -- 2026-09-17

Additive, both ports: `DutyKind.anomalySweep` / `DutyKind::AnomalySweep` (wire `anomaly-sweep`; in `residentDuties` / `RESIDENT`); `anomalySweepOwedRooms(_:now:) -> [(wing, room)]` / `anomaly_sweep_owed_rooms(&handle, now) -> Vec<(String, String)>` (folds the audit log into the owed-room list; this is the duty's debt); `runAnomalySweepBatch(_:limit:now:) -> Int` / `run_anomaly_sweep_batch(&handle, limit, now) -> usize` (rooms scored); `DutyLimits.anomalySweepRooms` / `anomaly_sweep_rooms` (default 8) from settings key `duties.anomaly_sweep_rooms` (`ProductSettings.dutyAnomalySweepRooms` / `duty_anomaly_sweep_rooms`). Rust `brain::anomaly_flag_sweep::score_room(estate, wing, room, threshold, now)` is the shared per-room scorer. `anomalyFlagSweep` / `anomaly_flag_sweep` unchanged.

### 4.3.0 -- 2026-09-16

`signalTick(in:now:)` / the Rust governor before-tick hook enqueue owed duties and no longer drain them; hosts run a duty worker (AriaResident). `DutyLimits.subjectBackfillBatch` default 32. `StandingSignalScheduler` / `SerialLaneScheduler` acquire, heartbeat and release their drain lease around the signal drain. Both ports.

### 4.2.0 -- 2026-09-16

Additive: `DrainStatus.rejected: Int?` / `rejected: Option<usize>` (the fact lane reports the rejected corpus; other lanes nil); `FactExtractionWorkStatus.nextRetryAt: Date?` / `next_retry_at: Option<f64>`; `FactExtractionWorkStatus.rejected` now counts bit-29 rows. The fact lane's `pending` no longer includes rejected sources. Both ports.

### 4.1.0 -- 2026-09-16

Additive: `DutyLimits` (fact batch, subject batch, fact source lease; `init(settings:)` / `from_settings`), `configureDutyLimits(_:for:)` / `dutyLimits(for:)` and the Rust twins; `payDutyUntilSettled` gains an optional `progress` observer (Rust `pay_duty_until_settled_with`) and is documented as the settle loop (the bulk path; callers `drain` and `upgrade`); Signal 14 takes its cadence from the host through `ResidentConfig`. No signature removed. Both ports.

### 4.0.0 -- 2026-09-16

Replace snapshot persistence with native record-refresh, migration and reclamation contracts.

### 3.43.0 (2026-09-16)

`factExtractionWorkStatus(_:now:) async throws -> FactExtractionWorkStatus` /
`fact_extraction_work_status(&EstateHandle, now_ms)` report `runnable`,
`inFlight`/`in_flight`, `partial`, `retrying`, `blocked`, `rejected`,
`notApplicable`/`not_applicable`, `completedEmpty`/`completed_empty` and `detail`.
The batch result additionally reports processed chunks, scanned/deferred/
inapplicable/rejected sources and `madeProgress`/`made_progress`. Duty drain
reports carry `madeProgress`; continuation is progress even before a source
settles. `dutyDebt` accepts an optional supplied `now` (default current time).

Rust `prepare_fact_extraction_batch(&EstateHandle, limit, now_ms)` returns
`Option<FactExtractionBatchWork>`; `run(self)` owns independent kit handles and
runs outside the resident coordinator mutex. Swift preparation is internal;
the queued public duty methods use its equivalent sendable work value. Domain
publication belongs to LocusKit. See [workflow contract](GENIUSLOCUSKIT_SPEC.md#-fact_extraction_duty--bounded-source-grounded-extraction).

### 3.42.0 (2026-09-16)

`DutyKind`, `DutyDrainReport`, `dutyDebt(_:in:)`, `enqueueDuty(_:in:now:)`, `enqueueOwedDuties(in:now:)`, `drainDuty(_:in:now:)`, `drainDuties(in:now:kinds:)`, `payDutyUntilSettled(_:in:now:)` and the Rust twins `enqueue_duty` / `drain_duty` / `drain_duties` / `pay_duty_until_settled` / `claim_duty_jobs` / `complete_duty_job`: the queued form of the span, subject, facts, fact-extraction and retrain duties on the per-estate queue's `duty-*` streams. `signalTick` queues owed duties before the scheduler tick and drains the unsignalled ones after it. `lsaRetrainingDocumentBackstop` (10,000,000) is public, and `countDrawerRows(in:)` joins the handle reads so the estate ping can compare against it.

### 3.41.0 (2026-09-16)

The `span_encode` drain lane is rendered whenever the embedding provider is
`encoder`, loaded or not, with the detail naming the state. `runSpanEncodeBatch(handle:now:)`
/ `run_span_encode_batch` (now `&mut self`) attempt encoder activation when
none is registered before walking the bit-27 debt.

### 3.40.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 3.39.0 (2026-09-15)

Documented the complete handle-scoped access surface. Reads now include
`listRooms(in:wing:)` and `auditTrail(in:rowID:)` alongside the existing
handle reads; they reject stale handles only. Added the mounted write verbs
`setMeta(in:key:value:)`, `setSSCFacts(in:_:for:)`, and
`setSubjectRepresentation(in:drawerId:subject:pipelineVersion:at:)`, including
their stale/quiesced/draining refusal and lower-error remapping. The contract
now states that consumers and tests outside GLK use verbs and handles only;
`estate(for:)` is internal. `expunge` continues to return
`ExpungeVerbOutcome`; no archive-specific expunge API is introduced.

### 3.38.0 (2026-09-15)

Handle-scoped estate reads. The ten new methods in `Verbs/HandleReads.swift`
join `allDrawers(in:)`, `allDrawers(in:limit:)`, `allTunnels(in:)` and
`resolveNodeNames(_:parentNodeIds:)` as the read surface an access surface
uses instead of `estate(for:)`. AriaMcpKit's thirty `kit.estate(for:)` sites
now read through them and the kit holds no `LocusKit.Estate`. Additive; no
existing signature changes.

### 3.37.0 (2026-09-15)

`drainStatuses(_:)` / `drain_statuses` always report the `fact_extraction`
lane (`DrainStatus.factExtractionName` / `DrainStatus::FACT_EXTRACTION_NAME`):
`pending` is `Estate.countFactExtractionDebt()` /
`count_fact_extraction_debt()` (drawers whose bit 28 is clear for the active
recipe), `in_flight` is 0 (extraction is a bounded batch inside a dreaming
cycle, never a queued job), and the detail names a missing extractor. The
lane is non-gating for `encodeSettled` / `encode_settled` and for the
benchmarker's encode barrier; a caller settles an estate on it explicitly.
Both ports.

### 3.36.0 (2026-09-15)

Product hosts consume `factExtraction` / `FactExtraction` as the master gate
and `factExtractor` / `FactExtractor` as the provider selector at both resident
and one-shot dream activation points. The existing fact-extraction duty API is
unchanged: Apple hosts register the selected Apple Foundation Models or CoreAI
provider, while the Rust host registers the selected sibling Candle worker.
Both NuExtract adapters consume original source text through the same bounded
single-fact schema, and both duties emit deterministic UUID-form fact IDs.

### 3.35.0 (2026-09-15)

`EstatePreferenceKey` gains `factExtractor` / `FactExtractor` (manifest key `fact_extractor`) and two
new computed properties: `allowedValues` / `allowed_values` (on/off for the six switches; nuextract/apple
for `factExtractor`) and `defaultValue` / `default_value` (`on` for switches; `nuextract` for
`factExtractor`). `EstatePreferenceValue` / `EstatePreferenceValue` gains `nuextract` and `apple`. The
`EstatePreferenceValue.default` Swift static is removed; `provisionedPreference` /
`provisioned_preference` fall back to `key.defaultValue` / `key.default_value()`. `provisionPreference` /
`provision_preference` refuse a value outside `key.allowedValues` / `key.allowed_values()`. Both ports.

### 3.34.0 -- 2026-09-14

Package traits: every migration capsule trait (`MigrationV1_0ToV1_1` through
`MigrationV1_8ToV1_9` and both layout traits) is the package's default trait
set, so a bare `swift test` runs each `GLKMigration*Tests` target. Consumers
that select a floor are unchanged. Swift package manifest only.

### 3.33.0 -- 2026-09-14

Recall router: Route 1's transform documented as the degradable `apply`
directive (reason `route:cross_encoder_routing`); the fail-closed strict
transcript directive stays with the transcript operation. Both ports.

### 3.32.0 -- 2026-09-14

Standing-signal registration documented as it is in both ports:
`registerDefaultStandingSignals` / `default_standing_signal_specs` with
every optional cycle (`consolidationCycle`, `contradictionSweepCycle`,
`maintenanceCycle`, `decayCycle`, `byReferenceCycle`, `foldCycle`,
`trainingCycle`, `tournamentCycle` and their snake_case twins), each
registering its signal only when passed and each named to the estate
preference that gates it; `defaultStandingSignalNames` (six) versus
`preferenceGatedStandingSignalNames` (eight) and the Rust
`default_standing_signal_names` / `preference_gated_standing_signal_names`.
Added the adaptive-recall trio `runTemporalCausalityFold` / `runTrainingTick`
/ `endOfDayTournament` (`TournamentReport`) with Rust twins
`run_temporal_causality_fold` / `run_training_tick` /
`end_of_day_tournament`, and `similarRecall` / `similar_recall` (the
paraphrase door). Concordance table extended to the fourteen signals. The
`EstatePreferenceKey` list of six is unchanged.

### 3.31.0 -- 2026-09-14

Both ports: the 1.8→1.9 preference-seed capsule. Swift
`GeniusLocusKit.runPreferenceSeedMigration(handle:now:)`,
`GeniusLocusKit.preferenceSeedKeys`, `RecallRatingsSchema.schemaDeclaration`
and `PreferenceSeedMigrationError` in target `GLKMigrationV1_8ToV1_9` (trait
`MigrationV1_8ToV1_9`, enabled by every floor and by default); Rust
`PreferenceSeedMigrationExt::run_preference_seed_migration`,
`preference_seed_keys()`, `recall_ratings_schema_declaration()` and
`PreferenceSeedMigrationError` behind feature `migration-v1-8-to-v1-9`
(enabled by every floor and by default). `EstateFormatVersion.v1_9` / `V1_9`
is current; `GLKMigrationCatalog.prepare` / `run_migration_chain` run the
capsule last.

### 3.30.0 -- 2026-09-14

Rust: `EstatePreferenceKey` (six keys) and `EstatePreferenceValue` in the new
`estate_preference` module replace `coordinator::FactExtractionSetting`;
`EstateCoordinator::provision_preference(handle, key, value)` /
`provisioned_preference(handle, key)` replace the `provision_fact_extraction` /
`provisioned_fact_extraction` pair; `EstateCoordinator::FACT_EXTRACTION_META_KEY`
is removed (the key is `EstatePreferenceKey::FactExtraction.as_str()`). Both
ports now carry the same generic surface.

### 3.29.0 -- 2026-09-14

Swift: `EstatePreferenceKey` (six keys) and `EstatePreferenceValue` replace
`FactExtractionSetting`; `provisionPreference(_:_:for:)` /
`provisionedPreference(_:for:)` replace the `provisionFactExtraction` /
`provisionedFactExtraction` pair; `factExtractionMetaKey` is removed (the key
is `EstatePreferenceKey.factExtraction.rawValue`). Rust surface unchanged.

### 3.27.0 -- 2026-09-14

Recall router surface reshaped to the route list: `RecallRoute` value
(preference key, predicate, transform), Route 1 as `crossEncoderRoute` /
`CROSS_ENCODER_ROUTE`, the ordered `recallRoutes` / `RECALL_ROUTES` list, and
`applyRecallRoutes(_:preferences:)` / `apply_recall_routes(request,
&preferences)` taking the director's resolved preference map keyed by
preference key. `provisionedRecallRoutePreferences(estate:)` /
`provisioned_recall_route_preferences` replace the single-key Bool reader;
`crossEncoderRoutingMetaKey` / `CROSS_ENCODER_ROUTING_META_KEY` derive from
Route 1's preference key. No behaviour change.

### 3.26.0 -- 2026-09-14

Added the recall router: `applyRecallRoutes` / `apply_recall_routes` (free
function, both ports), the `cross_encoder_routing` preference reader, and
`GLKRecallResult.route` / `route: Option<String>` carrying the key of the
fired route or nil / None. Route 1 fires the cross-encoder strict-transcript
stage when the `cross_encoder_routing` preference is `"on"` (the default) and
the question reads as being about a conversation (`isConversationQuestion`: quoted speech, a speaker cue, or a conversation reference).

### 3.25.0 -- 2026-09-13

Added the counted endpoint hydration API and admitted-rows-only result contract
for ranked topK keystones hydration.

Added `withheldBySensitivity` / `withheld_by_sensitivity` to every GLK recall
carrier (`GLKRecallResult`, `FederatedRecallResult`, and `VagueRecallResult`):
the count of rows excluded only by LocusKit's default sensitivity ceiling.


### 3.24.0 -- 2026-09-13

Adds the public Swift and Rust signatures for fact-extractor activation,
registration, bounded duty batches, fact-first thresholds, decision families,
the pure decision stage, and the explicit coordinator recall entry point.

### 3.23.0 -- 2026-09-13

Sensitivity ceiling enforced on `expunge` and `retireKGFact` /
`withdraw_kg_fact`. Both verbs now refuse targets at `.restricted` or
`.secret` sensitivity with an error byte-identical to the absent-row
error, providing no existence oracle to the caller. No caller-visible
signature change. The ceiling is hardcoded at `.elevated`; the check
uses an explicit switch against `.restricted, .secret` so future
bulk-export tier changes cannot silently move the security boundary.

### 3.22.0 -- 2026-09-12

`retireKGFact` / `withdraw_kg_fact` signature widened. Both ports now
require `changedBy` / `changed_by` (non-empty string) and accept
`reason` (optional string). `now` (Swift `Date`, Rust `i64` millis)
was already present. Both delegate to the widened `DrawerStore` call
which routes through `AuditGate.admit` / `audit_gate::admit` (verb
`Retract`) and emits a sealed audit row.

### 3.21.0 -- 2026-09-10

Corrected the shared dataset-handle signature from `latticeAnchor` to the
actual UDC-only `udcCode` / `udc_code` contract and documented governed
`fileDataset` / `file_dataset` with its nonfatal signature patch. Capture and
settlement cross the mounted/stale gate for the typed callers; reason/time
remain forwarded but non-persisted.

### 3.20.0 -- 2026-09-10

Added the typed write operations in Swift and Rust: tunnel capture and
settlement, dataset-handle capture, the fixed FDC recalculation-floor stamp,
and explicit audit-provenance anchor reanchoring. The floor operation owns only
`aria.fdc.recalced_data_version`; settlement preserves atomic lifecycle plus
`reviewedBy`, while reason/time remain compatibility inputs and are not ledger
fields.

- 3.19.1 (2026-09-08): the capsule's command-layer entry point is
  `core::estate_adoption::adopt_before_catalog_open()` and every `mootx01`
  command calls it before its first catalog open, not only `install` and
  `upgrade`. No kit surface changed.
- 3.19.0 (2026-09-08): the Windows base-directory adoption capsule (above),
  Rust only. The package enables `MigrationFlatLayoutToCatalog` and
  `MigrationAppContainerToCatalog` by default, so a bare `swift test` in
  GeniusLocusKit runs both layout capsules' test targets; every product
  manifest already enabled them through `MigrationFloor1_0` and none changes.
  Spec 3.21.0.
- 3.18.0 (2026-09-08): `EstateCatalog.record(atDirectory:)` and
  `registeredRecord(selecting:)` (Rust `record_at_directory`,
  `registered_record_selecting`): the registered record a `--db <value>`
  names, by canonical directory. `EstateOpenPosture.Error.manifestRefused`
  (Rust `ManifestRefused`, `manifest_declares_plaintext`): the record form
  refuses a refused manifest. The Rust feature `harness-keyfile`. The
  selector expands a bare `~` only, both ports. `EstateManifestRefresh`
  refuses to overwrite a manifest it could not read, both ports. Spec 3.20.0.
- 3.17.0 (2026-09-08): the cross-encoder stage surface, both ports:
  `GLKRecallRequest.rerankDirective` / `rerank_directive`,
  `GLKRecallResult.crossEncoder` / `cross_encoder`, the "Cross-encoder
  activation" section (registry, manifest limits, lazy load) and
  `cross_encoder_stage` / `CrossEncoderStage`. Full surface in
  `CROSSENCODER_INTERFACE.md`.
- 3.16.0 (2026-09-08): Rust twins documented for the estate catalog
  (`estate_catalog.rs`), the open posture (`estate_open_posture.rs`), the
  manifest refresh (`rust-migrations/src/estate_manifest_refresh.rs`) and
  the storage backend label (`aria_mcp::EstateStorageBackend`); the
  `test-seams` configuration-directory override. No Swift change.
- 3.15.0 (2026-09-08): `EstateCatalogNames.catalogFile`, `databasesFolder`,
  `defaultEstate` and `database` read `MootProductIdentity.Storage`
  (`catalogFile`, `databasesFolder`, `defaultEstateName`,
  `estateDatabaseFile`), so a consumer that cannot depend on the kit (the
  daemon provider's census) spells the same on-disk names.
- 3.14.0 (2026-09-08): `EstateCatalog.configurationDirectory` is
  `MootProductIdentity.Storage.configurationDirectory`, whose home is
  `Storage.processHome(environment:entitledGroups:groupContainer:)` (the
  user's home unsandboxed, the entitled group container sandboxed, the own
  container otherwise); `Storage.signedApplicationGroups()` reads the
  process's signed app-group entitlement.
- 3.13.0 (2026-09-08): the app-container layout capsule (above).
- 3.12.0 (2026-09-08): `EstateOpenPosture.relocateKey(from:to:)`;
  `FlatLayoutMigration.run` gains the `relocateKey` hook and calls it before
  the rename; `EstateCatalog.configurationDirectory` derives its home from
  `NSHomeDirectory()` (iOS-available; the container inside a sandbox).
- 3.11.0 (2026-09-08): `EstateManifestRefresh` moves into the
  `GeniusLocusKitMigrations` umbrella from the mootx01 command target, public,
  so aria-mcp and the mootx01 commands share one manifest writer.
- 3.10.0 (2026-09-08): `EstateBackend` and `EstateRecord.backend`
  (`register(name:directory:backend:)`; rename and relocate preserve it);
  `EstateOpenPosture.Error.backendHasNoDatabaseFile` thrown by
  `resolve(for:)` on a PostgreSQL record; `EstateStorageBackend` and
  `GeniusLocusKit.storageBackend(for:)`. Swift only.
- 3.9.0 (2026-09-08): `EstateOpenPosture` (above), Swift only, moved into the
  kit from the mootx01 installer library; `GeniusLocusKit.disposeEstateKeys`
  disposes the database key through `EstateOpenPosture.disposeKey`.
  `MootProductIdentity.Keychain` gains `estateKeyService` and
  `sharedAccessGroup`, pinned by `Fixtures/product_identity.json`. Package
  dependency: GeniusLocusKit → EstateEncryption.
- 3.8.0 (2026-09-08): the estate catalog surface, Swift only, documented in
  full under "Estate catalog": `EstateCatalogNames`, `EstateRecordKind`,
  `EstateRecord`, `EstateManifest`, `EstateCatalogError`, `EstateCatalog`
  and `EstateCatalog.EstateSelector`. Spec § ESTATE_CATALOG. The types
  shipped with the catalog commits on this line without an interface entry.
- 3.7.0 (2026-09-08): flat-layout capsule, Swift only. Trait
  `MigrationFlatLayoutToCatalog` (define
  `GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG`), enabled by `MigrationFloor1_0`
  through `MigrationFloor1_6`; target `GLKMigrationFlatLayoutToCatalog`,
  re-exported by `GeniusLocusKitMigrations`. `public enum
  FlatLayoutMigration` with `Outcome { nothingToMove, moved(files: [String]),
  refused(flat: URL, catalog: URL) }`,
  `pending(configurationDirectory:record:fileManager:) -> Bool` and
  `run(configurationDirectory:into:fileManager:relocateKey:) throws -> Outcome`
  (`relocateKey: (URL, URL) throws -> Bool`, `EstateOpenPosture.relocateKey`
  by default, called before any file moves). The
  move order is the queue database and its WAL/SHM, the vectors sidecar, the
  drain lease, the manifest, the PID marker, the legacy `no-encrypt` marker,
  the database WAL and SHM, then `estate.sqlite`. No format version change.
  No Rust twin: the Rust port never wrote the flat layout.
- 3.6.0 (2026-09-07): sub-span scoring switch on the recall request, both
  ports. Swift: `public enum GLKSubSpanScoring: Sendable, Equatable { case off,
  on }` and `GLKRecallRequest.subSpanScoring: GLKSubSpanScoring`, set by the
  trailing defaulted init parameter `subSpanScoring: GLKSubSpanScoring = .off`.
  Rust: `recall::GLKSubSpanScoring { Off, On }` (re-exported from the crate
  root), `GLKRecallRequest.sub_span_scoring: GLKSubSpanScoring` (`new()` sets
  `Off`) and the builder `with_sub_span_scoring(GLKSubSpanScoring) -> Self`.
  Step 5.8 (`scoreSubSpans` / `score_sub_spans`) runs only with the switch on.
  No ARIA argument; CorpusKit surface unchanged.
- 3.5.0 (2026-09-07): unionBest work bounds and the Rust migration entry
  gate. Swift: `RecallExplainer.explain(hit:sketch:plan:scoring:agreement:subSpanUnscored:)`
  gains `subSpanUnscored: Bool = false` and renders the score-line token
  `subSpan:budget` when true; `GeniusLocusKit.unionBestMMRBodyCapScalars`
  (4,096), `GeniusLocusKit.unionBestMMRShingleBudgetScalars` (1,000,000) and
  `GeniusLocusKit.unionBestMMRShingles(bodies:)` (internal, in the
  RecallDirector extension; an even split of the budget over the bodies).
  Rust: `recall_explainer::explain` gains the trailing `sub_span_unscored: bool`;
  `recall::UNION_BEST_MMR_BODY_CAP_SCALARS`,
  `recall::UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS` and
  `recall::union_best_mmr_shingles(bodies)` are public. Step 5.8
  calls `CorpusContentEngine.scoreSubSpans(query:candidateIDs:budget:)` /
  `score_sub_spans(query, ids, SubSpanBudget::DEFAULT)` in priority order.
  `GLKRecallResult.degradedStages` gains `subSpan.budget` and
  `unionBest.mmrBudget`. Rust migrations: `MigrationChainExt::run_migration_chain`
  returns `Result<(), MigrationChainError>` (`BelowCompiledFloor`,
  `UnsupportedFuture`, `NoHistoricalMigrationsCompiled`, `Storage`, `Capsule`;
  `Display`), reads the stamp first and stamps an unstamped estate current.
- 3.4.0 (2026-09-07): estate format V1_7 and the 1.6→1.7 whole-record float
  vacuum capsule (spec I-26), both ports. `EstateFormatVersion` gains `.v1_7`
  / `V1_7`; `current` / `CURRENT` is now `v1_7`. Swift, on `GeniusLocusKit`
  (target `GLKMigrationV1_6ToV1_7`):
  `runWholeRecordFloatVacuumMigration(handle:now:) ->
  WholeRecordFloatVacuumMigrationReport` deletes the `vectors` rows of kind 1
  and the `hnsw_graph` rows through
  `VectorStore.reclaimWholeRecordFloatRows()`, releases the `corpus`
  consumer's claims on `vectorIndex` 1 and stamps v1_7; the report carries
  `floatRows`, `graphRows`, `claimsReleased`, `vacuumed` (false when a
  `WholeRecordDense` build found a whole-record provider named in the
  manifest and kept the rows) and `format`; errors are
  `WholeRecordFloatVacuumMigrationError` (`storageUnavailable`,
  `vacuumFailed`, `claimReleaseFailed`, `stampFailed`). Traits:
  `MigrationV1_6ToV1_7`, `MigrationFloor1_6`; floors 1.0 through 1.5 gain
  the capsule. `GLKMigrationCatalog.prepare` runs it last in the chain.
  `provisionedEmbeddingProvider(for:)` and `encoderProviderID` are `package`
  visible so the capsule can read the manifest. Rust, on `EstateCoordinator`
  (`genius-locus-kit-migrations`, feature `migration-v1-6-to-v1-7`, floors
  `migration-floor-1-0` through `-1-6`; feature `whole-record-dense` on the
  migrations crate compiles the manifest check):
  `WholeRecordFloatVacuumMigrationExt::run_whole_record_float_vacuum_migration(&self, &EstateHandle, now_millis) -> Result<WholeRecordFloatVacuumMigrationReport, WholeRecordFloatVacuumMigrationError>`;
  `run_migration_chain` runs it last. LSA on its own switch: the
  GeniusLocusKit package gains trait `LSA` (`MOOTX01_LSA`, enables
  `DenseFamilies`, forwarded to CorpusKit) and the crate gains feature `lsa`
  (`= ["dense-families", "corpus-kit/lsa"]`); `DenseSignal.lsa` /
  `DENSE_LSA`, its `DenseSignal.all` / `DENSE_SIGNALS` membership and the
  presets `lsa_forward`, `anti_redundant_lsa` compile only under it.
  `presetNames` / `PRESET_NAMES` holds 26 names by default, 34 under
  `WholeRecordDense`, 37 under `DenseFamilies`, 39 under `LSA`.
- 3.3.0 (2026-09-07): the whole-record dense float lane becomes a
  `WholeRecordDense` trait (`MOOTX01_WHOLE_RECORD_DENSE`) / `whole-record-dense`
  feature, both ports; `DenseFamilies` / `dense-families` enables it. Compiled
  only under it: `RecallShape.antiSimilarLanes` + `isAntiSimilar(_:)` /
  `anti_similar_lanes` + `is_anti_similar` + `with_anti_similar_lanes`,
  `RecallShape.floatMetric` / `float_metric` + `with_float_metric`, the
  `antiSimilarLanes:` and `floatMetric:` init parameters,
  `DenseSignal.randomIndexing` / `DENSE_RANDOM_INDEXING`, `DenseSignal.all` /
  `DENSE_SIGNALS`, `GLKRecallResult.denseLaneStatus` / `dense_lane_status` (the
  init parameter defaults to nil under the trait and is absent otherwise),
  `GLKMetricName.denseLaneDark` / `DENSE_LANE_DARK`, and the presets
  `conceptual`, `associative`, `consensus`, `ri_forward`, `anti_redundant_ri`,
  `float-l2`, `float-dot` plus the new `whole_record_baseline`. `presetNames` /
  `PRESET_NAMES` holds 26 names by default, 34 under the trait, 39 with
  `DenseFamilies`. New in every build: `GLKRecallResult.replacing(hits:degradedStages:)`,
  which copies a result with the given fields replaced. `DenseSignal.encoder`,
  `key(forModelID:)`, the `"dense"` key and `RecallEvidencePath.vectorDense`
  are unchanged. The GeniusLocusKit package forwards its `DenseFamilies` and
  `WholeRecordDense` traits to CorpusKit and links `CorpusKitWholeRecordDense`
  under the trait.
- 3.2.0 (2026-09-06): the `answer:auto` gate reads the span rerank stage
  and the encoder row is seeded at open, both ports. `SpanRerankHit` gains
  `bm25Rank: Int` / `bm25_rank: usize` (the item's 1-based lexical rank in
  the head the stage read; every constructor supplies it).
  `GLKResultsPackager` computes m2 as the normalised Spearman footrule
  agreement between the lexical order and the span order of the span-scored
  hits in the top ten and m3 as the population standard deviation of their
  span cosines; `GLKConfidenceSignals` keeps its field names
  (`laneAgreement` / `denseSpread`, Rust `m2` / `m3`) and the wire labels do
  not change. `GeniusLocusKit` gains `isSpanRerankRegistered(for:) -> Bool`
  / `is_span_rerank_registered`, `defaultEncoderModelRow(isActive:)` /
  `default_encoder_model_row`, `seedDefaultEncoderModel(in:)` /
  `seed_default_encoder_model_in` and `seedDefaultEncoderModelIfAbsent(for:)`
  / `seed_default_encoder_model_if_absent`; `activateSpanEncoder` /
  `activate_span_encoder` seeds the active `encoder_models` row before it
  reads the registry. The packager twin fixture
  `packager_golden_pins.json` is at version 2: hits carry `span_cosine` and
  `lexical_rank`, pins G-J added.
- 3.1.0 (2026-09-06): estate format V1_6 and the 1.5→1.6 column-drop
  capsule (spec I-25), both ports. `EstateFormatVersion` gains `.v1_6` /
  `V1_6`; `current`/`CURRENT` is now `v1_6`. Swift, on `GeniusLocusKit`
  (target `GLKMigrationV1_5ToV1_6`):
  `runIndexCompositionColumnDropMigration(handle:now:) ->
  IndexCompositionColumnDropMigrationReport` replays CorpusKit's checkpoint
  ladder (v4 drops `corpus_index_state.composition_policy`) on the estate
  storage and stamps v1_6; the report carries `checkpointSchemaVersion` and
  `format`; errors are `IndexCompositionColumnDropMigrationError`
  (`storageUnavailable`, `ladderFailed`, `stampFailed`). Traits:
  `MigrationV1_5ToV1_6`, `MigrationFloor1_5`; floors 1.0 through 1.4 gain the
  capsule. `GLKMigrationCatalog.prepare` runs it last in the chain. Rust, on
  `EstateCoordinator` (`genius-locus-kit-migrations`, feature
  `migration-v1-5-to-v1-6`, floors `migration-floor-1-0` through `-1-5`):
  `IndexCompositionColumnDropMigrationExt::run_index_composition_column_drop_migration(&self, &EstateHandle, now_millis) -> Result<IndexCompositionColumnDropMigrationReport, IndexCompositionColumnDropMigrationError>`;
  `run_migration_chain` runs it last. Rust `GLKAnswerBlock` loses
  `confidence_label` (the ARIA boundary renders `confidence:` from
  `confidence_level`, the Swift way) and its `citation_ids` are the first
  five hydrated drawer ids (Swift `citationIDs`); `compute_signals` reads m4
  as false with no composed answer or no top content, the Swift rule.

- 3.0.0 (2026-09-06): Removed the obsolete distillation signal and parameter. Documented the span-encode callback and removed stale adornment-orchestration claims.
- 2.26.0 (2026-09-06): default encoder provisioning (spec 2.25.0), both ports.
  Adds `provisionDefaultEncoderIfAbsent(for:) async throws -> Bool` /
  `provision_default_encoder_if_absent(&self, &EstateHandle) -> Result<bool, VerbDispatchError>`:
  writes `embedding_provider = "encoder"` when the manifest names no provider
  (absent or empty) and returns true; a named provider is never overwritten.
  `provision` calls it after the open and before `wireSubstores` for every
  kind except LocusOnly, so a fresh estate activates the encoder on its first
  open. Product create paths (Swift ServeCommand first run, AriaMCPMain,
  MootBridge, CommunityResidentMain; Rust EstateRegistry in-memory, SQLite
  first run, PostgreSQL) call it the same way; the `mootx01 upgrade`
  span-encode step writes the key for migrated estates. Serve-time opens of
  an existing estate never write it.

- 2.25.0 (2026-09-06): span encoder activation order (spec 2.24.0), Swift.
  `applyProvisionedEmbeddingProvider` no longer activates the encoder for
  `"encoder"`; the private `activateSpanEncoderIfProvisioned(for:)` runs in
  `wireSubstores` after `registerVectorStore` (`.glk`) / `registerCorpus`
  (`.corpusOnly`), so `activateSpanEncoder` finds the store and registers the
  rerank stage. Public surface unchanged; Rust already wired in this order.

- 2.24.0 (2026-09-05): one index composition (spec 2.23.0). Removed, Swift:
  `GeniusLocusKit.indexCompositionPolicy(for:)`, `storedIndexCompositionPolicy(for:)`,
  `storedIndexCompositionPolicyID(for:)`, `setIndexCompositionPolicy(_:for:)`,
  `setIndexCompositionPolicy(id:for:)`, `seedIndexCompositionPolicyIfAbsent(for:environment:)`,
  `activeIndexCompositionPolicy(for:)`, `indexCompositionPolicyRowCounts(for:)`,
  the statics `indexCompositionPolicyMetaKey`, `indexCompositionPolicyEnvironmentKey`,
  `indexCompositionPolicyCreationSeed(environment:)`, `indexCompositionPolicyID(parsing:)`;
  the `reindexPending:` parameter of `wireSubstores` / `wireGLKSubstores`; the
  `compositionPolicy` field and init parameter of `LocusDrawerCorpusContentSource`;
  `runIndexCompositionColumnMigration`, `runIndexCompositionSettingMigration`
  and their capsule modules; traits `MigrationV1_1ToV1_2`, `MigrationV1_3ToV1_4`.
  Removed, Rust: the `EstateCoordinator` stored-setting block
  (`stored_index_composition_policy`, `stored_index_composition_policy_id`,
  `set_index_composition_policy`, `set_index_composition_policy_id`,
  `seed_index_composition_policy_if_absent`, `active_index_composition_policy`,
  `index_composition_policy`, `index_composition_policy_row_counts`,
  `index_composition_policy_meta_key`, `index_composition_policy_creation_seed`,
  `index_composition_policy_id_parsing`, `INDEX_COMPOSITION_POLICY_ENV_KEY`);
  the `reindex_pending` parameter of `wire_substores` / `wire_glk_substores`;
  `LocusDrawerContentSource::new_with_policy` and `composition_policy()`;
  `run_index_composition_column_migration`, `run_index_composition_setting_migration`;
  features `migration-v1-1-to-v1-2`, `migration-v1-3-to-v1-4`. Floors 1.1
  through 1.4 compile only the 1.4→1.5 capsule; `compiledFloor` /
  `compiled_floor` report 1.1 when only that capsule is compiled.
- 2.23.0 (2026-09-05): The "Active-minter adornment
  orchestration" section is now marked DARK behind `MOOTX01_MINERS`. Schema 19
  removed the `adornments` / `adornment_minters` tables and the `adornment`
  column on `drawers`; the `spanEncode` duty occupies the REM-ALPHA slot
  `AdornmentPass` held. The API stubs are retained as a spec record for the
  gated path.

- 2.21.0 (2026-09-05): Encoder Rerank Program (both ports). `embedding_provider`
  gains the value `"encoder"`; `registerSpanEncoder` / `registeredSpanEncoder`,
  `setModelDirectoryResolver`, `ModelDirectoryResolving` + `NilModelDirectoryResolver`,
  manifest keys `encoder_head` (30) and `encoder_batch` (16 iOS / 64) with their
  provision / provisioned verbs, `activeEncoderModelSpec` (floor until the
  registry store is wired) and `activateSpanEncoder` with the one-log-line
  failure contract. Rust `apply_provisioned_embedding_provider` takes `&mut self`
  and activates the encoder for `"encoder"`; the §1.53 provenance-only path
  now covers the Apple-platform ids only. GLK Rust gains the `encoder` feature
  and a production dependency on `corpus-kit-providers`.

- 2.22.0 (2026-09-05): Encoder Rerank Program, span rerank stage (both ports). Adds
  `registerSpanRerank(_:spanVectors:head:for:)` / `register_span_rerank`; the
  `SpanRerankEncoding` / `SpanVectorReading` seams with `SpanRerankVector`,
  `SpanRerankInput`, `SpanRerankHit` (Swift `SpanRerank.swift`, Rust
  `span_rerank`); `RecallHit.spanHit` / `span_hit` (defaulted nil in the Swift
  init; a new field in the Rust struct literal); `RecallShape.defaultWeight(for:)`
  / `default_weight` (+ `weight_or_default`), `SignalKey.encoder` / `SIGNAL_ENCODER`,
  `DenseSignal.encoder` / `DENSE_ENCODER`, `DenseSignal.key(forModelID:)` /
  `dense_key_for_model`; the `no_encoder` preset; `SpanRerankStage` constants
  (`lexicalDepth` 1000, `defaultEncoderHead` 30, `rrfK` 60). The dense-family
  keys and presets compile only with the `DenseFamilies` trait / `dense-families`
  feature: `presetNames`/`PRESET_NAMES` 37 → 33 (38 with the families). The
  explainer's `score:` line gains a trailing `span:<index>:<cosine>` token for
  scored hits. `signal:vector` now defaults to 0 through `defaultWeight`.
- 2.20.0 (2026-09-05): Both ports. Two ablation presets added:
  `no_bm25` (`signal:bm25` = 0) and `no_vector` (`signal:vector` = 0). Candidates
  from the excluded lane still enter the pool; only the scoring column is excluded
  and its budget redistributed. `presetNames`/`PRESET_NAMES` 35 → 37. Parity gates:
  `RecallShapePresetTests.swift` / `recall_shape_presets.rs` (count now 37);
  `RecallShapeSignalExclusionTests.swift` / `recall_shape_signal_exclusion_parity.rs`
  (ablation roster extended with the two new presets).
- 2.19.0 (2026-09-04): `RecallShape.SignalKey` (Swift) /
  `RecallShape::SIGNAL_LOCUS…SIGNAL_AGREEMENT` (Rust) spell the eight `signal:*`
  column-budget keys. New internal `RecallSignalBudget` (Swift,
  `RecallDirector/RecallSignalBudget.swift`) / `pub mod recall_signal_budget`
  with `RecallSignalBudget::resolve(&RecallWeights, impl Fn(&str)->f32,
  &HashSet<SignalColumn>)` and `SignalColumn` (Rust): a key at 0 excludes the
  column and redistributes its budget. Six presets added (`no_locus`,
  `no_field_fit`, `no_matrix`, `no_graph`, `no_preference`, `no_agreement`);
  `presetNames`/`PRESET_NAMES` 29 → 35. Swift `RecallExplainer.explain` gains
  `agreement: Float = 0` and the `score:` line renders every column plus
  `agreement=` and `final=`. Tests: `RecallSignalBudgetTests.swift` /
  `recall_signal_budget_parity.rs` (shared vectors),
  `RecallShapeSignalExclusionTests.swift` / `recall_shape_signal_exclusion_parity.rs`.
- 2.18.0 (2026-09-04): estate format V1_5 and the 1.4→1.5 storage-ledger
  kit-id capsule (spec I-24). `EstateFormatVersion` gains `.v1_5` / `V1_5`;
  `current`/`CURRENT` is now `v1_5`. Swift, on `GeniusLocusKit` (target
  `GLKMigrationV1_4ToV1_5`): `rewriteStorageLedgerKitIDs(handle:) ->
  StorageLedgerKitIDMigrationReport` moves the `VectorKit` and
  `VectorKitClaims` ledger rows to `SynapseKit` and `SynapseKitClaims` through
  `Storage.renameSchemaKit(from:to:)` and stamps nothing;
  `runStorageLedgerKitIDMigration(handle:now:) ->
  StorageLedgerKitIDMigrationReport` runs the rewrite and stamps v1_5; the
  report carries one `SchemaKitRenameOutcome` per pair
  (`vectorStore`, `representationClaims`); error
  `StorageLedgerKitIDMigrationError` (`storageUnavailable`, `renameFailed`,
  `stampFailed`). The pairs are the static
  `GeniusLocusKit.storageLedgerKitIDRenames`. New package traits
  `MigrationV1_4ToV1_5`, `MigrationFloor1_4`; floors 1.0, 1.1, 1.2, and 1.3
  now enable the 1.4→1.5 capsule. `GLKMigrationCatalog.prepare` runs the
  rewrite before every older capsule and the stamp after the 1.3→1.4 capsule;
  a fresh estate stamps v1_5. Rust, on `EstateCoordinator`
  (`StorageLedgerKitIdMigrationExt`): `rewrite_storage_ledger_kit_ids(handle)
  -> Result<StorageLedgerKitIdMigrationReport, StorageLedgerKitIdMigrationError>`
  and `run_storage_ledger_kit_id_migration(handle, now_millis)`; const
  `STORAGE_LEDGER_KIT_ID_RENAMES`. Rust features `migration-v1-4-to-v1-5`,
  `migration-floor-1-4`; `run_migration_chain` runs the rewrite first and ends
  at V1_5; `compiled_floor` reports `V1_4` when only that capsule is compiled.
  Both ports.
- 2.17.0 (2026-09-03): `mootx01 db composition --set` (both ports) drains the
  estate's encode queue to empty (`awaitEncodeDrain(for:)` /
  `await_encode_drain`) after wiring the Corpus and before `reindexCorpus` /
  `reindex_corpus`, so a job left pending by an earlier process is indexed
  under the stored setting before the rebuild rewrites every row, and it runs
  the rebuild with the resident daemon quiesced when the data directory is the
  resident estate (`ResidentDaemonQuiesce.run` / `with_resident_daemon_quiesced`,
  the `mootx01 upgrade` seam): a clone is rebuilt with the daemon untouched, a
  daemon that is down is never started, and a daemon that will not stop means
  nothing is written. The on_encoded rider (`wireCorpusRoomRollup` /
  `wire_corpus_on_encoded`) captures the engine weakly: the closure is stored on
  the engine, and a strong capture let a released coordinator's engine, and its
  drain worker, outlive every host reference and keep indexing under the
  composition policy that engine opened with.
- 2.16.0 (2026-09-03): Rust, on `EstateCoordinator`: `wire_substores(handle,
  kind, backing_storage, embedding_models, now_millis, reindex_pending)` and
  `wire_glk_substores(handle, backing_storage, embedding_models, now_millis,
  reindex_pending)`, twins of Swift `wireSubstores(for:kind:backingStorage:
  embeddingModels:reindexPending:)` / `wireGLKSubstores(...)`. The seam opens
  the ATTACHED-mode Corpus under the stored index composition setting,
  registers it (and, for `Glk`, its shared `VectorStore` plus the composite
  schema), installs the on_encoded rider, then mounts the ingest queue;
  `provision` calls it with `reindex_pending = false`. A serving wire refuses
  an estate whose index rows were built under another policy
  (`UnderlyingEstateFailure` carrying `CorpusKitError::CompositionPolicyMismatch`
  with detail `recorded=<id>;configured=<id>`); `mootx01 db composition --set`
  (Rust) opens through the kit and the migration chain and wires with
  `reindex_pending = true`, the same call tree as the Swift command.
- 2.15.0 (2026-09-03): the index composition policy is a stored estate
  setting (LocusKit manifest key `index_composition_policy`; spec I-23).
  Swift, on `GeniusLocusKit`: `storedIndexCompositionPolicy(for:) ->
  IndexCompositionPolicy?`, `storedIndexCompositionPolicyID(for:) -> String?`,
  `setIndexCompositionPolicy(_:for:)`, `setIndexCompositionPolicy(id:for:) ->
  String` (validates before writing), `seedIndexCompositionPolicyIfAbsent(for:
  environment:) -> IndexCompositionPolicy` (the only reader of
  `MOOT_INDEX_COMPOSITION`), `activeIndexCompositionPolicy(for:)`,
  `indexCompositionPolicyRowCounts(for:) -> [String: Int]`, and the statics
  `indexCompositionPolicyMetaKey`, `indexCompositionPolicyEnvironmentKey`,
  `indexCompositionPolicyCreationSeed(environment:)`,
  `indexCompositionPolicyID(parsing:)`. `wireSubstores(for:kind:backingStorage:
  embeddingModels:reindexPending:)` and `wireGLKSubstores(for:backingStorage:
  embeddingModels:reindexPending:)` gain `reindexPending: Bool = false`, the
  rebuild-committed open `mootx01 db composition --set` uses.
  `EstateFormatVersion` gains `.v1_4` / `V1_4`; `current`/`CURRENT` is now
  `v1_4`. New method `runIndexCompositionSettingMigration(handle:now:)` and
  error `IndexCompositionSettingMigrationError`; new package traits
  `MigrationV1_3ToV1_4`, `MigrationFloor1_3`; floors 1.0, 1.1, and 1.2 now
  enable the 1.3→1.4 capsule; `GLKMigrationCatalog.prepare` dispatches
  1.0/1.1/1.2/1.3 → 1.4 and seeds the setting on a fresh estate. Rust, on
  `EstateCoordinator`: `stored_index_composition_policy`,
  `stored_index_composition_policy_id`, `set_index_composition_policy`,
  `set_index_composition_policy_id`, `seed_index_composition_policy_if_absent`,
  `active_index_composition_policy`, `index_composition_policy` (the wired
  Corpus's policy), `index_composition_policy_row_counts`,
  `index_composition_policy_meta_key()`, `index_composition_policy_creation_seed`,
  `index_composition_policy_id_parsing`, const
  `INDEX_COMPOSITION_POLICY_ENV_KEY`; `provision` seeds the setting;
  `index_composition_policy_from_env` is gone. Rust features
  `migration-v1-3-to-v1-4`, `migration-floor-1-3`;
  `IndexCompositionSettingMigrationExt::run_index_composition_setting_migration`
  returns the policy; `run_migration_chain` ends at V1_4. Both ports.

- 2.14.0 (2026-09-03): the active converter is intent-span v23.2:
  `GeniusLocusKit.distillationConverter` returns `.intentSpanV23Attributed`
  (Rust `DISTILLATION_CONVERTER` is `IntentSpanV23Attributed`);
  `distillationConverterID` reads
  `intent-span-v23-attributed@intent-span-v23.2-attributed-prose`. New
  `GeniusLocusKit.distilledRepresentationIsCurrent(_ drawer: Drawer) -> Bool`
  (Rust `genius_locus_kit::distilled_representation_is_current(&Drawer) -> bool`):
  the one representation-currency rule (bit 19, converter ID, source digest).
  `distillItem` writes `Estate.setDistilledRepresentation(drawerId:distilled:pipelineVersion:sourceDigest:tokenCount:at:)`
  (LocusKit 2.3.0). `EstateFormatVersion` gains `.v1_3` / `V1_3`;
  `current`/`CURRENT` is now `v1_3`. New method
  `GeniusLocusKit.runDistilledSourceDigestColumnMigration(handle:now:)` (Swift) /
  `EstateCoordinator::run_distilled_source_digest_column_migration(handle, now_millis)`
  (Rust, via `DistilledSourceDigestColumnMigrationExt`); new error type
  `DistilledSourceDigestColumnMigrationError` (both ports). New Swift package
  traits `MigrationV1_2ToV1_3`, `MigrationFloor1_2`; `MigrationFloor1_0` and
  `MigrationFloor1_1` now enable the 1.2→1.3 capsule. Rust features mirror
  this. `GLKMigrationCatalog.prepare` / `run_migration_chain` dispatch
  1.0/1.1/1.2 → 1.3. Both ports.

- 2.12.0 (2026-09-02): estate format V1_2 and the 1.1→1.2 migration
  capsule. `EstateFormatVersion` gains `.v1_2` (Swift) /
  `V1_2` (Rust); `current`/`CURRENT` is now `v1_2`. New method:
  `GeniusLocusKit.runIndexCompositionColumnMigration(handle:now:)` (Swift) /
  `EstateCoordinator::run_index_composition_column_migration(handle, now_millis)`
  (Rust, via `IndexCompositionColumnMigrationExt`); Rust hosts run the whole
  compiled chain through `MigrationChainExt::run_migration_chain`, the twin of
  `GLKMigrationCatalog.prepare`. New error type:
  `IndexCompositionColumnMigrationError` (both ports). New Swift package
  traits: `MigrationV1_1ToV1_2`, `MigrationFloor1_1`. Rust features mirror
  this. Migration catalog updated for three-case dispatch (found 1.0, 1.1,
  1.2). `SharedContentMigration` stamps `.v1_1` explicitly so the 1.1→1.2
  capsule is not skipped on resume. Both ports.

- 2.11.0 (2026-09-02): ContextDistillLib is the product distiller.
  New public `GeniusLocusKit.distillationConverter`,
  `distillationConverterID`, `distilledRepresentation(forContent:)`,
  `distilledTokenCount(_:)` (Rust: `DISTILLATION_CONVERTER`,
  `distillation_converter_id()`,
  `brain::distillation_cycle::{distilled_representation, distilled_token_count}`).
  `distillItem(handle:drawerID:content:distillFn:now:)` drops `corefPool:`
  (Rust `distill_item` drops the antecedent pool); `distillFn` now feeds the
  fingerprint lane only. `redistillItemsSweep(handle:distillFn:now:limit:)`
  and `reindexCorpus(handle:now:)` gain Rust twins
  (`EstateCoordinator::redistill_items_sweep`, `reindex_corpus`).
  `CorefStage` (Swift) and `brain::coref_stage` (Rust) are removed.
  `SubstrateML.DistillationPipelineVersion` is no longer read anywhere; see
  SUBSTRATEML_INTERFACE 1.7.0.
- 2.13.0 (2026-09-02): Crash-idempotent convergence (two-key eligibility gate).
  New GLK method `distilledRepresentationsAwaitingReindex(handle:) async throws -> Int`
  (Rust: `EstateCoordinator::distilled_representations_awaiting_reindex`): counts
  active, represented drawers whose corpus index row is missing or was last updated
  strictly before the drawer's `distilledAt`. Used by `runDistilledRepresentationConvergence`
  as a second eligibility key alongside the sweep's regeneration count; the reindex
  runs when either is non-zero, detecting the mid-run crash scenario.
  Supporting new APIs: `Estate.drawersWithRepresentations() async throws -> [(id: String, distilledAt: Date)]`
  in LocusKit (Rust: `Estate::drawers_with_representations() -> Result<Vec<(String, i64)>, LocusKitError>`);
  `CorpusContentEngine.allIndexStates() async throws -> [CorpusIndexState]`
  in CorpusKit (Rust: `CorpusContentEngine::all_index_states`).
- 2.10.0 (2026-09-02): Per-engine lanes.
  `AdornmentPass.run` gains `laneEngineResolver` (default resolves
  through `GoldMiner.shared.servingEngineIdentity(for:)`, new on
  AdornmentLib's `GoldMiner`); concurrency lanes are keyed by the
  resolved engine's identity so minters sharing one engine share its
  `maxConcurrentMints` budget. Counters and stored rows are unchanged.
  No Rust change: `run_adornment_pass` is a serial loop over one engine.
- 2.9.0 (2026-09-02): Provenance guard.
  `AdornmentPass.run` gains `engineIdentityResolver` (default resolves
  through `GoldMiner.shared.servingMinterIdentity(for:)`); pairs whose
  minter id is not the serving engine's identity count as `skippedPairs`
  and stay in debt. `skipped_pairs` / `skippedPairs` semantics widen
  accordingly in both ports. Rust `run_adornment_pass` signature is
  unchanged; it resolves `gold_miner::engine_identity()` once per pass.
- 2.8.0 (2026-09-02): Batch ceiling. New public
  constant `ADORNMENT_PASS_MAX_BATCH_SIZE` = 5000 pairs and clamp helper
  `AdornmentPass.clampedBatchSize(_:)` / `clamped_batch_size` in both
  ports; `AdornmentPass.run` / `run_adornment_pass` clamp every caller's
  batch size at the entry point (clamped, never rejected). No signature
  changes.
- 2.6.0 (2026-08-31): `AdornmentPass` row grouping is per-minter and
  generation routes through the minter-scoped miner entry points
  (`mintOne(prompt:for:)` / `mintRows(_:maxLength:for:)`,
  ADORNMENTLIB_INTERFACE 0.12.0). No public GLK signature changes; the
  behavior contract is GENIUSLOCUSKIT_SPEC 2.4.0.
- 2.5.0 (2026-08-30): `AdornmentPass.run` gains `maxAdornmentLength` and
  `rowBatching` (nil = engine decides via supportsRowBatching). Short
  pairs mint in row batches through the resident engine's persistent
  session; engine-failed rows and long/empty pairs take the existing
  single-record path. Counters and stored rows are transport-invariant.

- 2.4.0 (2026-08-30): `AdornmentPass.run` gains an optional `width`
  override and mints its batch through a task group bounded by the
  resident engine's declared `maxConcurrentMints` (default nil = ask the
  engine). Stored results are width-invariant; only wall clock changes.

### 2.3.0 -- 2026-08-28

`ensureDefaultAdornmentMinter(in:)` added (both open
paths call it: serve and ARIA_MCP). `runAdornmentPass` generation now
resolves through the resident GoldMiner (installed engine, else the
platform default: Apple's on-device model; else the MOOT_MINT_CMD
harness engine) instead of the command seam alone. Rust port gains the
pass itself (`genius_locus_kit::brain::adornment_pass::run_adornment_pass`
at DrawerStore level, `AdornmentPassResult` twin, DEFAULT_BATCH_SIZE 50),
driven once per dreaming cycle; the estate registry registers the Rust
default (candle quantized recipe) at open.

### 2.2.1 -- 2026-08-26

Hedging-vocabulary sweep (operator ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 2.2.0 -- 2026-08-26

#72: `wireSubstores` provisioned-provider selection gains
the engine-neutral id `neural-embed-v1` → `NeuralEmbedProvider` (Swift
only, opt-in, `#if canImport(NaturalLanguage)`; the Rust backend is a
standalone maintainer-tooling crate, renamed from `candle-spike`; the
Rust GLK provenance-only ruling is unchanged). Absent/unknown manifest
key remains byte-identical to the default ensemble.

### 2.0.0 -- 2026-08-25

Added minter registration and runtime activation, per-pair AdornmentPass
results, and the batched `activeAdornments` result-composition seam. Removed
the scalar Drawer adornment and bitmask-selected generator assumptions from
the target interface.

### 1.61.0 -- 2026-08-24

Score-Transparent Ordering contract.

**`GLKRecallResult.degradedStages` gains a new sentinel value:**
- `"tie.nonDeterminate"`: appended when the 4N window contains a tie group
  at the presentation boundary and the pool has additional items beyond 4N.
  The caller (AriaMCP) renders this as a user-steering message.

**`recallUnionBest` now implements windowed tie-resolution:**
Both Swift and Rust ports implement `(score DESC, subject ASC)` presentation
ordering with the two-phase windowed algorithm (see GENIUSLOCUSKIT_SPEC.md
§ 1.50.0). The `limit` parameter is a relevance floor, not an exact count.

**`recallCorpusOnly` now applies `(score DESC, subject ASC)` sort:**
The corpusOnly lane's output is sorted in the same presentation order as
unionBest before being returned to the caller.

**`RecallHit.score.final` (Swift) / `RecallHit.score.final_score` (Rust):**
Both fields were already present; this change ensures they are non-zero for
every hit from a scoring-enabled lane (BM25, vector, locus) and used as the
primary presentation sort key.

### 1.60.0 -- 2026-08-23

Dream-time AdornmentPass.
**`registerDefaultStandingSignals` signature change (both ports):**
Now takes three Option closures: `huntCycle`, `anomalyCycle`,
`adornmentCycle`. The third closure re-adds the AdornmentPass signal 13
removed during the gold rollback. Rust: `register_default_standing_signals`
in `autonomic_governor.rs` gains `adornment_cycle: Option<...>` third param.
All call sites (ResidentDaemon.swift, runtime.rs, governor tests in both
ports) updated in the same commit.

**New GLK actor methods:**
- `runAdornmentPass(handle:now:) async throws -> Int`: production path,
  returns adorned count, uses `ADORNMENT_MAX_LENGTH` product constant.
- `runAdornmentPass(handle:batchSize:maxAdornmentLength?:now:) async throws -> AdornmentPass.Result`:
  harness-only overload; `maxAdornmentLength: Int?` threads a custom
  length ceiling through the minter closure (nil = product default).
  (Historical entry: retired with the adornment pass, see 2.22.0.)

**`AdornmentPass.run` static method (public):**
`AdornmentPass.run(estate:batchSize:minter:now:) async throws -> Result`.
`Result` carries `adorned`, `rejected`, `skipped` counts.
`AdornmentPass.defaultBatchSize` public constant.

### 1.57.0 -- 2026-08-22

Structural fix: one seam for `door_config` manifest reads:

`GeniusLocusKit.provisionedDoorConfig(for:)` (`VerbSurface.swift`) now
delegates to `RecallDirector.provisionedDoorConfig(estate:)` instead of
independently re-implementing the same six-line manifest-key decode. Call graph:

  `ToolDispatch.swift` → `kit.provisionedDoorConfig(for:)` → `provisionedDoorConfig(estate:)`

`RecallDirector.provisionedDoorConfig(estate:)` is now the single decode
implementation for the `door_config` key. The public surface and all call
signatures are unchanged; this is an internal structural fix only.

Also: `DoorManifestTests.swift` added to `GeniusLocusKitTests` covering
spec-default, round-trip, absent-key, partial JSON, unknown-scoring-string
fallback, golden pin, and estate verb round-trips. Rust: provisioned-config
test added to `dispatch_tests.rs` (`memory_search_door_guess_with_provisioned_config_uses_manifest_scoring`);
door-overrides-scoring gate test strengthened with a discriminating assertion
(`degraded_stages:[unionBest.rrf]` proves precedence); tool-description text
aligned between ports ("→ rrf or thorough (future);" restored in Rust).

### 1.56.0 -- 2026-08-22

Additive (front-door family: `DoorManifest` and `door_config` manifest key):

**Swift public surface (`GeniusLocusKit` actor, `VerbSurface.swift`):**
- `DoorManifest` struct: `Sendable`, `Equatable`, `Codable`; single field
  `scoring: GLKRecallScoring` (default `.matrixAware`); JSON key `"scoring"`;
  custom `init(from:)` for fail-quiet decode of unknown scoring strings;
  `static let default = DoorManifest(scoring: .matrixAware)`.
- `GeniusLocusKit.provisionDoorConfig(_ config: DoorManifest, for handle: EstateHandle) async throws`
- `GeniusLocusKit.provisionedDoorConfig(for handle: EstateHandle) async throws -> DoorManifest`

**Swift private surface (`RecallDirector`):**
- `RecallDirector.doorConfigMetaKey: String` (`"door_config"`)
- `RecallDirector.provisionedDoorConfig(estate:) async -> DoorManifest`

**Rust (`EstateCoordinator`, `coordinator.rs`):**
- `DoorManifest` struct with `serde::Serialize`/`Deserialize` (via custom
  `serialize_with`/`deserialize_with` helpers, since `GLKRecallScoring` has no
  serde derive; helpers use `raw_value()` and string-match round-trip).
- `EstateCoordinator::DOOR_CONFIG_META_KEY: &str` (`"door_config"`)
- `EstateCoordinator::provision_door_config(&self, handle, config: &DoorManifest) -> Result<(), VerbDispatchError>`
- `EstateCoordinator::provisioned_door_config(&self, handle) -> Result<DoorManifest, VerbDispatchError>`

All methods follow the fail-quiet pattern of `provisioned_recall_tuning` and
`provisioned_lane_weights`: absent key and malformed JSON both return the spec
default. No estate migration required.

### 1.55.0 -- 2026-08-21

Float-metric presets: `RecallShape.presetNames` / `RecallShape::PRESET_NAMES` gains
two new names, `"float-l2"` and `"float-dot"`. Both resolve to shapes identical to
`balanced` except `floatMetric` is set to `"l2"` or `"dot"` respectively. The
roster grows from 27 to 29 entries. No new struct fields or method signatures are
added: the change is entirely in the switch tables of `preset()` and
`presetDescription()` / `preset_description()`. `moot_recall_shaped` picks up the
two new names automatically.

### 1.54.0 -- 2026-08-21

Float unlock: new and updated public API signatures for the float/dense
metric-selection surface.

**`RecallShape` (GeniusLocusKit)**

```swift
// New stored property (Codable-additive, absent key → "cosine")
public let floatMetric: String  // "cosine" | "l2" | "dot"; unknown → cosine at director
// New memberwise init parameter
init(..., floatMetric: String = "cosine")
```

Rust twin: `pub float_metric: String` on `RecallShape`; `pub fn with_float_metric(self, metric: &str) -> Self` builder.

**`CorpusContentEngine` (CorpusKit)**

```swift
// metric parameter added; default preserves existing behaviour byte-for-byte
func floatNearestPerSignal(query: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [CorpusSignalResult]
func floatFarthestPerSignal(query: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [CorpusSignalResult]
func floatNearestPerSignalWithDiscrimination(query: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [CorpusSignalResult]
```

Rust: `float_nearest_per_signal`, `float_farthest_per_signal`,
`float_nearest_per_signal_with_discrimination` all gain `metric: FloatMetric`.

**`VectorStore` (SynapseKit)**

```swift
// metric parameter added; default preserves existing behaviour byte-for-byte
func findNearestFloat(probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine) throws -> [VectorMatch]
func findFarthestFloat(probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine) throws -> [VectorMatch]
```

Rust: same signatures with `metric: FloatMetric`. Both ramResident (via
`FloatBruteForceIndex.search(metric:)`) and diskBacked (`_floatScanFromTable`) paths
dispatch on the metric.

**`RecallDirector` (GeniusLocusKit, private)**

`floatMetric(for:) -> FloatMetric` added as a private mapping function beside the
existing `binaryMetric(for:)`. Called at the float-lane construction site and passes
the resolved metric through the CorpusContentEngine calls.

Additive on all call sites: default `.cosine` preserves pre-1.54.0 behaviour.

### 1.53.0 -- 2026-08-21

embedding_provider manifest key consumption in wireSubstores (Swift);
Rust provenance recording; `apply_provisioned_embedding_provider` (Rust).

**Swift consumption (new behavior in `wireSubstores`):**

`GeniusLocusKit.wireSubstores(for:kind:backingStorage:embeddingModels:)` now reads
the `embedding_provider` manifest key at wire time (the moment an estate's Corpus
is constructed: called by both `provision` and the serve entry points). The base
`embeddingModels` argument is augmented when a known provider ID is found:

- Absent key or empty string: `baseModels` returned unchanged. Byte-identical to
  pre-1.53.0 behavior for every existing estate. No side effects.
- `"apple-nl-v1"`: appends `.nlEmbedding(provider: AppleNLProvider())` to
  `baseModels`. Gated `#if canImport(NaturalLanguage)`: no-op on non-Apple platforms.
- Unknown ID: logs one `OSLog.warning` including the unrecognised ID and estate UUID,
  returns `baseModels` unchanged.

Private helper added to `GeniusLocusKit` (not public API):
```
private func applyProvisionedEmbeddingProvider(
    baseModels: [EmbeddingModel],
    for handle: EstateHandle
) async -> [EmbeddingModel]
```
Called from both `.glk` and `.corpusOnly` branches of `wireSubstores` before the
Corpus is built; for `"encoder"` it returns `baseModels` unchanged and the
activation runs later through `activateSpanEncoderIfProvisioned(for:)`. Not callable
by external consumers; documented here for completeness.

**Rust provenance recording (new method on `EstateCoordinator`):**

```rust
pub fn apply_provisioned_embedding_provider(&self, handle: &EstateHandle)
```

Reads `embedding_provider` from the estate manifest. If present and non-empty, emits
one stderr line per estate open:
```
mootx01 embed-prov: estate {uuid} provisioned embedding_provider '{model_id}' — Rust port records provenance but selects nothing …
```

Returns without modifying any ensemble. Called from `EstateCoordinator::provision`
after wiring (before wing seeding). Fail-quiet on estate lookup errors.

**Parity ruling (sanctioned divergence):**

Swift resolves `embedding_provider` to a concrete `EmbeddingProvider`
(`AppleNLProvider` for `"apple-nl-v1"`, `NeuralEmbedProvider` for
`"neural-embed-v1"`). For those ids Rust reads the key for provenance and
manifest consistency only: it instantiates no NaturalLanguage-backed
provider because that framework is Apple-only. The engine-neutral Rust
backend for `"neural-embed-v1"` is a standalone maintainer-tooling crate,
reached as an external subprocess seam; it is not linked into any product
crate. The `"encoder"` value is the exception on both ports: see "Span
encoder activation" (2.21.0).

### 1.52.0 -- 2026-08-21

Optimizer-owned embedding-provider selection surface (both ports).

New estate manifest key constant `GeniusLocusKit.embeddingProviderMetaKey` /
`EstateCoordinator::EMBEDDING_PROVIDER_META_KEY` (`"embedding_provider"`). Follows
the same optimizer-owned, fail-quiet contract as `laneWeightsMetaKey` and
`recallTuningMetaKey`: the benchmarker/optimizer selects the provider ID; the
product only reads the selection.

New verb methods (purely additive; zero existing callers):
- Swift `provisionEmbeddingProvider(_ modelID: String, for handle: EstateHandle) async throws` on `GeniusLocusKit`
- Swift `provisionedEmbeddingProvider(for handle: EstateHandle) async throws -> String?` on `GeniusLocusKit`:
  returns `nil` when the key is absent (sentinel: use deterministic default ensemble)
- Rust `provision_embedding_provider(&self, &EstateHandle, &str) -> Result<(), VerbDispatchError>` on `EstateCoordinator`
- Rust `provisioned_embedding_provider(&self, &EstateHandle) -> Result<Option<String>, VerbDispatchError>` on `EstateCoordinator`

The value is a plain string (`EmbeddingProvider.modelID`, e.g. `"apple-nl-v1"`),
not JSON: no encode/decode step. Absent key → deterministic default ensemble
(RI/PPMI/LSA/NMF/FDC). No estate migration required.

Rust port note: ML embedding providers are a sanctioned Swift-only divergence
(`#if canImport(NaturalLanguage)`). The Rust twins exist so the manifest key is
consistent between ports and the provision/read surface is available to any future
Rust consumer (e.g. a federation relay reading estate config). ADDITIVE.

### 1.51.0 -- 2026-08-20

Rust resident live-closure wiring for standing signals 10 and 12:

- `default_standing_signal_specs` (Rust, `brain/signals/default_set.rs`) gains two
  optional parameters: `hunt_cycle: Option<Arc<dyn Fn() -> Result<(usize, usize), String> + Send + Sync>>`
  and `anomaly_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>`.
  When `Some`, the live `ContradictionScoutSignal::spec(hunt_cycle)` /
  `AnomalySweepSignal::spec(anomaly_cycle)` factories are used; when `None`, the
  diagnostic-only `default_spec()` is used (unchanged behavior for callers passing `None, None`).
  Mirrors the Swift `registerDefaultStandingSignals(huntCycle:anomalyCycle:)` default-parameter
  pattern.

- `AutonomicGovernor::register_default_standing_signals` (Rust, NeuronKit) gains the same two
  optional parameters and forwards them to `default_standing_signal_specs`.

- `runtime.rs` (AriaMcpKit) now passes live closures wrapping
  `EstateCoordinator::hunt_contradictions` (four-hourly lookback window, probe_limit=50,
  proximity_threshold=64, model_id="minilm-v6") and `EstateCoordinator::anomaly_flag_sweep`
  (ANOMALY_SWEEP_DEFAULT_THRESHOLD=2.0) to the governor's registration call, completing
  Rust parity with the Swift resident's `huntCycle` and `anomalyCycle` wiring.

- Parity gate: two new tests in `standing_signals_parity.rs`
  (`live_hunt_closure_emits_complete_diagnostic_not_noop_fired`,
  `live_anomaly_closure_emits_complete_diagnostic_not_noop_fired`) assert that injecting live
  closures selects the `spec(…)` factory (emitting `.pass.complete` / `.complete` diagnostic titles)
  rather than `default_spec()` (emitting `.fired` no-op titles). Golden pin matches the Swift
  spec factory's diagnostic-title and detail-string format.

### 1.50.0 -- 2026-08-20

- P3a: `AnomalySweepSignal` wired as signal 12 in the default standing-signal
  set (both ports). `registerDefaultStandingSignals` signature gains an
  optional `anomalyCycle: @escaping @Sendable (Date) async throws -> Int`
  parameter (default no-op), forwarded to `AnomalySweepSignal.spec`. The
  prior §1.47.0 entry for `anomalyFlagSweep` no longer carries "Swift-only":
  the Rust port now has `EstateCoordinator::anomaly_flag_sweep` and the full
  signal factory (`AnomalySweepSignal::spec`/`default_spec`). Parity tested
  in `standing_signals_parity.rs` (4 new AnomalySweepSignal tests) and
  `AnomalySweepSignalTests.swift` (7 new cycle-level tests).

### 1.49.0 -- 2026-08-20

- M4 single-derivation: `GLKRecallResult` gains
  `queryLatticeAnchor: QueryLatticeAnchor.Anchor?` (Swift) /
  `query_lattice_anchor: Option<(String, String)>` (Rust).
  The recall director derives the §8.3 lattice anchor exactly once per
  request (corpus/hybrid/unionBest/locus-ranked paths call `query_anchor`;
  locusOnly carries `nil`/`None`). Callers MUST NOT call
  `QueryLatticeAnchor.derive(from:)` / `query_anchor()` on the same
  query text a second time. The field is `nil`/`None` when the query is
  empty, unanchorable (both udc_code and qid would be empty), or when the
  locusOnly lane ran (no sketch compiled). The anomalous-filter passthrough
  carries the anchor unchanged from the wrapped result.

### 1.47.0 -- 2026-08-20

- §11.18 anomalous-flag recall prefilter.
  1. `GLKRecallRequest.anomalousFilter: Bool?` / `anomalous_filter:
     Option<bool>` — additive optional field defaulting to `nil`/`None`
     (passthrough). Swift: `init` parameter after `frontierK:`. Rust:
     `with_anomalous_filter(filter: bool) -> Self` builder (struct field
     `anomalous_filter: Option<bool>`). Gate applied BEFORE scoring in
     `recall`/`recall_scored`.
  2. `GeniusLocusKit.anomalyFlagSweep(handle:threshold:now:) async throws -> Int`
     / `EstateCoordinator::anomaly_flag_sweep(handle, threshold, now)`:
     room-cohesion sweep (both ports, P3a): sets/clears bit 26 (`isAnomalous`)
     on each drawer based on char-3-shingle Jaccard z-score against room peers.
     Constants: `GeniusLocusKit.anomalySweepMinRoomSize: Int = 3` /
     `ANOMALY_SWEEP_MIN_ROOM_SIZE: usize = 3`;
     `GeniusLocusKit.anomalySweepDefaultThreshold: Float32 = 2.0` /
     `ANOMALY_SWEEP_DEFAULT_THRESHOLD: f32 = 2.0`. Returns count of changed
     drawers. Idempotent; skip-write when bit already correct. Wired as
     signal 12 (`AnomalySweepSignal`) in the default standing-signal set.

### 1.44.0 -- 2026-08-20

- `GLKRecallRequest` gains optional `door` and
  `composition` (Swift init parameters defaulted to nil; Rust
  `with_door`/`with_composition` builders). `GLKRecallResult` gains
  `laneRanks` (`[String: [String: Int]]` / `HashMap<String,
  HashMap<String, i64>>`): per-lane 1-based candidate ranks keyed by
  drawer id then lane key ("locus", "bm25", "hamming", "dense").
  Populated by every lane; consumed by the director's external-origin
  trace write (see SPEC 1.38.0).

### 1.35.0 -- 2026-08-14
`GLKRecallRequest.init` (Swift) and `GLKRecallRequest::new` (Rust): all five
behaviour-selecting parameters (`mode`, `scoring`, `limit`, `fallback`, and
`origin`) are now required constructor arguments in both ports. No default
values remain; builders for the five required parameters are removed from the
Rust port (`with_mode`, `with_scoring`, `with_limit`, `with_fallback`, the
`external()` origin setter). The three nil-defaulted optionals (`queryText` /
`query_text`, `traceLimit` / `trace_limit`, `recallShape` / `recall_shape`)
keep their nil defaults and remain settable via chained builder methods. Callers
that previously relied on defaults now state their lane and policy at the call
site; compile-time enforcement prevents omissions.

### 1.34.0 -- 2026-08-13
`AutonomicGovernor` wires `EstateThetaBasisRetrainHook(handle:kit:)` as the
`thetaRetrainHook` parameter of `DreamingDaemon.init` at production construction
time. The adapter calls `GeniusLocusKit.reindexCorpus(handle:now:)`: no new
public GLK surface added. This is the composition-layer wiring for the THETA
basis-retrain duty (NEURONKIT_SPEC § 12.6.1 / NEURONKIT_INTERFACE 1.11.0).

### 1.33.0 -- 2026-08-13

- `auditEvents(_ handle:after:limit:)` (Rust
  `EstateCoordinator::audit_events(handle, after, limit)`): estate-wide
  HLC-ordered audit page, handle validation plus the LocusKit
  `Estate.auditEvents` pass-through. The C3/A6 timing-derivation paging
  seam consumed by `moot_timing_report`.
- Reindex completion now seals a C3 `reindexComplete` marker at the
  chokepoint (Swift `EncodeIntake.reindexMissing` tail; Rust
  `EstateCoordinator::append_reindex_complete_marker` called from the
  `moot_reindex` tool tail), gated by `MOOTX01_ENCODE_MARKERS`.

### 1.32.0 -- 2026-08-13

- `appendDreamCycleMarker(in:phase:sessionID:now:)` (Rust
  `EstateCoordinator::append_dream_cycle_marker(handle, verb, session_id,
  marked_at_ms)`): dream-cycle bracket pass-through to the estate audit
  log, flag-gated with the A2 encode markers. Called by
  `EstateDreamingSink`'s A3 lifecycle hooks.
- Encode-completion markers (A2): `wireCorpusRoomRollup`'s onEncoded
  closure now also seals one `encodeComplete` audit marker per drain
  unit (first drawer anchor, row count, unit session id), flag-gated by
  `MOOTX01_ENCODE_MARKERS` (default ON). Because recording is
  flag-gated, "markers present" is a BUILD INPUT for benchmark artifacts
  (B2 provenance manifest).

### 1.31.0 -- 2026-08-07

- Tiered contradiction surface (concordance rows added):
  `tieredContradictionSearch(in:tier:topK:modelID:probeLimit:now:)` ↔
  `tiered_contradiction_search` (synthesis + single-tier modes, topK
  clamp 50, report/finding/counts/diagnostics types, `ContradictionTier`
  1/2/3); `proposeConflictTunnels(in:registry:modelID:probeLimit:lexicalTopK:now:)`
  ↔ `propose_conflict_tunnels` (tier-labeled filing, decline matrix,
  `proposedTier2IDs`/`proposedTier3IDs`/`suppressed`/`ceilingSkipped`);
  review ladder verbs `endorseTunnel`/`objectToTunnel` ↔
  `endorse_tunnel`/`object_to_tunnel` (endorse never activates);
  `ReviewQueueRanking` ↔ `review_queue`.

### 2.1.0 -- 2026-08-26

- `AssociateSweepReport` gains `nonUniqueProbes: Int` ↔
  `non_unique_probes: usize` (SPEC 2.1.0 ladder cut; Swift init takes
  the new parameter with default 0). `ProximityScanCore.candidates` ↔
  `proximity_scan_candidates` return the pair list plus the
  non-unique-probe count.

### 1.30.0 -- 2026-08-05

- `associateSweep(in:probeLimit:now:)` ↔
  `associate_sweep(handle, probe_limit: Option<usize>, now)`, returns
  probed / candidatePairs / written / deduplicated / nonUniqueProbes
  (AssociateSweepReport both ports; SPEC 2.1.0 ladder cut, the
  nonUniqueProbes count is rung 4's zero-pair disclosure).

### 1.29.0 -- 2026-08-05

- **1.43.0 (2026-08-20)**, RecallShape preset roster gains "matrix_decayed" (22nd, matrixWeighting decayed), both ports; moot_recall_shaped roster enum follows automatically.

- **1.42.0 (2026-08-20)**: MatrixTier.coOccurrenceDecayed/temporalCausalityDecayed/decayedAsOfMs + decayedCoOccurrence(from:nowMs:) + rebuildTemporal(...decayNowMs:); RecallShape.matrixWeighting; RecallMatrixScorer.coOccurrenceDecayed/temporalDecayed (Rust: decayed_co_occurrence, rebuild_temporal_from_with_decay, with_matrix_weighting; apply_decay removed).

- **1.41.0 (2026-08-20)**: CorefStage (public): resolve(rendering:pool:), contributedEntities(from:), Antecedent, windowItems/windowMinutes; distillItem gains corefPool (Rust: brain::coref_stage, distill_item/render_distillation coref_pool param).

- **1.53.0 (2026-08-21)**: wireSubstores reads embedding_provider key at wire time; "apple-nl-v1" → appends AppleNLProvider to ensemble (Swift, #if canImport(NaturalLanguage)); absent/unknown key → byte-identical fallback; Rust apply_provisioned_embedding_provider records provenance to stderr, never selects (sanctioned divergence; see GENIUSLOCUSKIT_SPEC § ExternalCorpus hybrid recall, Port contract).

- **1.52.0 (2026-08-21)**: embeddingProviderMetaKey / EMBEDDING_PROVIDER_META_KEY ("embedding_provider"); provisionEmbeddingProvider(_:for:) / provisionedEmbeddingProvider(for:) -> String? (Rust: provision_embedding_provider / provisioned_embedding_provider -> Option<String>). Absent key → nil (deterministic default ensemble). Plain string, no JSON. Purely additive.

- **1.46.0 (2026-08-20)**: RecallTuningManifest type (both ports; 4 optimizer knobs: rrf_k, mmr_lambda, rrf_bm25_weight, rrf_vector_weight); recallTuningMetaKey / RECALL_TUNING_META_KEY; provisionRecallTuning(_:for:) / provisionedRecallTuning(for:) (Rust: provision_recall_tuning / provisioned_recall_tuning). Fail-quiet on absent/malformed JSON.

- **1.40.0 (2026-08-20)**: provisionLaneWeights(_:for:) / provisionedLaneWeights(for:) (Rust: provision_lane_weights / provisioned_lane_weights, LANE_WEIGHTS_META_KEY); GeniusLocusKit.mergedLaneWeights precedence helper.

- **1.39.0 (2026-08-20)**: GeniusLocusKit.sentenceTimestamps(sentences:pieces:separator:combined:) internal helper (Rust EstateCoordinator::sentence_timestamps); DistillationInput.memoryTimestamps now populated on the consolidation path (Rust epoch-seconds f64 from event_time ms).

- **1.38.0 (2026-08-20)**: QueryLatticeAnchor.derive(from:) -> Anchor{udcCode, qid} (Rust: query_anchor(text) -> (String, String)).

- **1.37.0 (2026-08-20)**: `RecallShape.init(laneWeights:antiSimilarLanes:frontierK:binaryMetric:)`; preset "jaccard" + description; Rust `RecallShape.binary_metric` + `with_binary_metric`, PRESET_NAMES len 21.

- **v1.36.0 (2026-08-20)**: EnrichmentStage (Brain, internal): `trailer(forContent:) -> String` (Rust `brain::enrichment_stage::enrichment_trailer`), `maxFacts` = 6. No public API change; the p2-det contract is observable through distilled renderings and distilled_pipeline_version.

- **`VectorSimilaritySignal.spec` gains a `probeLimit` / `probe_limit`
  parameter (default 50).** Swift: `probeLimit: Int = defaultProbeLimit`
  added after `proximityThreshold`; `defaultProbeLimit` static constant
  replaces the former private `maxProbeCount`. Rust:
  `probe_limit: usize` added after `proximity_threshold`;
  `DEFAULT_PROBE_LIMIT: usize = 50` (pub const) replaces
  `MAX_PROBE_COUNT`. Resident behavior is byte-unchanged at the default.
  The probe window is one-sided (recency-sampled probes, whole-estate
  neighbor search); widening `probeLimit` relieves the constraint that
  two dormant old items never pair unless one was probed while recent.

### 1.28.0 -- 2026-08-04

- **`expunge` returns `ExpungeVerbOutcome`.** Swift
  `GeniusLocusKit.expunge` returns the new public `ExpungeVerbOutcome`
  (`refusedSiblingIDs: [String]`, not `@discardableResult`); Rust
  `EstateCoordinator::expunge` returns
  `Result<ExpungeVerbOutcome, VerbDispatchError>` (re-exported at crate
  root). Step 2's cross-kit vector delete is scoped to the members the
  storage expunge actually scrubbed: gate-refused accepted siblings keep
  content AND vectors. `defragVagueItem` / `defrag_vague_item` raise
  `.underlyingEstateFailure` when the vague-cascade expunge was partial.
  Binding invariant (LOCUSKIT_SPEC B-8b): no layer reports success for an
  expunge that refused a sibling.

### 1.27.0 -- 2026-08-03

- **`captureKGFact` inherits the source drawer's sensitivity.** A
  non-empty `sourceDrawerID` now loads that drawer and copies its adjective
  and provenance bitmaps onto the fact, so a fact extracted from a Secret
  drawer is itself Secret and is withheld by the fact-search disclosure
  ceiling. An id naming no drawer throws the new
  `GeniusLocusKitError.sourceDrawerNotFound` instead of filing at the Normal
  default. An empty `sourceDrawerID` keeps today's zero-bitmap behaviour.
- **New defaulted parameters** `id`, `addedBy`, `foreignSourceKey`, and
  `foreignRecordID`. Rust reaches the same implementation through
  `add_kg_fact`, `add_kg_fact_with_origin`, and
  `add_kg_fact_with_id_and_origin`, and adds
  `VerbDispatchError::SourceDrawerNotFound`.
- **The meeting-decision seam routes through `captureKGFact`** in both ports
  rather than writing the KG store directly, so decisions extracted from a
  Secret transcript carry that transcript's sensitivity.

### 1.26.0 -- 2026-08-03

- DCP M2-M6 surfaces (Swift ↔ Rust): ConflictProjector.project ↔
  brain::conflict_projection_pass::project; ConflictCoordinateIndex ↔
  ConflictCoordinateIndex (bucket cap 64, truncation diagnostics);
  conflictProjectionSweep ↔ conflict_projection_sweep;
  proposeConflictTunnels ↔ propose_conflict_tunnels;
  captureMeetingDecisions ↔ capture_meeting_decisions (+
  meetingDecisionFactID ↔ meeting_decision_fact_id, golden-pinned);
  fileSupersessions ↔ file_supersessions.

### 1.25.0 -- 2026-08-02

- Rider-default ruling: host-layer auto-enable documented
  (`ToolProjection.subjectRiderEnabled(environment:)`, env
  `MOOTX01_SUBJECT_RIDER`, install flag `--subject-rider-off`);
  dreaming triggers append a `subjectsBackfilled:` line when a sweep
  ran.

### 1.24.0 -- 2026-08-02

- PR-10: `MiniLLMSubjectProducer` (Apple-only, availability-gated),
  `enableAppleSubjectRider(for:)`,
  `SubjectProducer.regeneratesPipelines` ↔ `regenerates_pipelines`
  (default empty); sweep and drain-lane pending are tier-aware.

### 1.23.0 -- 2026-08-02

- PR-09: new coordinator surface, `SubjectProducer` (protocol/trait),
  `SubjectBackfillReport`, `registerSubjectProducer(_:for:)` ↔
  `register_subject_producer`, `subjectProducerPipeline(for:)` ↔
  `subject_producer_pipeline`, `subjectBackfillSweep(_:batchLimit:now:)`
  ↔ `subject_backfill_sweep`, and the rider-gated `subject_backfill`
  drain-lane row (`DrainStatus.subjectBackfillName` ↔
  `SUBJECT_BACKFILL_NAME`).

### 1.22.0 -- 2026-07-30

Three new migration-surface entries (both ports):

- `SharedContentMigrationError.migrationParked(atState:failureCount:error:parkedAt:)`:
  thrown by `runSharedContentMigration` when the circuit breaker has tripped.
  moot-mgr detects this case and idles its respawn loop.
- `sharedContentMigrationIsParked(handle:) async -> Bool`: queries whether the
  migration is currently parked; returns false when no record exists.
- `clearParkedSharedContentMigration(handle:now:) async throws`: operator reset;
  clears circuit-breaker state so the next call to `runSharedContentMigration`
  will attempt the migration again.

Circuit-breaker state is persisted as the optional `circuitBreaker` field of
`SharedContentMigrationRecord`; absent on records written before this version
(decodes as `nil` = no failure history).

### 1.21.0 -- 2026-07-20

- Added the GLK-owned `LocusDrawerCorpusContentSource` adapter contract and
  attached `.wholeContent` mode requirement.
- Changed encode queue payloads and hybrid recall identity to canonical Drawer
  changes/results; retired the chunk-to-Drawer translation from the GLK surface.
- Defined `corpusStorage` as derived-state-only and made Corpus/vector teardown
  ownership-scoped.
- Updated composite schema/hydration language for the pre-1.1 migration gate;
  standalone Corpus content/passage schemas are excluded from GLK.

### 1.19.0 -- 2026-07-16
Audit corrections and MX-TAB dataset surface (shipped 2026-07-11/12, not
previously documented):

**Dataset surface (MX-TAB-5 and MX-TAB-7):**
`datasetStore(for:)` public coordinator seam added (`DatasetStoreAccess.swift`):
Swift-only; returns `any DatasetStore` for an open estate, throws
`.estateNotOpen` or `StorageError.featureGated("datasetStore")`.
`computeDatasetSignatures(handle:drawerId:columns:columnStats:sampledRows:now:)`
(`Intake/DatasetSignatures.swift`) and its Rust free-function counterpart
`compute_dataset_signatures` (`rust/src/dataset_signatures.rs`) added:
Tier 1 (table SHA-256, domain tag 0x10, 128-row sample) and Tier 2
(per-column SHA-256, domain tag 0x11) layered content fingerprints;
byte-identical cross-leg preimage format; anchor hashes locked in both test
suites. Dataset store access subsection and two concordance rows added.

**Parity corrections:**
`IssueGrantResult` Rust status corrected, was incorrectly documented as
missing; `pub struct IssueGrantResult` confirmed at `grants/grant.rs:354`.
`FederatedRecallResult` and `FederatedReadRefusalReason` removed from the
"Swift-only surfaces" paragraph: both ARE confirmed in the Rust port per
the concordance table.
`registerGraphCache`/`registerPreferenceStore` Rust note corrected: these
symbols are NOT in the Rust port; the prior claim "wired in both ports
" was wrong.
`ExpungeIntegritySweepResult` concordance row field names corrected:
actual fields are `remediatedCount`/`remediated_count`,
`orphanedCount`/`orphaned_count`, `perRowErrors`/`per_row_errors` (not the
expungedCount/orphanCorpusEntriesRemoved/durationMs names the row showed).

### 1.18.0 -- 2026-07-12
VectorSimilaritySignal corpus lane (both ports): `spec` gains an optional
`corpus` parameter (Swift default `nil`; Rust `Option<Arc<Corpus>>` as a
required fourth argument). With a corpus supplied, the five-minute pass
also mines the chunk-keyed corpus vector lane and maps hits to owning
drawers: see GENIUSLOCUSKIT_SPEC.md 1.13.0 for the behavioral contract.
`registerDefaultStandingSignals` / `default_standing_signal_specs` forward
the estate's registered corpus; Rust `EstateCoordinator::corpus_for`
promoted `pub(crate)` → `pub` for the governor's cross-crate bootstrap.

### 1.17.0 -- 2026-07-12
Contradiction hunter (both ports at parity): new Tier-1 kit pass
`huntContradictions(in:modelID:probeLimit:filedAfter:proximityThreshold:now:)`
(Swift `Brain/ContradictionHunt.swift`) / `EstateCoordinator::hunt_contradictions`
(Rust `coordinator.rs`) with `ContradictionHuntReport` /
`ProposedContradiction` / `BorderlineContradiction` result types, and the
`ContradictionScoutSignal` standing signal (`"contradiction-scout"`, hourly,
closure-injected hunt cycle, registered 4th). Standing-signal inventory is
now ten; the interface concordance table renamed from "Six v1 standing
signals (+ temporal)" and gained scout/distillation/training rows, and the
temporal row now points at the standalone Rust `TemporalCausalitySignal`
type (`brain/signals/temporal_causality.rs`). Consumed by the ARIA
`moot_hunt_contradictions` / `moot_dream` / contradiction-scout surfaces
(ARIA_MCP_SPEC.md § contradiction hunter). The hunt mines TWO vector
lanes: drawer-keyed rows under the caller's modelID, and chunk-keyed
corpus rows mapped back to owning drawers via the new
`Corpus.sourceIDs(forChunkIDs:)` / `source_ids_for_chunks` accessor
(CORPUSKIT_INTERFACE.md 1.14.0): the lane production estates actually
populate.

### 1.16.0 -- 2026-07-09
AUDIT-ALERT-RESTORE (the option-1 ruling): `UnifiedAuditLog` gained a
new public read-only property, `rejectedEntryCount: Int` (Swift) /
`rejected_count() -> usize` (Rust): the count of entries rejected on
this log instance's ingress since construction. Additive only; every
other member of the `UnifiedAuditLog` surface is unchanged. See
GENIUSLOCUSKIT_SPEC.md § I-11/B-9/B-10 and NEURONKIT_SPEC.md § 9 C-4/C-12.

### 1.15.0 -- 2026-06-28
Security fixes: two API behaviour clarifications.

**G5: Wing-scoped topology privacy in `recallTunnels`**
`recallTunnels(_ handle:, wing:)` now filters the frozen edge forest through
`estate.resolveNodeNames`, retaining only edges whose child resolves to the queried
wing. Foreign-wing node IDs no longer appear in a wing's tunnel output. The G1
read-once invariant (treeEdges called exactly once) is unaffected. See
`Read-once-freeze in recallTunnels` section above.

**G6, `reindexMissing` / `collect_reindex_jobs` fan-out cap**
New public constant: `GeniusLocusKit.reindexMaxJobs: Int` (Swift) /
`EstateCoordinator::REINDEX_MAX_JOBS: usize` (Rust), value 10 000. A single
`reindexMissing` call enqueues at most this many ingest jobs; estates with more
unindexed drawers are handled by repeated calls (each call advances the backfill
frontier). The `enqueueChunk` constant (1 024) remains the per-fsync unit.

### 1.14.0 -- 2026-06-25
Additive (T1: encode mode): new `setEncodeSpeed(_:for:)` accessor (Rust
`EstateCoordinator::set_encode_speed`) + re-export of `EncodeSpeed` from
GeniusLocusKit. Forwards the import `mode` (foreground/background) onto the
estate's corpus drain QoS; no-op when no Corpus is registered. No verb/contract
change. (Swift defines a GLK `EncodeSpeed` enum mapping to CorpusKit's because
Swift forbids an imported enum's cases in a default argument; Rust re-exports
CorpusKit's directly.)

### 1.13.0 -- 2026-06-25
Additive (T6: drain status): new public `DrainStatus` type + accessor
`drainStatuses(_:)` (Swift) / `EstateCoordinator::drain_statuses` (Rust). The
accessor assembles a read-only, list-shaped report of every long-running
background drain the estate runs (today only `corpus_encode`), reading each
drain's frontiers via `Corpus.ingestQueueDepth` without claiming or draining. It
validates the handle up front (a stale handle surfaces `EstateNotOpen`, distinct
from an empty list = "no drains"). Backs the `moot_drain_status` MCP tool. No
change to the verb surface or byte-identity.

### 1.12.0 -- 2026-06-23
Encode-pipeline relocation: the encode queue + drain + worker pool + payload
moved out of GeniusLocusKit into CorpusKit (a Corpus self-drains). Removed the
public `mountEncodeQueue(for:)` and the `EncodeJob` type from the GLK surface
(EncodeJob.swift deleted; the payload is now CorpusKit-internal `IngestJob`).
`capture(_:_:mode:)`, `awaitEncodeDrain(for:)`, and `reindexMissing` are now thin
orchestration delegators to the estate's `Corpus.enqueueIngest` /
`Corpus.awaitIngestDrain`; at provision GLK mounts the Corpus ingest queue and
wires the Corpus `onEncoded` callback to roll up the touched LocusKit rooms.
Updated the intake docstrings, the `WriteMode` section (EncodeJob section
removed), and the type concordance (EncodeJob row dropped).

### 1.11.0 -- 2026-06-22
GLK_BATCH1: `GeniusLocusKit.captureBatch(_:_:)` added to § 2 Tier-1 consumed
contract. Delegates to `Estate.captureBatch` (LocusKit 1.9.0) which opens ONE
`storage.transaction()` via `DrawerStore.insertFreshBatch` for fresh drawers and
falls back to per-item `addDrawerCovered` for supersession cascade. Fixes the
nested-transaction conflict (`StorageError.transactionConflict`) that occurred
when the previous implementation called `rowStore.beginTransaction()` then invoked
`capture()` per-row on a SQLite backend. BM25/vector lanes remain dark until
`moot_reindex` / `moot_dream` is invoked after batch import.

### 1.10.0 -- 2026-06-21
Added 2 concordance rows to `## Swift/Rust Concordance, additional
public types`. `DistillationSignal` (Swift `public enum` namespace / Rust
`pub struct` unit struct; signal name `"distillation-sweep"`, hourly cadence,
DG5) and `TrainingSignal` (same Swift-enum/Rust-struct idiom; signal name
`"training-daemon"`, hourly cadence, the brain-layer ownership contract F1). Both factories expose
`spec(…)` (production) and `defaultSpec()`/`default_spec()` (no-op diagnostic).

### 1.9.4 -- 2026-06-21
Added `SubstrateNodeTopologyProvider` section documenting the auto-registered
substrate-native adapter (the node-integrity contract §10). Updated Swift test coverage table: test #1
changed from "no-provider unchanged" to "auto-registered substrate adapter produces
containment edges"; added `SubstrateNodeTopologyProviderTests` coverage.

### 1.9.2 -- 2026-06-19
Behavioral change on `capture(_:_:mode:)` (Swift) / `capture_with_mode` (Rust):
the method now classifies the incoming frame's `latticeAnchor.udcCode` at the seam
before storing the drawer. When the frame carries the canonical unclassified sentinel
`"000"` and non-empty `content`, the seam runs `EideticLib.lookup` (Swift) /
`Fdc::encode_anchor` (Rust) to resolve a real UDC code and updates the frame's
`latticeAnchor` before capture. Non-sentinel anchors pass through unchanged. This is
the one-door refactor: all capture paths (file_memory, vault import, branch promotion)
pass `"000"` and receive classification from the seam; per-caller classification code
is removed. The canonical unclassified sentinel is `"000"` (three-digit UDC root);
the previous incorrect value `"000.000"` (a child node) is retired fleet-wide.

Callers that previously set an explicit FDC code per call should now set
`latticeAnchor = LatticeAnchor.udc("000")` / `LatticeAnchor::udc("000")` and let
the seam classify, unless they have a pre-classified anchor from an authoritative
source (vault frontmatter `udc`, promotion of an already-classified branch drawer):
in which case the non-sentinel code passes through unchanged.

### 1.9.1 -- 2026-06-19
Additive (FINDING-1b cluster C): `tombstonedLineageIDs(_ handle: EstateHandle) async throws -> Set<UUID>` added to the GLK verb surface (Swift `public extension GeniusLocusKit`). Rust twin: `EstateCoordinator::tombstoned_lineage_ids(&self, handle: &EstateHandle) -> Result<HashSet<Uuid>, VerbDispatchError>`. Returns the lineage IDs of all cluster C (permanently erased, `tombstonedAt IS NOT NULL`) drawers. The storage-tier predicate path bypasses timestamp parsing: resilient to format differences between `ISO8601DateFormatter()` (used by `expungeGated`) and `LKISO8601` (fractional-seconds parser). B-1-compliant: VaultKit reaches tombstoned rows through this GLK method, never by importing LocusKit directly.

### 1.9.0 -- 2026-06-17
Additive (Brain harness, Rust side). `EstateCoordinator::vector_store_for(&handle)
-> Option<Arc<VectorStore>>` promoted from `pub(crate)` to `pub`, mirroring the
already-public Swift `GeniusLocusKit.registeredVectorStore(for:)`. The AriaMcpKit
autonomic governor reads it to build the architecture-spec §11.2 default
standing-signal specs at registration time (the producer-seam bootstrap; the GLK
`SerialLaneScheduler` + `CoordinatorDispatcher` engine and the six v1 signals
were already ported: see `genius_locus_kit/tests/scheduler_parity.rs`). No
signature, body, or semantics change; no Swift change. See ARIA_MCP_INTERFACE
§2 (Rust governor: standing-signal harness) for the consumer surface.

### 1.8.0 -- 2026-06-17
the forward-compatible ext-slot contract `ext` forward-compat slot: the `grants` table gained a nullable `.json` `ext` column (the #11 custody-payload slot, inert in 1.0), both ports. Composite schema version 3 → 7 = LocusKit v2 + SynapseKit v3 + CorpusKit (BundleStore) v2: now DERIVED from the live component declarations in both ports (Swift sums the component `.version` fields; Rust sums `lk/vk/ck.version`), guarded by a new conformance test on each port. Corrected the composite-schema concordance row (previously read "version 3 / 1+1+1", already stale vs SynapseKit v2). Also corrected the misleading grant custody comment: mode-3 (decay-derived) is no-vault BY DESIGN: the issuer retains nothing, so not persisting threshold/totalShares/driftRate is correct, not a defect.

### 1.7.0 -- 2026-06-17
Additive + surface-narrowing:
- Additive (Moment GLK read): the Rust port gains
  `EstateCoordinator::glk_fingerprints_captured(handle, start_epoch, end_epoch)
  -> Result<Vec<Fingerprint256>, VerbDispatchError>`, the mirror of Swift
  `GeniusLocusKit.glkFingerprintsCaptured(in:window:)`. It forwards through the
  new `Estate::fingerprints_captured_in` pass-through to
  `DrawerStore::fingerprints_captured_in`. The Rust `Moment` recipe
  (`moment_recipe::run_moment`) now reads its primary and comparison windows
  through this surface (dropping the pre-fetched-fingerprint workaround), and
  aria-mcp's `moot_lens_moment` no longer reaches `estate.store` directly:
  both ports now share the Swift flow over the GLK surface (B-1).
- Surface-narrowing: the Rust scheduler test stub `NoopDispatcher`
  (re-exported `SchedulerNoopDispatcher`) is gated
  `#[cfg(any(test, feature = "test-seams"))]` and is no longer part of the
  shipped public API. Integration tests reach it via the `test-seams` feature.
  Swift has no public noop equivalent. See the concordance row above.

### 1.6.0 -- 2026-06-17
Additive: `RecallShape` gains a NAMED PRESET ROSTER.
New static factory `RecallShape.preset(_:)` (Swift) / `RecallShape::preset` (Rust)
resolves a roster name to its documented signed-weight shape; `presetNames` /
`PRESET_NAMES` is the discoverable name list (19 entries) and `presetDescription`
/ `preset_description` is the one-line emphasis text. `"balanced"` (and any
unknown name) resolves to `nil`/`None`: the unsteered uniform fusion. The roster:
balanced · precise · conceptual · broad · lexical · not_lexical · associative ·
consensus · ri_forward · ppmi_forward · lsa_forward · nmf_forward · fast ·
structural · temporal · connection · field · preference · anti_redundant. Each
preset is a weight vector over the EXISTING fusion (no new engine math); every key
a preset sets is a key the engine reads, so no preset is a silent no-op. The dense
per-signal keys are surfaced as `RecallShape.DenseSignal.*` (Swift) /
`RecallShape::DENSE_*` (Rust) constants (`dense:random-indexing-v1`, `dense:ppmi-v1`,
`dense:lsa-v1`, `dense:nmf-v1`, `dense:fdc-v1`). Leave-one-out is reachable by
zeroing one `dense:<modelID>` key (no dedicated preset). Conformance:
`RecallShapePresetTests.swift` / `recall_shape_presets.rs`. No existing
`RecallShape` field, init, or accessor changed.

### 1.5.0 -- 2026-06-17
Additive: the Rust port now documents and ships the
`GraphCache` / `PreferenceStore` recall-consumption surface, at parity with Swift.
Adds the `registerGraphCache` / `registerPreferenceStore` registration seam
subsection with the Rust trait definitions (`GraphCache` / `PreferenceStore`:
`Send + Sync`, per-drawer score lookup), `EstateCoordinator.register_graph_cache`
/ `register_preference_store`, and the per-candidate `col_graph` / `col_preference`
lookup in the unionBest `.matrixAware` score loop (both columns share the
`weights.graph` budget, Swift parity). Closes the recall-shape contract D-4 (Rust columns were
hardcoded `0.0`). Cache producers remain absent in both ports (future work).

### 1.4.0 -- 2026-06-17
Additive: `RecallShape`'s lane-key surface now spans
the FULL set of recall scoring columns. Five matrix/graph/preference keys
(`fieldFit`, `coOccurrence`, `temporal`, `graph`, `preference`) join the retrieval
keys (`locus`/`bm25`/`hamming`/`dense`/`dense:<modelID>`). Each scales its column's
contribution in the UnionBest `.matrixAware` weighted score with the same signed
semantics (1.0 neutral, 0 excludes, <0 suppresses), composed ON TOP of the
adaptive `RecallWeights` budget. The combined matrix term is split so
`coOccurrence` and `temporal` steer independently; the neutral path preserves the
exact pre-steer expression, so a nil/all-ones shape is byte-identical (proven both
ports). The matrix keys are a NO-OP under `.raw`/`.rrf` (those paths do not run the
weighted matrix formula). On the Rust port `graph`/`preference` are 0.0 (no cache
wired), so steering them is a no-op there; the steering SURFACE is identical
cross-port. No type change: the keys read through the existing `weight(for:)` /
`weight()` lookup (default 1.0). See the recall-shape contract. ADDITIVE (MINOR).

### 1.3.0 -- 2026-06-17
Added `RecallShape.antiSimilarLanes` / `RecallShape.anti_similar_lanes`:
a set of dense lane keys (`dense:<modelID>`)
that invert their objective from nearest to FARTHEST (anti-similarity). A lane
in the set queries CorpusKit `floatFarthestPerSignal` in the UnionBest dense
lane and forwards the most DISSIMILAR sources into the same RRF/consensus fold.
DISTINCT from a negative weight (which demotes the NEAREST); the two compose (a
lane can be anti-similar AND signed). New accessors `isAntiSimilar(_:)` /
`is_anti_similar()`; the Rust `RecallShape::new` is preserved (2-arg, empty set)
with a `with_anti_similar_lanes` builder; the Swift init gains an
`antiSimilarLanes: Set<String> = []` parameter. Empty/absent ⇒ every lane
nearest ⇒ byte-identical to the pre-antisim fusion. ADDITIVE (MINOR).

### 1.2.0 -- 2026-06-17
Changed: `provision`'s embedding parameter is now the recall
**ensemble**. Swift `embeddingModel: EmbeddingModel = .deterministic` →
`embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble()`; Rust
`embedding_model: EmbeddingModelConfig` → `embedding_models: Vec<EmbeddingModelConfig>`
(no default arg in Rust: the app caller threads `default_ensemble()`). The new
default wires the five distributional signals (RI/PPMI/LSA/NMF/FDC) at every production
provision site, so recall is the multi-signal default rather than a single
deterministic hash lane. The trainable signals train and persist on first
ingest/reindex. Callers wanting one signal pass an explicit single-element list.

### 1.46.0 -- 2026-08-20
Optimizer-owned recall tuning surface (both ports). New public type
`RecallTuningManifest` (Swift struct / Rust pub struct) carrying four optimizer-
tunable recall knobs: `rrfK`/`rrf_k` (Int/u32, default 60), `mmrLambda`/`mmr_lambda`
(Float/f32, default 0.7), `rrfBm25Weight`/`rrf_bm25_weight` (Float/f32, default 0.3),
`rrfVectorWeight`/`rrf_vector_weight` (Float/f32, default 0.7). Conforms to
`Sendable + Equatable + Codable` / `Serialize + Deserialize + PartialEq`. JSON wire
format uses snake_case keys (`rrf_k`, `mmr_lambda`, `rrf_bm25_weight`,
`rrf_vector_weight`); partial JSON fills absent keys with spec defaults (custom
`Decodable` / `#[serde(default = …)]`). New estate manifest key constant
`GeniusLocusKit.recallTuningMetaKey` / `EstateCoordinator::RECALL_TUNING_META_KEY`
(`"recall_tuning"`). New verb methods: Swift `provisionRecallTuning(_:for:) async throws`
and `provisionedRecallTuning(for:) async throws -> RecallTuningManifest` on
`GeniusLocusKit`; Rust `provision_recall_tuning(&self, &EstateHandle, &RecallTuningManifest)
-> Result<(), VerbDispatchError>` and `provisioned_recall_tuning(&self, &EstateHandle)
-> Result<RecallTuningManifest, VerbDispatchError>` on `EstateCoordinator`. Absent or
malformed JSON returns `.default` / `RecallTuningManifest::default()` (fail-quiet,
same contract as provisioned lane weights). All changes are purely additive; no
existing callers change.

### 1.45.0 -- 2026-08-20
Additive selector registrations (both ports). (a) Five new named presets on
`RecallShape.preset(_:)` / `RecallShape::preset`: `anti_redundant_ri`,
`anti_redundant_lsa`, `anti_redundant_nmf` (per-signal anti-similarity variants
with same bm25/hamming suppression as `anti_redundant` but inverting RI/LSA/NMF
to FARTHEST); `temporal_connection` (temporal 1.5 + coOccurrence 1.5);
`field_preference` (fieldFit 1.5 + preference 1.5). `presetNames`/`PRESET_NAMES`
grows from 22 to 27 entries. (b) New optional `frontierK: Int?` field on Swift
`GLKRecallRequest` (defaulted `nil` in the existing init so all callers remain
source-compatible); new Rust `frontier_k: Option<usize>` on `GLKRecallRequest`
with `with_frontier_k(usize)` builder. Both ports apply three-level precedence:
request > shape > engine formula, clamped to `[64, 256]`. No existing call sites
change; all changes are purely additive.

### 1.1.1 -- 2026-06-17
Clarification: `RecallShape` now steers the **UnionBest**
lane too, the only lane where the per-signal dense float signals fuse. The
per-signal `dense:<modelID>` weights scale each signal's reciprocal-rank term in
the dense consensus fold (`w==0` excludes the signal (leave-one-out, withholding
both its rank mass AND its cosine from the aggregate `dense` column; `w<0`
subtracts its rank mass) demotion; only forwarding `w>0` signals raise the
aggregate cosine). The fixed lanes `locus`/`bm25`/`hamming` and the aggregate
`dense` key scale their columns in the UnionBest weighted-column score. An excluded
signal no longer claims per-hit `denseSignals:` provenance; a suppressed signal
still does (it contributed subtracted mass). A nil/all-ones shape is byte-identical
to the pre-steer UnionBest output. No public API change: `RecallShape` and the
`recallShape`/`recall_shape` field are unchanged; this revision wires the already-
public dense weights that the dense lane weights left inert in UnionBest.

### 1.1.0 -- 2026-06-17
Additive: new public `RecallShape` type (both ports) carrying
signed per-lane fusion weights (`laneWeights`/`lane_weights`, lane keys
`locus`/`bm25`/`hamming`/`dense:<modelID>`, missing key ⇒ 1.0; `w>0` forward,
`w==0` exclude, `w<0` suppress/demote) plus an optional `frontierK`/`frontier_k`
pool-depth override clamped to `[64, 256]`. New optional `recallShape`/`recall_shape`
field on `GLKRecallRequest` (defaults `nil`/`None`). A nil/absent shape is
byte-identical to the pre-1.1.0 uniform fusion. Steering applies to the
Hybrid and CorpusOnly RRF lanes; UnionBest remains unweighted in this version. The
anti-similarity (true farthest-K) selector is deferred to a follow-up
 that also adds the SynapseKit/CorpusKit store-direction API.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.59.0 -- 2026-08-22
Estate-stored modes preferences (both ports).

**New type `ModesManifest`** (Swift: `public struct ModesManifest: Sendable, Equatable, Codable`; Rust: `pub struct ModesManifest` with `serde::Serialize, Deserialize`):
- `stickyEnabled: Bool` / `sticky_enabled: bool`: when false, mode declarations are accepted-and-hinted but not stored in sticky state. Wire key: `sticky_enabled`. Default: `true`.
- `coachingCalls: Int` / `coaching_calls: usize`: how many tool calls between coaching blocks; 0 = off. Wire key: `coaching_calls`. Default: `25`.
- Manifest JSON key: `"modes_config"`.
- Fail-quiet decode: absent key or malformed JSON returns `ModesManifest.default` (stickyEnabled=true, coachingCalls=25).

**New VerbSurface methods (Swift):**
```swift
public func provisionModesConfig(_ config: ModesManifest, for handle: EstateHandle) async throws
public func provisionedModesConfig(for handle: EstateHandle) async throws -> ModesManifest
```
Both delegate to `RecallDirector` (one seam, same pattern as `provisionedDoorConfig`).

**New `RecallDirector` internal methods (Swift):**
```swift
func provisionedModesConfig(estate: LocusKit.Estate) async -> ModesManifest
static var modesConfigMetaKey: String { "modes_config" }
```

**New `EstateCoordinator` methods (Rust):**
```rust
pub const MODES_CONFIG_META_KEY: &str = "modes_config";
pub fn provision_modes_config(&self, handle: &EstateHandle, config: &ModesManifest) -> Result<(), VerbDispatchError>
pub fn provisioned_modes_config(&self, handle: &EstateHandle) -> Result<ModesManifest, VerbDispatchError>
```

### 1.58.0 -- 2026-08-22
New public types exported from GeniusLocusKit (both ports).

**New enums:**
- `PackagerAnswerMode`: `never` / `always` / `auto`. Rust: `PackagerAnswerMode::from_str(&str) -> Option<Self>`.
- `PackagerConfidenceLevel`: `Confident` / `Intermediate` / `Weak`.
- `GLKResponseLevel`: `L0AnswerOnly` / `L1Full` / `RowsOnly`.

**New structs:**
- `GLKConfidenceSignals`: `m1: Double`, `m2: Double`, `m3: Double`, `m4: Bool`.
- `GLKAnswerBlock`: `answer: String`, `confidenceLevel: PackagerConfidenceLevel`, `citationIds: [String]` (the first five hydrated drawer ids, rank order), `signals: GLKConfidenceSignals`.
- `GLKPackagedResult`: `level: GLKResponseLevel`, `answerBlock: GLKAnswerBlock?`, `rows: [RecallHit]`, `totalCount: Int`.
- `PackagerThresholds`: `t1: Double`, `t2: Double`, `t1Prime: Double`, `t3Prime: Double`, `c: Double`, `kMin: Int`, `kMax: Int`. Static `default` with spec constants.

**New type:**
- `GLKResultsPackager`: stateless packager. Entry point:
  ```swift
  func package(result: GLKRecallResult, mode: PackagerAnswerMode, composedAnswer: String?, thresholds: PackagerThresholds = .default) -> GLKPackagedResult
  ```

**`RecallTuningManifest` additions:**
`packagerThresholds: PackagerThresholds` computed property extracting the seven new threshold fields from the manifest JSON. Fields: `packager_t1`, `packager_t2`, `packager_t1_prime`, `packager_t3_prime`, `packager_c`, `packager_k_min`, `packager_k_max`, all fail-quiet with spec defaults.

**`GLKRecallResult` additions:**
Public memberwise init (Swift: all fields explicit; Rust: public struct fields already public) so AriaMcpKit can construct synthetic results without going through the Recall Director.

**`RecallPlan` additions:**
Public memberwise `init(effectiveMode:frontierK:weights:)` (Swift). Rust: struct fields already public.

### 1.48.0 -- 2026-08-20
M3: `GLKRecallScoring` gains a fourth variant `discriminative` (Swift) / `Discriminative` (Rust). The new mode computes RRF fusion identically to `.rrf`, then scales every composite score by `denseDiscriminationFactor` ∈ [0, 1]: the same dense-lane saturation discount used by `.matrixAware`, but without any matrix steer, fieldFit, graph, or preference signals. When no dense lane runs (corpus absent or empty query), the factor is 1.0 and the result is byte-identical to `.rrf`. Scoring-fallback stages `locusOnly.discriminative`, `corpusOnly.discriminative`, and `hybrid.discriminative` added; `unionBest + discriminative` is a real implementation with no fallback. Both ports updated. Concordance table variant count updated from 3 → 4.
### 2.7.0 -- 2026-09-02
`GeniusLocusKit.indexCompositionPolicy(for:) -> IndexCompositionPolicy?`
access added. `EstateLifecycle` env-var seam documented
(`MOOT_INDEX_COMPOSITION`, parsed via `IndexCompositionPolicy.fromEnvironmentValue(_:)`).
Coordinator Rust: `index_composition_policy_from_env()` reads the same variable.

### 3.27.0 -- 2026-09-14

FACT_EXTRACTION_WIRE: retires the fact-first recall public surface from both
ports. `FactFirstRecallThresholds`, `FactRecallFamily`, `FactFirstRecallDecision`,
`FactFirstRecallStage`, `recallFactFirst` / `recall_fact_first` are removed. The
fact layer moves to its own door; the extraction duty (§ Fact-extraction public
surface) is unchanged.

### 3.26.0 -- 2026-09-14

FACT_EXTRACTION_WIRE: `FactExtractionSetting` type, `factExtractionMetaKey` /
`FACT_EXTRACTION_META_KEY` constant, and `provisionFactExtraction`/`provisionedFactExtraction`
accessor pair added to both ports (I-27).

**Swift:**
```swift
// New type (GeniusLocusKit module)
public enum FactExtractionSetting: String, Sendable, Equatable, CaseIterable {
    case on = "on"; case off = "off"
    public static let `default`: FactExtractionSetting = .on
}

// New key constant (static var on GeniusLocusKit)
static var factExtractionMetaKey: String { "fact_extraction" }

// New verb-surface accessor pair
func provisionFactExtraction(_ setting: FactExtractionSetting, for handle: EstateHandle) async throws
func provisionedFactExtraction(for handle: EstateHandle) async throws -> FactExtractionSetting
// Absent key or unrecognised value returns .on (absent-means-on, opt-out model).
```

**Rust:**
```rust
// New type (genius_locus_kit::coordinator)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactExtractionSetting { On, Off }
impl Default for FactExtractionSetting { fn default() -> Self { Self::On } }
impl FactExtractionSetting {
    pub fn as_str(self) -> &'static str { ... }
    pub fn from_str(s: &str) -> Option<Self> { ... }
}

// New key constant on EstateCoordinator
pub const FACT_EXTRACTION_META_KEY: &str = "fact_extraction";

// New accessor pair on EstateCoordinator
pub fn provision_fact_extraction(&self, handle: &EstateHandle, setting: FactExtractionSetting) -> Result<(), VerbDispatchError>;
pub fn provisioned_fact_extraction(&self, handle: &EstateHandle) -> Result<FactExtractionSetting, VerbDispatchError>;
// Absent key or unrecognised value returns FactExtractionSetting::On (opt-out default).
```

### 4.16.0 — 2026-09-22

Add derivation and fact-duty surface with Swift/Rust symbols.

### 4.17.0 — 2026-09-22

Add scoped LSA build/query surface, optional per-wing budget and scope-generation receipt. Retain defaults.

### 4.18.0 — 2026-09-22

Add wing lexicon query and opt-in bounded recall expansion. Ordinary recall defaults remain unchanged.

## Earlier entries, moved from GENIUSLOCUSKIT_SPEC.md on 2026-11-11

### 16.2.0 -- 2026-11-09

- 2026-11-08 — v2-reland-GeniusLocusKit (R-284, K-833, K-834): GeniusLocusKit gains the dream sink in both ports: a gated REM-ALPHA co-recall pair becomes a dreamed tunnel, or revives its retired dreamed tunnel under the same id, through LocusKit audited writes in one transaction each, within a bound of creates plus revivals; a declared tunnel is never touched.

Added: enum DreamGateVerdict (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), struct DreamedTunnelCandidate (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), let newTunnelID (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), init init (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), enum DreamedTunnelOutcome (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), struct DreamedTunnelReport (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var created (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var revived (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), var housekeepingWrites (packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/Brain/DreamingWrites.swift), enum DreamGateVerdict (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), struct DreamedTunnelCandidate (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), enum DreamedTunnelOutcome (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), struct DreamedTunnelReport (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn created (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn revived (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn housekeeping_writes (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), fn write_dreamed_tunnels (packages/kits/GeniusLocusKit/rust/src/dreamed_tunnel_sink.rs), mod dreamed_tunnel_sink (packages/kits/GeniusLocusKit/rust/src/lib.rs).

### 16.1.0 -- 2026-11-08

The dream sink writes dreamed tunnels (create and same-id revival) in both ports through LocusKit’s audited insert and unretire. Each write and its audit event share one transaction; an audit failure leaves nothing written for that candidate (R-284).

### 16.0.1 -- 2026-11-07

PATCH, the version step paired with the INTERFACE: the Rust integration test executable requires the test-seams and developer features. No behaviour change.

### 16.0.0 -- 2026-11-07

- MAJOR (S-428): I-4 (queue authority) and the standing-signal lane mint are narrowed from every SQLite estate to a non-frozen SQLite estate. A frozen handle gets a transient in-memory standing-signal queue and a transient dreaming queue, opens no `queue.sqlite` sibling, and a pending count or drain status of 0 on it says nothing about the durable backlog. That redefinition of existing requirements is booked here as the MAJOR step.
- On a frozen handle, also: the container read is `missing` / `frozen_checkpoints_unavailable`, fact checkpoints are handle-only, and recalls feed no reward.
- MINOR in the same release: flat-layout reclaim goes through the read-only seeded-only proof.
- MINOR in the same release: Rust geometry normalization, with its diagnostics.
- Pair version with the INTERFACE.

### 15.3.0 -- 2026-11-06

- Adds the internal Swift `DerivationSyncStorage` observer-end callback (S-324). Tests can await completed abandonment reporting and retry-group exit instead of a timed absence window; production installs no callback and keeps its unawaited cleanup path. No public signature or production behavior changes. Pair version with the INTERFACE.

### 15.2.0 -- 2026-11-06

- Database-key custody in EstateOpenPosture runs through the internal `EstateKeyCustody`; production keeps the Keychain conformer, and tests pass an in-memory custody so no test saves to a Keychain (R-326, S-324). Additive and internal; the public API is unchanged.

### 15.1.0 -- 2026-11-05

- MINOR behaviour (D-38, BM25 half): Rust BM25 lane failures now surface at the verb. When CorpusKit's `bm25_top_k_by_source{,_within}` fails (CorpusKit 9.0.0), UnionBest, Hybrid and CorpusOnly recall and `score_units_bm25` return `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)`, matching Swift's throw. No degraded stage is named. Rust `hunt_contradictions` skips a probe whose BM25 read fails, as Swift does (ContradictionHunt.swift:376). The Brain-sweep half of D-38 stays open.
- Pair version with the INTERFACE.

### 15.0.1 -- 2026-11-05

- PATCH behaviour (R-287, I-16): in the 1.0-to-1.1 shared-content conversion, step 2 now clears legacy `removed_sources` rows through CorpusKit's public `RemovedSourceStore.deleteAll()` (Rust `delete_all()`). It reaches them by attaching the owner's published `CorpusKitRemovedSources` v1 schema without migration, instead of dropping them through a GLK-owned ladder. An absent table is not created. The emptied table stays with its owner at v1, and a retry is idempotent. Copied content and chunk tables still drop through the "CorpusKit" v4 retirement, both ports.
- Pair version with the INTERFACE. No schema change; the migration tests build their legacy lane from a frozen CorpusKit v3 fixture (R-322 item 6).

### 15.0.0 -- 2026-11-04

- MAJOR (S-282): the Swift row-only, tunnel, batch and branch capture routes, plus both branch-derive forms, require the caller's `now: Date`. Existing callers must supply the argument, so the bump is MAJOR (VERSIONING.md 1.1). Each captured drawer files at its explicit `captureDate` if set, otherwise at the caller's instant; a branch snapshot copy files at the derive instant and retains its source `eventTime`. Hunter and proposal-pass tunnels file at their pass's `now`. I-8, B-11 and the capture-batch contract state the caller-clock rule.
- PATCH behaviour (S-241, S-253): the decline matrix reads optional-tier history, ignores nil/None tiers, and suppresses same-tier renewal only at equality or an identity-plus-space boundary, never an `@1` / `@10` prefix collision. The decline paragraph cites LOCUSKIT_SPEC § 5, *Decline history*, for the whole canonical-pair history and its unknown-prefix nil/None tier, and names the paired pure-matrix and selected-proposal tests that pin GLK's non-suppression rule.
- Added the selected-proposal filing contract: fresh full stored drawers bind source/evidence digests, label equals renewal identity, and the caller's exact replay identity and filing instant reach LocusKit's serializable atomic filer (S-241, S-253, S-282). The outcomes are created, exact replay existing, settled, and stale. Swift files one proposal per call; Rust accepts a slice and stops at the first stale outcome.
- Pair version with the INTERFACE. Queue write instants and source filed dates remain distinct (S-187, S-202). No schema, migration or stored-data repair change.

### 14.0.0 -- 2026-11-03

- MAJOR (S-187 item 4, S-188 item 6): the public capture surfaces take the caller's write instant as a required argument; every existing parameter is kept. Swift `capture(_:_:mode:now:)` (was `capture(_:_:mode:)`), `ParallelRunHandle.capture(_:now:)` (was `capture(_:)`), `glkPromoteBranch(_:replacing:now:)` and `glkMergeDrawers(_:from:into:now:)` take `now: Date`. Rust `collect_reindex_jobs(handle, write_instant_millis)` and `sweep_reindex_missing(handle, among, write_instant_millis)` take a trailing `write_instant_millis: i64`. A required argument breaks source for existing callers, so the bump is MAJOR (VERSIONING.md 1.1). The seventh public shape is `missingDrawerChanges(corpus:estate:among:now:)`: it takes a required `now: Date` (the pre-fix signature had no clock argument) and returns its change tuples labelled `writeInstant: Date` (pre-fix `capturedAt: Date`); `scanned`, `indexedCount` and `alreadyQueued` stay `Int`. The Rust capture, mirror and branch entries already took `now` and are unchanged.
- PATCH behaviour (S-187): each queued CorpusKit job is stamped with the write instant of the operation that enqueued it (Swift `writeInstant:`, Rust `write_instant_millis`). The regular enqueue and the reindex sweep previously stamped the drawer's filed date, so a drawer filed long ago and reindexed now was queued at that old instant.
- PATCH data (S-202): the content record's filed date (`filedAt` / `filed_at_millis`) is `drawer.filedAt` (`drawer.filed_at`) on the single-id and batched paths, through one shared constructor. Corpus-owned vectors keep the source date on reindex and drain. No queue job carries text or a second filed date.
- Pair version with the INTERFACE. No schema, migration or stored-data change.

### 13.2.1 -- 2026-11-03

- PATCH: `DerivationSyncStorage` forwards `hasNoTables()` / `has_no_tables` directly to its wrapped base in both ports. A base `true` or `false` returns unchanged, and a base error propagates unchanged, once per call; the wrapper no longer inherits the PersistenceKit `featureGated("hasNoTables")` default. No catch, substitution, inference, signature, schema or repair change. Paired coverage: Swift `DerivationSyncStorageForwardingTests` and Rust `derivation_sync_storage_forwarding`. Citations S-243, S-252. Pair version with the INTERFACE.

### 13.2.0 -- 2026-11-02

- MINOR (R-309): the Rust consolidation clock is epoch milliseconds. `consolidation_sweep`, `consolidation_sweep_report` and `defrag_vague_item` name the instant `now_ms: i64` in place of the seconds-valued `now`; the parameter types and positions are unchanged, so no call site changes its type. The sweep converts `minimum_age_seconds` and `recall_quiet_seconds` (still seconds) to milliseconds: the age gate compares `filed_at` with the inclusive age cutoff, while the recall gate excludes targets with traces inside the inclusive recall-quiet window. Recall bounds are formatted directly from millisecond instants. Previously the Rust sweep read the instant as seconds, so its age gate and recall-quiet window were wrong for the production caller, which passes milliseconds. Swift is unchanged. No row repair, schema, migration or AriaMcpKit change. Also corrects the 13.1.2 entry (K-789) below, which described the Rust filing as unchanged forwarding. Pair version with the INTERFACE.

### 13.1.3 -- 2026-11-02

- PATCH: B-17's stamp-only check refuses a stored format major or minor outside `0...4294967295` (Swift `UInt32`, Rust `u32`) as `storage` with reason "out of range", in both ports, whether or not the format schema is registered. A stored 4294967295 decodes unchanged and is refused as `unsupported`, not as malformed. No API, schema, format, repair or migration change. Pair version with the INTERFACE. Citations S-126, K-680.

### 13.1.2 -- 2026-11-01

- PATCH: the centroid lane updater's container-vector batches file the caller's actual instant. Rust divided the instant by 1000 and passed the seconds to SynapseKit's epoch-milliseconds filing parameter, so container vectors were stored as if they were milliseconds, dated near 1970-01-20 (a seconds-as-milliseconds defect, not a sub-second truncation). Rust now passes the caller's instant unchanged. Swift already forwarded its `Date`. Existing Rust rows keep the value they were stored with until their next write; no reader depends on that value. Paired `containerCentroidFilingPreservesCallerInstant` / `container_centroid_filing_preserves_caller_instant` regressions assert the full ISO8601 TEXT stored by a real GLK fold, including nonzero milliseconds. No API, schema, timestamp guard or upgrade repair change. Pair version with the INTERFACE.

### 13.1.1 -- 2026-10-29

- PATCH: `DerivationSyncStorage` forwards `schemaLedgerVersion(for:)` / `schema_ledger_version_for` to its base in both ports, so the wrapped backend's ledger read answers instead of the PersistenceKit default `featureGated("schemaLedgerVersion")`. Pinned by `derivation_sync_storage_forwarding.rs` (Rust) and `DerivationSyncStorageForwardingTests` (Swift). No signature change. Pair version with the INTERFACE.

### 13.1.0 -- 2026-10-29

- MINOR: B-17's runtime check states that `readIfPresent` / `read_if_present` register GLK's own format declaration with `openExisting` / `open_existing` at the ledger's version before the stamp read, with no DDL and no write (S-221 R3); every B-17 outcome is unchanged, and a registered table that does not validate is `storage`. A new "Opening contract on an existing estate" paragraph (S-197, S-205 item 5, S-220, S-225) states what each path attaches on an estate that already exists: every coordinator open (all kinds, frozen too; the format declaration first, so the storage LocusKit receives has `glk_estate_format` and `derivation_acceptance` declared), the estate preferences table, provision over an existing store, `prepare` and `run_offline_migration_chain`, the 1.13 -> 1.14 capsule, and the frozen read-only GLK open, which selects the composite from the ledger in both ports. Both ports. Pair version with the INTERFACE.

### 13.0.2 -- 2026-10-29

- PATCH: the registered lookup's canonical-path comparison is one rule in both ports (S-139 item 1): the longest existing prefix is resolved (symbolic links, on-disk case) and the absent tail appended, so Swift now matches a registered estate whose directory is absent when it is named through a linked parent, as Rust did; and an ASCII case variant of the absent tail (not behind a dangling link) matches where the prefix directory itself looks names up case-insensitively, asked of that directory's listing and a case-swapped lookup of a listed name (two listed names differing only in case, hard links included, mean case-sensitive; no name to probe means exact), in both ports; a relative path is taken from the working directory in both. § ESTATE_CATALOG Registered lookup states the rule and, for names differing only in Unicode normalisation, the name identity rule of S-227: the selector's name identity is the target filesystem's (one name in Swift on APFS, two in Rust on Linux and NTFS), with the exact-compare fallback in both ports, which can attach a transient but never selects another directory's record. Behaviour fix, no signature change, selector contract unchanged. Pair version with the INTERFACE.

### 13.0.1 -- 2026-10-29

- PATCH: `DerivationSyncStorage` forwards `openExisting` / `open_existing` and `tableExists` / `table_exists` to its base in both ports, so the wrapped backend answers instead of the PersistenceKit default `featureGated`. Pinned by `derivation_sync_storage_forwarding.rs` (Rust) and `DerivationSyncStorageForwardingTests` (Swift). No signature change. Pair version with the INTERFACE.

### 13.0.0 -- 2026-10-29

- MAJOR (K-761): the selector change shipped at 12.3.5 redefines `open(selecting:)` / `open_selecting` (S-139): a pathname that names a registered estate's directory, compared by canonical path, now selects that registered record, where before every pathname attached a transient record. A caller that relied on a transient record for a registered directory gets the registered record and its posture. That redefinition of an existing public entry is booked here as the MAJOR step.
- MINOR in the same release: § ESTATE_CATALOG Selection gains the frozen opens (S-215, S-219): `openFrozen()` and `openFrozen(selecting:)` (Rust `open_frozen`, `open_frozen_selecting`) never write anything: no catalog file, no directory, no Keychain change, no rename. A present catalog file loads as `open()` loads it; with none they return the catalog the first run would write, in memory and never saved, so the frozen callers' own refusals of a missing estate keep their text. The selecting forms make the same in-memory selection as `open(selecting:)`. The Swift frozen opens never run the flat-layout adoption. The section states what each open writes: `open()` and `open(selecting:)` the first-run catalog file, the frozen opens nothing. `open()` and `open(selecting:)` are unchanged. Both ports; no existing signature changes. Pair version with the INTERFACE.

### 12.3.6 -- 2026-10-28

- PATCH: team workflow labels are removed from the kit's tests, comments and fixtures, and two Swift test types are renamed by what they test (`UnifiedAuditLogIntegrationTests`, `MigrationAPITests`); no behaviour or signature change. Pair version with the INTERFACE.

### 12.3.5 -- 2026-10-28

- PATCH: `EstateCatalog.open(selecting:)` / `open_selecting` ask the registered records first, through `registeredRecord(selecting:)` / `registered_record_selecting`, in both ports (S-139 item 1, K-693): a pathname whose canonical `path/name/` is a registered record's directory selects that registered record, as its name does, and only a pathname no registered record owns attaches a transient record. § ESTATE_CATALOG Selection and Registered lookup say so; § ESTATE_OPEN_POSTURE gains the three-part at-rest posture invariant (S-172) with the registered-first directory-selector clause. Behaviour fix of a public entry, no signature change. Pair version with the INTERFACE.

### 12.3.4 -- 2026-10-28

- PATCH: the G5 wing-scoped topology privacy invariant (1.11.0) is structural in both ports (K-743): `recallTunnels` / `recall_tunnels` keeps a frozen tree edge only when its child is an active room of the queried wing or an active chest under one, by position in the estate's node tree (NodeStore root, its wings, the wing named by the query, its rooms and their chests); root→wing edges are excluded by tree position, never by comparing display names. Pair version with the INTERFACE; no signature change.

### 12.3.3 -- 2026-10-28

- PATCH: § Estate format ("Who moves the stamp") states the creation-stamp condition as S-195's new state (no ledger), not "no stamp row", and names the three sites that still stamp on a missing row alone (`MigrationCatalog.prepare`, the offline chain's nil branch, `provision`'s condition) as open (K-742, S-213). The shared-content step's two comments in both ports now say a nil stamp is a new database or an initialized estate whose stamp is missing. Pair version with the INTERFACE; no behaviour or signature change.

### 12.3.2 -- 2026-10-28

- PATCH: the shared-content step no longer lowers the estate format stamp: it writes 1.1 only from a stored stamp below 1.1, in both ports. § Estate format states who moves the stamp (S-210): hops write their own target, a creation stamp is only for a new database with no stamp, and the stamp store does not refuse a lower value, so callers carry the never-lower rule. Pair version with the INTERFACE; no signature change.

### 12.3.1 -- 2026-10-28

- PATCH: the G5 wing-scoped topology privacy invariant (1.11.0) now holds in the Rust port: `recall_tunnels` keeps a frozen tree edge only when its child resolves to the queried wing through the estate's node tree, as Swift `recallTunnels` does, so both ports return the same containment set for the same estate. Pair version with the INTERFACE; no signature change.

### 12.3.0 -- 2026-10-28

- MINOR: § ESTATE_CATALOG gains manifest removal (S-198, S-199): `removeManifest(name:)` / `remove_manifest` deletes `estate.json` of a registered SQLite estate only when nothing is at its database path, and has no other effect. It refuses, before any removal, an unregistered name (a transient record does not count, `unknownName`), a non-SQLite record (`notSQLiteEstate` / `NotSqliteEstate`), anything at the database path including a directory or a dangling symbolic link (`databaseFilePresent` / `DatabaseFilePresent`), and whatever `verifyFilesStayInside` refuses; an absent manifest or estate directory is success that creates nothing, and a manifest path that is not a regular file is refused and left in place. Only "no such file" shows a path absent; any other lstat failure of the database or manifest path is refused with `unreadableEstateManifest`. Only the database file is checked, not its sidecars or the queue, vectors and lease files. The Boundary paragraph names the two manifest calls as the exception to "the registry operations never touch an estate's files"; that is a description, the new call is the added requirement. Both ports; current-version code, no migration capsule; no existing signature changes.

### 12.2.0 -- 2026-10-28

- MINOR: estate format 1.19 and the posture declaration stamp hop (S-186). `EstateFormatVersion.v1_19` / `V1_19` is the current format. The stamp-only 1.18 to 1.19 hop (`PostureDeclarationStampMigration.run(storage:now:)`, kit entry `runPostureDeclarationStampMigration(handle:now:)`, target `GLKMigrationV1_18ToV1_19`, trait `MigrationV1_18ToV1_19`, floor `MigrationFloor1_18`, define `GLK_MIGRATION_V1_18_TO_V1_19`; Rust `migrate_posture_declaration_stamp`, feature `migration-v1-18-to-v1-19`, floor `migration-floor-1-18`) writes the 1.19 stamp and nothing else; a 1.19 stamp is a no-op, and any other stamp or none is refused before any write. The 1.17 to 1.18 tombstone hop runs only for a stamp below 1.18, and the new hop is the chain's last write. A floor of 1.18 needs only the stamp hop; without that hop no historical estate is supported. The live format statements in I-20 and I-24 to I-26 name 1.19, and the runtime stamp-only check accepts only 1.19. No data, schema or open-path change. Both ports; no existing signature changes.

### 12.1.8 -- 2026-10-26

- PATCH: wording only. Attributions to team roles, agents and review findings, process labels, stage labels, request names and work-unit references in prose and changelog entries are removed or restated as the behavior or version fact itself; the B-17 wiring text names consumer kits; the 1.29.0 and 1.36.0 distillation entries keep their versions, dates and behavior. R-, K- and S- identifiers, version numbers and behavior are unchanged. No signature, behavior or contract change. The SPEC and INTERFACE family share version 12.1.8.

### 12.1.7 -- 2026-10-25

- PATCH: I-20 distinguishes the skipped retired early capsules from the continuing retained chain: floor 1.0 includes 1.0→1.1, floors 1.1 through 1.4 start at 1.4→1.5, and all continue through 1.17→1.18 (current format 1.18). The SPEC and INTERFACE family share version 12.1.7; no signature, behavior, floor selection or upgrade-step change.

### 12.1.6 -- 2026-10-25

- PATCH: the live format statements in I-24 to I-28 name the current format as 1.18 (`v1_18` / `V1_18`) and the retained chain's last hop as the 1.17 → 1.18 tombstone shared-rows hop. I-25 and I-26 no longer say they run last in the chain, I-28 names its own hop position, and I-24's "written last" is the last write of its own hop. A fresh estate is stamped at the current format by provisioning, separately from the stamp-only admission check.
- PATCH: the reader comments in both ports (`EstateFormatStore.readIfPresent` / `read_if_present`) distinguish zero schema registration with an absent or unreadable table, or no singleton row (unstamped, nil), from a registered table whose singleton row is missing (storage error). A readable singleton row decodes with zero registration. Comment-only; no behavior change.
- PATCH: documentation only; no signature, behavior, upgrade-step or report change.

### 12.1.5 -- 2026-10-25

- PATCH: clarifies the existing wiring error envelopes: Swift propagates `EstateFormatError` at the wiring seam, while Rust wrappers map the typed core check failure to `UnderlyingEstateFailure` with a debug-formatted reason, not a stable parsing API. Swift provisioning wraps errors separately.
- PATCH: wiring checks only the backing-storage argument, not a separately supplied source; consumer kits check that source before their own constructors. Successful current wiring may write runtime state. Documentation only; no signature or behavior change.

### 12.1.4 -- 2026-10-25

- PATCH: B-17 explicitly puts the legacy conversion gate in offline upgrade, not runtime open. Runtime admission still checks only the stamp; consumer migration remains staged.
- PATCH: missing-stamp refusal is scoped to an initialized substrate with no singleton readable under an unregistered format schema. Registration zero alone is not absence: the readers still decode an existing row and accept a current stamp. Registered missing rows and malformed integer fields remain storage errors; no parser change.
- PATCH: summaries preserve manifest refresh for upgrade and explicit provisioning while historical conversion and geometry normalization remain upgrade-only. No signature, report, upgrade-step or production behavior change; public-entry retirement is not performed.

### 12.1.3 -- 2026-10-25

- PATCH: R-287 (with R-286) requires every runtime open to use the stamp-only format check. B-17 states the runtime rule: an open calls `requireCurrent` / `require_current` before any Locus or schema initialization, and the check converts, normalizes, stamps and parks nothing. Historical conversion and geometry normalization are upgrade-only; the manifest refresh remains an upgrade and explicit provisioning operation, not a runtime-open operation. I-24 to I-28 name the upgrade entry, and the manifest-refresh text preserves the provisioning exception. Consumer kits still switching are not claimed complete. No signature change.
- PATCH: the Rust `wire_substores` / `wire_glk_substores` / `wire_glk_substores_readonly` path (`wire_substores_mode`) runs the same `require_current` check as Swift `wireSubstores` before any substore opens, for every kind except `LocusOnly`. This restores an omitted guard to the published format invariant. No signature change and no new public surface.
- PATCH: explicit fresh provisioning is named as the other stamping path. It stamps a fresh estate's completed layouts before guarded wiring, in both ports, and creation is not opening.

### 12.1.2 -- 2026-10-25

- PATCH: K-661 (S-106) makes the storage-backed `rebuildDerivedAccelerators` / `rebuild_derived_accelerators` return a tier decayed at its own `now` in both ports. A joined matrix pass at another `now` is waited on, requested again through the same owner, and repeated until the installed stamp matches; the decayed C and T are recomputed at that `now`. Standing temporal and training requests coalesce unchanged. No signature change.
- PATCH: K-659 (S-108) states in Refresh ownership that a Swift refusal after the refresh suspension does not undo a generation already published and installed, and that `estateQuiesced` does not mean nothing happened. Rust cannot interleave there. Documents existing behaviour; no code change for this item.
- PATCH: K-660 (S-109) states the Swift refusal order after the suspension: stale handle, then refresh worker error, then `estateQuiesced` for a successful refresh only. Documents existing behaviour; no code change for this item.

### 12.1.1 -- 2026-10-25

- PATCH: drain skips the vector-sidecar flush for frozen-opened estates, both ports. `drain()` still refuses a stale handle with `estateNotOpen` (Rust `EstateNotOpen`) and still moves the mount state `draining` to `quiesced` with its telemetry. After quiescing it flushes the registered dense vector store's resident-array sidecar only when the estate was not opened frozen (a handle in `matrixFrozenHandles` / `matrix_frozen_handles`, or Swift `frozen: true`). A frozen estate performs no sidecar write on drain, matching the frozen rule for `rebuildDerivedAccelerators`. No signature change; both ports.

### 12.1.0 -- 2026-10-25

- MINOR: K-608 (S-79, S-100) settles `rebuildDerivedAccelerators` in both ports. A handle with registered storage publishes a new matrix generation unless it is frozen. A handle with no registered storage is rebuilt in place from its audit log and drawers, deterministic in `now`. On a frozen handle (`matrixFrozenHandles` / `matrix_frozen_handles`, or Swift `frozen: true`) the tier is still rebuilt and installed in memory, but no generation is published and the vector sidecar is not flushed, on either branch; an unfrozen handle flushes its registered vector sidecar after the rebuild. A quiesced or draining handle is refused with `estateQuiesced` at entry, and in Swift also after the refresh suspension; `estateNotOpen` is the refusal for a stale, closed, or replaced handle. K-607: the Rust `open_hydrating` `now` is epoch milliseconds. No signature change; both ports.

### 12.0.0 -- 2026-10-24

- MAJOR: hydration rendering now requires caller-supplied `ReferenceExpansionLimits` on Swift `distilledRendering(of:limits:)` and `HydrationRepresentation.resolve(for:limits:)` and Rust `distilled_rendering` / `resolve_hydration_representation`; the `compactionRendering` / `compaction_rendering` forwarding helpers are removed. `DutyLimits` carries settings-derived reference-expansion bounds, with settings-equivalent defaults only without host installation. Consolidation and defrag render under the per-handle policy, including constituent fallback rendering and fold-ins. The fingerprint lane and consolidation's structural pipeline pass no render limits because text is rendered separately. Both ports; no persisted-schema change.

### 11.0.1 -- 2026-10-24

- PATCH: governor lane documentation — NeuronKit's autonomic governor is the production caller of `SerialLaneScheduler::for_estate` and of `sweep_stale_in_flight`; the lane-mint and sweep text states the governor's R-271 handling (a failed mint is logged and mints no lane; pending registrations replay on a later mint; a tick retries only while registrations are pending). I-4's K-326 note is closed. The NeuronKit governor citations name functions instead of line numbers. No behaviour, signature or wire change.

### 11.0.0 -- 2026-10-24

- MAJOR: removing the `Date()` default from Swift `rebuildDerivedAccelerators(for:now:frozen:)` and adding a required `now` to the hydrated `open` breaks source for existing callers (ruling 2026-10-23); labels and wording only, no behaviour change. K-109 is labelled on the Rust-only quiesced/draining refusal in the enrichment-resolution section (the Swift method does not check mount state). K-451 is labelled on the hydrate-sequence divergence in the 9.0.1 entry. The nil `dreamingCycle` default of `registerDefaultStandingSignals` is described as production wiring, not a test-scaffold default: the resident host passes no closure and the governor's `dreaming.pump` drives the cycle. The Matrix T cadence pointer to the engineering reference is replaced by its content stated inline (3,600-second standing signal, eventTime for temporal relationships, HLC fold order).
### 10.0.0 -- 2026-10-24

- MAJOR: fallible lane mint (R-271, K-456, K-458) — `SerialLaneScheduler::for_estate` returns `Result<Self, SchedulerError>` in place of the infallible constructor the 9.1.0 lane prose described. On a SQLite estate a failure in `queue_sibling`, `SqliteStorage::new` or `open_schema`, or a queue sibling whose backend is not SQLite, throws `SchedulerError::QueueOpenFailed { step, detail }` with `step` a `QueueOpenStep`; the transient in-memory lane is no longer substituted on a SQLite open failure. The "Lane minting" paragraph states the throw in both ports: Swift's internal `ensureScheduler` already throws the underlying queue error to `registerStandingSignal`, with no step named. No production caller of `for_estate` exists in GLK; NeuronKit's governor is its planned first caller, and on HEAD it still builds its lane with `SerialLaneScheduler::new`. The 9.1.0 "infallible" statement is superseded.

### 9.2.1 -- 2026-10-24

- PATCH: capture batch storage-error divergence (K-534) — the `captureBatch` / `capture_batch` divergence where Swift passes a `StorageError` through unchanged and Rust maps it to `underlyingEstateFailure` with the Display text is labelled Known divergence (BUG K-534) in the capture batch paragraph, and B-2 points to that label. The Rust side loses the typed storage class (`storage_busy`, retryable) that AriaMcpKit gives a Swift caller. Recorded against R-159 item 10 and pattern R-164. No behaviour, signature or wire change; the Swift and Rust comments name the label.

### 9.2.0 -- 2026-10-24

- MINOR: capture batch refusal mapping (S-38) — `captureBatch` / `capture_batch` maps a LocusKit failure through the same remap as single capture, with verb `captureBatch`: a discipline violation surfaces as `VerbError.disciplineViolation` carrying LocusKit's raw from and to belief states and reason; an ever-accepted refusal surfaces as `everAcceptedRefused` (S-3 check first, remap order unchanged); `NotSupported`, or an `InvalidContent` whose detail says "not yet implemented", surfaces as `notSupportedByEstate`; any other LocusKit error surfaces as `underlyingEstateFailure`. The batch is one transaction, so a refused batch writes no drawer, flip, tunnel or audit event; wing and room nodes created on demand before the transaction stay, and node creation is idempotent, so a per-item re-run is safe. In Swift a `StorageError` and a `GeniusLocusKitError` pass through unchanged on that verb. The capture batch paragraph and B-2 state the mapping. Both ports; no signature change.

### 9.1.3 -- 2026-10-24

- PATCH: wording: the model lab is named by role, not repository name; no contract change. The template payload conversion citation in § Template fact projection (CONTRACT C15) and the 4.102.2 changelog entry say "the model lab" and drop the lab's repository and folder names; the same wording is applied to the migration capsule's source and test comments. The SPEC and INTERFACE share this version.

### 9.1.2 -- 2026-10-24

- PATCH: the SPEC and INTERFACE share one version. The 9.1.1 INTERFACE bump (the migrations crate's test program) left this SPEC at 9.1.0; both now carry 9.1.2 (VERSIONING.md §5 rule 6). The INTERFACE wording on that test program is corrected to say only the capsule modules sit behind their capsule's feature. No behaviour or signature change.

### 9.1.0 -- 2026-10-23

- MINOR: standing-signal lane mint and stale sweep (K-327) — the standing-signal lane prose after B-6 states that the Rust port's GLK mints each estate's signals lane through the new `SerialLaneScheduler::for_estate` (durable on SQLite, transient otherwise) and that the signals stream is swept of stale in-flight rows through `sweep_stale_in_flight`, which returns the count and is the first called from NeuronKit's governor; the crate-root `format_iso8601` re-export is named. I-4 (queue authority) is restated to say the standing-signal lane's QueueKit instance is durable on a SQLite estate (`queue_sibling("queue.sqlite")`) and transient in-memory otherwise, the "exactly one QueueKit instance" clause is scoped to the standing-signal lane (the dreaming queue is a separate per-estate instance), and the open Rust divergence on the NeuronKit half is named as K-326. No behaviour change in Swift; no existing signature changes.

### 9.0.1 -- 2026-10-23

- PATCH: K-440 (hydration wording follow-up) — the I-16 heading is retitled "composite schema version is the live sum of its component versions" to match the section body restated in 8.2.5; the hydrate sequence is described in the code's phases (Swift: the matrix refresh replays the audit log and loads the persisted generation, folding forward or fully rebuilding when none exists; Rust: a full rebuild from the log at open; the first later matrix refresh loads the copied persisted generation and folds forward, or fully rebuilds when none exists), and this divergence is described, not changed. **BUG K-451:** Swift loads the persisted matrix generation and folds forward; Rust always runs `MatrixTier::full_rebuild` at open and persists nothing until a later refresh. Comment-only change in both ports (EstateHydration.swift, HydrateRoundTripTests.swift, rust/src/hydration.rs). No signature or behaviour change.

### 9.0.0 -- 2026-10-23

- MAJOR: dreaming signal count and diagnostics — the DreamingSignal contract reports the daemon's proposal count and emits exactly one completion or error diagnostic per fire, never `Propose`. `EstateDreamingSink` is the only proposal-row writer for the cycle; the scheduler does not write those proposals again, repairing the Rust double-write shape. The Rust `DreamingSignal::spec` closure is `Fn() -> Result<i64, String>` and takes no `now`; Swift keeps `@Sendable (Date) async throws -> Int`.
- `registerDefaultStandingSignals` takes `dreamingCycle:` as `(@Sendable (Date) async throws -> Int)? = nil`, replacing the zero-count no-op default. nil registers `DreamingSignal.defaultSpec()` (Rust `DreamingSignal::default_spec()`), which emits `dreaming-daemon.not-wired` per fire and reports that no cycle ran. BUG K-231 remains open: the weekly signal stays unwired in 1.1, with production wiring on the 1.2 roadmap. The existing six-method Rust sink contract is unchanged.
- The DefaultStandingSignals.swift (227-229) and autonomic_governor.rs (1384-1385, 1396) line anchors in the corpus index-state wiring paragraph were refreshed to the current source.

### 8.3.0 -- 2026-10-23

- MINOR (R-227, K-285): the Rust typed write boundary gains enrichment-proposal resolution, `resolve_enrichment_proposal`, the twin of Swift's existing `resolveEnrichmentProposal`. The Q-ID is written into the drawer's lattice anchor through the audited reanchor, then the enrichment status is set to `qidCompleted`. The two writes are not one transaction. The method has no caller outside tests: a written exception to R-151 item 5, granted by R-227 for this function alone. The Rust port adds a public method, so the bump is MINOR. The Rust method refuses a quiesced or draining estate; the Swift method does not, and that divergence is unchanged here. Pair version kept in step with GENIUSLOCUSKIT_INTERFACE 8.3.0.

### 8.2.5 -- 2026-10-23

- PATCH: wiring, composite-version and embedding-provider wording — the Rust wire ordering in § RAG_WIRING is attributed to `EstateCoordinator` in `coordinator.rs` (the file named before does not exist); the I-16 composite schema version is restated as the live sum of its twelve component versions in both ports, with the attached-profile wording widened to match; the § ExternalCorpus hybrid recall Port contract now states the sanctioned Rust divergence for `apple-nl-v1` and `neural-embed-v1` (Swift selects either only when built with the `AppleEncoders` trait on a NaturalLanguage platform) that the INTERFACE 1.53.0 entry points to; § 9 labels the Swift proposal-row clock as known divergence K-284 (K-424). Companion code-comment change in the same change: GLK source comments no longer cite private specs or agent guides, and the Rust embedding-provider stderr tail no longer calls unknown ids Apple-platform (prefix unchanged). No signature or behaviour change.

### 8.2.4 -- 2026-10-23

- PATCH: proposal sink adapter text — § 9 DreamingProposalSink adapter text corrected to the code: the adapter implements all six requirements (propose(_:now:), recordCycleDiary, pruneRecallTraces, retireTunnel and the two bracket methods), the Swift proposal row is stamped by the GLK verb surface rather than the sink's now, and the Rust sink is a six-method seam over EstateCoordinator with a construction-time now, not a DrawerStore trait reference; the Rust id scheme and udc placeholder statements are removed. No behaviour change.

### 8.2.3 -- 2026-10-23

- PATCH: published-contract citations — source comments cite the published zoom-window, provisioning, hydration-surface, schema-gate, degradation and typed-decay contracts or state the facts inline. The lattice-region comment correctly says closed, inclusive at both ends. The 1.34.0 historical entry now cites the published typed-decay section, preserving its version and content. No behaviour change.

### 8.2.2 -- 2026-10-23

- PATCH: the 2.2.0 entry names the engine-neutral Rust backend as a standalone maintainer-tooling crate instead of the EE-only tool path; the Rust provenance stderr line in the provisioned-provider seam no longer names the private seam design or the tool path. No behaviour change.

### 8.2.1 -- 2026-10-23

- PATCH (K-357 follow-up): the Rust derivation observer delivers every `drawers` and derived-table `observe()` stream from one process-wide driver thread, started by the first `observe()` of `drawers` or a derived table and exited when no stream is registered. Before, each `observe()` started a thread that polled every 50 ms until its owning storage dropped, so the thread count grew with calls. Internal restructure; same API surface. Streams now share the thread, so a slow source-access check or reporter on one storage delays delivery on every other storage (accepted). Panics in a stream's storage calls, access check or reporter end only that stream; abandonment reporting is panic-protected and best-effort if the reporter panics. A driver thread-start failure reaches `observe()` as a storage backend error without leaving the registry marked as running. Per-stream ordering and the K-357 withhold, report, retry and abandon semantics are otherwise unchanged. Swift already ended a dropped stream's base subscriptions through `onTermination` and is unchanged; Rust notices a dropped consumer on the next send to it.
- Tests: Rust `derivation_observer_thread_bound_tests::observe_calls_leave_a_bounded_thread_count`, `panicking_reporter_ends_only_its_stream` and `panicking_abandonment_reporter_preserves_driver`; Swift `DerivationObserverThreadBoundTests.observeCallsLeaveABoundedThreadCount`.

### 8.2.0 -- 2026-10-23

- K-232: lattice source snapshots set `authorized` to `true` in both ports, with sensitivity and state enforced by `eligible`; fact-extraction snapshots keep `authorized = eligible`. The Swift receiver returns the lattice adapter's snapshot directly; twin producer tests pin both tasks' authorization fields.
- K83-SHADOW: nearest-vague selection for fold-in considers fold targets only, so a nearer non-target (including pending) never shadows a farther target; a target beyond the ceiling counts as a fold-in rejection.
- MINOR (K-81, K-83 under R-150), both ports. (1) Similar recall (the `similarRecall` verb) excludes only superseded (16), tombstoned (33) and undeclared state raws; it returns declared rejected (32) rows whenever the caller's frame admits them, as recall does. Swift decodes the state with the failable `State(rawValue:)` and Rust with `State::from_raw` plus the raw, so an undeclared raw is never confused with the rejected sentinel the typed decode maps it to. The default frame (no state-naming filter) stays Cluster A (0-3). (2) The consolidation fold-in targets, on the pool path and the off-pool path alike, are active (0), accepted (3) and contested (2); pending (1) is excluded because R-150 refuses pending to superseded. Hop 1 keeps Cluster A (0-3): the combined prose in § 5 (Consolidation levels, 4.106.0) is split into the two sets. A sweep over an estate holding a pending vague item now completes with no illegal-transition error and leaves the item unchanged. Contested handling is unchanged. (3) Swift's qualification commit pins `provenance` equality as Rust already did, so a provenance-only change after inference returns `stale`; the qualification sentence now names both pins. No signature changes.

### 8.1.0 -- 2026-10-23

- MINOR (K-357): the derivation observer reports its failures to an injected reporter instead of swallowing them. New public `DerivationSyncFailure` (`authorizerError` / `AuthorizerError`, `retractionLookupFailed` / `RetractionLookupFailed`, `retractionAbandoned` / `RetractionAbandoned`) and reporter seam: Swift `init(wrapping:sourceAccess:reportFailure:)`, with `reportFailure:` after `sourceAccess:` and default `DerivationSyncStorage.logFailure`; Rust `with_failure_reporter`. `new` and `with_source_access` keep their signatures and the default reporter.
- Corrected: an authorizer error on an observed insert or update was treated as a denial (an update became a delete for every peer). It now withholds the change and reports it, never retracts it, matching CONVERGENCEKIT_SPEC I-14a. Both ports agree.
- Corrected: a failed source-indexed retraction scan was dropped without a trace. It is reported and retried in-stream, first after 50 ms, doubling, capped at 5000 ms. A source id still pending when the stream ends, by any exit path, is reported once as `retractionAbandoned` / `RetractionAbandoned` (table, source id, failed attempts) instead of being dropped without a report; a scan that succeeded is never reported. The Swift `retractions` throws `CancellationError` when cancelled, so a scan cut short does not count as a success.
- Corrected: the Rust `delete_sync` on a derived row kept the row when the authorizer errored. It now propagates the error as a storage error, as Swift does, so the delete fails and the row stays.
- Corrected: the Rust retraction scan used the lowercase UUID only. It now scans with the drawer's exact text `id` when the change carries one, else with both UUID spellings, as Swift does.
- Clarified: observed deletes remain body-free; the Rust observer strips the deleted row's values and changed columns through its existing tombstone path.
- Tests: `DerivationObserverFailureTests` / `derivation_observer_failure_tests`.

### 8.0.0 -- 2026-10-23

- MAJOR (R-152 item 3, K-379): pair version of GENIUSLOCUSKIT_INTERFACE 8.0.0. The Swift `runExpungeIntegritySweep(_:now:)` (§ B-2b) loses its `Date()` default, so the clock is required; removing a default from a public signature is MAJOR (VERSIONING.md § 1.1, § 3.3). The § B-2a and § B-2b removal steps reach the corpus through CorpusKit's removal verb, which now takes the caller's instant in both ports (Swift `removeContent(id:now:)`, Rust `remove_content(id, now_millis)`), so the removal stamp is the caller's instant. No requirement text names a default or a wall-clock stamp, so no requirement changed. Pair version kept in step with GENIUSLOCUSKIT_INTERFACE 8.0.0.

### 6.0.0 -- 2026-10-22

- MAJOR (R-217, K-272): `destroy()` tears down only derived, rebuildable state, the Corpus recall index and then the VectorStore vectors, and then calls `close` if the estate is still open. It disposes of no key and rewrites no canonical row, in both ports. The Swift call to `disposeEstateKeys` and the Rust `wipe_all_content` step are removed. The lifecycle sequence paragraph states the order and names the elevated `mootx01 db delete` as the path that removes the estate's files and keys (R-13, R-33).
- MAJOR (R-217, K-272): the Rust public `dispose_estate_keys` is removed; its identity-key twin is `dispose_estate_identity_key` (R-219). Swift `disposeEstateKeys(for:storage:)` is replaced by `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)`, which deletes the estate's identity key only, treats a missing item as success and rethrows a store error unchanged. Both removals take public names, so the bump is MAJOR (VERSIONING § 3.3).
- The Rust `issue_grant` signing divergence in I-9c (R-159 item 10) is closed by the R-219 line below.
- R-239: `destroy` is the one composed caller of `destroyAllVectors` / `destroy_all_vectors`; retiring the estate is exclusive ownership of its vector store. The lifecycle paragraph and both ports' destroy docs say so; every other composed path stays ownership-scoped. Docs and comments only.
- R-219 (K-274): Rust `issue_grant` signs as Swift does, with the estate's identity key loaded from LocusKit, and drops its `identity_key_raw` argument. `GrantError` gains `SigningKeyUnavailable`, the Rust twin of the Swift `invalidManifest` signing failure. `EstateCoordinator::with_identity_folder` sets the identity folder once; a federating open or provision passes it to LocusKit, and a durable backend without it fails with `IdentityFolderRequired`. `dispose_estate_identity_key(estate_id, identity_folder)` is the Rust twin of `disposeEstateIdentityKey(forEstateID:store:)`. The I-9c divergence note on K-274 is removed. B-1a corrects Rust warm-up routing: public opens reach private `open_with_identity_posture` through `open_with_policy`, while `provision` calls it directly.

### 7.0.0 -- 2026-10-22

- MAJOR (R-205, R-200), two reasons. (1) § ESTATE_OPEN_POSTURE gains the discriminator "encrypted manifest without a key": a registered estate whose file is absent or empty, whose own manifest declares encryption, and which has no key and nothing to restore is refused, and nothing is written. The case is `EstateOpenPostureError::EncryptedManifestWithoutKey { database, manifest }` in Rust and `EstateOpenPosture.Error.encryptedManifestWithoutKey(database:manifest:)` in Swift, with one text in both ports. The refusal is decided from the record's own manifest, not from the R-78 scan, so the order of directory entries does not decide it. Rust's nothing-to-restore test is the directory backup record's absence at its path (clause 5): a present record that cannot be used, or cannot be inspected, is `KeyFileUnavailable`, and the Windows-only Registry custody does not raise the refusal. A new case on a public error enum means every exhaustive switch must add an arm (R-205). (2) The path forms' signatures change, because the plaintext flag is replaced by the manifest's tri-state declaration: Rust `resolve_file` and `resolve_file_with_key_origin` take `manifest: Option<EstateManifestEncryption>` (Rust `manifest_declares_plaintext` is replaced by `manifest_encryption_of`); Swift `resolve(databaseURL:registered:manifest:)`, `resolveWithKeyOrigin(databaseURL:registered:manifest:)`, `provideKey(databaseURL:manifest:)` and `provideKeyWithOrigin(databaseURL:manifest:)` take `manifest: EstateManifest.Encryption?` (Swift `manifestDeclaresPlaintext` is replaced by `manifestEncryption`). `EstateManifestRefresh.declaresPlaintext` and Rust `manifest_refresh::declares_plaintext` are unchanged. The posture table gains manifest rows in the shared fixture, and the coverage paragraph names them. The refusal ships with or after K-229, the Swift install fix in mootx01.

### 5.0.0 -- 2026-10-22

- MAJOR (R-205, K-248): `VerbError` gains `disciplineViolation(verb:from:to:reason:)` in Swift and `DisciplineViolation { verb, from, to, reason }` in Rust, with no `#[non_exhaustive]` on the Rust enum. The B-2 remap sends every LocusKit `disciplineViolation` other than the S-3 constant to the new case, with `from` and `to` carried unchanged and `verb` the dispatching verb. The S-3 mapping to `everAcceptedRefused` is unchanged. These violations previously became `underlyingEstateFailure` text. The § 6 error table gains the row. The bump is MAJOR because every exhaustive `VerbError` switch must add an arm (VERSIONING § 1.1). The Swift `remap` narrows from `public` to `internal` (it sat in a `public extension`), matching the Rust `pub(crate)`.

### 4.136.4 -- 2026-10-22

- Pair version kept in step with GENIUSLOCUSKIT_INTERFACE 4.136.4, which restates the awaitEncodeDrain owner and drain-timeout error after CorpusKit 3.20.0 (K-228). No specification text changes.

### 4.136.3 -- 2026-10-21

- The DreamingSignal cold-path paragraph states the closure as `(Date) async throws -> Int` over `daemon.triggerDreamingCycle(now:sessionID:).proposalsEmitted.count`, with the caller supplying `now` and the session id, and the registration default as `{ _ in 0 }`. Clarification only: no behaviour or interface change.
- The NuExtract child paragraph restates the Tiny's extraction timeout in the words of FACTEXTRACTIONKIT_SPEC § The mootai child: the Tiny's extraction waits for its client's request timeout (60 s by default), only its shaped prompt follows the budget's deadline plus the grace with that timeout as the fallback, and a request past its watchdog fails `timedOut` and the child is killed, with only its other requests in flight resent (K-223). Clarification only: no behaviour or interface change.

### 4.136.2 -- 2026-10-21

- The NuExtract child paragraph describes the supervised mootai child: worker protocol 6, a request deadline that follows the budget with the client's 60-second timeout as the Tiny's fallback, many requests in flight, and the request cap, idle exit and release, all pointed at FACTEXTRACTIONKIT_SPEC § The mootai child. The retired `coreai-nuextract-worker`, protocol version 3, flat 60-second deadline and serialized-client wording is removed. Clarification only: no behaviour or interface change (K-219).

### 4.136.1 -- 2026-10-21

- NeuronKit's autonomic governor is stated as current behaviour:
  `register_default_standing_signals` reads `corpus_for` at
  `autonomic_governor.rs:1330` and `corpus_index_state_for` at :1331, and passes
  the index state to `default_standing_signal_specs` at :1342-1343. The earlier
  "must pass" caller-edit note is replaced.
- The gate description names the vector-similarity registration gates in both
  ports and the nil index-state pin. Clarification only: no production behaviour,
  API, failure rule or nil-state policy changes.

### 4.136.0 -- 2026-10-21

- All five sensitivity audit writers fail closed on an open handle without
  durable storage, using `underlyingEstateFailure` with reason
  "no durable storage for the sensitivity audit row". Rust appends to its
  in-memory log only after the durable write; the read writer retains its
  malformed-drawer-UUID no-op and stale handles retain estate-not-open errors.
- Add `recordSensitivityGrantDenialsSuppressed` and its Rust parallel: a fresh
  `sensitivityGrantDenied` row with null before and integer window-end after.
  Ordinary denial after remains null. The future AriaMcpKit
  `EstateUnlockAuditSink` wiring is explicitly not part of this kit change.

### 4.135.0 -- 2026-10-20

- The blocked-reason sentence for a finder member that loaded on no unit of its compute ladder now
  reads the last rung's typed failure after `finder member: `, and `unavailableBackend` only for a Swift
  untyped load error (R-169, ModelRuntimeKit `session` rethrows a typed load failure unchanged).
- Rust `VectorSimilaritySignal::spec` takes the optional Corpus index state
  between `corpus` and `edge_checker`; `default_standing_signal_specs` accepts
  it immediately after `corpus` and forwards it. With `Some`, probes and
  neighbours drop CorpusKit-tombstoned ids, matching Swift; `None` filters
  nothing. The Rust-only `EstateCoordinator::corpus_index_state_for` getter
  supplies the state for NeuronKit's autonomic governor.
- Close the vector-similarity port gap and state its failure-rule exception
  in both ports: a failed probe-filter read emits one scan-summary diagnostic
  whose detail starts "probe-source scan failed:" and no frames; a failed neighbour-filter
  read silently empties that probe's lookup in that lane, with no
  `corpus.tombstones` marker, and the other lookups still pair.

### 4.134.0 -- 2026-10-19

- State-axis reads use LocusKit's public typed decode in both ports. Hop 1 and
  consolidation admit declared Cluster A only; undeclared raws never read live.
- Specify the state sets for similar recall, composed revisions, reprojection,
  fact vectors, receiver refresh/snapshots, adapter/qualification receipts,
  fact-query coverage and outbound sync. Qualification pins adjective equality.
  Existing count delegates and sensitivity-axis rules are unchanged.

### 4.133.0 -- 2026-10-19

- § Tombstone failure rule (restated per arm). The Failure rule in the
  tombstone section no longer says a failed read raises the transient failure
  set in every arm. Only the unionBest fetch sets `transient_failure` and is
  kept out of the fetch cache. corpusOnly, hybrid, locusOnly and nodeTreeNative
  have no fetch cache and set no flag. The BM25 lane names no stage on a failed
  read (Swift throws, Rust empties it). No code change.
- § Degraded-stage tables. `corpus.tombstones` is listed in the
  `GLKRecallResult.degradedStages` table and in the Rust parity stage map, with
  the meaning the Swift `GLKRecallResult` doc gives it: the lane whose tombstone
  read failed contributed no candidates, and the stage is named once per query.
  No code change.
- § Signal reads on a failed tombstone read. The centroid and arctic signal
  reads throw; they do not empty a lane. The paragraph beside the Failure rule
  states each port. Open: a failed rebuild-all marks the container centroids
  dirty in Rust and not in Swift. No code change.

### 4.132.1 -- 2026-10-19

- § Tombstoned content leaves every vector read (new, R-71). Both ports. Every
  GLK read of the shared VectorStore drops CorpusKit-tombstoned content ids
  through `LiveContentFilter` (`removedContentIDs(among:)` /
  `removed_content_ids`, one read per pass). The section gives the filtered and
  unfiltered census, the failure rule (empty lane, degraded `corpus.tombstones`)
  and the expunge-sweep non-bump. Open, not fixed: the BM25 gap (Swift throws,
  Rust empties the lane with no stage; needs a CorpusKit change), the Brain
  sweeps' silent skips (no marker), and the Swift `expunge` verb's bump.
  The Rust vector-similarity filtering and its failure-rule exception are
  documented in 4.135.0.
- § Estate format 1.18 (new). Estate format 1.18 and the 1.17 → 1.18 tombstone
  shared-rows hop, `TombstoneSharedRowsMigration` (target
  `GLKMigrationV1_17ToV1_18`, trait `MigrationV1_17ToV1_18`, floor
  `MigrationFloor1_17`) / `migrate_tombstone_shared_rows` (feature
  `migration-v1-17-to-v1-18`, floor `migration-floor-1-17`): every tombstone
  without bit 16 gains it, so CorpusKit's release sweep deletes the
  shared-family rows it kept. The hop rewrites `updated_at` on each tombstone it
  marks; nothing orders or purges `corpus_index_state` by it. The hop is the
  chain's last capsule; the 1.16 → 1.17 grant hop now runs only below 1.17.
  Default sets and every older floor include the hop. `EstateFormatVersion.current`
  / `CURRENT` is 1.18.

### 4.132.0 -- 2026-10-19

- Pre-encryption orphan guard: GLK open refuses a zero-length canonical estate
  file beside its .pre-encryption aside (EstateEncryption T13, rulings 1 and 5
  landed); fixture rows emptyOrphaned/emptyLinkedOrphaned; known-limit text
  updated.

### 4.131.1 -- 2026-10-19

- Rust dependency list corrected: the
  `genius-locus-kit` and `genius-locus-kit-migrations` crates select the
  linked SQLCipher 4.16.0 / SQLite 3.53.1 engine through `rusqlite` features
  `sqlcipher`, `limits`, `modern_sqlite` (no `bundled*` feature); the
  migrations crate also depends on `sqlcipher` directly. No behavior change.

### 4.131.0 -- 2026-10-19

- Version aligned with GENIUSLOCUSKIT_INTERFACE.md 4.131.0 (the interface names the Rust inline extractor by its
  constructor `NuExtractInline::new`). No behavior change.

### 4.130.0 -- 2026-10-19

- § ESTATE_CATALOG and § ESTATE_OPEN_POSTURE, estate directory symbolic link.
  The estate directory itself is refused
  when it is a symbolic link: `verifyFilesStayInside` (Rust
  `verify_files_stay_inside`) lstats the directory with any trailing separator
  dropped and throws the existing `unreadableEstateManifest` case; no new error
  case. A directory that does not exist is not refused. A hand-linked estate
  directory is now refused at open (a transient attach through
  `open(selecting:)`, a manifest read, the open-posture manifest gate) and at
  `mootx01 db delete`. A registered name returns before the check in
  `open(selecting:)`, so the check reaches it through the posture gate and
  delete. Both ports.
- Front matter description extended to 4.130.0.

### 4.129.0 -- 2026-10-19

- § ESTATE_OPEN_POSTURE, pre-encryption orphan guard (R-93, EstateEncryption
  Caller duty 12). Both ports. An absent canonical estate file with its
  `.pre-encryption` aside beside it is refused before any key call, for every
  record kind and in harness builds, with EstateEncryption's text as given.
  Swift `EstateOpenPosture.Error.preEncryptionOrphan(databaseURL:recovery:)`,
  Rust `EstateOpenPostureError::PreEncryptionOrphan { database, recovery }`.
  The guard is read-only and writes nothing. Swift runs it at the top of
  `resolveWithKeyOrigin` and `provideKeyWithOrigin`, Rust at the top of
  `resolve_file_with_key_origin`; every older form delegates to one of them.
- § ESTATE_OPEN_POSTURE, known limits (R-93). EstateEncryption ruling 1 has not
  landed: a zero-length canonical file beside an aside passes the guard, and the
  GLK `.empty` new-estate case is not guarded. The ruling-1 fixture vector is
  added when EstateEncryption lands it. EstateEncryption ruling 5 (path
  normalisation) has not landed in Rust, so the recovery path text can differ
  across the two ports for a path with `.` or `..` components or a relative
  path; the wording is identical. The shared posture fixture gains the
  file state `orphaned` and five rows expecting `preEncryptionOrphan` (four
  shipping, one harness).
- Front matter description extended to 4.129.0.

### 4.128.0 -- 2026-10-18

- § ESTATE_OPEN_POSTURE, key origin (R-81 step 1). Both ports report how the
  key was obtained, beside the posture, through new forms that keep the
  existing ones alive until callers switch: Rust `resolve_with_key_origin` and
  `resolve_file_with_key_origin`, Swift `resolveWithKeyOrigin` and
  `provideKeyWithOrigin`. The four cases are Minted, Existing,
  RecreatedFromBackup and RestoredFromBackup. Swift never produces the backup
  cases (R-12). The kit prints nothing on a restore; a caller states it once
  (R-79). The old forms are removed in R-81 step 3.
- § ESTATE_OPEN_POSTURE, Rust refusal (R-78). The Rust
  `InstallKeyRefusedBesideEncryptedEstate { key, estate, detail }` error
  carries the first-key refusal beside an encrypted estate. Swift has no
  equivalent yet; this is a current port difference, held open by R-102
  point 1.
- § ESTATE_OPEN_POSTURE, Boundary: the mint-path text is corrected in both
  ports. Swift `provideKey` mints through `createFirstKey()`, which runs no
  directory scan; Rust `create_install_key` refuses beside an encrypted estate.
- Front matter description extended to 4.128.0.

### 4.127.0 -- 2026-10-18

- § COW branching, disqualification (B-11, I-7, C-9). `BranchHandle` gains
  `disqualify(reason:)`, `disqualificationReason` and `isDisqualified`; the
  Rust coordinator verb `glk_disqualify_branch` and the `EstateBranch`
  accessors are the Rust twin. A disqualification is a marker orthogonal to
  `BranchStatus`: no new status case, the branch stays `.active`, keeps its
  rows, and still counts toward the active-branch quota. Promotion and merge
  refuse a disqualified branch after the not-active guard; discard accepts it
  and clears the marker. In-memory only; no schema change.
- § ERROR table and B-11: the branch refusals are `branchNotActive`,
  `branchDisqualified`, `emptyDisqualificationReason` and
  `activeBranchQuotaExceeded`.
- I-7 and C-9 corrected: terminal branches release their rows and keep a
  status shell in the registry, where the text said they retained rows; the
  parent-never-modified invariant is I-7, not I-15 (I-15 is cross-version
  parity).
- Front matter description extended to 4.127.0.

### 4.126.0 -- 2026-10-17

- § ESTATE_OPEN_POSTURE, the pending probe (R-32 follow-up). Swift
  `encryptionPending` asks the Keychain whether a key item exists with an
  attributes-only query (no `kSecReturnData`) under an `LAContext` whose
  `interactionNotAllowed` is set, the current form of
  `kSecUseAuthenticationUIFail`, so `mootx01 db list` raises no Keychain
  prompt per legacy estate and never reads key bytes; a malformed item now
  reports pending (the load reports the malformation). The key-loading paths
  (`provideKey`, `existingKey`) are unchanged. Rust gains the read-only twin
  `EstateOpenPosture::encryption_pending(&EstateRecord) -> Result<bool,
  EstateOpenPostureError>`: the file header and an lstat of the key path,
  the rule `resolve` applies to its `encryption_pending` field, with no key
  load, restore or create and no write.

### 4.125.0 -- 2026-10-17

- § Migration catalog, entry gate. Both ports. The catalog reads the format
  stamp and refuses before any write, so a refused estate is byte for byte
  unchanged. Swift `GLKMigrationCatalog.prepare` ran geometry normalization,
  which can rewrite `estate.sqlite`, before it read the stamp, so an online
  refusal (`offlineUpgrade: false`, as reindex calls it) or a future-format
  refusal left the file rewritten; it now normalizes only on an accepted
  estate. A build whose chain does not reach the current format now refuses
  a historical estate before normalization rather than from inside the
  chain. The gate also lists the online refusal (`offlineUpgradeRequired` /
  `OfflineUpgradeRequired`). Rust already read the stamp first; its refusal
  test now pins the bytes too.

### 4.124.0 -- 2026-10-17

- I-9d, legacy wire-form refusal. Rust only, port parity. Rust
  `GrantStore::debit_budget` decodes every copy of the grant inside its
  transaction before it writes, as Swift `GrantStore.debitBudget` does, so a
  pre-1.17 `scope_json` or `lifetime_json` is refused with
  `UnconvertedWireForm` and the re-issue fix-it on an estate stamped 1.17 or
  later, or `LegacyWireForm` and the `mootx01 upgrade` fix-it below, and no
  copy's `inference_budget` changes. The pre-debit budget is the smallest
  budget among the decoded copies, so a copy with no numeric
  `inference_budget` counts as 0.0 rather than being skipped. Gate: `grant_wire_form_vectors` (both stamps). No
  signature change.

### 4.123.0 -- 2026-10-17

- § Estate format 1.17 and I-9d, legacy wire-form refusal. Both ports. A
  pre-1.17 `scope_json` or
  `lifetime_json` read by the grant store on an estate stamped 1.17 or later
  is refused with a fix-it that names the grant and says `mootx01 upgrade`
  cannot convert it, because the 1.16 -> 1.17 hop has already run and left
  the row as it was (the row was unreadable, or an older binary wrote it
  afterwards). The owner re-issues the grant: revoke it, then issue a new
  one. Swift `GrantError.unconvertedWireForm(id:column:)`, Rust
  `GrantStoreError::UnconvertedWireForm { id, column, fix_it }`. Below 1.17,
  unstamped, or with a stamp that does not read, the refusal keeps the
  `mootx01 upgrade` fix-it. Either way the grant is refused (R-42, fails
  closed). The store reads the format stamp from its own storage, and only
  when it refuses a row. The shared vectors pin both texts.

### 4.122.0 -- 2026-10-17

- § ESTATE_OPEN_POSTURE, other links (R-55, EstateEncryption Caller duty 9). Both ports. A zero-length estate file with more
  than one link is refused before any key call, for every record kind and in
  harness builds, with the "has other links" text naming the path (Swift
  `EstateOpenPosture.Error.estateFileHasOtherLinks(databaseURL:)`, Rust
  `EstateOpenPostureError::EstateFileHasOtherLinks { database }`). Until 4.122.0 a
  registered estate with a key opened that file as an existing encrypted estate.
  Rust checks the link count on unix only. The shared posture fixture gains an
  `emptyLinked` file state and five rows.

### 4.121.0 -- 2026-10-17

- § ESTATE_OPEN_POSTURE, key custody (EstateEncryption
  K-1 to K-7, PersistenceKit B-12 "The file decides"). Both ports. The open
  never makes a key over an existing encrypted estate. Rust: a registered
  ciphertext estate loads its key with `load_install_key`, so a missing key
  file with a good backup is recreated (K-6) instead of refused, and a key
  that cannot be restored stops with the library's fix-it text (K-7). A new
  registered estate loads first and calls `create_install_key` only when
  nothing is at the key path and nothing can be restored; the open no longer
  calls `ensure_install_key`. `resolve_file` takes the backup location.
  Swift: `provideKey` refuses a ciphertext file with no key and creates a
  first key with `KeychainKeyStore.createFirstKey`, not `loadOrCreateKey`;
  `existingKey` ends in `KeychainKeyStore.loadKey`, whose fix-it the open
  carries. The harness key path is tested with `lstat` in both ports.
- R-32: the header decides, and a registered plaintext estate with a key
  reports encryption pending, "encryption pending: run mootx01 upgrade" (Rust
  `EstateOpenPosture::encryption_pending`, `ENCRYPTION_PENDING_NOTICE`; Swift
  `EstateOpenPosture.encryptionPending(for:)`, `encryptionPendingNotice`). The
  shared posture fixture gains five rows and an `encryptionPending` column.
- `DerivationSyncStorage` forwards `encryption_pending` / `encryptionPending`
  to its base in both ports (PersistenceKit ruling R-40), pinned by
  `derivation_sync_storage_forwarding.rs` and
  `DerivationSyncStorageForwardingTests`.

### 4.120.0 -- 2026-10-17

- Estate format 1.17: the migration chain carries the grant wire-form hop's
  unreadable ids out in its result, `GLKMigrationPreparation.grantUnreadableIDs`
  (Swift) and `MigrationChainReport::grant_unreadable_ids` (Rust), empty when
  the hop did not run, so `mootx01 upgrade` can print the grants to re-issue.
  Both ports.

### 4.119.0 -- 2026-10-17

- Estate format 1.17, the grant wire-form hop: an unreadable grant row is
  left untouched and refused (fails closed); the hop still stamps 1.17, and
  its report names each such id so `mootx01 upgrade` tells the owner to
  re-issue that grant (ruling on R-42, 2026-10-17). Wording
  only; the hop already behaved this way.

### 4.118.0 -- 2026-10-16

- I-26a (new, both ports): the 1.0→1.1 shared-content migration and the
  1.6→1.7 whole-record float vacuum take the estate storage's one VectorStore
  through `VectorStore.shared(for:sidecarURL:)` / `VectorStore::shared_for`
  (SYNAPSEKIT_SPEC § 11) instead of constructing their own, keyed on the
  storage the coordinator holds for the estate with the conventional sidecar.
  A live store on that storage with a different sidecar makes the capsule stop
  before any delete: `storageFailure` / `StorageFailure` at
  `legacyInventoryCaptured` for the shared-content migration, `vacuumFailed` /
  `VacuumFailed` for the vacuum.

### 4.117.0 -- 2026-10-16

- Estate format 1.17 (new, both ports, R-42): § Estate format 1.17 — grant
  wire form and I-9d. `grants.scope_json` and `grants.lifetime_json` hold one
  type-tagged form in both ports, the `until` deadline as ISO-8601 UTC text at
  millisecond precision; Swift replaces the synthesized `Codable` of
  `GrantScope` and `GrantLifetime`. Shared vectors
  `Tests/Conformance/grant_wire_form_vectors.json` pin the bytes in both ports.
- The 1.16 → 1.17 grant wire-form hop (new, both ports): Swift
  `GrantWireFormMigration` (target `GLKMigrationV1_16ToV1_17`), Rust
  `migrate_grant_wire_form` (feature `migration-v1-16-to-v1-17`). It converts
  the pre-1.17 Swift form and the pre-1.17 Rust form, stamps 1.17 last and is
  the last capsule `mootx01 upgrade` runs; the 1.15 → 1.16 capsule now runs
  directly before it.
- A pre-1.17 form is refused at read with a fix-it naming `mootx01 upgrade`
  (Swift `GrantError.legacyWireForm`, Rust `GrantStoreError::LegacyWireForm`).
- I-9c: the `until` instant is stored as millisecond text; signatures survive
  the hop without re-signing, because the token is built from the decoded
  instants and issuance signs the stored millisecond; an off-grid deadline
  moves to its millisecond and fails verification.

### 4.116.0 -- 2026-10-16

- § 5 B-1a (new, both ports): the first estate admission in a process runs
  LatticeLib's one-time FDC load through `EideticLib.warm()` (Rust
  `eidetic_lib::warm`), so the first capture of unclassified content does
  not pay a 2 s idle, 30 to 58 s loaded, classifier load inside the
  request. Swift: `open` awaits the process-wide `fdcReadiness` gate, which
  runs `warm()` on a dedicated Dispatch queue while callers suspend, so no
  cooperative-pool thread parks on the load. Rust: the admission starts
  `warm()` on a dedicated thread and returns, so no executor worker blocks
  on it. Missing FDC artifacts fail loud at the first estate open (Swift
  `fatalError`, Rust process abort), with no availability pre-check. Gated
  by `FDCReadinessTests`, `FirstCaptureWarmupTests` and
  `first_capture_warmup.rs`. No public signature changes.

### 4.115.0 -- 2026-10-16

- § ESTATE_CATALOG, the Rust test seam: a thread that never called
  `set_configuration_directory_override` reads a process-wide fallback, the
  most recent directory any thread set, before the platform directory.
  Clearing an override restores the platform directory for the clearing
  thread only and never empties the fallback. Code under test that reads the
  catalog on a worker thread (a tokio worker, a spawned thread) therefore
  reads a scratch directory, never the developer's real catalog (a defect
  on 4.114.0). Production never sets the seam, so every thread reads the
  platform directory as before.

### 4.114.0 -- 2026-10-16

- § ESTATE_CATALOG, configuration directory (both ports): the test seam
  that redirects the configuration directory is scoped. Swift gains the
  task-local `scopedConfigurationDirectory`, which wins over the
  process-wide `configurationDirectoryOverride` (now lock-guarded); Rust's
  `set_configuration_directory_override` becomes per thread. Two tests that
  each redirect the directory concurrently each see only their own catalog,
  gated by `concurrentScopesEachSeeOnlyTheirOwnDirectory` (Swift,
  `EstateCatalogTests`) and
  `concurrent_overrides_each_see_only_their_own_directory` (Rust,
  `estate_catalog.rs`). Production behaviour is unchanged.

### 4.113.0 -- 2026-10-16

- § ESTATE_CATALOG, catalog file and mutation (MULTI_ESTATE_SERVE_SPEC, both
  ports): `estatecatalog.json` gains the optional `mounted` list of
  registered estate names, omitted when empty, so an existing catalog reads
  as the default mounted alone and is rewritten unchanged. A load refuses a
  `mounted` name that is not registered or that repeats. The catalog gains
  `mounted`, `isMounted(name:)`, `mount(name:)` and `unmount(name:)` (Rust
  `mounted()`, `is_mounted`, `mount`, `unmount`); the default (index zero)
  is always mounted and unmounting it is refused with the new error
  `cannotUnmountDefault` (Rust `CannotUnmountDefault`). Rename and remove
  keep the list consistent; activate leaves it unchanged.

### 4.112.0 -- 2026-10-16

- Derivation sync storage (Rust): `DerivationSyncStorage` forwards
  `merge_shard`, `estimated_reclaimable_bytes` and `perform_maintenance` to
  its base, as LocusKit's inbound wrappers do (`InboundSyncStorage`,
  `packages/kits/LocusKit/rust/src/inbound_sync.rs`; the merge forward is
  LOCUSKIT_SPEC 3.83.0). Before
  this, the trait defaults answered through it: a shard merge returned
  `FeatureGated`, the reclaimable estimate was 0, and maintenance returned
  the "unsupported" no-op report. A shard merge is a local copy of this
  device's own shard, so the outbound source rules do not apply to it.
  Known gap: the Swift wrapper has no `mergeShard` to forward (it is on
  `SQLiteStorage`, not `Storage`) and does not conform to
  `StorageMaintenance`. Pinned by `derivation_sync_storage_forwarding.rs`
  (Rust) and `DerivationSyncStorageForwardingTests` (Swift, the two
  checkpoint brackets and `openExisting`).
- The drain checkpoint note in the 4.60.0 entry below is corrected: the
  Corpus's BM25 postings are estate tables written through the estate
  storage (CORPUSKIT_SPEC 3.11.0, I-23), so the estate bracket covers them.
  There is no separate Rust BM25 sidecar connection.

### 4.111.0 -- 2026-10-16

- § ESTATE_OPEN_POSTURE, classification: the file state gains `empty`
  (EstateEncryption R-38), a zero-length regular file with no `-wal` or
  `-journal` holding anything. Every branch of the decision (harness,
  transient, registered) treats it as an absent file: a new estate, keyed or
  declared plaintext as the absent row is. The sentence that classed an empty
  file as ciphertext is corrected; a truncated non-empty file stays
  ciphertext. The shared fixture gains five `empty` rows (three shipping, two
  harness); both ports.

### 4.110.0 -- 2026-10-15

- I-9c: R-22's remedy applied. Issuance takes `issuedAt`, the time-aging
  start and the `until` instant to the whole millisecond, in both ports
  (`Grant.storedInstant`, `Grant::stored_instant`); Swift signs over them and
  Rust issues at them. The known gap recorded in 4.109.0 is closed: a grant
  issued at a sub-millisecond `now` verifies after a SQLite round trip and at
  federated recall in both ports. New known gap: Swift PostgreSQL decodes
  timestamps outside the codec and can change the last bit. Re-signing grants
  signed earlier over a sub-millisecond instant still awaits a ruling.

### 4.109.0 -- 2026-10-15

- I-9c (new, R-22): the grant signing token carries `issuedAt`, `until:` and
  the decay `start:` as Apple reference-date seconds in both ports. Rust
  converts its Unix seconds at token build, rebuilding whole-millisecond
  instants with Swift's codec arithmetic so the printed digits match. Shared
  token vectors pin every scope, lifetime, custody mode and re-share setting.
  No migration: stored grants carry dates, and every stored signature was made
  by Swift in this epoch.
- Known gap recorded under I-9c: a grant issued with sub-millisecond digits
  fails verification after a store round trip in both ports; the ruled remedy
  (round before signing) is not yet applied, and re-signing affected grants
  awaits a ruling.

### 4.108.1 -- 2026-10-14

Corrections only, to the code in both ports.
- I-26 (the 1.6→1.7 capsule): CorpusKit claims lanes 0 and 1 in every build;
  there is no lane-0-alone default build. The re-registration of a released
  lane-1 claim by reconcile on a populated estate is stated as a known gap,
  an open CorpusKit defect (CORPUSKIT_SPEC I-21).
- Signed-weight fusion steering, the unionBest dense fold, anti-similarity
  steering and the whole-record dense presets: always built in both ports;
  no `WholeRecordDense` trait or `whole-record-dense` feature exists.
- The default ensemble returns random indexing in every build.
- Whole-record dense presets: the roster in both ports holds `lsa_forward`
  and `anti_redundant_lsa`, now listed; `whole_record_baseline` is in neither
  port's roster and is marked a known gap (an unknown-preset request is
  rejected).
- Dependencies: the Rust lexicon mirror in `rust/src/verbs/lexicon.rs` is
  marked a known gap against the AriaLexiconLib single source of truth.

### 4.108.0 -- 2026-10-14

Corrections only; the text now matches the code in both ports. SPEC and
INTERFACE carry one version, the kit version.
- I-12 and the front matter: there is no `UnifiedHLC` type; every unified
  audit entry is stamped with the shared SubstrateTypes `HLC`.
- § 1, § 2, I-11, B-1, B-9, B-10 and `glkEventLagPairs`: the Swift actor holds
  no audit log; `auditLog(for:)` builds a fresh `UnifiedAuditLog` from
  `_storagekit_audit` in 10,000-row HLC-cursor pages on each call. The Rust
  per-call build (a per-drawer walk) and its per-estate stored log are stated
  as they are. The G-Set merge semantics are unchanged.
- Front matter, § 1 and § 2: the default standing-signal set is fourteen
  signals, six always on and eight preference-gated, as § Standing-signal
  inventory update already stated.
- § 3: the dependency sets are the packages the Swift manifest and the Rust
  crate declare (the Rust port has no lexicon-library dependency and mirrors
  the lexicon itself); the consumers are the fourteen Swift packages and
  eight Rust crates that depend on the kit, named.
- § 3: `MootFoundationModelsKit` and `MootIntentKit` depend on the kit from
  their test targets only; they are not library consumers.
- § RAG_WIRING: external-corpus hybrid recall runs through
  `CorpusContentEngine.recall` and returns `[[CorpusContentHit]]`; the Rust
  twin is named and its route is `corpus_kit::CorpusContentEngine::recall`.
- `glkEventLagPairs(in:window:lagBuckets:allowedRowIDs:)` carries the
  `allowedRowIDs: Set<String>? = nil` row filter.
- Unpublished decision-record paths replaced by the decisions' content.

### 4.107.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 4.107.1 -- 2026-10-13
Correction: § B-2a names the community review as passing the caller's real
unlock (ARIA_MCP_SPEC § 12.4), not its owner's `.secret`.

### 4.107.0 -- 2026-10-13
Both ports.
§ B-2a: the expunge verb takes the caller's exportable-only posture with its tier unlock (Swift
`ExpungeFrame.exportableOnly`, default `false`; Rust `EstateCoordinator::expunge(..., exportable_only)`) and passes
it to the storage tombstone, which skips and counts a record that is not public (LOCUSKIT_SPEC B-8c).
`ExpungeVerbOutcome` gains `skippedNotExportable` / `skipped_not_exportable`; defrag treats it as partial like the
other skips. The community review now passes its owner's `.secret` unlock; the `.elevated` default names only the
consolidation defrag.

### 4.106.0 -- 2026-10-13
Both ports. § B-2a:
the expunge verb no longer checks the target's level outside the storage transaction (the earlier sensitivity-ceiling pre-check
decoded it downward, so an off-tier target or one raised in between was tombstoned under the `.elevated` ceiling).
It passes the caller's unlock (`ExpungeFrame.sensitivityCeiling`, default `.elevated`; Rust `sensitivity_ceiling`)
to the storage tombstone, which skips and counts records above it (LOCUSKIT_SPEC B-8c). A skipped target returns
zero tombstoned and one skipped, with no error. `ExpungeVerbOutcome` gains `skippedAboveUnlock` / `tombstonedCount`;
defrag treats a skip as partial. Consolidation and the vague recall gate read adjective levels up.

### 4.105.0 -- 2026-10-13
Every model has a GPU fallback, both ports.
§ Estate preferences table: the row set gains `fact_extraction.extractor_unit` (`EstatePreferenceRow.
factExtractorUnit` / `FactExtractorUnit`, `gpu` or `neural_engine`, unset `gpu`), not a moved row. The fact
extraction status no longer names `engineRefused`: a refused engine is a recorded fallback, and the 300 s hold
applies to a model unavailable on every unit (no logic change).

### 4.104.0 -- 2026-10-12
Both ports. § Estate preferences table: the closed row set
gains `fact_extraction.receipt_bypass` (`EstatePreferenceRow.factReceiptBypass` / `FactReceiptBypass`, `on` or `off`,
unset off), read by the fact chain and by `mootx01 models install` (FACTEXTRACTIONKIT_SPEC 1.41.0). It never lived in
`config.json`, so `movedFromSettings` / `MOVED_FROM_SETTINGS` and the settings import are unchanged.

### 4.103.1 -- 2026-10-12

One development line's 2026-10-05
entry (dictionary keys and received text) is renumbered from 4.64.0 to 4.64.1, the lowest
version above 4.64.0 that no entry used, because the other line's 2026-10-09 entry (pool ceiling and
keyword-only reindex) also carries 4.64.0. A citation of 4.64.0 in this spec now means the pool-ceiling entry. The
4.66.0 (2026-10-05) entry's citation of the dictionary-key splits carries the new number in brackets, and the front
matter description names 4.64.1. Wording only.

### 4.103.0 -- 2026-10-12

The shared-content migration's `drawerIndexRebuilt` resume finds its cursor in
the training-ordered id list it walks (byte equality) and continues after it. It used "the first id greater
than the cursor" over a list that is not in id order, so a resumed run could skip or repeat Drawers, and the
ports compared ids differently (Swift `String >`, Rust bytes). A cursor missing from the list makes the run
walk the whole list, and every resumed run reconciles the ids before its resume point, so a cursor never
decides coverage on its own. The migration version token moves to `mxe-bb-3`. The section on the 1.1
migration names the real stream order. Both ports.

### 4.102.3 -- 2026-10-12

Combines the entries of two development lines (one to 4.102.2, the other to 4.72.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: union-best recall scores the second line's pool, every lane's proposals before the caps up to the 65,536 ceiling, cap-cut rows included; the first line's capped-row-set text and the Swift lane-admissibility load give way, and its lane rules (admissibility before ranking, Lane B by id, admitted graph neighbours in discovery order) are kept on the pool load. The cross-encoder limits are the effort level under the manifest keys, the formula column included.

The question's `withheldBySensitivity` is the pool load's count in both ports, 0 when the pool load failed; the Swift lane admissibility load it was read from no longer exists under that reconciliation, and the two body passages that named it now name the pool load.

### 4.102.2 -- 2026-10-12
The lab citations name the model lab's new layout: its code folder was renamed and holds its scripts in job
packages, and the folder of its runs was renamed too; the runs plan sits in the lab's inventory folder. Lab commit
hashes are unchanged. Wording only.

### 4.72.0 -- 2026-10-12

Cross-encoder lifecycle, both ports (owner ruling 2026-10-12; CROSSENCODER_SPEC 1.7.0 § 5.9): opening an estate CHECKS the cross model's files (the resolver's integrity check) and reports the lane `on` or `off` at once; the first rerank loads it; it is released after 15 idle minutes (at the start of every recall) and loaded again by the next rerank; a failed load of a present model is `temporarily-unavailable` (rerank skipped, retried after 30 s doubling to a 30 minute cap), distinct from `off`. The three values are named constants in `CrossEncoderLifecycle.swift` / `cross_encoder_lifecycle.rs`, pinned by `cross_encoder_lifecycle.json`. Supersedes 4.43.0 (Swift activation load) and the Rust first-rerank load.

### 4.71.0 -- 2026-10-11

Records how `ssc_facts` is generated per port (§ I-23 closing paragraph, "ssc_facts generation per port"). Swift generates it with NLTagger `.nameType` as the primary path, with the word-class path as the fallback for a build without NaturalLanguage and for content where NLTagger finds no named entity. Rust has only the word-class path until it has a named-entity crate. The ports' values differ by design; a Swift build without NaturalLanguage runs the same path as Rust. Documentation only; no contract or behaviour change.

### 4.70.0 -- 2026-10-11

`mootx01 drain` closes every estate it opened before its last line, so no SQLite `*-wal` / `*-shm` sidecar is left in the estate directory when a caller stops it on that line; both ports. Cause: the finisher printed "duties settled" with the estate still open, the harness stopped it on that line, and the following stash refused the directory.

### 4.69.0 -- 2026-10-10

One recall pool and one recall per mode in both ports (§ Plan, fetch, compute, select; § Rust parity stage map; B-16; INTERFACE 4.66.0). The "Fetch" text that described the two ports' pools as differing by design ("each keeps its own", Swift's "merged capped lane lists") is replaced: the pool is the § Pool ceiling pool in both ports, every lane's proposals before the presentation caps, loaded once through the frame, and the load decides admissibility before the lanes are ranked. Swift's union-best fetch moves to that order (it built its pool from the capped lists). Rust's pool loads body-free (`Structured`) and reads bodies late at the steps Swift reads them: the tied rows for the content tie-break (through the frame at `Full`, a row of unknown body keyed by its id), the MMR working view under `Full`, the returned rows under `Structured` (`pool.hydrateBodies.mmr` / `.return` and their counters); `pool_load_frame` is removed. A failed pool load keeps its rows without a drawer in both ports (`pool.getDrawers`; Rust recorded `locus.poolHydrate` and dropped them). Hybrid and CorpusOnly: score ties order by the candidates' bodies read at `.full` whatever the request's level (Swift Hybrid keyed them on the id at `.structured`/`.bitmapOnly`); the Hamming and fingerprint lanes read frontierK (Rust over-fetched 4×); Hybrid's index is the whole locus scan and CorpusOnly loads every candidate by id (Rust capped the scan / scanned for CorpusOnly); CorpusOnly removes frame-excluded candidates before the fusion and Hybrid drops them at the hit build (Rust filtered both); a failed by-id load keeps the candidates without a drawer, `hybrid.getDrawers` / `corpusOnly.getDrawers` (Rust dropped them under `locus.poolHydrate`). The stage-map rows now describe the twins. Gates: Swift `RecallLateHydrationAgreementTests`, Rust `recall_late_hydration_agreement.rs` (the same eight cases, the same expected labels) and the Rust recall golden `rust/tests/golden/recall_outputs.json`.

### 4.68.0 -- 2026-10-10

Composed recall atomics, both ports (INTERFACE 4.65.0; § Composed recall atomics). Verbs: chain walk (one batched tunnel read per depth step through the 4.67.0 read), bound, tunnels among, the `bm25`, `span` and `fact` unit scores, revisions, hydration within a per-unit budget. Pure operators: order (event time, chain position), split (whole, time gap, chain break, room change), order units, per-unit aggregation (max, sum, mean), threshold (floor, top N, top band, time window, last units), revisions, pick (latest, trace, change). The by-door selector's door index 12 is `recall_composed`; 13 to 15 stay reserved. Shared fixture `composed_recall_vectors.json`.

### 4.67.0 -- 2026-10-10

The handle-scoped batched tunnel read, both ports (INTERFACE 4.64.0): `activeTunnels(in:kinds:touching:direction:)` / `active_tunnels_touching` resolves the handle and returns `Estate.activeTunnels(kinds:touching:direction:)` / `Estate::active_tunnels_touching` unchanged (LOCUSKIT_SPEC 3.38.0 § 5 B-12a: the active tunnels of a kind subset touching a drawer list on the source side, the target side or either, tombstone, lifecycle and retirement filtered in the store, each tunnel once, `filedAt` then id order). A stale handle is refused as every handle-scoped read refuses it. No sensitivity filtering is added, as for the per-drawer tunnel reads.

### 4.66.0 -- 2026-10-09

Derived-state folds never fail a committed mutation, both ports (§ Derived state after a committed mutation). Measured before the change on Swift: 1 `mutation_unavailable` in 348 contest/resolve calls while drains ran after an import, with the state change applied; 0 in 810 once the drains settled.

### 4.65.0 -- 2026-10-09

Scope-first semantic lanes, both ports (§ lane 2 and lanes 3 and 5). Under an `inWing` or `idIn` scope the unionBest Hamming lane, the structural fingerprint lane and the dense lane score only the scope's drawers (the frame scan's admitted rows) and take their top-k from those, reading the scope's engrams in one batched call per binary lane and the scope's dense rows through CorpusKit's scoped reads (CORPUSKIT_SPEC 2.45.0, B-16c). They took their top-k from the whole estate and dropped out-of-scope rows at the pool load, so a wing-scoped recall kept few semantic candidates: on the 380-drawer test fixture (300 near-duplicate drawers outside the scope, 80 inside, frontierK 64) the Rust scoped Hamming lane kept 3 candidates and now keeps all 64 of the scope's top-k. Unscoped recalls are unchanged, pinned against a digest recorded before the change in both ports.

### 4.64.0 -- 2026-10-09

Pool ceiling and keyword-only reindex, both ports.

- § The Ranker, Rows: the unionBest pool holds every distinct proposal up to `recallPoolCeiling` / `RECALL_POOL_CEILING` = 65,536, a denial-of-service guard; a drop at it is deterministic, identical in both ports, logged and counted (`poolCeilingDropped` / `pool_ceiling_dropped`). The Swift buffer was `frontierK * 5 + 10` slots with a silent drop; on membench-f2-unit1 (frontierK 64) Swift pools were pinned at 330 while the graph lane alone proposed up to 512.
- § Keyword-only reindex: `mootx01 reindex --lane keyword`, the repair for keyword documents built without the ssc_facts supplement.

### 4.63.0 -- 2026-10-09

Drain finisher costs and the WAL bound, both ports.

- Anomaly sweep pays down without recounting (§ DUTY_LIFECYCLE). A never-swept estate with no clean roster row starts the sweep's audit cursor at the head instead of folding the whole capture history; the fold reads a touched container's own live count (`liveDrawerCount`, LOCUSKIT_SPEC 3.37.0) instead of listing its room; the sweep's batch reports the containers it scored to the census (`dutyBatchPaid`; Rust `anomaly_sweep_settle`, so the resident's split batch reports too), and `DutyKind.settlesOwnCensus` / `settles_own_census` includes the sweep, so `drainDuty` no longer marks it for a recount; a batch that scored none is counted fresh. On the live 1.17M-drawer fresh estate the old path paid 8 containers per batch with "remaining" flat near 4,710, because every recount folded 16,000 more capture events that re-owed scored containers. Bit 26 is unchanged: both ports' tests compare the duty's flags with the whole-estate sweep's, including an estate swept whole and then written, whose write is owed through the history fold.
- An import's closing rollup covers its own rooms. `reindexMissing(among:)` (Swift; the JSON import tail) and the Rust JSON import call end with `Estate.rollupRoomsForDrawers` over the call's drawers: their rooms and wings once each and the estate root, not `rollupAllMerkleRoots` over every node. The rest of the tree did not change, so the roots are the full recompute's (pinned by `ImportRollupTests` and VaultKit `import_calls_roll_up_only_their_rooms_and_match_the_full_recompute`). An unscoped call (`moot_reindex`, repair) keeps the full recompute.
- A fresh estate owes no full container-centroid rebuild. Wiring the substores of an estate that holds no drawer writes the centroid refresh token clean (`noteContainerCentroidsBornEmpty` / `note_container_centroids_born_empty`): every source it will hold arrives through a keyed fold. A fold with no lane checkpoint marks the estate owed only when no refresh token exists (an estate built before centroids, or upgraded), and the census no longer marks the centroids owed for a `capture`. The live 1.17M-drawer estate paid a 25-minute full rebuild at settle; the folded centroids equal a rebuild's (DrainCheckpointTests / AriaMcpKit `drain_checkpoint_tests`).
- The drain finisher's WAL is bounded. Measured on a 100,000-drawer production-shaped estate (Rust) with an outside checkpoint at each stage's end: no reader pins either file, and the full centroid rebuild (estate log 0.5 MB, queue log 113 MB), chest re-bin (147 MB: the 128 MB bound plus one room's commit) and anomaly sweep (2 MB) stay within the duty bound; the basis retrain's re-embed reached 1,036 MB, because its bulk-write bracket turned checkpoints off for the whole pass and wrote each 20,000-record chunk as one transaction. The 23.5 GB (Swift) and 50 GB (Rust) logs on the 1.17M-drawer estates are that pass at full size. Fixed in PersistenceKit (bulk brackets bound the log, SPEC 1.29.0) and CorpusKit (a re-embed commits 2,000 records per transaction, SPEC 2.43.0). A bulk bracket inside a duty takes the duty bound. Test seam: `setDutyCheckpointWALPages(_:)` / `set_duty_checkpoint_wal_pages` lowers the duty bound so a 6,000-drawer estate crosses it; `finisherDutiesKeepEveryWALWithinItsBound` / `finisher_duties_keep_every_wal_within_its_bound` run the rebuild, re-bin, sweep and retrain under a 1,000-page bound with a 2 ms sampler and hold every log under 32 MB (17 MB measured; 38-40 MB with the old bracket).

### 4.62.0 -- 2026-10-09

Two import-path costs, both ports.

- Fact vectors in batches. `beginDeferredFactVectors(_:)` / `begin_deferred_fact_vectors` opens a deferral (they nest): a fact filed inside it is stored with its vector debt set (bit 14 clear) instead of being encoded alone. The outermost `endDeferredFactVectors(_:now:)` / `end_deferred_fact_vectors` pays every owed fact a page of `encoder_batch` facts per encoder call, through the fact-vector duty's own path (`encodeFactVectors`), so the facts leave the deferral vectored and bit 14 set as inline filing left them; with no encoder or vector store registered nothing is paid, as inline filing paid nothing. The JSON import's relationship pass runs inside one (VAULTKIT_SPEC v0.14). Before, each fact was one encoder call: on the 1.17M-drawer form-3 import the Rust process sat at 3% CPU waiting on the accelerator and facts went in at about 1,500 a minute. With a stub encoder costing 20 ms per call, 2,000 facts: Swift 2,538 → 30,625 facts a minute, Rust 1,934 → 17,723. The vectors are the encoder's outputs for the same texts; with the stub, inline and deferred rows are byte-identical (pinned in both ports). A real model encoding a padded batch can differ from single encodes in the last float bits, as the duty's batches always could.
- Coalesced room rollup. The encode rider (`onEncoded` / `on_encoded`) no longer rolls a batch's rooms up per batch. A batch adds its containers to a pending set (the latest batch's `now` wins), and the batch that leaves nothing pending on the encode stream (`ingestQueueDepth`) rolls the set up, each room and wing once, the estate root once. A room root hashes every live drawer in the room, so a growing room rolled up per batch cost its size per batch, quadratic over an import (Swift sample on the 1.17M-drawer form-3 import: 5,040 samples in `computeRoomMerkleRoot`). The roots are the full recompute's, pinned in both ports by a test that rolls two bursts through the drain and compares every node's root with `recomputeAllMerkleRoots`. Nodes' `updated_at` is stamped by the burst's last rollup. A pending rollup is marked in the manifest (`merkle_rollup_pending` = "1" until it lands); an open that finds the mark, a process stopped mid-burst, recomputes every root once before the rider is installed. Measured at 100,000 drawers in ten rooms of 10,000, release: Rust, from the enqueue to the drain settled, 99.8 → 82.1 s; Swift, from the first capture to the drain settled, 318 → 276 s. Rooms of 10,000 are where the per-batch cost is still small; it grows with the room, so a larger room gains more.

Not changed here: each JSON import call still ends with `rollupAllMerkleRoots` / `rollup_after_reindex` over the whole estate when it enqueued drawers, one full recompute per seed file.

### 4.61.0 -- 2026-10-09

Full container-centroid rebuild cost, both ports; outputs unchanged (lane keys, member revisions, value revisions, container vectors and their revisions are taken over the same bytes in the same order).

- The rebuild reads the estate's active drawers once, a page at a time in id order, and folds each page as read. Before, it read every drawer once to collect ids and again to fold them.
- Lane keys are cached per (container, space) for the call: a key is a digest of those two only, and the rebuild asked for it once per (source, ancestor, lane). Containers are cached per call too.
- A source's two revisions per lane are taken once, not once per ancestor, over the same text written byte by byte (each coefficient's bit pattern in decimal, comma-joined) instead of through a String per value. Pinned against the string formula in each port.
- Each page groups its contribution rows by drawer once, instead of filtering the page per drawer.
- The rebuild runs inside the duty checkpoint deferral (a no-op nesting under the drain).
- The host can watch it: `setCentroidRebuildProgressObserver` / `set_centroid_rebuild_progress_observer` hears `CentroidRebuildProgress` (done, total) every 10,000 sources and once at the end, total being the drawer row count until the closing report. `mootx01 drain` prints `mootx01 drain: container centroids — done/total sources`, the resident `AriaResident container centroids — ...`.

Measured at 100,000 drawers in one wing of twenty rooms with a 384-dim span lane, release, sequential runs on a loaded machine: Swift 26.5 / 26.0 s → 9.1 / 9.3 s; Rust 11.8 to 13.0 s → 10.0 / 10.6 s. Projected linearly to 1.17M on this shape: Swift about 5 minutes → under 2, Rust about 2.4 → 2. What remains in Rust is the member rows (about 45%, one queue-table write per (source, ancestor, lane)), the drawer page reads (about 17%) and SHA-256 (about 13%).

### 4.60.0 -- 2026-10-08

The duty drain defers checkpoints on every connection it writes through, and counts the span debt only when a batch comes back short, both ports.

- Checkpoints: `drainDuty` / `drain_duty` now runs whole inside the deferred-checkpoint bracket (claim, batch, replies, re-enqueue, the remaining-debt census), instead of the batch alone. The replies and the re-enqueue commit on the queue file; outside the bracket each of them checkpointed the queue log at SQLite's default 1000 pages once a batch had grown it past that. The estate storage carries LocusKit, the Corpus and its shared VectorStore on one connection, and the duty queue and its checkpoint rows share the queue storage, so the two brackets cover every connection the drain writes through (the Corpus's BM25 postings are estate tables written through the estate storage, so the estate bracket covers them; corrected in 4.112.0). Pinned by a test in each port that empties both logs, drains a 2,048-drawer SQLite estate to settlement, and reads each file's WAL index header: more than 1000 frames written, no checkpoint attempted. Before this change the queue file's header showed a checkpoint attempted in the drain.
- Census: a span-encode batch that paid a full encoder batch subtracts what it paid from the cached count instead of dirtying it (§ DUTY_LIFECYCLE, "The census"), and `runDutyBatch` counts the drawer debt for the centroid settle only after a short batch. `runSpanEncodeBatch(handle:now:)` / `run_span_encode_batch` no longer dirty the span-encode census on entry: their one production caller is the drain, which settles the count from what the batch paid. Before, each span batch took four counts over the estate (the drawer debt for the settle, then drawer debt, fact debt and holder count for the census); a full batch now takes none. Pinned by a test in each port that pays drawers behind the census's back and shows a full batch's remaining debt is the subtracted count, not a fresh one.

### 4.59.0 -- 2026-10-08

Duty batches defer WAL checkpoints, both ports. Every duty batch (`runDutyBatch` / `run_duty_batch`) and every span-encode batch (also called by the resident's span signal) runs inside PersistenceKit's deferred-checkpoint bracket on the estate file and the queue file, at `dutyCheckpointWALPages` / `DUTY_CHECKPOINT_WAL_PAGES` = 32,768 pages (about 128 MB). Cause, established on a production-shaped SQLite estate in both ports: nothing in the process pins a read snapshot (an outside `wal_checkpoint(TRUNCATE)` completes with the estate open, and the WAL restarts as it should); the cost is the checkpoint itself, since a batch's commits dirty hundreds of scattered pages and at the default 1000-page threshold nearly every commit copied them into the main file and fsynced it. Deferred, one checkpoint folds many batches. The WAL stays bounded at the threshold, other connections read throughout, durability is unchanged. Measured on a 300,000-drawer (529 MB) estate, Rust, warm page cache: 28.3 to 21.3 ms per span batch in Rust, 28.6 to 25.7 in Swift, with the WAL holding at its 128 MB bound.

### 4.58.0 -- 2026-10-08

Span-encode batch commits, both ports: the duty writes every live drawer's span rows in one `VectorStore.writeSpanVectors(_:filedAt:)` / `write_span_vectors_batch` transaction, then sets bit 27 for each drawer written. Per-drawer semantics are unchanged: the liveness recheck (drawer still live, content version unchanged) now runs for every drawer after all encoding and immediately before the write; when the batch write fails as a whole each drawer is written on its own, so one bad drawer costs only itself. Measured with a commit-counting storage around the vector store: a batch of 34 drawers (Swift) and 27 (Rust) went from 35 and 28 vector commits (one per drawer plus the fold) to 2 (the span rows and the fold's container vectors). Bit 27 stays one drawer-store write per drawer.

### 4.57.0 -- 2026-10-08

Container-centroid fold commits, both ports: the fold writes every container vector it publishes (lane vectors and legacy Arctic vectors) in one `VectorStore.writeContainerVectors` transaction before its checkpoint commit, so a revision a checkpoint names already has its vector, and deletes every vector those replace in one transaction after it. The vectors and the checkpoints live in different stores (the estate's vectors and the sibling queue file) and cannot share a commit, so a fold costs three commits however many containers it touches. Measured with a commit-counting storage around the vector store: a fold touching one room and the wing went from 8 vector commits to 2, one touching six rooms and the wing from 28 to 2. A rebuild's legacy-checkpoint cleanup deletes its vectors in one transaction too.

### 4.56.0 -- 2026-10-08

Container-centroid checkpoints sized by the batch, not the container, both ports. A lane row (`p05-container-centroids`, id `lane:<digest(node|space)>`) now holds sum, span count, member count, an order-independent member digest, an `incarnation` and the Arctic token digest; it no longer lists its members. Each member is its own row in `p05-container-members`, id `"<sourceID>|<lane key>"`, holding the member's contribution, Arctic token and the lane incarnation it belongs to. A fold of freshly encoded sources reads the lane rows and member rows its batch names, by key; any other fold reads each source's member rows by prefix (`"<sourceID>|"`) to find the containers a moved or removed drawer sits in; neither reads a whole container or every container. Every lane row, member row and legacy Arctic container checkpoint a fold changes lands in one `QueueCheckpointStore.commit`, fenced by the bytes each lane row held when read; a concurrent change makes the fold fail and the estate owed a rebuild. A lane that empties or restarts (retired generation, rebuild) moves to the next incarnation, which makes its old member rows inert without finding them; a later fold of their source deletes them. A rebuild writes member rows ahead of the lane rows in chunks under the new incarnations. Revisions are now order-independent: the lane revision is `SourceSetDigest.revision(label: spaceID)` over `"<sourceID>:<source revision>"`, and the legacy Arctic container revision is `revision(label: "arctic")` over the Arctic tokens, which `queryContainerSignal` / `query_container_signal` recomputes from today's cohort; the query now checks the checkpoint's member count against the cohort instead of a stored id list (`ContainerCheckpoint` no longer carries `sourceIDs`). Centroid sums, counts, publication and the privacy floor are unchanged. Lane rows of the earlier format are derived data: one that cannot be decoded is overwritten (or removed when nothing folds into it) and the estate is marked centroid-dirty so the settle rebuild restores it. Measured on a 100,000-drawer single-wing SQLite estate with a stub encoder, span-encode batches go from a rate that fell with every batch (Swift 41,028 to 3,946 drawers/min, Rust 58,241 to 5,517) to a flat rate (Swift about 73,000 and Rust about 89,000 drawers/min from the first window to the last).

### 4.102.1 -- 2026-10-07
The typed-revision note names which port writes which reason form
(both ports scoped v2 clauses; only Rust the routing form and template selections). Wording only.

### 4.102.0 -- 2026-10-07
Swift. § Exclusion-reason grammar, *Writers*: Swift's positive route files the chunk
qualification its fact result cites (scoped clause), as Rust does; before this a Swift positive route cited the
whole-source qualification key, under which nothing was filed, and its own typed publisher refused the
citation. Swift checkpoints record the range per cited key and restart when a cited chunk qualification is not current
and accepted, as Rust's do.

### 4.101.0 -- 2026-10-07
Both ports. § Estate preferences
table, *The estate settings*: a setting key is visible ASCII compared byte for byte (one verdict per key in both
ports); the reads are guarded as the writes are; `setSetting` / `set_setting` is a storage primitive and the verbs
are the product writers; Swift `setMeta(in:key:value:)` refuses a setting key; the fold keeps a table row whether or
not its value reads (`holdsRow` / `holds_row`). The seed capsules count a table row as held the same
way, and `settings(prefix:)` lists only rows whose key passes the setting guard.

### 4.100.0 -- 2026-10-07
Both ports. § Estate preferences table, *The estate settings*: the
user-owned preferences that each have their own setter (the nine `EstatePreferenceKey` switches,
`fact_confidence_floor`, `modes_config`, `feature_preference.<taskId>`, `device_execution.<deviceId>.<taskId>`) are
rows of the table under the same key strings (`EstateSettingKeys`, `setting`, `settings(prefix:)`, `setSetting`,
`setSettings`, `EstateSettingError`); every reader reads the table only and every writer takes `now`
(`provisionPreference(_:_:for:now:)`, `provisionFactConfidenceFloor(_:for:now:)`, `provisionModesConfig(_:for:now:)`,
`setFeaturePreference(_:for:now:)`, `setDeviceExecutionPreference(_:for:now:)`, `setWorkerPreferenceJSON(key:value:for:now:)`
and the Rust twins with `now_ms`). `mootx01 upgrade` folds an estate's manifest-held settings into the table once
(`ManifestPreferenceFold` / `manifest_preference_fold`; SQLite only, PostgreSQL forward-only). I-27 and I-28: the seed
capsules seed a table row only when neither the table nor the manifest holds the setting. § Recall router,
§ Estate preferences, § Fact review: the storage named is the table. `provisionedRecallRoutePreferences(estate:)`
becomes `provisionedRecallRoutePreferences(for:)`; the Swift `provisionedModesConfig(estate:)` overload is gone; the
key constants `modesConfigMetaKey` / `MODES_CONFIG_META_KEY` and `crossEncoderRoutingMetaKey` /
`CROSS_ENCODER_ROUTING_META_KEY` become `modesConfigKey` / `MODES_CONFIG_KEY` and `crossEncoderRoutingKey` /
`CROSS_ENCODER_ROUTING_KEY`.

### 4.99.0 -- 2026-10-07
The typed refusal, both ports. § verb dispatch: an S-3 refusal crosses the GLK boundary as
`VerbError.everAcceptedRefused` / `EverAcceptedRefused`, not as `underlyingEstateFailure` text; the error table gains
its row.

### 4.98.1 -- 2026-10-07
The B-2a scrub-scope paragraph names `scrubbedIDs` / `scrubbed_ids`.

### 4.98.0 -- 2026-10-07
Both ports. § B-2a step 1: the storage outcome carries
`scrubbedIDs` / `scrubbed_ids`, read inside the expunge transaction, and every derived-state delete of the erase verb
(checkpoints, centroids, wing lexicon, corpus and vector lanes) runs over it instead of re-reading the lineage after
the expunge. A sibling whose id is not a UUID is refused and preserved. Open ruling R-LEX names the lexicon-snapshot
window.

### 4.97.2 -- 2026-10-07
§ device-local bits (F-c): Rust `permits_outbound` refuses any raw but 0 or 16.

### 4.97.1 -- 2026-10-07
§ device-local bits (F6c): Rust `permits_outbound` does not read the ceiling yet.

### 4.97.0 -- 2026-10-07
§ device-local bits: a Rust composition installs the seam under
LocusKit's Rust `SensitivityFilteredStorage`, beneath `DerivationSyncStorage`, the Swift order. The GLK Rust sync
tests compose it that way.

### 4.96.0 -- 2026-10-07
Both ports. I-9b: a grant id is looked up in both stored
spellings; `get` answers with the stricter copy and a debit never raises a copy's budget. The wing-lexicon walk and
the anomaly sweep's drawer read use the LocusKit id lookup.

### 4.95.1 -- 2026-10-07
The quality level rows' kind list moves with the finder router
in the same change.

### 4.95.0 -- 2026-10-07
Both ports. § Estate preferences table, *The quality
level rows*: the keyed family `fact_extraction.level.<kind>` (95, 90, 85, 80, 75; absent is 90),
`FactQualityLevelSetting`, `FactQualityLevelError`, `qualityLevelRows` / `quality_level_rows` and `setQualityLevel` /
`set_quality_level`, the only writer.

### 4.94.3 -- 2026-10-07
The refused siblings also include a gate refusal of a corrupt row; the 4.94.2 entry's
"not gate refusals" means the accepted ones.

### 4.94.2 -- 2026-10-07
The expunge verb's refused siblings are the ceiling- and
S-3-refused members (ever accepted), not gate refusals; an ever-accepted target is refused before any vector delete.

### 4.94.1 -- 2026-10-07
Received fact rows: the receiver-local floor bits are 17-36 (bit 36 marks a per-field
floor); `receiverLocalOperationalBits` / `RECEIVER_LOCAL_OPERATIONAL_BITS` take them from the LocusKit mask.

### 4.94.0 -- 2026-10-07
Received fact rows: the floor a device records is per field
(the sender's floor joined with the fields filed stricter than the held source), and the receiver's trust agreement
accepts the floor's trust only when that floor holds one (not raw 0).

### 4.93.1 -- 2026-10-07
B-11a: a vague drawer carries bit 30 when any input is
vault-sourced (bit 30 or LocusKit's vault-import rule); the gate input reads `isVaultSourced` / `is_vault_sourced`.
This entry records the earlier text that was folded into 4.93.0.

### 4.93.0 -- 2026-10-07
Both ports. The fact duty's gate input: `vaultClass` /
`vault_class` is set when the source drawer carries bit 30 or matches LocusKit's vault-import rule, so a drawer synced
unmarked from an older peer, imported before the upgrade step ran, or held on a PostgreSQL estate never reaches Jev.
B-11a: a vague drawer carries bit 30 when any input is vault-sourced (bit 30 or the rule).

### 4.92.0 -- 2026-10-07
Both ports. Received fact rows: operational bits 17-35 (the
filed-access floor) are not compared, and the trust agrees when it is the stored row's floor's.

### 4.91.0 -- 2026-10-07
Both ports. B-11: branch derive, promote and merge copy
`captureFeatureFlags` / `capture_feature_flags()`, so the vault-class bit 30 survives. New B-11a: a consolidation
(vague) drawer inherits privacy marks (max sensitivity, born private, bit 30 when any input has it). The fact duty's
gate input reads the vault-class flag from bit 30 (`FactSourceAccess.vaultClass`).

### 4.55.0 -- 2026-10-07

Import derived-signal tail, both ports: `rebuildDerivedSignals` /
`rebuild_derived_signals` skips a wing whose lexicon is current (the duty
census's `isCurrent` / `is_current` test on the cohort already read) and
reports it in `currentLexiconWings` / `current_lexicon_wings` instead of
rebuilding it. A reindex over 575 wings of ~2,000 drawers rebuilt every
lexicon (about 20 minutes) though none had changed.

### 4.54.0 -- 2026-10-07

Encode coverage invariant: a drawer with content is never left with neither index state nor an encode job. (1) The reindex sweep (`reindexMissing` / `sweep_reindex_missing`) queues a drawer only when it has no index state and no pending or claimed encode job, may be scoped to a set of drawer IDs (`among`), and stops waiting on an encode queue whose outstanding count has not fallen for ten minutes. (2) A JSON import call scopes its sweep to the drawers of its own seed, written now or already present, so concurrent or successive calls into one estate do not queue each other's drawers. (3) The `corpus_encode` drain lane counts the drawers no job covers as pending (`encodeUnqueuedOwed` / `encode_unqueued_owed`), so a settle loop or the finisher's `encodeSettled` gate cannot pass with a drawer unindexed and unqueued. (4) The `mootx01 drain` finisher runs the sweep when that count is non-zero. Interface: GENIUSLOCUSKIT_INTERFACE 4.51.0.

### 4.53.0 -- 2026-10-07

The GLK verb surface gains `drawers(in:carryingLineages:)` / `drawers_carrying_lineages`,
a B-1 passthrough returning the fully hydrated rows of the asked lineages, of any state,
by indexed lookup of only those lineages (LOCUSKIT_SPEC 3.32.0). The JSON import's
resume check reads the rows of the lineages `occupiedLineageIDs` reported through it. Both
ports.

### 4.52.0 -- 2026-10-07

The GLK verb surface gains `occupiedLineageIDs` / `occupied_lineage_ids`, a B-1
passthrough that answers which of a caller's lineages the estate already carries by
indexed lookup of only those lineages; a lineage is occupied when any drawer row of any
kind carries it (LOCUSKIT_SPEC 3.31.0). It replaces the two full-estate recalls plus
`tombstonedLineageIDs` the JSON import's strict-append check made on every import
call. Both ports.

### 4.50.0 -- 2026-10-07

Import derived-signal tail, both ports: `rebuildDerivedSignals` /
`rebuild_derived_signals` takes `lexiconBuildLimit` / `lexicon_build_limit`;
an import tail builds at most `importTailLexiconBuildLimit` (16) wing
lexicons and reports the other touched wings owed as `deferredToDrain`, which
the wing-lexicon duty drain pays. A multi-part import across 575 wings
rebuilt every wing's lexicon inline per part and its transactions queued past
the SQLite gate's 60 s wait (PERSISTENCEKIT_SPEC B-23).

### 4.49.0 -- 2026-10-07

Drain status: the encode drain's terminal `.blocked` reply removes a job from both queue frontiers, so `corpus_encode` read idle while the record had no index. `drainStatuses` / `drain_statuses` now reports those records on a `corpus_encode_blocked` lane (`pending` is the Corpus's `ingestBlockedOwed()` count, read against the durable index state; rendered only while non-zero). Any lane reading `pending` therefore holds a settle loop or build barrier open for them. `encodeSettled` still keys on `corpus_encode` alone, so the finisher's lease tenure is unchanged.

### 4.90.1 -- 2026-10-06

Received fact rows: any contested copy of an accepted artifact fact agrees, and
the coupling to a future fact re-review verb is named.

### 4.90.0 -- 2026-10-06

Both ports. Received fact rows: a stored contested state agrees
with an accepted artifact state (a tightening of the source contested this device's copy), so such a result is
accepted before acceptance and retained after it; the acceptance cursor is unchanged. Gates: P14
`demotedBeforeAcceptanceStillAccepts` / `facts_contested_on_the_receiver_before_acceptance_still_accept_their_result`
and `demotedAfterAcceptanceIsRetained` / `a_fact_contested_after_its_result_was_accepted_is_retained_on_the_next_lap`.

### 4.89.0 -- 2026-10-06

J3 B, J4 B, both ports. § Estate preferences table, *The Jev rows*: only
`setJevJudge` / `set_jev_judge` writes the two Jev rows (the generic setters, `remove` and `importSettings` refuse
them); each row written and each
key clear appends one `preferenceChanged` audit event naming the row and the action, never the value; a key is
refused where the table stores in clear unless the caller opts in (`allowPlaintextKey`).

### 4.88.1 -- 2026-10-06

A source re-grade is a change to any access field of
the source, exportability included (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE). Wording only; no GLK behaviour changes.

### 4.88.0 -- 2026-10-06

Both ports. § Estate preferences table:
the settings import runs once per estate (an import marker row, written by provision too), and the upgrade imports
every other registered estate in the same run; the open posture is the guard against a downgrade in every mode; a
Jev judge change that turns it off stops it at once. § Fact review: the source's capture-time sensitivity joins the
access posture.

### 4.87.0 -- 2026-10-06

Both ports. § Estate preferences table: the Jev judge setting
(`jevJudgeState` / `jev_judge_state`, `setJevJudge` / `set_jev_judge`, `JevJudgeSettingError`, off by default, the key
never shown). § Fact review: the duty passes each source's access posture to the extractor and sets KGFact bit 16
when the Jev judge decided a fact; the typed checkpoint carries the judge source.

### 4.86.0 -- 2026-10-06

New § Estate preferences table: a declared table in the estate database holds
the server preferences (the two recall settings, the fact chain's judge and threshold-mode switches, the Jev judge's
key and switch); `config.json` keeps only boot settings; protection follows the estate's at-rest mode (row encryption
seals `value`); `mootx01 upgrade` moves the JSON values in. § Recall settings: the settings are table rows, installed
once the estate is open; a set never reports a refusal after storing.

### 4.85.2 -- 2026-10-06

§ Transferred derivations names LocusKit's Swift inbound seam as
`InboundSyncStorage` (under `SensitivityFilteredStorage`), the type that now carries the rule.

### 4.85.1 -- 2026-10-06

Received fact rows: the stale "field by field"
wording is gone; a non-canonical stored sensitivity agrees only as the artifact's own raw.

### 4.85.0 -- 2026-10-06

Received fact rows: the access fields agree as the
held source's whole triple or as at least as strict as the artifact; a laxer mix waits. Rust refuses a row with no
readable adjective, as Swift does.

### 4.84.0 -- 2026-10-06

Received fact rows: the adjective is compared field by
field, so a row whose access fields follow the held source after a re-grade or the arrival rule is accepted; both
ports.

### 4.83.0 -- 2026-10-06

Local fact publication: a refreshed row's access bits move only with
a source re-grade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE), which `GeniusLocusKit.mutate` reaches through LocusKit's
`correctSensitivity` / `correctTrust`.

### 4.82.1 -- 2026-10-06

§ FACT_EXTRACTION_DUTY, peer settle: the equality is on the full host recipe id,
so it fires only between devices on the same build, port, qualifier and policy; a Q3 A move changes it too.

### 4.82.0 -- 2026-10-06

§ FACT_EXTRACTION_DUTY: peer settle (the duty sets bit 28 from an
accepted complete result under the active recipe at or above `localPublicationRank`, through LocusKit
`markFactExtractionSettled`; both ports); operator trust in `qualified-workers.json` matches the full host recipe id
and those files are regenerated after an upgrade. § Transferred derivations points to the peer settle.

### 4.81.0 -- 2026-10-06

§ Transferred derivations: the inbound drawer-bit rule covers bits 27, 28 and
29 and lives in LocusKit's inbound seam (Swift `SensitivityFilteredStorage`, Rust `InboundSyncStorage`), so every
inbound path applies it, the federation session included; `DerivationSyncStorage` no longer rewrites inbound rows.

### 4.80.1 -- 2026-10-06

- § Transferred derivations, inbound drawer bits: an `operationalBitmap` that is not
  an integer or bitmap is refused; a content change sent without it clears the
  stored bits 28 and 29; the federation session path and the Rust product apply no
  rule; drawer bit 27 is named as the same class, not yet recomputed.
- § Transferred derivations: a Rust cited receipt is read with the identity check
  Swift's `readResult` applies, and an undecodable received fact artifact counts
  invalid in Rust as in Swift. History moved out of the normative text.
- § FACT_EXTRACTION_DUTY: the old collisions are stated per port.

### 4.80.0 -- 2026-10-06

- § FACT_EXTRACTION_DUTY host recipe id: the digest input is one canonical JSON
  array per port (missing as `null`, languages sorted by UTF-8 bytes), pinned per
  port by `P14-fact-workflow-recipe.json`; every recipe id changes once, and the
  re-extraction runs through the recipe-switch path. The per-port recipe note in
  § Typed fact identity is settled.
- § Transferred derivations: inbound drawer bits 28 and 29 are this device's
  (`DerivationSyncStorage`, both ports); the mixed-build note follows.
- § Transferred derivations: a `DerivationStoreError` invalid row (a corrupt
  acceptance pointer included) counts `invalid` and the pass moves on, in both
  ports; Rust returned the error before.
- § Transferred derivations (a cited receipt not accepted yet waits): the Swift
  typed publisher checks its own receipts (`validateQualificationProof` over the
  transaction's rows, no receiver policy), as Rust's does.

### 4.79.0 -- 2026-10-06

§ Grant revocation order (B-8) step 3: `GrantStore.revoke`
decides whether it wrote from its conditional update's affected-row count, not from a count taken before the
write, so two revokes of one grant in flight together write one audit entry (both ports). Swift PostgreSQL now
reports that count (PERSISTENCEKIT_SPEC 1.37.0).

### 4.78.0 -- 2026-10-06

§ Grant revocation order (B-8): a revoke counts the id, drops the
scope key, writes `revoked_at` where it is NULL (the first instant stands; a second revoke writes no audit
entry), and only then reads the grant for the audit entry, best-effort; an unreadable grant is audited with the
custody token `unreadable`. I-9 "Rust
failures" names the existence count in place of the read-before-revoke.

### 4.77.2 -- 2026-10-06

Recall time convergence: a schema-opened
storage is a caller error. The Rust tournament window ends at `now`'s full millisecond; the consolidation sweep's
bound is whole-second by its seconds clock, stated.

### 4.77.1 -- 2026-10-06

Recall time convergence: the pass reads
the stored text through a storage not opened with the LocusKit schema and counts a refused text as unreadable
instead of failing the step; `GLKMigrationCatalog.convergeRecallTraceTimes` is withdrawn (its storage was
schema-opened). The Rust dreaming, governor and reward-mark windows write full-precision milliseconds.

### 4.77.0 -- 2026-10-06

§ Re-projection gains **Recall time convergence**: the
`mootx01 upgrade` pass, both ports, that rewrites whole-second `recall_trace.recalledAt` rows in the
millisecond form on SQLite. The Rust recall trace write and the consolidation and tournament windows format
milliseconds (LOCUSKIT_SPEC I-7).

### 4.76.0 -- 2026-10-06

I-9a: Swift PostgreSQL, like Rust, raises a storage error for a `revoked_at`
it cannot decode instead of reading NULL (live); the grant store rethrows it from `get`, `active` and
`expired`, so an unreadable revocation never widens access. Gate: `PostgreSQLStrictReadTests` (live);
`GrantStoreUnreadableValueTests` pins the rethrow.

### 4.75.0 -- 2026-10-06

I-9: the Rust grant writer
stores native millisecond timestamps as Swift does, so Rust grants issue and revoke on PostgreSQL; its
whole-second formatter is gone. Rust `revoke` refuses unreadable text (`InvalidRevocationTime`). Rust
grant-store and grant-audit failures report the new `GrantError::StorageFailure` instead of `GrantNotFound`.
I-9a: on Rust PostgreSQL an undecodable `revoked_at` raises instead of reading NULL (live). Gate:
`grant_store_postgres_live`, run live.

### 4.74.1 -- 2026-10-06

§ Exclusion reasons,
across ports: the typed revision no longer versions the reason grammar (the readers-first
rule), and what the exchange tests drive. § Estate format 1.16, typed fact identity: the
pass marks complete retired results only and a dangling current pointer is not current;
retired attempt records shift rejected and bounded-partial Rust sources in coverage; a
provider-upgrade fact selection is current only as the source's legacy or typed key,
both ports; Rust peers on mixed builds; installed qualification receiver contracts.

### 4.74.0 -- 2026-10-06

§ Exclusion reasons, across
ports: the typed fact work key's revision is `fact-catalog-v1:<digest>:partial-facts-v1`
in both ports (Rust changes); the whole-source qualification work key's revision is the
SHA-256 of a canonical JSON array of its twelve identity parts in both ports, pinned by
the shared fixture `P14-qualification-work-key.json`; a configured receiver in either
port accepts the other's typed fact result end to end. § Estate format 1.16: Rust
`mootx01 upgrade` re-derives the typed fact results filed under the retired Rust
revision (`rederive_retired_typed_fact_results`), complete results only. The typed
revision no longer versions the reason grammar; a new reason form ships with readers in
both ports first or bumps the revision. Rust peers on mixed builds, installed
qualification receiver contracts and retired attempt records are stated. A selected
provider-upgrade fact work key is current only as the source's legacy or typed key
now, in both ports. The extraction recipe identity still
differs by port (ruling requested).

### 4.73.1 -- 2026-10-06

§ Transferred derivations: a
dangling cited pointer (its result row gone) waits, like no pointer; another task's
artifacts are `invalid` (`artifact_contract_rejected`), not refused; the reads an
accepted row costs on each lap and the dispositions it reports instead of
`retained`; the lap latency of a fact result that sorts before its receipt; the
Rust upgrade step's coordinator open and its drawer scan.

### 4.73.0 -- 2026-10-06

§ Transferred
derivations states the acceptance cursor's lap and the bound on a waiting row: one
check per lap, at most `limit` rows per pass, no expiry. The earlier statement that "refusals
are permanent" was wrong: the cursor already lapped. A fact result whose cited
qualification receipt is not accepted yet waits instead of refusing, in both ports.
A pointer naming another source revision refuses. `mootx01 upgrade`'s derivation step
rewinds the cursor to the first row through the new public
`rewindDerivationAcceptance` / `rewind_derivation_acceptance`. The unreachable
qualification arm of `validateReceivedArtifact` / `validate_artifact` is deleted in
both ports, so any other task's artifacts are `invalid` (`artifact_contract_rejected`).

### 4.72.1 -- 2026-10-06

I-9a states that the revocation
read rule applies to values a backend hands back. SQLite refuses corrupt timestamp text with
its storage error, which grants nothing, and active-grant lists filter on `IS NULL`. Also: the Rust
recall-window bounds (consolidation recall-quiet window, end-of-day tournament window) are written with
PersistenceKit's `timestamp::format_iso8601_whole_seconds`. The coordinator's own calendar helper is gone.
The text is unchanged for 1970-9999. An instant before 1970, which the helper wrote as 1970, now prints its
own date. An instant past 9999 now clamps, with a warning.

### 4.72.0 -- 2026-10-06

Rust tunnel-ledger and recall-trace times
(review queue, endorse and object paths, recall trace) are written through PersistenceKit's
`timestamp::format_iso8601_whole_seconds`. The Rust `conversation_date` is
`timestamp::format_iso8601`. The text is unchanged for years 0001-9999. Out-of-range instants
now clamp.

### 4.71.0 -- 2026-10-06

New I-9a, the grant date reads
and the revocation read rule:
- Swift GrantStore reads text dates through PersistenceKit `ISO8601.date(from:)`. Its
  `ISO8601DateFormatter()` had no fraction option, so canonical millisecond text read as
  no date and a revocation in that form read as live.
- The Rust GrantStore reads through the now-public `persistence_kit::timestamp::parse_iso8601`.
  Its private 20/24-character parser is gone.
- In both ports, a `revoked_at` that does not read as a date reads as revoked at
  0001-01-01T00:00:00.000Z. Before this, Swift read it as live and Rust read empty text as live
  and failed the read on anything else.
- Rust fix: the `TypedValue::Timestamp` arms for `issued_at`, `revoked_at` and
  `decay_started_at` read epoch milliseconds as seconds. On SQLite and PostgreSQL, which return
  a timestamp column as milliseconds, `issued_at` was 1000 times too large, so expiry was
  computed tens of thousands of years out. They now divide by 1000.

### 4.70.1 -- 2026-10-06

§ Exclusion-reason grammar:
the across-ports bullet states that the shared fixture proves the proof check, not
exchange, and names both identity splits (typed policy revision, qualification
base key); multi-range scoped clauses are parse-only; a chunk receipt's scope
numbers are canonical in both ports; the fixture holds 44 cases.

### 4.70.0 -- 2026-10-06

§ Transferred derivations, new block Exclusion-reason grammar: one grammar with an
ABNF definition (v2 whole and scoped clauses, the read-only v1 subset, the routing
form) in both writers, receivers and coverage checks; stored v1 reasons read as
current; Swift writes v2 whole clauses and accepts chunk qualifications and template
selections; coverage currency per clause kind; the shared parse and cross-port
fixtures; the typed policy-revision split recorded as open. The 4.68.0 (2026-10-05) text and
4.69.0 (2026-10-05) activation paragraphs name the grammar and the new activation refusals
(lattice `catalogId`, `policyRevision`; Rust `templateCatalogId`).

### 4.48.0 -- 2026-10-06

Drain cost, both ports: the container-centroid fold of freshly encoded sources (a new capture, a span-encode batch, a Corpus on-encoded batch) reads only the lane checkpoints it can touch, by key through QueueKit's `payloadsByID` (each ancestor container x each lane of each selected source), not every lane checkpoint in the estate on every batch. Folds that may find a source in a container its current ancestry no longer names (a moved or re-parented drawer, a content rewrite), removals and rebuilds still read the whole lane stream. The published containers, checkpoints, withheld and retired counts are identical either way. The fact-extraction work status counts the owed sources from the debt aggregate when no preferred-worker context decides per source, and reads the checkpointed sources in one batched read.

### 4.47.0 -- 2026-10-06

Drain cost (§ DUTY_LIFECYCLE, § Room topics), both ports: the room-topics and wing-lexicon duties settle their census count scope by scope instead of recounting every room or wing after each batch; a refused room-topic build pays nothing, stays owed, and is set aside until the next fresh count, so the settle loop ends and the owed rooms after it are built; each build reads its cohort once and its still-current checks compare the admitted membership. The attached content source resolves a batch of ids with one indexed drawer read per chunk, and the corpus whole-content re-embed reads each batch through it.

### 4.46.0 -- 2026-10-06

Import derived-signal tail (§ Import derived-signal tail), both ports: the wing LSA cohort is the indexed wing read the lexicon uses, not a walk of every active drawer per wing (four walks per wing became four indexed wing reads, and the tail hands the build the cohort it already read); the tail applies the duty's 3-to-4,096 lexicon guard and reports a larger wing owed as `budgetExceeded`; an LSA refusal or any per-wing build failure is reported in the new `owedSignals` list with its cause and the tail continues; the topic pass visits only the touched wings' rooms and checks a room's size before reading source text. The wing lexicon observer folds once per source transaction (Rust: once per capture batch) and per wing, through CorpusKit `foldMutations`.

### 4.69.1 -- 2026-10-05

`fdc-score.v2`'s number form
states the tie rule (even last digit) and the fixture holds four ties (27 values).
Rust reads absent fact bitmaps as 0 and reserved assertion raws as asserted, as
Swift does. An invalid accepted score includes one that fails a raised threshold
without a policy-revision bump (stated).

### 4.69.0 -- 2026-10-05

§ Transferred derivations, new block: an accepted lattice score whose artifact
fails validation is re-scored and replaced (`commitReplacingInvalid`); both ports
write and accept only `fdc-score.v2`, Rust in Swift's number form (shared number
fixture); recipe and profile ids are refused at activation; Rust refuses a received
fact missing a required key; the LocusKit query proof matches the receiver's. The
4.68.0 (2026-10-05) fdc-score Open lines are closed.

### 4.68.3 -- 2026-10-05

The v1 qualification-proof rule is
stated apart from the byte-comparison list. No behaviour change.

### 4.68.2 -- 2026-10-05

Swift's v1 qualification proof applies
Rust's three remaining checks on the cited qualification. The float-encoding split
is stated in full, and a doubled Open line is merged.

### 4.68.1 -- 2026-10-05

Corrections to § Text and number fields:

- The `qualified-exclusions-v1:` reason is parsed on bytes in Swift, as in Rust.
- The `coveredRangesByShape` keys are refused unless ASCII at construction.
- A lattice source whose work key is not ASCII is deferred before scoring.
- The fdc-score Open line states the float-encoding split.

### 4.68.0 -- 2026-10-05

The 4.66.0 (2026-10-05) Open lines and the `fdc-score.v1` key fix. § Transferred derivations: text and number positions in
both receive scans, which refuse any other JSON kind, null included. Envelope
identifiers are refused unless ASCII at construction. `localDeviceId` and the
package-id sources are refused unless ASCII when they are set. Swift compares
received text as UTF-8 bytes. Rust's `fdc-score.v1` keys take Swift's spelling.
The 4.66.0 (2026-10-05) Open lines are ruled. One new Open line covers stored Rust score
artifacts.

### 4.67.3 -- 2026-10-05

A capture batch's SSC
facts are one write per drawer after the batch commits, in both ports (no
shared block, so a failed drawer cannot abort the others' writes on
PostgreSQL).

### 4.67.2 -- 2026-10-05

§ Wing lexicon (capture batch): the SSC facts of
a capture batch are written after its source transaction commits, in both
ports; Rust no longer wraps the batch and the facts in one explicit bracket
(the Rust bracket API is gone, PERSISTENCEKIT_INTERFACE 3.0.0) and writes the
facts in one block. The 1.13→1.14 derivation-coordination marker block writes
through its own handle in both ports.

### 4.67.1 -- 2026-10-05

Wording only: the 4.64.1 sentence on
unbounded number literals now names the integer-position rule, and the integer bullet
states the Rust fact read in the present tense.

### 4.67.0 -- 2026-10-05

§ Transferred derivations,
Confusable keys, escapes, identifiers and integers: an integer position holds an
Int64 literal, with no leading zero, no `-0` and a value inside the Int64 range,
checked by the scan in both ports, because Rust's `serde_json::Value` fact read takes
`-0` and an out-of-range literal as no integer. Open lines added for text and real
fields in that read and for ASCII identifiers at write time.

### 4.66.1 -- 2026-10-05

C-1 states that a reopen on the same
Storage waits for a storage block still running from the closed generation.
No signature change.

### 4.66.0 -- 2026-10-05

§ Transferred
derivations and local acceptance, Confusable keys, escapes, identifiers and integers:
the two open splits of 4.64.0 [4.64.1] are closed, in both ports. A key holding U+212A,
U+037E or U+1FEF after unescaping is refused at any position. Every escape must be
valid, surrogates paired. Each integer field of a received type must hold an integer
literal, and each identifier field an ASCII string, from one list per port beside the
dictionary list. Rust needed the integer and escape rules too: it reads fact
integers from a `serde_json::Value` (a float was stored as 0), and serde_json skips
an unpaired surrogate in an ignored value. One open line remains: text fields
compared with `String ==` against bytes. The shared fixture
`P14-duplicate-key-artifacts.json` gains the cases.

### 4.65.2 -- 2026-10-05

§ Plan, fetch: the fetch sorts
each anchor's tunnels by filed time with ties by tunnel id in both ports, so two
tunnels filed in one instant have a defined discovery order; the graph rank's readers
name the result's lane ranks. Swift's Lane A score clamps the distance to 0…256, as
Rust's does.

### 4.65.1 -- 2026-10-05

§ Plan, fetch: the graph
lane ranks its admitted neighbours in discovery order in both ports, not in the frame's
order. Swift's frame-matched load returns rows sorted over a Set, which under
`byRoomAsc` without a wing or room filter is no defined order; discovery order is
defined under every ordering. Both ports read Lane B with the Shape's binary metric and
score it from the clamped distance. The order awaits a ruling (A/B).

### 4.65.0 -- 2026-10-05

Option A of DECISION_RECALL_FETCH_ROW_SET_LIMITS_2026-10-05, now accepted. § Plan, fetch: the
three per-port limits become one rule set. Swift merges Lane B into the Hamming list
by id at the higher score, as Rust does. Rust ranks only the graph neighbours the frame
admits, in the frame's order, as Swift's frame-matched neighbour load returns them;
the frame order is stated (discovery only feeds the caps). Swift's merged buffer is
sized to the lane lists, so no merge is dropped. § Recall settings: the buffer
capacity sentence follows. The shared fixture `recall_fetch_row_set_fixture.txt`
pins the row set with Lane B live and a tunnel to an excluded row.

### 4.64.1 -- 2026-10-05

Renumbered from 4.64.0 after the 2026-10-12 merge of the other development line, which also carried a 4.64.0.

§ Transferred
derivations and local acceptance, Dictionary keys and received text: both receivers
refuse a non-ASCII key at a declared dictionary position (envelope
`coverage.coveredRangesByShape`; `canonical-facts-v1` `canonicalValues` and
`canonicalValues.*.template_payload.fields`; the Rust `qualified-routing-v3:` body's
selections map and its `coveredRangesByShape`). Swift also refuses a leading byte-order
mark, a raw control byte other than tab, line feed and carriage return, and a comma
before `}` or `]`, which serde_json already refuses. Both ports refuse nesting
past 64 levels, and the scan's cost is linear. The lattice suggestion path's
`fdc-score.v1` reads go through the entry point. Two open splits are stated for a
ruling: the struct-position Kelvin gap, and Swift's acceptance of `1.0` / `1e2` for an
integer field and of a bad escape inside an unnamed value. The shared fixture `P14-duplicate-key-artifacts.json` gains the
cases.

### 4.63.2 -- 2026-10-05

Correction. § Recall settings
also claimed an unfiltered frame unchanged in each port; it now limits that
to the unfiltered fixture estates (every lane within its cut) and points to
§ Plan, fetch for the Rust capped row set on unfiltered recalls. § Plan,
fetch carries no version history. The 4.63.0 entry below is restored to its
text as released. No code change.

### 4.63.1 -- 2026-10-05

Correction. § Plan, fetch
and the 4.63.0 entry below claimed an unfiltered frame unchanged. That holds
in Swift and on the shared unfiltered fixtures (every lane within its cut);
in Rust the capped compute rows apply to every union-best recall in which a
lane lists more rows than its cut, unfiltered included. § Plan, fetch also
names the 4 × frontierK over-fetch as a limit of the filtered Hamming lane.
No code change.

### 4.63.0 -- 2026-10-05

Option A of DECISION_RECALL_FETCH_REMAINING_DIVERGENCES_2026-10-05, now accepted. § Plan,
fetch: the Swift Hamming list drops the frame-excluded rows from the lane
admissibility load before its frontierK cut, as Rust's does; Rust's compute
rows (`sorted_ids`) are the capped lane lists' ids, as Swift's merged buffer
holds, so a row beyond a lane's cut is no pool candidate in either port. The
pool load, the withheld count and an unfiltered frame are unchanged. The
remaining per-port limits (buffer capacity, Lane B duplicates, graph ranks)
are stated. § Recall settings names the new shared fixture
`recall_fetch_hamming_filtered_fixture.txt`.

### 4.62.0 -- 2026-10-05

§ Transferred derivations
and local acceptance: both receivers refuse received derivation bytes in which a key
repeats in any object. This covers envelopes, artifacts and the bodies inside a
received `coverage.reason`. Keys are compared as exact scalars after unescaping.
The shared fixture is `P14-duplicate-key-artifacts.json`.

### 4.61.0 -- 2026-10-05

§ Capture-time
wing lexicon fold: a capture batch is one source transaction in both ports, in
input order and all-or-nothing, so a mixed batch folds each wing once. The
two-transaction statement is gone.

### 4.60.0 -- 2026-10-05

§ Transferred derivations,
Fact-result `filedAt`: the fact-result wire form is reference-date seconds in both
ports, and both receivers compare `filedAt` in the strict row check. The Swift
exclusion and the "Rust only" wording are gone. Digest effect: from this change
on, Swift stages fact artifacts in reference-date seconds, so a Swift fact
artifact's digest, and with it the result ID, changes once. Existing results keep
their digests. The first same-recipe run after the change stages a new result
rather than a replay, once. A Swift result staged before the change carries
milliseconds since 1970: a receiver that has not yet accepted it refuses it, as
Rust receivers already did, until the producer publishes again. Rust artifacts are
unchanged.

### 4.59.0 -- 2026-10-05

§ Capture-time wing lexicon fold: a capture
batch is at most two source transactions (fresh, then superseding) in both
ports, so imports and superseding re-imports fold each wing once per
transaction; the Rust per-drawer ruling is resolved.

### 4.58.1 -- 2026-10-05

§ Capture-time wing lexicon fold: the
Rust per-drawer import path links the open ruling.

### 4.58.0 -- 2026-10-05

Both ports. § Capture-time wing lexicon fold:
the observer collects one change per affected wing per row and folds each wing
once at the source transaction's finish, in sorted wing order, through CorpusKit
`foldMutations` / `fold_mutations`.

### 4.57.0 -- 2026-10-05

Both ports. § FACT_EXTRACTION_DUTY: the minted fact id is a
fallback; the adapter inherits the id of a stored fact naming the same claim
before keying canonical values or digesting the artifact, so a recipe
switch refreshes the fact in place and a same-recipe replay is retained. Typed
canonical values move from the acceptance callback into the publication context.
Inheritance is limited to rows bound to the same work key; legacy unbound rows
are not matched. § Transferred derivations: a transferred fact's scalar offsets,
schema and extractor are checked against the source and the result's package;
the receiver's row check accepts a withdrawn row and a row awaiting this device's
refresh (marker or binding naming another result of the same work key), masks
operational bits 14 and 15 in the strict comparison, compares the same columns in
both ports except `filedAt` (Rust only: the artifact units differ by port), and commits fact results through LocusKit `refreshTransferredFacts` /
`refresh_transferred_facts`. `acceptTransferredDerivation` /
`accept_transferred_derivation` take `now` (GLK INTERFACE 4.52.0).

### 4.56.1 -- 2026-10-05

Wording: the question's `withheldBySensitivity` is 0 when neither the lane admissibility load nor the
pool load returned. No contract change.

### 4.56.0 -- 2026-10-05

Correction to 4.55.0 (2026-10-05): the Swift admissibility load reads every lane's uncut ids
(Rust's pool id set) in one `.structured` load, and its withheld count is the question's
`withheldBySensitivity` (each id once), so a lexical match the frame withholds is counted as Rust counts
it; the read count is `laneAdmissibilityLoads` and the failed-load stage `admissibility.getDrawers`
(4.55.0's `lexical.getDrawers` never shipped). The Rust stage map states that a failed Rust pool load
drops every non-locus row while a failed Swift admissibility load loses only the lexical order. § Recall
settings limits the cross-port claim to the lexical rank and cut; the Hamming cut and Rust's uncut
compute rows are open in DECISION_RECALL_FETCH_REMAINING_DIVERGENCES_2026-10-05.

### 4.55.0 -- 2026-10-05

The lexical lane is ranked after the frame's admissibility in both ports (decision record DECISION_RECALL_FETCH_ADMISSIBILITY_ORDER_2026-10-04 accepted, option A): the Swift
fetch loads the depth-1000 lexical ids through the frame (`.structured`) before the tie-break, the rank
and the BM25 cut, as Rust does in its pool load, so a frame-excluded row, or a lexical hit with no
drawer, holds no lexical rank and no place in the cut; the tunnel anchors stay the list before the
filter. A failed load filters nothing and records the new Swift stage `lexical.getDrawers`. The
read-count contract gains one lexical admissibility load (Swift). § Plan, fetch; § Recall settings; the
degraded-stage table and the Rust stage map. Pinned by the shared fixture
`Tests/Conformance/recall_fetch_filtered_frame_fixture.txt` and an unfiltered transcript per port
recorded before the change.

### 4.54.0 -- 2026-10-05

Fact extraction status names why sources are blocked: `blockedReason`, the first blocked-provider
source's recorded reason (for a model a compile the Neural Engine refused, `finder member:
engineRefused`; the source retries after 300 s), appended to `detail`. Both ports.

### 4.53.0 -- 2026-10-04

Recall settings: the filtered-frame difference in the pool stated; a set refuses a settings file the reader refuses and leaves it unchanged; `persistedRecallSettings` / `persisted_recall_settings`; the serve host names the settings directory and the aria-mcp dev server installs none; strict transcript keeps the profile limits in both ports.

### 4.52.0 -- 2026-10-04

Recall settings: the server settings `recall.effort` (low, medium, high, ultra) and `recall.candidate_pick` (score, legacy) in the settings `config.json`, held by the kit and the coordinator and read once per recall. The effort sets the cross stage's pool / head / spans (low is the profile's 50 / 30 / 3) and the BM25 list cap (`max(frontierK, 64/128/256/512)`, in the fetch key); a manifest key replaces a level's value. The pick orders the cross pool by raw score (the default) or by best lane rank (`legacy`, today's order). The Rust legacy pick reads the span lane and the depth-1000 lexical rank, as Swift does on an unfiltered frame (under a frame that excludes lexical hits the two fetches still rank differently, § Recall settings). The stage report records the level and the pick. § Cross column, step 5.95 rewritten; new § Recall settings.

### 4.51.1 -- 2026-10-04

The active-recipe tier sits below completeness in both directions (a held partial result of the active recipe no longer keeps out an equal-rank complete result; both ports, with a test each); § Common identities and local acceptance states that rank is the only tier that converges devices on different recipes and that no product step writes `qualified-workers.json` yet; the 4.50.3 entry names its own section.

### 4.51.0 -- 2026-10-04

Result acceptance: the active recipe breaks equal-rank ties, below rank and completeness and above partial coverage and the lower result ID, keyed on `providerRecipeID`. The drain and the receiver apply it alike; with an active recipe set, a same-content replay of the same recipe is retained without writing. `DerivationAcceptancePolicy` gains `activeProviderRecipeID` / `active_provider_recipe_id`. Without an active recipe the 4.38.2 order is unchanged. § Common identities and local acceptance, § Transferred derivations and local acceptance.

### 4.50.3 -- 2026-10-04

Conversation date parity: the Rust port writes a fact source's `conversation_date` in the Swift form, with a millisecond fraction (`2025-04-07T18:20:00.000Z`, not `2025-04-07T18:20:00Z`). The shared whole-second `iso8601_from_millis` is unchanged; the fact path has its own helper. § Conversation date (4.50.3), beside § Fact extraction batch prefetch.

### 4.50.2 -- 2026-10-03

The in-memory settings rule stated for both ports; the admission ledger is charged before a program loads.

### 4.50.1 -- 2026-10-03

`serve --in-memory` reads the encoder settings from the active record's settings directory in both ports; every Rust opening constructor that serves an estate installs the admission ledger, and the Rust factories charge it before the model loads, as Swift does.

### 4.50.0 -- 2026-10-03

Encoder compute units per lane, both ports: §
Encoder compute units and lanes. The estate settings `config.json`
`encoder.compute_unit` (recall lane) and `encoder.bulk_compute_unit` (bulk
lanes), `neural-engine` | `gpu` | `cpu`, both `neural-engine` by default,
read through the well-formed check with named refusals and installed before
the open; the bulk lanes share the recall encoder while the units match and
otherwise hold their own, released when the span-encode queue empties or
the fact-vector pass ends (the bulk cross scorer at close); `EncoderPlacementReport` gains `lane` and
`requestedUnit` / `requested_unit`, one report per kind and lane, and the
serve line names the lane and the requested unit. § Estate preferences
notes the units are not `EstatePreferenceKey` cases. § Drain lane
`facts.vectors`: the detail names the bulk lane's unit in both ports.

### 4.49.0 -- 2026-10-03

- Fact review (both ports): `storedFactConfidenceFloor(for:)` /
  `stored_fact_confidence_floor` answer nil while the floor key is absent; the extraction batch then cuts at the
  active extractor's `defaultConfidenceFloor` / `default_confidence_floor` (a running judge package's `default_cut`)
  before the default 0. The judge switch defaults from the judge package manifest's `default_switch`.

### 4.48.0 -- 2026-10-03

- Fact review: the judge switch beside the floor: the judge stage runs only when
  `fact_extraction.judge` is `on` (default `off`) and a judge package is installed; with it off every candidate keeps
  0.5 and the floor cuts that. `mootx01 status` shows each stage switch beside the floor.

### 4.47.1 -- 2026-10-03

- The cancellation paragraph states each port's points exactly (a Rust source already extracting finishes).

### 4.47.0 -- 2026-10-03

- Fact extraction batch cancellation: Rust `FactBatchCancellation` on `FactExtractionBatchWork`, checked where Swift
  checks its task's cancellation; `GeniusLocusKitError::Cancelled`.
- A fact extractor recipe switch marks the fact-extraction census stale, so the reopened sources are queued (found by the
  acceptance harness, both ports).
- `factExtractionSourceStatus` / `fact_extraction_source_status`.

### 4.46.0 -- 2026-10-02

Combines the entries of two development lines (one to 4.45.0, the other to 4.44.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 4.45.0 -- 2026-10-02

- The subject-backfill sweep cuts an over-length producer answer at its last word boundary within 120 characters,
  both ports (§ Subject length). The Apple subject rider asks once more with the limit stated, and no
  longer refuses a drawer for length; a model that gave text never leaves the subject empty.

### 4.44.0 -- 2026-10-02

- The fact extraction batch prefetches a stage-ordered extractor's requests before its loop (§ Fact extraction
  batch prefetch).
- The stored derivation outcome spelling is stated, and the rank backfill's upgrade step rewrites camelCase
  outcomes (`DerivationOutcomeSpellingBackfill` / `normalize_derivation_outcome_spellings`).
- The Apple subject rider re-asks an over-length subject with its length at most twice, then refuses the drawer
  (`SubjectProducerError.refused`), so dense technical drawers no longer stay subject debt for ever; on macOS 27 its
  `LanguageModelError` refusals mark the drawer as `GenerationError`'s do on macOS 26.
- The subject-backfill duty census counts the sweep's own debt (the producer's regeneration tiers, less the drawers
  it refused), both ports; it counted every NULL subject, so a refused drawer stayed owed and the drain stopped on
  it.

### 4.43.3 -- 2026-10-02

Wording: the canonical payload convergence runs before template-fact re-projection
with the upgrade's model package install between them (INSTALLER_INTERFACE § Model
packages); no contract change.

### 4.45.0 -- 2026-10-02

- Cross-encoder column: when the column is scored for a formula that reads it and the call carries no rerank directive, the slice takes the manifest `cross_encoder_pool` / `cross_encoder_head` (clamped to the ceiling) instead of the packaged profile's 50 / 30; the directive path is unchanged and the strict transcript recipe keeps its frozen limits. Both ports (`RecallDirector.recallUnionBest`, `coordinator.rs recall_union_best`). Measured need: the MemBench deepening passes of 2026-10-02, where the formula at the profile head recovered 2,153 of 12,681 misses against the routed stage's 41, and the formula's depth could not be raised.

### 4.43.2 -- 2026-10-01

Restore candidates count publications only. The duty's attempt
records are skipped, however many share the work key, so an older unranked
publication behind more than 64 of them is still restored. Both ports.

### 4.43.1 -- 2026-10-01

Both ports.
- Fact coverage reads an accepted partial publication as partial before the
  attempt records; a chunk that finished inference leaves a partial attempt
  record.
- Restore candidates (`restoreCandidates` / `restore_candidates`) list the
  ranked results, then the unranked ones, with the filter, order and limit in
  the storage query. A candidate whose acceptance fails is passed over in both
  ports. The restore at arrival runs after the arriving result validates.
- The failed-discard retry tries every record on every run.
- Correction to 4.43.0: a filtered-negative chunk writes no attempt record, and
  a chunk that finished inference writes a partial one.

### 4.43.0 -- 2026-10-01

Both ports.
- Fact coverage reads the accepted result, then the duty's attempt records
  only; every chunk writes one, the publishing chunk included.
- A failed discard is recorded in the duty's local stream
  `fact-extraction-undiscarded` and retried at the start of the next duty run
  under the same keep rules.
- Estate format 1.16: `derivation_results.quality_rank`, the device's own
  acceptance rank, excluded from sync, with the 1.15 → 1.16 capsule and the
  `mootx01 upgrade` rank backfill step (after vector reclaim, before canonical
  payload convergence).
- The receiver restores its best surviving result when an accepted result is
  gone, on arrival and in a bounded pointer scan; `DerivationReceiverReport`
  gains `restored`.
- The Swift receiver compares the stored template payload whole, as the Rust
  receiver does.

### 4.42.0 -- 2026-10-01

Combines the entries of two development lines (one to 4.41.0, the other to 4.39.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 4.41.0: 2026-10-01

§ Re-projection. Re-projection reads stored
payloads through the shared decoder and identity check, so it never rewrites a
row readers skip, including one whose columns disagree with its payload. The
convergence's "no read fails" statement now names the rows present at the
pass.

### 4.40.0: 2026-10-01

§ Re-projection, Canonical payload convergence. The
pass and the readers decide on the same rows. An earlier-format row is
rewritten only when it converts and its identity columns match; every other
row is counted unreadable and readers skip it, so no row makes a read fail
after the upgrade. Paging is by offset, so rows with non-text ids no longer
stall it.

### 4.39.0: 2026-10-01

§ Re-projection gains **Canonical payload convergence**: the
`mootx01 upgrade` pass that rewrites earlier Rust-format canonical payloads to
the shared format, directly before re-projection, with its report. The Rust
derivation receiver compares a stored canonical value with the artifact's value
converted as the publisher stores it (Swift already compared field by field). A
Rust-format stored row raises the typed upgrade error in both receivers.

### 4.38.2: 2026-10-01

Result acceptance: the equal-rank tie-break is stated as the code and both
ports' tests fix it, the lower result ID wins (no behaviour change).

### 4.38.1: 2026-10-01

Changelog correction to 4.38.0 (body unchanged): the removed staged results are
those of attempts no acceptance pointer or filed fact names, as § Local fact
publication during inference states.

### 4.38.0: 2026-10-01

§ Local fact publication during inference, both ports: the staged
result of every publication attempt that is not accepted, including one that
loses the selection, is removed; an acceptance pointer whose result row is gone
(a discard or retraction that reached this device by sync) selects nothing and is
replaced by the next result for that work.

### 4.37.0: 2026-10-01

§ Local fact publication during inference, both ports: a
publication attempt that does not publish leaves no unaccepted staged result;
every byte-zero restart in the duty goes through one helper that keeps the lease
(and, for the same work, the partial-pass bound, backoff, first-owed time and
refusal count); the partial-pass deferral precedes the upgrade and
filtered-negative steps in both ports.

### 4.36.0: 2026-10-01

§ Local fact publication during inference, both ports: the access
pin restart also keeps the source's first-owed time.

### 4.35.0: 2026-10-01

§ Local fact publication during inference, both ports: the access
pin covers any checkpoint holding inference output (including a typed
partial-pass retry's kept candidates and coverage); a held checkpoint with no
pin restarts; the restart keeps the backoff and the lease.

### 4.34.0: 2026-10-01

§ Local fact publication during inference, both ports: inference
that spans runs is pinned to the access policy it began under and restarts at
byte zero when a later run reads another access half or provenance; a
successful publication clears the refusal count.

### 4.33.0: 2026-10-01

§ Local fact publication during inference (rulings),
both ports: a refused publication is a per-source outcome
(`refusedSources` / `refused_sources`, reason
`source_changed_during_extraction`, debt kept, inference re-run on the next run,
repeated refusals backed off) and never ends the duty batch. A state change
during inference re-stages the artifact from a re-read of the source that may
differ from the inference snapshot only in the state field, so the artifact
matches the stored rows bit for bit and transfers; a re-read with other changes
is refused or skipped.

### 4.32.0: 2026-10-01

§ Local fact publication during inference: the Swift acceptance
guard now matches Rust. Both closures refuse a publication when the source's
adjective bitmap outside the state field, or its provenance, changed since
inference (a trust re-grade, a sensitivity raise, a confirmation); a state
change inside the active cluster still publishes. Swift now stages the facts
normalized to the source's access policy and provenance, as Rust does, so the
artifact records the policy the guard protects. The port divergence recorded
in 4.27.0 is closed. Security fix; the stricter rule wins.

### 4.31.0: 2026-10-01

Combines the entries of two development lines (one to 4.30.0, the other to 4.25.0). The two lines numbered some versions independently, so a version number can appear twice below.

§ Template fact projection and § FACT_VECTORS (Debt: kg-fact bit 14):
re-projection clears operational bit 14 on an active fact whose triple it
rewrites, so its stale span vectors are re-encoded; a rewrite that leaves the
triple unchanged, or a retired fact's rewrite, keeps the bit. Both ports.
`mootx01 upgrade` runs the re-projection last, after every step of the 1.1.x
line (dense pooling convergence, span encode, vector reclaim), so the bit-14
debt it leaves is paid by the next span-encode pass.

### 4.30.0: 2026-09-30

Added § Fact review (contract 2.0.0 C17): the estate fact confidence floor
(`fact_confidence_floor`, its accessors and text form), applied by the
extraction batch at store time; every extracted fact stored provisional
(operational bit 15); `acceptKGFact` / `declineKGFact` and
`factNotProvisional`.

### 4.29.0: 2026-09-30

§ Template fact projection: a converted payload takes the installed
library's digest, so the storage guard accepts it against the library whose
fields it now holds; a payload only re-projected keeps its digest, both ports.

### 4.28.0: 2026-09-30

§ Template fact projection: the re-projection first converts a stored
payload whose fields are v3 names to the installed library's v4 fields
(contract 2.0.0 C1b) and rewrites the converted payload with the triple;
`TemplateFactReprojectionReport` gains `converted`.

### 4.27.1: 2026-09-30

§ Local fact publication during inference names the bits the Rust
acceptance guard compares: the adjective bitmap above the state field
(sensitivity, exportability, trust, flag bits 24-27) and the provenance. No
contract change.

### 4.27.0: 2026-09-30

§ Local fact publication during inference: a source superseded or moved
inside the active cluster during inference still publishes, both ports (the
Rust acceptance closures had refused any bitmap change). The Rust guard's
additional refusal of an access re-grade is recorded as a port divergence.

### 4.26.0: 2026-09-30

I-3 records the incoming-edge read in both ports: Rust gains
`active_tunnels_to`, the twin of Swift `activeTunnels(in:to:)`, with the same
filter and ordering.

### 4.25.0: 2026-09-29

Added § Template fact projection (CONTRACT C15): the storage guard checks a
template value against the active extractor's template library, and
`reprojectTemplateFacts` / `reproject_template_facts` re-projects stored
template facts against the installed library, run by `mootx01 upgrade`. An
unsettled typed checkpoint staged under another template library restarts at
byte zero. Only facts whose derivation result is accepted in the estate are
re-projected; the rest are counted as awaiting acceptance.


### 4.44.0 -- 2026-10-02

Rust encoder placement reads the seam (RUST_ONNX_ENCODER_SPEC): with ONNX
Runtime the Rust build's encoders run on the Neural Engine on Apple
hardware and report `neural-engine`, the serve-start line and
`moot_estate_status.encoders` carrying it as the Swift port does; `cpu` is
what candle (the explicit test runtime) and a refused provider report.

### 4.43.0 -- 2026-10-02

Cross encoder at activation (Swift): wiring an
estate's substores loads the packaged cross encoder right after the span
encoder when the estate's provider is the encoder, so a binary's first
load of the asset (a Neural Engine compile of its shapes) and every warm
load (seconds) are paid at serve start and no search waits for them. The
slot is idempotent; a failed load is recorded and the rerank stage
degrades as before. The Rust port keeps its first-rerank load.

### 4.42.0 -- 2026-10-02

The estate status's memory, fact and subject counts are the store's COUNT queries (LOCUSKIT SPEC 3.27.0 § STATUS_COUNTS) through `countStatusDrawers(in:)` / `countStatusKGFacts(in:)`, both ports, so a status call reads no drawer row for its counts.

### 4.41.0 -- 2026-10-02

The drain status's `wing_lexicon`, `room_topics` and `lattice_score` lanes
read the duty queue's last census (§ DUTY_LIFECYCLE, "The status reads the
census"), both ports: a `moot_estate_status` on the membench-nofacts estate
(152,421 drawers) sat for twelve seconds in `wingLexiconOwedWings` loading
cohorts. Encoder placement, both ports (INTERFACE 4.38.0): one read of
where each encoder runs (`span` | `cross`; `neural-engine` | `gpu` | `cpu`
| `not-loaded`), printed by the serve as one stderr line per encoder and
carried by `moot_estate_status` as `encoders`; the Rust port reports `cpu`
for its candle encoders, its activation line gains ` on cpu`, and its lazy
cross-encoder load prints its own placement line.

### 4.40.0 -- 2026-10-01

The Neural Engine rule's reporting side (CORPUSKIT_SPEC 2.28.0 § 12.2),
Swift only. The `span_encode` and `facts.vectors` detail of a registered
encoder that reports its placement reads `model: <id> on <unit>`; the
encoder activation line names the unit (`unit <unit>`, and `activated <id>
on <unit>`), and the cross encoder's load line names it (`loaded <id>
(<backend>) on <unit>`, now at notice level). The bulk lanes re-attempt the
Neural Engine before they run: the span-encode duty and the fact-vector
pass call `SpanEncoder.reattemptEngine()`, an applied rerank calls
`PairScorer.reattemptEngine()` once before it scores. An encoder on the
engine, or one that reports no placement, is unchanged.

### 4.39.0 -- 2026-10-01

Bug (both ports, found by the first developer log written under 4.37.0): a rank-utility formula (`logAgreement`, `softOr`, `softAnd`) read a lane rank past the pool size as a negative utility, because a lane rank is the row's position in that lane's own list and the lexical list runs to depth 1000; `logAgreement` then scored the row NaN and the log line was not JSON. A rank past the pool size is now the worst utility, `0.5 / n`, in the Ranker and in the fit script's replay. The log prints `null` for any non-finite number. The ConvoMem replay rows for the three formulas are re-derived under the corrected rule.

### 4.38.0 -- 2026-10-01

Both ports (§ "Plan, fetch, compute, select"). The union-best recall is four stages: the plan (`RecallFetchPlan`: the request's technique and its needs table; every formula under the developer log), the fetch (`RecallFetched`: every read once; one batched engram read and one payload batch per dense signal replace the per-row vector and payload reads of the back-fill; the query is embedded once per dense signal for the lane and the back-fill; Swift reads the content of tied rows only and loads the pool once at the frame's hydration, the `.full` load carrying every body; Rust loads its uncapped pool once and no longer reloads the rows it rejected), the compute and the select. The Ranker takes the techniques and masks each by its proposal set (`rank(rows:context:techniques:select:)`, `everyFormulaScores(rows:context:techniques:)`); `RecallRankContext` / `RankContext` no longer carry the manifest and Shape tables (the techniques carry each formula's resolved parameters). The per-handle fetch cache (two records, 30 s, the recall mutation generation bumped by every write) lets a routed second call of one question reuse the first's reads. The manifest key `recall_formula_by_door` selects a formula per door (sixteen 4-bit nibbles; door indexes fixed). The developer log scores `weighted` with the ratings and pinned flags whatever formula is selected. Under a question the newest rows of the frame scan no longer shape the result (no `locus` rank, no matrix anchor, no tie key) in the Swift port, matching the Rust port and the 2026-09-28 ruling, and `withheldBySensitivity` counts the question's candidates when no scope is named. Returned rows are otherwise unchanged; the equivalence test (`RecallPlanEquivalenceTests`, `recall_plan_equivalence.rs`) pinned the planned path against the single-function path over three fixtures, every formula, two scorings, two hydration levels and the log on and off before that path was removed (Swift `recallUnionBestLegacy`; in Rust the union-best arms of `recall_scored_multi_lane`, which now serves Hybrid and CorpusOnly alone); over the same grid it now compares a call served from the fetch cache with a cold call, the logs byte for byte, beside the two-technique and read-count assertions.

### 4.37.0 -- 2026-10-01

Developer mode scores every formula on one retrieval (ADR-034, Bob 2026-09-30): with a log configured the Ranker scores the pool under every library formula with that formula's own resolved parameters and writes `formulaScores` and `formulaRanks` on every row and `formulas` in the query header, both ports byte-identical; the returned order is still the selected formula's. One developer-log pass per estate replaces one live pass per formula. Developer builds only.

### 4.36.0 -- 2026-09-30

The recall signal log file is named by the request's door (Bob, 2026-09-30): no door or `memory_search` writes the configured `signal_log` file; every other door (`recall_precise`, `recall_shaped`, `recall_temporal`, `recall_connected`, `recall_distilled`, `recall_scoped`, `memory_recall_transcript`, `synthesize`) writes the sibling `<door>-<basename>` in the same directory, both ports. One developer-mode pass that asks each question through the general door and through a routed recall door therefore yields one log per door. Developer builds only; no change to the row, the header or ranking.

### 4.35.0 -- 2026-09-29

Bug: the wing lexicon cohort (`wingLexiconCohort` / `wing_lexicon_cohort`) paged every live drawer of the estate once per wing and kept the wing's rows by name in memory, so the census `wingLexiconOwedWings` behind `moot_estate_status` and `moot_drain_status` cost wings × estate: on the ConvoMem wing estate (5,869 wings, 13,817 drawers) one status call ran for minutes and the benchmark harness's first call died on its deadline. Both ports now read the wing's own drawers in one indexed query (`Estate.drawersIn(wing:)`, LOCUSKIT INTERFACE 3.27.0), sort by id and keep one document past the budget, so the membership revision of an in-budget wing is the digest the walk produced and an over-budget wing still reads `budgetExceeded`. The room topics cohort (`roomTopicCohort` / `room_topic_cohort`) had the same walk once per room with a node lookup per drawer (9,387 rooms there); it now reads the room and its chests through `drawersIn(wing:room:)` / `drawers_in_wing_room` with the same ordering and budget rule.

### 4.34.0 -- 2026-09-29

Developer mode (Bob, 2026-09-29: the recall signal log is a developer instrument, absent from the shipped build). The log, its estate configuration, the Ranker's writer and the serve wiring compile only under the GeniusLocusKit package trait `Developer` (`MOOTX01_DEVELOPER`; on for the kit's own tests, named by the benchmark harness's product build, never by a shipping build) and the Rust feature `developer` (GeniusLocusKit, AriaMcpKit, the product crate). The log gains what the offline analysis needs without going back to the program: every scored recall leads with a QUERY HEADER line (`kind` query, `runId` from `config.json` `signal_log_run`, the harness's join key with its answer file; `query`, `formula`, `scoring`, `pool`, `denseFactor`, the resolved `parameters`, the resolved `budget` or null, the Shape `laneWeights`), and every row line ends with `magnitudes`: each column step 6 scales, as it stood before scaling (null on the hybrid and corpus-only rows, which step 6 never scales). With a log configured the unionBest lane scores the cross column for the WHOLE pool (bounded by the profile ceiling), so every logged row carries every signal; the span column already scored every row. Both ports byte-identical; the fit script skips the headers and keeps them by query.

### 4.33.0 -- 2026-09-29

The four rank-utility formulas of the formula research join the library in both ports: `logAgreement`, `softOr`, `softAnd` and `evidence`, over rank utilities `(N − rank + 0.5) / N` with the participating lanes as `w_<lane>` parameters, the `missing` rule, `p` for the power means, and the learned `e_<lane>_<bucket>` table of `evidence` carried by the manifest `recall_formula_params`. A row no participating lane ranked scores the floor of one lane at the worst utility. Whether a formula requests the cross column is now a function of its resolved parameters (`readsCross(parameters:)`); the unread `readsSpan` is gone. The fit script's replay of the four applies the same floor.

### 4.32.0 -- 2026-09-29

F06 (2026-09-29): the hybrid and corpus-only `.raw` merge ran outside the Ranker and the fused paths built an `rrf` context without reading the Shape or manifest formula. Both lanes now resolve the formula as unionBest does (the Shape's `formula`, else `recall_formula.<wing>` / `recall_formula`, else `RecallFormula.laneListDefault(for:)` / `lane_list_default`: `raw` for `.raw` scoring, `rrf` otherwise) with its parameter table, and every candidate goes through the Ranker (`fuseLaneLists(_:formula:parameters:...)` / the Rust hybrid rows). The `raw` formula on these lanes is the ordered list merge: a row's `final` is the score of the first list that holds it (lane priority: locus, BM25, vector; corpus-only starts at BM25) and the selector is that order, dedup by id, cut at `limit`; every other formula sorts by score descending with the content tie-break and drops a row only lanes at weight 0 listed. Returned hits are unchanged; the difference is that every scored recall now logs and no path scores on its own. A `rerankDirective` on these lanes still reports `laneUnsupported`.

### 4.31.0 -- 2026-09-29

F01 (2026-09-29): the default `weighted` formula read neither the span column nor the cross column, so after the span fusion into `bm25` retired (4.28.0) the semantic signal left the default score. `RecallWeights` gains `span` and `cross` slices (adaptive: base 0.2, +0.1 with query text, each divided by the seven-weight total so the seven existing weights and the MMR λ are unchanged; uniform 0.25), `RecallSignalBudget` gains the `span` and `cross` columns (summation order locus, bm25, vector, span, cross, fieldFit, matrix, graph, preference, agreement) with the keys `signal:span` and `signal:cross`, and the `weighted` formula adds `w_span × budget.span × span_norm + w_cross × budget.cross × cross_norm`, the raw columns min-max normalised over the pool inside the Ranker (per-lane keys `span`, `cross`). A column no row was scored for is ABSENT and its slice redistributes: the cross column on every recall that did not request it, the span column on an estate with no encoder. `weighted` uses the cross column when scored and never requests it (`readsCross` false). The starting slices are inputs to the formula research, not measured optima. The explainer's `score:` line is unchanged (the `span:` and `cross:` tokens already carry the raw values).

### 4.30.0 -- 2026-09-29

F07 (2026-09-29): the `fieldFit` column was computed once per query from the anchor's own field values and written to every candidate, so it could not separate them and only shifted the budget. It is now per candidate: for each bitmap field the anchor and the candidate both carry, the bits set in both are the shared field values, and the column is the sum over those cells of C[field, bit] = F / liveRowCount (`RecallMatrixScorer.fieldFit(queryCoords:candidateCoords:matrix:)` / `MatrixTier::field_fit`). A candidate sharing none of the anchor's values reads 0; one sharing all of them reads the anchor's mass. The anchor, the matrix-aware gate and the empty-store exclusion are unchanged. Each shared cell weighs its estate correlation; inverting that weight is a formula decision.

### 4.29.0 -- 2026-09-29

Three Ranker defects (2026-09-29; F02 / F09 / F05). F02: the unionBest lane handed the `rrf` formula an empty lane list, so a Shape or manifest naming `rrf` scored every row 0 and left the order to the MMR selector; the lane list is now every lane the rows carry a rank for (`laneRankKeys`: locus, graph, bm25, hamming, dense, span, cross), each at its Shape weight, both ports. F09: the signal log's `final` is the formula's score, so a replay of `raw`, `discriminative` or the unscored tail of `crossRerank` read another formula's output; the line now carries `raw`, the row's lane-max relevance (`buffer.final` after step 6), between `final` and `locus`, and the fit script reads it. F05: the Swift unionBest binary supplier read Hamming whatever the Shape's `binaryMetric`, while the Rust supplier and the hybrid and corpus-only lanes read the Shape's metric; the supplier and the step 5.85 back-fill now read the Shape's metric in both ports (a Jaccard match carries its exact similarity in `VectorMatch.score`, the back-fill computes EngramLib Jaccard similarity and writes `distance = round((1 − s) × 256)`). The HNSW graph serves cosine requests only (SYNAPSEKIT SPEC B-13d).

### 4.28.0 -- 2026-09-29

The Ranker (ruling 2026-09-29): one scoring site for every scored recall in both ports, a formula library selected by the Shape (`weighted`, `raw`, `discriminative`, `rrf`, `lexical`, `logBlend`, `rankConsensus`, `crossRerank`), formula selection from the Shape, then the manifest keys `recall_formula` / `recall_formula.<wing>` / `recall_formula_params`, then the scoring strategy. Every recall signal is an atomic column on every candidate row: the span encoder's cosine (step 5.9) and the pair classifier's logit (step 5.95) are columns fused into nothing, and `bm25`, `vector` and `dense` are back-filled for every row (step 5.85; CorpusKit `floatSimilarityPerSignal`). The span rerank reciprocal-rank fusion into `bm25` and the cross-encoder reciprocal-rank fusion are retired; the cross column is scored inside the unionBest lane over the union of the lanes' winners, and a directive of `apply` selects the `crossRerank` formula. The signal log is written by the Ranker on every scored recall and gains `formula`, `span`, `cross` and `ranks`.

### 4.27.0 -- 2026-09-29

The recall signal log: `config.json` `signal_log` names a file; the director appends one JSON line per scored candidate on every union-best matrix-aware recall, with the per-provider dense cosines kept beside the fused column. Off unless configured; never ranks.

### 4.26.0 -- 2026-09-29

Every derived signal a drain pays is visible and paid on an artifact: the drain status carries `retrain_basis`, `wing_lexicon`, `room_topics` and `lattice_score` lanes beside the encode lanes, and the `mootx01 drain` finisher settles the wing-lexicon (PPMI) and room-topics (NMF) duties after the anomaly sweep, having first reclaimed any duty job a dead process left claimed. A checkpoint's job-table key is stream-qualified in both ports (QUEUEKIT SPEC 1.12.0), so two streams sharing a checkpoint id no longer collide.

### 4.25.0 -- 2026-09-28

Combines the event-time line's entries (to 4.24.0) with the derived-signals line's entries (to 4.24.3). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 4.24.0 -- 2026-09-28

- Time leaves ranking (ruling 2026-09-28). With query text or a near vector
  and a corpus registered, the locus lane supplies no candidates and casts
  no vote (`RecallWeights.adaptive` sets locus to 0); the graph lane
  anchors on the lexical head instead of the locus slice; the matrix
  `temporal` column is read for explanation and no longer scored (the
  co-occurrence column carries the matrix budget). Without a question the
  locus lane is the browse order, by event time. `stableLocusRankList` /
  `stable_locus_rank_rows` order by event time, then content. A question
  that no lane can judge answers empty rather than with the newest rows.
  Both ports; gate tests `aQuestionDrawsNoCandidatesFromTheLocusLane` and
  `f4_union_best_matrix_aware_dense_column_consumed`. Two consequences the
  gates pin: the locus lane is not in the `signalAgreement` denominator
  under a question (only lanes that supplied candidates vote), and a set
  of identical rows that tie on every lane is an unresolved tie
  (`tie.nonDeterminate`, the determinate prefix returned) rather than an
  order by saved time. Hybrid `.raw` under a question is the lexical list
  in its own order with the BM25 score as every final (the locus list it
  merged first is empty); without a question it is the locus order with
  the ramp, as before. The Rust hybrid presentation sort closes an exact
  (score, subject) tie by content then id, the Swift `rrfFuseN` rule, so a
  first-by-one-lane, second-by-the-other pair orders the same in both ports
  and across runs.

### 4.23.0 -- 2026-09-28

§ FACT_VECTORS: `memoriesForFacts(_:factIDs:limit:)` / `memories_for_facts`,
the batch form of `memoriesForFact`: one drawer recall and one span read per
call, every requested fact scored in one pass, per fact exactly the single
read's matches, order and ties. `memoriesForFact` delegates with one id. The
scoped recall's fact-match stage made one full drawer scan per seed fact (up
to 20 per call), which overran response timeouts on a 152k-drawer estate; it
now makes one. Both ports; pinned against the single read on the
memories_for_fact fixture.

### 4.22.0 -- 2026-09-28

One encoder, no substitute (ruling 2026-09-28). An estate whose
`encoder_models` registry holds no active row, or whose record cannot be
read, has its encoder lane off: no encoder registered, no model requested,
nothing encoded under any model id, the debt stays owed, one lane-off log
line per handle per open. The floor-model fallback
(`activeEncoderModelSpec` / `active_encoder_model_spec`) is removed; the
strict record read replaces it. Seeding stays at a writable open only; the
span-encode duty and fact-vector pass retries never seed. The `span_encode`
and `facts.vectors` drain detail adds `encoder off: no active encoder
recorded` and `encoder off: active encoder record unreadable`. Both ports.

### 4.21.0 -- 2026-09-28

§ FACT_VECTORS: a kg-fact is carried as two span-store vectors (subject
half, body half) under the active span encoder, with kg-fact bit 14 as its
debt: paid inline by `captureKGFact` when an encoder is registered, else by
the span-encode duty's fact batch (read after a per-estate cursor, so a
failing fact cannot starve the rest) and by the fact pass that ends
`reindexMissing` and every import tail (paged under the coordinator lock in
the Rust reindex driver); deleted by `retireKGFact` and by the duty's
retired-fact sweep (read after its own per-estate cursor, so a holder whose
delete keeps failing cannot starve the rest), every retire setting the bit
so no retired fact keeps rows, and every write re-reading the fact so a
retire racing it leaves no rows; re-owed on encoder activation and on arrival
of an active row by sync, swept on arrival of a retired one. The import-tail
fact passes report as derived rebuilds, and the early-exit pass is kept per
estate so it can be awaited or joined and is dropped on close; a pass that
outlives a close writes nothing further (Swift checks for cancellation before
each fact's row write, on the batch and the per-fact encode alike) and never
walks a reopened estate's debt; every derived-rebuild span closes with the
token its open returned, carrying the estate's span generation, so a close
from before an estate close is ignored after a reopen (each open assigns a
fresh generation, and a span opened on a closed handle opens nothing), and the
depth saturates at 0, both ports. The duty's owed-fact cursor moves only past
the facts its batch attempted, so a cancelled batch skips none, and a batch
the estate closed under writes no cursor for the reopened estate. In Swift the
encode's three writes per fact (row write, bit 14 write, post-write reclaim)
are fenced to the open that started the batch, so a close during the encode
leaves the reopened estate's debt owed. The retired-fact sweep itself is not
fenced. A close during it leaves no sweep cursor and starts no encode, but the
holders on that sweep page go on through the handle, and close suspends between
clearing the estate registry and the encoder lanes. So a holder may end up with
its rows deleted or kept, and its bit 14 cleared or still set. Every
interleaving of close and reopen with the sweep is harmless. A holder's rows are
only ever deleted because the fact is retired. `deleteFactVectors` clears bit 14
only after deleting rows under every lane the estate's encoder registry or the
registered encoder names, and it throws, leaving the bit set, when that registry
cannot be read or no lane is named; a close that has dropped the estate's
storage makes that read throw, so no holder loses its bit while it keeps rows
under a lane the registry or the registered encoder names. Rows written under a
model that neither names are outside every lane read and are not covered: the
delete neither removes them nor keeps the bit for them. A holder left with bit 14 set is retried by the next open's sweep,
which deletes whatever rows remain and clears the bit (the Rust batch runs under the
coordinator borrow, which a close cannot interleave). New drain lane `facts.vectors`, named by the recall signal id,
and its stage switch `signal:facts` in the `signal:*` key family (read by no
stage until the recall signal registry is built). Five reads: `factsNearest`,
`factsMatchingText` (read-time BM25, no FTS), `memoriesForFact`,
`factsForMemory`, `factsLikeFact`, with the exact scoring and ordering both
ports share, pinned by five cross-port fixtures. Both ports (Rust names
`facts_nearest`, `facts_matching_text`, `memories_for_fact`,
`facts_for_memory`, `facts_like_fact`).

### 4.24.3 -- 2026-09-28

Combines the entries of two development lines (one to 4.20.0, the other to 4.24.2). The two lines numbered some versions independently, so a version number can appear twice below.

### 4.20.0 -- 2026-09-27

Scope-first lexical read under an identity scope, both ports: a frame naming
an `idIn` / `IdIn` set is a scope like a wing, so the unionBest lexical lane
ranks the scope's own rows through the CorpusKit scoped read and every other
lane's candidates outside the set drop at the frame-filtered pool load. This
is the engine half of `moot_recall_scoped`. Gate:
`IdScopedLexicalLaneTests.swift` / `rust/tests/id_scoped_lexical_lane.rs`.

### 4.24.2: 2026-09-28

Removed `rebuildScopedLSA` / `rebuild_scoped_lsa`, which had no callers in either port; `rebuildDerivedSignals` / `rebuild_derived_signals` rebuilds every derived signal including the scoped LSA bases.

### 4.24.1: 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 4.24.0: 2026-09-28

ADR-037 template mask: estate format 1.15 with the 1.14 → 1.15
`TemplateMaskMigration` capsule and the frozen 1.14 composite, the activation
check and record of template bits (`templateLibraryRefused`), and the
workflow's template mask on stored facts, both ports.

### 4.23.0: 2026-09-26

Combine the implemented signal, fact, filing, receiver and worker contracts with the other development line's rebuild visibility and serve-transport/retrain ownership. Preserve both independently numbered 4.18.0 records below.

### 4.22.0 — 2026-09-23

Room topic, fact consumer, acceptance/transport and worker/resource control contracts with explicit qualification limits.

### 4.19.0 -- 2026-09-25

Who asks for the retrain: import tails encode and return; the resident queues
the retrain-basis duty, a stdio serve leaves it to `mootx01 drain` (which asks
`basisRetrainOwed`) or `moot_reindex`. `ServeTransport` declared by the host,
both ports.

### 4.18.0: parallel branch records

This version number was used independently on the two branches.

**One line (2026-09-22):**

Define estate RI FP32 independent selection, bounded coverage reporting and pre-cap source admission.

**Other line (2026-09-25):**

Rebuild visibility, both ports: the basis retrain opens the derived-rebuild
span for its length on Rust as it always did on Swift (the NeuronKit theta and
growth-probe paths bracket their lock-released retrain the same way), reports
progress once per batch, the kit keeps the latest report for
`moot_rebuild_status` and hands it to a host observer, and the resident and
drain hosts log one stderr line per report.


### 4.17.0 -- 2026-09-22

Scope-first lexical read, lane 2, both ports: under an `inWing` predicate the
unionBest lexical lane ranks the locus lane's admitted rows through the
CorpusKit scoped read instead of filtering the estate-wide top `lexicalDepth`
afterwards. Gate: `WingScopedLexicalLaneTests.swift` and
`rust/tests/wing_scoped_lexical_lane.rs` (a wing of one drawer among 1,001
stronger drawers in another wing is found under scope).

### 4.16.0 -- 2026-09-21

The anomaly sweep's owed set is retained per open estate on both ports:
listed from the tree once per open, fed by the audit fold and the dirty
marks, drained as containers are scored and their rows read clean. A debt
read no longer lists every container of every room; on a 25,000-container
estate that listing cost hours per batch of eight. A container retired by a
re-bin after joining the set is skipped without a roster write.

### 4.15.0 -- 2026-09-20

The fact extractor's host is a compile-time choice (ADR-031): the worker
child, the default on both ports, or the in-process engine behind
`-DMOOTX01_FACT_EXTRACTOR_INLINE` (Swift) and the product feature
`fact-extractor-inline` (Rust). The provider id on every extracted fact
names the host. Behaviour of the duty is unchanged.

### 4.14.0 -- 2026-09-20

The span-encode duty's production context takes its work items from
LocusKit's `spanIndexDebtBatch` / `span_index_debt_batch` instead of
walking every active drawer and testing bit 27 itself. Both ports. The
Rust span encoder it drives runs its chunks on `MOOTX01_ENCODE_THREADS`
threads (CORPUSKIT_SPEC 2.14.0); the activation log line on both ports
names the batch and the thread setting. ADR-030 D6, D7.

### 4.13.0 -- 2026-09-20

The span-encode duty's batch is one publication: the writer opens the
vector store's deferred window before the first drawer's span write and
publishes after the last, so a batch costs one sidecar write and one index
publication instead of one per drawer (SYNAPSEKIT_SPEC § 9). Both ports.

### 4.12.0 -- 2026-09-20

The duty census (§ DUTY_LIFECYCLE): a duty's debt is counted only when
something that can change it was written, folded from the audit log since
the last census, a duty's own batch dirtying its own count; a settled duty
costs the tick nothing. Both ports.

### 4.11.0 -- 2026-09-19

Flat-layout adoption at the open. The move of a pre-catalog flat estate into
`databases/default/` runs inside `EstateCatalog.open()`, the one call every
opener of the default estate makes: the resident daemon, every command,
`aria-mcp`, the app gateway and the maintainer tools. Before this record the
move ran only from `install` and `upgrade`, and any process that opened the
default estate first (a daemon restarted by the package's postinstall before
the setup assistant ran, a login daemon, a bare `serve`, the dashboard, a
reboot after a half-finished install) created an empty catalog estate beside
the populated flat one, after which the move found two default estates and
refused. Contract: a flat `estate.sqlite` at the configuration directory
with no database at the default record's path is moved before the open
returns, so the state "empty catalog estate beside an unadopted flat estate"
is not reachable through the open; two openers racing the move both finish
with the same layout. Both layouts holding a database is still refused by
the open (`twoDefaultEstates`), never guessed at. One such state IS provable
and `reclaimDefaultSlot` resolves it for `install` and `upgrade`: a
registered serve seeds one charter hint drawer per default wing under fixed
ids, so a catalog estate whose every drawer is a charter, whose every fact
and tunnel derives from a charter, whose diary is empty and whose only rooms
are default wings' hint rooms holds nothing the user wrote; its files AND
the Keychain key minted for its path are retired (without that disposal the
key relocation finds an item already at the destination and the adopted
estate comes up unreadable), then the flat estate moves in. Any other
content, or a catalog estate that cannot be opened for the check, keeps the
refusal. The commands still stop the resident before their open. Swift only.

### 4.10.0 -- 2026-09-19

- Subject backfill: a producer failure is one of two kinds. A refusal of the
  content (`SubjectProducerError.refused` / `Refused`) marks the drawer for
  that producer's pipeline and the sweep continues; unavailability
  (`.unavailable` / `Unavailable`) stops the sweep for this cadence with
  nothing marked. `SubjectBackfillReport.refused` counts the former; the
  `subject_backfill` lane's `pending` excludes refused rows and its detail
  reads `pipeline: <p>, refused: <n>`. The Apple rider maps
  `LanguageModelSession.GenerationError`: guardrailViolation, refusal,
  exceededContextWindowSize, unsupportedLanguageOrLocale, unsupportedGuide and
  decodingFailure are refusals; assetsUnavailable, rateLimited and
  concurrentRequests are unavailability (2026-09-19).

### 4.9.0 -- 2026-09-18

- ADR-027: contradiction candidate lane 3 (chest-mates) behind `chest_contradiction_candidates`; the step 10 MMR container term behind `chest_recall_diversity` with the per-call `chestDiversity` override; both preferences default `off`, unseeded. ADR-028 E1: the span-encode duty batches spans across its drawers.

### 4.8.0 -- 2026-09-18

- Chests landed (ADR-026, both ports): the anomaly sweep's unit is the container (a chest, or a room holding drawers directly), scored from a roster row per container with exact integer sums; `DutyKind.chestRebin` re-bins rooms at capacity and reconciles their rosters; `drain` settles the re-bin before the sweep. No pre-image stream: no verb rewrites content in place, so the remove and whole-container fallback cases cover every digest change. § CHESTS rewritten to what shipped.

### 4.7.0 -- 2026-09-18

- Chests (ADR-026): the anomaly sweep's unit is the chest, scored incrementally with integer sums from a roster row per chest; the content-rewrite verb writes a pre-image before the drawer write; `DutyKind.chestRebin` re-bins a room in one batch; `anomaly_sweep_rooms` becomes `anomaly_sweep_chests`. § CHESTS added; § DUTY_LIFECYCLE anomaly paragraph rewritten.


### 4.6.0 -- 2026-09-17

Anomaly sweep becomes a Class B duty (`anomalySweep`): the hourly signal enqueues only; the duty worker scores only rooms touched since their last scoring, `anomaly_sweep_rooms` (default 8) per batch, tracked through the queue checkpoint store with no schema change. The resident no longer scores every room inline on the tick. `drain` settles it; `dream` pays one batch. Both ports.

### 4.5.0 -- 2026-09-17

Resident: one worker per duty (span every 30 s; subject and facts on the duty cadence) so a fast lane never waits behind a slow batch: the single serial worker let an import's last span drawer wait behind a five-minute subject batch. The `fact_extraction` drain lane reads idle with detail `fact_extraction off` when the master preference is off, so an estate built with extraction off settles. Both ports.

### 4.4.0 -- 2026-09-16

§ DUTY_LIFECYCLE resident: the tick and the signals only enqueue; a per-estate duty worker pays one bounded batch per duty per cadence off the tick (`signalTick` / the Rust before-tick hook no longer drain duties). The standing-signal scheduler acquires and heartbeats its drain lease while it drains. `subject_backfill_batch` default 32. Both ports.

### 4.3.0 -- 2026-09-16

Rejected is settled: the workflow marks a rejected source with bits 28 and 29, the fact lane's `pending` excludes it and `DrainStatus.rejected` reports it; `FactExtractionWorkStatus.nextRetryAt` / `next_retry_at` lets the settle loop (`payDutyUntilSettled`, the Rust settle cycle) wait out a retry backoff of up to 120 s instead of exiting on it. Both ports.

### 4.2.0 -- 2026-09-16

§ FACT_EXTRACTION_DUTY: the vocabulary block, extractor, formula, recipe (extractor + formula; the existing recipe ID), extractor chain (future). A rejected source is settled for the active recipe and forms an analysis corpus; the accounting change that stops counting it as pending follows in the next revision.

### 4.1.0 -- 2026-09-16

§ DUTY_LIFECYCLE: recall-driven queue work and model-bound row-debt sweeps are separated by host. `dream` is the coordinator (heartbeated lease, one bounded batch per duty, never loops); `drain` is the finisher (settle loop for every row-debt duty, attached, heartbeated, progress per batch); a stdio `serve` spawns no background process; batch limits, the fact source lease and the resident cadence come from the settings module through `DutyLimits`. `payDutyUntilSettled` is the settle loop; *impatient* names only the write mode. Both ports.

### 4.0.0 -- 2026-09-16

Replace whole-estate matrix snapshots with keyed records, isolated refresh, floor-selected offline regeneration, verified retirement, and separately tracked physical reclamation.

### 3.51.0 (2026-09-16)

Outcome-aware, resumable fact extraction in both ports. Original-body chunks
and bounded chunk-local grounding, per-source CAS checkpoints/backoff, a fair
sweep cursor, atomic source/recipe-fenced publication, and real outcome counts
replace unconditional zero-fact settlement. Serve and dream use claimed duty
jobs. Rust inference runs outside the resident coordinator mutex. Native
Apple FM and isolated native NuExtract providers remain available; worker
protocol v3 carries typed errors. No database schema migration.

### 3.49.0 (2026-09-16)

Fact extraction settles a source on what the grounding validator accepted, including nothing: unusable or ungrounded model output is a counted zero-fact result, not retryable debt; only extractor runtime errors keep the drawer as debt, and each is logged. The duty pays in sources settled.

### 3.48.0 (2026-09-16)

Row-debt duties and the basis retrain run as QueueKit jobs on `duty-*` streams (DutyQueue, both ports); the retrain budget is a hardcoded backstop with no settings key.

### 3.47.0 (2026-09-16)

`reindexCorpus` / `reindex_corpus` treat a skipped retrain as a kept baseline, logged, never an error.

### 3.46.0 (2026-09-16)

Span-encode duty: activation is attempted on every cycle that finds no encoder
registered; the `dream` finisher pays one bounded span batch per pass; the
`span_encode` drain lane never hides while the provider is `encoder`.

### 3.45.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 3.44.0 -- 2026-09-15

Completed the handle-scoped consumer contract: documented `listRooms`,
`auditTrail`, `setMeta`, `setSSCFacts`, and `setSubjectRepresentation`, plus
the distinct stale-only read and mounted-write error behavior. I-3 now applies
the handle-and-verb-only rule to all consumers and tests outside GLK.

### 3.43.0 -- 2026-09-15

I-3 now names the access surface. AriaMcpKit reaches drawers, tunnels, facts
and estate meta through GLK's handle-scoped reads and holds no
`LocusKit.Estate`; the thirty `estate(for:)` sites it carried are gone. The
read surface is additive on the INTERFACE (3.38.0).

### 3.42.0 -- 2026-09-15

Drain and settle: the drain report (`drainStatuses` / `drain_statuses`)
ALWAYS carries a `fact_extraction` lane. Its `pending` is the estate's
fact-extraction debt, live drawers with content whose bit 28 (facts
extracted for the active recipe) is clear, and its `in_flight` is 0,
because extraction is the bounded batch inside a dreaming cycle, never a
queued job. The lane renders whether or not an extractor is registered (an
absent lane would read as "nothing owed"); the detail says when no
extractor is registered and the debt therefore cannot move. Every
`mootx01 dream` run performs one bounded batch and reports facts filed;
this lane is the product's statement of whether extraction is finished, so
a caller (the benchmark bulk build, a dream loop) settles an estate on the
lane reaching idle instead of running blind cycles. The lane is non-gating
for `encodeSettled` / `encode_settled` and for the benchmarker's encode
barrier denylist, like every row-debt lane. Both ports.

### 3.41.0 -- 2026-09-15

Product `serve` and `dream` hosts now consume both fact preferences and
activate the selected provider through the existing duty contract. Apple
Foundation Models serves `fact_extractor=apple` on Apple platforms; CoreAI
and the sibling Candle worker serve `fact_extractor=nuextract` on macOS and
Rust respectively. Transient estates resolve only their own optional settings
and the staged product model. NuExtract uses a bounded single-fact schema over
original source text; the duty emits deterministic UUID-form fact IDs. No
public GeniusLocusKit signature changes.

### 3.40.0 -- 2026-09-15

Adds the `fact_extractor` preference key (Swift `.factExtractor`, Rust `FactExtractor`; manifest key
`fact_extractor`). Allowed values: `nuextract` / `apple`; default: `nuextract`. No seeding capsule:
absent reads as `nuextract` without a migration step. `fact_extraction` (on/off) remains the on/off master
switch; `fact_extractor` picks the engine when the duty fires. Both ports gain `allowedValues` /
`allowed_values` and `defaultValue` / `default_value` on `EstatePreferenceKey`. The `provisionedPreference`
/ `provisioned_preference` pair falls back to `key.defaultValue` / `key.default_value()` for absent,
unrecognised, or out-of-allowed values. The `provisionPreference` / `provision_preference` pair refuses a
value outside `key.allowedValues` / `key.allowed_values()`.

### 3.39.0 -- 2026-09-14

The Swift package's default trait set is every migration capsule trait, so a
bare `swift test` runs each capsule test target with a non-zero count.
Consumers selecting a `MigrationFloor` are unchanged. Swift manifest only.

### 3.38.0 -- 2026-09-14

§ RECALL_ROUTER: Route 1's transform sets the degradable `apply` directive
(reason `route:cross_encoder_routing`) rather than the transcript operation's
fail-closed `strictTranscript` / `strict_transcript`. A routed ordinary
question keeps its lane order when the cross-encoder stage cannot run; strict
semantics stay with `moot_memory_recall_transcript`. Both ports.

### 3.37.0 -- 2026-09-14

§11.2 standing-signal table rewritten to the current fourteen-signal
registration order with an estate-preference column: the maintenance family
(`maintenance-daemon` tombstone grace, `decay-sweep` quiet-row decay,
`by-reference-validity` by-reference drift) runs one NeuronKit maintenance
category each under `maintenance`; `contradiction-sweep` (hourly, files
`.proposed` contradicts tunnels) under `contradiction_sweep`;
`consolidation-sweep` under `consolidation`; the adaptive-recall trio
(`temporal-causality-fold`, `training-daemon`, `end-of-day-tournament`:
Bradley-Terry ratings into `recall_ratings`, daily) under `adaptive_recall`.
A gated signal is registered only when its preference is on (absent = on);
the governor tick no longer pumps maintenance. The unionBest `.matrixAware`
matrix term adds `ratingWeight` (0.1) × the drawer's tournament rating, zero
without a rating row. `similarRecall` / `similar_recall` (the paraphrase
door over the whole-record LSA lane) joins the verb surface. The estate
preferences section cites I-28 alongside I-27.

### 3.36.0 -- 2026-09-14

Estate format V1_9 and the 1.8→1.9 preference-seed capsule (I-28), both
ports: `EstateFormatVersion.v1_9` / `V1_9` is current; the capsule seeds the
`consolidation`, `contradiction_sweep`, `cross_encoder_routing`,
`maintenance` and `adaptive_recall` preferences `"on"` where absent (never
overwriting a stored value), creates the `recall_ratings` table through the
schema ladder and stamps V1_9 as the last write of the chain. The 1.7→1.8
capsule now runs only for a stamp below V1_8.

### 3.35.0 -- 2026-09-14

Signal 7 (end-of-day-tournament) has an engine: `GeniusLocusKit.endOfDayTournament(_:now:)`
(`Brain/EndOfDayTournament.swift`) groups the day's recall traces by minute of
`recalledAt`, turns each group with two or more distinct UUID targets into one
`PreferenceObservation` (first-listed drawer wins), feeds them to a
`SubstrateML.BradleyTerryEstimator` seeded from the stored `recall_ratings` rows and
upserts the strengths with `contests` carried forward, returning
`TournamentReport(contests:ratedDrawers:)`. §11.2 row 7 records it. Swift.

### 3.34.0 -- 2026-09-14

Rust estate preferences generalised to match Swift: `EstatePreferenceKey` and
`EstatePreferenceValue` (module `estate_preference`) replace
`coordinator::FactExtractionSetting`, the `provision_preference` /
`provisioned_preference` pair replaces the fact-extraction accessor pair and
`FACT_EXTRACTION_META_KEY`; the 1.7→1.8 capsule seeds through
`provision_preference(handle, FactExtraction, On)`.

### 3.33.0 -- 2026-09-14

Swift estate preferences generalised: `EstatePreferenceKey` (six keys) and
`EstatePreferenceValue` replace `FactExtractionSetting`, and the
`provisionPreference` / `provisionedPreference` pair replaces the
fact-extraction accessor pair; the 1.7→1.8 capsule seeds through
`provisionPreference(.factExtraction, .on, for:)`. Rust surface unchanged.

### 3.31.0 -- 2026-09-14

§ RECALL_ROUTER: the implementation coordinates name the route value
(`RecallRoute`), Route 1 (`crossEncoderRoute` / `CROSS_ENCODER_ROUTE`), the
ordered list (`recallRoutes` / `RECALL_ROUTES`) and the apply function that
walks it; the preference is resolved per route by the director and passed to
the router as a map keyed by preference key. Adds the recall router: an ordered route list applied once per scored recall
before the lane request is built. Route 1 fires the cross-encoder
strict-transcript stage when the question reads as being about a conversation
(`isConversationQuestion`: quoted speech, a speaker cue, or a conversation
reference) and the `cross_encoder_routing` estate preference is `"on"` (the
default). `GLKRecallResult.route` / `route: Option<String>` carries the
preference key of the fired route, or nil / `None` when no route fired. Both
ports ship the router, the preference reader, and the result field.

### 3.30.0 -- 2026-09-14

FACT_EXTRACTION_WIRE §2 (Swift port): Signal 14 activates live in the
resident daemon. The activation contract is a single decision function with
three cases (setting=off → inert; setting=on + extractor → live; setting=on +
no extractor → inert). The recipe ID is `providerID:modelID:modelVersion`.
`MootProductIdentity.Settings` gains three parsed keys from the
`fact_extraction` JSON object: `coreai_asset`, `coreai_tokenizer`,
`model_version`. The resident daemon activates CoreAI NuExtract when its asset
paths are present in `config.json`; no other extractor is part of the daemon.
Apple Foundation Models (`MootFoundationModelsKit`) requires macOS 27 and
ships in `apps/Mootx01-App`, not in the `mootx01` CLI. The `apps/mootx01`
package minimum remains macOS 26.

### 3.29.0 -- 2026-09-14

### 3.27.0 -- 2026-09-13

Added the counted endpoint hydration API and admitted-rows-only result contract
for ranked topK keystones hydration.

Added the sensitivity-withheld count to every GLK recall result carrier in both
ports, including federated and vague recall.


### 3.26.0 -- 2026-09-13

Defines the Brain-layer fact-extraction duty, its inert resident Signal 14
wiring, opt-in schedule, gating, source-grounding, writes, failure handling,
and idempotence. Defines the
explicit fact-first recall decision stage, default thresholds, deterministic
scoring and qualification rule, and fallthrough contract in both ports.

### 3.25.0 -- 2026-09-13
Sensitivity ceiling enforced on the two write verbs that resolve a
target row without a prior sensitivity check. `expunge` and
`retireKGFact`/`withdraw_kg_fact` now refuse .restricted/.secret targets (any row
whose `adjectiveSensitivity.rawValue > AdjectiveSensitivity.elevated.rawValue`) by
throwing/returning the same error an absent-row target would produce: no existence
oracle is provided. The check uses an explicit case/raw-value comparison rather than
`isBulkExportable` so a future change to the bulk-export tier cannot silently shift
the security boundary. `expunge` reuses the step 0.5 pre-read; `retireKGFact` calls
`getKGFact` before `withdrawKGFact`; Rust `withdraw_kg_fact` uses an O(n) scan via
`all_kg_facts_including_retired` (acceptable for an infrequent write verb).

### 3.24.0 -- 2026-09-12

`withdraw_kg_fact` / `retireKGFact` signature widened. The Rust
`EstateCoordinator::withdraw_kg_fact` and the Swift `VerbSurface.retireKGFact`
both now accept `changed_by` / `changedBy` (non-empty string, required) and
`reason` / `reason` (optional string). Both delegate to `DrawerStore`'s widened
call which routes through `audit_gate::admit` / `AuditGate.admit` (verb
`Retract`) and emits a sealed audit row in the same transaction. Spec § B-15
updated with the new signature and audit contract.

### 3.23.0 -- 2026-09-10

This revision reconciles governed dataset filing and the signature-patch
contract and completes caller adoption of the typed tunnel boundary.
`fileDataset` / `file_dataset` is UDC-only across ports; Swift's richer lower
anchor remains outside that common surface. Typed capture and settlement cross
the mounted/stale gate. No review fields, synthetic audit signal or index, or
metadata broker was added.

### 3.22.0 -- 2026-09-10

Added the typed GLK write boundary in both ports: capture and settle tunnels,
capture dataset handles, stamp the fixed `aria.fdc.recalced_data_version` FDC
floor, and reanchor with explicit audit provenance. The mounted/stale gates
apply before each write. Tunnel settlement retains LocusKit's atomic lifecycle
and `reviewedBy` ledger update; reason and time are forwarded but remain
non-persisted. No schema migration, synthetic audit event, signal, index, or
generic metadata broker is introduced.

### 3.21.1 -- 2026-09-08

Wording only: cross-encoder stage description changed "to the profile's pool"
to "to the manifest-clamped `limits.pool`" to match the CROSSENCODER_SPEC.md
§ pool/head/spans terminology; no contract change.

### 3.21.0 -- 2026-09-08

The Windows base-directory adoption capsule, Rust only. The Swift base
directory is `<Application Support>/com.mootx01.ce` before the estate catalog
and after it, so the Swift port adopts a layout and never a base. The Rust
port is the reverse: its layout was always `databases/<name>/`, and on Windows
its base moved from `%LOCALAPPDATA%\MOOTx01` to
`%LOCALAPPDATA%\com.mootx01.ce`. Linux is unaffected; both sides resolve
`${XDG_DATA_HOME:-~/.local/share}/mootx01`. Contract: when the old base holds
any child, the capsule moves every child of it into the configuration
directory, refuses and touches nothing when any child's destination already
exists, removes the emptied old base, and does nothing on a host that never
had one or on a machine already adopted. Every child moves, not a named
subset, because the old base held the same roles the new one now holds: the
estate root, the LatticeLib novel-token pool with the merged
`WordClassTable.json` derived beside it, the moot-mgr history store and the
daemon port file. Each child is one atomic rename, so a run interrupted
between renames resumes on the next call. The capsule is compiled by every
build rather than gated on a migration floor, because the old base can hold an
estate of any format, and it runs before the catalog opens rather than inside
the migration chain, because the chain needs an estate the catalog can already
name. `install` and `upgrade` both call it, first, before their own catalog
open.

The novel-token pool directory is pinned in both ports. Apple resolves
`<Application Support>/com.mootx01.lattice/pool`
(`MootProductIdentity.Storage.latticeFolder` / `LATTICE_FOLDER`) in both,
because one Mac runs both ports and both must reduce into one writable
`WordClassTable.json`. Linux and Windows, where Swift has no target, resolve
`<configuration>/lattice/pool`.

The GeniusLocusKit package enables every capsule trait by default (both
layout traits and every `MigrationV1_x` format step) so a bare test run of
the package exercises every capsule; a consumer that selects a floor replaces
that set.

### 3.20.0 -- 2026-09-08

The open posture table is one table in both ports. A transient ciphertext
estate is refused whether or not a key exists for it (the Rust port
consulted `db.key` for a transient record; it follows the Swift rule and the
spec now). The record form refuses a manifest the catalog refuses with a
typed error instead of reading it as "declares nothing". The harness key
file is a compile condition in both ports (Swift `MOOTX01_HARNESS_KEYFILE`,
Rust feature `harness-keyfile`) and honours the plaintext declaration. The
table is pinned by `Tests/Conformance/estate_open_posture_fixture.json`,
read by both ports' tests. The manifest refresh never overwrites a manifest
it could not read. The selector expands a bare `~` and a leading `~/` only,
both ports. § ESTATE_CATALOG gains the registered lookup by canonical
directory (`registeredRecord(selecting:)` / `record(atDirectory:)`).

### 3.19.0 -- 2026-09-08

The retrieval-time cross-encoder stage (§ FAIL_LOUD stage paragraph and the
`recall.cross_encoder_degraded` row), both ports: the `apply` directive on
the recall request, the widened cut, span selection, the packaged pair
classifier, reciprocal-rank fusion, the lazy per-estate scorer, the manifest
limits and the report. Contract: `CROSSENCODER_SPEC.md`.

### 3.18.0 -- 2026-09-08

Rust twins of § ESTATE_CATALOG and § ESTATE_OPEN_POSTURE:
`genius_locus_kit::estate_catalog` and `estate_open_posture`, the
`genius_locus_kit_migrations::estate_manifest_refresh` step, and the
`moot-product-identity` crate over the shared `product_identity.json`
fixture. The Rust port's key custody stays `db.key` beside the database.
Estate selection in every Rust process is the catalog's; no environment
value selects an estate, its data directory, its posture or its federation.

### 3.17.0 -- 2026-09-08

The configuration directory's home is the process family's
(`MootProductIdentity.Storage.processHome`): the user's home when
unsandboxed, the group container named by the process's signed app-group
entitlement when sandboxed, the process's own container when sandboxed
without the group. Replaces the per-process container home of 3.15.0, under
which a sandboxed app and its nested daemon helper would each have had their
own catalog. Swift only.

### 3.16.0 -- 2026-09-08

The app-container capsule, Swift only. A pre-catalog Apple app build kept its
estate at `<Application Support>/mootx01/mootx01.sqlite` inside its
container; the catalog places the same estate at
`<configuration>/databases/default/estate.sqlite`, the configuration
directory being computed from the same container home. Contract: when the
legacy database exists and the active record is the registered default, the
capsule relocates the Keychain key to the new path's account, renames the
WAL and SHM sidecars under the catalog's names, renames the database last,
and removes the emptied legacy folder; a run interrupted at any point resumes
on the next call. When both databases exist it refuses and touches nothing.
The pre-catalog app wired no queue or vector sidecar, so the three files are
the whole estate. Trait `MigrationAppContainerToCatalog`, enabled by every
floor from 1.0 through 1.6, retired with the flat-layout capsule.

### 3.15.0 -- 2026-09-08

Two corrections to the catalog line. The configuration directory's home is
the process home (`NSHomeDirectory()`): the container inside a sandbox on
macOS and iOS, the user's home otherwise; the previous macOS-only call did
not compile for iOS. A key follows a moved estate file: `EstateOpenPosture.
relocateKey(from:to:)` moves the Keychain item to the new path's account
(idempotent, never overwriting), and the flat-layout capsule calls it before
its database rename, which it did not before; an encrypted 1.0.x estate moved
by the capsule would otherwise have failed closed on its next open. Swift only.

### 3.14.0 -- 2026-09-08

The estate record's backend. `estatecatalog.json` entries carry an optional
`backend` (`sqlite`, the default when absent, or `postgresql` with a
non-empty connection string); a malformed backend refuses the file. The
record's directory keeps the manifest and process marker on every backend;
the database files derived from it exist only for SQLite. Rename and
relocate preserve the backend. § ESTATE_OPEN_POSTURE refuses a PostgreSQL
record (no file, no key) instead of classifying an absent file as a new
encrypted estate. The kit reports the PersistenceKit backend each open
estate runs on (SQLite, PostgreSQL, InMemory) so the resident's estate
listing labels each estate from the kit rather than from the process
environment. Swift first; the Rust twin landed in 3.18.0.

### 3.13.0 -- 2026-09-08

§ ESTATE_OPEN_POSTURE added. The open posture and key custody that lived in
the mootx01 installer library move into the kit beside the estate catalog,
so the CLI commands, the resident daemon, the app and the maintenance tool
make one decision. The resident daemon and the app previously minted a key
whenever none was found, including for a ciphertext file whose key was
missing; they now fail closed like every other opener. The Keychain service
and access-group strings are the product identity's. Swift only.

### 3.12.0 -- 2026-09-08

§ ESTATE_CATALOG added: the estate catalog contract that the catalog
commits on this line implemented without a spec entry. Configuration
directory computed from the platform; `estatecatalog.json` (version 1,
absolute paths, ordered records, first is active); registered versus
transient records and the Keychain rule that follows the kind; the fixed
owned-file names derived from a record's directory; `--db` selection
rules; the `estate.json` manifest with its six allowed keys, name match,
regular-file and inside-the-directory checks; the mutation set and the
refused default-location move; the boundary (pure storage). Swift only.

### 3.11.0 -- 2026-09-08

The flat-layout capsule, Swift only. A 1.0.x Swift install kept its one
estate flat in the configuration directory (`estate.sqlite` and its
siblings beside `estatecatalog.json`'s future location); the estate catalog
places the same estate at `<configuration>/databases/default/`. The
capsule runs before any migration step opens the default record's database.
Contract: when the flat database exists and the active record is the
registered default, the capsule renames every flat estate file into the
record's directory, siblings first and the main database last, so a run
interrupted at any point resumes on the next call and a machine already
migrated does nothing. When the flat database and the record's database
both exist the capsule refuses and touches nothing; which estate is the
default is the operator's decision. The capsule never opens the database
and never stops a daemon; the host stops the resident around it, and stops
it unconditionally, because a flat estate predates the per-estate PID
marker the other steps read and a flat estate at the configuration
directory is the resident's estate by definition. The layout is detected by
the filesystem, so no estate format version separates the two layouts; the
capsule compiles under every migration floor from 1.0 through 1.6 and
retires when the product's floor rises above format 1.7. The Rust port
never wrote the flat layout and has no twin.

### 3.10.0 -- 2026-09-07

The unionBest step 5.8 sub-span dense refinement becomes a recall-request
switch, both ports. `GLKRecallRequest.subSpanScoring` (Swift
`GLKSubSpanScoring`, `.off` / `.on`) and `GLKRecallRequest.sub_span_scoring`
(Rust `GLKSubSpanScoring::{Off, On}`) gate the step together with the
existing conditions (unionBest matrixAware, a registered
CorpusContentEngine, non-empty query text). The request default is off;
every internal caller (CognitionKit recipes, AriaMcpKit memory_search and
synthesis, NeuronKit HybridRecall, the GLK verb surface) names the value
explicitly, and the ARIA surface exposes no argument for it. With the
switch off the dense column keeps the dense lane's value and no
`subSpan.budget` stage is recorded. CorpusKit's `scoreSubSpans` /
`score_sub_spans` and `SubSpanBudget` are unchanged. Pinned by
`SubSpanScoringSwitchTests.swift`, `rust/tests/sub_span_scoring_switch.rs`
and `Tests/Conformance/sub_span_scoring_switch_fixture.json`.

### 3.9.0 -- 2026-09-07

Two unionBest work bounds and the Rust migration entry gate, both ports. Step
5.8 (sub-span dense refinement) runs under the CorpusKit `SubSpanBudget` (a
16,384-byte per-record cap and 1,024 sub-span embedding calls per query) over
candidates in priority order (BM25 score, then Hamming similarity, then id);
a truncation records the stage `subSpan.budget` and the unscored hits carry
the explainer token `subSpan:budget`. Step 9.5 (the MMR shingle view) runs
under a 4,096-scalar body cap and a 1,000,000-scalar aggregate budget split
evenly over the pool's bodies; a share below the cap records the stage
`unionBest.mmrBudget`. The Rust
`run_migration_chain` reads the persisted estate format first and refuses a
stamp below the compiled floor or above the current format through
`MigrationChainError`, stamps an unstamped estate current, and dispatches
capsules from the detected version, as `GLKMigrationCatalog.prepare` does.

### 3.8.0 -- 2026-09-07

Estate format V1_7 and the 1.6→1.7 whole-record float vacuum capsule (I-26),
both ports. `EstateFormatVersion.v1_7` / `V1_7` is `current` / `CURRENT`. The
capsule deletes every `vectors` row of kind 1 and every `hnsw_graph` row,
rebuilds the binary sidecar from the surviving rows, releases the CorpusKit
representation claims on `vector_index` 1 and stamps V1_7; kind 0 and kind 2
rows are untouched. Under `WholeRecordDense` an estate whose manifest names
a whole-record provider keeps its rows and is stamped V1_7. `mootx01 upgrade`
gains the whole-record vacuum step (after the shared-content reclaim, before
the ssc facts backfill) that reports the reclaimed rows and bytes in one
line. LSA moves from the `DenseFamilies` switch to a switch of its own
(trait `LSA` / `MOOTX01_LSA`, cargo feature `lsa`, which enables
DenseFamilies): `DenseSignal.lsa` / `DENSE_LSA`, its membership in
`DenseSignal.all` / `DENSE_SIGNALS`, and the presets `lsa_forward` and
`anti_redundant_lsa` compile only under it, so the DenseFamilies roster
holds 37 names and the LSA roster 39. The family is dark and unproven since
2026-09-07 (DECISION_RETIRED_TECHNIQUES_LEDGER).

### 3.7.0 -- 2026-09-07

The whole-record dense float lane leaves the default build, both ports. The
span rerank stage (3.5.0, the Arctic span shape) is the one dense provider in
the product. The unionBest step 4.5 per-signal float lane, its
`dense:<modelID>` keys for held whole-record providers, the anti-similarity
hook (`antiSimilarLanes` / `anti_similar_lanes`), the float-lane metric
(`floatMetric` / `float_metric`), the `denseLaneStatus` / `dense_lane_status`
result marker, the `glk.recall.dense_lane_dark` counter and the presets
`conceptual`, `associative`, `consensus`, `ri_forward`, `anti_redundant_ri`,
`float-l2` and `float-dot` compile only under the `WholeRecordDense` trait
(`MOOTX01_WHOLE_RECORD_DENSE`) / the `whole-record-dense` cargo feature, which
`DenseFamilies` / `dense-families` enables. The default roster holds 26
names. Under the trait the roster gains those seven and `whole_record_baseline`
(every held whole-record signal at 1.0 over the default frontier: the audition
arm the harness measures the span stage against). The aggregate `dense`
column, its `"dense"` key, the span stage's `dense:<encoder modelID>` weight,
the `vector` Hamming lane and the `vectorDense` evidence-path vocabulary are
unchanged; in the default build `.discriminative` scoring equals `.rrf`
because no float lane computes a discrimination factor. `GLKRecallResult`
gains `replacing(hits:degradedStages:)`, the trait-agnostic way to derive a
result. The measurement that ruled the retirement is on the retired
techniques ledger (DECISION_RETIRED_TECHNIQUES_LEDGER).

### 3.6.0 -- 2026-09-07
Encoder span lane in the expunge destruction contract, both ports. The
`spanEncode` duty stores up to `maxSpans` int8 span vectors per drawer under
the encoder's own model id (`<model>-w<window>`); expunge step 2 and the
integrity sweep deleted only the distillation fingerprint lane and the corpus
model lane, so an erased drawer's span embeddings, dequantisation scales,
word bounds and content-version fingerprints stayed in the `vectors` table
while the erase audited as complete. Step 2 (§B-2a) and the sweep re-delete
(§B-2b 3a) now call `deleteSpanVectors` / `delete_span_vectors` for the
drawer under every `encoder_models` registry id plus the session's
registered encoder, between the distillation-lane and corpus-model deletes,
inside the same fail-closed block (a failure seals the orphan audit and
raises `crossKitVectorDeleteFailed`). The `spanEncode` duty re-reads the
drawer before each span write and skips a drawer that is missing,
tombstoned, or whose content no longer hashes to the encoded content
version, so an in-flight encode cannot recreate rows after an erase.
Pinned by `ExpungeEncoderLaneTests` / `expunge_encoder_lane.rs` (registry
lane, registered-encoder lane, sweep; a sibling's rows survive) and the
`SpanEncodeDutyTests` / `span_encode_duty` liveness tests.

### 3.5.0 -- 2026-09-07

Hybrid and CorpusOnly hit columns and the Hybrid lane roster, both ports.
Swift `recallHybrid` and `hydrateHits` (the `recallCorpusOnly` hit builder)
wrote the fused `final` into every lane column the hit's supplying lanes
owned, so a hybrid hit under `.rrf` read `locus == bm25 == vector == final`;
Rust reported each lane's own value. The Rust shape is the contract: a
Hybrid or CorpusOnly hit now carries the locus ramp, the BM25 score and the
Hamming similarity in their own columns, 0 where a lane did not supply the
hit, under every scoring, and `final` and the order do not change. On a
four-drawer text estate the three-lane hit, the two two-lane hits and the
locus-only hit read the same columns in both ports under Hybrid `.rrf`,
Hybrid `.raw` and CorpusOnly `.rrf` (`RecallHybridShapeTests` /
`recall_hybrid_shape_parity`). The Rust multi-lane path ran the step 4.35
tunnel-expansion lane for every mode and fused graph-only candidates into
Hybrid `.rrf` results that Swift `recallHybrid`, which has no graph lane,
never returns. The lane now runs for unionBest only: a drawer outside the
64-wide locus frontier that a tunnel from the newest drawer reaches is
absent from Hybrid `.rrf` hits and lane ranks in both ports, while
unionBest records it at graph rank 1 in both. Swift production code
changed for the columns; Rust production code changed for the lane roster.

### 3.4.0 -- 2026-09-06

Rust Hybrid and CorpusOnly `.raw` and the Rust unionBest `.matrixAware`
profile seed, both ports. The Rust Raw arm shared by Hybrid and CorpusOnly
scored a lane sum (locus ramp plus BM25 plus Hamming plus dense) and sorted
by it, where Swift `recallHybrid` and `recallCorpusOnly` merge the lane lists
in order (locus, BM25, vector; BM25, vector), dedup by id, cut at `limit` and
carry the entering list's score as `final`. Rust now performs the same merge:
a six-drawer text estate under Hybrid `.raw` returns the locus order with the
locus ramp as every final, and under CorpusOnly `.raw` the BM25 order with
the BM25 score as every final, in both ports (`RecallHybridRawMergeTests` /
`recall_hybrid_raw_merge_parity`). The Rust unionBest `.matrixAware` branch
seeded the `final` column the step 7 profile reads with the locus column
alone, where Swift reads `buffer.final`, the max over the per-lane hit
finals; on a buffer wider than 16 candidates the profile's top 16 differed.
Rust now seeds the column with the same per-lane max: a twenty-drawer text
estate whose four quiet drawers lead the locus ramp reports redundancy 1.0
in both ports (`RecallUnionProfileSeedTests` /
`recall_union_profile_seed_parity`); the locus seed reported 0.8667.

### 3.3.0 -- 2026-09-06

Rust unionBest score reporting parity for `.raw`, `.rrf` and
`.discriminative`. The Rust rrf/raw branch reported the un-normalised lane
values on the hit (locus ramp, BM25 score, Hamming similarity, dense cosine)
and a `final_score` that was the lane sum under raw and a reciprocal-rank
fusion under rrf, and it sent unionBest without a corpus to the locus-ranked
fallback. Swift reports the step 6 normalised buffer columns and scores all
three strategies from `buffer.final`. The Rust branch now builds the buffer
rows, normalises them, feeds the normalised `final` to MMR and reports the
normalised columns; unionBest always runs the full pipeline. A three-drawer
text-free unionBest recall reports locus and final 1.0 / 0.5 / 0.0 under raw
and rrf in both ports (`RecallUnionBestRawReportingTests` /
`recall_union_best_raw_reporting_parity`). Hybrid and CorpusOnly are
unchanged.

### 3.2.0 -- 2026-09-06

The `answer:auto` confidence gate reads the span rerank stage, both ports.
`GLKResultsPackager` derives m2 (lane agreement) as the normalised Spearman
footrule agreement between the lexical head order and the span order of the
span-scored hits in the top ten (`RecallHit.spanHit`: `bm25Rank` against the
cosine order; 1.0 for one scored hit, 0.0 for none), and m3 (span spread) as
the population standard deviation of those hits' span cosines (a single-hit
result keeps reading 1.0; fewer than two scored hits read 0.0). The gate,
its order and its thresholds are unchanged; the retired record-vector dense
lane (`score.dense`) and `unionProfile.signalAgreement` are no longer gate
inputs, so an estate with an active encoder produces real confidence values
where every multi-hit answer read WEAK. `SpanRerankHit` carries the item's
lexical rank (`bm25Rank` / `bm25_rank`). Registry seeding at open: the
activation path seeds the active `encoder_models` row from
`EncoderModelSeed` when the manifest names the encoder and the registry
holds none (see "Registry seeding at open" above); `GeniusLocusKit`
exposes `isSpanRerankRegistered(for:)` / `is_span_rerank_registered` so the
ARIA discrimination cap fires only when no encoder reranks the estate.
Conformance: `packager_golden_pins.json` version 2 (pins A-J) gates both
ports.

### 3.1.0 -- 2026-09-06

Estate format V1_6 and the 1.5→1.6 capsule (I-25), both ports. The retired
`corpus_index_state.composition_policy` column is dropped from every
populated estate: CorpusKit's checkpoint schema v4 drops it, the
`IndexCompositionColumnDropMigration` capsule replays that ladder on the
estate storage and stamps V1_6, and `mootx01 upgrade` (and every populated
open) reaches the capsule through the catalog. Floors 1.0 through 1.4 gain
the capsule; floor 1.5 compiles it alone. I-21 records the column as
dropped. Also: every aria-mcp Rust serve path (in-memory, SQLite,
PostgreSQL) now wires its estate through `wire_glk_substores`; the
registry's own copies of the wire body are gone, so the composite schema
open, the encode rider, the encoder activation and the eager queue mount
happen in one place, the same place Swift's `wireGLKSubstores` is.

### 3.0.0 -- 2026-09-06

Corrected default provider wiring and the standing-signal roster. Replaced
adornment orchestration with its retirement record. Preserved the live
random-indexing preset and the tiered-contradiction contract.

### 2.25.0 -- 2026-09-06

Default encoder provisioning, both ports. The Encoder Rerank Program hung
activation on `embedding_provider = "encoder"` but nothing in the product
wrote the key, so every shipped estate recalled lexical-only. `provision`,
the product create paths and the upgrade span-encode step now write it
when the estate names no provider (`provisionDefaultEncoderIfAbsent(for:)`
/ `provision_default_encoder_if_absent`); serve-time opens never do.

### 2.24.0 -- 2026-09-06

Span encoder activation order (Swift). `wireSubstores` activated the encoder
inside `applyProvisionedEmbeddingProvider`, before `registerVectorStore`, so
`activateSpanEncoder` never found the store and never registered the rerank
stage: a provisioned estate encoded spans in the duty but recalled
lexical-only. Activation now runs through `activateSpanEncoderIfProvisioned`
after the VectorStore (`.glk`) or the Corpus (`.corpusOnly`) is registered,
matching the Rust wire order. No public API change.

### 2.23.0 -- 2026-09-05

One index composition (CorpusKit spec 1.28.0). The stored index composition
setting retires: `IndexCompositionSetting.swift` and the Rust coordinator's
stored-setting block are gone (`storedIndexCompositionPolicy`,
`setIndexCompositionPolicy`, `seedIndexCompositionPolicyIfAbsent`,
`activeIndexCompositionPolicy`, `indexCompositionPolicyRowCounts`,
`indexCompositionPolicy(for:)`, the creation seed, and
`MOOT_INDEX_COMPOSITION`). `wireSubstores` / `wireGLKSubstores` and the Rust
`wire_substores` / `wire_glk_substores` lose `reindexPending` /
`reindex_pending`; `LocusDrawerCorpusContentSource` and
`LocusDrawerContentSource` lose their policy parameter (`new_with_policy`
gone). The 1.1→1.2 and 1.3→1.4 capsules and their traits / features
(`MigrationV1_1ToV1_2`, `MigrationV1_3ToV1_4`, `migration-v1-1-to-v1-2`,
`migration-v1-3-to-v1-4`) are removed; floors 1.1 through 1.4 now compile the
1.4→1.5 capsule only, and a 1.1-, 1.2-, 1.3- or 1.4-stamped estate runs that
capsule directly. I-20, I-21 and I-23 rewritten accordingly. An estate that
stored `index_composition_policy` still opens; the key is ignored, not
rewritten.

### 2.22.0 -- 2026-09-05

§ 16 marked dark behind `MOOTX01_MINERS` / `miners` (Encoder Rerank Program):
AdornmentPass, active-minter dreaming, result-composition adornment read, and
the conformance pins are no longer production behaviour. The section header and
its subsections are retained as a `MOOTX01_MINERS`-gated spec record. The
`spanEncode` duty now occupies the REM-ALPHA slot `AdornmentPass` held.

### 2.21.1 -- 2026-09-05
Encoder Rerank Program, MMR re-pin (both ports). The two unionBest MMR golden
pins (`union_best_mmr_fixture.json` and the shingle-once fixture) run under the
default lane budget, the whole-record vector column out of the fused score
(`signal:vector` = 0), and are re-pinned to the orders that budget produces:
the cross-port fixture returns the pre-2.17.0 third slot with the near-duplicates
still out (the vector column had ranked one diverse body above another), and
the shingle-once fixture returns its two trailing-word near-duplicates as one
tie group under ruling 1 (bm25 alone ties them exactly; the vector tie-break
is gone). The 2.21.0 arrangement, the pins under their own `signal:vector` = 1.0
budget, is withdrawn. Gates: `UnionBestMMRCrossPortFixtureTests.swift`,
`UnionBestMMRShingleOnceTests.swift`, `union_best_mmr_parity.rs`, identical
orders on both ports.

### 2.21.0 -- 2026-09-05
Encoder Rerank Program (both ports). (1) The unionBest lexical lane reads
to depth 1000 and gains the span rerank stage (step 3.5): an encoder reranks the
lexical head by best int8 span cosine and reciprocal-rank fusion (k = 60, w =
1.0) reorders the lexical list before the pool cap; hits carry `spanHit` /
`span_hit` and the explainer's `score:` line gains `span:<index>:<cosine 3 dp>`
for scored hits (`recall_explainer_fixture.json` gains a span case). Registration:
`registerSpanEncoder(_:spanVectors:head:for:)` / `register_span_encoder`, dropped
on close. (2) `RecallShape.defaultWeight(for:)` / `RecallShape::default_weight`:
`signal:vector` defaults to `0`, the whole-record vector column is out of the
fused score unless a shape sets it; `signal:encoder` (`SignalKey.encoder` /
`SIGNAL_ENCODER`) skips the stage at `0`; `no_encoder` joins the roster and fuses
identically to `no_vector`; `cross_encoder` is reserved, not in the roster.
(3) The dense-family lane keys (`dense:ppmi-v1|lsa-v1|nmf-v1|fdc-v1`) and the
presets that steer them (`ppmi/lsa/nmf_forward`, `anti_redundant_lsa/nmf`) compile
only with the `DenseFamilies` trait / `dense-families` feature; `presetNames` /
`PRESET_NAMES` 37 → 33 (38 with the families). `DenseSignal.encoder` /
`DENSE_ENCODER` spells the encoder lane key `dense:minilm-l6-v2-w60`. (4) The
lexical-lane fix that motivated the depth rule lives in CorpusKit: Block-Max WAND
skipped past live candidates (a list carried past a document scored it later
without that list's contribution, or missed it), so BM25 #1/#2 on the ConvoMem
wing arrived as absent/#34; BMW now equals the exhaustive oracle on both ports
(`InvertedIndexBlockMaxTests.swift` / `inverted_index_tests.rs` SPARSE-5). The
MMR golden pins (`union_best_mmr_fixture.json`, shingle-once) run under their
own budget (`signal:vector` = 1.0) since they gate MMR admission, not the default
budget. Gates: `SpanRerankParityTests.swift` / `span_rerank_parity.rs`,
`SpanRerankStageTests.swift` / `span_rerank_stage_parity.rs`, preset and
signal-exclusion suites updated on both ports.

### 2.20.0 -- 2026-09-05
Both ports. Two ablation presets added to the named preset roster:
`no_bm25` sets `signal:bm25` to `0` and `no_vector` sets `signal:vector` to `0`.
Candidates from the excluded lane still enter the pool; only the scoring column is
excluded and its budget redistributed over the remaining columns. The BM25-vs-vector
share of the matrixAware-vs-raw gap was unmeasured because the harness carried no
preset that isolated each. `presetNames`/`PRESET_NAMES` 35 → 37. Parity gates:
`RecallShapePresetTests.swift` / `recall_shape_presets.rs` (count now 37);
`RecallShapeSignalExclusionTests.swift` / `recall_shape_signal_exclusion_parity.rs`
(ablation roster extended with the two new presets).

### 2.19.0 -- 2026-09-05
Both ports. The unionBest step 10 MMR similarity term is scaled by
the step 8.5 redistribution factor ρ (`RecallSignalBudget.redistribution` /
`redistribution`, exactly 1.0 when no column is excluded) under
`.matrixAware`: each pick is the argmax of λ·score − (1−λ)·ρ·maxSim, so
column exclusion changes the score's magnitude but never the
relevance-versus-diversity balance the MMR admits candidates on. Before this
the 2.18.0 exclusions (ρ = 2.67 on the MMR-2 fixture) let two
near-duplicates of the query into a three-hit result in both ports. The Rust
explainer renders every score column plus `agreement=` and `final=` (3 dp),
byte-identical to Swift; `recall_explainer_fixture.json` carries an
`agreement` input per case and is re-pinned from the Swift output.
`union_best_mmr_fixture.json` and the near-duplicate pins are re-pinned
from the Swift output with the locus column out of text-query scoring; the
near-duplicates stay out of every pinned result.

### 2.18.0 -- 2026-09-05
Both ports. Automatic empty-store exclusion in the unionBest
`.matrixAware` weighted score: absent columns (all-zero after normalisation)
are excluded and their budget redistributed (`absentSignalColumns` /
`absent_signal_columns`). The locus column is excluded whenever the request
carries query text (its rank is recency, not relevance); step 5.6 matrix
scoring runs only when the frame carries bitmap predicates (the top-locus
anchor is otherwise the newest drawer). Mutation-controlled by
RecallShapeSignalExclusionTests (e)/(f) and the Rust twins.

### 2.17.0 -- 2026-09-05
Both ports. `RecallShape` gains the `signal:*` column-budget
key namespace (`signal:locus`, `signal:bm25`, `signal:vector`,
`signal:fieldFit`, `signal:matrix`, `signal:graph`, `signal:preference`,
`signal:agreement`): a key at 0 EXCLUDES the column from the unionBest
`.matrixAware` weighted score and redistributes its adaptive budget over the
remaining columns (`RecallSignalBudget`, step 8.5, pinned by seven shared f32
vectors). Six column-exclusion ablation presets (`no_locus`, `no_field_fit`,
`no_matrix`, `no_graph`, `no_preference`, `no_agreement`); roster 29 → 35. The
Swift explainer's per-hit `score:` line now renders every column (zero or not)
plus `agreement=` and `final=`; the Rust explain renderer lands separately. A
nil/all-ones shape stays byte-identical.

### 2.16.0 -- 2026-09-04
Recall parity on populated estates, both ports. The Rust unionBest
matrixAware pipeline gains step 5.8, sub-span dense refinement
(`CorpusContentEngine::score_sub_spans` over every buffer candidate,
max-cosine blend into the dense column), the twin of the Swift step that
was the first differing lane in the measured drift: without it the Rust
dense column was zero for every candidate the dense lane had not ranked,
the fused scores sat lower (0.2981 against 0.3300 for the same top
drawer), and locus-only candidates tied at the cut. The
"Sub-span dense refinement" paragraph under the Rust parity stage map
records the contract. Rust `recall_scored_multi_lane` also fills `RecallHit.sources` with the five
candidate-supply lanes only (the matrix / graph / preference pushes are
gone; Swift never surfaced them) and fills `RecallHit.explanation` for
UnionBest hits through the new `recall_explainer` module, the twin of
Swift `RecallExplainer`, with the `denseSignals:` line kept after the
block; Hybrid and CorpusOnly hits carry the sorted source raw values as
the Swift hybrid path does. The "Hit provenance and explanation" paragraph
under the Rust parity stage map records the contract. Shared vector
`Tests/Conformance/recall_explainer_fixture.json`, asserted by
`RecallExplainerCrossPortFixtureTests.swift` and
`rust/tests/recall_explainer_parity.rs`. Swift production sources are
unchanged.

### 2.15.0 -- 2026-09-04
Rust union-best gains the greedy MMR stage, parity with Swift (MMR-2).
`recall_scored_multi_lane` runs `union_best_mmr_select` for every UnionBest
scoring strategy: λ = clamp(0.7 − (weights.diversity − 0.1) × 0.5, 0.5,
0.9) from `RecallWeights::adaptive`, argmax of λ·score − (1−λ)·maxSim with
the total-order tie-break, character-3-gram shingle Jaccard over sets built
once per hydrated body (SubstrateML `similarity_sets`) with the sourceMask
Jaccard fallback, the 2N working view, the conditional 4N widening and the
three tie outcomes. The rrf/raw/discriminative branch now computes the union
profile and adaptive weights for UnionBest to source λ. The "Post-hydration
shingle MMR" section describes both ports; the Rust parity stage map rows
for `pool.hydrateBodies.mmr` and `pool.hydrateBodies.return` state the body
source. New shared fixture `union_best_mmr_fixture.json`, asserted by both
ports. Additive: no public signature changes.

### 2.14.2 -- 2026-09-04
Swift unionBest step 10 shingles each hydrated candidate body once
(`mmrShinglesByID`, built right after step 9.5) and compares precomputed
sets through the SubstrateML set overload in both MMR phases. Same math,
same fallback to `glkSourceMaskJaccard`, same tie-breaks; the selection
order is byte-identical. `glkShingleSimilarity` is removed (its only
callers were the two MMR loops). Measured on the 13,817-drawer aggregate
ConvoMem wing (frozen serve, three `moot_memory_search` calls): 53.7 s,
43.7 s, 58.0 s before; 6.6 s, 2.2 s, 2.1 s after (the first call still
builds the BM25 index). The
"Post-hydration shingle MMR" section now states the SubstrateML
delegation and records that the Rust UnionBest path has no greedy MMR
stage; the Rust parity stage map rows for `pool.hydrateBodies.mmr` and
`pool.hydrateBodies.return` state the structural reason.

### 2.14.1 -- 2026-09-04
Default-wing seeding belongs to `provision` and `serve` only. The Rust
`upgrade` convergence step now opens the estate through
`EstateRegistry::new_sqlite_for_maintenance`, which omits
`seed_wings_non_fatal` and `register_default_minter_non_fatal`. Upgrade
is a migration vehicle: it converges existing content and creates none.
Swift was already correct (`GeniusLocusKit.open(storage:owner:)` does not
call `seedDefaultWings`). No behaviour change to `serve` or `provision`.

### 2.14.0 -- 2026-09-04

Estate format V1_5 and the `StorageLedgerKitIDMigration` capsule (the 1.4→1.5
capsule, I-24) carry the SynapseKit rename into populated estates. Root cause:
the vector tier's kit ids are stored values, one schema-version ledger row
each under `VectorKit` and `VectorKitClaims` in every estate, and a store that
finds no row under its declared id replays its ladder from version 0 against
the v6 layout (the v5→v6 rebuild folds every row's generation to 0, fails on
a serving/shadow key collision, and leaves a duplicate ledger row). The
capsule moves both rows to `SynapseKit` and
`SynapseKitClaims` through the new PersistenceKit primitive
`renameSchemaKit(from:to:)`, keeping version and applied-at, and stamps V1_5.
The rewrite runs first in the chain (before the 1.0→1.1 capsule, which opens
the vector store) and the stamp last; the stamp makes a pre-rename runtime
refuse the migrated estate instead of replaying. Floors 1.0 through 1.3 gain
the capsule; floor 1.4 compiles it alone. Both ports.

### 2.13.0 -- 2026-09-03

The index composition policy is a stored estate setting (I-23) and estate
format V1_4 with the `IndexCompositionSettingMigration` capsule (the 1.3→1.4
capsule) reach populated estates through the migration catalog. Root cause:
the policy was chosen per process from `MOOT_INDEX_COMPOSITION` at estate
open, so two processes could index one estate differently and nothing
recorded which policy an estate's rows were built under. Now `wireSubstores`
reads LocusKit manifest key `index_composition_policy` at every open;
`provision`, the catalog's fresh-estate branch, and the capsule seed it once
(the environment's valid policy id, else `.current`); `mootx01 db
composition --set` is the only way to change it and rebuilds every lane in
the same command. Floors 1.0, 1.1, and 1.2 gain the 1.3→1.4 capsule; floor
1.3 compiles it alone. Both ports.

### 2.10.0 -- 2026-09-02

Estate format V1_2 and the `IndexCompositionColumnMigration` capsule. Root
cause: `CorpusIndexStateStore.schemaDeclaration` reached version 3
with an addColumn for `composition_policy TEXT NOT NULL DEFAULT ''`. Populated
estates open CorpusKit only through the composite declarations
(`CorpusSchemaProfile.attachedDeclaration`,
`GeniusLocusKitSchema.estateSchemaDeclaration`), which carry an empty migrations
list; PersistenceKit records the bumped composite version and has nothing to
replay. Fresh estates receive the column from `CREATE TABLE`. This capsule fixes
populated estates by replaying the component kit's own schema ladder: idempotent
via `CREATE TABLE IF NOT EXISTS` + addColumn.

`EstateFormatVersion` gains `v1_2` (Swift) / `V1_2` (Rust);
`current`/`CURRENT` is now `v1_2`. The migration catalog dispatches three paths:
found == 1.0 → run 1.0→1.1 then 1.1→1.2; found == 1.1 → run 1.1→1.2; found
== 1.2 → already current. `SharedContentMigration` stamps `v1_1` explicitly
(not `.current`) so the 1.1→1.2 capsule is never skipped on resume. I-21 added.
Swift package traits: `MigrationV1_1ToV1_2`, `MigrationFloor1_0` (both
capsules), `MigrationFloor1_1` (1.1→1.2 only). Rust features mirror this.
The capsule runs only through the catalog (`GLKMigrationCatalog.prepare` in
Swift, `MigrationChainExt::run_migration_chain` in Rust), which every host open
already invokes; the upgrade command gains no migration step of its own.
`mootx01 upgrade --backfill-only` now exits non-zero when any of its four
data-directory steps fails, and the shared-content reclaim step applies the
ledger declaration before reading it, so an estate that never ran the 1.0→1.1
chain reads as "not pending" instead of failing on a missing table.

### 2.12.0 -- 2026-09-03

The active converter is intent-span v23.2 (`intentSpanV23Attributed` /
`IntentSpanV23Attributed`); the v22 ruleset stays in the library. New
§ DISTILLATION states the active converter and the one currency rule,
`distilledRepresentationIsCurrent` / `distilled_representation_is_current`:
bit 19 set AND converter ID equal AND `distilled_source_digest` equal to the
digest of the row's content. `distillItem` writes the source digest as the
fifth representation column; the sweep, the drain-stage rider, seeding, and
the awaiting-reindex probe key on the rule; the Rust sweep gains the
stale-room bypass the Swift sweep already had. Estate format V1_3 and the
`DistilledSourceDigestColumnMigration` capsule (I-22) carry the column to
populated estates through the catalog every host open already runs; the
upgrade command gains no step of its own. Swift package traits:
`MigrationV1_2ToV1_3`, `MigrationFloor1_2`; floors 1.0 and 1.1 now enable the
new capsule. Rust features mirror this. Both ports.

### 2.11.0 -- 2026-09-02

`runDistilledRepresentationConvergence` (Swift) and
`run_distilled_representation_convergence` (Rust) now use a two-key
eligibility gate for the reindex step. Before this version the gate was:
`regenerated > 0`. After this version the gate is:
`regenerated > 0 || awaiting > 0`, where `awaiting` is the count of drawers
whose `distilledAt` is strictly newer than their corpus index row's
`updatedAt` (or whose index row is absent). This detects the mid-run crash
scenario: sweep committed, process terminated, reindex never ran. Equal
timestamps (sweep and reindex share the same `now`) evaluate to zero (the
drawer is fully indexed). LocusOnly estates always return awaiting == 0 (no
corpus index to check).

New function `distilledRepresentationsAwaitingReindex(handle:)` (Swift) and
`distilled_representations_awaiting_reindex(handle:)` (Rust) expose the
second eligibility key directly for callers that need to probe it without
driving the full convergence step.

New LocusKit accessor `drawersWithRepresentations()` (Swift and Rust):
projection-only query (`id` and `distilledAt`) over active, non-empty
drawers where bit 19 (`hasCurrentRepresentation`) is set. No content
hydration. New CorpusKit accessor `allIndexStates()` (Swift and Rust):
all non-cursor corpus index state rows, keyed by contentID.

### 2.9.0 -- 2026-09-02

The stored distilled representation is produced by ContextDistillLib
(DECISION_CONTEXTDISTILLLIB_2026-09-02). `distillItem` hands the
verbatim content and the categorizer trailer computed from that content to
the intent-span converter and stores its text; the converter ID
(`GeniusLocusKit.distillationConverterID`) is written to
`distilled_pipeline_version` and is what every eligibility check compares,
so a converter bump regenerates every legacy row lazily through the sweep
and eagerly through the Redistill recipe. The coreference stage is gone:
the representation is exact source text by contract. The structural
fingerprint lane is unchanged (feature matrix, not text). The token count
stored is the library's estimate. `reindexCorpus` rebuilds every derived
lane after a redistill because the lexical lane admits trailer tokens
scanned from the distilled text. Both ports.
### 2.8.0 -- 2026-09-02

§ 16.1 concurrency lanes: the Swift pass keys its
concurrent lanes by the resolved engine's identity, never by minter id, so
every minter sharing one engine shares that engine's `maxConcurrentMints`
budget; a width-1 engine stays serial across any number of active minters.
Lanes for distinct engines still overlap. Minters no engine serves keep a
width-1 lane of their own. Rust is unchanged (serial loop, one engine).

### 2.7.0 -- 2026-09-02

§ 16.1 provenance guard: the pass persists a pair only
when the pair's minter id equals the minter identity of the engine that
would serve it; mismatched pairs are counted skipped, stay in debt, and are
logged once per distinct minter id per pass. Identity-less engines (no
engine, the Swift harness `CommandEngine`, the Rust MOOT_MINT_CMD seam)
leave the pass unguarded. Same rule in both ports. Activation state is
untouched; a startup reconciliation of stale identities remains an
operator ruling.

### 2.6.0 -- 2026-09-02

§ 16.1 batch ceiling: one AdornmentPass invocation
never fetches more than `ADORNMENT_PASS_MAX_BATCH_SIZE` (5000) pairs; the
entry point clamps every caller's request in both ports, so a
caller-supplied batch size can never turn one call into an estate-wide
scan. The dark harness tools that drive the pass dispatch only behind the
`MOOTX01_MINT_TOOLS=1` launch gate (ARIA_MCP_INTERFACE 2.5.0).

### 2.4.0 -- 2026-08-31

Adornment row frames are minter-homogeneous: the pass buckets batchable
debt pairs per minter id before chunking into frames, and each frame is
answered by the engine resolved FOR that minter (multi-model mode routes
minters to dedicated engines; single-model resolution is unchanged). A
frame whose engine does not speak the row transport falls only its own
pairs to the single-record path: transport support is per engine,
never process-wide. Single-record generation passes the pair's minter
id through the miner seam.

### 2.3.0 -- 2026-08-28

Operator ruling 2026-08-28: default minters run inline.
§16 gains the platform-default registration contract: every production
estate open registers the platform-default minter ACTIVE (Swift
apple-fm via the resident GoldMiner; Rust the candle quantized recipe)
through an upsert that never retoggles an existing row's is_active:
an operator's deactivation survives reopens. Pass generation resolves
through the resident GoldMiner engine chain (installed engine → platform
default → MOOT_MINT_CMD → none, with the deterministic mechanical
fallback guaranteeing a non-blank drawer always mints). The Rust port
runs one pass batch per dreaming cycle; both ports expose the dark
harness tools for audition minting.

### 2.2.2 -- 2026-08-26

§16.2 records the LocusKit sensitivity gate on the active-adornment
read: Restricted/Secret drawers contribute no adornments to
composition (2026-08-26). No GLK code change: the gate
lives in LocusKit's joined batch read.

### 2.2.1 -- 2026-08-26

Hedging-vocabulary sweep (operator ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 2.2.0 -- 2026-08-26

#72: the provisioned embedding-provider model-ID table gains
`"neural-embed-v1"` → `NeuralEmbedProvider` (engine-neutral; NLTagger word
tokens mean-pooled over NLEmbedding word vectors, unnormalized; Swift only,
`#if canImport(NaturalLanguage)`; opt-in only: the default ensemble and the
absent/unknown-key guarantees are unchanged). Rust-divergence prose updated:
the engine-neutral backend now exists as a standalone maintainer-tooling
crate (renamed from the engine-leaking `candle-spike`); GLK Rust remains
provenance-only. Engine names removed from spec prose: the inference engine
is an invisible backend detail. Additive (MINOR).

### 2.0.0 -- 2026-08-25

Replaced the scalar, bitmask-selected AdornmentPass with per-active-minter debt
processing over LocusKit's normalized store. Defined zero/one/many runtime
activation, failure isolation by pair, batched active-adornment projection for
the ARIA result composer, and identical active-set use by synthesis.

### 1.50.0 -- 2026-08-24

Additive:

`recallUnionBest` now implements a **windowed tie-resolution algorithm** at
the MMR presentation boundary. The algorithm operates in two phases:

- **Phase 1**: select 2N candidates via MMR, sort by `(score DESC, subject ASC)`.
- **Phase 2**: if a tie straddles the cut at position N, continue MMR to 4N:
  - If a score break is found within 4N: return the group above the break.
  - If the pool is **fully exhausted** before 4N: return the whole pool (deliberate
    expansion; pool-exhaustion is a deterministic answer, not a degradation).
  - If no break and pool has more items: return the **determinate prefix** (items
    unambiguously above the tie group) and append `"tie.nonDeterminate"` to
    `GLKRecallResult.degradedStages`.

`recallCorpusOnly` applies `(score DESC, subject ASC)` sort to its output before
returning, matching the unionBest presentation order.

Both the Swift and Rust ports implement the algorithm. The `tie.nonDeterminate`
sentinel is a string in `degradedStages` (no new struct field) so the AriaMCP
layer can surface the steering message without a breaking API change.

The `limit` parameter now specifies a **relevance floor**, not an exact count:
equal-scored results at the boundary are all returned, so the actual count may
exceed `limit` (pool-exhaustion case) or be below `limit` (non-determinate case).

### 1.47.0 -- 2026-08-22

Additive (front-door family: DoorManifest + door-config manifest key):

`DoorManifest` is the fourth optimizer-owned manifest key in the estate
config family, joining `lane_weights`, `recall_tuning`, and
`embedding_provider`. The manifest key is `"door_config"` and the value is
a JSON object `{"scoring":"<rawValue>"}`.

`GeniusLocusKit` actor gains two public methods:
- `provisionDoorConfig(_:for:)`: stores the `DoorManifest` emitted by
  the quality optimizer after a full-coverage arm comparison.
- `provisionedDoorConfig(for:)`: reads back the config, or `DoorManifest.default`
  (scoring = `matrixAware`) when absent. Fail-quiet: unknown scoring strings in
  stored JSON also return `.default`.

`RecallDirector` gains the `doorConfigMetaKey` static constant and a
`provisionedDoorConfig(estate:)` method (called by VerbSurface on every
`moot_memory_search` when neither `door` nor `scoring` is explicit).

Rust `EstateCoordinator` gains `DOOR_CONFIG_META_KEY`, `provision_door_config`,
and `provisioned_door_config` (after `apply_provisioned_embedding_provider`).
`DoorManifest` struct with custom serde helpers (GLKRecallScoring has no serde
derive; the helpers use `raw_value()`/string-match round-trip).

No estate migration required: absent key degrades to `matrixAware`.
The product never computes or overrides the selection (benchmarker/optimizer
split). ARIA_MCP 1.49/1.54 documents the `door` argument that consumes this.


### 1.46.0 -- 2026-08-21

Float-metric presets: two new named presets added to the `RecallShape` roster on
both ports. `float-l2` sets `floatMetric = "l2"`; `float-dot` sets
`floatMetric = "dot"`; all lane weights remain neutral (identical fusion to
`balanced` except for the float-lane distance function). Mirrors the
`jaccard`/`binaryMetric` pattern: only the distance function changes.

`presetNames` / `PRESET_NAMES` grows from 27 to 29 entries. The `moot_recall_shaped`
MCP tool picks up the two new names automatically (the tool description embeds the
roster at construction time from `RecallShape.presetNames`). Conformance gated on
both ports: `RecallShapePresetTests.swift` (count now 29) and
`recall_shape_presets.rs` (count now 29). MCP acceptance tested in
`RecipeToolsTests.swift` (`testShapedRecallFloatMetricPresetsAccepted`) and
`dispatch_tests.rs` (`recall_shaped_float_l2_preset_is_accepted`,
`recall_shaped_float_dot_preset_is_accepted`).

### 1.45.0 -- 2026-08-21

Float unlock: `RecallShape` gains `floatMetric` (string, default `"cosine"`,
accepted values `"cosine"` | `"l2"` | `"dot"`; unknown values degrade silently to
cosine; Codable-additive: absent key decodes to `"cosine"`, never throws).

The metric is threaded through the full float/dense-lane query chain:
`RecallDirector.floatMetric(for:)` → `CorpusContentEngine.floatNearestPerSignal` /
`floatFarthestPerSignal` / `floatNearestPerSignalWithDiscrimination` →
`VectorStore.findNearestFloat` / `findFarthestFloat` → both code paths
(ramResident `FloatBruteForceIndex.search(metric:)` and diskBacked
`_floatScanFromTable` with inline per-metric distance dispatch).

Rust twin: `RecallShape.float_metric: String` field, `with_float_metric` builder,
`float_metric_for(shape:)` mapping fn in `coordinator.rs` that routes to
`FloatMetric::Cosine` / `L2` / `Dot`; threaded into `CorpusContentEngine` and
`VectorStore` float lane functions.

Conformance gated on both ports:
- Swift: `RecallShapeFloatMetricTests.swift` (12 tests): GOLDEN PIN (absent key
  and explicit "cosine" produce byte-identical top-1), unknown degradation, l2/dot
  selectability with rank-divergence fixture.
- Rust: `recall_shape_float_metric_parity.rs` (8 tests): same three gates.

Additive. `floatMetric` absent → `"cosine"` → behaviour byte-identical to pre-1.45.0.

### 1.44.0 -- 2026-08-21

Embedding-provider manifest key consumption at wire time.

`wireSubstores` now reads the `embedding_provider` manifest key (written by
`provisionEmbeddingProvider`) at estate-open time and augments the embedding
ensemble. The single seam call site covers both `provision` and the serve
entry paths (`wireGLKSubstores`).

- `"apple-nl-v1"` → appends `.nlEmbedding(provider: AppleNLProvider())` to the
  base ensemble (Swift, `#if canImport(NaturalLanguage)` gate; no-op on
  non-Apple platforms).
- Absent key / empty value → ensemble unchanged (byte-identical to pre-1.44.0
  behavior; no side effects for every existing estate).
- Unknown model ID → `OSLog.warning` (ID + estate UUID), ensemble unchanged.

Rust: `apply_provisioned_embedding_provider` added to `EstateCoordinator`.
Reads the key; emits one provenance line to stderr when the key is non-empty;
returns without modifying any ensemble. Called from `EstateCoordinator::provision`
after wiring. Sanctioned divergence: Rust never selects an ML provider
(NaturalLanguage unavailable on Linux/Windows target platforms).

Additive. Zero existing callers affected.

### 1.43.0 -- 2026-08-20

- P3a: `AnomalySweepSignal` wired as signal 11 in the default standing-signal
  set, both ports. `registerDefaultStandingSignals` gains an `anomalyCycle`
  parameter (default no-op) that is forwarded to `AnomalySweepSignal.spec`.
  The standing-signal inventory table updated to 12 rows. Rust: new
  `brain/signals/anomaly_sweep.rs` and `brain/anomaly_flag_sweep.rs`; Rust
  `EstateCoordinator::anomaly_flag_sweep` implements the O(n²) per-room
  cohesion sweep over char-3-shingle Jaccard z-scores, mirroring the Swift
  twin. LocusKit Rust gained `Estate::set_anomalous_flag` (trait + InMemory,
  SQLite, PostgreSQL impls). `§11.18` now "Swift-only" note removed: both
  ports are parity-tested via `standing_signals_parity.rs` (23 tests) and
  `AnomalySweepSignalTests.swift` (7 tests).

### 1.42.0 -- 2026-08-20

- M4 single-derivation: the recall director is now the sole site that calls
  `QueryLatticeAnchor.derive(from:)` / `query_anchor()`. The result is stored
  on `GLKRecallResult.queryLatticeAnchor` / `query_lattice_anchor`. Callers
  MUST NOT re-derive the anchor from the query text; they read it off the
  result. This closes the two-path duplication between the GLK sketch
  compilation and the CognitionKit recipe layer. `locusOnly` and unanchorable
  queries carry `nil`/`None`.

### 1.40.0 -- 2026-08-20

- §11.18 anomalous-flag recall prefilter. Two new surfaces:
  1. `GLKRecallRequest.anomalousFilter: Bool?` (nil = passthrough, true =
     anomalous-only, false = exclude-anomalous): admission gate applied
     centrally in `recall`/`recall_scored` BEFORE scoring, after all lane
     results are collected. Hits without a hydrated drawer pass through
     unconditionally. Rust: `with_anomalous_filter(filter: bool) -> Self` builder.
  2. `GeniusLocusKit.anomalyFlagSweep(handle:threshold:now:) async throws -> Int`:
     room-cohesion maintenance sweep that computes each drawer's mean
     char-4-shingle Jaccard similarity to its room peers (SubstrateML
     `ShingleSimilarity.similarity`), derives z-scores
     (`AnomalyDetection.zScore`), and sets/clears bit 26 (`isAnomalous`) on
     each drawer. Rooms below `anomalySweepMinRoomSize` (3) have bit 26
     cleared on all members. Default threshold 2.0 (≈ −2σ). Returns count
     of changed drawers. O(n²) per room; idempotent (skip-write when bit
     already correct). Deterministic: `now` threaded from the caller.

### 1.38.0 -- 2026-08-20

- Attributed reward-cycle traces. The recall-trace
  write moves from the inner locus frame to the director's central
  writer in `recall`/`recall_scored`: for external-origin requests the
  director writes one trace row per SURFACED hit (capped by
  `traceLimit ?? limit`) carrying the fused score, `door` (from the
  request), `composition` (request's, else "<mode>/<scoring>"), and
  `laneRanks` (the target's 1-based rank in each lane's final
  pre-fusion candidate list, packed via
  `RecallTraceItem.packLaneRanks`). Before this change, fused lanes traced the
  locus scan's leading rows, which need not match the fused result:
  the re-homing is a fidelity fix. Internal-origin behavior unchanged
  (zero trace rows, B-10a). A trace-write fault stays fail-closed and
  surfaces as degraded stage "recall.trace_write_failed".

### 1.28.0 -- 2026-08-13
GLK supplies `EstateThetaBasisRetrainHook` to NeuronKit's `AutonomicGovernor` at
composition time. The hook's `retrain(now:)` implementation calls
`GeniusLocusKit.reindexCorpus(handle:now:)`: the existing public reindex surface.
No new GLK public API; the composition wiring is in `AutonomicGovernor.swift`.
No invariant change: `reindexCorpus` already existed and its contract is unchanged.
See NEURONKIT_SPEC § 12.6.1 for the hook design.

### 1.27.0 -- 2026-08-13

- C3 reindex-completion marker: the reindex chokepoint (`reindexMissing`
  tail in Swift `EncodeIntake`; the `moot_reindex` completion tail in the
  Rust vertical) seals one estate-anchored `reindexComplete` marker per
  completed backfill, flag-gated with the A2/A3 markers
  (`MOOTX01_ENCODE_MARKERS`). Marker failure warns and never fails the
  reindex. Alongside it, the composition layer exposes the estate-wide
  audit page (`auditEvents(_:after:limit:)` / `audit_events`) (handle
  validation plus the LocusKit pass-through) as the C3/A6
  timing-derivation paging seam for `moot_timing_report`.

### 1.26.0 -- 2026-08-13

- Audit-marker recording (A2/A3): the encode drain worker seals one
  `encodeComplete` marker per drain unit and the dreaming seam brackets
  each cycle with `dreamStart`/`dreamEnd`, both flag-gated by
  `MOOTX01_ENCODE_MARKERS` (default ON; `off` disables both: one
  recording facility). Markers are best-effort: a marker failure never
  fails the drain or the cycle. An artifact built with recording off
  cannot yield INGEST/CYCLE timings and must fail loudly at measurement
  rather than report nothing.

### 1.25.0 -- 2026-08-07

New § TIERED_CONTRADICTION: the three-tier contradiction
taxonomy (`ContradictionTier` 1/2/3, typed proof, structural lexical
cue, value divergence), the `tieredContradictionSearch` read verb
(synthesis + single-tier modes, one shared lexical retrieval pass,
topK clamp 50, Elevated ceiling filter), the extended
`proposeConflictTunnels` all-tier filing pass with tier-keyed labels
and the decline matrix, the review ladder
(Rejected/Proposed/Endorsed/Accepted; `endorseTunnel` /
`objectToTunnel`; endorse never activates, user-only activation),
and `ReviewQueueRanking`.

### 2.1.0 -- 2026-08-26

Associate-sweep ladder cut (operator ruling): each probe's kNN neighbour
list is truncated only on a DISTANCE BOUNDARY, never inside a tie
group. Rungs with `units` = the neighbour budget: fetch units×3 and
cut at the first boundary at or after `units`; else fetch units×6 and
look again; else cut at the last boundary INSIDE `units` (the longest
determinate prefix); else (the whole pool is one tie group) the
probe contributes ZERO pairs and the sweep report's new
`nonUniqueProbes` count records it (surfaced on the dream association
line). An exhausted pool (store returned fewer rows than requested) is
complete and returned whole. Rationale: candidates with byte-identical
vectors tie on distance AND content hash, so a mid-group cut falls to
the per-run random UUID, per-run stable but not cross-run stable
(REPLAY_DRIFT_RCA 2026-08-26); the ladder makes the association pair
set identical across independent provisionings of the same content.
`AssociateSweepReport` gains `nonUniqueProbes` ↔ `non_unique_probes`
(both ports). Behavioral (MINOR).

### 1.24.0 -- 2026-08-05

Dream associate step: the vector-similarity pairing runs as an
on-demand verb (`associateSweep` ↔ `associate_sweep`) sharing one
implementation with the standing signal (ProximityScanCore ↔
proximity_scan_candidates). Coverage: a probe limit, or None/nil for
the full estate (post-import recovery for pairs the one-sided recency
window can never examine: two dormant items associate only through a
full-coverage sweep). A store-less estate reports zeros, never errors.
Probe order is recency with id tiebreak, so same-seed estates write
the same associations.

### 1.23.0 -- 2026-08-05

- **1.37.0 (2026-08-20)**, MatrixTier gains DECAYED O/T projections (§8.13) beside the canonical Int64 counts, per-contribution exp(−age·ln2/τ) at the maintenance pass clock (τ_O 60d co-activation, τ_T 30d temporal, §6.8), recomputed IN FULL every rebuildDerivedAccelerators (exp-factor composition is not fp-associative, so no incremental merge). Codable/snapshot additive; encoded only when computed. RecallShape.matrixWeighting ("counts" default | "decayed") switches the matrixAware read: arm surface only, defaults byte-identical. Rust twin mirrors (projections in-RAM, recomputed on load path; binary snapshot carries counts only). The Rust-only dead MatrixTier::apply_decay (zero call sites, O 365d/T 90d contradicting §6.8) is REMOVED: superseded by this design.

- **1.36.0 (2026-08-20)** (Pipeline p2.3-det) coreference resolution: the per-item sweep resolves THIRD-PERSON pronouns in the distilled rendering against a session antecedent pool (anchored entities of up to 5 preceding same-room items within 30 min, categorizer selection rules). Substitution fires only when the pool holds exactly one compatible-class candidate (thing vs person via Q5 ancestry); "her" is excluded (object/possessive ambiguity); the verbatim body and trailer facts are untouched. Single-item distill callers pass an empty pool (identity); the version bump retroactively re-distills via the bit-19/version sweep.

- **1.35.0 (2026-08-20)**: Provisioned lane weights: the estate manifest key `lane_weights` carries OPTIMIZER-OWNED default per-lane weights (JSON, lane key → signed float). The recall path resolves every lane-weight read with shape-explicit > provisioned > neutral-1.0 precedence: fixed RRF lanes, dense per-model modifiers, and union column multipliers alike. Absent/malformed provision fails quiet to today's neutral fusion. The product only consumes; the quality optimizer emits (benchmarker/optimizer split).

- **1.34.0 (2026-08-20)**: Consolidation composeAndDistill threads per-sentence constituent timestamps (offset-mapped over the joined cluster text) into DistillationInput, activating the pipeline's TypedDecayWeighting branch for cross-item clusters (SUBSTRATEML_SPEC § 5.24.1). The per-item sweep keeps nil timestamps on purpose: one item's sentences share a single timestamp, so equal ages cancel (wdf ≡ df). Sentence segmentation is unchanged; unlocatable sentences fail quiet to the uniform branch.

- **1.33.0 (2026-08-20)**, QueryLatticeAnchor: public query-side §8.3 lattice-anchor derivation using the categorizer's own selection rules (multi-word phrase pre-pass over the vendored labels, then the first anchoring noun, same pinned stopwords, min length, and root-class skip). Returns the drawer-space FDC code + Wikidata Q-ID; unanchorable queries return the empty anchor. Rust twin brain::enrichment_stage::query_anchor.

- **1.32.0 (2026-08-20)**: RecallShape gains `binaryMetric` ("hamming" default | "jaccard"; unknown degrades to hamming; Codable-additive via custom decoder) applied to the engram and distillation-fingerprint lanes of the scored path. New shaped preset "jaccard" (21st): identical fusion, Jaccard set-overlap scoring on the binary lanes.

- **1.31.0 (2026-08-20)** (Pipeline p2.2-det: multi-word entity pre-pass) greedy longest-match (5..2-word n-grams) against the vendored multi-word labels before single-token anchoring; matched tokens consumed. Contract change → lazy re-distill.

- **1.30.0 (2026-08-20)** (Distillation pipeline p2.1-det: the categorizer prefers the vendored Wikidata facts when the anchor carries a Q-ID) kind from the first QIDClosure taxonomic ancestor label, place + country from P17, with the FDC frame label retained as the fdc fact and kind fallback. Rendering contract change → version bump re-distills lazily.

- **v1.29.0 (2026-08-20)**, Distillation pipeline contract p2-det (DECISION_DENSE_LANE_ENRICHMENT): the p1 rendering gains a deterministic categorizer trailer, HMM noun classification → EideticLib FDC anchor (root class "000" skipped) → frame label + first-ancestor label, rendered in grammar v1 (labels comma-truncated to stay grammar-safe), capped at 6 deduplicated facts. Facts derive from the VERBATIM content; the trailer rides the distilled lane only, where CorpusKit's trailer lexical supplement admits it to BM25. distilled_token_count now measures the enriched rendering. The version bump re-distills estates lazily via the existing sweep.

- **VectorSimilaritySignal probe window parameterized.**
  `spec(...)` gains `probeLimit: Int = defaultProbeLimit` (Swift) /
  `probe_limit: usize` (Rust) controlling how many item IDs are sampled
  from the VectorStore on each five-minute pass. Default 50 keeps
  resident behavior byte-unchanged. `defaultProbeLimit` (Swift) /
  `DEFAULT_PROBE_LIMIT` (Rust) replace the formerly private
  `maxProbeCount` / `MAX_PROBE_COUNT` constants.
  **One-sided probe window documented:** probes are recency-sampled
  (newest first) while neighbors are searched across the whole estate.
  Two dormant old items never pair unless one was probed while recent:
  widening `probeLimit` relieves this constraint. Expected callers:
  dream associate step, benchmark protocol v2.
  SPEC section §VectorSimilaritySignal updated to describe the
  parameterized probe limit and one-sided window limitation.

### 1.22.0 -- 2026-08-04

- **B-2a partial-expunge scope.** Step 1 is documented as
  returning the full `ExpungeOutcome` (unsealed event + refused sibling
  ids); step 2's vector fan-out is scoped to actually-scrubbed members
  (refused accepted siblings keep content AND vectors); the verb returns
  the new `ExpungeVerbOutcome`, and the binding invariant is recorded: no
  layer reports success for an expunge that refused a sibling.
  `defragVagueItem` / `defrag_vague_item` raise
  `.underlyingEstateFailure` on a partial vague cascade. Stale
  `sealAudit:` phrasing on the Swift step-1/direct-caller paths corrected
  to the shipped two-method surface.

### 1.21.0 -- 2026-08-03

Deterministic Contradiction Projection (DCP M2-M6). The Brain layer
gains the typed proving lane over KGFacts: projection (active facts on
registered dimensions become ConflictSignatures; exclusions counted,
never dropped), the in-memory (key, dimension) coordinate index with a
per-bucket cap and truncation diagnostics, the pure sweep
(project → index → evaluate; accepted ACTIVE supersedes tunnels convert
overlap to HistoricalSuccession), typed tunnel proposals (proven
findings file PROPOSED contradicts tunnels labeled
`dcp: <rule>@<version>`; live pairs suppress; a withdrawn typed
rejection is durable per rule@version: a version bump files a new
instance; withdrawn lexical guesses never suppress typed proofs), the
controlled meeting-decision filing seam (dcp-meeting-v1 grammar,
replay-safe deterministic fact ids, ACTIVE filing posture), and
Replaces-reference supersession filing. Everything is a pure
read except the explicitly write-labeled proposal/filing verbs.

### 1.20.0 -- 2026-08-02

Rider-default ruling: the Apple subject rider is ON BY DEFAULT at the
HOST layer, `mootx01 serve` auto-registers the miniLLM producer unless
`MOOTX01_SUBJECT_RIDER=0` (`mootx01 install --subject-rider-off`);
model unavailability logs and continues. Kit semantics are unchanged
(GLK never auto-registers at open). Dreaming DISPATCHES the backfill:
every dreaming trigger (moot_dream verb both ports; the mootx01 dream
command) runs one bounded subject sweep after its cycle when a producer
is registered and debt is non-zero. The benchmarker's encode-barrier
denylist gains `subject_backfill` accordingly.

### 1.19.0 -- 2026-08-02

Apple miniLLM subject rider (progressive recall PR-10): the sanctioned
miniLLM feature's first landing, single-function by doctrine (subjects
only). `MiniLLMSubjectProducer` runs on the first-party on-device
Foundation Models surface (Apple-first, migrate-when-able), gated by
`canImport` + availability; output post-passed and admitted ONLY
through the SubjectRegister gate (a misbehaving model degrades to
no-op). Enablement is user-settable via `enableAppleSubjectRider(for:)`
(the tagger precedent: never silently mandatory; nothing
auto-registers, pinned by the dark-default tests). Trust ladder:
`SubjectProducer.regeneratesPipelines` (default empty): the Apple
rider regenerates only consolidation-v1/seed-v1; ai-v1 rows are never
overwritten. Rust: `regenerates_pipelines` trait default; lane still
dark. Verified live on-device where the model is present (conditional
test).

### 1.18.0 -- 2026-08-02

Subject-backfill rider seam (progressive recall PR-09; SIBLING lane to
distillation: the lane-name reservation pre-decided the shape, flagged
for review). The coordinator carries a per-estate `SubjectProducer`
registry; `subjectBackfillSweep` runs bounded deterministic batches
(produce → SubjectRegister-validate → setSubjectRepresentation),
refuses while no producer is registered, and skips inadmissible output
without storing it. The `subject_backfill` drain lane renders ONLY
while a rider is registered (barrier safety; the benchmarker non-gating
denylist gains the name in the change that first enables a rider). The
Rust lane is DARK: seam compiled, no producer ships, gate pinned by
test. No producer ships in Swift either: the Apple miniLLM producer is
the PR-10 rider.

### 1.17.0 -- 2026-07-30

Migration circuit breaker (issue ee#49) for `runSharedContentMigration`.
After `sharedContentCircuitBreakerThreshold` (= 3) consecutive identical
failures (same `SharedContentMigrationError.briefDescription` at the same
committed `SharedContentMigrationState`) the migration is parked and
`runSharedContentMigration` throws `SharedContentMigrationError.migrationParked`
on all subsequent calls, preventing moot-mgr from respawning into the same
fatal error at 100 % CPU. A code-version change (the compile-time
`sharedContentMigrationVersion` token) auto-clears the park, giving the
updated binary a fresh attempt without operator intervention. The explicit
operator path is `clearParkedSharedContentMigration(handle:now:)`. The
observable state is queried via `sharedContentMigrationIsParked(handle:)`.
Circuit-breaker state is stored as an optional `circuitBreaker` field in the
migration record (backward-compatible: old records decode with `nil`).
Both Swift and Rust ports ship identical behavior gated by the same threshold.

### 1.16.0 -- 2026-07-20

- Established one canonical GLK content row: LocusKit owns Drawers and GLK
  injects a LocusKit-backed content source into CorpusKit.
- Made CorpusKit passage/chunk production dark in GLK and changed Corpus
  retrieval/vector identity to `Drawer.id` directly.
- Replaced the legacy chunk-owner translation lane and broad vector teardown
  language with Drawer-keyed indexing and ownership-scoped deletion.
- Added the pre-1.1 migration gate: remove redundant Corpus copies, rebuild
  derived state, verify, then enable the Corpus lane.

### 1.14.0 -- 2026-07-16
MX-TAB dataset surface documented (shipped 2026-07-11/12, not previously
in the spec): added `§ DATASET_STORE_ACCESS` covering the
`datasetStore(for:)` accessor seam and the layered content fingerprint
contract (`computeDatasetSignatures`: Tier 1 table SHA-256, Tier 2
per-column SHA-256, byte-identical preimage both legs).

### 1.13.0 -- 2026-07-12
VectorSimilaritySignal corpus lane (both ports at parity): the signal spec
gains an optional `corpus` parameter
(`spec(vectorStore:modelID:proximityThreshold:corpus:)` /
`spec(vector_store, model_id, proximity_threshold, corpus)`). When the
estate has a registered Corpus, the five-minute pass ALSO mines the
chunk-keyed corpus vector lane (the only row population production
estates hold) mapping chunk kNN hits back to owning drawers via
`Corpus.sourceIDs(forChunkIDs:)` / `source_ids_for_chunks` and collapsing
same-drawer chunk pairs, so every `AssociateFrame` carries drawer ids.
Previously the signal scanned only drawer-keyed rows under its modelID and
silently emitted nothing on real installs (same defect class as the
contradiction hunter's corpus-lane fix, ad0b215b).
`registerDefaultStandingSignals` forwards `corpusKits[handle]`; the Rust
governor forwards `EstateCoordinator::corpus_for` (promoted to `pub`)
through `default_standing_signal_specs` (new third parameter). Tests:
Swift `corpusLaneEmitsDrawerLevelAssociations` (asserts the persisted
association endpoints are the owning drawers) ↔ Rust
`corpus_lane_emits_drawer_level_associations` (asserts same-drawer chunk
pairs collapse to exactly one cross-drawer associate).

### 1.12.0 -- 2026-07-09
AUDIT-ALERT-RESTORE (the option-1 ruling). `UnifiedAuditLog` gained
`rejectedEntryCount` (Rust `rejected_count()`): a monotonic counter,
excluded from structural equality, incremented at the same `add`
ingress choke point that already rejects content-hash-mismatched
entries (I-11). No change to the rejection defence itself; this is
observability only, added because the ingress rejection of 5101e112
had made NeuronKit's audit-chain integrity monitor's alerting
structurally unreachable (a rejected entry never reaches
`AuditChainVerifier`, so the chain walk always reported vacuously
valid). I-11 and B-9/B-10 updated to describe the current ingress path
(`auditLog(for:)` / `currentAuditLog(in:)`, under the storage-residency rule:
the doc previously named the removed `feedAuditLog(for:)`
per-drawer walk) and the new counter. See NEURONKIT_SPEC.md § 9 C-4/C-12.

### 1.11.0 -- 2026-06-28
Security fixes: two correctness and safety invariants added.

**G5: Wing-scoped topology privacy (`recallTunnels`)**
`recallTunnels(_ handle:, wing:)` previously called `provider.treeEdges(scope: nil)` and
stamped ALL returned edges with the queried wing's label, leaking foreign-wing node IDs into
every wing's tunnel stream. The fix resolves child node IDs against `estate.resolveNodeNames`
and retains only edges whose child maps to the queried wing. Root→wing structural nodes are
excluded (they resolve to the estate root, not the queried wing); only room-level containment
edges are emitted. The G1 read-once invariant is preserved: `treeEdges` is still called
EXACTLY ONCE; `resolveNodeNames` is a separate NodeStore read.
New test: `nodeTreeNative_g5_wingScoped_foreignEdgesExcluded` (Swift) verifies disjoint
containment sets across two real wings.

**G6: `reindexMissing` unbounded fan-out cap**
`reindexMissing` now caps total enqueued jobs at `GeniusLocusKit.reindexMaxJobs` (10 000,
`EstateCoordinator::REINDEX_MAX_JOBS` in Rust). Large estates (200k+ drawers) previously
could flood the encode queue in a single call, starving live captures. Callers repeat the
call to continue backfill; the cap is a per-call ceiling, not a total lifetime ceiling. The
existing `enqueueChunk` constant (1 024) remains the per-fsync unit and is unaffected.
New tests: constant value assertion + cap enforcement test (both ports).

### 1.10.0 -- 2026-06-25
Additive (T1: encode mode): `setEncodeSpeed(_:for:)` forwards an import's
declared encode SPEED (foreground/background) onto the estate corpus drain. Pure
orchestration: no new verb, no mutation of stored state, no byte-identity
change; the speed governs only the drain's embed concurrency (size-gated write
strategy is unaffected).

### 1.9.0 -- 2026-06-25
Additive (T6: drain status): new public `drainStatuses(_:)` accessor + the
`DrainStatus` value type. Read-only aggregation of the estate's long-running
background drains (today only the corpus encode drain), assembled by observing
each drain's frontiers via `Corpus.ingestQueueDepth`. Validates the handle
(`EstateNotOpen` on a stale handle). No new verb, no mutation, no change to
byte-identity; backs the `moot_drain_status` MCP tool.

### 1.8.0 -- 2026-06-22
GLK_BATCH1: `captureBatch(_:_:)` now delegates to `Estate.captureBatch` (LocusKit
B-1a) instead of opening `rowStore.beginTransaction()` then calling per-item
`capture()`. SQLiteBackend tracks open transactions via `inTransaction`; the old
pattern threw `StorageError.transactionConflict` on any SQLite estate. The new
path opens ONE `storage.transaction()` for all fresh-lineage drawers via
`DrawerStore.insertFreshBatch`, falls back to per-item `addDrawerCovered` for
supersession frames, and runs post-insert coverage identical to single-item
`capture`. BM25/vector lanes remain dark until `moot_reindex` / `moot_dream`.

### 1.7.2 -- 2026-06-19
One-door FDC classification seam: `capture(_:_:mode:)` /
`capture_with_mode` now classifies the `latticeAnchor.udcCode` at the seam before
filing the drawer, when the incoming frame carries the canonical unclassified sentinel
`"000"` (the UDC three-digit root) and non-empty content. Classification runs
`EideticLib.lookup` / `Fdc::encode_anchor` (deterministic, pinned LatticeLib
artifacts). Callers that previously classified per-call (file_memory's direct
`FDC.encodeAnchor` / `Fdc::encode_anchor`, vault import's `EideticLib.lookup`) have
been simplified to pass the `"000"` sentinel; the seam is the single classification
site for all capture paths. An explicit non-sentinel `udcCode` on the incoming frame
is preserved unchanged: the seam does not override a pre-classified anchor. When
content is UNRESOLVED (no FDC code returned), the sentinel remains so the drawer
files cleanly. The canonical sentinel is corrected from the incorrect child node
`"000.000"` to the UDC root `"000"` in all sentinels, test helpers, and comments
across the codebase.

Invariant (one-door): two capture behaviors are equal ONLY if they traverse the SAME
functional call tree. All call sites, `moot_file_memory`, vault import
(`DrawerMapping.makeCaptureFrame`), and branch promotion, funnel through
`capture(_:_:mode:)` / `capture_with_mode`, which is now the sole FDC classification
site. Parity: `GeniusLocusKit/Intake/EncodeIntake.swift` (Swift) and
`GeniusLocusKit/rust/src/intake.rs` (Rust); test parity in
`FdcCaptureTests.swift` / `error_message_and_fdc_tests.rs`.

### 1.7.1 -- 2026-06-19
Additive (FINDING-1b cluster C): `tombstonedLineageIDs(_ handle:)` added to the GLK verb surface (B-1-compliant passthrough for VaultKit). Delegates to `Estate.tombstonedLineageIDs()` → `DrawerStore.tombstonedLineageIDs()`, which issues a storage-tier `.isNotNull(tombstonedAt)` predicate and reads `lineageID` from raw rows without a full decode: deliberately avoiding timestamp-format parsing, which is sensitive to the format difference between `ISO8601DateFormatter()` (no fractional seconds, used by `expungeGated`) and `LKISO8601` (fractional seconds). Returns `Set<UUID>` of cluster C lineage IDs. Parity: `EstateCoordinator::tombstoned_lineage_ids` in the Rust port.

### 1.7.0 -- 2026-06-17
Added invariant I-16 (composite schema version = sum of component versions, derived in both ports): after the the forward-compatible ext-slot contract `ext` pre-provisioning the composite is 7 (LocusKit v2 + SynapseKit v3 + CorpusKit/BundleStore v2). The `grants` table gained the the forward-compatible ext-slot contract `ext` forward-compat slot. Pre-ship pre-provisioning during the 1.0.0 free-migration window.

### 1.6.1 -- 2026-06-17
Clarification: noted that the Rust port now mirrors the
`glkFingerprintsCaptured(in:window:)` method contract as
`EstateCoordinator::glk_fingerprints_captured(handle, start_epoch, end_epoch)`
(forwarding through `Estate::fingerprints_captured_in`), so the Moment lens reads
its windows through the GLK surface in both ports (B-1). No behavioural change to
the contract: the per-window fingerprint read was already specified; this records
the Rust surface that realises it.

### 1.6.0 -- 2026-06-17
Additive: documented the NAMED PRESET ROSTER on
`RecallShape`. `RecallShape.preset(_:)` / `RecallShape::preset` resolves one of 19
roster names to its documented signed-weight shape; `presetNames` / `PRESET_NAMES`
and `presetDescription` / `preset_description` are the discoverable surface. Each
preset is a weight vector over the EXISTING fusion (no new engine math); `balanced`
and any unknown name resolve to the unsteered uniform fusion. Added the
"Named preset roster" subsection under the signed-weight steering section. No
behavioural change to the fusion engine: the roster only names weight vectors the
engine already honours. Conformance: `RecallShapePresetTests.swift` /
`recall_shape_presets.rs`.

### 1.5.0 -- 2026-06-17
Brought the Rust port to parity on the `GraphCache` / `PreferenceStore` recall-
consumption surface (closing the recall-shape contract D-4). The
`graph` / `preference` columns are no longer hardcoded `0.0` in Rust: the port now
defines the two traits (`Send + Sync`, per-drawer score lookup),
`register_graph_cache` / `register_preference_store`, and per-candidate
`col_graph` / `col_preference` lookups in the unionBest `.matrixAware` score loop
(both sharing the `weights.graph` slice, Swift parity). Corrected the per-port
note that previously claimed the Rust columns were dark. Cache producers remain
absent in both ports (future work).

### 1.4.0 -- 2026-06-17
Extended `RecallShape`'s steerable surface to the FULL set of recall scoring
columns. The five matrix/graph/preference
columns (`fieldFit`, `coOccurrence`, `temporal`, `graph`, `preference`) are now
shape-steerable in the `unionBest` `.matrixAware` weighted score, with the same
signed semantics (1.0 neutral, 0 excludes, <0 suppresses) composed on top of the
adaptive `RecallWeights` budget. The combined matrix term is split so
`coOccurrence`/`temporal` steer independently; the neutral path preserves the
exact pre-steer expression so a nil/all-ones shape is byte-identical (proven both
ports). The matrix keys are a no-op under `.raw`/`.rrf`. The stale "Matrix/graph/
preference columns are NOT shape-steerable" statement is removed. See the recall-shape contract.
ADDITIVE (MINOR).

### 1.3.0 -- 2026-06-17
Added the anti-similarity steering contract:
`RecallShape.antiSimilarLanes` / `anti_similar_lanes` flips a dense lane's
objective to FARTHEST in the `unionBest` lane, querying CorpusKit
`floatFarthestPerSignal` and forwarding the most DISSIMILAR sources into the
RRF/consensus fold. DISTINCT from a negative weight (which demotes the nearest);
the two compose. Empty/nil ⇒ every lane nearest ⇒ byte-identical to the
pre-antisim fusion. The distinctness invariant is conformance-gated on both
ports. ADDITIVE (MINOR).

### 1.2.0 -- 2026-06-17
Changed: the production default recall ensemble is now the five
distributional signals (RI/PPMI/LSA/NMF/FDC) at every provision/open site, replacing the
single deterministic hash lane. `provision` takes `embeddingModels: [EmbeddingModel]`
(Swift, default `CorpusEnsemble.defaultEnsemble()`) / `embedding_models:
Vec<EmbeddingModelConfig>` (Rust, app supplies `default_ensemble()`). Recall is the
multi-signal default; the trainable signals train+persist on first ingest/reindex.

### 1.1.1 -- 2026-06-17
Clarification: the signed-weight steering now applies to the
`unionBest` lane too, the only lane where the per-signal dense float signals fuse.
The per-signal `dense:<modelID>` weights scale each signal's reciprocal-rank term
in the dense consensus fold (`w==0` excludes the signal: leave-one-out, also
withholding its cosine from the aggregate `dense` column; `w<0` subtracts its rank
mass; only forwarding `w>0` signals raise the aggregate cosine), and the fixed
`locus`/`bm25`/`hamming`/`dense` keys scale the unionBest weighted columns. An
excluded signal no longer claims per-hit `denseSignals:` provenance; a suppressed
signal still does. A nil/all-1.0 shape stays byte-identical to the pre-steer
unionBest output. No public API change: wires the already-public dense weights
that the dense lane weights left inert in unionBest.

### 1.39.0 -- 2026-08-20
Additive selector registrations (both ports). (a) Five new named presets:
`anti_redundant_ri`, `anti_redundant_lsa`, `anti_redundant_nmf` (per-signal
anti-similarity variants with the same bm25/hamming suppression pattern as
`anti_redundant` but inverting RI, LSA, or NMF to FARTHEST respectively;
`temporal_connection`) temporal 1.5 + coOccurrence 1.5 for matrixAware scoring;
`field_preference`: fieldFit 1.5 + preference 1.5 for matrixAware scoring.
`PRESET_NAMES`/`presetNames` grows from 22 to 27 entries. (b) Per-call
`GLKRecallRequest.frontierK` (Swift `Int?` / Rust `Option<usize>`) per-call
candidate-pool depth override with three-level precedence: request > shape >
engine formula, clamped to `[64, 256]`. Both ports implement the same resolution
order. Tests added for all new presets and for the per-call override.

### 1.1.0 -- 2026-06-17
Additive: documented the signed-weight fusion steering
contract (`RecallShape`). The RRF combiner gains a per-lane signed weight
(`fused(id) = Σ_L w_L · 1/(k + rank_L(id) + 1)`): `w>0` forward, `w==0` exclude,
`w<0` suppress/demote, exclusion and suppression are distinct and conformance-
tested. Steering applies to the `hybrid` and `corpusOnly` RRF lanes; `unionBest`
stays unweighted this revision. A nil/all-1.0 shape is byte-identical to the
prior uniform fusion. `RecallShape` also carries a clamped `frontierK` pool-depth
override `[64, 256]`. Anti-similarity (true farthest-K) is deferred to a
later revision.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.49.0 -- 2026-08-23

Dream-time AdornmentPass (SPEC_ADORNMENT).

**§11.2 standing signals: signal 13:**
`AdornmentPassSignal` (signal 13, `.single` concurrency, hourly schedule)
drives `AdornmentPass.run` over the default estate. The third governor
closure `adornmentCycle` is re-added in both ports so
`registerDefaultStandingSignals` now takes three Option closures (hunt,
anomaly, adornmentCycle) in the same commit as the signal registration.

**AdornmentPass §:**
- Fetches active drawers with `adornmentRequired` (bit 27) set, up to
  `defaultBatchSize` (50) per invocation.
- Invokes `invokeAdornmentCommand` (AdornmentLib MOOT_MINT_CMD seam) for
  each drawer's content.
- Validates via `AdornmentValidators.validateDate` (AV-6/AV-7: year-token
  containment gate). Over-length output (> `ADORNMENT_MAX_LENGTH`) is a
  validation failure: never truncate.
- On success: writes `adornment` field + bitmask code (0b001 = apple gen-1)
  and clears bit 27 via `setAdornment(drawerId:adornment:bitmaskCode:)`.

**Staleness semantics:**
- Body-mutating verbs (`capture`, `update`, `forget`) set `adornmentRequired`.
- Engine-family mismatch at dream time sets `adornmentRequired` for rolling
  regeneration (new family uses different bitmask codes).

**GLK harness API:** `runAdornmentPass(handle:batchSize:maxAdornmentLength?:now:)`
(harness-only overload; retired with the adornment pass, see 2.22.0).

### 1.48.0 -- 2026-08-22
`GLKResultsPackager`, post-recall, pre-presentation packager.

**New types (Swift + Rust, both ports):**
- `PackagerAnswerMode`: `never` (default, byte-identical) / `always` / `auto`.
- `PackagerConfidenceLevel`: `CONFIDENT` / `INTERMEDIATE` / `WEAK`.
- `GLKResponseLevel`: `L0AnswerOnly` / `L1Full` / `RowsOnly`.
- `GLKConfidenceSignals`: four gate signals: m1 (top-margin), m2 (lane agreement),
  m3 (dense spread), m4 (word-boundary containment ≥60%).
- `GLKAnswerBlock`: answer text, confidence label/level, citation ids, signals.
- `GLKPackagedResult`: level, optional answer block, rows, total count.
- `PackagerThresholds`: seven tunable gate parameters with spec defaults
  (t1=0.25, t2=0.50, t1′=0.05, t3′=0.10, c=0.20, k_min=3, k_max=20).
- `GLKResultsPackager`: `package(result:mode:composedAnswer:thresholds:)` entry point.

**Gate decision (order is load-bearing):**
1. `answer:never` → fast path, all hits as rows, no gate computation.
2. WEAK if m1 < t1′ OR m3 < t3′.
3. CONFIDENT if m1 ≥ t1 AND m2 ≥ t2 AND m4 = true.
4. INTERMEDIATE otherwise.

**Score-cliff row cutoff:** Walk from index k_min to k_max; stop when
`gap[i] ≥ c × stddev(scores[0..k_max])`.

**`RecallTuningManifest` additions:**
Seven new packager threshold fields (`packager_t1`, `packager_t2`,
`packager_t1_prime`, `packager_t3_prime`, `packager_c`, `packager_k_min`,
`packager_k_max`) with fail-quiet serde defaults. No estate migration required.
`packager_thresholds()` accessor returns a `PackagerThresholds` value.

**Dependency:** `GLKResultsPackager` takes `composedAnswer: String?` injected
by the ARIA layer (AriaMcpKit). It does NOT import CognitionKit.

### 1.41.0 -- 2026-08-20
M3: `GLKRecallScoring` gains a fourth variant `discriminative`. The mode computes RRF fusion identically to `.rrf`, then scales every composite score by `denseDiscriminationFactor` ∈ [0, 1]: the mean relative spread of nearest cosines across all dense signals, clamped via the 0.15 saturation threshold. No matrix steer, fieldFit, graph, or preference signals are applied. `unionBest + discriminative` is a genuine implementation; the three non-`unionBest` modes surface named degradation stages (`locusOnly.discriminative`, `corpusOnly.discriminative`, `hybrid.discriminative`) and fall back to their existing combiner. Scoring-fallback table extended with three new rows; three new telemetry metric names added.
### 2.5.0 -- 2026-09-02
`LocusDrawerCorpusContentSource` (Swift) / `LocusDrawerContentSource`
(Rust) now accept an `IndexCompositionPolicy` and compose lexical and dense text
per the policy. Active adornments are fetched via `Estate.activeAdornments(drawerIDs:)`
when any lane requests them. The digest remains keyed on verbatim `drawer.content`
(idempotence anchor unchanged). `EstateLifecycle` reads `MOOT_INDEX_COMPOSITION`
env var at estate open and threads the policy to both the source and
`CorpusContentConfiguration`; absent/unrecognised → `.current`.
`GeniusLocusKit.indexCompositionPolicy(for:)` accessor added.

### 3.29.0 -- 2026-09-14

3.30.0: FACT_EXTRACTION_WIRE activates Signal 14 live in the resident daemon. The resident host resolves the active extractor at estate open through a single decision function (three cases: setting=off → inert; setting=on, extractor available → live with recipe activation; setting=on, no extractor → inert, not an error). The recipe ID is `providerID:modelID:modelVersion`. MootProductIdentity.Settings gains three new parsed keys: `fact_extraction.coreai_asset`, `fact_extraction.coreai_tokenizer`, `fact_extraction.model_version`. At this version the resident composition supplied CoreAI NuExtract only when its asset keys were present in config.json. FACT_EXTRACTION_WIRE: retires the explicit fact-first recall pre-stage. The fact
layer moves to its own door (`moot_fact_search`); the `recallFactFirst` /
`recall_fact_first` entry point and `FactFirstRecallStage`, `FactRecallFamily`,
`FactFirstRecallDecision`, and `FactFirstRecallThresholds` are removed from both
ports. The fact-extraction duty (§ FACT_EXTRACTION_DUTY) is unchanged.

### 3.28.0 -- 2026-09-14

FACT_EXTRACTION_WIRE: adds estate format V1_8 and the 1.7 → 1.8 migration capsule (I-27).

`EstateFormatVersion.v1_8` / `EstateFormatVersion::V1_8` is the new CURRENT
estate format (minor bump; old value was V1_7). `EstateFormatVersion.current`
/ `EstateFormatVersion::CURRENT` now resolves to v1_8.

`FactExtractionSetting` (Swift enum `String, Sendable, Equatable, CaseIterable`;
Rust `FactExtractionSetting` impl `Default, PartialEq, Eq, Clone, Copy, Debug`)
defines the two states: `.on` / `On` (raw "on", the default) and `.off` / `Off`
(raw "off"). Absent key → `.on` (the opt-out inversion: ON is the ruled product default;
the capsule seeds the value explicitly so a later default change cannot
silently flip an estate already in use).

Meta key `"fact_extraction"` (Swift `GeniusLocusKit.factExtractionMetaKey`;
Rust `EstateCoordinator::FACT_EXTRACTION_META_KEY`) is stored in the estate
manifest via `Estate.setMeta(key:value:)` and read via `Estate.meta(key:)`.

Accessor pair on the verb surface (both ports):
- `provisionFactExtraction(_ setting:, for:)` / `provision_fact_extraction(handle, setting)`:
  writes `setting.rawValue` / `setting.as_str()` via `setMeta`.
- `provisionedFactExtraction(for:)` / `provisioned_fact_extraction(handle)`:
  reads `meta(key:)`, returns `.on` / `On` for absent or unrecognised strings.

Migration capsule `GLKMigrationV1_7ToV1_8` / `FactExtractionSettingMigrationExt`:
Step 1 seeds `fact_extraction = "on"` only when absent (leaving any already-stored
value untouched). Step 2 stamps V1_8. Registered as the new last step of
`runCompiledChain` / `run_compiled_chain`, gated behind the new
`GLK_MIGRATION_V1_7_TO_V1_8` compile-time define (Swift package trait
`MigrationV1_7ToV1_8`; Rust feature `migration-v1-7-to-v1-8`).

Floor features `MigrationFloor1_7` / `migration-floor-1-7` added (compile only
the 1.7 → 1.8 capsule). All lower floors (1.0 through 1.6) include the new
capsule in their `enabledTraits` / feature dependencies.

### 4.19.0 — 2026-09-22

Common-identity and local-acceptance contracts.

### 4.20.0 — 2026-09-22

Wing LSA N/E state-0…3 cohorts, scoped rebuild lifecycle and Q03 rank fusion. Additive contract.

### 4.21.0 — 2026-09-22

Wing lexicon reader and bounded opt-in query expansion. Ordinary recall remains unchanged.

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
- 2026-11-13 — glk-spec-file-roles (no K or R id named): the GeniusLocusKit SPEC description names the estate catalog file and the estate settings file by role, not as repo files; the public twin matches.

## 22.0.1 -- 2026-11-13

- 2026-11-13 — ce-prep-shas-round2 (no K or R id named): EE commit ids in the CE-bound decision, reference, concept and validation documents are reworded in words or dropped, and the public twins are regenerated; no version, date or changelog entry is added, removed or reordered.

## 23.0.0 -- 2026-11-14

- 2026-11-14 — agent-a7c740fd1ef0a27e5 (S-523): GeniusLocusKit provision takes the new-database token; a SQLite backing counts as new only when minted by sqliteFile(at:); classify answers ledger state for SQLite, in Swift and Rust; the backing check runs for every estate kind.
- 2026-11-14 — s523-set-docs (S-523): GeniusLocusKit SPEC and INTERFACE state the new-database token rule for provision and SQLite backings.

## 23.1.0 -- 2026-11-14

- 2026-11-14 — agent-a3a41170b7e4fc237 (no K or R id named; settled S-523): GeniusLocusKit's EstateBackingStorage and the provision admission checks move into their own source files in both ports; no behaviour, public surface, SPEC section or INTERFACE section changes.

## 23.1.1 -- 2026-11-14

- 2026-11-14 — glk-i26-backfill-spec (S-505, S-507; GENIUSLOCUSKIT_SPEC I-26): I-26 states the closed lane-1 gap: the indexing writers and the public backfill register only the desired claim set and write a slot's float row only while that set holds lane 1, recompose registers no claim, and a provider added later gains lane 1 (CORPUSKIT_SPEC I-21); the known-gap text is retired, the SPEC section changes, no requirement changes, and the INTERFACE does not change.

## 23.2.0 -- 2026-11-15

- 2026-11-15 — agent-ab6a434b0b5db26dd (S-234, S-195): the unit target uses the estate-database fixture from the shared test-support target, with no copy of its own; the SQLite path fixture is one public overload per file; the creation-only cite in the fixture and in two Swift sources names S-234 in place of R-3; the Swift unit and integration test targets share the fixture as AGENTS states; no SPEC or INTERFACE section changes.

## 23.3.0 -- 2026-11-15

- 2026-11-14 — agent-adc7e76e7541a27c5 (S-154): GeniusLocusKit offers one batch selected-proposal filing entry in both ports; the selection files all or nothing in one LocusKit transaction, returning the filed results or the first stale index with nothing filed; the per-candidate entries keep their contract; the INTERFACE section Selected conflict proposals follows the code.
- 2026-11-15 — agent-adc7e76e7541a27c5 (S-571, S-154): the eight batch selected-proposal twin tests move to the integration groups in both ports with their bodies unchanged; the Swift integration target gains the LocusKit and SubstrateML products its tests import; the INTERFACE twin-test path names the new Rust location; no SPEC section changes.
- 2026-11-15 — glk-batch-proposal-spec (S-154): the batch and per-candidate outcome text of the GeniusLocusKit SPEC names the live exact replay as existing and the withdrawn, superseded or tombstoned exact replay as settled, as both ports already do; no INTERFACE section changes.

## 23.4.0 -- 2026-11-15

- 2026-11-15 — agent-a0edc6dfd466cbce0 (S-517; S-582; S-571): GENIUSLOCUSKIT_INTERFACE gains the estate node tree read in both ports (wings, rooms and chests with live drawer counts and a hidden flag, pre-order), chest-held drawers resolve to their room's names in resolve_drawer_node_names and the Wing and Room grant scopes, the Swift topology-change signature counts nine components (tunnel retired, endorsed, contested, proposed, superseded and withdrawn counts added), and the tunnel review and topology signature tests move to the integration group.
- 2026-11-15 — glk-node-tree-spec (S-517; S-582): GENIUSLOCUSKIT_SPEC gains the estate node tree and node-name resolution through the chest, both ports, with the Swift topology-change signature's nine counts; the Rust port has no topology signature.

## 23.4.1 -- 2026-11-15

- 2026-11-15 — glk-node-tree-map-wording (S-584): the GeniusLocusKit SPEC's estate node tree takes its visibility from the estate map's sensitivity rule and states that a node's live drawer count covers every state; wording only, the code already does this.

## 23.5.0 -- 2026-11-16

- 2026-11-15 — agent-ac4f23f7cf882a2bd (S-571): GeniusLocusKit's Rust node-name read gains try_resolve_drawer_node_names, which returns a stale handle as EstateNotOpen and returns node-store read failures instead of skipping them; resolve_drawer_node_names keeps its signature until its callers move; the interface document states both forms.

## 23.6.0 -- 2026-11-16

- 2026-11-16 — glk-wing-budget-spec (no K or R id): GENIUSLOCUSKIT_SPEC, Import derived-signal tail: the lexicon rebuild's upper bound is the coordinator's wing-lexicon budget (default 4,096), which a test seam lowers per coordinator; the public twin matches its source.

## 23.7.0 -- 2026-11-16

- 2026-11-16 — agent-afd33383999fbf746 (no K or R id): GeniusLocusKit's wing-lexicon document budget is per coordinator and lowered only by a test seam (Rust under test or test-seams, Swift internal); every wing-lexicon reader uses it; the import tail's LSA matrix-budget case is restored on the 4,097-source fixture in both ports; default behaviour unchanged.

## 24.0.0 -- 2026-11-17

- 2026-11-16 — agent-a5ce02ec873a365b0 (R-348; settled S-154): GeniusLocusKit removes the per-candidate selected-proposal filing entries (Swift `fileSelectedConflictProposal`, Rust `file_selected_conflict_proposals`) now that the batch entry leaves them with no caller; the INTERFACE drops the per-candidate row and names the Contradiction-scout signal as registered third; the AGENTS drift rows name the migration chain to 1.18→1.19 and its eleven default capsules; the comment sweep changes no code.
- 2026-11-16 — agent-a3f48491e2c6f95a2 (no K or R id; settled S-598): GeniusLocusKit's reindex per-pass limit is per coordinator in both ports, default 10,000, lowered only by a test seam that refuses a limit below 1; Rust `is_small_reindex_delta` classifies the whole missing count with no cap guard, as Swift does; INTERFACE names the seam and the rule (additive, minor).
- 2026-11-16 — glk-r348-spec (R-348; settled S-154): GeniusLocusKit's SPEC names the batch selected-proposal entry as the only filing entry in both ports; the per-candidate entries it used to describe are gone from the code (removed on landing by agent-a5ce02ec873a365b0). No INTERFACE section changes here.

## 25.0.0 -- 2026-11-17

- 2026-11-17 — agent-ad8ac10a595c69f12 (S-611): GENIUSLOCUSKIT_INTERFACE names the public Swift `GeniusLocusKit.reindexMaxJobsDefault` (10,000; the twin of Rust's pub `EstateCoordinator::reindex_max_jobs_cap()`), and records that the public static `reindexMaxJobs` was removed. The per-coordinator limit and its test setter stay internal. Documentation only, both twins; Doc-Level major.
- 2026-11-17 — agent-a0c31e1a9396b7af2 (no K or R id): GeniusLocusKit's wing-lexicon cohort builds an attached engine's records from the drawer rows it already read, so each drawer is read once; the Swift zero-read test gains a positive control; the Rust drawer-read counters live once in the test-only test_support module (behind test-seams); the INTERFACE gains the row for that module. Test and documentation changes; no production behaviour change.
- 2026-11-17 — agent-a68c3945a0f2c3fd2 (no K or R id): the MiniLLM test helper miniLLMModelAvailable moves from the unit and integration producer test files into GeniusLocusKitTestSupport, one definition both test targets import (Kong #33071). Test code only; no production change.
- 2026-11-17 — glk-subject-backfill-spec (S-607, S-608): GENIUSLOCUSKIT_SPEC states the subject backfill failure rules as landed: a producer refusal marks the drawer for its pipeline; the Apple producer answers unavailable only for rate limit, concurrent requests, timeout, missing assets and task cancellation, and refuses every other error, including a macOS 27 LanguageModelError other than rate limit or timeout; an unavailable answer stops the sweep at that drawer, leaves the drawers before it as they were, and starts a five-minute wait that the drain lane reports as its blocked reason; the wait is held in memory per estate and dropped at close, in both ports. Documentation only; Doc-Level minor.

## 25.0.1 -- 2026-11-18

- 2026-11-17 — agent-a6e248a213308b2b6 (no K or R id): GeniusLocusKit test groups. CohortRecords tests move to the integration group in both ports, and the drawer-read counter moves to the Swift test-support target and the Rust test-seams module with the cohort_records seam; the Apple on-device live-model tests move to a new Swift validation group. GENIUSLOCUSKIT_INTERFACE: the subject backfill unavailable text (sweep stops at the drawer, not marked) and the drawer-read counting test-support row now match the code.

## 26.0.0 -- 2026-11-18

- 2026-11-18 — agent-ac8bde77cdf50a096 (S-627): the Swift allDrawers(in:limit:), recallLearnedReferences, qidPendingDrawers and currentAuditLog refuse a quiesced or draining estate with estateQuiesced, without a recall-generation bump, as Rust's reads do.
- 2026-11-17 — agent-adbd6deaaea986953 (no K or R id): GeniusLocusKit registerCorpus refuses an engine that is not attached with the wholeContent index unit (GeniusLocusKitError.corpusModeViolation; Rust register_corpus returns Result). GENIUSLOCUSKIT_INTERFACE names the refusal, the Rust signature and the Swift throwing form; a refused engine leaves any registration in place.

## 26.1.0 -- 2026-11-18

- 2026-11-18 — agent-aad30d1c4ae3f44f9 (S-620, S-635): the subject walk for the Neural Engine's no-resources code visits each distinct error once and answers unavailable past 256 distinct errors; the 256 and 257 boundaries are pinned by tests, and the SPEC and INTERFACE state the bound.

## 27.0.0 -- 2026-11-19

- 2026-11-19 — agent-adfae70a059e02763 (no K or R id): the Rust GeniusLocusKit node-name resolver's infallible form is removed; every caller already uses the form that returns a result, and the INTERFACE (reference and public twin) drops the removed method and its paragraph. Removing a public method is a major change for GENIUSLOCUSKIT_INTERFACE.

## 27.0.1 -- 2026-11-19

- glk-node-names-try-spec: docs(orc): GENIUSLOCUSKIT_SPEC S-582 node-name paragraph names the surviving Rust coordinator resolver try_resolve_drawer_node_names (Nagatha agent-adfae70a059e02763#1)

## 27.0.1 -- 2026-11-19

- 2026-11-19 — ce-doc-sha-leaks-19b0 (Orc ruling #36573): the public reference changelogs and two INTERFACE documents no longer name commits that exist only in the private repository; each sentence keeps its meaning, and the one test-record anchor that named such a commit now gives its develop date and request. Documentation only, both twins.

## 27.1.0 -- 2026-11-21

- 2026-11-20 — upgrade-converge-spec (no K or R id): the CLI and GLK specs describe the upgrade's agent hold and its restart order and refusal lines, the ssc-facts debt record and its resume order, the step table with each step's trigger, and the environment key the convergence child reads. The GLK spec now says a basis retrain runs only when one is owed. The Rust twins are marked pending.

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
- qysunsypnzlrnpklmvqqlslrpqsmnnov: docs(orc): land the lanes' SPEC drafts, cite AriaMcpKit by symbol in the server SPEC
- srxzkrpnzmnvumzkmwpsrxzunyztyyun: squash zone/GeniusLocusKit
- qslkwqllzsuzxzvnzlvnsqzuustmownr: docs(orc): land AriaMcpKit, GeniusLocusKit and CorpusKit SPEC drafts, regenerate six twins
- kxzoywuvlnonwmtqymlsrwlrpqtoyqlm: squash zone/GeniusLocusKit
- zpxlmxypzlsvqvpsqxxpyskmvuuouttz: docs(orc): land the trusted-user and committed-mutation SPEC drafts, regenerate three twins
- svqomunwuuswxvqmosvksxrnxlvwyqxm: docs(orc): point LOCUSKIT_SPEC at tao.toml, name GLK's fold and marker attempts, regenerate three twins
- ywuqzrzwkvsmnpszopnwxqkqytnttvts: squash zone/GeniusLocusKit
- vtukzulpxukrlszxnmtrozvluuxlswom: SPEC lines for the CloudKit delete parity, the first-party frozen gate and reward marks, and a failed duty done reply; public twins regenerated

## 28.1.0 -- 2026-11-29

- znllzuwkqnrrsmsnxtsyuwntvmrwutuq: squash zone/GeniusLocusKit

## 29.0.0 -- 2026-11-30

- ukovsslvywsqmxyrnlnksutvpwnykpuv: squash zone/GeniusLocusKit

## 30.0.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- yutwquzxozuwnklmlyvmtnolsnokvyut: land yutwquzxozuwnklmlyvmtnolsnokvyut (zone/orc)
- zuxxussqsknopnrpxrtkvumsurkyrsov: land zuxxussqsknopnrpxrtkvumsurkyrsov (zone/GeniusLocusKit)
- zworlrquznsqvkvtolnzvusluqvooqwm: land zworlrquznsqvkvtolnzvusluqvooqwm (zone/GeniusLocusKit)
- knrmxryursnwkklryyxyxmkkxxsuyzms: land knrmxryursnwkklryyxyxmkkxxsuyzms (zone/GeniusLocusKit)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- nyssxymklmrnqvzwruoqurzqyyvypktp: land nyssxymklmrnqvzwruoqurzqyyvypktp (zone/GeniusLocusKit)
- kzxusnvkuzszyuzywutxxqprztnkswwl: land kzxusnvkuzszyuzywutxxqprztnkswwl (zone/GeniusLocusKit)
- tsrrnomrrowxwvunzlqzymtpszonrlsy: land tsrrnomrrowxwvunzlqzymtpszonrlsy (zone/GeniusLocusKit)
- nmnqlovxkzqxwxwolmmqvuomlouupztk: land nmnqlovxkzqxwxwolmmqvuomlouupztk (zone/orc)
- rsowqxxlnmpupuqxwuxlmnlqtypylluq: land rsowqxxlnmpupuqxwuxlmnlqtypylluq (zone/GeniusLocusKit)
- tqrloxsnykvvuqxvumzzzwyurspnnpkt: land tqrloxsnykvvuqxvumzzzwyurspnnpkt (zone/GeniusLocusKit)
- zmuqtqlrwmqqtquoqwunqnxztuopqzur: GeniusLocusKit: receiver verbs refuse a quiesced or draining estate in both ports, checking the mount state, then the limit, then the handle, and Swift rewind refuses a closed handle with estateNotOpen instead of returning false; Rust normalize_column sets any non-zero uniform column to 0.5, as Swift and the SPEC do; receiver-limit and quiesced-estate tests in both ports; comments: split pieces keep their own headers, the substrate-math banner stays only where substrate primitives are called, test headers, counts and cites are true; docs: SPEC census sentence and mounted-write set, INTERFACE receiver rows, AriaMcpKit cites and coordinator layout, public twins regenerated. Doc-Level: minor

## 30.0.1 -- 2026-12-09

- nutotpuonqtkprrnxnxzxyzkuzswwuxw: GeniusLocusKit: provenance-sensitivity gates, consolidation and branch/merge copies decide from LocusKit's fail-closed decode in both ports, so an undeclared raw is refused or persisted as secret (stored rows are not restamped); public verbs refuse a handle not in the registry with estateNotOpen in both ports, checked against the Swift registry rather than storage, except that basisRetrainOwed answers false, encodeUnqueuedOwed answers 0 and setServeTransport stores nothing; DerivationSyncStorage has no allow-all source-access default in either port (Rust DerivationSyncStorage::new is removed, so every caller passes the check); denial and stale-handle twin tests; docs: INTERFACE stale-handle and derivation-sync rows, public twin regenerated; comments on source access, observer order and the peer fixture are now true. Doc-Level: major

## 30.0.2 -- 2026-12-09

- ynuzywlrovlqoutonupxnwslytotmurs: orc: spec text for published code. GENIUSLOCUSKIT_SPEC states GeniusLocusKit's batch 2: the stale-handle exceptions under B-2 (the owed reads answer false and 0, the transport and queue mount do nothing, the owed vector encode and lexicon rebuild throw estateNotOpen) and in the error model, serve transport and census, derivation sync with only the access-taking constructor and no allow-all default, and provenance sensitivity read through LocusKit's fail-closed decode for the strict transcript pool and the persisted consolidation, branch and merge tiers. LOCUSKIT_SPEC names that persisted-tier use of the decode. SYNAPSEKIT_SPEC and SYNAPSEKIT_INTERFACE say substrate-types is a Rust dev-dependency used only by test code. Public copies regenerated.

## 30.0.3 -- 2026-12-09

- ynwurmmnzlmzqrzszlrmtzywruvwvyrr: orc: spec text and a zone check for published code. jin.toml adds swift-estate-surgery-zone, the estate-surgery integration group as its own zone check. VAULTKIT_SPEC names the Rust vault and palace fact-pass functions that call encode_owed_fact_vectors. GENIUSLOCUSKIT_SPEC states every condition FactExtractionKit's permits_leaving_device checks. Doc-Level: patch

## 31.0.0 -- 2026-12-09

- lknwnkxlnqqqoqpwpslppwtqlvounzxq: orc: GENIUSLOCUSKIT_SPEC C-1 states that a handle is stale from the start of its close and that open is refused with duplicateEstate until that close ends, with the duplicateEstate row, the EstateMountState table and mountState(for:) to match (draining during close, unmounted never stored), ADR 0024 and the public twin. jin.toml's xcodebuild-run idle-watch zone check covers the modules moot-test-xcode.py imports; the release runbook lists the SDK venues in publish order. Doc-Level: minor
- zzoznmsnssoruqllzsqmmnoyrkoslwry: land zzoznmsnssoruqllzsqmmnoyrkoslwry (GeniusLocusKit)

## 31.1.0 -- 2026-12-09

- kuwuppymvsorwzxrqlpqxtnuloxpnxzz: GeniusLocusKit: Swift open reads the node store before registry admission and re-checks the open after its monitoring await, so it never registers topology for or returns a closed estate; close drops the developer signal log on both paths; destroy refuses a handle whose close is running with estateNotOpen before any step and re-checks before its vector teardown and its close step, and an already-closed handle stays a no-op; reviewActiveLatticeScores refuses a stale handle in Swift, and Rust review and apply of the active lattice scorer return a typed LatticeVerbError with the Swift cases; the six Rust storage reads in vague recall and the consolidation sweep fail as Verb(UnderlyingEstateFailure), not RecallLaneUnavailable; twin tests; docs: INTERFACE rows, public twin regenerated. Doc-Level: major

## 31.1.1 -- 2026-12-09

- wqnrtpxkllzlxwnoknyoqlqvzkopqvtz: orc: GENIUSLOCUSKIT_SPEC states GLK batch 3 as landed: the deferral pair and the Rust paged fact-vector steps refuse a stale handle with estateNotOpen before any depth or page is touched; the duty census, its writes and the retrain refuse a closed or mid-close handle and nothing is inherited on reopen; sensitivity writers check the registry first in both ports; lattice apply on a closed handle throws estateNotOpen; a drain cut short by a close. Public twin regenerated. Doc-Level: minor

## 31.2.0 -- 2026-12-09

- uwoktztzvntvtwvnlzoqpsvnllrnulpt: GeniusLocusKit: Kong fix-forwards (rsowqxxl, tqrloxsn, rnzprpxo#60), both ports, plus docs

## 31.2.1 -- 2026-12-10

- wwlxrouxqxnnytwoquksnwqzrrwuslps: orc: GENIUSLOCUSKIT_SPEC scopes the destroy refusal of a closing handle and the retrain-close estateNotOpen to Swift (Rust destroy and retrain hold the coordinator exclusively, so no close can run during them), and states that a refused duty stamp, a lattice-score failure and an estate that is not open each end mootx01 dream with exit 1 in both ports, as MOOTX01_CLI_SPEC section 5.2 says. Docs only; public twin regenerated.

## 31.2.2 -- 2026-12-10

- kuwxywzvnpuowltuoozpxttvyxkomzrv: orc: GENIUSLOCUSKIT_SPEC retrain-close sentence corrected (in Rust only reindex_corpus holds the coordinator for the whole retrain; a host retraining outside the lock can see a close and records nothing); MOOTX01_CLI_SPEC and CLI_INTERFACE: Rust drain prints the closed-estate line at the unindexed-drawer queue call and the fact-extraction settle, as Swift does; public twins regenerated. Doc-Level: minor

## 31.2.3 -- 2026-12-10

- mllnvpupurtzvrylrmvtzmukrnrxqozv: orc: zone SPEC text follows published code. GENIUSLOCUSKIT_SPEC names the Swift files after GeniusLocusKit's small-files split (dataset signature preimage in DatasetSignatureComputer.swift and its preimage extensions; recall routes in recallRoutes.swift and applyRecallRoutes.swift). COGNITIONKIT_SPEC section 6: Rust inline distilled recall with learned_required and an Unavailable receipt is DistilledRecallError::LearnedProviderUnavailable with Swift's reason text, and a GeniusLocusKit recall failure passes through as DistilledRecallError::Recall. Public twins regenerated. Doc-Level: patch

## 31.2.4 -- 2026-12-10

- uzyszutlykzqvzvpwwmooxqlxnsunmpz: GeniusLocusKit: Rust recall lane unavailable carries Swift's lane and text; interface names the split files

## 32.0.0 -- 2026-12-10

- ozyununppmqposyxysylsnxnslsquptw: land ozyununppmqposyxysylsnxnslsquptw (GeniusLocusKit)

## 32.0.1 -- 2026-12-10

- zpzoktvkxzovpkvnltnsxvsvrputslkk: land zpzoktvkxzovpkvnltnsxvsvrputslkk (orc)

## 32.0.2 -- 2026-12-10

- zvqmsqllztvqqurllqvxznypuomkqusq: land zvqmsqllztvqqurllqvxznypuomkqusq (orc)

## 33.0.0 -- 2026-12-10

- yvplxkupryqmwsxrlutlqvoqtnxyrxvv: land yvplxkupryqmwsxrlutlqvoqtnxyrxvv (GeniusLocusKit)

## 33.0.1 -- 2026-12-10

- kvnqwrmnmnxkosrmltqntxlszulvksql: orc: GENIUSLOCUSKIT_SPEC follows GeniusLocusKit yvplxkup: CorpusOnly with no Corpus degrades to the LocusOnly recall (corpusOnly.degraded, refused under failClosed), UnionBest has no no-corpus fallback, BranchHandle.discard(now:) stamps the caller's instant (I-8, B-11) and a verb without now reads the clock once at its boundary, the 1.14 to 1.15 capsule re-stamps at the frozen 1.15 composite, which sits below the LocusKit hops after v22. Public twins regenerated.

## 34.0.0 -- 2026-12-10

- pusnrkpuxltxzynpuvtxkmyykknuonus: GeniusLocusKit: required now on open and provision, a caller clock for the settle loop, service-moment errors matched in any form
- uwtkkllulzmzlykkwlnltvtvpvtolpwv: land uwtkkllulzmzlykkwlnltvtvpvtolpwv (orc)

## 35.0.0 -- 2026-12-10

- xurrtlqsmpqyoyqmyovmxvqzqvlvsunz: GeniusLocusKit: the caller's instant reaches propose, associate, addDiaryEntry and vagueRecall, and the standing-signal scheduler carries the drain instant to every routed emission

## 35.0.1 -- 2026-12-10

- trwnoqlmkpxsxwvnmptlkonyxrsmyyvv: docs: GENIUSLOCUSKIT_SPEC I-8 and K-284 for GLK now stage 4 (propose, addDiaryEntry, vagueRecall and associate take a staged now); NEURONKIT_INTERFACE/SPEC try_load_policy; ARIA_MCP_INTERFACE: both ports run the four REM cycles

## 35.0.2 -- 2026-12-10

- nqkukutroqpsqtqrzpouzmnkomqwurot: jin.toml: zone check swift-CognitionKit-integration runs CognitionKit's Swift integration group; GENIUSLOCUSKIT_SPEC I-8: telemetry timestamps read the wall clock as in LOCUSKIT_SPEC I-6

## 35.0.3 -- 2026-12-10

- omvqlzpzlvoywpqvznnupnwmrxwlvtso: land omvqlzpzlvoywpqvznnupnwmrxwlvtso (orc)

## 36.0.0 -- 2026-12-10

- vymvtqksoyxtpkxmsmqsmlxnomqmzkqr: land vymvtqksoyxtpkxmsmqsmlxnomqmzkqr (GeniusLocusKit)

## 36.0.1 -- 2026-12-10

- oqmpooqqtzmvwwtnruokpszsvmmlzmmq: land oqmpooqqtzmvwwtnruokpszsvmmlzmmq (orc)

## 36.1.0 -- 2026-12-10

- mrutymwqvqkoyoktqouyxrssysovumut: GeniusLocusKit: passes its instant to LocusKit's staged now forms; nine more verbs take a staged now (SPEC I-8 stage 1); Rust _at forms; CrossEncoder-gated Swift tests run

## 36.1.1 -- 2026-12-11

- wnuqslmnumzxwsqwkyvyvussonqvxrom: docs: GENIUSLOCUSKIT_SPEC I-8 lists the verbs that still default now after stage 1 (setSSCFacts(in:_:for:now:), reanchor, mutate, withdraw, learn, captureDatasetHandle, factsForMemory, memoriesForFact, readDiaryEntries), the clockless memoriesForFacts kept for CognitionKit's RecipeEstateReads, and the Rust _at pairs; the mounted write set and the fact-vector read table name the now forms. MODELRUNTIMEKIT_SPEC names the Float16 planes helper in both ports. Doc-Level: minor

## 36.2.0 -- 2026-12-11

- qozrmsnqtlknxkyltvussuykwoonwrnp: GeniusLocusKit: scoreUnitsFact, recall, recallWithWingLexicon and fileDataset take the caller's instant (SPEC I-8 stage 1); Rust drain_statuses_at, duty_debt_at pub, one now_ms helper, ms test instants; composed rows carry epoch seconds

## 36.2.1 -- 2026-12-11

- lxmkpxoqlxxzqwqyluwozptpxlltyyqq: squash zone/orc

## 37.0.0 -- 2026-12-11

- mlnwyyptlwrlvyxlwpquoloossryswkp: GeniusLocusKit: composed recall compares whole epoch seconds in both ports; Swift drainStatuses(_:now:) and BranchHandle recall(_:now:); verifyMigration skips blank entries in both ports; ms test instants

## 37.0.1 -- 2026-12-11

- wmtpvltuvoxzotpmpmkqvluzpxkpmuwy: squash zone/orc

## 38.0.0 -- 2026-12-11

- mxvwvstssnuyupzmvxoqtykqqnmurvqu: land mxvwvstssnuyupzmvxoqtykqqnmurvqu (GeniusLocusKit)

## 38.0.1 -- 2026-12-11

- torpooqztznuwlroosvskyyxruwmpqms: land torpooqztznuwlroosvskyyxruwmpqms (orc)

## 39.0.0 -- 2026-12-14

- yrnyyyooyprmlxwlykqzntyynqwmxmmt: land yrnyyyooyprmlxwlykqzntyynqwmxmmt (GeniusLocusKit)
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).

## 39.1.0 -- 2026-12-15

- xtsnpzsmxrspwpvpvqumlzrzpoyqpzsx: GeniusLocusKit: a joined bulk encoder load is waited on with no timer (glk-joined-load-no-timer, ADR 0056/0086, Swift); INTERFACE 39.1.0 names the Rust placement provider (fixes llwlrpkz#1).

## 39.1.1 -- 2026-12-15

- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 39.3.0 -- 2026-12-15

- pyrpzputlrrmtnrzsqqqnrmpkymnvwut: land pyrpzputlrrmtnrzsqqqnrmpkymnvwut (GeniusLocusKit)

## 39.3.1 -- 2026-12-15

- nqtyvslnxwqwwyuwzumxqopkwqrwxzst: land nqtyvslnxwqwwyuwzumxqopkwqrwxzst (GeniusLocusKit)

## 39.3.2 -- 2026-12-15

- ouwusmzumurytnzmqoxqlnmlvlmxxksw: GeniusLocusKit: span-encoder load errors follow untimed CorpusKit loads, install-tree code split by symbol, filesystem under-tree tests in integration, docs

## 39.3.3 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 39.3.3 -- 2026-12-16

- nzmnxokomlrrsswzokpunlpxpuovzvpp: land nzmnxokomlrrsswzokpunlpxpuovzvpp (orc)

## 39.3.4 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 40.0.0 -- 2026-12-20

- wvmqroywtwmxttqowwpzuysssxlzyotr: GeniusLocusKit: every lane's span encoder (recall and bulk) and the pair scorer are built through a maker the product installs, both ports (installSpanEncoderMaker / installPairScorerMaker, install_span_encoder_maker / install_pair_scorer_maker; SpanEncoderMaker gets spec, unit, resolved directory, batch; PairScorerMaker gets profile, unit, resolved directory), and through CorpusKitProviders' factories when none is installed (GENIUSLOCUSKIT_SPEC Where the lanes' models run, ADR 0157). One span maker serves every lane; a bulk lane on another unit gets its own maker call. The model directory is resolved on every path before a maker is called. A maker error is an ordinary load failure; lane-fatal stays modelDead and deadlineExceeded only. The test setters (setTestPairScorerMaker, setTestBulkSpanEncoderMaker, set_test_span_encoder_maker, set_test_bulk_span_encoder_maker, set_test_pair_scorer_maker) are removed; tests use the install calls. GENIUSLOCUSKIT_INTERFACE gains Encoder and scorer makers. Doc-Level: docs/reference/GENIUSLOCUSKIT_INTERFACE.md major

## 40.0.1 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 40.0.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 40.0.3 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 41.0.0 -- 2026-12-24

- uvwrtklttspkwqrvtoqspvlukrvwtzwk: land uvwrtklttspkwqrvtoqspvlukrvwtzwk (GeniusLocusKit)

## 41.0.1 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)

## 41.0.2 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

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
- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
