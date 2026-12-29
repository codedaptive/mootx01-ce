# QueueKit Changelog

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
