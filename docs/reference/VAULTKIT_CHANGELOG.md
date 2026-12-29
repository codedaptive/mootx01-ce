# VAULTKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog

- 2026-10-16 — vault-blocked-deletions: the blocked-deletion test drives the watcher poll with checkVaultNow and recalls at .full, and the watcher tests no longer wait on the wall clock.
- 2026-10-18 — test-tempdir-cleanup: VaultKit tests remove the temp dirs and files they create, both ports
- 2026-10-18 — comment-review-1017: stale, false and misplaced comments fixed in both ports and AGENTS.md 0.3; code unchanged.
- 2026-10-19 — vault-dead-paths: dead Rust streamed-import path and import_chroma_row deleted; import-policy, export-scope and BULK_WINDOW comments corrected in both ports (SPEC/INTERFACE 1.28.2); classifyOnImport rows 1-2 await a ruling.
- 2026-10-19 — clippy-clean: make clippy-one passes for the VaultKit Rust crate; never_loop fixed, six allow attributes replaced by real fixes, 3 subject-validation pin tests; 9 lints on public API remain.
- 2026-10-19 — clippy-clean-k32: three Swift pin tests for subject validation; non-string seed subject now rejected with Rust's message
- 2026-10-24 — refused-update-receipt (R-205, R-231, R-232, S-38; K-243, K-248, K-249, K-533): a vault re-import onto a drawer whose belief state may not change is now refused as a typed discipline violation in both ports; the import no longer aborts but re-runs the refused batch note by note, counts each refused update in the receipt (drawersSkippedPartialWrite, now present in Rust too) and finishes. GeniusLocusKit SPEC and INTERFACE 9.2.1, VaultKit SPEC and INTERFACE 2.2.0.
- 2026-10-23 — vault-bench-identity-folder (K-444): the Durable import bench coordinator keeps its identity key in its own temp dir (with_identity_folder), so the env-gated bench runs instead of failing IdentityFolderRequired; test-only, no SPEC or INTERFACE change
- 2026-10-22 — vault-r118-classify-removal (R-118, K-20, K-309, K-310): VaultKit drops the classify flag and the EideticLib dependency and deletes the dead importChromaRow; SPEC/INTERFACE 2.0.0.
- 2026-10-24 — test-migration-VaultKit (K-491): VaultKit's Rust integration tests now build and run as one test program with the same 271 tests, and the long-import hold test now checks the real production transaction window with the smallest data that proves it, cutting it from about 73 s to 34 s; no SPEC or INTERFACE change.
- 2026-10-24 — vault-resident-conflict-detect (K-246, K-359, K-502, K-503; S-32, S-33): VaultKit's resident vault sync now records a conflict, rather than silently overwriting, when a note changed in both the vault and the estate, and runs its import and export cycles one at a time so a vault edit can no longer be overwritten before it is imported. Two overwrite paths remain and are documented as known defects: a vault edit made while the service was stopped (K-246), and a vault note the import screen rejected (K-502). VAULTKIT SPEC and INTERFACE 2.1.1.
- 2026-10-24 — vault-restart-overwrite (K-543, K-246; S-35): After a restart, if the first vault import fails, every later import keeps the restart rules until one succeeds, so an older vault note no longer overwrites an estate edit made while the service was stopped. VAULTKIT SPEC/INTERFACE 2.2.1.
- 2026-10-24 — vault-restart-overwrite-2 (K-543, S-35): VaultKit startup-import retry and watcher import keep the S-35 restart classification; SPEC/INTERFACE 2.2.1.
- 2026-10-24 — palace-json-refused-batch (S-49): A direct MemPalace import no longer stops when the estate refuses one memory in a batch. It retries that batch one memory at a time, writes the rest, counts each refused update in the import report and its receipt (`drawersSkippedPartialWrite`), and does the same for knowledge-graph entities. Write counts now include only memories actually written. The JSON seed import keeps its all-or-nothing behaviour, with the reason stated. VAULTKIT SPEC and INTERFACE 2.3.0.
- 2026-10-24 — vault-rejected-note-hold (K-502, K-597; S-33): when the vault service's inbound screen rejects an edited note, the next export no longer overwrites it; the export leaves that file alone until the note passes the screen or moves, other notes export as usual, and each rejection is kept for the operator as a `BlockedVaultImport` holding the path and time but never the note's text. VAULTKIT SPEC and INTERFACE 2.4.0.
- 2026-10-24 — sqlite-open-routing-vaultkit (R-261, R-272, K-633): VaultKit's MemPalace readers and its tests now open SQLite only through PersistenceKit's single entry point in both ports; a refused SQLite initialisation is reported as that refusal, never as a missing palace. VAULTKIT SPEC/INTERFACE 2.4.1.
- 2026-10-25 — vault-typed-init-refusal (S-90, K-633): VaultKit's Rust port now reports a failed SQLite initialisation as its own typed error that keeps the original cause, as Swift already did, instead of a plain adapter message. VAULTKIT SPEC and INTERFACE 3.0.0 (breaking: a new error case).
- 2026-10-29 — palace-init-refusal-pk-open (K-672): VaultKit's palace-import refusal tests now create their SQLite fixtures through PersistenceKit's guarded open instead of a raw SQLite call; no behaviour change.


## Earlier entries, moved from VAULTKIT_INTERFACE.md on 2026-11-11

### 3.0.1 -- 2026-11-10

agent-ab007208dbcbcfbda (VaultKit)

| Version | Date | Change |
|---|---|---|
| 3.0.0 | 2026-10-25 | S-90 / K-633 (vault-typed-init-refusal). MAJOR: the Rust `VaultKitError` gains the public variant `SqliteInitializeRefused(persistence_kit::StorageError)`, and its Display is the StorageError's Display verbatim (the `VaultKit adapter error:` prefix is gone). Exhaustive Rust matches need an arm for it. Every palace read open refused at SQLite initialisation (`PalaceBridge`, `MemPalaceChromaAdapter`) returns the variant, with `rc` kept. Swift is unchanged (rethrows `StorageError.sqliteInitializeFailed(rc:)`, no new case). The Known divergence (BUG K-633) label is removed from the concordance rows and the `VaultKitError` row. The front-matter description states the document's purpose without a versioned status note. |
| 2.4.2 | 2026-10-25 | K-633 (S-90 interim). PATCH, label only; no behaviour change. The initialisation refusal in the Swift/Rust concordance (`MemPalaceChromaAdapter`, `VaultKitError`) is labelled Known divergence (BUG K-633) in place of Port difference, here and in VAULTKIT_SPEC § 6. Swift rethrows `StorageError.sqliteInitializeFailed(rc:)` unchanged; Rust returns `AdapterError` carrying the Display text verbatim, with no prefix. The typed Rust variant (S-90) is pending ee-init-seam-feature and S-84 and is not delivered. No signature, receipt or invariant change. |
| 2.4.1 | 2026-10-24 | sqlite-open-routing-vaultkit (R-261 step 2). PATCH: the MemPalace readers' read-only open routes through PersistenceKit. Swift `SQLiteReadOnly` opens through `SQLiteOpen.sqliteOpenV2` with `SQLITE_OPEN_READONLY`; Rust `PalaceBridge` and the chroma adapter open through `persistence_kit::sqlite_open_v2` (READ_ONLY; the adapter adds NO_MUTEX). An initialisation refusal is rethrown unchanged in Swift and carried as `AdapterError` with its Display text verbatim in Rust. No signature, receipt or invariant change. |
| 2.4.0 | 2026-10-24 | S-33 closes K-502. MINOR: new public record type `BlockedVaultImport` (`vaultPath: String`, vault-relative with `.md`; `detectedAt: Date`; `init(vaultPath:detectedAt:)`; `Sendable, Equatable`), beside `BlockedVaultDeletion`, and `VaultResidentService.blockedImports: [BlockedVaultImport]`, beside `blockedDeletions`, never auto-cleared. One record per standing rejection (path plus SHA-256 digest of the rejected text). While a screen-rejected note stands at a path, resident exports leave that file byte-unchanged; the resident export's `notesExported`, `ExportReport.notePaths` and the export receipt exclude a withheld note. The hold and its release are in VAULTKIT_SPEC § 6. The Known divergence (BUG K-502) notes are removed from the Resident vault sync section and the Known divergence summary. Swift only (K-241). No signature change to public `export` or `fromIR`. Current `VaultResidentService.swift` citations are refreshed to the moved lines. |
| 2.3.0 | 2026-10-24 | palace-json-refused-batch (S-49, A1, A2). MINOR: the direct palace import (`PalaceBridge`) and the palace KG entity capture no longer abort on a refused bulk batch. A refused `bulkWindow` window is re-run one frame at a time as `captureBatch` batches of one (B-10). The `ImportReport.drawersSkippedPartialWrite` field comment names PalaceBridge alongside VaultBridge. The `palace-bridge-import` receipt gains `drawersSkippedPartialWrite` after `tunnelsCreated` and before `occurredAt`, byte-identical across ports. The JSON seed import keeps its abort, with no new report field or receipt key, because phase 3 skips exactly matching lineages or throws "lineage collision" before any write, making the occupied-lineage typed refusal unreachable for a single writer. No signature change. |
| 2.2.1 | 2026-10-24 | PATCH. A startup-scope import failure keeps the S-35 restart classification on each later import until one succeeds (the estate-poll retry, and any watcher or manual import that absorbs the full-vault scope), K-543. The K-246 restart residual gains the watcher-tick clause in VAULTKIT_SPEC § 6. No signature, field or key changes. Current `VaultResidentService.swift` citations are refreshed to the moved lines. |
| 2.2.0 | 2026-10-24 | refused-update-receipt (R-205, S-38, K-249). MINOR: a vault and MemPalace-through-NoteIR import (the shared VaultBridge import core) re-runs a refused bulk `captureBatch` / `capture_batch` per item (S-38) instead of aborting; the direct palace import and the JSON seed import still abort; no signature change. The `ImportReport.drawersSkippedPartialWrite` field comment (`drawers_skipped_partial_write`) states the typed classification (`VerbError.disciplineViolation`, `VerbDispatchError::Verb(VerbError::DisciplineViolation)`, no text match), the per-item re-run, and that a refused update is counted there while a new-lineage refusal is a plain skip. The receipt key `drawersSkippedPartialWrite` is unchanged in both ports. The "partial write" wording is replaced by refused update (K-249). |
| 2.1.3 | 2026-10-24 | PATCH. Resident vault sync restart path: the startup import runs before the startup export and classifies each screened note against its lineage's rows (S-35). K-246 is narrowed to the stampless both-changed restart case; the retry finding is recorded in VAULTKIT_SPEC § 6. Three restart tests cover vault-only, estate-only and both-changed edits made while stopped; two failed before the fix. No signature, field or key changes. Current `VaultResidentService.swift` citations are refreshed to the moved lines. |
| 2.1.2 | 2026-10-24 | K-243 closed. The Rust vault-import receipt (`"operation":"vault-import"`, also written by `import_mem_palace`) carries `drawersSkippedPartialWrite` after `tunnelsCreated` and before `occurredAt`, as Swift does; the value is the `ImportReport` counter. Removed the Known divergence (BUG K-243) note and the "except the vault-import receipt" qualifier in the `entry` row and the VaultBridge concordance row. No signature, field or requirement changes; PATCH. |
| 2.1.1 | 2026-10-24 | PATCH. Resident vault sync Known divergence notes only; no signature, field or key changes. K-246 is reinstated for the restart path: the 2.1.0 row closed it as a whole, but it is closed for the live-cycle race only, and the restart overwrite (a vault edit made while the service was stopped is overwritten by the startup export and never imported) stays open at sev 1 under S-32. The Known divergence id lists in the Resident vault sync section and in the Known divergence summary gain K-246 (the restart residual itself is described in VAULTKIT_SPEC § 6). K-502 is added for the screen-rejection overwrite: a rejected note is never imported or conflict-checked, and an export at its path overwrites it with no record. S-33 sets the intended behaviour (the export waits while the rejection stands; the rejection is recorded once as a policy-blocked import beside `blockedDeletions`, never the note text). The Swift comment at `VaultResidentService.swift:630-635` states the current behaviour under the same label. Current `VaultResidentService.swift` citations after the expanded comment are refreshed (+4 from old :633); historical citations are unchanged. The restart fix and the rejection-wait fix are not in this version. |
| 2.1.0 | 2026-10-22 | Landed 2026-10-24. Amended 2026-10-23: a FIFO gate serializes resident cycles across awaits, with the timed watcher entering before polling; drain, retry and export are one cycle (`VaultResidentService.swift:633-653`, `:710-736`; `VaultWatcher.swift:64-87`). Inner calls bypass the gate. Stop wakes queued callers with zero reports and does not wait for the admitted cycle. Two red-first parked-import tests cover premature export and lost conflicts; a queued-stop test covers lifecycle release. ReconcileReport comments describe its mixed export/inbound outcomes, and the recorder shares the adapter's first-note-wins link map. Public signatures are unchanged, including `VaultWatcher.start(onChange:)`. K-246 / resident-conflict-detect, K-359: kit version follows VAULTKIT_SPEC 2.1.0. `ReconcileReport`, `ResidentConflict` and `BlockedVaultDeletion` conform to `Equatable` (additive; no signature change). The Swift import path records one `ResidentConflict` when a note's vault text or new path and its estate drawer both changed since the last sync, or when an edit is at a previously synced path an export moved its lineage away from, and does not import that vault text. Only an export moves a lineage's synced path. A human rename or copy keeping a synced `moot_id` at a new path imports with no conflict unless the estate body also changed; an unchanged body keeps the `moot_id` lineage (B-3), an edited body is filed under its path lineage by the existing `moot_id` hijack guard (`DrawerMapping.swift:492-510`), and a copy follows the rename rule. Neither a rename nor a copy moves the synced path, so a later vault-only edit to either file imports with no conflict. Six real-service tests cover those controls and the new-path double changes; the rename-with-body-edit control failed before the fix, and the copy-then-edit and rename-then-edit controls failed before an import stopped moving the synced path. Stale-path history is run-local, so a leftover file after restart is reconciled as a new path, not a remembered stale path (K-244). Only an exportable estate version is then written back through the `.exportable` fence; a non-exportable one stays in the estate, the vault keeps its text, and `estateContent` is held in process (its code-block comment is added). `pendingConflicts` is populated, and the `pendingConflicts` comment in the code block is restated. Baselines take the import's verified read and the export's rendered text. The estate poll drains vault deltas and retries any failed import for its retained, merged paths or full-vault scope before exporting; no new vault change is required, and exports stay deferred until a covering import succeeds. Real unreadable-file tests cover recovery, merged selected-path retries and full-vault startup retries. K-247 remains open for operator-visible status. `VaultWatcher` keeps nested paths under a symlinked vault root; no signature change. The K-246 note is removed (reinstated for the restart path in 2.1.1), resident comments are corrected, and source citations are refreshed, including the VaultBridge citations moved to the merged lines. K-359 completes the DrawerMapping UDC text: an explicit non-empty frontmatter `udc` is preserved as-is, else the `"000"` sentinel (`fallbackUDC`, Rust `fallback_udc`) is classified by the GeniusLocusKit capture seam through EideticLib (R-118). MINOR: additive conformance and a behaviour correction to the Swift resident sync. |
| 2.0.0 | 2026-10-22 | vault-r118-classify-removal (K-309, K-20, K-310; R-118, R-201): the `classifyOnImport` flag is removed from `DrawerMapping` in both ports. Swift `init(addedBy:embeddingModelID:)` and Rust `DrawerMapping::new(added_by, embedding_model_id)` lose the flag parameter, and the stored field goes with it. Swift VaultKit no longer depends on EideticLib; FDC classification of imported drawers is owned by the GeniusLocusKit capture seam in both ports, and the Deferred EideticLib item is removed. The dead Swift `importChromaRow` helper is deleted (K-20); no interface names it. MAJOR: a public init parameter and a public field are removed (VERSIONING § 1.1, R-201 item 3). |
| 1.28.7 | 2026-10-22 | K-292 / K-293 / resident-label-key-case: kit version follows VAULTKIT_SPEC 1.28.7. The Swift resident screen rejects a note whose `sensitivity` or `exportability` key is not spelled exactly but equals one of them when lowercased, whatever its value and also beside the exact key (R-230); the note is dropped and its path logged private. Manual import mapping keeps its exact-key rule and `normal` fallback; the Rust port is unchanged, and the Rust resident screen carries this rule when K-241 lands. K-293 is a comment-only change to the label parser doc comments in `DrawerMapping.swift`. The Resident vault sync paragraph and source citations are refreshed. PATCH correction to the existing fail-closed automated-mode contract; no signature, field or key changes. |
| 1.28.6 | 2026-10-22 | K-261 / resident-inbound-gate: kit version follows VAULTKIT_SPEC 1.28.6. The Swift resident screen rejects present, non-empty sensitivity or exportability labels the mapping does not recognise; absent or empty labels and recognised labels retain their existing behaviour. Rejection logs mark note paths private. Manual import mapping and the Rust port are unchanged. The Resident vault sync paragraph and source citations are refreshed. PATCH correction to the existing fail-closed automated-mode contract; no signature, field or key changes. |
| 1.28.5 | 2026-10-21 | Kit version follows VAULTKIT_SPEC 1.28.5. The resident import screens inbound notes before import (Swift only): `VaultResidentService` rejects a note marked `exportability: private`, `sensitivity: restricted` or `secret`, and a note whose explicit or path lineage already holds a restricted or secret row, then imports the survivors from the same snapshot. The Resident vault sync section names the screen. The inbound-screening Known divergence (BUG K-240) pointer is dropped (the screen is in code); K-241 to K-242 and K-244 to K-247 remain, and the `VaultResidentService.swift` citations are refreshed to the moved lines. No signature, field or key changes. PATCH: the rules already stood at SPEC § 6. |
| 1.28.4 | 2026-10-21 | Kit version follows VAULTKIT_SPEC 1.28.4. The `ImportReport.drawersSkippedPartialWrite` field comment is restated against LOCUSKIT_SPEC 3.92.0: the cascade rolls back, so the refusal leaves no orphaned successor. No signature, field or key changes. The Known divergence (BUG) notes carry K-240 to K-247 (R-164 item 7) and the receipt citations are refreshed. |
| 1.28.3 | 2026-10-19 | Kit version follows VAULTKIT_SPEC 1.28.3. Rust `rusqlite` drops the `bundled` feature and declares `sqlcipher`, `limits`, `modern_sqlite` and `hooks` (the persistence-kit set plus `hooks`), with the `sqlcipher` path crate as a direct dependency. The linked engine is the vendored SQLCipher 4.16.0 / SQLite 3.53.1 before and after: `sqlcipher` takes precedence over `bundled` in libsqlite3-sys whenever it is enabled in the graph, so the change removes a declaration that had no effect on the link. No public Rust surface change; the Swift port is unchanged. Rust engine gate `linked_sqlite_engine_tests` added. |
| 1.28.2 | 2026-10-18 | Kit version follows VAULTKIT_SPEC 1.28.2. Comment and dead-code cleanup, no interface change: the Rust `import_palace` streaming branch and its unused chroma-row helper are gone, and the write-strategy text now states that `PalaceBridge` and `JsonImportBridge` always write bulk in `BULK_WINDOW` / `bulkWindow` windows while the `use_bulk` / `useBulk` size gate is consulted by `VaultBridge` only. |
| 1.28.1 | 2026-10-16 | Kit version follows VAULTKIT_SPEC 1.28.1 (a `VaultWatcher.swift` line-anchor correction in the SPEC). No interface change. |
| 1.28.0 | 2026-10-14 | Synced to both ports; SPEC and INTERFACE now carry one kit version (VAULTKIT_SPEC jumps from v0.15.2 to 1.28.0). Added: `JsonImportBridge` section (limits, seed schema types, `JsonSeedFile.parse`, `JsonImportReport`, `importSeed` / `import_seed`, the Rust-public resume helpers) and its concordance rows; `ImportPolicy` section and row; `MemPalaceImportLimits` init and the Rust constants and struct; `MemPalaceImportBudget` (both ports) and rows; `PalacePump` `init(client:queue:delayPerItem:now:)` / `new(delay)`, `checkDrift` / `check_drift`, the drawers-only and four-noun methods in both ports, and `PalacePumpError`; Rust `VaultBridge` signatures; `ExportReport` / `ImportReport` inits; "Resident vault sync (Swift only)" section for `VaultResidentService`, `VaultWatcher`, `VaultResidentError`, `ReconcileReport`, `ResidentConflict`, `BlockedVaultDeletion`, `isVaultFenced`, with Known divergence (BUG) notes (no Rust port; `ResidentConflict` never constructed and `pendingConflicts` always empty; `ReconcileReport` unused; `Date()` in the service); palace and JSON receipt shapes. Corrected: `PalaceBridge.init(kit:limits:)` and its `limits` property (the doc showed `init(kit:)`); the palace write strategy (always 2,000-row windows, not the 250,000 stream threshold); `VaultKitError` lists `exportBrickedEstate` and every Rust case; `MCPClientError` is a coded struct (`code`, `description`); the `DrawerMapping`, `VaultBridge`, `PalaceBridge`, `PalacePump`, `VaultKitError` concordance rows; the `VaultBridge` / `PalaceBridge` code fences (the report structs and the palace prose sat in the wrong blocks); the concordance names the crate, not a source path; "Out of scope" no longer calls the resident sync future work; `MCPClientError` init and `unsupportedPlatform`, and the internal `importSeed(...windowSize:)` / `pub(crate) import_seed_windowed` test seam. Known divergence (BUG) under Audit receipts: the Rust vault-import receipt (also `import_mem_palace`) omits `drawersSkippedPartialWrite`; the `entry` row and the `VaultBridge` concordance row no longer claim it identical. Earlier entries are not renumbered; versions 1.24.0, 1.25.0 and 1.26.0 repeat (see the 1.27.1 entry) and 1.18.0 sits out of place; date order is authoritative. |
| 1.27.2 | 2026-10-13 | Changelog wording: process references removed. No contract change. |
| 1.27.1 | 2026-10-12 | Combines the entries of two development lines (one to 1.27.0, the other to 1.26.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. |
| 1.26.0 | 2026-10-09 | No signature change. The JSON import's relationship pass files its facts inside `beginDeferredFactVectors` / `endDeferredFactVectors` (Rust `begin_deferred_fact_vectors` / `end_deferred_fact_vectors`), paying them in encoder batches at the pass's end (VAULTKIT_SPEC v0.14). |
| 1.27.0 | 2026-10-07 | Both ports. `DrawerMapping` stores `defaultAddedBy` / `DEFAULT_ADDED_BY` for a frontmatter `addedBy` naming the JSON or palace importer; Rust applies it to the tunnel actors that read the frontmatter too. |
| 1.26.0 | 2026-10-07 | Both ports. `VaultClassMarker.backfill` / `vault_class_marker::backfill` match through LocusKit's `VaultImportRule` / `vault_import_rule` and set bit 30 only (bit 18 untouched); `VaultClassMarker.otherImporters` / `OTHER_IMPORTERS` removed; the JSON and palace importers' actors are the LocusKit constants (VAULTKIT_SPEC v0.10 B-12). |
| 1.25.0 | 2026-10-07 | Both ports. `DrawerMapping` sets the vault-class bit on LocusKit operational bit 30 (`.isVaultClass` / `IS_VAULT_CLASS`), never bit 18; `VaultClassMarker.backfill` / `vault_class_marker::backfill` sets bit 30 and clears bit 18 on the drawers it matches and returns the number changed (VAULTKIT_SPEC v0.9 B-12). |
| 1.25.0 | 2026-10-07 | Resumable JSON import (VAULTKIT_SPEC B-12), both ports, default behaviour with no new argument: a record the estate already holds exactly as the seed says (content, kind, event time, wing, room, subject) is skipped. `JsonImportBridge.assertStrictAppend(file:occupied:)` / `assert_strict_append` are replaced by `presentRecords(file:handle:occupied:defaultWing:) async throws -> [String: PresentRecord]` (Swift, internal) / `JsonImportBridge::present_records(&self, file, handle, occupied, default_wing) -> Result<HashMap<String, PresentRecord>, VaultKitError>`, which throws the first diverging record's `lineage collision … with different <field>` error before any write; new `firstMismatch` / `first_mismatch` and `PresentRecord`. `JsonImportBridge.buildFrames(file:defaultWing:)` / `build_frames(file, default_wing)` take the records to write (`buildFrames(records:defaultWing:)` / `build_frames(records, default_wing)`). `JsonImportReport` gains `drawersAlreadyPresent`, `factsAlreadyPresent`, `tunnelsAlreadyPresent` (Rust `drawers_already_present`, `facts_already_present`, `tunnels_already_present`): `drawersWritten`, `factsWritten`, `tunnelsCreated` count this call's writes only, and `drawerIDByRecordID` carries every record. The import receipt gains `drawersAlreadyPresent`, `factsAlreadyPresent`, `tunnelsAlreadyPresent` after their written counterparts. The `moot_json_import` reply is unchanged. |
| 1.24.0 | 2026-10-07 | JSON seed strict-append check (VAULTKIT_SPEC B-12): `JsonImportBridge.occupiedLineageIDs(handle:among:) -> LineageOccupancy` (Swift, internal) / `JsonImportBridge::occupied_lineage_ids(&self, handle, lineage_ids: &[Uuid]) -> Result<LineageOccupancy, VaultKitError>` replaces the snapshot of every estate lineage (the `now` parameter is gone); new `JsonImportBridge.seedLineageIDs(file:)` / `seed_lineage_ids(file)`; `assertStrictAppend` / `assert_strict_append` are unchanged. The check reads O(records in the seed) rows through GLK `occupiedLineageIDs`, with no row limit, and every row blocks (any row carrying the lineage, whatever its state, trust or sensitivity). Both ports. |
| 1.24.0 | 2026-10-06 | Both ports. `DrawerMapping` sets the vault-class bit (LocusKit operational bit 18) on every import frame; `DrawerMapping.defaultAddedBy` / `DEFAULT_ADDED_BY`; new `VaultClassMarker.backfill` / `vault_class_marker::backfill` (with `otherImporters` / `OTHER_IMPORTERS`) for drawers imported before (VAULTKIT_SPEC B-12). The Rust crate depends on persistence-kit (it was a dev-dependency). |
| 1.23.0 | 2026-10-04 | `MCPStdioClient` / `McpStdioClient`: a request written to a server that exited or closed its stdin is a typed error (Swift `MCPClientError`, Rust `McpClientError::Io(BrokenPipe)`), never a SIGPIPE that ends the process; tests in both ports. |
| 1.22.0 | 2026-09-28 | Import tails end with the fact-vector pass (VAULTKIT_SPEC B-6): the vault import (`importNotes` / `import_notes`), the palace import (Swift `PalaceBridge.importPalace`; Rust through the `moot_palace_import` background reindex) and the JSON import (`moot_json_import`, in the background in both ports) delete retired facts' span rows and write the span vectors every active fact still owes. `ImportReport` fields unchanged; `enqueuedForEncode` counts drawers only. |
| 1.21.0 | 2026-09-17 | `VaultKitError.seedFileInvalid(String)` / `VaultKitError::SeedFileInvalid(String)`: every decode and validation failure of a JSON seed file (`JsonSeedFile.parse` / `JsonSeedFile::parse`) now carries this case instead of `adapterError`, so a caller can tell the caller's-file class from an unresolved path, the on-disk byte ceiling or a lineage collision, which keep `adapterError`. The ARIA surface answers the new case as an `invalid_argument` refusal. Both ports. |
| 1.20.0 | 2026-08-15 | Review gate (VR-01 Part 3, Codex Finding B: apply imported notes never surfaced for review). `VaultBridge.importVaultReconciling` / `import_vault_reconciling` now returns `(report, selectedPaths)`; new `VaultBridge.reconcileSelection` / `reconcile_selection` computes the identical selection (candidates ∪ missing) without importing, via a shared private `missingPaths` / `missing_paths` helper: one body of code, so the dry-run's surfaced set and apply's imported set cannot diverge. `moot_vault_reconcile` lists the missing set and the import-set total in BOTH modes; apply imports exactly the surfaced set and re-stamps the manifest for imported paths (hashes captured at reconcile start; legacy manifests converge to schema v2 after one apply, so surfaced notes do not re-surface forever). Both ports. |
| 1.19.0 | 2026-08-15 | Manifest certification (VR-01 Part 2, Codex Finding A: reconcile skipped changed notes after a manifest reset). `ExportReport` gains `notePaths` / `note_paths`: the vault-relative paths the export wrote (`stableSourceKey + ".md"`), i.e. the only notes whose disk content is known to agree with the estate's record at export time. The tool-layer drift manifest now carries `version: 2` and stamps ONLY that written-paths receipt: a whole-disk enumeration certified foreign / scope-excluded / user-edited-but-unexported notes nobody verified, and a note so mis-certified matched the manifest on the next reconcile and was never surfaced again. Un-stamped notes classify as **added** (changed / needs review); a legacy manifest (no `version` key) has no trustworthy prior hashes, so every current note classifies changed / needs review: fail toward surfacing, never silence. Both ports. |
| 1.17.0 | 2026-08-12 | `JsonImportReport` gains `drawerIDByRecordID: [String: String]` (Swift) / `drawer_id_by_record_id: BTreeMap<String, String>` (Rust): seed `record.id` → the drawer id capture minted for it, one entry per record. The import pipeline already built this map to resolve fact and tunnel endpoints and then discarded it, so carrying it out is a projection, not new work. It closes a real gap: a record's lineage is deterministic (FNV-1a-128 of the record id) but the drawer id is minted at insert and no recall surface addresses a drawer by lineage, so a caller could not identify what it had just imported except by searching for its own content: which cannot be made exact, because ranking decides what comes back. Additive; every existing caller is source-compatible. Surfaced on the ARIA lane by `moot_json_import`'s new `return_id_map` argument (see ARIA_MCP_INTERFACE 1.41.0). Both ports. |
| 1.16.0 | 2026-08-03 | Receipt `filedAt` unit contract corrected. The row documented the Rust bridge as filing `now / 1000` in "the diary's epoch-seconds convention". That conversion was removed by the seconds→milliseconds caller migration: `VaultBridge::write_receipt` now passes the caller's `now` unconverted, because epoch milliseconds is the unit `TypedValue::Timestamp` codes and `HLCGenerator::send` consumes. The old text described a conversion that no longer exists and named a diary convention that does not: a caller following it would have filed every receipt as a 1970 record. No port divergence: Swift's `writeReceipt` takes a `Date` and always did, so only the Rust half was ever unit-bearing. Doc-only; the corresponding code change and its `import_filed_at_is_epoch_millis` guard are in VaultKit. |
| 1.15.0 | 2026-08-03 | Bounded the MemPalace importer's reads (Codex finding `7398704cea488191a2ce153ad1d5b016`, availability). New public `MemPalaceImportLimits` (Swift) / `MemPalaceImportLimits` + `MAX_*` constants (Rust) and `MemPalaceImportBudget`; new `limits` property on `MemPalaceChromaAdapter` and `PalaceBridge` (both defaulted, so every existing call site stays source-compatible). Four ceilings (`tunnels.json` max bytes checked before the file is opened, max SQLite rows, max materialized bytes, and a SQLite progress-handler step budget) accounted against one budget per import so rows and bytes are real totals. Every breach names the limit AND the observed value via `adapterError`. Defaults sized against the measured real palace with the headroom factors documented in the table above; identical values in both ports, asserted literally in both suites. Swift `metadataRows` no longer materializes the largest scan twice (new internal `forEachRow`), matching the Rust cursor. rusqlite gains the `hooks` feature for `progress_handler`. Front-matter version corrected from a stale 1.13.0 (a 1.14.0 entry already existed below). |
| 1.14.0 | 2026-07-23 | Clarified that the watched-source scheduler is a planned 1.1 resident control-layer mission, not a `VaultBridge` responsibility; linked the lifecycle and automated sensitivity requirements in `VAULTKIT_SPEC.md`. |
| 1.13.0 | 2026-07-16 | Concordance table: added two missing public Rust types re-exported at the `vault_kit` crate root. (1) `PalaceItemJobPayload`: the four-noun checkpoint-job payload struct (fields: `noun`, `source_id`, `body`, `call`); Swift-internal counterpart also documented. (2) `CheckpointQueue`: Rust-only dependency-free maildir-style filesystem queue that stands in for QueueKit on the Rust leg; public methods `mount`/`send`/`send_item`/`pending_jobs`/`read_job`/`read_item_job`/`complete` documented. Both types live in `vault_kit::palace_pump` and were re-exported via `lib.rs` but had no concordance rows. |
| 1.18.0 | 2026-08-13 | Reconcile narrowing: (1) `VaultAdapter` gains `toIR(vaultURL:includingPaths:)` / `to_ir_filtered`: a defaulted read-then-filter, overridden by `ObsidianAdapter` so an unselected note is never read from disk or parsed. (2) `VaultBridge.importVault(includingPaths:)` / `import_vault_filtered` now push the selection into the adapter instead of filtering after a full read. (3) New `VaultBridge.importVaultReconciling` / `import_vault_reconciling`: reconcile apply mode imports its candidate set union the notes the estate does not hold, where the missing set is COMPUTED from the caller's vault paths against the estate snapshot the import already needs, a vault path is missing when no drawer answers to it under either the path's lineage or the export path. Replaces the earlier whole-vault import that closed the data-loss hole. Both ports. |
| 1.12.0 | 2026-07-16 | Audit corrections: (1) `VaultExportScope` default corrected from `.believed` to `.exportable` (CAND-032 shipped before the doc was updated): fixed in prose, enum annotation, MCP tool table, and both concordance rows (`VaultExportScope` Rust Default, `moot_vault_export` scope). (2) `VaultProgress` typealias added (Swift + Rust). (3) `VaultAdapter` protocol extended with `fromIR(_:to:progress:)` / `from_ir_with_progress` overload. (4) `VaultBridge.export` scope default and all bridge method signatures updated to include `progress: VaultProgress?` parameter (present in source since T7; missing from doc). (5) `VaultBridge.importVault(includingPaths:)` and `importMemPalace` updated with `mode` and `progress` params. (6) `PalaceBridge.importPalace` updated with `progress` param. (7) `ImportReport` four missing fields added: `drawersSkippedUnchanged`, `drawersSkippedTombstoned`, `drawersSkippedPartialWrite`, `enqueuedForEncode` (FINDING-1a, FINDING-1b). (8) Import receipt JSON updated to include `drawersSkippedPartialWrite`. (9) Concordance table rows corrected for `VaultAdapter`, `ImportReport`, `VaultBridge`, and `PalaceBridge`. |
| 1.11.0 | 2026-06-28 | Path-traversal hardening (planned lockdown). `ObsidianAdapter.fromIR(_:to:)` and `ExchangeAdapter.decode(_:)` now enforce vault containment as a security boundary. A shared `containedVaultURL(forRelativePath:under:)` helper (Swift) / `contained_vault_path` free function (Rust) validates every vault-relative path before any filesystem access: rejects `..`, absolute prefixes, backslash separators, empty and `.` components (lexical phase). A second pass via `ensureContainedInVault(_:under:)` (Swift) / `write_contained_file` (Rust) re-checks the fully-resolved path with symlink expansion (`resolvingSymlinksInPath` / `canonicalize`) and rejects pre-existing symlinks at the destination. `ExchangeAdapter.decode` validates `pathComponents` entries with the same lexical rules before projecting them to `NoteIR`. Both phases share identical rejection vocabulary across Swift and Rust. Errors surface as `VaultKitError.adapterError` (Swift) / `VaultKitError::AdapterError` (Rust): fail-closed, never silent. Both ports. |
| 1.10.0 | 2026-06-25 | T7 (one engine, many gates): `importVault` / `importVault(includingPaths:)` / `importMemPalace` and the shared `importNotes` core replace `batch: bool` with `mode: EncodeSpeed`, matching `importPalace` (T1). All source gates (MemPalace, Obsidian, OKF, Markdown vaults) now run the SAME ingest policy: encode SPEED is caller-declared, the bulk-vs-stream WRITE strategy is size-gated automatically via the new single-source `ImportPolicy` (`streamThreshold` = 250k; Rust `import_policy`). Each importer calls `setEncodeSpeed(mode)` then size-gates by item count, so adding a gate never re-invents the write strategy. Both ports. |
| 1.9.0 | 2026-06-25 | T1 (encode mode): `importPalace` / `import_palace` replace the `batch: bool` arg with `mode: EncodeSpeed` (`.foreground` default / `.background`): encode SPEED (drain QoS) only. The WRITE strategy is now chosen automatically by source size (`streamThreshold` = 250k rows): ≤ threshold → one bulk `captureBatch` transaction; above → per-item streaming. The caller no longer selects the write strategy. Both ports. |
| 1.8.0 | 2026-06-22 | Added `PalaceBridge`: direct MemPalace → substrate import bypassing NoteIR (PAR-PB-1). Reads three palace stores (chroma.sqlite3, tunnels.json, knowledge_graph.sqlite3). Four import guards: tombstone, content-idempotent dedup, sensitivity floor, tunnel signature dedup. Swift `async`; Rust synchronous. Exposed as `moot_palace_import` MCP tool. Added concordance row and public struct documentation. |
| 1.7.0 | 2026-06-18 | `ObsidianAdapter` extended to be an OKF v0.1 superset. Added `pureObsidianLinks` flag (Swift `Bool`) / `pure_obsidian_links: bool` (Rust), default `false`. Default mode emits `type:` frontmatter key (OKF required), frontmatter `tags:` array, standard-md `[alias](relpath.md)` links, and one `index.md` per folder. Pure-Obsidian mode (`true`) emits `[[wikilinks]]` (legacy). Both ports read unified wikilinks + standard-md links via `parseAllLinks`/`parse_all_links`. `index.md`/`log.md` skipped on import. All existing callers of `ObsidianAdapter()`/`new()` remain source-compatible (defaulted param). |
| 1.6.0 | 2026-06-14 | (prior) |

## Earlier entries, moved from VAULTKIT_SPEC.md on 2026-11-11

### 3.0.1 -- 2026-11-10

agent-ab007208dbcbcfbda (VaultKit)

### 3.0.0 (2026-10-25)

S-90 / K-633 (vault-typed-init-refusal). MAJOR: the Rust `VaultKitError` gains the public variant `SqliteInitializeRefused(persistence_kit::StorageError)`, and the refusal's Display text changes (the `VaultKit adapter error:` prefix is gone). Both break consumers that match the enum exhaustively or read the message. When SQLite initialisation is refused in the process (R-272), every VaultKit palace read open (`PalaceBridge` `chroma.sqlite3` and `knowledge_graph.sqlite3`, and the `MemPalaceChromaAdapter` read-only open) returns `SqliteInitializeRefused` carrying the original StorageError (`SqliteInitializeFailed { rc }`). Swift is unchanged: it rethrows `StorageError.sqliteInitializeFailed(rc:)` and gains no case. The two ports now agree on a typed refusal, and the § 6 Known divergence (BUG K-633) is removed. Both ports' real-failure tests reach the refusal through EstateEncryption's test-only initialisation seam, which is never enabled in production. The 2.4.2 entry below stays as the record of the interim label. The front-matter description states the document's purpose without a versioned status note.

### 2.4.2 (2026-10-25)

K-633 (S-90 interim). PATCH, label only; no behaviour change. The § 6 row for the initialisation refusal states the current behaviour under Known divergence (BUG K-633) in place of Port difference: Swift propagates `StorageError.sqliteInitializeFailed(rc:)` unchanged, and Rust carries the refusal's Display text verbatim in `AdapterError`, with no prefix. The typed Rust variant (S-90) is not delivered. It is pending ee-init-seam-feature and S-84 (real-failure twins), and this document does not claim that a Rust typed case exists. The INTERFACE concordance carries the same label. The resume-helper port differences in the INTERFACE are unchanged.

### 2.4.1 (2026-10-24)

sqlite-open-routing-vaultkit (R-261 step 2). PATCH: the MemPalace readers' read-only open routes through PersistenceKit. Swift `SQLiteReadOnly` opens through `SQLiteOpen.sqliteOpenV2` with `SQLITE_OPEN_READONLY` on the vendored SQLCipher engine. Rust `PalaceBridge` and the chroma adapter open through `persistence_kit::sqlite_open_v2` (READ_ONLY; the adapter adds NO_MUTEX). An initialisation refusal is rethrown unchanged in Swift (`StorageError.sqliteInitializeFailed(rc:)`) and carried as `AdapterError` with its Display text verbatim in Rust. A refusal is never reported as palace not found. No signature, receipt or invariant change.

### 2.4.0 (2026-10-24)

S-33 closes K-502. MINOR: a new public record type `BlockedVaultImport` (`vaultPath`, `detectedAt`) and `VaultResidentService.blockedImports`. While a note the inbound screen rejected sits at a path, every resident export (startup resync, estate poll, conflict write-back) leaves that file byte-unchanged; other paths export as usual. The held note still resolves in links and the folder index, and `notesExported`, `ExportReport.notePaths` and the export receipt exclude it. Each standing rejection (path plus SHA-256 digest of the rejected text) is recorded once; a further edit at a still-rejected path records one more. The hold ends when the note next passes the screen (it then follows the ordinary import path) or leaves the path. The Known divergence (BUG K-502) label is removed from § 6. Swift only, because the resident sync has no Rust port (K-241). No signature change to `export` or `fromIR`. Current `VaultResidentService.swift` citations are refreshed to the moved lines. The read-failure hold (§ 6, Same rejection) is stated in the same release.

### 2.3.0 (2026-10-24)

palace-json-refused-batch (S-49, A1, A2). MINOR: the direct palace import (PalaceBridge) and the palace KG entity capture no longer abort on a refused bulk batch. A `bulkWindow` window whose `captureBatch` / `capture_batch` is refused with the typed `DisciplineViolation` case is re-run one frame at a time, each as a `captureBatch` batch of one (B-10); a refused update is counted in `drawersSkippedPartialWrite`, a refused new lineage is a plain skip, and committed frames alone count `drawersWritten`, `drawersUpdated` and `fdcUnclassified`. A refused KG entity capture is classified the same way and the import continues. The `palace-bridge-import` receipt gains `drawersSkippedPartialWrite` after `tunnelsCreated` and before `occurredAt`, byte-identical across ports. The vault and MemPalace-through-NoteIR rules are unchanged. The JSON seed import keeps its abort, with no new report field or receipt key, because phase 3 skips exactly matching lineages or throws "lineage collision" before any write, making the occupied-lineage typed refusal unreachable for a single writer. No signature change.

### 2.2.1 (2026-10-24)

PATCH. A startup-scope import failure keeps the restart classification until an import succeeds, and K-246 gains a watcher-tick clause. No requirement, signature, field or key changes.

- **Startup classification kept while the failure stands (K-543).** A failed import records whether its attempt classified. While a startup-scope failure stands, the estate-poll retry and any watcher or manual import that absorbs the full-vault scope apply the restart row classification. The failure clears when a covering import succeeds. A failure that begins with no startup-scope failure standing retries ordinary, as before.
- **K-246 clause.** If the import that clears a startup failure is a timed watcher tick, a note left awaiting the startup export has no baseline until the next export, and a human edit in that window imports as a plain vault edit. That is the stampless both-changed case, so K-246 stays open at sev 1 for it.
- **Tests.** Red-first tests cover the retry path and the watcher path; a control covers a retry after a later, non-startup failure.
- **Citations.** Current `VaultResidentService.swift` citations are refreshed to the lines after the classification change. Historical changelog rows keep their numbers.

### 2.2.0 (2026-10-24)

refused-update-receipt (R-205, S-38, K-249). MINOR: a vault import and a MemPalace-through-NoteIR import (the shared VaultBridge import core) no longer abort on a refused bulk batch. When `captureBatch` / `capture_batch` is refused with the typed `DisciplineViolation` case, VaultBridge re-runs the batch's qualified notes per item (S-38); each refusal is a refused update counted in `drawersSkippedPartialWrite` on the update path, or a plain skip on a new lineage, and the import writes its receipt. Any other error still throws. The direct palace import (PalaceBridge) and the JSON seed import are unchanged: they still abort on a refused batch. B-5 now states the typed classification (no text match) and the per-item re-run. K-249: the "partial write" wording in the import receipt paragraph and in B-5 is replaced by refused update: the cascade rolls back, so a refusal leaves no partial write. The counter name is kept.

### 2.1.3 (2026-10-24)

PATCH. The resident restart path imports the vault before the startup export, and K-246 is narrowed. No requirement, signature, field or key changes.

- **Restart import first (S-35).** `performStartupResync` runs the startup import before the startup export. With no baseline, each screened note is classified against its lineage's rows: a body equal to the believed row takes the ordinary import; a body equal to a superseded row is skipped and the export writes the estate version; a body equal to no row imports. A vault edit or an estate edit made while the service was stopped is now imported or exported respectively.
- **K-246 narrowed.** The restart residual is the stampless both-changed case: the vault body imports with no `ResidentConflict`. The retry finding (a failed startup import is retried by the export without the restart classification) is recorded in § 6. The S-36 manifest stamps are the later fix.
- **Tests.** Three restart tests were added to `VaultResidentServiceTests.swift`; two failed before the fix.
- **Citations.** Current `VaultResidentService.swift` citations are refreshed to the moved lines. Historical changelog rows keep their numbers.

### 2.1.2 (2026-10-24)

K-243 closed: the Rust vault-import receipt (`"operation":"vault-import"`, which `importMemPalace` also writes) now carries `drawersSkippedPartialWrite`, in the same position as Swift (after `tunnelsCreated`, before `occurredAt`). The value is the `ImportReport` counter the Rust import already maintains. The receipt key is written by both ports, so the Known divergence note under § 4 (I-11) and the B-5 parenthetical are removed. PATCH: no requirement is added or redefined (VERSIONING § 3.3); the "partial write" naming and the B-5 typed-classification text are unchanged.

### 2.1.1 (2026-10-24)

PATCH. Two divergences are recorded against the 2.1.0 resident sync, and no requirement, signature, field or key changes.

- **K-246 reinstated for the restart path.** 2.1.0 closed K-246 as a whole. It is closed for the live-cycle race only (the FIFO cycle gate). The restart overwrite (`start()` runs the startup export before the watcher, so a vault edit made while the service was stopped is overwritten and never imported) stays open at sev 1 under S-32. The § 6 restart residual is now its own `Known divergence (BUG K-246)` block; K-244 keeps the "no manifest" block. The 2.1.0 entry's restart-residual pointer, which said K-244, is corrected here.
- **K-502 recorded for the screen-rejection overwrite.** A rejected note is never imported or conflict-checked, and an export at its path overwrites it with no record. S-33 sets the intended behaviour: the export to that path waits while the rejection stands, and the rejection is recorded once as a policy-blocked import beside `blockedDeletions` (path and detection time, never the note text). The code does not do this yet, so § 6 states the current behaviour as Known divergence (BUG K-502) and the citation is corrected to `VaultResidentService.swift:630-635`.

The Swift comment at `VaultResidentService.swift:630-635` is corrected to the same current behaviour and label. The INTERFACE Known divergence id lists gain K-246 and K-502. Current `VaultResidentService.swift` citations after the expanded comment are refreshed (+4 from old :633); historical citations are unchanged. The restart fix and the rejection-wait fix are not in this version.

### 2.1.0 (2026-10-22)

K-246 / resident-conflict-detect (amended 2026-10-23, landed 2026-10-24): the Swift resident sync detects a double change. A FIFO cycle gate serializes startup resync, timed vault ticks before watcher polling, estate ticks and manual checks/exports across all awaits; the vault drain, retry and export form one cycle, with ungated inner calls. Stop resumes queued callers with zero reports without waiting for the admitted cycle. The two parked-import regression tests (`conflictCycleGateBeforeLineageLookup`, `conflictCycleGateAfterVaultReread`) failed before the gate with premature export, overwritten vault text and no conflict; they check ordering, one conflict, the estate version and the following cycle. `stopResumesQueuedResidentCycles` checks stop while an import is parked, with bounded condition waits rather than fixed sleeps. `timedTicksQueueBehindParkedImport` runs the real 1 s watcher and estate-poll timers: while a manual check is parked inside its cycle and both sides edit the note, both timed ticks must queue at the gate and the contested vault text must survive, and after release one conflict is recorded and the estate version wins; it failed with either timer's gate entry removed (the watcher tick polling directly, or the estate loop calling the ungated export). `ReconcileReport` comments distinguish exported-note counts from inbound conflict/deletion outcomes. Export rendering and baseline recording share `ObsidianAdapter.keyByName(for:)`. When a note's vault text (or its new vault path) and its estate drawer both differ from the baseline the service last agreed for that lineage, the note is not imported, one `ResidentConflict` is appended to `pendingConflicts`, and the baseline advances to the current estate body (and, at the synced path, the current vault text), so the event is recorded once (`VaultResidentService.swift:471-519`). An exportable estate version is written back to the vault in the same cycle (`:571-573`); the privacy fence keeps a non-exportable one out, so nothing is written back, the vault keeps its text, and `ResidentConflict.estateContent` is held in process only. Only an export moves a lineage's baseline path. An edit to a previously synced path an export moved the lineage away from (such as the old file an estate rename leaves) is a conflict at that old path, not an import, recorded once per distinct text (`:482-494`, `:588-597`). A human rename or copy keeping a synced `moot_id` at a new path imports with no conflict unless the estate body also changed; then it records one double-change conflict and keeps the estate edit (`:495-519`). An import sets a lineage's baseline only when it has none or is synced at that path, and a double change at a new path advances only the baseline estate body (`:554-566`, `:508-514`), so a rename or copy never moves the baseline path and a later vault-only edit to either file imports with no conflict. A different path is no longer stale by itself: an unchanged body imports into the `moot_id` lineage (B-3), while an edited body is filed under its path lineage by the existing `moot_id` hijack guard (`DrawerMapping.swift:492-510`), and the `moot_id` lineage keeps its prior content. A copy follows the rename rule. Stale-path history is run-local; after a restart a leftover file is reconciled as a new path, not a remembered stale path (K-244). The import baseline is the text of one further read that must parse to the imported note, or the batch fails and is retried (`VaultResidentService.swift:453-466`); the export baseline is the text the export rendered and wrote, not a later read (`:681-690`). § 6 Automated mode states that a screen-rejected note is never imported or conflict-checked, is logged, and is overwritten by an export at its path. The estate poll drains vault deltas, then retries any failed import for its retained paths or full-vault scope before exporting (`:633-647`). Failed scopes merge and clear only on a covering import's success, ordered by a monotonic generation counter; no further vault change is required, and exports stay deferred while a failure remains. `VaultWatcher` keeps nested vault-relative paths under a symlinked vault root (`VaultWatcher.swift:143-168`). `ReconcileReport`, `ResidentConflict` and `BlockedVaultDeletion` conform to `Equatable` (additive, MINOR). K-246 is closed for the live-cycle race and its note is removed; the restart path stays open at sev 1 (corrected in 2.1.1). The conflict gate is tested in both orders (`conflictGateVaultTickFirst`, `conflictGateEstatePollFirst`), with an estate rename and a later edit to the old file (`conflictGateEstateRename`), a non-exportable lineage (`conflictGateNonExportableLineage`) and repeated events on one lineage (`conflictGateRepeatedEvents`); the single-side controls are `conflictControlEstateOnly` and `conflictControlVaultOnly`; `conflictControlVaultRenameWithEdit` is the red-first evidence (it recorded a conflict before the fix) and asserts the path-lineage outcome, and `conflictControlVaultPathChangeWithoutEdit`, `conflictGateVaultPathChangeWithEstateEdit` and `conflictControlVaultCopyWithEdit` cover human renames and copies with unchanged text, body edits and estate edits; `conflictControlVaultCopyThenEditEither` and `conflictControlVaultRenameThenEdit` are the red-first evidence that an unchanged copy or rename does not move the baseline path (each recorded a conflict before that rule) and cover later vault-only edits to the original, the copy and the renamed file; the symlinked-root watcher is `watcherReportsNestedPathsUnderSymlinkedRoot`. Real unreadable-file failures cover recovery without a new delta (`residentRetriesFailedVaultImportWithoutNewDelta`), merged selected-path retries (`residentMergesFailedImportPaths`) and full-vault startup retries (`residentRetriesFailedFullVaultImport`). All are in `VaultResidentServiceTests.swift`. Resident comments and source citations, including the K-242 `Date()` lines, are refreshed. The restart residual, where the startup export overwrites a vault edit made while stopped, remains open under K-246 at sev 1 (corrected in 2.1.1; K-244 keeps the manifest). K-247 records next-poll retry with no backoff and no operator-visible failure state; it remains open for status. K-241, K-242, K-244 and K-245 also remain open. K-359 completes the INTERFACE DrawerMapping UDC text: an explicit non-empty frontmatter `udc` is preserved as-is, else the `"000"` sentinel (`fallbackUDC`, Rust `fallback_udc`) is classified by the GeniusLocusKit capture seam through EideticLib (R-118). The VaultBridge citations are refreshed to the merged lines.

### 2.0.0 (2026-10-22)

vault-r118-classify-removal (K-309, K-20, K-310; R-118, R-201): the
`classifyOnImport` flag is removed from `DrawerMapping` in both ports. The
Swift `init` loses its `classifyOnImport:` parameter, the Rust
`DrawerMapping::new` loses its `classify_on_import` parameter, and the stored
field goes with each. The Swift VaultKit target no longer links EideticLib.
FDC classification of imported drawers is owned by the GeniusLocusKit capture
seam in both ports (§ 2, I-9). The dead Swift `importChromaRow` helper is
deleted (K-20), and the § 6 Rust-port divergence carries `BUG K-241` (K-310).
MAJOR: a public init parameter and a public field are removed
(VERSIONING § 1.1, R-201 item 3).

### 1.28.7 (2026-10-22)

K-292 / K-293 / resident-label-key-case: the Swift resident screen now rejects a note whose `sensitivity` or `exportability` frontmatter key is not spelled exactly but equals one of them when lowercased, whatever its value and also when the exact key sits beside it (R-230). The note is dropped and its path logged private, like the other rejections. Exact lowercase keys, manual import mapping and the Rust port are unchanged; the Rust resident screen carries this rule when K-241 lands. K-293 is a comment-only change to the label parser doc comments in `DrawerMapping.swift`. The § 6 screen paragraph and source citations are refreshed. PATCH correction to the existing fail-closed automated-mode contract; no signature, field or key changes.

### 1.28.6 (2026-10-22)

K-261 / resident-inbound-gate: the Swift resident screen now fails closed on a present, non-empty sensitivity or exportability label the mapping does not recognise, dropping and logging the note like other rejected candidates. Absent or empty labels and recognised labels retain their existing behaviour. Manual import mapping and the Rust port are unchanged. All resident rejection logs mark note paths private. The § 6 screen paragraph and source citations are refreshed. PATCH correction to the existing fail-closed automated-mode contract; no signature, field or key changes.

### 1.28.5 (2026-10-21)

The resident import now screens inbound notes before it imports them, so the two Known divergence (BUG K-240) notes for inbound screening in § 6 Automated mode are removed, and the sentence before them states that the two inbound rules hold. `VaultResidentService` (Swift only; K-241 stays open) reads the candidate notes once, rejects a note marked `exportability: private` or `sensitivity: restricted` or `secret`, and rejects a note whose explicit or path lineage already holds a restricted or secret row, logging each rejection with its path. Survivors import from that same screened snapshot. The rejection is a drop, not a quarantine. No requirement is added or redefined: the § 6 rejection rules already stood, and this is code meeting them and dropping the divergence notes (VERSIONING § 3.3), so PATCH. No signature, field or key changes. Covered by the seven resident tests in `VaultResidentServiceTests.swift` (`residentRejects*` and `residentImportsPublicNoteUnchanged`). The `VaultResidentService.swift` citations in this document are refreshed to the moved lines, and the Vault to estate bullet names the screen. Of the Known divergence ids, only the inbound-screening one (K-240) is closed; K-241 to K-242 and K-244 to K-247 remain.

### 1.28.4 (2026-10-21)

Restated against LOCUSKIT_SPEC 3.92.0 (cascade-rollback): the supersession cascade is all-or-nothing, so a DisciplineViolation on the update path leaves no orphaned successor. B-5 and the Swift and Rust comments, the `ImportReport` field docs and the refusal reason text now say the refusal rolls back and the estate is unchanged. The `drawersSkippedPartialWrite` / `drawers_skipped_partial_write` field, the `skippedWithPartialWrite` / `SkippedWithPartialWrite` case and the receipt key keep their names. No requirement is added or redefined (VERSIONING § 3.3), so PATCH. The untracked Known divergence (BUG) notes gain their ids (R-164 item 7, R-159 item 10): K-240 inbound screening and restricted/secret lineages, K-241 no Rust resident port, K-242 wall clock, K-243 Rust receipt omits `drawersSkippedPartialWrite` (the counter stays, so K-243 stays open), K-244 no manifest, K-245 startup-only resync, K-246 no conflict detection, K-247 no operator status or retry. The `VaultBridge.swift` and `vault_bridge.rs` citations of the receipt and the counter are refreshed.

### 1.28.3 (2026-10-19)

Rust engine link declaration only, no behaviour change. The Rust crate links the vendored SQLCipher 4.16.0 / SQLite 3.53.1 engine, the same engine PersistenceKit uses, and its manifest now declares that engine directly (`sqlcipher`) instead of a `bundled` feature that the crate graph already overrode. This SPEC names no engine, so its text is unchanged; the version moves with VAULTKIT_INTERFACE so the pair stays in step.

### 1.28.2 (2026-10-18)

Comment and dead-code cleanup, no behaviour change. The Rust `import_palace` loses its commented-out per-item streaming branch and the unused chroma-row helper that only that branch called. The write-strategy text and B-10 now state the live behaviour: `PalaceBridge` and `JsonImportBridge` always write bulk in `BULK_WINDOW` windows, and the `use_bulk` size gate is consulted by `VaultBridge` only. No contract change.

### 1.28.1 (2026-10-16)

Resident-sync divergence note: the `VaultWatcher.swift` line anchor is corrected to the current lines. No contract change.

### 1.28.0 (2026-10-14)

The version jumps from v0.15.2 to 1.28.0: SPEC and INTERFACE now carry one
kit version, the next after the higher of the two (INTERFACE 1.27.2). Every
claim below was checked against both ports.

- § 1, § 2: four import paths, not three; the JSON seed lane
  (`JsonImportBridge.importSeed` / `import_seed`) and `moot_json_import`
  are in scope, and so are the vault-class mark and the resident sync.
  QueueKit is stated as the Swift pump's checkpoint layer (Rust:
  `CheckpointQueue`); the dreaming pipeline stays out of scope.
- § 3, I-1: the two exceptions to "no direct store access" are named: the
  upgrade backfill `VaultClassMarker` (PersistenceKit `Storage`) and the
  MemPalace readers (the palace's foreign SQLite, read-only). Dependencies
  and consumers updated (EideticLib, QueueKit; AriaResident and the mootx01
  community daemon run the resident service).
- I-2: covers `JsonImportBridge` and the pump's injected clock; Known
  divergence (BUG): `VaultResidentService` calls `Date()`.
- I-11: the JSON seed import's receipt is listed. Known divergence (BUG):
  the Rust vault-import receipt (also written by `import_mem_palace`)
  omits `drawersSkippedPartialWrite`, so it is not byte-identical to Swift.
- I-17: only `VaultBridge` consults the 250,000-item stream threshold;
  `PalaceBridge` and `JsonImportBridge` always write in 2,000-row windows.
- § 6: `exportBrickedEstate` / `ExportBrickedEstate` added to the error
  table. "Planned 1.1 resident automation" becomes "Resident vault sync":
  what the shipped Swift `VaultResidentService` and `VaultWatcher` do, and
  the planned requirements kept, each one the code does not meet carrying
  a Known divergence (BUG) note (no Rust port; no manifest; startup-only
  resync; no retry; no conflict detection or `ResidentConflict`; no inbound
  screening of private, restricted or secret notes; restricted/secret
  lineages changeable; no operator status).

Earlier entries are not renumbered. The v0.15.1 entry explains why some
version numbers appear twice below; date order is authoritative.

### v0.15.2 (2026-10-13)

Changelog wording: process references removed. No contract change.

### v0.15.1 (2026-10-12)

Combines the entries of two development lines (one to v0.11, the other to v0.15). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### v0.15 (2026-10-09)

A JSON import call's closing Merkle rollup covers only the rooms and wings of the drawers that call wrote, plus the estate root (Rust `import_seed_windowed` through `Estate::rollup_rooms_for_drawers`; Swift through GeniusLocusKit `reindexMissing(among:)`), instead of recomputing every root in the estate per seed file. The roots equal a full recompute's (GENIUSLOCUSKIT_SPEC 4.63.0).

### v0.14 (2026-10-09)

A JSON import call files its facts inside one fact-vector deferral (GENIUSLOCUSKIT_SPEC 4.62.0), both ports: each fact is stored with its vector debt set and the relationship pass ends by paying every owed fact in encoder batches, so the call returns with its facts vectored as before, at a page of facts per encoder call instead of one call per fact. A failure inside the pass still closes the deferral before the error propagates.

### v0.11 (2026-10-07)

B-12: vault import stores
`vaultkit-import` for a frontmatter `addedBy` naming the JSON or palace importer,
so a re-imported drawer matches the vault-import rule. Both ports.

### v0.10 (2026-10-07)

B-12: the
backfill matches through LocusKit's vault-import rule and sets bit 30 only;
bit 18 is untouched. `VaultClassMarker.otherImporters` / `OTHER_IMPORTERS`
are gone; the importers' actors are LocusKit's constants. Both ports.

### v0.9 (2026-10-07)

B-12: the vault-class mark is
LocusKit operational bit 30, not bit 18 (reserved for the 1.2 read-only lock,
SPEC_LOCKED_ZONE). `DrawerMapping` sets bit 30; `VaultClassMarker.backfill` /
`vault_class_marker::backfill` sets bit 30 and clears bit 18 on the drawers it
matches. Both ports.

### v0.13 (2026-10-07)

B-12: a JSON import call enqueues encode jobs only for the drawers of its own seed, written in this call or already present (`drawerIDByRecordID` / `drawer_id_by_record_id`). The deferred encode sweep is scoped to that set (`reindexMissingDeferred(among:)` / `sweep_reindex_missing(handle, Some(ids))`), so twenty calls into one estate no longer each enqueue every still-unindexed drawer in the estate. A resumed call queues its present-but-unindexed drawers and nothing for present drawers that are already indexed or already have a live job. `enqueuedForEncode` / `enqueued_for_encode` reports that scoped count.

### v0.12 (2026-10-07)

B-12: the JSON seed import resumes. A record the estate already holds exactly as the seed
says (content, kind, event time, wing, room, subject) is skipped and counted in
`drawersAlreadyPresent`; a record whose lineage is held by anything else is still a hard
error before any write; facts and tunnels already present are not filed again
(`factsAlreadyPresent`, `tunnelsAlreadyPresent`). The import receipt carries the three
already-present counts. Default behaviour, no new argument. Both ports.

### v0.11 (2026-10-07)

B-12: the JSON seed strict-append check looks up only the seed's own lineage ids
(indexed, bounded, no row limit) instead of hydrating every drawer in the estate on
each import call, and every row blocks: withdrawn rows at any trust or sensitivity
level and absorbed constituents now refuse an import that reuses their lineage, as
active and erased rows already did. Both ports.

### v0.9 (2026-10-07)

B-10: the bulk window is 2,000 rows, down from 125,000, in both ports. A
120,000-row JSON seed part was one transaction of minutes; the encode drain,
the import tail's lexicon builds and the next part queued behind it and the
Swift SQLite gate refused them after 60 s. Atomicity per window is unchanged.

### v0.8 (2026-10-06)

B-12: every drawer a vault import
captures carries the vault-class bit (LocusKit operational bit 18), and
`VaultClassMarker.backfill` / `vault_class_marker::backfill` marks drawers
imported before. The Rust crate depends on persistence-kit for it, as the Swift
target does. Both ports.

### v0.8 (2026-10-06)

B-6: the JSON seed import's `enqueuedForEncode` counts every drawer still
owed an encode. Rust `JsonImportBridge` sweeps once uncapped and enqueues
every missing drawer in 10,000-drawer slices; the count used to stop at
10,000 and the rest waited for a later sweep. Swift already counted every
pending drawer.


### v0.7 (2026-09-28)

B-6: the vault, palace and JSON import tails end with the fact-vector pass,
which deletes retired facts' span rows and writes the span vectors every
active fact still owes; the per-tail placement in each port is listed.
`ImportReport` is unchanged. Both ports.

### v0.6 (2026-09-17)

§ 6 gains `seedFileInvalid` / `SeedFileInvalid`: the JSON seed lane's decode
and validation failures are their own error class, distinct from the
availability-class `adapterError` (unresolved path, byte ceiling, unreadable
file, lineage collision). Both ports.

### v0.5 (2026-08-15)

B-7/B-8 extended for VR-01 Part 3 (Codex Finding B: apply imported notes
never surfaced for review): reconcile surfaces the full import set
(candidates ∪ missing) in both modes via one shared computation, apply
imports exactly the surfaced set, and a successful apply re-stamps the
manifest for imported paths (schema-v2 convergence). Dry-run remains
write-free; apply's only side-channel write is the B-7 manifest re-stamp.

### v0.4 (2026-08-15)

B-7 tightened for VR-01 (Codex Finding A: reconcile skipped changed notes
after a manifest reset): a manifest entry is now defined as a certification
of vault↔estate agreement at stamp time. Schema-v2 manifests stamp only the
export's written-paths receipt (`ExportReport.notePaths`); legacy manifests
(no `version` key) certify nothing and every current note classifies
changed / needs review. Fail toward surfacing, never silence.

### v0.3 (2026-08-03)

Bounded the MemPalace importer's reads and stated the adapter's trust
posture as a behavioural contract: the palace root is UNTRUSTED input, so
its size is an attacker-influenced value rather than a fact the importer
may assume. Four ceilings now hold for every MemPalace import, on both the
`MemPalaceChromaAdapter` path and the `PalaceBridge` direct-import path:
a `tunnels.json` maximum size checked BEFORE the file is opened, a maximum
SQLite row count, a maximum total of materialized column bytes, and a
SQLite progress-handler step budget that abandons a query whose plan
degenerates. Rows and bytes are accounted against ONE budget per import,
so both are real totals rather than a per-store allowance.

Two guarantees are load-bearing for callers. First, **a breach names both
the limit and the observed value**: an import that dies on an
unexplained cap is worse than one that is slow. Second, **a normal palace
imports exactly as before**: the defaults are sized against a measured
real palace with the headroom factors recorded in
`VAULTKIT_INTERFACE.md`, and the limit VALUES are identical in both ports
and asserted literally in both suites, because divergent caps would mean
an import that succeeds in one port and fails in the other.

Streaming was ruled out rather than overlooked: `VaultAdapter.toIR`
returns a fully-materialized array whose contract is deterministic order
by `stableSourceKey` bytes, and that sort requires every note resident.
Bounding the reads is the fix; the one materialization that could be
removed inside the adapter (the Swift chroma scan's second copy) was.

Front-matter version corrected from a stale v0.1: a v0.2 entry already
existed below.

### v0.2 (2026-07-23)

Documented the planned 1.1 resident vault scheduler: continuous eligible sync,
full-resync triggers, manifest commit rules, `moot-mgr` observability, and the
fail-closed automated-mode gate that excludes private/non-exportable,
restricted, and secret content.

### v0.1 (2026-07-16)

Initial authorship. Covers behavioral invariants and contracts for the
1.1.x codebase: privacy-tier enforcement, sensitivity floor,
four import guards, ImportPolicy auto-size-gate, audit receipt contract,
CorpusDocument strict decode, FNV-1a lineage anchor, vault containment,
OKF v0.1 superset, palace bulk window, and cross-port conformance
requirements.

## 4.0.0 -- 2026-11-11

- 2026-11-11 — agent-a44b6fed28c710f5f (S-459; no K or R id): a palace import whose fact-vector pass fails now returns a typed error carrying the ImportReport written so far and the pass's error, and files no receipt, so the next import retries the pass: Swift `VaultKitError.factPassFailed(report:cause:)` (with a manual equality, a description and a LocalizedError description for that case), Rust `VaultKitError::FactPassFailed { report, cause }` (Display unchanged from the old text). The vault import is unchanged. INTERFACE and SPEC carry the new case in both twins.

## 4.1.0 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.

## 4.1.1 -- 2026-11-12

- 2026-11-12 — agent-ab09fb7750c11b3b3 (no K or R id cited; S-474 sets the bound): the import hold bound is a 10 s validation bound per import write transaction, a Rust validation-group test; the row bound is an integration test on a real SQLite file. VAULTKIT_SPEC B-10 keeps the row-count rule and states its cost (about 2-4 s in a debug build) and the 10 s validation bound. Test group and documentation only; no product change.

## 4.1.2 -- 2026-11-13

- agent-a44be5b02b545dd78: VaultKit Swift: palace prepare failures name the query (prepare <query>: <diag>)

## 4.1.3 -- 2026-11-13

- 2026-11-13 — agent-a5739c086fa564693 (S-526 item 5): a KG fact rides an export with its drawer only if it passes the tier rules itself (secret never; restricted only under the private-tier opt-in; under exportable, only an exportable fact), in both ports; the export counts stay drawer counts; VAULTKIT_SPEC I-3 and I-4 and VAULTKIT_INTERFACE say so.

## 5.0.0 -- 2026-11-14

- 2026-11-14 — agent-a655587cd2c1672ff (K-242, K-597, PF-2): the resident vault service takes its clock as a required injected closure with no default, and a cancelled start can be retried; an export with a non-empty withholding set through an adapter that cannot withhold is refused with the adapter error case before anything is written. The public initialiser changes and the INTERFACE section Resident vault sync (Swift only) follows it; the SPEC section Resident vault sync follows the code.
- 2026-11-14 — vaultkit-spec-s1-clock (K-242, S-544): VAULTKIT_SPEC and its public twin state the injected clock (init takes now:, no default), that startup classification skips tombstoned rows, and cite the moved screen and watcher by name; the K-242 Known divergence is removed; no requirement changed.

## 6.0.0 -- 2026-11-15

- 2026-11-15 — agent-afd40526dc022fb37 (K-244, S-36, S-544, S-545, S-567, S-574): VaultKit gains the B-7 export manifest codec (canonical bytes, read-merge-write under a lock with a temporary file and rename, drawerID stamps, a refusal for a manifest newer than version 2), and the resident service reads and advances the stamps and decides restarts by a usable stamp; the Swift NoteIR and PalaceEnvelopePayload mootID decode vectors are added. VAULTKIT_INTERFACE and AGENTS gain the codec, stamp and restart rows; no SPEC section changes.
- 2026-11-15 — vaultkit-spec-s2 (S-575, K-244, K-246): VAULTKIT_SPEC names VaultKit as the owner of the B-7 codec and the blocked-import reasons, states the stamp rule (a stamp advances once its cycle's baselines are set; a failed export stamps read-back notes, a failed import stamps nothing) and the restart rule with and without a usable stamp; K-244 closes and K-246 is restated as built. SPEC sections changed as stated; no INTERFACE section changes.

## 6.1.0 -- 2026-11-16

- 2026-11-15 — agent-a0d9bf16069c8467f (no K or R id): the export manifest keeps unknown numbers exactly as read, keeps the first value of a repeated key, and names its invalid-JSON error; the in-memory vault test helper is one shared test-support target.

## 7.0.0 -- 2026-11-16

- 2026-11-16 — agent-a2670006025525dfd (no K or R id): VaultKit export manifest decode: validity is decided by the parser (the JSONDecoder gate is gone), strict UTF-8 in strings, nesting refused beyond 127 (serde_json's default limit); VAULTKIT_INTERFACE's Decode bullet states the narrowed guarantee, and the public twin matches.

## 8.0.0 -- 2026-11-22

- 2026-11-21 — agent-a567894ea7e3f6247 (VaultKit, Rust half of the vault kit in the Rust-half set R-364; K-241, S-605, S-646, R-368, R-369, R-372): the Rust resident vault sync (service, cycle gate, startup restart decision, import and export cycles, watcher) is built and its known divergence K-241 closed; the export manifest is read and merged on disk through the Rust codec, with an owner-only, no-follow exchange-adapter staging write, a refused link at the destination, and a Windows merge lock. Manifest keys follow Swift's canonical equivalence, and unknown numbers are kept as read. The VaultWatcher and the resident service refuse a poll interval below one second in both ports. The Rust test seams are an opt-in feature, and the real-disk and shared-vector tests move to the integration group.
- 2026-11-18 — rust-half-docs (S-529, S-533, S-538, S-547, S-549, R-364): the Rust half of moot-mgr closes its daemon gap lines in the design documents.
- 2026-11-20 — rust-half-docs (R-364, R-369 item 3, S-529, S-533, S-538, S-539, S-563; Kong rust-half-docs#1): the spec set states the Rust half as built: the Rust community half and manager lane (MOOTX01_CLI_SPEC §5.18 and §5.23, D-23), the Rust resident vault sync (VAULTKIT_SPEC), the stable first-party provider and community hook on the manager lane (ARIA_MCP_SPEC §12.5, §13), the Rust manager-lane client (MOOT_MGR_SPEC §14, §17) and the Rust default host (§5.23: the dispatcher always holds its default estate). Open: the LAN paragraph's ledger-count sentence is a comment finding for orc (rust-half-docs#1).

## 9.0.0 -- 2026-11-28

- 2026-11-22 — xtntxuvsnntmtyuztnqzwywrnmqtltyz (VaultKit, security fix-forward, sev 2): the Obsidian export checks that a folder's existing ancestor resolves inside the vault root before any folder is created, so a symlinked or dangling link in the vault can no longer make folders outside it; both ports refuse with one message, and the nested and dangling cases are tested in each port.
- xqpnoqlxpowzlzutzsmyzwkykltyykzu: VaultKit: carry R-295's throwing HLC send. PalacePump.enqueue(notes:) and enqueueItems stamp each job with try; a refused stamp reaches the caller as PalacePumpError.counterExhausted(HLCError), stopping at the refused item with earlier jobs' checkpoint kept. PalacePumpError moves to its own file. Swift only: VaultKit Rust makes no HLC call (palace_pump.rs:263 sends to its own CheckpointQueue). Refusal tests added. Also restates the INTERFACE major level that b103ae681b lost (ResidentConflict.id removed, VaultWatcher accessors internal), closing xtntxuvsnntmtyuztnqzwywrnmqtltyz#1.
- upktvnnxpkvxumwuxyrmkrmlskstrrkn: VaultKit: exclusive export create, resident startup ordering
- rttsunplktkmrqmqmyozswmpxvkwuuwk: VaultKit: export recheck before replacing a vault note (BUG K-901); import test asserts the outcome
- swtrzqmtzlkwkmovpolpmtlxmtvvvtmk: VaultKit: contained vault-file read opens no-follow and reads from the handle (security fix-forward, Kong N3, Orc #35043)
- srxvulyzurtunlxnwxwlpyostvrtsktv: VaultKit: import walk reads each note through a no-follow open (security fix-forward); two MCP client tests move to the integration group; two comments restored
- lwlxvqttvtkkvknzwrrtpopzvpxlttpr: VaultKit: vault walk and contained read open each folder from its parent's handle without following a link (security fix-forward, both ports); folder-link refusal text; Rust import runs the reindex-missing pass loop; reindex_max_jobs seam; canonical batch maps
- usuwokqlwrttronxklrwulomtxluwvpm: VaultKit: containment refuses a leading tilde and a colon in any component (security fix-forward); exchange export reports a link at the target as exportTargetExists; child-spawn tests moved to the integration group
- tnlmrtpskzwpxymnnwoxkqqlooklxmrx: docs: VAULTKIT_SPEC C-6 names the refusal kinds each port's containment tests assert, and the VAULTKIT_SPEC and VAULTKIT_INTERFACE public twins are regenerated (make public-docs)
- vwlrtruxystqlquypwmsvtuvypvznnwq: VaultKit: Swift containment gates apply the lexical rule per Unicode scalar; MCP test helpers move to the setup file; docs follow
- vlzloqsstnsxkklrqnrywnpzszpvzsok: VaultKit: Swift resident snapshot and import walk apply name rules per Unicode scalar, matching Rust; docs and comments follow
- xtsvwwyvlsltllztooozztsvonypyoqt: SPEC lines for the resident daemon's frozen refusal and the install reuse open, the VaultKit C-10 parity sentence, and re-pointed daemon cites; public twins regenerated

## 9.0.1 -- 2026-11-29

- nzlotrxoqxowtlmpooypnystrruyyukx: VaultKit: small-files conversion, both ports (M3): one symbol per file, files at or under 150 lines, tests split by behaviour; no behaviour, name or path change

## 10.0.0 -- 2026-11-30

- pvmvwlltzuvqmqommpyoxrxlqpxkvyko: VaultKit: import follow-ups, both ports. Signatures: KG triple and tunnel signatures are one length-prefixed encoding (each part: UTF-8 byte length, a colon, the text) and signature sets hold UTF-8 bytes, so importNote / import_note take byte sets; an anchorless triple anchors on the empty string. Guards: a KG entity or triple whose id is empty or NULL is refused and counted in itemsSkipped, in the direct palace import and in importNotes / import_notes for kg_entity / kg_triple notes from any adapter; the MemPalace KG readers read a NULL id as the empty string (Rust no longer aborts on NULL). Re-import: a palace triple with no key also matches a stored fact with no foreign key whose sourceDrawerID is the triple id, so an estate an older Rust import filed does not refile. One Rust json_string and one Swift nonEmpty. Docs: INTERFACE and SPEC state the batch; VaultResidentService properties are public internal(set).

## 10.0.1 -- 2026-11-30

- uklqzzqzpmovxqtksyskkwvzwukmynmz: VaultKit: review cleanups. The legacy triple id re-import test moves to the Rust integration program (its Swift twin is already integration); the collision pair tests fold into the signature key encoding tests in both ports; 27 over-150-line test files state why in their header; VAULTKIT_INTERFACE names the five-part tunnel signature (source wing, source room, target room, label, kind) in three places.

## 10.1.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)

## 10.1.1 -- 2026-12-09

- ynwurmmnzlmzqrzszlrmtzywruvwvyrr: orc: spec text and a zone check for published code. jin.toml adds swift-estate-surgery-zone, the estate-surgery integration group as its own zone check. VAULTKIT_SPEC names the Rust vault and palace fact-pass functions that call encode_owed_fact_vectors. GENIUSLOCUSKIT_SPEC states every condition FactExtractionKit's permits_leaving_device checks. Doc-Level: patch

## 10.1.2 -- 2026-12-09

- spzxvkomtupyvrsnmvrrxxrnqrtmstqn: VaultKit: the seed import no longer swallows a failed end of the deferred fact vectors, and begin is called with try (Swift); waiting_count is test-only (Rust)

## 10.1.3 -- 2026-12-09

- wuksxvutwtskysmzxossnyrrvlwrsnry: VaultKit: adopt GeniusLocusKit batch 3 in both ports: Rust seed import refuses a stale handle at begin and lets end error win, the vault encode sweep is tested on a closed handle, a discriminating Swift test pins the end refusal

## 10.1.4 -- 2026-12-09

- wqnrtpxkllzlxwnoknyoqlqvzkopqvtz: orc: GENIUSLOCUSKIT_SPEC states GLK batch 3 as landed: the deferral pair and the Rust paged fact-vector steps refuse a stale handle with estateNotOpen before any depth or page is touched; the duty census, its writes and the retrain refuse a closed or mid-close handle and nothing is inherited on reopen; sensitivity writers check the registry first in both ports; lattice apply on a closed handle throws estateNotOpen; a drain cut short by a close. Public twin regenerated. Doc-Level: minor

## 10.1.5 -- 2026-12-11

- xukmpzwqtvsrtvuzpzkunvxokusmltzs: VaultKit: pass a fixed now at every GLK staged-default call (stage 2 of the caller-instant migration)

## 10.1.6 -- 2026-12-11

- nlnqzuuytkrxnxpssxkrtkztymxoxwwq: squash zone/orc

## 10.1.7 -- 2026-12-11

- torpooqztznuwlroosvskyyxruwmpqms: land torpooqztznuwlroosvskyyxruwmpqms (orc)

## 10.1.8 -- 2026-12-11

- nonnvozkxuylxwkvqummmurzvlkonrpx: land nonnvozkxuylxwkvqummmurzvlkonrpx (VaultKit)

## 11.0.0 -- 2026-12-14

- psxnvlnotwvzovwuqrzxkvuzlqznwtzm: VaultKit (RUSTSEC-2026-0459, rusqlite 0.44 ahead of the bump): MemPalaceImportBudget::install_progress_guard takes the connection as &mut Connection, as rusqlite 0.44 progress_handler requires (0.31 takes &self, so the same code compiles on both). Its three callers (open_read_only.rs, import_palace.rs x2) bind let mut conn and pass &mut conn. The rusqlite pin stays 0.31; Cargo.toml and Cargo.lock unchanged; the Result that 0.44 progress_handler returns is handled with the bump. Unit check: vault-kit-unit 510 proven; zone-check clean; G4 PASS (vault-kit-integration 299). Docs seat: VAULTKIT_INTERFACE.md:435 install_progress_guard signature takes conn: &mut Connection. Doc-Level: none
- nlykppnsyuprqkvknukrouuupzrzpqqs: land nlykppnsyuprqkvknukrouuupzrzpqqs (VaultKit)

## 11.0.1 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 11.1.0 -- 2026-12-24

- kpmmvnronkrwxwwpkzlqppzkvwkqllzv: land kpmmvnronkrwxwwpkzlqppzkvwkqllzv (VaultKit)

## 11.1.1 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)

## 11.1.2 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 12.0.0 -- 2026-12-24

- ysrrrlstxrmvmvtzvmqlmllmmolvpoqn: land ysrrrlstxrmvmvtzvmqlmllmmolvpoqn (VaultKit)

## 13.0.0 -- 2026-12-28

- wukxokxsmltqsxtmvlvxplrzklnmtplv: land wukxokxsmltqsxtmvlvxplrzklnmtplv (VaultKit)

## 13.0.1 -- 2026-12-28

- vospvqotxwswqkwlrzqrtntrlplmptqr: land vospvqotxwswqkwlrzqrtntrlplmptqr (VaultKit)
