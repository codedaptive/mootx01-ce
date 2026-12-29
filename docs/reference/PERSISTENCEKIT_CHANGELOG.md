# PERSISTENCEKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit's root changelog


## 2026-06-28: SECFIX-C-SQLITE-INJECT: SQLite identifier injection + DB file hardening (HIGH + MEDIUM)

**Branch:** `secfix/c-sqlite-inject`

**Security classification:** HIGH (CAND-047) + MEDIUM (CAND-052)

### CAND-047 (HIGH): SQLite SQL-identifier injection on insert/upsert/update (both ports)

**Surface:** `sqlite.rs::SqliteStorage::insert/upsert/update` (Rust) + `SQLiteStorage.insertRow/upsertRow/updateRows` (Swift)

**Finding:** The SQLite backend interpolated caller-supplied column names from
`values.keys()` and `conflict_columns` directly into INSERT, upsert ON CONFLICT,
and UPDATE SET SQL strings without validation. A column name containing `"` or
`;` could escape double-quote delimiters and alter the query
(SQL-identifier injection). The PostgreSQL backend and the `queryProjected` path
were already guarded; the write paths were not.

**Fix:** Both ports, call the EXISTING shared validator (`validate_sql_identifier`
in Rust `error.rs`; `validateSQLIdentifier` in Swift `SQLiteStorage`) on every
caller-supplied column name before any SQL is constructed. This is the same
validator already used by `queryProjected` and the Postgres backend: one seam,
no forked copy. Reject with `StorageError::InvalidIdentifier` / `StorageError.invalidIdentifier`.
11 new Rust regression tests; 10 new Swift regression tests covering all three
write paths and the projected-read regression.

### CAND-052 (MEDIUM): SQLite estate DB file not verified private / symlink-resistant

**Surface:** `sqlite.rs::SqliteStorage::new` (Rust) + `SQLiteConnection.init` (Swift)

**Finding:** The DB file open/create path called `Connection::open`/`sqlite3_open_v2`
without checking for a pre-planted symlink at the DB path. A symlink could
redirect all SQLite writes to an arbitrary file. New DB files were created with
whatever permissions the process umask produced (typically 0644), making them
readable by other OS users.

**Fix:**
- Rust: before `Connection::open`, call `symlink_metadata` (lstat). If the path
  exists and is a symlink, reject with `StorageError::BackendError`. After a
  successful open of a NEW file, set permissions to 0600 (Unix, best-effort).
- Swift: before `sqlite3_open_v2`, query `resourceValues(forKeys: [.isSymbolicLinkKey])`
  (lstat semantics). If the result is a symlink, throw `StorageError.backendError`.
  Apple Data Protection (`.completeUntilFirstUserAuthentication`) is already applied
  post-open and covers the file at rest; the symlink check is an orthogonal guard
  for the redirection attack surface.
3 new Rust regression tests; 2 new Swift regression tests.

**SPEC:** Added SPEC I-21 (identifier validation contract) and I-22 (symlink
refusal + 0600 creation mode) to `PERSISTENCEKIT_SPEC.md` (v1.6.0). Added
`StorageError.invalidIdentifier` to `PERSISTENCEKIT_INTERFACE.md` (v1.6.0).

## 2026-06-28: SECFIX-C-PG-TLS-DOWNGRADE: Rust PostgreSQL TLS no-downgrade fix (HIGH)

**Branch:** `secfix/c-pg-tls-downgrade`

**Security classification:** HIGH, silent TLS downgrade of operator-specified
security boundaries.

### CAND-029 (c-pg-tls-downgrade): No-downgrade guarantee for DSN sslmode

**Surface:** `postgres.rs::Pool::open_connection` + `postgres_tls.rs` (Rust)

**Finding:** `open_connection` called `set_sslmode(conn_str, env_mode_str)`
unconditionally, replacing any existing `sslmode=` in the operator's
connection string. When the env var `ARIA_MCP_POSTGRES_TLS` was absent
(defaulting to `Prefer`), a DSN containing `sslmode=require` was silently
rewritten to `sslmode=prefer`: downgrading a mandatory-TLS boundary to
TLS-optional/plaintext-fallback. The code comment claiming "Never silently
downgrades from Require" described the intended behaviour, not the actual
behaviour.

**Fix:** Replaced `set_sslmode` with `effective_sslmode(conn_str, env_mode)`
in `postgres_tls.rs`. The effective sslmode is `max(env_rank, dsn_rank)` using
a six-level security ranking (`disable < allow < prefer < require < verify-ca <
verify-full`). The env var may raise the security level above the DSN's but
may never lower an operator-specified floor. Connector selection follows the
effective mode (not the raw env mode), closing the secondary case where
`env=Disable` + `DSN sslmode=require` would have produced a plaintext
connection.

Unrecognised DSN sslmode values (future libpq values) are preserved verbatim
and force TLS connector selection: conservative handling.

**Changes:**
- `postgres_tls.rs`: New `SslModeRank` enum (pub, derives Ord for security
  ordering) + `effective_sslmode` (pub fn) + private `dsn_sslmode_str` helper
  + private `set_sslmode_in_str` (renamed from the old `set_sslmode` in
  postgres.rs, now called only when raising the mode).
- `postgres.rs`: `open_connection` replaced three-arm `match tls_mode` with
  a single `effective_sslmode` call. Stale comment claiming "Never silently
  downgrades" replaced with accurate description of the new behaviour.
- `secfix_tests.rs`: 13 new pure-function tests covering the full truth table:
  preserve DSN require, preserve verify-full, raise prefer to require,
  env=Disable yields NoTls only when DSN has no floor, URL/DSN append forms,
  SslModeRank ordering, round-trips, and unrecognised-value handling.

**Parity:** Swift `PostgreSQLPool.swift` parses connection strings structurally
(`parseConnectionString` extracts host/port/user/password/database from the
URL) and never reads a `sslmode=` parameter from the DSN. TLS mode comes
exclusively from the env var via `parseTLSMode(host:)`. The Swift side has no
equivalent downgrade path: **no Swift change needed**.

**Test counts:**
- Rust: 272 (was 259: added 13 pure-function tests in secfix_tests.rs)
- Swift: build complete, no test regressions

---

## 2026-06-28: SECFIX-C-PG-TLS: Rust PostgreSQL TLS transport wired (CAND-029 completion)

**Branch:** `secfix/c-pg-tls`

**Security classification:** MEDIUM, planned hardening completion.

Completes CAND-029 for the Rust port. The Swift side shipped a full TLS
transport in SECFIX-C-PG-DBKEY; the Rust side had the `PostgresTlsMode`
knob but `Pool::open_connection` was fail-closed for `Prefer`/`Require`
pending a C-1 per-crate exception. That exception is now approved.

### CAND-029: Rust PostgreSQL TLS transport (completion)

**Surface:** `postgres.rs::Pool::open_connection` (Rust)

**Fix:** `postgres-native-tls = "0.5"` added to `Cargo.toml` (C-1
exception recorded in `the Rust PostgreSQL TLS approval`).
`Pool::open_connection` now selects the transport via a `match` on
`PostgresTlsMode`:

- `Disable` → `NoTls` (unchanged: plaintext, loopback/Unix-socket only)
- `Prefer` → `MakeTlsConnector` (platform TLS) + `sslmode=prefer` in the
  connection string. Attempts TLS; falls back to plaintext if the server
  declines. Mirrors Swift's `.prefer(NIOSSLContext)`.
- `Require` → `MakeTlsConnector` + `sslmode=require`. TLS mandatory; fails
  closed if the server does not offer TLS. Mirrors Swift's `.require(context)`.

The fail-closed `dep_required_error()` stub has been removed.
`postgres_tls.rs` module doc updated to reflect approved-and-wired status.

**Parity:** Rust `disable`/`prefer`/`require` semantics now match Swift
NIOSSL `disable`/`prefer`/`require` semantics. Default remains `prefer`.

**Tests added/extended:**
- `postgres_tls_mode_env_parsing` (secfix_tests.rs) extended with transport-
  wired assertions: Prefer/Require now return `BackendError` (connection
  refused against 127.0.0.1:9999) rather than `InvalidConfiguration`. This
  proves the transport is compiled in and the fail-closed stub is removed.

**Test counts:**
- Rust: 259 (was 259: same count; test extended, not split)

---

## 2026-06-28: SECFIX-C-PG-DBKEY: Planned security hardening (CAND-052/055, CAND-047, CAND-029)

**Branch:** `secfix/c-pg-dbkey`

**Security classification:** MEDIUM, desktop audit revalidation at HEAD.

Three planned hardening items: db.key creation race, PostgreSQL identifier
injection gap, and PostgreSQL TLS configuration knob. Both ports. Framed as
a planned lockdown of data security surfaces.

### CAND-052/055: db.key atomic creation (F-key)

**Surface:** `encryption.rs::load_or_create_install_key` (Rust). Swift uses
Apple Keychain (`KeychainKeyStore.swift`) which is inherently atomic: no
change needed on the Swift side.

The Rust db.key was written with `std::fs::write` then `chmod 0600` applied
afterward, leaving a race window where the file was world/group-readable for
a brief interval. Additionally, `std::fs::write` follows symlinks, so a
pre-planted symlink at the key path was exploitable.

**Fix:** Replaced the two-step write+chmod with a single atomic
`OpenOptions::new().write(true).create_new(true).mode(0o600).open()` call.
On Unix, `create_new(true)` maps to `O_CREAT | O_EXCL`: the inode is created
with mode 0600 before the directory entry is visible, eliminating the race
window. `O_EXCL` also refuses to follow a symlink at the final path
component, blocking the pre-planted symlink attack.

The creation logic was extracted to `create_key_file_atomic()` for
independent testability.

**Regression tests added:**
- `key_file_permissions_are_0600_at_creation`: verifies mode 0o600 using
  `std::fs::metadata().permissions().mode()` immediately after creation.
- `key_file_creation_refuses_pre_planted_symlink`: plants a dangling symlink
  at the key path and verifies that `ensure_install_key` returns `Err`, with
  the symlink still present afterward.

### CAND-047: PostgreSQL identifier injection gap (F2)

**Surfaces:**
- `postgres.rs::PgRowStore::query_projected` (Rust): missing guard
- `PostgreSQLStores.swift::PostgreSQLRowStore.insert/upsert/update` (Swift)

The SQLite backend and `TxRowStore::query_projected` (Rust) already validate
caller-supplied column names via `validate_sql_identifier` / `validateSQLIdentifier`.
`PgRowStore::query_projected` lacked the equivalent guard and interpolated
unvalidated column names directly into `SELECT "col" FROM "table"`.

The Swift Postgres backend's `insert`, `upsert`, and `update` methods built
`INSERT INTO … (colList)` and `UPDATE … SET col = $n` from `values.keys`
without any identifier check.

**Fix (Rust):** Added `for c in columns { validate_sql_identifier(c)?; }` at
the top of `PgRowStore::query_projected`, mirroring the guard in
`TxRowStore::query_projected`.

**Fix (Swift):** Added `validatePSQLIdentifier(_:)` (private, byte-identical
to SQLite's `validateSQLIdentifier`) to `PostgreSQLRowStore`; called at the
top of `insert`, `upsert`, and `update` for each column key. `conflictColumns`
in `upsert` are also validated.

### CAND-029: PostgreSQL TLS disabled (F3)

**Surfaces:**
- `PostgreSQLPool.swift::parseConnectionString` (Swift): hardcoded `.disable`
- `postgres.rs::Pool::open_connection` (Rust): hardcoded `NoTls`

**Fix (Swift):** Added `parseTLSMode(host:)` and `makeTLSContext()` to
`PostgreSQLPool`. Reads `ARIA_MCP_POSTGRES_TLS` env var; maps `disable` →
`.disable`, `require` → `.require(NIOSSLContext)`, anything else (including
absent) → `.prefer(NIOSSLContext)`. The default is `prefer`: encrypts when
the server agrees, no connection failure on legacy servers. `NIOSSL` is
already a transitive dep (PostgresNIO requires `swift-nio-ssl`); made explicit
in `PersistenceKitPostgreSQL` target deps in `Package.swift`.

**Fix (Rust):** Added `postgres_tls.rs` module with `PostgresTlsMode` enum
and `from_env()` parser. Wired into `Pool::open_connection`. At this point,
`Prefer` and `Require` returned `StorageError::InvalidConfiguration` (fail-
closed placeholder pending C-1 dep approval). The full transport was
completed in stream `secfix/c-pg-tls`: see the entry above.

**Regression tests added:**
- Rust `secfix_tests.rs`: `postgres_tls_mode_env_defaults_to_prefer`,
  `postgres_tls_mode_env_disable`, `postgres_tls_mode_env_require`,
  `postgres_tls_mode_env_prefer_explicit`,
  `postgres_tls_mode_env_unknown_value_defaults_to_prefer` (5 tests),
  `pg_identifier_guard_rejects_double_quote`,
  `pg_identifier_guard_rejects_whitespace`,
  `pg_identifier_guard_accepts_valid_names` (3 tests),
  `key_file_permissions_are_0600_at_creation`,
  `key_file_creation_refuses_pre_planted_symlink` (2 tests).
- Swift `PostgreSQLSecurityTests.swift`: 7 tests covering identifier guard
  and TLS mode env-var contract.

**Test counts after hardening:**
- Swift: 343 (was 336, +7)
- Rust: 263 (was 253, +10)

---

## 2026-06-28: SECFIX-QUEUE-ISOLATION: Per-estate queue isolation

**Branch:** `secfix/queue-isolation`

**Security classification:** HIGH, cross-estate isolation defect.

`EstateConfiguration.queueSibling(filename:)` (Swift) and
`EstateConfiguration::queue_sibling` (Rust) previously derived the queue
sibling file path by replacing only the last path component with the caller's
literal `"queue.sqlite"` filename. For two estates in the same directory
(`<dir>/<uuidA>.sqlite`, `<dir>/<uuidB>.sqlite`), both produced the same
`<dir>/queue.sqlite`: one shared queue. A CorpusKit encode-drain worker for
estate B could claim estate A's encode jobs, enabling cross-estate corpus
disclosure and corruption.

**Fix:** The sibling filename is now derived as `<estate-stem>.<filename>`
(e.g. `<dir>/<uuidA>.sqlite` + `"queue.sqlite"` → `<dir>/<uuidA>.queue.sqlite`).
Same estate across processes = deterministic same path; different estates in the
same directory = different paths. The fix restores strict per-estate queue isolation.

**Scope:**
- `EstateConfiguration.queueSibling(filename:)`: Swift path derivation
- `EstateConfiguration::queue_sibling`: Rust path derivation
- Docstrings updated to describe per-estate isolation, not shared queue semantics

**Tests added:** `twoEstatesInSameDirectoryGetDifferentSiblingPaths`,
`sameEstateSameSiblingPath` (both ports). Updated `sqliteSiblingPathIsInSameDirectory`
and corresponding Rust twin to assert the stem-prefixed filename.

---

## 2026-06-28: SECFIX-WS2-PK: Planned security hardening

**Branch:** `secfix/ws2-pk`

Six planned security hardening items implemented across Swift and Rust ports.
The unifying contract: nothing from an uncommitted/rolled-back transaction is
ever observable, replicated, hashed, or synced; deletes propagate to replicas.

### F1: SQL identifier injection guard

**Surfaces:** `SQLiteBackend.queryRows(columns:)` (Swift), `SqliteRowStore::query_projected` (Rust), `PostgresRowStore::query_projected` (Rust).

Caller-supplied column names are now validated against `[A-Za-z_][A-Za-z0-9_]*`
before being embedded in dynamically-constructed SELECT lists. Names containing
`"`, spaces, semicolons, or other special characters are rejected with
`StorageError.invalidIdentifier(name:)` / `StorageError::InvalidIdentifier`.
Double-quoting a name is insufficient protection because a name containing `"`
can escape the delimiter and alter the query.

New shared utility: `validateSQLIdentifier(_:)` (Swift), `validate_sql_identifier` (Rust, in `error.rs`).

### F2: InMemory transaction row-change notification isolation

**Surface:** `InMemoryStorage.transaction` (Swift + Rust).

Row change events (`TableChange` / `StorageEvent`) are now buffered while a
transaction is in progress and flushed to observers only on COMMIT. A ROLLBACK
discards the pending buffer without delivering any notifications. Prior to this
fix, notifications were dispatched immediately inside the transaction block,
allowing sync engines to observe phantom state for rows that were subsequently
rolled back.

**Swift:** Added `isBufferingNotifications`, `pendingRowNotifications`,
`pendingBlobNotifications` to `InMemoryStateActor`.  
**Rust:** Added `in_transaction`, `pending_row_events`, `pending_blob_events` to
`State` (part of the snapshot so rollback automatically resets them).

### F3: SQLite blob observer isolation

**Surface:** `SQLiteBackend.putBlob` / `deleteBlob` (Swift).

Blob change events (`BlobChange`) are now buffered while a SQLite transaction
is active (`inTransaction == true`) and flushed to the blob observer on COMMIT.
A ROLLBACK discards the pending buffer. Prior to this fix, blob events were
emitted immediately after the SQLite step (before COMMIT) so a ROLLBACK left
blob observers holding phantom-payload notifications.

### F4: InMemory blob observer isolation

**Surface:** `InMemoryBlobStore.put` / `delete` (Rust).

Blob events are buffered in `State.pending_blob_events` during a transaction and
emitted via `blob_hub` on commit; discarded on rollback via snapshot restore.
Swift's InMemory backend gained the same fix under F2 (unified notification
buffering for rows and blobs).

### F5: Blob delete propagation in full snapshot replication

**Surface:** `StorageReplicator.replicateFull` (Swift).

After writing source blobs to the destination, `replicateFull` now enumerates
destination blob keys and deletes any that are absent from the source. Prior to
this fix, the replication was additive-only for blobs: blobs hard-deleted from
the source survived indefinitely in replicas. The delete propagation runs inside
the same serializable transaction as the rest of the replication payload.

### F6: Hash-on-write correctness for update and upsert

**Surfaces:** `HashingRowStore.update` / `upsert` (Swift + Rust).

`update` and `upsert` on the update path now pre-read the current row, merge
incoming values over the current state, and compute the `content_hash` from the
full merged row. Prior to this fix, both operations hashed only the partial
SET-column dict / incoming values dict, omitting unchanged columns and producing
a hash that diverged from the actual committed row state.

The `content_hash` column itself is stripped before the hash function is called
(consistent with the INSERT path, which computes the hash before writing
`content_hash` into the row). This ensures the hash provider always receives
the same column set regardless of whether the write is an insert or an update.

**New helper:** `augmentWithHashForKnownKey` (Swift), `augment_with_hash_for_known_key` (Rust).

---

### Regression tests added

| Finding | Swift test file | Rust test file |
|---|---|---|
| F1 | `PersistenceKitSQLiteTests/SecurityHardeningTests.swift` | `tests/secfix_tests.rs` |
| F2 | `PersistenceKitInMemoryTests/SecurityHardeningTests.swift` | `tests/secfix_tests.rs` |
| F3 | `PersistenceKitSQLiteTests/SecurityHardeningTests.swift` |(Rust SQLite observer is NoOp) |
| F4 | `PersistenceKitInMemoryTests/SecurityHardeningTests.swift` | `tests/secfix_tests.rs` |
| F5 | `PersistenceKitReplicationTests/SecurityHardeningTests.swift` |(Rust replication not yet ported) |
| F6 | `PersistenceKitInMemoryTests/HashingRowStoreF6Tests.swift` | `tests/secfix_tests.rs` |

**Test counts after hardening:** Swift: 332 (was 312, +20). Rust: 249 (was 237, +12).

## Earlier entries from the kit changelog

- 2026-10-16 — sqlcipher-lib (R-43): SQLCipher moved to packages/libs/SQLCipher and every consumer repointed to it.
- 2026-10-16 — multi-estate-mount: ResidentMemoryLedger, one process-wide memory cap shared by every store in both ports.
- 2026-10-17 — test-tempdir-cleanup: every PersistenceKit test removes what it makes, pass or fail, in both ports.
- 2026-10-17 — pg-timestamp-exact: Swift PostgreSQL timestamps read back bit-identical to the ISO8601 codec, with wide-range round-trip tests in both ports.
- 2026-10-17 — install-key-custody push 1 step 1: the file decides the SQLite open in both ports, with a backup-taking key helper beside the old one.
- 2026-10-17 — multi-estate-mount part 2: EstateConfiguration.residentIndexBudget removed in both ports, one shared ledger cap only.
- 2026-10-17 — pg-timestamp-range: out-of-range and infinite PostgreSQL timestamps are refused in both ports with one typed error naming the column and value.
- 2026-10-17 — install-key-custody step 3: the two-argument apply_install_encryption_to_conn removed after mootx01 switched.
- 2026-10-17 — queue-sibling-residency: Swift queueSibling passes the residency hint on as Rust does.
- 2026-10-17 — pg-url-redact: Swift PostgreSQL connection-string errors no longer include the URL, and credentials are percent-decoded.
- 2026-10-17 — estate-review-defects step 2: the Rust estate swap reports every plaintext file it leaves behind through EstateEncryption's reporting swap.
- 2026-10-17 — like-underscore-parity step 1: one LIKE rule on every backend with an escape character, and a Rust LikePattern beside Like.
- 2026-10-17 — pg-url-redact-tail: a refused PostgreSQL connection string is one error kind in both ports, and test-support errors carry no URL.
- 2026-10-17 — like-underscore-parity step 3: Rust StoragePredicate::Like removed, LikePattern is the one LIKE predicate.
- 2026-10-17 — comment-trim: comments in both ports describe the code now (21,769 to 20,871 comment lines, comment-only).
- 2026-10-17 — literal-ids and sqlcipher-disable-warning: test names and error texts carry no mission IDs in both ports, and SQLCipher's warning suppression survives publish.
- 2026-10-17 — quote-scalar-doubling: Swift SQL quoting doubles quotes by Unicode scalar, so a quote plus a combining mark cannot break a literal or identifier.
- 2026-10-17 — shard-keyhex: whole-file key validated before it enters SQL in both ports; a bad key is refused, never attached or opened as plaintext (SPEC/INTERFACE 7.2.0)
- 2026-10-18 — table-name-i21 step 1: SQLQuoting (Swift) and sql_quoting (Rust) are public, one quoter per port, doubling by scalar; 11 string-literal and 10 identifier vectors identical across ports (SPEC/INTERFACE 7.3.0)
- 2026-10-18 — pg-estate-reopen step-3 support: Swift public audit-layout ladder and archive-move helper for old pk_<id> schemas in both ports (SPEC/INTERFACE 7.4.0); hlc_packed Swift-layout wording fixed
- 2026-10-18 — clippy-clean: PersistenceKit Rust passes make clippy-one (exit 0); approx_constant errors in postgres_dataset_store.rs fixed (3.14 to 3.5) and mechanical warnings fixed, no allow attributes, no public API change; 7 public-surface warnings held
- 2026-10-18 — table-name-i21 step 2 (R-85) and R-81 step 1: one public identifier validator per port (Swift validateSQLIdentifier, Rust validate_sql_identifier); registration checks every declared table, column and index name before any SQL runs on SQLite, PostgreSQL and InMemory, and row sites re-validate table and column names; every declared name quoted through SQLQuoting.identifier / quote_identifier; validateDatasetColumnIdentifier / validate_dataset_column_identifier retained as a call to the seam and removed in step 3 (a later MAJOR 8.0.0), so AriaMcpKit need not act now (SPEC/INTERFACE 7.6.0)
- 2026-10-18 — table-name-i21 step 2 (R-85, R-81 step 1): one identifier validator seam per port; table, column and index names validated at registration (SQLite, PostgreSQL, InMemory) and quoted in all DDL through the quoter; the old dataset-column validator stays beside the new seam until step 3; SPEC/INTERFACE 7.6.0, AGENTS v0.26
- 2026-10-18 — install-key-custody B (R-78): Swift createFirstKey(inDirectory:) and loadOrCreateKey(inDirectory:) and Rust ensure_install_key refuse to mint a key over an encrypted estate using the published EstateEncryption scan; old no-directory Swift forms kept until the GeniusLocusKit/estate-surgery switch (R-81); SPEC/INTERFACE 7.7.0, AGENTS v0.27
- 2026-10-18 — preencryption-orphan-guard (R-93): every PersistenceKit SQLite entry point that would open, create or attach an estate or shard file refuses an absent path beside its `.pre-encryption` aside, with the EstateEncryption guard's text, before anything is written; Swift reopen paths included; vectors V1 to V11 in both ports; SPEC/INTERFACE 7.8.0, AGENTS v0.28
- 2026-10-18 — preencryption-orphan-guard: SQLite create paths in both ports run the published R-93 pre-encryption orphan scan first (7.8.0)
- 2026-10-18 — preencryption-orphan-guard-reexport: Rust re-exports the R-93 pre-encryption orphan guard as persistence_kit::encryption::check_pre_encryption_orphan, so apps need no direct estate-encryption dependency; no Swift change (INTERFACE 7.8.1)
- 2026-10-18 — preencryption-orphan-guard K-6: Rust re-exports check_pre_encryption_orphan as persistence_kit::encryption::check_pre_encryption_orphan (7.8.1)
- 2026-10-18 — rust-sqlcipher-parity (R-100/R-101): the Rust port links the vendored SQLCipher 4.16.0 / SQLite 3.53.1 through the first-party `sqlcipher` crate instead of rusqlite's bundled 4.5.3; Rust SQLITE_MAX_LENGTH rises to 2,147,483,645, matching Swift; the version test `tests/sqlcipher_engine_version_tests.rs`; SPEC/INTERFACE 7.9.0, AGENTS v0.29
- 2026-10-19 — table-name-i21 step 3 (R-81 step 3): Swift validateDatasetColumnIdentifier and Rust validate_dataset_column_identifier removed; the dataset store checks its column names through the one seam, validateSQLIdentifier / validate_sql_identifier; no consumer action (every caller migrated in table-name-i21, AriaMcpKit included); SPEC/INTERFACE 8.0.0 (MAJOR), AGENTS v0.31
- 2026-10-19 — preencryption-orphan-zero-length (R-123): the R-93 pre-encryption orphan guard refuses a zero-length regular canonical file beside its `.pre-encryption` aside as it refuses an absent one, in both ports; Rust decide_file_key runs it on the Empty and Ciphertext arms; vectors Swift V1 to V19, Rust V1 to V8 and V11 to V18; SPEC/INTERFACE 8.1.0 (MINOR), AGENTS v0.32
- 2026-10-19 — ee-path-citations: PersistenceKit SPEC/INTERFACE 8.1.1 cite rulings by number (R-136); the KeychainKeyStore doc comment names no EE-only tool path (R-137).
- 2026-10-19 — preencryption-orphan-guard finding 1: Swift SQLiteStorage runs the R-93 guard in its ciphertext arm after R-55, so a zero-length estate with a -wal sibling beside its aside is refused with the guard text in both ports (Swift error case for this input: backendError, was backendUnavailable).
- 2026-10-21 — pk-sqlcipher-doc-facts: PersistenceKit SPEC/INTERFACE 8.1.4 (OpenSSL 3 libcrypto version encoding corrected, 0x30600030 is 3.6.3; pair level, K-190/K-191); SQLCipher AGENTS v0.5 states VaultKit and the CorpusKit and LocusKit dev-deps take the sqlcipher feature (K-158).
- 2026-10-22 — install-key-repair (R-34, R-79, R-200): the Rust port re-exports EstateEncryption's `repair_install_key` and `InstallKeyRepair` unmapped; Swift unchanged (its repair call is fenced behind `MOOTX01_HARNESS_KEYFILE`, ruling R-211; ESTATEENCRYPTION_SPEC K-8, H-1, H-2); SPEC/INTERFACE 8.2.0 (MINOR), AGENTS v0.35.
- 2026-10-21 — pk-timing-flakes (first push; second push 2026-10-22): both ports' arrival-order tests are sleep-free and wait on the gate's queue depth. The Swift transaction-gate and changed-columns tests order by latches, the internal gateWaiterCount seam and awaited registry subscriptions instead of sleeps, and the upsert-update test no longer reads the seed insert as its update. Swift waitingWritesRunInArrivalOrder waits on the internal waitingWriteCount (SQLite) and waiterCount (InMemory) seams; Rust waiting_writes_run_in_arrival_order waits on gate_waiter_count, a test-support seam absent from a default build. writerCostGate's bound is 500 ms, measured from the writer and per-call costs; the Swift Latch and Signal waits have 30 s deadlines that record an Issue, and holders open their latch before rethrowing. No public surface change in a default build.
- 2026-10-22 — k159-dataset-timestamps (R-212): Swift `ISO8601.wholeSecondString(epochMilliseconds:)` is the whole-second twin of Rust `format_iso8601_whole_seconds`; the shared fixture `timestamp_whole_seconds.tsv` (21 rows) pins both ports; SPEC/INTERFACE 8.3.0 (MINOR), AGENTS v0.36.
- 2026-10-22 — install-key-repair item 5 (R-237): the `rust/src/encryption.rs` and `encryption_pending_tests.rs` comments say the re-exported repair replaces a wrong-length key file and refuses an unreadable one (they said "unusable"); SPEC and INTERFACE say the Rust `repair_install_key` re-export refuses a regular `db.key` it cannot read (`InstallKeyUnavailable` at the key path, nothing written) and replaces only a wrong-length one; docs only, SPEC/INTERFACE 8.4.0 (MINOR), AGENTS v0.38.
- 2026-10-22 — pk-codec-doc-users (K-329): the Swift ISO8601 and Rust timestamp codec comments and SPEC I-3 name GeniusLocusKit's preference-table updated_at stamps as a codec user (whole-second form, audit HLC on the same clamped millisecond); comments and docs only, SPEC/INTERFACE 8.4.1 (PATCH), AGENTS v0.39.
- 2026-10-22 — pk-pragma-key-flake (K-294): a keyed-open failure reads `PRAGMA key failed: <message>; rc=<n> extended=<n>` in both ports (the Rust "sqlite key:" and "shard key:" prefixes are gone; no key material is in it); the Swift failed `sqlite3_open_v2` no longer closes its handle a second time in `deinit`. The cause of the one-off failure is not fixed: SQLCipher first-use initialisation is the likeliest and lives in the vendored library. No public surface change; SPEC/INTERFACE unchanged.
- 2026-10-22 — observe-subscribe-first (K-258): a Swift SQLite `observe` or `observeBlobs` subscription is recorded before the call returns, so a change committed straight after subscribing is delivered; Rust already subscribed first; SPEC/INTERFACE 8.5.0 (MINOR), AGENTS v0.40. The IncrementalReplication twins `sessionNeverAccumulatesChangeCommittedBeforeStartOnSQLite` and `sessionNeverAccumulatesChangeCommittedBeforeStartWithoutFlushOnSQLite` (Rust `session_never_accumulates_change_committed_before_start_on_sqlite` and `session_never_accumulates_change_committed_before_start_without_flush_on_sqlite`, rust/src/incremental_replication.rs) pin the reverse race: a change committed before `start` is never accumulated. K-296 renamed Swift `ownerFailingBatchInsideCommittingBlock` to `ownerFailingBatchInsideCommittingBracket` to match Rust `owner_failing_batch_inside_committing_bracket`.
- 2026-10-22 — pk-observer-lossless: every PersistenceKit observer stream (row, blob, dirty-chain; every backend; both ports) delivers every change; Swift streams unbounded; SPEC/INTERFACE 8.6.0 (R-256 item 1, K-356)
- 2026-10-23 — keyed-open-cipher-check (K-333): every keyed open, reopen, shard attach and raw-helper key runs EstateEncryption's cipher check (`PRAGMA <schema>.cipher_status` must return `1`) right after the key and before any write, so a key that did not take effect is refused rather than written as plaintext; a refused attach detaches its shard or alias, and a refused reopen closes its connection; SPEC/INTERFACE 8.8.0 (MINOR), AGENTS v0.43.
- 2026-10-22 — pk-cache-invalidator-order (items 1-5): Swift `CacheInvalidator.init` subscribes every listed table before it returns, so a change committed after `init` returns reaches the invalidation; SPEC B-14 and B-11, SPEC/INTERFACE 8.7.0 (MINOR), no consumer action
- 2026-10-23 — pk-cache-invalidator-order (items 6-9): caching backends in both ports start a `CacheInvalidator` (Swift) or `CacheInvalidatorRunner` (Rust) over the registry's all-tables subscription, live before the storage's initializer returns and stopped on close; Rust keeps one cache per storage with uncached transaction row stores and a generation guard on admit; SPEC B-14 and B-2a, SPEC/INTERFACE 8.9.0 (MINOR); Swift PostgreSQL waits on pk-observer-port-parity
- 2026-10-23 — cipher-check-followups (K-392, K-393): the keyed-open cipher-check tests pair across ports by shared vector id V1-V9, with V9 new in both ports pinning the failed-status-query refusal text; SPEC B-12 citations re-pointed from "The key form" to "The cipher check"; SPEC/INTERFACE 8.9.1 (PATCH), AGENTS v0.45.
- 2026-10-23 — pk-invalidator-followups (K-396, K-397, F-5 to F-8): the Rust cache invalidator runner blocks on its channel instead of polling, so an idle runner makes no wake-ups; the eviction generation counts invalidations only in both ports; merge_shard and mergeShard evict the storage's own cache on every path and emit no TableChange; Rust r14 foreign-write tests renamed to pair with Swift; SPEC/INTERFACE 8.10.0 (MINOR), AGENTS v0.46.
- 2026-10-23 — pk-invalidator-followups-2 (K-415): Rust twin `failing_merge_leaves_cache_agreeing_with_store_sqlite` of the Swift failing-merge cache rollback control, closing the test-parity gap; a control (green with the eviction guard removed); test only, no SPEC/INTERFACE change, AGENTS v0.46.1.
- 2026-10-23 — pk-observer-sqlite-blobs (K-354 (a)(i), K-355): Rust SQLite delivers blob put and delete changes through a live `observe_blobs` subscription, on the same contract as Swift SQLite and as rows (subscribe-first, unbounded, after COMMIT inside a transaction, dropped on rollback); SPEC B-11 and § 5 and INTERFACE `StorageObserver` updated, SPEC/INTERFACE 8.11.0 (MINOR), AGENTS v0.47
- 2026-10-23 — changelog-k400 (K-400, R-247): PersistenceKit and LocusKit changelog rows drop R-207 from their ids, per R-247 item 5.
- 2026-10-23 — pk-migrate-evict (K-414, K-427, K-435): PersistenceKit schema evolution evicts the row-store cache in both ports; SQLite readers take column metadata after the first step; SPEC/INTERFACE 8.12.0.
- 2026-10-23 — sqlite-open-routing-step1 (R-261, K-422): PersistenceKit re-exports the init-once SQLite open and routes all SQLite opens through it, both ports; SPEC/INTERFACE 8.13.0.
- 2026-10-23 — pk-inmemory-addcolumn-defaults (K-421): an InMemory migration's addColumn now backfills existing rows as SQLite does in both ports, writing a NOT NULL column's Bool, Int, Bitmap, Float, Text, Uuid or Hlc default into every row and refusing a NOT NULL column with no usable default on a populated table with MigrationFailed (PERSISTENCEKIT_SPEC and PERSISTENCEKIT_INTERFACE 8.14.0).
- 2026-10-24 — test-migration-PersistenceKit (no K or R ids): PersistenceKit's 63 Rust integration-test programs are now one. Its one environment-mutating test re-runs itself in a child process, and the telemetry tests share one lock. The DDL wait test first sees the waiting call queued on the gate, so its window shrinks from 500 to 50 ms, and a Swift replication wait polls instead of sleeping. No test is over 5 seconds; no behaviour, SPEC or INTERFACE change.
- 2026-10-24 — pk-observer-pg-parity (R-259, K-354, K-428, K-479, K-480): PersistenceKit PostgreSQL observer registry in both ports with commit-time delivery and per-row update/delete keys; update/delete on tables with no key column succeed; SPEC/INTERFACE 8.15.1.
- 2026-10-24 — pk-migrate-evict-2 (K-414, K-427, K-435, K-447, K-483): A schema migration or open now clears PersistenceKit's row cache whether it succeeds or fails, on SQLite, PostgreSQL and in-memory storage, in both ports, so reads after an ADD or DROP COLUMN return the new row shape; the Rust SQLite backend also refreshes its column types when a kit re-declares its own table. PERSISTENCEKIT SPEC and INTERFACE 8.12.0.
- 2026-10-24 — pk-replay-ladder-declarations (K-496): After an estate's schema ladder is replayed as a repair, PersistenceKit's Rust SQLite backend now refreshes the table layouts it serves to typed reads and inventory snapshots, as the Swift backend already did, so a column the replay dropped or added is reflected at once. No public API change.
- 2026-10-24 — pk-rename-ownership (K-498, S-23): renaming a schema kit on SQLite now carries its registered table declarations to the new kit id in both ports, so a later migration under the new id owns and updates them; a rolled-back rename puts them back. PersistenceKit SPEC and INTERFACE 8.16.0.
- 2026-10-24 — pk-observer-pg-parity-3 (K-536, K-557, K-558, K-481; S-45, S-55): A PersistenceKit table with no declared primary key now reports update and delete changes keyed by its `row_id` column on SQLite and PostgreSQL in both ports; a table without that column writes normally and reports no change. The remaining key differences (InMemory, and insert keys) are labelled as known divergences pending pk-row-key-parity. PERSISTENCEKIT SPEC/INTERFACE 8.16.2.
- 2026-10-24 — pk-observer-pg-parity-4 (K-557, K-558, K-481): PersistenceKit B-11 open differences carry known-divergence labels; SPEC/INTERFACE 8.16.2.
- 2026-10-24 — pk-migrate-rollback-declarations (K-549, S-50): On SQLite, in both ports, rolling back a transaction that ran a schema migration now also restores the table definitions and ownership the migration changed, so the in-memory view of the tables matches the database again. PERSISTENCEKIT SPEC/INTERFACE 8.16.3.
- 2026-10-24 — pk-row-key-parity (K-557, K-558, K-589, K-590, K-591, K-592, K-593; S-55, S-71): a row in a table with no declared key now carries one change key, its `row_id`, on insert, upsert, update and delete, on SQLite, PostgreSQL and InMemory in both ports, so an observer can follow one row by one key. Composite-key inserts on Rust SQLite and on PostgreSQL take their key from the first key column as Swift SQLite does. A SQLite update of rows that share a `row_id` reports each row. The four cases still open are labelled as known divergences. PERSISTENCEKIT SPEC and INTERFACE 8.16.4.
- 2026-10-24 — pk-dqs-off (K-535, K-568, K-595; S-44, S-59): every SQLite connection PersistenceKit opens now turns off SQLite's habit of reading an unknown double-quoted name as text. A read or index that names a column the table lacks now fails with a storage error, as it does on PostgreSQL, instead of returning the column's name as its value. An update or delete whose key lookup fails now fails rather than silently reporting no change. The Rust port also adds and fills the missing timestamp columns of an older audit table when it opens. The SPEC also records that a failed or refused migrate leaves the declarations it registered (a known divergence). PERSISTENCEKIT SPEC and INTERFACE 8.17.0.
- 2026-10-24 — pk-init-refusal-typed (K-463; R-272): when SQLite fails to initialise in a process, every PersistenceKit open in both ports now reports a dedicated `sqliteInitializeFailed` storage error with EstateEncryption's fixed message, instead of a generic backend error. The Rust `sqlite_open_v2` entry point now returns PersistenceKit's own error type, a breaking change for code that matches every storage error case. PERSISTENCEKIT SPEC and INTERFACE 9.0.0.
- 2026-10-24 — pk-migrate-failure-declarations (S-59, K-568, K-569; with -2: S-88, S-89, K-629, K-630, K-631): A storage migration that is refused or fails now leaves the table declarations it found, removes a table its failed first step created, and keeps the layout of every step that did commit, the same on SQLite, PostgreSQL and in-memory storage in both ports. PERSISTENCEKIT SPEC/INTERFACE 9.0.1 and 9.0.3.
- 2026-10-24 — pk-row-key-rules (S-71, S-76, K-589, K-590, K-591, K-557, K-592, K-593; K-638, K-639, K-640 open): PersistenceKit's change notifications now name rows the same way on SQLite, PostgreSQL and in-memory storage in both ports, as the specification already stated. An update reports the row's new key, a composite key uses its first column, and an upsert or update of a row with no usable key reports no change. Three remaining differences are labelled. PERSISTENCEKIT SPEC/INTERFACE 9.0.2.
- 2026-10-24 — pk-migrate-failure-declarations-2 (K-629, K-630, K-631, S-88, S-89): PersistenceKit SQL backends create declared tables in the first pending hop and register each committed hop; PostgreSQL migrate-failure twins proven on a server; SPEC/INTERFACE 9.0.3.
- 2026-10-25 — pk-hlc-index-repair (S-72, S-97): PersistenceKit gains an explicit repair for SQLite audit logs whose time-ordering index or HLC time columns were damaged under the old quoting behaviour; it refuses corrupt stored values, does nothing on a healthy estate, and never runs on an ordinary open. `mootx01 upgrade` will call it. PERSISTENCEKIT_SPEC and PERSISTENCEKIT_INTERFACE 9.1.1.
- 2026-10-25 — pk-test-open-routing (K-650): a PersistenceKit Rust test that inspects a reopened estate now opens it read-only through the encryption-aware SQLite entry point instead of opening SQLite directly; tests only.
- 2026-10-25 — pk-prune-owner-parity (S-91; K-641, K-642, K-643): PersistenceKit's Rust port now matches Swift when a migration drops tables: it removes only its own kit's tables from the registry and keeps a table the same migration declares again, and a first PostgreSQL open records the target schema's version and indexes. PERSISTENCEKIT SPEC and INTERFACE 9.1.2.
- 2026-10-25 — pk-prune-followups (K-674, K-673, K-676): The Rust SQLite backend now forgets a table a kit dropped when it replays that kit's migrations, as Swift already did, and the PersistenceKit documents label cross-kit drops and PostgreSQL registration correctly. PersistenceKit SPEC and INTERFACE 9.1.3.
- 2026-10-26 — pk-historical-fixtures-shared: PersistenceKit's historical audit-table test databases are now generated once from one SQL source with recorded checksums, and the Swift and Rust audit-chronology and double-quoted-strings tests open the same files; test-only.
- 2026-10-27 — machinery-sweep-PersistenceKit (R-81, R-2): The PersistenceKit specification and interface history no longer attribute corrections, findings and decisions to team roles, reviews or people; ids, dates and behaviour are unchanged. PersistenceKit SPEC and INTERFACE 9.1.4.
- 2026-10-28 — pk-pg-swift-projection (S-170, S-171): PersistenceKit's Swift PostgreSQL store reads only the requested columns, so a damaged value in a column the caller did not ask for no longer fails or skips the read; the caching and hashing stores pass the column list through in both ports, and an empty column list reads the whole row on every backend. PersistenceKit SPEC and INTERFACE 9.2.0.
- 2026-10-28 — pk-inmemory-delete-scan: PersistenceKit's in-memory store answers deletes by primary key from an index of its own instead of checking every row; results are unchanged. PersistenceKit SPEC and INTERFACE 9.2.1.
- 2026-10-28 — pk-table-exists-s197 (S-197): Storage gains a call that reports whether a table is present in the database, on SQLite, PostgreSQL and in-memory storage in both ports, and every backend can now register an existing schema without changing the database (PersistenceKit SPEC and INTERFACE 9.3.0).
- 2026-10-28 — pk-ledger-absent-s195 (S-195): PersistenceKit can now tell a brand-new database with no schema ledger apart from one whose ledger has no entry for a kit, on every backend in both ports, and a damaged or unreadable ledger is reported as an error instead of reading as version 0 (PERSISTENCEKIT SPEC and INTERFACE 9.4.1).
- 2026-10-29 — pk-export-key-path-occupied: PersistenceKit's Rust port makes public the check its SQLite open uses to see whether an install key sits beside an estate, so a caller can ask before opening; Swift keeps its keys in the Keychain and has no twin (PERSISTENCEKIT SPEC and INTERFACE 9.5.0).
- 2026-10-29 — pk-inmemory-declared-indexes (S-168): PersistenceKit's in-memory store now uses its declared indexes to find rows faster, with the same results, and the PostgreSQL tests in both ports fail on a missing server only when a live server is required (PERSISTENCEKIT SPEC and INTERFACE 9.6.1).
- 2026-10-25 — pk-observe-subscribe-first (K-258): Swift SQLite observe subscriptions are live before the call returns; PersistenceKit SPEC/INTERFACE 8.5.0.


## Earlier entries, moved from PERSISTENCEKIT_INTERFACE.md on 2026-11-11

### 11.4.1 -- 2026-11-10

pk-pg-text-range-bytes-docs (orc)

### 11.4.0 -- 2026-11-08

Addition, MINOR (VERSIONING.md § 3.3; pk-pg-text-order-bytes, S-432 item 5). In both ports, PostgreSQL RowStore `query` ORDER BY on a declared or generated text column uses `COLLATE "C"` for stored-byte order, independent of database collation. In a UTF8 database, plaintext text order matches InMemory and SQLite. Mode 2 protected columns order by stored ciphertext. Tables without a declaration and columns absent from the declaration use database collation; non-text columns are unchanged. A default-collation index does not serve this ORDER BY; the planner may sort instead, with no index change. Twin tests: `liveTextOrderByIsByteOrderUnderAnICULocale` / `live_text_order_by_is_byte_order_under_an_icu_locale` and `liveNonTextOrderByRunsUnderAnICULocale` / `live_non_text_order_by_runs_under_an_icu_locale`. No signature, type, protocol or schema change; no migration. Consumer action: none; a PostgreSQL estate created with a non-C collation now returns text ORDER BY in byte order. PERSISTENCEKIT_SPEC is also 11.4.0.

### 11.3.2 -- 2026-11-07

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3). Corrects Rust PostgreSQL test CREATE and cleanup connection pooling and retry. Test-support lifecycle only; public signatures, production behaviour and schema unchanged. PERSISTENCEKIT_SPEC is also 11.3.2.

### 11.3.1 -- 2026-11-06

The backend-conformance run in each port reuses one PostgreSQL database, resetting non-system schemas other than `public` before each factory call; § 5 describes that test isolation.

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3). Rust PostgreSQL test guards queue cleanup without waiting on one process-wide pool with up to 32 concurrent DROPs, each on its own admin connection. Names carry the process pid; first create queues a dead-pid sweep covering both ports' pid-qualified names. A nonblocking session advisory lock spans its queued DROPs to prevent duplicate sweeps across processes. As in Swift, a pid counts as dead only when `kill(pid, 0)` fails with `ESRCH`, so live and unqueryable pids keep their databases; names without a pid are untouched. Cleanup unfinished at process exit is left for a later process's sweep, which queues a best-effort DROP only for a confirmed-dead pid. DROP and sweep diagnostics include debug-form underlying causes. Test-support lifecycle only; public signatures, production behaviour and schema unchanged. PERSISTENCEKIT_SPEC is also 11.3.1.

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3). Swift PostgreSQL test cleanup runs up to 32 concurrent DROPs on one process-wide background dropper so they share forced checkpoints. Cleanup unfinished at process exit is left for a later process's first-create sweep, which queues a best-effort DROP only once the pid is confirmed dead (`kill(pid, 0)` fails with `ESRCH`); each admin connection closes on every path. Direct `drop` remains awaited. Rust queues its cleanup the same way (paragraph above); its test database names carry 32 hex digits. Test-support lifecycle only; public signatures, production behaviour and schema unchanged. PERSISTENCEKIT_SPEC is also 11.3.1.

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3; S-382 item 3). § 1 and § 5 no longer say a later process's sweep removes unfinished drops: a later first-use sweep queues a best-effort DROP only for a database whose pid is confirmed dead, and leaves live pids, unqueryable pids, this process and names without a pid alone. § 5 states Rust's pid probe as Swift's rule, `kill(pid, 0)` failing with `ESRCH`. The backend entry points in § 2 and § 4 record Rust's twins of Swift's read-only open and load-or-create-key refusal tests (`read_only_open_is_refused_after_a_failed_initialisation`, `load_or_create_key_preserves_sqlite_initialisation_refusal`); the § 7 `SQLiteOpen.sqliteOpenV2` row records the read-only twin. The production-exclusion reading identifies the Rust storage-open refusal twin as a routing test, not a forward test. The backend entries keep the connection reopen and geometry reopen refusal tests Swift-only, because Rust has neither path. The custody first-key refusal test has no twin, because Rust's `create_install_key` returns `MigrationError`, not `StorageError`. § 1's `InMemoryDatabaseKeyStore` paragraph states the SecItem matching its items follow: a query naming an access group matches only that group's item. A query naming none matches an item under any group, as `SecItemCopyMatching` does; where several match, the store returns the default-group item first, otherwise the lexically first named group, a fixed order the Keychain itself does not promise. A delete naming no group removes the item under every group, as `SecItemDelete` does. This changes the matching of a public type in the DEBUG-only `PersistenceKitSQLiteTestSupport` product, which previously matched only the exact access group; no production signature, schema or production dependency change, and production `KeychainKeyStore` is unchanged. Consumer action: none in this repository; a test that stores an item under a named group and queries or deletes without one now finds or removes that item. PERSISTENCEKIT_SPEC is also 11.3.1.

### 11.3.0 -- 2026-11-06

Addition, MINOR (R-326, S-350, S-377). Swift adds `DatabaseKeyStore` and the DEBUG-only `InMemoryDatabaseKeyStore` test support, with production Keychain behaviour and error text unchanged. Rust has no Keychain store. PERSISTENCEKIT_SPEC is also 11.3.0.

### 11.2.0 -- 2026-11-05

Addition, MINOR (R-259 item 4, S-168, S-84; K-774; VERSIONING.md §§ 1.2, 3.3). Rust exports the PostgreSQL test switch through `persistence_kit::pg_test_support`, gated by `pg-test-support`; § 1 documents its surface, consumer feature and Swift pairing, and § 5 states the ports' different skip reporting and the required-run failure. No production signature, schema or production dependency change. Consumer action: none for an existing caller; a consumer copying the switch, including LocusKit and others, may switch to the export. PERSISTENCEKIT_SPEC is also 11.2.0.

### 11.1.1 -- 2026-11-05

Correction, PATCH (K-625, review finding F-1; VERSIONING.md § 3.3). The backend entry points, § 4 and the § 7 `SQLiteOpen.sqliteOpenV2` row record Rust's end-to-end storage-open refusal twin and name Swift's connection reopen, geometry reopen, read-only open and custody mint-scan refusal tests as still without Rust twins. Coverage statements only: no behaviour, requirement, signature, type, protocol or dependency change; no consumer action. PERSISTENCEKIT_SPEC is also 11.1.1.

### 11.1.0 -- 2026-11-04

Additive, MINOR (pk-update-carries-row, S-245, K-481, S-298, S-305). Updates can carry values on SQLite and PostgreSQL in both ports; pairing or decoding failures may leave them nil. K-481 is closed: SQLite uses the delete key rule for updates. Values, when present, are the statement's row, which is what `RETURNING` yields; writes made by triggers are not in it. Triggers and foreign-key actions (for example a self-referencing `ON UPDATE CASCADE`) installed by custom migration SQL that suppress or rewrite rows of an observed table are outside the observer contract (S-298, S-305): no observer guarantee holds for those rows, their `values` may be nil, and the write is not refused. Incremental replication re-scans on updates with unknown changed columns or a primary-key column among them. No signature change; consumers that read update values can receive the row. PERSISTENCEKIT_SPEC is also 11.1.0.

### 11.0.0 -- 2026-11-04

MAJOR. `StorageError` gains `undeclaredColumn(table: String, column: String)` (Rust `UndeclaredColumn { table: String, column: String }`), placed after `invalidIdentifier` and before `sqliteInitializeFailed`, which stays last. It extends an exhaustive public enum in both ports (Rust has no `#[non_exhaustive]`), which is why the class is MAJOR (SPEC § 6, R-272 precedent). The case is raised when a projected read (a non-empty column list) names a column the table's declaration does not declare: on a row store before any SQL is issued or any row is read, and on a dataset `queryRows` before the row SELECT, after any catalog read the declared set needs (SPEC B-18); its description and Display text is `projected read refused: table <table> does not declare column <column>` in both ports. Two public free functions are added beside the identifier validator: `validateProjectedColumns(table:columns:declared:)` (Swift, `SQLIdentifierValidator.swift`) and `validate_projected_columns(table, columns, declared)` (Rust, `error.rs`), which run the identifier check first and the declaration check second (SPEC I-3b, S-190). The projected-read rule on the row stores and on dataset `queryRows` / `query_rows` states the refusal in both listings. The Rust InMemory row store overrides `query_projected` and `query_projected_skip_corrupt`; the statement that it used the trait default is withdrawn. Swift InMemory's lenient projected scan is the `RowStore` protocol default, which calls its `query(columns:)` override, so the refusal reaches it. For a PostgreSQL or InMemory dataset with zero declared columns, every non-empty name is refused, in both ports; a full read of it (`nil` or an empty list) is not refused (SPEC B-18). Consumer action: an exhaustive `switch` over `StorageError` gains an arm for `undeclaredColumn`, and a projection that names an undeclared column must name declared columns. No other signature, type or protocol change. PERSISTENCEKIT_SPEC is also 11.0.0.

### 10.3.0 -- 2026-11-04

Addition, MINOR (S-84 as amended, S-111, S-114, S-133, S-279; VERSIONING.md §§ 1.2, 3.3). New test-only public surface, with no production signature, schema or production dependency change in either port. Swift `PersistenceKitSQLiteTestSupport` (DEBUG-only; test targets only) exports `SQLiteInitializeOverride` (`init(_:)`, `result`, `initialiserRuns`), `withSQLiteInitializeOverride` (synchronous) and the `nonisolated(nonsending)` async `withSQLiteInitializeOverride`; its public signatures name no EstateEncryption type. Rust `persistence_kit::test_support` (feature `test-support = ["estate-encryption/test-init-seam"]`, dev-dependencies only, debug assertions required) re-exports `SqliteInitializeOverride` (`new`, `result`, `initialiser_runs`) and `with_sqlite_initialize_override` unrenamed. The open path's production result is read first, and the override replaces only the refusal decision. The forward reaches B-35's admission open as it reaches every routed open. The Swift `throwingInnerScopeRestoresTheOuterSeam` and Rust `throwing_inner_scope_restores_the_outer_seam` tests cover restoring the outer seam after an inner throw/panic; Swift `asyncScopeRestoresTheOuterSeamWhenTheOperationThrows` covers async-throwing restoration. Rust forward tests use R-14 twin names. PersistenceKit's TESTING document states the production-exclusion proof split cited in SPEC § 3 (S-279), including the zone checks and integration-only named-product inspection. Consumer action: none for an existing caller. A consumer that needs the seam adds the product to its test targets, or enables `persistence-kit/test-support` in `[dev-dependencies]`, and imports nothing from EstateEncryption. Rust has no end-to-end twins of the Swift-only real-failure tests; its tests cover error mapping, the shared rc-21 Display vector, a healthy open through the PersistenceKit open function, and routed-open vectors through the test-support forward. PERSISTENCEKIT_SPEC is also 10.3.0.

### 10.2.0 -- 2026-11-04

Additive, MINOR (S-228, S-229). Both SQLite ports add admission of existing files, an admitted file state, and activation, with matching state and journal enums. Writes and transactions are refused until activation. No `StorageError` case is added. Consumer action: none unless adopting admission. See SPEC B-35.

### 10.1.0 -- 2026-11-03

Addition, MINOR (VERSIONING.md §§ 1.2, 3.3). No signature change and no new public type or error case. A kit ID must be non-empty printable ASCII, every UTF-8 byte in `0x21` through `0x7E` inclusive, and every registration entry refuses an invalid ID with `constraintViolation` (Rust `ConstraintViolation`), after the name check and before any backend work. The entries are: `open`, `openExisting` / `open_existing`, `migrate`, SQLite `replayLadder` / `replay_ladder`, and `renameSchemaKit` / `rename_schema_kit`, which checks both the old and the new ID before the ledger is read. `validateTableNames()` / `validate_table_names` also throws `constraintViolation` for an invalid kit ID after its name walk; an invalid table, column or index name still throws `invalidIdentifier` first. The kit-ID helper is package-internal in Swift and crate-internal in Rust and is not public API. A refused call leaves the ledger, declarations, kit ownership, rows and notifications unchanged. SPEC I-7a and I-21 state the rule. Existing production kit IDs satisfy this rule, so no consumer migration or stored-data rewrite is required. New kit IDs must satisfy the rule before registration or rename. PERSISTENCEKIT_SPEC is also 10.1.0.

### 10.0.0 -- 2026-11-03

Breaking, MAJOR (pk-repair-now, S-274 with its item 5, S-271, K-803; VERSIONING.md §§ 3.3, 5; R-272: a required argument on a public entry is MAJOR). `repairAuditChronology()` / `repair_audit_chronology` now take a required `now`: Swift `repairAuditChronology(now: Date)`, Rust `repair_audit_chronology(&self, now_ms: i64)`, where `now_ms` is signed Unix epoch milliseconds. No default argument and no overload or bridge keeps the old signature. The repair reads no wall clock: the S-271 stamp for each sentinel `applied_at` is `now`'s canonical UTC text, and existing nonzero instants are converted from their stored values. A `now` whose canonical format is `1970-01-01T00:00:00.000Z` is refused in both ports with `invalidConfiguration` before any mutation, on every call, healthy estates included. Signatures otherwise, the report struct, the error variants and the refusals stand as in 9.9.0, and ordinary open is unchanged. Consumer action: every caller must pass `now`; a call without it no longer compiles. The mootx01 upgrade integration must adopt the required argument. This version does not deliver that adoption. PERSISTENCEKIT_SPEC is also 10.0.0.

### 9.9.0 -- 2026-11-03

Addition, MINOR (pk-open-no-hlc-migration, S-119, S-151, S-271; VERSIONING.md §§ 1.2, 1.4, 3.3). `repairAuditChronology()` / `repair_audit_chronology` now carries the older-schema steps that SPEC B-10 states: in one transaction it adds `reason` and any missing `physical_time`, `logical_count` and `node_id`, normalizes `_storagekit_migrations.applied_at` and drops the packed-`hlc` indices. Its refusal for a missing required column now names only `event_id`, `hlc` and `row_id`. Signatures, the report struct and the error variants are unchanged, and the report counts restored rows and rebuilt chronological indices only. The lifecycle paragraph requires the owning `mootx01 upgrade` integration to call the repair before the estate's first schema open; this version does not deliver that caller reordering. Ordinary open is unchanged in this version. Consumer action: none in this version. PERSISTENCEKIT_SPEC is also 9.9.0.

### 9.8.0 -- 2026-11-03

Addition, MINOR (S-243, S-252; VERSIONING.md §§ 1.2, 3.3). New `Storage` member in both ports (SPEC B-34). Swift `Storage.hasNoTables() async throws -> Bool` and Rust `Storage::has_no_tables(&self) -> StorageResult<bool>` answer whether the database holds no table, not whether it holds a ledger. Every backend implements it in both ports: SQLite counts every `main.sqlite_master` row of type `table`; PostgreSQL counts ordinary, partitioned and foreign tables in every user schema; InMemory counts its ledger, ordinary and dataset tables, and its blob and audit tables once materialized. A failure throws and is never read as empty. The protocol default throws `featureGated("hasNoTables")`, and a `Storage` that wraps another must forward the member; the test-support wrappers forward it in both ports. No other signature, type or protocol change. Consumer action: none for a caller that does not use the member. PERSISTENCEKIT_SPEC is also 9.8.0.

### 9.7.1 -- 2026-11-02

Bug restoration, PATCH (K-785, S-261; VERSIONING.md §§ 1.3, 3.3). § `StoragePredicate`'s InMemory comparisons (`eq`, `neq`, `lt`, `lte`, `gt`, `gte`, `in`) compare scalar ints and floats by exact numeric value in both ports (SPEC I-26). A scalar NaN makes a comparison UNKNOWN; a non-empty `in` is UNKNOWN for a NaN column or an unmatched list containing NaN, a matching member makes it TRUE, and an empty list is FALSE. Explicit NULL tests, `like`, bitmask tests, array elements and upsert conflicts keep their existing policies. Before, Swift and Rust differed from SQLite and from each other on those operands. The restoration corrects behaviour the spec already required, so the bump is PATCH. No signature, type or protocol change and no consumer action. Non-numeric pairs are unchanged. PERSISTENCEKIT_SPEC is also 9.7.1.

### 9.7.0 -- 2026-10-29

Addition, MINOR (S-233). § `StoragePredicate` gains the NULL semantics every backend applies, in both ports (SPEC I-5): SQL three-valued logic, a column absent from a row read as NULL. A comparison with a NULL column or a NULL operand is UNKNOWN, so `eq(col, .null)` and `neq(col, .null)` match no row; an empty `in` list is false, a NULL member never matches, and a non-null value matching no member of a list holding NULL is UNKNOWN; `like` and the bitmap operators on a NULL column are UNKNOWN; `not`, `and` and `or` follow SQL's truth tables; a row matches only when the predicate is true. `isNull` / `isNotNull` are the explicit NULL tests, and `.or([.neq(col, x), .isNull(col)])` keeps the NULL rows beside a comparison. SQLite and PostgreSQL already behaved this way; InMemory, row store and dataset store, now follows the rule in both ports. No signature, type or protocol change. Consumer action: an InMemory caller that relied on a NULL row matching `eq(col, .null)`, `neq`, an ordering or a `not` writes the NULL test out. PERSISTENCEKIT_SPEC is also 9.7.0.

### 9.6.1 -- 2026-10-29

PATCH. InMemory, in both ports, keeps an equality index over each table's primary-key columns, its unique-constraint columns and every column of every declared index (composite, partial and unique included, each column indexed on its own), holding Text and Uuid values (a Uuid as its uppercase text). Declared indexes are registered on every open and migrate after the ladder, including an open at the current version, and by `addIndex` / `dropIndex` hops; an index on a table that does not exist is skipped. InMemory still creates no SQL index and does not enforce the uniqueness of a unique declared index. Row-store query, count, update and delete whose predicate is an equality or an IN list on an indexed column with Text or Uuid operands, that form inside any number of literal wrappers, or an AND with a conjunct of one of those forms (nested ANDs included; the first conjunct the index answers supplies the candidates) take their candidate rows from the index, and the full predicate still runs on each candidate; every other predicate (OR, NOT, inequality, orderings, null tests, LIKE, the bitmap operators, an equality on any other operand type) scans every row. The upsert conflict search takes its candidates from the first conflict column that is indexed and whose written value is Text or Uuid, else scans. Results, counts, change notifications, errors, rollback and snapshot behaviour are unchanged; the Rust port returns rows and notifications in the same order as a scan, and Swift row order without ORDER BY stays unspecified. No signature, type or protocol change; no consumer action. PERSISTENCEKIT_SPEC is also 9.6.1.

### 9.6.0 -- 2026-10-29

Addition, MINOR (R-259 item 4, S-168). New public surface in the test-only `PersistenceKitPostgreSQLTestSupport` product (§ 1): `PostgreSQLTestDatabase.RequiredSwitchDecision` (`run(String)`, `fail`, `skip`), `requiredSwitchDecision(url:required:)`, `decision(in:)`, `decision`, `liveTestsNotSkipped`, `requireBaseURL(sourceLocation:)`, `requiredButUnsetMessage`, `skippedMessage`, and `PostgreSQLTestDatabaseError.requiredButUnset`. `FreshPostgreSQLDatabaseTrait` now settles each test case by the decision: it runs on a non-empty `POSTGRES_TEST_URL`, fails when the URL is unset or empty and `POSTGRES_TEST_REQUIRED` is exactly `1`, and cancels the case as a recorded skip otherwise. The Rust test target's `common` helper applies the same rule (`required_switch_decision`, `pg_base_url`, `TestDatabase::from_env`) on `PERSISTENCEKIT_PG_URL`. The § 5 note on live tests states the rule instead of "return early when it is unset". No production signature changes; existing callers need no change. PERSISTENCEKIT_SPEC is also 9.6.0.

### 9.5.0 -- 2026-10-28

Additive, MINOR (Rust only). New public function `install_key_path_occupied(directory: &Path) -> bool`, in `persistence_kit::encryption` and at the crate root. It is the SQLite open's own install key path test, made public with no behaviour change, so a caller that asks before opening gets the open's answer (SPEC B-12, "The file decides"; ruling R-32). It lstats `<directory>/db.key` without following a link: anything there, or an inspection error other than not-found, is `true`; not-found is `false`. `directory` is not normalised; an empty path behaves as `.`. It is not EstateEncryption's `MigrationError::InstallKeyPathOccupied` (K-3). § 2 (after install key custody) and the Rust-only table (§ 7) carry it. Swift is unchanged: Swift PersistenceKit reads no key file, so there is no Swift twin. No consumer action is required. PERSISTENCEKIT_SPEC is also 9.5.0.

### 9.4.1 -- 2026-10-28

Correction, PATCH. No signature changes. The replication schema-gate note (§ 8) no longer says that a source or destination with no ledger always fails the gate: an absent ledger reads 0 and the gate's ordinary comparison applies, so with `schema.version` 0 two sides that both read 0 pass, and with any other `schema.version` a side with no ledger fails as a version mismatch. The `currentSchemaVersion(for:)` / `current_schema_version_for` and `schemaLedgerVersion(for:)` / `schema_ledger_version_for` comments now state the width a stored ledger version is read at (SPEC B-33). Swift SQLite reads a stored INTEGER as `Int` (64-bit) exactly and throws `backendError` only on a non-INTEGER storage class. Rust SQLite reads it as `i32` and returns `BackendError` on a stored INTEGER outside that range. PostgreSQL in both ports throws `corruptStoredValue` / `CorruptStoredValue` on a value that does not read as a signed 32-bit integer. The ports agree on every version a Rust declaration can hold; a SQLite version outside `i32`, which only Swift can write, reads on Swift and is an error on Rust. The no-argument `currentSchemaVersion()` is unchanged. Existing callers need no change. PERSISTENCEKIT_SPEC is also 9.4.1.

### 9.4.0 -- 2026-10-28

Additive, MINOR. New member and enum, both ports. Swift `Storage.schemaLedgerVersion(for:) async throws -> SchemaLedgerVersion` and Rust `Storage::schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion>` (SPEC B-33, S-195) report whether the schema-version ledger exists and, when it does, the version it holds for the kit. The new enum `SchemaLedgerVersion` is `absent` / `version(Int)` in Swift (`Sendable, Equatable, Hashable`) and `Absent` / `Version(i32)` in Rust (`Debug, Clone, Copy, PartialEq, Eq, Hash`). Both protocol defaults throw `featureGated("schemaLedgerVersion")`; a `Storage` that wraps another must forward the member, and the test-support wrappers do. `currentSchemaVersion(for:)` / `current_schema_version_for` now reads an absent ledger as 0 on every backend in both ports and throws every other failure: Swift SQLite and PostgreSQL in both ports threw on an absent ledger, and Rust SQLite read every failure as 0. A SQLite ledger version that is not an integer now throws `backendError` instead of reading as 0. The no-argument `currentSchemaVersion()` is unchanged; its doc comment now states that SQLite and PostgreSQL throw on an absent ledger and InMemory returns 0. The protocol listing, the defaults comment, the Rust trait, the surface table (§ 7) and the replication schema-gate note (§ 8) carry the change. Existing callers need no change. PERSISTENCEKIT_SPEC is also 9.4.0.

### 9.3.0 -- 2026-10-28

Additive, MINOR. New members, both ports. Swift `Storage.tableExists(_:)` and Rust `Storage::table_exists(&self, name: &str) -> StorageResult<bool>` (SPEC B-32): whether a base table of the name is in the backend's catalog, independent of the declarations; an invalid identifier and a name under the reserved `_storagekit_` prefix are refused before any SQL; a failure other than absence is returned as an error, never `false`. Both protocol defaults throw `featureGated("tableExists")`. `openExisting(schema:)` is now implemented on every backend in both ports (SPEC B-27): Swift had it on SQLite only, and the Rust trait gains `Storage::open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()>`, whose default throws `FeatureGated { feature: "readOnlySchemaRegistration" }`. The Rust no-counterpart note is removed. Both ports read the ledger explicitly (a missing ledger table or an unknown kit reads as version 0; any other read error is thrown), PostgreSQL compares the catalog's `format_type` spelling per `ColumnType`, and on SQLite registration does not wait for another task's or thread's open transaction and survives the rollback of a transaction that was open when it registered. Neither call issues DDL of its own; PostgreSQL's pool creates the estate schema `moot` on its first connection for every operation (SPEC I-9a). The `open_existing` comment states that the existing cross-kit registration rule differs per backend and port (SPEC B-27). The `invalidIdentifier` comments name `open_existing` and `table_exists` in Rust. The surface table gains both rows (§ 7). Existing callers need no change. A `Storage` that wraps another must forward both members; the test-support wrappers do. PERSISTENCEKIT_SPEC is also 9.3.0.

### 9.2.1 -- 2026-10-28

PATCH. InMemory row-store deletes in both ports answer key-equality predicates from an internal index over each declared primary-key column. An equality or an IN list on such a column with Text or Uuid operands, that form inside any number of literal wrappers, or an AND with a conjunct of one of those forms (nested ANDs included; the first conjunct the index answers supplies the candidates), takes its candidate rows from that index, and the full predicate still runs on each candidate; every other delete predicate, including OR and NOT, scans every row. Results, counts, change notifications, errors and rollback behaviour are unchanged. Declared indexes, including partial indexes, are still ignored by InMemory. No signature, type or protocol change; no consumer action. PERSISTENCEKIT_SPEC is also 9.2.1.

### 9.2.0 -- 2026-10-28

MINOR. The projection rule and the decorator forwarding are stated as requirements in both ports. No signature, type or protocol change; no consumer action. (1) Column projection: `nil` or an empty list is a full read, with the same rows as `query`, on every backend, pooled and transaction-scoped, in both ports; a non-empty list returns only the named columns. The Swift and Rust listings state the rule, and the in-memory row store returns full rows for an empty list. A projected read selects and decodes only the named columns, plus the protected key metadata, which is returned only when named. An unprojected read decodes full rows. On the SQLite and PostgreSQL row stores, an undecodable value in an unnamed column neither fails a strict projected read nor makes a lenient projected scan skip or count the row (SPEC I-3b). (2) The Swift `RowStore` default ignores the list and reads full rows. The Rust trait default reads the full row and keeps the named keys. Neither default pushes the projection down, and the listings say so. (3) `CachingRowStore` and `HashingRowStore`, in both ports, forward a projected strict read to the backing store with the columns unchanged. `CachingRowStore` never admits a projected result to its hot tier. (4) Dataset `queryRows`: `columns` nil or empty returns all columns. PERSISTENCEKIT_SPEC is also 9.2.0.

### 9.1.4 -- 2026-10-27

Documentation wording only, PATCH. No behaviour, signature, type or protocol change; no consumer action. Finding ids, ruling ids, version numbers, dates and behaviour statements are unchanged. Attribution labels and personal names in the history are removed or replaced by the finding or ruling id. (1) The 1.25.1 and 3.0.1 bullets begin "Correction:". The 2.0.1 bullet drops the name in parentheses. The 1.12.0 entry's opening line names its source by finding id and a generic label, not a tool name. The 3.14.0 change list's Corrections bullet carries a plain label. (2) The F-1 and F-2 citations name no one: in the Tier 1 SQLite open entry point text under Backend entry points (both), in § 4 Errors (both), in the § 7 `SQLiteOpen.sqliteOpenV2` row (F-1), and in the 9.0.0 entry (both). (3) The 8.4.1, 8.1.4 and 8.1.3 entries cite K-329, K-191 and K-146 by id alone. (4) The 7.7.0 entry states the 8.0.0 versus 7.7.0 split by ruling R-81, calls its change additive, and drops the issuer's name. The 3.23.0 entry calls its change a step and cites its land-in-steps ruling without naming who issued it. (5) The 3.20.0 entry cites MULTI_ESTATE_SERVE_SPEC by name alone. (6) The Mode 2 residuals note in § 7, At-rest encryption wiring, says the gap is tracked separately, and the 1.6.0 entry says the case was introduced by an earlier change. PERSISTENCEKIT_SPEC is also 9.1.4.
### 9.2.0 -- 2026-10-26 (unreleased draft, superseded by 10.3.0; the released 9.2.0 is the 2026-10-28 entry above)

Additive, MINOR: § 1 publishes signatures and
consumer examples for the separate DEBUG-only Swift
`PersistenceKitSQLiteTestSupport` library and Rust's unrenamed
`persistence_kit::test_support` initialisation override re-exports. The Rust
feature forwards `estate-encryption/test-init-seam`, is enabled only in
consumer dev-dependencies, and cannot compile without debug assertions.
Documents empty Swift Release exports, test-target-only wiring, no direct
consumer EstateEncryption dependency/import, cached rc/run counts, restoration,
typed PK refusals, and intentional TaskLocal/thread-local inheritance and
product/feature packaging differences. The Swift async signature uses
`nonisolated(nonsending)` for caller isolation without an `isolation:` parameter.
The production-exclusion reading is
limited to PK-owned surfaces, not EstateEncryption's internal Swift Release
seam. Rust has no end-to-end twins of the Swift-only real-failure tests.
Earlier changelog entries describe their versions, not current seam reachability.
No production signature or schema change. PERSISTENCEKIT_SPEC is also 9.2.0.

### 9.1.3 -- 2026-10-25

Correction, PATCH (K-674, K-673, K-676; S-91, S-69). No signature, type or protocol
change; no consumer action. (1) K-674: the `replayLadder` / `replay_ladder` contract
now states the registration it makes after a successful replay. That registration is
the final full-declaration registration `migrate` makes, and it prunes a `DropTable`
target only when the replayed kit owns it and the declaration does not re-declare it
(SPEC I-7, S-91). Rust `replay_ladder` now matches the Swift pair, which already pruned.
A failed replay registers nothing. Inside an enclosing transaction the registration
is undone by an outer rollback (SPEC transaction rule). (2) K-673, labelling only: the
cross-kit `DropTable` success prose in the `migrate` comments and the 9.1.2 entry
carries `Known divergence (BUG K-673)`. That success is temporary current behaviour,
not an approved contract. S-69 requires a cross-kit drop to be refused at registration
with `constraintViolation` on all six backends; that requirement is settled, and only
its implementation is held as the future feature pk-declaration-merge-rule. No behaviour
is removed or implemented here. (3) K-676 is a
test and comment correction with no interface change. PERSISTENCEKIT_SPEC is also
9.1.3.

### 9.1.2 -- 2026-10-25

Correction, PATCH (K-641, K-642, K-643; S-91). No signature, type or protocol change;
no consumer action. The `migrate` contract documents the registration rules that S-91
settles and that the Rust port now implements to match Swift. On SQLite, a registration
prunes a table a `DropTable` names only when the declaration being registered does not
itself declare it and the registered owner is the migrating kit. A cross-kit drop physically
drops the table, but the other kit's declaration and ownership stay in place, so a table
of that name reads typed if it still exists or is recreated; a drop-and-recreate stays
registered and typed. **Known divergence (BUG K-673):** the cross-kit drop success
described above is temporary behaviour, not an approved contract. S-69 requires that
drop to be refused at registration on all six backends; that requirement is settled,
and only its implementation is held as pk-declaration-merge-rule. On PostgreSQL, a
nil start records the target schema's kit id, version, indices and migrations at each
committed hop and at the final registration, while the ledger version still reports the
last committed hop. K-641, K-642 and K-643 are fixed in Rust per S-91; the labels S-91
anticipated were not present at 9.1.1, so none were removed. PERSISTENCEKIT_SPEC is also
9.1.2.

### 9.1.1 -- 2026-10-25

Correction, PATCH (pk-hlc-index-repair, S-97, amending S-72's detection text). No
signature, type or protocol change; the 9.1.0 surface stands. The
`repairAuditChronology()` and `repair_audit_chronology` contract, stated in the SPEC
B-10 "Audit chronology repair" section, is corrected as follows. A packed `hlc` whose
type is not INTEGER (NULL, TEXT, REAL or BLOB) on any row refuses the repair with
`corruptStoredValue` naming `_storagekit_audit` and `hlc`, before any write; this
supersedes the 9.1.0 entry's NULL-only refusal. A `_storagekit_audit` that is a view
or otherwise not a table refuses with `invalidQuery` "missing audit table
_storagekit_audit". Staleness is judged from the index's entries against a `NOT
INDEXED` scan, not from `sqlite_master` text. Outside a caller transaction the repair
runs in its own BEGIN IMMEDIATE transaction and commits it; inside one it runs as a
savepoint that it releases and never commits the caller's transaction. Low-level rollback diagnostics are not promised identical
across the ports. PERSISTENCEKIT_SPEC is also 9.1.1.

Supplemental correction (2026-10-25, D-1, D-3): the repair's savepoint-level
rollback guarantee is conditional on the enclosing transaction remaining open
and `ROLLBACK TO SAVEPOINT` succeeding, subject to SPEC B-2c and failed-rollback
poisoning. A whole-transaction rollback discards earlier outer writes too; the
repair never commits the caller's transaction. Restored the Swift code fence
before `SQLiteShard` so the following declarations and sections render correctly.
The entry above is retained as history; the version remains 9.1.1.

### 9.1.0 -- 2026-10-25

Additive, MINOR (pk-hlc-index-repair, S-72). New SQLite public surface: `SQLiteStorage.repairAuditChronology() -> AuditChronologyRepairReport` (Rust `SqliteStorage::repair_audit_chronology`), the report struct `AuditChronologyRepairReport` (`rowsRepaired` / `rows_repaired: Int64`, `rebuiltIndexes` / `rebuilt_indexes: [String]`), and the Rust crate-root re-export of the report. The method is an explicit upgrade operation: ordinary open is unchanged and never runs it. The lifecycle paragraph states that the repair instance is short-lived and is released before `normalizeGeometry()` on the same file. The refusal and rollback behaviour is the SPEC B-10 "Audit chronology repair" contract, with its exact error mapping (`corruptStoredValue` for a NULL packed `hlc`, `invalidQuery` for a missing table or column, `backendError` for an engine failure). The Rust test-support seams `repair_connection_total_changes()` and `repair_connection_accepts_double_quoted_strings()` sit under the existing `test-support` gate and are not production surface. No protocol method is added, and no consumer action is required beyond running `mootx01 upgrade` on an estate with the historical audit shape. PERSISTENCEKIT_SPEC is also 9.1.0.

### 9.0.3 -- 2026-10-24

Corrective, PATCH (pk-migrate-failure-declarations-2, S-88, S-89, K-629 both halves, K-630, K-631). No signature changes and no consumer action. `migrate` documents the declaration rule as the code now implements it, on SQLite, PostgreSQL and InMemory in both ports: SQLite and PostgreSQL create the declared tables inside the first pending hop's transaction level, so a failed first hop leaves no new table (SPEC S-88); after a later hop fails, the declarations are those the last committed hop registered, because each hop's declarations are registered when it commits (SPEC I-7, S-89). The "as found" rule is narrowed to a refused `migrate` or a failed first hop (SPEC I-7a, S-59). Registered tables seed the per-hop fold from the registry; unregistered tables seed inside the first hop after creation from final declared columns physically present, including generated columns. This preserves a newly created table's full layout without publishing future-hop columns on a reopened older estate (R-260 twins). The Swift SQLite DropTable rollback twin proves pruning and owner restoration. The K-630 and K-631 items are conformance-test changes and change no contract. PERSISTENCEKIT_SPEC is also 9.0.3.

### 9.0.2 -- 2026-10-24

Correction, PATCH (pk-row-key-rules, K-589, K-590, K-591, K-557, K-592,
K-593; S-71 amended by S-76). The RowStore comment states the stored pre-write
`row_id` fallback for keyless upsert hits (A2), the no-change/fresh-handle rule
when that value does not decode (R1, S-76), no change for a do-nothing upsert hit
(A1), and post-update UPDATE keys. InMemory now records no update/delete change
for keyless rows without a decodable `row_id`. Its `RowHandle.key` on
composite-key insert/upsert changes from a per-row mint to the first-column key
when it is a UUID value or UUID text (K-590); storage slots remain distinct.
Consumers must not apply composite-key changes by that key alone (K-593).
K-481 remains; PostgreSQL transaction fixtures gain matching Rust twin names
(K-592). No public signature changes. PERSISTENCEKIT_SPEC is also 9.0.2.

### 9.0.1 -- 2026-10-24

Corrective, PATCH (pk-migrate-failure-declarations, K-568, K-569, S-59). No signature changes. `migrate` documents the failure rule: a refused `migrate`, or one that fails before any of its hops commits, leaves the table declarations and kit ownership it found, on SQLite, PostgreSQL and InMemory in both ports, outside a transaction and when the owner catches the failure and then commits (SPEC I-7a). The SPEC transaction rule now states the PostgreSQL reason and the Swift SQLite undo guard (K-569). No requirement is added and no consumer action is required, so the bump is PATCH under VERSIONING.md § 3.3. PERSISTENCEKIT_SPEC is also 9.0.1.

### 9.0.0 -- 2026-10-24

Breaking, MAJOR (pk-init-refusal-typed, R-272, K-463, review finding F-2).
§ 4 appends `StorageError.sqliteInitializeFailed(rc: Int32)` /
`StorageError::SqliteInitializeFailed { rc: i32 }`, with description/Display
byte-equal to EstateEncryption's pinned refusal text and the shared rc-21
vector. Rust gives this case no `backend error: ` prefix and changes no other
Display arm. Swift adds `CustomStringConvertible` while preserving every
pre-existing case's description byte for byte (`String(describing:)`,
interpolation, `print`); reflected/debug output (`String(reflecting:)`,
`debugPrint`, `dump`) uses that description without the
`PersistenceKit.StorageError.` type qualifier, pinned by a Swift-only test. Its
`SQLiteOpen.sqliteOpenV2` entry point throws the typed case, propagated through
storage, reopen and geometry paths. Rust `sqlite_open_v2` becomes a
PersistenceKit function with the public signature
`pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> StorageResult<rusqlite::Result<rusqlite::Connection>>`.
Its outer error is `StorageError`; its inner result is exactly rusqlite's open
result, unchanged for the caller to map. PersistenceKit's own Rust storage opens
call it and propagate its outer error. That entry point and `estate_migration`
wrappers share `estate_encryption_error`; any other EstateEncryption error there
remains `BackendError`. Both ports' entry points carry the typed refusal, without
an error-type divergence. § 2 records the typed R-78 mint-scan refusal in both
ports and keeps every other scan failure `backendUnavailable` /
`BackendUnavailable`. Raw-connection helper messages carry the error's Display
text. Coverage records Swift's end-to-end test and Rust's mapper/rc-21 vectors
and healthy open with a `StorageError`-typed outer error, without claiming a
Rust end-to-end storage-open refusal test; that twin stays with review finding F-1 while
EstateEncryption's `#[cfg(test)]` seam is unreachable from this kit. MAJOR
under VERSIONING.md § 1.1 and § 3.3: the public Rust enum is not
`#[non_exhaustive]`, exhaustive consumers must add the case, Swift's open entry
point changes its thrown error type, and Rust's public open signature changes
its outer error type to `StorageError`. PERSISTENCEKIT_SPEC is also 9.0.0.
This contract supersedes the 8.13.0 entry's unmapped entry points and text-matched
storage refusal; that historical entry records what its version shipped.

### 8.17.0 -- 2026-10-24

Additive, MINOR (sqlite-dqs-off, K-535, S-44). No signature changes. The SQLite open entry-point rows (`sqlite_open_v2`, `SQLiteOpen.sqliteOpenV2`) now state that every connection an open returns has SQLite's double-quoted-string fallback off, set after the entry point returns and before the key pragma or any SQL (SPEC B-12, "The SQLite open setting"); a failure to set it fails the open as `BackendError` / `backendError`. The SPEC also gains B-31 (an unresolved name is refused, not read as a literal) and the SQLite audit open migration in B-10, and states the key pre-read failure rule in B-11, including that the update pre-read raises a value-decoding failure as `corruptStoredValue` / `CorruptStoredValue` and leaves the row unchanged, and that on Swift `transactionEnded` takes precedence when that pre-read has rolled back an open transaction. A read naming a column the table lacks now fails `no such column` as `backendError` on SQLite, where it returned the column's name. The rules add requirements and change no signature, so the bump is MINOR under VERSIONING.md § 3.3. No consumer action is required beyond expecting that refusal. The C target `PersistenceKitSQLiteConfig` (Swift) depends only on SQLCipher, an in-repo library; no external dependency is added. PERSISTENCEKIT_SPEC is also 8.17.0.

### 8.16.5 -- 2026-10-24

Label, PATCH (pk-migrate-failure-declarations, K-568, S-59). No signature or behavior change; the SPEC labels the open case in I-7a and the transaction rule. PERSISTENCEKIT_SPEC is also 8.16.5.

### 8.16.4 -- 2026-10-24

Comment correction, PATCH (pk-row-key-parity, K-557, K-558; S-55). The `RowStore` comment states the insert and upsert key rule of SPEC B-11 beside the update and delete rule. No signature change. Rust SQLite, and PostgreSQL in both ports, now take a composite-key insert key from the first key column, as Swift SQLite does: a Uuid value or UUID text there is the key. A SQLite UPDATE matching several rows that share a `row_id` emits one change per row. PERSISTENCEKIT_SPEC is also 8.16.4.

### 8.16.3 -- 2026-10-24

Corrective, PATCH (K-549, S-50). No signature changes. `migrate` documents the restore: on SQLite a rolled-back transaction restores the table declarations and kit ownership that a `migrate` inside it registered, replaced or pruned, in reverse write order through the undo log the S-23 rename ownership move uses (SPEC transaction rule, I-7a). A rolled-back nested level (Rust) restores only its own entries; an outer COMMIT keeps them. InMemory and PostgreSQL are unchanged. The requirement is a correction, not a new one, so it is PATCH under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.16.1.

### 8.16.2 -- 2026-10-24

Label correction, PATCH (pk-observer-pg-parity-4, K-557, K-558, K-481, R-159 item 10). No signature or behavior change. The `RowStore` update comment and SPEC B-11 now label its open differences in the house form: `Known divergence (BUG K-557)` (InMemory keys a `primaryKey: []` table by its insert-minted key where S-45 keys it from `row_id`), `Known divergence (BUG K-558)` (the insert key of a table with no declared primary key is random on Rust SQLite and on PostgreSQL in both ports, and from `row_id` on Swift SQLite only, so an insert change's key differs from a later update or delete key of the same row; the four paths are named) and `Known divergence (BUG K-481)` (SQLite update on a declared TEXT primary key emits no change).

### 8.16.1 -- 2026-10-24

Correction, PATCH (pk-observer-pg-parity-3, K-536, S-45). No signature changes. The `RowStore` update and delete comment now states that both return the affected-row count on every backend, pooled or in a transaction block (B-5), and emit one change per affected row whose key decodes (B-11: the declared primary key, or `row_id` when the table declares none). A row whose key does not decode is still counted and records no change. On PostgreSQL a table with a key column counts its RETURNING key rows in both ports; a table with no key column reads the count from `execute` in Rust and from `RETURNING 1` rows in Swift, and records no change. The behavioural rule is PERSISTENCEKIT_SPEC B-11 (version 8.16.1), which withdraws the 8.15.1 statement that an undeclared PostgreSQL table with a `row_id` column emits no change. The bump is PATCH under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.16.1.

### 8.16.0 -- 2026-10-24

Additive, MINOR (K-498, S-23). No signature changes. `renameSchemaKit` / `rename_schema_kit` document the table-declaration move: on SQLite a `renamed` outcome moves the in-memory ownership of the old kit id's table declarations to the new kit id once the ledger update succeeds, and a rollback of the enclosing transaction (or nested level, Rust) undoes it. `noRow` and `conflict` move nothing. InMemory and PostgreSQL are unchanged. The rule is SPEC I-7a, updated to 8.16.0; the requirement does not invalidate an existing one, so it is MINOR under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.16.0.

### 8.15.1 -- 2026-10-24

Correction, PATCH (pk-observer-pg-parity-2, K-479, K-480). No signature changes. The `RowStore` update and delete comment now states how each port takes the PostgreSQL affected-row count: keyed tables count their RETURNING key rows in both ports, and a table with no key column reads the count from `execute` in Rust and from `RETURNING 1` rows in Swift. The old comment named only `RETURNING 1` and `execute`, which described the pre-correction state. The behavioural rule is PERSISTENCEKIT_SPEC B-11 and B-5: an undeclared PostgreSQL table, or one declared with an empty primary key and no `row_id` column, emits no update or delete change, and its update and delete succeed. The bump is PATCH under VERSIONING.md § 3.3, as the SPEC entry explains. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.15.1.

### 8.15.0 -- 2026-10-23

Stronger guarantee, MINOR (pk-observer-pg-parity, K-354 (a)(ii), K-354 note 3, K-428, R-259). No signature changes. The behavioural requirement is PERSISTENCEKIT_SPEC B-11 and § 5: PostgreSQL in both ports delivers row and blob changes through its own observer registry, subscribe-first and unbounded; transaction changes are buffered per transaction and delivered after the outermost COMMIT, and dropped on rollback; update and delete emit one change per affected row, keyed from `RETURNING`. Dataset `appendRows` on PostgreSQL emits one insert per row and evicts the row cache before returning (SPEC B-14, K-428). `PostgreSQLStorage` no longer uses `NoOpObserver`, which remains a public type used by no persisted backend. The `StorageObserver` block's note on blob delivery now names the PostgreSQL observers. The `CacheInvalidator` line now says PostgreSQL runs its invalidator over its registry's all-tables subscription. The rule adds a guaranteed behaviour and changes no signature, so it is MINOR under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.13.0.

### 8.14.0 -- 2026-10-23

Additive, MINOR (pk-inmemory-addcolumn-defaults, K-421). No signature changes. `addColumn` of a column not already declared now backfills existing rows on InMemory as it does on SQLite (SPEC I-7b): a NOT NULL column with a Bool, Int, Bitmap, Float, Text, Uuid or Hlc default reads that default; a nullable column reads NULL, with or without a default; a NOT NULL column with no default, or with a default of another kind, raises the existing `MigrationFailed` case on a populated table and succeeds on an empty one. This refusal is a new situation for that error case; InMemory already raised it for a gap in the migration ladder. A Timestamp default is treated as no default on InMemory in both ports. Tests: Rust `rust/tests/inmemory_add_column_backfill_tests.rs` and Swift `Tests/PersistenceKitInMemoryTests/InMemoryAddColumnBackfillTests.swift`, plus the conformance nine-operation ladder assertion, which now runs on InMemory. Public signatures are unchanged and no consumer action is required beyond a MigrationFailed for a NOT NULL column without a default on a populated InMemory table; the added backfill rule and refusal condition are MINOR under VERSIONING.md § 1.2. PERSISTENCEKIT_SPEC is also 8.14.0.

### 8.13.0 -- 2026-10-23

Additive, MINOR (sqlite-open-routing-step1, R-261, K-422). New public entry points in both ports: Rust `persistence_kit::sqlite_open_v2` (re-exported from EstateEncryption, unmapped, beside the custody re-exports; SPEC B-12) and Swift `SQLiteOpen.sqliteOpenV2` (PersistenceKitSQLite, a forwarder that throws EstateEncryption's `sqliteInitializeFailed(rc:)` unchanged). Every production SQLite open and every test open routes through the entry point. A process whose first `sqlite3_initialize()` failed refuses PersistenceKit opens before any handle exists, carried as `backendError` / `BackendError` with EstateEncryption's pinned text verbatim; the raw-connection helpers' caller duties now name the entry point. No existing public signature changed. The added refusal is MINOR under VERSIONING.md § 3.3 and no consumer action is required beyond matching the text if a consumer reads it. PERSISTENCEKIT_SPEC is also 8.13.0.

### 8.12.0 -- 2026-10-23

Additive, MINOR (pk-migrate-evict, K-414, K-427). No signature changes. `migrate` and open-time migration (`open(schema:)` / `open`) on SQLite, InMemory and PostgreSQL in both ports, plus SQLite `replayLadder` / `replay_ladder`, evict every present entry of the storage's own row-store cache on every path, success and failure, including failure after an earlier ladder hop commits (SPEC B-13, B-14). A first open has an empty cache, so its eviction is a no-op. Schema evolution emits no TableChange, so other observers are not notified, as with `mergeShard` / `merge_shard` (SPEC B-29). SQLite readers in both ports take column metadata after the first step, so a read after a schema change on the same connection returns the new shape (K-427); no signature changes. The entry-point documentation in both ports states this cache guarantee. Public signatures are unchanged and no consumer action is required; the added guarantee is MINOR under VERSIONING.md § 1.2. PERSISTENCEKIT_SPEC is also 8.12.0.

### 8.11.0 -- 2026-10-23

Stronger guarantee, MINOR (pk-observer-sqlite-blobs, K-354 (a)(i), K-355). No signature changes. The behavioral change is PERSISTENCEKIT_SPEC B-11's and § 5's: Rust SQLite's `observe_blobs` delivers blob put and delete changes live, on the same contract as Swift SQLite and as rows (subscribe-first, unbounded, write-ordered, buffered inside a transaction and delivered after the outermost COMMIT, dropped on rollback or failed COMMIT). The `StorageObserver` block's note on the disconnected default is replaced to match: `SqliteObserver` delivers blobs live; `NoOpObserver` and the other observers that deliver nothing keep the disconnected receiver. PostgreSQL is unchanged. The rule adds a requirement and invalidates none, so it is MINOR under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.11.0.

### 8.10.0 -- 2026-10-23

Additive, MINOR (pk-invalidator-followups, K-396, K-397, F-5 to F-8). No signature changes. The behavioural requirements are PERSISTENCEKIT_SPEC B-13, which states the eviction generation (it counts invalidations only; LRU capacity eviction does not move it, and Rust no longer bumps it on LRU), and B-14 and B-29, which state that `mergeShard` and `merge_shard` evict every present entry of the storage's own row-store cache on every path, success and failure, and emit no TableChange. The Rust `CacheInvalidatorRunner` blocks on its change channel and makes no wake-ups while idle; that is internal. A caller that merges shards needs no change. PERSISTENCEKIT_SPEC is also 8.10.0.

### 8.9.1 -- 2026-10-23

Documentation only, PATCH (cipher-check-followups, K-392 and K-393). No interface change. The SPEC's B-12 citations now name "The cipher check" (K-393), and the keyed-open cipher-check tests pair across ports by shared vector id V1-V9 with a new V9 in both ports (K-392). No signature, behaviour or rule changes. PERSISTENCEKIT_SPEC is also 8.9.1.

### 8.9.0 -- 2026-10-23

Additive, MINOR (pk-cache-invalidator-order, R-207). No signature changes. The behavioural requirement is PERSISTENCEKIT_SPEC B-14 as it now holds in the backends: whenever caching is enabled, SQLite, InMemory and PostgreSQL in both ports start one invalidator internally over their registry's all-tables subscription, live before the storage's initializer returns and stopped on `close()` and on release. In Swift it is an internal `CacheInvalidator` (package `init(cache:changes:)` on SQLite and InMemory); in Rust it is the crate-private `CacheInvalidatorRunner`, which calls the same `CachingRowStore::invalidate`, and no Rust backend builds a `CacheInvalidator`. The runner is internal and is not a new public entry. The cache-layer bullet and the concordance rows for `CachingRowStore` and `CacheInvalidator` now say so. Rust `CachingRowStore` is one shared cache per storage built when the storage is constructed (`new`), and `row_store()` returns it (it was a fresh cache per call); a transaction's row store is uncached and every transaction end evicts all present entries, the Swift rule. The public constructors, Swift `CacheInvalidator(cache:observer:tables:)` and Rust `CacheInvalidator::new(cache, receiver)`, are unchanged. Swift PostgreSQL runs over `NoOpObserver` and emits nothing until pk-observer-port-parity gives it a registry; no PostgreSQL server is provisioned, so PostgreSQL live behaviour is not tested. The rule adds a guaranteed behaviour and changes no signature, so it is MINOR under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.9.0.

### 8.8.0 -- 2026-10-23

Additive, MINOR (keyed-open-cipher-check, K-333). No signature changes. The behavioral requirement is PERSISTENCEKIT_SPEC B-12's cipher check: after every keyed key statement succeeds, before any other statement, the keyed site runs EstateEncryption's `requireCipherActive(_:schema:)` / `require_cipher_active` on its schema, and the operation is refused unless `PRAGMA <schema>.cipher_status` returns exactly `1`. The sites are Swift `SQLiteStorage(configuration:)`, `SQLiteShard(url:configuration:)`, the reopen that `performMaintenance` drives, and `mergeShard`; and Rust `SqliteStorage::new`, `SqliteShard::create`, `merge_shard`, `apply_install_encryption_to_conn_with_backup` and `attach_with_install_key`. A refused attach detaches its shard or alias, and a refused reopen closes its connection. The refusal is `backendError` (Swift) or `BackendError` (Rust) carrying EstateEncryption's text: it names the schema when the cipher is inactive, and names the cipher-status step when the status query fails. The Rust raw-connection helpers return that text as `SQLITE_CANTOPEN`. The refusal carries no key material. Unkeyed, plaintext, row-encryption, encryption-pending and `KEY ''` opens make no check; the geometry-swap reopen applies no key and makes no check either. The rule adds one requirement and invalidates none, so it is MINOR under VERSIONING.md § 3.3. No consumer action is required beyond handling the refusal, which is the intended result for a keyed open whose cipher is not active. PERSISTENCEKIT_SPEC is also 8.8.0.

### 8.7.0 -- 2026-10-22

Additive, MINOR (pk-cache-invalidator-order). No signature changes. The behavioral requirement is PERSISTENCEKIT_SPEC B-14's subscribe-first guarantee, carried from B-11: every subscription a `CacheInvalidator` makes is live when its initializer returns. Swift `CacheInvalidator.init` used to start its `observe(table:events:)` subscriptions inside a `Task.detached` that could run after the call returned; it now calls `observe` for every listed table synchronously before it returns. `cancel()` and `deinit` still stop every observation. Rust `CacheInvalidator::new` takes an already-subscribed `Receiver` and has the guarantee by construction; no Rust change. The cache-layer bullet and the concordance row name the guarantee. The rule adds one requirement and invalidates none, so it is MINOR under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.7.0.

### 8.6.0 -- 2026-10-22

Stronger guarantee, MINOR (pk-observer-lossless, R-256 item 1, K-356). No signature change: `observe`, `observeBlobs` and `observeDirtyChain` keep their types (Swift `AsyncStream`, Rust `mpsc::Receiver`). The behavioral change is PERSISTENCEKIT_SPEC B-11's: every observer stream delivers every change, and the Swift streams are unbounded instead of holding 1,024 changes and dropping the newest. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.6.0.

### 8.5.0 -- 2026-10-22

Additive, MINOR (observe-subscribe-first, K-258). No signature changes; the behavioral requirement is PERSISTENCEKIT_SPEC B-11's subscribe-first rule: `observe` and `observeBlobs` (Rust `observe` / `observe_blobs`) record their subscription before they return, in every backend and both ports. The Swift SQLite `observe` and `observeBlobs` no longer register through a Task that runs after the call returns: the stream comes from a subscription registered synchronously, and changes are delivered inline on the backend actor in write order. The `StorageObserver` block in this document gains doc comments; no protocol signature changes. Correction to the 8.3.1 entry: it said PERSISTENCEKIT_SPEC was also 8.1.5; it was 8.3.1. Under VERSIONING.md § 3.3 this is MINOR, because it adds a requirement and invalidates none. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.5.0.

### 8.4.1 -- 2026-10-22

Documentation only, no code change (PATCH; pk-codec-doc-users, K-329). The SPEC's I-3 "What uses it" and "Whole-second form" name GeniusLocusKit's preference-table `estate_preferences.updated_at` stamps as a codec user: the whole-second form in both ports, with the audit HLC taking the same clamped millisecond. The Swift `ISO8601` and Rust `timestamp` module comments say the same. No requirement, invariant or signature changes. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.4.1.

### 8.4.0 -- 2026-10-22

Documentation, MINOR (install-key-repair, ruling R-237). The Rust re-export `repair_install_key` described an unreadable `db.key` as replaced. EstateEncryption's repair now refuses a regular key file it cannot read, with `InstallKeyUnavailable` at the key path and the phrase `the key file cannot be read: <os>`, and writes nothing: the file may hold a valid differing key, which K-2 and R-79 forbid replacing. Only a key file of the wrong length is replaced; an absent one is recreated, an equal one is left, a readable differing key is refused with `InstallKeyBackupMismatch`. The re-export's shape does not change and no consumer action is required. The 8.2.0 entry below records the earlier wording. PERSISTENCEKIT_SPEC is also 8.4.0.

### 8.3.1 -- 2026-10-22

Test seam, no change to the public surface of a default build (PATCH; pk-timing-flakes-2). Rust `gate_waiter_count()` on `SqliteStorage` and on `InMemoryStorage` returns the unserved tickets of the backend's single write queue: writes and transaction openers parked behind the holder, plus a queued write until its turn ends. A transaction bracket's owner is not counted. It is compiled under `cfg(any(test, feature = "test-support"))` and is absent from a default build. Swift adds no public symbol: its queue-depth seams are internal. `rust/Cargo.toml` declares `[package.metadata.moot-test] test-features = ["test-support"]`, so `make test-one` builds with the feature and `make test-one-no-features` runs without it. No signature in § 2 changed and no consumer action is required. PERSISTENCEKIT_SPEC is also 8.1.5.

### 8.3.0 -- 2026-10-22

Additive, MINOR (k159-dataset-timestamps). The Swift `ISO8601` codec gains `wholeSecondString(epochMilliseconds:)`, the Swift twin of Rust `timestamp::format_iso8601_whole_seconds` (ruling R-212). It clamps the millisecond to 0001-01-01T00:00:00.000Z through 9999-12-31T23:59:59.999Z with a logged warning, floors it euclidean to the second (-1 ms is 1969-12-31T23:59:59Z), and prints `YYYY-MM-DDTHH:MM:SSZ` in the proleptic Gregorian calendar, with no `Double`. `date(from:)` reads that text back to the floored instant. The shared fixture `Tests/Conformance/timestamp_whole_seconds.tsv` (21 rows) pins both ports, with Swift `ISO8601WholeSecondTests` and Rust `timestamp` tests `format_iso8601_whole_seconds_floors_and_clamps` and `timestamp_whole_seconds_fixture`. Correction to the codec section: the timestamp write clamp is applied by SQLite and PostgreSQL in both ports; InMemory keeps the written value, as PERSISTENCEKIT_SPEC I-3 already states. The codec section's "every backend" wording is corrected to match. No other public API changed. PERSISTENCEKIT_SPEC is also 8.3.0. No consumer action is required.

### 8.2.0 -- 2026-10-22

Additive, MINOR (install-key-repair). The Rust crate root and `encryption` re-export EstateEncryption's `repair_install_key(directory, &backup, key)` and its result `InstallKeyRepair` (`Replaced`, `Recreated`, `Unchanged`), unmapped, beside the install key custody re-exports (rulings R-34, R-79, R-200). The call restores this directory's backup key: an unusable `db.key` (wrong length or unreadable) is replaced at `0600`, an absent one is recreated, an equal one is left unchanged, and a valid differing key, or a `key` that differs from the backup, is refused with `InstallKeyBackupMismatch`. No new error variant; errors are the crate's `MigrationError`, as for the other custody calls. Swift is unchanged: Swift PersistenceKit re-exports no install key custody call. The Swift repair call is fenced behind `MOOTX01_HARNESS_KEYFILE`, which no shipping target defines (ruling R-211; ESTATEENCRYPTION_SPEC K-8, H-1, H-2), so the re-export is Rust-only. PERSISTENCEKIT_SPEC is also 8.2.0. No consumer action is required.

### 8.1.4 -- 2026-10-21

Documentation only, no code change (PATCH). The `libcrypto_version_number` entry in § 1 names OpenSSL 3's `0xMNN00PP0L` encoding (major<<28 | minor<<20 | patch<<4) and decodes its example `0x30600030` as OpenSSL 3.6.3 (the entry named a wrong encoding and decoded the example one patch level low; K-191). The `sqlcipher` crate's doc comment and `libcrypto_tests.rs` carry the same correction; the test assertion is unchanged. PERSISTENCEKIT_SPEC is also 8.1.4 (K-190). No consumer action is required.

### 8.1.3 -- 2026-10-20

Documentation only, no code change (PATCH). § 1 now lists the public surface of the in-repo `sqlcipher` crate: `libcrypto_version_number() -> u64`, which has been public since 7.9.0 and was in no INTERFACE (K-146). The entry gives its return encoding, its link-line effect and that the Swift port has no counterpart. No signature, behaviour or file-format change. No consumer action is required. PERSISTENCEKIT_SPEC is unchanged.

### 8.1.2 -- 2026-10-19

Refusal text on an already-refused input, no signature change (PATCH). For a zero-length canonical file that classifies `Ciphertext` beside its `<path>.pre-encryption` aside, opened with no key, Swift `SQLiteStorage(configuration:)` now runs the R-93 guard after the R-55 check and before the "not a plaintext SQLite file" refusal (R-123). The Swift error is `StorageError.backendError` carrying the guard text, where it was `StorageError.backendUnavailable` with the "not a plaintext SQLite file" text. Rust is unchanged: its `decide_file_key` already refuses that input with the guard text, in the same order. Without an aside, Swift still refuses with `backendUnavailable` naming the path. No new API. No consumer action is required, except that a caller matching the case or the text for this input must match `backendError` and the guard text instead. PERSISTENCEKIT_SPEC is also 8.1.2.

### 8.1.1 -- 2026-10-19

Citation fixes, no behaviour change (PATCH). PERSISTENCEKIT_SPEC 8.1.1 cites rulings R-85 and R-81 by number in its 7.6.0 changelog entry (R-136); the Swift `KeychainKeyStore.loadOrCreateKey()` doc comment refers to "a maintainer tool" instead of an EE-only tool path (R-137). No signature changes.

### 8.1.0 -- 2026-10-19

- Changed: the pre-encryption orphan guard (R-93, R-123) refuses a zero-length regular canonical file beside its `.pre-encryption` aside, as it already refused an absent path. `check_pre_encryption_orphan` returns `Ok` unless the path is absent or a zero-length regular file and the aside exists; any other entry passes. Both ports run the guard on every open path for both states. Rust `decide_file_key` runs it on the `Absent` and `Empty` arms and on the `Ciphertext` arm after the R-55 check.
- Refusals: `backendError` (Swift) and `BackendError` (Rust) carry the guard text. The raw-connection helpers `attach_with_install_key` and `apply_install_encryption_to_conn_with_backup` return it as `SQLITE_CANTOPEN`. The refused call writes nothing. Before this release, a zero-length file beside an aside opened as an empty estate or shard.
- MINOR: a new refusal, with no signature change. No consumer action is required. PERSISTENCEKIT_SPEC is also 8.1.0.

### 8.0.0 -- 2026-10-19

- Removed: the public Swift `validateDatasetColumnIdentifier` (`DatasetStore.swift`) and the public Rust `validate_dataset_column_identifier` (`dataset_store.rs`, reached through `persistence_kit::dataset_store::`). Both were retained as calls to the seam under R-81 step 1 (table-name-i21 step 3, R-81 step 3). Their § 3 section and their Rust-to-Swift concordance row are removed.
- Replacement: Swift `validateSQLIdentifier` and Rust `validate_sql_identifier` (§ 3, SPEC I-21 and I-24). They accept and refuse the same names the removed wrappers did and throw the same `StorageError.invalidIdentifier` / `StorageError::InvalidIdentifier`.
- MAJOR: a removed public symbol in both ports. Consumer action: none in this repo; every caller, AriaMcpKit included, was moved to the seam in table-name-i21 before this release. PERSISTENCEKIT_SPEC is also 8.0.0. The install-key-custody removal of the no-directory Swift `createFirstKey()` and `loadOrCreateKey()` is described as a later MAJOR release, not 8.0.0.

### 7.9.0 -- 2026-10-18

- Changed: the Rust SQLite engine is the vendored SQLCipher 4.16.0 build on SQLite 3.53.1, linked through the in-repo `sqlcipher` crate (`packages/libs/SQLCipher/rust`) with rusqlite's `sqlcipher` feature, in place of rusqlite's bundled SQLCipher 4.5.3 on SQLite 3.39.4 (R-100, R-101). The Rust dependency list names `sqlcipher` as an in-repo crate. Rust `SQLITE_MAX_LENGTH` is 2,147,483,645, matching Swift. The Rust engine is compiled with the Swift package's defines, so the options rusqlite's bundled build added (FTS3/FTS5, R*Tree, STAT4, the dbstat virtual table, column metadata, load_extension, URI filenames and foreign keys on by default) are absent in both ports; PersistenceKit sets `PRAGMA foreign_keys = ON` itself. The crypto backend stays OpenSSL libcrypto in Rust, as before; Swift uses CommonCrypto; the page format is the same.
- Retained: no signature, trait, error or file-format change. Both ports keep the version-4 SQLCipher file format. The Swift port's behaviour is unchanged.
- MINOR: the Rust engine's version and build mechanism change, additive-only in the API, with no consumer action on the Swift side. Rust consumers see the newer SQLCipher and the larger blob ceiling. PERSISTENCEKIT_SPEC is also 7.9.0.

### 7.8.1 -- 2026-10-18

- Added: the Rust re-export of EstateEncryption's R-93 pre-encryption orphan guard, `persistence_kit::encryption::check_pre_encryption_orphan` (also at the crate root), listed in the Rust-only concordance table and described after install key custody in § 2. Its error is the existing `persistence_kit::estate_migration::MigrationError` re-export, unmapped. Rulings R-34 and R-26: an app calls the guard through this kit and takes no `estate-encryption` dependency for it. The raw-connection guidance in § 2 and § 7 now names the kit path.
- Retained: no Swift change. Swift PersistenceKit does not re-export EstateEncryption's key custody or this guard.
- PATCH: additive, no signature or behaviour change. PERSISTENCEKIT_SPEC is unchanged at 7.8.0.

### 7.8.0 -- 2026-10-18

- Added: § 7, "Pre-encryption orphan refusal in the SQLite backend (both ports)", the entry-point table for EstateEncryption's guard, with the Swift-only reopen and geometry-swap rows and the Rust raw-connection row. § 4: doc comments on `backendError` and `BackendError` naming the R-93 refusal. § 12: the Swift geometry swap runs the guard through `reopenAfterGeometrySwap`.
- Changed: every SQLite entry point that would open, create or attach an estate or shard file runs EstateEncryption's pre-encryption orphan guard first. An absent path beside its `.pre-encryption` aside is refused with `backendError` / `BackendError`, carrying the guard text, and nothing is written. Before this change those paths created a new estate or shard beside the aside. Covered: `SQLiteStorage(configuration:)`, `SQLiteShard(url:configuration:)`, `mergeShard`, `SqliteStorage::new`, `SqliteShard::create`, `merge_shard`, and `attach_with_install_key`. Not covered: `apply_install_encryption_to_conn_with_backup`, which keys a connection its caller has already opened; the caller must run `check_pre_encryption_orphan` on the path before `Connection::open`.
- Retained: no signature changes, no key form change and no file-state decision change. The Swift reopen paths are internal to the backend and follow the same rule. Rust has neither a reopen nor a geometry swap.
- MINOR: a new refusal on a path that used to create an estate beside its aside, additive in the API, with no consumer action. A caller that matches the text of `backendError` or `BackendError` should expect the R-93 message on those paths. PERSISTENCEKIT_SPEC is also 7.8.0.

### 7.7.0 -- 2026-10-18

- Added: `KeychainKeyStore.createFirstKey(inDirectory:)` and `KeychainKeyStore.loadOrCreateKey(inDirectory:)` (Swift). Each runs EstateEncryption's encrypted-estate scan of the estate's directory on the mint branch only, and refuses with `backendUnavailable` when the scan names an encrypted estate or fails, writing nothing (§ 7, Swift/Rust Concordance, Key source row; SPEC key custody, R-78).
- Changed: Rust `ensure_install_key(estates_dir)` keeps its signature and runs the same scan before it mints a key, when `db.key` cannot be read. It refuses with `BackendUnavailable` in the same two cases. A readable key returns without a scan, and a mint in a directory with no encrypted estate is unchanged.
- Retained: `KeychainKeyStore.createFirstKey()` and `loadOrCreateKey()` (Swift) take no directory and do not scan. They stay under R-81 for GeniusLocusKit's open posture and the estate-surgery resolver, and are removed in the install-key-custody removal step (MAJOR 8.0.0).
- The ruling named 8.0.0 for this change. Under the R-81 split this change is additive (7.7.0); removing the no-directory forms is the 8.0.0 change.
- MINOR: additive in the API. The one behaviour change is the refusal above, in the case where a mint would have made a key beside an encrypted estate or the scan fails. No consumer action in this release. PERSISTENCEKIT_SPEC is also 7.7.0.

### 7.6.0 -- 2026-10-18

- Added: `validateSQLIdentifier` is public in the Swift PersistenceKit module (it was internal), beside `validate_sql_identifier` in Rust: the one SQL identifier validator in each port (§ 3). `SchemaDeclaration.validateTableNames()` / `SchemaDeclaration::validate_table_names()` is new (§ 2, Schema declaration), called first by every registration entry (R-85, SPEC I-21).
- Changed: `validateTableNames` / `validate_table_names` checks every declared table, column and index name and every name a migration operation carries, not only table names. `open`, `openExisting`, `migrate`, and `replayLadder` / `replay_ladder` refuse, before any SQL runs, a declaration that names an identifier outside `[A-Za-z_][A-Za-z0-9_]*`, with `StorageError.invalidIdentifier` naming the first failing name. A refused call leaves nothing behind. A declared name that DDL previously accepted inside quotes is now refused at registration. Row sites (insert, upsert, update, queryProjected) re-validate the table and column names before they build SQL. The DDL emitters quote declared table, column and index names through `SQLQuoting.identifier` / `quote_identifier` (SPEC I-21a). Dataset table names are valid by construction and quote through `SQLQuoting.identifier` (SPEC I-23). The internal per-backend Swift identifier validators are gone; core holds the one validator.
- Retained: `validateDatasetColumnIdentifier` (Swift) and `validate_dataset_column_identifier` (Rust) stay beside the seam as calls to `validateSQLIdentifier` / `validate_sql_identifier`, with no rule of their own (R-81 step 1). They are removed in step 3, a later MAJOR 8.0.0, once AriaMcpKit and every other caller have moved to the seam (SPEC I-24).
- MINOR: additive; no consumer action in this release.

### 7.5.0 -- 2026-10-18

- Changed: declared indices are created after the migration ladder and the final version stamp, on every open and migrate, on SQLite and PostgreSQL in both ports (SPEC I-7). `open(schema:)` and `migrate(to:)` (Swift), `open` and `migrate` (Rust) document the order. A v1 PostgreSQL estate whose declared partial index names a column the ladder adds now opens.
- Changed: `SchemaDeclaration.indices` is documented as created after the ladder. No signature changes in either port.
- MINOR: the ordering is a new requirement that no existing declaration or estate invalidates.

### 7.4.0 -- 2026-10-18

- Added: the PostgreSQL audit-layout ladder in Swift, `PostgreSQLStorage.auditLayoutLadder()`
  and `auditLayoutKitID`, the twin of Rust `audit_layout_ladder()` /
  `AUDIT_LAYOUT_KIT_ID` (SPEC B-10). The hop SQL is byte-identical in both ports
  and pinned to one shared fixture. Against a packed audit table the Swift gate
  lets through only the ladder's kit ID, so `migrate(to:)` converts it.
- Added: the archive helper in both ports, `archiveEstateIDSchemas()` /
  `archive_estate_id_schemas()` returning `ArchivedRelation`, with the manifest
  `_moot_archive_manifest` (`archiveManifestTableName` /
  `ARCHIVE_MANIFEST_TABLE_NAME`). It moves `pk_` relations into `moot_archive`
  under collision-free names, leaves the source schemas emptied of relations,
  and deletes nothing (SPEC I-9a, "Debris"). A candidate name is taken when a
  relation or type of that name, or a type `_<name>` (the array type), exists in
  `moot_archive` or the source schema.
- Changed: `moot_archive` is created and written only by the archive helper.
  Open, migrate and the row paths never read it.
- Changed: the audit-layout ladder row sits in the parity table with Rust
  `audit_layout_ladder()`. MINOR: new public API in both ports.

### 7.3.0 -- 2026-10-17

- Added: the SQL quoter is public API in both ports (SPEC I-21a). Swift
  `SQLQuoting.stringLiteral(_:)` / `SQLQuoting.identifier(_:)` move from
  `package` to `public`; Rust gains `quote_string_literal` /
  `quote_identifier` (module `sql_quoting`, re-exported at the crate root),
  now the one quoter of the Rust literal rendering and SQLite and PostgreSQL
  text defaults. See § 3 "SQLQuoting". MINOR: a new public API. Kept at the
  kit's one version with PERSISTENCEKIT_SPEC 7.3.0.

### 7.2.0 -- 2026-10-17

- `SQLiteStorage(configuration:)` / `SqliteStorage::new`, `SQLiteShard(url:configuration:)` /
  `SqliteShard::create`, and `mergeShard` / `merge_shard` refuse a whole-file key
  that is not 32 bytes (64 ASCII hex characters at the SQL site) with
  `invalidConfiguration` / `InvalidConfiguration` and a fixed reason that never
  carries the key, before any file is created; it is never opened or attached
  plaintext in its place (SPEC B-12, "The key form"). The Rust raw-connection
  helpers `apply_install_encryption_to_conn_with_backup` and
  `attach_with_install_key` apply the same check. No signature changes. MINOR,
  with PERSISTENCEKIT_SPEC 7.2.0.

### 7.1.0 -- 2026-10-17

- Fixed (Swift): `literalSQL()` and every other quoted SQL literal or
  identifier the backends write double each quote by Unicode scalar, so a
  quote followed by a combining mark is doubled (SPEC I-21a). The shared
  quoter `SQLQuoting` is `package`-scoped, not public. MINOR with the SPEC's
  new invariant I-21a; no API change. Kept at the kit's one version with
  PERSISTENCEKIT_SPEC 7.1.0.

### 7.0.0 -- 2026-10-17

- Removed (Rust): `StoragePredicate::Like(Column, String)`; use
  `LikePattern(column, pattern, None)` (like-underscore-parity step 3). MAJOR:
  a removed public variant. Kept at the kit's one version with
  PERSISTENCEKIT_SPEC 7.0.0.

### 6.0.1 -- 2026-10-17

- No interface change: kept at the kit's one version with PERSISTENCEKIT_SPEC
  6.0.1 (R-63 residuals; the symlink refusal renumbered I-29).

### 6.0.0 -- 2026-10-17

- PostgreSQL connection string (SPEC I-9a): a refused string raises
  `StorageError.invalidConfiguration(reason:)` /
  `StorageError::InvalidConfiguration { reason }` in both ports, reason
  `invalid connection string: <reason>`; Swift raised `invalidQuery`, Rust
  `BackendError`. Rust parses the string before it connects.
- `PostgreSQLTestDatabaseError.invalidURL(String)` becomes
  `invalidURL(reason:)`: it carried the URL, password included, and now
  carries a reason only.
- MAJOR: a caller matching on the old error case, or constructing
  `invalidURL` with a positional URL, must change (none in the repo did).
  Kept at the kit's one version with PERSISTENCEKIT_SPEC 6.0.0.

### 5.2.0 -- 2026-10-17

- `StoragePredicate.like` gains an escape character: Swift
  `like(Column, String, escape: Unicode.Scalar? = nil)` (additive, existing
  `.like(column, pattern)` calls compile unchanged; a `case .like(let c, let
  p)` pattern gains a third binding), Rust new variant
  `LikePattern(Column, String, Option<char>)` beside `Like(Column, String)`,
  which keeps its shape and is `LikePattern(column, pattern, None)` on every
  backend (additive for constructors, which compile unchanged; an exhaustive
  `match` on `StoragePredicate` needs a `LikePattern` arm, a source break for
  matchers under the closed-enum rule, with no such matcher outside
  PersistenceKit in the repo). New, both ports:
  `StoragePredicate.escapeLikeLiteral(_:escape:)` /
  `escape_like_literal(text, escape)`, which escapes `%`, `_` and the escape
  so a caller-supplied string matches literally.
- Every backend applies SPEC B-30 (SQLite's LIKE: `_` one character, ASCII
  case-insensitive, no Unicode folding). SQLite compiles `LIKE ? ESCAPE ?`
  when an escape is set; PostgreSQL compiles
  `translate(column, 'A..Z', 'a..z') LIKE $n ESCAPE '\'` over a rewritten
  pattern; the InMemory row and dataset stores share one matcher per port.
  Behaviour changes are listed in PERSISTENCEKIT_SPEC 5.2.0. Kept at the
  kit's one version with PERSISTENCEKIT_SPEC 5.2.0.

### 5.1.0 -- 2026-10-17

- `estate_migration::swap_in_encrypted_copy` (Rust) runs EstateEncryption's
  `swap_in_encrypted_copy_reporting` and no longer calls the crate's older
  `swap_in_encrypted_copy`. `LegacySwap` gains `siblings: Vec<SiblingOutcome>`,
  one entry per sidelined `-wal` / `-shm` file, and `SiblingOutcome` is
  re-exported. `retained_original` keeps its meaning. MINOR: additive for every
  caller that reads the struct; a caller building `LegacySwap` by struct literal
  would need the new field, and none exists outside this kit's tests. Swift has
  no counterpart (the Swift conversion is not in PersistenceKit). Kept at the
  kit's one version with PERSISTENCEKIT_SPEC 5.1.0 (estate-review-defects step 2).

### 5.0.1 -- 2026-10-17

- PostgreSQL connection string (SPEC I-9a): user name and password are
  percent-decoded, and a refused string's error carries a reason, never the
  string. A Swift fix; Rust already behaved so. PATCH: no signature changes.
  Kept at the kit's one version with PERSISTENCEKIT_SPEC 5.0.1.

### 5.0.0 -- 2026-10-17

- Removed (Rust): the two-argument `apply_install_encryption_to_conn(conn,
  db_path)`. Its one caller, mootx01's installer, passes its backup to
  `apply_install_encryption_to_conn_with_backup`
  (install-key-custody step 3). MAJOR: a removed public function. Kept at the
  kit's one version with PERSISTENCEKIT_SPEC 5.0.0.

### 4.1.0 -- 2026-10-17

- ISO8601 codec: `ISO8601.minRoundTripMilliseconds` and
  `maxRoundTripMilliseconds` (new, Swift, public), the round-trip bounds Rust
  already exports as `MIN_ROUND_TRIP_MS` / `MAX_ROUND_TRIP_MS`. Both ports'
  PostgreSQL readers refuse a TIMESTAMPTZ outside them, `±infinity` included,
  with `corruptStoredValue` / `CorruptStoredValue` naming the table, the
  column and the stored value (SPEC I-3, pg-timestamp-range). No error case
  is added. Kept at the kit's one version with PERSISTENCEKIT_SPEC 4.1.0.

### 4.0.0 -- 2026-10-17

- `EstateConfiguration`: the `residentIndexBudget` stored property and its
  `init` parameter (Swift) and the `resident_index_budget` field (Rust) are
  removed; `queueSibling` / `queue_sibling` no longer forwards a budget. There
  is no per-estate cap, only the one `ResidentMemoryLedger` cap
  (multi-estate-mount). `ResidentIndexBudget`, `resolveCeiling` /
  `ceiling_bytes` and `physical_memory_bytes` stay: the ledger's `init` /
  `new` and `configure` take them. The `ResidentMemoryLedger` section records
  that SynapseKit's `VectorStore` charges the ledger. MAJOR: a removed public
  field (VERSIONING.md §1.1). Kept at the kit's one version with
  PERSISTENCEKIT_SPEC 4.0.0.

### 3.23.0 -- 2026-10-17

Install key custody, step 1 (SPEC 3.23.0 B-12 "The file decides").

- Rust: `apply_install_encryption_to_conn_with_backup(conn, db_path, backup)`
  (new) and `attach_with_install_key(conn, shard_path, alias, backup)` take a
  `&InstallKeyBackup` and decide by the file; a custody failure is an `Err`
  (ruling R-40). `apply_install_encryption_to_conn(conn, db_path)` keeps its
  signature and calls the new form with `InstallKeyBackup::platform_default()`
  until mootx01's installer switches (ruling: land in steps).
  `attach_with_install_key` has no caller outside PersistenceKit. The `estate_migration` re-export of `sql_quoted` is removed
  (no caller outside EstateEncryption).
- Breaking (Rust): `EstateConfiguration` gains the field `install_key_backup:
  Option<InstallKeyBackup>` (a struct literal must name it) and
  `with_install_key_backup`.
- Additive: `Storage::encryption_pending()` (default `false`) / Swift
  `Storage.encryptionPending` (protocol requirement, default extension false),
  overridden by the SQLite backends (rulings R-32, R-40).
- Additive (Rust): the crate root re-exports `load_install_key`,
  `create_install_key`, `remove_install_key`, `install_key_path`,
  `InstallKeyBackup`, `InstallKeySource`, `LoadedInstallKey` (rulings R-33, R-34).
- Additive (Swift): `KeychainKeyStore.loadKey()` and `createFirstKey()` (R-12
  K-1, K-4, K-8); `EstateConfiguration.replacingEncryption(_:)`.
- § 1: Swift `PersistenceKitSQLite` depends on EstateEncryption (ruling R-43
  item 3) for `detectEstateFileState`.

### 3.22.0 -- 2026-10-17

- ISO8601 codec: `ISO8601.date(epochMilliseconds:)` (new, Swift), the
  reader's `Date` for an epoch millisecond; `date(from:)` builds its result
  through it. The Swift PostgreSQL backend reads every TIMESTAMPTZ through it
  (pg-timestamp-exact), so a timestamp read back from PostgreSQL is
  bit-identical to the SQLite and InMemory read. Rust has no new surface: its
  reader already returns the floored integer millisecond. Kept at the kit's
  one version with PERSISTENCEKIT_SPEC 3.22.0.

### 3.21.0 -- 2026-10-16

- § 1 `PersistenceKitTestSupport`: `PersistenceScratchDirectory` and the
  `.persistenceScratchDirectory` test trait, so every test removes the files it makes,
  pass or fail (test-tempdir-cleanup). The SQLite, Replication and Dataset
  test targets depend on the product. Kept at the kit's one version with
  PERSISTENCEKIT_SPEC 3.21.0.

### 3.20.0 -- 2026-10-16

- `ResidentMemoryLedger`, both ports: section and type parity row (SPEC I-22a,
  MULTI_ESTATE_SERVE_SPEC, multi-estate-mount).
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.20.0.

### 3.19.3 -- 2026-10-16

- § 1: the binaries that link both engines are every binary that links VaultKit
  and the test targets LocusKitTests, GeniusLocusKitTests,
  GeniusLocusKitMigrationsTests, PersistenceKitSQLiteTests and VaultKitTests;
  3.19.2 named three.
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.19.3.

### 3.19.2 -- 2026-10-16

- § 1: VaultKit's test target joins the system `SQLite3` importers, and a
  paragraph names the three binaries that link both engines (the community
  daemon, `PersistenceKitSQLiteTests`, `GeniusLocusKitMigrationsTests`): one
  engine per estate file holds per package, not per process.
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.19.2.

### 3.19.1 -- 2026-10-16

- § 1: the one-`SQLCipher`-product statement is scoped to production code that
  opens estate files, and names the system `SQLite3` importers (VaultKit's
  MemPalace importer, unkeyed test fixtures in LocusKit, GeniusLocusKit and
  PersistenceKit tests).
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.19.1.

### 3.19.0 -- 2026-10-16

- § 1: the `SQLCipher` target and product leave this package for
  `packages/libs/SQLCipher` (ruling R-43), same module and product name;
  PersistenceKit depends on it, so Swift products are seven. A consumer
  writes `.product(name: "SQLCipher", package: "SQLCipher")`.
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.19.0.

### 3.18.1 -- 2026-10-15

- § 1 `PersistenceKitPostgreSQLTestSupport`: an empty `POSTGRES_TEST_URL`
  counts as unset (the live tests are off), and `baseURL(in:)` reads the
  variable from a given environment. Kept at the kit's one version with
  PERSISTENCEKIT_SPEC 3.18.1.

### 3.18.0 -- 2026-10-15

- § 1: Swift has eight library products: new `PersistenceKitPostgreSQLTestSupport`
  (ruling R-26), the per-test PostgreSQL database helper, for test targets
  only; the pool's `parseConnectionString` is `package` access for it.
- § 2 (Rust): `audit_layout_ladder()` and `AUDIT_LAYOUT_KIT_ID`; the
  PostgreSQL audit layout is one layout in both ports (SPEC B-10, ruling
  R-35): Swift PostgreSQL writes uppercase UUID TEXT ids, the split HLC
  columns and the Rust column names and iterates on the split columns; a
  Swift-layout audit table is refused at open in both ports with a fix-it
  naming `mootx01 upgrade`. Cross-port test: `scripts/pg-audit-cross-port.sh`.
- Rust PostgreSQL HLC-typed row columns read back through `HLC::from_packed`
  (they were split with a layout `HLC::packed` does not use).
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.18.0.

### 3.17.0 -- 2026-10-15

- § 2 (Rust): new `SqliteShard`, the twin of Swift `SQLiteShard`, keyed with
  the estate configuration's whole-file key as `merge_shard` attaches, so an
  estate opened with an explicit FullDatabase key can take shards; the
  cross-leg table pairs the two and the Swift-only row is gone. The
  `db.key` helpers `apply_install_encryption_to_conn` and
  `attach_with_install_key` are described as not for shards.
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.17.0.

### 3.16.1 -- 2026-10-15

- § 2: the in-transaction refusal of `merge_shard` / `mergeShard` is
  explained correctly: SQLite accepts an ATTACH inside an open transaction,
  but the merge opens its own BEGIN IMMEDIATE and the shard could not be
  detached until the outer transaction ends. Swift `mergeShard` now refuses
  before the connection is touched, as Rust does. The merge delivers no row
  change notifications. Wrappers that serve a shard-merging consumer must
  forward `merge_shard`.
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.16.1.

### 3.16.0 -- 2026-10-15

- § 2 `Storage` (Rust): new trait method `merge_shard(shard_path, copy_sql)`,
  the twin of Swift `SQLiteStorage.mergeShard(url:copySQL:)`. SqliteStorage
  overrides it; the default is `FeatureGated { feature: "mergeShard" }`. It
  lets a consuming kit merge a shard through the estate connection and its
  foreign-write gate instead of a private second connection
  (capture-lock-contention, requested by CorpusKit).
- Rust-only table: `attach_with_install_key` is for caller-owned
  connections; `merge_shard` keys from the estate configuration. Swift-only
  table: `SQLiteShard` row no longer says the merge is Rust-absent.
- § 2 SQLite backend surface: the Rust shard-merge paragraph names
  `merge_shard` and says an estate file is never written through a consuming
  kit's raw connection;
  `apply_install_encryption_to_conn` is for raw connections on non-estate
  files such as shards (superseded in 3.17.0: shards use `SqliteShard`).
- Kept at the kit's one version with PERSISTENCEKIT_SPEC 3.16.0.

### 3.15.2 -- 2026-10-15

No interface change. Kept at the kit's one version with
PERSISTENCEKIT_SPEC 3.15.2, which withdraws Known gap G-1 (ruling R-25).
The `EstateConfiguration.estateID` / `estate_id` doc comments now name the
field's real readers and say it is not the estate's identity on PostgreSQL.

### 3.15.1 -- 2026-10-14

No interface change. Kept at the kit's one version with
PERSISTENCEKIT_SPEC 3.15.1, which adds Known gap G-1 (PostgreSQL telemetry
tags unstable across opens when a caller mints a per-open estate ID).

### 3.15.0 -- 2026-10-14

PostgreSQL: one database is one estate (ruling R-10; PERSISTENCEKIT_SPEC 3.15.0,
new I-9a). Additive surface, changed backend behaviour.
- Backend entry points: new constants Swift `PostgreSQLStorage.estateSchemaName`
  (`"moot"`) and `PostgreSQLStorage.archiveSchemaName` (`"moot_archive"`), Rust
  `ESTATE_SCHEMA_NAME` and `ARCHIVE_SCHEMA_NAME` in `postgres.rs`, re-exported
  from the crate root. The PostgreSQL backend keeps its tables in `moot`, not in
  one schema per estate ID (`pk_<estate id>`); the schema paragraph states open,
  the concurrent-creator tolerance, the `search_path` pin and the `pk_<...>`
  debris rule. The schema is created on the pool's first connection, before
  any connection is handed out; `open(schema:)` / `apply_schema` runs under a
  database-scoped session advisory lock, key `0x6D6F6F746F70656E`, shared by
  both ports, so concurrent opens from either port serialise.
- `EstateConfiguration`: `estateID` / `estate_id` is not read by the PostgreSQL
  backend; the connection string names the estate (field parity table too).
- § 5: each PostgreSQL test runs in its own database built from the base URL;
  conformance factories create one per call; the reopen gate in each port;
  the concurrent-open test and the lock-key unit test in each port; the
  schema-name and concurrent-creator unit tests in each port.
- § 7 concordance: rows for the two constants and the shared lock key.

### 3.14.0 -- 2026-10-14

Synced to the code in `packages/kits/PersistenceKit` (both ports). From this
version the kit carries one version number for its SPEC and INTERFACE:
PERSISTENCEKIT_SPEC.md is also 3.14.0 (it jumps from 1.40.3). Additive.

The bulk-write and deferred-checkpoint brackets are both cited as SPEC B-24,
where the SPEC now states them; SPEC B-23 is the SQLite transaction gate.

- § 1: full Swift target and file list (seven products, including
  `SQLCipher`, `PersistenceKitReplication` and `PersistenceKitTestSupport`),
  dependencies and platforms; full Rust module list (35 public modules), the
  eight crates.io dependencies and three in-repo crates; `rusqlite` 0.31 with
  `bundled-sqlcipher-vendored-openssl` and `limits` (was given as "bundled");
  public type count 97 (was 42).
- § 2 `Storage`: added `openExisting(schema:)` (Swift-only) and
  `captureInventorySnapshot(limits:)` / `capture_inventory_snapshot`, the
  parameterless Swift form, and the protocol defaults; `datasetStore` /
  `dataset_store` corrected: PostgreSQL returns a working store in both ports
  (it was described as inheriting the `featureGated` default); Rust
  `physical_memory_bytes`.
- § 2: new `InventorySnapshot` subsection; `StorageRow` in Rust is a
  `BTreeMap` (was given as `HashMap`); `BlobStore.listKeys` / `list_keys`;
  Rust `AuditLog::row_ids_with_audit_verbs` and the Rust `AuditEvent`;
  `StorageObserver.observeBlobs` / `observeDirtyChain` with `BlobEvent`,
  `BlobChange`, `DirtyChainEvent`, Rust `observe_blobs` /
  `observe_dirty_chain` and `DirtyChainHub`; SQLite backend surface
  (`missingLadderColumns`, `replayLadder`, `mergeShard`, `normalizeGeometry`,
  `SQLiteShard`, `KeychainKeyStore`, the public geometry test hook,
  `LadderColumn` and the `SchemaDeclaration` ladder helpers, Rust twins and
  key helpers); Tier-2 note names every public symbol of the SQLite target.
- § 5: seven Swift test targets (Replication and Dataset added); test commands
  are `make test-one` (were bare `swift test` / `cargo test`); PostgreSQL
  test environment variables.
- § 7: Rust external crates listed as eight; `StorageRow`, `BlobStore`,
  `AuditLog`, `StorageObserver`, `DatasetStore` rows corrected; rows for the
  inventory snapshot, ladder repair, `openExisting`, the Rust dataset-store
  structs; Rust-only rows for `DirtyChainHub`, `physical_memory_bytes`,
  `estate_migration`, the key helpers and `test_support`; Swift-only rows for
  the erasure ledger types, `SQLiteShard`, `KeychainKeyStore`,
  `ObserverRegistryRef`, `normalizeGeometry`, the test hook and the
  TestSupport doubles; the Swift AEAD seam sits in the core target with
  `package` scope (was placed in `PersistenceKitSQLite`).
- § 8: schema gate is per-kit in both ports (the section contradicted itself);
  incremental replication source and test files listed.
- § 10: test counts and the shared `GlobalTestLock` location corrected.
- § 12: `normalizeGeometry()` and `GeometryNormalizationReport` in the
  protocol listing, defaults stated, Swift-only; a misplaced end-of-document
  marker removed.
- Corrections: the echo-suppression citations read `CONVERGENCEKIT_SPEC I-10`
  (PersistenceKit has no I-10); `InventorySnapshot.drawersTable` /
  `nodesTable` and `KeychainKeyStore.service`, `account`, `accessGroup`,
  `keyByteCount` added; the zero-limit port difference of
  `InventorySnapshotLimits` stated; SPEC rule citations added where the API
  lives (B-25 literal predicate, B-26 inventory snapshot, B-27 `openExisting`,
  B-28 snapshot registry, GC pin and erasure, B-29 shard write and merge, I-7
  ladder repair).

### 3.13.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 3.13.1 -- 2026-10-12

Combines the entries of two development lines (one to 3.13.0, the other to 1.30.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: the second line's SQLite transaction gate (SPEC B-23) and bounded IN-list helpers (SPEC B-22, renumbered from the second line's B-22 and B-21) sit beside the first line's block semantics; RowStore keeps no explicit transaction API.

### 1.30.0 -- 2026-10-09

`Storage.withBulkWrites(_:)` / `with_bulk_writes(block)` (SPEC 1.29.0, B-23 amended): the bracket bounds the automatic WAL checkpoint instead of turning it off: an enclosing deferred bracket's `walPages`, else the new constants `SQLiteConnection.bulkWriteWALPages` (Swift, module-internal to `PersistenceKitSQLite`) and `persistence_kit::sqlite::BULK_WRITE_WAL_PAGES` (Rust, `pub const`), 32,768 pages. The outermost close still runs one `wal_checkpoint(TRUNCATE)`. A deferred bracket opened inside an open bulk bracket leaves the bulk bound in place. No signature change.

### 1.29.0 -- 2026-10-09

No signature change. Rust SQLite and PostgreSQL storage create the audit index `_storagekit_audit_chrono` on open (SPEC 1.28.0, B-10), matching Swift SQLite.

### 1.28.0 -- 2026-10-08

`StoragePredicate.literal(_:)` / `StoragePredicate::Literal(Box<_>)` and `StoragePredicate.literalSQL()` / `StoragePredicate::literal_sql()`, both ports. Every exhaustive match over `StoragePredicate` gains the case. The SQLite and PostgreSQL compilers render a `literal` as `(<literalSQL()>)` and bind nothing for it; the terms around it still bind. InMemory evaluates the wrapped predicate unchanged. `literalSQL()` is the literal rendering `IndexDeclaration.predicateSQL()` already used, moved onto the predicate so the compilers share it: integer and text values only, no `in`, `like` or `not` (`invalidQuery` / `InvalidQuery`), a bad column name `invalidIdentifier`; its error text now says "a literal predicate" instead of "index predicate". Why: SQLite uses a partial index for a bound query, but it re-checks every bound term against the table row, so a count over a partial index whose key does not hold every predicate column reads one table row per index entry. Written as the same literals the index's WHERE holds, the terms are known true for every entry and are not evaluated, and the count reads the index alone. Use it only for fixed predicates: a statement is cached per distinct literal text.

### 1.27.0 -- 2026-10-08

`Storage.withDeferredCheckpoints(walPages:_:)` / `with_deferred_checkpoints(wal_pages, block)`, additive, both ports: run the body with SQLite's automatic WAL checkpoint threshold raised to `walPages` (never below the default 1000), restored however the body ends. Brackets nest (the outermost sets and restores); an open bulk-write bracket wins and hands the deferred threshold back when it closes. Defaults (InMemory, PostgreSQL, third-party conformers) run the body unchanged; `DerivationSyncStorage` and `SensitivityFilteredStorage` forward it.

### 1.26.0 -- 2026-10-08

Partial indices, additive, both ports. `IndexDeclaration` gains `predicate: StoragePredicate?` / `predicate: Option<StoragePredicate>` (Swift: defaulted `predicate:` init parameter; Rust: `with_predicate(_)` builder, `IndexDeclaration::new` leaves it `None`). When set, SQLite and PostgreSQL create the index with `WHERE <predicate>`, the predicate rendered with literals by `predicateSQL()` / `predicate_sql()` (DDL cannot bind); the subset an index predicate can hold is and/or, comparisons, null tests and the bitmap operators over integer or text values, and anything else (`in`, `like`, `not`, another value type) is refused with `invalidQuery` / `InvalidQuery`, a bad column name with `invalidIdentifier`. A query uses the index when its WHERE carries the index's own terms: SQLite matches bound parameters against those terms at prepare time, so callers keep binding values and declare the index from the same predicate value their query uses. The layout signature appends ` where=<rendered predicate>` to a partial index line; a full index line is unchanged. InMemory ignores declared indexes and answers key-equality deletes from an internal index it maintains itself. `IndexDeclaration` index DDL renderers now throw.

### 1.25.0 -- 2026-10-08

`Storage.withBulkWrites(_:)` / `with_bulk_writes(block)` (SPEC B-23), additive, both ports: a bulk-write bracket that suspends automatic WAL checkpoints for its body and runs ONE checkpoint when the outermost bracket closes. The Swift requirement carries a protocol-extension default and the Rust method a default body, both of which just run the body, so existing conformers compile unchanged; the wrapping storages (`DerivationSyncStorage`, `SensitivityFilteredStorage`) forward it.

### 3.13.0 -- 2026-10-07

New `RowKeyDerivation.uuid(fromText:)` / `parse_uuid_text` (re-exported at the crate root): the one parser for UUID
text, exactly 36 bytes, hyphenated, either case (SPEC 1.40.0 D-2, LOCUSKIT_SPEC B-7c). `deterministicRowKey` / `deterministic_row_key` pass only that text through.

### 1.24.0 -- 2026-10-07

- SQLite `transaction` semantics (SPEC B-23): Swift waits first-in first-out
  with no 60 s limit; `transactionConflict` now names a true nested
  transaction (re-entry on the same storage from inside a block) instead of a
  busy connection. No signature changes.

### 1.23.0 -- 2026-10-07

- Bounded IN-list helpers (§ 3, SPEC B-22): `InList` and the `RowStore`
  `queryIn` / `updateIn` / `deleteIn` extension in Swift; `IN_LIST_CHUNK_SIZE`,
  `in_list_chunks`, `query_in_chunks`, `update_in_chunks`, `delete_in_chunks`
  in Rust. Pinned by `InListChunkingTests` / `in_list_tests`.

### 3.12.0 -- 2026-10-06

No signature change. The protected-columns map (`rowCryptoProtectedColumnsByTable` /
`ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE`) gains `estate_preferences: ["value"]` in both ports (SPEC 1.39.0 B-12a). The column list for `drawers` now names `ssc_facts`, which the map already carried.

### 3.11.0 -- 2026-10-06

No signature change. Behaviour on PostgreSQL: a statement that fails while its rows stream raises its mapped `StorageError` from every read and write, pooled and in a block; in Swift a pooled `query`, `querySkipCorrupt`, `count`, audit `iterate` / `count` and the other read loops raised the raw driver error before. In a block it marks the transaction, as before (SPEC 1.38.0 B-2c).

### 3.10.0 -- 2026-10-06

- `RowStore.update` / `delete` are documented as returning
  the affected-row count on every backend; Swift PostgreSQL now does (SPEC B-5). No signature changes.

### 3.9.0 -- 2026-10-06

- `ISO8601.date(from:)` and `parse_iso8601` read one accept set
  (SPEC I-3, fixture `timestamp_text_refusals.tsv`); Swift parses offset forms itself, without
  `ISO8601DateFormatter`. No signature changes.

### 3.8.0 -- 2026-10-06

- `querySkipCorrupt` / `query_skip_corrupt` /
  `query_projected_skip_corrupt`: the PostgreSQL row stores skip per row in both ports, and every wrapping row
  store forwards them (SPEC I-3b). The Rust PostgreSQL blob, key, audit, count and rename reads raise
  `CorruptStoredValue` instead of panicking (SPEC I-3a). No signature changes.

### 3.7.0 -- 2026-10-06

- `ISO8601.date(from:)` and `parse_iso8601` return no instant for
  the refused forms (SPEC I-3, fixture `timestamp_text_refusals.tsv`). No signature changes.

### 3.6.0 -- 2026-10-06

- New `SchemaDeclaration.ladderEndsAtDeclaredVersion` /
  `ladder_ends_at_declared_version` (SPEC I-7). § `TypedValue`: a `json` value
  binds on PostgreSQL as its text in a JSONB parameter in both ports, and text
  that is not UTF-8 is refused; a Swift PostgreSQL read raises
  `corruptStoredValue` for a value it cannot decode, as Rust does (SPEC I-3a,
  B-21). No other signature changes.

### 3.5.2 -- 2026-10-06

- § 3: the GeniusLocusKit Rust grant writer stores native
  timestamps; its own formatter is gone. Behaviour of `Storage.open` / `migrate`
  on Rust PostgreSQL and of the Rust PostgreSQL reader changes (SPEC I-7, I-3a);
  no signature changes.

### 3.5.1 -- 2026-10-06

- § 3 names exactly which
  dates use the Rust codec. The Rust grant writer's own formatter remains, with
  a ruling open. The GeniusLocusKit recall-window bounds now use the codec. No
  API change.

### 3.5.0 -- 2026-10-06

- `timestamp::format_iso8601_whole_seconds`
  (§ 3), the tunnel ledger's whole-second form. LocusKit and GeniusLocusKit
  Rust write their text dates through `persistence_kit::timestamp` and carry
  no calendar code of their own.

### 3.4.0 -- 2026-10-06

- Rust PostgreSQL binds `Fingerprint`
  and `Array` values as Swift does (§ 3 `TypedValue`, SPEC B-21). Before this,
  they failed with a named error.

### 3.3.0 -- 2026-10-06

- The Rust timestamp codec is public as
  `persistence_kit::timestamp` (§ 3).
  - Members: `format_iso8601`, `parse_iso8601`, `clamp_round_trip_ms` and the
    two bounds.
  - The SQLite backend's private copies are gone; it calls these.

### 3.2.0 -- 2026-10-06

- Swift `ISO8601` (§ 3) is public in PersistenceKit
  core.
  - Members: `epochMilliseconds(from:)` (new), `string(from:)` and
    `date(from:)`. It moved from PersistenceKitSQLite, where it was internal.
  - Swift PostgreSQL raises `duplicateKey` for SQLSTATE 23505 and
    `appendOnlyViolation` for the append-only trigger, as Rust does
    (SPEC B-2c, error table).
  - InMemory RowStore `query` orders by the dataset sort order, and a negative
    limit means no limit (SPEC B-4).
  - No other public signature changes.

### 3.1.0 -- 2026-10-05

- `transactionEnded` / `TransactionEnded` is also
  raised on PostgreSQL (SPEC B-2c). The first failed statement of a block
  marks its transaction, and every later operation and the COMMIT are refused.
  The dataset operations name the dataset sort order (SPEC I-26) for the PK
  pre-sort, InMemory `queryRows` ORDER BY and InMemory `columnStats` min/max.
  No public signature changes. The one Swift comparator is `package` access
  (`datasetSortCompare`), not public API.

### 3.0.1 -- 2026-10-05

- Correction: the Rust PostgreSQL block row store is the transaction's own,
  uncached (the 3.0.0 entry's cache wrap is withdrawn); the Swift test seam is
  DEBUG-only and gains `injectDiskFullAtNextPreRead()`. No public signature
  change.

### 3.0.0 -- 2026-10-05

- **Breaking (Rust):** `RowStore::begin_transaction()`, `commit_transaction()`
  and `rollback_transaction()` are removed from the trait, its defaults and
  every implementation and forwarder (SqliteRowStore, CachingRowStore, and the
  LocusKit and GeniusLocusKit row-store wrappers). Every Rust transaction is a
  `Storage::transaction` block. New `with_transaction(storage, isolation,
  block, storage_error)` runs a block with the caller's error type.
- **Breaking (both ports):** `StorageError.transactionEnded(detail:)` /
  `StorageError::TransactionEnded { detail }` (SPEC B-2c); an exhaustive
  `switch`/`match` on `StorageError` needs the new case.
- Swift `CachingRowStore.transactionView(of:)`: the handle a caching storage's
  block receives. The Rust PostgreSQL block row store is wrapped in
  `CachingRowStore` when caching is on.
- Behaviour, no signature change: every backend's block handles are the
  storage's decorators over the transaction's own handles; the cache is
  evicted when a block ends, committed or rolled back; Rust SQLite
  `append_rows` reports one notification per row at commit; the
  SQLite autocommit check (SPEC B-2c).
- Test support: Swift `BlockHandleOnlyStorage`, `OuterHandleWriteInsideBlock`
  and `DecoratedTransaction` (PersistenceKitTestSupport); Rust
  `test_support::BlockHandleOnlyStorage`. `FaultingStorage` (both ports)
  decorates the block's row store. Test-only full-disk seam: Swift
  `SQLiteBackend.injectDiskFull(atWrite:)` (internal), Rust
  `SqliteStorage::inject_disk_full` (`cfg(test)` / `test-support`).

### 2.0.1 -- 2026-10-05

- § 7 concordance: the RowStore bracket difference cites its open ruling
  instead of calling itself sanctioned. No signature change.

### 2.0.0 -- 2026-10-05

- **Breaking (Swift):** `RowStore.beginTransaction()`, `commitTransaction()` and
  `rollbackTransaction()` are removed from the protocol, its defaults and every
  conformer (SQLiteRowStore, CachingRowStore). Callers use
  `Storage.transaction { }`, which the foreign-write gate covers (SPEC B-2a);
  the explicit bracket was outside it. Rust keeps its thread-owned brackets;
  the § 7 concordance row states the difference.
- Behaviour, no signature change: SQLite row change notifications (both ports)
  are delivered at commit in write order and dropped on rollback (SPEC B-2a);
  schema and dataset DDL wait for a foreign open transaction; dataset
  `appendRows` nests inside the owner's transaction (SPEC B-2a); the
  cross-storage write-order rule is SPEC B-2b.

### 1.25.4 -- 2026-10-05

- Swift `InMemoryStorage.transaction` throws `transactionConflict` (after
  rolling back) when it would commit while a nested transaction opened inside
  it is still open. No signature change.

### 1.25.3 -- 2026-10-05

- Swift `InMemoryStorage.transaction` throws `transactionConflict` for a nested
  transaction opened beside another open nested one, and for the commit of a
  nested transaction whose enclosing level already ended. Rust explicit-bracket
  commit/rollback from a non-owner thread fails with `TransactionConflict`. No
  signature change.

### 1.25.2 -- 2026-10-05

- Rust explicit brackets: a failed `commit_transaction` has already rolled its
  level back; commit/rollback from a non-owner thread is a no-op. No
  signature change.

### 1.25.1 -- 2026-10-05

- Correction: write through the transaction handle (PostgreSQL
  owner writes through `storage.rowStore` are outside the transaction); the
  Swift bracket exemption is an open conformance gap.

### 1.25.0 -- 2026-10-05

- `StorageTransaction` / `transaction`: documents SPEC B-2a.
 A foreign write waits for an open transaction
  instead of joining it; InMemory transactions serialize. Swift
  `beginTransaction()` brackets are outside the rule; Rust brackets follow it.
  No signature change.

### 1.24.1 -- 2026-10-02

- `InMemoryStorage` holds values as written and compares a `.uuid` and its
  uppercase text as one stored value (predicates and upsert conflicts),
  replacing 1.24.0's text coercion. No signature change.

### 1.24.0 -- 2026-10-02

- `InMemoryStorage` holds a `.uuid` value in a `.text` column as its uppercase
  text, as `SQLiteStorage` does: reads return `.text`, and an `upsert` of a
  `.uuid` over the row keyed by its text merges. No signature change.

### 1.23.1 -- 2026-10-02

- The row identity paragraph scopes the uppercase `.uuid` text to the SQLite
  and in-memory backends; PostgreSQL stores a `.uuid` key as native uuid. No
  signature change.

### 1.23.0 -- 2026-10-02

- `RowStore` row identity (SPEC I-28): a single-column primary key is its
  exact stored value in every backend; `InMemoryStorage` now keeps ids that
  differ only in letter case as two rows, as `SQLiteStorage` does. No
  signature change. Both ports.


### 1.22.0 -- 2026-09-28

- `SchemaOperation.rebuildTable(name:)` / `RebuildTable { name }`: the
  twelve-step SQLite table rebuild (savepoint, temporary table at the
  declared layout, copy of the shared stored columns, drop, rename,
  triggers and declared indices recreated), `ALTER COLUMN ... SET NOT NULL`
  on PostgreSQL, a no-op in memory. Both ports; pinned by
  `SQLiteRebuildTableTests` / `rebuild_table_tests`.

### 1.21.1 -- 2026-09-16

Document existing Swift geometry normalization, native-port distinctions and maintenance report semantics.

### 1.21.0 -- 2026-09-13
Added `FaultCell`, `FaultingRowStore`, and `FaultingStorage` to the Swift
`PersistenceKitTestSupport` library target and the Rust `test_support` module
(gated behind the `test-support` Cargo feature flag). These types provide a
forwarding `Storage` decorator that injects a table-level query fault on
demand, enabling fail-closed pre-read tests in kits such as GeniusLocusKit.
The types are absent from production builds.

### 1.20.0 -- 2026-09-12
Added `RowKeyDerivation` subsection to § 3 (Public functions). Documents
the public Swift `RowKeyDerivation.deterministicRowKey(from:)` and Rust
`deterministic_row_key` as the row-key derivation utility. These symbols
were always `pub`/`package`; this entry records their promotion to the
documented public surface. Contract points cross-reference SPEC § 10.

### 1.19.0 -- 2026-09-08
`KeychainKeyStore.storeKey(_ key: Data) throws` (Swift): store an existing
32-byte key under this store's account; refuses a wrong length and an
account that already holds an item. The relocation path for a moved estate
file, used by GeniusLocusKit's `EstateOpenPosture.relocateKey`. Minting stays
`loadOrCreateKey`. No Rust twin: the Rust key file moves with the directory.

### 1.18.0 -- 2026-09-06

`SchemaOperation.dropColumn` / `SchemaOperation::DropColumn` is idempotent
(spec I-7b): SQLite probes the table's columns before the statement in both
ports, Swift PostgreSQL emits `DROP COLUMN IF EXISTS`, InMemory already
removed the column only when present. The conformance runners gain the
fresh-open and populated `dropColumn` fixtures, both ports.

### 1.17.0 -- 2026-09-05

B-12a encryption seam table: `"distilled"` removed from the
protected-column list for `drawers` (schema 19 removed that column).

### 1.16.0 -- 2026-09-04
`Storage.renameSchemaKit(from:to:)` / `Storage::rename_schema_kit` and the
`SchemaKitRenameOutcome` enum (SPEC I-7a), both ports, all three backends.
The Rust trait block now lists `current_schema_version_for`, which the code
has carried since the per-kit ledger landed; the § 8 port-differences note
that called it a planned extension is corrected.

### 1.15.0 -- 2026-08-15
Corrected the residency default and documented the new admission-bound field
(RS-01). The residencyHint default was stated as `.diskBacked`/`DiskBacked`
across three locations (Rust struct description, type parity table, field parity
table); the implementation has defaulted to `.ramResident`/`RamResident` since
residency became live state. All three locations are corrected. The Swift EstateConfiguration
struct block now includes `residencyHint` and `residentIndexBudget`. The Rust
struct description now lists `resident_index_budget` as the seventh field. A
`ResidentIndexBudget` row is added to the type parity table, and a matching row
is added to the EstateConfiguration field parity table.

### 1.14.0 -- 2026-08-03
Corrected the intercepted-column contract. The at-rest wiring
section said "Column names intercepted: `content` and `keyID`", wording that
predated `distilled`, `subject` and the (table, column) map, and that
described interception by column name alone, which the seam has not done
since the table filter landed. It now names the protected columns per table,
states that interception is by (table, column) pair, and records the
inclusion rule: a table joins the map when it BOTH carries content or
content-derived text AND declares a `keyID` column, since the seam stamps
`keyID` on every row it seals. `kg_facts.subject` and dataset tables
`ds_<uuid>` are named as the two shapes deliberately outside the map, and the
dataset case is stated as a boundary rather than protection. The section also
now records that those two are not an inventory of every content-bearing
column: `corpus_documents.text` / `.dense_text` are content-derived text on a
table with no `keyID` and are at rest in the clear, an open gap tracked
separately, so Mode 2 is not an end-to-end at-rest content guarantee until it
closes. No signature or behavioural change.

### 1.13.0 -- 2026-08-03
At-rest encryption wiring table corrected: the seam runs on
insert, upsert AND update in both ports and both backends, and the
write-boundary guard rejects non-empty text in a protected column
regardless of keyID. The previous table stated the seam was "not wired to
upsert" and that update callers only touched non-content columns; both
were false.

### 1.12.0 -- 2026-08-03
Review finding `74e3b7f7e6288191ba31644e4fa4b43b`: incremental
replication no longer discards observed changes it cannot attribute to a row.
`DirtySet` now tracks dirt at three resolutions and `DirtySet.drain` returns
`DirtyDrain` rather than `[DirtyKey]` / `Vec<DirtyKey>`;
`DirtySet.restore` takes the same type. `IncrementalReplicationSession.sync`
returns the new `IncrementalSyncOutcome` instead of a bare `ReplicationCursor`,
carrying the cycle's re-scanned and unresolved tables alongside it. The audit
watermark advances only for a cycle that resolved every observed change.
`ReplicationCursor` and `ReplicationError` are unchanged. Breaking for callers
of `sync`, `DirtySet.drain`, and `DirtySet.restore` (MINOR under this
document's numbering, which tracks surface additions; the session had no
in-repo production consumers at the time of the change). The
`IncrementalSyncOutcome` row states explicitly that `unresolvable` (a table that
can never be reconciled) and `unresolved` (what one cycle failed to resolve) are
distinct terms, not synonyms.

### 1.11.0 -- 2026-07-20
Shared-content 1.1 P5: added the storage maintenance surface (§ 12):
`StorageMaintenance` protocol + phase/progress/report/error types (Swift),
`persistence_kit::maintenance` module + defaulted `Storage` trait methods
(Rust). Additive (MINOR).

### 1.10.0 -- 2026-07-20
GLK shared-content 1.1 P0: added § 11, canonical layout signatures
(`layoutSignatureText` / `layout_signature_text` + digest helpers) and
deterministic table inventories (`DatabaseInventory` / `capture_inventory`).
Cross-port DDL parity fix: Rust `ColumnDeclaration::bitmap` now mints
`DEFAULT 0` (matching Swift) and the Rust SQLite emitter renders declared
column defaults. Additive (MINOR).

### 1.9.0 -- 2026-07-16
Added `ChangeOrigin` enum (`case local`, `case syncApply`)
and `origin: ChangeOrigin` field to `TableChange` in both ports (default `.local`).
Added sync-tagged write methods to `RowStore`: `insertSync` / `upsertSync` /
`deleteSync` (Swift) and `insert_sync` / `upsert_sync` / `delete_sync` (Rust),
each with default implementations that delegate to the ordinary write paths.
These emit `origin: .syncApply` / `ChangeOrigin::SyncApply` so ConvergenceKit's
outbound observer can discard `applyInbound` writes (echo suppression, SPEC B-19,
I-10). Updated § 2 Tier 1 RowStore block and StorageObserver block; updated Rust
concordance for both.

### 1.7.0 -- 2026-07-16
MX-TAB-1: Added DatasetStore protocol and its associated types (DatasetSchema,
DatasetIndexDeclaration, ColumnStats) plus helper free functions
datasetTableName / datasetIndexName (both ports).
Added Storage.datasetStore (Swift throwing accessor) / Storage::dataset_store (Rust)
to the Storage protocol signature in § 2 Tier 1 and corrected the sub-store count
to five (rowStore, blobStore, auditLog, observer, datasetStore; StorageIntrospection
is a separate optional-capability protocol).
Added complete RowStore expansion in § 2 Tier 1: column-projecting query (query(columns:)
/ query_projected), corrupt-skip scan (querySkipCorrupt / query_skip_corrupt /
query_projected_skip_corrupt), explicit transaction boundary (beginTransaction /
commitTransaction / rollbackTransaction, no-op defaults, SQLiteRowStore overrides),
and the gated as-of temporal variants (query(asOf:) / query_as_of, etc.), all were
present in source but missing from the doc. Updated § 7 concordance RowStore row to
cover all method groups. Added § 7 "Dataset store (MX-TAB-1)" concordance subsection.

### 1.6.0 -- 2026-06-28
SECFIX-WS2-PK: Added `StorageError.invalidIdentifier(name:)` /
`StorageError::InvalidIdentifier { name }` to the public error enum in both
ports (§ 4). The case was introduced by an earlier change but missing from this
document. Thrown by `insert`, `upsert`, `update`, and `queryProjected` when a
caller-supplied column name falls outside `[A-Za-z_][A-Za-z0-9_]*` (SPEC
I-21: CAND-047). Also documents SPEC I-22 (CAND-052): SQLite backend refuses
a symlink at the DB path and sets 0600 on newly-created estate files.

### 1.5.0 -- 2026-06-25
Additive (the recall-driven dreaming contract Decision 7, T3): `EstateConfiguration.queueSibling(filename:)`
(Swift `throws`) / `queue_sibling(&self, filename:)` (Rust `StorageResult`).
Derives a sibling-DB config for the per-estate queue: for a `.sqlite` estate, a
`.sqlite` config at the same directory with the leaf replaced by `filename`,
**carrying the estate's `encryptionConfig` verbatim** (the queue DB is encrypted
with the same key); InMemory → InMemory sibling; PostgreSQL → throws/returns
`StorageError.featureGated` (deferred to the the recall-driven dreaming contract Postgres pass). The sibling
estate-id is derived deterministically (XOR-fold of the filename into the parent
UUID: byte-identical across ports), no `UUID()`/random. Lets mootx01 open the
one encrypted per-estate `queue.sqlite`.

### 1.4.0 -- 2026-06-21
NT-DOC-1: Added 12 concordance rows for the node-integrity contract node-tree migration types. New
`### Hash-on-write decorator` subsection documents `HashingRowStore`,
`HashOnWriteConfig`, `ContentHashProvider`, `HashParentChainProvider`, and
`DirtyChainEvent` (Swift+Rust, 5 rows). Expanded `### Swift-only types` section
with `ErasureLedgerEntry`, `ErasureOverlay`, `ErasureOverlayConfig`, `GCPin`,
`SnapshotId`, `SnapshotRecord`, and `SnapshotAttestation` (7 rows; latter two
include layering note documenting that Rust counterparts currently reside in
`LocusKit/merkle_rollup.rs`, a recorded parity debt).

### 1.3.0 -- 2026-06-20
Added `ParentChainProvider` to the § 7 concordance table (new public
typealias/type alias). Updated the `CachingRowStore` row to document temporal key
isolation (SPEC B-16), the `ParentChainProvider` callback contract (SPEC B-17),
and the Swift vs Rust constructor shape difference (`init` default-nil param vs
`new`/`with_parent_chain` two-constructor pattern).

### 1.2.0 -- 2026-06-20
Added `ColumnRole` enum (`createdHlc`/`CreatedHlc`,
`tombstonedHlc`/`TombstonedHlc`) and `role: ColumnRole?` field on
`ColumnDeclaration`. Added three as-of temporal query default methods to
`RowStore` (`query(..., asOf:)` / `query_as_of`, projected and skip-corrupt
variants). Added three error cases to `StorageError`: `corruptStoredValue`,
`invalidConfiguration`, `featureGated` (the latter gates the as-of query
surface per the node-integrity contract §17). Updated § 7 parity table: `StorageError` fifteen
cases; `ColumnDeclaration` includes `role`; new `ColumnRole` row; `RowStore`
notes as-of default methods.

### 1.1.1 -- 2026-06-18
Mode 3 is SQLCipher on every platform (CommonCrypto on Apple, implemented).
Added the Swift key API: `EstateEncryptionConfig.fullDatabase(key:)` and
`KeychainKeyStore` (the Apple per-install key source).

### 1.1.0 -- 2026-06-17
Planned encryption lockdown. Documented Mode 3 (`fullDatabase`) as whole-file
encryption (SQLCipher on Rust, Apple Data Protection on iOS), not per-row.
Added the Rust key-source surface: `EstateEncryptionConfig.full_database_with_key`,
`ensure_install_key`, `INSTALL_KEY_FILE`. Scoped the cross-port at-rest
byte-compatibility note to Mode 2; Mode 3 parity is behavioral.

### 1.0.1 -- 2026-06-15
Completed Swift/Rust concordance table in § 7: added core protocol and value type rows (Storage, StorageTransaction, IsolationLevel, RowStore, RowKey, StorageRow, RowHandle, BlobStore, BlobKey, AuditLog, StorageObserver, StorageEvent, TableChange, BlobEvent, BlobChange, NoOpObserver, TypedValue, Column, ColumnType, StoragePredicate, OrderDirection, OrderClause, SchemaDeclaration, TableDeclaration, ColumnDeclaration, IndexDeclaration, Migration, SchemaOperation, GeneratedColumn, GeneratedExpression, EstateConfiguration, BackendConfiguration, NovelTokenTaggerChoice, StorageError, InMemoryStorage, SQLiteStorage, PostgreSQLStorage, StorageStats, StorageIntrospection); added replication module rows (ReplicationCursor, ReplicationError, DirtySet, IncrementalReplicationSession, BlobDirtySet/BlobDirtyAccumulator, EstateCacheConfig, CachingRowStore, CacheInvalidator); documented DirtyKey as Rust-only and StorageReplicator as Swift-only with justification.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from PERSISTENCEKIT_SPEC.md on 2026-11-11

### 11.4.1 -- 2026-11-10

pk-pg-text-range-bytes-docs (orc)

### 11.4.0 -- 2026-11-08

Addition, MINOR (VERSIONING.md § 3.3; pk-pg-text-order-bytes, S-432 item 5). In both ports, PostgreSQL RowStore `query` ORDER BY on a declared or generated text column uses `COLLATE "C"` for stored-byte order, independent of database collation. In a UTF8 database, plaintext text order matches InMemory and SQLite. Mode 2 protected columns order by stored ciphertext. Tables without a declaration and columns absent from the declaration use database collation; non-text columns are unchanged. A default-collation index does not serve this ORDER BY; the planner may sort instead, with no index change. Twin tests: `liveTextOrderByIsByteOrderUnderAnICULocale` / `live_text_order_by_is_byte_order_under_an_icu_locale` and `liveNonTextOrderByRunsUnderAnICULocale` / `live_non_text_order_by_runs_under_an_icu_locale`. No signature, type, protocol or schema change; no migration. Consumer action: none; a PostgreSQL estate created with a non-C collation now returns text ORDER BY in byte order. PERSISTENCEKIT_INTERFACE is also 11.4.0.

### 11.3.2 -- 2026-11-07

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3). Corrects Rust PostgreSQL test CREATE and cleanup connection pooling and retry. Test-support lifecycle only; public signatures, production behaviour and schema unchanged. PERSISTENCEKIT_INTERFACE is also 11.3.2.

### 11.3.1 -- 2026-11-06

The backend-conformance run in each port reuses one PostgreSQL database, resetting non-system schemas other than `public` before each factory call; I-9a and C-8 describe that test isolation.

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3). Rust PostgreSQL test guards queue cleanup without waiting on one process-wide pool with up to 32 concurrent DROPs, each on its own admin connection. Names carry the process pid; first create queues a dead-pid sweep covering both ports' pid-qualified names. A nonblocking session advisory lock spans its queued DROPs to prevent duplicate sweeps across processes. As in Swift, a pid counts as dead only when `kill(pid, 0)` fails with `ESRCH`, so live and unqueryable pids keep their databases; names without a pid are untouched. Cleanup unfinished at process exit is left for a later process's sweep, which queues a best-effort DROP only for a confirmed-dead pid. DROP and sweep diagnostics include debug-form underlying causes. Test-support lifecycle only; public signatures, production behaviour and schema unchanged. PERSISTENCEKIT_INTERFACE is also 11.3.1.

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3). Swift PostgreSQL test cleanup runs up to 32 concurrent DROPs on one process-wide background dropper so they share forced checkpoints. Cleanup unfinished at process exit is left for a later process's first-create sweep, which queues a best-effort DROP only once the pid is confirmed dead (`kill(pid, 0)` fails with `ESRCH`); each admin connection closes on every path. Direct `drop` remains awaited. Rust queues its cleanup the same way (paragraph above); its test database names carry 32 hex digits. Test-support lifecycle only; public signatures, production behaviour and schema unchanged. PERSISTENCEKIT_INTERFACE is also 11.3.1.

Correction, PATCH (VERSIONING.md §§ 1.3, 3.3; S-382 item 3). § 3 and I-9a no longer say a later process's sweep removes unfinished drops: a later first-use sweep queues a best-effort DROP only for a database whose pid is confirmed dead, and leaves live pids, unqueryable pids, this process and names without a pid alone. § 3 states Rust's pid probe as Swift's rule, `kill(pid, 0)` failing with `ESRCH`. B-12's coverage statement records Rust's twins of Swift's read-only open and load-or-create-key refusal tests (`read_only_open_is_refused_after_a_failed_initialisation`, `load_or_create_key_preserves_sqlite_initialisation_refusal`). The production-exclusion reading identifies the Rust storage-open refusal twin as a routing test, not a forward test. It keeps the connection reopen and geometry reopen refusal tests Swift-only, because Rust has neither path. It records the custody first-key refusal test as without a twin, because Rust's `create_install_key` returns `MigrationError`, not `StorageError`. Test-support and coverage statements only: no production signature, schema or production dependency change; no consumer action. PERSISTENCEKIT_INTERFACE is also 11.3.1.

### 11.3.0 -- 2026-11-06

Addition, MINOR (R-326, S-350, S-377). Keychain item calls use a testable backend so tests run production custody logic without Keychain access. PERSISTENCEKIT_INTERFACE is also 11.3.0.

### 11.2.0 -- 2026-11-05

Addition, MINOR (R-259 item 4, S-168, S-84; K-774; VERSIONING.md §§ 1.2, 3.3). Rust exports the PostgreSQL test switch through `persistence_kit::pg_test_support`, gated by `pg-test-support`; § 3 states the ports' different skip reporting and the required-run failure, and the 9.6.0 entry's claim that a live test never passes without having run is qualified as Swift-only (K-774). No production signature, schema or production dependency change. Consumer action: none for an existing caller; a consumer copying the switch, including LocusKit and others, may switch to the export. PERSISTENCEKIT_INTERFACE is also 11.2.0.

### 11.1.1 -- 2026-11-05

Correction, PATCH (K-625, review finding F-1; VERSIONING.md § 3.3). B-12's coverage statement records Rust's end-to-end storage-open refusal twin and names Swift's connection reopen, geometry reopen, read-only open and custody mint-scan refusal tests as still without Rust twins. Coverage statements only: no behaviour, requirement, signature, type, protocol or dependency change; no consumer action. PERSISTENCEKIT_INTERFACE is also 11.1.1.

### 11.1.0 -- 2026-11-04

Additive, MINOR (pk-update-carries-row, S-245, K-481, S-298, S-305). Updates can carry values on SQLite and PostgreSQL in both ports; pairing or decoding failures may leave them nil. K-481 is closed: SQLite uses the delete key rule for updates. Values, when present, are the statement's row, which is what `RETURNING` yields; writes made by triggers are not in it. Triggers and foreign-key actions (for example a self-referencing `ON UPDATE CASCADE`) installed by custom migration SQL that suppress or rewrite rows of an observed table are outside the observer contract (S-298, S-305): no observer guarantee holds for those rows, their `values` may be nil, and the write is not refused. Incremental replication re-scans on updates with unknown changed columns or a primary-key column among them. No signature change; consumers that read update values can receive the row. PERSISTENCEKIT_INTERFACE is also 11.1.0.

### 11.0.0 -- 2026-11-04

MAJOR. A projected read that names a column the table's declaration does not declare now fails the whole read, strict and lenient, before any SQL is issued on a row store (and before the row SELECT on a dataset `queryRows`), with the new `StorageError.undeclaredColumn(table:column:)` (Rust `StorageError::UndeclaredColumn { table, column }`; message `projected read refused: table <table> does not declare column <column>`). The rule covers SQLite, PostgreSQL and InMemory in both ports, pooled and transaction-scoped, through `CachingRowStore` and `HashingRowStore`, and the dataset `queryRows` / `query_rows` with a non-empty column list (I-3b, B-18, S-190). Before this, such a read was not refused: a named undeclared column was read or silently dropped, depending on the backend. The new case extends an exhaustive public enum in both ports (Rust has no `#[non_exhaustive]`), which is why the class is MAJOR (§ 6, R-272 precedent). A read that names only declared columns, an empty or nil list, and a table with no declaration are unchanged. The Rust InMemory row store now overrides `query_projected` and `query_projected_skip_corrupt` instead of using the trait default; a declared name returns the same rows. The Swift InMemory lenient projected scan is the `RowStore` protocol default, which calls the InMemory `query(columns:)` override, so the refusal reaches it. A PostgreSQL or InMemory dataset with zero declared columns refuses every non-empty projected name, in both ports; a full read of it (`nil` or an empty list) is not refused. SQLite cannot create a zero-column dataset. Consumer action: an exhaustive `switch` over `StorageError` gains an arm for `undeclaredColumn`, and a projection that names an undeclared column must name declared columns instead. PERSISTENCEKIT_INTERFACE is also 11.0.0.

### 10.3.0 -- 2026-11-04

Additive, MINOR (S-84 as amended, S-111, S-114, S-133, S-279; VERSIONING.md §§ 1.2, 3.3). A new test-gated entry point, with no production signature, schema or production dependency change in either port. § 3 records the separate DEBUG-only Swift `PersistenceKitSQLiteTestSupport` product, which only test targets link and whose Release build exports nothing, and Rust's `test-support = ["estate-encryption/test-init-seam"]` feature, which re-exports `SqliteInitializeOverride` and `with_sqlite_initialize_override` unrenamed through `persistence_kit::test_support`. The Rust feature is off by default, is enabled only in consumer `[dev-dependencies]`, and needs debug assertions. Every open reads the recorded production result first; the override replaces only the real open path's refusal decision and fabricates no error above it. An override caches its rc, scoped installation restores the previous scope, and the Swift async overload uses `nonisolated(nonsending)` without an `isolation:` parameter. The Swift TaskLocal and Rust thread-local scopes differ by design. The forward reaches B-35's admission open as it reaches every routed open. The Swift `throwingInnerScopeRestoresTheOuterSeam` and Rust `throwing_inner_scope_restores_the_outer_seam` tests cover restoring the outer seam after an inner throw/panic; Swift `asyncScopeRestoresTheOuterSeamWhenTheOperationThrows` covers async-throwing restoration. Rust forward tests use R-14 twin names. PersistenceKit's TESTING document states the production-exclusion proof split cited in § 3 (S-279), including the zone checks and integration-only named-product inspection. Consumer action: none for an existing caller. A consumer that needs the seam adds PersistenceKit's test-support product to its test targets (Swift) or enables `persistence-kit/test-support` in `[dev-dependencies]` (Rust), and imports nothing from EstateEncryption. Rust has no end-to-end twins of the Swift-only real-failure tests; its tests cover error mapping, the shared rc-21 Display vector, a healthy open through the PersistenceKit open function, and routed-open vectors through the test-support forward. PERSISTENCEKIT_INTERFACE is also 10.3.0.

### 10.2.0 -- 2026-11-04

Addition, MINOR (S-228, S-229; VERSIONING.md §§ 1.2, 3.3). New B-35: the admission open, one concrete SQLite member in both ports, not a `Storage` protocol member; PostgreSQL and InMemory are unchanged. Swift `SQLiteStorage.admit(configuration:) throws -> SQLiteStorage?`, `public let admittedFileState: SQLiteEstateFileState?`, `activate() async throws`, and the enums `SQLiteEstateFileState` (`empty`, `plaintext(journal:)`, `ciphertext`) and `SQLiteJournalFormat` (`rollback`, `wal`). Rust: `SqliteStorage::admit(config) -> StorageResult<Option<SqliteStorage>>`, `admitted_file_state()`, `activate()`, and `SqliteEstateFileState` and `SqliteJournalFormat`, re-exported at the crate root. `admit` opens an existing estate file read-write without the create flag, runs no SQL before the connection's settings, classifies the file through the connection's own file handle, decides the key with the load-only rule of B-12 (Swift the configured key; Rust the configured key or `read_install_key`, never minting, restoring or writing a key or backup record), runs `PRAGMA key` and the cipher check as the first SQL, sets `query_only`, and classifies the file under a shared lock. It returns `nil` / `None` when nothing is at the path, and writes nothing. A zero-length main file beside a `-wal` that is not empty is refused with `backendUnavailable` / `BackendUnavailable`, decided by `lstat` before any SQL. Both ports run the second zero-length-main-beside-WAL check before the key decision. Until `activate()`, both ports explicitly check the open phase before every write, including no-op writes (an empty dataset append, an empty audit batch and dataset DDL that would change nothing) and transactions, whose callback does not run; schema DDL, the shard merge, both checkpoint brackets, maintenance and, in Swift, geometry normalization are refused; `admittedFileState` keeps reporting the state found after activation. A refused admission leaves the main file and any existing `-wal` byte-identical (S-228 Q1; the fix for K-746 for callers that open through `admit`). The busy timeout is converted to whole milliseconds without a trapping conversion for every open of both ports, and the ordinary constructors keep their setup order. Exclusive create (S-228, S-229, S-257) is not delivered: no public member, no outcome and no export. Its design obligations stay open, as B-35 states under *Deferred: exclusive create*. No `StorageError` case is added. Consumer action: none for a caller that does not use `admit`; a caller that opens a file another connection may hold adopts `admit` in its own change. PERSISTENCEKIT_INTERFACE is also 10.2.0.

### 10.1.0 -- 2026-11-03

Addition, MINOR (VERSIONING.md §§ 1.2, 3.3). A kit ID must be non-empty, and every byte of its UTF-8 form must be in `0x21` through `0x7E` inclusive: printable ASCII with no space. I-21 states the rule. Every registration entry checks it after the table, column and index name walk and before any backend work: `open(schema:)`, `openExisting(schema:)` and `migrate(to:)` on every backend in both ports, and SQLite `replayLadder`. `renameSchemaKit(from:to:)` checks both the old and the new ID; I-7a states the rename rule. A refused ID throws `constraintViolation`, before any ledger lookup, DDL, registration, rename or write admission, and never surfaces as `noRow` or `conflict`. A refused call leaves the ledger, declarations, kit ownership, rows and notifications unchanged; the row-store cache follows B-13 and B-14. `validateTableNames()` / `validate_table_names` also throws `constraintViolation` for an invalid kit ID, after the name walk has passed; an invalid table, column or index name still throws `invalidIdentifier` first. The check does not normalize Unicode, trim whitespace or change `String` equality. Kit IDs are not SQL identifiers, so punctuation, including `!` and `~`, is valid. No signature, error case, schema or stored data changes, and nothing is migrated or rewritten. Existing production kit IDs satisfy this rule, so no consumer migration or stored-data rewrite is required. New kit IDs must satisfy the rule before registration or rename. PERSISTENCEKIT_INTERFACE is also 10.1.0.

### 10.0.0 -- 2026-11-03

Breaking, MAJOR (pk-repair-now, S-274 with its item 5, S-271, K-803; VERSIONING.md §§ 3.3, 5; R-272: a required argument on a public entry is MAJOR). The explicit audit repair takes its instant from the caller. Swift `repairAuditChronology()` becomes `repairAuditChronology(now: Date)`, and Rust `repair_audit_chronology()` becomes `repair_audit_chronology(now_ms: i64)`, a signed Unix epoch in milliseconds. `now` is required, with no default argument and no overload or bridge that keeps the old no-argument signature. The repair reads no wall clock. The S-271 replacement stamp for each sentinel `applied_at` is `now` formatted by the canonical ISO 8601 formatter; existing nonzero ledger instants are converted from their stored values, not from `now`. A second repair, with any valid `now`, keeps the first stamp and performs no UPDATE and no file write. A `now` whose canonical format is `1970-01-01T00:00:00.000Z` is refused by both entries, in both ports, as `invalidConfiguration` before any mutation, on every call (item 5). There is no clock fallback and no marker. Unchanged: the atomicity, observers, rollback, refusals, recovery, full-width preservation, absent-ledger and signed-millisecond conversion rules of the 9.9.0 repair. Ordinary open is unchanged: it still runs its own copy of the older-schema steps, and its clock use and conversions are not touched by this version. Consumer action: every caller must pass `now`; a call without it no longer compiles. The mootx01 upgrade integration must adopt the required argument. This version does not deliver that adoption. PERSISTENCEKIT_INTERFACE is also 10.0.0.

### 9.9.0 -- 2026-11-03

Addition, MINOR (pk-open-no-hlc-migration, S-119, S-151, S-271; VERSIONING.md §§ 1.2, 1.4, 3.3). The explicit audit repair, `repairAuditChronology()` / `repair_audit_chronology` (B-10), now carries the older-schema steps that the ordinary open runs for an audit table written before them. In one transaction it adds `reason` and any missing `physical_time`, `logical_count` and `node_id`, restores rows from the packed `hlc`, normalizes `_storagekit_migrations.applied_at` and drops the packed-`hlc` indices. On the first call an INTEGER 0 or epoch TEXT `applied_at` takes one repair timestamp, and a second call writes nothing. The refusal for a missing required column narrows to `event_id`, `hlc` and `row_id`. The refusals for a non-INTEGER packed `hlc` and for a missing audit table are unchanged. The report still counts restored rows and rebuilt chronological indices only. Ordinary open is unchanged in this version: it still runs its own copy of those steps and does not run the repair. The repair gains capability on an existing public operation, so the bump is MINOR. Consumer action: none in this version. Once a later change retires the ordinary-open copies, `mootx01 upgrade` must call the repair before the estate's first schema open. PERSISTENCEKIT_INTERFACE is also 9.9.0.

### 9.8.0 -- 2026-11-03

Addition, MINOR (S-243, S-252; VERSIONING.md §§ 1.2, 3.3). A new `Storage` member in both ports, `hasNoTables()` / `has_no_tables()` (B-34), answers whether the database holds no table. It is a read-only storage fact and does not read the schema-version ledger: a database with tables and no ledger is not empty. SQLite counts every `main.sqlite_master` row of type `table`, internal and generated tables included. PostgreSQL counts ordinary, partitioned and foreign tables in every user schema of the database, so `moot`, `public`, `moot_archive` and `pk_` schemas all count, and views, materialized views, sequences and indexes do not. InMemory counts its ledger, its ordinary and dataset tables, and two virtual tables, blob and audit, which exist once a successful blob put (zero bytes included) or a non-empty audit append has materialized them; they stay after their last value is removed, and rollback restores their existence at entry. A catalog or state failure throws and is never read as empty. The protocol default throws `featureGated("hasNoTables")`, and a `Storage` that wraps another must forward it. I-1 and § 2 name the member; B-32 is unchanged. Consumer action: none for a caller that does not use the member. A wrapping `Storage` that does not forward it answers `featureGated`. PERSISTENCEKIT_INTERFACE is also 9.8.0.

### 9.7.1 -- 2026-11-02

Bug restoration, PATCH (K-785, S-261; VERSIONING.md §§ 1.3, 3.3). I-26 (§ 4) states the numeric rule the InMemory predicates follow in both ports, as SQLite does. Swift and Rust had compared an int against a float, and a NaN operand, differently from SQLite and from each other. Now an int and a float compare by exact numeric value, and a scalar NaN on either side is NULL: `eq`, `neq` and the orderings are UNKNOWN against it and match no row. A non-empty `in` is UNKNOWN for a NaN column or an unmatched list containing NaN; another matching member makes it TRUE. An empty `in` list is FALSE. Array elements, the upsert conflict search, explicit NULL, `like` and the bitmask tests keep their existing behaviour. The restoration corrects behaviour the spec already required under I-1 and I-5, so the bump is PATCH. Non-numeric pairs are unchanged and their cross-port parity is not claimed. No signature, type or protocol change and no consumer action. PERSISTENCEKIT_INTERFACE is also 9.7.1.

### 9.7.0 -- 2026-10-29

Addition, MINOR (S-233). I-5 (§ 4) now states the NULL rule every backend applies to `StoragePredicate`, in both ports: SQLite, PostgreSQL and InMemory, the dataset store included, evaluate predicates with SQL three-valued logic, and a column absent from a row is NULL. A comparison (`eq`, `neq`, `lt`, `lte`, `gt`, `gte`) with a NULL column or a NULL operand is UNKNOWN, so `eq(col, NULL)` and `neq(col, NULL)` match no row. An empty `in` list is false; otherwise a NULL column is UNKNOWN, a NULL member never matches, the other members still do, and a non-null value matching no member of a list holding NULL is UNKNOWN. `like` and the bitmap operators on a NULL column are UNKNOWN. `not` keeps UNKNOWN; `and` and `or` follow SQL's truth tables. A row matches a query, count, update, delete or dataset `queryRows` only when the predicate is true. `isNull` / `isNotNull` are the explicit NULL tests; `or([neq(col, x), isNull(col)])` keeps the NULL rows beside a comparison. SQLite and PostgreSQL already behaved this way; InMemory now follows the rule in both ports; before, depending on port and store, `eq(col, NULL)`, an `in` list holding NULL, `neq`, the orderings and the dataset store's `bitmaskNone` could match a NULL or absent column, and `not` over a term on such a column matched it. B-6, B-30, C-2 and the I-26 note on the InMemory dataset predicates cite the rule; that I-26 note also states, per port, how those predicates compare two non-null values, a statement of existing behaviour. No signature, type or protocol change. Consumer action: an InMemory caller that relied on a NULL row matching `eq(col, NULL)`, `neq`, an ordering or a `not` writes the NULL test out. PERSISTENCEKIT_INTERFACE is also 9.7.0.

### 9.6.1 -- 2026-10-29

PATCH. The InMemory backend, in both ports, keeps an equality index over each table's primary-key columns, its unique-constraint columns and every column of every declared index (composite, partial and unique included, each column indexed on its own), holding Text and Uuid values (a Uuid as its uppercase text). Declared indexes are registered on every open and migrate after the ladder, including an open at the current version, and by `addIndex` / `dropIndex` hops; an index on a table that does not exist is skipped. InMemory still creates no SQL index and does not enforce the uniqueness of a unique declared index. Row-store query, count, update and delete whose predicate is an equality or an IN list on an indexed column with Text or Uuid operands, that form inside any number of literal wrappers, or an AND with a conjunct of one of those forms (nested ANDs included; the first conjunct the index answers supplies the candidates) take their candidate rows from the index and evaluate the full predicate on each; every other predicate (OR, NOT, inequality, orderings, null tests, LIKE, the bitmap operators, an equality on any other operand type) evaluates every row. The upsert conflict search takes its candidates from the first conflict column that is indexed and whose written value is Text or Uuid, else scans. Observable results are unchanged: the same rows, counts, change notifications, errors, rollback and snapshot behaviour; the Rust port returns rows and notifications in the same order as a scan, and Swift row order without ORDER BY stays unspecified. I-7 (§ 4) and the § 5 partial-index note state this. No signature, type or protocol change; no consumer action. PERSISTENCEKIT_INTERFACE is also 9.6.1.

### 9.6.0 -- 2026-10-29

Addition, MINOR (R-259 item 4, S-168). § 3 now states the one rule both ports' live PostgreSQL tests decide by, replacing "return early when it is unset". A non-empty `POSTGRES_TEST_URL` (Swift) / `PERSISTENCEKIT_PG_URL` (Rust) runs the test. With the URL unset or empty, `POSTGRES_TEST_REQUIRED` set to exactly `1` fails the test, and any other value records a skip (Swift cancels the test; Rust prints a skip line and returns without asserting). A live test never passes without having run (K-774, corrected in 11.2.0: true for Swift, whose cancelled test is reported skipped; a Rust skip returns and cargo counts it as passed, so only its skip line records it). After `make pg-up`, make runs export `POSTGRES_TEST_REQUIRED=1`. No storage behaviour changes. PERSISTENCEKIT_INTERFACE is also 9.6.0.

### 9.5.0 -- 2026-10-28

Additive, MINOR (Rust only). B-12 names the SQLite open's install key path test, `install_key_path_occupied(directory: &Path) -> bool`, now public in `encryption` and at the crate root with no behaviour change (ruling R-32). The R-32 table cites it in the `Plaintext` and `Absent` / `Empty` rows, and a paragraph before the table states its semantics: lstat of `<directory>/db.key`, a link not followed; anything there, or an inspection error other than not-found, is `true`; not-found is `false`; `directory` is not normalised and an empty path behaves as `.`; the answer is a snapshot. It is not EstateEncryption's `InstallKeyPathOccupied` (K-3). Swift is unchanged and has no twin: Swift PersistenceKit reads no key file. PERSISTENCEKIT_INTERFACE is also 9.5.0.

### 9.4.1 -- 2026-10-28

Correction, PATCH. B-33 rule 3 now states the width a stored ledger version is read at, which 9.4.0 left out. Swift SQLite reads a stored INTEGER as `Int` (64-bit) exactly, since a Swift open stamps any `Int` version; only a non-INTEGER storage class throws. Rust SQLite reads it as `i32` and throws `BackendError` ("`_storagekit_migrations.version for kit <kit> is outside the i32 range: <stored>`") on a stored INTEGER outside that range. PostgreSQL in both ports throws `corruptStoredValue` / `CorruptStoredValue` on a value that does not read as a signed 32-bit integer. Nothing is truncated. The ports agree on every version a Rust declaration can hold; the one width difference is a SQLite version outside `i32`, which only Swift can write, and which reads on Swift and is an error on Rust. I-1 states that difference, I-7 lists the value a port cannot read at its width among the failures that are never read as 0, and the B-33 paragraph on `open` and `migrate` covers it: an open over such a row throws and leaves the row unchanged. The no-argument `currentSchemaVersion()` is unchanged. PERSISTENCEKIT_INTERFACE is also 9.4.1.

### 9.4.0 -- 2026-10-28

Additive, MINOR. A new `Storage` member in both ports, `schemaLedgerVersion(for:)` / `schema_ledger_version_for(kit_id)`, returns the new enum `SchemaLedgerVersion` (`absent` / `Absent`, `version(Int)` / `Version(i32)`) and reports whether the schema-version ledger exists and, when it does, the version it holds for the kit (B-33, S-195). Absent means the ledger table does not exist: SQLite `_storagekit_migrations` in `main`, PostgreSQL `_storagekit_meta` as an ordinary or partitioned table, and on InMemory no `open` or `migrate` on the instance has passed validation. A present ledger with no row for the kit answers version 0; every other failure throws; the call creates nothing. Its protocol default throws `featureGated("schemaLedgerVersion")`, and a `Storage` that wraps another must forward it. `currentSchemaVersion(for:)` / `current_schema_version_for` now reads an absent ledger as 0 on every backend in both ports and throws every other failure (I-7, B-33): Swift SQLite and PostgreSQL in both ports threw on an absent ledger, and Rust SQLite read every failure as 0. A SQLite ledger version that is not an integer now throws `backendError` in both ports instead of reading as 0. The no-argument `currentSchemaVersion()` is unchanged. I-1 states that the backends agree on the ledger fact, and B-27 names B-33 for the ledger definition. PERSISTENCEKIT_INTERFACE is also 9.4.0.

### 9.3.0 -- 2026-10-28

Additive, MINOR. Two `Storage` members are new in both ports. `tableExists(_:)` / `table_exists(name)` (B-32) answers whether a base table of that name is in the backend's catalog, independent of the declarations. It refuses an invalid identifier and a name under the reserved `_storagekit_` prefix before any SQL, and it throws any failure other than absence instead of answering false. Its protocol default throws `featureGated("tableExists")`. `openExisting(schema:)` / `open_existing` (B-27) is implemented on every backend in both ports: Swift had it on SQLite only and Rust had no counterpart. It validates the declaration against the estate (the ledger version, and every declared table and column at its native type) and registers the declarations under each backend's registration rule, with no DDL of its own, no write and no undo entry. The ledger is read explicitly in both ports: a missing ledger table or an unknown kit reads as version 0, and any other ledger read error is thrown. PostgreSQL compares the catalog's `format_type` spelling per `ColumnType`, so every column type `open` creates is accepted. On SQLite, in both ports, registration is not a gated write: it does not wait for another task's or thread's open transaction, and a registration made after a transaction began survives that transaction's rollback, because an undo restores an earlier declaration only while the registry still holds what that transaction wrote. B-27 and B-32 state beside the calls that PostgreSQL's pool creates the estate schema `moot` on its first connection for every operation (I-9a), so neither call issues DDL of its own. Undeclared reads are unchanged, so `*` is still read only for an undeclared table. Existing callers need no change. A conformer that wraps another `Storage` must forward both members; the test-support wrappers do. PERSISTENCEKIT_INTERFACE is also 9.3.0.

### 9.2.1 -- 2026-10-28

PATCH. The InMemory backend keeps an internal index over each declared primary-key column, in both ports. A row-store delete whose predicate is an equality or an IN list on such a column with Text or Uuid operands, that form inside any number of literal wrappers, or an AND with a conjunct of one of those forms (nested ANDs included; the first conjunct the index answers supplies the candidates), takes its candidate rows from that index and evaluates the full predicate on each; every other delete predicate, including OR and NOT, evaluates every row. Observable results are unchanged: row counts, change notifications, errors and rollback behaviour. Declared indexes, including partial indexes, are still ignored by InMemory. No signature, type or protocol change; no consumer action. PERSISTENCEKIT_INTERFACE is also 9.2.1.

### 9.2.0 -- 2026-10-28

MINOR. The projection rule and the decorator forwarding are stated as requirements in I-3b. No requirement is removed, and no signature, type, protocol or dependency change; no consumer action. (1) Projected reads (I-3b, "Projected reads"): `nil` or an empty list is a full read, with the same rows as `query`, on every backend, pooled and transaction-scoped, in both ports. A non-empty list returns only the named columns. A projected read selects and decodes only the named columns, plus the protected key metadata, which is returned only when named; an unprojected read decodes full rows. On the SQLite and PostgreSQL row stores, an undecodable value in an unnamed column neither fails a strict projected read nor makes a lenient projected scan skip or count the row. (2) The protocol and trait defaults are stated as full-row reads: the Swift `RowStore` default ignores the list, and the Rust trait default reads the full row and keeps the named keys. (3) "Wrappers forward" (I-3b): `CachingRowStore` and `HashingRowStore`, in both ports, forward a projected strict read with the columns unchanged, and `CachingRowStore` never admits a projected result to its hot tier. (4) The dataset `queryRows` rule (B-18): `columns` nil or empty returns all columns. PERSISTENCEKIT_INTERFACE is also 9.2.0.

### 9.1.4 -- 2026-10-27

Documentation wording only, PATCH. No behaviour, requirement, signature, type, protocol or dependency change; no consumer action. Finding ids, ruling ids, version numbers, dates and behaviour statements are unchanged. Attribution labels and personal names in the history are removed or replaced by the finding or ruling id. (1) The 1.24.1 to 1.24.4 bullets carry B-2a as their only label and name no one. The 1.25.1 to 1.25.4, 1.26.1 and 1.26.3 bullets begin "Correction:". The 1.25.0 entry (2026-10-05) drops the name before its findings F6 and C6, and the 1.28.0 entry (2026-10-06) drops the name in parentheses from two bullets. (2) The F-1 and F-2 citations name no one: in B-12 "The SQLite open entry point" (F-2 in its body, F-1 in its Coverage paragraph) and in the 9.0.0 entry (both). The B-12 estate-directory paragraph now says "callers in other kits", and B-12b Residuals drops a person's name from its kg_facts item. (3) The 8.4.1 and 8.1.4 entries cite K-329 and K-190 by id alone. (4) The 7.7.0 entry states the 8.0.0 versus 7.7.0 split by ruling R-81, calls its change additive, and drops the issuer's name. The 3.23.0 entry calls its change a step. (5) The 3.20.0 entry cites MULTI_ESTATE_SERVE_SPEC by name alone. (6) The 8.16.4 entry says the differing paths follow the rule in the same change, and the I-7 note on stamped-incomplete estates records its decision by date alone. PERSISTENCEKIT_INTERFACE is also 9.1.4.
### 9.2.0 -- 2026-10-26 (unreleased draft, superseded by 10.3.0; the released 9.2.0 is the 2026-10-28 entry above)

Additive, MINOR: a new test-gated entry point,
without a production signature or schema change. § 3 records the separate
DEBUG-only Swift `PersistenceKitSQLiteTestSupport` product and Rust's
`test-support = ["estate-encryption/test-init-seam"]` forward with unrenamed
re-exports. Defines PK-only consumer imports/dependencies, test-only wiring,
Rust's debug-assertions constraint, cached rc/run counts, restoration and the
intentional TaskLocal/thread-local inheritance difference. Swift async forwarding
uses `nonisolated(nonsending)` for caller isolation without an `isolation:`
parameter. The production result is read first; only the real open path's refusal decision is replaced.
The production-exclusion reading is limited to PK-owned surfaces and does not
claim EstateEncryption's internal Swift Release seam is absent. Rust has no
end-to-end twins of the Swift-only real-failure tests. Historical
changelog entries describe their versions, not the current seam reachability.
PERSISTENCEKIT_INTERFACE is also 9.2.0.

### 9.1.3 -- 2026-10-25

Correction, PATCH (K-674, K-673, K-676; S-91, S-69). No signature, type, protocol,
observer or dependency change; no consumer action. (1) K-674, replay registration:
a successful SQLite `replayLadder` / `replay_ladder` now makes the final
full-declaration registration that `migrate` makes, and that registration prunes a
`DropTable` target only when the replayed kit owns it and the declaration does not
re-declare it (S-91). Before this entry the Rust port did not prune on replay and
the Swift port did; both ports now apply the same rule. Registration runs only
after the replay's transaction succeeds, so a failed replay leaves the SQL and the
declarations as they were. A successful replay inside an enclosing transaction
joins that transaction's undo log, so an outer rollback restores the prior
declarations and owners exactly (S-50). SPEC I-7 and the replay paragraph of the
SQLite stamped-incomplete repair state the rule. (2) K-673, labelling only: the
cross-kit `DropTable` success prose in I-7 and in the 9.1.2 entry carries
`Known divergence (BUG K-673)`. That success is temporary current behaviour, not an
approved contract. S-69 requires a cross-kit drop to be refused at registration with
`constraintViolation`, before any SQL runs, on all six backends; that requirement is
settled, and only its implementation is held as the future feature
pk-declaration-merge-rule. This entry does not implement that refusal and does not
remove the current
behaviour. (3) K-676, test and comment accuracy only: the PostgreSQL nil-start tests
assert the target kit id as well as the version, indices, migrations and committed
layouts, and the PostgreSQL shared-schema comment describes the layouts each
committed hop leaves, including a hop that committed before a later hop failed. No
PostgreSQL behaviour or ownership change is made or claimed. PERSISTENCEKIT_INTERFACE
is also 9.1.3.

### 9.1.2 -- 2026-10-25

Correction, PATCH (K-641, K-642, K-643; S-91). No signature, type, protocol, observer
or dependency change; no consumer action. K-641, K-642 and K-643 are fixed in the
Rust port per S-91, which makes Rust match the Swift rules. (1) SQLite registration:
at each committed hop and at the final full-declaration registration, a `DropTable`
removes a table from the registry (declaration and kit ownership) only when the
declaration being registered at that point does not itself declare that name and the
registered declaration's owning kit is the migrating kit. A cross-kit drop physically
drops the table, but the other kit's declaration and ownership stay in place, so a table
of that name reads typed if it still exists or is recreated; a drop-and-recreate stays
registered and typed. **Known divergence (BUG K-673):** the cross-kit drop success
described above is temporary behaviour, not an approved contract. S-69 requires that
drop to be refused at registration on all six backends; that requirement is settled,
and only its implementation is held as pk-declaration-merge-rule. Rollback of an
enclosing transaction still restores the pruned declarations and owners. (2) PostgreSQL
nil start: when a storage has no registered declaration yet, each committed hop's
registration and the final one record the target schema's kit id, version, indices and
migrations; the tables are the committed layouts after each hop (S-89). The ledger
version still reports the last committed hop. A non-nil start keeps the first
declaration's kit id and version. I-7 states the committed-layout and registration-
metadata distinction; the PostgreSQL "Declarations the readers use" bullet states the
nil-start metadata; I-7a and the transaction rule point to them. The labels S-91 anticipated were not
present at 9.1.1, so none were removed. PERSISTENCEKIT_INTERFACE is also 9.1.2.

### 9.1.1 -- 2026-10-25

Correction, PATCH (pk-hlc-index-repair, S-97, amending S-72's detection text). The
feature is still the 9.1.0 MINOR addition, and its surface is unchanged. The B-10
"Audit chronology repair" contract now states: (1) a table with any row whose
`typeof(hlc)` is not `'integer'` (SQL NULL, TEXT, REAL or BLOB) is refused before
any DML or DDL with `corruptStoredValue` naming `_storagekit_audit` and `hlc`, even
when that row's split tuple is complete, and `storedText` is the first offending row
in rowid order (`NULL`, or SQLite's `quote(hlc)`); this supersedes the 9.1.0 entry's
NULL-only refusal. (2) A `_storagekit_audit` that is not a real table, including a
view, refuses with `invalidQuery` "missing audit table _storagekit_audit"; missing
required columns refuse with `invalidQuery` naming every missing column in the fixed
order. (3) A chronological index is judged stale by comparing its actual entries with
a `NOT INDEXED` scan in both directions, not by its `sqlite_master` text, which can
match while its entries are stale. A damaged index is dropped and recreated before the
row update, and the count and the update both run `NOT INDEXED`. (4) Outside a caller
transaction the repair owns a `BEGIN IMMEDIATE` transaction and commits it; inside a
caller-owned transaction it is a savepoint that it releases and never commits, and a
failure rolls back only the repair's own level. No signature, protocol, observer event
or dependency changes. Consumer action: none beyond the 9.1.0 one.

Supplemental correction (2026-10-25, D-1): the B-10 savepoint-level rollback
and preservation of earlier outer writes are conditional on the enclosing
transaction remaining open and `ROLLBACK TO SAVEPOINT` succeeding. B-2c
transaction-ended handling and failed-savepoint-rollback poisoning still apply;
a whole-transaction rollback discards earlier outer writes too. The repair never
commits the caller's transaction. The entry above is retained as history; the
version remains 9.1.1.

Supplemental correction (2026-10-25, F-UTF8): B-10 specifies lossy UTF-8 decoding
of the quoted refusal diagnostic, using U+FFFD replacement characters in both ports.

### 9.1.0 -- 2026-10-25

Additive, MINOR (pk-hlc-index-repair, S-72). New explicit upgrade operation: `repairAuditChronology()` on `SQLiteStorage` (Rust `repair_audit_chronology`) returning `AuditChronologyRepairReport` (`rowsRepaired` / `rows_repaired`, `rebuiltIndexes` / `rebuilt_indexes`). The B-10 section "Audit chronology repair" states its contract: explicit upgrade only, with ordinary open unchanged; detection by actual index entries against the table, not by metadata or a stamp; a count before any DML or DDL, so a healthy or repeated run writes nothing; stale indices rebuilt before any row update; recovery of the whole eligible tuple (a NULL split component, or an all-zero split with a non-zero packed `hlc`) using the shipped SET expressions, within the shipped packed truncation; refusal before any mutation for a NULL packed `hlc`, a missing audit table or a missing required column; one transaction, rolled back as a whole on failure. Two Rust test-support seams are named in §3. No protocol change, no observer event, no new dependency, and no change to the B-10 open behaviour or to the packed-`hlc` index drop on every open. Consumer action: an estate written with the historical audit shape runs the repair through `mootx01 upgrade`; no other consumer changes.

### 9.0.3 -- 2026-10-24

Corrective, PATCH (pk-migrate-failure-declarations-2, S-88, S-89, K-629 both halves, K-630, K-631). No signature changes, no requirement added or invalidated, no consumer action. S-88 (K-629, first half): with a pending hop, SQLite and PostgreSQL create the declared tables and their triggers inside the first pending hop's transaction level, so a failed first hop leaves no new table, as InMemory does; with no pending hop, creation runs on open or migrate as for a fresh store. The "Declared tables" bullet states it. S-89 (K-629, multi-hop half): after each hop commits, every backend registers that hop's resulting declarations, so a later failing hop leaves the registry matching the committed schema; I-7 states it and I-7a states the multi-hop rule. The fold starts from registered layouts; unregistered tables are seeded inside the first hop after table creation from the final declaration restricted to physically present columns, including generated columns. A newly created table retains its full layout, while a reopened older estate does not register columns from a later, failing hop (R-260 reopened-estate twins). The transaction rule states PostgreSQL's per-hop registration and the unchanged refused/first-hop-failed case; the Swift SQLite DropTable rollback twin proves declaration pruning and owner restoration. The "as found" sentences of I-7, I-7a and the transaction rule now say, where a hop committed, "as the last committed hop left them"; a refused ladder hole or a failed first hop still leaves them as found. No "Known divergence" label is added for K-629: S-89 replaces the label the K-629 report proposed. K-630 (the PostgreSQL migrate-failure twins had never run against a server) and K-631 (one pinned first-hop failure shape for every backend's V2 twin, and the PostgreSQL test renames) are conformance-test items; they change no contract. PERSISTENCEKIT_INTERFACE is also 9.0.3.

### 9.0.2 -- 2026-10-24

Correction, PATCH (pk-row-key-rules, K-589, K-590, K-591, K-557, K-592,
K-593; S-71 amended by S-76). B-11 states the row-key rules as facts in both
ports: keyless upsert hits without decodable written `row_id` use the stored
pre-write value (A2), or record no change and return a fresh handle mint when
that stored value does not decode (R1, the stated S-76 exception). A do-nothing
upsert hit records no change (A1); identical DO UPDATE values still count as an
update. Key reads fail the write rather than minting on failure; PostgreSQL
captures the stored key in the write's own statement. InMemory composite-key
insert/upsert changes and `RowHandle.key` now follow the first-column rule
(K-590), without merging distinct storage slots. Composite change keys cannot
identify rows for replication by key alone (K-593). InMemory keyless update/delete
no longer announce an insert-time mint (K-557), and UPDATE announces its
post-update key on SQLite and InMemory (K-591 and its sibling). K-481 remains.
PostgreSQL transaction fixture names have Rust twins (K-592). On PostgreSQL an
omitted `row_id` is keyed from the actual `RETURNING` row, independently of the
CTE snapshot; the concurrent-commit and default-collision gap for an
undecodable post-write identity is labelled in B-11 (BUG K-638; K-639 and K-640 are the other two open divergences). No new public
signature. PERSISTENCEKIT_INTERFACE is also 9.0.2.

### 9.0.1 -- 2026-10-24

Corrective, PATCH (pk-migrate-failure-declarations, K-568, K-569, S-59). A `migrate` that is refused, or that fails before any of its hops commits, leaves the table declarations and kit ownership it found, on SQLite, PostgreSQL and InMemory in both ports, outside a transaction and when the owner catches the failure and then commits. SQLite and PostgreSQL register the new declarations only after the ladder, DDL and indices succeed. InMemory refuses a ladder hole before it changes any state, and when the call's first pending hop fails it restores the state it held at entry to the call, tables the call created included; a later hop's failure restores the state from that hop's start, which is the undecided multi-hop case. The I-7b **Backfill** paragraph's sentence on a failing InMemory hop is corrected to match: the hop keeps none of its operations. The ladder-hole refusal runs before any declared table, trigger or index is created or changed, and the "Before the ladder", "Pending hops" and "Declared tables" rules state that order. On Swift SQLite an undo restores a `previous` declaration only while the entry still holds what the transaction wrote (K-569). The PostgreSQL wording of the transaction rule is corrected: PostgreSQL is covered because its `migrate` does not join the owner's transaction. The `Known divergence (BUG K-568)` labels are removed and the rule is stated as fact. No requirement is added and no signature changes, so the bump is PATCH under VERSIONING.md § 3.3. No consumer action is required. PERSISTENCEKIT_INTERFACE is also 9.0.1. The multi-hop case, where an earlier hop commits before a later hop fails, is not decided here.

### 9.0.0 -- 2026-10-24

Breaking, MAJOR (pk-init-refusal-typed, R-272, K-463, review finding F-2).
B-12 and § 6 name `StorageError.sqliteInitializeFailed(rc: Int32)` /
`StorageError::SqliteInitializeFailed { rc: i32 }`, appended last, carrying
SQLite's recorded initialisation return code. Their description/Display is
byte-equal to EstateEncryption's pinned text, with rc 21 as the shared vector
and no `backend error: ` prefix. Swift `StorageError` gains
`CustomStringConvertible` while every pre-existing case keeps its description
byte for byte (`String(describing:)`, interpolation and `print`); reflected/debug
output (`String(reflecting:)`, `debugPrint`, `dump`) uses that description without
the `PersistenceKit.StorageError.` type qualifier, pinned by a Swift-only test.
`SQLiteOpen.sqliteOpenV2` throws the typed case and storage, reopen and geometry
paths propagate it. Rust `sqlite_open_v2` becomes
a PersistenceKit function with the public signature
`pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> StorageResult<rusqlite::Result<rusqlite::Connection>>`.
The outer error is `StorageError`, the inner result is exactly rusqlite's open
result for the caller to map, and PersistenceKit's own storage opens use the
function. That entry point and the `estate_migration` wrappers use the single
`estate_encryption_error` mapper; any other EstateEncryption error there remains
`BackendError`. Both ports' entry points carry the typed refusal, without an
error-type divergence. The R-78 mint scan in both ports also preserves the typed
refusal, while every other scan failure remains `backendUnavailable` /
`BackendUnavailable`. Rust raw-connection refusal messages use the error's
Display text. Coverage states the Swift end-to-end seam test separately from
Rust's mapper/rc-21 vectors and healthy open with a `StorageError`-typed outer
error; the Rust end-to-end storage-open refusal twin remains with review finding F-1
because EstateEncryption's `#[cfg(test)]` seam is unreachable from this kit.
MAJOR under VERSIONING.md § 1.1 and § 3.3: consumers' exhaustive matches must
add the new case (Rust's public enum is not `#[non_exhaustive]`), Swift's open
entry point changes its thrown error type, and Rust's public open signature
changes its outer error type to `StorageError`. PERSISTENCEKIT_INTERFACE is
also 9.0.0. This contract supersedes the 8.13.0 entry's unmapped entry points
and text-matched storage refusal; that historical entry records what its version
shipped.

### 8.17.0 -- 2026-10-24

Additive, MINOR (sqlite-dqs-off, K-535, S-44). Four requirements, all on SQLite, in both ports. (1) B-12 gains "The SQLite open setting": every SQLite connection has the double-quoted-string fallback off (`SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL` both 0), set after the R-261 entry point returns and before the key pragma or any SQL. Swift sets it through the new C target `PersistenceKitSQLiteConfig`, a non-variadic wrapper over `sqlite3_db_config`; Rust sets it through rusqlite's `set_db_config`. A failure to set either flag fails the open with `backendError` / `BackendError`. (2) B-31 (new) states that an unresolved name is refused. A read of a declared column the physical table lacks fails `no such column` as `backendError`, where SQLite previously returned the column's name as its value. An unresolved name in DDL (an index column, a `CHECK` expression) fails instead of being stored as a literal. PostgreSQL's SQLSTATE 42703 is `backendError` in both ports, so the backends agree. (3) B-10 gains the SQLite audit open migration. An `_storagekit_audit` lacking `physical_time`, `logical_count` or `node_id` gains them as `INTEGER NOT NULL DEFAULT 0`, backfilled from the packed `hlc`; the fresh DDL declares the same default in both ports. When any is added, the two chronological indices are rebuilt after the backfill. Both packed-`hlc` indices are dropped on every open. (4) B-11 gains "Key pre-read failures": on SQLite, a failure to compile, prepare or step the update or delete key pre-read, or the `row_id` probe, fails the write with `backendError` / `BackendError`. Rust previously swallowed those failures and reported no change; both ports now fail the write. The update pre-read also raises a value-decoding failure (non-UUID text in a declared UUID column) as `corruptStoredValue` / `CorruptStoredValue` and leaves the row unchanged; on Swift, `transactionEnded` takes precedence when the failing pre-read has rolled back an open transaction; upsert's pre-read stays best-effort. The Swift and Rust compaction paths are not changed by this entry: Swift compacts with `VACUUM INTO`, Rust with `VACUUM`, and that difference is recorded as an open item. The rules add requirements and change no signature, so the bump is MINOR under VERSIONING.md § 3.3. Consumer action: a read that named a column the table lacks, and so returned the column's name, now fails, and a caller must expect `backendError` for it. The C target `PersistenceKitSQLiteConfig` depends only on SQLCipher, an in-repo library; no external dependency is added. PERSISTENCEKIT_INTERFACE is also 8.17.0.

### 8.16.5 -- 2026-10-24

Label, PATCH (pk-migrate-failure-declarations, K-568, S-59, R-159 item 10). I-7a and the transaction rule state the open case: a refused or failed `migrate` leaves the declarations it registered, outside a transaction and when caught then committed inside one. No signature or behavior change. PERSISTENCEKIT_INTERFACE is also 8.16.5.

### 8.16.4 -- 2026-10-24

Correction, PATCH (pk-row-key-parity, K-557, K-558; S-55, extending S-45). B-11 states the one-key rule for a table with no declared key column: a row whose `row_id` decodes is keyed by it on insert, upsert, update and delete, on every backend and both ports, and the handle insert returns carries the same key. The two Known divergence labels (K-557 on InMemory, K-558 on the insert key) are removed; the paths that differed follow the rule in the same change. Rust SQLite, and PostgreSQL in both ports, now take a composite-key insert key from the first key column, as Swift SQLite does: a Uuid value or UUID text there is the key, and the single-column rule applies otherwise. A SQLite UPDATE matching several rows that share a `row_id` emits one change per row. B-11 now states the open cases: the upsert with no decodable `row_id` (minted on SQLite and PostgreSQL, the minted slot key on InMemory when it hits) InMemory's composite insert key, InMemory `primaryKey: []` rows without a decodable `row_id`, and SQLite's pre-update UPDATE key; each carries its Known divergence label (K-589, K-590, K-557, K-591; S-71, fixed by pk-row-key-rules). No signature change. PERSISTENCEKIT_INTERFACE is also 8.16.4.

### 8.16.3 -- 2026-10-24

Corrective, PATCH (K-549, S-50). The transaction rule and I-7a now state the restore that S-50 settled and that the code implements. On SQLite, in both ports, a rolled-back transaction restores the table declarations and kit ownership that a `migrate`, ladder replay or schema open inside it replaced, created or pruned, in reverse write order through the undo log the S-23 rename ownership move uses. A rolled-back nested level (Rust savepoint level) restores only its own entries; an outer COMMIT keeps them. InMemory (whole-state snapshot) and PostgreSQL (no per-kit ownership map) are unchanged. No requirement is added or altered, so this is PATCH under VERSIONING.md § 3.3. No signature changes and no consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.16.1.

### 8.16.2 -- 2026-10-24

Label correction, PATCH (pk-observer-pg-parity-4, K-557, K-558, K-481, R-159 item 10). No signature or behavior change. B-11 now labels its open differences in the house form: `Known divergence (BUG K-557)` (InMemory keys a `primaryKey: []` table by its insert-minted key where S-45 keys it from `row_id`), `Known divergence (BUG K-558)` (the insert key of a table with no declared primary key is random on Rust SQLite and on PostgreSQL in both ports, and from `row_id` on Swift SQLite only, so an insert change's key differs from a later update or delete key of the same row; the four paths are named) and `Known divergence (BUG K-481)` (SQLite update on a declared TEXT primary key emits no change).

### 8.16.1 -- 2026-10-24

Correction, PATCH (pk-observer-pg-parity-3, K-536, S-45). The 8.15.1 statement that an undeclared PostgreSQL table, even one with a `row_id` column, emits no update or delete change is withdrawn. B-11 and § 5 now state one rule for SQLite and PostgreSQL in both ports: a table with no declared primary key is keyed from its `row_id` column when the physical table has one, and a table with no key column writes plainly, returns the affected-row count and records no change. SQLite checks for `row_id` with one probe per statement, and PostgreSQL with one catalog probe on the statement's own connection; neither caches the answer. An update and a delete of an undeclared table with `row_id` each emit one change per row on both backends; SQLite update previously emitted none for such a table. Both backends decode the key cell as B-11 states, and the PostgreSQL text read set is TEXT, VARCHAR, BPCHAR, NAME and UNKNOWN in both ports. B-11 also states how each backend keys a declared table with an empty primary key, and how InMemory refuses update and delete on an undeclared table. Three differences are recorded as open rather than changed here: InMemory keys a declared empty-primary-key table by its minted insert key (`pk-inmemory-key-parity`), the SQLite insert key for a table with no declared primary key differs between ports, and an SQLite update on a declared TEXT primary key emits no change (K-481). No signature changes and no consumer action is required. The bump is PATCH: the rule corrects the stated keying and adds no new public requirement. PERSISTENCEKIT_INTERFACE is also 8.16.1. The transaction rule and I-7a also carry a "Known divergence (BUG K-549)" label: a rolled-back transaction does not yet restore the declarations and ownership a `migrate` replaced (S-50), until K-549 lands.

### 8.16.0 -- 2026-10-24

Additive, MINOR (K-498, S-23). I-7a gains one sentence: a kit's registered table declarations follow its `renamed` ledger move. On SQLite, in both ports, the in-memory table-declaration ownership of every table registered under the old kit id moves to the new id once the ledger update succeeds, so a later `migrate` under the new id owns and replaces those declarations. A rename that is rolled back, including a nested transaction level in Rust, leaves them under the old id. `noRow` and `conflict` move nothing. InMemory and PostgreSQL keep no per-kit declaration ownership, so their behaviour is unchanged; PostgreSQL merge stays last-wins (this SPEC, the PostgreSQL merge rule at ~:571-577), and S-28 is a later feature. The requirement does not invalidate an existing one, so it is MINOR under VERSIONING.md § 3.3. Previously a Swift `migrate` under the new id threw and a Rust `migrate` silently ignored its layout on a renamed kit. Tests: Swift `packages/kits/PersistenceKit/Tests/PersistenceKitSQLiteTests/SchemaKitRenameTests.swift` and Rust `packages/kits/PersistenceKit/rust/tests/schema_kit_rename_tests.rs`. No signature changes and no consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.16.0.

### 8.15.1 -- 2026-10-24

Correction, PATCH (pk-observer-pg-parity-2, K-479, K-480). B-11 and § 5 now state the PostgreSQL no-key-column rule. A table is without a key column when it is undeclared, or declared with an empty primary key and no `row_id` column. For such a table update and delete succeed, return the server's affected-row count, return no key and record no change, matching SQLite and InMemory; the statement differs by port as B-5 states. An undeclared PostgreSQL table, even one with a `row_id` column, now emits no update or delete change; before this it was keyed from `RETURNING "row_id"`, and an undeclared table without `row_id` failed. B-11 also states that the key cell is decoded by its server column type (UUID, TEXT, VARCHAR, BPCHAR), and that any other type emits no change. B-5 replaces the stale description of how each port counts PostgreSQL affected rows: keyed statements count returned key rows, and no-key statements use `execute` in Rust and `RETURNING 1` in Swift. No signature changes and no consumer action is required. The bump is PATCH under VERSIONING.md § 3.3: the 8.15.0 keying sentence is corrected to align PostgreSQL with the SQLite and InMemory behaviour that B-11 already requires, and no new requirement is added. The one visible change, the undeclared-table emission, is recorded above. PERSISTENCEKIT_INTERFACE is also 8.15.1.

### 8.15.0 -- 2026-10-23

Stronger guarantee, MINOR (pk-observer-pg-parity, K-354 (a)(ii), K-354 note 3, K-428, R-259). PostgreSQL now delivers change notifications on the same contract as SQLite and InMemory, in both ports. Row and blob changes written inside a transaction are buffered per transaction and delivered once, in write order, after the outermost COMMIT succeeds; a rollback, a failed COMMIT or a failed BEGIN discards them. PostgreSQL issues no SAVEPOINT, so the buffer belongs to the outermost transaction. Writes outside a transaction are delivered after their statement succeeds. B-11 and § 5 are rewritten to match: the § 5 line that PostgreSQL notifies at the write is removed. PostgreSQL blob put and delete are delivered live through `observe_blobs` / `observeBlobs`, subscribe-first and unbounded. PostgreSQL update and delete emit one change per affected row, keyed from `RETURNING` on the first declared primary-key column (or `row_id`), by the rule in B-11; no change carries a nil key. Dataset `appendRows` on PostgreSQL emits one insert per row after its COMMIT and evicts the row cache synchronously before returning, so B-14's K-428 known bug is closed. `dropDataset` remains untraced on every backend. Swift PostgreSQL now has its own observer registry and no longer runs its invalidator over `NoOpObserver`; `NoOpObserver` remains a public type used by no persisted backend. Public signatures are unchanged and no consumer action is required. The added guarantee is MINOR under VERSIONING.md § 1.2. PERSISTENCEKIT_INTERFACE is also 8.13.0.

### 8.14.0 -- 2026-10-23

Additive, MINOR (pk-inmemory-addcolumn-defaults, K-421). I-7b now states the backfill rule for `addColumn` of a column not already declared. On SQLite an existing row reads the column's NOT NULL default when the default is a Bool, Int, Bitmap, Float, Text, Uuid or Hlc value; reads NULL when the column is nullable; and, when the column is NOT NULL with no default or a NULL-rendering default, fails the hop with `MigrationFailed` on a populated table and succeeds on an empty one. InMemory previously appended the column with no value for old rows and now matches SQLite in both ports. Refusing a NOT NULL column without a usable default is a new situation that raises the existing `MigrationFailed` case, which InMemory already raised for a gap in the migration ladder. A Timestamp default is treated as no default on InMemory in both ports; the Swift and Rust SQLite Timestamp divergence is open and not changed here. Public signatures are unchanged. The added backfill rule and the new InMemory refusal condition are MINOR under VERSIONING.md § 1.2. Tests: Rust `rust/tests/inmemory_add_column_backfill_tests.rs` and Swift `Tests/PersistenceKitInMemoryTests/InMemoryAddColumnBackfillTests.swift`, plus the conformance nine-operation ladder `score == Int(0)` assertion, which now runs on InMemory in both ports. PERSISTENCEKIT_INTERFACE is also 8.14.0.

### 8.13.0 -- 2026-10-23

Additive, MINOR (sqlite-open-routing-step1, R-261, K-422). New public entry point in both ports: Swift `SQLiteOpen.sqliteOpenV2` (PersistenceKitSQLite) and Rust `sqlite_open_v2`, re-exported from EstateEncryption beside the R-34 custody re-exports and at the crate root (SPEC B-12, "The SQLite open entry point"). Every production SQLite open and every test open in PersistenceKit routes through it. A process whose first `sqlite3_initialize()` failed now refuses PersistenceKit opens before any handle exists, with EstateEncryption's pinned text carried verbatim in `backendError` / `BackendError`; a refused shard open leaves its zero-byte claimed file, and a refused estate open creates nothing. No existing public signature changed. The added refusal is MINOR under VERSIONING.md § 1.2; no consumer action is required beyond matching the text if a consumer reads it. PERSISTENCEKIT_INTERFACE is also 8.13.0.

### 8.12.0 -- 2026-10-23

Additive, MINOR (pk-migrate-evict, K-414, K-427, K-435). B-13 and B-14 now require schema evolution to evict every present entry of the storage's own row-store cache on every path, success and failure: `migrate` and open-time migration (`open(schema:)` / `open`) on SQLite, InMemory and PostgreSQL in both ports, plus SQLite `replayLadder` / `replay_ladder`. This includes failure after an earlier ladder hop commits, which otherwise leaves a cached row with its old shape after DROP/ADD/RENAME COLUMN or a table rebuild. A first open has an empty cache, so its eviction is a no-op. Schema evolution emits no TableChange, so other observers are not notified. SQLite readers in both ports now take column metadata after the first step, which fixes a defect in both ports' SQLite readers (K-427): they took column metadata from a cached prepared statement before the first step, which SQLite re-prepares at that step after a schema change. After DROP COLUMN on the same connection, Rust failed with an invalid column index and Swift returned the row with an extra empty-name key; after ADD COLUMN, a Swift UPDATE preimage could report an unchanged column as changed. No contract change.

The B-14 sentence that B-13 covers every public write in both ports is narrowed to what holds (K-414), and is not kept as written. B-13's synchronous invalidation covers row writes, transaction ends, schema evolution (`migrate`, open-time migration and SQLite ladder replay), and `mergeShard` / `merge_shard`: each evicts every present entry of the storage's own cache. Dataset `appendRows` is covered by B-14's asynchronous invalidation on SQLite in both ports and on Swift InMemory. On PostgreSQL, in both ports, dataset `appendRows` (and `dropDataset`, untraced) neither emits a TableChange nor evicts, until pk-observer-pg-parity lands: a known BUG, K-428. The merge emits no TableChange, because its copy SQL is raw and its tables cannot be known, so other observers are not notified (B-29). B-13 also states which lookups are keyed: only `Eq(_, Uuid)`, so Rust TEXT drawer ids never reach the hot tier, a port asymmetry (K-435). The 8.10.0 historical entry is unchanged. Public signatures are unchanged and no consumer action is required; the added cache guarantee is MINOR under VERSIONING.md § 1.2. PERSISTENCEKIT_INTERFACE is also 8.12.0.

### 8.11.0 -- 2026-10-23

Stronger guarantee, MINOR (pk-observer-sqlite-blobs, K-354 (a)(i), K-355). Rust SQLite now delivers blob put and delete changes through a live `observe_blobs` subscription, on the same contract as Swift SQLite and as rows: the subscription is recorded before `observe_blobs` returns (B-11); the stream is unbounded; a change outside a transaction is delivered at once; a change inside one is buffered in write order and delivered after the outermost COMMIT; a rollback, a failed COMMIT or a rolled-back savepoint drops it. A delete emits even when its key did not exist. Before this, Rust SQLite's blob observer was disconnected, so no blob change reached a subscriber. § 5's "Where the backends differ" and B-11's Rust SQLite exception are removed to match. The rule adds a requirement and changes no signature, so it is MINOR under VERSIONING.md § 3.3. PostgreSQL is unchanged. No consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.11.0.

### 8.10.0 -- 2026-10-23

Additive, MINOR (pk-invalidator-followups, K-396, K-397, F-5 to F-8). Three rules are now stated. B-13 states the eviction generation: it counts invalidations only, and a capacity (LRU) eviction does not move it. Rust bumped it on LRU eviction before this; both ports now follow the stated rule (F-6). B-14 states that the Rust `CacheInvalidatorRunner` blocks on its change channel, so an idle runner makes no wake-ups, and that stop wakes it at once (F-5). B-14 and B-29 state that a merge (`mergeShard` / `merge_shard`) evicts every present entry of the storage's own row-store cache on every path, success and failure, as a transaction end does (K-397). The merge emits no TableChange, because its copy SQL is raw and its tables cannot be known, so other observers are not notified. The B-14 sentence that B-13 covers every public write is kept and is true. The merge gains a stated cache requirement and B-13 states the generation rule; no signature changes, so the bump is MINOR under VERSIONING.md § 1.2. Test seams and test renames (K-396) change no contract. PERSISTENCEKIT_INTERFACE is also 8.10.0.

### 8.9.1 -- 2026-10-23

Documentation only, PATCH (cipher-check-followups, K-392 and K-393). K-393: two citations of the cipher check named the wrong B-12 heading, `"The key form"` (the raw-key form rule), where the cipher-check rule is stated under `"The cipher check"`; the `Absent` / `Empty` row of the file-state table (`"The file decides"`) and the pre-encryption orphan refusal bullet (R-93, R-123) now cite `"The cipher check"`. The INTERFACE citations of "The key form" are about key length and are unchanged. K-392: the PersistenceKit keyed-open cipher-check tests now pair across ports by a shared vector id, V1-V9 (Swift camelCase, Rust its snake_case form). V9 is new in both ports and pins that a failed `PRAGMA cipher_status` query is refused as `backendError` (Swift) or `BackendError` (Rust) carrying EstateEncryption's text `estate encryption cipher status failed: not authorized; rc=23 extended=23` verbatim. No rule, signature or behaviour changes; the citations and test vectors now agree with the rule they cite. PERSISTENCEKIT_INTERFACE is also 8.9.1.

### 8.9.0 -- 2026-10-23

Additive, MINOR (pk-cache-invalidator-order, R-207). B-14 starts to hold in the backends: whenever caching is enabled, each caching backend in both ports (SQLite, InMemory, PostgreSQL) starts an invalidator over its own observer registry's internal all-tables subscription (Swift: an internal `CacheInvalidator`, built through the package initializer `init(cache:changes:)` on SQLite and InMemory; Rust: the crate-private `CacheInvalidatorRunner`, which calls the same `CachingRowStore::invalidate`), live before the storage's initializer returns, owned for the storage's lifetime and stopped on `close()` (and on Swift `deinit` or Rust `drop`). Before this, no backend started one, so B-14 ran nowhere. The subscription covers every table, including tables a later migrate creates, so the backend no longer depends on a table list. B-14 now says so, and reconciles "all tables" with the Swift public initializer's table list: the public constructors are unchanged for callers who attach their own. In Swift, B-13's synchronous write-path invalidation already covers every public write; B-14 is the second line of defence for writes that bypass the decorator, proved by an internal base-store foreign write (R-14 tests). In Rust, each storage builds one `CachingRowStore` when the storage is constructed (`new`) and `row_store()` returns that shared cache (it used to build a fresh cache per call, which is why B-2a's "per handle" sentence is removed); transaction row stores are uncached and every transaction end evicts all present entries, the Swift rule; a generation guard refuses to admit a read that raced an eviction. The Rust runner holds only a `Weak` to the cache and exits on close or drop, releasing the SQLite connection. Swift PostgreSQL runs its invalidator over `NoOpObserver`, which emits nothing until Swift PostgreSQL has an observer registry (pk-observer-port-parity). No PostgreSQL server is provisioned, so PostgreSQL live behaviour is not tested. Public signatures are unchanged, and no consumer action is required. A new guarantee is a new requirement, so it is MINOR under VERSIONING.md § 3.3. PERSISTENCEKIT_INTERFACE is also 8.9.0.

### 8.8.0 -- 2026-10-23

Additive, MINOR (keyed-open-cipher-check, K-333). B-12 gains "The cipher check": a keyed open, reopen, shard attach or raw-helper key must prove the key took effect before anything is written. SQLCipher can accept a `PRAGMA key` with no codec behind it, which leaves the file plaintext while every later statement still succeeds. After each keyed key statement succeeds, both ports now run EstateEncryption's cipher check on the schema, `PRAGMA <schema>.cipher_status`, which must return exactly `1`. Any other result, or a failed status query, refuses the operation before any write. The keyed sites are Swift `SQLiteStorage(configuration:)`, `SQLiteShard(url:configuration:)`, the reopen that `performMaintenance` drives, and `mergeShard`; and Rust `SqliteStorage::new`, `SqliteShard::create`, `merge_shard`, `apply_install_encryption_to_conn_with_backup` and `attach_with_install_key`. A refused attach detaches its shard or alias, and a refused reopen closes its connection. The refusal is `backendError` (Swift) or `BackendError` (Rust) carrying EstateEncryption's text: it names the schema when the cipher is inactive, and names the cipher-status step when the status query fails. The Rust raw-connection helpers return that text as `SQLITE_CANTOPEN`. The refusal carries no key material. Unkeyed, plaintext, row-encryption, encryption-pending and `KEY ''` opens make no check. The rule adds one requirement and changes no signature, so it is MINOR under VERSIONING.md § 3.3. A keyed open that now refuses is one whose cipher is not active, and the refusal is the intended result; no other consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.8.0.

### 8.7.0 -- 2026-10-22

Additive, MINOR (pk-cache-invalidator-order). B-14 gains the subscribe-first guarantee that B-11 gives observers: every subscription `CacheInvalidator` makes is live when its initializer returns, so a change committed after the call returns reaches the invalidation. Swift `CacheInvalidator.init` used to start its per-table `observe(table:events:)` subscriptions inside a `Task.detached` that could run after the call returned, so a write issued straight after `init` could be missed. It now calls `observe` for every listed table synchronously before it returns. `cancel()` and `deinit` still stop every observation. Rust `CacheInvalidator::new` takes an already-subscribed `Receiver`, so it has the guarantee by construction and changes nothing. The rule adds one requirement and changes no signature, so it is MINOR under VERSIONING.md § 3.3 (a PATCH is for a correction that adds no requirement). No consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.7.0.

### 8.6.0 -- 2026-10-22

Stronger guarantee, MINOR (pk-observer-lossless, R-256 item 1, K-356). Every observer stream (row, blob and dirty-chain) delivers every change, in every backend and both ports. The Swift streams were `bufferingOldest(1024)`: once 1,024 changes were buffered, the next was dropped, with no signal, so a commit of more than about 1,024 changes on one table lost the excess. They are now unbounded, as the Rust channels already were, and no change is dropped. B-11's sentences on the 1,024-change buffer and its drop are removed. Writes still never block on a subscriber, and there is no drop signal: a slow subscriber's backlog grows until it reads. A stronger guarantee is a new requirement, so it is MINOR under VERSIONING.md § 3.3. No signature changes and no consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.6.0.

### 8.5.0 -- 2026-10-22

Additive, MINOR (observe-subscribe-first, K-258). B-11 gains the subscribe-first rule: every observer that delivers changes records its subscription before `observe` (and `observeBlobs` / `observe_blobs`) returns, in every backend and both ports. A change committed after the call returns reaches that subscriber; one committed before it does not. Swift SQLite used to register both subscriptions in a Task that ran after the call returned, so a change written straight after subscribing could be lost. It now registers synchronously and delivers inline on the backend actor, in write order; § 5's "waits for the one before it" wording for Swift SQLite is replaced to match. The rule adds one requirement and changes no signature, so it is MINOR under VERSIONING.md § 3.3 (a PATCH is for a correction that adds no requirement). No consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.5.0.

### 8.4.1 -- 2026-10-22

Documentation only, no code change (PATCH; pk-codec-doc-users, K-329). I-3 "What uses it" and "Whole-second form" name GeniusLocusKit's preference-table `estate_preferences.updated_at` stamps as a codec user: the whole-second form in both ports, with the audit HLC taking the same clamped millisecond. The Swift `ISO8601` and Rust `timestamp` module comments say the same. No requirement, invariant or signature changes. No consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.4.1.

### 8.4.0 -- 2026-10-22

Documentation, MINOR (install-key-repair, ruling R-237). The Rust re-export `repair_install_key` described an unreadable `db.key` as replaced. EstateEncryption's repair now refuses a regular key file it cannot read, with `InstallKeyUnavailable` at the key path and the phrase `the key file cannot be read: <os>`, and writes nothing: the file may hold a valid differing key, which K-2 and R-79 forbid replacing. Only a key file of the wrong length is replaced; an absent one is recreated, an equal one is left, a readable differing key is refused with `InstallKeyBackupMismatch`. The re-export's shape does not change and no consumer action is required. The 8.2.0 entry below records the earlier wording. PERSISTENCEKIT_INTERFACE is also 8.4.0.

### 8.3.1 -- 2026-10-22

Test seams, no change to the contract (PATCH; pk-timing-flakes-2). The `test-support` sentence in § 3 names the test seams the feature compiles outside `cfg(test)`: `inject_disk_full` (B-2c) and `gate_waiter_count`, a Rust count of the unserved tickets in the backend's single write queue. No requirement, invariant or signature changes. No consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.3.1.

### 8.3.0 -- 2026-10-22

Additive, MINOR (k159-dataset-timestamps). The Swift `ISO8601` codec gains `wholeSecondString(epochMilliseconds:)`, the Swift twin of Rust `timestamp::format_iso8601_whole_seconds` (ruling R-212). It clamps the millisecond to 0001-01-01T00:00:00.000Z through 9999-12-31T23:59:59.999Z with a logged warning, floors it euclidean to the second (-1 ms is 1969-12-31T23:59:59Z), and prints `YYYY-MM-DDTHH:MM:SSZ` in the proleptic Gregorian calendar, with no `Double`. `ISO8601.date(from:)` reads that text back to the floored instant. The shared fixture `Tests/Conformance/timestamp_whole_seconds.tsv` (21 rows) pins both ports, with Swift `ISO8601WholeSecondTests` and Rust `timestamp` tests `format_iso8601_whole_seconds_floors_and_clamps` and `timestamp_whole_seconds_fixture`. The "One codec" bullet now names the Swift twin and the Swift formatter it replaces when LocusKit migrates. Correction, in PERSISTENCEKIT_INTERFACE: its codec section said the timestamp write clamp applies in every backend. SQLite and PostgreSQL apply it in both ports; InMemory keeps the written value, as SPEC I-3 already states. No other public API changed. PERSISTENCEKIT_INTERFACE is also 8.3.0. No consumer action is required.

### 8.2.0 -- 2026-10-22

Additive, MINOR (install-key-repair). The Rust port re-exports EstateEncryption's `repair_install_key` and its result `InstallKeyRepair`, unmapped (rulings R-34, R-79, R-200). The call restores this directory's backup key: an unusable `db.key` is replaced at `0600`, an absent one is recreated, an equal one is left, and a valid differing key is refused with `InstallKeyBackupMismatch`. No new error variant and no existing signature changes. Swift is unchanged: Swift PersistenceKit re-exports no install key custody call. The Swift repair call is fenced behind `MOOTX01_HARNESS_KEYFILE`, which no shipping target defines (ruling R-211; ESTATEENCRYPTION_SPEC K-8, H-1, H-2), so the re-export is Rust-only. PERSISTENCEKIT_INTERFACE is also 8.2.0. No consumer action is required.

### 8.1.4 -- 2026-10-21

Documentation only, no code change (PATCH). Brought level with PERSISTENCEKIT_INTERFACE, which carries the same version, after INTERFACE 8.1.3 moved alone (K-190). No SPEC text changes. No consumer action is required.

### 8.1.2 -- 2026-10-19

Refusal text on an already-refused input (PATCH). A zero-length canonical file that classifies `Ciphertext` (a non-empty `-wal` or `-journal` sibling, or a zero-length file that fails the `Empty` identity checks), beside its `<path>.pre-encryption` aside, opened with no whole-file key and no row encryption, is refused in both ports with the R-93 guard's text, which names the aside, after the R-55 check (R-123). Swift `SQLiteStorage(configuration:)` now runs the guard in its ciphertext arm, between the R-55 check and the "not a plaintext SQLite file" refusal, the same order as Rust `decide_file_key`. For that input the Swift error changes from `backendUnavailable` to `backendError`, and its text changes from "not a plaintext SQLite file" to the guard's text. Without an aside, Swift still refuses with `backendUnavailable` naming the path. Nothing else in the open order changes, and there is no new API. PATCH, because only a refusal text changes on an input that was already refused. No consumer action is required, except that a caller matching the `backendUnavailable` case or that text for this input must match `backendError` and the guard text instead. PERSISTENCEKIT_INTERFACE is also 8.1.2.

### 8.1.1 -- 2026-10-19

Citation fixes, no behaviour change (PATCH). The 7.6.0 changelog entry cites rulings R-85 and R-81 by number instead of naming the rulings file, so the published copy names no private docs path (R-136). The Swift `KeychainKeyStore.loadOrCreateKey()` doc comment refers to "a maintainer tool" instead of naming an EE-only tool path (R-137, ee-path-citations). PERSISTENCEKIT_INTERFACE is also 8.1.1.

### 8.1.0 -- 2026-10-19

R-123, the zero-length refusal of the pre-encryption orphan guard (R-93; ESTATEENCRYPTION_SPEC § 4.1). The published guard refuses when the canonical path is absent or a zero-length regular file and `<path>.pre-encryption` exists; any other entry passes. Both ports run it on every open path for both states. Swift: every `SQLiteStorage` open, the internal reopen paths, `SQLiteShard` and `mergeShard`. Rust: the `Absent` and `Empty` arms of `decide_file_key`, the `Ciphertext` arm after the R-55 check, the row-encryption branch, `SqliteShard::create`, `merge_shard`, `attach_with_install_key` and `apply_install_encryption_to_conn_with_backup`. Before this release a zero-length file beside an aside opened as an empty estate or shard. It is now refused: `backendError` (Swift) or `BackendError` (Rust) carrying the guard's text, or `SQLITE_CANTOPEN` carrying it from the raw-connection helpers, and nothing is written. MINOR: a new refusal, with no signature change. No consumer action is required. PERSISTENCEKIT_INTERFACE is also 8.1.0.

### 8.0.0 -- 2026-10-19

R-81 step 3, the removal of the dataset-column validator (table-name-i21 step 3, both ports). Removed: the public Swift `validateDatasetColumnIdentifier` and the public Rust `validate_dataset_column_identifier`. Both were retained as calls to the seam under R-81 step 1 and had no rule of their own. Replacement: Swift `validateSQLIdentifier` and Rust `validate_sql_identifier` (I-21, I-24), which accept and refuse exactly the names the removed wrappers did and throw the same `StorageError.invalidIdentifier`. The dataset store checks its column names through the seam. MAJOR: a removed public symbol in both ports. Consumer action: none in this repo; every caller, AriaMcpKit included, was moved to the seam in table-name-i21 before this release. PERSISTENCEKIT_INTERFACE is also 8.0.0. The install-key-custody removal of the no-directory Swift `createFirstKey()` and `loadOrCreateKey()` is described as a later MAJOR release, not 8.0.0.

### 7.9.0 -- 2026-10-18

R-100 and R-101, the Rust SQLCipher parity: both ports now link one SQLCipher release. The Rust SQLite engine was `rusqlite` 0.31 with `bundled-sqlcipher-vendored-openssl`, which compiles SQLCipher 4.5.3 on SQLite 3.39.4 from rusqlite's own copy. It is now `rusqlite` 0.31 with the `sqlcipher` feature, which links the first-party `sqlcipher` crate (`packages/libs/SQLCipher/rust`). That crate compiles the vendored SQLCipher 4.16.0 amalgamation on SQLite 3.53.1, the same source and defines as the Swift package except the crypto provider: OpenSSL libcrypto in Rust, CommonCrypto in Swift, one page format. Rust `SQLITE_MAX_LENGTH` rises from 1,000,000,000 to 2,147,483,645, matching Swift. The compile options rusqlite's bundled build added and the Swift package does not set (FTS3/FTS5, R*Tree, STAT4, dbstat, column metadata, load_extension, URI filenames, foreign keys on by default) are gone from the Rust engine; the SQLite backend sets `PRAGMA foreign_keys = ON` explicitly, so its behaviour is unchanged. MINOR: the Rust engine's version and build mechanism change, with no signature, trait or error change and no consumer action on the Swift side. Both ports keep the version-4 SQLCipher file format (R-100). PERSISTENCEKIT_INTERFACE is also 7.9.0.

### 7.8.0 -- 2026-10-18

R-93, the pre-encryption orphan refusal (both ports; ESTATEENCRYPTION_SPEC § 4.1). Every SQLite entry point that would open, create or attach an estate or shard file runs EstateEncryption's published guard on that path first. An absent path beside its `.pre-encryption` aside is refused with `backendError` (Swift) or `BackendError` (Rust), carrying the guard's message verbatim, and nothing is written. Covered: Swift `SQLiteStorage(configuration:)`, the internal reopen after close and reopen after geometry swap, `SQLiteShard(url:configuration:)` and `mergeShard`; Rust `SqliteStorage::new`, `SqliteShard::create`, `merge_shard` and `attach_with_install_key`. Not covered: `apply_install_encryption_to_conn_with_backup`, which keys a connection its caller has already opened, so the caller must run `check_pre_encryption_orphan` on the path before `Connection::open`. The one behaviour change is that such a path, which previously had a new estate or shard created beside the aside, is now refused. MINOR: additive in the API, with no signature changes. No consumer action is required. A caller that matches the text of `backendError` or `BackendError` should expect the R-93 message on those paths. PERSISTENCEKIT_INTERFACE is also 7.8.0.

### 7.7.0 -- 2026-10-18

install-key-custody step B (R-78, both ports). The ruling named 8.0.0 for this change. Under the R-81 split this change is additive (7.7.0), and the removal of the no-directory forms is the 8.0.0 change. Swift `KeychainKeyStore` gains `createFirstKey(inDirectory:)` and `loadOrCreateKey(inDirectory:)`, which run EstateEncryption's published encrypted-estate scan of the estate's own directory before they mint, and refuse with `backendUnavailable` when it names an encrypted estate or fails. Rust `ensure_install_key(estates_dir)` keeps its signature and runs the same scan before it mints when `db.key` cannot be read. The no-directory Swift `createFirstKey()` and `loadOrCreateKey()` are retained under R-81 and do not scan; they are removed in the install-key-custody removal step (MAJOR 8.0.0), once GeniusLocusKit's open posture and the estate-surgery resolver call the directory forms. MINOR: additive in the API. The one behaviour change is that a mint beside an encrypted estate, or a mint whose scan fails, is refused. A readable key, and a mint in a directory with no encrypted estate, are unchanged. PERSISTENCEKIT_INTERFACE is also 7.7.0.

### 7.6.0 -- 2026-10-18

R-85 (table-name-i21 step 2) and R-81 step 1 (rulings R-85 and R-81), both ports. MINOR: additive, no consumer action. Swift `validateSQLIdentifier` is now public in the PersistenceKit module, beside Rust `validate_sql_identifier`: the one identifier validator in each port, refusing a name outside `[A-Za-z_][A-Za-z0-9_]*` with `StorageError.invalidIdentifier`. `validateTableNames` / `validate_table_names` is new and runs first on `open(schema:)`, `openExisting(schema:)`, `migrate(to:)` and `replayLadder` / `replay_ladder`, before any SQL runs. It checks every declared table, column and index name and every name a migration operation carries, in declaration order, and names the first failing one. A refused call leaves nothing behind. A schema that declares a name outside the charset, which DDL previously accepted inside quotes, is now refused at registration. Row sites (insert, upsert, update, queryProjected) re-validate the table and column names before they build SQL. The DDL emitters quote declared table, column and index names through the identifier quoter, so a reserved word is quoted safely; the partial-index predicate column is quoted the same way, so I-21 and I-21a now agree. The dataset validator `validateDatasetColumnIdentifier` / `validate_dataset_column_identifier` is retained beside the seam as a call to it, with no rule of its own. Its removal is step 3, a later MAJOR 8.0.0, once AriaMcpKit and every other caller have moved to `validateSQLIdentifier` / `validate_sql_identifier`. PERSISTENCEKIT_INTERFACE is also 7.6.0.

### 7.5.0 -- 2026-10-18

I-7, both ports, SQLite and PostgreSQL. Declared indices are created after the migration ladder and the final version stamp, not before it. Every open and migrate runs, in order: the bootstrap (bookkeeping tables, audit table and indices, declared tables, append-only triggers), the ladder hops with the version stamp, then `CREATE INDEX IF NOT EXISTS` for each declared index. A reopen at the current version creates any declared index it lacks. A populated v1 PostgreSQL estate whose declared partial index names a column the ladder adds (CorpusKit's shared-rows index, on `operational_bitmap`) now opens: the ladder adds the column, then the index is built. Repair replay (`replayLadder` / `replay_ladder`) runs hop operations only. MINOR: the ordering is a new requirement that no existing declaration or estate invalidates. PERSISTENCEKIT_INTERFACE is also 7.5.0.

### 7.4.0 -- 2026-10-18

B-10 and I-9a, PostgreSQL, both ports. (1) The audit-layout ladder is public
in Swift: `PostgreSQLStorage.auditLayoutLadder()` with kit ID
`auditLayoutKitID`, the twin of Rust `audit_layout_ladder()` /
`AUDIT_LAYOUT_KIT_ID`. The hop's SQL is byte-identical in both ports and
pinned to one shared fixture. Against a packed audit table the gate lets
through only the ladder's kit ID, so `migrate(to:)` converts it. (2) The
archive helper, `archiveEstateIDSchemas()` in Swift and
`archive_estate_id_schemas()` in Rust, moves the relations of `pk_` schemas
into `moot_archive` under collision-free names, records a manifest
(`_moot_archive_manifest`), and deletes nothing (I-9a, "Debris"). A name is
taken when a relation or a type of that name, or a type `_<name>` (the
array type), exists in `moot_archive` or the source schema. The source
schemas remain, emptied of relations. `moot_archive` is created and written
only by the helper; open, migrate and the row paths never read it. MINOR: new
public API in both ports. PERSISTENCEKIT_INTERFACE is also 7.4.0.

### 7.3.0 -- 2026-10-17

I-21a: the SQL quoter is public in both ports and is each port's one
quoter. Swift `SQLQuoting` (`stringLiteral(_:)`, `identifier(_:)`) is public;
Rust gains its twin `quote_string_literal` / `quote_identifier` (module
`sql_quoting`, re-exported at the crate root), and the Rust literal
rendering and SQLite and PostgreSQL text defaults call it. Both ports assert
the same string-literal and identifier vectors byte for byte. MINOR: a new
public API. PERSISTENCEKIT_INTERFACE is also 7.3.0.

### 7.2.0 -- 2026-10-17

B-12 gains "The key form": both ports check the whole-file key before every
`PRAGMA key` and `ATTACH ... KEY` (exactly 64 ASCII hex bytes, checked as
bytes), and refuse a FullDatabase key that is not 32 bytes at estate
construction and shard create, before any file is created, with
`invalidConfiguration` / `InvalidConfiguration` and a fixed reason that never
carries the key. The Swift shard ATTACH accepted fullwidth digits and any length
and attached a key that failed its check as plaintext (`KEY ''`); a key of the
wrong length was taken by SQLCipher as a passphrase. B-29 notes the merge
refusal. MINOR: a new requirement on input; no public signature changes, and
every in-repo caller already passes a 32-byte key, so no consumer has to act.
PERSISTENCEKIT_INTERFACE is also 7.2.0.

### 7.1.0 -- 2026-10-17

I-21a (new invariant): every quoted SQL string literal and identifier a backend writes doubles
each quote by Unicode scalar, so a quote followed by a combining mark is
doubled. Swift sites (the literal predicate rendering, the SQLite and
PostgreSQL text column defaults, the inventory preflight's key identifier,
`openExisting`'s `PRAGMA table_xinfo`, `VACUUM INTO`, the geometry
`ATTACH`) go through the package-scoped `SQLQuoting`; Rust was already
correct. MINOR: a new invariant (no public API change). PERSISTENCEKIT_INTERFACE
is also 7.1.0.

### 7.0.0 -- 2026-10-17

B-30: Rust `StoragePredicate::Like(Column, String)` is removed; the one LIKE
predicate is `LikePattern(Column, String, Option<char>)` (Swift
`.like(column, pattern, escape:)`). Its last callers outside PersistenceKit,
SynapseKit and GeniusLocusKit, switched in step 2 (like-underscore-parity
step 3). MAJOR: a removed public variant. PERSISTENCEKIT_INTERFACE is also 7.0.0.

### 6.0.1 -- 2026-10-17

B-12b gains the accepted residuals of ruling R-63: the content-derived tables
written in the clear under Mode 2, accepted while nothing selects Mode 2 and
sealed through `mootx01 upgrade` before any product offers it. The SQLite
symlink-refusal invariant, which shared the number I-22 with the residency
rule, is renumbered I-29; I-22 is the residency rule only (comment-trim).
PATCH: no contract change. PERSISTENCEKIT_INTERFACE is also 6.0.1.

### 6.0.0 -- 2026-10-17

I-9a: a refused PostgreSQL connection string raises one error kind in both
ports, `StorageError.invalidConfiguration` / `StorageError::InvalidConfiguration`,
with the reason `invalid connection string: <reason>`. Swift raised
`invalidQuery` and Rust `BackendError` (`postgres connect: invalid connection
string`, with no reason). Rust now parses the string before it connects, so a
refused string is no longer reported as a connect failure. The error table's
`invalidConfiguration` row names the case. MAJOR: a caller matching on the
old case stops matching (no caller in the repo did). PERSISTENCEKIT_INTERFACE
is also 6.0.0.

### 5.2.0 -- 2026-10-17

B-30 (new): LIKE matching is one rule on every backend, SQLite's built-in
LIKE (`_` one character, ASCII case-insensitive, no Unicode folding), with an
optional escape character: Swift `like` gains `escape:` (defaulted), Rust gains
`LikePattern(Column, String, Option<char>)` beside `Like(Column, String)`,
which is that predicate with no escape. Additive for constructors: existing
`Like(..)` and `.like(column, pattern)` calls compile unchanged. A source break
for matchers under the closed-enum rule: an exhaustive Rust `match` on
`StoragePredicate` needs a `LikePattern` arm, and a Swift `case .like(let c,
let p)` pattern binds the escape (no matcher outside PersistenceKit exists in
the repo). Behaviour changes, on both Rust forms and Swift `like`: the Rust
InMemory row store now honours `_` and folds ASCII only (it folded full
Unicode); the Rust InMemory dataset store now honours `_`, `%` in the middle
of a pattern and ASCII case; the Swift InMemory matcher now ignores ASCII
case and lets `%` and `_` match a newline; PostgreSQL (both ports) now
ignores ASCII case and treats backslash as a literal. C-2 names the LIKE
fixtures. PERSISTENCEKIT_INTERFACE is also 5.2.0.

### 5.1.0 -- 2026-10-17

The Rust estate swap (`estate_migration::swap_in_encrypted_copy`) reports every
plaintext file it leaves behind: the retained original and each sidelined
`-wal` / `-shm` sibling, through EstateEncryption's reporting swap. Additive; no
behaviour change to the file work. PERSISTENCEKIT_INTERFACE is also 5.1.0
(estate-review-defects step 2).

### 5.0.1 -- 2026-10-17

I-9a: the PostgreSQL connection string's user name and password are
percent-decoded, and a refused string's error names the problem, never the
string. Swift fixed on both counts (it passed the password percent-encoded and
put the whole URL, password included, in the error); Rust already behaved so
through tokio-postgres and now has the same tests. PATCH: a bug fix, no surface
change. PERSISTENCEKIT_INTERFACE is also 5.0.1.

### 5.0.0 -- 2026-10-17

B-12: the raw-connection key helper is `apply_install_encryption_to_conn_with_backup`
only; the two-argument form is removed (install-key-custody step 3). No
behaviour change for a caller of the remaining form. PERSISTENCEKIT_INTERFACE
is also 5.0.0.

### 4.1.0 -- 2026-10-17

I-3: a PostgreSQL TIMESTAMPTZ read accepts exactly the write clamp's range,
0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z after the floor to the
millisecond. A stored value outside it, `±infinity` included, raises
`corruptStoredValue` / `CorruptStoredValue` naming the table, the column and
the stored value, in both ports and on every read path, never a clamp
(pg-timestamp-range, ruling 2026-10-17). This closes the open divergence
(Rust refused only beyond chrono's range and without the value; Swift read a
far `Date`). I-3a and I-3b record the one error text and skip log that carry
a value. PERSISTENCEKIT_INTERFACE is also 4.1.0.

### 4.0.0 -- 2026-10-17

I-22, I-22a: `EstateConfiguration.residentIndexBudget` /
`resident_index_budget` is removed in both ports; there is no per-estate cap,
only the one `ResidentMemoryLedger` cap (multi-estate-mount). I-22 now states
that the configuration carries no cap and defines `ResidentIndexBudget` as the
ledger's cap type, which stays. I-22a's closing sentence now records that
SynapseKit's `VectorStore` charges the ledger. MAJOR: a public field and its
initializer parameter are removed (VERSIONING.md §1.1). PERSISTENCEKIT_INTERFACE
is also 4.0.0.

### 3.23.0 -- 2026-10-17

Install key custody, step 1 (rulings R-32, R-33, R-38, R-40, R-43 item 3, R-45,
R-46, R-55). B-12 gains "The file decides": both ports key a SQLite open from
EstateEncryption's file classification, not from the key's presence. A key
beside a plaintext file no longer refuses the open: the estate opens plaintext
and reports `encryption_pending`. An empty file is a new estate. Rust keys an
encrypted or new estate through `load_install_key` (K-6 restore, never
creates), its failure final, with the backup location from
`EstateConfiguration::install_key_backup`. An empty file with other hard links
is refused. Estate removal on Rust goes through the re-exported
`remove_install_key` (R-33, R-45). B-29 notes the pending estate's plaintext
configuration. PERSISTENCEKIT_INTERFACE is also 3.23.0.

### 3.22.0 -- 2026-10-17

I-3: the PostgreSQL read rule. A TIMESTAMPTZ reads back as its microseconds
floored to the millisecond, in both ports; Swift builds the `Date` with the new
`ISO8601.date(epochMilliseconds:)`, so it is bit-identical to the SQLite and
InMemory read (pg-timestamp-exact). This removes the PersistenceKit cause of
the known gap GENIUSLOCUSKIT_SPEC I-9c records; that text is GeniusLocusKit's
to update. PERSISTENCEKIT_INTERFACE is also 3.22.0.

### 3.21.0 -- 2026-10-16

No contract change: tests in both ports remove every file they make, pass
or fail (Rust `ScratchDir`, Swift `.persistenceScratchDirectory`; INTERFACE § 1).
PERSISTENCEKIT_INTERFACE is also 3.21.0.

### 3.20.0 -- 2026-10-16

I-22a: `ResidentMemoryLedger`, one process-wide ledger with one shared cap
for resident index memory, both ports (MULTI_ESTATE_SERVE_SPEC,
multi-estate-mount). PERSISTENCEKIT_INTERFACE is also 3.20.0.

### 3.19.3 -- 2026-10-16

No contract change: PERSISTENCEKIT_INTERFACE 3.19.3 completes the list of
binaries that link both SQLCipher and the system SQLite3 module.
PERSISTENCEKIT_INTERFACE is also 3.19.3.

### 3.19.2 -- 2026-10-16

No contract change: PERSISTENCEKIT_INTERFACE 3.19.2 records which binaries
link both SQLCipher and the system SQLite3 module. PERSISTENCEKIT_INTERFACE is
also 3.19.2.

### 3.19.1 -- 2026-10-16

No contract change: PERSISTENCEKIT_INTERFACE 3.19.1 scopes its one-engine
statement to production code. PERSISTENCEKIT_INTERFACE is also 3.19.1.

### 3.19.0 -- 2026-10-16

The vendored SQLCipher engine is its own package, `packages/libs/SQLCipher`
(ruling R-43); PersistenceKit depends on it and no longer vends it, so its
Swift products are seven. PERSISTENCEKIT_INTERFACE is also 3.19.0.

### 3.18.1 -- 2026-10-15

No contract change: the Swift PostgreSQL test helper treats an empty
`POSTGRES_TEST_URL` as unset (INTERFACE § 1). PERSISTENCEKIT_INTERFACE is
also 3.18.1.

### 3.18.0 -- 2026-10-15

- B-10 names the PostgreSQL `_storagekit_audit` layout column by column,
  one layout in both ports (ruling R-35): Swift PostgreSQL moves to the Rust
  layout; a Swift-layout table is refused at open with a fix-it and converted
  only by the Rust `audit_layout_ladder()` hop that `mootx01 upgrade` runs;
  converted rows keep `packed`'s 40-bit physical time.
- Rust PostgreSQL HLC-typed row columns read back through `HLC::from_packed`,
  the inverse of the `HLC::packed` they are stored as.
- Swift products are eight: `PersistenceKitPostgreSQLTestSupport` (ruling
  R-26), for test targets only. PERSISTENCEKIT_INTERFACE is also 3.18.0.

### 3.17.0 -- 2026-10-15

B-29: the shard writer is in both ports (Rust `SqliteShard`, twin of Swift
`SQLiteShard`), keyed with the estate configuration's key; a consuming kit
writes shards through it. PERSISTENCEKIT_INTERFACE is also 3.17.0.

### 3.16.1 -- 2026-10-15

B-29 and B-2a: the in-transaction refusal of the shard merge gives its real
reason (the merge's own BEGIN IMMEDIATE cannot nest, and a shard attached
inside an open transaction cannot be detached; SQLite accepts the ATTACH
itself). Swift `mergeShard` now refuses before the connection is touched, so
both ports match. The merge delivers no row change notifications; wrappers
serving a shard-merging consumer must forward it. B-29 states that a shard
writer keys the shard with the estate's own key (the sibling `db.key` only
for an estate that adopted it). PERSISTENCEKIT_INTERFACE is also 3.16.1.

### 3.16.0 -- 2026-10-15

B-29 covers both ports: Rust `Storage::merge_shard` is the twin of Swift
`SQLiteStorage.mergeShard` (same bracket, key source, gate and in-transaction
refusal; `FeatureGated` default; wrappers forward), and a consuming kit merges
through it rather than a private connection on the estate file. B-2a's DDL
list names the merge in both ports. PERSISTENCEKIT_INTERFACE is also 3.16.0.

### 3.15.2 -- 2026-10-15

Known gap G-1 withdrawn, and the Known gaps section with it (ruling R-25):
on PostgreSQL the per-open `estateID` is not the estate's identity (the
manifest's `estate_uuid` is), and its readers are the queue store IDs and
the preference table's fallback audit estate ID, not telemetry tags. The
`EstateConfiguration.estateID` / `estate_id` doc comments in both ports now
say so. Docs and comments only. PERSISTENCEKIT_INTERFACE is also 3.15.2.

### 3.15.1 -- 2026-10-14

Known gaps: G-1, a per-open `UUID()` estate ID on PostgreSQL makes telemetry
tags unstable across opens (aria-mcp-server). Docs only.
PERSISTENCEKIT_INTERFACE is also 3.15.1.

### 3.15.0 -- 2026-10-14

PostgreSQL: one database is one estate (ruling R-10). PERSISTENCEKIT_INTERFACE
is also 3.15.0 and names the new constants.
- New I-9a: the connection string names the estate; its tables live in the
  fixed schema `moot`; the PostgreSQL backend reads no estate ID, so every open
  of one database reaches the same data. The pool creates `moot` on its first
  connection, before any connection is handed out, tolerating a concurrent
  creator (23505/42P06); every pooled connection pins `search_path` to
  `"moot", public`. This replaces one schema per estate ID
  (`pk_<estate id>`), under which a reopen with a new estate ID saw an empty
  estate.
- `open(schema:)` / `apply_schema` creates tables and runs the ladder under a
  database-scoped session advisory lock, key `0x6D6F6F746F70656E`, shared by
  both ports, so concurrent opens from either port serialise. I-7's "No
  lock" bullet, which said neither port locked the ladder, is replaced. Each
  port pins the key in a unit test and has a concurrent-open test. Each port
  also pins the schema names and the concurrent-creator SQLSTATEs in unit
  tests needing no server.
- Earlier `pk_<...>` schemas are debris: PersistenceKit leaves them alone;
  `mootx01 upgrade` moves them into `moot_archive` in the same database and
  deletes nothing. PersistenceKit never creates or reads `moot_archive`.
- Tests: each PostgreSQL test (and each conformance factory call) uses its own
  database; the reopen-with-a-new-estate-ID gate runs in each port (§3, C-8).

### 3.14.0 -- 2026-10-14

Synced to the code. The version jumps from 1.40.3 to 3.14.0 because SPEC and
INTERFACE now carry the kit's single version: PERSISTENCEKIT_INTERFACE is also
3.14.0.
- Dataset store: §1, §2, I-1 and B-18 said PostgreSQL inherits the
  `featureGated("datasetStore")` default; both ports' PostgreSQL storages return
  a working store (Swift `PostgreSQLDatasetStore`, Rust `PgDatasetStore`). The
  default now reads as applying only to a conformer that provides none.
- Nested transactions on Swift SQLite fail at once with `transactionConflict`
  (B-2a, B-3); B-3 said they waited 60 s. B-3 also said two isolation levels
  map to `BEGIN IMMEDIATE`; all three do.
- §3: dependencies and diagram stated as the manifests have them (SubstrateTypes,
  MootProductIdentity, IntellectusLib, postgres-nio, swift-nio-ssl; the Rust
  crate list), with the seven Swift products (adds SQLCipher,
  PersistenceKitReplication, PersistenceKitTestSupport), the seven test
  targets and the make test commands. §2 points the audit value model at
  SUBSTRATETYPES_SPEC.
- I-14: the Rust SQLite engine is `rusqlite` 0.31 with
  `bundled-sqlcipher-vendored-openssl` and `limits`, not plain `bundled`.
- B-11: Swift streams drop the newest change once 1,024 are buffered
  (`bufferingOldest`); Rust channels are unbounded. It said a slow subscriber
  may drop the oldest.
- B-19 cites the no-echo invariant as CONVERGENCEKIT_SPEC I-10.
- Added to the body, from the code: the SQLite stamped-incomplete repair and
  `LadderColumn` (I-7); B-24 WAL checkpoint brackets (stated as the code has
  them since 1.29.0: the bulk bracket bounds the checkpoint, it does not suspend
  it); B-25 literal predicates and partial indices; B-26 bounded inventory
  snapshot; B-27 `openExisting` (Swift); B-28 snapshot registry, GC pin,
  erasure ledger and overlay; B-29 SQLite shard write and merge (Swift).

### 1.40.3 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.40.2 -- 2026-10-12

Combines the entries of two development lines (one to 1.40.1, the other to 1.29.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first. Reconciled: both lines added a rule numbered B-21; the first line's PostgreSQL bind rule keeps B-21, and the second line's bounded IN lists and SQLite transaction gate are renumbered B-22 and B-23 (citations updated). The transaction gate now sits beside the first line's foreign-write gate (B-2a); the explicit bracket API stays removed.

### 1.29.0 -- 2026-10-09

B-23 amended (bulk-write bracket, INTERFACE 1.30.0). The bracket no longer turns the automatic WAL checkpoint off for its body; it raises the threshold to a bound: an enclosing deferred bracket's `walPages` (B-24), else `bulkWriteWALPages` / `BULK_WRITE_WAL_PAGES` = 32,768 pages (about 128 MB at 4 KB pages). With checkpoints off the log held the whole pass: a basis retrain's re-embed inside the drain finisher left a 1 GB WAL at 100,000 drawers (Rust, measured), and 23.5 GB (Swift) and 50 GB (Rust) on 1.17M-drawer estates, which filled the disk. At the bound SQLite checkpoints once the log passes it and the next write restarts the log, so the file never holds more than the bound plus one transaction, whatever the length of the pass; a checkpoint still folds many commits, so the bracket keeps its purpose. The outermost close still runs one `wal_checkpoint(TRUNCATE)`, returning the file to zero bytes, on success and on failure. A deferred bracket opened inside a bulk bracket leaves the bulk bound in place; a bulk bracket opened inside a deferred bracket takes the deferred bound. Durability is unchanged.

### 1.28.0 -- 2026-10-09

B-10: the Rust port's SQLite and PostgreSQL backends create `_storagekit_audit_chrono` on (`physical_time`, `logical_count`, `node_id`) on every open, as Swift SQLite already did. Without it a cursor read (`iterate(after, None, limit)`) sorted the whole audit log for every page: the duty census and the anomaly sweep fold the log a page at a time from a stored cursor, and on a 1.17M-drawer import the Rust finisher spent most of its time there. Measured at 1M audit rows, release, ms per 512-event page: Rust 44 (first page) / 26 (past a cursor near the end) without the index, 0.19 / 0.19 with it; Swift, which had it, 0.42 / 0.42 (58 / 40 with it dropped). An index-only addition; populated estates get it on their next open, `mootx01 upgrade` included.

### 1.27.0 -- 2026-10-08

B-25 (literal predicates): `StoragePredicate.literal(p)` selects the same rows as `p` on every backend. SQLite and PostgreSQL compile it with `p`'s values written as literals (`StoragePredicate.literalSQL()`, the rendering partial-index DDL uses) and bind nothing for it; InMemory evaluates `p`. A predicate the literal rendering cannot hold is refused with `invalidQuery`, never compiled another way. The partial-index invariant below gains its consequence: SQLite answers a bound query from a partial index but re-checks each bound term against the table row, so a query that must read the index alone (a count whose index key does not carry every predicate column) wraps the index's own predicate in `literal`. Wrap only fixed predicates, never caller-supplied values, since each distinct literal text is a distinct cached statement.

### 1.26.0 -- 2026-10-08

B-24 deferred-checkpoint bracket (INTERFACE 1.27.0). SQLite checkpoints from inside whichever commit pushes the WAL past its threshold (1000 pages by default). A long run of steady commits that each dirty hundreds of scattered pages of a large database (a drain's duty batches) therefore pays a checkpoint, a copy of those pages into the main file and an fsync, on nearly every commit. `withDeferredCheckpoints(walPages:)` raises the threshold for its body: one checkpoint folds many commits and a page rewritten by several of them is copied once. Invariants: the WAL stays bounded by the threshold plus one commit; readers on other connections are never blocked (the automatic checkpoint is passive); durability of committed transactions is unchanged; the default threshold returns when the outermost bracket closes, also on failure; a bulk-write bracket (B-23) open inside or around it suspends checkpoints outright and then hands the deferred threshold back.

### 1.25.0 -- 2026-10-08

Partial indices (INTERFACE 1.26.0): an `IndexDeclaration` with a predicate is created by the SQL backends as `CREATE INDEX ... WHERE <predicate>`, the predicate written with literal values in one spelling both dialects accept and both ports render byte-identically (it is part of the layout signature). Invariant: a kit declares a partial index from the same `StoragePredicate` value its query is built from, so the query's WHERE carries the index's terms; SQLite then answers the parameterised query from the partial index. A predicate an index cannot hold is refused, never silently dropped. Every open creates declared indices `IF NOT EXISTS`, so an index-only addition reaches a populated estate on its next open, `mootx01 upgrade` included, without a schema version change.

### 1.24.0 -- 2026-10-08

B-23 (bulk-write bracket). A whole-estate pass that commits many large transactions paid a WAL checkpoint, and its fsync, inside whichever commit crossed the 1,000-page auto-checkpoint threshold (a 10 s stack sample of a 1.17M-drawer re-embed: 1,657 of 2,480 samples in `sqlite3_wal_checkpoint_v2`). `Storage.withBulkWrites` / `with_bulk_writes` sets `wal_autocheckpoint = 0` for its body, restores the default when the outermost bracket ends, and runs one `wal_checkpoint(TRUNCATE)` (which also returns the grown WAL file to zero bytes). Commits inside remain exactly as durable as outside: committed transactions live in the WAL and survive a crash, only their migration into the main file is deferred. The checkpoint runs on success and on failure; on failure its own error is dropped so the caller sees the body's error. A checkpoint a reader keeps from completing reports busy in its result row and is finished by the next commit's automatic checkpoint. Backends with no WAL run the body unchanged.

### 1.40.1 -- 2026-10-07
The PostgreSQL statement-failure note no longer says the
ConvergenceKit apply paths discard a failed `deleteSync`: they propagate it (CONVERGENCEKIT_SPEC B-9); only the
column-HLC clear is still tolerated. No behaviour change in PersistenceKit.

### 1.40.0 -- 2026-10-07

D-2: UUID text is exactly 36 bytes, hyphenated, either case, read
by the new `RowKeyDerivation.uuid(fromText:)` / `parse_uuid_text` in both ports. Rust's row key no longer passes the
simple, braced or urn form through, and Swift's no longer passes a NUL-tailed UUID through; both derive them (D-3). No
writer produces those forms, so no stored row key changes. The SQLite row-key sites read a `.text` key through the same
parser: Swift `extractRowKey` and `fetchMatchingRowKeys`, Rust `extract_row_key` (through `deterministic_row_key`),
`fetch_matching_keys` and `dataset_row_key`. Swift SQLite binds `.text` with its UTF-8 byte count and reads it by
`sqlite3_column_bytes`, so a NUL and what follows it are stored and read whole, as in Rust; before, the value ended at
the first NUL on write and on read. New I-3c states it. A SQLite delete of a single-column TEXT-key row announces the
insert's key, `deterministicRowKey` of the stored text, in both ports (Swift `fetchMatchingRowKeys`, Rust
`fetch_matching_keys`); a key that is not UUID text was dropped from the delete notification before. A key value not
stored as TEXT (an INTEGER key) and the empty text are not announced on delete in either port: their insert key was a
random UUID.

### 1.23.0 -- 2026-10-07

- B-22 (SQLite transaction gate): Swift callers queue first-in first-out
  behind the open transaction with no time limit instead of throwing
  `transactionConflict` after 60 s; a true nested transaction is recognised
  through the running block's task and fails at once; a cancelled waiter
  leaves the queue. The Rust bracket owner already made other threads wait
  without a limit; B-22 states both. A multi-part import across hundreds of
  wings was refused with `transactionConflict … after 60 s wait` behind a
  125,000-row window.

### 1.22.0 -- 2026-10-07

- B-21 (bounded IN lists): the 900-value-per-statement bound for `IN` lists
  built from caller-supplied or data-sized lists, and the helpers that apply
  it for reads, updates and deletes in both ports. An import of a 34,585-drawer
  estate stopped on a single 34,585-id `IN` statement refused by SQLite.

### 1.39.0 -- 2026-10-06

B-12a protected-columns map: `estate_preferences.value` joins `drawers`. GeniusLocusKit's
estate preferences table declares `keyID` and holds user settings, including the Jev judge's API key, so on a
row-encryption estate its `value` column is sealed per row like drawer content; `key` (the row name, primary key and
upsert conflict column) and `updated_at` stay plaintext. Both ports' maps agree. No other behaviour changes.

### 1.38.1 -- 2026-10-06

- B-2c: `executeSimple` (transaction control, DDL, custom migration SQL) also reads its result to the end through
  `PostgreSQLRows`, so the "every statement" wording holds; a cancellation while rows stream marks the block and is
  rethrown as `CancellationError`, not mapped.

### 1.38.0 -- 2026-10-06

- B-2c, B-5: a PostgreSQL statement that fails while its rows stream raises its mapped error (`duplicateKey`,
  `appendOnlyViolation`, `backendError`) for every read and write, pooled and in a block, and in a block marks the
  transaction. Before this, a Swift pooled `query`, lenient scan, `count`, audit `iterate`, and every other read loop let
  the raw driver error through; only `update` / `delete` and reads inside a block mapped it. Swift maps it in the row
  sequence every statement returns (`PostgreSQLRows`) and drains statements whose rows it does not use
  (`executeDrained`); Rust already mapped it (its driver reads every row before `query` returns). Live gate on both ports.
  Forward only.

### 1.37.1 -- 2026-10-06

- B-5: a Swift PostgreSQL update or delete whose error arrives
  while its `RETURNING 1` rows stream maps as a start-of-statement error does (`appendOnlyViolation` for the
  append-only trigger), and marks the block's transaction (`executeCountingReturnedRows`).

### 1.37.0 -- 2026-10-06

- B-5: Swift PostgreSQL `update` and `delete` return the
  server's affected-row count (`RETURNING 1`, counted), pooled and in a transaction block, as the contract
  already said and Rust already did. Before this they returned 0 and 1 whatever the count. Forward only: queue
  rows a Swift PostgreSQL claim stranded in `cur` are not repaired.
- Folded in: I-3: Swift `ISO8601.date(from:)` floors
  fraction digits past the millisecond, as Rust `parse_iso8601` does, so the stated reading and write-back
  differences are gone: `.4996` reads as `.499` and `.9995` stays in its own second in both ports. The shared
  fixture `timestamp_text_edges.tsv` gains a fourth column, `read`, for reader-only rows, and two such rows.

### 1.36.2 -- 2026-10-06

- I-3: a `Date` resolves about an eighth of a
  microsecond at today's dates, so a long fraction lands on a millisecond boundary only within about 60 ns.

### 1.36.1 -- 2026-10-06

- I-3 states the reader year range (0000-9999;
  the writer 0001-9999), and for fractions longer than three digits keeps two effects apart: what each port reads,
  and the one-millisecond write-back difference (Swift rounds, Rust floors).

### 1.36.0 -- 2026-10-06

- I-3 states one accept set for both readers; the list of
  forms on which they disagreed is gone. Swift now refuses text after `Z` or after the offset, `+0200`, `+02`,
  `+2:00`, `+24:00`, `+02:60`, slash date separators, days past the month's end (the formatter rolled them over)
  and Julian-only days, and reads offset forms with its own proleptic Gregorian parser instead of
  `ISO8601DateFormatter`; Rust now refuses a leap second with an offset and the U+2212 minus sign. Twenty-eight rows
  added to `timestamp_text_refusals.tsv`; Swift reads the fraction as integer nanoseconds and holds the instant inside
  its own second, so a long run of nines no longer rounds into the next second. No writer emits a refused form.

### 1.35.0 -- 2026-10-06

-
  - New I-3b, the lenient scan: both PostgreSQL ports skip one unreadable row and return the rest, as SQLite
    does; every wrapping row store forwards the scan (the caching wrapper in both ports, the Rust hashing
    wrapper and the Rust GeniusLocusKit derivation sync storage did not, so the default dropped the whole scan);
    the caching wrapper never caches a lenient result.
  - I-3a: the Rust blob, key, audit, count and schema-version reads raise `CorruptStoredValue` instead of
    panicking (a query that fails is still `BackendError`), an audit HLC component outside 32 bits
    raises instead of wrapping, and the Rust dataset counts raise instead of reading 0. The server catalogue reads are named as the
    exception.

### 1.34.1 -- 2026-10-06

- I-3 states the reader differences that remain outside
  the refused forms.

### 1.34.0 -- 2026-10-06

- I-3:
  - Refused forms: both readers refuse a lowercase `t` or `z`, a space, a separator other than `T` and an
    hour above 23, pinned by the new shared fixture `timestamp_text_refusals.tsv`. No writer emits them.
  - Rust whole-second form: only the tunnel ledger uses it; recall-trace times and bounds are milliseconds.

### 1.33.0 -- 2026-10-06

- 2026-10-06: correct going forward, no repair of stored data.
  - I-3a: the Swift PostgreSQL reader raises `corruptStoredValue` on a value it cannot decode, as Rust does;
    before, it read as `.null`, so an unreadable `revoked_at` read as a live grant.
    - Each declared type reads only from the server types Rust accepts (UNKNOWN included for text; the extension
      types citext, ltree, lquery and ltxtquery are a stated Swift narrowing). The type is checked before
      nullability, so a NULL in a drifted column raises in both ports.
    - A fingerprint must be exactly 32 bytes in both ports.
    - The other Swift PostgreSQL reads became strict too, raising instead of reading as absent or 0: the blob
      (which must be BYTEA), the blob key, the audit before-state and reason, the schema-version value (open path
      and rename), and the row, audit and dataset counts (`decodeCount`). The Rust twins that panic or read 0 are
      named.
  - B-21: JSON binds as its text in a JSONB parameter in both ports. Before, Rust bound it as BYTEA and Swift as a
    TEXT-typed parameter, and PostgreSQL refused both, so no JSON write succeeded on PostgreSQL. Swift no longer
    substitutes `"{}"` for bytes that are not UTF-8; both ports refuse them, and the refusal ends a transaction
    block in both. The shared fixture gains JSON rows.
  - I-7: the ladder-end rule and `ladderEndsAtDeclaredVersion` / `ladder_ends_at_declared_version`, asserted for
    every kit declaration in both ports; every ladder already ended at its version. Rust PostgreSQL estates
    stamped before 1.32.0 are not repaired.

### 1.32.0 -- 2026-10-06

-
  - I-7: Rust PostgreSQL applies declared migrations: all nine operations, one transaction per hop, the
    ladder-hole refusal, the per-kit key and the global maximum. Swift PostgreSQL now records the declared
    version whenever its ladder ends below it, as both SQLite runners do; before, it did so only when no hop
    was pending. The operation SQL is pinned by the new shared fixture `postgres_migration_sql.tsv`. Rust
    PostgreSQL CREATE TABLE now carries declared column defaults and Swift's trigger text.
  - I-7 also states the kept declarations and declared-column reads (both PostgreSQL ports), the float-default
    text exception, defaults on pre-existing tables, Rust PostgreSQL estates stamped before this version, and
    the absent ladder lock.
  - New I-3a: the Rust PostgreSQL reader raises `CorruptStoredValue` on a decode error instead of reading
    NULL, decodes JSON and JSONB, and reads fingerprints through `from_wire_bytes`. The Swift reader and the
    Rust `Json` bind are open rulings.
  - I-3: the GeniusLocusKit Rust grant writer stores native timestamps; its own formatter is gone.
  - B-21: the live read-back of fingerprints and arrays runs.

### 1.31.1 -- 2026-10-06

- I-3 "One codec" names exactly what uses the codec and
  the two formatters that remain: the Rust grant writer (ruling open) and the Swift ledger's `isoTimestamp`.
  The 1.31.0 entry claimed both kits' calendar code was gone; the Rust grant writer's remains. No
  behaviour change.

### 1.31.0 -- 2026-10-06

- I-3:
  - New `timestamp::format_iso8601_whole_seconds`, the tunnel ledger's form.
  - LocusKit and GeniusLocusKit Rust call the public codec directly. Their own calendar code is gone.

### 1.30.0 -- 2026-10-06

- New B-21:
  - Rust PostgreSQL binds a fingerprint as its 32 wire bytes and an array as JSON text,
    byte-identical to Swift on a shared fixture. Before this, both failed with a named error.
  - Swift maps a non-finite float array element to null; before this, the bind crashed the
    process.
  - The Swift binds are the internal `postgresFingerprintBytes` and `postgresArrayJSONText`.

### 1.29.0 -- 2026-10-06

- Codec part of R4 A. I-3: the Rust timestamp codec
  is public as `persistence_kit::timestamp` (`format_iso8601`, `parse_iso8601`,
  `clamp_round_trip_ms`). The SQLite backend calls it, and kits read their text dates
  through it in both ports. The GeniusLocusKit grant dates are now among them.

### 1.28.0 -- 2026-10-06

- Small-store parity:
  - I-3: the PostgreSQL writer follows the SQLite writer's rules in both
    ports: the clamped millisecond, bound as exact microseconds.
    - Swift `ISO8601` moves to PersistenceKit core and is public, with the new
      `epochMilliseconds(from:)`.
    - Rust's clamp is the shared `clamp_round_trip_ms`.
    - LocusKit reads and writes its text timestamps through `ISO8601`.
  - B-2c and the error table: Swift maps SQLSTATE 23505 to `duplicateKey` and
    the append-only trigger to `appendOnlyViolation`. Both ports now key on
    SQLSTATE; Rust matched message text before.
  - B-4: InMemory RowStore ORDER BY uses the I-26 total order in both ports,
    and a negative limit or offset means none (Swift InMemory and
    PostgreSQL).
  - Rust PostgreSQL binds a NULL value as an untyped NULL. A typed NULL was
    refused for TEXT, UUID and BYTEA parameters.
  - Both ports test the append-only error by the trigger message's exact
    shape and take the table name from it.
  - Rust PostgreSQL `BackendError` text withholds the server message for
    SQLSTATE classes 22 and 23, which can quote row values.
  - Rust PostgreSQL does not bind fingerprint or array values. The statement
    fails with a named error and never stores NULL in the value's place.
    Swift binds them as bytes and as JSON text.

### 1.27.1 -- 2026-10-05

-
  - B-2c on PostgreSQL now states what the failing statement raises in each
    port. Swift raises `backendError` for every driver error; Rust maps a
    duplicate key to `DuplicateKey`. It also states that a block passing the
    error up fails with that error, while a block that catches it fails with
    `transactionEnded`.
  - Connection hygiene, both ports: a connection whose ROLLBACK fails is
    discarded (Swift now has `PostgreSQLPool.discard`). Swift releases the
    connection when BEGIN fails. Rust discards the bracket connection on a
    panic in the block (a guard disarmed on every normal return), and issues
    ROLLBACK after a failed BEGIN or COMMIT.
  - InMemory dataset `queryRows`: a negative `limit` means no limit (Swift).
    Under I-26, -0.0 now sorts before +0.0, and a column mixing uuid and text
    values orders all text before all uuids. The RowStore comparator
    interleaved them by uuid text.

### 1.27.0 -- 2026-10-05

- PostgreSQL transactions and sort order.
  - B-2c is extended to PostgreSQL in both ports. A failed statement marks
    the block's transaction ended. Every later operation on its stores, and
    the COMMIT, fail with `transactionEnded`, and the bracket rolls back. Only
    statements mark, not decode or validation errors. No SAVEPOINT is used on
    PostgreSQL. The tolerated `deleteSync` in ConvergenceKit is a behaviour
    change on PostgreSQL. The `transactionEnded` row of the error table
    names both backends.
  - I-26 states the dataset sort order: a total order that NULL starts,
    followed by type rank and exact numeric comparison. NaN comes last,
    ordered by bit pattern, and equal numbers order int, then -0.0, then
    other floats. One function per port replaces the four copies of the
    comparator. It governs the PK pre-sort, InMemory `queryRows` ORDER BY
    (Swift now uses it as Rust did) and InMemory `columnStats` min/max. The
    InMemory dataset predicates keep SQL comparison semantics. A shared
    fixture gates both ports.

### 1.26.3 -- 2026-10-05

- Correction: I-3 limits the proleptic read-side claim to the
  canonical `...Z` shape. Swift parses other shapes (offsets) with
  `ISO8601DateFormatter`, which reads dates before 1582-10-15 as Julian.

### 1.26.2 -- 2026-10-05

- I-3 now states the
  SQLite timestamp text:
  - the format;
  - the proleptic Gregorian calendar, in both ports and on both sides;
  - the millisecond clamp bounds, with the year-9999 ceiling keeping
    `.999`;
  - Swift's millisecond rounding;
  - the shared fixture `Tests/Conformance/timestamp_text_edges.tsv`.

  The Swift writer no longer prints Julian dates before 1582-10-15, and no
  longer drops the last fraction at the year-9999 clamp. Stored text for
  instants from 1582-10-15 on is unchanged.

### 1.26.1 -- 2026-10-05

- Correction: B-2a the Swift cache admits no
  row read across an eviction (generation check); the Rust PostgreSQL block row
  store is uncached. B-2c covers the tolerated changed-columns pre-read (Swift),
  scopes the RELEASE check to Rust, makes the Swift seam DEBUG-only, and states
  the PostgreSQL aborted-transaction behaviour and its open ruling.

### 1.26.0 -- 2026-10-05

- No block may be non-atomic on any backend:
  - B-2a: every block writes through its own handles; the storage's decorators
    (CachingRowStore, SensitivityFilteredStorage) wrap the transaction's own
    handles. The PostgreSQL `poolSize` of at least 2 per open block is gone:
    a block's writes are all on its one connection.
  - B-2a: the Rust explicit `begin_transaction` / `commit_transaction` /
    `rollback_transaction` bracket API is removed; every Rust transaction is a
    block. Rust `with_transaction` runs a block with the caller's error type.
  - B-2a: Rust SQLite `append_rows` reports one notification per row at commit,
    as Swift does; the Rust InMemory dataset store reports none.
  - B-2c (new): the SQLite autocommit check, `transactionEnded`, and the
    test-only full-disk seam in both ports.

### 1.25.4 -- 2026-10-05

- Correction: a failed migration hop reports `migrationFailed` /
  `MigrationFailed` for its target version in both ports (Rust passed the raw
  operation error through). A nested level whose `ROLLBACK TO` fails is not
  RELEASEd into its parent in either port.

### 1.25.3 -- 2026-10-05

- Correction: Rust SQLite migration hops and ladder replay now run
  as one transaction level each (BEGIN..COMMIT, or a SAVEPOINT inside the
  thread's open bracket); before this they ran statement by statement, so a
  failed hop left its earlier DDL behind (I-7). 1.25.2's "as Rust's already
  did" was wrong; both ports now match. The poison rule is stated as untested.

### 1.25.2 -- 2026-10-05

- Correction: owner DDL nests as a SAVEPOINT on SQLite
  in both ports (Swift migration hops and ladder replay now do, as Rust's
  already did); `mergeShard` is a gated write; the failed-`ROLLBACK TO` poison
  rule; the Rust dataset `append_rows` notification gap stated with its ruling.

### 1.25.1 -- 2026-10-05

- Correction: B-3 states the nesting forms (no longer "no
  savepoints"); B-2a states the Rust explicit-bracket panic hazard and the
  PostgreSQL cost of blocks that write through `storage.rowStore`, each with
  its open ruling; B-2b defines "storage", makes write-after-the-block the
  default and allows a fixed order only where a kit SPEC names it, and states
  that a second Storage instance on one SQLite file is ungated.

### 1.25.0 -- 2026-10-05

- Storage transaction brackets:
  - B-2a: Swift no longer has an explicit `RowStore` transaction bracket; every
    transaction is a block with an owner. The conformance gap is closed. Rust
    brackets stay, thread-owned. Dataset `appendRows` waits for a foreign
    transaction and nests (SAVEPOINT) inside the owner's on both ports.
  - B-2a: schema and dataset DDL are gated writes on SQLite and InMemory
    (review finding F6); the Rust InMemory dataset store is the stated exception.
  - B-2a: row change notifications on SQLite are delivered at commit, in write
    order, and discarded on rollback, in both ports, as InMemory already did
    (review finding C6). Per-backend differences stated.
  - B-2b (new): the cross-storage write-order rule, with the stall report as
    its diagnostic (Q2 A).
  - `appendRows` contract text no longer names the bracket.

### 1.24.4 -- 2026-10-05

- B-2a: an InMemory level cannot commit
  while a nested level opened inside it is still open (refused, rolled back,
  `transactionConflict`), replacing re-parenting; the outermost commit closes
  its levels before notifying observers. The owner-family write limitation
  is stated.

### 1.24.3 -- 2026-10-05

- B-2a: a Rust commit/rollback from a
  non-owner thread fails with `transactionConflict` (no-op only when nothing
  is open); escaped `Task {}` nested InMemory levels are re-parented or
  orphaned.

### 1.24.2 -- 2026-10-05

- B-2a: a failed Rust `commit_transaction`
  has already rolled back its level; stray Rust commit/rollback from a
  non-owner is a no-op and only the owner releases; Swift InMemory refuses a
  sibling nested level with `transactionConflict`.

### 1.24.1 -- 2026-10-05

- B-2a: InMemory dataset `appendRows` is
  an owned transaction; nested InMemory levels keep the outer notification
  buffer; Rust brackets roll back and release on panic and on a failed
  COMMIT; Rust InMemory sync-apply writers are gated; stall reports every
  30 s (log only).

- B-2a: PostgreSQL owner writes through
  `storage.rowStore` are not in the transaction; reads are not gated
  (uncommitted visibility on SQLite and InMemory); SQLite row notifications fire
  at the write; a `Task {}` opening a transaction inside a block; cross-storage
  write order; the Swift bracket exemption stated as an open conformance gap.

### 1.24.0 -- 2026-10-05

- B-2a: a row, audit or blob write from anyone other
  than an open transaction's owner waits for it to end and then runs on its
  own, in arrival order, instead of joining it. Owner = the Swift task (with
  its child tasks and actor hops) or the Rust thread. InMemory transactions
  serialize like SQLite's. Swift `beginTransaction()` brackets stay outside the
  rule; Rust `begin_transaction` brackets follow it.

### 1.23.1 -- 2026-10-02

- I-28: the in-memory backend compares a `.uuid` and its uppercase text as one
  stored value in predicates and in the upsert conflict search; values are held
  as written. 1.23.0 held the `.uuid` as text, which a `.uuid` predicate then
  missed. Gate `aUUIDAndItsTextAreOneStoredValueInBothBackends` /
  `a_uuid_and_its_text_are_one_stored_value_in_both_backends`.

### 1.23.0 -- 2026-10-02

- I-28: the in-memory backend holds a `.uuid` written to a `.text` column as
  its uppercase text, as SQLite does, so it reads back as text and an upsert of
  `.uuid(u)` over the row keyed by `u`'s text merges into it. Both ports; gate
  `aUUIDUpsertOverItsTextRowMergesInBothBackends` /
  `a_uuid_upsert_over_its_text_row_merges_in_both_backends`.

### 1.22.1 -- 2026-10-02

- I-28 names its subject as the stored value: a TEXT key compared by bytes, a
  `.uuid` key stored as uppercase text in SQLite and in memory and as native
  uuid in PostgreSQL. No contract change.

### 1.22.0 -- 2026-10-02

- I-28: a primary key is its exact stored value in every backend; a TEXT key
  is compared by bytes.
  The in-memory backend holds a row under its `RowKey` and its stored key
  text, so ids that differ only in letter case are two rows there as in
  SQLite; an upsert under the other spelling no longer replaces the row and an
  insert under it is no longer a duplicate. `RowKey` derivation is unchanged
  (D-1 holds; case twins share a `RowKey` in every backend). Both ports.


### 1.21.0 -- 2026-09-28

- `rebuildTable` (I-7c): a migration operation that brings an existing table
  to its current declaration, the only path by which a constraint that only
  CREATE TABLE can express (a nullable column becoming NOT NULL) reaches a
  populated SQLite estate. Rows and values survive, the table's append-only
  triggers and every index declared for it are recreated, the whole rebuild is
  one savepoint, and a rebuild of a table already at its declaration changes
  nothing. A hop that carries it must repair every row the new constraint
  would reject before the operation, or the hop fails and rolls back. Both
  ports agree row for row on the same fixture.

### 1.20.0 -- 2026-09-16

Add the missing physical-maintenance contract and truthful storage-recovery reporting.

### 1.19.0 -- 2026-09-13
Added `FaultCell`, `FaultingRowStore`, and `FaultingStorage` to the Swift
`PersistenceKitTestSupport` library target and the Rust `test_support` module
(gated behind the `test-support` feature flag). These types provide a
forwarding `Storage` decorator that injects a table-level query fault on
demand, enabling fail-closed pre-read tests in kits such as GeniusLocusKit.
The types are absent from production builds.

### 1.18.0 -- 2026-09-12
Added § 10 (RowKeyDerivation public contract). Documents D-1 through D-4:
storage-agreement, UUID pass-through, stable derivation, and fail-loud
precondition. Both ports had the behavior; this section records the four
invariants now that the type and function are public API.

### 1.17.0 -- 2026-09-08
A key follows a moved estate file: `KeychainKeyStore.storeKey` stores an
existing key under the account of the new path without overwriting; the
GeniusLocusKit layout capsules call it before the file moves. Swift only;
the Rust `db.key` lives in the estate directory and moves with it.

### 1.16.0 -- 2026-09-06

Added I-7b: `addColumn` and `dropColumn` are idempotent on every backend
(a present column is not re-added, an absent column is not re-dropped).
`dropColumn` gains the guard this release: SQLite (both ports) probes the
table's columns first, PostgreSQL (Swift) emits `DROP COLUMN IF EXISTS`.
The Rust PostgreSQL backend applies declarations only and replays no
migration operations; that pre-existing gap is recorded, not changed.

### 1.15.0 -- 2026-09-05

B-12a: removed `distilled` from the protected-column list (schema 19 dropped
the column; `content` and `subject` remain the two protected columns on `drawers`).

### 1.14.0 -- 2026-09-04
Added I-7a: `renameSchemaKit(from:to:)` moves a kit's schema-version ledger
row to a new `kitID`, keeping version and applied-at, with the three outcomes
`renamed`, `noRow`, and `conflict`. Root cause: the vector tier was renamed
SynapseKit and its two ledger rows are stored values in every populated
estate; without a ledger primitive the renamed store would read version 0
and replay its ladder. Both ports, all three backends.

### 1.13.0 -- 2026-08-15
Corrected I-22 default and extended the invariant (RS-01). The residency hint
default was stated as `.diskBacked`; the implementation has defaulted to
`.ramResident` since residency became live state. The corrected default is now stated.
I-22 also now covers the new `residentIndexBudget` field: a ceiling on the
combined heap footprint of per-model float-lane indexes, defaulting to 25% of
physical RAM, with degradation to the table-scan path when the ceiling is
exceeded.

### 1.12.0 -- 2026-08-03
Stated the protected-column inclusion rule. B-12a described the
Mode 2 at-rest seam as encrypting "the `content` column", wording that
predated `distilled`, `subject` and the (table, column) map. It now names a
table's protected columns and records the rule that governs membership: a
table is protected when it BOTH carries content or content-derived text AND
declares a `keyID` column, because the seam stamps `keyID` on every row it
seals. `drawers` is currently the only table in the schema declaring `keyID`,
so the map is maximal rather than merely current. `kg_facts.subject` and
dataset tables `ds_<uuid>` are recorded as the two shapes that carry a
protected-looking column with no `keyID` and are therefore outside the map.
No behavioural change: the protected set is unchanged.

### 1.11.0 -- 2026-08-03
Corrected the at-rest write-boundary contract. The per-row AEAD
seam now runs on EVERY write verb -- insert, upsert and update -- on both
SQLite and PostgreSQL, in both ports; previously upsert relied on the
invariant guard alone. The content/keyID invariant is restated as a check
on the VALUE'S TYPE rather than on the presence of a sibling keyID: a
non-empty TEXT value in a protected column on a RowEncryption estate is a
violation regardless of keyID, because ciphertext is stored as a blob.
The prior wording ("cannot store plaintext content without a keyID")
described a guard that returned OK for plaintext accompanied by any
non-empty keyID -- the state snapshot replication produced, which stored
memory content in cleartext at rest.

### 1.10.0 -- 2026-07-20
Cross-port parity fix (GLK shared-content 1.1 P4): the Rust SQLite
backend now EXECUTES declared `SchemaDeclaration.migrations` operations
(createTable/dropTable/addColumn/dropColumn/renameColumn/addIndex/
dropIndex/custom/rebuildTable) with the same forward-only, per-step version-recording
semantics as the Swift backend: previously it silently ignored them, so
declared retirements (e.g. the shared-content dropTable migration) never
ran on Rust SQLite estates. Version recording is now upgrade-only
(matching Swift); dropped tables leave the accumulated schema view.

### 1.9.0 -- 2026-07-20

Clarified that consumer kits may declare standalone and composed schema
profiles; GLK's attached CorpusKit profile omits standalone content/passage
tables. PersistenceKit behavior is unchanged.

### 1.8.0 -- 2026-07-16
Added behavioral contract B-19 (change origin tag). Every
`TableChange` now carries `origin: ChangeOrigin` (.local / .syncApply). Three
sync-tagged write methods (`insertSync` / `upsertSync` / `deleteSync`, with Rust
equivalents) emit `.syncApply`, enabling ConvergenceKit's outbound observer to
discard `applyInbound` writes and prevent the multi-device echo loop (I-10).

### 1.7.0 -- 2026-07-16
MX-TAB-1: Updated § 1 to name five sub-stores (was four, omitting DatasetStore;
StorageIntrospection is correctly a separate optional-capability protocol, not
a Storage sub-store). Added DatasetStore to § 2 scope bullet. Added
invariants I-23 (dataset table naming), I-24 (column identifier validation,
fail-closed), I-25 (BINARY collation discipline), I-26 (PK pre-sort), I-27
(f64-only float statistics). Added behavioral contract B-18 (DatasetStore
operations: createDataset idempotence, appendRows GLK_BATCH1 + pre-sort,
queryRows BINARY collation, columnStats f64 rule, dropDataset IF EXISTS, and
the featureGated default for PostgreSQL and third-party conformers).

### 1.6.0 -- 2026-06-28
SECFIX-WS2-PK: Added I-21 (SQL-identifier validation on all write paths,
CAND-047) and I-22 (SQLite DB file symlink refusal + 0600 creation mode,
CAND-052). I-21 extends the existing projected-read identifier gate to INSERT,
upsert ON CONFLICT, and UPDATE SET column lists across all backends: one
shared validator, no forked copies. I-22 hardens the SQLite open path to
refuse a pre-planted symlink at the DB path and sets owner-only permissions
(0600) on newly-created estate files.

### 1.5.0 -- 2026-06-20
Added B-16 (temporal cache key isolation) and B-17 (parent-chain
invalidation). B-16 specifies that present and as-of reads key separately inside
`CachingRowStore` and that snapshot entries are never evicted on writes. B-17
specifies the optional `ParentChainProvider` callback contract: invoked on
write-path and external `invalidate()` calls, must be synchronous, must not
re-enter the cache. Both behaviours are backward-compatible: the callback defaults
to absent, and `TemporalCacheKey` is internal.

### 1.4.0 -- 2026-06-20
Added `corruptStoredValue`, `invalidConfiguration`, and `featureGated`
to the § 6 error table. The `featureGated` case gates the as-of temporal query
surface (the node-integrity contract §17) until the lineage-wide expunge and the erasure
overlay merge. `ColumnRole` metadata enables temporal validity column
identification at schema declaration time; the as-of filter uses it to push
`created_hlc <= T AND (tombstoned_hlc IS NULL OR tombstoned_hlc > T)` into the
engine without knowing kit-specific column names.

### 1.3.3 -- 2026-06-18
B-12 Activation: the Mode 3 whole-file key is per-estate on **both** ports (was
described as per-install). Rust keeps a `db.key` inside each estate's directory;
Apple keys a Keychain item by the estate file path
(`KeychainKeyStore(service:estateURL:)`). Both ports dispose the key on
estate-remove (Apple via `KeychainKeyStore.deleteKey()`), so a key never outlives
its data. Recorded the approved port divergences: FIPS provider (OpenSSL vs
CommonCrypto), key storage (file vs Keychain), and RAM-swap protection (Rust
`mlockall` vs Apple's encrypted virtual memory: no `mlock` needed on Apple).

### 1.3.2 -- 2026-06-18
B-12b: PostgreSQL Mode 2 content encryption is wired on both ports. The per-row
AEAD seam (`encryptedForWrite` / `decryptedForRead` /
`assertContentKeyIDInvariant`, with `RowCrypto` and the AEAD provider) now lives
in PersistenceKit core, shared byte-compatibly by the SQLite and PostgreSQL
backends; `PostgreSQLRowStore` applies it. Corrected the B-12a Mode 3 cross-port
note: both ports use SQLCipher (OpenSSL FIPS on Rust, CommonCrypto on Apple), not
"SQLCipher vs Apple Data Protection". InMemory at-rest remains plaintext.

### 1.3.1 -- 2026-06-18
B-12: Apple SQLCipher is implemented (was queued). Mode 3 is now SQLCipher on
every platform: OpenSSL FIPS on Rust, CommonCrypto (CoreCrypto) on Apple,
vendored from the Community amalgamation; the Apple per-install key lives in the
Keychain (`KeychainKeyStore`) and is supplied via
`EstateEncryptionConfig.fullDatabase(key:)`.

### 1.3.0 -- 2026-06-18
B-12b records two decisions for the non-SQLite backends: PostgreSQL content is
encrypted client-side (Mode 2 AEAD); InMemory data is held encrypted in RAM with
hardening (no-swap/mlock, zero-on-free). Both unwired today: to build.

### 1.2.0 -- 2026-06-18
Added B-12b (per-backend at-rest coverage): the at-rest mechanism is not uniform
across backends. SQLite uses Mode 3 whole-file SQLCipher (schema + content);
PostgreSQL has no whole-file analogue and relies on Mode 2 client-side AEAD
(currently unwired) plus deployment TDE/TLS/RBAC; InMemory at-rest is N/A. Mode 2
is the cross-backend content mechanism; Mode 3 is SQLite-only.

### 1.1.1 -- 2026-06-17
Added a forward-pointer in B-12 to the whole-file encryption contract: the Apple port moves to SQLCipher on
the CommonCrypto backend (FIPS-validated, Secure-Enclave-wrapped Keychain key),
with Data Protection / app-group container / FileVault as additive layers
(implementation queued).

### 1.1.0 -- 2026-06-17
Planned encryption lockdown. Redefined Mode 3 (FullDatabase) from per-row
crypto to whole-file encryption using each platform's native mechanism
(SQLCipher `PRAGMA key` on Rust; Apple Data Protection on iOS); the per-row
content seam is now a no-op for Mode 3 (B-12). Scoped B-12a cross-port at-rest
byte-parity to Mode 2 only; Mode 3 parity is behavioral, not byte-identical
(the ports never share a file). Documented the shared per-install `db.key`
sibling-file activation written by the resident services at startup.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 12.0.0 -- 2026-11-11

- 2026-11-11 — agent-a67db1cc0f10b9efb (B-12b, B-4): Mode 2 on PostgreSQL stores a sealed protected TEXT column as "\x" lowercase hex in both ports, and reads open that form on SQLite and PostgreSQL; SPEC and INTERFACE state the form and its known limits.
- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.
- 2026-11-11 — agent-ab0dcac23d216c595 (pk-index-collation; no K or R id in the order): PersistenceKit IndexDeclaration gains a closed IndexCollation (byteOrder), both ports. PostgreSQL creates an index with COLLATE "C" on its declared text key columns only; SQLite and InMemory ignore it; the layout signature carries collation=byteOrder only when set. SPEC B-25 and INTERFACE updated, public twins regenerated.

## 12.1.0 -- 2026-11-12

- 2026-11-11 — agent-aabedc10b7df50078 (no K or R id in the order): PersistenceKit's bulk-write close waits for another task's or thread's open transaction, as a plain write does, so its TRUNCATE checkpoint no longer fails with SQLITE_LOCKED; Swift and Rust, with the SPEC and INTERFACE stating the wait.

## 12.2.0 -- 2026-11-12

- 2026-11-12 — agent-a679888c98bfa058e (R-10, R-259, S-84, S-168): the PostgreSQL fresh-database guard TestDatabase moves from tests/common into persistence_kit::pg_test_support (feature pg-test-support), and tests/common re-exports it; the URL-rewrite test moves with it, unchanged; the INTERFACE documents TestDatabase, its Swift pairs and the Rust-only create_icu; the comments that named the old helper, and the common macro doc, are corrected.

## 12.3.0 -- 2026-11-13

- 2026-11-12 — agent-adbb6d4a09a6ef6fb (R-335): PersistenceKit R-335 steps 2 and 4: bad tests removed in Swift and Rust twin pairs and the SQLCipher file test and the SQLite reopen test moved to the integration group; new key-store access-group unit tests and the reopen test in both ports; INTERFACE names the TableDeclaration column-role lookups and supportsAsOfFilter (minor), and the telemetry suite count is 4.

## 12.3.1 -- 2026-11-14

- 2026-11-14 — agent-a6519f51da9254b41 (no K or R id named; settled S-355 item 4, S-356 item 2): PersistenceKit's ordinary Swift opens set the SQLite busy timeout through the C API right after the open and before the key, so the setup pragmas (journal_mode = WAL first) wait on a lock another connection holds; the admission open, the reopen and the geometry reopen set it the same way; the Rust port is unchanged. The test change is a comment only, and no lock-contention test is added (S-546).
- 2026-11-14 — pk-busy-timeout-spec (no K or R id named; settled S-355 item 4, S-356 item 2): PERSISTENCEKIT_SPEC states that the ordinary Swift and Rust opens set the busy timeout through the C API before `journal_mode = WAL` (Swift right after the open and before the key, Rust after the key), so that statement waits on a lock another connection holds; SPEC text only, and the published twin is identical to its source.

## 12.4.0 -- 2026-11-16

- 2026-11-16 — agent-a5103ad749683dce9 (R-34, S-559, S-564, S-586, S-590): PersistenceKit re-exports EstateEncryption's Windows owner-only custody so mootx01 reaches it without an estate-encryption dependency; the Windows db.key create is owner-only through create_new_owner_only with no fallback; Unix creates are unchanged.
- 2026-11-16 — windows-owner-only-spec (R-34, R-367, S-559, S-564, S-568, S-570, S-576, S-587, S-590, S-591): the Windows owner-only set's SPEC text in MOOTX01_CLI_SPEC (the owner-only step), ESTATEENCRYPTION_SPEC (§ 8.2, § 8.3, § 8.6c and the owner-only refusal rows) and PERSISTENCEKIT_SPEC (the db.key create), with their public twins and a re-pinned MOOTX01_CLI_INTERFACE anchor.

## 12.5.0 -- 2026-11-17

- agent-aa21b33f4264eaebe: PersistenceKit: re-export EstateEncryption's OwnerOnlyTargetError on every target (the other four owner-only names stay Windows only), so mootx01 can name it on macOS; undoes S-586's temporary gate

## 12.6.0 -- 2026-11-19

- 2026-11-18 — agent-a49515b1ab340a93c (no K or R id): EstateConfiguration gains sqliteCacheSize and sqliteTempStore in both ports; the SQLite ordinary open, activate, reopen, geometry swap and shard connections apply them after the setup pragmas, and admission applies neither; the tests that open real files sit in the integration group.
- 2026-11-18 — agent-ac89de6197be1936b (no K or R id): every SQLite connection setup sets journal_size_limit to 64 MiB in both ports, so the WAL file is cut back after a log restart; the limit tests that open real files sit in the integration group, and the Rust tests read pragmas through the test-only pragma_i64 seam.
- 2026-11-18 — pk-cache-journal-spec (R-369): PERSISTENCEKIT_SPEC and its public twin gain the SQLite cache size and temp store paragraph and the B-24 journal size limit bullet (64 MiB), with the setup order each connection runs. The set is held on the two PersistenceKit lane commits, which carry SPEC and INTERFACE hunks that must come out (Kong findings on agent-a49515b1ab340a93c and agent-ac89de6197be1936b).

## 12.7.0 -- 2026-11-19

- agent-a40e83a0b1d270f98: fix(PersistenceKit/swift): ordinary open classifies the estate file through its own SQLite handle, so a second open keeps a live connection's POSIX lock
- 2026-11-18 — pk-header-lock-spec (R-369, B-12, B-35): PERSISTENCEKIT_SPEC and its public twin say that every open classifies the estate file through the connection's own file (B-35, "The other open paths and the lock rule"), and that the ordinary constructors open their connection before classifying a regular file. The set is held on the lane's SPEC hunks, which must come out of the lane's commits (Kong finding #4 on agent-a40e83a0b1d270f98).

## 12.8.0 -- 2026-11-22

- 2026-11-21 — agent-a7c1275dd7a6f50d3 (no K or R id recorded): the raw connection helpers for encryption install and attach follow a symbolic link only to a regular file; a link to anything else is treated as ciphertext without being read. The estate-file classifier no longer follows links.

## 12.9.0 -- 2026-11-28

- 2026-11-22 — wsvyzwxqtzlmytzuuttmkmxovyywzxpk (PersistenceKit, R-375): derived row keys for integer and composite primary keys, in both ports. An integer key and a composite key are each a versioned SHA-256 derivation of their encoded values, and shared test vectors (including the timestamp clamp) pin the encoding in Swift, Rust and the interface. Its SPEC half lands with orc squash 6420932d09.
- Ruling R-375's register and the PERSISTENCEKIT_SPEC row keys; the mootx01 CLI spec's repeat-mount checks (landed under ruling R-369) and their citations; the root workspace leaves out the generated validation copy; public twins kept in step.
- pntqtwwtmqwkzkppruwkpmkunnulwzqu: PersistenceKit: index-drop window for bulk writes (withIndicesDropped / with_indices_dropped, both ports); admission, pg_test_support, validateProjectedColumns and withSQLiteInitializeOverride split into one-symbol files (moves only); Rust bulk-write and deferred-checkpoint brackets close on a panic unwinding out of the body and refuse a lock poisoned at entry; public Rust format_iso8601_epoch_seconds (f64 seconds, Swift-exact rounding) with a shared fixture in both ports; the InMemory-only index-drop default tests move to the unit group; INTERFACE states the new entries and the public twin is regenerated
- vottqwsokownnurkxnszpmquzotpmumn: PersistenceKit: Rust with_indices_dropped closes its windows when a panic unwinds out of the block or a drop step (poison-tolerant, clears the lock's poison; a lock poisoned at entry is BackendError), with an integration test on real SQLite; the fail_next_window_statement test seam moves to its own file; INTERFACE states the panic close and the public twin is regenerated
- vuopqmnyyovrzpkswwtuxurnznnuzwst: PersistenceKit: INTERFACE's Rust test-seam list names fail_next_catalog_read_for_test and fail_next_window_statement and says which three seams are ungated; TESTING.md's Makefile cite follows the file
- lnyrtvrvokonlmqwuvkzqomovqotknmq: PersistenceKit: Storage auditTableExists / audit_table_exists
- xrolrukkqlypppxnvxwpqryrkwkllwor: PersistenceKit: Swift PostgreSQL open creates the audit table and its chrono indices before the ladder, as SPEC I-7 says and as Rust does; the audit DDL has one home, and a live-PostgreSQL test proves auditTableExists() is true and both indices exist straight after open; INTERFACE drops the departure wording
- okltorookousrwrrypyztnutuxuzknlk: PersistenceKit: bulk-write durability opt-in that fails closed; PostgreSQL audit open parity; SPEC B-36
- urvtkqkqnlkxnzwpsxqwqnqnrnrkvltw: PersistenceKit: older audit tables are brought up to date on open and migrate in both ports; public id spellings

## 12.10.0 -- 2026-11-28

- xxowuqlxwyozpmkqslzwzrlozqnmvnvk: PersistenceKit: on-demand WAL checkpoint, Storage::checkpoint_wal / Storage.checkpointWAL(mode:), both ports

## 12.10.1 -- 2026-11-29

- rwntvpssoomqqmsqnzxxlmotwoozmtqy: PersistenceKit: split Swift and Rust sources and tests into one-symbol files (small-files conversion, no behaviour change)

## 12.11.0 -- 2026-12-09

- tllmtlqospxsrmwwkpluqqwruoptvuuk: land tllmtlqospxsrmwwkpluqqwruoptvuuk (zone/orc)
- ryqmpmmytwnvmyyxoymxxltnnswpxulw: PersistenceKit: Rust twin of the Swift pre-read disk-full seam (SqliteStorage::inject_disk_full_at_next_pre_read, test-support only). It fires before an upsert pre-read with conflict columns and an observed update's pre-read, inside run_write, so a pre-read failure that rolled the transaction back fails with TransactionEnded, as in Swift. Three integration tests: rust/tests/integration/transaction_ended_pre_read_tests.rs. PERSISTENCEKIT_SPEC names the seam and the gate, and corrects the pre-read precedence lines for both ports. Unit check 4/4 proven; G4 PASS (persistence-kit-integration 93 tests).
- rktxonotzvlzzpkyksmmnnoqwyyxmttu: land rktxonotzvlzzpkyksmmnnoqwyyxmttu (PersistenceKit)

## 12.11.1 -- 2026-12-10

- szummxmozpsnxkkpvlzqvyppnmsrlsuo: land szummxmozpsnxkkpvlzqvyppnmsrlsuo (orc)

## 12.11.2 -- 2026-12-10

- unxxkkopowxttuxkvuwoywtulsqvlqoq: land unxxkkopowxttuxkvuwoywtulsqvlqoq (PersistenceKit)

## 12.11.3 -- 2026-12-10

- ssytosztvsmrkournmzvltvmvttzznus: land ssytosztvsmrkournmzvltvmvttzznus (orc)

## 13.0.0 -- 2026-12-10

- rwyookskkutmkzznywzyolrznyuxvuzp: land rwyookskkutmkzznywzyolrznyuxvuzp (PersistenceKit)

## 13.0.1 -- 2026-12-10

- npxkkpnrzmvykqksoosqznxzsxprzxll: land npxkkpnrzmvykqksoosqznxzsxprzxll (orc)

## 13.0.2 -- 2026-12-10

- qsrpprvquowlxxusllpswvtwtwrxxrky: orc: PERSISTENCEKIT_SPEC B-28 says snapshot created_at is a timestamp column that both ports write as epoch milliseconds and list_snapshots reads back only from a timestamp; Rust returns whole epoch seconds rounded toward negative infinity. Public twin regenerated.

## 14.0.0 -- 2026-12-14

- qqrvyolyunovwvmvpsvlstnznltsqxor: PersistenceKit: pk-sqlcipher-version-item (Orc #64755, GLK #63810). The sqlcipher crate (packages/libs/SQLCipher/rust) gains a test-support feature exporting VendoredEngineVersion, VendoredEngineVersion::from_sources, VendoredEngineVersionError and vendored_engine_version(): the vendored SQLite and SQLCipher declared versions, read at run time from Sources/SQLCipher/include/sqlite3.h and sqlite3.c. One parsing rule in both ports: the first column-0 #define NAME line wins, the value is every token after NAME joined by one space, quotes trimmed from SQLITE_VERSION, the same define read order, so a source with two faults gives the same error in Rust and Swift (table tests: Rust 9+2 rows, Swift 10 cases). PersistenceKit's Rust tests take sqlcipher with test-support as a dev-dependency and read the item; tests/common/vendored_engine_version.rs is deleted. Swift SQLCipherTests parser split into small files, parsing from text. Cargo.lock unchanged. Unit checks: persistence-kit-unit 1554, sqlcipher-unit 2, swift-SQLCipher-unit 4 tests, swift-PersistenceKit-unit proven; G4 PASS (Rust integration 103). Fixes the review lines on 056496313c (never filed as findings): vendored_engine_version.rs:35 first-token rule vs Swift join; :8,14 two public symbols in one file; the parser belongs in SQLCipher/rust behind test-support; VendoredEngineVersion.swift:22,59 run-time vs compile-time read. Docs seat: PERSISTENCEKIT_INTERFACE :257-258 add the four test-support items and the rule; PERSISTENCEKIT_SPEC :166, :260-264 name the sqlcipher dev-dependency edge with test-support (not forwarded through PK test-support); PersistenceKit/TESTING :26-29, :84; packages/libs/SQLCipher/AGENTS.md :54-57 file table (rust/src/vendored_* files, rust/tests/vendored_engine_version_tests.rs and tests/vendored_engine_version/support.rs, Swift VendoredEngineVersion+LoadError.swift, +Sources.swift, VendoredDefine.swift, VendoredEngineVersionTests.swift, VendoredEngineVersionTests+Setup.swift); older drift: PERSISTENCEKIT_SPEC :173, :1081 and INTERFACE :251 still say SQLCipher 4.16.0 / SQLite 3.53.1 (vendored: 4.21.0 / 3.54.1). Doc-Level: none
- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- swpyyqtpnrtxksqqtzmnwssovtulxsyq: land swpyyqtpnrtxksqqtzmnwssovtulxsyq (orc)
- zmvtvroqllkuqnzzwszxqrnxvlypzouy: land zmvtvroqllkuqnzzwszxqrnxvlypzouy (orc)
- qlnknqlutxnvwknyupwrwqplzmzpqxxn: land qlnknqlutxnvwknyupwrwqplzmzpqxxn (PersistenceKit)
- zyzkputvzxkynrwwzossvnmnqtkzuvqr: land zyzkputvzxkynrwwzossvnmnqtkzuvqr (orc)
- roorzuxrmosllyowpltrtkorukxmzmsl: PersistenceKit: INTERFACE states the transact refusals, the every-row schema version read and the read-snapshot parity of activate and checkpointWAL
- wwmllvzskslkkvvvuxpquwttwyqounlt: PersistenceKit: ensure_install_key(estates_dir, backup) goes through EstateEncryption key custody
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major
- qrtrlyywlvkzpnxnktyuuzukttwmtuwt: PersistenceKit: install-key race test no longer tolerates a backup-folder race; custody test renamed
- nxqlnwmnorxzyzxppnrxktnnolvnswrq: land nxqlnwmnorxzyzxppnrxktnnolvnswrq (orc)

## 14.1.0 -- 2026-12-22

- zqywztrulstlppmnzknlstmtpxqkylvl: PersistenceKit: macOS VACUUM capacity preflight and one-line lenient-scan skip summary

## 14.2.0 -- 2026-12-22

- qpnskvsolysuqktkkxqlsuxktxlvmrmo: land qpnskvsolysuqktkkxqlsuxktxlvmrmo (PersistenceKit)

## 14.2.1 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 14.2.2 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 14.2.3 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)

## 14.2.4 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 15.0.0 -- 2026-12-28

- xuznuwswsxuxqnuywmxmxskrmsqwuutn: land xuznuwswsxuxqnuywmxmxskrmsqwuutn (PersistenceKit)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 15.0.1 -- 2026-12-28

- qzqknwwkoyoyxmqlroumsozwmtpkmtqr: PersistenceKit: PostgreSQL connect errors keep their cause and give the same text in both ports; zone docs describe the landed code
