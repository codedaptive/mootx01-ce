# QUEUEKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit's root changelog


## 2026-10-24: Refused-file collision log and stale-signal divergence label

K-556, widened by ruling: every failed no-replace move of a
refused job file to `done/` writes one escaped-name line unless ENOENT
finds the source gone. EEXIST writes
`refused job file not retired: done/ already holds <name>`;
any other errno N writes `refused job file not retired: move to done/ failed (errno N) for <name>`
with the decimal platform errno; no errno (Rust and Python) writes
`refused job file not retired: move to done/ failed (no errno) for <name>`.
Swift renames always supply an errno. ENOENT stays silent only
when the refused source is gone; with the source present (for example,
`done/` is missing), it writes the errno-2 line. Swift uses public error-level OSLog
(`com.mootx01.kit`, category `QueueKit`); Rust writes `[QueueKit] <line>` to
stderr; Python uses the `queuekit` logger at error level. The drain does not
throw, preserves an existing `done/` occupant and continues. The refused
file stays in `cur/` after an all-streams claim, logged once until reclaim,
or in `new/` on a Swift/Rust stream-scoped drain, logged once per retrying
drain pass without remembering logged names.

K-555: SPEC B-4 and INTERFACE label the stale-signal state as a known
divergence: completion keeps throwing EEXIST and `awaitDrain` for that job
never returns while the signal persists and the job remains in `cur/`.
S-51 authorizes no reclaim now and no replacement of an existing signal.
Stale-signal reclaim lands with S-39 item 3 in QueueKit 3.0.0, in all three
ports, with a red-first crash-then-remount test. SPEC and INTERFACE are 2.4.0;
their published copies match byte for byte.

## 2026-10-24: Filesystem publication never replaces an existing file

Every Filesystem publish rename is native no-replace, including claims,
reclaim, completion and signal publication. A destination collision raises the
existing rename error with EEXIST and preserves both files. Filesystems without
no-replace support fail closed; there is no replacing-rename fallback. A failed
completion job move withdraws the signal that call published, allowing a retry.
A crash between signal publication and the job move leaves a stale signal;
reclaim redelivers the job, but completion fails with EEXIST until that signal
is removed. B-6 refusal moves remain non-throwing: on collision the refused file
stays in cur/ after an all-streams claim, or in new/ on a stream-scoped drain,
and no refusal log line is emitted. Write retries classify EEXIST, EINVAL and
ENOTSUP as rename failures in every port. Python rejects embedded NUL bytes
before calling the native rename. The two-step Swift/Rust exclusive claim and
the no-collision durability order are unchanged.

## 2026-10-14: reference documents synced to the code

`QUEUEKIT_SPEC.md` and `QUEUEKIT_INTERFACE.md` both move to 1.21.0. Documents
only; no code changed. Corrected: dependencies (SubstrateTypes,
PersistenceKit, IntellectusLib, not SubstrateLib; in Rust PersistenceKit and
`notify` are optional features), two conforming backends with InMemory as the
PersistenceKit backend over in-memory storage, the per-port consumer list
(NeuronKit imports QueueKit in Rust; the application's `dream` command, not
AriaMcpKit's dream runner, acquires the `dreaming` lease), watch wake sources
(Linux inotify in Swift; `watch` a default Rust feature), the Rust drain
telemetry, the package layout, the `DrainLease` reclaim rule and temp sweep,
`drainTimeout` in the error concordance, and test entry points as `make`
targets. Added dated known-divergence notes for the Python Filesystem drain,
which claims with a direct `new/` → `cur/` rename and lacks `limit`, reclaim,
stream-scoped drain and the counts. Both documents' changelogs repeat earlier
version numbers; their date order is authoritative.

The 2026-06-29 CAND-023 entry below calls the identifier hardening planned. It
shipped in all three ports: Swift `FilesystemBackend.validateIdentifier`, Rust
`filesystem::validate_identifier`, Python
`FilesystemBackend._validate_identifier`, each raising the error that entry
names, with tests in `FilesystemBackendTests.swift`,
`rust/tests/identifier_validation.rs` and
`python/tests/test_filesystem_backend.py`. The Python port has no
`write_batch` or `complete_batch`, so in Python the validation covers
`write()` and `complete()` only.

## 2026-06-29: CAND-023: Filesystem identifier normalization (planned security hardening)

**Branch:** `secfix/c-queuepath`

**Security classification:** MEDIUM, path traversal via caller-supplied identifiers.

`FilesystemBackend` (Swift, Rust, Python) built on-disk paths (job filenames,
stream-embedded components, and signal file names) from caller-supplied
identifiers (`stream_id`, job id) WITHOUT validating them to safe single path
components. A `stream_id` or job id containing `/`, `\`, or `..` could escape
the queue root or collide with paths outside the maildir. An absolute path
passed as a `stream_id` (e.g. `/etc/passwd`) would similarly escape.

**Fix:** Every identifier used to construct a filesystem path is validated before
any OS call. The check rejects:
- empty strings
- `.` or `..` (dot directory components)
- `/` or `\` (POSIX and Windows path separators)
- ASCII control characters (0x00–0x1F, 0x7F)

Legitimate identifiers (32-char hex job ids generated by `JobID.generate()`,
kebab-case stream names like `"encode"` or `"encode-corpus"`) all pass.
Validation throws `QueueError.invalidIdentifier` (Swift), returns
`Err(QueueError::InvalidIdentifier)` (Rust), or raises `InvalidIdentifier`
(Python) before any filesystem path is constructed.

**Scope (all three ports):**
- `FilesystemBackend.write()` / `FilesystemBackend::write()` / `write()`: validates `stream_id` + job id before filename construction
- `FilesystemBackend.writeBatch()` / `write_batch()`: same validation per-job
- `FilesystemBackend.complete()` / `complete()`: validates job id before signal file path construction
- `FilesystemBackend.completeBatch()` / `complete_batch()`: validates all job ids before any filesystem use
- `QueueError.invalidIdentifier` (Swift): new error case
- `QueueError::InvalidIdentifier` (Rust): new error variant
- `InvalidIdentifier(QueueError)` (Python): new error class

**Tests added (9 per port, 27 total):**
- `rejectsDotDotStreamID`: `..` as stream_id is rejected at write
- `rejectsDotDotJobID`: `..` as job id is rejected at write
- `rejectsForwardSlashInStreamID`: `/` in stream_id is rejected
- `rejectsBackslashInJobID`: `\` in job id is rejected
- `rejectsAbsolutePathAsStreamID`: absolute path as stream_id is rejected
- `rejectsControlCharacterInJobID`: control character in job id is rejected
- `acceptsLegitimateIdentifiers`: hex job id + kebab stream name pass through cleanly
- `rejectsDotDotJobIDOnComplete`: `..` job id rejected at complete
- `rejectsForwardSlashJobIDOnComplete`: `/` job id rejected at complete

## Earlier entries from the kit changelog

- 2026-10-16 — queuekit-watch-drain: Swift Watcher attaches before its initial drain on every path and returns normally on Task cancellation; SPEC 1.22.0 B-3 records both, and that the Rust watch has no cancellation contract.
- 2026-10-16 — filesystem-watch-errors: Swift FilesystemBackend.watch ends with the first drain or handler error instead of swallowing it (a cancelled Task still returns normally); Rust guard tests; SPEC and INTERFACE aligned at 1.23.0.
- 2026-10-16 — queuekit-drain-required: the stream-scoped drain is a required QueueBackend member with no default in both ports, so no backend can strand other streams' jobs; SPEC and INTERFACE 2.0.0.
- 2026-10-16 — queuekit-review-defects: Rust boxed backends forward every override, the throttle tests exercise production code, and the fixture byte test now runs.
- 2026-10-16 — comment-review-1016: QueueKit comments in all three ports describe the code as it is now; SPEC I-3 and INTERFACE § 2 follow the code per R-66 (2.0.1).
- 2026-10-16 — hascheckpoint-probe: hasCheckpoint reads at most one row per key form and no payload, in both ports, as the SPEC states (R-66).
- 2026-10-16 — streamid-validation: stream and job ids are at most 64 UTF-8 bytes, refused at write in every backend and at acquireDrainLease, so no stream can wedge a drain or read as a held lease (R-66).
- 2026-10-16 — rust-drain-logging: both ports log a refused drain job and a retire that matched no row, escaped by one rule; Rust writes [QueueKit] lines to stderr (R-68).
- 2026-10-16 — hascheckpoint-probe F1: the stream-qualified checkpoint probe fences in the WHERE, so no job id shaped like a checkpoint key can hide a checkpoint.
- 2026-10-16 — streamid-validation follow-up: stream id plus job id is at most 177 UTF-8 bytes (the claim-name budget), replacing the 64-byte caps, so GeniusLocusKit's 69-byte lane: ids are accepted (R-66).
- 2026-10-24 — test-migration-QueueKit (K-477): QueueKit's Rust integration tests now build and run as one test program (about 6.9 s to 1.7 s). The bounded-claim test uses 2,100 jobs in three passes of 1,000 in both ports, still crossing the 900-id batch limit. QUEUEKIT SPEC and INTERFACE 2.3.1 describe the test layout and its persistencekit gating; no contract change.
- 2026-10-24 — queuekit-comment-fix (S-9, S-12): The QueueKit specification now says that a drain worker holding a fresh lease may take back its own unfinished jobs, while another live worker's lease still prevents it. It also lists every place QueueKit reads the wall clock. Code comments across the Swift, Rust and Python ports now describe what the code does. No behaviour changed; QUEUEKIT SPEC and INTERFACE 2.3.3.
- 2026-10-24 — queuekit-dash-id (S-13; K-510, K-511, K-512 open): The filesystem queue now completes a job whose id contains a dash, in Swift, Rust and Python. A file whose name ends in the requested id is only a candidate: the backend reads the job's stored id and completes the file only on an exact match, so a job in another stream whose name happens to share that ending is never completed by mistake. A job id repeated in one batch is completed once. QUEUEKIT SPEC and INTERFACE 2.3.4.
- 2026-10-24 — queuekit-comment-fix-2 (K-499, K-500, K-501): QueueKit's specification now says that its timeout and latency clocks are monotonic and outside the wall-clock rule, and that a refused job in the Filesystem backend is recorded only by a log line; Swift test suites cite the SPEC sections they check. No behaviour change. QUEUEKIT SPEC and INTERFACE 2.3.5.
- 2026-10-24 — queuekit-no-replace-publish (S-39 item 1, S-51; K-510, K-555, K-556): the QueueKit Filesystem backend never replaces an existing job or signal file in Swift, Rust or Python; a collision is refused loudly instead of silently losing a job. After a crash between a completion signal and the job move, that job cannot be completed again until stale-signal reclaim lands in QueueKit 3.0.0. QueueKit SPEC and INTERFACE 2.3.6.
- 2026-10-24 — queuekit-dash-id-2-k555-label (K-511, K-512, K-555, K-556, K-604): when the filesystem queue cannot move a job file it refused to read into done/, it now writes one log line naming the file and the reason, unless another drainer already took it. The QueueKit specification also records what completing a batch does with a repeated or missing id, and labels the open crash case where a job's completion is left hanging (BUG K-555). QUEUEKIT SPEC and INTERFACE 2.3.10.
- 2026-10-24 — queuekit-k604 (K-604): the QueueKit specification now says that the Python filesystem backend, like Rust, can log a refused job file that could not be moved to done/ without an error number, and the collision tests carry the same names in Swift, Rust and Python. QUEUEKIT SPEC and INTERFACE 2.4.0.
- 2026-10-29 — s197-declared-reads (S-197, S-205, K-760): Storage readers declare their tables before use and report a failed read instead of treating it as empty or using defaults. QueueKit requires each connection to declare the queue table first and Swift reports storage failures as queue errors (QUEUEKIT 2.5.1); CognitionKit precise and connected recall and Rust grounded synthesis report failed estate reads, and Rust connected recall honours the caller's filter (COGNITIONKIT 5.1.0); ObserverSink's stats store refuses reads and writes outside open and declares its tables on open (OBSERVERSINK 1.8.2); ConvergenceKit refuses undeclared peer table names and declares its side tables, in both ports (CONVERGENCEKIT 4.1.1); AriaMcpKit reports a failed stats-store read and Rust recall refuses failed estate reads as Swift does (ARIA_MCP 9.0.14); LocusKit checks its erasure ledger by table existence, its wrappers forward the table and ledger checks, and its drawer store declares side tables, in both ports (LOCUSKIT 7.2.0); the app's QR pairing tests treat only a truly absent federation peers table as zero.
- 2026-10-28 — queuekit-k758-twin-names (K-758): QueueKit's Rust undeclared-storage tests now carry the same names as their Swift twins; no behaviour change.
- 2026-10-29 — queuekit-facade-drain-tests: QueueKit's two Rust await-drain refusal tests now go through the queue's public facade, matching their Swift twins; no behaviour change.


## Earlier entries, moved from QUEUEKIT_INTERFACE.md on 2026-11-22

### 2.6.1 -- 2026-11-06

- Rust's DrainLease liveness probe reads `/proc/<pid>` on Linux and calls
  `kill(pid, 0)` directly on other Unix targets without a subprocess, parses the
  pid as `pid_t` like Swift, and counts every holder alive on non-Unix targets.
  PATCH, no public surface change.

### 2.6.0 -- 2026-11-04

- Add `purgeCompleted(stream:submittedBefore:limit:)` on Swift's facade and
  protocol requirement, its zero-removal default (R-315), and both concrete
  backend overrides. Add Rust's `purge_completed` trait method, `Ok(0)` default,
  boxed forwarding and facade, and Python's Filesystem backend and facade.
- Document the bounded, oldest-submit-HLC-first removal count, strict submit
  cutoff rather than finish time (S-301), checkpoint and live-job fences,
  done/blocked refusal removal, and preservation of unsignalled refused files
  and orphan signals (R-321 items 1–2). Include job-before-signal unlink order
  and per-port listing, storage and unlink errors.
- MINOR, additive, with QUEUEKIT_SPEC 2.6.0; concordance includes purge and
  dynamic dispatch in both ports. No schema change.

### 2.5.1 -- 2026-10-28

- Opening contract wording corrected to SPEC B-9 as of 2.5.1: an undeclared
  instance refuses row operations, so mounting and calls that reach no row
  (a zero-limit `drainAvailable`, empty batches, no ids, the drain lease, the
  `withDeferredCheckpoints` bracket) are not refused; the § 7 concordance
  sentence says "before the first read or write".
- Error mapping scoped to failures the storage raises: the checkpoint-store
  note, the opening-contract paragraph, the § 7 concordance sentence and the
  `writeFailed` / `backendUnavailable` rows state that a `watch` handler's
  error and the Swift `withDeferredCheckpoints` body's error propagate as
  produced, and that Rust `watch`'s observer subscription failure is
  `WatcherFailed`.
- No signature change. PATCH, with QUEUEKIT_SPEC 2.5.1.

### 2.5.0 -- 2026-10-28

- Opening contract (SPEC B-9) stated with the backends: the
  `PersistenceKitBackend` Swift excerpt comments `init(storage:)` and
  `openSchema(on:)`; the Rust excerpt gains `new` and `open_schema`; a new
  paragraph after the excerpts gives the create and attach forms
  (`openExisting(schema:)` / `open_existing`), per-instance declarations, and
  the error surface. The retained checkpoint API notes that the store inherits
  the requirement.
- § 6 example shows `openSchema` before mounting plus the attach form, in Swift
  and Rust. § 7 `PersistenceKitBackend` concordance gains the attach row and a
  contract sentence; the `writeFailed` and `backendUnavailable` rows name when
  each surfaces on the PersistenceKit backend.
- No signature change. Swift conformance fix recorded here: the Swift
  PersistenceKit backend previously let a raw `StorageError` escape from every
  operation except `write`, and mapped a `write` failure to
  `backendUnavailable`; it now maps as Rust already did. MINOR, with
  QUEUEKIT_SPEC 2.5.0.

### 2.4.1 -- 2026-10-25

- Publication wording: attribution to internal reviewers and workflow stages
  reworded in the refused-job log text and in these changelog entries.
  Identifiers, version history and behaviour are unchanged. PATCH: no
  contract change.

### 2.4.0 -- 2026-10-24

- K-556 rework, per recorded ruling: the internal log map and refused-job
  log contract keep `ENOENT` silent only when the refused source is gone.
  With the source present (for example, `done/` is missing), the drain logs
  the errno-2 line without throwing or stopping. The no-errno form is
  Rust and Python. MINOR: adds a stated operator-visible log line; no public
  API change.

### 2.3.9 -- 2026-10-24

- K-556 widening, per recorded ruling: the internal log map and refused-job
  log contract cover every failed refused-file move to `done/` except
  `ENOENT`, with the unchanged `EEXIST` line plus decimal-errno and no-errno
  forms. A missing `done/` can yield silent `ENOENT` without retirement.
  Record the renamed internal helpers, unchanged escaping/sinks and
  non-throwing continuation, and once-per-pass logging with no remembered
  names. MINOR in kind: adds a stated operator-visible log line; the K-556
  work is booked at 2.4.0. No public API change.

### 2.3.8 -- 2026-10-24

- K-555: label the Filesystem stale-signal state beside the `reply` API as
  `Known divergence (BUG K-555)`. State S-51's `awaitDrain` consequence: it
  never returns for that job while the stale signal persists and the job
  stays in `cur/`, keeping in-flight/outstanding nonzero. Stale-signal
  reclaim lands with S-39 item 3 in QueueKit 3.0.0 in all three ports, with
  a red-first crash-then-remount test; no reclaim now and an existing signal
  is never replaced.
- K-556: the internal log map and refused-job log contract name
  `refused job file not retired: done/ already holds <name>`, emitted only
  for an `EEXIST` refusal-move failure, with escaped names, per-port sinks,
  preserved files, no throw and continued draining. A stream-scoped retry
  logs once per drain pass; an all-streams claim logs once until reclaim.
  Other refusal-move failures stay silent. No public signature changed.

### 2.3.7 -- 2026-10-24

- K-512: `reply(batch:)` / `reply_batch` documents the Filesystem and
  default-loop behaviour for a missing or repeated id (QUEUEKIT_SPEC B-4).
  Documentation only; no signature, type, status or error changed.
- K-511: Rust and Python dashed-id test names are snake_case twins of the
  Swift names. New `completeBatchCountsDuplicateIDOnce` /
  `complete_batch_counts_duplicate_id_once` and Python
  `test_complete_of_retired_id_raises_job_not_found`. Test names only.
- F-4: the Rust wire_read timing test is replaced with the timing-free
  `extensions_read_under_a_long_key_reads_every_zero_as_integer`. Test change
  only.

### 2.3.6 -- 2026-10-24

- K-510 / S-39 item 1: Filesystem publishes are no-replace, with ordinary
  publish collisions reported through the existing Rename errors and a
  newly published signal withdrawn if its job move fails (QUEUEKIT_SPEC
  I-2, I-3, B-1, B-4). A B-6 refused-file move collision leaves the file in
  place without throwing or logging. The Python claim note distinguishes
  a lost race from a destination collision. PATCH only: no public
  signature, type, status or error changed.

### 2.3.5 -- 2026-10-24

- K-499, K-500, K-501: text only, no API change. The Swift test suite display
  strings now cite SPEC sections, the SPEC I-8 monotonic-read note and the B-6
  refused-job wording are corrected, and the monotonic clock sites carry a
  comment tag. No signature, type, status or error changed; see QUEUEKIT_SPEC
  2.3.5 for the normative wording.
- Review finding F-1: the `awaitDrain` claim-wait deadline is described as "not
  a total monotonic-clock cap" (was "wall-clock"), matching the code doc
  comments and SPEC I-8. Prose only; the 1.4.0 history entry is unchanged.

### 2.3.4 -- 2026-10-24

- Version kept in step with QUEUEKIT_SPEC 2.3.4 (S-13: Filesystem completion
  confirms the exact stored job id after filename-suffix candidate selection).
  No change to public signatures, identifier validation, or the claim-name
  contract; the existing completion declarations remain accurate.

### 2.3.3 -- 2026-10-24

- Version kept in step with QUEUEKIT_SPEC 2.3.3 (S-9: a drainer may reclaim
  its own in-flight jobs under its own fresh lease; S-12: I-8 lists the
  sanctioned wall-clock reads). No change to the API.
- `reclaimInFlight(stream:)` gate line corrected: the lease guarantees no other
  live drainer holds a fresh lease on the stream, not that the prior drainer
  is dead.

### 2.3.2 -- 2026-10-24

- Version kept in step with QUEUEKIT_SPEC 2.3.2 (S-7: a checkpoint id has no
  length bound; SPEC § 6 says why). No change to the API.

### 2.3.1 -- 2026-10-24

- Test-migration-QueueKit, architecture review K-477: § 5 says the Rust tests are one
  program (`tests/main.rs`, filter `<module>::`) and gives the complete
  `persistencekit` gating: whole-file (`checkpoints`, `checkpoint_probe`,
  `await_drain_snapshot`, `release_jobs`, `parity`) and per-case
  (`bounded_claim`, `identifier_length_limit`, `reclaim_in_flight`,
  `stream_scoped`). No API or contract change.

### 2.3.0 -- 2026-10-16

- R-66, architecture review sev 2 on 2.1.0: the two 64-byte `StreamID`/`JobID` caps are
  replaced by the limit NAME_MAX really imposes. Stream id plus job id is
  at most 177 UTF-8 bytes (255 − 33 claim prefix − 43 widest HLC − 2
  hyphens), enforced at `write`/`writeBatch` on every backend;
  `acquireDrainLease` refuses a stream over 176 bytes (lease temp at most
  245). Constants: Swift `QueueIdentifier.maxClaimIdentifierUTF8Bytes` /
  `maxStreamIDUTF8Bytes`, Rust and Python `MAX_CLAIM_IDENTIFIER_UTF8_BYTES`
  / `MAX_STREAM_ID_UTF8_BYTES`. The 2.1.0 per-type constants
  (`StreamID/JobID.maxUTF8Length`, `MAX_UTF8_LEN`, `*_MAX_UTF8_LENGTH`)
  are withdrawn; they were never published and had no callers outside
  QueueKit. GeniusLocusKit's 69-byte `lane:` centroid ids are accepted
  again (feature streamid-validation).

### 2.2.1 -- 2026-10-16

- `hasCheckpoint` / `has_checkpoint`: the stream-qualified probe carries
  the stream and `checkpoint` fence in the WHERE as `NOT (col != ?)`, like
  the bare-id probe, so an ordinary job or another stream's row whose raw
  id sorts first inside `checkpoint:<len>:<stream>:<prefix>` can no longer
  hide a real checkpoint. Both ports (R-66, feature hascheckpoint-probe).

### 2.2.0 -- 2026-10-16

- B-6 (R-68): Rust QueueKit logs refusals to stderr as `[QueueKit] <line>`
  (crate-private `refused_log`, std only). Both Filesystem drains name a
  retired refused job file; in both ports the PersistenceKit drain names a
  refused row's job id and reports a retire that matched no row (Swift:
  `RefusedJobLog`, error / fault). Names and ids are escaped by one rule in
  both ports, so a crafted name or id cannot forge a line (feature
  rust-drain-logging).

### 2.1.0 -- 2026-10-16

- R-66: one identifier limit, enforced. `StreamID` and `JobID` are each at
  most 64 UTF-8 bytes (Swift `StreamID.maxUTF8Length` /
  `JobID.maxUTF8Length`, Rust `StreamId::MAX_UTF8_LEN` /
  `JobId::MAX_UTF8_LEN`, Python `STREAM_ID_MAX_UTF8_LENGTH` /
  `JOB_ID_MAX_UTF8_LENGTH`). The Filesystem and PersistenceKit backends
  refuse a longer id, or any § 6 invalid identifier, at `write` and
  `writeBatch` with `invalidIdentifier` before any storage change, a batch
  checked whole. `acquireDrainLease` / `acquire_drain_lease` refuse such a
  stream with the error instead of returning nil. Sized so the claim name
  fits NAME_MAX at the widest HLC (43 characters): at most 206 bytes; the
  lease temp name at most 133. Replaces the measured 152/185 window and the
  unbounded PersistenceKit `stream_id` (I-3, § 6, INTERFACE § 2; feature
  streamid-validation).

### 2.0.2 -- 2026-10-16

- `hasCheckpoint` / `has_checkpoint` read at most one row per key form
  and no payload, as the retained-checkpoints section states (R-66): both
  probes take `limit 1` and project `stream_id` and `status`; the bare-id
  fallback, previously unbounded, carries the stream and `checkpoint`
  fence in the WHERE as `NOT (col != ?)` so SQLite stays on the
  primary-key range. Results are unchanged, both ports (feature
  hascheckpoint-probe).

### 2.0.1 -- 2026-10-16

- R-66, the docs follow the code: SPEC I-3 no longer says InMemory runs
  transaction blocks side by side (each block is isolated; no storage
  backend promises the blocks run one at a time); INTERFACE § 2 drops the
  "≤ 64 chars" `StreamID` claim and states the measured Filesystem limit
  (the claim name must fit NAME_MAX: a stream drains up to 184 minus the
  job id's length, 152 for a generated `JobID`) and that PersistenceKit
  stores `stream_id` unbounded (feature comment-review-1016).

### 2.0.0 -- 2026-10-16

- Breaking for `QueueBackend` conformers: the stream-scoped drain
  `drainAvailable(stream:limit:)` (Rust `drain_available_for_stream`) is a
  required member with no default in both ports. The removed default drained
  every stream and filtered, leaving other streams' jobs claimed (in flight). B-2
  states that a stream-scoped claim leaves every other stream's jobs
  claimable; the backend listings mark the method required (feature
  queuekit-drain-required).

### 1.23.1 -- 2026-10-16

- `watch` cancellation ruling (SPEC B-3) now covers every Swift
  `QueueBackend.watch`: `FilesystemBackend.watch` and
  `PersistenceKitBackend.watch` both return normally on a CancellationError
  that arrives while their Task is cancelled. The ruling previously named
  FilesystemBackend only. Rust has no watch cancellation contract and is
  unchanged.
- Version alignment: the INTERFACE and the SPEC both carry 1.23.1.

### 1.23.0 -- 2026-10-16

- `watch` (SPEC B-3 fail-closed drain): Swift `FilesystemBackend.watch` now
  surfaces drain, claim and handler errors instead of swallowing them; the
  first error ends `watch` with that error on every watch path in both ports.
  The § 3 `watch` comment says so.
- `watch` cancellation ruling (SPEC B-3): a CancellationError that reaches Swift `FilesystemBackend.watch` while its Task is cancelled is a normal return. Every other error propagates, including a CancellationError raised while the Task is not cancelled.
- Version alignment: the INTERFACE moves from 1.21.0 to 1.23.0 to carry the
  same version as the SPEC; there is no INTERFACE 1.22.0.

### 1.21.0 -- 2026-10-14

Synced to the code in all three ports, and aligned with the SPEC's version
number. Earlier entries below repeat or interleave version numbers because
two development lines numbered independently; they are kept as written, and
their date order, not their number order, is authoritative. Changes:
- Front matter: two backend conformances (InMemory is the PersistenceKit
  backend over in-memory storage); the SPEC's conformance requirements run to
  C-9.
- Retained checkpoint API: adds `withDeferredCheckpoints(walPages:_:)` /
  `with_deferred_checkpoints(wal_pages, block)`; Rust `new` is generic over
  the backend and fails closed on a non-PersistenceKit backend.
- § 1: package layout lists every source, resource and test file of the three
  ports; dependencies are SubstrateTypes, PersistenceKit and IntellectusLib
  (the SubstrateLib references were wrong), and in Rust `persistence-kit`
  (feature `persistencekit`) and `notify` (feature `watch`, on by default)
  are optional; `Watcher` is kqueue, inotify with poll fallback, or poll. Dated known-divergence note for the Python drain.
- § 2: `HLC` comes from SubstrateTypes (`substrate_types::hlc::HLC`).
  `DrainLease` gains `defaultTTL`, the reclaim rule (a lease whose holder
  process is dead is reclaimable at once), the temp sweep on each acquire
  (dead writers' temps, and every legacy `sb-*` temp), and Rust's public
  `holder_is_alive`. `ToolName` cites SPEC § 2, where the SPEC names it; the
  § 9 it cited does not exist.
- § 3: the Rust facade block lists `new`, `set_estate_tag` and `backend()`;
  `reportQueueStats` is called by `QueueKit.drain`, and the Rust telemetry
  (`report_drain_stats`) follows the same depth-failure rule, with the two
  remaining differences stated. The dreaming-queue design is referred to as
  the stream-scoped drain contract. Dated known-divergence note for the
  Python surface.
- § 5: one Swift test target; entry points are `make` targets; the Rust
  `watch` feature is a default, and the suites gated on `persistencekit` are
  named (`checkpoints`, `release_jobs`, `await_drain_snapshot` and
  `reclaim_in_flight` compile to no tests without it, `parity` is skipped
  through `required-features`, `bounded_claim` and `stream_scoped` keep their
  ungated Filesystem cases).
- § 6: the example imports SubstrateTypes.
- § 7: the `QueueError` table gains `drainTimeout` / `DrainTimeout`.

### 1.16.3 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.16.2 -- 2026-10-12

Combines the entries of two development lines (one to 1.15.0, the other to 1.16.1). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: awaitDrain names both the Filesystem claim frontier and outstandingCount.

### 1.16.1 -- 2026-10-11

No signature change. `drainAvailable(limit:)` / `drain_available(limit)` and the stream-scoped forms on `PersistenceKitBackend` return the jobs read back under the call's own session after the guarded flip, so concurrent drainers partition the frontier on every storage backend (SPEC 1.20.1, I-3).

### 1.16.0 -- 2026-10-11

`QueueKit` and `QueueBackend` gain `outstandingCount()` / `outstandingCount(stream:)` (Rust: `outstanding_count` / `outstanding_count_for_stream`, forwarded by `Box<dyn QueueBackend>`), additive, both ports: pending plus in-flight read as one snapshot. `PersistenceKitBackend` answers with one SQL aggregate over `status IN ('new','cur')`; other backends default to the pending read then the in-flight read. `awaitDrain` and `awaitDrain(stream:)` decide on it; the `drainTimeout(pending:inFlight:)` split is read only for the error. Cause: a reclaim landing between the two separate reads released the latch with the work still queued (SPEC 1.20.0).

### 1.15.0 -- 2026-10-08

`QueueCheckpointStore.withDeferredCheckpoints(walPages:_:)` / `with_deferred_checkpoints(wal_pages, block) -> Result<T, QueueError>`, additive, both ports: runs the body with the checkpoint store's file under PersistenceKit's deferred-checkpoint bracket (`Storage.withDeferredCheckpoints`).

### 1.14.0 -- 2026-10-08

`QueueCheckpointStore.commit(_:stamp:) async throws -> Bool` / `commit(&[QueueCheckpointWrite], HLC) -> Result<bool, QueueError>` (atomic multi-row write, all or nothing) and `payloads(stream:idPrefix:) async throws -> [(id: JobID, payload: Data)]` / `payloads_with_prefix(&StreamId, &str) -> Result<Vec<(JobId, Vec<u8>)>, QueueError>` (prefix read with ids, sorted). New value types: Swift `QueueCheckpointWrite` with nested `Precondition` (`.none`, `.payload(Data?)`); Rust `QueueCheckpointWrite` and `CheckpointPrecondition` (`None`, `Payload(Option<Vec<u8>>)`), exported from the crate root. Additive.

### 1.13.0 -- 2026-10-08
The claim is bounded: `QueueBackend.drainAvailable(limit:)` / `drain_available(limit)`, `drainAvailable(stream:limit:)` / `drain_available_for_stream(stream, limit)`, and `QueueKit.drain(limit:)` / `drain(limit, now)`, `drain(stream:limit:)` / `drain_for_stream(stream, limit, now)`. The unbounded forms are removed. Added `QueueClaim.defaultBatchLimit` (Swift) and `DEFAULT_CLAIM_BATCH_LIMIT` (Rust), 2,048. See QUEUEKIT_SPEC 1.17.0.

### 1.15.0 -- 2026-10-07

JSON forms: an extensions `-0` reads as the integer 0 in every port, and two keys equal under Unicode NFC but written
differently refuse the file in every port (SPEC C-9 1.20.0); the paragraph no longer says Swift accepts a byte-order
mark and UTF-16, which it has refused since 1.14.0. No signature changes; Rust QueueKit gains the
`unicode-normalization` dependency.

### 1.12.0 -- 2026-10-07
`QueueKit.liveJobs(stream:)` / `QueueKit::live_jobs` and `PersistenceKitBackend.liveJobs(stream:)` / `live_jobs`: the stream's pending (`new`) and claimed (`cur`) jobs in claim order, non-claiming; other backends return an empty list. A producer reads it once per sweep to skip an item that already has a job. Both ports.

### 1.11.0 -- 2026-10-07
`QueueKit` and `QueueBackend` gain the in-flight count probes `inFlightCount()` / `inFlightCount(stream:)` (Rust: `in_flight_count` / `in_flight_count_for_stream`). `PersistenceKitBackend` answers each with one SQL aggregate and reads no job rows; other backends default to counting `inFlight()`. `awaitDrain` and `awaitDrain(stream:)` poll the counts instead of listing the in-flight rows. Added because a depth probe polled in a loop (CorpusKit's `ingestQueueDepth`) decoded every in-flight row on each call.

### 1.10.0 -- 2026-10-07
`QueueKit` / `PersistenceKitBackend` gain `releaseJobs(_:)` / `release_jobs`: the drainer's "not now" reply that returns the named in-flight jobs to the pending frontier. Added for CorpusKit's content drain, which hands a job back (instead of replying `blocked`, which is terminal) when the store is busy.

### 1.14.0 -- 2026-10-06

Swift `WireFormat.decoder` is strict (trailing commas, byte-order marks, UTF-16 and UTF-32 refused) and `CodableValue`
reads a number written with a fraction or exponent as `.double`; no signature changes.

### 1.13.1 -- 2026-10-06

Python decoders read strict UTF-8, as Rust does; Rust `decode_row` reads stored extensions as Swift `decodeRow` does. Review round 2.

### 1.13.0 -- 2026-10-06

Rust `Job.priority` is i64, as Swift's Int (was i32). Rust `decode_job` reads integer fields as Python does and refuses out-of-range values instead of truncating them. All three job decoders read JSON forms alike (SPEC C-9: duplicate keys first-wins, NaN and Infinity refused, extensions integers beyond Int64 as Doubles, lone surrogates refused, nesting bounds). Python exports `decode_signal`, which reads typed fields as Swift does and raises `DecodingFailed`. A refused Filesystem job file that a drain retires is logged in Swift and Python.

### 1.12.6 -- 2026-10-06

Python `decode_job` reads an integer field written with a fraction or exponent only when the number is exactly integral and below 2^53 in magnitude, and refuses every other such number. 1.12.5 described Swift's reading as a truncation rule, which measurement showed false: Swift rounds some forms (0.99999999999999999999 reads as 1) and reads above 2^53 irregularly. The shared fixture `integer_field_number_forms.tsv` now carries a measured Swift column and a Python column, and each Python value is the Swift value or REFUSED.

### 1.12.5 -- 2026-10-06

Python `decode_job` follows Swift's measured reading of an integer field written with a fraction or exponent: it reads when the Double value is integral, as the exact decimal value truncated toward zero (1.0000000000000000000001 reads as 1, 9007199254740993.5 as 9007199254740993, 2.5e0 is refused), pinned in both ports by the new shared fixture `integer_field_number_forms.tsv`. The range is checked before the number is built, so a short file with a huge exponent (1e1000000) is refused at once instead of stalling the drain.

### 1.12.4 -- 2026-10-06

Python `decode_job` reads a number written with a fraction or exponent from its text (`parse_float=Decimal`), so an integral value above 2^53 in an integer field (9007199254740993.0) reads exactly, as Swift does, never rounded through a float. Extensions still read such numbers as floats.

### 1.12.3 -- 2026-10-06

Python `decode_job` reads an integral number in float form (1.0, 1e2, 100E-2) into an integer field, as Swift's JSONDecoder does; 1.12.2 refused it. Rust `decode_job` refuses it, a port divergence recorded for a ruling.

### 1.12.2 -- 2026-10-06

Python `decode_job` reads each field at its wire type and range, as Swift `Job.init(from:)` does: an `id` that is not a string, a `priority` of 1.5, "9" or true, or an HLC field out of its range raises `DecodingFailed` (1.12.1 said a mistyped field was refused, but `int()` coerced it).

### 1.12.1 -- 2026-10-06

Python `decode_job` raises `DecodingFailed` for any job file that does not decode, not only a bad payload or extensions (it raised `KeyError`, `TypeError` or `AttributeError` for some).

### 1.12.0 -- 2026-10-06

Python: new `queuekit/errors.py` holds `QueueError` and its subclasses, which were in `filesystem_backend.py`; new `DecodingFailed`, exported from the package root and raised by `decode_job` (payload not base64url, `extensions` missing or not an object) and by `base64url_decode`. All three payload decoders follow one rule (SPEC 1.17.0 I-6, C-8); Swift `Job.init(from:)` and Rust `decode_job` refuse a bad payload instead of reading it as empty. The `QueueError` prose no longer says Python raises a single class.

### 1.11.1 -- 2026-10-06

The `decodingFailed` row says where each port raises it: Rust `job::decode_job` returns `serde_json::Error`, which the Filesystem drain discards.

### 1.11.0 -- 2026-10-06

Rust `PersistenceKitBackend::decode_row` is now `pub fn decode_row(&StorageRow) -> Result<Job, QueueError>` (it returned `Option<Job>`, privately). Swift `PersistenceKitBackend.decodeRow` is internal and throwing. Both refuse unreadable stored extensions with `decodingFailed` (SPEC 1.16.0 I-6, B-6).

### 1.9.0 -- 2026-10-06
`QueueCheckpointStore` gains `payloadsByID(stream:ids:)` / `payloads_by_id` (keyed batched read of the named checkpoints) and `hasCheckpoint(stream:idPrefix:)` / `has_checkpoint` (prefix existence probe). Added for GeniusLocusKit's container-centroid fold, which previously read every checkpoint in its stream on every batch.

### 1.10.0 -- 2026-10-02

No signature change. Filesystem backend, Swift: `pendingCount()` and `pendingCount(stream:)` throw `backendUnavailable` on a listing error other than a missing directory, as the Rust port already returned `BackendUnavailable`; they no longer read an unreadable frontier as zero. The `FilesystemBackend` row lists `claim/` in the maildir structure (SPEC 1.14.0).

### 1.9.0 -- 2026-10-02

No signature change. On the Filesystem backend `pendingCount()` / `pending_count()` and `pendingCount(stream:)` / `pending_count_for_stream` also count jobs held in `claim/` mid-claim, so `awaitDrain` sees a claim in transit as outstanding (SPEC 1.13.0).


### 1.8.0 -- 2026-09-17
`QueueCheckpointStore` gains `delete(id:stream:) async throws -> Bool` (Swift)
/ `delete(&JobId, &StreamId) -> Result<bool, QueueError>` (Rust): removes one
retained checkpoint row outright (F6). Added so a composing kit whose
checkpoint's SUBJECT is permanently retired (GeniusLocusKit's expunge on a
fact-extraction source drawer is the first caller) can delete the row rather
than leaving it retained forever: the debt scan that would otherwise revisit
and clean it up excludes tombstoned rows, so an un-deleted checkpoint for an
expunged subject is retained with no future pass that will ever look at it
again. Idempotent: deleting an absent row returns `false`/`Ok(false)`, not an
error.

### 1.6.0 -- 2026-08-17
`maildirSubdirs` gains `"claim"` (now five subdirs): the Filesystem claim
became a two-step rename through a per-claim-unique `claim/<32hex>-<name>`
intermediate (SPEC 1.5.0 I-3). No signature
changes; the constant's VALUE changed and the § session-granularity note now
cites the two-step claim.

### 1.5.1 -- 2026-07-16
Closed two critical INTERFACE gaps identified by the post-1.5.0 verifier pass:

- **`QueueLatencyWindow` and `QueueLatencyWindowBox`** (§ 2): added full type
  entries for both public types in `QueueKitTelemetry.swift`. `QueueLatencyWindow`
  was previously visible only in the § 7 concordance table footnote.
  `QueueLatencyWindowBox` was mentioned only parenthetically ("Swift wraps it
  in a `QueueLatencyWindowBox`") with no type entry and no documentation of its
  public `sample(_:now:interval:)` method. Both entries now include Swift
  signatures and Rust parity notes. `QueueLatencyWindowBox` added to the
  Swift-only types table in § 7.
- **`reportQueueStats`** (§ 3): added the full public top-level async function
  entry, including its parameter list, the 30-second emission rate-limit
  rationale, the complete `queue.*` metric table with depth-unavailable sentinel
  semantics, and the note that Rust emits equivalent telemetry inline in
  `drain`/`drain_for_stream` with no separate free function.

### 1.5.0 -- 2026-07-16
Full audit against shipped source. Corrections and additions:

- **Rust has a `QueueKit<B>` facade** (§ 2, § 3, § 7): corrected the wrong claim
  that "there is no separate Interface wrapper"; the Rust leg has `pub struct
  QueueKit<B: QueueBackend>` in `src/facade.rs`, mirroring the Swift class.
  Added Rust facade method signatures and the `drain`/`drain_for_stream`
  `now_epoch_secs` parameter difference to § 7.
- **New Swift methods** (§ 3): `send(batch:)`, `reply(batch:)`,
  `reclaimInFlight(stream:)`, and `estateTag` stored property were missing.
- **New `DrainLease` type block** (§ 2): `DrainLease` (both ports) was documented
  only in the changelog; added a full type entry.
- **Backend methods** (§ 2): `FilesystemBackend.reclaimInFlight()` and
  `PersistenceKitBackend.reclaimInFlight(stream:)` were missing.
- **`QueueBackend` protocol/trait** (§ 3): added missing `writeBatch`/
  `write_batch`, `completeBatch`/`complete_batch`, `drainAvailable(stream:limit:)`/
  `drain_available_for_stream`, `pendingCount(stream:)`/`pending_count_for_stream`,
  `await_drain`/`await_drain_for_stream` (Rust trait defaults), `as_any` (Rust
  required). Fixed the Rust `watch` signature (`WatchHandler` boxed closure, not
  a generic type parameter: the boxed form keeps the trait `dyn`-compatible).
- **`QueueError`** (§ 4, § 7): added `invalidIdentifier(id:reason:)` / `InvalidIdentifier`
  (twelfth category, both ports); corrected "eleven" to "twelve".
- **§ 1 Rust layout**: added `src/facade.rs` and `src/drain_lease.rs`.
- **§ 7 concordance**: removed `QueueLatencyWindow` from the "Swift-only" table
  (it is `pub` in both ports); added a "Types present in both ports" table covering
  `QueueLatencyWindow` and `DrainLease`; added the `QueueKit` facade concordance
  table.

### 1.4.0 -- 2026-07-03
`awaitDrain` / `await_drain` (global and stream-scoped, both ports) now use a
PROGRESS-BASED deadline: `timeout` bounds the wait without observed progress
(the outstanding pending + in-flight count dropping below its lowest observed
value resets the deadline), not the total wall-clock wait. Fixes the GLK
full-suite drainTimeout fragility: CPU-starved encode workers draining slowly
but steadily blew the 30 s wall-clock cap under suite-wide core saturation
while the same drain finished in seconds isolated; a genuinely stuck worker
still fails within `timeout`. Also brought the doc up to shipped reality:
listed `awaitDrain(stream:pollInterval:timeout:)` in the Interface surface,
and corrected the stale Rust-parity notes (Rust has carried
`await_drain`/`await_drain_for_stream` and the `DrainTimeout` error variant
since the Dual-Path Intake wiring; the enum is eleven categories).
Also fixed a Swift-only telemetry data race: the drain-latency window was an
unguarded `nonisolated(unsafe) var` on `QueueKit` under a stale
single-drainer assumption; concurrent stream drainers (encode + import on
the shared per-estate queue) corrupted its sample array (SIGSEGV in
`Array.append`). Now lock-guarded via `QueueLatencyWindowBox`
(`reportQueueStats`'s `window` parameter changed from
`inout QueueLatencyWindow` to the box), matching the Rust facade's
always-guarded `Mutex<QueueLatencyWindow>`.

### 1.3.1 -- 2026-06-25
Additive `DrainLease` (the recall-driven dreaming contract Decision 7, T2): a stream-keyed heartbeat-TTL
drain lease (Swift `DrainLease` / Rust `drain_lease::DrainLease`) so multiple
consumers sharing one per-estate queue each hold an independent
per-(estate, stream) lease (`<dir>/<stream>.drain.lease`): exactly one drainer
per stream, while different streams hold leases concurrently. TTL 15 s,
heartbeat 5 s; `now` injected for deterministic tests; atomic temp+rename write
with write-then-re-read race resolution. Filesystem form (SQLite-first); the
Postgres-estate DB-backed lease is deferred. Consumers rewire onto it in T4/T5.

### 1.3.0 -- 2026-06-25
Additive stream-scoped drain (the recall-driven dreaming contract Decision 7, T1). Interface gains
`drain(stream:)` and `pendingCount(stream:)`; the `QueueBackend` protocol/trait
gains `drainAvailable(stream:)`/`pendingCount(stream:)` (Rust:
`drain_available_for_stream`/`pending_count_for_stream`) with defaults that
delegate to the all-streams versions (single-stream back-compat). PK overrides
use the `(stream_id, status)` index; Filesystem overrides decode each `new/`
file in place and claim only matching-stream files (never touching other
streams, so concurrent per-stream drainers don't collide). Lets many consumers
share one per-estate queue. No byte-identity change.

### 1.2.0 -- 2026-06-25
Additive (T6, drain status): `QueueKit.pendingCount() -> Int` (Swift) /
`pending_count() -> usize` (Rust), a public passthrough to the backend's
`pendingCount`, mirroring the existing public `inFlight()` probe. Lets a status
reader observe queue depth (`pendingCount() + inFlight().count` = total
outstanding work) without claiming or draining. No change to the `QueueBackend`
protocol/trait (which already carried `pendingCount`), the backends, or
byte-identity.

### 1.1.0 -- 2026-06-23
Added the single-pass batch-completion surface (SPEC B-4a): `QueueKit.reply(session:status:) -> Int` on the Interface and the inherent `PersistenceKitBackend.completeSession(_:status:)` / `complete_session` it delegates to. Documented that `drainAvailable` now claims single-pass (one bulk update under one batch session; SPEC I-3) so a drained batch shares one session and can be completed in one update. PersistenceKit-backend optimization; no change to the `QueueBackend` protocol/trait, the Filesystem backend, or byte-identity.

### 1.0.2 -- 2026-06-17
Rust `QueueBackend` brought to Swift parity on compile-enforcement: `pending_count` and `watch` are now required trait methods with NO default (a backend that forgets either fails to COMPILE, not at runtime). Replaced the stale "Default impl returns BackendUnavailable" trait-excerpt comment and listed `pending_count` in the excerpt. No behaviour change for either production backend (FilesystemBackend, PersistenceKitBackend already implement both); no signature change.

### 1.0.1 -- 2026-06-15
Completed Swift/Rust concordance table: added rows for `Job`, `SignalFile`, `ArtifactRef`, `CodableValue`, `FilesystemBackend`; documented `MissionContext`, `WireFormat`, and `QueueLatencyWindow` as Swift-only with justification.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from QUEUEKIT_SPEC.md on 2026-11-22

### 2.6.1 -- 2026-11-06

- Kit version moves with QUEUEKIT_INTERFACE 2.6.1: Rust's liveness probe calls
  `kill(pid, 0)` directly on Unix targets other than Linux. No SPEC text change.

### 2.6.0 -- 2026-11-04

- Add B-10, the bounded, stream-scoped purge of done jobs, on the facade and
  backend protocol/trait with a zero-removal default for conformers without a
  done store (R-315). Swift, Rust and Python Filesystem implement the contract;
  Swift and Rust PersistenceKit select and delete in one serializable transaction.
- State the submit-HLC cutoff, not finish time (S-301), and the host-owned
  retention window. Preserve new/cur jobs, other streams and checkpoint rows;
  purge PersistenceKit done/blocked refusals but never unsignalled Filesystem
  refused files or orphan signals (R-321 items 1–2). Specify job-before-signal
  unlink order, its crash window, concurrent ENOENT handling and error mapping.
- MINOR, additive; no schema or upgrade step. Scope and § 7 include the purge.

### 2.5.1 -- 2026-10-28

- B-9 correction: the refusal on an undeclared instance applies to row
  operations (reads and writes of `queuekit_jobs`), so mounting is not
  refused and neither are the calls that reach no row (a zero-limit
  `drainAvailable` / `drain_available`, empty batch writes, completions and
  releases, a checkpoint commit of no writes or lookup of no ids, the drain
  lease, and the `withDeferredCheckpoints` / `with_deferred_checkpoints`
  bracket). The requirement to open the declaration before the first read or
  write is unchanged.
- § 6 correction: the storage-failure mapping covers what the storage raises.
  Errors from caller code QueueKit runs (the `watch` handler in both ports,
  the Swift `withDeferredCheckpoints` body) propagate as produced, a
  `StorageError` included; Rust `watch`'s observer subscription stays
  `WatcherFailed`. The Backend unavailable row points to those exceptions.
- PATCH: corrects the scope of 2.5.0's statements; no requirement added or
  removed.

### 2.5.0 -- 2026-10-28

- New B-9 (schema opening, PersistenceKit backend): before its first read or
  write on a `Storage` instance, a caller registers the QueueKit declaration on
  that instance, creating with `openSchema(on:)` / `open_schema` or attaching
  with PersistenceKit's `openExisting(schema:)` / `open_existing`.
  Declarations are per instance; mounting the backend opens nothing;
  `QueueCheckpointStore` inherits the requirement. § 3's governor entry points
  to B-9.
- § 6: the Durable write and Backend unavailable rows name an operation on an
  undeclared instance as a trigger and state the surfaced case; a new
  paragraph states the storage-failure mapping for the PersistenceKit backend
  in both ports (`writeFailed` / `WriteFailed` from `write` and `writeBatch`,
  `backendUnavailable` / `BackendUnavailable` from every other operation,
  `openSchema` and the checkpoint store), never a raw `StorageError` and never
  an empty result.
- Swift conformance fix recorded here: the Swift PersistenceKit backend
  previously let a raw `StorageError` escape from every operation except
  `write`, and mapped a `write` failure to `backendUnavailable`; it now maps as
  Rust already did.
- MINOR: adds a caller requirement and states the error surface; no existing
  requirement is removed.

### 2.4.1 -- 2026-10-25

- Publication wording: attribution to internal reviewers and workflow stages
  reworded in the B-6 refused-job log text and in these changelog entries.
  Identifiers, version history and behaviour are unchanged. PATCH: no
  contract change.

### 2.4.0 -- 2026-10-24

- K-556 rework, per recorded ruling: B-6 and the Rename/Decode error rows
  keep `ENOENT` silent only when the refused source is gone. With the source
  present (for example, `done/` is missing), the drain logs the errno-2 line
  without throwing or stopping. The no-errno form is Rust and Python.
  MINOR: adds a stated operator-visible log line; no public API change.

### 2.3.9 -- 2026-10-24

- K-556 widening, per recorded ruling: B-6 logs every failed refused-file
  move to `done/` except `ENOENT`, preserving the `EEXIST` collision text and
  specifying decimal-errno and no-errno forms. `ENOENT` stays silent even
  when `done/` is missing, so it does not establish retirement. Names remain
  escaped; failures never throw or stop the drain; retries log once per
  pass without remembering names. The Rename/Decode rows and internal
  helper names match. MINOR in kind: adds a stated operator-visible log line;
  the K-556 work is booked at 2.4.0. No public API change.

### 2.3.8 -- 2026-10-24

- K-555: label B-4's Filesystem stale-signal state
  `Known divergence (BUG K-555)`. B-4 also states new text from S-51:
  `awaitDrain` for that job never returns while the signal persists, because
  the job stays in `cur/` and in-flight/outstanding stays nonzero.
  Stale-signal reclaim lands with S-39 item 3 in QueueKit 3.0.0 in all three
  ports, with a red-first crash-then-remount test; no reclaim now and an
  existing signal is never replaced.
- K-556: B-6 and the Rename/Decode error rows specify the escaped collision
  line `refused job file not retired: done/ already holds <name>` only when
  refusal retirement fails with `EEXIST`, using the per-port refusal-log
  sinks. Both files survive, the drain continues without throwing, and
  other refusal-move failures stay silent. A Swift/Rust stream-scoped retry
  logs once per drain pass; an all-streams claim logs once until reclaim.

### 2.3.7 -- 2026-10-24

- K-512: B-4 states what batch completion does with a duplicate or missing
  id. Filesystem `completeBatch` / `complete_batch` skips an id with no
  confirmed file in `cur/` and does not count it, so a repeated id completes
  once and returns 1. The default batch loop (PersistenceKit, InMemory)
  throws `jobNotFound` / `JobNotFound` on the first missing or repeated id,
  after completing the entries before it. Documents existing behaviour; no
  code change and no contract change.
- K-511: Rust dashed-id test names are the snake_case of their Swift twins,
  and Python dashed-id test names likewise. New duplicate-id tests
  `completeBatchCountsDuplicateIDOnce` / `complete_batch_counts_duplicate_id_once`,
  and Python `test_complete_of_retired_id_raises_job_not_found` (Python has
  no batch completion). Test names only; no contract change.
- F-4: the Rust wire_read timing test is replaced with the timing-free
  `extensions_read_under_a_long_key_reads_every_zero_as_integer`. Linearity
  stays proved by the node-count test. Test change only; no contract change.

### 2.3.6 -- 2026-10-24

- K-510 / S-39 item 1: every Filesystem job and signal publish is no-replace,
  including writes, both claim steps, reclaim and completion. Collisions
  surface as Rename failures and replace nothing; unsupported no-replace
  filesystems fail closed. A failed completion move withdraws only the
  signal that completion just published. A refused-file move collision
  leaves the file in `cur/` after an all-streams claim, or in `new/` on a
  stream-scoped drain, without throwing or logging (B-6). A crash after
  signal publication but before the job move leaves a stale signal:
  reclaim redelivers the job, but completion fails with `EEXIST` until
  that signal is removed (B-4).
- B-4 keeps the same-id, different-stream tie-break as defence for queues
  written before the no-replace rule (S-39 item 2). The Python one-step
  claim distinguishes `EEXIST` with a missing source from a destination
  collision. No public surface change; no queue-wide duplicate-id check at
  Filesystem write (S-39 item 3 is held for 3.0.0).

### 2.3.5 -- 2026-10-24

- K-499: the Swift `@Suite` display strings in the telemetry fail-closed,
  await-drain and reclaim-in-flight suites now cite the SPEC section or
  invariant they test, in place of the old mission and site labels. Text only;
  no test function name changed.
- K-500: I-8 states that monotonic reads are not wall-clock reads and are not
  on the sanctioned list, and names the monotonic sites. Each carries the
  comment "SPEC I-8: monotonic read, not a wall-clock read (<purpose>)". Item
  (d) now says Rust takes the epoch time from its caller and measures the drain
  latency with a monotonic `Instant`.
- K-501: B-6 states what the Filesystem backend does with a refused job: it
  moves the file to `done/` with no signal file and no status, and the
  refused-job log line is the only record. Only the PersistenceKit backend
  marks the job, setting `signal_status = "blocked"`.

### 2.3.4 -- 2026-10-24

- S-13: Filesystem completion decodes suffix candidates and confirms the
  exact stored job id before writing a signal, taking the first match in
  ascending name order and leaving undecodable or non-matching files alone.
  Single completion reports `jobNotFound` when none matches; batch completion
  skips and does not count non-matches. Identifier validation still accepts
  `-`. I-3 distinguishes the `cur/` name from the prefixed `claim/` name.

### 2.3.3 -- 2026-10-24

- S-9: a drainer that already holds a fresh lease (the same owner token)
  may reclaim its own in-flight jobs under it; only another live drainer's
  fresh lease bars a reclaim. The sentence sits beside the failed-acquisition
  rule in "Retained operational checkpoints" that it qualifies.
- S-12: I-8 lists the sanctioned infrastructure wall-clock reads (HLC
  physical time at completion, lease liveness and heartbeat, the Filesystem
  tmp/ sweep, drain telemetry timing). The rule itself is unchanged.
- § 6 invalid-identifier row: a space restored after "none.".

### 2.3.2 -- 2026-10-24

- S-7: the § 6 invalid-identifier row says a checkpoint id has no length
  bound, because it is part of the stream-qualified row key and never a
  file-name component. No code change.

### 2.3.1 -- 2026-10-24

- Version kept in step with QUEUEKIT_INTERFACE 2.3.1 (the Rust tests are one
  program; INTERFACE § 5 states the gating). No change to the contract or
  invariants.

### 2.3.0 -- 2026-10-16

- R-66, architecture review sev 2 on 2.1.0: the two 64-byte `StreamID`/`JobID` caps are
  replaced by the limit NAME_MAX really imposes. Stream id plus job id is
  at most 177 UTF-8 bytes (255 − 33 claim prefix − 43 widest HLC − 2
  hyphens), enforced at `write`/`writeBatch` on every backend;
  `acquireDrainLease` refuses a stream over 176 bytes (lease temp at most
  245). Constants: Swift `QueueIdentifier.maxClaimIdentifierUTF8Bytes` /
  `maxStreamIDUTF8Bytes`, Rust and Python `MAX_CLAIM_IDENTIFIER_UTF8_BYTES`
  / `MAX_STREAM_ID_UTF8_BYTES`. The 2.1.0 per-type constants
  (`StreamID/JobID.maxUTF8Length`, `MAX_UTF8_LEN`, `*_MAX_UTF8_LENGTH`)
  are withdrawn; they were never published and had no callers outside
  QueueKit. GeniusLocusKit's 69-byte `lane:` centroid ids are accepted
  again (feature streamid-validation).

### 2.2.1 -- 2026-10-16

- `hasCheckpoint` / `has_checkpoint`: the stream-qualified probe carries
  the stream and `checkpoint` fence in the WHERE as `NOT (col != ?)`, like
  the bare-id probe, so an ordinary job or another stream's row whose raw
  id sorts first inside `checkpoint:<len>:<stream>:<prefix>` can no longer
  hide a real checkpoint. Both ports (R-66, feature hascheckpoint-probe).

### 2.2.0 -- 2026-10-16

- B-6 (R-68): Rust QueueKit logs refusals to stderr as `[QueueKit] <line>`
  (crate-private `refused_log`, std only). Both Filesystem drains name a
  retired refused job file; in both ports the PersistenceKit drain names a
  refused row's job id and reports a retire that matched no row (Swift:
  `RefusedJobLog`, error / fault). Names and ids are escaped by one rule in
  both ports, so a crafted name or id cannot forge a line (feature
  rust-drain-logging).

### 2.1.0 -- 2026-10-16

- R-66: one identifier limit, enforced. `StreamID` and `JobID` are each at
  most 64 UTF-8 bytes (Swift `StreamID.maxUTF8Length` /
  `JobID.maxUTF8Length`, Rust `StreamId::MAX_UTF8_LEN` /
  `JobId::MAX_UTF8_LEN`, Python `STREAM_ID_MAX_UTF8_LENGTH` /
  `JOB_ID_MAX_UTF8_LENGTH`). The Filesystem and PersistenceKit backends
  refuse a longer id, or any § 6 invalid identifier, at `write` and
  `writeBatch` with `invalidIdentifier` before any storage change, a batch
  checked whole. `acquireDrainLease` / `acquire_drain_lease` refuse such a
  stream with the error instead of returning nil. Sized so the claim name
  fits NAME_MAX at the widest HLC (43 characters): at most 206 bytes; the
  lease temp name at most 133. Replaces the measured 152/185 window and the
  unbounded PersistenceKit `stream_id` (I-3, § 6, INTERFACE § 2; feature
  streamid-validation).

### 2.0.2 -- 2026-10-16

- `hasCheckpoint` / `has_checkpoint` read at most one row per key form
  and no payload, as the retained-checkpoints section states (R-66): both
  probes take `limit 1` and project `stream_id` and `status`; the bare-id
  fallback, previously unbounded, carries the stream and `checkpoint`
  fence in the WHERE as `NOT (col != ?)` so SQLite stays on the
  primary-key range. Results are unchanged, both ports (feature
  hascheckpoint-probe).

### 2.0.1 -- 2026-10-16

- R-66, the docs follow the code: SPEC I-3 no longer says InMemory runs
  transaction blocks side by side (each block is isolated; no storage
  backend promises the blocks run one at a time); INTERFACE § 2 drops the
  "≤ 64 chars" `StreamID` claim and states the measured Filesystem limit
  (the claim name must fit NAME_MAX: a stream drains up to 184 minus the
  job id's length, 152 for a generated `JobID`) and that PersistenceKit
  stores `stream_id` unbounded (feature comment-review-1016).

### 2.0.0 -- 2026-10-16

- Breaking for `QueueBackend` conformers: the stream-scoped drain
  `drainAvailable(stream:limit:)` (Rust `drain_available_for_stream`) is a
  required member with no default in both ports. The removed default drained
  every stream and filtered, leaving other streams' jobs claimed (in flight). B-2
  states that a stream-scoped claim leaves every other stream's jobs
  claimable; the backend listings mark the method required (feature
  queuekit-drain-required).

### 1.23.1 -- 2026-10-16

- § B-3 cancellation ruling now covers every Swift `QueueBackend.watch`:
  `FilesystemBackend.watch` and `PersistenceKitBackend.watch` both return
  normally on a CancellationError that arrives while their Task is cancelled.
  The ruling previously named FilesystemBackend only. Rust has no watch
  cancellation contract and is unchanged.
- Version alignment: the SPEC and the INTERFACE both carry 1.23.1.

### 1.23.0 -- 2026-10-16

- § B-3 fail-closed drain: Swift `FilesystemBackend.watch` no longer
  swallows drain, claim and handler errors. The first error ends `watch` with
  that error, on the kqueue, inotify and poll paths. B-3 now names every watch
  path in both ports and states that the error ends `watch`; it no longer
  says the next wake retries, which was false for every backend.
- § B-3 cancellation ruling: a CancellationError that reaches Swift `FilesystemBackend.watch` while its Task is cancelled is a normal return. Every other error propagates, including a CancellationError raised while the Task is not cancelled.
- Version alignment: the SPEC and the INTERFACE both carry 1.23.0.

### 1.22.0 -- 2026-10-16

- § B-3: a watch attaches its wake source (or takes its poll snapshot)
  before its initial drain, in both ports; Swift `watch` returns normally on
  task cancellation on every path; the Rust `watch` has no cancellation
  contract and returns only on a handler or drain error or a closed wake
  channel (feature queuekit-watch-drain).

### 1.21.0 -- 2026-10-14

Synced to the code in all three ports. Earlier entries below repeat or
interleave version numbers because two development lines numbered
independently; they are kept as written, and their date order, not their
number order, is authoritative. This entry supersedes every earlier number.
Changes:
- § 1, § 2, § 3, front matter: QueueKit depends on SubstrateTypes (`HLC`,
  `HLCGenerator`), PersistenceKit and IntellectusLib (telemetry) in both
  ports; the SubstrateLib references were wrong. `relates_to` now names
  `SUBSTRATETYPES_SPEC.md` and `INTELLECTUSLIB_SPEC.md`.
- § 1, § 2, I-9, B-8, front matter: two conforming backends (Filesystem and
  PersistenceKit-backed); InMemory is described as what it is, the
  PersistenceKit backend over in-memory storage, and keeps every guarantee
  the backends carry.
- § 3: in Rust the PersistenceKit dependency is optional, behind the
  `persistencekit` feature.
- § 3: consumer list rewritten per port (Swift: CorpusKit, GeniusLocusKit,
  VaultKit, AriaMcpKit tests, MootIntentKit, the mootx01 application; Rust:
  the mootx01 application, AriaMcpKit, CorpusKit, GeniusLocusKit, NeuronKit)
  and the diagram redrawn. The `dreaming` `DrainLease` is acquired by the
  application's `dream` command, not by AriaMcpKit's dream runner; AriaMcpKit's
  Rust port only reads the lease TTL. The claim that NeuronKit never imports
  QueueKit is withdrawn: NeuronKit's Rust port mounts the signals lane and, on
  SQLite estates only, builds its `DrainLease`, which GeniusLocusKit's
  serial-lane scheduler acquires before each drain. CognitionKit never
  imports QueueKit.
- § 2, § 3, I-10: the references to a § 8 that this specification does not
  have are replaced by the statement they pointed at: distribution is an
  application-layer concern and QueueKit never imports ConvergenceKit.
- § 3: the dreaming-queue design is referred to as the stream-scoped drain
  contract.
- B-3: wake sources corrected. Swift uses inotify with a 200 ms poll
  fallback on Linux; Rust is evented by default (`watch` is a default
  feature) and polls only on setup failure or in a build without `watch`.
- § 6: the depth-accuracy rule is implemented in both ports (Rust
  `report_drain_stats`); the two ports' remaining differences are stated.
- § 7: dated known-divergence note for the Python Filesystem drain, which
  claims with a direct rename and lacks `limit`, reclaim, stream-scoped
  drain and the counts. The contract is unchanged.

### 1.20.4 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.20.3 -- 2026-10-12

Combines the entries of two development lines (one to 1.20.2, the other to 1.20.1). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 1.20.1 -- 2026-10-11

I-3: the PersistenceKit claim returns the rows it reads back by its own session after the guarded flip, not the rows its selection read. The bounded claim (1.17.0) had started returning the selection's rows, which is correct only when the storage serializes whole transactions; InMemoryStorage does not in either port, so concurrent drainers each returned the whole frontier (Rust `concurrent_drainers_no_double_claim`: 1,000 to 1,600 claims of 200 jobs). The read-back restores the robust-under-any-isolation property this section already stated. New deterministic proof in both ports (`forced_overlapping_drainers_partition_the_frontier` / `forcedOverlappingDrainersPartitionTheFrontier`): a storage decorator makes four drainers read the full frontier before any flips it.

### 1.20.0 -- 2026-10-11

B-5 gains `outstandingCount()` / `outstandingCount(stream:)` (Rust: `outstanding_count` / `outstanding_count_for_stream`): pending plus in-flight read as one snapshot, and `awaitDrain` (both overloads, both ports) decides on it. Cause: the latch read the two counts separately, and a drainer taking over the lease reclaimed a dead claimant's jobs between the reads, so the latch released with every job still queued (GeniusLocusKit `EncodeUnqueuedOwedTests`, restart phase).

### 1.19.0 -- 2026-10-08

`withDeferredCheckpoints` / `with_deferred_checkpoints` (INTERFACE 1.15.0): a caller that commits checkpoints at a steady rate can defer the queue file's WAL checkpoints to a bounded log, one checkpoint per bound instead of one per commit; readers are never blocked.

### 1.18.0 -- 2026-10-08

Atomic multi-row commit and prefix read, additive, both ports. `commit(_:stamp:)` / `commit(&[QueueCheckpointWrite], HLC)` applies a list of `QueueCheckpointWrite`s (id, stream, precondition `none` or `payload(Data?)` / `CheckpointPrecondition::None` or `Payload(Option<Vec<u8>>)`, payload or nil to delete) in one serializable transaction: every precondition is checked before any row is touched, a mismatch returns `false` with nothing written, and a duplicate key on an insert rolls the whole transaction back and returns `false`. `payloads(stream:idPrefix:)` / `payloads_with_prefix(&StreamId, &str)` returns every retained checkpoint of a stream whose logical id starts with a prefix, with its id, sorted by id, as one primary-key range per key form. Together they let a caller keep one logical record across many keyed rows (GeniusLocusKit's container-centroid lane rows and their per-source member rows) and change it without a reader seeing half of a change. `payloadsByID` / `payloads_by_id`, the prefix read and `hasCheckpoint` / `has_checkpoint` now select by id alone and fence stream and status on the returned rows: with `stream_id = ? AND status = ?` in the WHERE, SQLite answered the id IN lists and ranges by walking the stream's whole `(stream_id, status)` index range (measured 30 ms per call on a 200,000-row stream, against well under 1 ms by primary key). Results are unchanged.

### 1.17.0 -- 2026-10-08

The claim is bounded. `drainAvailable()` / `drain_available()` and `drainAvailable(stream:)` / `drain_available_for_stream(stream)` take a `limit` and claim at most that many `new` jobs, oldest HLC first; `QueueKit.drain` / `drain_for_stream` pass it through. B-2 and the PersistenceKit single-pass claim (I-3) are amended; the Filesystem backend stops its scan at the limit. Added `QueueClaim.defaultBatchLimit` / `DEFAULT_CLAIM_BATCH_LIMIT` (2,048) for watch loops and pumps that repeat passes. Cause: an unbounded claim took 718,365 jobs in one pass on a 1.2M-drawer import, so nothing became visible for hours and a stopped process lost the whole batch.

### 1.20.2 -- 2026-10-07

C-9: Rust's `-0` rewrite walks its path record and the read value together, each container once, so its time is
linear in the file too (it looked each path up from the root, hashing a long key once per `-0`); gated by a node-count
and a time-ratio test. Rows `ext_replacement_then_lone_surrogate_key` and `ext_lone_surrogate_then_replacement_key`
(REFUSED in every port).

### 1.20.1 -- 2026-10-07

C-9: a lone surrogate in a key stands as U+FFFD for the NFC rule in Python too; each port's Unicode version is stated,
and Python refuses an object it cannot normalise (a key with a code point unassigned in its database beside another
non-ASCII key);
the pre-scans are linear in the file, pinned by a linearity test in every port (Rust kept a path copy per `-0`). Rows
`nfc_lone_surrogate_keys`, `lone_surrogate_and_replacement_keys_one_key`, `nfc_unicode_17_reorder`.

### 1.20.0 -- 2026-10-07

C-9: an extensions number written `-0` reads as the integer 0 in Rust too, as in Swift and Python (ruling RB-1 A; Rust
read -0.0). An object holding two keys equal under Unicode NFC but written differently refuses the file in every port
(ruling RB-2 A; Swift merged them and Rust and Python kept both). The shared fixture gains the ext_minus_zero and nfc
rows.

### 1.16.0 -- 2026-10-07

B-5 gains `liveJobs(stream:)` / `live_jobs`: the pending and claimed jobs of one stream, non-claiming, answered from the stream index. It lets a producer see which items already have a job before it enqueues; the item identity lives in the job payload, so the read decodes the live frontier and is meant once per sweep, not once per enqueue. The reclaim rule is unchanged (`reclaimInFlight(stream:)` only after a successful `DrainLease.tryAcquire`); what changes is when a drain loop calls it, which CORPUSKIT_SPEC states.

### 1.15.0 -- 2026-10-07

B-5 gains the in-flight count reads `inFlightCount()` / `inFlightCount(stream:)` (Rust: `in_flight_count` / `in_flight_count_for_stream`): the size of the `cur` set, whole or per stream, answered without reading job rows. `awaitDrain` polls these counts rather than listing in-flight jobs.

### 1.14.0 -- 2026-10-07

The PersistenceKit backend gains a job-scoped return-to-pending operation, `releaseJobs(_:)` / `release_jobs`: the named `cur` jobs go back to `new` with their claim order intact, `done` rows are never touched, and a repeat call is a no-op. It is the drainer's "not now" reply for work it could not attempt for a transient reason, so such a job is neither lost nor terminal. Unlike `reclaimInFlight` it names its jobs and needs no `DrainLease` proof.

### 1.19.1 -- 2026-10-06

C-9 fixture: an underflowing extensions number of any text length reads 0.0 in Swift too (rows `ext_long_underflow`,
`ext_long_in_range`, placeholder `{ZEROS:N}`). I-6: Swift's encoder writes an integral double as an integer.

### 1.19.0 -- 2026-10-06

C-9: Swift refuses a trailing comma, a byte-order mark and UTF-16 or UTF-32 input, as Rust and Python do, through a
strict pre-scan behind `WireFormat.decoder`; an extensions number written with a fraction or exponent reads as a
Double in Swift too (`1e-400` as 0.0). The known port difference is gone; the shared fixture gains trailing-comma,
byte-order-mark, UTF-16 and fraction-or-exponent rows and the `{BOM}`, `{UTF16LE}`, `{UTF16BE}` placeholders.

### 1.18.1 -- 2026-10-06

C-9: Python reads a file as strict UTF-8, as Rust does (1.18.0 said the non-Swift ports refuse a byte-order mark and UTF-16; Python read them). I-6: Rust `decode_row` reads stored extensions text as Swift `decodeRow` does (first duplicate key, the coding-path bound). Python keeps a number written with a fraction or exponent as text until a field reads it, so an unread exponent past the decimal module's bound no longer refuses a file. Review round 2 (independent review FAIL 1-3, security review findings).

### 1.18.0 -- 2026-10-06

C-8: Rust `decode_job` reads integer fields as Python does (exact, or exactly integral below 2^53 when written with a fraction or exponent, else refused), refuses out-of-range values instead of truncating them, and holds `priority` as i64; the fixture gains a Rust column. C-9 (new): duplicate keys (first wins), NaN and Infinity, integers beyond Int64, lone surrogates and nesting are read or refused alike in all three ports, pinned by the shared `json_forms.tsv`; Python `decode_signal` reads typed fields as Swift does and raises `DecodingFailed`. I-6: extensions nested past a coding path of 100 are refused in all three ports, ending a Swift stack-overflow crash. B-6: a Filesystem drain that retires a refused job file logs one line naming the file (Swift OSLog, Python `logging`); Rust QueueKit has no log sink.

### 1.17.2 -- 2026-10-06

C-8: the integer-field number forms are pinned as "Python reads Swift's value or refuses", not "alike"; 1.17.1 overstated parity. Review round 7.

### 1.17.1 -- 2026-10-06

C-8: Swift and Python read an integer field written as a JSON number alike, pinned by the shared fixture `integer_field_number_forms.tsv`; Rust's refusal of numbers written with a fraction or exponent is recorded as a port divergence. Review round 6.

### 1.17.0 -- 2026-10-06

I-6, § 6 Decode, C-8 (new): the Filesystem job decode refuses a payload that is not base64url with `decodingFailed` in Swift and Rust and `DecodingFailed` in Python, never an empty payload. One written rule in all three ports, pinned by the shared fixture `payload_base64url_cases.tsv`; before it, Swift read through Foundation's lenient `Data(base64Encoded:)` (which accepts "cA=A" and "==") and all three ports read an undecodable payload as empty. Python `decode_job` refuses missing or non-object `extensions`, as Swift and Rust do. The drains already retire a refused file to `done/` (B-6). Forward only.

### 1.16.1 -- 2026-10-06

B-6: the PersistenceKit retire is guarded on the refused row's stored `id` value as read, so a row with an empty or non-text id is retired too, never left to stop the drain (Swift) or loop through a reclaim (Rust).

### 1.16.0 -- 2026-10-06

I-6, B-6, § 6 Decode: a stored job whose extensions do not parse is refused with `decodingFailed` in both ports, never read as an empty map. The PersistenceKit drain retires such a claimed row to `done` / `blocked` in the claim's transaction, so it is never handed out or re-run (Swift `decodeRow`/`decodeClaimed`, Rust `decode_row`/`decode_claimed`). Rust `decode_job` refuses a job file with missing or non-object `extensions`, as Swift `Job.init(from:)` does. Forward only.

### 1.15.0 -- 2026-10-06

I-6: the PersistenceKit backend refuses extension bytes that are not UTF-8 with `QueueError.writeFailed` instead of storing `"{}"` (Swift; Rust has no such path).

### 1.13.0 -- 2026-10-06

`QueueCheckpointStore` gains the keyed batched read `payloadsByID(stream:ids:)` / `payloads_by_id` and the prefix probe `hasCheckpoint(stream:idPrefix:)` / `has_checkpoint`, so a composing kit can fold one batch's worth of checkpoints without reading the whole stream.

### 1.14.1 -- 2026-10-02

I-2 states 1.14.0's pending-frontier read rule in the body: a missing `new/` or `claim/` directory counts zero, any other listing error fails the read (`backendUnavailable`, both ports, both overloads) and `awaitDrain` propagates it. No behaviour change.

### 1.14.0 -- 2026-10-02

Filesystem backend, Swift: a pending-frontier listing error other than a missing directory throws `backendUnavailable` (Rust parity), so a failed `pendingCount` read is never a depth of 0 and never releases `awaitDrain` (§ Telemetry depth accuracy). A job left in `claim/` by a failed publish (B-3) counts as pending until the next mount's reclaim returns it to `new/`, so `awaitDrain` times out with `pending=1` instead of releasing: the fail-closed outcome.

### 1.13.0 -- 2026-10-02

Filesystem backend, both ports: `pendingCount()` / `pending_count()` and `pendingCount(stream:)` / `pending_count_for_stream` count the jobs in `claim/` as well as `new/` (read in that order, so a moving job is counted at least once). A job between the two claim renames of I-3 was in neither frontier, so `awaitDrain` could read the momentary drop as progress, set its low-water mark one job early and time out a draining queue (`await_drain_progress_resets_deadline` failed intermittently, `DrainTimeout { pending: 0, in_flight: 3 }`). Tests: `await_drain_counts_a_job_held_in_claim` / `awaitDrainCountsAJobHeldInClaim`.


### 1.12.0 -- 2026-09-29

Checkpoint row keys are stream-qualified in both ports (`checkpoint:<len>:<stream>:<id>`), bare-id rows stay readable, and a compare-and-swap that loses an insert race returns `false` instead of failing.

### 1.11.0 -- 2026-09-17
`QueueCheckpointStore` gains `delete(id:stream:)` (F6): removes one retained
checkpoint row outright, scoped by the same (job ID, stream, `status ==
checkpoint`) predicate as read/compare-and-swap. GeniusLocusKit's expunge verb
is the first caller: an expunged fact-extraction source drawer's checkpoint
would otherwise be retained forever, since the fact-extraction debt scan
excludes tombstoned drawers and never revisits it. See
[the interface](QUEUEKIT_INTERFACE.md).

### 1.10.0 -- 2026-09-17
Doc only: the `duty-anomaly-sweep` stream joins the per-estate duty streams; its progress rides the checkpoint store on stream `anomaly-sweep-checkpoints` (GeniusLocusKit § DUTY_LIFECYCLE).

### 1.9.0 -- 2026-09-16
Doc only: the stdio dreaming consumer is a `mootx01 dream` run by an operator, a script or the `drain` finisher, not a process forked by stdio lifecycle hooks (GeniusLocusKit § DUTY_LIFECYCLE).

### 1.7.0 -- 2026-09-16

Stream inventory: the five `duty-*` streams carry GeniusLocusKit's row-debt duties and the basis retrain as claimable, resumable jobs.

### 1.5.0 -- 2026-08-17
Filesystem claim protocol hardened (both ports):
the I-3 no-double-claim mechanism is now a two-step rename through a
per-claim-unique `claim/<32hex>-<name>` intermediate, because the previous
single `rename(new→cur)` claim was unsound, POSIX's same-file rule lets a
losing concurrent claimer receive success as a no-op (reproduced
deterministically on external APFS volumes: 105–116 claims of 100 jobs).
`claim/` joins the maildir subdirs; mount-time reclaim sweeps stranded
claim files back to `new/` under their original names. I-2 notes the
transient slot. Wire format, filenames, and public API are unchanged.
### 1.4.3 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.4.2 -- 2026-07-16
Added "Invalid identifier" row to the § 6 error model table: a `StreamID`, `JobID`,
or other caller-supplied identifier containing a path separator, `.`, `..`, or an
ASCII control character is rejected before any storage mutation with `invalidIdentifier`.
This is a behavioral contract that was shipped (both ports) but unspecified.

### 1.4.1 -- 2026-06-25
Corrected the § 3 dreaming-queue note to the recall-driven dreaming contract Decision 7 (the design moved
from a separate dreaming maildir to one per-estate queue with streams). mootx01
shares **one queue per estate**, streamed by `stream_id` (`encode`/`dreaming`/`signals`/`duty-span-encode`/`duty-subject-backfill`/`duty-facts-backfill`/`duty-fact-extraction`/`duty-retrain-basis`/`duty-anomaly-sweep`/
`signals`), each consumer using a **stream-scoped drain** (additive
`drainAvailable(stream:)` capability, lands in the recall-driven dreaming contract Phase 1; the
`(stream_id, status)` index already anticipates it). mootx01 selects the
backend by estate storage class: encrypted SQLite queue DB / Postgres /
InMemory, **never the maildir** for a private estate (plaintext + injectable);
the maildir stays a valid backend for other SDK consumers. Doc only; no
protocol/byte-identity change.

### 1.4.0 -- 2026-06-25
Additive (the recall-driven dreaming contract Phase 0: doc only). Documented a second GeniusLocusKit-owned
consumer in § 3: the **dreaming queue** (recall-driven dreaming v2). Recall
verbs enqueue the co-recalled drawer set; the resident governor or a forked
`mootx01 dream` process drains it and feeds NeuronKit's dreaming decide.
[Superseded by 1.4.1: the separate-maildir framing was corrected to the
one-per-estate-queue / encrypted-backend model.] See NEURONKIT_SPEC § 12.

### 1.3.0 -- 2026-06-25
Additive (T6: drain status): exposed a public `pendingCount` depth probe on the
Interface (passthrough to the existing `QueueBackend.pendingCount`). Read-only; no
new invariant, no protocol/trait change, no effect on byte-identity. Companion to
the public `inFlight` probe so a status reader can observe both frontiers without
claiming or draining.

### 1.2.0 -- 2026-06-23
Single-pass claim and batch completion (O(N²)→O(N) bulk import). The
PersistenceKit backend's `drainAvailable()` now claims in one guarded bulk
update under a per-call batch session and reads the claim back by that session,
instead of one guarded update per job (I-3 amended; no-double-claim preserved).
Added `completeSession(_:status:)` / `complete_session`: a single-pass batch
completion that retires every `cur` job of a session in one update (B-4a),
exposed on the `QueueKit` Interface as `reply(session:status:)`. Both replace the
per-job O(N) predicate scans that made a 40k import O(N²) and pinned one core.
PersistenceKit-backend optimization only; the `QueueBackend` contract,
Filesystem backend, and byte-identity (C-7) are unchanged.

### 1.1.0 -- 2026-06-23
CorpusKit added as a second consumer. The encode/ingest queue relocated from
GeniusLocusKit's `EncodeIntake` into CorpusKit: a `Corpus` now owns a
per-corpus `QueueKit` ingest queue + drain worker pool (the encode pipeline).
Updated the "Consumed by" section and the consumer topology to list both
GeniusLocusKit (standing-signal scheduler) and CorpusKit (ingest queue). No
change to QueueKit's own contract, invariants, or API.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 3.0.0 -- 2026-11-22

- 2026-11-22 — agent-a12046bc63930d04c (no K or R id recorded): comment and doc corrections after the QueueKit file split: the zone guide's file map names the new files and their contents, the Rust module headers say why each over-limit root is kept whole, and the guide's list of code comments the sync contradicts is brought to the code. Comment and documentation lines only; no behaviour change.

## 3.1.0 -- 2026-11-28

- 2026-11-22 — srnvtsptyuvovulnrkqzqsxyztuunsvs (QueueKit, set r295): the completion stamp carries into the next millisecond and a completion whose clock has no successor is refused with a counterExhausted error before anything is written, in Swift, Rust and Python; the interface gains the new error.
- uolluwmpozwrrspmtyprnzlovpzuspqs: QueueKit: newestSubmittedAt(stream:) / newest_submitted_at, a non-claiming read of the newest submittedAt across new/ and cur/ for one stream, on the Filesystem and PersistenceKit backends in Swift and Rust; default body reports backendUnavailable
- vwzvuvpxpzswllxvlryttnytrzkkwxxo: QueueKit docs: newestSubmittedAt docs (Swift, Rust) say a concurrent reclaim can hide a job; SPEC gains the R-295 completion-stamp text (I-8 carry rule, B-4 refusal, Counter exhausted row), Filesystem only.

## 3.1.1 -- 2026-12-14

- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major

## 3.1.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 4.0.0 -- 2026-12-24

- wrwzypptukxutlstosnmrqklouqpkuxt: land wrwzypptukxutlstosnmrqklouqpkuxt (QueueKit)

## 4.0.1 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)
- xpntmkolymvrozkyltzvttqtqnynzlpw: land xpntmkolymvrozkyltzvttqtqnynzlpw (QueueKit)

## 4.0.2 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 4.1.0 -- 2026-12-25

- uklzyyqspkknxvrwmtxsosrsovtxpvwt: land uklzyyqspkknxvrwmtxsosrsovtxpvwt (QueueKit)

## 4.2.0 -- 2026-12-26

- mqtlnxyvkqmorxtnwksmvxqmkspwwkqq: QueueKit: PersistenceKit liveJobs in one read (same order: new then cur, each in claim order); test-group moves and claim-gate tests; release-refusal tests on every backend; INTERFACE states the liveJobs order

## 4.2.1 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
