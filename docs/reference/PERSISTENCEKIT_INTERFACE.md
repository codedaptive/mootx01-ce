---
title: PersistenceKit Interface
status: draft
authors: MOOTx01 maintainers
date: 2026-12-28
version: 15.0.1
spec_type: kit
description: Public API surface for PersistenceKit in both the Swift and Rust ports.
package: PersistenceKit
languages: [swift, rust]
relates_to:
  - PERSISTENCEKIT_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of PersistenceKit in both ports, in two tiers
  within § 2. Tier 1 is the CONSUMED CONTRACT: the Storage protocol
  and its five sub-store protocols (RowStore, BlobStore, AuditLog,
  StorageObserver, DatasetStore), the value model, schema declaration,
  predicate algebra, and the three backend entry points: documented in
  full with bilingual signatures. Tier 2 (§ 2's closing subsection) is
  the remaining public surface present in the package but not directly
  named by any consumer: a table of contents (name + role + source
  file). The companion SPEC carries the behavioral contracts
  (invariants I-1…I-29, conformance C-1…C-12).
---

# PersistenceKit Interface

## § 1: Package layout

**Swift:** `packages/kits/PersistenceKit/`, one package (`Package.swift`,
swift-tools-version 6.2, platforms macOS 27 / iOS 27), eight library
products: `PersistenceKit`, `PersistenceKitInMemory`, `PersistenceKitSQLite`,
`PersistenceKitPostgreSQL`, `PersistenceKitReplication`,
`PersistenceKitTestSupport`, `PersistenceKitSQLiteTestSupport`,
`PersistenceKitPostgreSQLTestSupport`.

Dependencies: in-repo `MootProductIdentity`, `SubstrateTypes`,
`IntellectusLib` and `SQLCipher` (`packages/libs/SQLCipher`, the vendored
SQLCipher amalgamation, CommonCrypto backend: a package of its own below
PersistenceKit and EstateEncryption, ruling R-43; production code that opens
estate files links its one `SQLCipher` product, while VaultKit's MemPalace
importer and unkeyed test fixtures in the LocusKit, GeniusLocusKit,
PersistenceKit and VaultKit test targets import the system `SQLite3` module);
in-repo `EstateEncryption` (`packages/libs/EstateEncryption`, which depends only
on `SQLCipher`), used by the core `PersistenceKit` target (the `StorageError`
text quotes its payloads through `quotedForDisplay`, ADR 0301, and
`isEscapedInDisplay` forwards the display-set test, ADR 0302) and by
`PersistenceKitSQLite`, which classifies estate files
in the classes of `EstateEncryptionMigrator.detectEstateFileState` (rulings R-32,
R-38, R-43 item 3), as the Rust crate depends on `estate-encryption`;
external `postgres-nio` (from 1.21.0) and `swift-nio-ssl` (from 2.25.0), both
used only by `PersistenceKitPostgreSQL`.

One `SQLCipher` engine per estate file holds per package, not per process.
Two kinds of binary link both SQLCipher and the system `SQLite3` module:
every binary that links VaultKit, whose MemPalace importer uses the system
module (the `apps/mootx01` community daemon among them), and the test targets
`LocusKitTests`, `GeniusLocusKitTests`, `GeniusLocusKitMigrationsTests`,
`PersistenceKitSQLiteTests` and `VaultKitTests`. Each predates ruling R-43, and
the move of the `SQLCipher` package does not change them.

- `Sources/PersistenceKit/`: the protocols, value model and shared
  primitives (no backend; extensions sit in `+` files). `Storage.swift`, `RowStore.swift`, `StorageRow.swift`,
  `GroupKey.swift`, `RowGroupCount.swift`, `RowStore+CountGrouped.swift`,
  `RowHandle.swift`, `RowKey.swift`,
  `BlobStore.swift`, `AuditLog.swift`, `StorageObserver.swift`,
  `NoOpObserver.swift`, `IsolationLevel.swift`, `StorageTransaction.swift`,
  `TransactionOwnership.swift`,
  `TypedValue.swift`, `Column.swift`, `StoragePredicate.swift`,
  `SchemaDeclaration.swift` and its schema-declaration siblings,
  `SchemaLayoutSignature.swift`, `GeneratedColumn.swift`,
  `EstateConfiguration.swift`, `EstateCacheConfig.swift`,
  `SQLiteTempStore.swift`, `NovelTokenTaggerChoice.swift`, `CachingRowStore.swift`,
  `CacheInvalidator.swift`, `HashingRowStore.swift`, `EncryptionMode.swift`,
  `EstateEncryptionConfig.swift`,
  `RowCrypto.swift`, `StorageIntrospection.swift`,
  `reportStorageStats.swift`, `StorageStats.swift`, `StorageMaintenance.swift`,
  `StorageError.swift`, `StorageErrorClass.swift`, `StorageError+Class.swift`,
  `DatasetStore.swift`, `datasetSortCompare.swift`,
  `DatabaseInventory.swift`, `InventorySnapshot.swift`, `InList.swift`,
  `ISO8601.swift`, `RowKeyDerivation.swift`,
  `RowKeyDerivation+IdSpellings.swift`, the `Snapshot*.swift` registry files,
  `GCPin.swift`, the `ErasureLedger*.swift` files,
  `ErasureOverlay.swift`,
  `SQLIdentifierValidator.swift`, `validateProjectedColumns.swift`,
  `Storage+AuditTableExists.swift`.
  (No `VectorIndex.swift`: PersistenceKit owns no vector engine, the vector-ownership contract.)
- `Sources/PersistenceKitInMemory/`: `InMemoryStorage` (test +
  conformance reference) and its stores, observer, dataset store and
  predicate evaluator.
- `Sources/PersistenceKitSQLite/`: `SQLiteStorage` (SQLCipher engine, WAL),
  `SQLiteStorage+Admit.swift`, `+AdmitOnce`, `+ClassifyUnderSharedLock`,
  `+FileStateThrough`, `+RefuseZeroLengthMainBesideWALWithData` and
  `+WALHoldsNothingByLstat` (the admission open, SPEC B-35), `SQLiteStorage+Geometry.swift`,
  `SQLiteStorage+AuditTableExists.swift` and `SQLiteBackend+MainHasBaseTable.swift`
  (`auditTableExists()`), `SQLiteShard`, `KeychainKeyStore`, and the
  internal connection, schema, predicate-compiler, store, observer and
  dataset store files.
- `Sources/PersistenceKitPostgreSQL/`: `PostgreSQLStorage` (pooled) and its
  connection, pool, schema, predicate-compiler, store, dataset store and
  skip-log files.
- `Sources/PersistenceKitReplication/`: `StorageReplicator`,
  `ReplicationCursor.swift`, `ReplicationError.swift`,
  `IncrementalReplicationSession.swift` (§ 8).
- `Tests/PersistenceKitConformance/`: the shared `ConformanceRunner` and
  `GlobalTestLock` (a library target, not a test target).
- `Tests/PersistenceKitTestSupport/`: the `PersistenceKitTestSupport`
  product: `FaultingStorage`, `FaultCell`, `WriteHold`,
  `BlockHandleOnlyStorage`, `OuterHandleWriteInsideBlock`,
  `DecoratedTransaction`, and the per-test scratch directory:
  `PersistenceScratchDirectory` (task-local `current`, `url(_:unique:)`,
  `directory(_:)`) and the `.persistenceScratchDirectory` trait
  (`PersistenceScratchDirectoryTrait`, a recursive `TestScoping` suite or test trait
  that makes a directory per test case and removes it when the case ends,
  pass or fail; the `Persistence` prefix keeps it from colliding with the
  test-local `ScratchDirectory` helpers of SynapseKit and CorpusKit test
  targets, which import this product). Test doubles; no production target
  imports it.
- `Tests/PersistenceKitSQLiteTestSupport/`: the separate library product and
  target `PersistenceKitSQLiteTestSupport`, beside, not inside,
  `PersistenceKitTestSupport`, like the PostgreSQL helper. Plain test-double
  consumers do not take on EstateEncryption/SQLCipher. Intended for test targets;
  the whole source is `#if DEBUG`, so Release builds an empty module with no
  exported API. See the SQLite initialisation test-support section below.
- `Tests/PersistenceKitPostgreSQLTestSupport/`: the
  `PersistenceKitPostgreSQLTestSupport` product (ruling R-26), for test
  targets only (it links Swift Testing): `PostgreSQLTestDatabase` (`baseURL`
  from `POSTGRES_TEST_URL`, nil when it is unset or empty; `baseURL(in:)` reads
  it from a given environment, task-local `scopedURL`, `url`,
  `create(base:) -> (name, url)`, `drop(name:base:)`,
  `replacingDatabase(in:with:)`, `strings(_:in:)`; `withAdminConnection`
  is `package` access, so no driver type reaches another package),
  `PostgreSQLTestDatabaseError` (`invalidURL(reason:)`, a reason only, never
  the URL; `requiredButUnset`, thrown after the failure is recorded), the
  `.freshPostgreSQLDatabase` trait (`FreshPostgreSQLDatabaseTrait`) and the
  `PostgreSQLTestDatabaseSet` actor (`makeStorage(poolSize:)`, `dropAll()`).
  `create` names databases `moot_test_<pid>_<16 hex>` and on first use queues
  a dead-pid sweep on one process-wide background dropper. The sweep excludes
  live pids, unqueryable pids, this process and names without a pid: a pid is
  confirmed dead only when `kill(pid, 0)` fails with `ESRCH`. The trait queues
  cleanup without awaiting the DROP;
  `dropAll` first awaits every storage's close, then queues its drops. The
  dropper runs up to 32 DROPs concurrently so they can share forced checkpoints,
  each on its own admin connection. A database whose drop has not finished
  when the process exits is left for a later process's first-use sweep, which
  queues a best-effort DROP only once its pid is confirmed dead.
  Direct `drop(name:base:)` awaits its best-effort DROP. Every admin connection
  closes on every path, and failure diagnostics include the underlying cause.
  The run-or-fail-or-skip rule (§ 5, SPEC § 3) is public on
  `PostgreSQLTestDatabase`:
  - `RequiredSwitchDecision` (`Equatable`, `Sendable`): `run(String)`,
    `fail`, `skip`.
  - `requiredSwitchDecision(url:required:) -> RequiredSwitchDecision`: the
    rule as a pure function; a non-empty `url` runs, otherwise only the
    exact text `"1"` fails and every other value skips.
  - `decision(in:) -> RequiredSwitchDecision`: the rule over
    `POSTGRES_TEST_URL` and `POSTGRES_TEST_REQUIRED` in a given environment.
  - `decision`: the rule over this process's environment.
  - `liveTestsNotSkipped: Bool`: false only on `.skip`, for an
    `.enabled(if:)` trait; never the only gate on a live test.
  - `requireBaseURL(sourceLocation:) throws -> String`: for a live test
    without the trait; returns the base URL on `.run`, records the failure
    and throws `requiredButUnset` on `.fail`, `Test.cancel` on `.skip`.
  - `requiredButUnsetMessage` and `skippedMessage` (`Comment`): the
    failure and skip texts, each naming both variables.
  `FreshPostgreSQLDatabaseTrait` settles each test case by `decision`: on
  `.run` it creates the case's database; on `.fail` it records the failure
  and the body does not run; on `.skip` it cancels the case. `url` is never
  nil inside the trait. Outside it, `url` is nil, and records an issue when
  `POSTGRES_TEST_URL` is set (the trait is missing) or when the decision is
  `.fail`.
  It sits beside `PersistenceKitTestSupport`, not inside it, so consumers of
  the plain test doubles do not take on PostgreSQL. It reaches the pool's
  `parseConnectionString` through `package` access, so no driver type
  enters the public PostgreSQL product surface. Another package's live
  PostgreSQL tests use this product instead of declaring postgres-nio.
- Rust's counterpart to the PostgreSQL switch is the test-only module
  `persistence_kit::pg_test_support` (feature `pg-test-support`). It exports
  `PG_URL_ENV` (`"PERSISTENCEKIT_PG_URL"`), `PG_REQUIRED_ENV`
  (`"POSTGRES_TEST_REQUIRED"`), `RequiredSwitchDecision` (`Run(String)`, `Fail`,
  `Skip`), `required_switch_decision(url: Option<&str>, required: Option<&str>)
  -> RequiredSwitchDecision`, and `pg_base_url(test: &str) -> Option<String>`.
  The helper returns the URL on `Run`, panics naming the test and both variables
  on `Fail`, and prints a skip line to stderr and returns `None` on `Skip`.
  The decision and type twin Swift's `requiredSwitchDecision(url:required:)`
  and `RequiredSwitchDecision`; `pg_base_url` pairs with Swift's
  `requireBaseURL(sourceLocation:)` / `decision`. The URL variable differs by
  port, and Swift uses a separate test-only library product while Rust uses a
  feature-gated module. The feature is off by default, forwards no features,
  and refuses builds without debug assertions via `compile_error!`; use it in
  dev-dependencies only. `test-support` also enables it. PersistenceKit's self
  dev-dependency enables it for its integration tests, including no-features runs.
  A consumer needing only the switch does not take the initialisation seam:

  ```toml
  [dev-dependencies]
  persistence-kit = { path = "../PersistenceKit/rust", features = ["pg-test-support"] }
  ```

  The module also exports `TestDatabase`, the fresh-database guard
  (`rust/src/pg_test_support/test_database.rs`):
  - `TestDatabase::from_env(test: &str) -> Option<TestDatabase>`: applies the
    switch through `pg_base_url`; returns `None` after printing the skip line,
    panics on `Fail`, and otherwise creates a database.
  - `TestDatabase::create(base_url: &str) -> TestDatabase`: creates a database
    named `moot_test_<pid>_<32 hex>` on that server; panics if the server
    refuses.
  - `TestDatabase::create_icu(base_url: &str) -> TestDatabase`: as `create`,
    with an ICU-collated database (`TEMPLATE template0`, `ENCODING UTF8`,
    `LOCALE_PROVIDER icu`, `ICU_LOCALE en-US`, `LOCALE C`).
  - `url(&self) -> &str` and `name(&self) -> &str`: the connection URL and the
    database name. `TestDatabase` derefs to `str` (the URL).
  - `Drop` queues a best-effort `DROP DATABASE IF EXISTS ... WITH (FORCE)` on a
    process-wide background dropper (8 workers) and does not wait.
  Only the database name in the base URL is replaced; user, password, host,
  port and query are kept. The URL rewrite is private. On first use a sweep
  drops `moot_test_` databases only for pids confirmed dead (`kill(pid, 0)`
  fails with `ESRCH`). The role needs `CREATEDB`. `TestDatabase` pairs with
  Swift's `PostgreSQLTestDatabase` fresh-database path: `create` with
  `create(base:)`, `Drop` with `drop(name:base:)`, `from_env` with the
  `.freshPostgreSQLDatabase` trait, and `name()` / `url()` with the
  `(name, url)` tuple. `create_icu` is Rust-only. PersistenceKit's own tests
  reach the guard through `tests/common`, which re-exports it:

  ```rust
  use persistence_kit::pg_test_support::TestDatabase;
  let Some(db) = TestDatabase::from_env("my_live_test") else { return };
  // open storage on db.url() (or &*db); the database is dropped when db goes out of scope
  ```
- Seven test targets (§ 5).

**Rust:** `packages/kits/PersistenceKit/rust/`, crate `persistence-kit`
0.1.0 (edition 2021, rust-version 1.75).

- `src/lib.rs` declares 38 public modules: `audit_log`, `blob_store`,
  `cache_config`, `cache_invalidator`, `caching_row_store`,
  `database_inventory`, `dataset_store`, `encryption`, `error`,
  `estate_migration`, `gc_pin`, `generated_column`, `hashing_row_store`,
  `in_list`, `incremental_replication`, `inmemory`, `introspection`,
  `inventory_snapshot`, `layout_signature`, `maintenance`, `observer`,
  `pg_test_support` (compiled only with `pg-test-support`, also enabled by
  `test-support`), `postgres`, `postgres_tls`, `predicate`, `replication`,
  `resident_memory_ledger`, `row_key_derivation`, `row_store`, `schema`,
  `snapshot_registry`, `sql_quoting`, `sqlite`, `storage`, `telemetry`, `timestamp`, `types`, and `test_support`
  (compiled only with the `test-support` feature, which forwards
  `estate-encryption/test-init-seam` and requires debug assertions; the
  production estate-encryption dependency stays plain). `tx_coordinator` is
  private. Six further files are `#[cfg(test)]` unit-test modules.
  (No `vector_index.rs`: PersistenceKit owns no vector engine, the vector-ownership contract.)
- Dependencies: crates.io `uuid`, `rusqlite`, `chrono`, `postgres`,
  `aes-gcm` (`=0.10.3`), `postgres-native-tls`, `native-tls`, and `libc`
  (unix only); in-repo `substrate-types`, `estate-encryption`,
  `intellectus-lib`, `sqlcipher`.
- SQLite engine: `rusqlite` 0.44 with features `cache`, `sqlcipher`, `limits` and `modern_sqlite`,
  over the in-repo `sqlcipher` crate (`packages/libs/SQLCipher/rust`): the
  vendored SQLCipher 4.21.0 amalgamation on SQLite 3.54.1, compiled by its
  build script with OpenSSL libcrypto. The crate root carries
  `extern crate sqlcipher;`: rustc links only a dependency some code names,
  and without that line the codec's libcrypto is left off the link. A Rust
  binary that uses rusqlite with the `sqlcipher` feature must name a crate
  that links `sqlcipher` (this one, or `sqlcipher` itself).
- `sqlcipher` crate public surface (`packages/libs/SQLCipher/rust/src/lib.rs`):
  one function, `pub fn libcrypto_version_number() -> u64`. It returns the
  version of the libcrypto this build links, in OpenSSL 3's `0xMNN00PP0L`
  encoding (major<<28 | minor<<20 | patch<<4; `0x30600030` is OpenSSL
  3.6.3), read from
  `OpenSSL_version_num`. It takes no arguments and cannot fail. Calling it
  also keeps openssl-sys on the link line, which is how a binary proves the
  codec's libcrypto is linked; on Linux, libcrypto must follow libsqlcipher
  on the link line, and only a Linux build proves that it does. Swift has no
  counterpart: the Swift `SQLCipher` product uses CommonCrypto and links no
  libcrypto.
- Traits are synchronous (`Result<T, StorageError>`); the Swift side is
  `async` because Swift actors require it, while the in-process Rust
  backends do no real async I/O. All three backends ship in both ports:
  InMemory, SQLite (the SQLCipher build above), and PostgreSQL (sync
  `postgres` crate). The Rust transaction surface (`Storage::transaction` +
  `StorageTransaction`) is implemented across all three.

Naming differs by port convention (Swift `insert(table:values:)` /
`StoragePredicate.bitmaskAll`; Rust `insert(table, values)` /
`StoragePredicate::BitmaskAll`); the *observable results* match
(SPEC § 7, C-8).

> **Two-tier surface.** PersistenceKit declares 97 public types across
> its production Swift targets (counted 2026-10-14; the TestSupport and
> Conformance targets add their test doubles). § 2 Tier 1 documents in full
> the contract the system depends on, including the structural sub-store
> protocols reached through `Storage`; § 3 and § 7 to § 13 cover the
> remaining families. The Tier 2 subsection at the end of § 2 is a table of
> contents for the rest, with the source file of each family.

### In-memory database key store

`InMemoryDatabaseKeyStore` is in the DEBUG-only `PersistenceKitSQLiteTestSupport` product, for test targets only. It is Swift only because Rust has no Keychain store. It runs `KeychainKeyStore` over an in-memory item backend, making no SecItem calls; results, errors and refusal text are those of `KeychainKeyStore`.

```swift
public struct InMemoryDatabaseKeyStore: DatabaseKeyStore {
    public final class Items: Sendable {
        public init()
        public func count(service: String) -> Int
    }
    public let items: Items
    public let service: String
    public let account: String
    public let accessGroup: String?
    public init(service: String, account: String = "estate-db-key", accessGroup: String? = nil, items: Items = Items())
    public init(service: String, estateURL: URL, accessGroup: String? = nil, items: Items = Items())
    public func loadKey() throws -> Data
    public func createFirstKey() throws -> Data
    public func loadOrCreateKey(inDirectory directory: URL) throws -> Data
    public func loadExistingKey() throws -> Data?
    public func storeKey(_ key: Data) throws
    public func deleteKey() throws
    public func loadOrCreateKey() throws -> Data
    public func createFirstKey(inDirectory directory: URL) throws -> Data
    public func plantItem(_ bytes: Data)
}
```

Items are stored by service, account and access group. A query that names an access group matches only that group's item. A query that names none matches an item under any group, as `SecItemCopyMatching` does; where several match, it returns the default-group item (stored without a group) first, otherwise the item under the lexically first named group, a fixed order the Keychain itself does not promise. A delete that names no group removes the item under every group, as `SecItemDelete` does. Share one `Items` to model one Keychain. The estate URL initializer derives the account using `KeychainKeyStore.estateAccount(for:)`. `plantItem` stores raw bytes of any length for malformed-item tests.

### SQLite initialisation test-support forward

Consumer tests reach the real SQLite open path through PersistenceKit alone:
no direct EstateEncryption dependency or import, and no EstateEncryption type
in a Swift public signature. SPEC § 3 defines the behavioural contract.

**Swift (`PersistenceKitSQLiteTestSupport`, only under `#if DEBUG`):**

```swift
public final class SQLiteInitializeOverride: Sendable {
    public init(_ initialiser: @escaping @Sendable () -> Int32)
    public var result: Int32 { get }
    public var initialiserRuns: Int { get }
}

public func withSQLiteInitializeOverride<T>(
    _ seam: SQLiteInitializeOverride,
    operation: () throws -> T
) rethrows -> T

public nonisolated(nonsending) func withSQLiteInitializeOverride<T>(
    _ seam: SQLiteInitializeOverride,
    operation: nonisolated(nonsending) () async throws -> T
) async rethrows -> T
```

The async overload and its operation closure run on the caller's isolation
through `nonisolated(nonsending)` on both the function and the closure type,
keeping non-Sendable consumer closures legal without an explicit `isolation:`
parameter. The result type has no `Sendable` constraint.

The entire source is DEBUG-gated: the Release route builds this library
module but exports nothing. Add the product to test targets only, never a
production target. It is separate from `PersistenceKitTestSupport` so plain
test doubles do not link EstateEncryption/SQLCipher.

**Rust (`persistence_kit::test_support`):**

```toml
# PersistenceKit's feature definition; production estate-encryption stays plain.
[features]
pg-test-support = []
test-support = ["pg-test-support", "estate-encryption/test-init-seam"]
```

The module re-exports EstateEncryption's `SqliteInitializeOverride` and
`with_sqlite_initialize_override` unrenamed. Its callable surface is:

```rust
impl SqliteInitializeOverride {
    pub fn new(initialiser: impl Fn() -> i32 + Send + Sync + 'static) -> Self;
    pub fn result(&self) -> i32;
    pub fn initialiser_runs(&self) -> usize;
}
pub fn with_sqlite_initialize_override<T>(
    seam: std::sync::Arc<SqliteInitializeOverride>,
    body: impl FnOnce() -> T,
) -> T;
```

The feature is off by default. Enable it in `[dev-dependencies]` only, never
on a production dependency. EstateEncryption uses `compile_error!` when the
feature is enabled without debug assertions: release/bench builds of a crate
that enables it will not compile without debug assertions. The fence is
checked by `make check-test-init-seam`.

`maintenance_volume_available_bytes(path: &str) -> Option<i64>` is also re-exported, from `sqlite::maintenance_volume_available_bytes`, so a test can read the capacity the VACUUM preflight uses (SPEC § 11). On macOS it returns the volume's available capacity for important usage, purgeable space included. On other unix targets it returns statvfs `f_bavail` × `f_frsize`. On other targets it returns `None`.

**Shared behaviour and intentional asymmetry.** Every open reads the recorded
production result first; the override substitutes only the refusal decision
on the real open path. Refusal opens nothing and surfaces PK's typed
`StorageError.sqliteInitializeFailed(rc:)` /
`StorageError::SqliteInitializeFailed { rc }`, not a fake upper-layer error.
The override caches its rc: the initialiser run count is 0 before the first
result read and 1 afterwards, even across repeated reads/opens. The initialiser
runs under a lock and must not open through the same seam (it would re-enter
that lock). Scoped installation restores the prior scope on return, throw/panic and nesting.
Swift uses TaskLocal inheritance into child tasks (`async let`, task groups),
not `Task.detached`. Rust uses a closure-scoped thread-local, not inherited by
spawned threads. Swift has two support products for plain doubles and SQLite
support; Rust has one `test-support` feature for both, which also enables the
separate `pg-test-support` feature for the PostgreSQL switch.

**Production-exclusion reading.** Rust's features are off by default; consumers
must enable them only in dev-dependencies. Builds without debug assertions
refuse either feature. Swift's public library product is empty outside DEBUG; SwiftPM
does not enforce test-only use. No production target in the package depends on it,
and no `Sources/` file imports it. EstateEncryption's internal Swift seam remains
compiled into its Release product, reachable only through a testable import.
PersistenceKit's TESTING document states the proof split, exact commands and
named-product inspection (S-279). The zone checks include a Rust test run with
`test-support` off and `make check-test-init-seam`; the self dev-dependency
still enables `pg-test-support` in that test run. The init-seam check does not
check the PostgreSQL feature's release guard. Named shipped-product inspection
runs at the integration gate; no local release-build result is claimed. Rust's
storage-open refusal twin is covered by the routing tests, not the forward tests.

**Rust consumer example.** In the consumer manifest (paths are relative to
that consumer):

```toml
[dev-dependencies]
persistence-kit = { path = "../PersistenceKit/rust", features = ["test-support"] }
```

No direct estate-encryption dependency is needed. The refusal occurs before
open flags are used, so this example needs no direct rusqlite import either:

```rust
use std::sync::Arc;
use persistence_kit::{sqlite_open_v2, StorageError};
use persistence_kit::test_support::{
    SqliteInitializeOverride, with_sqlite_initialize_override,
};

#[test]
fn refuses_real_open() {
    let seam = Arc::new(SqliteInitializeOverride::new(|| 21));
    assert_eq!(seam.initialiser_runs(), 0);
    with_sqlite_initialize_override(Arc::clone(&seam), || {
        let result = sqlite_open_v2(":memory:", Default::default());
        assert!(matches!(result, Err(StorageError::SqliteInitializeFailed { rc: 21 })));
    });
    assert_eq!(seam.result(), 21);
    assert_eq!(seam.initialiser_runs(), 1);
}
```

**Swift consumer example.** Add only to the consumer's test target, not its
production target (`PersistenceKit` is the package dependency's identity):

```swift
.testTarget(
    name: "ConsumerTests",
    dependencies: [
        .product(name: "PersistenceKit", package: "PersistenceKit"),
        .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
        .product(name: "PersistenceKitSQLiteTestSupport", package: "PersistenceKit"),
    ]
)
```

```swift
#if DEBUG
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

@Test func refusesRealOpen() throws {
    let seam = SQLiteInitializeOverride { 21 }
    #expect(seam.initialiserRuns == 0)
    try withSQLiteInitializeOverride(seam) {
        var handle: OpaquePointer?
        do {
            _ = try SQLiteOpen.sqliteOpenV2(":memory:", &handle, 0, nil)
            Issue.record("Expected SQLite initialisation refusal")
        } catch StorageError.sqliteInitializeFailed(let rc) {
            #expect(rc == 21)
        }
        #expect(handle == nil)
    }
    #expect(seam.result == 21)
    #expect(seam.initialiserRuns == 1)
}
#endif
```

## § 2: Public types

### Tier 1: consumed contract

#### `Storage`

The top-level protocol every backend conforms to; surfaces the five
sub-stores (rowStore, blobStore, auditLog, observer, datasetStore) and
the transaction/migration lifecycle (SPEC § 4, I-1).
`StorageIntrospection` is a separate optional-capability protocol, not
a Storage requirement.

**Swift:**

```swift
public protocol Storage: Sendable {
    var configuration: EstateConfiguration { get }
    /// Bulk-write bracket (B-24): the automatic WAL checkpoint is raised to a
    /// bound for `body` (an enclosing deferred bracket's `walPages`, else
    /// `SQLiteConnection.bulkWriteWALPages`), so the log never holds more than
    /// the bound plus one transaction, and is checkpointed with TRUNCATE when
    /// the outermost bracket ends, on success or failure (a failing body's
    /// error wins over any checkpoint error); that checkpoint waits, as a
    /// plain write does, for another task's open transaction to end. Brackets nest. Default
    /// (InMemory, PostgreSQL, any third-party conformer): runs `body` unchanged.
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T
    /// Bulk-write bracket with options (B-24): `options.relaxesDurability` (false by default) makes the
    /// outermost SQLite bracket run at `PRAGMA synchronous = OFF` and restore the level it read when it
    /// closes, on success or failure, before the closing checkpoint, which is skipped when the
    /// restore fails; nested brackets follow the outermost. A failed restore is the close's error (`backendError` naming it, with `body`'s
    /// error appended when `body` failed) and stays pending: while it is pending, every write's
    /// admission check retries it and refuses the write with `backendError` if the retry fails. A
    /// failed opted-in entry leaves depth and the threshold as they were and restores synchronous.
    /// The opted-in entry waits, as a plain write does, for another task's open transaction to
    /// end; inside the caller's own transaction it throws `backendError` and `body` does not run. Default (InMemory, PostgreSQL, any third-party conformer): ignores `options`
    /// and calls `withBulkWrites(body)`.
    func withBulkWrites<T: Sendable>(options: BulkWriteOptions, _ body: @Sendable () async throws -> T) async throws -> T
    /// Deferred-checkpoint bracket (B-24): the automatic WAL checkpoint fires
    /// only past `walPages` WAL pages while `body` runs. Default runs `body`.
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T
    /// On-demand WAL checkpoint (SPEC B-24): one `PRAGMA wal_checkpoint` in `mode`, the row as SQLite
    /// returns it. `.passive` never waits; `.truncate` waits up to the busy timeout and, when it gets
    /// through (busy false), leaves the `-wal` file at 0 bytes. Brackets' depth and threshold are
    /// unchanged. Throws `backendError` before `activate()` and while a transaction or another
    /// task's read snapshot is open on the storage (`checkpointWAL: a transaction is open on this
    /// storage`; Rust `checkpoint_wal: ...`); from inside the caller's own read snapshot it throws
    /// `checkpointWAL: refused inside a read snapshot`. A wrapping storage must forward it. Default (InMemory, PostgreSQL, any third-party
    /// conformer): `.noWAL`.
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult
    /// Index-drop window (SPEC B-36): drops the named declared, non-UNIQUE
    /// indices for `body` and recreates them when it closes, on success or
    /// failure. Every name is checked before any DDL: an undeclared or UNIQUE
    /// name throws `invalidQuery` and nothing is dropped. Windows nest; a name
    /// stays dropped until the last window naming it closes. A recreate failure
    /// throws `backendError` even when `body` threw (its error is appended).
    /// Default (InMemory, PostgreSQL, any third-party conformer): runs `body`
    /// unchanged.
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T
    var rowStore: any RowStore { get }
    var blobStore: any BlobStore { get }
    var auditLog: any AuditLog { get }
    var observer: any StorageObserver { get }
    /// Dataset store for user-defined tabular data (MX-TAB-1).
    /// InMemoryStorage, SQLiteStorage and PostgreSQLStorage each return a
    /// working store (PostgreSQL: `PostgreSQLDatasetStore`). The protocol-
    /// extension default throws `StorageError.featureGated("datasetStore")`
    /// only for a conformer that does not override it (SPEC B-18).
    var datasetStore: any DatasetStore { get throws }
    /// True when the estate is meant to be whole-file encrypted (a
    /// full-database key is configured) but its file is still plaintext, so
    /// it was opened plaintext: "encryption pending: run `mootx01 upgrade`"
    /// (SPEC B-12, rulings R-32, R-40). Decided at construction. The protocol
    /// extension returns false; SQLiteStorage overrides; a wrapping Storage
    /// forwards it.
    var encryptionPending: Bool { get }

    /// Checks the durable store and layout before any write (§ 13, SPEC I-7).
    /// On a new store, or for a kit new to a current store, creates the bookkeeping,
    /// audit and declared tables and the append-only triggers, stamps the declared
    /// version, then creates each declared index `IF NOT EXISTS` (SPEC I-7). An
    /// existing store at the kit's declared version gets no DDL (ADR 0216); one
    /// below it is refused with `frozenSchemaRequiresMigration`, and only the
    /// admitted `migrateSchema(of:to:admission:)` runs its ladder (§ Admitted
    /// schema entry). Index creation comes last, so a predicate may name a column
    /// a ladder hop adds. Before any SQL runs,
    /// `open` checks every declared table, column and index name with
    /// `validateTableNames()` and refuses a name outside the identifier charset
    /// with `StorageError.invalidIdentifier` (SPEC I-21, R-85). It then checks the
    /// kit ID: non-empty, every UTF-8 byte in `0x21` through `0x7E` inclusive. An
    /// invalid kit ID throws `StorageError.constraintViolation` before any ledger
    /// lookup or DDL (SPEC I-21). A refused open leaves nothing behind: no table is
    /// created and the stored version is unchanged. With caching enabled, every path (success or failure) evicts
    /// every present entry of this storage's own row-store cache (SPEC B-13,
    /// B-14), including open-time migration. A first open has an empty cache,
    /// so eviction is a no-op. No TableChange is emitted; other observers are
    /// not notified. This holds on SQLite, InMemory and PostgreSQL.
    func open(schema: SchemaDeclaration) async throws
    /// Validate and register an existing schema without persistent writes. Every
    /// backend implements it in both ports; InMemory validates only. The default
    /// throws `featureGated("readOnlySchemaRegistration")`. SPEC B-27. The
    /// declaration's table, column and index names are checked with
    /// `validateTableNames()` before the file is read; a refused name throws
    /// `StorageError.invalidIdentifier` and nothing is registered (SPEC I-21, R-85).
    /// After the SQL-name walk, the kit ID is checked against the printable-ASCII
    /// rule of SPEC I-21: an invalid ID throws `StorageError.constraintViolation`
    /// before any ledger lookup or registration.
    /// SQLite and PostgreSQL first require storage layout version 1 or higher.
    /// No backend stamps on this path. The kit's ledger version must equal
    /// `schema.version`: a lower one throws `frozenSchemaRequiresMigration(kitID:storedVersion:declaredVersion:)`,
    /// a higher one `schemaMismatch(expected:actual:)`. A missing
    /// ledger table (SQLite `_storagekit_migrations`, PostgreSQL `_storagekit_meta`)
    /// or an unknown kit reads as version 0; any other ledger read error throws.
    /// Every declared table and column must exist at the backend's native type, else
    /// `constraintViolation("frozen schema is incomplete: <table>")`; PostgreSQL
    /// compares the catalog's `format_type` spelling per `ColumnType`, so every type
    /// `open` creates is accepted. The call issues no DDL of its own and writes
    /// nothing. It is not a gated write: on SQLite it does not wait for another
    /// task's open transaction, and its registration survives the rollback of a
    /// transaction that was open when it registered. PostgreSQL's pool creates the
    /// estate schema `moot` on its first connection for every operation (SPEC I-9a).
    func openExisting(schema: SchemaDeclaration) async throws
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws
    /// Whether a base table named `name` is present in the backend's catalog,
    /// independent of the declarations (SPEC B-32). Refuses an invalid identifier
    /// (`invalidIdentifier`) and a name under the reserved `_storagekit_` prefix
    /// (`invalidQuery`) before any SQL runs. A view, index or sequence of the name
    /// is not a table. Any other failure throws. The call issues no DDL of its own
    /// (PostgreSQL's pool creates the estate schema `moot` on its first connection,
    /// SPEC I-9a). The default throws `featureGated("tableExists")`.
    func tableExists(_ name: String) async throws -> Bool
    /// Whether the kit-internal base table `_storagekit_audit` is present, read
    /// from the backend's catalog on the storage's own (admitted) connection; the
    /// one way to ask about the audit table, since `tableExists(_:)` refuses the
    /// `_storagekit_` prefix. A view or index of that name is not the table. Writes
    /// nothing, takes no write turn or gate, runs no migration and opens no second
    /// connection. Only absence is false: any other failure (a failed catalog
    /// statement, a closed PostgreSQL pool) throws unchanged. SQLite reads
    /// `main.sqlite_master` (type `table`, name `COLLATE NOCASE`) and works on a
    /// storage from the admission open before `activate()`. PostgreSQL reads
    /// `pg_class` relkind `r` or `p` at `to_regclass(quote_ident('_storagekit_audit'))`
    /// on the pinned search path. InMemory is true once a non-empty audit append has
    /// materialized its virtual audit table; open does not create it. Every durable
    /// open creates the audit table (SPEC I-7, "Before the ladder"), so on SQLite and
    /// PostgreSQL this is true straight after a successful open. A wrapper that does
    /// not forward gets the default, which throws `featureGated("auditTableExists")`.
    func auditTableExists() async throws -> Bool
    /// Whether the estate holds no table (SPEC B-34). Counts SQLite
    /// `main.sqlite_master` rows of type `table`; PostgreSQL ordinary,
    /// partitioned and foreign tables in `moot` only;
    /// InMemory its ledger, ordinary and dataset tables, and its blob and audit
    /// tables once materialized. It does not read the ledger, so a database with
    /// tables and no ledger answers false. A failure throws and is never read as
    /// empty. Read only: no DDL, no write, no gate. The default throws
    /// `featureGated("hasNoTables")`; a `Storage` that wraps another must forward it.
    func hasNoTables() async throws -> Bool
    /// Whether the database holds any table, internal tables included (SPEC B-34).
    /// PostgreSQL checks all non-system, non-temporary schemas, not just `moot`.
    /// The default in `Storage+SchemaProbes.swift` throws
    /// `featureGated("databaseHasUserTables")`; wrappers must forward the call.
    func databaseHasUserTables() async throws -> Bool
    func close() async
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T
    /// Capture immutable, bounded `drawers` and `nodes` rows from one backend
    /// snapshot (see `InventorySnapshot` below). A strict storage primitive:
    /// callers decode, authorize, filter and order after capture. All three
    /// backends implement it; the default throws `featureGated("inventorySnapshot")`.
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot
    /// The global maximum across all kits. On an absent ledger SQLite and
    /// PostgreSQL throw, and InMemory returns 0. A failed read throws and is
    /// never read as 0: on SQLite every ledger row is checked, any row whose version is
    /// not an INTEGER throws `backendError` (`_storagekit_migrations.version is not an
    /// integer: stored as <TEXT|REAL|BLOB|NULL>`), otherwise the result is the largest
    /// version, and only a ledger holding no row reads 0.
    func currentSchemaVersion() async throws -> Int
    /// The version the ledger records for `kitID`. An absent ledger and a kit
    /// with no row both read 0, on every backend; every other failure throws
    /// (a closed connection or pool, a ledger without a `version` column, a
    /// stored version that is not an integer, a PostgreSQL version that is not
    /// a signed 32-bit integer), never 0 (SPEC I-7, B-33). SQLite reads a stored
    /// INTEGER as `Int` exactly, the width an open stamps. Read inside a
    /// `transaction` block on SQLite, it reads on the block's own connection and
    /// returns the block's own stamp, uncommitted writes included.
    func currentSchemaVersion(for kitID: String) async throws -> Int
    /// Whether the schema-version ledger exists and, when it does, the version it
    /// records for `kitID` (SPEC B-33). `.absent` means the ledger table does not
    /// exist (SQLite `_storagekit_migrations` in `main`, PostgreSQL
    /// `_storagekit_meta` as an ordinary or partitioned table; on InMemory no
    /// `open` or `migrate` on the instance has passed validation). A ledger with no
    /// row for the kit is `.version(0)`. SQLite reads a stored INTEGER as `Int`
    /// (64-bit) exactly and throws `backendError` on any other storage class;
    /// PostgreSQL throws `corruptStoredValue` on a value that does not read as a
    /// signed 32-bit integer. Rust SQLite reads at `i32`, so a SQLite version
    /// outside `i32` reads here and is an error there (SPEC B-33). Every other
    /// failure throws. Read only: no DDL, no write, no gate; PostgreSQL's pool
    /// creates the estate schema `moot` on its first connection (SPEC I-9a). The
    /// default throws `featureGated("schemaLedgerVersion")`; a `Storage` that
    /// wraps another must forward it.
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion
    /// Move the schema-version ledger row for `oldKitID` to `newKitID`,
    /// keeping its version and applied-at (SPEC I-7a). Never migrates.
    /// On SQLite a `renamed` outcome also moves the in-memory table-declaration
    /// ownership of every table registered under `oldKitID` to `newKitID`; the
    /// move takes effect when the ledger update succeeds and is undone if the
    /// enclosing transaction rolls back (SPEC I-7a, S-23). `noRow` and `conflict`
    /// move nothing. InMemory and PostgreSQL keep no per-kit declaration ownership.
    /// Both IDs are checked first (SPEC I-21): an invalid one throws
    /// `constraintViolation` before the ledger is read, so it is never `noRow` or
    /// `conflict`.
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome
    /// Checks the store and layout as `open(schema:)` does before any write.
    /// Runs the migration ladder and stamps the declared version, then creates the
    /// declared indices `IF NOT EXISTS` (SPEC I-7), as `open(schema:)` does.
    /// The name check of `open(schema:)` runs first (SPEC I-21, R-85): a
    /// refused migrate leaves the stored version unchanged. The kit ID is checked
    /// after that name check, under SPEC I-21, and an invalid ID throws
    /// `constraintViolation` before any ledger read or DDL. With caching enabled,
    /// every path (success or failure, including failure after an earlier hop
    /// commits) evicts every present entry of this storage's own row-store cache
    /// on SQLite, InMemory and PostgreSQL (SPEC B-13, B-14). No TableChange is
    /// emitted, so other observers are not notified. On SQLite a rolled-back
    /// transaction restores the table declarations this migrate registered,
    /// replaced or pruned (SPEC transaction rule, S-50). A `migrate` that is
    /// refused, or whose first pending hop fails, leaves the table declarations
    /// and kit ownership it found, outside a transaction and when the owner
    /// catches the failure and then commits (SPEC I-7a, S-59). SQLite and
    /// PostgreSQL create the declared tables inside the first pending hop's
    /// transaction level, so a failed first hop leaves no new table (S-88).
    /// Where an earlier hop committed before a later hop fails, the declarations
    /// are those the last committed hop left, since each hop's declarations are
    /// registered when it commits (SPEC I-7, S-89). Registered tables seed from
    /// the registry; SQL backends seed unregistered tables inside the first hop,
    /// after table creation, from final declared columns physically present
    /// (including generated columns), before folding the hop's operations. Thus
    /// reopening an older estate does not register future-hop columns. SQLite
    /// and PostgreSQL register the full schema after the ladder and DDL succeed.
    /// On SQLite a registration prunes a table a `DropTable` names only when the
    /// declaration being registered does not itself declare it and the registered
    /// owner is the migrating kit. A cross-kit drop physically drops the table,
    /// but the other kit's declaration and ownership stay in place, so a table
    /// of that name reads typed if it still exists or is recreated (SPEC I-7,
    /// S-91). Known divergence (BUG K-673): the cross-kit drop success described
    /// above is temporary current behaviour, not an approved contract. S-69
    /// requires a cross-kit drop to be refused at registration with
    /// `constraintViolation` on all six backends; that requirement is settled,
    /// and only its implementation is held as the future feature
    /// pk-declaration-merge-rule. On PostgreSQL a storage with no registered
    /// declaration yet
    /// records the target schema's kit id, version, indices and migrations at each
    /// committed hop and at the final registration; its ledger version still
    /// reports the last committed hop (SPEC I-7, S-91).
    /// InMemory refuses a ladder hole before it changes any state,
    /// and when the call's first pending hop fails it restores the state it held
    /// at entry, tables the call created included.
    /// The kit ID is checked after the name check, under the kit-ID rule of SPEC
    /// I-21; an invalid ID throws `constraintViolation` before any ledger read or DDL.
    func migrate(to schema: SchemaDeclaration) async throws
    /// The opaque handle `migrateSchema(of:to:admission:)` reaches the backend
    /// through (§ Admitted schema entry). SQLite, PostgreSQL and InMemory return
    /// their own; a wrapping storage returns its base's, as it forwards
    /// `hasNoTables()`. The default returns nil.
    func schemaLadderBase() -> SchemaLadderBase?
}

/// The result of `renameSchemaKit(from:to:)`.
public enum SchemaKitRenameOutcome: Sendable, Equatable {
    /// A row under the old id moved to the new id; `version` is the version it carried.
    case renamed(version: Int)
    /// No row exists under the old id; nothing changed.
    case noRow
    /// Rows exist under both ids; nothing changed.
    case conflict(oldVersion: Int, newVersion: Int)
}

/// The result of `schemaLedgerVersion(for:)` (SPEC B-33).
public enum SchemaLedgerVersion: Sendable, Equatable, Hashable {
    /// The ledger table does not exist on the backend.
    case absent
    /// The ledger exists; the version recorded for the kit, 0 when it has no row.
    case version(Int)
}

/// The options of one bulk-write bracket, `withBulkWrites(options:_:)` (SPEC B-24).
/// Every option is off by default: `BulkWriteOptions()` (`.durable`) is `withBulkWrites(_:)`.
public struct BulkWriteOptions: Sendable, Hashable {
    /// Lets the outermost SQLite bracket run at `PRAGMA synchronous = OFF` and
    /// restore the saved level when it closes. An OS crash or power loss during
    /// the span can lose transactions committed in it. Ignored on a nested
    /// bracket and by backends other than SQLite.
    public var relaxesDurability: Bool
    public init(relaxesDurability: Bool = false)
    public static let durable: BulkWriteOptions            // relaxesDurability false
    public static let relaxedDurability: BulkWriteOptions  // relaxesDurability true
}

/// Mode of `Storage.checkpointWAL(mode:)` (SPEC B-24).
public enum WalCheckpointMode: Sendable, Equatable, Hashable { case passive, truncate }
/// The row `PRAGMA wal_checkpoint` returns (SPEC B-24).
public struct WalCheckpointResult: Sendable, Equatable {
    public let busy: Bool          // a reader or the writer kept it from finishing
    public let log: Int            // frames in the WAL; -1 when not in WAL mode
    public let checkpointed: Int   // frames moved back into the database; -1 when not in WAL mode
    public init(busy: Bool, log: Int, checkpointed: Int)
    public static let noWAL: WalCheckpointResult   // (false, -1, -1)
}

public extension Storage {
    // Default isolation is read-committed.
    func transaction<T: Sendable>(
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T
    // Parameterless form: captures with `InventorySnapshotLimits.production`.
    func captureInventorySnapshot() async throws -> InventorySnapshot
    // Defaults for a conformer that does not override:
    //   openExisting(schema:)            throws featureGated("readOnlySchemaRegistration")
    //   openExistingForUpgrade(schema:)  throws featureGated("openExistingForUpgrade")
    //   tableExists(_:)                  throws featureGated("tableExists")
    //   auditTableExists()               throws featureGated("auditTableExists")
    //   hasNoTables()                    throws featureGated("hasNoTables")
    //   databaseHasUserTables()          throws featureGated("databaseHasUserTables")
    //   schemaLadderBase()               returns nil
    //   schemaLedgerVersion(for:)        throws featureGated("schemaLedgerVersion")
    //   captureInventorySnapshot(limits:) throws featureGated("inventorySnapshot")
    //   datasetStore                     throws featureGated("datasetStore")
    //   withBulkWrites / withDeferredCheckpoints run `body` unchanged
    //   checkpointWAL(mode:)             returns .noWAL (busy false, log -1, checkpointed -1)
    //   withBulkWrites(options:_:)       ignores `options`, calls `withBulkWrites(body)`
    //   withIndicesDropped(_:_:)         runs `body` unchanged, for any names
}
```

**Rust:**

```rust
pub trait Storage: Send + Sync {
    fn configuration(&self) -> &EstateConfiguration;
    /// Bulk-write bracket (B-24): see Swift `withBulkWrites`; the closing checkpoint
    /// waits, as a plain write does, for another thread's open transaction to end.
    /// A panic unwinding out of `block` closes the bracket as a failure does (depth and
    /// threshold restored, the outermost close's TRUNCATE checkpoint run), clears the
    /// connection lock's poison and propagates; a poisoned lock at entry is `BackendError`.
    /// Default runs `block`.
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()>;
    /// Bulk-write bracket with options (B-24): see Swift `withBulkWrites(options:_:)`; the
    /// opted-in entry waits for another thread's open transaction to end, and inside the
    /// caller's own transaction returns `BackendError` without running `block`. A panic
    /// unwinding out of `block` restores the saved `synchronous` level as a failure does,
    /// then closes the bracket as `with_bulk_writes` does. As in Swift, a failed restore is the
    /// close's `BackendError` and stays pending: every write's admission check retries it and
    /// refuses the write if the retry fails.
    /// Default calls `with_bulk_writes(block)`.
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()>;
    /// Deferred-checkpoint bracket (B-24): see Swift `withDeferredCheckpoints`. A panic
    /// unwinding out of `block` restores the threshold as a failure does (no checkpoint),
    /// clears the connection lock's poison and propagates; a poisoned lock at entry is
    /// `BackendError`. Default runs `block`.
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()>;
    /// On-demand WAL checkpoint (SPEC B-24): see Swift `checkpointWAL(mode:)`. A poisoned
    /// lock is `BackendError`. Default returns `Ok(WalCheckpointResult::NO_WAL)`.
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult>;
    /// Index-drop window (SPEC B-36): see Swift `withIndicesDropped`. A panic
    /// unwinding out of `block` closes the window as a failure does (counts lowered, the
    /// last window's names recreated, every name attempted), clears the connection lock's
    /// poison and propagates; a poisoned lock at entry is `BackendError`. Default
    /// (InMemory, PostgreSQL) runs `block` for any names.
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()>;
    fn row_store(&self) -> Arc<dyn RowStore>;
    fn blob_store(&self) -> Arc<dyn BlobStore>;
    fn audit_log(&self) -> Arc<dyn AuditLog>;
    fn observer(&self) -> Arc<dyn StorageObserver>;
    /// Bounded `drawers` + `nodes` capture from one read snapshot (see
    /// `InventorySnapshot` below). All three backends override; the default
    /// returns `InventorySnapshotError::Storage(FeatureGated { feature: "inventorySnapshot" })`.
    fn capture_inventory_snapshot(&self, limits: InventorySnapshotLimits)
        -> InventorySnapshotResult<InventorySnapshot>;
    /// Dataset store for user-defined tabular data (MX-TAB-1).
    /// InMemoryStorage, SqliteStorage (`SqliteDatasetStoreShim`) and
    /// PostgresStorage (`PgDatasetStore`) each return a working store. The
    /// default returns `Err(StorageError::FeatureGated { feature: "datasetStore" })`
    /// only for an implementor that does not override it.
    fn dataset_store(&self) -> StorageResult<Arc<dyn DatasetStore>>;
    /// Merge a bulk-import shard into this estate (SPEC B-29): ATTACH the file
    /// at `shard_path` AS `shard` keyed with this estate's own whole-file key
    /// (`KEY ''` when plaintext), run `copy_sql` (statements that read
    /// `shard.<table>`) in one BEGIN IMMEDIATE transaction, COMMIT (ROLLBACK
    /// on failure), always DETACH. A gated write (B-2a): waits for another
    /// thread's open transaction; refused with `BackendError` inside the
    /// caller's own, before the connection is touched (the merge opens its
    /// own BEGIN IMMEDIATE, and a shard attached inside an open transaction
    /// cannot be detached until it ends). `SqliteStorage` refuses an absent or
    /// zero-length `shard_path` beside its `<shard_path>.pre-encryption` aside with
    /// `BackendError` carrying the R-93 guard text (R-123), before the ATTACH, and
    /// nothing is written. No row change notifications. On every path, success and
    /// failure, the merge evicts every present entry of the storage's own row-store
    /// cache (SPEC B-13, B-14).
    /// SqliteStorage overrides; the default returns
    /// `Err(StorageError::FeatureGated { feature: "mergeShard" })`, which
    /// InMemoryStorage and PostgresStorage keep. A `Storage` wrapping a SQLite
    /// estate for a consumer that merges shards must forward it. Twin of Swift `SQLiteStorage.mergeShard(url:copySQL:)`.
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()>;
    /// True when the estate is meant to be whole-file encrypted (something is
    /// at its install key path, or a FullDatabase key is configured) but its
    /// file is still plaintext, so it was opened plaintext (SPEC B-12, rulings
    /// R-32, R-40). Decided in `SqliteStorage::new`. Default `false`, which
    /// InMemoryStorage and PostgresStorage keep; a wrapping `Storage` forwards
    /// it. Twin of Swift `Storage.encryptionPending`.
    fn encryption_pending(&self) -> bool;
    /// Creates the bookkeeping, audit and declared tables and the append-only
    /// triggers, runs the migration ladder and stamps the declared version, then
    /// creates each declared index `IF NOT EXISTS` (SPEC I-7). The store and
    /// layout checks precede any write (§ 13). Before any SQL runs it
    /// calls `validate_table_names` and returns `StorageError::InvalidIdentifier`
    /// for a declared table, column or index name outside the identifier charset;
    /// a refused open leaves nothing behind (SPEC I-21, R-85). The kit ID is checked
    /// after the names, under the same rule, and an invalid ID returns
    /// `StorageError::ConstraintViolation` before any SQL runs. With caching
    /// enabled, every path (success or failure) evicts every present entry of
    /// this storage's own row-store cache (SPEC B-13, B-14), including open-time
    /// migration. A first open has an empty cache, so eviction is a no-op.
    /// No TableChange is emitted; other observers are not notified. This holds
    /// on SQLite, InMemory and PostgreSQL.
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()>;
    /// Validate and register an existing schema without persistent writes (SPEC
    /// B-27). Every backend implements it in both ports. The call's contract is
    /// the Swift `openExisting(schema:)`: the name check, the kit-ID check (SPEC
    /// I-21, an invalid ID returns `ConstraintViolation`), the storage layout
    /// on SQLite and PostgreSQL, then the kit's ledger version (a
    /// missing ledger table or an unknown kit reads 0, any other read error is
    /// returned), the declared tables and columns at the backend's native type
    /// (PostgreSQL by the catalog's `format_type` spelling), no DDL of its own,
    /// no write, no undo entry, and on SQLite no wait for another thread's open
    /// transaction. The existing cross-kit registration rule is not the same on
    /// every backend and port: for a table another kit registered with a different
    /// layout, Swift SQLite refuses with `ConstraintViolation`, Rust SQLite keeps
    /// the first registration, and PostgreSQL takes the newer one (SPEC B-27). The
    /// trait default returns `FeatureGated { feature: "readOnlySchemaRegistration" }`.
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()>;
    /// Offline attach without the layout check (SPEC B-27). Wrappers forward
    /// unchanged; default: `FeatureGated { feature: "openExistingForUpgrade" }`.
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()>;
    /// Whether a base table named `name` is present in the backend's catalog (SPEC
    /// B-32). Refuses an invalid identifier and a reserved `_storagekit_` name
    /// before any SQL runs, and returns every failure other than absence as an
    /// error. The call issues no DDL of its own (PostgreSQL's pool creates the
    /// estate schema `moot` on its first connection, SPEC I-9a). The trait default
    /// returns `FeatureGated { feature: "tableExists" }`.
    fn table_exists(&self, name: &str) -> StorageResult<bool>;
    /// Whether the kit-internal base table `_storagekit_audit` is present. The
    /// contract is the Swift `auditTableExists()`: read from the backend's catalog
    /// on the storage's own (admitted) connection, a view or index of the name is
    /// not the table, no write, no write turn or gate, no migration, no second
    /// connection, and every failure other than absence returned as an error, never
    /// `false`. SQLite works on a storage from `admit` before `activate`. Every
    /// durable open creates the table (SPEC I-7, "Before the ladder"). The trait
    /// default returns `FeatureGated { feature: "auditTableExists" }`.
    fn audit_table_exists(&self) -> StorageResult<bool>;
    /// Whether the estate holds no table (SPEC B-34). As in Swift, only `main`
    /// counts on SQLite and only `moot` on PostgreSQL. The ledger contents are
    /// not read, and every failure is returned as an error, never read as empty. The
    /// trait default returns `FeatureGated { feature: "hasNoTables" }`; a `Storage`
    /// that wraps another must forward it.
    fn has_no_tables(&self) -> StorageResult<bool>;
    /// Whether the database holds any table, internal tables included (SPEC B-34).
    /// PostgreSQL checks all non-system, non-temporary schemas, not just `moot`.
    /// The trait default returns `Err(FeatureGated { feature: "databaseHasUserTables" })`;
    /// wrappers must forward the call.
    fn database_has_user_tables(&self) -> StorageResult<bool>;
    fn close(&self) -> StorageResult<()>;
    /// The global maximum across all kits. On an absent ledger SQLite and
    /// PostgreSQL return an error, and InMemory returns 0. A failed read is
    /// returned as an error and is never read as 0: on SQLite every ledger row is
    /// checked, any row whose version is not an INTEGER is `BackendError`
    /// (`_storagekit_migrations.version is not an integer: stored as <TEXT|REAL|BLOB|NULL>`),
    /// otherwise the result is the largest version, and a largest value outside the `i32`
    /// range is `BackendError` (`_storagekit_migrations.version is outside the i32 range:
    /// <stored>`). Only a ledger holding no row reads 0.
    fn current_schema_version(&self) -> StorageResult<i32>;
    /// The version the ledger records for `kit_id`. Every backend overrides it:
    /// an absent ledger and a kit with no row both read 0, and every other
    /// failure is returned as an error, never 0, including a stored version that
    /// is not an integer or is outside the `i32` range (SPEC I-7, B-33). The trait
    /// default, for an implementor that does not override, falls back to
    /// `current_schema_version()`. Read inside a `transaction` block on SQLite, it
    /// reads on the block's own connection and returns the block's own stamp,
    /// uncommitted writes included.
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32>;
    /// Whether the schema-version ledger exists and, when it does, the version it
    /// records for `kit_id` (SPEC B-33). The contract is the Swift
    /// `schemaLedgerVersion(for:)`: `Absent` only when the ledger table does not
    /// exist, `Version(0)` for a ledger with no row for the kit, a stored version
    /// that is not an integer or is outside the `i32` range an error (SQLite
    /// `BackendError`, PostgreSQL `CorruptStoredValue`), every other failure an
    /// error, and no DDL, write or
    /// write turn. One width difference from Swift: Swift SQLite reads a stored
    /// INTEGER as 64-bit `Int`, so a SQLite version outside `i32`, which only
    /// Swift can write, reads there and is an error here. The trait default returns
    /// `FeatureGated { feature: "schemaLedgerVersion" }`; a `Storage` that wraps
    /// another must forward it.
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion>;
    /// Move the schema-version ledger row for `old_kit_id` to `new_kit_id`,
    /// keeping its version and applied-at (SPEC I-7a). Never migrates.
    /// On SQLite a `Renamed` outcome also moves the in-memory table-declaration
    /// ownership of every table registered under `old_kit_id` to `new_kit_id`; the
    /// move takes effect when the ledger update succeeds and is undone if the
    /// enclosing transaction (or nested transaction level) rolls back (SPEC I-7a,
    /// S-23). Both IDs are checked first (SPEC I-21): an invalid one returns
    /// `ConstraintViolation` before the ledger is read, never `NoRow` or `Conflict`.
    /// `NoRow` and `Conflict` move nothing. InMemory and PostgreSQL keep no
    /// per-kit declaration ownership.
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome>;
    /// Checks the store and layout as `open` does before any write.
    /// Runs the migration ladder and stamps the declared version, then creates the
    /// declared indices `IF NOT EXISTS` (SPEC I-7), as `open` does. The
    /// `validate_table_names` check of `open` runs first (SPEC I-21, R-85): a
    /// refused migrate leaves the stored version unchanged. The kit ID is checked
    /// after that name check, under SPEC I-21, and an invalid ID returns
    /// `ConstraintViolation` before any SQL runs. With caching enabled,
    /// every path (success or failure, including failure after an earlier hop
    /// commits) evicts every present entry of this storage's own row-store cache
    /// on SQLite, InMemory and PostgreSQL (SPEC B-13, B-14). No TableChange is
    /// emitted, so other observers are not notified. On SQLite a rolled-back
    /// transaction restores the table declarations this migrate registered,
    /// replaced or pruned (SPEC transaction rule, S-50). A `migrate` that is
    /// refused, or whose first pending hop fails, leaves the table declarations
    /// and kit ownership it found, outside a transaction and when the owner
    /// catches the failure and then commits (SPEC I-7a, S-59). SQLite and
    /// PostgreSQL create the declared tables inside the first pending hop's
    /// transaction level, so a failed first hop leaves no new table (S-88).
    /// Where an earlier hop committed before a later hop fails, the declarations
    /// are those the last committed hop left, since each hop's declarations are
    /// registered when it commits (SPEC I-7, S-89). Registered tables seed from
    /// the registry; SQL backends seed unregistered tables inside the first hop,
    /// after table creation, from final declared columns physically present
    /// (including generated columns), before folding the hop's operations. Thus
    /// reopening an older estate does not register future-hop columns. SQLite
    /// and PostgreSQL register the full schema after the ladder and DDL succeed.
    /// On SQLite a registration prunes a table a `DropTable` names only when the
    /// declaration being registered does not itself declare it and the registered
    /// owner is the migrating kit. A cross-kit drop physically drops the table,
    /// but the other kit's declaration and ownership stay in place, so a table
    /// of that name reads typed if it still exists or is recreated (SPEC I-7,
    /// S-91). Known divergence (BUG K-673): the cross-kit drop success described
    /// above is temporary current behaviour, not an approved contract. S-69
    /// requires a cross-kit drop to be refused at registration with
    /// `constraintViolation` on all six backends; that requirement is settled,
    /// and only its implementation is held as the future feature
    /// pk-declaration-merge-rule. On PostgreSQL a storage with no registered
    /// declaration yet
    /// records the target schema's kit id, version, indices and migrations at each
    /// committed hop and at the final registration; its ledger version still
    /// reports the last committed hop (SPEC I-7, S-91).
    /// InMemory refuses a ladder hole before it changes any state,
    /// and when the call's first pending hop fails it restores the state it held
    /// at entry, tables the call created included.
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()>;
    /// The Swift `schemaLadderBase()` twin: the opaque handle `migrate_schema`
    /// reaches the backend through. Default `None`; SQLite, PostgreSQL and
    /// InMemory return their own, and a wrapping storage returns its base's.
    fn schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>> { None }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()>;
}
// Object-safety adaptation: `dyn Storage` is used throughout, so the Rust
// `transaction` cannot be generic over a return type like Swift's. The block
// returns `StorageResult<()>` — Ok commits, Err rolls back — and surfaces any
// result through its own captured environment.
// The trait also carries the maintenance methods `estimated_reclaimable_bytes`
// and `perform_maintenance` (§ 12). `open_existing`, `table_exists`,
// `audit_table_exists` and `schema_ledger_version_for` and `has_no_tables` are
// declared with the members above (SPEC B-27, B-32, B-33, B-34).

/// The result of `Storage::schema_ledger_version_for` (SPEC B-33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SchemaLedgerVersion {
    /// The ledger table does not exist on the backend.
    Absent,
    /// The ledger exists; the version recorded for the kit, 0 when it has no row.
    Version(i32),
}

/// The options of one bulk-write bracket, `Storage::with_bulk_writes_options`
/// (SPEC B-24). `Default` is `DURABLE`: `with_bulk_writes` unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BulkWriteOptions {
    /// See Swift `relaxesDurability`; the outermost bracket's close also restores
    /// the level when a panic unwinds out of the block.
    pub relaxes_durability: bool,
}
impl BulkWriteOptions {
    pub const DURABLE: Self;             // relaxes_durability false
    pub const RELAXED_DURABILITY: Self;  // relaxes_durability true
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WalCheckpointMode { Passive, Truncate }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalCheckpointResult { pub busy: bool, pub log: i64, pub checkpointed: i64 }
impl WalCheckpointResult { pub const NO_WAL: Self; } // busy false, log -1, checkpointed -1

/// Total installed physical RAM in bytes, or None where detection is
/// unavailable (callers treat None as "no cap"). Used to resolve
/// `ResidentIndexBudget::SystemFraction`. Rust-only free function in
/// `storage.rs`; Swift callers pass `ProcessInfo.processInfo.physicalMemory`
/// to `ResidentIndexBudget.resolveCeiling(physicalMemoryBytes:)`.
pub fn physical_memory_bytes() -> Option<u64>;

/// Run `block` in one `storage.transaction(isolation, ..)` with the caller's
/// own error type: the block's `Err(e)` rolls back and is returned unchanged;
/// a failure of the transaction itself is converted with `storage_error`
/// (SPEC B-2a). Re-exported: `persistence_kit::with_transaction`.
pub fn with_transaction<E>(
    storage: &dyn Storage,
    isolation: IsolationLevel,
    block: impl FnMut(&dyn StorageTransaction) -> Result<(), E>,
    storage_error: impl FnOnce(StorageError) -> E,
) -> Result<(), E>;
```

#### `StorageTransaction`

The transaction handle: the same three sub-stores bound to one
connection (SPEC § 5, B-1/B-2).

```swift
public protocol StorageTransaction: Sendable {
    var rowStore: any RowStore { get }
    var blobStore: any BlobStore { get }
    var auditLog: any AuditLog { get }
}
public enum IsolationLevel: Sendable { case readCommitted, repeatableRead, serializable }
```
**Rust:**

```rust
pub trait StorageTransaction {
    fn row_store(&self) -> Arc<dyn RowStore>;
    fn blob_store(&self) -> Arc<dyn BlobStore>;
    fn audit_log(&self) -> Arc<dyn AuditLog>;
}
pub enum IsolationLevel { ReadCommitted, RepeatableRead, Serializable }
```

Each backend's storage type implements `StorageTransaction` by delegating to
its own sub-stores; `transaction` brackets the block with the backend's
native primitives (InMemory snapshot/restore, SQLite `BEGIN IMMEDIATE` when
writable or `BEGIN DEFERRED` when frozen-activated,
PostgreSQL `BEGIN ISOLATION LEVEL <level>`).

While a block is open, a write through any sub-store of the same storage from
anyone but the block's owner (Swift: its task, child tasks and actor hops;
Rust: its thread) waits for the transaction to end and then runs on its own,
in arrival order (SPEC § 5, B-2a). No signature carries this: it is backend
behaviour behind the unchanged protocols. On InMemory, another task's or
thread's `transaction` also waits for the open one, and a nested
`transaction` opened beside another open nested one (a sibling child task of
the owner) throws `transactionConflict`, as does a commit while a nested
transaction opened inside it is still open (SPEC B-2a). Every block writes through the
handles it is given: on SQLite and InMemory an owner write through
`storage.rowStore` also joins, but on PostgreSQL it runs on another pooled
connection outside the transaction. The handles a block receives are the
storage's decorators over the transaction's own handles: a caching storage
hands the block `CachingRowStore.transactionView(of:)` (Swift) and evicts every
present cache entry when the block ends, committed or rolled back (SPEC B-2a,
"Block handles").

On SQLite, a transaction that ends underneath its block (a failed statement
left the connection in autocommit mode) fails the block, every later write in
it and the COMMIT with `transactionEnded` / `TransactionEnded` (SPEC B-2c).
On PostgreSQL, the first failed statement of a block marks its transaction.
That statement fails with its own error. Every later operation on the block's
stores, reads included, and the COMMIT fail with `transactionEnded` /
`TransactionEnded`, and the transaction is rolled back, even when the block
caught the first error (SPEC B-2c). A statement that fails while its rows
stream is a failed statement too: every PostgreSQL read and write, pooled or
in a block, raises its mapped `StorageError` (`duplicateKey`,
`appendOnlyViolation`, `backendError`), never a raw driver error, and in a
block marks the transaction (SPEC 1.38.0 B-2c).

SQLite serializes transactions on its one connection (SPEC B-23). Swift
`SQLiteStorage.transaction` queues callers first-in first-out with no time
limit and throws `StorageError.transactionConflict` at once only when the
block itself re-enters `transaction` on the same storage; there is no wait
interval to configure. Rust blocks a thread that does not own the open bracket
until it closes. `StorageError.transactionConflict` therefore means a true
nesting (Swift), never ordinary contention.

#### `InventorySnapshot` / `InventorySnapshotLimits` / `InventorySnapshotError`

The value `Storage.captureInventorySnapshot(limits:)` /
`capture_inventory_snapshot(limits)` returns: the LocusKit `drawers` and
`nodes` rows read from one backend snapshot, with hard ceilings enforced while
the backend reads, so no partial result escapes an over-limit capture.
Sources: `InventorySnapshot.swift`, `InventorySnapshotLimits.swift`,
`InventorySnapshotError.swift`, `InventorySnapshot+SerializedByteCount.swift`,
`inventory_snapshot.rs` (re-exported from
the crate root). The rules are SPEC B-26.

**Swift:**

```swift
public struct InventorySnapshotLimits: Sendable, Equatable {
    /// 250,000 rows per table, 128 MiB of serialized row bytes.
    public static let production: InventorySnapshotLimits
    public let maxRowsPerTable: Int
    public let maxSerializedBytes: Int
    /// Preconditions: each limit is > 0 and at most the production ceiling.
    public init(maxRowsPerTable: Int, maxSerializedBytes: Int)
}
public struct InventorySnapshot: Sendable {
    public let drawers: [StorageRow]
    public let nodes: [StorageRow]
    public init(drawers: [StorageRow], nodes: [StorageRow])
}
public enum InventorySnapshotError: Error, Sendable, Equatable {
    case rowLimitExceeded(table: String, limit: Int)
    case byteLimitExceeded(limit: Int)
}
public extension InventorySnapshot {
    static let drawersTable = "drawers"
    static let nodesTable = "nodes"
    /// The serialized byte count the byte ceiling is measured in.
    static func serializedByteCount(of row: StorageRow) -> Int
}
```

**Rust:**

```rust
pub const INVENTORY_SNAPSHOT_DRAWERS_TABLE: &str = "drawers";
pub const INVENTORY_SNAPSHOT_NODES_TABLE: &str = "nodes";
pub const INVENTORY_SNAPSHOT_MAX_ROWS_PER_TABLE: usize = 250_000;
pub const INVENTORY_SNAPSHOT_MAX_SERIALIZED_BYTES: usize = 128 * 1024 * 1024;

pub struct InventorySnapshotLimits { /* private fields */ }
impl InventorySnapshotLimits {
    pub const PRODUCTION: Self;                 // also Default
    pub const fn production() -> Self;
    /// Only tightens: a value above the production ceiling returns
    /// `LimitExceedsProduction` (Swift traps on a precondition instead).
    pub fn new(max_rows_per_table: usize, max_serialized_bytes: usize)
        -> InventorySnapshotResult<Self>;
    pub const fn max_rows_per_table(self) -> usize;
    pub const fn max_serialized_bytes(self) -> usize;
}
pub struct InventorySnapshot {
    pub drawers: Vec<StorageRow>,
    pub nodes: Vec<StorageRow>,
    /* private: serialized_row_bytes */
}
impl InventorySnapshot { pub fn serialized_row_bytes(&self) -> usize; }
pub enum InventorySnapshotError {
    Storage(StorageError),               // From<StorageError>
    LimitExceedsProduction { limit: String, requested: usize, maximum: usize },
    RowLimitExceeded { table: String, limit: usize },
    ByteLimitExceeded { limit: usize },
}
pub type InventorySnapshotResult<T> = Result<T, InventorySnapshotError>;
```

Port shape: Swift surfaces a backend failure as the thrown `StorageError`;
Rust wraps it in `InventorySnapshotError::Storage`.

Zero limits differ by port. Swift's initializer preconditions each limit
> 0 and traps on 0. Rust `InventorySnapshotLimits::new` checks only the upper
bound and accepts 0 for either limit (`inventory_snapshot/inventory_snapshot_limits.rs:23-45`), so a
zero-row limit fails any capture that finds a row and a zero-byte limit fails
any capture that finds one; the Rust tests use 0 to force those errors.

#### `RowStore`

Typed row I/O (SPEC § 5, B-4/B-5). `RowKey` is `UUID`.

```swift
public typealias RowKey = UUID

public struct StorageRow: Sendable {
    public let values: [String: TypedValue]
    public init(values: [String: TypedValue])
    public subscript(column: String) -> TypedValue? { get }
}
public struct RowHandle: Sendable, Hashable {
    public let table: String
    public let key: RowKey
    public init(table: String, key: RowKey)
}

public enum GroupKey: Sendable, Equatable {
    case column(String)
    case asciiLowercased(String)
    public var column: String { get }
}
public struct RowGroupCount: Sendable, Equatable {
    public let key: String?
    public let count: Int
    public init(key: String?, count: Int)
}

public protocol RowStore: Sendable {
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle
    // update and delete return the affected-row count on every backend, pooled
    // or in a transaction block (SPEC B-5). They emit one change per affected row
    // whose key decodes (SPEC B-11: the declared primary key, or `row_id` when
    // the table declares none). A primary key of one column declared int
    // decodes to `integerRowKey` of its integer value (R-375). A row whose key
    // does not decode is still counted and records no change. SQLite update applies the delete key rule to the
    // post-update key cell, including TEXT primary keys (SPEC B-11).
    // On PostgreSQL a table with a key column counts its
    // RETURNING key rows in both ports; a table with no key column reads the count
    // from `execute` in Rust and from `RETURNING 1` rows in Swift, and records no
    // change.
    // insert and upsert use a decodable written `row_id` when the table declares no
    // key (SPEC B-11, S-55). An upsert hit without one takes the stored pre-write
    // `row_id`, including when it writes an undecodable value over it (A2). If the
    // stored value also does not decode, it records no change and returns a fresh
    // minted handle key (R1, S-76); an insert into such a keyless table mints its
    // change and handle key.
    // A do-nothing upsert hit records no change (A1); identical DO UPDATE values
    // still record an update when the key decodes. Update keys are post-update.
    // Update and delete on keyless rows without decodable `row_id` record no change
    // on SQLite, PostgreSQL and InMemory, and still count the affected rows (S-45).
    func update(table: String, values: [String: TypedValue], where: StoragePredicate) async throws -> Int
    func delete(table: String, where: StoragePredicate) async throws -> Int
    /// PostgreSQL RowStore ORDER BY and range predicates on declared text use
    /// stored-byte order, independent of database collation. Range predicates
    /// apply on every RowStore predicate path: query, including projected and
    /// skip-corrupt variants, count, update and delete, pooled and transaction-
    /// scoped (SPEC B-4).
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow]
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount]
    /// Column-projecting query: returns only the named columns in each row.
    /// `nil` or an empty list = full read, the same rows and columns as
    /// `query(…)`. A non-empty list selects and decodes only the named columns
    /// on the backends that override this method (InMemory, and the SQLite and
    /// PostgreSQL row stores, pooled and transaction-scoped), plus the key
    /// metadata a protected column needs, which is returned only when named.
    /// An unprojected read decodes full rows. On those backends an undecodable
    /// value in an unnamed column neither fails this read nor makes a lenient
    /// read skip or count the row; the same value in a named column fails this
    /// read and is skipped and counted by a lenient read (SPEC I-3b).
    /// A non-empty list that names a column the table's declaration does not
    /// declare throws `StorageError.undeclaredColumn(table:column:)` before any
    /// SQL is issued or any row is read, strict and lenient alike: a lenient
    /// read refuses the whole read and does not skip or count the row (SPEC
    /// I-3b, S-190).
    /// `CachingRowStore` and `HashingRowStore` forward the call with the
    /// columns unchanged; the cache never stores its result.
    /// Default ignores projection and delegates to `query(…)`, so a conformer
    /// that does not override reads full rows and performs no declaration
    /// check. Override on hot-path backends to avoid reading the content blob
    /// (the "no-blob recall path").
    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?,
               columns: [String]?) async throws -> [StorageRow]
    /// Best-effort corpus scan: skips rows with `StorageError.corruptStoredValue`
    /// rather than aborting. Returns `(cleanRows, skippedCount)`. Other errors
    /// are re-thrown. Default wraps `query(columns:)`, so it reads full rows
    /// unless that is overridden, and promotes a top-level `corruptStoredValue`
    /// to `([], 1)`. The SQLite and PostgreSQL row stores
    /// override it for per-row skipping; `CachingRowStore`, `HashingRowStore`
    /// and the LocusKit and GeniusLocusKit decorators forward it, and the cache
    /// never stores its result (SPEC I-3b). A non-empty `columns` list that names
    /// an undeclared column throws `undeclaredColumn` before any SQL is issued or
    /// any row is read, as the strict projected read does; nothing is skipped or
    /// counted (SPEC I-3b, S-190).
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                          orderBy: [OrderClause], limit: Int?, offset: Int?,
                          columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int)
    // No explicit transaction bracket (both ports): a multi-write unit is a
    // `Storage.transaction { }` block (SPEC B-2, B-2a) that writes through the
    // block's own handles. Another task's writes wait for it to end.
    // Sync-tagged write paths (SPEC B-19). Emit
    // TableChange with origin: .syncApply so ConvergenceKit's outbound
    // observer can discard inbound-sync writes (echo suppression, CONVERGENCEKIT_SPEC I-10).
    // Default implementations delegate to the ordinary write paths
    // (correct for non-sync conformers — origin tag is not needed there).
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle
    @discardableResult func deleteSync(table: String, where: StoragePredicate) async throws -> Int
}
public extension RowStore {
    func query(table: String, where predicate: StoragePredicate?) async throws -> [StorageRow] // orderBy [], no paging
    // As-of temporal variants (currently gated — returns
    // StorageError.featureGated("asOfQuery") for any non-present coordinate):
    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?,
               asOf: AsOfCoordinate?) async throws -> [StorageRow]
    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?,
               columns: [String]?, asOf: AsOfCoordinate?) async throws -> [StorageRow]
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                          orderBy: [OrderClause], limit: Int?, offset: Int?,
                          columns: [String]?, asOf: AsOfCoordinate?) async throws -> (rows: [StorageRow], skipped: Int)
}
```
**Rust:** `pub type RowKey = uuid::Uuid;` `pub trait RowStore: Send + Sync`
with `insert`, `upsert`, `update`, `delete`, `query`, `count`, plus
`fn count_grouped(&self, table: &str, group_by: &GroupKey, predicate: Option<&StoragePredicate>) -> StorageResult<Vec<RowGroupCount>>`,
`query_projected(table, columns, predicate, order_by, limit, offset)` (column-projecting),
`query_skip_corrupt(table, predicate, order_by, limit, offset)` (corrupt-skip),
`query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)` (projected + corrupt-skip;
both skip-corrupt methods are overridden per row by the SQLite and PostgreSQL row stores, pooled and
transaction-scoped, and forwarded by every wrapping row store, SPEC I-3b).
`query_projected` and `query_projected_skip_corrupt` treat an empty `columns` slice as a full read, the
same rows as `query`. The trait defaults read the full row and keep the named keys, so an undecodable
unnamed cell still fails them. The SQLite and PostgreSQL row stores (pooled and transaction-scoped)
override both to select and decode only the named columns, plus the protected key metadata, which is
returned only when named. The in-memory row store overrides both too: it refuses a
non-empty list that names an undeclared column with `StorageError::UndeclaredColumn { table, column }`
before any row is read, and otherwise projects the named columns (SPEC I-3b, S-190).
as-of temporal variants `query_as_of`, `query_projected_as_of`, `query_skip_corrupt_as_of`
(all gated: return `StorageError::FeatureGated` for `AsOf` coordinate),
and sync-tagged write paths `insert_sync`, `upsert_sync`, `delete_sync` with default
implementations that delegate to `insert` / `upsert` / `delete` (Rust federation uses
`pulling: Arc<AtomicBool>` for echo suppression; the defaults are correct for all backends).
All non-temporal methods return `StorageResult<…>`.
`StorageRow { values: BTreeMap<String, TypedValue> }` (`types.rs`), `RowHandle { table, key }`.
`pub enum GroupKey { Column(String), AsciiLowercased(String) }` exposes `pub fn column(&self) -> &str`.
`pub struct RowGroupCount { pub key: Option<String>, pub count: usize }`.
The Swift `countGrouped` requirement defaults to throwing `StorageError.featureGated(feature: "countGrouped")`;
the Rust `count_grouped` default returns `Err(StorageError::FeatureGated { feature: "countGrouped".to_string() })` (SPEC B-4a).

Rust write paths take `BTreeMap<String, TypedValue>` values. PostgreSQL RowStore
ORDER BY and range predicates on declared text use stored-byte order, independent
of database collation. Range predicates apply on every RowStore predicate path:
query, including projected and skip-corrupt variants, count, update and delete,
pooled and transaction-scoped (SPEC B-4).

**Row identity (SPEC I-28), every backend and both ports.** A single-column
primary key identifies its row by its exact stored value; a TEXT key is compared
by bytes. In the SQLite and in-memory backends that is a `.text` value as written and a
`.uuid` value as its uppercase text; PostgreSQL stores a `.uuid` value in its
native uuid type. An
`insert` whose key differs from a stored one only in letter case adds a row; an
`insert` with the same text throws `duplicateKey` / returns `DuplicateKey`; an
`upsert` updates only the row whose conflict columns hold the same values. A
`.uuid` and its uppercase text are the same stored value in every backend: the
in-memory backend compares them as one in predicates and in the `upsert`
conflict search, as SQLite stores them, so an `upsert` of `.uuid(u)` over the
row keyed by that text merges into it.
`RowHandle.key` / `TableChange.rowKey` is the row's `RowKey`, which two such
case twins share (`RowKeyDerivation`, below).

**Insert and upsert `RowKey`, every backend and both ports.** The key derives
from the written values, by the first rule that applies:
1. A `.uuid` value or UUID text (`uuid(fromText:)` / `parse_uuid_text`) in the
   first declared primary-key column, or in `row_id` when the table declares no
   key, is the key, whatever the key's length.
2. A single-column primary key holding `.text` gives
   `deterministicRowKey` / `deterministic_row_key` of that text.
3. A primary key of exactly one column declared int, holding an integer value,
   gives `integerRowKey` / `integer_row_key` of that value (R-375).
4. A primary key of two or more columns gives `compositeRowKey` /
   `composite_row_key` of all its primary-key values, in declared order.
5. Anything else mints a fresh key.

Scope of rule 3:
- The declared column type decides it. A single bool, bitmap, float or
  timestamp key mints, even where storage keeps the value as an integer.
- Update and delete key the row the same way, on SQLite, PostgreSQL and
  InMemory alike.
- PersistenceKit stores no row key, so existing rows need no migration.

Scope of rule 4:
- Different composite values give different keys only when the first column
  holds no `.uuid` or UUID text; a UUID-first composite keeps the first-column
  key (rule 1).
- Upsert derives from the written values. An absent primary-key column counts
  as `.null`, so writes that omit primary-key columns can share a key.
- The in-memory backend announces the derived key on insert, update and
  delete; its storage slots stay distinct, so rows sharing a composite key are
  still separate rows.
- SQLite and PostgreSQL update and delete of a composite row whose first
  column holds no UUID emit no change (K-639).

#### `BlobStore`

Opaque byte I/O keyed by arbitrary string (SPEC § 2). `BlobKey` is
`String`.

```swift
public typealias BlobKey = String
public protocol BlobStore: Sendable {
    func put(key: BlobKey, bytes: Data) async throws
    func get(key: BlobKey) async throws -> Data?
    func delete(key: BlobKey) async throws
    func exists(key: BlobKey) async throws -> Bool
    func size(key: BlobKey) async throws -> Int?
    /// Every key currently stored, in no specified order (the replication
    /// primitive sorts them). Required; no default.
    func listKeys() async throws -> [BlobKey]
}
```
**Rust:** `pub trait BlobStore: Send + Sync` with `put(key, bytes)`,
`get -> Option<Vec<u8>>`, `delete`, `exists -> bool`, `size -> Option<usize>`,
`list_keys -> Vec<BlobKey>`.

#### Vector-storage accommodation (no `VectorIndex` protocol)

PersistenceKit exposes **no** `VectorIndex` protocol, `knn` method, or
`DistanceMetric`/`IndexParameters`/`SearchParameters`/`VectorSearchResult`
type. Dense-embedding k-NN lives solely in SynapseKit (the vector-ownership contract). Storage does
not surface a VectorIndex (SPEC § 1, B-9).

Instead, every backend accommodates a vector workload's STORAGE needs
through the general `RowStore`/`BlobStore` surfaces. A consumer (e.g.
SynapseKit) stores embeddings as ordinary rows: an opaque binary payload
(`.blob`, 32 bytes for a packed Engram/fingerprint) and/or a float32
payload (`.blob`, dim×4 bytes for a dense embedding), keyed by `.uuid`.
The accommodation contract (vector-payload round-trip, ≥1k bulk
hydration, count, delete) is asserted by `vectorFixtures` /
`vector_fixtures` on all three backends (SPEC I-1a, B-9; § "Conformance").

#### `AuditLog`

Append-only, HLC-ordered audit persistence (SPEC § 4 I-6, § 5 B-10).
Carries SubstrateTypes' `AuditEvent` and `HLC` (Swift).

```swift
public protocol AuditLog: Sendable {
    func append(_ event: AuditEvent) async throws                 // idempotent on (eventID, hlc)
    func appendBatch(_ events: [AuditEvent]) async throws         // idempotent
    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent]  // HLC order
    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent]                      // HLC order
    func count() async throws -> Int
}
```
One eventID with two different HLCs is a caller error: SQLite and PostgreSQL treat the second as a re-append when the two HLCs pack equal (`HLC.packed`); InMemory stores both.

**Rust:** `pub trait AuditLog: Send + Sync` with `append`,
`append_batch`, `iterate(after, row_id, limit)`,
`events_for_row(row_id) -> Vec<AuditEvent>`, `count -> usize`, and
`row_ids_with_audit_verbs(row_ids: &[RowKey], verbs: &[&str]) -> HashSet<RowKey>`:
the subset of `row_ids` with at least one audit event whose verb is in
`verbs` (one indexed query on SQLite and PostgreSQL, a scan on InMemory; an
empty `row_ids` or `verbs` returns an empty set without touching the backend).
Required; no default. The Swift `AuditLog` has no twin of this method.
The Rust trait carries its own `pub struct AuditEvent` declared in `audit_log.rs`
(fields `event_id`, `estate_uuid`, `row_id`, `hlc`, `verb`, before/after adjective,
operational and provenance bitmaps, before/after lattice anchor and qid, `actor`,
`reason`), not the `substrate-types` `AuditEvent`.

#### `StorageObserver`

Change notification (SPEC § 5, B-11). `NoOpObserver` is the public
empty-stream type for an observer that delivers nothing; no persisted backend
uses it. Every observer that delivers changes records its subscription before
`observe` (and `observeBlobs` / Rust `observe_blobs`) returns, in every backend
and both ports: a change committed after the call returns reaches that stream,
and one committed before it does not. The SQLite observer delivers blob changes
live in both ports: Swift `SQLiteObserver` and Rust `SqliteObserver` return a
live blob stream from `observeBlobs` / `observe_blobs`. PostgreSQL delivers rows
and blobs live in both ports through its own observer registry, with
commit-time delivery of transaction changes (SPEC B-11, § 5).

```swift
public enum StorageEvent: Sendable, Hashable { case insert, update, delete }

/// Origin of a TableChange — identifies whether the write was local or
/// an inbound sync application. Used by ConvergenceKit's outbound observer
/// to suppress the echo loop (CONVERGENCEKIT_SPEC I-10, SPEC B-19).
public enum ChangeOrigin: Sendable, Hashable {
    case local      // ordinary write — default
    case syncApply  // write from applyInbound — must not re-enter outbound queue
}

public struct TableChange: Sendable {
    public let table: String
    public let event: StorageEvent
    public let rowKey: RowKey?
    /// Update values, when available, carry the statement's post-update row in
    /// stored form (SPEC B-20). SQLite pairs RETURNING rows by unwritten, non-generated
    /// columns and may carry nil when pairing or decoding cannot establish a row.
    /// PostgreSQL carries declared columns plus the key, or only the key for an
    /// undeclared table; an undecodable returned row carries nil. InMemory carries
    /// the merged row. Trigger writes are not part of the statement's row.
    public let values: [String: TypedValue]?
    public let hlc: HLC?
    /// Origin of this change. Defaults to .local; set to .syncApply by the
    /// insertSync / upsertSync / deleteSync paths (SPEC B-19).
    public let origin: ChangeOrigin
    /// Columns that actually changed in this write (SPEC B-20).
    /// nil = unknown / all (delete, PostgreSQL backend, third-party conformers).
    /// Present on InMemory and SQLite backends for insert, update, and upsert.
    public let changedColumns: Set<String>?
    public init(table: String, event: StorageEvent, rowKey: RowKey? = nil,
                values: [String: TypedValue]? = nil, hlc: HLC? = nil,
                origin: ChangeOrigin = .local, changedColumns: Set<String>? = nil)
}

public enum BlobEvent: Sendable, Hashable { case put, delete }
public struct BlobChange: Sendable {
    public let key: BlobKey
    public let event: BlobEvent
    public let bytes: Data?          // payload on put, nil on delete
    public init(key: BlobKey, event: BlobEvent, bytes: Data? = nil)
}
/// Emitted by `HashingRowStore` on every write to a hashable table (§ 7).
public struct DirtyChainEvent: Sendable {
    public let changedRowId: UUID
    public let parentNodeId: UUID
    public let grandparentNodeId: UUID
    public let contentHash: ContentHash
    public let table: String
    public init(changedRowId: UUID, parentNodeId: UUID, grandparentNodeId: UUID,
                contentHash: ContentHash, table: String)
}

public protocol StorageObserver: Sendable {
    /// Records the subscription before it returns (SPEC B-11). A change
    /// committed after this call returns is delivered; one committed before it is not.
    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange>
    /// Blob puts and deletes; consumed by incremental replication. Required.
    /// Records the subscription before it returns, as `observe` does (SPEC B-11).
    func observeBlobs() -> AsyncStream<BlobChange>
    /// Hash-on-write dirty-chain events. Default: an immediately finished stream.
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent>
}

public final class NoOpObserver: StorageObserver, Sendable {
    public init()
    public func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange>
    public func observeBlobs() -> AsyncStream<BlobChange>
}
```
**Rust:** `pub enum StorageEvent { Insert, Update, Delete }`,
`pub enum ChangeOrigin { Local (default), SyncApply }`,
`pub struct TableChange { table, event, row_key, values: Option<BTreeMap<String, TypedValue>>, hlc, origin: ChangeOrigin, changed_columns: Option<HashSet<String>> }`,
`pub enum BlobEvent { Put, Delete }`, `pub struct BlobChange { key, event, bytes: Option<Vec<u8>> }`,
`pub struct DirtyChainEvent { changed_row_id, parent_node_id, grandparent_node_id, content_hash, table }`,
`pub trait StorageObserver` with `observe(table, events: BTreeSet<StorageEvent>) -> StorageResult<Receiver<TableChange>>`,
`observe_blobs() -> Receiver<BlobChange>` and `observe_dirty_chain() -> Receiver<DirtyChainEvent>`
(both defaulted to a disconnected receiver; the InMemory, `SqliteObserver` and
PostgreSQL observers deliver blob events live, and `NoOpObserver` returns the
disconnected receiver because it observes nothing),
`pub struct NoOpObserver`, and `pub struct DirtyChainHub` (`new`, `subscribe`,
`emit`: the channel multiplexer `HashingRowStore` uses to fan dirty-chain
events out; Rust-only, the Swift decorator takes an `ObserverRegistryRef`
closure instead). Rust `observe` and `observe_blobs` record their subscription
before they return (SPEC B-11), as the Swift methods do.

#### `DatasetStore` / `DatasetSchema` / `DatasetIndexDeclaration` / `ColumnStats`

Typed row I/O for user-defined dataset tables (MX-TAB-1, SPEC § 5 B-18).
Accessed through `Storage.datasetStore`; reuses `StoragePredicate`, `OrderClause`,
and `TypedValue`: no new query language. Each dataset owns one backend table
(`ds_<uuid-no-hyphens>`), valid by construction and quoted like any table name
(SPEC I-23). Column names are user-supplied and validated with
`validateSQLIdentifier` / `validate_sql_identifier` against
`[A-Za-z_][A-Za-z0-9_]*` before any DDL or DML: rejection throws
`StorageError.invalidIdentifier` with no sanitize-and-continue path (SPEC I-21, I-24).

**Swift:**

```swift
/// Column declarations and optional primary-key for a dataset table.
public struct DatasetSchema: Sendable {
    public let columns: [ColumnDeclaration]
    public let primaryKeyColumn: String?   // nil = backend synthetic key
    public init(columns: [ColumnDeclaration], primaryKeyColumn: String? = nil)
}

/// Single-column secondary index declaration for a dataset table.
public struct DatasetIndexDeclaration: Sendable {
    public let column: String    // user-supplied; validated before DDL
    public let unique: Bool
    public init(column: String, unique: Bool = false)
}

/// Per-column aggregate statistics computed in SQL by the backend.
/// min/max are `.null` when no non-null values exist.
/// Float values for REAL columns always use TypedValue.float(Double) — never
/// f32 — to guarantee identical JSON text across Swift and Rust legs.
public struct ColumnStats: Sendable, Equatable {
    public let count: Int64          // COUNT("col")
    public let distinctCount: Int64  // COUNT(DISTINCT "col")
    public let nullCount: Int64      // COUNT(*) - COUNT("col")
    public let min: TypedValue
    public let max: TypedValue
    public init(count: Int64, distinctCount: Int64, nullCount: Int64,
                min: TypedValue, max: TypedValue)
}

public protocol DatasetStore: Sendable {
    /// Create the backing table. Idempotent (CREATE TABLE IF NOT EXISTS).
    func createDataset(id: UUID, schema: DatasetSchema,
                       indexes: [DatasetIndexDeclaration]) async throws
    /// Bulk-insert rows. Pre-sorts by primaryKeyColumn when declared, in the
    /// dataset sort order (SPEC I-26).
    func appendRows(id: UUID, rows: [[String: TypedValue]]) async throws
    /// Column-projecting predicate query. columns nil or empty = all columns.
    /// A non-empty list naming a column the dataset does not declare throws
    /// `undeclaredColumn` before the row SELECT, after identifier syntax is
    /// checked and the declared set is resolved, which may read the catalog
    /// first (SPEC B-18, I-3b, S-190).
    /// InMemory sorts ORDER BY in the dataset sort order (SPEC I-26).
    func queryRows(id: UUID, predicate: StoragePredicate?,
                   orderBy: [OrderClause], limit: Int?, offset: Int?,
                   columns: [String]?) async throws -> [StorageRow]
    /// Per-column aggregate statistics (COUNT, COUNT DISTINCT, MIN, MAX, NULL count).
    /// InMemory takes min and max in the dataset sort order (SPEC I-26).
    func columnStats(id: UUID, column: String) async throws -> ColumnStats
    /// Drop backing table. DROP TABLE IF EXISTS semantics — no-op if absent.
    func dropDataset(id: UUID) async throws
}

/// Derive backing table name: `ds_` + UUID hex with hyphens stripped.
public func datasetTableName(_ id: UUID) -> String

/// Derive index name: `dsi_<uuid-no-hyphens>_<column>`.
public func datasetIndexName(_ id: UUID, column: String) -> String
```

**Rust:** `pub struct DatasetSchema { columns: Vec<ColumnDeclaration>, primary_key_column: Option<String> }`,
`pub struct DatasetIndexDeclaration { column: String, unique: bool }`,
`pub struct ColumnStats { count: i64, distinct_count: i64, null_count: i64, min: TypedValue, max: TypedValue }`,
`pub trait DatasetStore: Send + Sync` with `create_dataset`, `append_rows`, `query_rows`, `column_stats`,
`drop_dataset`, all returning `StorageResult<…>`. Free functions `dataset_table_name`,
`dataset_index_name` in `dataset_store.rs`. Column names are checked with
`validate_sql_identifier` (§ 3). `query_rows` with a non-empty `columns` list
also refuses a name the dataset does not declare with
`StorageError::UndeclaredColumn { table, column }`, through
`validate_projected_columns` (§ 3, SPEC B-18, S-190).
`pub struct InMemoryDatasetStore` provides the test-double `DatasetStore` implementation.

**Backends:** InMemory, SQLite and PostgreSQL all override `Storage.datasetStore` /
`dataset_store()` and return a working `DatasetStore`: Swift `PostgreSQLStorage.datasetStore`
returns a `PostgreSQLDatasetStore` (MX-TAB-2); Rust `SqliteStorage` returns
`SqliteDatasetStoreShim` and `PostgresStorage` returns `PgDatasetStore`, both `pub struct`s with
private fields, constructed only through `dataset_store()`. The default
`featureGated("datasetStore")` error reaches only a conformer that does not override it.

#### `TypedValue` / `Column` / `ColumnType`

The closed value model and column reference (SPEC § 4, I-4).

```swift
public enum TypedValue: Sendable, Hashable {
    case null
    case bool(Bool)
    case int(Int64)
    case bitmap(Int64)              // distinct from int; bitmap-specific storage hints
    case float(Double)
    case text(String)
    case blob(Data)
    case uuid(UUID)
    case timestamp(Date)            // stored as ISO-8601 UTC text (SPEC I-3)
    case json(Data)                 // pre-encoded JSON bytes
    case hlc(HLC)                   // packed UInt64 via HLC.packed
    case fingerprint(Fingerprint256)// 32-byte representation
    case array([TypedValue])        // homogeneous
}
public extension TypedValue { var typeDescription: String { get }; var isNull: Bool { get } }

public struct Column: Sendable, Hashable, Comparable {
    public let table: String
    public let name: String
    public init(table: String, name: String)   // Comparable by (table, name)
}
public enum ColumnType: String, Sendable, Hashable, Codable {
    case uuid, bitmap, text, timestamp, float, int, bool, blob, json, hlc, fingerprint
}
```
**Rust:** `pub enum TypedValue { Null, Bool, Int, Bitmap, Float, Text,
Blob, Uuid, Timestamp, Json, Hlc, Fingerprint, Array }` (case-for-case),
`pub struct Column { table, name }`, `pub enum ColumnType { … }`.

Every case binds on every backend in both ports. On PostgreSQL a
`fingerprint` binds as its 32 wire bytes (BYTEA), an `array` as compact
JSON text, and a `json` value as its text in a JSONB parameter (version byte 1,
then the UTF-8 text), byte-identical across ports (SPEC B-21). A `json` value
whose bytes are not UTF-8 is refused (`backendError` / `BackendError`), never
replaced. A PostgreSQL read returns `null` / `Null` only for SQL NULL; a value
the declared type cannot decode raises `corruptStoredValue` /
`CorruptStoredValue` in both ports (SPEC I-3a).

#### `StoragePredicate` / `OrderClause` / `OrderDirection`

The closed predicate algebra and ordering (SPEC § 4 I-5, § 5 B-6).

```swift
public indirect enum StoragePredicate: Sendable {
    // Logical
    case and([StoragePredicate]), or([StoragePredicate]), not(StoragePredicate)
    case isTrue, isFalse
    // Comparison
    case eq(Column, TypedValue), neq(Column, TypedValue)
    case lt(Column, TypedValue), lte(Column, TypedValue)
    case gt(Column, TypedValue), gte(Column, TypedValue)
    case isNull(Column), isNotNull(Column)
    case isText(Column)                                      // the stored value is text (text, uuid, timestamp columns; SPEC I-5)
    case `in`(Column, [TypedValue])
    case like(Column, String, escape: Unicode.Scalar? = nil)   // one rule on every backend (SPEC B-30)
    // Bitmap (Int64 columns only)
    case bitmaskAll(Column, mask: Int64)                    // (col & mask) == mask
    case bitmaskAny(Column, mask: Int64)                    // (col & mask) != 0
    case bitmaskNone(Column, mask: Int64)                   // (col & mask) == 0
    case bitwiseEq(Column, expected: Int64, mask: Int64)    // (col & mask) == expected
    // Rendering
    case literal(StoragePredicate)    // the wrapped predicate, values written into the SQL, nothing bound (SPEC B-25)
}
public extension StoragePredicate {
    static func all(_ predicates: [StoragePredicate]) -> StoragePredicate  // folds isTrue/isFalse
    static func any(_ predicates: [StoragePredicate]) -> StoragePredicate
    /// The predicate as SQL with every value a literal (throws outside the
    /// index-predicate subset: no in, like, not, isText; integer or text values).
    /// Text is single-quoted with every `'` scalar doubled (SPEC I-21a).
    func literalSQL() throws -> String
    /// `text` with the escape before every `%`, `_` and escape scalar: a
    /// pattern that matches `text` literally (SPEC B-30).
    static func escapeLikeLiteral(_ text: String, escape: Unicode.Scalar) -> String
}

public enum OrderDirection: Sendable { case ascending, descending }
public struct OrderClause: Sendable {
    public let column: Column
    public let direction: OrderDirection
    public init(column: Column, direction: OrderDirection = .ascending)
}
```
**Rust:** `pub enum StoragePredicate { And, Or, Not, IsTrue, IsFalse, Eq,
Neq, Lt, Lte, Gt, Gte, IsNull, IsNotNull, IsText(Column), In,
LikePattern(Column, String, Option<char>), BitmaskAll, BitmaskAny,
BitmaskNone, BitwiseEq, Literal(Box<StoragePredicate>) }` (SPEC B-30) with
`StoragePredicate::literal_sql() -> Result<String, StorageError>`,
`pub fn escape_like_literal(text: &str, escape: char) -> String`, `pub enum OrderDirection`,
`pub struct OrderClause { column, direction }`.

**NULL semantics (SPEC I-5).** Every backend (SQLite, PostgreSQL, InMemory,
the dataset store included), in both ports, evaluates a predicate with SQL
three-valued logic; a column absent from a row is NULL. A comparison (`eq`,
`neq`, `lt`, `lte`, `gt`, `gte`) whose column is NULL, or whose operand is
`.null` / `TypedValue::Null`, is UNKNOWN, so `eq(col, .null)` and
`neq(col, .null)` match no row. An empty `in` list is false; otherwise a NULL
column is UNKNOWN, a NULL member never matches and the other members still
do, and a non-null value that matches no member of a list holding NULL is
UNKNOWN. `like` and the bitmap operators on a NULL column are UNKNOWN. `not`
of UNKNOWN is UNKNOWN; `and` is false if any part is false, else UNKNOWN if
any part is UNKNOWN; `or` is true if any part is true, else UNKNOWN if any
part is UNKNOWN. A row matches (`query`, `count`, `update`, `delete`, dataset
`queryRows`) only when the predicate is true; UNKNOWN matches nothing.

**InMemory numeric comparison (SPEC I-26).** In both ports, scalar predicates
(`eq`, `neq`, `lt`, `lte`, `gt`, `gte`, `in`) compare an `.int` and a `.float`
by exact numeric value, as SQLite does. A scalar NaN on either side makes a
comparison UNKNOWN. For non-empty `in`, a NaN column is UNKNOWN; a NaN member
makes the result UNKNOWN unless another member matches. An empty `in` is false.
Array elements and the upsert conflict search keep their stored-value comparison.
Explicit NULL tests, `like` and bitmask tests do not treat NaN as NULL.

`isNull` / `IsNull` and `isNotNull` / `IsNotNull` are the explicit NULL tests:
true or false, never UNKNOWN, and an absent column counts as NULL. A
comparison never selects a NULL row. To keep the NULL rows beside a comparison,
write the test out: `.or([.neq(col, x), .isNull(col)])` /
`StoragePredicate::Or(vec![Neq(col, x), IsNull(col)])`.

`isText` / `IsText` is the explicit storage-type test (SPEC I-5): true when
the column's stored value is text, false otherwise, never UNKNOWN; a NULL or
absent column is false. It is for the column types SQLite stores as `TEXT`
(text, uuid, timestamp): every backend refuses an undeclared column with
`undeclaredColumn` and a column of another type with
`typeMismatch(expected: .text)`, before the predicate's SQL runs (a catalog
read may come first). A SQLite dataset store keeps only native column types,
so there it accepts a native `TEXT` column and names the native type in the
refusal. A text column's blob cell is false, so `isText` excludes it; a number
written to such a column is stored as text (SQLite's `TEXT` affinity), a
caller error that `isText` does not pin. SQLite renders `typeof(col) = 'text'`,
PostgreSQL renders `col IS NOT NULL` (the column is typed), and InMemory and
the dataset store test that the stored `TypedValue` is `.text`, `.uuid` or
`.timestamp` (Rust `Text`, `Uuid`, `Timestamp`). `literalSQL()` / `literal_sql()` refuses it, because its
SQL differs by backend. Status: not built (ADR 0231).

**InMemory bitmap operands (SPEC B-6).** In both ports, the four bitmap
operators read a non-NULL column value that is not an integer as SQLite's
`CAST(value AS INTEGER)` reads it: a float truncates, and text or a blob reads
its leading integer, else 0, saturating at the Int64 bounds, reading leading
spaces and a sign, and reading no hex. A value SQLite stores as text or a blob
reads through those bytes as that port stored them (a fingerprint's byte order
differs by port today), a bool reads 0 or 1, and an HLC reads as its signed
packed integer. A text `'abc'` cell therefore reads as 0 under `bitmaskNone`,
as it does on SQLite. PostgreSQL types the column, so no such
value reaches it. Status: not built; InMemory still finds such a bit test false
(ADR 0231).

#### Schema declaration: `SchemaDeclaration`, `TableDeclaration`, `ColumnDeclaration`, `IndexDeclaration`

Typed schema structs; no result builder (SPEC § 5; Q1).

```swift
public struct SchemaDeclaration: Sendable {
    /// Non-empty, every UTF-8 byte in `0x21` through `0x7E` (SPEC I-21). Checked at
    /// every registration entry and by `validateTableNames()`.
    public let kitID: String
    public let version: Int
    public let tables: [TableDeclaration]
    /// Declared indices. Each is created `IF NOT EXISTS` after the migration
    /// ladder and the version stamp, on every open and migrate (SPEC I-7).
    public let indices: [IndexDeclaration]
    public let migrations: [Migration]
    public init(kitID: String, version: Int, tables: [TableDeclaration],
                indices: [IndexDeclaration] = [], migrations: [Migration] = [])
}
public struct TableDeclaration: Sendable {
    public let name: String
    public let columns: [ColumnDeclaration]
    public let primaryKey: [String]
    public let uniqueConstraints: [[String]]
    public let generatedColumns: [GeneratedColumn]
    public let appendOnly: Bool                      // rejects UPDATE/DELETE (SPEC B-8)
    public init(name: String, columns: [ColumnDeclaration], primaryKey: [String],
                uniqueConstraints: [[String]] = [], generatedColumns: [GeneratedColumn] = [],
                appendOnly: Bool = false)
}
public struct ColumnDeclaration: Sendable {
    public let name: String
    public let type: ColumnType
    public let nullable: Bool
    public let defaultValue: TypedValue?
    public init(name: String, type: ColumnType, nullable: Bool = false, defaultValue: TypedValue? = nil)
    // Convenience constructors: .uuid(_), .bitmap(_,default:), .text(_), .timestamp(_),
    //   .int(_), .float(_), .bool(_), .blob(_), .json(_), .hlc(_), .fingerprint(_)
}
public struct IndexDeclaration: Sendable {
    public let name: String
    public let table: String
    public let columns: [String]
    public let unique: Bool
    /// Partial index: only rows matching this predicate are indexed. `nil` = every row.
    public let predicate: StoragePredicate?
    /// Key-column collation (SPEC B-25). `nil` = the backend default.
    public let collation: IndexCollation?
    public init(name: String, table: String, columns: [String], unique: Bool = false,
                predicate: StoragePredicate? = nil, collation: IndexCollation? = nil)
    /// The partial index's WHERE body with literal values, or nil (throws on a
    /// predicate an index cannot hold).
    public func predicateSQL() throws -> String?
}
/// Closed set: no free text reaches DDL.
public enum IndexCollation: String, Sendable, Equatable {
    /// PostgreSQL creates each Text key column `COLLATE "C"`; SQLite DDL is
    /// unchanged (BINARY); InMemory ignores it.
    case byteOrder
}
```
**Rust:** mirrored structs `SchemaDeclaration`, `TableDeclaration`,
`ColumnDeclaration`, `IndexDeclaration` in `schema.rs`; Rust
`IndexDeclaration` carries `predicate: Option<StoragePredicate>`, set with
`with_predicate(_)`, and `predicate_sql() -> Result<Option<String>, StorageError>`.
It also carries `collation: Option<IndexCollation>`, `None` from
`IndexDeclaration::new`, set with `with_collation(IndexCollation::ByteOrder)`;
`pub enum IndexCollation { ByteOrder }` derives `Debug, Clone, Copy, PartialEq, Eq`.
A collated index's layout signature line gains ` collation=byteOrder` after
`unique=N` and before any ` where=`; an uncollated line is unchanged.

The ladder end (SPEC I-7). True when the declaration has no migrations or its
highest `toVersion` equals `version`. No runner checks it at open; each kit's
test asserts it for every declaration the kit ships.

```swift
extension SchemaDeclaration {
    public var ladderEndsAtDeclaredVersion: Bool { get }
}
```
**Rust:** `impl SchemaDeclaration { pub fn ladder_ends_at_declared_version(&self) -> bool }`.

Name check (SPEC I-21, R-85). Every registration entry runs it before any
SQL, so a name outside the identifier charset is refused before anything is
created. It walks the declaration in order: each `tables[i]` name and each of
its column names, then each `indices[i]` name, its table and the columns it
lists, then each migration's operations in array order, taking the names each
operation carries. It stops at the first name that fails, and that name is the
error payload.

```swift
extension SchemaDeclaration {
    /// Throws `StorageError.invalidIdentifier(name:)` for the first declared table,
    /// column or index name outside `[A-Za-z_][A-Za-z0-9_]*`. Runs no SQL and
    /// mutates nothing.
    public func validateTableNames() throws
}
```
**Rust:** `impl SchemaDeclaration { pub fn validate_table_names(&self) -> StorageResult<()> }`,
returning `StorageError::InvalidIdentifier { name }` for the same first failing name.

Each migration operation is checked by the names it carries: `createTable` (its
`TableDeclaration`: the table name and every column name), `dropTable` and
`rebuildTable` (the table name), `addColumn` (the table and the new column's
name), `dropColumn` (the table and the column name), `renameColumn` (the table,
the old name and the new name), `addIndex` (its `IndexDeclaration`, checked as an
entry of `indices`) and `dropIndex` (the index name, which carries no table).
`custom` carries raw SQL the declaring kit owns, so it has no name to read and is
not checked.

Kit ID check (SPEC I-21). After the walk, `validateTableNames()` also checks the
declaration's `kitID`, and throws `StorageError.constraintViolation` when it is not
valid. A valid kit ID is non-empty, and every UTF-8 byte is in `0x21` through `0x7E`
inclusive. Nothing is trimmed or normalized, so a space, a control character, a
non-ASCII scalar or a canonically equivalent non-ASCII spelling is refused. Kit IDs
are not SQL identifiers, so punctuation, including `!` and `~`, is valid. The rule
is held by a helper that is package-internal in Swift and crate-internal in Rust; it
is not public API. Rust `validate_table_names` returns `StorageError::ConstraintViolation`
for the same input.

#### `GeneratedColumn` / `GeneratedExpression`

Computed columns over a structured integer expression algebra
(SPEC § 5, B-7).

```swift
public struct GeneratedColumn: Sendable, Equatable {
    public let name: String
    public let type: ColumnType                  // typically .int / .bitmap / .bool
    public let expression: GeneratedExpression
    public init(name: String, type: ColumnType, expression: GeneratedExpression)
}
public indirect enum GeneratedExpression: Sendable, Equatable {
    case column(String), literal(Int64)
    case bitAnd(GeneratedExpression, GeneratedExpression)
    case bitOr(GeneratedExpression, GeneratedExpression)
    case bitXor(GeneratedExpression, GeneratedExpression)
    case shiftRight(GeneratedExpression, UInt8)
    case shiftLeft(GeneratedExpression, UInt8)
    case equal(GeneratedExpression, GeneratedExpression)      // 1 / 0
    case notEqual(GeneratedExpression, GeneratedExpression)   // 1 / 0
    public func renderSQL() -> String                          // shared SQLite/PostgreSQL DDL
    public func evaluate(_ row: [String: TypedValue]) -> Int64 // InMemory path
}
```
**Rust:** `pub struct GeneratedColumn { name, type, expression }`,
`pub enum GeneratedExpression { … }` in `generated_column.rs`.

#### `EstateConfiguration` / `BackendConfiguration`

One configuration value per estate selects the backend and the novel-token
tagger choice (SPEC § 4 I-9, I-20; Q6).

```swift
/// Estate-creation-time selection of the novel-token tagger (SPEC I-20).
/// Fixed at creation; change-after-creation is v1.1.
public enum NovelTokenTaggerChoice: Sendable, Hashable, Codable {
    case hmm        // Deterministic HMM/Viterbi — default and cross-port baseline.
    case nlTagger   // Apple NLTagger — Apple-only advanced opt-in.
                    // NOT federatable with hmm estates (federation enforcement v1.1).
    static let `default`: NovelTokenTaggerChoice  // .hmm
}

public struct EstateConfiguration: Sendable {
    public let estateID: UUID                             // not read by the PostgreSQL backend (SPEC I-9a)
    public let backend: BackendConfiguration
    public let encryptionConfig: EstateEncryptionConfig   // defaults .plaintext (SPEC B-12)
    public let cacheConfig: EstateCacheConfig             // defaults .disabled (SPEC I-11)
    public let novelTokenTagger: NovelTokenTaggerChoice   // defaults .hmm (SPEC I-20)
    public let residencyHint: ResidencyHint               // defaults .ramResident (SPEC I-22)
    public let sqliteCacheSize: Int?                      // defaults nil: no PRAGMA cache_size (SQLite only)
    public let sqliteTempStore: SQLiteTempStore           // defaults .sqliteDefault: no PRAGMA temp_store (SQLite only)
    public let sqliteSynchronous: SQLiteSynchronous       // defaults .normal: PRAGMA synchronous = 1 (SQLite only)
    public init(estateID: UUID, backend: BackendConfiguration,
                encryptionConfig: EstateEncryptionConfig = .plaintext,
                cacheConfig: EstateCacheConfig = .disabled,
                novelTokenTagger: NovelTokenTaggerChoice = .hmm,
                residencyHint: ResidencyHint = .ramResident,
                sqliteCacheSize: Int? = nil,
                sqliteTempStore: SQLiteTempStore = .sqliteDefault,
                sqliteSynchronous: SQLiteSynchronous = .normal)
}
/// Where SQLite places an estate connection's temporary tables and indices.
public enum SQLiteTempStore: Sendable, Equatable {
    case sqliteDefault   // issues no PRAGMA temp_store
    case memory          // issues PRAGMA temp_store = MEMORY
}
/// The `PRAGMA synchronous` level every SQLite connection of the estate runs at.
public enum SQLiteSynchronous: Sendable, Equatable {
    case normal   // PRAGMA synchronous = 1 (the default)
    case full     // PRAGMA synchronous = 2; on Apple platforms also PRAGMA fullfsync = ON
}
public enum BackendConfiguration: Sendable {
    case sqlite(url: URL, busyTimeout: TimeInterval = 5.0)
    case postgresql(connectionString: String, poolSize: Int = 10,   // the connection string names the estate
                    connectionTimeout: TimeInterval = 5.0, idleTimeout: TimeInterval = 300.0)
    case inMemory
}
```
**Estate identity on PostgreSQL (SPEC I-9a).** `estateID` / `estate_id` stays on
`EstateConfiguration` in both ports: the SQLite and InMemory backends and the
callers above PersistenceKit use it. The PostgreSQL backend does not read it. On
PostgreSQL one database is one estate: the connection string names it, its
tables live in the fixed schema `moot`, and every open of the same database
reaches the same data whatever estate ID is passed. The connection string is a
`postgres://` or `postgresql://` URL whose user name and password are
percent-decoded (a password holding `@`, `:` or `/` is written percent-encoded);
a string the parser refuses throws `StorageError.invalidConfiguration(reason:)` /
`StorageError::InvalidConfiguration { reason }` at open, the reason
`invalid connection string: <reason>`, never the string (SPEC I-9a).
**Rust:** `pub struct EstateConfiguration { estate_id, backend, encryption_config, cache_config, novel_token_tagger, residency_hint, install_key_backup, sqlite_cache_size, sqlite_temp_store, sqlite_synchronous }`
The Rust version carries the nine Swift fields field-for-field, plus the Rust-only
`install_key_backup: Option<InstallKeyBackup>`: where a keyed SQLite open has
`load_install_key` keep the install key's backup record, `None` meaning
`InstallKeyBackup::platform_default()` (resolved only when a key is loaded).
`pub fn with_install_key_backup(self, backup: InstallKeyBackup) -> Self` sets it;
a test or harness passes a folder in its scratch directory (SPEC B-12, ruling
R-40). Swift keys from the Keychain and has no twin. `queue_sibling` forwards it.
`EstateConfiguration::new(estate_id, backend)` defaults all optional fields to plaintext /
disabled / Hmm / RamResident / `None` / `None` / `SqliteDefault` / `Normal`, so existing call sites are unchanged.

`sqliteCacheSize` / `sqlite_cache_size: Option<i64>` and `sqliteTempStore` /
`sqlite_temp_store: SqliteTempStore` tune each SQLite connection the estate
opens; the PostgreSQL and InMemory backends ignore them. A set cache size is
issued as `PRAGMA cache_size = <n>` with the value verbatim (positive = pages,
negative = KiB); `memory` / `Memory` issues `PRAGMA temp_store = MEMORY`. Unset
(nil / `None`, `sqliteDefault` / `SqliteDefault`) issues neither PRAGMA, the
behaviour before these fields. They run after the other setup PRAGMAs on every
connection that runs setup (the ordinary open, either activation, Swift's reopen after
maintenance and after the geometry swap, and the shard connection); an admitted
storage runs neither before activation. Rust sets them with
`pub fn with_sqlite_cache_size(self, pages_or_kib: i64) -> Self` and
`pub fn with_sqlite_temp_store(self, temp_store: SqliteTempStore) -> Self`;
`new` and `new_with_tagger` default them to `None` and `SqliteDefault`. Swift's
`replacingEncryption` and both ports' `queueSibling` / `queue_sibling` carry
both fields.

`sqliteSynchronous` / `sqlite_synchronous: SqliteSynchronous` sets the level of
`PRAGMA synchronous` on each SQLite connection the estate opens: `normal` /
`Normal` (the default) is 1 and `full` / `Full` is 2. On Apple platforms (Swift,
and Rust built for an Apple target) `full` also issues `PRAGMA fullfsync = ON`
and reads it back as 1. The PostgreSQL and InMemory backends ignore it. It is
set wherever the setup PRAGMAs run (the ordinary open, either activation, Swift's
reopen after maintenance and after the geometry swap, and the shard
connection), and each PRAGMA is read back. Rust sets it with
`pub fn with_sqlite_synchronous(self, level: SqliteSynchronous) -> Self` and
reads it with `pub fn sqlite_synchronous(&self) -> SqliteSynchronous`; `new` and
`new_with_tagger` default it to `Normal`. Swift's `replacingEncryption` and both
ports' `queueSibling` / `queue_sibling` carry it. A relaxed bulk-write bracket
saves and restores the level it finds, so it restores `full` as it restores
`normal`.

**SQLite open checks (both ports).** Each check below fails the open with
`backendError` / `BackendError`, the text shown; none is discarded.
- The busy timeout is set at the ordinary opens, the admission open, the shard
  create and, in Swift, both activations and the reopens. A failure has the text
  `sqlite open: busy timeout: <SQLite's error>`.
- After `PRAGMA journal_mode = WAL` the open reads the mode it returned. Any mode
  other than `wal` has the text `sqlite open: journal_mode is <mode>, not wal`.
  An in-memory database answers `memory` and is accepted.
- After the synchronous level is set, `PRAGMA synchronous` is read back. An
  answer other than the configured level (1 for normal, 2 for full) has the text
  `sqlite open: synchronous is <got>, not <want>`. On Apple platforms with `full`,
  `fullfsync` is read back the same way: `sqlite open: fullfsync is <got>, not 1`.
Neither port carries a resident-memory cap: there is no per-estate cap, only the
one `ResidentMemoryLedger` cap (SPEC I-22a).

**Swift:** `public func replacingEncryption(_ encryption: EstateEncryptionConfig) -> EstateConfiguration`
returns the configuration with its encryption replaced, every other field kept;
`SQLiteStorage` reports the plaintext configuration it opened a pending estate with.
`EstateConfiguration::new_with_tagger(estate_id, backend, choice)` accepts an explicit
`NovelTokenTaggerChoice`; returns `StorageError::InvalidConfiguration` when `NlTagger`
is requested on Rust (no NaturalLanguage framework, fail-closed, SPEC I-20).
`pub enum BackendConfiguration { Sqlite{…}, Postgresql{…}, InMemory }`.
`pub enum SqliteTempStore { #[default] SqliteDefault, Memory }` (`storage/sqlite_temp_store.rs`,
re-exported at the crate root) derives `Debug, Clone, Copy, PartialEq, Eq, Default`; it is the
Swift `SQLiteTempStore` twin, case for case.
`pub enum NovelTokenTaggerChoice { Hmm, NlTagger }`: `NlTagger` exists for schema parity
with the Swift port; active construction via `new_with_tagger` is rejected on Rust.

#### `ResidentMemoryLedger` (SPEC I-22a)

One process-wide ledger of resident index memory with one shared cap. Stores
that charge `shared` before they hold an index in heap together hold at most the
cap. No PersistenceKit type charges it. SynapseKit's `VectorStore` charges it for each per-model float index, and CorpusKit's `InvertedIndexStore` once per store under the key `bm25` for its resident BM25 index, each before holding the index in heap. Owners and keys compare by UTF-8 bytes.

**Swift** (`Sources/PersistenceKit/ResidentMemoryLedger.swift`):

```swift
public final class ResidentMemoryLedger: Sendable {
    public static let shared: ResidentMemoryLedger   // .systemFraction(0.25) of ProcessInfo.physicalMemory
    public init(budget: ResidentIndexBudget, physicalMemoryBytes: UInt64)   // 0 = undetectable
    public func configure(budget: ResidentIndexBudget, physicalMemoryBytes: UInt64)
    public var ceilingBytes: Int? { get }          // nil = no cap
    public var reservedBytes: Int { get }          // saturates at Int.max
    public var refusalCount: Int { get }
    public func reservedBytes(owner: String) -> Int
    public func reserve(owner: String, key: String, bytes: Int) -> Bool   // negative bytes charge 0
    public func release(owner: String, key: String)
    public func releaseAll(owner: String)
}
```

**Rust** (`rust/src/resident_memory_ledger.rs`, re-exported as
`persistence_kit::ResidentMemoryLedger`):

```rust
pub struct ResidentMemoryLedger { /* Mutex<state> */ }
impl ResidentMemoryLedger {
    pub fn shared() -> &'static ResidentMemoryLedger;   // ResidentIndexBudget::default() of physical_memory_bytes()
    pub fn new(budget: ResidentIndexBudget, physical_memory_bytes: Option<u64>) -> Self;
    pub fn configure(&self, budget: ResidentIndexBudget, physical_memory_bytes: Option<u64>);
    pub fn ceiling_bytes(&self) -> Option<u64>;
    pub fn reserved_bytes(&self) -> u64;               // saturates at u64::MAX
    pub fn refusal_count(&self) -> u64;
    pub fn reserved_bytes_for(&self, owner: &str) -> u64;
    pub fn reserve(&self, owner: &str, key: &str, bytes: u64) -> bool;
    pub fn release(&self, owner: &str, key: &str);
    pub fn release_all(&self, owner: &str);
}
```

`reserve` admits when no cap applies or the other charges plus `bytes` are at
most the cap (an overflowing total exceeds any cap), replacing any charge
already held under `(owner, key)`; a refusal
changes nothing and increments `refusalCount` / `refusal_count`. Name idiom:
Swift `reservedBytes(owner:)` is Rust `reserved_bytes_for`.

#### Backend entry points: `InMemoryStorage`, `SQLiteStorage`, `PostgreSQLStorage`

The three `Storage` conformers consumers instantiate (SPEC § 3).

```swift
public final class InMemoryStorage: Storage, Sendable {
    public init(configuration: EstateConfiguration)
}
public final class SQLiteStorage: Storage, Sendable {
    public init(configuration: EstateConfiguration) throws   // raw SQLite, WAL; a FullDatabase key that is not 32 bytes throws invalidConfiguration before any file is created (SPEC B-12, "The key form"), and an absent or zero-length estate path beside its `.pre-encryption` aside throws `backendError` carrying the R-93 guard text, and nothing is written (SPEC R-93, R-123); a keyed open runs the cipher check after its key and throws `backendError` carrying EstateEncryption's text (naming the schema when `PRAGMA main.cipher_status` is not `1`, or the cipher-status step when the query fails), before any write (SPEC B-12, "The cipher check")
}
public final class PostgreSQLStorage: Storage, Sendable {
    public init(configuration: EstateConfiguration)          // pooled; observer = PostgreSQL observer registry (SPEC B-11)
    /// The fixed schema that holds the estate's tables: "moot" (SPEC I-9a).
    public static let estateSchemaName: String               // "moot"
    /// The archive schema the archive helper moves `pk_<...>` relations into:
    /// "moot_archive". Created only by the PostgreSQL storage layout upgrade
    /// (§ Admitted schema entry), and only when a relation lives in a schema the
    /// estate-ID predicate matches; open, migrate and the row paths never read it.
    public static let archiveSchemaName: String              // "moot_archive"
    /// The manifest table in `moot_archive` that records each relation moved.
    public static let archiveManifestTableName: String       // "_moot_archive_manifest"
}
```
**Rust:** `pub struct InMemoryStorage` with
`new(configuration: EstateConfiguration)` and
`with_estate(estate_id: Uuid)`; `pub struct SqliteStorage` and
`pub struct PostgresStorage`, each with
`new(config: EstateConfiguration) -> StorageResult<Self>` (SQLite = the
SQLCipher build of § 1; Postgres = sync `postgres` crate, one database per
estate). `postgres.rs` declares `pub const ESTATE_SCHEMA_NAME: &str = "moot";`
and `pub const ARCHIVE_SCHEMA_NAME: &str = "moot_archive";`, both re-exported
from the crate root beside `PostgresStorage`, as is
`pub const ARCHIVE_MANIFEST_TABLE_NAME: &str = "_moot_archive_manifest";`.
The archive of `pk_<...>` relations and the PostgreSQL audit-layout ladder
(ruling R-35, SPEC B-10: kit `persistence-kit-audit`, version 1, no tables, one
hop 0 -> 1 whose only operation is `SchemaOperation::Custom` with PostgreSQL SQL
and no SQLite SQL) are internal to the schema-migrations target; the admitted
`upgradeStorageLayout(of:admission:)` / `upgrade_storage_layout` (§ Admitted
schema entry) runs both and returns each moved relation as an `ArchivedRelation`.
On an already converted table the ladder records version 1 if needed.

**PostgreSQL audit layout (both ports, SPEC B-10, ruling R-35).** Both
backends create and read `_storagekit_audit` in the one layout the SPEC
B-10 table names (uppercase UUID TEXT ids, packed `hlc` plus the split HLC
columns, the `before_adjective` / `after_lattice_qid` names, PK (`event_id`,
`hlc`), both chronological indexes) and iterate on the split columns. The
storage layout refusal comes first. If that check passes but the audit table
is packed (`hlc_packed`), ordinary kit `open(schema:)` / `migrate` throw
`StorageError.backendUnavailable(reason:)`
/ return `StorageError::BackendUnavailable { reason }`, the reason naming
`mootx01 upgrade`, and leave the table unchanged (the check runs before
any audit DDL); an audit-log call without a successful open fails with a
backend error instead. Against a packed table the gate lets through a schema
only when its kit ID is `persistence-kit-audit`, which the audit-layout ladder
declares. The admitted `upgradeStorageLayout(of:admission:)` /
`upgrade_storage_layout(storage, admission)` (§ Admitted schema entry) runs it
before kit migrations. Its hop SQL is byte-identical in both ports.
Each port's test reads the shared fixture
`packages/kits/PersistenceKit/Tests/Conformance/postgres_audit_layout_conversion.sql`,
drops one trailing `\n` from it if present, and compares the hop's SQL to the
rest exactly. A schema with any other kit ID is refused as before. The
cross-port test is
`packages/kits/PersistenceKit/scripts/pg-audit-cross-port.sh` (needs `make
pg-up`): Rust `cross_port_audit_step` and Swift `crossPortAuditStep` take
turns on one database, each reading what the other wrote and appending.

**PostgreSQL schema (both ports, SPEC I-9a).** The connection string names the
estate's database. The pool creates the schema `moot` on its first
connection, before any connection is handed out, if it is absent (checking
`pg_namespace` first and tolerating a concurrent creator, SQLSTATE 23505 or
42P06); `open(schema:)` / `apply_schema` does not create it. Every pooled
connection pins `search_path` to `"moot", public`. `open(schema:)` (Swift) /
`apply_schema` (Rust) creates the tables, runs the ladder (hops and the version
stamp), then creates the declared indices, all under a database-scoped session
advisory lock whose key, `0x6D6F6F746F70656E` (ASCII "mootopen"), is shared by
both ports (Swift `PostgreSQLBackend.estateOpenLockKey`, Rust
`ESTATE_OPEN_LOCK_KEY`, both internal), so concurrent opens of one database from
either port serialise.
`pk_<...>` schemas left by earlier versions are not read, adopted or deleted by
open or migrate; `mootx01 upgrade` moves them into `moot_archive` in the same
database through the admitted PostgreSQL storage layout upgrade (§ Admitted
schema entry), which deletes nothing and records each move in `_moot_archive_manifest`
(SPEC I-9a, "Debris").

**Further public surface of the SQLite backend.** Beyond the `Storage`
conformance (shard write and merge: SPEC B-29):

```swift
extension SQLiteStorage {
    /// Merge a shard database into this estate in one pass: ATTACH the shard
    /// keyed with this estate's own full-database key, run `copySQL` (statements
    /// that read `shard.<table>`) in one transaction, commit, DETACH. Goes
    /// through the foreign-write gate; refused with `backendError` inside the
    /// caller's own transaction, before the connection is touched (it opens its
    /// own BEGIN IMMEDIATE, and a shard attached inside an open transaction
    /// cannot be detached until it ends). A key not in the raw-key form is
    /// refused with `invalidConfiguration`, never attached as plaintext
    /// (SPEC B-12, "The key form"). A keyed attach then runs the cipher check on
    /// `shard`, and a refused check detaches the shard and throws `backendError`
    /// (SPEC B-12, "The cipher check"). An absent or zero-length `url` beside its
    /// `<url>.pre-encryption` aside is refused with `backendError` carrying the
    /// R-93 guard text, before the ATTACH, and nothing is written (SPEC R-93, R-123).
    /// On every path, success and failure, the merge evicts every present entry of
    /// the storage's own row-store cache (SPEC B-13, B-14). It emits no TableChange,
    /// so other observers are not notified.
    public func mergeShard(url: URL, copySQL: [String]) async throws
    /// StorageMaintenance override (§ 12). A SQLite-initialisation refusal
    /// during the geometry open propagates as `sqliteInitializeFailed(rc:)`
    /// without wrapping (SPEC B-12, R-272).
    public func normalizeGeometry() async throws -> GeometryNormalizationReport
}
```

**Admitted schema entry (both ports; SPEC I-7, B-10; ADR 0213, 0215).** The
schema-migrations target, Swift module `PersistenceKitSchemaMigrations` and Rust
crate `persistence_kit_schema_migrations` (`packages/kits/PersistenceKit/rust/schema-migrations/`),
holds every way to change a store's schema or layout: the ladder runner, the
storage layout upgrade and the audit chronology repair. The library itself does
not link it. Each entry point takes an optional admission and refuses a missing
one before any storage call, changing nothing.

```swift
// PersistenceKitSchemaMigrations
/// A stateless token admitting a schema upgrade. No public initializer.
public struct SchemaUpgradeAdmission: Sendable, Equatable {}
/// The one way to obtain an admission (`mootx01 upgrade`, or an SDK install step).
public func mintSchemaUpgradeAdmission() -> SchemaUpgradeAdmission
/// Thrown by every entry point given a nil admission, before any storage call.
public struct SchemaUpgradeNotAdmitted: Error, Sendable, Equatable, CustomStringConvertible {
    public init()
    // description: "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade"
}
/// The one admission check: returns the admission, or throws `SchemaUpgradeNotAdmitted`
/// for nil. Every entry point here calls it, and so does every kit's own upgrade
/// routine before its first storage call; no kit keeps a copy (ADR 0283).
public func requireSchemaUpgradeAdmission(_ admission: SchemaUpgradeAdmission?) throws -> SchemaUpgradeAdmission

/// Run `schema`'s ladder on the backend behind `storage` (SQLite, PostgreSQL or
/// InMemory), reached through `storage.schemaLadderBase()`. A nil admission throws
/// `SchemaUpgradeNotAdmitted`; a storage with no base throws
/// `StorageError.featureGated(feature: "migrateSchema")`. Neither changes anything,
/// and the entry never falls back to `migrate(to:)`.
public func migrateSchema(
    of storage: any Storage, to schema: SchemaDeclaration, admission: SchemaUpgradeAdmission?
) async throws

/// Bring an admitted store to the current storage layout (`persistence-kit-layout`).
/// A store already current returns `fromVersion == toVersion == StorageLayoutLedger.version`
/// and no archived relations, with no write. PostgreSQL also runs the audit
/// conversion and archives `pk_<...>` relations into `moot_archive`.
/// One entry over the Storage interface: it runs on the schema-ladder base beneath any
/// wrappers. A SQLite or PostgreSQL base below the current layout hops; an InMemory base
/// and a current store return the current report; no base, or another base, throws
/// featureGated("migrateSchema").
public func upgradeStorageLayout(
    of storage: any Storage, admission: SchemaUpgradeAdmission?
) async throws -> StorageLayoutUpgradeReport

/// The layout transition and any relations archived during it.
public struct StorageLayoutUpgradeReport: Sendable, Equatable {
    public let fromVersion: Int                     // layout version at entry
    public let toVersion: Int                       // layout version after the upgrade
    public let archivedRelations: [ArchivedRelation] // in source order; empty on SQLite
}
/// One relation the PostgreSQL layout upgrade moved into `moot_archive`.
public struct ArchivedRelation: Sendable, Hashable {
    public let sourceSchema: String   // e.g. "pk_0123...", the schema it came from
    public let sourceName: String     // its name there
    public let archivedName: String   // its name in moot_archive
    public init(sourceSchema: String, sourceName: String, archivedName: String)
}

/// Explicit SQLite upgrade (SPEC B-10, "Audit chronology repair"). A nil
/// admission throws `SchemaUpgradeNotAdmitted` first. `now` is required, with no
/// default. The repair reads no clock; the S-271 stamp for each
/// sentinel `applied_at` is `now`'s canonical UTC text, and existing nonzero
/// instants are converted from their stored values. Restore audit rows
/// with any NULL split component, or an all-zero split against non-zero `hlc`;
/// restore every row's whole split tuple when a split column is missing;
/// rebuild the chronological indices whose entries are stale, and bring an
/// older audit layout current: add `reason` and any missing split column,
/// normalize migration timestamps and drop the packed-`hlc` indices.
/// Outside a caller transaction it runs in its own BEGIN IMMEDIATE transaction
/// and commits it. Inside a caller-owned transaction it runs as a savepoint it
/// releases and never commits the caller's transaction. A body failure rolls
/// back only its own level if the enclosing transaction remains open and
/// ROLLBACK TO SAVEPOINT succeeds. SPEC B-2c and failed-rollback poisoning
/// still apply: a whole-transaction rollback also discards earlier outer writes.
/// Ordinary open never calls it. A store whose layout is already current, or a healthy or repeated
/// call, returns zero rows and no rebuilt indices, with no DML, DDL or file
/// write. Refusals before any mutation: `invalidConfiguration` when `now`
/// formats to the epoch sentinel `1970-01-01T00:00:00.000Z`, on every call;
/// `corruptStoredValue` naming
/// `_storagekit_audit` and `hlc` for any packed `hlc` whose type is not
/// integer, NULL included; `invalidQuery` for a missing audit table (a view of
/// that name is refused) or a missing `event_id`, `hlc` or `row_id` column.
public func repairAuditChronology(
    of storage: SQLiteStorage, admission: SchemaUpgradeAdmission?, now: Date
) async throws -> AuditChronologyRepairReport

/// The outcome of `repairAuditChronology(of:admission:now:)`. `rowsRepaired` is the exact number
/// of `_storagekit_audit` rows restored. `rebuiltIndexes` lists only the
/// chronological indices actually rebuilt, in the order
/// `_storagekit_audit_chrono`, then `_storagekit_audit_row_chrono`. The
/// older-schema changes the repair also makes are not counted.
public struct AuditChronologyRepairReport: Sendable, Equatable {
    public let rowsRepaired: Int64
    public let rebuiltIndexes: [String]
}
```

**Audit chronology repair, lifecycle.** The repair is an explicit upgrade
operation for `mootx01 upgrade`. The owning upgrade integration must call it
before the estate's first schema open; that caller reordering is not delivered
in this version. Open never runs it. Run it on
a short-lived `SQLiteStorage` instance and release that instance before calling
`normalizeGeometry()` on the same file, so normalization never runs while the
repair instance is still open. Called outside a transaction, the repair commits
its own transaction; called inside a caller's transaction, it nests as a savepoint
and leaves the commit or rollback to that caller (SPEC B-10). The repair's own errors are the structured
`StorageError` cases named in SPEC B-10; a SQL engine failure, including an
abort trigger, is `backendError(underlying:)`.

Both ports take `now` as a required argument with no default and no overload
without it (Swift `now: Date`, Rust `now_ms: i64`). In either port, the first
repair transaction replaces INTEGER 0 and the TEXT
`1970-01-01T00:00:00.000Z` in `_storagekit_migrations.applied_at` with one
timestamp: the supplied `now`, formatted as UTC TEXT with three fractional digits
by the canonical formatter. The repair reads no clock. Other INTEGER
epoch-millisecond values use the ordinary-open conversion,
including floored division for negative values; non-sentinel TEXT is untouched.
An absent ledger stays absent. A `now` that formats to the epoch sentinel is
refused as `invalidConfiguration` before any mutation (SPEC B-10). A second repair,
with any valid `now`, issues no UPDATE and writes no file bytes (SPEC B-10, S-271).

Rust:

```rust
// persistence_kit_schema_migrations
/// A stateless token admitting a schema upgrade. No public constructor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaUpgradeAdmission { /* sealed */ }
/// The one way to obtain an admission.
pub fn mint_schema_upgrade_admission() -> SchemaUpgradeAdmission;
/// Returned by every entry point given `None`, before any storage call.
pub struct SchemaUpgradeNotAdmitted;
/// The Swift `requireSchemaUpgradeAdmission(_:)` twin: the one admission check,
/// called by every entry point here and by every kit's upgrade routine (ADR 0283).
pub fn require_schema_upgrade_admission(
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted>;
/// A refused admission or a storage failure during the upgrade.
#[derive(Debug, PartialEq)]
pub enum SchemaMigrationError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(StorageError),
}

/// The Swift `migrateSchema(of:to:admission:)` twin. A storage with no base is
/// `SchemaMigrationError::Storage(StorageError::FeatureGated { feature: "migrateSchema" })`.
pub fn migrate_schema(
    storage: &dyn Storage,
    schema: &SchemaDeclaration,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<(), SchemaMigrationError>;

/// The Swift `upgradeStorageLayout(of:admission:)` twin: one entry over `dyn Storage`,
/// run on the schema-ladder base, with the same per-base answers.
pub fn upgrade_storage_layout(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<StorageLayoutUpgradeReport, SchemaMigrationError>;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageLayoutUpgradeReport {
    pub from_version: i32,
    pub to_version: i32,
    pub archived_relations: Vec<ArchivedRelation>,
}
/// One relation the PostgreSQL layout upgrade moved (`Debug, Clone, PartialEq, Eq, Hash`).
pub struct ArchivedRelation { pub source_schema: String, pub source_name: String, pub archived_name: String }

/// The outcome of `repair_audit_chronology`. `rows_repaired` is the exact number
/// of rows restored; `rebuilt_indexes` lists only the indices actually rebuilt,
/// in the order `_storagekit_audit_chrono`, then `_storagekit_audit_row_chrono`.
/// The older-schema changes the repair also makes are not counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditChronologyRepairReport {
    pub rows_repaired: i64,
    pub rebuilt_indexes: Vec<String>,
}

/// Explicit upgrade; the Swift `repairAuditChronology(of:admission:now:)` twin (SPEC B-10).
/// `now_ms` is required: signed Unix epoch milliseconds, the stamp for each
/// sentinel `applied_at`. It is formatted by the existing `timestamp::format_iso8601`
/// (UTC, three fractional digits, years clamped to 0001 through 9999). The repair
/// reads no clock. Refusals, the transaction contract and the rollback of the
/// repair's own level follow the Swift function. Low-level diagnostics of a failed
/// rollback are not promised identical across the two ports.
pub fn repair_audit_chronology(
    storage: &SqliteStorage,
    admission: Option<&SchemaUpgradeAdmission>,
    now_ms: i64,
) -> Result<AuditChronologyRepairReport, SchemaMigrationError>;
```

Every item above is public in the schema-migrations target and nowhere else:
the library exposes none of them, and the `Storage` protocol carries only the
opaque `schemaLadderBase()` / `schema_ladder_base()` handle the entry uses.

**Admission open (SQLite only, both ports; SPEC B-35, S-228, S-229).** Concrete members of the SQLite backend, not `Storage` protocol
members: PostgreSQL and InMemory have neither. The ordinary constructors keep
their open steps and order, with three changes: they use the busy-timeout
conversion of SPEC B-35 (`admit` step 4), Swift's also sets the busy timeout
through the C API right after the open, and for an existing regular file they
open the connection before classifying the file through it. No `StorageError` case is added.

```swift
/// The state of an existing estate file as the admission open found it.
public enum SQLiteEstateFileState: Sendable, Equatable, Hashable {
    case empty                                    // a zero-length file: page count 0 under the shared lock
    case plaintext(journal: SQLiteJournalFormat)  // the "SQLite format 3\0" magic; header bytes 18-19
    case ciphertext                               // no magic; page 1 read with the configured key
}
/// The journal format of a plaintext estate file, from header bytes 18-19.
public enum SQLiteJournalFormat: Sendable, Equatable, Hashable {
    case rollback   // bytes 18-19 == 1
    case wal        // bytes 18-19 == 2
}

extension SQLiteStorage {
    /// Opens an EXISTING estate file for admission. Returns nil when nothing is
    /// at the path. It never creates the estate file, its parent directory or a
    /// key; on an absent path it creates nothing. It never changes the journal
    /// mode or checkpoints on close. The main file and any existing `-wal` stay
    /// byte-identical; SQLite's read of a WAL estate may leave an empty `-wal`
    /// and a `-shm`. A hot `-journal` is rolled back as crash recovery
    /// (SPEC B-35, S-228 Q1). Reads work. While still admitted, these
    /// throw `backendError`: row, blob, audit and dataset writes, `open(schema:)`,
    /// `migrate`, `renameSchemaKit`, the schema-migrations entry points run on it,
    /// `mergeShard`, `withBulkWrites` (with or without options), `withDeferredCheckpoints`, `checkpointWAL(mode:)`,
    /// `withIndicesDropped`, `performMaintenance` and `normalizeGeometry()`. Every write, including
    /// no-op writes, is explicitly phase-checked. Transactions are refused before
    /// the callback until `activate()` or `activateFrozen()`; after the latter
    /// they run read-only. The admission error is `backendError` "admitted storage is not
    /// activated; call activate() before <operation>".
    /// Uses only the configured key. Another backend, an empty path, `":memory:"`
    /// or a path whose final component is `:memory:` throws
    /// `invalidConfiguration`. The estate file is the configuration URL's
    /// `path`, which the guards, the `lstat` and the open all use; the open does
    /// not enable URI filenames, so SQLite reads that path as a file name. The
    /// key-form, symlink, R-55 and R-93 refusals are
    /// those of `init(configuration:)`; a file that vanished between the `lstat`
    /// and the open (`SQLITE_CANTOPEN`, errno `ENOENT`) returns nil; any other
    /// failed open, such as an existing file of mode 000, throws `backendError`
    /// ("sqlite open: ..."); a file whose state changes twice during admission
    /// throws `backendError` ("estate at <path> changed during admission").
    /// The file is classified for the key through the connection's own file
    /// handle (`lstat` records, length, first 16 bytes), never through a second
    /// descriptor, and again under a shared lock on that connection (SPEC B-35,
    /// the lock rule). A zero-length file with one link and an absent or empty
    /// `-wal` is `empty`, whatever `-journal` lies beside it (EstateEncryption's
    /// Empty identity also requires the `-journal` absent or empty; SPEC B-35
    /// step 5). A zero-length main file beside a `-wal` that is anything other
    /// than absent or a zero-length regular file with one link (non-zero
    /// length, a symbolic link, a second hard link, another file type) is not
    /// empty: it throws `backendUnavailable` with the reason "estate at <path>
    /// has a zero-length main file beside a -wal that is not empty: the -wal
    /// can hold committed transactions the main file lacks, and SQLite deletes
    /// the -wal of a zero-page database on its first read. The admission open
    /// does not open it; nothing was changed." (the Rust text is the same),
    /// decided by `lstat` before the open and again before the key decision and first SQL,
    /// because SQLite deletes the `-wal` of a zero-page database on its first
    /// read (SPEC B-35 step 3). The busy timeout bounds each lock wait; a wait that runs out
    /// throws `backendError` unless the file changed meanwhile, which restarts
    /// the admission once, so the call can wait longer than one busy timeout.
    public static func admit(configuration: EstateConfiguration) throws -> SQLiteStorage?
    /// The file state found at admission, unchanged by `activate()`; nil on a
    /// storage built by `init(configuration:)`.
    public let admittedFileState: SQLiteEstateFileState?
    /// Completes an admitted open: allows writes, restores checkpoint-on-close and
    /// runs the deferred setup (Data Protection, chmod 0600, journal_mode=WAL,
    /// synchronous at the configured level, wal_autocheckpoint, journal_size_limit, busy timeout,
    /// foreign_keys, mmap, length limit, then cache_size and temp_store when the
    /// configuration sets them). Throws `backendError` when the connection is
    /// read-only at the OS level (for example mode 0444) or inside a transaction
    /// block. A failed step leaves the storage admitted.
    /// Idempotent; a no-op on ordinary storage. Refused on frozen-activated storage.
    public func activate() async throws
    public func activateFrozen() async throws
}
```

Rust (`persistence_kit`; the enums are defined in `sqlite/admission/sqlite_estate_file_state.rs`
and `sqlite/admission/sqlite_journal_format.rs`, re-exported by `sqlite/admission.rs`, a
private submodule of `sqlite.rs`, which re-exports them; the crate root re-exports them
beside `SqliteStorage`):

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SqliteEstateFileState { Empty, Plaintext { journal: SqliteJournalFormat }, Ciphertext }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SqliteJournalFormat { Rollback, Wal }

impl SqliteStorage {
    /// The Swift `admit` twin; lock waits and restarts are as Swift. The
    /// configurations Swift refuses are `InvalidConfiguration`, and so is a path
    /// that starts with `file:`: the path is a string and this port opens with
    /// `SQLITE_OPEN_URI`, so SQLite would read it as a URI (an in-memory
    /// database, or another file) while the guards and the `lstat` read it as a
    /// relative path. Swift's `URL` configuration has no such case (SPEC B-35,
    /// `admit` step 1). The key is the configured key
    /// or, for the install key, EstateEncryption's load-only `read_install_key(directory)`: admission
    /// never mints, restores or writes a key or a backup record, and an install
    /// key it cannot read returns `BackendUnavailable { reason }` naming
    /// `<dir>/db.key` (SPEC B-12, the admission row of "The file decides").
    /// A file that vanished before the open (re-checked with `lstat`) is `None`;
    /// any other failed open, such as an existing file of mode 000, is
    /// `BackendError` ("sqlite open: ..."). Classification as Swift: through the
    /// connection's own file handle, then under a shared lock, never through a
    /// second descriptor. A zero-length main file beside a `-wal` that is not
    /// absent or a zero-length regular file with one link (the Swift `-wal`
    /// rule) is `BackendUnavailable { reason }` with the Swift reason text
    /// word for word, decided by `lstat` before the open and again before the
    /// key decision and first SQL on every pass. Every write, including no-op
    /// writes, is phase-checked. Transactions are refused before the callback
    /// until `activate` or `activate_frozen`; after the latter they run read-only.
    /// The admission error is `BackendError`
    /// "<step>: admitted storage is not activated; call activate()";
    /// `perform_maintenance` returns `MaintenanceError::BackendFailure`.
    pub fn admit(config: EstateConfiguration) -> StorageResult<Option<SqliteStorage>>;
    /// `Some` on a storage from `admit`, before and after `activate`; `None` on a
    /// storage built by `new`.
    pub fn admitted_file_state(&self) -> Option<SqliteEstateFileState>;
    /// The Swift `activate` twin: journal_mode=WAL, synchronous at the
    /// configured level, journal_size_limit, foreign_keys, mmap, then cache_size and temp_store
    /// when the configuration sets them; no chmod (the Rust ordinary open chmods
    /// only a file it created).
    /// `Ok(())` and no effect on ordinary or already writable storage. Refused with
    /// `BackendError` on frozen-activated storage or, while admitted, inside the
    /// caller's own read snapshot.
    pub fn activate(&self) -> StorageResult<()>;
    pub fn activate_frozen(&self) -> StorageResult<()>;
}
```

Admission uses no second descriptor while holding a lock, since closing one releases every POSIX lock the process holds on the estate file. The ordinary constructors and the Rust raw-connection helpers classify through a SQLite connection's own file too, never through a descriptor of their own. Open create obligations are described in SPEC B-35, "Deferred: exclusive create".

**Recorded-version probe (SQLite only, both ports; SPEC B-37, ADR 0284).** It reads
what a store file records without opening it as a storage. It never throws: every
outcome is one of three answers.

```swift
// PersistenceKitSQLite, beside SQLiteStorage
public enum RecordedVersionProbe: Sendable, Equatable {
    /// The layout row (`persistence-kit-layout`) and the row for `kitID`; an absent row is 0.
    case recorded(layoutVersion: Int, kitVersion: Int)
    /// Nothing at the path, an empty file, or a readable database that is not a store.
    case notAPersistenceKitStore
    /// The probe could not tell without a write, a recovery or a key it was not given.
    case uncertain(reason: String)
}
public func probeRecordedVersion(atPath path: String, kitID: String, key: Data?) -> RecordedVersionProbe
```

```rust
// beside SqliteStorage
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordedVersionProbe {
    Recorded { layout_version: i64, kit_version: i64 },
    NotAPersistenceKitStore,
    Uncertain { reason: String },
}
pub fn probe_recorded_version(path: &Path, kit_id: &str, key: Option<&[u8]>) -> RecordedVersionProbe;
```

The Rust enum and function are re-exported at the crate root. A nil, `None` or empty key means no key; a key that
is not 32 bytes answers `uncertain`. An `uncertain` reason names the cause, never the key or the path. The probe's
own connection is read-only, never `immutable`, with a busy timeout of 0 (SPEC B-37, ADR 0286).

Status: not built; PersistenceKit builds it in both ports when the orchestrator
orders it.

The Swift twin of Rust's `SqliteOpenStep` and `with_open_step_hook` is `SQLiteOpenStepSeams`
(`Sources/PersistenceKitSQLite/SQLiteOpenStepSeams.swift`, step `admissionBeforeFirstSQL`):
internal, compiled only in DEBUG builds (a Release build has neither the class nor its call in
`admit`), the counterpart of the Rust `cfg(any(test, feature = "test-support"))` gate, reached
only through `@testable import`, and keyed by estate path, so a seam runs only inside an `admit`
call for the path it was registered for.

**Open in one transaction, and the read snapshot (SQLite only, both ports; SPEC § 13 items 4, 6, 7).**
Concrete members of the SQLite storage, not `Storage` protocol members: PostgreSQL and
InMemory have neither. No `StorageError` case is added.

```swift
extension SQLiteStorage {
    /// Opens `schema` in one `BEGIN IMMEDIATE` transaction block. Declared table names are
    /// validated first. In the block it reads the kit's stored version as
    /// `currentSchemaVersion(for:)` does and throws
    /// `schemaMismatch(expected: <declared>, actual: <stored>)` when the stored version is
    /// newer than the declared one, before any DDL. Otherwise it runs `open(schema:)` inside
    /// the block, so its hops nest as savepoints, and when any step fails nothing stays
    /// committed. Refused on an admitted storage until `activate()`; inside a `transaction`
    /// block it throws `transactionConflict` (SPEC B-3).
    public func openAtomically(schema: SchemaDeclaration) async throws

    /// Runs `block` in one read transaction: `BEGIN DEFERRED`, then `PRAGMA schema_version`
    /// to start SQLite's read transaction, and `COMMIT` when the block returns (`ROLLBACK`
    /// when it throws). It takes no write lock; writes to this storage from other tasks wait
    /// until the block ends. Every write by the block's own task, through the handle or the
    /// storage, throws `backendError` before any SQL, with the text
    /// `<operation>: refused inside a read snapshot` (a row or dataset write is
    /// `a write: refused inside a read snapshot`). Allowed on an admitted storage that is not
    /// activated. A snapshot inside a `transaction` block, a `transaction` inside a snapshot
    /// and a snapshot inside a snapshot each throw `transactionConflict`.
    public func readSnapshot<T: Sendable>(
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T
}
```

```rust
impl SqliteStorage {
    /// The Swift `openAtomically(schema:)` twin, with the same steps, errors and
    /// `SchemaMismatch { expected: <declared>, actual: <stored> }`. Inside a `transaction`
    /// block it runs as a nested level (SPEC B-3), where Swift throws `transactionConflict`.
    pub fn open_atomically(&self, schema: &SchemaDeclaration) -> StorageResult<()>;

    /// The Swift `readSnapshot` twin. The refusal of an owner's write has the same text, with
    /// `write: refused inside a read snapshot` for a row write; a `transaction` or an
    /// inventory snapshot inside the block, and a snapshot opened inside a transaction or
    /// another snapshot, are `TransactionConflict`.
    pub fn read_snapshot(
        &self,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()>;
}
```

```swift
/// A parallel import worker's private shard database, keyed with the estate
/// configuration's full-database key (no-op when unencrypted). Exclusive
/// create: init throws if a file already exists at `url`, and throws
/// `invalidConfiguration` without claiming `url` when the configured key is
/// not 32 bytes (SPEC B-12, "The key form"). An absent or zero-length `url` beside its
/// `<url>.pre-encryption` aside throws `backendError` carrying the R-93 guard
/// text, and nothing is written (SPEC R-93, R-123). A keyed shard runs the
/// cipher check on its file after keying and throws `backendError` carrying
/// EstateEncryption's text (naming the schema when `PRAGMA main.cipher_status`
/// is not `1`, or the cipher-status step when the query fails), before any write
/// (SPEC B-12, "The cipher check"). A recorded SQLite-initialisation failure
/// throws `StorageError.sqliteInitializeFailed(rc:)` before a handle exists;
/// the claimed shard file remains zero bytes (SPEC B-12, R-272).
public final class SQLiteShard {
    public let url: URL
    public init(url: URL, configuration: EstateConfiguration) throws
    public func exec(_ sql: String) throws
    /// One transaction, one prepared statement; the caller pre-sorts rows.
    public func insert(table: String, columns: [String], rows: [[TypedValue]]) throws
    public func close()
    public static func removeFile(at url: URL)
}

/// The key-store operations used by production callers.
public protocol DatabaseKeyStore: Sendable {
    func loadKey() throws -> Data
    func createFirstKey() throws -> Data
    func loadOrCreateKey(inDirectory directory: URL) throws -> Data
    func loadExistingKey() throws -> Data?
    func storeKey(_ key: Data) throws
    func deleteKey() throws
}

/// The per-install SQLCipher key in the Keychain (Mode 3).
public struct KeychainKeyStore: DatabaseKeyStore {
    public let service: String
    public let account: String
    public let accessGroup: String?
    /// The whole-file key length in bytes (AES-256).
    public static let keyByteCount = 32
    public init(service: String, account: String = "estate-db-key", accessGroup: String? = nil)
    public init(service: String, estateURL: URL, accessGroup: String? = nil)
    public static func estateAccount(for url: URL) -> String
    /// The no-directory mint, retained under R-81 for callers that hold no
    /// estate directory (GeniusLocusKit's open posture and the estate-surgery
    /// resolver). It does NOT run the R-78 scan. An existing item is returned;
    /// otherwise a key is minted. Use `loadOrCreateKey(inDirectory:)` for a new
    /// estate. Removed in the install-key-custody removal step (a later MAJOR release).
    public func loadOrCreateKey() throws -> Data
    /// Returns the existing item, or mints the first key after the R-78 scan of
    /// `directory`, the estate's own directory (the one holding the estate file).
    /// The scan runs only on the mint branch. An encrypted estate there throws
    /// `StorageError.backendUnavailable(reason:)` and nothing is written.
    /// A SQLite-initialisation refusal from the scan throws
    /// `StorageError.sqliteInitializeFailed(rc:)` (R-272); every other scan
    /// failure throws `backendUnavailable` with its description. No key is made.
    public func loadOrCreateKey(inDirectory directory: URL) throws -> Data
    /// The open path's load (R-12 K-4, K-8): never creates. A missing item,
    /// an item that is not 32 bytes and any other Keychain status throw
    /// `StorageError.backendUnavailable(reason:)` with the fix-it text.
    public func loadKey() throws -> Data
    /// The first key only (K-4), with no directory and no R-78 scan. Retained
    /// under R-81 with `loadOrCreateKey()` and removed in the install-key-custody
    /// removal step (a later MAJOR release). Use `createFirstKey(inDirectory:)` for a new
    /// estate. An existing item, or a concurrent creator winning the add, throws
    /// `StorageError.duplicateKey(table: "keychain", key: account)` (K-1);
    /// any other status throws `backendUnavailable`.
    public func createFirstKey() throws -> Data
    /// The first key only (K-4), after the R-78 scan of `directory` (see
    /// `loadOrCreateKey(inDirectory:)`). An existing item throws `duplicateKey`
    /// as above, before any scan. An encrypted estate in `directory` refuses as
    /// there, with nothing written.
    public func createFirstKey(inDirectory directory: URL) throws -> Data
    public func loadExistingKey() throws -> Data?
    public func storeKey(_ key: Data) throws
    public func deleteKey() throws
}

/// Test-only hook, called after the geometry-normalization sibling file is
/// created and before the ATTACH. Public global in the production target;
/// must stay nil outside tests.
public nonisolated(unsafe) var _geometryNormalizationTestHookAfterSiblingCreation: (@Sendable (URL) -> Void)?
```

`DatabaseKeyStore` is Swift only because Rust has no Keychain store. `KeychainKeyStore` conforms without changing its behaviour or error text; production callers retain the concrete type. Its Keychain item calls use a package-access backend: public initializers use the SecItem backend, and tests use an in-memory backend. The backend is not public API.

The R-78 refusal has one shape in both ports. The Swift directory forms throw
`StorageError.backendUnavailable(reason:)` with: "the estate key (Keychain
service <service>, account <account>) is not in the Keychain, and <estate> in
<directory> is an encrypted estate. MOOTx01 will not make a new key: a new key
cannot open estates encrypted with the old one. Nothing was written. Restore
the Keychain item from your own backup (or a Keychain backup of this Mac), then
start again." The Rust `ensure_install_key(estates_dir, backup)` keeps no key
code of its own: it calls EstateEncryption's `load_install_key`, and when that
finds no key and no usable backup it calls `create_install_key`, whose R-78
refusal (`InstallKeyMissingForEncryptedEstate`, naming the key path, the backup
record and the estate) it returns as `BackendUnavailable { reason }` with
EstateEncryption's text; a scan's SQLite initialization refusal stays
`SqliteInitializeFailed`. In both,
`<estate>` is the file that EstateEncryption's published encrypted-estate scan
names (the R-78 scan). When the scan itself fails because SQLite initialisation
failed, Swift `KeychainKeyStore.refuseEncryptedEstate` and Rust
`ensure_install_key` surface `StorageError.sqliteInitializeFailed(rc: Int32)`
and `StorageError::SqliteInitializeFailed { rc: i32 }`, respectively (R-272).
Every other scan error remains `backendUnavailable` (Swift) or
`BackendUnavailable` (Rust), carrying the scan's own text. Neither failure makes
a key. Every other Rust `ensure_install_key` failure (a failed load, create or
reload) is also `BackendUnavailable { reason }` carrying EstateEncryption's text
unchanged. Swift `loadOrCreateKey(inDirectory:)` gives `backendError` for a
failed Keychain read, random draw or add; only its scan failure is
`backendUnavailable` (SPEC B-12).

`SchemaDeclaration` carries one ladder helper, `ladderHasHole(atStoredVersion:)`
(Rust `ladder_has_hole`).

Rust `SqliteStorage` also carries the test seams `bulk_write_checkpoint_count`, `committed_transaction_count` and
`wal_autocheckpoint_pages` (these three are compiled in every build, ungated); `panic_holding_connection_lock()` (panics while holding the
connection lock, poisoning it); `inject_disk_full(at_write)`, `fail_next_catalog_read_for_test()` (the next `table_exists`,
`audit_table_exists`, `has_no_tables` or `schema_ledger_version_for` probe fails once with `BackendError`),
`fail_next_window_statement()` (the next index-drop window statement ends the open
transaction and fails, SPEC B-36), `fail_next_synchronous_restores(count)` (the next
`count` synchronous restores, whether an opted-in close's, an entry rollback's, an
admission retry's or the storage close's retry, fail with `BackendError` before their PRAGMA, SPEC B-24; `cfg(test)` or
`test-support`), `gate_waiter_count()`,
`busy_timeout_millis() -> StorageResult<i64>` (the storage's own connection's
`PRAGMA busy_timeout`, a read that works on an admitted storage before `activate`;
the twin of Swift's internal `pragmaInt64("busy_timeout")`, SPEC C-12 busy-timeout
bounds), `pragma_i64(&self, name: &str) -> StorageResult<i64>` (the value of
`PRAGMA <name>` on the storage's own connection, column 0 as `i64`; `name` must be
non-empty ASCII lowercase letters and `_`, and any other name, or a poisoned
connection lock, is `BackendError`; the twin of Swift's internal `pragmaInt64`) and `set_skip_summary_sink(Option<Arc<dyn Fn(&str) + Send + Sync>>)` (routes the lenient scans' one summary line to a test sink; not production surface) under `cfg(test)` or the `test-support` feature (feature builds require debug
assertions; § 1); `gate_waiter_count()` is also on
`InMemoryStorage`, and both count the unserved tickets of the backend's one write
queue (writes and transaction openers parked behind the holder, plus a queued write
until its turn ends; a transaction bracket's owner is not counted); and the
`pub const BULK_WRITE_WAL_PAGES: i64 = 32_768`. The audit chronology repair adds
`repair_connection_total_changes()` and `repair_connection_accepts_double_quoted_strings()`
on `SqliteStorage` under the same gate (SPEC B-10, § 3); neither is public production surface.
The admission open (§ 2, SPEC B-35) adds, under the same gate, the crate-root enum
`SqliteOpenStep` with one case, `AdmissionBeforeFirstSql` (`admit`, on every pass, with
the file open and classified, before the second zero-length-main / `-wal` check, the key
decision and the first SQL), and `SqliteStorage::with_open_step_hook(hook, body)`, which
runs `body` with `hook` called with the step and path at each `SqliteOpenStep` that
`admit` reaches on this thread. One hook per thread; calls are not nested (an inner call
replaces the outer hook); the hook is cleared when `body` returns or panics.
`SqliteShard` carries `pragma_i64(&self, name: &str) -> StorageResult<i64>` under the
same gate: the value of `PRAGMA <name>` on the shard's connection, column 0 as `i64`,
with the same name rule (any other name is `BackendError`).
`PostgresStorage` carries `set_skip_summary_sink(Option<Arc<dyn Fn(&str) + Send + Sync>>)`
under the same gate, as `SqliteStorage` does; it is not production surface.
The Rust shard merge is `Storage::merge_shard(shard_path, copy_sql)`, which
`SqliteStorage` overrides (§ 2 `Storage`; SPEC B-29). Its keyed attach runs the cipher check on `shard` and detaches the shard before it returns a refusal (SPEC B-12, "The cipher check"). The crate also exports
`apply_install_encryption_to_conn_with_backup(conn, db_path, backup: &InstallKeyBackup)`
(key a raw rusqlite connection on a file that is neither an open estate nor a
shard, such as one the installer opens directly) and
`attach_with_install_key(conn, shard_path, alias, backup: &InstallKeyBackup)`
(ATTACH a file on a connection the caller owns, `KEY "x'<hex>'"` or `KEY ''`).
Both decide by the file, as `SqliteStorage::new` does (SPEC B-12 "The file
decides"): a plaintext file, or a new one with nothing at the install key path,
gets no key; any other file is keyed with `load_install_key(directory, backup)`
of the sibling `db.key`. A custody failure or the other-links refusal is
`Err(rusqlite::Error::SqliteFailure(SQLITE_CANTOPEN, Some(<fix-it text>)))`,
never a keyless open (ruling R-40). Both refuse a symbolic link at the path first, as `Err(rusqlite::Error::SqliteFailure(SQLITE_CANTOPEN, Some(<text>)))` carrying the ordinary constructors' I-29 refusal text (SPEC I-29), before classification, custody and the R-93 guard. `attach_with_install_key` refuses an absent or zero-length
`path` beside its `<path>.pre-encryption` aside the same way, with the R-93 guard
text, before the ATTACH and before any key is applied (SPEC R-93, R-123). After its key, `attach_with_install_key` runs the cipher check on the alias and detaches the alias before it returns the refusal; `apply_install_encryption_to_conn_with_backup` runs the check on `main` and returns the refusal with nothing detached (SPEC B-12, "The cipher check").
`apply_install_encryption_to_conn_with_backup` runs the same guard, through
`decide_file_key`, so it refuses too. Its symbolic-link refusal runs inside the helper, after the caller's own `sqlite_open_v2`, which follows a link and creates a missing target; a caller that must not touch a link's target checks for a link itself before opening. Their `refusal()` conversion carries
`e.to_string()` in the rusqlite error; for `SqliteInitializeFailed { rc }` that
is the pinned text in § 4, without a `backend error: ` prefix (R-272).
If the path was absent, the caller's `sqlite_open_v2` has already created it, so the helper sees a zero-byte file
(the `Empty` arm), and the refusal leaves that file on disk. A caller that opens a
raw connection must open it through `sqlite_open_v2` (the SQLite open entry point below) and call `persistence_kit::encryption::check_pre_encryption_orphan`
on the path before that open, so that a refused call creates nothing
(SPEC R-93, R-123). The two helpers key from the sibling file, which
matches only an estate that adopted it, so neither is the shard path: shards are written with `SqliteShard` and merged with
`merge_shard`, both keyed from the estate's configuration. An estate file is written through its `SqliteStorage`, never
through a raw connection of the consuming kit's own. The shard writer is
`pub struct SqliteShard` (re-exported from the crate root), the twin of Swift
`SQLiteShard`: `create(path: &str, configuration: &EstateConfiguration) ->
StorageResult<SqliteShard>` (exclusive create; keyed with the configuration's
whole-file key, as `merge_shard` attaches; pass the open storage's
`configuration()`; `SqliteInitializeFailed { rc: i32 }` when the process's
recorded SQLite initialisation failed, leaving the claimed file zero bytes
(SPEC B-12, R-272); `InvalidConfiguration` without claiming `path` when that key
is not 32 bytes, SPEC B-12 "The key form"), `BackendError` with the cipher-check text when `PRAGMA main.cipher_status` is not `1` after keying (SPEC B-12, "The cipher check"), `BackendError` with the R-93 guard text when `path` is absent or zero-length beside its `<path>.pre-encryption` aside (SPEC R-93, R-123; nothing is written), `path()`, `exec(sql)`, `insert(table, columns: &[&str],
rows: &[Vec<TypedValue>])` (one transaction, one prepared statement,
identifiers validated), `close(self)` and `remove_file(path)`. Rust has no
`KeychainKeyStore` or `normalize_geometry` twin; its key source is the
`db.key` file (`INSTALL_KEY_FILE`), read on open through `load_install_key`
and made by the resident services' `ensure_install_key(estates_dir, backup)`,
which takes the backup location (`&InstallKeyBackup`, no default: a resident
service passes `InstallKeyBackup::platform_default()`, a test a scratch folder)
and passes it to `load_install_key` and `create_install_key`. A readable `db.key`
is returned without a scan. When the load finds no key and no usable backup, the
create runs the R-78 scan of `estates_dir` before it mints, publishes the key
owner-only and never short, writes the backup record at mint (§ 8.6), and refuses
as the R-78 refusal paragraph after the `KeychainKeyStore` block states. When the
create returns `InstallKeyExists` (another starter won), it loads once more and
returns that result.

Install key custody is EstateEncryption's (R-12); the crate re-exports it from
its root so callers above it take no `estate-encryption` dependency (rulings
R-33, R-34): `load_install_key(directory, &backup) -> MigrationResult<LoadedInstallKey>`
(the open path's load; never creates), `create_install_key(directory, &backup)
-> MigrationResult<Vec<u8>>` (the first key only), `remove_install_key(directory,
&backup) -> MigrationResult<()>` (only when the estate is removed: the estate's
files first, then this call, which refuses with `InstallKeyDirectoryInUse` while
anything else is in the directory, R-45), `repair_install_key(directory, &backup,
key: &[u8]) -> MigrationResult<InstallKeyRepair>` (the explicit restore of the
backup's key: a `db.key` of the wrong length is replaced at `0600`; a regular one
that cannot be read is refused with `InstallKeyUnavailable` at the key path
(`the key file cannot be read: <os>`) and left untouched (R-237); an absent one is recreated; an equal one is left; a valid
differing one is refused with `InstallKeyBackupMismatch`, as is a `key` that
differs from the backup; R-79, R-200), `install_key_path(directory)`,
`InstallKeyBackup`, `InstallKeySource`, `LoadedInstallKey` and `InstallKeyRepair`
(`Replaced`, `Recreated`, `Unchanged`). They return the
crate's `MigrationError` (re-exported in `estate_migration`) unmapped, so a
caller can match its variants. Signatures and behaviour:
ESTATEENCRYPTION_INTERFACE "Install key custody" and "Caller duties".

The crate root also re-exports EstateEncryption's owner-only custody (files,
and keys under `HKEY_CURRENT_USER`), so mootx01 reaches it through
PersistenceKit and takes no `estate-encryption` dependency (ruling R-34). Its
error type is re-exported on every target; the rest on Windows only
(`#[cfg(windows)]`):

- `OwnerOnlyTargetError` (`Missing`, `Redirected`, `NotOwnedByCurrentUser`, `NoAccessLists`, `Io(io::Error)`): re-exported from EstateEncryption; on every target.
- `OwnerOnlyTarget`, with `open(path: &Path) -> Result<OwnerOnlyTarget, OwnerOnlyTargetError>` and `restrict(self) -> Result<(), OwnerOnlyTargetError>`: re-exported from EstateEncryption; Windows only (`#[cfg(windows)]`).
- `create_new_owner_only(path: &Path) -> io::Result<File>`: re-exported from EstateEncryption; Windows only (`#[cfg(windows)]`).
- `restrict_current_user_key_to_owner`: re-exported from EstateEncryption; Windows only (`#[cfg(windows)]`).
- `current_user_key_owned_by_current_user`: re-exported from EstateEncryption; Windows only (`#[cfg(windows)]`).

The crate root re-exports `OwnerOnlyTarget`, `create_new_owner_only`, `restrict_current_user_key_to_owner` and `current_user_key_owned_by_current_user` on no other target. Behaviour: ESTATEENCRYPTION_INTERFACE.

The crate root also re-exports two EstateEncryption helpers, so a consumer that
needs either rule calls its one home through PersistenceKit and keeps no copy
(ruling R-34; ADR 0267, ADR 0302). PersistenceKit holds no logic for either:

- `is_escaped_scalar(c: char) -> bool`: on every target. `true` for exactly the scalars of the display escape set (ESTATEENCRYPTION_SPEC § 7.1), the set `escaped_for_display` escapes. Swift twin: `isEscapedInDisplay(_:)` ("Display escape set test", below).
- `platform_default_from_home(home: Option<OsString>) -> MigrationResult<InstallKeyBackup>`: not on Windows (`#[cfg(not(windows))]`), like the directory form it returns. The install key backup location for the `HOME` value passed in, with the rules and refusals of ESTATEENCRYPTION_SPEC § 8 and § 8.7; its error is `persistence_kit::estate_migration::MigrationError`, unmapped. Rust only: Swift's `InstallKeyBackup.platformDefault(home:)` compiles only in the `MOOTX01_HARNESS_KEYFILE` build, which no shipping target defines (ESTATEENCRYPTION_SPEC K-8, H-1), so PersistenceKit has no Swift form to forward.

The open's own install key path test is public, so a caller that asks before
opening gets the answer the open will act on (SPEC B-12, "The file decides";
ruling R-32). It is a PersistenceKit function, not an EstateEncryption
re-export, in `encryption` and at the crate root:

```rust
pub fn install_key_path_occupied(directory: &Path) -> bool
```

`directory` is the estate's directory, the parent of the estate `.sqlite` file.
The call inspects `install_key_path(directory)` (`<directory>/db.key`) with
`symlink_metadata` (lstat), so a link at `db.key` is not followed. Anything there
(a regular file, a symbolic link, dangling or not, a directory, any other entry)
returns `true`. Not found returns `false`. Any other error (permission denied on
the directory, a path component that is not a directory) returns `true`, so the
open goes on to `load_install_key`, which reports the real state, instead of
creating a plaintext estate beside a key it could not see. The open uses the
same function: a `Plaintext` file opens with `encryption_pending` true when a key
is configured or this returns `true`; an `Absent` or `Empty` file with no
configured key is created keyed with the install key when this returns `true`,
else plaintext. `directory` is not normalised: a relative path resolves against
the process's current directory, and an empty path behaves as `.` (the open maps
an empty parent to `.`). The answer is a snapshot of the directory when called.
It reads no key and returns no error, and it is not EstateEncryption's
`MigrationError::InstallKeyPathOccupied`, which custody calls return for a
non-regular entry at the key path (ESTATEENCRYPTION_SPEC K-3); a regular `db.key`
is `true` here and is not that error. Rust only: Swift PersistenceKit reads no
key file; its open takes the whole-file key from the configuration, and the Swift
key custody is the Keychain's (`KeychainKeyStore`), so there is no Swift twin.

Restoring an estate's install key without opening it is one more PersistenceKit
function, exported at the crate root beside `install_key_path_occupied`, with its
result type (SPEC B-12, "Restoring the install key without an open"; ADR 0299):

```rust
pub fn restore_estate_install_key(
    db_path: &Path,
    backup: Option<&InstallKeyBackup>,
) -> StorageResult<InstallKeyRestore>

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeyRestore { Restored, AlreadyPresent, NotNeeded }
```

In order, it refuses a symbolic link at `db_path` with the I-29 text, classifies
the file by path with no database handle, applies R-55, applies the R-93 / R-123
orphan guard, and only then loads the key with `load_install_key`; `backup`
`None` resolves to the platform default. `Plaintext`, or `Absent` / `Empty` with
no aside: `NotNeeded`, nothing read or written. `Ciphertext` with a readable
`db.key`: `AlreadyPresent`. An absent `db.key` with a backup record: `Restored`,
`db.key` recreated. A `db.key` it cannot read, with a backup record: `Restored`,
the key served from the record and the file left as found. It takes no
`EncryptionMode` and writes only `db.key` and its backup record. Guard refusals
are `BackendError` with the guard's text verbatim; a failed load is
`BackendError { underlying }` with the library's text unchanged; a failed SQLite
initialisation stays `SqliteInitializeFailed { rc }`. No new `StorageError` case.
Rust only, no Swift twin, for the reason above.

The R-93 pre-encryption orphan guard is re-exported the same way, from
`encryption` and the crate root, for the same reason (rulings R-34, R-26): an app
does not reach past this kit into EstateEncryption.
`persistence_kit::encryption::check_pre_encryption_orphan(path: &Path) ->
MigrationResult<()>` is read-only; it returns `Ok` unless `path` is absent or a zero-length regular
file and `<path>.pre-encryption` is present, and then refuses with
`MigrationError::PreEncryptionOrphan { recovery }`, `recovery` being the aside's
path text. The error is unmapped, named as
`persistence_kit::estate_migration::MigrationError`. A caller about to create or open an
estate or shard file calls it first. Signature and behaviour:
ESTATEENCRYPTION_INTERFACE and ESTATEENCRYPTION_SPEC § 4.1. Rust only: Swift
PersistenceKit does not re-export EstateEncryption's key custody or this guard,
so a Swift caller still takes the EstateEncryption dependency for
`checkPreEncryptionOrphan(at:)`.

The SQLite open entry point (SPEC B-12, "The SQLite open entry point") is
exposed through PersistenceKit so consumers take no EstateEncryption dependency
(rulings R-261, R-34, R-272).

Rust: `persistence_kit::sqlite_open_v2` is a PersistenceKit function in
`encryption` and at the crate root, with this public signature:

```rust
pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> StorageResult<rusqlite::Result<rusqlite::Connection>>
```

When the process's first `sqlite3_initialize()` failed, its outer `Err` is
`StorageError::SqliteInitializeFailed { rc: i32 }` before any connection is
made. It maps EstateEncryption's refusal through `estate_encryption_error`;
any other EstateEncryption error becomes `BackendError { underlying }`. Inside
outer `Ok`, the inner result is exactly rusqlite's open result, unchanged for
the caller to map. PersistenceKit's own Rust storage opens call this function
and propagate its outer `StorageError`.

Swift: `public enum SQLiteOpen` (`Sources/PersistenceKitSQLite/SQLiteOpen.swift`)
with `public static func sqliteOpenV2(_ filename: String, _ handle: inout OpaquePointer?, _ flags: Int32, _ vfs: UnsafePointer<CChar>?) throws -> Int32`,
routing to `EstateEncryptionMigrator.sqliteOpenV2` and throwing
`StorageError.sqliteInitializeFailed(rc: Int32)` on recorded initialisation
failure. No EstateEncryption error type appears in that public surface.
Both ports' entry points carry the typed `StorageError` refusal; there is no
error-type divergence. Every PersistenceKit production open routes through the
entry point (Swift `SQLiteConnection.init`, `reopen` and
`reopenAfterGeometrySwap`, including the geometry-normalisation open; Rust
`SqliteShard::create` and `SqliteStorage::new`). PersistenceKit storage opens
surface `StorageError.sqliteInitializeFailed(rc:)` (Swift) or
`StorageError::SqliteInitializeFailed { rc }` (Rust), not a wrapped backend error.
Swift propagates it without rewrapping; Rust propagates the PK function's outer
error. That function and the `estate_migration` wrappers use the one
`estate_encryption_error` mapper (review finding F-2), which maps every other
EstateEncryption error there to `BackendError { underlying }`. The rc payload
and exact description/Display, with no prefix, are in § 4. Consumers match the
typed case and inspect `rc`, rather than classify the text; Rust callers also
handle the unchanged inner rusqlite result.

The caller has no handle or connection to close and does not retry; every later
routed open in the process is refused until restart. A refused shard open leaves
its claimed shard file at zero bytes, and a refused estate open creates nothing
at the estate path. Swift drives the typed refusal end to end through
EstateEncryption's test seam. Rust covers the mappers, the shared rc-21 Display
vector and a healthy open through the PersistenceKit function with its outer
error typed `StorageError`. The initialisation seam is forwarded through PK test
support in both ports (§ 1), which makes EstateEncryption's seam reachable from
PersistenceKit's test-support feature. Rust's routed-open vectors exercise this
forward. Rust's `storage_open_is_refused_after_a_failed_initialisation` twins
Swift's `storageOpenIsRefusedAfterAFailedInitialisation` through `SqliteStorage::new`:
two opens under one seam assert the typed rc-21 refusal, its pinned text and no
estate file, sidecars or `db.key`. Rust's
`read_only_open_is_refused_after_a_failed_initialisation` twins Swift's
`readOnlyOpenIsRefusedAfterAFailedInitialisation` through `sqlite_open_v2`, and
`ensure_install_key_preserves_sqlite_initialisation_refusal` twins Swift's
`loadOrCreateKeyPreservesSQLiteInitialisationRefusal` through
`ensure_install_key`. Swift's connection reopen and geometry reopen refusal
tests have no Rust twins because Rust has neither path (§ 7, rows "Reopen after
close" and "Reopen after geometry swap"; S-382 item 3). Swift's custody
`createFirstKeyPreservesSQLiteInitialisationRefusal` has no Rust twin: Rust's
`create_install_key` returns EstateEncryption's `MigrationError`, not
`StorageError`, an error-type difference recorded as open (S-382 item 3).
This entry point serves R-261 step 2 consumers and PersistenceKit's own
`PersistenceKitReplicationTests` (which has no EstateEncryption dependency).
Swift still re-exports no custody call and no orphan guard, as the concordance
below states.

### Tier 2: broader package surface (table of contents)

The following public types are **present in the package but not yet
named by any other package** (measured against all package Sources,
2026-06-03). Recorded as a navigable index; full signatures live in the
cited file. Promote a type into Tier 1 when a consumer adopts it.

- **Schema mutation:** `Migration` (fromVersion / toVersion /
  operations), `SchemaOperation` (`.createTable`, `.dropTable`,
  `.addColumn`, `.dropColumn`, `.renameColumn`, `.addIndex`,
  `.dropIndex`, `.custom(sqlite:postgresql:)`, the per-backend SQL
  escape hatch, and `.rebuildTable(name:)` / `RebuildTable { name }`,
  which brings an existing table to its current declaration so a
  constraint only CREATE TABLE can express — a column that shipped
  nullable and is now NOT NULL — reaches populated estates: SQLite
  performs the documented twelve-step rebuild inside one savepoint and
  recreates the table's append-only triggers and every index declared
  for it; PostgreSQL applies `ALTER COLUMN ... SET NOT NULL` per declared
  non-nullable column; the in-memory backend does nothing; idempotent on
  a table already at its declaration), `SchemaOperation.swift`. `.addColumn` and `.dropColumn` are
  idempotent on every backend (spec I-7b): a present column is not
  re-added, an absent column is not re-dropped. `.addColumn` of a column not
  already declared backfills existing rows as SQLite does (spec I-7b): a NOT
  NULL column with a Bool, Int, Bitmap, Float, Text, Uuid or Hlc default reads
  that default, a nullable column reads NULL, and a NOT NULL column with no
  default (or a Timestamp, Null, Blob, Json, Fingerprint or Array default)
  raises `MigrationFailed` on a populated in-memory table. (Migration is exercised
  through `SchemaDeclaration.migrations` / `Storage.migrate`; the first
  `.dropColumn` consumer is CorpusKit's checkpoint schema v4.)
- **At-rest encryption:** `EncryptionMode` (`.plaintext`,
  `.rowEncryption`, `.fullDatabase`, modes 1–3, and `.off` / `Off`: plaintext at
  rest, where an open never reads the install key path and never loads, mints or
  restores a key, and a file that is not plaintext is refused with
  `backendUnavailable` / `BackendUnavailable` naming the estate path; ADR 0267,
  0279), `EstateEncryptionConfig` (mode + key identifier + `package`/`pub(crate)`-scoped
  AES-GCM-256 key; `.plaintext` default; `.off` / `off()` carries no key and no
  identifier), `EncryptionMode.swift` and
  `EstateEncryptionConfig.swift` (Swift),
  `encryption.rs` (Rust). Consumers select a mode through
  `EstateConfiguration.encryptionConfig` rather than naming these types.
  Both ports ship behind the swappable `AeadProvider` seam: Swift's
  `CryptoKitAeadProvider` and Rust's `AesGcmAeadProvider` are the defaults;
  a FedRAMP/FIPS replacement drops in by conforming to the protocol/trait.
  The Rust port's use of the `aes-gcm` crate behind this seam is the
  recorded C-1 exception.
- **Cache layer:** `EstateCacheConfig` (enabled flag, byte ceiling,
  sensitivity threshold clamped to ≤2; `.disabled` default),
  `CachingRowStore` (decorating `RowStore` with InMemory hot tier, LRU
  eviction, and sensitivity gate per SPEC I-11/I-12), `CacheInvalidator`
  (subscribes to `StorageObserver` and invalidates cache entries on
  `TableChange` per SPEC B-14): `EstateCacheConfig.swift`,
  `CachingRowStore.swift` and `CacheInvalidator.swift`, each with `+` files. Consumers do not
  name these types; enabling caching is done through
  `EstateConfiguration.cacheConfig`. The decorator is wired inside each
  backend when enabled (SPEC I-13). Each caching backend (SQLite, InMemory,
  PostgreSQL, both ports) starts one invalidator internally over its
  registry's all-tables subscription, live before the storage's initializer
  returns, stopped on `close()` and on release (SPEC B-14). Swift: an
  internal `CacheInvalidator` (SQLite and InMemory build it through the
  package initializer `init(cache:changes:)`, PostgreSQL through the same
  initializer over its registry's all-tables subscription). Rust: the crate-private
  `CacheInvalidatorRunner`, which calls the same `CachingRowStore::invalidate`
  per change; no Rust backend builds a `CacheInvalidator`. The runner blocks on its change channel, so an idle runner makes no wake-ups; stop wakes it at once. In neither port is
  the backend's invalidator public. Swift `CacheInvalidator(cache:observer:tables:)` calls
  `observe(table:events:)` for each listed table synchronously before it
  returns, so a change committed after `init` returns reaches the
  invalidation. Rust `CacheInvalidator::new` takes an already-subscribed
  `Receiver`, so it holds by construction. Both public constructors are
  unchanged.

> Beyond these, `PersistenceKitPostgreSQL` and `PersistenceKitInMemory`
> expose only their `*Storage` entry point publicly. `PersistenceKitSQLite`
> exposes `SQLiteStorage`, `SQLiteShard`, `KeychainKeyStore` and the global
> test hook `_geometryNormalizationTestHookAfterSiblingCreation` (above).
> Their connection, schema-emission, predicate-compilation, store,
> observer, and crypto implementation types are `internal`/`package`-scoped
> and are not part of the public surface. There is no `CSQLiteVec` C shim
> target (the vector-ownership contract); the C engine is the `SQLCipher`
> product of `packages/libs/SQLCipher`.

## § 3: Public functions

The principal Tier-1 entry points (types in § 2):

```swift
let storage: any Storage = try SQLiteStorage(configuration: cfg)   // or InMemoryStorage / PostgreSQLStorage
try await storage.open(schema: declaration)
try await storage.migrate(to: declaration)                          // forward-only (SPEC I-7)

let handle = try await storage.rowStore.insert(table: "drawers", values: row)
let rows   = try await storage.rowStore.query(table: "drawers",
                where: .bitmaskAny(stateCol, mask: 0b110),
                orderBy: [OrderClause(column: createdCol, direction: .descending)],
                limit: 50, offset: 0)
// Vector embeddings persist as ordinary rows (a .blob payload column);
// dense-embedding k-NN is SynapseKit's, not PersistenceKit's (the vector-ownership contract).
_ = try await storage.rowStore.insert(table: "vectors", values: vectorRow)
try await storage.auditLog.append(event)                            // idempotent on (eventID, hlc)
let stream = storage.observer.observe(table: "drawers", events: [.insert, .update])
```

### Bounded IN lists

Reads, updates and deletes whose `IN` list is supplied by the caller or sized
by the data go through these helpers, which issue one statement per
`chunkSize` values and merge the results (SPEC B-22). `chunkSize` is 900:
under the oldest SQLite variable ceiling (999) with headroom for the other
values a wrapping predicate binds. Values must be distinct. Rows come back
chunk by chunk, so a caller that needs an order sorts the merged rows.

**Swift** (`InList.swift`, `RowStore+InList.swift`):

```swift
public enum InList {
    public static let chunkSize = 900
    public static func chunks<T>(_ values: [T]) -> [ArraySlice<T>]
    public static func predicate(
        column: Column, chunk: ArraySlice<TypedValue>, extra: StoragePredicate?
    ) -> StoragePredicate
}

public extension RowStore {
    func queryIn(table: String, column: Column, values: [TypedValue],
                 extra: StoragePredicate? = nil, columns: [String]? = nil) async throws -> [StorageRow]
    @discardableResult
    func updateIn(table: String, set: [String: TypedValue], column: Column,
                  values: [TypedValue], extra: StoragePredicate? = nil) async throws -> Int
    @discardableResult
    func deleteIn(table: String, column: Column, values: [TypedValue],
                  extra: StoragePredicate? = nil) async throws -> Int
}
```

**Rust** (`in_list.rs`, re-exported from the crate root):

```rust
pub const IN_LIST_CHUNK_SIZE: usize = 900;
pub fn in_list_chunks(values: &[TypedValue]) -> std::slice::Chunks<'_, TypedValue>;
pub fn query_in_chunks(store: &dyn RowStore, table: &str, column: &Column,
    values: &[TypedValue], extra: Option<&StoragePredicate>) -> StorageResult<Vec<StorageRow>>;
pub fn update_in_chunks(store: &dyn RowStore, table: &str, set: &BTreeMap<String, TypedValue>,
    column: &Column, values: &[TypedValue], extra: Option<&StoragePredicate>) -> StorageResult<usize>;
pub fn delete_in_chunks(store: &dyn RowStore, table: &str, column: &Column,
    values: &[TypedValue], extra: Option<&StoragePredicate>) -> StorageResult<usize>;
```

### RowKeyDerivation: deterministic row-key utility

Public utility for deriving the RowKey the storage layer assigns to a
single-column TEXT-primary-key row, a single-column int-primary-key row
(rule 3 of the insert key, above), or a composite-primary-key row (rule 4),
and gives the spellings a lookup accepts for an id held as text.
Callers that must reference such a row
from an audit event use this to obtain the row's `rowId` without going
through the storage layer. See SPEC § 10 for the full contract (D-1 to D-5).

**Swift:**

```swift
public enum RowKeyDerivation {
    /// The accepted UUID text: exactly 36 bytes, hyphenated, either letter
    /// case; nil for any other text, including a UUID followed by NUL.
    public static func uuid(fromText text: String) -> UUID?

    /// The spellings a lookup accepts for an id held as text (SPEC D-5): the
    /// text as given, then for UUID text its uppercase and lowercase forms,
    /// without repeats; any other text, as given only.
    public static func idSpellings(fromText text: String) -> [String]

    /// Returns the RowKey the storage layer assigns to a TEXT-PK row whose id
    /// is `stringId`, on every backend. UUID text (`uuid(fromText:)`) is
    /// returned unchanged; any other string derives a stable UUID via SHA-256.
    /// Empty strings fail loud.
    public static func deterministicRowKey(from stringId: String) -> RowKey

    /// Returns the RowKey of a composite-primary-key row: encoding v1 over
    /// `values` for each column of `primaryKey`, in declared order; an absent
    /// column encodes as `.null`.
    public static func compositeRowKey(primaryKey: [String], values: [String: TypedValue]) -> RowKey

    /// Returns the RowKey of a row whose single primary-key column is declared
    /// int: integer encoding v1 over `value` (R-375).
    public static func integerRowKey(_ value: Int64) -> RowKey
}
```

**Rust:**

```rust
/// The accepted UUID text: exactly 36 bytes, hyphenated, either letter
/// case; None for any other text, including the simple, braced and urn forms.
pub fn parse_uuid_text(text: &str) -> Option<Uuid>
// Re-exported: persistence_kit::parse_uuid_text

/// The spellings a lookup accepts for an id held as text (SPEC D-5): the
/// text as given, then for UUID text its uppercase and lowercase forms,
/// without repeats; any other text, as given only.
pub fn id_spellings_from_text(text: &str) -> Vec<String>
// In row_key_derivation; re-exported: persistence_kit::id_spellings_from_text

/// Returns the RowKey the storage layer assigns to a TEXT-PK row whose id
/// is `string_id`, on every backend. UUID text (`parse_uuid_text`) is
/// returned unchanged; any other string derives a stable UUID via SHA-256.
/// Empty strings fail loud.
pub fn deterministic_row_key(string_id: &str) -> Uuid
// Re-exported: persistence_kit::deterministic_row_key

/// Returns the RowKey of a composite-primary-key row: encoding v1 over
/// `values` for each column of `primary_key`, in declared order; an absent
/// column encodes as Null.
pub fn composite_row_key(primary_key: &[String], values: &BTreeMap<String, TypedValue>) -> Uuid
// In row_key_derivation; re-exported: persistence_kit::composite_row_key

/// Returns the RowKey of a row whose single primary-key column is declared
/// int: integer encoding v1 over `value` (R-375).
pub fn integer_row_key(value: i64) -> Uuid
// Re-exported: persistence_kit::integer_row_key
```

**Composite encoding v1 (both ports produce identical bytes):**

- Input: `DOMAIN || field(v1) || … || field(vn)` over the primary-key columns
  in declared order. A column absent from `values` encodes as Null.
- `DOMAIN` is the ASCII bytes `PersistenceKit.compositeRowKey.v1` followed by
  one `0x00` byte.
- `field(v)` is the tag byte, then the payload length as a big-endian `u64`
  (8 bytes), then the payload.

| Tag | Type | Payload |
|---|---|---|
| `0x00` | Null | empty |
| `0x01` | Bool | 1 byte: `0x00` or `0x01` |
| `0x02` | Int | `i64` big-endian |
| `0x03` | Bitmap | `i64` big-endian |
| `0x04` | Float | `f64` bits big-endian; `-0.0` is written as `+0.0`, every NaN as `0x7FF8000000000000` |
| `0x05` | Text | UTF-8 bytes, no normalisation |
| `0x06` | Blob | raw bytes |
| `0x07` | Uuid | the 16 bytes |
| `0x08` | Timestamp | the milliseconds storage writes (clamped to the round-trip range), `i64` big-endian |
| `0x09` | Json | raw bytes |
| `0x0A` | Hlc | `physicalTime` `i64`, `logicalCount` `i32`, `nodeID` `i32`, each big-endian (16 bytes; not the lossy packed form) |
| `0x0B` | Fingerprint | `block0`, `block1`, `block2`, `block3`, each `u64` big-endian (32 bytes) |
| `0x0C` | Array | the concatenation of `field(element)` for each element |

- Key: the first 16 bytes of SHA-256 of the input, with byte 6 set to
  `(b & 0x0F) | 0x50` and byte 8 to `(b & 0x3F) | 0x80` (version 5, RFC 4122
  variant), the same bit placement as `deterministicRowKey`.

Cross-port vectors (asserted in both ports' tests):
- V1: primary key `["a", "b"]`, values `a = .text("a:b")`, `b = .text("c")`:
  `f034aecf-4a88-53b0-ab87-312a99011d76`.
- V6: primary key `c00` … `c12`, one value of each tag in table order:
  `.null`, `.bool(true)`, `.int(-2)`, `.bitmap(5)`, `.float(1.5)`, `.text("é")`,
  `.blob([0x00, 0xFF])`, `.uuid(00112233-4455-6677-8899-aabbccddeeff)`,
  `.timestamp(1700000000123)`, `.json({"k":1})`, `.hlc(physical 1700000000123,
  logical 7, node 3)`, `.fingerprint(1, 2, 3, 4)`, `.array([.int(1), .text("z")])`:
  `0109efb7-da05-5c36-8271-b9bca25f0946`.
- V7 (pins the timestamp clamp): primary key `["a", "b"]`, values
  `a = .timestamp(1000000000000000)`, `b = .timestamp(-1000000000000000)`, and
  the bounds `a = .timestamp(253402300799999)`, `b = .timestamp(-62135596800000)`,
  both: `7ce471ce-9dc1-5ecc-9fee-bb48274e4b96`.

**Integer encoding v1 (both ports produce identical bytes, R-375):**

- Input: the ASCII bytes `PersistenceKit.integerRowKey.v1`, one `0x00` byte,
  then the value as 8 bytes big-endian (two's complement).
- Key: the first 16 bytes of SHA-256 of the input, with the same version 5
  and RFC 4122 variant bits as `compositeRowKey`.

Cross-port vectors (asserted in both ports' tests):

| Value | Key |
|---|---|
| `0` | `5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea` |
| `1` | `24645161-17d4-5be8-bc7b-3721c9a75bc5` |
| `-1` | `2506ca0c-6230-5fc6-bab0-735ca1f709a4` |
| `42` | `052187c2-1ba7-5b50-95dd-f38323c2229a` |
| `Int64.min` / `i64::MIN` | `4a919fb4-3264-59f9-b57d-5c9439bb7213` |
| `Int64.max` / `i64::MAX` | `689af5fc-c45f-595b-965c-ae839ec6010d` |

**Example: LocusKit audit event for a kg_facts row:**

```swift
// Derive the kg_facts row's RowKey without inserting:
let rowId = RowKeyDerivation.deterministicRowKey(from: fact.id)
// Use rowId in an AuditEvent.
```

### ISO8601: the canonical timestamp codec (SPEC I-3)

The one timestamp writer and parser of the SQLite and PostgreSQL backends,
public so that kits keeping timestamps in text columns of their own use it
too (LocusKit's manifest dates, LOCUSKIT_SPEC I-7). There is no second parser.
- SQLite writes `string(from:)` as text.
- PostgreSQL binds `epochMilliseconds(from:)` as a native TIMESTAMPTZ of
  exactly `ms * 1000` microseconds, and reads a TIMESTAMPTZ back as
  `date(epochMilliseconds:)` of its microseconds floored to the millisecond,
  so the `Date` is bit-identical to the one SQLite reads from text. A stored
  millisecond outside [`minRoundTripMilliseconds`, `maxRoundTripMilliseconds`]
  (`±infinity` included) is refused with `StorageError.corruptStoredValue`
  naming the table, the column and the stored value (SPEC I-3); Rust's reader
  applies the same range with `MIN_ROUND_TRIP_MS` / `MAX_ROUND_TRIP_MS` and
  raises `StorageError::CorruptStoredValue` with the same stored text.

**Swift** (PersistenceKit core, `ISO8601.swift`):

```swift
public enum ISO8601 {
    /// 0001-01-01T00:00:00.000Z in epoch ms (-62135596800000): the write
    /// clamp's floor and the lowest millisecond a PostgreSQL read accepts.
    /// Rust twin: `timestamp::MIN_ROUND_TRIP_MS`.
    public static let minRoundTripMilliseconds: Int64
    /// 9999-12-31T23:59:59.999Z in epoch ms (253402300799999): the write
    /// clamp's ceiling and the highest millisecond a PostgreSQL read accepts.
    /// Rust twin: `timestamp::MAX_ROUND_TRIP_MS`.
    public static let maxRoundTripMilliseconds: Int64
    /// The epoch millisecond SQLite and PostgreSQL store for `date` (InMemory
    /// keeps the written value):
    /// floor((timeIntervalSinceReferenceDate + 978307200) * 1000 + 0.5),
    /// clamped to [0001-01-01T00:00:00.000Z, 9999-12-31T23:59:59.999Z].
    /// A NaN date gives 0 (the epoch). Each clamp logs a warning. Never traps.
    public static func epochMilliseconds(from date: Date) -> Int64
    /// `YYYY-MM-DDTHH:MM:SS.fffZ`, UTC, proleptic Gregorian, of
    /// `epochMilliseconds(from:)`. Rust twin for epoch seconds:
    /// `timestamp::format_iso8601_epoch_seconds`.
    public static func string(from date: Date) -> String
    /// `YYYY-MM-DDTHH:MM:SSZ` of `millis` clamped to [0001-01-01T00:00:00.000Z,
    /// 9999-12-31T23:59:59.999Z] (a warning is logged when it clamps), floored
    /// to its second (euclidean): -1 ms is 1969-12-31T23:59:59Z. Four-digit
    /// year, proleptic Gregorian, no `Double`. `date(from:)` reads it back to
    /// the floored instant. Rust twin: `timestamp::format_iso8601_whole_seconds`.
    public static func wholeSecondString(epochMilliseconds millis: Int64) -> String
    /// The `Date` the reader gives an epoch millisecond: the whole Unix
    /// second (floor) moved to the reference-date scale, plus the 0...999
    /// millisecond. Bit-identical to `date(from:)` of the same millisecond's
    /// text; `epochMilliseconds(from:)` recovers `millis` exactly within the
    /// round-trip bounds. Not clamped or range-checked; the PostgreSQL
    /// reader refuses a millisecond outside the round-trip bounds before it
    /// calls this.
    public static func date(epochMilliseconds millis: Int64) -> Date
    /// Parse the one accept set (SPEC I-3): `YYYY-MM-DDTHH:MM:SS`, an
    /// optional fraction of any length, then `Z` or `+hh:mm` / `-hh:mm`
    /// (applied), a real proleptic Gregorian clock time, second 60 only
    /// before `Z`. Hand-parsed; no `ISO8601DateFormatter`. `nil` for every
    /// other text, as Rust `parse_iso8601`.
    public static func date(from string: String) -> Date?
}
```

**Rust** (`persistence_kit::timestamp`, public). The kits above
PersistenceKit format and parse their text dates through it: the LocusKit
manifest, recall and tunnel-ledger dates, the GeniusLocusKit recall-window
bounds, and the GeniusLocusKit grant date reads. The GeniusLocusKit grant
writer stores native timestamps (`TypedValue::Timestamp`), which SQLite and
PostgreSQL write through the same clamp; InMemory keeps the written value.

```rust
pub mod timestamp {
    /// 0001-01-01T00:00:00.000Z and 9999-12-31T23:59:59.999Z in epoch ms:
    /// the write clamp, and the range a PostgreSQL TIMESTAMPTZ read accepts
    /// (SPEC I-3). Swift twins: `ISO8601.minRoundTripMilliseconds` /
    /// `maxRoundTripMilliseconds`.
    pub const MIN_ROUND_TRIP_MS: i64;
    pub const MAX_ROUND_TRIP_MS: i64;
    /// Clamp epoch ms to [MIN_ROUND_TRIP_MS, MAX_ROUND_TRIP_MS], warning on
    /// stderr when it had to. Twin of the clamp in `epochMilliseconds(from:)`.
    pub fn clamp_round_trip_ms(ms: i64) -> i64;
    /// `YYYY-MM-DDTHH:MM:SS.fffZ` of the clamped value. Twin of `string(from:)`.
    pub fn format_iso8601(ms: i64) -> String;
    /// `YYYY-MM-DDTHH:MM:SSZ` of the clamped value floored to its second
    /// (euclidean). The LocusKit tunnel review ledger's form. Swift's twin is
    /// `ISO8601.wholeSecondString(epochMilliseconds:)`, which writes the same
    /// bytes; LocusKit's Swift ledger still formats through
    /// `TunnelReviewLedger.isoTimestamp`.
    pub fn format_iso8601_whole_seconds(ms: i64) -> String;
    /// `format_iso8601` of floor(((secs - 978307200) + 978307200) * 1000 + 0.5)
    /// in f64: Unix seconds to the reference date and back, then rounded half
    /// up to the ms. NaN writes the epoch (warning on stderr); +inf and -inf
    /// clamp to 9999-12-31T23:59:59.999Z and 0001-01-01T00:00:00.000Z. Twin of
    /// `string(from:)` for a `Date` built with `Date(timeIntervalSince1970:)`;
    /// the shared fixture `Tests/Conformance/timestamp_epoch_seconds.tsv` pins both ports.
    pub fn format_iso8601_epoch_seconds(secs: f64) -> String;
    /// The one accept set (SPEC I-3) to epoch ms: canonical, whole-second,
    /// any fraction length floored to the ms, `Z` or `+hh:mm` / `-hh:mm`
    /// applied, second 60 only before `Z`. `None` for every other text.
    /// Twin of `date(from:)`.
    pub fn parse_iso8601(s: &str) -> Option<i64>;
}
```

`postgres::timestamp_param` (the TIMESTAMPTZ bind) stays crate-private.
`TypedValue::Timestamp` carries integer epoch milliseconds.

### SQLQuoting: the one SQL quoter (SPEC I-21a)

The one quoter of every backend, public so that kits and apps writing their
own SQL quote through it rather than carrying a copy. Each wraps the text and
doubles every quote **Unicode scalar** in it, so a quote followed by a
combining mark (`'` + U+0301) is doubled too. It quotes; it does not
validate. A column name still goes through `validateSQLIdentifier` /
`validate_sql_identifier`, and a declared table, column or index name through
`validateTableNames` at registration (SPEC I-21, R-85). A name that has passed
the check holds no quote, so the identifier quoter's doubling changes nothing for
it. Both ports return the same bytes for the same input (`SQLQuotingTests`,
`quote_scalar_doubling_tests`).

**Swift** (PersistenceKit core, `SQLQuoting.swift`):

```swift
public enum SQLQuoting {
    /// `text` wrapped in `'`, every `'` scalar doubled; `"` left as is.
    public static func stringLiteral(_ text: String) -> String
    /// `name` wrapped in `"`, every `"` scalar doubled; `'` left as is.
    public static func identifier(_ name: String) -> String
}
```

**Rust** (`sql_quoting.rs`, re-exported from the crate root):

```rust
/// `text` wrapped in `'`, every `'` doubled. Twin of `SQLQuoting.stringLiteral`.
pub fn quote_string_literal(text: &str) -> String;
/// `name` wrapped in `"`, every `"` doubled. Twin of `SQLQuoting.identifier`.
pub fn quote_identifier(name: &str) -> String;
```

| Input | `stringLiteral` / `quote_string_literal` | `identifier` / `quote_identifier` |
|---|---|---|
| `it's` | `'it''s'` | `"it's"` |
| `a"b` | `'a"b'` | `"a""b"` |
| `'` + U+0301 | `'''` + U+0301 + `'` | `"'` + U+0301 + `"` |

### validateSQLIdentifier: the one SQL identifier validator (SPEC I-21, R-85)

One validator per port, called by every backend, by the write paths and by the
dataset store. No other SQL identifier validator exists. Rule: non-empty; the
first Unicode scalar is in `[A-Za-z_]`; every further scalar is in
`[A-Za-z0-9_]`. ASCII only, so `"\u{e9}"` and `"\u{FF41}"` are refused, as are
`""`, `9a`, `a-b`, `a b`, `a"b` and `a.b`. A refused name throws
`StorageError.invalidIdentifier` with the input as `name`.

**Swift** (PersistenceKit core, `SQLIdentifierValidator.swift`):

```swift
/// Throws `StorageError.invalidIdentifier(name:)` unless `name` is a safe SQL identifier.
public func validateSQLIdentifier(_ name: String) throws
```

**Rust** (`error.rs`, re-exported from the crate root):

```rust
/// Returns `StorageError::InvalidIdentifier { name }` unless `name` is a safe SQL identifier.
/// Twin of `validateSQLIdentifier`.
pub fn validate_sql_identifier(name: &str) -> StorageResult<()>;
```

### validateProjectedColumns: the declaration check for projected reads (SPEC I-3b, S-190)

One pure check per port, beside the identifier validator. Each row store's
projected read calls it, with the table's declared set, before it adds the
protected key metadata to the select list and before any SQL is issued. In
Rust, the SQLite and PostgreSQL row stores reach it through `check_projected_read`
(`rust/src/schema.rs`), which passes the declared set to
`validate_projected_columns`; the Rust InMemory row store calls
`validate_projected_columns` directly with the same declared set. The dataset
`queryRows` with a non-empty list calls it twice on every backend: first with no
declared set, so identifier syntax is checked before schema discovery, then with
the declared set it resolves, before the row SELECT. The declared set is the
declaration's `columns` names plus its `generatedColumns` names; a dataset's
declared set is the one SPEC B-18 defines per backend. A PostgreSQL or InMemory
dataset with zero declared columns refuses every non-empty name, in both ports
(SPEC B-18). The declaration machinery adds no implicit column. Order of
checks: an empty `columns` list returns at once (a full read, not checked); the
table name, then each column name in caller order, must pass the identifier rule
(`invalidIdentifier`); a `declared` value that is nil or None (the table has no
declaration) returns with no further check; otherwise the first column in caller
order that `declared` does not hold raises `undeclaredColumn`.

**Swift** (PersistenceKit core, `validateProjectedColumns.swift`):

```swift
/// Throws `StorageError.invalidIdentifier` for a malformed table or column name, then
/// `StorageError.undeclaredColumn(table:column:)` for the first column in `columns` that
/// `declared` does not hold. `declared` is nil when the table has no declaration; an empty
/// `columns` list returns at once.
public func validateProjectedColumns(table: String, columns: [String], declared: Set<String>?) throws
```

**Rust** (`error.rs`, re-exported from the crate root):

```rust
/// Returns `StorageError::InvalidIdentifier { name }` for a malformed table or column name,
/// then `StorageError::UndeclaredColumn { table, column }` for the first column in `columns`
/// that `declared` does not hold. Twin of `validateProjectedColumns`.
pub fn validate_projected_columns(table: &str, columns: &[String], declared: Option<&std::collections::HashSet<String>>) -> StorageResult<()>;
```

Declared table, column and index names are checked once, at registration, by
`validateTableNames` / `validate_table_names` (§ 2, Schema declaration). The row
sites (insert, upsert, update and queryProjected) re-validate the table and
column names before they build SQL (SPEC I-21), and the dataset store checks its
column names through this seam (SPEC I-24). Each SQL site that uses a declared
name quotes it with `SQLQuoting.identifier` / `quote_identifier`.

### redactPostgresSecrets: the one PostgreSQL connection-string redactor (SPEC, PostgreSQL connection-string redaction bullet)

One pure function per port. It returns `text` with the connection string and its
password replaced by `[REDACTED]` in every form the SPEC's redaction bullet names.
The PostgreSQL backend calls it on every error it returns. A host that prints its
own text built from the connection string calls it too. No other kit keeps a
redactor or a forwarder. The two ports take the connection string differently:
Swift takes `String?` and Rust takes `&str`. Swift `nil`, and an empty string in
either port, mean there is no secret, and the text comes back unchanged. Both
ports pass the shared redaction vectors.

**Swift** (PersistenceKit core, `redactPostgresSecrets.swift`):

```swift
/// Returns `text` with the PostgreSQL connection string and its password replaced by `[REDACTED]`.
public func redactPostgresSecrets(_ text: String, connectionString: String?) -> String
```

**Rust** (`postgres_redaction/redact_postgres_secrets.rs`, re-exported from the crate root):

```rust
/// Returns `text` with the PostgreSQL connection string and its password replaced by `[REDACTED]`.
/// Twin of `redactPostgresSecrets`.
pub fn redact_postgres_secrets(text: &str, connection_string: &str) -> String;
```

## § 4: Errors

```swift
public enum StorageError: Error, Sendable, Equatable, CustomStringConvertible {
    case notAPersistenceKitStore(location: String)
    case backendUnavailable(reason: String)
    case schemaMismatch(expected: Int, actual: Int)
    case migrationFailed(version: Int, reason: String)
    case constraintViolation(detail: String)
    case poolExhausted(timeout: TimeInterval)
    case transactionConflict(detail: String)
    /// The block's transaction ended after a failed statement: SQLite rolled
    /// it back underneath the block, or a PostgreSQL statement in it failed and
    /// the server aborted it. Later operations and the COMMIT are refused
    /// (SPEC B-2c).
    case transactionEnded(detail: String)
    case typeMismatch(column: String, expected: ColumnType, actual: String)
    case rowNotFound(table: String, key: String)
    case duplicateKey(table: String, key: String)
    case invalidQuery(detail: String)
    case appendOnlyViolation(table: String)
    /// Also the R-93 refusal: an absent or zero-length estate or shard path beside
    /// its `.pre-encryption` aside, carrying the EstateEncryption guard's message
    /// verbatim. Nothing is written (SPEC R-93, R-123, § 7).
    case backendError(underlying: String)
    case corruptStoredValue(table: String, column: String, storedText: String)
    case invalidConfiguration(reason: String)
    case featureGated(feature: String)
    /// A SQL identifier (a caller-supplied column or table name, or a declared
    /// table, column or index name) contains characters outside
    /// `[A-Za-z_][A-Za-z0-9_]*`. Thrown by insert, upsert, update, and
    /// queryProjected before any SQL is constructed, and by open, openExisting,
    /// migrate and migrateSchema for any declared name, or any name a migration
    /// operation carries, before any SQL runs, and by tableExists for the name it
    /// is given, before any SQL runs (SPEC I-21, R-85, B-32).
    case invalidIdentifier(name: String)
    /// A projected read (a non-empty column list, on a row store or a dataset
    /// `queryRows`) names a column the table's declaration does not declare. On a
    /// row store the read fails before any SQL is issued or any row is read,
    /// strict and lenient alike (SPEC I-3b, S-190). On a dataset `queryRows` it
    /// fails before the row SELECT, after any catalog read the declared set needs
    /// (SPEC B-18). The first undeclared name in caller order is reported;
    /// identifier syntax is checked first and raises `invalidIdentifier`.
    case undeclaredColumn(table: String, column: String)
    /// SQLite initialisation failed in this process; every routed open is
    /// refused until restart, before any handle exists (SPEC B-12, R-272).
    case sqliteInitializeFailed(rc: Int32)

    /// The SQLite-initialisation refusal uses EstateEncryption's pinned text, and
    /// `undeclaredColumn` uses the pinned projected-read text (§ 4 below). Every
    /// other case renders the shared Rust Display text (PERSISTENCEKIT_SPEC,
    /// StorageError text), pinned by Tests/Conformance/storage_error_text.tsv in
    /// both ports.
    public var description: String { get }
}

/// The payload-free class of a StorageError case: one case per StorageError
/// case, of the same name (22 cases). PERSISTENCEKIT_SPEC, StorageError class.
public enum StorageErrorClass: Equatable, Hashable, Sendable { /* 22 cases */ }

extension StorageError {
    /// The class of this case: one exhaustive switch, no default arm.
    public var errorClass: StorageErrorClass { get }
}
```

**Rust:**

```rust
pub enum StorageError {
    BackendUnavailable { reason: String },
    NotAPersistenceKitStore { location: String },
    SchemaMismatch { expected: i32, actual: i32 },
    MigrationFailed { version: i32, reason: String },
    ConstraintViolation { detail: String },
    PoolExhausted { timeout_secs: f64 },
    TransactionConflict { detail: String },
    /// The block's transaction ended after a failed statement: SQLite rolled
    /// it back underneath the block, or a PostgreSQL statement in it failed and
    /// the server aborted it. Later operations and the COMMIT are refused
    /// (SPEC B-2c).
    TransactionEnded { detail: String },
    TypeMismatch { column: String, expected: ColumnType, actual: String },
    RowNotFound { table: String, key: String },
    DuplicateKey { table: String, key: String },
    InvalidQuery { detail: String },
    AppendOnlyViolation { table: String },
    /// Also the R-93 refusal: an absent or zero-length estate or shard path beside
    /// its `.pre-encryption` aside, carrying the EstateEncryption guard's message
    /// verbatim. Nothing is written (SPEC R-93, R-123, § 7).
    BackendError { underlying: String },
    CorruptStoredValue { table: String, column: String, stored_text: String },
    InvalidConfiguration { reason: String },
    FeatureGated { feature: String },
    /// A SQL identifier (a caller-supplied column or table name, or a declared
    /// table, column or index name) contains characters outside
    /// `[A-Za-z_][A-Za-z0-9_]*`. Returned by insert, upsert, update, and
    /// query_projected before any SQL is constructed, and by open, open_existing,
    /// migrate and migrate_schema for any declared name, or any name a migration
    /// operation carries, before any SQL runs, and by table_exists for the name it
    /// is given, before any SQL runs (SPEC I-21, R-85, B-32).
    InvalidIdentifier { name: String },
    /// A projected read (a non-empty column list, on a row store or a dataset
    /// `query_rows`) names a column the table's declaration does not declare. On a
    /// row store the read fails before any SQL is issued or any row is read,
    /// strict and lenient alike (SPEC I-3b, S-190). On a dataset `query_rows` it
    /// fails before the row SELECT, after any catalog read the declared set needs
    /// (SPEC B-18). The first undeclared name in caller order is reported;
    /// identifier syntax is checked first and raises `InvalidIdentifier`.
    UndeclaredColumn { table: String, column: String },
    /// SQLite initialisation failed in this process; every routed open is
    /// refused until restart, before any connection exists (SPEC B-12, R-272).
    SqliteInitializeFailed { rc: i32 },
}
pub type StorageResult<T> = Result<T, StorageError>;

/// The payload-free class of a StorageError variant: one variant per
/// StorageError variant, of the same name (22 variants), in
/// rust/src/error/storage_error_class.rs. PERSISTENCEKIT_SPEC, StorageError class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StorageErrorClass { /* 22 variants */ }

impl StorageError {
    /// The class of this variant: one exhaustive match, no wildcard arm.
    pub fn error_class(&self) -> StorageErrorClass;
}
```

`sqliteInitializeFailed(rc:)` / `SqliteInitializeFailed { rc }` carries the
recorded SQLite return code as `Int32` / `i32` (R-272, K-463). Swift
`StorageError.description` and Rust `Display` render exactly:

```text
SQLite failed to initialise in this process (rc=<rc>); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened
```

The shared vector is rc 21. This case has no `backend error: ` prefix in Rust;
all other Rust Display arms are unchanged.

`undeclaredColumn(table:column:)` / `UndeclaredColumn { table, column }` renders
exactly the same text in both ports, as Swift `description` and Rust `Display`:

```text
projected read refused: table <table> does not declare column <column>
```

For table `items` and column `ghost` the text is
`projected read refused: table items does not declare column ghost`.

Both names are validated ASCII identifiers before the message is built, so
`table` and `column` are interpolated without quoting. The text has no
`backend error: ` prefix in Rust. Swift's `CustomStringConvertible`
description and Rust's `Display` are one text per case, used by
`String(describing:)`, interpolation and `print`. A quoted payload goes through
EstateEncryption's `quotedForDisplay` / `quoted_for_display`, and neither port uses
reflection or `Debug` in the text (ADR 0296, ADR 0301). Without `CustomDebugStringConvertible`, `String(reflecting:)`,
`debugPrint` and `dump` use that description without the
`PersistenceKit.StorageError.` type qualifier. Both new cases are appended last. Adding a case to the exhaustive public enum (Rust has no
`#[non_exhaustive]`), changing Swift's open entry-point thrown error type and
changing Rust's public open signature to an outer `StorageError` are MAJOR
contract changes; consumers' exhaustive matches must handle the case.

Swift exercises the typed refusal end to end through EstateEncryption's test
seam. Rust exercises the mappers, the rc-21 Display vector and a healthy open
through the PersistenceKit function with its outer error typed `StorageError`.
The initialisation seam is forwarded through PK test support in both ports
(§ 1). Rust's routed-open vectors exercise this forward. Rust's
`storage_open_is_refused_after_a_failed_initialisation` twins Swift's
`storageOpenIsRefusedAfterAFailedInitialisation` through `SqliteStorage::new`:
two opens under one seam assert the typed rc-21 refusal, its pinned text and no
estate file, sidecars or `db.key`. Rust's
`read_only_open_is_refused_after_a_failed_initialisation` twins Swift's
`readOnlyOpenIsRefusedAfterAFailedInitialisation` through `sqlite_open_v2`, and
`ensure_install_key_preserves_sqlite_initialisation_refusal` twins Swift's
`loadOrCreateKeyPreservesSQLiteInitialisationRefusal` through
`ensure_install_key`. Swift's connection reopen and geometry reopen refusal
tests have no Rust twins because Rust has neither path (§ 7, rows "Reopen after
close" and "Reopen after geometry swap"; S-382 item 3). Swift's custody
`createFirstKeyPreservesSQLiteInitialisationRefusal` has no Rust twin: Rust's
`create_install_key` returns EstateEncryption's `MigrationError`, not
`StorageError`, an error-type difference recorded as open (S-382 item 3).
Rust's PersistenceKit open entry point and the `estate_migration` wrappers use
one `estate_encryption_error` mapper (review finding F-2): only EstateEncryption's
`MigrationError::SqliteInitializeFailed { rc }` becomes the typed
`StorageError::SqliteInitializeFailed { rc }`; every other EstateEncryption
error there remains `BackendError { underlying }`. Rust storage opens propagate
the PK function's outer error, not an EstateEncryption error. Rust
`ensure_install_key` returns `BackendUnavailable` for every failure other than
the initialisation refusal, as stated in § 2; SqliteStorage::new's own
install-key load stays `BackendError`. No handle or connection exists on an initialisation refusal;
do not retry in the same process.

Behavioral meaning of each category: SPEC § 6.

## § 5: Conformance test entry points

Build and test go through the repository `Makefile`, from the repository root.

**Swift:**

```
make test-one DIR=packages/kits/PersistenceKit
```

Seven test targets: `PersistenceKitTests` (core value model),
`PersistenceKitConformanceTests`, `PersistenceKitInMemoryTests`,
`PersistenceKitSQLiteTests`, `PersistenceKitPostgreSQLTests`,
`PersistenceKitReplicationTests` (§ 8) and `PersistenceKitDatasetTests`
(the `DatasetStore` round trips on SQLite and InMemory). The shared
`PersistenceKitConformance` library target holds `ConformanceRunner`, which
applies one fixture set to each backend for identical observable results
(SPEC § 7, C-1).

**Rust:**

```
make test-one DIR=packages/kits/PersistenceKit/rust
```

Integration tests live in `rust/tests/` (conformance per backend:
`inmemory_conformance.rs`, `sqlite_conformance.rs`, `postgres_conformance.rs`,
`keyless_conformance.rs`, plus behaviour suites); unit tests sit beside the
code in `src/`.

PostgreSQL live tests read `POSTGRES_TEST_URL` (Swift) and
`PERSISTENCEKIT_PG_URL` (Rust) and decide by one rule in both ports (SPEC
§ 3; R-259 item 4, S-168): a non-empty URL runs the test; with the URL unset
or empty, `POSTGRES_TEST_REQUIRED` set to exactly `1` fails the test, and any
other value skips the live work. Swift cancels the test with `Test.cancel`, so
the runner reports it skipped, not passed. Rust prints a skip line and returns
without asserting; cargo counts the test as passed, so only the skip line records
that it did not run. After `make pg-up`, make runs export
`POSTGRES_TEST_REQUIRED=1` to the tests; a missing or empty URL then fails in
both ports, so a required run cannot pass without a server. Swift decides through
`PostgreSQLTestDatabase.requiredSwitchDecision(url:required:)` (§ 1); Rust
through `persistence_kit::pg_test_support::required_switch_decision`, applied by
`pg_base_url` and `TestDatabase::from_env`, both in
`persistence_kit::pg_test_support` and re-exported by the test target's
`common`. The Rust integration test
`exported_switch_is_public_and_common_delegates_to_it` proves the export beside
`required_switch_decision_vectors` in `tests/pg_required_switch_tests.rs`. The URL variable is a
base URL. Because every open of one database shares the schema
`moot` (SPEC I-9a), each test runs in its own database: a helper in each port
(Swift: the `PersistenceKitPostgreSQLTestSupport` product; Rust:
`persistence_kit::pg_test_support::TestDatabase`) replaces only the database name in the base URL
(userinfo and query string, such as `sslmode`, kept). Swift creates
`moot_test_<pid>_<16 hex>`; the trait queues cleanup without awaiting the DROP
on one process-wide background dropper, with up to 32 concurrent DROPs so they
can share forced checkpoints. `dropAll` first awaits storage closure. A database
whose drop has not finished when the process exits is left for a later
process's first-use sweep, which queues a best-effort DROP only once its pid is
confirmed dead. The first create queues a sweep on
that dropper for pid-qualified names whose pid is confirmed dead (`kill(pid, 0)`
fails with `ESRCH`); live pids, unqueryable pids (`kill` fails otherwise), this
process and names without a pid are untouched.
Every admin connection closes on every path. Direct Swift `drop` still awaits
its DROP. Rust creates `moot_test_<pid>_<32 hex>`; `Drop` queues cleanup on
one process-wide pool of 8 workers without waiting, each reusing one admin
connection for its current base URL and discarding it on error. CREATE DATABASE
draws an admin connection from a process-wide pool keyed by base URL, with at
most 4 idle connections per URL, and retries once on a fresh connection if a
reused one fails. First create queues a sweep on the same
pool. A nonblocking session advisory lock (`0x6d6f6f7464726f70`, "mootdrop")
is held until the sweep's queued DROPs finish, preventing duplicate sweeps
across processes. A busy lock leaves cleanup to the active sweep or a later
process. The sweep considers names matching `^moot_test_[0-9]+_[0-9a-f]+$`. It excludes this
process and confirms a positive pid dead by Swift's rule: `kill(pid, 0)` fails
with `ESRCH`. A live pid and an unqueryable pid (`kill` fails otherwise) keep
their databases. Both ports' pid-qualified names are eligible; names
without a pid are untouched. Cleanup unfinished at process exit is left for
a later process's sweep, which queues a best-effort DROP only for a
confirmed-dead pid. Rust DROP and sweep failures include the debug-form
underlying cause. Both ports use `DROP DATABASE IF EXISTS ... WITH
(FORCE)` best effort. Each port's backend-conformance run uses one database,
resetting its non-system schemas other than `public` before each factory call for an empty estate.
Each port carries the reopen gate: open with estate ID A, write, close, reopen the same database with a new
estate ID B, read the row back; the tables are in `moot` and no `pk_%` schema
exists. Each port also carries a concurrent-open test (Swift
`concurrentOpensOfOneDatabaseAllSucceedOnOneSchema`, Rust
`postgres_concurrent_opens_share_one_estate_schema`) and a unit test, needing
no server, that pins the estate-open lock key to `0x6D6F6F746F70656E` (Swift
`estateOpenLockKeyIsTheSharedMootopenKey`, Rust
`estate_open_lock_key_is_the_shared_mootopen_key`). The reopen gate also
asserts `_storagekit_meta` lives in `moot`; the concurrent-open test also reads
one row per opener back from `moot`. Two more unit tests per port need no
server: the schema names (Swift `estateAndArchiveSchemaNamesAreFixed`, Rust
`estate_and_archive_schema_names_are_fixed`) and the concurrent-creator
tolerance, true for SQLSTATE 23505 and 42P06 and false otherwise (Swift
`concurrentSchemaCreationToleratesOnly23505And42P06` over
`PostgreSQLPool.isConcurrentSchemaCreation(sqlState:)`, Rust
`concurrent_schema_creation_tolerates_only_23505_and_42p06` over
`is_concurrent_schema_creation`).

## § 6: Examples

```swift
import PersistenceKit
import PersistenceKitSQLite

let cfg = EstateConfiguration(
    estateID: estate,
    backend: .sqlite(url: dbURL, busyTimeout: 5.0)     // dates persist as ISO-8601 TEXT
)
let storage = try SQLiteStorage(configuration: cfg)

// Declare a tiny append-only audit table with a generated state cluster.
let schema = SchemaDeclaration(
    kitID: "LocusKit",
    version: 1,
    tables: [
        TableDeclaration(
            name: "drawers",
            columns: [.uuid("id"), .bitmap("adjective_bitmap"), .timestamp("created_at")],
            primaryKey: ["id"],
            generatedColumns: [
                GeneratedColumn(name: "state_cluster", type: .int,
                    expression: .bitAnd(.column("adjective_bitmap"), .literal(0xF)))
            ]
        )
    ],
    indices: [IndexDeclaration(name: "ix_state", table: "drawers", columns: ["state_cluster"])]
)
try await storage.open(schema: schema)

// Atomic capture: row + audit event commit together (SPEC B-2).
try await storage.transaction { txn in
    _ = try await txn.rowStore.insert(table: "drawers", values: row)
    try await txn.auditLog.append(event)
}
```

## § 7: Swift/Rust Concordance

The following types ship in both ports with equivalent semantics. The Rust
names follow Rust conventions (snake_case fields, `snake_case()` methods);
the Swift names follow Swift conventions (camelCase, dot-syntax initializers).

Every public type documented in § 2 ships in both ports with equivalent
semantics, except those the Rust-only and Swift-only tables below name,
proven by the shared backend conformance suite: one fixture set
(schema, row, predicate, vector, audit, blob, transaction, generated-column,
and append-only fixtures) is applied to all three backends in each port and
must yield identical observable results. Closed value-model and predicate
types additionally carry mirrored unit suites in each port.

Two shape rules recur across the surface. "async/sync seam" means the Swift
side is `async throws` while the Rust side is synchronous `StorageResult<T>`:
the sanctioned no-async-runtime parity seam declared in § 1. "name idiom"
means a Swift↔Rust spelling difference only (e.g. `SQLiteStorage` ↔
`SqliteStorage`, errors surfaced via `throws` ↔ a `StorageResult` alias).
A handful of types differ by more than spelling: the Rust `transaction` is
non-generic for object-safety (see § 2); the replication module's
dirty-tracking helpers are Swift `actor`s on one side and owned-state structs
(`Mutex<HashSet<…>>`) on the other; and the blob dirty-key accumulator is named
`BlobDirtySet` (Swift) and `BlobDirtyAccumulator` (Rust). In every case the
observable behaviour is identical.

No PersistenceKit storage type is an Apple-platform binding: all three
backends (InMemory, SQLite, PostgreSQL) and the crypto seam ship in both
ports. The Rust port's external crates are the eight listed in § 1 (`uuid`,
`rusqlite`, `chrono`, `postgres`, `aes-gcm`, `postgres-native-tls`,
`native-tls`, `libc`); `aes-gcm` is the recorded C-1 exception. The one
Apple-platform type is `KeychainKeyStore` (Swift key source; the Rust key
source is the `db.key` file, loaded with `load_install_key`), listed under
Swift-only types below.

Two types appear as `rust-only` in the concordance audit because the Swift
declarations use `public indirect enum` and the audit regex only matches
`public enum`: `StoragePredicate` and `GeneratedExpression` are both public
in Swift and Rust; the `indirect` keyword is a recursive-enum qualifier, not
a visibility modifier. The rows below document these as the swift+rust types
they are.

`StorageReplicator` is Swift-only: the Rust port exposes the
same replication operations as free functions (`replicate`, `flush`, `hydrate`)
in `replication.rs`, not as a named namespace type. The `DirtyKey` type is
Rust-only: the Swift implementation uses an internal (non-`public`) `DirtyKey`
struct in `DirtyKey.swift`.

### Core protocol and value types

| Swift | Rust | Notes |
|---|---|---|
| `Storage` (protocol) | `Storage` (trait) | Top-level backend protocol/trait. Swift: `async throws` methods. Rust: synchronous `StorageResult<T>`, sanctioned async/sync seam (§ 1). |
| `StorageTransaction` (protocol) | `StorageTransaction` (trait) | Transaction handle carrying `rowStore`, `blobStore`, `auditLog`. Rust `transaction` is non-generic (object-safety; block returns `StorageResult<()>`). |
| `IsolationLevel` | `IsolationLevel` | Three cases: `readCommitted`/`ReadCommitted`, `repeatableRead`/`RepeatableRead`, `serializable`/`Serializable`. |
| `RowStore` (protocol) | `RowStore` (trait) | Typed row I/O. Core: `insert`, `upsert`, `update`, `delete`, `query`, `count`. Column-projecting: `query(columns:)` / `query_projected` (`nil` or an empty list = full read; a non-empty list naming a column the declaration does not declare is refused with `undeclaredColumn`; SPEC I-3b). Corrupt-skip: `querySkipCorrupt(columns:)` / `query_skip_corrupt`, `query_projected_skip_corrupt`. No explicit transaction bracket in either port: a multi-write unit is the `Storage.transaction` block (SPEC B-2a). As-of temporal (gated: `featureGated("asOfQuery")` for any `AsOf` coordinate): `query(asOf:)` / `query_as_of`, `query(columns:asOf:)` / `query_projected_as_of`, `querySkipCorrupt(columns:asOf:)` / `query_skip_corrupt_as_of`. Swift `async throws` / Rust synchronous `StorageResult`. |
| `InList` + `RowStore.queryIn` / `updateIn` / `deleteIn` (extension) | `IN_LIST_CHUNK_SIZE`, `in_list_chunks`, `query_in_chunks`, `update_in_chunks`, `delete_in_chunks` (free functions) | Bounded `IN (...)` lists, 900 values per statement, merged (SPEC B-22). Swift extends `RowStore`; Rust takes `&dyn RowStore` because a trait default method cannot be generic over the store. |
| `RowKey` (typealias `UUID`) | `RowKey` (type alias `uuid::Uuid`) | Primary key type. |
| `RowStore.countGrouped(table:groupBy:where:)` | `RowStore::count_grouped` | One `RowGroupCount` per matching key, nil first, then ascending UTF-8 bytes (SPEC B-4a). |
| `GroupKey` | `GroupKey` | `column` / `Column` or `asciiLowercased` / `AsciiLowercased`; `column` / `column()` gives the column name. |
| `RowGroupCount` | `RowGroupCount` | `key: String?` / `Option<String>`, `count: Int` / `usize`. |
| `StorageRow` | `StorageRow` | `values: [String: TypedValue]` / `BTreeMap<String, TypedValue>`. |
| `RowHandle` | `RowHandle` | `table: String`, `key: RowKey`. |
| `BlobStore` (protocol) | `BlobStore` (trait) | Opaque byte I/O. `put`, `get`, `delete`, `exists`, `size`, `listKeys`/`list_keys`. |
| `BlobKey` (typealias `String`) | `BlobKey` (type alias `String`) | Blob key type. |
| `validateSQLIdentifier(_:)` (free func) | `validate_sql_identifier` (free fn, `error.rs`) | The one SQL identifier validator (SPEC I-21). Throws/returns `StorageError.invalidIdentifier`. Every backend, the write paths and the dataset store call it. |
| `validateProjectedColumns(table:columns:declared:)` (free func) | `validate_projected_columns` (free fn, `error.rs`) | The one projected-read declaration check (SPEC I-3b, S-190). Throws/returns `StorageError.invalidIdentifier` for a malformed name, then `StorageError.undeclaredColumn` for the first undeclared column in caller order. Each row store's projected read calls it before any SQL is issued. The dataset `queryRows` calls it, first with no declared set and then with the declared set, before the row SELECT. |
| `SchemaDeclaration.validateTableNames()` | `SchemaDeclaration::validate_table_names` | Name check over declared tables, columns and indices and over every migration operation's names, called first by every registration entry on every backend (SPEC I-21, R-85). Throws at the first failing name. After the walk, checks the kit ID and throws `constraintViolation` for an invalid one. |
| `AuditLog` (protocol) | `AuditLog` (trait) | Append-only HLC-ordered audit. `append`, `appendBatch`/`append_batch`, `iterate`, `eventsForRow`/`events_for_row`, `count`. Rust also requires `row_ids_with_audit_verbs`, which has no Swift twin. |
| `StorageObserver` (protocol) | `StorageObserver` (trait) | Change notification. `observe(table:events:)` / `observe(table, events)`, `observeBlobs`/`observe_blobs`, `observeDirtyChain`/`observe_dirty_chain`. Swift returns `AsyncStream<…>`; Rust returns `mpsc::Receiver<…>` (`observe` wrapped in `StorageResult`): sanctioned seam. |
| `StorageEvent` | `StorageEvent` | Three cases: `insert`/`Insert`, `update`/`Update`, `delete`/`Delete`. |
| `TableChange` | `TableChange` | Row change notification: `table`, `event`, `rowKey`/`row_key`, `values`, `hlc`, `origin`, `changedColumns`/`changed_columns` (SPEC B-19, B-20). |
| `BlobEvent` | `BlobEvent` | Two cases: `put`/`Put`, `delete`/`Delete`. |
| `BlobChange` | `BlobChange` | Blob change notification: `key`, `event`, `bytes`. `bytes` is `Data?`/`Option<Vec<u8>>`; carries payload on `put`, nil/None on `delete`. |
| `NoOpObserver` | `NoOpObserver` | Empty-stream `StorageObserver` conformer for an observer that delivers nothing; used by no persisted backend. |
| `TypedValue` | `TypedValue` | Closed value enum: `null`/`Null`, `bool`/`Bool`, `int`/`Int`, `bitmap`/`Bitmap`, `float`/`Float`, `text`/`Text`, `blob`/`Blob`, `uuid`/`Uuid`, `timestamp`/`Timestamp`, `json`/`Json`, `hlc`/`Hlc`, `fingerprint`/`Fingerprint`, `array`/`Array`. Case-for-case identical. |
| `Column` | `Column` | `table: String`, `name: String`. |
| `ColumnType` | `ColumnType` | Eleven cases: `uuid`, `bitmap`, `text`, `timestamp`, `float`, `int`, `bool`, `blob`, `json`, `hlc`, `fingerprint`. |
| `StoragePredicate` | `StoragePredicate` | Closed predicate algebra. Swift: `public indirect enum` (recursive). Rust: `pub enum`. Same cases: `and`/`And`, `or`/`Or`, `not`/`Not`, `isTrue`/`IsTrue`, `isFalse`/`IsFalse`, comparisons, bitmap predicates. The audit regex misses Swift `indirect`: this is a known regex limitation, not a parity gap. |
| `OrderDirection` | `OrderDirection` | Two cases: `ascending`/`Ascending`, `descending`/`Descending`. |
| `OrderClause` | `OrderClause` | `column: Column`, `direction: OrderDirection`. |
| `SchemaDeclaration` | `SchemaDeclaration` | Schema manifest: `kitID`/`kit_id`, `version`, `tables`, `indices`, `migrations`. |
| `TableDeclaration` | `TableDeclaration` | Table manifest: `name`, `columns`, `primaryKey`/`primary_key`, `uniqueConstraints`/`unique_constraints`, `generatedColumns`/`generated_columns`, `appendOnly`/`append_only`. Column-role lookups: `createdHlcColumn: String?` / `created_hlc_column(&self) -> Option<&str>` and `tombstonedHlcColumn: String?` / `tombstoned_hlc_column(&self) -> Option<&str>` return the name of the first column declared with role `createdHlc`/`CreatedHlc` or `tombstonedHlc`/`TombstonedHlc`, or `nil`/`None`; `supportsAsOfFilter: Bool` / `supports_as_of_filter(&self) -> bool` is true when the table declares a `createdHlc`/`CreatedHlc` column (a tombstone column is not required). The flag reports the column roles only: as-of reads still return `featureGated("asOfQuery")` / `StorageError::FeatureGated`. |
| `ColumnDeclaration` | `ColumnDeclaration` | Column manifest: `name`, `type`/`col_type`, `nullable`, `defaultValue`/`default_value`, `role: ColumnRole?`/`role: Option<ColumnRole>`. |
| `ColumnRole` | `ColumnRole` | Semantic role for temporal filtering (the node-integrity contract §15). Two cases: `createdHlc`/`CreatedHlc`, `tombstonedHlc`/`TombstonedHlc`. |
| `IndexDeclaration` | `IndexDeclaration` | Index manifest: `name`, `table`, `columns`, `unique`, `predicate` (partial index; `predicateSQL()` / `predicate_sql()`), `collation: IndexCollation?` / `collation: Option<IndexCollation>` (Swift: defaulted `collation:` init parameter; Rust: `with_collation(_)`). |
| `IndexCollation` | `IndexCollation` | Closed index-collation set, one case: `byteOrder` / `ByteOrder` (PostgreSQL `COLLATE "C"` on Text key columns, SPEC B-25). |
| `Migration` | `Migration` | Schema migration step: `fromVersion`/`from_version` (Int/i32), `toVersion`/`to_version` (Int/i32), `operations` ([SchemaOperation]/Vec<SchemaOperation>). |
| `BulkWriteOptions` | `BulkWriteOptions` | Options of a bulk-write bracket, `withBulkWrites(options:_:)` / `with_bulk_writes_options`: `relaxesDurability`/`relaxes_durability` (false by default); `.durable`/`DURABLE`, `.relaxedDurability`/`RELAXED_DURABILITY` (SPEC B-24). |
| WalCheckpointMode / WalCheckpointResult | WalCheckpointMode / WalCheckpointResult | Mode and row of checkpointWAL(mode:) / checkpoint_wal: passive/Passive, truncate/Truncate; busy (Bool/bool), log, checkpointed (Int/i64); .noWAL/NO_WAL = (false, -1, -1) (SPEC B-24). |
| `SchemaKitRenameOutcome` | `SchemaKitRenameOutcome` | Result of `renameSchemaKit(from:to:)` / `rename_schema_kit`: `renamed(version:)`/`Renamed { version }`, `noRow`/`NoRow`, `conflict(oldVersion:newVersion:)`/`Conflict { old_version, new_version }` (SPEC I-7a). |
| `SchemaOperation` | `SchemaOperation` | Closed migration-operation enum: `createTable`/`CreateTable`, `dropTable`/`DropTable`, `addColumn`/`AddColumn`, `dropColumn`/`DropColumn`, `renameColumn`/`RenameColumn`, `addIndex`/`AddIndex`, `dropIndex`/`DropIndex`, `custom(sqlite:postgresql:)`/`Custom{sqlite,postgresql}` (per-backend SQL escape hatch), `rebuildTable(name:)`/`RebuildTable{name}` (rebuild a table to its current declaration; the constraint path for a column that shipped nullable and is now NOT NULL). |
| `GeneratedColumn` | `GeneratedColumn` | Computed column: `name`, `type`/`col_type`, `expression`. |
| `GeneratedExpression` | `GeneratedExpression` | Integer expression algebra. Swift: `public indirect enum` (recursive). Rust: `pub enum`. Same cases: `column`/`Column`, `literal`/`Literal`, `bitAnd`/`BitAnd`, `bitOr`/`BitOr`, `bitXor`/`BitXor`, `shiftRight`/`ShiftRight`, `shiftLeft`/`ShiftLeft`, `equal`/`Equal`, `notEqual`/`NotEqual`. Audit regex limitation as for `StoragePredicate`. |
| `EstateConfiguration` | `EstateConfiguration` | See EstateConfiguration field parity table below. |
| `BackendConfiguration` | `BackendConfiguration` | Three cases: `sqlite(url:busyTimeout:)`/`Sqlite{…}`, `postgresql(…)`/`Postgresql{…}`, `inMemory`/`InMemory`. |
| `NovelTokenTaggerChoice` | `NovelTokenTaggerChoice` | See NovelTokenTaggerChoice parity table below. |
| `ResidencyHint` | `ResidencyHint` | The storage-residency rule: `.ramResident`/`RamResident` (default), `.diskBacked`/`DiskBacked`. Kits read this field to choose their index caching strategy (SPEC I-22). |
| `ResidentIndexBudget` | `ResidentIndexBudget` | The cap of the process-wide `ResidentMemoryLedger` (SPEC I-22, I-22a); there is no per-estate cap. Three cases: `.systemFraction(Double)`/`SystemFraction(f64)` (the shared ledger starts at 0.25), `.bytes(Int)`/`Bytes(u64)`, `.unbounded`/`Unbounded`. |
| `ResidentMemoryLedger` | `ResidentMemoryLedger` | The one process-wide resident memory ledger with one shared cap (SPEC I-22a). Swift `final class` behind a `Mutex`; Rust struct behind a `Mutex`, `shared()` in a `OnceLock`. Swift `Int` byte counts, Rust `u64`; Swift `reservedBytes(owner:)` is Rust `reserved_bytes_for`. |
| `StorageError` | `StorageError` | Closed error enum. Swift: `throws`, `Error, Sendable, Equatable, CustomStringConvertible`; Rust: `StorageResult<T>`, `Display`. Twenty-two cases, case-for-case identical, `frozenSchemaRequiresMigration` / `FrozenSchemaRequiresMigration` included (ADR 0219). `undeclaredColumn(table:column:)` / `UndeclaredColumn { table, column }` (S-190) follows `invalidIdentifier`, followed by `sqliteInitializeFailed(rc: Int32)` / `SqliteInitializeFailed { rc: i32 }` (R-272). `undeclaredColumn` has byte-identical description/Display in both ports. Every case's Swift description (`String(describing:)`, interpolation, `print`) equals its Rust Display, quoted payloads through `quotedForDisplay` / `quoted_for_display`, pinned by `Tests/Conformance/storage_error_text.tsv` (ADR 0296, ADR 0301); reflected/debug output (`String(reflecting:)`, `debugPrint`, `dump`) uses that description without the `PersistenceKit.StorageError.` type qualifier. |
| `StorageErrorClass`, `StorageError.errorClass` | `StorageErrorClass`, `StorageError::error_class()` | The payload-free class of each `StorageError` case, one case of the same name per case (22), mapped by one exhaustive switch with no default (PERSISTENCEKIT_SPEC, StorageError class; ADR 0300). Swift `Equatable, Hashable, Sendable`; Rust `Clone, Copy, Debug, PartialEq, Eq, Hash`. A new `StorageError` case adds its class case and both mapping arms. |
| `StorageError.notAPersistenceKitStore(location: String)` | `StorageError::NotAPersistenceKitStore { location: String }` | Python case `"NotAPersistenceKitStore"`. Text: `not a PersistenceKit store: <location> holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written`. `<location>` is the SQLite database path or `schema moot` on PostgreSQL. |
| `StorageLayoutLedger.kitID: String`, `StorageLayoutLedger.version: Int` | `STORAGE_LAYOUT_KIT_ID: &str`, `STORAGE_LAYOUT_VERSION: i32` | Public Swift enum constants and Rust crate-root constants: `"persistence-kit-layout"`, `1`. SQLite `_storagekit_migrations` row; PostgreSQL `_storagekit_meta` key `schema_version:persistence-kit-layout`. No InMemory row. |
| `StorageError.storageLayoutRequiresMigration(storedVersion: Int, currentVersion: Int)` | `StorageError::StorageLayoutRequiresMigration { stored_version: i32, current_version: i32 }` | Python case `"StorageLayoutRequiresMigration"`. SQLite and PostgreSQL refuse without writing when `open`, `openExisting` or `migrate` requires a current layout and the row is absent (0) or below 1. Text: `storage layout requires migration: persistence-kit-layout at <n>, current 1; run mootx01 upgrade`. |
| `StorageLayoutLedger.requiresMigration(storedVersion: Int) -> StorageError` | `StorageError::StorageLayoutRequiresMigration { stored_version, current_version }` | Swift static function for the layout refusal above, with `<n>` equal to `storedVersion`. |
| `StorageError.frozenSchemaRequiresMigration(kitID: String, storedVersion: Int, declaredVersion: Int)` | `StorageError::FrozenSchemaRequiresMigration { kit_id: String, stored_version: i32, declared_version: i32 }` | The frozen kit version refusal (SPEC I-7, B-27): a kit's stored version below its declared one, 0 for an absent ledger or row. Text in both ports: `frozen schema requires migration: <kitID>; run mootx01 upgrade`. Matched by case, never by text (ADR 0219). Status: on develop it is Swift's static function `frozenSchemaRequiresMigration(kitID:)` returning `constraintViolation`, and Rust's `ConstraintViolation { detail }`. |
| `InMemoryStorage` | `InMemoryStorage` | In-memory `Storage` conformer/implementor. |
| `SQLiteStorage` | `SqliteStorage` | SQLite backend (name idiom: `SQLite`/`Sqlite`). |
| `SQLiteShard` | `SqliteShard` | Bulk-import shard writer keyed with the estate configuration's key, merged by `mergeShard` / `merge_shard` (SPEC B-29); both refuse an absent or zero-length path beside its aside (SPEC R-93, R-123). |
| `PostgreSQLStorage` | `PostgresStorage` | PostgreSQL backend (name idiom: `PostgreSQL`/`Postgres`). One database is one estate (SPEC I-9a). |
| `redactPostgresSecrets(_:connectionString:)` (`connectionString: String?`) | `redact_postgres_secrets(text, connection_string)` (`connection_string: &str`, re-exported from the crate root) | The one PostgreSQL connection-string redactor (§ 3). Swift `nil` and an empty string mean there is no secret. Status: not on develop yet; it sits in AriaMcpKit until PersistenceKit's move of it lands. |
| `PostgreSQLStorage.estateSchemaName` (`public static let`) | `ESTATE_SCHEMA_NAME` (`pub const &str`, `postgres.rs`, re-exported from the crate root) | The fixed schema holding the estate's tables: `"moot"` on both legs. |
| `PostgreSQLBackend.estateOpenLockKey` (internal `static let Int64`) | `ESTATE_OPEN_LOCK_KEY` (private `const i64`, `postgres.rs`) | The estate-open advisory-lock key: `0x6D6F6F746F70656E` (ASCII "mootopen") on both legs, so a Swift open and a Rust open of one database serialise (SPEC I-9a). Not public surface; listed because the two legs must agree. |
| `PostgreSQLStorage.archiveSchemaName` (`public static let`) | `ARCHIVE_SCHEMA_NAME` (`pub const &str`, `postgres.rs`, re-exported from the crate root) | The schema the archive helper moves `pk_<...>` relations into: `"moot_archive"` on both legs. Created only by the PostgreSQL storage layout upgrade when a relation matches the estate-ID predicate; open, migrate and the row paths never read it. |
| `PostgreSQLStorage.archiveManifestTableName` (`public static let`) | `ARCHIVE_MANIFEST_TABLE_NAME` (`pub const &str`, `postgres.rs`, re-exported from the crate root) | `"_moot_archive_manifest"` on both legs: the table in `moot_archive` with columns `archived_name` (TEXT primary key), `source_schema` (TEXT NOT NULL), `source_name` (TEXT NOT NULL), `relkind` (TEXT NOT NULL); one row per relation the archive helper moved. |
| (internal to the schema-migrations target) | (internal to `persistence_kit_schema_migrations`) | The archive step of the PostgreSQL storage layout upgrade. Moves every relation of each `pk_<...>` estate-ID schema into `moot_archive` under `a_` + md5 of `schema.name`, suffixed `_2`, `_3`, ... when a candidate is taken in `moot_archive` or the source schema (`pg_class` and `pg_type` both checked, and a type named `_` + the candidate, the array type, also counts as taken); records the manifest; deletes nothing and leaves each source schema in place, emptied of relations. One transaction; the estate-open advisory lock is taken before `BEGIN` and released after `COMMIT` or `ROLLBACK`; any failure rolls back. Returns one `ArchivedRelation` per relation moved, sorted by source schema then source name in byte order; empty, with nothing created, when no relation matches. Errors: `backendError` / `BackendError { underlying }` prefixed `archive: `. SPEC I-9a, "Debris". |
| `ArchivedRelation` (`public struct`, `Sendable, Hashable`, `PersistenceKitSchemaMigrations`) | `ArchivedRelation` (`pub struct`, `Debug, Clone, PartialEq, Eq, Hash`, `persistence_kit_schema_migrations`) | One relation the archive step moved: `sourceSchema` / `source_schema`, `sourceName` / `source_name`, `archivedName` / `archived_name`. |
| (internal to the schema-migrations target) | (internal to `persistence_kit_schema_migrations`) | The audit-layout ladder (SPEC B-10, ruling R-35): kit `persistence-kit-audit`, version 1, one hop 0 -> 1 of PostgreSQL-only SQL, run by the PostgreSQL storage layout upgrade. The hop SQL is byte-identical in both ports and asserted against the shared fixture. Not public surface; listed because the two legs must agree. |
| `isEstateIDSchemaName(_:)` (internal) | `is_estate_id_schema_name(&str) -> bool` (internal) | The pure predicate that decides which schemas the archive helper touches: `pk_` (lower-case) followed by exactly 32 hex digits, or by 8-4-4-4-12 hex digits with hyphens; hex in either case. Not public surface; listed because the two legs must agree. |
| `StorageStats` | `StorageStats` | Introspection snapshot. See § 9. |
| `StorageIntrospection` (protocol) | `StorageIntrospection` (trait) | Optional introspection capability. See § 9. |
| `InventorySnapshot`, `InventorySnapshotLimits`, `InventorySnapshotError` | `InventorySnapshot`, `InventorySnapshotLimits`, `InventorySnapshotError`, `InventorySnapshotResult<T>`, `INVENTORY_SNAPSHOT_*` constants | Bounded `drawers` + `nodes` capture (§ 2). Rust `InventorySnapshotLimits::new` returns `LimitExceedsProduction` where Swift's initializer traps on a precondition; Rust wraps a backend error in `InventorySnapshotError::Storage`. |
| `SchemaUpgradeAdmission`, `mintSchemaUpgradeAdmission()`, `SchemaUpgradeNotAdmitted`, `requireSchemaUpgradeAdmission(_:)` (`PersistenceKitSchemaMigrations`) | `SchemaUpgradeAdmission`, `mint_schema_upgrade_admission()`, `SchemaUpgradeNotAdmitted`, `require_schema_upgrade_admission`, `SchemaMigrationError { NotAdmitted, Storage }` (`persistence_kit_schema_migrations`) | The upgrade admission (SPEC I-7): a stateless token with no public initializer; every schema-migrations entry point refuses a missing one before any storage call, through the one public check that every kit's upgrade routine also calls (ADR 0283). |
| `migrateSchema(of:to:admission:)` | `migrate_schema(storage, schema, admission)` | The admitted schema entry (SPEC I-7): runs the ladder on the backend behind any `Storage` through `schemaLadderBase()`; a storage with no base is `featureGated("migrateSchema")`, with no fallback to `migrate`. |
| `Storage.schemaLadderBase() -> SchemaLadderBase?`, `SchemaLadderBase` (opaque `Sendable` struct) | `Storage::schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>>`, `SchemaLadderBase<'a>` (no constructor, no method) | The handle the admitted entry reaches the backend through. Default nil / `None`; SQLite, PostgreSQL and InMemory return their own; a wrapper returns its base's. |
| `upgradeStorageLayout(of: any Storage, admission:) -> StorageLayoutUpgradeReport` | `upgrade_storage_layout(storage: &dyn Storage, admission) -> Result<StorageLayoutUpgradeReport, SchemaMigrationError>` | One entry over the `Storage` interface (SPEC § Storage layout upgrade, ADR 0291): a wrapper forwards to its base; a conformer with no backend gets the admitted schema entry's typed refusal; InMemory returns from = to = the storage layout version with an empty archive list and no write. Brings the layout current and records `persistence-kit-layout`; PostgreSQL also runs the audit conversion and the archive step. A current store returns from = to with no write. A non-PersistenceKit store is refused without a write or stamp. Report fields `fromVersion` / `from_version`, `toVersion` / `to_version`, `archivedRelations` / `archived_relations`. |
| `repairAuditChronology(of: SQLiteStorage, admission:, now:)`, `AuditChronologyRepairReport` | `repair_audit_chronology(storage: &SqliteStorage, admission, now_ms)`, `AuditChronologyRepairReport` | SQLite-only audit chronology repair (SPEC B-10), admitted. Required caller-supplied instant: `now: Date` / `now_ms: i64` (Unix epoch milliseconds). Fields `rowsRepaired` / `rows_repaired`, `rebuiltIndexes` / `rebuilt_indexes`. |
| `SQLiteStorage.admit(configuration:)`, `admittedFileState`, `activate()` | `SqliteStorage::admit`, `admitted_file_state`, `activate` | SQLite-only admission open (SPEC B-35): an existing file is classified under a shared lock; `nil` / `None` when nothing is at the path. Swift `admit` is synchronous `throws` and `activate` is `async throws`; Rust is synchronous. Swift uses the configured key; Rust uses that key or load-only `read_install_key`. Rust refuses `file:` paths as `InvalidConfiguration`. |
| `SQLiteStorage.activateFrozen() async throws` | `SqliteStorage::activate_frozen(&self) -> StorageResult<()>` | SQLite only (SPEC B-35). Completes admission without changing journal mode, permissions or Data Protection. Keeps `query_only` and no-checkpoint-on-close. Reads, read snapshots and `BEGIN DEFERRED` transactions run; writes, write brackets, setup changes and `activate()` are refused. Idempotent on frozen storage; refused on writable storage. |
| `SQLiteStorage.openAtomically(schema:)`, `readSnapshot(_:)` | `SqliteStorage::open_atomically(&self, schema: &SchemaDeclaration) -> StorageResult<()>`, `read_snapshot(&self, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()>` | SQLite-only (§ 2, SPEC § 13 items 4 and 6): open and migrate in one `BEGIN IMMEDIATE` block that refuses a newer stored version before any DDL; a `BEGIN DEFERRED` read transaction that takes no write lock and refuses its owner's writes. Swift `readSnapshot` returns the block's value; Rust's block returns `StorageResult<()>`. Inside a `transaction` block `openAtomically` throws `transactionConflict` in Swift and runs nested in Rust. |
| `SQLiteEstateFileState`, `SQLiteJournalFormat` | `SqliteEstateFileState`, `SqliteJournalFormat` | Case-for-case identical; Rust re-exports both at the crate root (SPEC B-35). |
| `Storage.migrate(to:)` | `Storage::migrate` | A new store is stamped. Before any write an existing store with neither ledger nor audit table gets the store refusal above; otherwise a missing or older layout row gives `storageLayoutRequiresMigration(storedVersion: <n>, currentVersion: 1)` / `StorageLayoutRequiresMigration { stored_version: <n>, current_version: 1 }` (missing reads 0). |
| `Storage.openExisting(schema:)` | `Storage::open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()>` | Read-only registration, every backend in both ports; the default throws `featureGated("readOnlySchemaRegistration")` (SPEC B-27). |
| `Storage.openExistingForUpgrade(schema: SchemaDeclaration) async throws` | `Storage::open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()>` | Offline-upgrade attach on every backend (SPEC B-27). Like `openExisting`, skipping only the layout check. The kit version (0 for an absent ledger or unknown kit) must equal `schema.version`. Identifier, frozen-schema and incomplete-table refusals still apply. Writes and stamps nothing. A `Storage` wrapper must forward the call to its base unchanged. Defaults: `featureGated("openExistingForUpgrade")` / `FeatureGated { feature: "openExistingForUpgrade" }`. |
| `openExisting(schema:)` layout refusal | `open_existing` layout refusal | Never stamps. SQLite and PostgreSQL check the layout first: below 1 (absent ledger or row reads 0), `storageLayoutRequiresMigration(storedVersion: <n>, currentVersion: 1)` / `StorageLayoutRequiresMigration { stored_version: <n>, current_version: 1 }`. |
| `openExisting(schema:)` kit refusal | `open_existing` kit refusal | On every backend, a stored kit version below the declaration: `frozenSchemaRequiresMigration(kitID:storedVersion:declaredVersion:)` / `FrozenSchemaRequiresMigration { kit_id, stored_version, declared_version }`; above it: `schemaMismatch(expected:actual:)` / `SchemaMismatch { expected, actual }` (ADR 0219). |
| `Storage.tableExists(_:)` | `Storage::table_exists(&self, name: &str) -> StorageResult<bool>` | Catalog-based table existence, every backend in both ports; the default throws `featureGated("tableExists")` (SPEC B-32). |
| `Storage.auditTableExists()` | `Storage::audit_table_exists(&self) -> StorageResult<bool>` | Whether the kit-internal base table `_storagekit_audit` is present, read from the catalog on the storage's own connection, every backend in both ports; only absence is false, every other failure throws; the default throws `featureGated("auditTableExists")`. Every durable open creates the audit table (SPEC I-7, "Before the ladder"). |
| `Storage.hasNoTables()` | `Storage::has_no_tables(&self) -> StorageResult<bool>` | A new store has no table in SQLite `main` or PostgreSQL `moot`. PostgreSQL counts ordinary (`r`), partitioned (`p`) and foreign (`f`) tables in `moot` only. Tables in other schemas do not count. InMemory counts its own tables (SPEC B-34). Default: `featureGated("hasNoTables")`. |
| `Storage.databaseHasUserTables()` | `Storage::database_has_user_tables(&self) -> StorageResult<bool>` | Read-only `Bool`: any `r`/`p`/`f` table in any non-system, non-temporary schema (PostgreSQL); any table in `main` (SQLite); any table (InMemory); internal tables count (SPEC B-34). Default: `featureGated("databaseHasUserTables")`; wrappers forward. |
| `Storage.schemaLedgerVersion(for:)`, `SchemaLedgerVersion` (`public enum`, `Sendable, Equatable, Hashable`: `absent`, `version(Int)`) | `Storage::schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion>`, `SchemaLedgerVersion` (`pub enum`, `Debug, Clone, Copy, PartialEq, Eq, Hash`, `storage.rs`: `Absent`, `Version(i32)`) | Whether the schema-version ledger exists, and the version it holds for the kit, every backend in both ports; the default throws `featureGated("schemaLedgerVersion")` (SPEC B-33). `currentSchemaVersion(for:)` / `current_schema_version_for` read the same path: absent reads 0, every other failure throws. |

### Dataset store (MX-TAB-1, swift+rust)

| Swift | Rust | Notes |
|---|---|---|
| `DatasetStore` (protocol) | `DatasetStore` (trait) | Typed row I/O for user-defined dataset tables. Reached via `Storage.datasetStore` / `Storage::dataset_store()`; InMemory, SQLite and PostgreSQL all return a working store in both ports. Methods: `createDataset`/`create_dataset`, `appendRows`/`append_rows`, `queryRows`/`query_rows`, `columnStats`/`column_stats`, `dropDataset`/`drop_dataset`. Swift `async throws` / Rust `StorageResult`. The `Storage` default throws/returns `featureGated("datasetStore")` only for a conformer that does not override it. |
| `DatasetSchema` | `DatasetSchema` | `columns: [ColumnDeclaration]` / `Vec<ColumnDeclaration>`, `primaryKeyColumn: String?` / `primary_key_column: Option<String>`. |
| `DatasetIndexDeclaration` | `DatasetIndexDeclaration` | `column: String`, `unique: bool`/`Bool`. |
| `ColumnStats` | `ColumnStats` | Aggregate stats: `count`/`distinct_count`/`null_count` (Int64/i64), `min`/`max` (TypedValue). Float values for REAL columns use TypedValue.float(Double) / TypedValue::Float(f64): f64 only, enforcing the cross-leg wire rule. |
| `datasetTableName(_:)` (free func) | `dataset_table_name` (free fn) | Derives backing table name: `ds_` + UUID hex with hyphens stripped. Generated internally: never user-supplied. |
| `datasetIndexName(_:column:)` (free func) | `dataset_index_name` (free fn) | Derives index name: `dsi_<uuid-no-hyphens>_<column>`. |
| n/a | `InMemoryDatasetStore` | Rust-only public struct providing the in-memory `DatasetStore` implementation. Swift's InMemory implementation is internal to `InMemoryStorage`. |
| n/a | `SqliteDatasetStoreShim`, `PgDatasetStore` | Rust-only `pub struct`s with private fields, returned by `SqliteStorage::dataset_store()` and `PostgresStorage::dataset_store()`. The Swift twins (`SQLiteDatasetStore`, `PostgreSQLDatasetStore`) are internal. |

### Replication module (swift+rust, incremental)

| Swift | Rust | Notes |
|---|---|---|
| `ReplicationCursor` | `ReplicationCursor` | Watermark after flush/hydrate: `hlcWatermark`/`hlc_watermark` (HLC?/Option<HLC>), `rowsWritten`/`rows_written` (Int/usize), `auditEventsWritten`/`audit_events_written` (Int/usize), `blobsWritten`/`blobs_written` (Int/usize). |
| `ReplicationError` | `ReplicationError` | Closed error enum: `schemaMismatch`/`SchemaMismatch`, `storageFailure`/`StorageFailure`. |
| `DirtySet` | `DirtySet` | Observer-fed dirty accumulator. Swift: `public actor DirtySet` (actor serializes access). Rust: `pub struct DirtySet` with `Mutex`-guarded sets (owned-state struct, no async runtime). Observable behaviour is identical: accumulate on change notification, drain before each sync run. **Tracks dirt at three resolutions**, because the durable backends do not always emit primary-key values: rows it can name; tables it cannot name but can re-scan (a `TableChange` with absent or PK-incomplete `values` marks its whole table, as does an update whose `changedColumns` is nil or names a primary-key column, compared ASCII case-insensitively); and tables that declare no primary key, which can be neither named nor reconciled. A value-less change is NEVER discarded. Inspection: `count()` (named rows only), `pendingRescanTables()` / `pending_rescan_tables`, `pendingUnresolvableTables()` / `pending_unresolvable_tables`. |
| `DirtyDrain` | `DirtyDrain` | One atomic drain of all three resolutions: `keys`, `rescanTables`/`rescan_tables`, `unresolvableTables`/`unresolvable_tables`, plus `isEmpty`/`is_empty`. Returned by `DirtySet.drain()` and accepted by `DirtySet.restore(_:)`; draining or restoring a subset is not expressible, so table-granularity dirt cannot be lost on a retry. Swift: internal `struct DirtyDrain: Sendable`. Rust: `pub struct DirtyDrain`. |
| `IncrementalReplicationSession` | `IncrementalReplicationSession` | Session-oriented incremental replication: wires `StorageObserver` subscriptions to dirty-set accumulators and runs sync passes. Swift: `public final class IncrementalReplicationSession: Sendable`. Rust: `pub struct IncrementalReplicationSession`. `sync` returns `IncrementalSyncOutcome`, not a bare `ReplicationCursor`. A table marked for re-scan is read in full: every source row is upserted and every destination row whose primary key is absent from the source is deleted, the row-level form of the blob reconciliation in the full-snapshot path (§3d, SECFIX-WS2-PK F5). The early return fires only when nothing at all was observed, never for changes that could not be keyed. |
| `IncrementalSyncOutcome` | `IncrementalSyncOutcome` | Result of one incremental cycle: `cursor` (the `ReplicationCursor` to persist), `rescannedTables`/`rescanned_tables` (tables read in full this cycle), `unresolvedTables`/`unresolved_tables` (tables carrying a change resolvable at no granularity), and `isComplete`/`is_complete()`. A non-empty unresolved list means the cycle was INCOMPLETE: no audit events were copied and `cursor.hlcWatermark` carries the INCOMING watermark unchanged, so the next cycle re-reads the same range. Resolvable row work still propagates. **`unresolvable` and `unresolved` are not synonyms and the difference is deliberate:** `DirtySet.pendingUnresolvableTables` / `pending_unresolvable_tables` names a property of the TABLE (it declares no primary key, so it can *never* be reconciled) while `unresolvedTables` / `unresolved_tables` here names a property of the CYCLE: what this run failed to resolve. Declared in the session's own source file on both ports, not alongside `ReplicationCursor`: the cursor is the durable watermark, cycle resolution is a per-run report. Swift: `public struct IncrementalSyncOutcome: Sendable, Equatable`. Rust: `pub struct IncrementalSyncOutcome`. |
| `BlobDirtySet` (Swift) | `BlobDirtyAccumulator` (Rust) | Blob-change dirty accumulator. The name differs by port convention; the contract is identical: accumulate `BlobChange` notifications, drain to get the (key, bytes) set to sync. |
| `EstateCacheConfig` | `EstateCacheConfig` | Cache layer config: `enabled`, byte ceiling, sensitivity threshold (clamped ≤ 2). |
| `CachingRowStore` | `CachingRowStore` | Decorating `RowStore` with InMemory hot tier and LRU eviction (SPEC I-11/I-12). Present and as-of reads key separately (SPEC B-16). A projected strict read (`query(columns:)` / `query_projected`) forwards to the backing store with the columns unchanged and never admits its result to the hot tier (SPEC I-3b). Accepts an optional `ParentChainProvider` callback for Merkle-aggregate chain invalidation (SPEC B-17). Swift: `init(backing:config:parentChainProvider:)` with `parentChainProvider` defaulting to `nil`. Rust: `new(backing, config)` (no callback) or `with_parent_chain(backing, config, provider)`. Swift `transactionView(of: any StorageTransaction) -> any StorageTransaction`: the block's handle over a transaction's own row store, sharing this decorator's cache (writes evict, reads bypass); every backend calls it for a caching storage and evicts all present entries when the block ends (SPEC B-2a). Rust: each storage builds one shared `CachingRowStore` when the storage is constructed (`new`) with caching enabled, and `row_store()` returns that cache; a block's row store is the transaction's own and uncached on every backend, and every transaction end, commit or rollback, evicts all present entries (SPEC B-2a). |
| `ParentChainProvider` | `ParentChainProvider` | Public typealias / type alias for the parent-chain callback passed to `CachingRowStore` at construction. Swift: `public typealias ParentChainProvider = @Sendable (String, RowKey) -> [RowHandle]`. Rust: `pub type ParentChainProvider = Box<dyn Fn(&str, RowKey) -> Vec<RowHandle> + Send + Sync>`. Must return synchronously; must not re-enter the same `CachingRowStore` (SPEC B-17). |
| `CacheInvalidator` | `CacheInvalidator` | Subscribes to `StorageObserver` and invalidates cache entries on `TableChange` (SPEC B-14). Public constructors unchanged: Swift `init(cache:observer:tables:)` and Rust `new(cache, receiver)`. Every subscription is live when the initializer returns (SPEC B-11): Swift `init` calls `observe(table:events:)` for each listed table synchronously before it returns; Rust `new` takes an already-subscribed `Receiver`, so it holds by construction. Each caching backend runs an invalidator internally over its all-tables subscription (not public; SPEC B-14): Swift an internal `CacheInvalidator` (package `init(cache:changes:)` on SQLite and InMemory), Rust the crate-private `CacheInvalidatorRunner`, which calls the same `CachingRowStore::invalidate`. |

### Hash-on-write decorator

| Swift | Rust | Notes |
|---|---|---|
| `HashingRowStore` | `HashingRowStore` | `RowStore` decorator that intercepts writes to hashable tables, computes a `ContentHash` via an injected callback, and emits `DirtyChainEvent` notifications. Swift: `public final class HashingRowStore: RowStore, @unchecked Sendable`. Rust: `pub struct HashingRowStore`. PersistenceKit does not import substrate-lib; the hash function is supplied by the consuming kit (e.g. LocusKit passes `MerkleHash::leaf`). A projected strict read (`query(columns:)` / `query_projected`) forwards to the backing store with the columns unchanged (SPEC I-3b). |
| `HashOnWriteConfig` | `HashOnWriteConfig` | Configuration for the `HashingRowStore` decorator. Swift: `public struct HashOnWriteConfig: Sendable`. Rust: `pub struct HashOnWriteConfig`. Three fields: `hashableTables`/`hashable_tables` (set of table names to intercept), `hashProvider`/`hash_provider` (`ContentHashProvider` callback), `parentChainProvider`/`parent_chain_provider` (`HashParentChainProvider` callback). |
| `ContentHashProvider` | `ContentHashProvider` | Callback type that computes a `ContentHash` for a row. Swift: `public typealias ContentHashProvider = @Sendable (_ table: String, _ rowKey: RowKey, _ values: [String: TypedValue]) -> ContentHash`. Rust: `pub type ContentHashProvider = Box<dyn Fn(&str, RowKey, &BTreeMap<String, TypedValue>) -> ContentHash + Send + Sync>`. Caller (e.g. LocusKit) supplies `MerkleHash::leaf` or an accelerated kernel variant. |
| `HashParentChainProvider` | `HashParentChainProvider` | Callback type that returns the Merkle containment parent chain for a row. Swift: `public typealias HashParentChainProvider = @Sendable (...) -> (parentNodeId: UUID, grandparentNodeId: UUID)?`. Rust: `pub type HashParentChainProvider = Box<dyn Fn(&str, RowKey) -> Option<(uuid::Uuid, uuid::Uuid)> + Send + Sync>`. Returns `nil`/`None` for rows without a parent chain (root nodes, non-Merkle tables). |
| `DirtyChainEvent` | `DirtyChainEvent` | Three-identifier dirty-chain event emitted by `HashingRowStore` on every write to a hashable table. Swift: `public struct DirtyChainEvent: Sendable`. Rust: `pub struct DirtyChainEvent`. Five fields: `changedRowId`/`changed_row_id`, `parentNodeId`/`parent_node_id`, `grandparentNodeId`/`grandparent_node_id` (UUID/Uuid), `contentHash`/`content_hash` (ContentHash), `table` (String). Consumed by `CachingRowStore` (Merkle invalidation) and Merkle rollup. |

### Snapshot registry (Swift and Rust)

Snapshot and attestation primitives. Both legs ship in the `Sources/PersistenceKit/Snapshot*.swift` files (Swift) and `rust/src/snapshot_registry.rs` (Rust). The registry records WHEN (an HLC); attestation rows record WHAT the Merkle roots were at that HLC. PersistenceKit owns these primitives; they are not LocusKit types. The rules for the snapshot registry, the GC pin and the erasure ledger and overlay are SPEC B-28.

| Swift | Rust | Notes |
|---|---|---|
| `SnapshotId` (`struct SnapshotId: Sendable, Hashable, CustomStringConvertible`) | `pub struct SnapshotId { pub raw_value: String }` | Opaque string identifier for a snapshot, keyed by `rawValue: String` (Swift) / `raw_value: String` (Rust). String-typed for cross-backend portability (SQLite TEXT PK, PostgreSQL TEXT PK, InMemory dict key). Swift: `public init(_ rawValue: String)` + `static func mint() -> SnapshotId`. Rust: `pub fn new(raw_value)` + `pub fn mint() -> Self`. |
| `SnapshotRecord` (`struct SnapshotRecord: Sendable, Equatable`) | `pub struct SnapshotRecord` | Snapshot registry row. Fields: `snapshotId`/`snapshot_id` (`SnapshotId`), `hlc` (`HLC`), `label` (`String?`/`Option<String>`), `createdAt`/`created_at` (`Date`/`i64` wall-clock seconds since Unix epoch). |
| `SnapshotAttestation` (`struct SnapshotAttestation: Sendable, Equatable`) | `pub struct SnapshotAttestation` | Attestation row. Fields: `snapshotId`/`snapshot_id` (`SnapshotId`), `subjectKind`/`subject_kind` (`String`), `subjectId`/`subject_id` (`String`), `merkleRoot`/`merkle_root` (`String`), `keyVersion`/`key_version` (`Int64?`/`Option<i64>`): HMAC key version when this attestation is commitment-bearing (§17); `nil`/`None` for non-commitment attestations. |
| `SnapshotTables` (`enum SnapshotTables`) | Constants `SNAPSHOT_REGISTRY_TABLE`, `SNAPSHOT_ATTESTATIONS_TABLE` (`&str`) | Swift: caseless-enum namespace with `static let registry = "snapshot_registry"` and `static let attestations = "snapshot_attestations"`. Rust: two `pub const &str` values in `snapshot_registry.rs`. Same string values on both legs. |
| `SnapshotSchema` (`enum SnapshotSchema`) | `pub fn registry_table_declaration()`, `pub fn attestations_table_declaration()` | Swift: caseless-enum namespace with `static let registryTable: TableDeclaration` and `static let attestationsTable: TableDeclaration`. Rust: two `pub fn` returning `TableDeclaration`. Both produce identical schema: `snapshot_registry(snapshot_id TEXT PK, hlc HLC, physical_time INT NOT NULL DEFAULT 0, logical_count INT NOT NULL DEFAULT 0, node_id INT NOT NULL DEFAULT 0, label TEXT?, created_at TIMESTAMP)` (`hlc` is the packed form: written, never read back or ordered on) and `snapshot_attestations(snapshot_id TEXT, subject_kind TEXT, subject_id TEXT, merkle_root TEXT, key_version INT?, PK(snapshot_id, subject_kind, subject_id))`. |
| `SnapshotRegistryOps` (`enum SnapshotRegistryOps`) | Free functions in `snapshot_registry.rs` | Swift: caseless-enum namespace with four `public static` funcs: `createSnapshot(rowStore:hlc:label:createdAt:attestations:) async throws -> SnapshotRecord`, `listSnapshots(rowStore:) async throws -> [SnapshotRecord]`, `deleteSnapshot(rowStore:snapshotId:) async throws -> Bool`, `attestations(rowStore:snapshotId:) async throws -> [SnapshotAttestation]`. Rust: equivalent `pub fn create_snapshot(…) -> StorageResult<SnapshotRecord>`, `pub fn list_snapshots(…) -> StorageResult<Vec<SnapshotRecord>>`, `pub fn delete_snapshot(…) -> StorageResult<bool>`, `pub fn snapshot_attestations(…) -> StorageResult<Vec<SnapshotAttestation>>`. Semantics identical on both legs. `listSnapshots` / `list_snapshots` order by `physical_time`, `logical_count`, `node_id`, then `snapshot_id` (full HLC order), and throw `corruptStoredValue` / `CorruptStoredValue` (table `snapshot_registry`, the failing column) on any row whose HLC columns, `snapshot_id` or `created_at` do not decode; no row is dropped. |

#### GC pin (Swift and Rust)

SPEC B-28.

| Swift | Rust | Notes |
|---|---|---|
| `GCPin` (`enum GCPin`) | Free functions in `rust/src/gc_pin.rs` | Swift: caseless-enum namespace with `static func minimumRetainableHlc(rowStore:) async throws -> HLC?` and `static func isPinned(rowStore:rowHlc:) async throws -> Bool`. Rust: `pub fn minimum_retainable_hlc(row_store: &dyn RowStore) -> StorageResult<Option<HLC>>` and `pub fn is_pinned(row_store: &dyn RowStore, row_hlc: HLC) -> StorageResult<bool>`, free functions in `persistence_kit::gc_pin`, not a type. The caseless-enum namespace type has no Rust counterpart; the operations are present on both legs with identical GC-pin semantics. The minimum is the first snapshot in registry order (full HLC order): nil / `None` only when the registry is empty; it reads the registry through `listSnapshots` / `list_snapshots` and throws `corruptStoredValue` / `CorruptStoredValue` on any row that does not decode. `isPinned` / `is_pinned` compare full HLC values and pass that error up. A row whose `physical_time`, `logical_count` and `node_id` hold the default 0 reads as HLC zero, which pins every row. |

#### Display escape set test (Swift and Rust)

ESTATEENCRYPTION_SPEC § 7.1; ADR 0267, ADR 0302.

| Swift | Rust | Notes |
|---|---|---|
| `isEscapedInDisplay(_ scalar: Unicode.Scalar) -> Bool` (public free function) | `is_escaped_scalar(c: char) -> bool` (crate-root re-export) | Forwards EstateEncryption's set test (`EstateEncryptionMigrator.isEscapedInDisplay(_:)` / `estate_encryption::is_escaped_scalar`) with no logic of its own, so a caller tests the display escape set without importing EstateEncryption. Swift: in the core `PersistenceKit` module, which already depends on EstateEncryption (§ 1). |

### Rust-only types (no Swift public counterpart)

| Rust type | Source file | Reason for Rust-only |
|---|---|---|
| `DirtyKey` | `rust/src/incremental_replication.rs` | The Swift port has an internal (non-`public`) `struct DirtyKey` in `DirtyKey.swift`. The Rust port exposes it as `pub struct DirtyKey` because Rust's ownership model requires callers to construct and pass dirty keys explicitly. This is an implementation-visibility difference, not a parity gap in observable behaviour. |
| `PostgresTlsMode` | `rust/src/postgres_tls/postgres_tls_mode.rs` | TLS mode knob for PostgreSQL connections (SECFIX-WS2-PK F3). `pub enum PostgresTlsMode`: three variants, `Disable` (plaintext, loopback/Unix-socket only), `Prefer` (attempt TLS; fall back if server does not support), `Require` (TLS mandatory; fail if server does not offer). Parsed from `ARIA_MCP_POSTGRES_TLS` env var via `PostgresTlsMode::from_env()`; unknown values default to `Prefer` (safe default). Swift uses NIOSSL transport wired directly in `PostgreSQLPool+TLS.swift`; there is no named Swift enum. |
| `SslModeRank` | `rust/src/postgres_tls/ssl_mode_rank.rs` | Security ranking for libpq `sslmode` values (SECFIX-WS2-PK F3). `pub enum SslModeRank`: six variants ordered weakest-to-strongest, `Disable`, `Allow`, `Prefer`, `Require`, `VerifyCa`, `VerifyFull`. Implements `PartialOrd`/`Ord` so the no-downgrade rule `max(env_rank, dsn_rank)` reduces to an `Ord` comparison. `pub fn from_str(s: &str) -> Option<Self>` parses libpq sslmode strings; `pub fn as_str(self) -> &'static str` serialises back. No Swift counterpart; the Swift pool does not expose a separate rank type. |
| `DirtyChainHub` | `rust/src/observer.rs` | Channel multiplexer (`new`, `subscribe() -> Receiver<DirtyChainEvent>`, `emit`) that `HashingRowStore` uses to fan dirty-chain events out to every subscriber. The Swift decorator takes an `ObserverRegistryRef` closure instead, so there is no Swift hub type. |
| `physical_memory_bytes` (free fn) | `rust/src/storage.rs` | `pub fn physical_memory_bytes() -> Option<u64>`: installed RAM, `None` where undetectable; resolves `ResidentIndexBudget::SystemFraction`. Swift callers pass `ProcessInfo.processInfo.physicalMemory` to `ResidentIndexBudget.resolveCeiling(physicalMemoryBytes:)`. |
| `platform_default_from_home` (free fn, not on Windows) | `rust/src/lib.rs` (crate-root re-export of `estate_encryption::platform_default_from_home`) | The `HOME`-value form of the install key backup location (§ 2, after the owner-only custody; ESTATEENCRYPTION_SPEC § 8). Swift's form compiles only in the `MOOTX01_HARNESS_KEYFILE` build (ESTATEENCRYPTION_SPEC K-8, H-1), so there is no Swift twin. |
| `estate_migration` (module) | `rust/src/estate_migration.rs` | Re-export of the in-repo `estate-encryption` crate (plaintext-to-encrypted estate conversion) with its errors mapped onto `StorageError`: `export_encrypted_copy`, `verification_counts`, `all_table_counts`, `assert_integrity`, `verify_encrypted_copy`, `swap_in_encrypted_copy -> LegacySwap { retained_original, siblings }` (runs the crate's `swap_in_encrypted_copy_reporting` with the retaining `default_trash`; `retained_original` is where the plaintext original sits, `siblings` is one `SiblingOutcome` per sidelined `-wal` / `-shm` file, `-wal` first, empty when none was beside the original; every reported file is still plaintext and the caller must surface it), plus the crate's `detect_estate_file_state`, `key_hex`, `remove_database`, `table_counts_description`, `DaemonControl`, `EstateFileState`, `MigrationError`, `SiblingOutcome`, `SwapOutcome`, `TrashItem`, `VerificationCounts`, `PLAINTEXT_SQLITE_MAGIC` and the `ee_`-prefixed originals. The Swift conversion is not in PersistenceKit. |
| `attach_with_install_key`, `apply_install_encryption_to_conn_with_backup` (free fns) | `rust/src/encryption.rs` | Key application, decided by the file and keyed with `load_install_key` of the sibling `db.key` under the caller's backup location, for a raw rusqlite connection the caller owns on a file that is neither an open estate nor a shard (§ 2, backend entry points; SPEC B-12). Shards use `SqliteShard` and `Storage::merge_shard`, keyed from the estate's configuration as Swift is. |
| `load_install_key`, `create_install_key`, `remove_install_key`, `repair_install_key`, `install_key_path`, `InstallKeyBackup`, `InstallKeySource`, `LoadedInstallKey`, `InstallKeyRepair` | `rust/src/encryption.rs` (re-exported from the crate root) | EstateEncryption's install key custody, re-exported unmapped (rulings R-33, R-34, R-79, R-200; § 2, backend entry points). Swift re-exports none of these calls. Swift EstateEncryption compiles its install key file family, `repairInstallKey` included, only under `MOOTX01_HARNESS_KEYFILE`, which no shipping target defines; the Swift product key is the Keychain's (`KeychainKeyStore`). Ruling R-211, the Swift harness fence, records this divergence on ESTATEENCRYPTION_SPEC K-8, H-1 and H-2; Rust repair is unfenced (H-2), so the repair re-export is Rust-only. |
| `install_key_path_occupied` (free fn) | `rust/src/encryption.rs` (PersistenceKit function, also exposed at the crate root) | `pub fn install_key_path_occupied(directory: &Path) -> bool`: the SQLite open's own test of the install key path (SPEC B-12, "The file decides"; ruling R-32). `true` when lstat finds anything at `<directory>/db.key` (a link is not followed) or fails with anything but not-found; `false` when nothing is there. Not EstateEncryption's `MigrationError::InstallKeyPathOccupied` (K-3). Swift PersistenceKit reads no key file (the Swift key is the configuration's, held by `KeychainKeyStore`), so there is no Swift twin (§ 2, backend entry points). |
| `check_pre_encryption_orphan` (free fn) | `rust/src/encryption.rs` (re-exported from the crate root) | EstateEncryption's R-93 pre-encryption orphan guard, re-exported unmapped as `persistence_kit::encryption::check_pre_encryption_orphan` so an app takes no `estate-encryption` dependency to call it (rulings R-34, R-26; § 2, backend entry points). Its error is `persistence_kit::estate_migration::MigrationError`. No Swift change: Swift PersistenceKit re-exports neither key custody nor this guard. |
| `sqlite_open_v2` (free fn) | `rust/src/encryption.rs` (PersistenceKit function, also exposed at the crate root) | `pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> StorageResult<rusqlite::Result<rusqlite::Connection>>` (rulings R-261, R-34, R-272; SPEC B-12, "The SQLite open entry point"). The outer `Err` is `StorageError::SqliteInitializeFailed { rc }` on recorded refusal, mapped through `estate_encryption_error`; any other EstateEncryption error becomes `BackendError { underlying }`. The inner result is exactly rusqlite's open result, unchanged for the caller to map. Both ports' entry points carry the typed `StorageError` refusal. Every production Rust SQLite open calls this PK function and propagates its outer error. A returned connection is then given the SQLite open setting of SPEC B-12 (double-quoted strings off, both DBCONFIG flags) by `SqliteShard::create`, `SqliteStorage::new`, `SqliteStorage::admit` (SPEC B-35; the admission open has no create flag); a failure to set it fails the open as `BackendError`. |
| `SQLiteOpen.sqliteOpenV2` (`public static func`) | `Sources/PersistenceKitSQLite/SQLiteOpen.swift` | Routes to EstateEncryption's `sqliteOpenV2` (rulings R-261, R-34, R-272; SPEC B-12). Throws `StorageError.sqliteInitializeFailed(rc: Int32)` on recorded initialisation failure, with no EstateEncryption error type in its public surface; storage, reopen and geometry paths propagate it without wrapping. Description and shared rc-21 vector: § 4. Swift drives the refusal end to end through EstateEncryption's test seam; Rust twins the storage-open refusal through `SqliteStorage::new` and the read-only open refusal through `sqlite_open_v2`, as § 4 states; the reopen and geometry-reopen refusal tests are Swift-only, because Rust has neither path (rows "Reopen after close" and "Reopen after geometry swap" below). Both ports expose the test-gated initialisation forward (§ 1). The custody and guard rows above stay as stated. Every PersistenceKit open that goes through it then has the SQLite open setting of SPEC B-12 applied (double-quoted strings off) by `SQLiteConnection.init`, `reopen` and `reopenAfterGeometrySwap`, and by the admission open (`SQLiteStorage.admit`; SPEC B-35); a failure to set it fails the open as `StorageError.backendError`. |
| `test_support` (module, `test-support` feature) | `rust/src/test_support.rs` | `FaultCell`, `FaultingRowStore`, `FaultingStorage`, `BlockHandleOnlyStorage`, plus unrenamed EstateEncryption re-exports `SqliteInitializeOverride`, `with_sqlite_initialize_override`, plus `maintenance_volume_available_bytes`. The feature enables `pg-test-support` and forwards `estate-encryption/test-init-seam`; dev-dependencies only, debug assertions required. The Swift twins live in the `PersistenceKitTestSupport` product; the Swift initialisation seam is in the separate `PersistenceKitSQLiteTestSupport` product (§ 1). |
| `pg_test_support` (module, `pg-test-support` feature) | `rust/src/pg_test_support.rs`, `rust/src/pg_test_support/{pg_base_url,pg_required_env,pg_url_env,required_switch_decision,required_switch_decision_fn,test_database}.rs`, `rust/src/pg_test_support/test_database/{connection_urls,database_cleanup,drop}.rs` | PostgreSQL test switch, URL helper and fresh-database guard `TestDatabase`, also enabled by `test-support`; dev-dependencies only, debug assertions required. Swift's counterpart is `PersistenceKitPostgreSQLTestSupport` (§ 1). |
| `effective_sslmode` (free fn) | `rust/src/postgres_tls/effective_sslmode.rs` | No-downgrade sslmode computation (SECFIX-WS2-PK F3). Signature: `pub fn effective_sslmode(conn_str: &str, env_mode: PostgresTlsMode) -> (String, bool)`. Returns `(effective_conn_str, use_tls)`. Applies `max(env_mode_rank, dsn_sslmode_rank)`: the env var may raise security above the DSN's explicit setting, but must never lower it. Unrecognised DSN sslmode values are preserved verbatim and a TLS connector is mandated. Called by `Pool::open_connection` in `postgres/pool_open_connection.rs` before constructing the transport. No Swift counterpart. |

### Swift-only types (no Rust public counterpart)

| Swift type | Source file | Reason for Swift-only |
|---|---|---|
| `StorageReplicator` | `Sources/PersistenceKitReplication/StorageReplicator.swift` | Caseless-enum namespace for the full-snapshot replication entry points (`replicate(from:to:schema:)`, `flush(from:into:schema:)`, `hydrate(into:from:schema:)`). Rust exposes identical operations as free functions (`replicate`, `flush`, `hydrate`) in `replication.rs`; there is no named namespace type. The audit regex does not match free functions by default; this is a shape-idiom difference, not a parity gap. |
| `ErasureLedgerEntry` | `Sources/PersistenceKit/ErasureLedgerEntry.swift:13` | SPEC B-28. Ledger row for expunge provenance (the node-integrity contract §13). Swift: `public struct ErasureLedgerEntry: Sendable, Equatable`. Records that a row id was erased: stores the fact of erasure, never the content. Rust parity pending. |
| `ErasureOverlay` | `Sources/PersistenceKit/ErasureOverlay.swift:24` | SPEC B-28. Read-path decorator (caseless enum namespace) that hides expunged content. Swift: `public enum ErasureOverlay`. Two-phase fail-closed: any row id in the erasure ledger returns payload nulled regardless of which temporal version was selected (the node-integrity contract §14). Rust parity pending; |
| `ErasureOverlayConfig` | `Sources/PersistenceKit/ErasureOverlayConfig.swift:11` | Configuration for the `ErasureOverlay` decorator. Swift: `public struct ErasureOverlayConfig: Sendable`. Rust parity pending; |
| `ErasureLedgerTables`, `ErasureLedgerSchema`, `ErasureLedgerOps` | `Sources/PersistenceKit/ErasureLedgerTables.swift:8`, `ErasureLedgerSchema.swift:9`; `Sources/PersistenceKit/ErasureLedgerOps.swift:11` | SPEC B-28. The ledger's table name (`ErasureLedgerTables.ledger = "erasure_ledger"`), its append-only `TableDeclaration` (`ErasureLedgerSchema.ledgerTable`: `drawer_id` TEXT primary key, `erased_hlc` HLC), and the operations `recordErasure(rowStore:drawerId:erasedHlc:)`, `isErased(rowStore:drawerId:) -> Bool` and `lookupErasure(rowStore:drawerId:) -> ErasureLedgerEntry?`. Both lookups match a `drawer_id` in any of `RowKeyDerivation.idSpellings(fromText:)` of the id given (SPEC B-28, D-5). Rust parity pending. |
| `GCPin` | `Sources/PersistenceKit/GCPin.swift:19` | Snapshot-aware garbage collection pin (caseless enum namespace). Swift: `public enum GCPin`. Rust ships equivalent free functions (`minimum_retainable_hlc`, `is_pinned`) in `rust/src/gc_pin.rs`; there is no Rust type named `GCPin`. See "GC pin" cross-leg table in the Snapshot registry subsection above. |
| `KeychainKeyStore` | `Sources/PersistenceKitSQLite/KeychainKeyStore.swift:47` | Keychain-backed per-install SQLCipher key (§ 2). Apple-platform binding; Rust reads `db.key` through `load_install_key`. |
| `ObserverRegistryRef` | `Sources/PersistenceKit/HashingRowStore.swift:38` | `HashingRowStore.ObserverRegistryRef = @Sendable (DirtyChainEvent) async -> Void`, the `dirtyChainSink:` closure of `HashingRowStore.init(backing:config:dirtyChainSink:)`. Rust uses `DirtyChainHub`. |
| `StorageMaintenance.normalizeGeometry()`, `GeometryNormalizationReport` | `Sources/PersistenceKit/StorageMaintenance.swift:58`, `Sources/PersistenceKit/GeometryNormalizationReport.swift:19` | § 12. No Rust twin. |
| `_geometryNormalizationTestHookAfterSiblingCreation` | `Sources/PersistenceKitSQLite/GeometryNormalizationTestHook.swift:17` | Public global test hook (§ 2). |
| `WriteHold`, `OuterHandleWriteInsideBlock`, `DecoratedTransaction` | `Tests/PersistenceKitTestSupport/` | Test doubles in the `PersistenceKitTestSupport` product: `WriteHold` (actor; `waitUntilReached()`, `release()`, nested `Failure` error) parks a write until released; `OuterHandleWriteInsideBlock` is the error `BlockHandleOnlyStorage` raises; `DecoratedTransaction` wraps a `StorageTransaction`. No Rust twin. |

### Test-support scope concordance

| Swift | Rust | Intentional difference |
|---|---|---|
| `SQLiteInitializeOverride`, `withSQLiteInitializeOverride` in `PersistenceKitSQLiteTestSupport` | `SqliteInitializeOverride`, `with_sqlite_initialize_override` in `persistence_kit::test_support` | Swift TaskLocal child-task inheritance (not detached tasks); Rust thread-local, no spawned-thread inheritance. Swift's separate SQLite product is empty outside DEBUG; Rust's single test-support feature forwards the upstream seam and refuses builds without debug assertions. Signatures and examples: § 1. |
| `setSkipSummarySink(_:)` on `SQLiteStorage` and `PostgreSQLStorage` (internal) | `SqliteStorage::set_skip_summary_sink`, `PostgresStorage::set_skip_summary_sink` (`cfg(test)` or `test-support`) | Both route the lenient scans' one summary line to a test sink. The Swift setters are internal, reached through a testable import; the Rust setters exist only under `cfg(test)` or the `test-support` feature. Neither is production surface. |

| `PostgreSQLTestDatabase.requiredSwitchDecision(url:required:)`, `PostgreSQLTestDatabase.RequiredSwitchDecision`; `requireBaseURL(sourceLocation:)` / `decision` | `persistence_kit::pg_test_support::required_switch_decision`, `RequiredSwitchDecision`; `pg_base_url` | Swift uses `POSTGRES_TEST_URL` and a separate test-only library product; Rust uses `PERSISTENCEKIT_PG_URL` and a feature-gated module. Both use `POSTGRES_TEST_REQUIRED` (§ 1, § 5). |
| `PostgreSQLTestDatabase` (fresh-database path) | `persistence_kit::pg_test_support::TestDatabase` | A guard value in Rust; a caseless namespace with a test trait in Swift (§ 1). |
| `PostgreSQLTestDatabase.create(base:)` | `TestDatabase::create` | Swift names databases `moot_test_<pid>_<16 hex>`, Rust `moot_test_<pid>_<32 hex>` (§ 5). |
| `PostgreSQLTestDatabase.drop(name:base:)` | `Drop` for `TestDatabase` | Swift's direct `drop` awaits its DROP; Rust's `Drop` queues it and does not wait (§ 5). |
| the `.freshPostgreSQLDatabase` trait | `TestDatabase::from_env` | Both apply the switch and create; Rust returns `None` on a skip and panics on `Fail` (§ 1). |
| the `(name, url)` tuple of `create(base:)` | `TestDatabase::name()`, `TestDatabase::url()` | Rust also derefs to `str` (the URL). |
| `PostgreSQLTestDatabase.replacingDatabase(in:with:)` | (private URL rewrite) | Public in Swift; private in Rust. |
| (none) | `TestDatabase::create_icu` | Rust-only test support: it needs the module's private dropper, and Swift builds its ICU database inside its test (`PostgreSQLTextOrderBytesTests.swift`, `withICUStorage`). |

### Encryption types

| Swift | Rust | Notes |
|---|---|---|
| `EncryptionMode` | `EncryptionMode` | Four cases: `plaintext`/`Plaintext`, `rowEncryption`/`RowEncryption`, `fullDatabase`/`FullDatabase`, `off`/`Off`. Mode 3 (`fullDatabase`) is whole-file encryption: **SQLCipher on every platform** (CommonCrypto on Apple, OpenSSL FIPS on Rust), not per-row; the content seam is a no-op for it. `off`/`Off` (ADR 0267, 0279): the ordinary and admission opens never read `db.key` and never load, mint or restore a key; a new or empty file is created plaintext; encryption pending is always false; shards are plaintext; a ciphertext file is refused with `backendUnavailable` / `BackendUnavailable` naming the estate path; the R-55, R-93 and R-123 refusals still apply. Every reader of the estate's at-rest posture treats it as plaintext (SPEC "The file decides"). |
| `EstateEncryptionConfig` | `EstateEncryptionConfig` | `mode`, `keyIdentifier`/`key_identifier`, key is `package`/`pub(crate)` scoped. Constructors: `.plaintext` static / `plaintext()`, `.off` static / `off()` (no key, no identifier), `init(_ mode:)` / `row_encryption()`, `full_database()`, and **`.fullDatabase(key:)` (Swift) / `full_database_with_key(key)` (Rust)** for the stable per-install key. Either accepts any key; a key that is not 32 bytes is refused with `invalidConfiguration` / `InvalidConfiguration` when the estate is constructed or a shard created (SPEC B-12, "The key form"). Key source: **`KeychainKeyStore` (Swift)** loads (`loadKey`) and first-creates the per-install key in the Keychain: `createFirstKey(inDirectory:)` and `loadOrCreateKey(inDirectory:)` run the R-78 scan of the estate's directory before they mint; the no-directory `createFirstKey()` and `loadOrCreateKey()` are retained under R-81 and do not scan. Rust loads `INSTALL_KEY_FILE` (`db.key`) with `load_install_key`, and the resident services create it with `ensure_install_key(estates_dir, backup)`, which goes through EstateEncryption's `load_install_key` / `create_install_key` (the create runs the R-78 scan) |
| `AeadProvider` (protocol) | `AeadProvider` (trait) | Two methods: `encrypt(_:key:)` / `encrypt(plaintext, key)`, `decrypt(_:key:)` / `decrypt(ciphertext, key)`. Conformers must generate a fresh random nonce per encrypt. Wire layout `[12-byte nonce][16-byte tag][ciphertext]` is identical in both ports |
| `CryptoKitAeadProvider` | `AesGcmAeadProvider` | Default provider behind the seam. Swift uses CryptoKit AES.GCM; Rust uses the `aes-gcm` crate (C-1 exception). Both implement standard AES-GCM-256; cross-decryptable |
| `RowCrypto` | `RowCrypto` | Thin wrapper calling through `AeadProvider`. Swift: `RowCrypto.encrypt(_:key:provider:)`. Rust: `RowCrypto::encrypt(plaintext, key, provider)`. Provider defaults to the CryptoKit/aes-gcm default |

### AeadProvider seam design

The seam lives in the core `PersistenceKit` target (Swift, `AeadProvider.swift`, `CryptoKitAeadProvider.swift` and `RowCrypto.swift`:
`AeadProvider`, `CryptoKitAeadProvider` and `RowCrypto` are `package`-scoped,
so only the package's own targets name them) and in `encryption.rs` (Rust,
`pub` and re-exported from the crate root). No consumer names `AeadProvider` directly;
`SQLiteBackend` / the Rust SQLite backend call `RowCrypto` which delegates
to the provider. The default provider is wired at backend construction time
and can be replaced by injecting an alternate conformer.

Key invariants shared by both ports:
- **Fresh nonce per encrypt.** Never reuse a nonce under a given key (OsRng
  in Rust, `AES.GCM.Nonce()` in Swift: both use the OS CSPRNG).
- **No key logging.** Keys extracted to raw bytes for the provider interface;
  the local binding is not stored or logged.
- **Authentication on decrypt.** Tampered input throws, never returns corrupt plaintext.
- **Wire layout.** `[12-byte nonce][16-byte GCM tag][ciphertext]` in both ports,
  enabling cross-decryptability between Swift and Rust.

### At-rest encryption wiring in the SQLite backend (both ports)

Both the Swift `SQLiteBackend` and the Rust `SqliteRowStore` wire the
encryption seam at the storage layer:

| Path | Swift | Rust | Notes |
|---|---|---|---|
| Write (insert / upsert / update) | `encryptedForWrite` → encrypt protected columns → stamp `keyID` | `encrypted_for_write` → encrypt protected columns → stamp `keyID` | Every write verb seals. Only for `mode != .plaintext` and tables declaring protected columns |
| Read (query / query_projected) | `decryptedForRead` → decrypt protected columns | `decrypted_for_read` → decrypt protected columns | Only when `keyID` matches estate key identifier. Opens the envelope as a blob, or as text in the sealed form PostgreSQL stores: `\x`, then an even-length run of lowercase hex decoding to at least 28 bytes. Any other value passes through (SPEC B-12b) |
| Write-boundary guard (all verbs) | `assertContentKeyIDInvariant` | `assert_content_key_id_invariant` | Runs beneath the seam on insert, upsert and update. Rejects non-empty TEXT in a protected column on an encrypting estate regardless of `keyID`: ciphertext is a blob, so text means the seam did not run. Blob, null/absent and empty text (erasure scrub) are accepted |
| Whole-file key at admission (Mode 3) | `SQLiteStorage.admit` keys with the configured key only | `SqliteStorage::admit` keys with the configured key or EstateEncryption's load-only `read_install_key`; never `load_install_key`, `new_database_key` or `ensure_install_key` | Load-only: nothing is minted, restored or written beside the file. An unreadable install key is refused with `BackendUnavailable` naming `<dir>/db.key`; the ordinary open or `mootx01 upgrade` restores it (SPEC B-12, B-35) |

Interception is by **(table, column) pair**, never by column name alone. The
protected columns are `"content"`, `"ssc_facts"` and `"subject"` on the `drawers` table
(schema 19, which declares no `"distilled"` column), and
`"value"` on GeniusLocusKit's `estate_preferences` table (the estate
preferences, including the Jev judge's API key; 3.12.0);
`"keyID"` is the key-identifier column the seam stamps on every row it seals. A table absent from the map passes through untouched in
both directions and never receives a `keyID` stamp.

A table joins the map only when it BOTH carries content or content-derived
text AND declares a `keyID` column: the seam stamps `keyID` on write, so a
mapped table without that column would produce a write naming a column that
does not exist. `drawers` and `estate_preferences` are the only tables in the
schema declaring `keyID`, which makes the map maximal rather than merely
current. Two shapes
are deliberately outside it: `kg_facts.subject` (the subject term of an S-P-O
triple, indexed for equality, on a table with no `keyID`) and dataset tables
`ds_<uuid>` (caller-supplied column names, no `keyID`: a boundary, not
protection: such a column is written in the clear on an encrypting estate).

That pair is not an inventory of every content-bearing column in the estate.
`corpus_documents.text` and `.dense_text` hold document body text on the same
physical database through the same seam and are content-derived, but the table
declares no `keyID`, so they are at rest in the clear. That is an open gap
awaiting a schema change rather than a deliberate exemption, and it is tracked
separately; Mode 2 is not an end-to-end at-rest content guarantee until
it closes. Plaintext mode is a no-op on every path. Cross-port compatibility applies to Mode 2
(RowEncryption) only: a Mode 2 content value encrypted by the Swift backend
is decryptable by the Rust backend because both use AES-GCM-256 with the same
`[nonce][tag][ciphertext]` envelope layout and the same key bytes from
`EstateEncryptionConfig.key`. Mode 3 (FullDatabase) uses SQLCipher on every platform (CommonCrypto
backend on Apple, OpenSSL FIPS on Rust). Apple Data Protection and
FileVault are additive defense-in-depth layers, not the encryption
mechanism. The ports never share a physical file, so Mode 3 parity is
behavioral (same rows retrieved), not on-disk byte-identical.

### Pre-encryption orphan refusal in the SQLite backend (both ports)

Every SQLite entry point that would open, create or attach an estate or shard
file runs EstateEncryption's pre-encryption orphan guard on that path first
(SPEC R-93, R-123; ESTATEENCRYPTION_SPEC § 4.1). The guard refuses when the
canonical path is absent or a zero-length regular file and `<path>.pre-encryption`
exists; any other canonical entry passes. The refusal is
`StorageError.backendError` in Swift and `StorageError::BackendError` in Rust,
carrying the guard's message verbatim, and nothing is written. It is the
PersistenceKit side of ESTATEENCRYPTION_INTERFACE caller duty 12.
`apply_install_encryption_to_conn_with_backup` is one too, through
`decide_file_key`. Its caller's open through `sqlite_open_v2` creates an absent file first,
so the guard sees a zero-byte file and refuses it when an aside exists; the
refusal leaves that file on disk. The table names its caller duty.

| Entry point | Swift | Rust |
|---|---|---|
| Estate open or create, every encryption configuration | `SQLiteStorage(configuration:)`, through the internal `SQLiteConnection.init`. For a ciphertext-classed file, `SQLiteStorage.init` runs the guard after the R-55 check and before the "not a plaintext SQLite file" refusal (R-123) | `SqliteStorage::new`: the `Absent` and `Empty` arms of the key decision (`decide_file_key`), the `Ciphertext` arm after the R-55 check, and the row-encryption branch, which skips that decision and calls the guard itself |
| Admission open (SPEC B-35) | `SQLiteStorage.admit(configuration:)`, on the estate path before opening | `SqliteStorage::admit`, likewise |
| Reopen after close | Internal `SQLiteConnection.reopen()` | None: Rust has no reopen |
| Reopen after geometry swap | Internal `SQLiteConnection.reopenAfterGeometrySwap()`, called by `normalizeGeometry` | None: Rust has no geometry swap (§ 12) |
| Shard create | `SQLiteShard(url:configuration:)` | `SqliteShard::create` |
| Shard merge | `SQLiteStorage.mergeShard(url:copySQL:)` | `Storage::merge_shard` on `SqliteStorage` |
| Raw-connection helpers | None | `attach_with_install_key` and `apply_install_encryption_to_conn_with_backup`, which return the refusal as `SQLITE_CANTOPEN` carrying the guard text; the first refuses before the ATTACH. The second runs through `decide_file_key`: when the path was absent, its caller's open through `sqlite_open_v2` has created a zero-byte file, and a refusal leaves that file on disk. The caller must call `persistence_kit::encryption::check_pre_encryption_orphan` on the path before opening it through `sqlite_open_v2`, so that a refused call creates nothing. |

On a keyed branch, each entry point above that applies a key runs the cipher check
after its key and after this guard: `PRAGMA <schema>.cipher_status` must return
`1`, or the call is refused with the cipher-check text and writes nothing (SPEC
B-12, "The cipher check"). The geometry-swap reopen applies no key, so it makes no
check. The guard runs first, so an orphaned path never reaches a key.

The Swift reopen paths are internal to the SQLite backend and are not public
API, so they have no entry in § 2. The two Swift reopen rows have no Rust twin,
because Rust has neither a reopen nor a geometry swap. Test vectors:
`PreEncryptionOrphanGuardTests.swift` (Swift, V1 to V19) and
`preencryption_orphan_guard_tests/` (Rust, V1 to V8 and V11 to V18). The numbers
are not shared across the ports: V9, V10, V14 and V15 are Swift reopen cases, and
V11 is the Rust raw-connection ATTACH case.

### EstateConfiguration field parity

| Field | Swift | Rust |
|---|---|---|
| Estate identifier | `estateID: UUID` | `estate_id: uuid::Uuid` (both: not read by the PostgreSQL backend, SPEC I-9a) |
| Backend selection | `backend: BackendConfiguration` | `backend: BackendConfiguration` |
| Encryption config | `encryptionConfig: EstateEncryptionConfig` | `encryption_config: EstateEncryptionConfig` |
| Cache config | `cacheConfig: EstateCacheConfig` | `cache_config: EstateCacheConfig` |
| Novel-token tagger | `novelTokenTagger: NovelTokenTaggerChoice` default `.hmm` | `novel_token_tagger: NovelTokenTaggerChoice` default `Hmm` |
| Residency hint | `residencyHint: ResidencyHint` default `.ramResident` | `residency_hint: ResidencyHint` default `RamResident` |
| SQLite cache size | `sqliteCacheSize: Int?` default `nil` | `sqlite_cache_size: Option<i64>` default `None` |
| SQLite temp store | `sqliteTempStore: SQLiteTempStore` default `.sqliteDefault` | `sqlite_temp_store: SqliteTempStore` default `SqliteDefault` |
| SQLite synchronous level | `sqliteSynchronous: SQLiteSynchronous` default `.normal` | `sqlite_synchronous: SqliteSynchronous` default `Normal` |
| Install key backup | none (the Keychain) | `install_key_backup: Option<InstallKeyBackup>` default `None` (platform default) |

### `NovelTokenTaggerChoice` parity (SPEC I-20)

| Concept | Swift | Rust | Notes |
|---|---|---|---|
| HMM tagger | `case hmm` | `Hmm` | Deterministic, cross-port, always valid |
| NLTagger | `case nlTagger` | `NlTagger` | Apple-only in Swift; schema-parity only in Rust; `new_with_tagger(NlTagger)` returns `StorageError::InvalidConfiguration` on Rust |
| Default | `.hmm` / `NovelTokenTaggerChoice.default` | `Default::default()` → `Hmm` | |
| Rust validation | Swift: both cases valid | Rust: `new_with_tagger(NlTagger)` returns `StorageError::InvalidConfiguration` | Fail-closed per SPEC I-20 |

---

## § 8: PersistenceKitReplication module (full-snapshot)

The `PersistenceKitReplication` library target (Swift) and `replication` module
(Rust) expose a generic full-snapshot primitive for copying estates between storage
backends. No existing target gains a dependency on this library; consumers opt in
by adding the dependency explicitly.

### Types

| Type | Swift | Rust | Role |
|---|---|---|---|
| `ReplicationCursor` | `struct ReplicationCursor: Sendable, Equatable` | `struct ReplicationCursor` | Watermark returned after flush/hydrate |
| `ReplicationError` | `enum ReplicationError: Error, Sendable, Equatable` | `enum ReplicationError` | Closed error enum (schemaMismatch, storageFailure) |

### Entry points

| Name | Swift signature | Rust signature |
|---|---|---|
| `replicate` | `static func replicate(from:to:schema:) async throws -> ReplicationCursor` | `pub fn replicate(source, destination, schema) -> Result<ReplicationCursor, ReplicationError>` |
| `flush` | `static func flush(from:into:schema:) async throws -> ReplicationCursor` | `pub fn flush(source, destination, schema) -> Result<ReplicationCursor, ReplicationError>` |
| `hydrate` | `static func hydrate(into:from:schema:) async throws -> ReplicationCursor` | `pub fn hydrate(in_memory, durable, schema) -> Result<ReplicationCursor, ReplicationError>` |

### Swift/Rust concordance

| Behavioural contract | Swift | Rust |
|---|---|---|
| Schema gate | `source.currentSchemaVersion(for: schema.kitID)` vs `destination.currentSchemaVersion(for: schema.kitID)`, both must equal `schema.version` | Same: `current_schema_version_for(&schema.kit_id)` on source and destination, both must equal `schema.version` |
| Atomicity | `destination.transaction(isolation: .serializable)` wrapping all row upserts + `auditLog.appendBatch` | `destination.transaction(IsolationLevel::Serializable, &mut \|txn\| { ... })` |
| Generated column filter | `Set(table.generatedColumns.map(\.name))` | `table.generated_columns.iter().map(\|g\| g.name.clone()).collect::<BTreeSet<_>>()` |
| Conflict columns | `table.primaryKey` (NOT `RowHandle.key`) | `table.primary_key` (NOT `RowHandle.key`) |
| Audit copy path | `source.auditLog.iterate(after: nil, rowID: nil, limit: Int.max)` → `txn.auditLog.appendBatch` | `source.audit_log().iterate(None, None, usize::MAX)` → `audit_log.append_batch` |
| Blob copy | `source.blobStore.listKeys()` → sort → `source.blobStore.get(key:)` each, then `txn.blobStore.put(key:bytes:)` inside the serializable transaction. Fail-loud on TOCTOU gap (key present in listKeys but absent in get). Idempotent: repeated flush with unchanged blobs is a no-op. | Same |
| HLC watermark | Max `HLC` across all row `.hlc` TypedValues + all `AuditEvent.hlc` | Same |

### ReplicationCursor fields

| Field | Swift | Rust | Meaning |
|---|---|---|---|
| HLC watermark | `hlcWatermark: HLC?` | `hlc_watermark: Option<HLC>` | Max HLC seen; `nil`/`None` if source was empty |
| Row count | `rowsWritten: Int` | `rows_written: usize` | Total rows upserted across all tables |
| Audit count | `auditEventsWritten: Int` | `audit_events_written: usize` | Total audit events copied |
| Blob count | `blobsWritten: Int` | `blobs_written: usize` | Total blobs written; 0 for an empty source or sourceless blob store |

### Source files

| Language | File |
|---|---|
| Swift | `Sources/PersistenceKitReplication/ReplicationCursor.swift` |
| Swift | `Sources/PersistenceKitReplication/ReplicationError.swift` |
| Swift | `Sources/PersistenceKitReplication/StorageReplicator.swift` |
| Swift | `Sources/PersistenceKitReplication/IncrementalReplicationSession.swift` |
| Swift tests | `Tests/PersistenceKitReplicationTests/` (`ReplicationConformanceTests`, `IncrementalReplicationTests`, `SnapshotReplicationTests`, `EncryptedReplicationTests`, `SecurityHardeningTests`) |
| Rust | `rust/src/replication.rs` (module `replication`) |
| Rust | `rust/src/incremental_replication.rs` (module `incremental_replication`) |
| Package | `Package.swift` (product `PersistenceKitReplication`, target `PersistenceKitReplication`, testTarget `PersistenceKitReplicationTests`) |
| Rust module | `rust/src/lib.rs` (`pub mod replication;`, `pub mod incremental_replication;`) |

### Port differences

- None in the schema gate: the Rust `Storage` trait carries
  `current_schema_version_for(kit_id)`, the twin of `currentSchemaVersion(for:)`;
  all three backends override it, and both the full-snapshot and the
  incremental replication gates compare the per-kit version against
  `schema.version` in both ports. The trait default (for an implementor that
  does not override) falls back to the global `current_schema_version()`.
  Every backend reads an absent ledger as 0 and throws every other read failure
  (SPEC B-33), and the gate then applies its ordinary comparison, in both ports:
  it passes only when the source's and the destination's per-kit versions both
  equal `schema.version`. A side with no ledger reads 0, so with `schema.version`
  0 it passes when the other side also reads 0, and with any other
  `schema.version` it fails as a version mismatch rather than as a read error.
- Shape only: the Swift dirty-tracking helpers are actors, the Rust ones
  owned-state structs (§ 7).

---

## § 9: StorageIntrospection surface

### `StorageStats`

Closed value struct returned by `StorageIntrospection.stats(now:)`.
Fields not meaningful for a given backend are nil (SPEC § 8, I-17).

**Swift:**

```swift
public struct StorageStats: Sendable, Equatable {
    public let logicalSizeBytes: Int64
    public let pageSize: Int?
    public let pageCount: Int?
    public let freelistPageCount: Int?
    public let walFrameCount: Int?
    public let cacheHitRatio: Double?
    public let transactionCommitCount: Int64?
    public let transactionRollbackCount: Int64?
    public let deadlockCount: Int64?
    public let lockContention: Bool?
    public let rowCount: Int?
    public let blobCount: Int?
    public let capturedAt: Date

    public init(
        logicalSizeBytes: Int64,
        pageSize: Int? = nil,
        pageCount: Int? = nil,
        freelistPageCount: Int? = nil,
        walFrameCount: Int? = nil,
        cacheHitRatio: Double? = nil,
        transactionCommitCount: Int64? = nil,
        transactionRollbackCount: Int64? = nil,
        deadlockCount: Int64? = nil,
        lockContention: Bool? = nil,
        rowCount: Int? = nil,
        blobCount: Int? = nil,
        capturedAt: Date
    )
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct StorageStats {
    pub logical_size_bytes: i64,
    pub page_size: Option<i32>,
    pub page_count: Option<i32>,
    pub freelist_page_count: Option<i32>,
    pub wal_frame_count: Option<i32>,
    pub cache_hit_ratio: Option<f64>,
    pub transaction_commit_count: Option<i64>,
    pub transaction_rollback_count: Option<i64>,
    pub deadlock_count: Option<i64>,
    pub lock_contention: Option<bool>,
    pub row_count: Option<usize>,
    pub blob_count: Option<usize>,
    pub captured_at_secs: i64,   // Unix seconds, caller-injected (I-16)
}
```

### `StorageIntrospection`

Optional-capability protocol separate from `Storage`. Consumers probe
with `as? StorageIntrospection`; existing Storage call sites are
unaffected (SPEC § 8, I-15).

**Swift:**

```swift
/// Optional-capability protocol that backends conform to independently
/// of `Storage`. Probe with `as? StorageIntrospection`.
public protocol StorageIntrospection: Sendable {
    /// Returns a snapshot of backend-specific storage statistics.
    /// - Parameter now: caller-injected timestamp — never call Date() internally (I-16).
    func stats(now: Date) async throws -> StorageStats
}
```

**Rust:**

```rust
/// Optional introspection capability; separate from `Storage`.
/// Probe with `downcast_ref::<ConcreteBackend>()` or `as dyn StorageIntrospection`.
pub trait StorageIntrospection {
    /// Returns a snapshot of backend-specific storage stats.
    /// `now_secs`: caller-injected Unix timestamp in seconds (I-16).
    fn stats(&self, now_secs: i64) -> StorageResult<StorageStats>;
}
```

### Swift/Rust concordance

| Concept | Swift | Rust | Notes |
|---|---|---|---|
| Stats value type | `StorageStats` (`StorageStats.swift`) | `StorageStats` (`introspection.rs`) | `Sendable + Equatable` / `Debug + Clone + PartialEq` |
| Protocol / trait | `StorageIntrospection` (`StorageIntrospection.swift`) | `StorageIntrospection` (`introspection.rs`) | Separate from `Storage`; optional capability |
| Timestamp field | `capturedAt: Date` | `captured_at_secs: i64` | Both are caller-injected (I-16) |
| SQLite conformer | `extension SQLiteStorage: StorageIntrospection` | `impl StorageIntrospection for SqliteStorage` | `SQLiteStorage+StorageIntrospection.swift` / `sqlite/impl_storage_introspection_for_sqlite_storage.rs` |
| PostgreSQL conformer | `extension PostgreSQLStorage: StorageIntrospection` | `impl StorageIntrospection for PostgresStorage` | `PostgreSQLStorage+StorageIntrospection.swift` / `postgres/postgres_storage_impl_introspection.rs` |
| InMemory conformer | `extension InMemoryStorage: StorageIntrospection` | `impl StorageIntrospection for InMemoryStorage` | `InMemoryStorage+StorageIntrospection.swift` / `inmemory/in_memory_storage/storage_introspection_impl.rs` |
| WAL frame count source | Filesystem stat of `<path>-wal` | `std::fs::metadata(&wal_path)` | No checkpoint lock (I-18) |
| Rollback counter | `InMemoryStateActor.rollbackStats: Int64` | `rollback_count: Arc<Mutex<i64>>` | Outside snapshotted State (I-19) |

### Source files

| Language | File | Role |
|---|---|---|
| Swift | `Sources/PersistenceKit/StorageStats.swift` | `StorageStats` struct |
| Swift | `Sources/PersistenceKit/StorageIntrospection.swift` | `StorageIntrospection` protocol |
| Swift | `Sources/PersistenceKitSQLite/SQLiteStorage+StorageIntrospection.swift` | `extension SQLiteStorage: StorageIntrospection` |
| Swift | `Sources/PersistenceKitPostgreSQL/PostgreSQLStorage+StorageIntrospection.swift` | `extension PostgreSQLStorage: StorageIntrospection` |
| Swift | `Sources/PersistenceKitInMemory/InMemoryStorage+StorageIntrospection.swift` | `extension InMemoryStorage: StorageIntrospection` |
| Swift tests | `Tests/PersistenceKitSQLiteTests/SQLiteIntrospectionTests.swift` | 11 tests |
| Swift tests | `Tests/PersistenceKitInMemoryTests/InMemoryIntrospectionTests.swift` | 9 tests |
| Rust | `rust/src/introspection.rs` | `StorageStats` + `StorageIntrospection` trait |
| Rust | `rust/src/sqlite/impl_storage_introspection_for_sqlite_storage.rs` | `impl StorageIntrospection for SqliteStorage` |
| Rust | `rust/src/postgres/postgres_storage_impl_introspection.rs` | `impl StorageIntrospection for PostgresStorage` |
| Rust | `rust/src/inmemory/in_memory_storage/storage_introspection_impl.rs` | `impl StorageIntrospection for InMemoryStorage` |
| Rust tests | `rust/tests/inmemory_tests/introspection.rs` | 7 introspection tests appended |
| Rust tests | `rust/tests/sqlite_conformance/introspection.rs` | 9 introspection tests appended |

---

## § 10: Self-Report Telemetry Surface

Wires the existing `StorageIntrospection` / `StorageStats` surface to emit
DB-layer health metrics via IntellectusLib. Off by default.

### Swift

**Source file:** `Sources/PersistenceKit/reportStorageStats.swift`

```swift
/// Capture a StorageStats snapshot from `storage` and emit all non-nil
/// fields as StatSample.metric samples via Intellectus.report.
///
/// When Intellectus.isEnabled is false (the default), returns immediately
/// after a single AtomicBool load + branch without calling stats(now:).
///
/// Parameters:
/// - storage: Any StorageIntrospection conformer.
/// - estateID: Carried as the "estate" tag on every emitted metric.
/// - now: Caller-supplied Date (determinism rule — never call Date() inside engine).
public func reportStorageStats(
    _ storage: any StorageIntrospection,
    estateID: String,
    now: Date
) async
```

### Rust

**Source file:** `rust/src/telemetry.rs`

```rust
/// Capture a StorageStats snapshot from `storage` and emit all non-None
/// fields as StatSample::Metric samples via the report! macro.
///
/// When Intellectus::is_enabled() is false (the default), returns
/// immediately after a single AtomicBool load + branch.
pub fn report_storage_stats(
    storage: &dyn StorageIntrospection,
    estate_id: &str,
    now_secs: i64,
)
```

### Metric namespace

All metrics are emitted in the `persistence.db.*` namespace.

| Metric name | Backend | Description |
|---|---|---|
| `persistence.db.size_bytes` | All | Logical DB size in bytes |
| `persistence.db.page_size` | SQLite | Page size in bytes |
| `persistence.db.page_count` | SQLite | Total allocated pages |
| `persistence.db.freelist_pages` | SQLite | Unused (freelist) pages |
| `persistence.db.wal_frames` | SQLite | WAL frame count since last checkpoint |
| `persistence.db.cache_hit_ratio` | PostgreSQL | Buffer-cache hit ratio (0.0–1.0) |
| `persistence.db.tx_commits` | PostgreSQL | Committed transactions |
| `persistence.db.tx_rollbacks` | PostgreSQL, InMemory | Rolled-back transactions |
| `persistence.db.deadlocks` | PostgreSQL | Deadlock count |
| `persistence.db.lock_contention` | SQLite, PostgreSQL | Lock contention flag (1.0/0.0) |
| `persistence.db.row_count` | InMemory | Total row count across all tables |
| `persistence.db.blob_count` | InMemory | Blob store entry count |

Fields that are `nil` / `None` for a given backend are not emitted.

### Common tags

Every emitted metric carries:

```
"kit":    "PersistenceKit"
"estate": <estateID>
```

### Invariants

See SPEC § 9 (T-1 through T-8) for the full invariant set.

### IntellectusLib dependency

The telemetry surface depends on IntellectusLib, the lightweight metrics-emission
library that carries the `report` sink and `StatSample` types. PersistenceKit
depends on it in both ports (Swift target and test targets; Rust crate via path
dependency). IntellectusLib has zero in-repo dependencies, so the
`PersistenceKit → IntellectusLib` edge introduces no layering cycle.

### Test sources

| Language | File | Tests |
|---|---|---|
| Swift | `Tests/PersistenceKitInMemoryTests/PersistenceKitTelemetryTests.swift` (§1, §2), `PKTelemetryInMemoryShapeTests.swift` (§3) and `PKTelemetryInMemoryConformanceTests.swift` (§4) | 4 suites, 10 tests (InMemory backend) |
| Swift | `Tests/PersistenceKitSQLiteTests/PersistenceKitSQLiteTelemetryTests.swift` and `PKSQLiteTelemetryConformanceTests.swift` (§4) | 4 suites, 8 tests (SQLite backend) |
| Swift | `Tests/PersistenceKitConformance/GlobalTestLock.swift` | Actor mutex: Intellectus singleton isolation, shared by both test targets |
| Rust | `rust/tests/telemetry_tests/` | 10 tests (InMemory backend) |

## § 11: Layout signatures and table inventories (SPEC § 10)

### `SchemaDeclaration.layoutSignatureText()` / `layout_signature_text`

Canonical, cross-port byte-identical structural rendering of a schema
declaration (kitID/version deliberately excluded). Companion digest
helper for logs.

**Swift:**

```swift
extension SchemaDeclaration {
    public func layoutSignatureText() -> String
    public func layoutSignatureDigest() -> String   // FNV-1a 64, hex
}
extension TableDeclaration {
    public func layoutSignatureText() -> String
}
```

**Rust:**

```rust
pub fn layout_signature_text(schema: &SchemaDeclaration) -> String;
pub fn layout_signature_digest(schema: &SchemaDeclaration) -> String;
pub fn table_layout_signature_text(table: &TableDeclaration) -> String;
```

### `DatabaseInventory.capture` / `capture_inventory`

Deterministic per-table row counts + order-independent content folds
over canonically encoded rows, with per-table column exclusions for
wall-clock-stamped columns. See SPEC § 10 for the encoding table.

**Swift:**

```swift
public struct TableInventory: Sendable, Equatable {
    public let table: String
    public let rowCount: Int
    public let contentFold: String
}
public enum DatabaseInventory {
    public static func capture(
        storage: any Storage,
        tables: [String],
        excludingColumns: [String: Set<String>] = [:]
    ) async throws -> [TableInventory]
    public static func canonicalRowEncoding(_ row: StorageRow, excluding: Set<String>) -> String
    public static func canonicalValueEncoding(_ value: TypedValue) -> String
}
```

**Rust:**

```rust
pub struct TableInventory { pub table: String, pub row_count: usize, pub content_fold: String }
pub fn capture_inventory(
    storage: &Arc<dyn Storage>,
    tables: &[&str],
    excluding_columns: &BTreeMap<String, BTreeSet<String>>,
) -> StorageResult<Vec<TableInventory>>;
pub fn canonical_row_encoding(row: &StorageRow, excluded: &BTreeSet<String>) -> String;
pub fn canonical_value_encoding(value: &TypedValue) -> String;
```

---

## § 12: Storage maintenance surface (SPEC § 11)

Swift (`PersistenceKit` core declares the protocol; backends conform):

```swift
public enum StorageMaintenancePhase: String, Sendable, Codable, CaseIterable {
    case preflight, walCheckpoint, vacuum, introspection
}
public struct StorageMaintenanceProgress: Sendable, Equatable {
    public let phase: StorageMaintenancePhase
    public let completedPhases: Int
    public let totalPhases: Int
}
public struct StorageMaintenanceReport: Sendable, Equatable, Codable {
    public let backend: String          // "sqlite" | "postgresql" | "inmemory"
    public let performed: Bool
    public let note: String?
    public let pageSizeBytes, pageCountBefore, pageCountAfter: Int64
    public let freelistPagesBefore, freelistPagesAfter: Int64
    public let fileSizeBytesBefore, fileSizeBytesAfter: Int64
    public let walBytesBefore, walBytesAfter: Int64
    public let reclaimedBytes: Int64
    public let durationSeconds: Double
    public static func noOp(backend: String, note: String) -> StorageMaintenanceReport
}
/// Outcome of geometry normalization: detecting and correcting a nonzero SQLite
/// per-page reserved-bytes field (file header byte 20) on a plaintext estate,
/// which blocks the keyless ATTACH that VACUUM preparation needs. The repair
/// exports the content to a fresh plaintext sibling and renames it over the
/// original. Encrypted (Mode 3) estates are skipped: their reserve bytes belong
/// to SQLCipher's per-page authentication.
public struct GeometryNormalizationReport: Sendable, Equatable, Codable {
    public let normalized: Bool          // true when the swap ran
    public let reserveBytesBefore: Int   // 0 when no work was done
    public let durationSeconds: Double   // 0 for no-ops
    public init(normalized: Bool, reserveBytesBefore: Int, durationSeconds: Double)
    public static func noOp(reserveBytesBefore: Int = 0) -> GeometryNormalizationReport
}
public enum StorageMaintenanceError: Error, Equatable, Sendable {
    case notQuiescent(reason: String)
    case insufficientDiskCapacity(requiredBytes: Int64, availableBytes: Int64)
    case cancelled(atPhase: StorageMaintenancePhase)
    case backendFailure(reason: String)
}
public protocol StorageMaintenance: Sendable {
    func estimatedReclaimableBytes() async throws -> Int64
    func performMaintenance(
        progress: (@Sendable (StorageMaintenanceProgress) -> Void)?,
        shouldCancel: (@Sendable () -> Bool)?
    ) async throws -> StorageMaintenanceReport
    func normalizeGeometry() async throws -> GeometryNormalizationReport
}
public extension StorageMaintenance {
    func performMaintenance() async throws -> StorageMaintenanceReport  // no progress, no cancel
    func normalizeGeometry() async throws -> GeometryNormalizationReport // default: .noOp()
}
// Conformers: SQLiteStorage (real maintenance and real normalizeGeometry,
// SQLiteStorage+Geometry.swift), InMemoryStorage and PostgreSQLStorage
// (explicit no-op maintenance reports; normalizeGeometry inherits the no-op
// default). Probe with `storage as? StorageMaintenance`.
```

Rust (`persistence_kit::maintenance` module; defaulted `Storage` trait
methods because `dyn Storage` cannot be capability-probed):

```rust
pub enum MaintenancePhase { Preflight, WalCheckpoint, Vacuum, Introspection }
pub struct MaintenanceProgress { pub phase: MaintenancePhase,
    pub completed_phases: usize, pub total_phases: usize }
pub struct MaintenanceReport { /* field-for-field twin of the Swift report */ }
pub enum MaintenanceError { NotQuiescent { .. },
    InsufficientDiskCapacity { .. }, Cancelled { .. }, BackendFailure { .. } }

// On the Storage trait (default = explicit "not implemented" no-op):
fn estimated_reclaimable_bytes(&self) -> Result<i64, MaintenanceError>;
fn perform_maintenance(
    &self,
    progress: Option<&(dyn Fn(MaintenanceProgress) + Send + Sync)>,
    should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
) -> Result<MaintenanceReport, MaintenanceError>;
// Overridden by SqliteStorage (real), InMemoryStorage, PostgresStorage.
// The default estimated_reclaimable_bytes returns Ok(0); the default
// perform_maintenance returns MaintenanceReport::no_op("unsupported", ..).
```

Rust has no geometry-normalization method or report type: `normalizeGeometry()`
and `GeometryNormalizationReport` are Swift-only.

The Swift geometry swap reopens the estate file through
`SQLiteConnection.reopenAfterGeometrySwap()`, which runs the R-93 guard before it
opens the file. The refusal is described in § 7. That reopen applies no key, since
a geometry swap runs only on a plaintext estate, so it makes no cipher check. The
`performMaintenance` reopen does key: it runs the cipher check after its key (SPEC
B-12, "The cipher check"), and a refused check closes the connection before it
throws, so no statement runs on the reopened handle. Rust has no reopen and no
geometry swap.

## Maintenance documentation supplement

Section 12 implements PERSISTENCEKIT_SPEC §11. Reuse existing maintenance;
no matrix-specific compaction API belongs in PersistenceKit.

`performMaintenance` does not call `normalizeGeometry()`; the caller runs it
before compaction where an estate needs it (GeniusLocusKit's migrations do).
SQLCipher owns encrypted-estate geometry.

`performed` distinguishes execution from a backend no-op. `reclaimedBytes`
uses measured database/WAL sizes, not deleted row payload sizes. The caller
owns exclusive estate access and retry of unfinished reclamation.

## § 13: The Python surface (SPEC § 12)

Python programs reach the SQLite backend through a program, `persistencekit`, built
from the Rust crate, and a stdlib-only Python client that runs it. The program's entry is
`pub fn run_python_surface(input: &mut dyn Read, output: &mut dyn Write) -> i32`
(re-exported at the crate root), which the program's `main` calls with standard input
and output and whose result is the exit status. The Swift port has no twin.

**Schema operations and the Python client.** The Python client upgrades
nothing: a new store is created at the declared version and runs no hop, and an
existing store below its declared version is refused (SPEC I-7, § 12).

| Operation | Result or refusal |
|---|---|
| Swift `open(schema:)` / Rust `open` | Stamps a new store. On an existing store, before any write, refuses tables with neither ledger nor `_storagekit_audit` as `notAPersistenceKitStore` / `NotAPersistenceKitStore`. Otherwise an absent or older layout row (including an audit table without a ledger) gives `storageLayoutRequiresMigration(storedVersion: <n>, currentVersion: 1)` / `StorageLayoutRequiresMigration { stored_version: <n>, current_version: 1 }`; absence reads 0. |
| Python `migrate(path, schema, *, program=None)` | A new store is created at the declared version; no hop runs. A kit's stored version below the declared one raises `StorageError` with `case` `"FrozenSchemaRequiresMigration"` and `version` the stored version. On a layout refusal, `StorageError.case` is `"StorageLayoutRequiresMigration"` and `StorageError.message` is `storage layout requires migration: persistence-kit-layout at <n>, current 1; run mootx01 upgrade`. |
| Offline-upgrade attach: Swift `openExistingForUpgrade(schema:)` / Rust `open_existing_for_upgrade` | No Python binding. The attach skips only the layout check; it does not upgrade the store. |
| Python `open_store(path, *, program=None)` | Opens a connection, not a schema. The layout checks above apply to `migrate`, not to this call. |

**The program.** The `[[bin]]` target `persistencekit` of `packages/kits/PersistenceKit/rust`
(`src/bin/persistencekit/main.rs`). It takes no flags and no arguments: each run reads one
JSON request from standard input to its end, writes one JSON answer and a newline to standard
output, and exits.

| Operation | Request (one JSON object) | Answer on success |
|---|---|---|
| open | `{"op": "open", "path": <string>}` | `{"result": {"path": <string>}}` |
| migrate | `{"op": "migrate", "path": <string>, "schema": <schema>}` | `{"result": {"kit_id": <string>, "version": <int>}}` |
| transact | `{"op": "transact", "path": <string>, "statements": [<statement>, ...]}` | `{"result": {"statements": [<outcome>, ...]}}` |

A key that a request does not list is refused (`<key>: unknown key`), as is a missing
required key. `open` opens, or creates, the SQLite store at `path`. `migrate` opens the store
and applies the declaration with `Storage.migrate`, and its `version` is the version the
ledger holds for `kit_id` after the call. `transact` runs the statements in order in one
`Serializable` transaction on the store's own connection; a failure rolls every statement back.

- `<statement>` is `{"sql": <string>, "params": [<param>, ...]}`; `params` may be omitted.
  A `<param>` is `null`, a JSON number (an integer in the `i64` range, or a float), a string,
  or `{"blob": "<hex>"}`. A JSON boolean is refused (`booleans are bitmap integers: use 0 or 1`).
- `<outcome>` is `{"changes": <int>}` for a statement that returns no columns, and
  `{"rows": [{<column>: <cell>, ...}, ...]}` for one that does. A `<cell>` is `null`, an
  integer, a float, a string, or `{"blob": "<hex>"}`. The hex text is lowercase on output and
  either case, even length, on input. A statement whose result has two columns of the same
  name is refused: `InvalidQuery`, detail `transact: result column "<name>" appears more than once`
  (message `invalid query: <detail>`), and the whole list rolls back. A result cell holding a
  non-finite REAL is refused the same way, with detail `transact: result column "<name>" holds a
  non-finite REAL`; the caller can `CAST` it in the query. A non-finite parameter cannot be sent:
  the JSON parser refuses it, as `InvalidQuery`.
- `<schema>` is `{"kit_id", "version", "tables", "indices", "migrations"}`; `kit_id` and `version`
  (an `i32`) are required and the three lists may be omitted. A table is `{"name", "columns",
  "primary_key", "unique_constraints", "generated_columns", "append_only", "hashable"}` (`name`,
  `columns` and `primary_key` required). A column is `{"name", "type", "nullable", "default",
  "role"}` with `type` one of `uuid`, `bitmap`, `text`, `timestamp`, `float`, `int`, `bool`,
  `blob`, `json`, `hlc`, `fingerprint`, `role` `created_hlc` or `tombstoned_hlc`, and `default`
  one of `null` or a one-key object `{"int" | "bitmap" | "bool" | "float" | "text" | "blob" |
  "uuid" | "timestamp" | "json": <value>}`. An index is `{"name", "table", "columns", "unique",
  "collation"}` (`collation` only `byte_order`). A migration is `{"from_version", "to_version",
  "operations"}`, each operation an object with an `op` of `create_table`, `drop_table`,
  `add_column`, `drop_column`, `rename_column`, `add_index`, `drop_index`, `custom` or
  `rebuild_table`, with these other keys: `create_table` `table`; `drop_table` `name`; `add_column`
  `table`, `column`; `drop_column` `table`, `column_name`; `rename_column` `table`, `from`, `to`;
  `add_index` `index`; `drop_index` `name`; `custom` `sqlite`, `postgresql` (both optional strings);
  `rebuild_table` `name`. The flags
  (`nullable`, `unique`, `append_only`, `hashable`) are the integers 0 and 1 and default to 0.
  A generated column is `{"name", "type", "expression"}`, the expression a one-key object:
  `column` (a name), `literal` (an integer), `bit_and`, `bit_or`, `bit_xor`, `equal` or `not_equal`
  (two operand expressions), `shift_right` or `shift_left` (an expression and a shift of 0 to 63).

**Exit codes and refusals.** Exit status 0 is success. Exit status 1 is a refusal, and its answer is
`{"error": {"case": <string>, "message": <string>}}`: `case` is the name of the `StorageError`
case (`InvalidQuery`, `ConstraintViolation`, `InvalidConfiguration`, `SchemaMismatch`,
`MigrationFailed`, `BackendError`, and the rest of the enum, spelled as the Rust variant) and
`message` is its `Display` text. A request that is unreadable, not JSON, not an object, names an
unknown `op` or has the wrong shape is `InvalidQuery`, the text naming the key path. A `migrate` that
opened the store and was refused adds `"version": <int>` to the error: the version the ledger holds
for `kit_id` after the refusal. If that read-back itself
fails, the answer is that read's error and carries no `version`. The client treats any other exit
status as a crash, not a refusal.

**What the program opens.** It opens stores in the plaintext configuration (mode 1 of
`EstateEncryptionConfig`, no row content encryption), with a busy timeout of 5 seconds, and never
reads, mints or writes an install key. It refuses with `InvalidConfiguration`:
- a file that is ciphertext: `persistencekit opens plaintext stores only: <path> is not a plaintext SQLite database`;
- a new path (absent or zero-length) with an install key beside it:
  `persistencekit never reads the install key: an install key sits beside <path>`.

On SQLite the version ledger is the `_storagekit_migrations` row keyed by `kit_id`. The program
promises no `schema_version:<kit>` key, which is PostgreSQL's ledger key. Dates are ISO 8601
text and booleans are bitmap integers, as in the rest of the kit: a `timestamp` default is an
ISO 8601 string, and a boolean is the integer 0 or 1.

**The Python client.** The package `persistencekit` at `packages/kits/PersistenceKit/python`
uses the standard library only (Python 3.10 or later). Each call runs the program once.

```python
class StorageError(Exception):      # str(error) == f"{case}: {message}"
    case: str                       # the StorageError case name, as above
    message: str                    # its text
    version: int | None             # the migrate read-back version; None otherwise

def locate_program() -> str         # $CARGO_TARGET_DIR/debug/persistencekit
def open_store(path, *, program=None) -> None
def migrate(path, schema: dict, *, program=None) -> int            # the version read back
def transact(path, statements, *, program=None) -> list            # one item per statement
```

`program` names the executable; when it is `None` the client uses `locate_program()`, which
raises `FileNotFoundError` when `CARGO_TARGET_DIR` is unset or holds no executable
`debug/persistencekit`. `path` is any path-like object. In `transact`, each statement is a
`(sql, params)` pair or a `{"sql": ..., "params": [...]}` dict; a `bytes` or `bytearray` param is
sent as a blob, and a `bool` param raises `TypeError`. Its result has one item per statement:
a list of `{column: value}` dicts for a statement that returns rows (a blob cell is `bytes`),
or the change count as an `int`. A refusal (exit status 1) raises `StorageError`. An exit status
other than 0 or 1, or an answer that cannot be read, raises `RuntimeError` carrying the
program's standard error.
