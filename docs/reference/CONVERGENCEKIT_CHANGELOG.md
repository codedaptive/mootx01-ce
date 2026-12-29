# CONVERGENCEKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog

- 2026-10-16 — ct-federation: comments in the Swift Federation and None sources and rust/src trimmed of history, review IDs and other-port narration, and six false comments corrected to the code; comment-only.
- 2026-10-16 — comment-trim: comments trimmed across the remaining Swift sources, Swift tests, signed hosts, Package.swift and rust/tests; history and review labels removed and false comments corrected to the code; comment-only.
- 2026-10-16 — federation-defects (cut under R-59): the unused FedOutboxStore.drainLeftovers is removed (SPEC and INTERFACE 2.0.0), mission tags leave the Swift and Rust string literals, and the CloudKit narration leaves the Federation comments.
- 2026-10-16 — comment-review-1016: seven false comments corrected to the code, deferred-work comments restated as the current state, and review-round labels, history and restatements removed; comment-only.
- 2026-10-19 — pairing-dimension-trap (K-88): Pairing dimension outside the u32 range is refused at Swift decode and proposalSigningBytes cannot trap (SPEC/INTERFACE 2.0.2)
- 2026-10-23 — glk-observer-thread-storm: Dropping a FederationSyncEngine without disable() now stops its observer workers: Rust gains a Drop, the Swift state actor cancels its observer tasks in deinit (SPEC/INTERFACE 2.0.3, AGENTS 0.8)
- 2026-10-23 — k356-outbox-overflow-probe (K-356, R-256): regression test: one SQLite transaction of 1,100 rows fills the Federation outbox with every entry, in both ports (Swift and Rust twins)
- 2026-10-23 — convergence-cloudkit-observer-deinit: Dropping a CloudKitSyncEngine without disable() now stops its storage-observer tasks: the CloudKit state actor cancels them in deinit (SPEC/INTERFACE 2.0.4, AGENTS 0.9)
- 2026-10-23 — changelog-k408 (K-408): the zone log's pairing-dimension-trap, glk-observer-thread-storm, k356-outbox-overflow-probe and convergence-cloudkit-observer-deinit lines name their feature and carry the ids slot; log text only
- 2026-10-23 — convergence-poll-scheduler-leak (K-412): a CloudKitSyncEngine started with enablePolling and released without disable() now ends its AdaptivePollScheduler loop and cancels its pending sleep; the loop no longer holds the scheduler while it sleeps (SPEC/INTERFACE 2.0.5, AGENTS 0.10)
- 2026-10-23 — convergence-retryafter-clamp (K-437): the CloudKit poll scheduler caps its retry backoff floor at the idle-tier interval (300 s) and ignores NaN retry-after hints, so a huge or infinite server retry-after no longer crashes the process; `RetryPolicy` is unchanged. CONVERGENCEKIT_SPEC and CONVERGENCEKIT_INTERFACE 2.0.6.
- 2026-10-19 — p14-derivation-sync-red-tests: ConvergenceKit tests that enable() arms the drain on outbox leftovers and that restartEngine carries no drain.
- 2026-10-19 — p14-derivation-sync-red-writelocal: ConvergenceKit TwoEstateFixture.writeLocal waits for the written row's own outbox entry; test-only.
- 2026-10-23 — convergence-narrowing-guards: ConvergenceKit timestamp encode refuses exactly 2^63; proof-of-possession milliseconds throw invalidProof instead of trapping or clamping.
- 2026-10-24 — test-migration-ConvergenceKit: ConvergenceKit's 14 Rust integration-test files run as one program (the same 162 tests); the Swift SecretSync linkage audit now inspects the build of the run that loaded it, so its two tests pass under the Xcode runner; and the U7 proof host is compiled once per test process instead of about 150 times, with the eleven tests still over 5 s stating why. Test-only, no SPEC or INTERFACE change.
- 2026-10-24 — convergence-push-retryafter-floor (K-446, K-548): when CloudKit asks a sync push to back off for a record, the engine now waits that long (at most 5 minutes) before its next push cycle, and the push result reports the wait as retryAfterFloorMs. ConvergenceKit SPEC and INTERFACE 2.1.0.
- 2026-10-24 — convergence-push-retryafter-floor-2 (K-548): ConvergenceKit SPEC/INTERFACE re-booked from 2.0.7 to 2.1.0 MINOR.
- 2026-10-24 — convergence-skew-now (K-461, K-462, S-64): Records held because they come from a newer schema are now stamped with the sync pull's own clock reading and keyed by an id derived from the record. Holding the same record twice keeps one entry, and eviction order is reproducible. A pull that meets a refused record counts one conflict and carries on, with tests in both ports. CONVERGENCEKIT SPEC and INTERFACE 3.0.0 (MAJOR: `PendingSkewQueue.enqueue` takes `now`).
- 2026-10-24 — convergence-timestamp-range (R-273, R-280, S-73): Sync now judges a timestamp by the exact number as written, in both ports. It accepts only a whole number of seconds within ±2^53 (with -0 read as 0), refuses fractions, out-of-range values and extreme exponents with one structured error, and truncates a fractional date to whole seconds when sending. CONVERGENCEKIT SPEC/INTERFACE 3.1.0.
- 2026-10-25 — convergence-ts-unit (S-66, S-95): Rust sync now sends and receives timestamps in seconds, as Swift and the documented wire do, instead of milliseconds, and refuses a timestamp outside the accepted range with a structured error rather than overflowing; the Rust value conversion becomes fallible. CONVERGENCEKIT_SPEC and CONVERGENCEKIT_INTERFACE 4.0.0.
- 2026-10-25 — ck-observer-encode-refusal (security review finding): The Rust federation observer no longer drops a change it cannot encode without a trace. It now logs a diagnostic that names the table, but none of the row's data. It withholds the change without retracting it from peers and goes on observing. No interface change.
- 2026-10-25 — ck-observer-encode-twin-swift (R-14): A matching Swift test now confirms that the federation observer reports a change it cannot encode, withholds it without retracting it, and keeps going. Tests only.
- 2026-10-25 — ck-observer-swift-wording (K-663): The Swift federation observer's message for a change it cannot encode now matches Rust: it names only the table and says the change is withheld, not retracted, without exposing row IDs.
- 2026-10-25 — comment-fixes-ConvergenceKit: ConvergenceKit's code comments now name the right schema file and describe the retry, skew and overflow tests accurately. Comments only.
- 2026-10-25 — ck-hlc-backfill-to-upgrade (K-692): ConvergenceKit no longer rebuilds missing full-width sync clocks when the sync schema is ensured or sync is enabled; that repair is now a separate public call, CKSideSchema.backfillSyncHLCWireIfNeeded(storage:), which an upgrade runs before sync reads. ConvergenceKit SPEC and INTERFACE 4.1.0.
- 2026-10-25 — machinery-sweep-ConvergenceKit (R-137): ConvergenceKit's Swift test titles and failure messages no longer name team roles; every test's checks are unchanged.
- 2026-10-29 — s197-declared-reads (S-197, S-205, K-760): Storage readers declare their tables before use and report a failed read instead of treating it as empty or using defaults. QueueKit requires each connection to declare the queue table first and Swift reports storage failures as queue errors (QUEUEKIT 2.5.1); CognitionKit precise and connected recall and Rust grounded synthesis report failed estate reads, and Rust connected recall honours the caller's filter (COGNITIONKIT 5.1.0); ObserverSink's stats store refuses reads and writes outside open and declares its tables on open (OBSERVERSINK 1.8.2); ConvergenceKit refuses undeclared peer table names and declares its side tables, in both ports (CONVERGENCEKIT 4.1.1); AriaMcpKit reports a failed stats-store read and Rust recall refuses failed estate reads as Swift does (ARIA_MCP 9.0.14); LocusKit checks its erasure ledger by table existence, its wrappers forward the table and ledger checks, and its drawer store declares side tables, in both ports (LOCUSKIT 7.2.0); the app's QR pairing tests treat only a truly absent federation peers table as zero.
- 2026-10-29 — convergence-appendonly-insert-only (S-217, S-230, K-770): Sync now treats append-only tables as write-once: a record for a row the device already holds is never written over. Sync also gains calls that drop an erased source's queued outgoing and held incoming records inside the caller's transaction. ConvergenceKit SPEC/INTERFACE 4.4.0, Playground Rules v0.4.0.


## Earlier entries, moved from CONVERGENCEKIT_INTERFACE.md on 2026-11-11

### 4.9.1 -- 2026-11-10

agent-a24ff64705bc7ebef (ConvergenceKit)

### 4.9.0 -- 2026-11-05

Adds the Federation observer-drain wait as test support in both ports, not production API: the Swift product `ConvergenceKitFederationTestSupport` (`FederationObserverDrain.wait(storage:manifest:markers:timeout:)`, `FederationDrainMarker`, `FederationObserverDrainError`) and the Rust feature `test-support` with module `convergence_kit::test_support` (`wait_for_observer_drain`, `FederationDrainMarker`, `FederationObserverDrainError`, `DEFAULT_OBSERVER_DRAIN_TIMEOUT`). § 2 states the guarantee (writes that returned before the wait, on every push-eligible table), that in-flight writes are not covered, the refusal order and the three alternatives S-318 refused; § 7 records the deliberate differences (Swift rethrows the storage error, Rust returns `Storage { detail }`; Swift has a default timeout, Rust a constant). § 1 and § 5 list the seventh library product, the `ConvergenceKitConformanceTests` target that runs the cross-port conformance tests once, and the fifteenth Rust test module. `TwoEstateFixture`'s write helpers check every 5 ms under a 30-second hang guard that only bounds a failure (was a five-second yield loop). MINOR: additive public surface; no production behaviour, wire or schema change.

### 4.8.2 -- 2026-11-04

Version matches the SPEC, which corrects the Rust sensitivity-ceiling wrapper statement. No interface change.

### 4.8.1 -- 2026-11-03

The `SyncError.reenrollRequired` doc comment drops the active "not implemented" sentence (BUG K-792) and describes the enable-time recovery that `enable()` now runs under SPEC B-13 item 5: the supersession test compares the stored identity with the claim (a different slot, or the same slot at a higher epoch), the authoritative claim supplies the recovery slot without a second claim, then re-mint excluding B-19 fenced keys, identity persist and HLC generator update run before starting observers, the drain debouncer or data push/pull. Zone setup and registry I/O occur earlier. An unchanged slot and epoch re-mint nothing, but the confirmed identity is still saved. A failed remint leaves the previous identity persisted so a retry can detect supersession from its next claim. The comment also preserves the no-recall, no-newer-HLC-guarantee and captured-column-HLC rules. `enable()` raises no `reenrollRequired`; a claim failure throws its own error. No public signature, case, or schema changes. PATCH under K-770: the change implements an existing requirement and adds none. Version matches the SPEC.

### 4.8.0 -- 2026-11-03

The § 2 `OutboxStore` row specifies that `deleteMatchingOlderThan` propagates every query or delete error unchanged, returns the sum of actual deleted-row counts and opens no independent transaction. CloudKit uses its apply transaction's row store so a purge failure rolls back the apply and older-than deletions and fails the pull before the cursor is committed (SPEC B-12, R-310). `deleteMatchingParked` is unchanged: its count is attempted deletions of entries with a decodable UUID, including failed deletes, not actual removals; its query error propagates. The `SkewReplay` row states that every required older-than purge failure keeps a CloudKit held record queued, including a purge constraint refusal. MINOR under K-770: new requirements without public signature or schema changes; Swift-only CloudKit behaviour. Version matches the SPEC.

### 4.7.0 -- 2026-11-02

Makes the existing `ConvergenceKitCloudKitTestSupport` product public for integration tests (S-262), with plain imports, caller-owned storage handles and per-estate manifests. § 2 lists the Sendable fixture, fake and fault-injector actors, readable convergence report, fixture errors and script/target enums, their signatures and a caller-schema example. `detachAutomaticPush()` idempotently detaches the two setup-created automatic drains for explicit transport; setup's default automatic drain and restart semantics stay unchanged. Internal actor seams and the fault dequeue/error factory stay internal, with no new shipping CloudKit engine initializer or SPI. § 7 records the Swift-only exemption under Playground Rule 9. MINOR under K-770: additive existing-product API, no schema change; version matches the SPEC. K-791/S-266 corrects the `reenrollRequired` comment to match SPEC § 6's outbound fence ordering, after the leading pull and before any outbox read, removing the incorrect inbound requirement and gap claim. The separate required enable-time epoch-mismatch recovery remains unimplemented and is labelled BUG K-792.

### 4.6.0 -- 2026-11-02

Adds the expunge fence write, in both ports. Swift: `OutboundFenceStore.fenceEntries(tableName:rowKeys:in:sideTable:)`, `@discardableResult`, `async throws -> Int`, with `CKSideSchema.outboundFenceTable` (`"_ck_outbound_fence"`, side schema v11) and `FederationSyncEngine.outboundFenceTable` (`"_fed_outbound_fence"`, side schema v8) as its side-table arguments. Rust: `fed_outbound_fence_entries(txn, table_name, row_keys)` returning `StorageResult<usize>`, at the crate root from `federation.rs`. The § 1 and § 2 listings, the § 3 free functions and the § 7 Federation concordance name them. The `append` overloads, Rust `enqueue` and CloudKit's `remintAll` are documented as fence-checking, and the § 2 authorizer paragraph states that a fence withholding is not an authorizer verdict. No new error case: a fence read error surfaces as the append or push error it already maps to (SPEC B-19). The `remintAll` and `enqueue` behaviour is in SPEC B-19 and I-10 through I-12. The § 7 Federation row counts unique accepted entries across per-peer filtering and distinguishes surviving retry entries from independent fence purges. MINOR: public calls are added; no existing signature changes. Version matches the SPEC.

### 4.5.0 -- 2026-11-01

§ 4 states once, citing R-308 (K-783), that a storage error SPEC § 6 does not classify reaches a Federation engine caller in each port's idiom (Swift rethrows it unchanged; Rust returns `TransportFailure` with the operation, the step and the error's text); the § 7 Federation engine row and the Swift and Rust `pair` notes cite it.

The § 7 Federation engine row states that both ports count the decoded and authorized batch's records once when at least one peer accepts its envelope, and report 0 when none accepts. Confirmation still requires every peer to accept a nonempty batch, so a mixed send outcome reports the batch size while retaining the entire batch for retry. A normally completed paired push, including an empty batch, stamps the last push and emits exactly one completion event with its returned receipt; calls with no paired peers do neither, and the failed-confirm outcome is unchanged. MINOR: explicit Federation accounting and completion requirements are added; no public signature or schema changes. Version matches the SPEC.

### 4.4.2 -- 2026-10-29

The § 7 Federation engine row states that in both ports `push` confirms the delivered outbox entries before the last-push stamp, the receipt and the push-completed event, and that a failed confirm fails the push with none of those (Swift throws the storage error, Rust returns `TransportFailure`). The confirm deletes entry by entry outside any transaction, so the entries deleted before the failing deletion are gone and the failing entry and those after it stay queued for the next push. PATCH: the Rust code is corrected to the parity requirement SPEC B-12 already stated (Swift unchanged); no public signature change. Version matches the SPEC.

### 4.4.1 -- 2026-10-29

The Rust `pair` note says it persists the peer to `_fed_peers` before registering it, and that a failed write returns `TransportFailure` with nothing registered and no `PeerConnected`; the Swift `pair(with:family:)` note says it throws the storage error at the same point. The § 7 Federation engine row states the same order and failure for both ports. PATCH: the Rust code is corrected to the requirement SPEC B-12 already stated (parity; Swift unchanged); no public signature change. Version matches the SPEC.

### 4.4.0 -- 2026-10-29

Adds the drops by row key. Swift: `OutboxStore.deleteEntries(tableName:rowKeys:in:)` on `_ck_outbox` (active and parked entries), `FedOutboxStore.deleteEntries(tableName:rowKeys:in:table:)` and `PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)`, each `async throws -> Int` and `@discardableResult`, and the public static constants `FederationSyncEngine.outboxTable` (`"_fed_outbox"`) and `FederationSyncEngine.pendingSkewTable` (`"_fed_pending_skew"`). Rust, at the crate root from `federation.rs`: `fed_outbox_delete_entries` and `fed_pending_skew_delete_entries`, each taking `&dyn StorageTransaction`, a table name and `&[Uuid]` and returning `StorageResult<usize>`. § 1, the § 2 rows, § 3 and the § 7 Federation concordance list them and the port difference: Swift takes the side table as a parameter, Rust targets its fixed tables and has no CloudKit call. The § 2 `OutboxStore` row states the chunk bound: each delete statement binds at most 900 row-key values plus the one table-name value, so at most 901 bound values (SPEC B-11). Behaviour is in SPEC B-10 and B-11. MINOR: additive public calls. Version matches the SPEC.

### 4.3.0 -- 2026-10-29

The `ConflictPolicy.appendOnly` comment (Swift) and the `AppendOnly` comment (Rust) state that the policy is insert-if-absent: a held row is never overwritten, whether the inbound values are identical or differ, and such a record counts as pulled, not as a conflict (SPEC B-4). MINOR: the change adds requirements; no public signature changes. Version matches the SPEC.

### 4.2.0 -- 2026-10-29

The § 2 rows for `TombstoneGC`, `ColumnHLCStore`, `OutboxStore`, `PendingSkewQueue`, `SkewReplay` and `DeviceIdentityStore` state their precondition: the side schema that declares the target table has been ensured on the same storage instance, and the store does not ensure for itself (SPEC B-12). The `OutboxStore` row says how the Swift Federation engine meets it for `deleteMatchingParked` on a tombstone apply: it attaches `CKSideSchema`'s declaration read-only with `openExisting(schema:)` first, skips the call where CloudKit's ledger version is 0 or cannot be attached, and propagates every other error. The `SkewReplay` row adds that only a constraint refusal of the applying write deletes an entry and a read failure during the apply leaves it queued, records that both ports meet this (an apply reports a read error as a transport failure, never as a storage refusal, SPEC B-12), notes that an entry whose table the manifest does not declare is skipped and stays queued (SPEC B-10), and says `drainReady` and `countHeld` propagate read errors. The Swift `pair(with:family:)` note says a side persists the peer to `_fed_peers` when it holds its storage, once enabled or while `enable` runs past the identity load; the Rust `pair` note says it persists when enabled. After a failed `enable` the engine holds no storage, in both ports. MINOR: re-booked from 4.1.1 (2026-10-28) because the change adds requirements; no public signature changes. Version matches the SPEC.

### 4.1.0 -- 2026-10-25

Adds the public Swift `CKSideSchema.backfillSyncHLCWireIfNeeded(storage: any Storage) async throws`, the explicit upgrade repair for NULL `sync_hlc_wire` rows on `_ck_sync_meta`. `CKSideSchema.ensure(storage:)` and `CloudKitSyncEngine.enable(manifest:storage:)` no longer run it. Only ensure is schema-only; enable retains runtime work, including schema-skew replay, so the repair must precede enable and any other runtime sync read. Preconditions, Swift-only status and the Federation and None behavior (unchanged) are in § 7 under the CloudKit backend. § 1, the § 2 `CKSideSchema` row and § 5 are updated to match. Bumped MINOR under the S-123 ruling of 2026-10-25: a public entry point is added. The Rust port is unchanged.

### 4.0.0 -- 2026-10-25

MAJOR: the public Rust conversion surface changed. `From<SyncValueBox> for TypedValue` is replaced by `TryFrom<SyncValueBox> for TypedValue` with `Error = SyncError`, and `SyncValueMap::into_typed` returns `SyncResult<BTreeMap<String, TypedValue>>`. Both refuse a timestamp whose seconds value is outside -2^53 to 2^53 with `DecodingFailure`, before the multiplication by 1000. `From<TypedValue> for SyncValueBox` and `SyncValueMap::from_typed` keep their signatures; they now divide the Rust millisecond timestamp by 1000, truncating toward zero. This correction changes Rust timestamp payload bytes to seconds, the unit already required by the public wire contract; the JSON shape, Swift output and existing golden wire vectors in seconds are unchanged. The unit rule is stated in § 2 and the vectors are named in § 5, with shared sections distinguished from Rust-only programmatic-box and millisecond-round-trip sections. The Rust test inventory lists all 14 modules, and document references use bare filenames. The `SyncError` enum and the Swift signatures are unchanged.

### 3.1.0 -- 2026-10-24

The `timestamp` payload of `SyncValueBox` is documented under the exact-text rule: the number is judged by its exact decimal value as written, an exponent whose magnitude as written exceeds 127 is refused, a value that is not an integer is refused at any digit count, a magnitude above 2^53 is refused in both ports at decode and encode, and `-0` reads as 0. The Rust `SyncValueBox` decode is hand-written over the raw payload text and accepts only the object form. MINOR: no public signature changes; the wire form of integer payloads is unchanged.

### 3.0.0 -- 2026-10-24

`PendingSkewQueue.enqueue` gains a `now: Date` parameter, the pull cycle's instant, which becomes `received_at`; it now reads `enqueue(_:to:sideTable:now:)`. The new `PendingSkewQueue.entryID(for:)` returns the deterministic entry id for a record. No code outside the kit calls `enqueue`, so no consumer changes. The Rust port's pending-skew twins stay private in `federation.rs`, so no Rust signature changes.

### 2.1.0 -- 2026-10-24

`PushOutcome` gains `retryAfterFloorMs`: the per-record CloudKit retry-after hint in milliseconds, the largest usable hint in the batch, capped at 300 s, nil when none. The engine waits that long before its next push cycle, and `disable` discards a pending floor. No existing signature changes.

### 2.0.6 -- 2026-10-23

`AdaptivePollScheduler` caps its retry backoff floor at the idle-tier interval (300 s): non-finite or over-cap floors use 300 s, and NaN retry-after suggestions are ignored. `RetryPolicy` and all public signatures are unchanged. PATCH: prevents an out-of-range integer conversion in the scheduler.

### 2.0.5 -- 2026-10-23

Lifecycle and `AdaptivePollScheduler` notes extend release teardown to the poll loop: releasing an engine started with `enablePolling`, or the last owner of a started scheduler, ends the loop and cancels its pending sleep without awaiting it. `disable` and `stop` are unchanged and remain deterministic boundaries. PATCH: documents behaviour the code now has, with no public signature change.

### 2.0.4 -- 2026-10-23

Lifecycle note on `disable`, extended to `CloudKitSyncEngine`: a CloudKit engine released without `disable` cancels its storage-observer tasks without awaiting them. The promise covers those observer tasks only. `disable` is unchanged. No signature change.

### 2.0.3 -- 2026-10-23

Lifecycle note on `disable`, scoped to `FederationSyncEngine`: an enabled Federation engine released without `disable` stops its observers. Rust `Drop` joins the workers except the one running the drop; Swift cancels the observer tasks without awaiting them. `disable` is unchanged. No signature change.

### 2.0.2 -- 2026-10-19

`HyperplaneFamilySpec` decoding refuses a `dimension` outside the `u32` range, matching Rust; `proposalSigningBytes` cannot trap. No public signature change.

### 2.0.1 -- 2026-10-19

Version matches the SPEC, which states the fail-closed sensitivity ceiling reading. No interface change.

### 2.0.0 -- 2026-10-16

Major: removes a public method. Removes `FedOutboxStore.drainLeftovers` from the Federation outbox and from the "Supporting public types" table. No caller in either port used it. The enable-time leftover count is `FedOutboxStore.count`, which is unchanged. The CloudKit `OutboxStore.drainLeftovers` is unchanged. Version matches the SPEC.

### 1.24.0 -- 2026-10-14

The `SkewReplay` row states when a held entry leaves the queue: after a successful apply, or when the storage refuses its replay with `constraintViolation`, tombstone or upsert. Version matches the SPEC.

### 1.23.0 -- 2026-10-14

The SPEC and this INTERFACE now carry one version, the kit's version, and this document moves to the SPEC's 1.23.0. No content changed.

### 1.14.0 -- 2026-10-14

Brought into line with the code. § 1 lists the six library products (adding `ConvergenceKitAppleSecurity` and `ConvergenceKitCloudKitTestSupport`), the core subfolders, the CloudKit, Federation and AppleSecurity layout, and the Rust `outbound_authorization` module, which is not re-exported at the crate root. § 2 adds `SyncRecord.syncDeleted` / `sync_deleted`, `SyncRecord::new_tombstone`, the hand-written Rust `SyncValueBox` serde with its array-depth cap and `array_nesting_depth`, `OutboundDecision` in both ports, the second `CloudKitSyncEngine` initializer, `subscribeAttached()` and the SecretSync control-store methods, the full `CKRecordMapping` signatures (scoped record IDs, tombstone records, column HLCs, encrypted columns, HLC representation, SecretSync mapping), `DecodedRecord.isTombstone` / `columnHLCs` and its initializer, Rust `accept_pairing_proposal`, `load_or_mint_identity`, the tombstone GC constants, `Relay::send_to` returning `Result`, and the Rust pairing payload kinds; a new "Supporting public types" subsection lists the remaining public surface of every target. § 3 names every free function. § 4 adds Rust `ReenrollRequired` and `SlotExhausted`. § 5 runs both ports through `make`, lists the six Swift test targets and twelve Rust test files, and states that the CloudKit tests run against an in-process fake. § 6's Federation example builds both engines on one relay and calls `pair(with:family:)`. § 7 corrects the Federation engine, pairing, local identity (swift-crypto), proposal signing bytes, `SyncEvent` (seven variants) and error-model rows, and adds rows for the HLC wire representation, outbound authorizer and decision, applied batch, tombstone constructor, pairing accepter leg, identity bootstrap, LAN relay and LAN discovery. Internal review identifiers removed from comments and changelog entries.

### 1.13.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.13.1 -- 2026-10-06

`InboundRefusalLog` is `package`, not `public`; `tableLabel` writes an
undeclared table by its length in Unicode scalars, the count Rust prints.

### 1.13.0 -- 2026-10-06

§ 7: `InboundRefusalLog` (Swift, public), the one-line refusal log both Swift
engines write per refused inbound record; Rust `federation::log_refused_record` (private).

### 1.12.0 -- 2026-10-01

Combines the entries of two development lines (one to 1.10.1, the other to 1.11.0). The two lines numbered some versions independently, so a version number can appear twice below.

### 1.11.0 -- 2026-09-28

- `OutboundDecision` (`.send(TableChange)` / `.withhold` /
  `.withholdAfterError(any Error)`; Rust `OutboundDecision::{Send, Withhold,
  WithholdAfterError(SyncError)}`) and
  `SyncManifest.outboundDecision(for:)` / `outbound_decision(change)`: the
  never-throwing observe-time verdict the federation observer applies. An
  authorizer error withholds and reports; only a denial retracts.

### 1.10.1 -- 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.10.0 -- 2026-09-23

- Production manifest, storage/receiver composition and metadata coordination contracts; Rust integrity hook.
- Outbound authorizer and immutable-table retraction declarations, scoped CloudKit IDs, full-width HLC and atomic local clock/outbox behavior.


### 1.9 -- 2026-09-08
- **CKError classification change:** `.participantAlreadyInvited`
  reclassified from retryable to `permanent(.other(...))`. See
  CONVERGENCEKIT_SPEC.md § 1.7 changelog for the full note and operator
  guidance. No interface surface changed; the taxonomy is internal.
- **OSLog subsystem consolidation:** ConvergenceKit now logs under
  `com.mootx01.kit` exclusively. Subsystem strings
  `com.mootx01.synckit.cloudkit`, `com.mootx01.synckit.federation`, and
  `com.mootx01.convergencekit.federation` are no longer active. Update
  `log stream` filter expressions accordingly.

### 1.7 -- 2026-07-17
- **`FederationSyncEngine.init`**: corrected signature from `init()` to
  `init(relay: any Relay = FederationRelay())`. The relay parameter was
  added with the hosted relay so two engines share a transport; the no-arg
  form never existed in shipped code.
- **`FederationSyncEngine.pair`**: removed stale `via relay: any Relay`
  parameter. The shipped API is `pair(with:family:)`: relay is set at
  `init(relay:)` time, not per-call.
- **`FederationSyncEngine.acceptPairingProposal`**: added public method
  (shipped). Accepter-side leg of the Ed25519 handshake; called by
  `pair(with:family:)` internally and by relay-based pairing.
- **`Relay.send`**: changed to `throws`. Durable outbox retains
  records on transport failure; `FederationRelay` never throws in-process.
- **`PayloadKind`**: added `pairingProposal = 0x10` and
  `pairingAcceptance = 0x11` (shipped: reserved byte values for
  relay-based pairing transport, silently ignored by `pull()` in v1.0).

### 1.6 -- 2026-07-17
- Promoted 1.6-draft to 1.6 (status: active). All `(v1.2-draft)` markers
  removed: `excludedColumns` / `postApplyIntegrityHook` / `FieldLevelLWW`;
 `reenrollRequired` /
  `slotExhausted`; `TableChange.origin` note
  updated from forward-reference to shipped status. Conformance
  table Status cells updated to "Confirmed" throughout.

### 1.6-draft -- 2026-07-17
- Updated `purpose` frontmatter: corrected SPEC conformance range from
  C-1…C-8 to C-1…C-15 to reflect the executable conformance table added
  in the SPEC (C-9..C-15 with named green tests).
- `subscribeAttached()` NOT added: method was specified for this pass but
  does not exist in `CloudKitSyncEngine.swift` at this revision. The
  INTERFACE describes it only once the implementation lands.

### 1.5-draft -- 2026-07-16
- Added `SyncEvent.remoteWakeReceived` (Swift) and `SyncEvent::RemoteWakeReceived`
  (Rust parity arm, never constructed on Rust side) to § 2 `SyncEvent` listing.
- Updated `SyncEvent` concordance row: 5 → 6 variants; parity-arm note added.
- Updated `CloudKitSyncEngine` in § 2: corrected `init` signature to
  `init(containerIdentifier:enablePolling:)`, replaced future-only
  `registerZoneSubscription(database:)` and `handleRemoteNotification` with
  shipped signatures (`registerZoneSubscription()`: no CKDatabase arg,
  routes through the protocol seam; `deregisterZoneSubscription()` new;
  `handleRemoteNotification(userInfo:)` now with full host-app call pattern).
- Updated `CloudKitSyncEngine` concordance table row: zone-subscription APIs marked shipped.

### 1.4-draft -- 2026-07-16
- Added `CloudKitSyncEngine.init(containerIdentifier:enablePolling:)`:
  `enablePolling: Bool = false` opt-in for auto-starting the poll scheduler.
- Added formal `nudge()` API documentation to CloudKit section (shipped;
  previously listed as planned in 1.3-draft changelog only).
- Added `AdaptivePollScheduler` actor (`SchedulerPullFn`, `SchedulerSleepFn`
  typealias; `start()`, `stop()`, `nudge()`, `currentTier`, `nextIntervalMs`)
  to CloudKit section. Injected sleep for testability; interruptible sleep
  sub-task for `nudge()`.
- Added `PollTierPolicy` struct and `PollTier` enum (pure tier decision
  table: fast/mid/idle + 2-min activity window; `nowMs: Int64` injection
  for deterministic testing) to CloudKit section.
- Updated `CloudKitSyncEngine` concordance table row: `nudge()` shipped,
  `registerZoneSubscription`/`handleRemoteNotification` marked future-only.
- Added `AdaptivePollScheduler` and `PollTier`/`PollTierPolicy` rows to
  concordance table.

### 1.3-draft -- 2026-07-16
- Added `SyncEvent.recordsHeldForMigration(count: Int)` to `SyncEvent` enum
  (Swift); added `SyncEvent::RecordsHeldForMigration { count: usize }` to Rust
  `SyncEvent`. Emitted by CloudKit and Federation backends when future-schema
  records are held in the pending-skew queue during pull, or when the queue
  remains non-empty after enable-time replay. SPEC B-3, B-10.

### 1.3-draft -- 2026-07-16
- Added `ConflictPolicy.fieldLevelLWW` (Swift and Rust; v1.2-draft) to § 2.
- Added `SyncedTable.excludedColumns` / `excluded_columns` (Swift and Rust;
  v1.2-draft) and `with_excluded_columns` Rust builder to § 2.
- Changed `SyncManifest` from `Codable` to non-Codable (closure property
  `postApplyIntegrityHook` is not serializable); added `postApplyIntegrityHook`
  (Swift-only, v1.2-draft) to § 2.
- Added `TableChange.origin` cross-reference note to § 2 (PersistenceKit
  Do not edit PersistenceKit docs here).
- Added `SyncError.reenrollRequired(slot:staleEpoch:currentEpoch:)` and
  `SyncError.slotExhausted(activeCount:)` (Swift-only, CloudKit, v1.2-draft)
  to § 4.
- Added `CloudKitSyncEngine` host-app accelerator surface: `nudge()`,
  `registerZoneSubscription(database:)`, `handleRemoteNotification(userInfo:)`
  (v1.2-draft) to § 2.
- Updated concordance table in § 7 for all of the above.

### 1.1 -- 2026-07-16
- Added Swift-only `SyncError.corruptRemoteIdentity(recordName:)` case to § 4 (CloudKit pull guard, thrown when `recordName` cannot parse as UUID).
- Added `SyncMeta` public struct to CloudKit backend types in § 2.
- Fixed `DecodedRecord` signature: `syncMeta: SyncMeta` is the stored property; `hlc`/`schemaVersion`/`kitID` are computed `var` accessors, not stored `let` fields.
- Added `send_to(from:to_public_key:envelope:)` to Rust `Relay` trait and `FederationRelay` implementation in § 2.
- Added Rust `FederationSyncEngine.pair` method to § 2.
- Expanded Rust test-file list in § 5 (four additional test files).
- Updated concordance table in § 7 for all of the above.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from CONVERGENCEKIT_SPEC.md on 2026-11-11

### 4.9.1 -- 2026-11-10

agent-a24ff64705bc7ebef (ConvergenceKit)

### 4.9.0 -- 2026-11-05

§ 7 adds the Federation observer-drain wait, test support in both ports and not production API: Swift product `ConvergenceKitFederationTestSupport`, Rust feature `test-support` (`convergence_kit::test_support`). It is marker based. When it returns, every change made by a write call that returned before the wait, on every push-eligible manifest table, has been handled by its observer worker and its outbox append has finished; a write still in flight is not covered. It refuses a push-eligible table without a marker, a non-UUID marker key and an already-queued marker key, in that order, before any write (S-318). The conformance tests `ColumnHLCMapConformanceTests` and `FederationJSONConformanceTests` run once, in their own `ConvergenceKitConformanceTests` target. The § 3 integration note names both Rust prerequisites before a Rust sync engine is built on `SensitivityFilteredStorage` (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS, the Rust bullet): PersistenceKit's observer API reports a dropped consumer, and a Rust site gate traces the engine's storage to the ceiling. MINOR: new public test-support surface; no production behaviour, wire or schema change.

### 4.8.2 -- 2026-11-04

The § 3 integration note is corrected: Rust's `SensitivityFilteredStorage` supplies both the inbound ceiling and the outbound filter, as Swift's does (LocusKit 9.1.0, S-290); the one remaining prerequisite before a Rust sync engine is built on it is that PersistenceKit's observer API reports a dropped consumer. PATCH correction: no requirement added, no public signature change.

### 4.8.1 -- 2026-11-03

B-13 item 5 gets its enable-time implementation text, which the existing requirement already states. `enable()` compares the stored identity with the `(slot, epoch)` its claim returns, and treats a different slot or the same slot at a higher epoch as a supersession. The recovery runs claim, re-mint of eligible surviving entries excluding B-19 fenced keys, identity persist, then HLC generator update, before starting observers, the drain debouncer or data push/pull; zone setup and registry I/O already occur during enable. The authoritative claim supplies the recovery slot without a second claim. An unchanged slot and epoch re-mint nothing, but the confirmed identity is still saved. A failed claim or remint leaves the previous identity persisted so a retry can detect supersession from its next claim. C-14 names the `EnableEpochReenrollmentTests` suite. The implementation closes BUG K-792. PATCH under K-770: the change implements the existing B-13 item 5 requirement and adds no requirement, public signature or schema change. Captured column HLCs, the B-19 exclusion, and the R-310 older-than purge are unchanged.

### 4.8.0 -- 2026-11-03

B-12 requires CloudKit's older-than outbox purge to run inside the winning upsert or tombstone's apply transaction (R-310). Every purge query or delete error rolls back that record's apply, HLC metadata and older-than deletions, fails the pull before cursor assignment or persistence, and keeps a held skew record queued even for a purge constraint refusal. Other applying-write refusals keep their conflict and replay-drop classification. The older-than sites leave the best-effort list; parked cleanup, skew cleanup, column-HLC clear and all other listed sites remain best-effort. The paragraph correctly states that Rust discards these failures silently. The store's count is actual deletions and every query or delete error propagates; it opens no independent transaction. MINOR under K-770: new requirements, no public signature or schema changes. Swift-only CloudKit behaviour; Federation and Rust behaviour are unchanged.

### 4.7.0 -- 2026-11-02

Adds the public, Swift-only `ConvergenceKitCloudKitTestSupport` integration-test contract (S-262): caller-owned storages and per-estate manifests, the shared in-process cloud, fixture lifecycle/write/query/restart helpers, readable convergence reports, fixture errors and FIFO fault scripts. `detachAutomaticPush()` idempotently detaches setup-created drains on both fixture engines for explicit transport without changing setup's automatic push behaviour or exposing shipping engine internals. § 7 names the plain-import consumer proof and preservation suites. MINOR under K-770: additive API in an existing product, no shipping engine signature or schema changes. The companion INTERFACE also corrects its epoch-fence comment under K-791/S-266 and retains the required enable-time recovery gap as BUG K-792; I-11, B-13, C-14 and § 6 remain unchanged.

### 4.6.0 -- 2026-11-02

Adds B-19, the outbound expunge fence. Each backend owns a fence table in its own side declaration: CloudKit `_ck_outbound_fence` (CKSideSchema v11) and Federation `_fed_outbound_fence` (Federation side schema v8), keyed by `(table_name, row_key)`, additive and empty. The write is `OutboundFenceStore.fenceEntries` in Swift and `fed_outbound_fence_entries` in Rust, inside the caller's transaction, in the shape of the drops by row key. Every outbound enqueue path checks the fence in the same transaction as its append. A push re-checks it after authorization and before each peer handoff, and removes fenced entries from the batch. Fence rows are kept indefinitely. The erasure that removes a row fences its keys beside the drop (B-16). B-9, B-11, B-12 and B-16 state the table lists, the version ladder, the write and its bounds, the decision reads and the composition rule. I-10, I-11, I-12 and I-14 state their exceptions and the opaque key. C-18 names the gates. The boundary is the handoff's fence read: a read before the expunge commits permits that send even if transport starts later, and handed-off batches are not recalled. Earlier peer acceptances still count when a later fence check removes an entry; purges stand even if a later read fails. The erasure is an ordinary replicating row with no ordering claim. MINOR: new requirements and public calls are added; no receiver-side, wire, `appendOnly` or schema-skew change.

### 4.5.0 -- 2026-11-01

§ 6 states once, citing R-308 (K-783), that a storage error this document does not classify reaches a Federation engine caller in each port's idiom (Swift rethrows it unchanged; Rust returns `TransportFailure` with the operation, the step and the error's text), with the same side effects in both ports; the B-7 and B-11 notes cite it. B-2 defines Federation `pushed` as the decoded and authorized batch's record count when at least one paired peer accepts its envelope, or 0 when none accepts. Records are counted once, not once per accepting peer. B-3 and B-11 explicitly include paired pushes with an empty batch in the completion event and last-push stamp rule; calls with no paired peers do neither, and a failed confirm still returns no receipt and performs neither completion effect. Confirmation still requires every peer to accept a nonempty batch; any relay send failure retains the entire batch for retry. MINOR: explicit Federation accounting and completion requirements are added; no public signature or schema changes.

### 4.4.2 -- 2026-10-29

B-11 states that a failed Federation outbox confirm fails the push in both ports (Swift throws the storage error, Rust returns `TransportFailure`) with no receipt, no last-push stamp and no push-completed event. The confirm deletes entry by entry outside any transaction, so the entries deleted before the failing deletion are gone and the failing entry and those after it stay queued for the next push, where LWW at the receiver absorbs the re-delivery. B-12's best-effort list no longer names the Rust `push` outbox confirm: it now propagates, matching Swift. PATCH: the Rust code is corrected to the parity requirement B-12 already stated (Swift unchanged); no public signature change.

### 4.4.1 -- 2026-10-29

B-7 states that a side holding its storage writes the peer to `_fed_peers` before it registers it or emits `peerConnected`, and that a failed write fails the pairing in both ports with nothing registered and no event (Swift throws the storage error, Rust returns `TransportFailure`). B-12's best-effort list no longer names Rust `pair`: its `_fed_peers` write now propagates, matching Swift; the Rust `push` outbox confirm stays listed as a parity gap. PATCH: the Rust code is corrected to the requirement B-12 already stated (parity; Swift unchanged); no public signature change.

### 4.4.0 -- 2026-10-29

B-11 states how queued outbound entries are dropped by row key: Swift `OutboxStore.deleteEntries(tableName:rowKeys:in:)` on `_ck_outbox` (active and parked entries) and `FedOutboxStore.deleteEntries(tableName:rowKeys:in:table:)` on the Federation outbox, Rust `fed_outbox_delete_entries` on `_fed_outbox`, so an erasure can drop a source's queued payloads in its own transaction and they never leave the device. B-10 states the matching drop for held schema-skew records: Swift `PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)` for either queue, Rust `fed_pending_skew_delete_entries` on `_fed_pending_skew`. B-11 gives the rules all of them share: they delete inside the caller's transaction and return the count removed, match a UUID key in either port's stored spelling, ignore duplicate keys, perform no storage operation for an empty list, delete sync-tagged in chunks, each statement binding at most 900 row-key values (one per stored spelling of a key) plus the one table-name value, so at most 901 bound values, propagate every storage error, and make no declaration check of their own. B-12 adds them to the stores that require the owning ensure on the same storage instance. B-16 points to the drops. MINOR: additive public calls.

### 4.3.0 -- 2026-10-29

B-4 states what the `appendOnly` apply precisely does, in both ports and every engine: it is insert-if-absent. A non-tombstone record for a held row is never written, whether its values are identical or differ; it counts as pulled, not as a conflict, and is not logged, and a held skew record for a held row replays to a no-op and leaves the queue. An absent row takes a sync-tagged insert, not an upsert. A local insert of the same key that races the existence check makes the insert fail with a duplicate-key error: the pull counts one conflict, nothing is overwritten, and a held skew record stays queued and settles as a no-op at the next `enable`. A table with `allowsTombstones` keeps its HLC gate on inserts and takes remote deletes through the `lastWriterWinsByHLC` tombstone path. B-2 states that a record a conflict policy declines to apply counts as pulled, not as a conflict. The policy sentence of B-4 is unchanged. MINOR: the change adds requirements; no public signature changes.

### 4.2.0 -- 2026-10-29

B-12 states the opening contract as a requirement: each engine must migrate its side-table declaration on a storage instance before its first side-table read or write there, `CKSideSchema.ensure(storage:)` stays schema-only, the public side-table stores require the caller to have run that ensure on the same instance, and a failed Federation `enable` leaves no storage handle in either port, so pairing afterwards persists nothing. The Swift Federation engine takes its handle once the side declaration is ensured and the identity is loaded, and clears it if a later step fails, so a pairing during the rest of `enable` is signed with the estate identity and persisted. B-9 and B-12 state how the Swift Federation engine meets the contract for its purge of CloudKit's parked `_ck_outbox` entries after a tombstone: it reads CloudKit's ledger version (0 skips the purge and is read again on the next tombstone), attaches CloudKit's side declaration read-only with `openExisting(schema:)` once per `enable` when the version matches, and skips the purge for the rest of the `enable`, logging once, when the version differs or the attach is refused with `constraintViolation` or `featureGated`; every other error from the version read, the attach or the purge's query propagates as a transport failure. Tombstones that reach the purge during an attach wait for it, and a tombstone from a pull that outlived its `enable` decides against its own instance without reading or setting a later `enable`'s attach state. B-12 records that the "cannot attach" reading rests on how the backends use those two cases today, and does not list this purge among the best-effort ones. B-12 states that a decision read (the `localWins` existence count, the row, tombstone and column HLC reads, and at Federation `enable` the skew queue, the held count and `_fed_peers`) propagates its error and is never read as a default, and names the reads the rule does not reach: decoding a stored HLC, the informational outbox count at Federation `enable`, and the CloudKit batch HLC preload with its propagating per-row fallback. B-12 states the replay classification: only a constraint refusal of the applying write drops a held skew record, and a failed read keeps it whatever its error case. Both ports meet this: every read an apply makes before its applying write reports its error as a transport failure, never as a storage refusal, in Rust and in the Swift CloudKit and Federation engines, so a read error during apply keeps a held record queued in both. ConvergenceKit relies on a storage reporting a refusal on an undeclared table as a case other than `constraintViolation` for the applying write (also stated in B-9). B-12 lists the best-effort side-table writes and purges whose failure is discarded or logged, tombstone compaction among them (an unreadable sentinel skips the sweep in every engine), and the two Rust Federation writes Swift propagates (`pair` persistence, the push outbox confirm) as parity gaps. B-10 says a held record whose table the manifest does not declare is skipped silently and stays queued until cap eviction, while B-12 keeps the pull's `unsupportedTable` refusal. B-4 says the `localWins` existence check never reads an error as "no row" and, being a read, must never drop a held record. MINOR: re-booked from 4.1.1 (2026-10-28) because the change adds requirements; no public signature changes.

### 4.1.0 -- 2026-10-25

The v10 `sync_hlc_wire` backfill is split from the schema ensure. `CKSideSchema.ensure(storage:)` is schema-only; the enable path no longer invokes the NULL-wire repair but retains its runtime work, including schema-skew replay. The backfill is the public, Swift-only upgrade repair `CKSideSchema.backfillSyncHLCWireIfNeeded(storage:)`, which an upgrade runs after ensuring the side schema and before any runtime sync read, including enable-time replay. Its reconstruction, its NULL-only selection and its idempotence are unchanged. B-12 states the split, and § 7 adds C-17 for it. Bumped MINOR under the S-123 ruling of 2026-10-25: a public entry point is added and the backfill leaves `ensure`. The Rust port is unchanged. CONVERGENCEKIT_INTERFACE.md 4.1.0 carries the signature, its preconditions and the Swift-only status.

### 4.0.0 -- 2026-10-25

The Rust port's timestamp units are stated in B-5. `TypedValue::Timestamp` carries epoch milliseconds; the `SyncValueBox` and JSON wire contract continue to require seconds. Outbound, the Rust conversion divides by 1000, truncating toward zero. Inbound, the conversion refuses any seconds value outside -2^53 to 2^53 with `decodingFailure` before it multiplies by 1000, and applies the same range to programmatic and wire-decoded values. Before this version the Rust port wrote milliseconds into the seconds field and read seconds as milliseconds without scaling, so the two ports disagreed on the represented instant. Correcting the outbound conversion changes Rust timestamp payload bytes to the required seconds; the JSON shape, Swift output and existing golden wire vectors in seconds are unchanged. This version carries no repair step for timestamps written that way. C-8 names the shared timestamp-unit vectors and distinguishes the shared sections from Rust-only programmatic-box and millisecond-round-trip sections. Document references use bare filenames. MAJOR: the public Rust conversion surface changed (the infallible `From<SyncValueBox>` became `TryFrom`, and `SyncValueMap::into_typed` returns a `SyncResult`), recorded in CONVERGENCEKIT_INTERFACE.md 4.0.0. Swift is unchanged.

### 3.1.0 -- 2026-10-24

B-5 and C-8 state the exact-text rule for the `timestamp` payload. The number is judged by its exact decimal value as written: an exponent whose magnitude as written exceeds 127 is refused, a value that is not an integer is refused at any digit count, a magnitude above 2^53 is refused, and `-0` and `-0.0` read as 0. Encode truncates a Swift `Date` toward zero to whole seconds, and both ports refuse a magnitude above 2^53. MINOR: the accepted forms and range are documented; no public signature changes.

### 3.0.0 -- 2026-10-24

B-10 states how a pending-skew entry is identified and timed. The entry id is derived from the table, row key and HLC (FNV-1a-128, UUID version 8), byte-identical in both ports. `received_at` is the pull cycle's instant, a re-delivered record upserts its entry, and eviction runs in `(received_at, id)` order. I-6 states that each pull cycle reads the clock once and passes that instant to the pending-skew queue, which no longer reads the clock or draws a random id. MAJOR: the held-record contract is documented as the code now behaves; the public Swift `PendingSkewQueue.enqueue` signature change is recorded in INTERFACE 3.0.0.

### 2.1.0 -- 2026-10-24

A per-record CloudKit `retryAfterSeconds` hint on a `retryableBackoff` failure now sets a minimum delay before the next push cycle. The push path takes the largest usable hint in a batch, ignores NaN, zero and negative hints, and caps the result at 300 s with the poll scheduler's clamp. The pending floor applies once, to the next push cycle; `disable` discards a pending floor, and a push already waiting on it fails with `notEnabled` when its wait ends, even if the engine is enabled again before then. `PushOutcome` gains `retryAfterFloorMs`. A batch with no usable hint behaves as before.

### 2.0.6 -- 2026-10-23

B-11 bounds the poll scheduler's retry backoff floor to the idle-tier interval (300 s): non-finite or over-cap floors use 300 s, and NaN retry-after suggestions are ignored. The public `RetryPolicy` hard-floor contract is unchanged. PATCH: prevents an out-of-range integer conversion with no public signature change.

### 2.0.5 -- 2026-10-23

I-2 extends the CloudKit release promise to the poll scheduler: when started with `enablePolling`, releasing the engine also ends the poll loop and cancels its pending sleep without awaiting it. `disable` is unchanged and remains the only deterministic boundary. PATCH: documents behaviour the code now has, with no public signature change.

### 2.0.4 -- 2026-10-23

I-2 extends the release note to `CloudKitSyncEngine`: a CloudKit engine released without `disable` cancels its storage-observer tasks without awaiting them. The promise covers those observer tasks only. `disable` is unchanged. PATCH: documents behaviour the code now has, with no public signature change.

### 2.0.3 -- 2026-10-23

I-2 states that an enabled Federation engine released without `disable` stops its observers: Rust `Drop` sets the observer stop flag and joins the workers except the one running the drop; Swift cancels the observer tasks without awaiting them. `disable` is unchanged and remains the deterministic boundary. PATCH: documents behaviour the code now has, with no public signature change.

### 2.0.2 -- 2026-10-19

B-7 states that a decoded pairing `dimension` outside the `u32` range is refused in both ports. Swift `HyperplaneFamilySpec` now range-checks at decode, and `proposalSigningBytes` can no longer trap. PATCH: a crash fix with no public signature change.

### 2.0.1 -- 2026-10-19

The sensitivity ceiling paragraph (§ 4) states the fail-closed reading LocusKit 3.86.0 pins: an off-tier sensitivity raw reads as secret, so it is refused as above the ceiling under any ceiling below secret and as unfileable under the secret ceiling. The shared case list is 27 cases plus 10 tombstone cases. No ConvergenceKit behaviour changes.

### 2.0.0 -- 2026-10-16

Version matches the INTERFACE, which removes the unused public `FedOutboxStore.drainLeftovers` (a removal is a major change). No behaviour in this specification changes.

### 1.24.0 -- 2026-10-15

B-9: a record held in the schema-skew queue whose replay the storage refuses with `constraintViolation` is dropped whether it is a tombstone or an upsert, in CloudKit and Federation in Swift, and Federation in Rust; any other failure stays queued. Storage wrappers raise `constraintViolation` only for a deterministic refusal. B-10 points to B-9 for the refusal drop. B-9 also says that a re-delivered erase marker (an upsert) for a drawer erased here is refused by LocusKit's seam and counts as a conflict (LOCUSKIT_SPEC 3.82.0).

### 1.23.0 -- 2026-10-14

Internal review and decision labels are also removed from the B-14 storm-kill note, the CloudKit-exclusivity note and earlier changelog entries.

Brought into line with the shipped code. § 3 names SubstrateTypes and MootProductIdentity as dependencies, adds the ConvergenceKitAppleSecurity target, and lists every present consumer. The Relay and SignedEnvelope citations point at INTERFACE § 2 and § 7. B-6 and B-12 record full-width `HLC.wireBytes` persistence (CKSideSchema v10, Federation side schema v7) with the packed columns retained and unread, the v8 outbox index, the v10 backfill, and the Federation side schema. B-13 and § 6 place `reenrollRequired` in the push cycle, after its leading pull. C-13 and § 7 name the CloudZoneFake and TwoEstateFixture harness, state that CloudKit conformance is not container-gated, and give the make test commands. Front-matter links to non-published documents and internal review and decision labels in the prose removed.

### 1.22.3 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.22.2 -- 2026-10-07
B-9: skew replay drops a tombstone only on a
storage refusal (`constraintViolation`); a transient failure stays queued. The legacy `CKRecord.ID` fan-out deletes in
one transaction.

### 1.22.1 -- 2026-10-07
B-9: a refused record is dropped, not retried, and the devices
disagree until the row is written again on the refusing device; the two refusal contracts (the silent 0 of the
ceiling and the derivation boundary, the throwing S-3 seam) are named, and a new seam uses the throwing one. The
`remoteWins` tombstone arm deletes in one transaction; a refused tombstone leaves the skew queue at replay.

### 1.22.0 -- 2026-10-07
Both ports. B-9: a tombstone whose delete the storage refuses or fails is
not applied. Each engine's tombstone arms (remoteWins, lastWriterWinsByHLC, fieldLevelLWW; Swift Federation and
CloudKit, Rust Federation) let the delete's error leave the apply, so no tombstone HLC is written and the pull counts a
conflict. Before, the delete was best-effort and its HLC was recorded whatever it did.

### 1.21.1 -- 2026-10-07
Review corrections.
- I-14: on proposals, associations and learned_references the ceiling is the only layer that refuses. The claims
  sentence returns to the paragraph it belongs to.
- I-14: an inbound tombstone deletes nothing when any row it matches is held above the ceiling. One key can match
  a row per letter case.

### 1.21.0 -- 2026-10-07

- I-14: the sensitivity ceiling governs all six tables that carry `adjectiveBitmap`, in both ports. It refuses a
  letter-case key, a value that is not an int or bitmap, a value above the ceiling, and an undeclared value or I-22,
  so proposals,
  associations and learned_references are covered. A shared case list pins it.
- The `enable` integration note, B-16 and the device-local bits paragraph name the Rust ceiling.

### 1.20.0 -- 2026-10-07
I-14: the seam refuses a tunnel that is secret and public
together (I-22), as it refuses a drawer or derived row; `mootx01 upgrade` writes such SQLite tunnels private.

### 1.19.0 -- 2026-10-07
I-14: the seam also refuses an
undeclared trust raw, and a tunnel with a sensitivity off the tiers or an undeclared trust; a governed column under
another letter case is refused; legacy rows with such values are repaired by `mootx01 upgrade` on SQLite.

### 1.18.2 -- 2026-10-07
Review corrections. I-14: the fail-safe divergent case names its mirror.

### 1.18.1 -- 2026-10-07
Review corrections. I-14: the sender's floor is taken without its trust and both arrival
orders record one floor; the divergent case is not rare; an upsert of a held derived row is raised to its held
source's access too.

### 1.18.0 -- 2026-10-07
I-14: the floor is per field, so the unfloored fields
follow a synced drawer both ways; a derived row's first arrival records the stricter of the sender's floor and the
fields it is filed stricter than its held source, and receivers converge after a relaxation, with one fail-safe
case named.

### 1.17.1 -- 2026-10-07
Review corrections. I-14: the seam refuses a secret and public row, and raises an upsert of a held derived row to
its floor.

### 1.17.0 -- 2026-10-07
I-14: a synced re-grade raises each fact field to the fact's
filed-access floor on the receiver; the floor is recorded per device on a derived row's first arrival and never taken
from the sender.

### 1.16.0 -- 2026-10-06

I-14: a source re-grade is a change to any
access field, exportability included; LocusKit's inbound seam refuses a sensitivity raw between the four tiers, and
the engine counts the refusal as a conflict.

### 1.15.3 -- 2026-10-06

I-14 names LocusKit's Swift inbound seam as `InboundSyncStorage`
(under `SensitivityFilteredStorage`), the type that now carries the rule.

### 1.15.2 -- 2026-10-06

I-14: a drawer arriving after its facts files them by the
same tighten-only rule. No transport or manifest change.

### 1.15.1 -- 2026-10-06

I-14: a fact's first arrival takes the stricter of its sent
access and its held source's. No transport or manifest change.

### 1.15.0 -- 2026-10-06

I-14: a fact's first arrival takes its held source's access
on the receiver. No transport or manifest change.

### 1.14.0 -- 2026-10-06

I-14: a source re-grade syncs as a new audited version; the drawer
travels and each receiver re-derives its own fact copies' access half at LocusKit's inbound seam. No transport or
manifest change.

### 1.13.1 -- 2026-10-06

B-18: an undeclared table is logged by its length in Unicode scalars
and an undecoded CloudKit record by a placeholder, so no peer string reaches a refusal line.

### 1.13.0 -- 2026-10-06

B-18: the device-local drawer bits (27, 28, 29) and kg-fact bit 14
are recomputed at LocusKit's inbound seam in both ports, the federation session included; every engine writes one
log line per refused inbound record (table, key, fixed reason, no values), Swift through `InboundRefusalLog`, Rust
to stderr.

### 1.12.1 -- 2026-10-06

- B-18: the bits 28 and 29 rule is stated for the compositions
  that install the derivation sync storage, the unreadable-bitmap refusal is added,
  drawer bit 27 is named as not yet recomputed, and the paragraph break before
  "A protocol-marked fact" is restored.

### 1.12.0 -- 2026-10-06

- B-18: drawer bits 28 and 29
  are the receiving device's (GLK `DerivationSyncStorage`, both ports), on the
  compositions that install it. A received row
  that does not read as a valid derivation is counted invalid and passed, in both
  ports. No transport or manifest change.

### 1.11.1 -- 2026-10-06

- B-18: "Incomplete delivery waits" names how. GLK's acceptance
  cursor laps the received results, so a waiting result is checked again once per
  lap with no expiry. A fact result whose cited qualification receipt is not
  accepted yet waits. No transport or manifest change.

### 1.11.0 -- 2026-10-05

- I-14: results and parts are immutable; `kg_facts`, bindings and
  canonical values are append-only, and a fact refreshed in place by re-extraction
  syncs as a new audited version (the new result travels; each device refreshes
  its own copy on acceptance). No transport or manifest change.

### 1.10.0 -- 2026-10-01

Combines the entries of two development lines (one to 1.8.1, the other to 1.9.0). The two lines numbered some versions independently, so a version number can appear twice below.

### 1.9.0 -- 2026-09-28

- Outbound authorizer errors (I-14a): a denial retracts an earlier export
  (an update becomes a delete for every peer) or withholds a never exported
  insert; an authorizer ERROR is not a denial. The federation observer
  withholds the change and reports the error, never retracts it, and the
  push path leaves an entry whose re-authorization fails queued for a later
  push, neither sent nor retracted. Both ports agree case for case
  (`OutboundDecisionTests` / `outbound_decision_tests`).

### 1.8.1 -- 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.8.0 -- 2026-09-23

- Add declared-artifact, coordination, source-aware export/retraction,
  composite-schema and model-free receiver/recovery contracts (I-14, B-16–B-18).
- Document table-scoped CloudKit identity, full-width HLC and atomic local
  clock/outbox persistence; preserve legacy defaults and typed row identity.


### 1.7 -- 2026-09-08
- **CKError classification change:** `.participantAlreadyInvited`
  (`CKErrorTaxonomy.swift:250`) reclassified from retryable (`@unknown
  default` path) to `permanent(.other(...))`. Previously the error fell to
  the retryable backoff arc; it is now treated as a configuration-level
  permanent failure and parks the outbox entry. The other two codes added
  in the same pass (`.batchRequestFailed` and `.assetNotAvailable`) were
  already on paths that produce the same outcome they had under `@unknown
  default` and carry no classification change.
- **OSLog subsystem consolidation:** five ConvergenceKit subsystem
  strings (`com.mootx01.synckit.cloudkit`, `com.mootx01.synckit.federation`,
  `com.mootx01.convergencekit.federation`, and their category variants)
  collapsed into the single product subsystem `com.mootx01.kit` (category
  names preserved). Operator runbooks or `log stream --subsystem` filters
  that reference the old values return no output after this change; update
  filter expressions to `--subsystem com.mootx01.kit`.

### 1.6 -- 2026-08-26
Ladder repair: two development lines each
minted a 1.5 entry for unrelated changes. Both are preserved below
under their original labels; neither is authoritative over the other,
and 1.6 is the first version number that means one thing.

### 1.5 -- 2026-08-19
- **Added integration note: authorized caller (§3):** in a split-process
  architecture the process that holds the `Storage` handle is the authorized
  ConvergenceKit caller. In the macOS App configuration this is the resident
  daemon, not the GUI. A GUI courier must not call engine methods directly;
  doing so violates the one-writer invariant. `SensitivityFilteredStorage`
  is mandatory at the `enable` call site.

### 1.4 -- 2026-07-17
### 1.5 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.3 -- 2026-07-17
- **Firmed B-7 (Federation pairing):** expanded from a one-paragraph
  placeholder to a full three-step description of the wired signed
  Ed25519 handshake: proposal creation + signing, acceptance verification,
  family-agreement check, and `authenticationFailed` failure path.
- **Added `_fed_peers` persistence contract to B-7:** schema v6 side table
  columns, deterministic peer UUID derivation (first 16 bytes of public
  key), `enable()` reload guarantee so pairing survives estate reopen.
- **Added deferred-scope note to B-7:** peer revocation and key rotation
  are explicitly deferred to a future mission; the temporary workaround
  (drop `_fed_peers` row + disable/enable) is documented so consumers are
  not surprised. This is NOT a TODO: it is a deliberate v1.0 scope boundary.

### 1.2 -- 2026-07-17
- Promoted 1.2-draft to 1.2 (status: active). All `(v1.2-draft)` markers
  removed: I-10 (no-echo), I-11 (device slot identity), I-12 (durable
  pipeline), B-9 (tombstoned deletes), B-10 (schema-skew pending queue),
  B-11 (convergence loop), B-12 (side-table governance), B-13 (slot
  registry), B-14 (column projection), the CloudKit-exclusivity note,
  § 6 error cases `reenrollRequired`/`slotExhausted`, per-record push
  taxonomy, and conformance requirements C-10..C-15. All surfaces verified
  shipped and covered by named test suites.

### 1.2-draft -- 2026-07-17
- **Rewrote B-6 (CloudKit metadata):** named both HLC packing layouts
  explicitly. `CKRecordMapping.packed()`: CloudKit wire format:
  physical(48b)<<16 | logical(12b)<<4 | node(4b). `SubstrateTypes.HLC.packed`:
  compact federation/fingerprint form: node(8b)<<56 | logical(16b)<<40 |
  physical(40b). Documented that the two layouts are never mixed;
  cross-referenced `SlotFencingScenarios.swift` labelled extractors as
  ground truth.
- **Updated C-8 (wire round-trip):** replaced generic `48/12/4-bit layout`
  reference with explicit `CKRecordMapping.packed()` CloudKit wire layout
  as defined in the revised B-6; noted the layout is distinct from
  `SubstrateTypes.HLC.packed`.
- **Finalised §7 conformance table with executable C-9..C-15 rows:**
  each row names ≥1 green test. Numbering is now clean and sequential.
  - C-9 (echo suppression): expanded to note hook writes are NOT
    suppressed; added green test names.
  - C-10 (fieldLevelLWW): new row, disjoint-column merge commutativity
    and Swift/Rust wire encoding agreement (B-8).
  - C-11 (column projection): added green test names.
  - C-12 (tombstone matrix): new row, tombstone LWW gate, side-table HLC
    persistence, stale-resurrect protection, both legs + wire parity;
    supersedes old C-10 (LWW tombstone persistence) which is removed.
  - C-13 (durable pipeline): new row, outbox and server change token
    survive restart; idempotency under LWW (CloudKit-specific).
  - C-14 (slot fencing): new row, superseded epoch blocked before outbox
    read; re-enroll re-mints HLCs (CloudKit-specific).
  - C-15 (skew-queue hold and replay): moved to correct sequential position
    (was misplaced after C-5); added green test names.

### 1.2-draft -- 2026-07-16
- Updated B-3 (event stream): added `remoteWakeReceived` case emitted by
  the CloudKit engine when a silent-push notification is consumed.
- Updated B-11 (convergence loop): changed "inbound poll leg (draft)" to
  "inbound poll leg" (implemented); added an implementation note
  documenting zone subscription registration/deregistration
  (`ZoneSubscription.swift`), remote-notification accelerator
  (`RemoteWake.swift`), dict-based payload parsing, host-app contract,
  and no-UIKit/AppKit constraint.

### 1.2-draft -- 2026-07-16
- Added implementation note to B-11 (convergence loop): documents shipped
  `PollTierPolicy` (pure tier table: fast/mid/idle + 2-min activity window),
  `AdaptivePollScheduler` (actor; injected sleep + pull closures; nudge seam),
  `CloudKitSyncEngine.nudge()` (external accelerator seam; B-11 contract),
  and `enablePolling: Bool = false` on `CloudKitSyncEngine.init`.

### 1.2-draft -- 2026-07-16
- Updated I-4 (kit and schema gate): future-schema records (schemaVersion > manifest)
  are now held in the pending-skew queue rather than rejected as conflicts; only
  downgrade-schema records (schemaVersion < manifest) are rejected as schemaMismatch.
- Updated B-3 (event stream): added `recordsHeldForMigration(count:)` event (emitted
  on pull when future-schema records are held, and on enable() when the queue is
  non-empty after replay); added Rust twin reference.
- Rewrote B-10 (schema-skew posture → schema-skew pending queue): added queue cap
  (512 entries, oldest-eviction), enable-time replay semantics, echo-suppressed enqueue,
  deleteApplied cleanup, and still-held notification.
- Updated B-12 (side-table governance): corrected `_ck_pending_skew` arrival version
  to v7 (via v6→v7 migration); removed stale "planned v5" forward reference.
- Updated C-5 (kit/schema gate): split into kitID rejection vs. schema-version routing
  (future-schema = hold, downgrade = conflict).
- Added C-15 (skew-queue hold and replay): hold-then-replay conformance requirement.
- Updated § 6 error table: `schemaMismatch` now describes the downgrade-only trigger.
- Implementation: `PendingSkewQueue.swift`, `SkewReplay.swift`, `SideSchema.swift`
  (v7 + pendingSkewTable), `PullCycle.swift` (split schema check), `CloudKitStateActor.swift`
  (enable-time replay), `FederationSyncEngine.swift` (`_fed_pending_skew`, v3 schema,
  pull+enable updates), `SyncTypes.swift` (`recordsHeldForMigration`), `rust/src/types.rs`
  (`RecordsHeldForMigration`). Tests: `SkewQueueTests.swift` (8 unit tests),
  `SkewIntegrationTests.swift` (5 CK integration tests).

### 1.2-draft -- 2026-07-16
- Added B-14 (column projection) to § 5: `excludedColumns` field on
  `SyncedTable`, two-point enforcement (outbound strip + storm kill; inbound
  drop with warning), delete unaffected, backward-compatible JSON encoding.
- Added C-9 (echo suppression), C-10 (LWW tombstone persistence), C-11
  (column projection) conformance requirements to § 7.
- Implementation: `Projection.swift` (pure helpers), `SyncTypes.swift`
  (`excludedColumns` field + Codable), CloudKit `recordOutbound` +
  `applyInbound`, Federation `recordOutbound` + `applyInbound`, Rust
  `SyncedTable.excluded_columns` + `with_excluded_columns` + `outbound_strip_change`
  + inbound projection in `apply_record`. Tests: `ProjectionTests.swift`
  (21 tests covering strip, isAllExcluded, isStormKill, engine outbound/inbound,
  manifest round-trip).

### 1.2-draft -- 2026-07-16
- Added `CONVERGENCEKIT_PLAYGROUND_RULES.md` to
  `relates_to`. Consumer contract document.

### 1.2-draft -- 2026-07-16
- Added per-record push error taxonomy subsection to § 6: four postures
  (`retryableBackoff`, `reclaim`, `conflict`, `permanent`), outbox action
  per posture, B-2 `pushed`-count alignment, `retryAfter` floor semantics.

### 1.2-draft -- 2026-07-16
- Added I-10 (no-echo), I-11 (device slot identity), I-12 (durable
  pipeline) to § 4.
- Added implementation note to I-10: echo suppression is now implemented.
 PersistenceKit stamped origin tag, ConvergenceKit
  `applyInbound` uses sync-tagged write paths, `recordOutbound` discards
  `.syncApply` changes in both CloudKit and Federation backends. The
  `(v1.2-draft)` marker on I-10 was flipped to active
  after end-to-end live-device validation.
- Added B-8 (fieldLevelLWW), B-9 (tombstoned deletes), B-10 (schema-skew
  posture), B-11 (convergence loop), B-12 (side-table governance), and
  the CloudKit-exclusivity note to § 5.
- Added `reenrollRequired(slot:staleEpoch:currentEpoch:)` and
  `slotExhausted(activeCount:)` CloudKit-only error cases to § 6;
  updated per-cycle vs. cycle-aborting classification note.

### 1.1 -- 2026-07-16
- Added `corruptRemoteIdentity(recordName)` to § 6 error model (CloudKit-only; per-record quarantine, does not abort the pull cycle).
- Clarified which error categories are per-cycle vs. cycle-aborting.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 5.0.0 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.

## 5.0.1 -- 2026-11-14

- 2026-11-13 — agent-a67f53da7998518ac (no K or R id named): the ConvergenceKit zone guide records that SPEC C-4 names four conflict policies and that no conformance fixture applies fieldLevelLWW; the Rust crate description drops a v1.0 claim that version 0.1.0 does not support; the zone tree no longer carries SPEC text, and the five-policy count lands from the orc tree; zone guide and crate description text only.
- 2026-11-13 — convergence-policies-spec (no K or R id named): CONVERGENCEKIT_SPEC states five conflict policies, matching the five arms of ConflictPolicy in both ports; SPEC text only, and the published twin is identical to its source.

## 6.0.0 -- 2026-11-28

- zotyurputwxnwnultxlwnspsqruvvslp: squash zone/ConvergenceKit
- sqsxowwuvuqpyrrsuyyovrskyqqrvrxp: ConvergenceKit: test-support and harness types one per file (Rust test_support, Swift FederationObserverDrain, TwoEstateFixture, FaultInjector; moves only); AGENTS.md, INTERFACE and SyncReceipt doc corrected to match the code
- osomxsnlykuwolxrrqzqxzvnvkkqrvkt: ConvergenceKit SPEC: state the R-295 HLC refusal for both ports
- zmzxvpmvoxsnlkzyusmlwqqvpxmmvxnx: ConvergenceKit: a Federation delete below a local tombstone stamp applies and keeps the larger tombstone HLC
- rvuyzxpwozrkvuqtuvzvzwumtkpprkyt: ConvergenceKit CloudKit: an incoming delete below a stored tombstone stamp applies and keeps the larger HLC
- vtukzulpxukrlszxnmtrozvluuxlswom: SPEC lines for the CloudKit delete parity, the first-party frozen gate and reward marks, and a failed duty done reply; public twins regenerated
- urxrzmnpzolnpwnyomlrkstxpvyvutsy: ConvergenceKit SPEC lines for the same-batch delete gate (B-4, B-9, C-12, batch preload); public twins regenerated
- kpoxxzzkqsypyxltomnymptxrsurmxzt: ConvergenceKit: ConvergenceKitSecretSyncConformanceTests (69 tests on macOS) moves to Tests/Integration/ and is declared only when GROUP=integration; three signed-host script contract tests of SecretSyncCustodyContractTests move to the integration target U3SignedHostCustodyTests. Package-root lookups climb one more level, the U7 project folder reference and the runner's package check point at the new folder, dependencyEdgesAreExact expects the new arm. No assertion changed; no Rust twin. AGENTS.md and INTERFACE (patch) say where the tests run; public twin regenerated.

## 6.0.1 -- 2026-11-29

- qrvpvrvrqwqmqrlkkvvstlowvvkllwvx: ConvergenceKit: appendOnly insert records its sync HLC with tombstones (CloudKit, Federation, Rust); C-12 same-batch tests

## 6.0.2 -- 2026-11-29

- qooyqmznsuuxvxrotzxoypuolsnoswqp: fix(ConvergenceKit): CloudKit disable() waits for an in-flight outbound capture

## 6.0.3 -- 2026-11-30

- uvyrkoywtwxkwvtwmxprzymlulunnmrt: fix(ConvergenceKit): enable and disable take effect one at a time on both Swift engines

## 6.0.4 -- 2026-12-09

- kwvmtkyntnzkvzynwxzpxkyoloxxpxmx: land kwvmtkyntnzkvzynwxzpxkyoloxxpxmx (zone/ConvergenceKit)

## 7.0.0 -- 2026-12-23

- xvnlkwqwwonxummvwxvyynxszrvxyzls: land xvnlkwqwwonxummvwxvyynxszrvxyzls (ConvergenceKit)

## 7.0.1 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 8.0.0 -- 2026-12-28

- wpymopkvvvuzlwvsyyntkwltkzvmqqwv: land wpymopkvvvuzlwvsyyntkwltkzvmqqwv (ConvergenceKit)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
