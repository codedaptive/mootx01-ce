---
title: ARIA MCP Server Interface
version: 5.0.6
status: active
date: 2026-12-28
description: Interface of the aria-mcp server program (apps/aria-mcp-server) in Swift and Rust. The command line with its accepted and refused shapes and exact messages per port, the environment it reads, exit codes, stderr lines, the launch sequence per port, the symbol surface, the Swift-Rust mapping and the tests.
spec_type: app
package: aria-mcp-server
languages: [swift, rust]
authors: MOOTx01 maintainers
relates_to:
  - ARIA_MCP_SERVER_SPEC.md        # the behavioural contract this interface implements
  - ARIA_MCP_INTERFACE.md          # §2.8 reference-server command line, §15.1 package map; the tool surface
  - ARIA_MCP_SPEC.md               # §6.2-§6.3 transports, §6.6 estate selection
  - GENIUSLOCUSKIT_INTERFACE.md    # EstateCatalog, EstateOpenPosture, EstateRecordKind
---

# ARIA MCP Server Interface

This document carries the server program's documentation version: one number
shared by this INTERFACE and the companion `ARIA_MCP_SERVER_SPEC.md`, which
change together. The package manifests do not carry it.

Every statement here is what the code does today. Where a port does not meet
the SPEC, the SPEC's Known defects (§12) and Rulings needed (§13) name it.

## 1. Packages and build products

| Port | Manifest | Product | Entry point |
|---|---|---|---|
| Swift | `apps/aria-mcp-server/Package.swift` (tools 6.2; platforms `.macOS("27.0")`, `.iOS("27.0")`) | executable `aria-mcp` | `Sources/aria-mcp/AriaMCPMain.swift`, `@main struct AriaMCPMain` |
| Rust | `apps/aria-mcp-server/rust/Cargo.toml` (crate `aria-mcp-server` 0.1.0, edition 2021, `publish = false`) | bin `aria-mcp` | `rust/src/main.rs`, `fn main` |

**Swift dependencies.** AriaMcpKit (`AriaMCP`, `AriaResident`), GeniusLocusKit
with trait `MigrationFloor1_0` (`GeniusLocusKit`, `GeniusLocusKitSchemaMigrations`),
LocusKit, PersistenceKit (`PersistenceKit`, `PersistenceKitInMemory`,
`PersistenceKitSQLite`, `PersistenceKitPostgreSQL`), CorpusKit (`CorpusKit`,
`CorpusKitProviders`), SynapseKit. The package also declares ServingLib
(`ServingLib`, from `packages/libs/ServingLib`); only the integration test target
names its product. Test target `aria-mcpIntegrationTests` adds GeniusLocusKit,
LocusKit, PersistenceKit, PersistenceKitSQLite, AriaMcpKit (`AriaMCP`), ServingLib
(`ServingLib`, for `JSONValue` in the live reopen test), PersistenceKitPostgreSQL
and PersistenceKitPostgreSQLTestSupport (the `.freshPostgreSQLDatabase` trait for
the live reopen test; test targets only, it carries the PostgreSQL driver so this
package declares none). Test
target `aria-mcpTests` adds GeniusLocusKit, LocusKit, PersistenceKit,
PersistenceKitInMemory and AriaMcpKit (`AriaMCP`, for `EstatePosture.resolve`).

**Rust dependencies.** `aria-mcp` (AriaMcpKit, default features),
`genius-locus-kit`. Dev: `genius-locus-kit` with feature `test-seams`,
`serde_json`.

Build and test through `make` only:

```sh
make test-one DIR=apps/aria-mcp-server          # Swift package
make test-one DIR=apps/aria-mcp-server/rust     # Rust crate
```

## 2. Command line

```
usage: aria-mcp [--db <name>|<dir>/<name>] [--in-memory]
```

The usage text is identical in both ports (Swift `Arguments.usage`, Rust
`USAGE`).

### 2.1 Accepted shapes

| Invocation | Estate |
|---|---|
| `aria-mcp` | the catalog's active estate (`EstateCatalog.open()` / `EstateCatalog::open()`; frozen: `EstateCatalog.openFrozen()` / `EstateCatalog::open_frozen()`) |
| `aria-mcp --db <name>` | the registered estate of that name |
| `aria-mcp --db <dir>/<name>` | the registered estate whose directory is the canonical `<dir>/<name>/`, under its registered posture (S-139); when no registered record owns that directory, a transient estate attached there, this process only |
| `aria-mcp --in-memory` | a fresh empty in-memory estate, served transient; the record is resolved only to validate `--db` |
| `aria-mcp --db <value> --in-memory` | the two compose, in either order |
| `aria-mcp --help` / `-h` | prints the usage line to stdout, exits 0, opens nothing |

`--db` selection goes through `EstateCatalog.open(selecting:)` (Swift) and
`EstateCatalog::open_selecting` (Rust), and under `MOOTX01_FROZEN=1` through
their read-only twins `EstateCatalog.openFrozen(selecting:)` and
`EstateCatalog::open_frozen_selecting`, which make the same selection and
write nothing. The registered records are asked first: a registered name, or
a path whose canonical `path/name/` is a registered record's directory,
selects that record (S-139); only a path no registered record owns attaches a
transient record at `path/name/`. An unregistered name without a path is
refused. Frozen with `--in-memory` is refused before either catalog opens,
even with an unknown `--db` name (§5).

### 2.2 Parsing order

Arguments are read left to right. For `--db`, the "given twice" check runs
before the value is read, then the missing-value check, then the
leading-`--` check. The first refusal ends the parse. `--help` does not
short-circuit: `aria-mcp --help --bogus` is refused.

### 2.3 Refused shapes and their stderr text

Every refusal exits 1 (Swift `Arguments.usageExitCode`, Rust `USAGE_EXIT`).
`<USAGE>` is the usage line above.

| Refusal | Swift (one line) | Rust (two lines) |
|---|---|---|
| repeated `--db` | `ARIA_MCP fatal: --db given twice. <USAGE>` | `aria-mcp: --db given twice` / `<USAGE>` |
| `--db` with no value | `ARIA_MCP fatal: --db requires a value. <USAGE>` | `aria-mcp: --db requires a value` / `<USAGE>` |
| `--db` then a value starting `--` | `ARIA_MCP fatal: --db requires an estate name, got the flag '<value>'. <USAGE>` | `aria-mcp: --db requires an estate name, got the flag "<value>"` / `<USAGE>` |
| anything else (including `--frozen`, `--http`) | `ARIA_MCP fatal: unexpected argument '<arg>'. <USAGE>` | `aria-mcp: unexpected argument "<arg>"` / `<USAGE>` |

Rust renders the value with Rust `Debug` formatting (double quotes, escapes).
The text difference is SPEC Ruling needed R-2.

## 3. Environment

| Variable | Read by | Effect |
|---|---|---|
| `MOOTX01_HTTP_PORT` | Swift `AriaResident.parseHTTPPort` (`AriaMCPMain+Run.swift:41`); Rust `aria_mcp::runtime::parse_http_port` (`main.rs:85`) and `run_mounted_with` for transport selection | Empty or unset: stdio. ASCII digits representing 0–65535, including leading zeros: loopback HTTP on `127.0.0.1:<port>`. Otherwise exit 1 before opening the catalog |
| `MOOTX01_FROZEN` | Swift `EstatePosture.resolve(frozenFlag: false, environment:)` (`AriaMCPMain+Run.swift:33`); Rust `main` calls `EstatePosture::resolve(false, …)` (`main.rs:72-75`) before opening the catalog; AriaMcpKit also reads it through `EstatePosture::from_process_environment()` (`estate_registry/estate_registry_mount.rs` `open_mount`, `estate_registry/estate_registry_register_postgres.rs` `open_additional_postgres`, `estate_registry/open_sqlite_estate.rs` `open_sqlite_estate` and `estate_registry/open_postgres_estate.rs` `open_postgres_estate`; `runtime/run_mounted_with.rs` `run_mounted_with`, the frozen guard and `frozen`; `server/server_config_impl.rs` `ServerConfig::for_estate`; `dispatcher/dispatcher_construction.rs` `Dispatcher::new`) | Exactly `1`: frozen posture. Any other value or absence: live. Frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT` is refused before the catalog open in both ports. Frozen opens the catalog read-only (`openFrozen` / `open_frozen`, §5.1 step 3, §5.2 step 2), which writes nothing. AriaMcpKit keeps its own frozen HTTP guard after that open; `aria-mcp` refuses that case first |

No environment value names an estate.

AriaMcpKit reads the remaining resident settings itself. Swift
`AriaResident` (`packages/kits/AriaMcpKit/Sources/AriaResident/AriaResident+RunResidentDaemon.swift:78`):
`MOOTX01_HTTP_MAX_BODY_BYTES` (default 4 MiB), `MOOTX01_BRAIN_TICK_MS`
(5000), `MOOTX01_MONITORING_POLL_MS` (5000), `MOOTX01_VAULT_PATH` (off),
`MOOTX01_VAULT_ESTATE_POLL_S` (60), the stats store location from the
configuration directory's `config.json` key `daemon.stats_store` with a
computed default, and `ARIA_MCP_OBSERVER` to enable monitoring (read in
`Sources/AriaResident/Observer.swift:124`; the decision is described at
`Observer.swift:95-109` and `:118-122`, made by `Observer.shouldEnable` at
`:110`, and called from `AriaResident+InstallManagerTelemetry.swift:83` and `AriaResident+RunResidentDaemon.swift:213`).
Rust `aria_mcp::runtime` reads `MOOTX01_HTTP_MAX_BODY_BYTES`, the same stats
store resolution (`runtime::stats_store_path`), and `ARIA_MCP_OBSERVER`
(`runtime/observer_should_enable.rs` `env_observer_enabled`). ARIA_MCP_INTERFACE.md documents
these knobs; this program does not.

## 4. Exit codes

| Code | Swift | Rust |
|---|---|---|
| 0 | `--help`; `run()` returns after stdio ends or after `runResidentDaemon` returns | `--help`; `main` returns after stdio ends or the HTTP loop stops |
| 1 | `exit(1)` on every refusal and startup failure in §5 | `std::process::exit(1)` from `main` (usage, frozen with `--in-memory` or HTTP, invalid port, catalog, frozen with a SQLite estate path that is not a regular file of at least one byte, encryption posture) and from `runtime::run` (the kit's frozen HTTP guard, estate open, bind, serve failure) |
| 101 | never | a Rust panic: the in-memory constructors' `.expect` calls (`estate_registry/estate_registry_inmemory.rs` `new_inmemory_with` and `new_inmemory_bare`, `estate_registry/estate_registry_register_inmemory.rs` `register_inmemory_with`), which assert conditions that cannot fail on the in-memory backend, and the coordinator `lock().unwrap()` calls (for example in `new_inmemory_bare`, `open_sqlite` and `open_postgres`), which panic only on a poisoned mutex. An ordinary PostgreSQL-open failure returns `Err` and exits 1, with no `.expect` on that path (SPEC BUG-5, closed) |

## 5. Launch sequence and stderr lines

stdout carries JSON-RPC frames only, plus the usage line under `--help`.
Every line below goes to stderr. Swift writes through `fputs(…, stderr)` or
`Logging.stderr.log` (no prefix added); Rust through `eprintln!`.

### 5.1 Swift (`AriaMCPMain.run()`)

| Step | Code | stderr on this step |
|---|---|---|
| 1. Parse; `--help` prints usage to stdout and returns. Then `let now = Date()`, the one instant `Estate.create` and `kit.open` (step 7), the format step (step 8: a new database or a current-stamped PostgreSQL one only), the manifest refresh (step 8: a new SQLite estate only), steps 9 and 10 and the HTTP background rebuild of step 12 take | `AriaMCPMain+Run.swift:19-30` (`now` `:30`) | §2.3 on refusal, exit 1 |
| 2. Frozen refusal: frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT` | `AriaMCPMain+Run.swift:33-39` (helper `frozenInMemoryOrHTTPRefusal(frozen:inMemory:httpPort:)` at `AriaMCPMain+FrozenInMemoryOrHTTPRefusal.swift:6-9`; call and refusal `AriaMCPMain+Run.swift:34-39`) | `ARIA_MCP fatal: frozen mode requires an existing estate over stdio.` exit 1 |
| 2a. `run()` passes `MOOTX01_HTTP_PORT` to `AriaResident.parseHTTPPort(banner: "ARIA_MCP", raw:)` after the frozen check and before opening the catalog. Empty or unset gives `.unset` (stdio). ASCII digits with a value of 0–65535 give `.port(p)` (HTTP); leading zeros are allowed. | `AriaMCPMain+Run.swift:41-49` | On `.refused(r)`, `run()` writes `r.message` (`ARIA_MCP fatal: MOOTX01_HTTP_PORT='<v>' is not a valid TCP port (0–65535).`) to stderr and exits 1 without creating anything. |
| 3. Open the catalog; `estate = catalog.active`. Frozen: `EstateCatalog.openFrozen(selecting:)` / `openFrozen()`, which write nothing: no catalog file, no configuration directory, no flat-layout adoption (S-215; SPEC BUG-7, closed). Otherwise `EstateCatalog.open(selecting:)` / `open()`, which creates the catalog file and the configuration directory on a first run and may run `FlatLayoutMigration`'s flat-layout adoption of a pre-catalog flat estate (SPEC §6 item 3), both before the format check of step 5c | `AriaMCPMain+Run.swift:62-73` (frozen open `:65`, live open `:67`) | `ARIA_MCP fatal: <error>` exit 1 |
| 4. `registered = isRegisteredOpening(kind:inMemory:)`; transient gets `InMemoryEstateIdentityKeyStore`, registered passes `nil` (platform key store) | `AriaMCPMain+Run.swift:77-88` | |
| 5a. `--in-memory`: `InMemoryStorage`, then `formatStep(classifying:)`: a fresh storage holds no table, so the step is `.create` with a token bound to this storage | `AriaMCPMain+Run.swift:102-117` (classify `:113`) | `ARIA_MCP starting (estate: <name> [<kind>], IN-MEMORY backend — exists only for this process; served transient: no federation, no charters)`; a classification error: `ARIA_MCP fatal: <error>` exit 1 |
| 5b. PostgreSQL: frozen is refused first (`frozenPostgreSQLRefusal(frozen:backend:)`, `AriaMCPMain+Run.swift:139-142`; helper at `AriaMCPMain+FrozenPostgreSQLRefusal.swift:11-14`), before any storage is built or connection attempted; the frozen catalog open in step 3 has already run and wrote nothing. Otherwise `postgreSQLStorage(connectionString:)` builds a lazy `PostgreSQLStorage`; the string is kept only for redaction. Then `formatStep(classifying:)` classifies the database before `openEstate`, because `Estate.create` creates tables; this read is the first PostgreSQL I/O. No table: `.create`, the token bound to the storage built from this connection string. A current stamp: `.prepare`. An older, below-floor or newer stamp: the `EstateFormatError` from `AriaMCPMain.admitEstateStamp` (`migrationRequired` with cause `formatStamp`, `belowCompiledFloor`, `unsupported`). Tables without a PersistenceKit schema ledger: `CreationRefusal.notAnEstate`. A ledger without a stamp: `EstateFormatError.migrationRequired`. A failed read, an unreachable server included: `EstateFormatError.storage`. The four refusals exit 1 at classification, before `Estate.create` writes anything | `AriaMCPMain+Run.swift:119-156` (classify `:151-156`, call `:152`) | frozen: `ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves` exit 1; the line never carries the connection string. Otherwise `ARIA_MCP starting (estate: <name> [<kind>], PostgreSQL backend: <host>)`; `<host>` is the URL host or `configured`. A classification refusal or failed read: `ARIA_MCP fatal: <redacted error>` exit 1; a ledger without a stamp carries `estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped` after the prefix (the redaction changes nothing in it) |
| 5c. SQLite: frozen file check (`holdsEstate(at:)`), `EstateOpenPosture.resolveWithKeyOrigin(for:)`, `reportPlaintextCreation(_:manifestPath:warn:)` only when registered (with `estate.manifestURL.path` and `Logging.stderr.log`), `reportEncryptionPending(_:warn:)`, then `checkedSQLiteStorage(databaseURL:encryption:frozen:)`: it creates a missing parent directory, classifies the path with `EstateDatabaseClassifier.sqliteFile(at:)` before the storage is built (a token for an absent or zero-length file, nil for an existing one; a directory, a symbolic link or another non-regular entry throws `SQLitePathError`), and opens it with `busyTimeout: 5.0`: a new file through `SQLiteStorage(configuration:)`, which creates it; an existing file through `SQLiteStorage.admit(configuration:)`, which writes no byte of its own to the main file or `-wal` (no journal-mode change, no checkpoint on close), and `EstateDatabaseClassifier.classifyExistingSQLite(storage:)` classifies that storage before `Estate.create` and `kit.open` (S-234 R-1): no PersistenceKit ledger throws `CreationRefusal.notAnEstate`, or `PreLedgerRefusal` when the file holds the `_storagekit_audit` base table (a pre-ledger estate, S-714: `auditTableExists()` reads `sqlite_master` through the admitted storage and writes nothing; a failed read throws `EstateFormatError.storage`), a ledger without a stamp `EstateFormatError.migrationRequired` (printed whole as `MigrationRequiredRefusal`, no prefix), another stamp the `EstateFormatError` from `admitEstateStamp` (an older one `migrationRequired` with cause `formatStamp`, printed whole as `MigrationRequiredRefusal`; a below-floor or newer one printed `ARIA_MCP fatal: <error>`), each after closing the storage; for a current stamp a live serve calls `activate()` (on a rollback-journal estate that switches the file to WAL) and a frozen serve calls `activateFrozen()`, which applies the connection pragmas only. A file gone between classification and admission throws `SQLitePathError`. Its `NewEstateDatabase` token (not `holdsEstate`) makes a live serve's format step `.create` and keeps the encryption for the manifest refresh (step 8); an existing estate and a frozen serve keep `.none`. A live serve over a directory at the database path gets `SQLitePathError`; a symbolic link there is refused one stage earlier, by the posture resolve | `AriaMCPMain+Run.swift`: frozen file check `:163-166`; posture `:169`; registered-only creation call `:181` inside `:176-182`; pending call `:185-187`; `checkedSQLiteStorage` call `:189-190`, token `:192-195`, no-stamp refusal `:196-200`, typed refusal `:201-209`, pre-ledger refusal `:210-214`, other errors (`SQLitePathError` and `CreationRefusal` included) `:215-219`; helper `AriaMCPMain+CheckedSQLiteStorage.swift`; `holdsEstate` helper `AriaMCPMain+HoldsEstate.swift:18-25` | `ARIA_MCP starting (estate: <name> [<kind>] at <dir>, SQLite backend)`; frozen and a path that is absent, zero-length or not a regular file: `ARIA_MCP fatal: frozen mode requires an existing estate.`; an older format stamp on an existing estate, live or frozen: the whole line `aria-mcp: cannot open SQLite estate at "<path>": estate format <f> requires migration to <c>; run mootx01 upgrade with the estate stopped`, no prefix; a below-floor or newer stamp: `ARIA_MCP fatal: <EstateFormatError description>` (the typed refusal, not wrapped in `cannot open SQLite`); a missing stamp (a ledger and no stamp): the whole `MigrationRequiredRefusal` line `aria-mcp: cannot open SQLite estate at "<path>": estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped`, with no `ARIA_MCP fatal:` prefix; each exit 1, before `Estate.create` and `kit.open`, with the file unchanged: the main file and `-wal` byte-identical, a rollback-journal file included (header bytes 18-19 unchanged; the `-shm` is not compared). A file with no PersistenceKit ledger and no `_storagekit_audit` table, live or frozen: `ARIA_MCP fatal: cannot open SQLite at '<path>': the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it`, exit 1, before `Estate.create`, its main file and `-wal` byte-identical in the same way. A file with no ledger that holds `_storagekit_audit` (a pre-ledger estate), live or frozen: the whole line `aria-mcp: cannot open SQLite estate at "<path>": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped`, with no `ARIA_MCP fatal:` prefix, exit 1, before `Estate.create`, its main file and `-wal` byte-identical in the same way. SQLite's read alone creates an empty `-wal` and a `-shm` beside a WAL file that has none, and rolls a hot `-journal` back into the main file; neither is a conversion (S-125 item 3); posture: `ARIA_MCP fatal: estate encryption posture unavailable: <error>`; transient: `ARIA_MCP: transient estate — identity in memory, no federation, no Keychain writes`; declared plaintext, registered: `ARIA_MCP: creating estate UNENCRYPTED — its manifest <path> declares plaintext. Run \`mootx01 upgrade\` to encrypt.`; encryption pending (`EstateOpenPosture.encryptionPending(for:)` true): `ARIA_MCP warning: encryption pending: run mootx01 upgrade`, the open goes ahead; pending check failed: `ARIA_MCP warning: encryption pending check unavailable: <error>`, the open goes ahead; a path that is no database file (`SQLitePathError`, its description the classifier's error) or an open that fails: `ARIA_MCP fatal: cannot open SQLite at '<path>': <error>` |
| 6. `await kit.setModelDirectoryResolver(BundledModelDirectoryResolver(dataDirectory: EstateCatalog.configurationDirectory))` | `AriaMCPMain+Run.swift:232-233` | |
| 7. Via `openEstate` (`AriaMCPMain+OpenEstate.swift:20-43`, called at `AriaMCPMain+Run.swift:237-239`): not frozen, `LocusKit.Estate.create` (`AriaMCPMain+OpenEstate.swift:34`). Then `kit.open(… federate: registered, frozen:, now:)` (`:35-36`). Not frozen: `kit.provisionDefaultEncoderIfAbsent` (`:41`). A frozen open reaches steps 7 to 12 only on SQLite (step 5b refuses PostgreSQL) | `AriaMCPMain+Run.swift:235-243` (call `:237-239`, catch `:240-243`) | `ARIA_MCP fatal: failed to open estate: <redacted error>` exit 1 |
| 8. Creating is not opening (R-287 item 2; S-125 item 2). The format step chosen in step 5 runs after the open. `.create` (a new database: SQLite file absent or zero-length, `--in-memory`, PostgreSQL with no table): `GLKMigrationCatalog.createCurrentLayout(kit:handle:newDatabase:now:)` gives it the current layout and stamps it current, records no migration, and refuses a token minted for another database. For a new SQLite estate, `EstateManifestRefresh.refreshCurrent(estate:encryption:declaration:admission:now:)` (admission `nil`, an install) then writes `estate.json` once; PostgreSQL and in-memory have no refresh. `.prepare` (a current-stamped PostgreSQL database): `GLKMigrationCatalog.prepare(kit:handle:now:)`, which returns for the current stamp (SPEC §6 item 4); a non-current stamp never reaches it, because step 5b refused it at classification, before any write. `.none` (an existing SQLite estate and every frozen serve): nothing, so the open converts nothing and rewrites no `estate.json` | `AriaMCPMain+WireSemanticRecall.swift` (`createCurrentLayout`, `refreshCurrent`, `prepare`) | new SQLite estate: `ARIA_MCP: estate manifest refreshed (format <f>, schema <v>)`, when `refreshCurrent` returns `.written`. A `createCurrentLayout`, `prepare` or refresh error sits in the step 9 `do` block: `ARIA_MCP fatal: cannot wire semantic recall: <redacted error>`, exit 1 (`AriaMCPMain+Run.swift:292-295`) |
| 9. `kit.wireGLKSubstores(for:backingStorage:frozen:now:)` (`AriaMCPMain+Run.swift:290`), with step 1's `now`. The matrix tier is not built here: for HTTP, AriaMcpKit's default host launches `rebuildDerivedAccelerators` in the background (step 12); stdio starts none | `AriaMCPMain+Run.swift:265-295` (catch `:292-295`) | `ARIA_MCP recall lit: LocusKit semantic recall (structural/BM25) + CorpusKit/SynapseKit vector recall.` A failure in step 8 or the wiring prints `ARIA_MCP fatal: cannot wire semantic recall: <redacted error>` and exits 1 |
| 10. `seedChartersIfRegistered`, passing the connection string as `redactedSecret`, step 1's `now` and `Logging.stderr.log` as `warn` | `AriaMCPMain+Run.swift:304-306`; helpers `seedChartersIfRegistered(kit:handle:registered:frozen:redactedSecret:now:warn:)` `AriaMCPMain+SeedChartersIfRegistered.swift:20-32`, which delegates to `seedChartersIfRegistered(registered:frozen:redactedSecret:warn:seed:)` `:38-52` (gate `:45`, warning on failure `:48-51`), `AriaMCPMain+CharterSeedingWarning.swift:4-6` (warning), PersistenceKit `redactPostgresSecrets(_:connectionString:)` (redaction) | failure: `ARIA_MCP warning: default wing seeding failed: <redacted error> — continuing` (`charterSeedingWarning(for:redactedSecret:)`) |
| 11. `ARIA_MCPDispatcher(info: ServerInfo(name: "ARIA_MCP", version: "0.1.0"), tooling: ToolDispatcher(kit:handle:serverIdentity: "aria-mcp-server"))` | `AriaMCPMain+Run.swift:308-312` | |
| 12. For `.port(p)`, `run()` calls `listenHTTP`, which passes `run()`'s `now` and the PostgreSQL connection string, if any, to `AriaResident.runResidentDaemon(dispatcher:kit:handle:config:now:connectionSecret:)` without a `serve` override. AriaMcpKit's default host starts one `rebuildDerivedAccelerators` task in the background. Serving does not wait for it. For `.unset`, `run()` calls `listenStdio`, which starts no rebuild (ARIA_MCP_SERVER_SPEC §8 item 2). | `AriaMCPMain+Run.swift:314-320` (HTTP `:315`, stdio `:319`) | AriaMcpKit logs `derived accelerators rebuilt (background)` on success or `warning: matrix refresh failed: <redacted error>` on failure. The connection string and its password are replaced by `[REDACTED]`. A failure does not stop the server. |
| 12a. HTTP: `AriaResident.ResidentConfig`, `statsStorePath = registered ? AriaResident.statsStorePath(useDefault: true) : nil`, `AriaResident.runResidentDaemon` | `AriaMCPMain+ListenHTTP.swift:7-34` | `ARIA_MCP ready (<n> tools, HTTP transport + autonomic governor[ + monitoring gate])`; bind: `ARIA_MCP fatal: cannot bind HTTP transport on 127.0.0.1:<port>: <error>` exit 1; `ARIA_MCP exiting (HTTP transport stopped)` |
| 12b. stdio: `listenStdio` runs `StdioServer.run(input:output:)` without installing telemetry | `AriaMCPMain+ListenStdio.swift:5-13` | `ARIA_MCP ready (<n> tools, stdio transport)`; `ARIA_MCP exiting (stdin closed)` |

Posture is observed, not supplied (S-207). The Swift entry point takes no encryption input: `Arguments` carries `db`, `inMemory` and `help` only. For an existing SQLite file, step 5c's `EstateOpenPosture.resolveWithKeyOrigin(for:)` observes the posture from the file header; for an absent or zero-length file it reads the estate's own manifest declaration and its custody. The probed cases, as step 5c decides them:

- A transient estate (unregistered `--db`) whose file is ciphertext: refused, `ARIA_MCP fatal: estate encryption posture unavailable: <error>`, exit 1, nothing written.
- A registered estate whose manifest declares encryption, with its file absent and no key: refused with `encryptedManifestWithoutKey` (GeniusLocusKit `EstateOpenPosture`), the same stderr line, exit 1; no estate file or `estate.json` is written.
- A plaintext file with a key waiting for it opens plaintext with the encryption-pending notice (R-32; S-208), whichever posture the manifest declares. Neither declaration changes it.
- A registered estate whose manifest declares plaintext and whose file is ciphertext opens encrypted. The header wins.

A plaintext declaration over a Keychain-held key on an absent path is GeniusLocusKit's open-posture rule, not this entry point's.

`<redacted error>` is the result of PersistenceKit's `redactPostgresSecrets(_:connectionString:)`: the error text with the
PostgreSQL connection string, if any, replaced by `[REDACTED]`, and its password replaced too in every form
PERSISTENCEKIT_SPEC's connection-string redaction bullet names. aria-mcp-server calls it directly; AriaMcpKit keeps
no redactor of its own.

### 5.2 Rust (`main` and `aria_mcp::runtime::run`)

`main.rs`:

| Step | Code | stderr |
|---|---|---|
| 1. `parse_arguments`; `--help` prints `USAGE` to stdout and returns | `parse_arguments.rs:12-43`; `--help` in `main` at `main.rs:66-69` | §2.3, exit 1 |
| 1a. `EstatePosture::resolve(false, MOOTX01_FROZEN)`; `frozen_in_memory_or_http_refusal(posture, in_memory, MOOTX01_HTTP_PORT)` refuses frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT`, before the catalog opens (including with an unknown `--db`) | `:72-84` | `ARIA_MCP fatal: frozen mode requires an existing estate over stdio.` exit 1 |
| 1b. `aria_mcp::runtime::parse_http_port("ARIA_MCP", …)` checks the port after the frozen refusal. On success `main` reads the clock once for `now_ms`, before opening the catalog | `:85-88`, `now_ms` `:89-94` | `ARIA_MCP fatal: MOOTX01_HTTP_PORT='<v>' is not a valid TCP port (0–65535).` exit 1, nothing created |
| 2. Frozen: `EstateCatalog::open_frozen_selecting` / `open_frozen`, which write nothing: no catalog file, no configuration directory (S-215; SPEC BUG-7, closed). Otherwise `EstateCatalog::open_selecting` / `open`, which create a missing catalog file and configuration directory on a first run. `record = catalog.active()` | `:95-108` (open `:95-100`) | `aria-mcp: <error>` exit 1 |
| 3. `registered = is_registered_opening(&record.kind, in_memory)` | `:110` | |
| 4a. `--in-memory`: `RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT }` | `:111-120` | `aria-mcp: estate '<name>' IN-MEMORY — exists only for this process (transient: no federation, no charters)` |
| 4b. PostgreSQL: `RuntimeEstate::Postgresql { connection_string, opening }` | `:123-126` | |
| 4c. SQLite, frozen: `frozen_missing_estate_refusal(posture, &record.database_path())` refuses an estate path that is not a regular file of at least one byte (absent, zero-length, a directory or another non-file), before step 4d's posture resolve can create the estate directory or mint a key and its `.mootx01-key-backup` (SPEC §7 item 1). Live serves and existing non-empty regular files pass | `:136-139` (helper `frozen_missing_estate_refusal.rs:28-36`, doc `:5-27`) | `frozen SQLite open requires an existing estate` (AriaMcpKit `FROZEN_SQLITE_FIRST_RUN_REFUSED`, bare, no prefix) exit 1; no other stderr line precedes it |
| 4d. SQLite: `EstateOpenPosture::resolve_with_key_origin(&record)`, which returns `(posture, encryption_config, origin)` (ADR 0304), `report_plaintext_creation(&posture, &record.manifest_path(), …)` only when `registered`, `report_encryption_pending(&posture, …)`, then `RuntimeEstate::Sqlite { opening, encryption_config, record }`, the arm carrying the config resolve returned (ARIA_MCP_INTERFACE At-rest posture check) | `:147-170` (posture resolve `:147-153`; registered-only notice call `:160-162`; pending notice `:165`) | `aria-mcp: estate encryption posture unavailable: <error>` exit 1; `aria-mcp: estate '<name>' [<Registered\|Transient>] at <dir>`; registered and `NewPlaintextDeclared` only: ``ARIA_MCP: creating estate UNENCRYPTED — its manifest <manifest path> declares plaintext. Run `mootx01 upgrade` to encrypt.`` (byte-identical to Swift; the path is the estate's `estate.json`; transient opens and other postures get none of this line); encryption pending (`posture.encryption_pending`): `ARIA_MCP warning: encryption pending: run mootx01 upgrade`, the open goes ahead. A new declared-plaintext estate is not encryption-pending. SPEC BUG-6 closed |
| 5. `aria_mcp::runtime::run("mootx01", "", None, estate, false, now_ms)` | `:175` | |

`opening` is `EstateOpening::REGISTERED` when `registered`, else
`EstateOpening::TRANSIENT`. `main.rs` reads `MOOTX01_FROZEN` and `MOOTX01_HTTP_PORT` before the catalog
open and refuses frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT`
(§5.2 step 1a; SPEC BUG-1 closed for this binary). The kit keeps its own frozen
HTTP guard (`runtime::run_mounted_with`, §5.2 step 6a), after the catalog open. This
binary never reaches that guard for a frozen HTTP serve.

Inside AriaMcpKit, with banner `mootx01`:

| Step | Code (AriaMcpKit `rust/src/`) | stderr |
|---|---|---|
| 6. Start (`run` delegates to `run_mounted` with no mounts) | `runtime/run.rs` `run` and the starting line of `runtime/run_mounted_with.rs` `run_mounted_with` | `mootx01: starting Rust MCP server` |
| 6a. Frozen with a non-empty `MOOTX01_HTTP_PORT` (the kit's own guard; `aria-mcp` refuses this case first at §5.2 step 1a) | `runtime/run_mounted_with.rs` (the frozen guard in `run_mounted_with`; `runtime/frozen_http_refused.rs` `frozen_http_refused`, `runtime/frozen_http_refusal_message.rs` `frozen_http_refusal_message`; exit after the catalog open, before the estate open) | `mootx01 fatal: MOOTX01_FROZEN=1 cannot be combined with MOOTX01_HTTP_PORT — the resident daemon runs background workers. Serve a frozen estate over stdio.` exit 1 |
| 7. `ServerConfig::for_estate`: PostgreSQL `EstateRegistry::new_postgres_with`; SQLite `require_requested_posture` (first, before anything is created), then `sqlite_estate_path`, whose `create_dir_all(record.directory)` runs only when not frozen, `EstateRegistry::new_sqlite_with` (the frozen first-run refusal in `classify_sqlite_estate` (the `FROZEN_SQLITE_FIRST_RUN_REFUSED` return in `estate_registry/classify_sqlite_estate.rs`) runs before the estate directory exists; `aria-mcp` does not reach it for an absent, zero-length or non-file path, which step 4c refuses first), then `refresh_sqlite_manifest`, which first rechecks the posture against the opened file with `require_requested_posture` and returns that refusal without writing, then returns when frozen, and otherwise calls `refresh_after_chain`; in-memory `EstateRegistry::new_inmemory_with` | `server/server_config_impl.rs` `ServerConfig::for_estate` | `aria-mcp: opening PostgreSQL estate at <host>`, `aria-mcp: PostgreSQL estate ready`; `aria-mcp: opening SQLite estate at "<path>"`, `aria-mcp: estate manifest refreshed (format <f>, schema <v>)`, `aria-mcp: SQLite estate ready at "<path>"`; `aria-mcp: in-memory estate — exists only for this process`. Any `Err` is printed as returned and exits 1 (`runtime/run_mounted_with.rs` `run_mounted_with`, the `Err` arm that prints and exits) |
| 8. Server identity and `serverInfo.name` set to the banner | `runtime/run_mounted_with.rs` `run_mounted_with` (`server_identity` and `server_name` set from `banner`) | |
| 9. Encoder placement lines, one per encoder | `runtime/run_mounted_with.rs` `run_mounted_with` (the `encoder_placements` loop) | |
| 10. Stats store: `stats_store_path(is_http_mode && !is_transient, None)` | `runtime/run_mounted_with.rs` `run_mounted_with` (the telemetry wiring after `stats_store_path`) | `mootx01: observer wired (…)` or a `telemetry disabled` line |
| 11a. HTTP after the port check in step 1b | `runtime/run_mounted_with.rs` `run_mounted_with` (the HTTP branch of the transport select) | `mootx01: cannot bind HTTP transport on 127.0.0.1:<port>: <error>` exit 1; `mootx01: HTTP transport on 127.0.0.1:<port> failed while serving: <error>` exit 1; `mootx01: HTTP transport stopped, exiting` |
| 11b. stdio: `serve_stdio` | `runtime/run_mounted_with.rs` `run_mounted_with` (the stdio branch of the transport select) | `mootx01: stdin closed, exiting` |

The SQLite open (`open_sqlite` in `estate_registry/estate_registry_sqlite_open.rs`, which hands the
estate to `open_sqlite_estate`): reads the posture, then
`classify_sqlite_estate` (called there; see the function's doc comment)
reads the path before geometry normalization or the store can write it. Frozen
with nothing at the path, or a zero-length regular file (`sqlite_estate_absent`,
by `lstat`), is refused first with `frozen SQLite open requires an
existing estate` (`FROZEN_SQLITE_FIRST_RUN_REFUSED`, the first return in `classify_sqlite_estate`), before the estate directory is created
(`server/sqlite_estate_path.rs` `sqlite_estate_path`, whose `create_dir_all` runs only when not frozen). `aria-mcp`'s `main` refuses that case earlier,
with the same line, before the posture resolve (§5.2 step 4c), and refuses a
directory or another non-file there too: a directory or link is not absent to
the kit, which refuses it at `sqlite_file` instead, so this binary does not
reach the kit's frozen refusal for any of them. Outside frozen the path's
parent directory is created when it is missing (`create_dir_all` in
`classify_sqlite_estate`; a bare file name has an empty parent and creates nothing).
GeniusLocusKit's `sqlite_file` (`estate_database_classifier/sqlite_file.rs:28`) then reads
the exact string the store opens (the `sqlite_file` call in `classify_sqlite_estate`): a symbolic link, a directory
or a new database at a bare file name is refused with `aria-mcp: cannot open
SQLite estate at "<path>": <reason>` and nothing written, and a directory's
reason is `the database path <path> is a directory, not a database file`. A
path it reads as new (absent, or zero-length) yields the new-database token.
For an existing estate the format check runs
next, live and frozen alike (the `admit_existing_sqlite_estate` call in `classify_sqlite_estate`, helper `admit_existing_sqlite_estate`
in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`): it opens the file with PersistenceKit's
`SqliteStorage::admit`, which makes no journal-mode change, and classifies it
through that storage with GeniusLocusKit's `classify_existing_sqlite`. A file
with no PersistenceKit ledger is refused as not an estate, with `aria-mcp:
cannot open SQLite estate at "<path>": the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it`
(`NOT_AN_ESTATE_REASON` in `admit_existing_sqlite_estate/not_an_estate_reason.rs`, the text of
Swift's `CreationRefusal.notAnEstate`); a missing, older or newer stamp is
refused; no stamp, normalization, chain or parked-error write follows. The
admitted storage is dropped unactivated and its close does not checkpoint, so
a refused file keeps its main file and `-wal` bytes; SQLite's read alone may
add an empty `-wal` and a `-shm` beside a WAL file and roll a hot `-journal`
back (the doc comment of `admit_existing_sqlite_estate`). A stamp refusal is a
`String` formatted from the `MigrationChainError` message
(`estate_format_refusal` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`): the typed check's Display crossing
AriaMcpKit's `String` open boundary, the shape S-189 settles. The refusal text
is per port (SPEC §7 item 1; S-147 item 2 does not bind these opens), so the
wording that differs from the Swift line is not a divergence. Only the non-frozen maintenance open (`offline_upgrade`, the
`mootx01 upgrade` path) skips the check. Geometry normalization runs only when
not frozen, after the check (`run_geometry_normalization`, under `if !frozen` in `open_sqlite_estate`), and can rewrite the file before the
store connection. `open_sqlite_store` opens the store (called from `open_sqlite_estate`):
`SqliteDrawerStore::from_path_with_config` for a live open, and under the frozen posture `SqliteStorage::admit`,
`activate_frozen` and `SqliteDrawerStore::from_storage` over that storage, which never switch the journal to WAL;
for a new estate it creates the file, and `create_current_layout` stamps it
current in place of the migration chain (in `wire_sqlite_semantic_recall`). `open_with_policy(…,
opening.federate, frozen)` runs next in `open_sqlite_estate`. The default encoder is
provisioned on a first run only, when `sqlite_file` minted a token (the `first_run` block there).
In `wire_sqlite_semantic_recall`
a frozen open runs no chain (the `preserve_v2_frozen_configuration` branch), and a live open spends the
token with `create_current_layout` for a new database or runs
`run_migration_chain` on an existing one, which converts nothing on an
estate that passed the check: a current stamp returns at once (GeniusLocusKit
`rust/schema-migrations/src/migration_chain_ext_for_coordinator.rs:50-53`). `wire_glk` follows (called in `wire_sqlite_semantic_recall`).
Charters seed only when `opening.seed_charters && !frozen` (the gate in `open_sqlite_estate`). After
`new_sqlite_with` returns, `server/server_config_impl.rs` refreshes `estate.json` on a live open
(`ServerConfig::for_estate`, `refresh_sqlite_manifest`).

The PostgreSQL open (`new_postgres_with` in `estate_registry/estate_registry_postgres.rs`, through
`open_postgres_estate`) reads the posture first and, when frozen,
returns `FROZEN_POSTGRES_OPEN_REFUSED` before the store is built (the guard at the top of `open_postgres_estate`).
`register_postgres` reaches `open_additional_postgres`, which
has the same guard. `runtime::run_mounted_with` prints the refusal as
returned (the `Err` arm that prints and exits),
after the `aria-mcp: opening PostgreSQL estate` line, and exits 1 (SPEC BUG-3,
closed). Outside frozen, both classify the database on the identical connection
string before the store is built (`classify_postgres_estate`, called in
`open_postgres_estate` and `open_additional_postgres`; the storage configuration is `postgres_storage_configuration`,
shared with the recall wiring): the classification connects and writes
nothing. A database with no user table in any schema (PersistenceKit
`database_has_user_tables` reads false) is new and yields a token; one with an estate
ledger, stamped or not, is an existing estate and yields none; one with a user table
in any schema and no ledger is refused with `aria-mcp: cannot open PostgreSQL estate at <redacted
URL>: the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it` (the two refusals in `classify_postgres_estate`), as is a failed storage build or classification,
all before the store is built. The classification makes no stamp check. The open then builds the store, admits the
estate and provisions the default encoder on every non-frozen open
(the `open_with_federation` admission and `provision_default_encoder_if_absent` in `open_postgres_estate`); then `wire_postgres_lanes`
(reached through `wire_postgres_semantic_recall`) spends the token
with `create_current_layout` for a new database and runs no chain on an existing
one; GeniusLocusKit's wiring then refuses a non-current stamp through
`require_current` (`coordinator/wire_substores_mode.rs`): an older or unstamped
estate with `MigrationRequired`, a newer one with `Unsupported`. An older
PostgreSQL estate can be written before it is refused, and so can a newer
one, since the refusal comes after the store, admission and encoder provisioning. The in-memory open
(`open_inmemory_estate` in `estate_registry/open_inmemory_estate.rs`) takes no posture,
provisions the default encoder, and seeds charters only when
`opening.seed_charters`, which `--in-memory` never sets. Its store is classified
before it opens (`new_inmemory_store`), and its semantic wiring
(`wire_inmemory_semantic_recall`) spends the token with
`create_current_layout` and then stamps the estate current.

PostgreSQL logging: the open line shows only the host
(`server/server_config_impl.rs` `ServerConfig::for_estate`, `redact_postgres_url`); error text replaces the full
connection string with `[REDACTED]` (the `map_err` after `new_postgres_with` in `for_estate`).

## 6. Per-port behaviour where the ports differ

| Topic | Swift `aria-mcp` | Rust `aria-mcp` | SPEC |
|---|---|---|---|
| Frozen with HTTP | refused, exit 1, before the catalog open | refused, exit 1, before the catalog open (`main.rs:77-84`), with the same line as Swift (§5.2 step 1a); the kit's own guard after the catalog open (the frozen guard in `runtime/run_mounted_with.rs` `run_mounted_with`) is not reached for this case | BUG-1 (HTTP half closed for `aria-mcp`) |
| Frozen with `--in-memory` | refused, exit 1, before the catalog open | refused, exit 1, before the catalog open (`main.rs:72-84`), with the same line as Swift (§5.2 step 1a), even with an unknown `--db` | BUG-1 (closed in every port and host, `mootx01 serve` included since S-61) |
| Frozen, SQLite, missing, zero-length or non-file estate path (a directory, for example) | refused, exit 1, `ARIA_MCP fatal: frozen mode requires an existing estate.`, before any estate file or directory is created (`holdsEstate`, `AriaMCPMain+Run.swift:163-166`); the frozen catalog open before it writes nothing (`openFrozen`, `AriaMCPMain+Run.swift:65`) | refused in `main`, exit 1, `frozen SQLite open requires an existing estate`, before the posture resolve can create the estate directory or mint a key (`frozen_missing_estate_refusal`, `main.rs:136-139`); the frozen catalog open before it writes nothing (`open_frozen`, `:96-97`). The kit's own refusal (the `FROZEN_SQLITE_FIRST_RUN_REFUSED` return in `estate_registry/classify_sqlite_estate.rs` `classify_sqlite_estate`) is not reached for this case; an existing non-empty regular file goes on to the format check (the `admit_existing_sqlite_estate` call there). The two predicates differ on unreadable metadata and on a link to a zero-length file (§8) | BUG-2 (closed); BUG-7 (closed) |
| Format stamp not current, SQLite, live and frozen | refused before `Estate.create` and `kit.open`, exit 1; Swift, an older stamp: the whole `MigrationRequiredRefusal` line `aria-mcp: cannot open SQLite estate at "<path>": estate format <f> requires migration to <c>; run mootx01 upgrade with the estate stopped`, no prefix; a below-floor or newer stamp: `ARIA_MCP fatal: <EstateFormatError description>`; each the error from `AriaMCPMain.admitEstateStamp` (`checkedSQLiteStorage`, `AriaMCPMain+CheckedSQLiteStorage.swift`, printed in `AriaMCPMain+ResolveSQLiteStorage.swift`); a missing stamp on an initialized estate (a ledger and no stamp): the whole line `aria-mcp: cannot open SQLite estate at "<path>": estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped`, no `ARIA_MCP fatal:` prefix (`MigrationRequiredRefusal`, printed at `AriaMCPMain+Run.swift:196-200`); the check reads through an admitted storage that writes no byte of its own to the main file or `-wal`, and the main file and `-wal` stay byte-identical, a rollback-journal file included (§5.1 step 5c). A file with no PersistenceKit ledger that holds the `_storagekit_audit` table is a pre-ledger estate (S-714), refused the same way with the whole line `aria-mcp: cannot open SQLite estate at "<path>": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped`, no `ARIA_MCP fatal:` prefix (`PreLedgerRefusal`, printed at `AriaMCPMain+Run.swift:210-214`) | live and frozen: checked before geometry normalization and the store open, for an existing non-empty file (`estate_registry/classify_sqlite_estate.rs` `classify_sqlite_estate`, helper `admit_existing_sqlite_estate` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`). The check reads through PersistenceKit's `SqliteStorage::admit`, which makes no journal-mode change, and the admitted storage's close does not checkpoint, so a refused file's main file and `-wal` stay byte-identical, a rollback-journal file included (the doc comment of `admit_existing_sqlite_estate`). A SQLite file with no PersistenceKit ledger is refused as not an estate, as Swift refuses one with no `_storagekit_audit` table (§5.1 step 5c), with `aria-mcp: cannot open SQLite estate at "<path>": the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it` (`admit_existing_sqlite_estate` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`, `NOT_AN_ESTATE_REASON` defined in `admit_existing_sqlite_estate/not_an_estate_reason.rs`). A pre-ledger estate (the file holds the `_storagekit_audit` table, S-714) is refused with the whole pre-ledger line instead, as Swift prints it: `aria-mcp: cannot open SQLite estate at "<path>": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped` (`PRE_LEDGER_REASON` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`, chosen in `admit_existing_sqlite_estate` when the storage's `audit_table_exists` answers `true`). A missing stamp is refused with the same whole line as Swift, `aria-mcp: cannot open SQLite estate at "<path>": estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped` (`estate_format_refusal` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`; GeniusLocusKit `rust/schema-migrations/src/migration_chain_error.rs:65-68`); an older stamp with `aria-mcp: cannot open SQLite estate at "<path>": matrix storage upgrade required; run mootx01 upgrade with the estate stopped` (`rust/schema-migrations/src/migration_chain_error.rs:62`); a newer one with `estate format <found> is newer than this GLK <current> runtime` (`rust/schema-migrations/src/migration_chain_error.rs:55-57`). Exit 1 (`runtime/run_mounted_with.rs` `run_mounted_with`, the `Err` arm that prints and exits) | R-287 item 3; S-714; SPEC §6 item 3 |
| Frozen, SQLite, `estate.json` refresh | skipped | skipped (`server/refresh_sqlite_manifest.rs` `refresh_sqlite_manifest`, which returns when frozen) | BUG-2 (closed) |
| Live SQLite, a database path that is no database file | a directory or another non-regular entry: `checkedSQLiteStorage` throws `SQLitePathError` before the storage is built, exit 1, `ARIA_MCP fatal: cannot open SQLite at '<path>': <error>` (`AriaMCPMain+Run.swift:222-226`); a symbolic link is refused earlier by the posture resolve, `ARIA_MCP fatal: estate encryption posture unavailable: <error>` | `main` checks the path only under frozen (`frozen_missing_estate_refusal`); the live open is AriaMcpKit's (§5.2 step 7): its `sqlite_file` refuses a directory, exit 1, `aria-mcp: cannot open SQLite estate at "<path>": the database path <path> is a directory, not a database file` | §7 item 1 |
| Live PostgreSQL, the database classified before the open | before `Estate.create` (`AriaMCPMain+Run.swift:151-156`): tables without a PersistenceKit schema ledger (`CreationRefusal.notAnEstate`), a ledger without a stamp (`EstateFormatError.migrationRequired`), an older, below-floor or newer stamp (the `EstateFormatError` from `AriaMCPMain.admitEstateStamp`) and a failed read, an unreachable server included, exit 1 with `ARIA_MCP fatal: <redacted error>`; a database with no user table in any schema (PersistenceKit `databaseHasUserTables()` reads false) is created through `createCurrentLayout`; a current stamp goes to `prepare` after the open (§5.1 step 8); any other stamp is refused before any write | classified before the store is built, on the identical connection string (`classify_postgres_estate` in `estate_registry/classify_postgres_estate.rs`, called in `open_postgres_estate`): tables without a ledger are refused (`aria-mcp: cannot open PostgreSQL estate at <redacted URL>: the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it`, the refusal in `classify_postgres_estate`), a database with no user table in any schema (`database_has_user_tables` reads false) is created through `create_current_layout`, and an existing estate, stamped or not, passes; no stamp check there: the store is built, the estate admitted and the default encoder key written, then `wire_postgres_lanes` refuses an older, unstamped (`MigrationRequired`) or newer stamp (§5.2 step 7), printed as `aria-mcp: cannot wire semantic recall for postgres: estate migration chain: <redacted error>` (the `map_err`s in `open_postgres_estate` and `wire_postgres_lanes`), with no `ARIA_MCP fatal:` prefix; for no stamp the error is `estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped` | SPEC §6 items 3-4, §7 item 1 |
| Live SQLite open: format conversion and `estate.json` refresh | an existing estate: after the catalog open, no format conversion and no `estate.json` rewrite; format conversion runs only from `mootx01 upgrade` (R-287 item 2). A new estate is stamped and gets its `estate.json` once, at creation (§5.1 step 8). Not format conversions, and still written: the live catalog open's flat-layout adoption in §5.1 step 3 (SPEC §6 item 3) and the LocusKit manifest keys `owner_identifier` and the default embedding provider (`openEstate`, `AriaMCPMain+OpenEstate.swift:34`, `:41`) | after the stamp check, runs geometry normalization (`run_geometry_normalization` in `estate_registry/open_sqlite_estate.rs` `open_sqlite_estate`) and the migration chain (`run_migration_chain` in `wire_sqlite_semantic_recall`), which converts nothing on an admitted estate (GeniusLocusKit `rust/schema-migrations/src/migration_chain_ext_for_coordinator.rs:50-53`); then refreshes `estate.json` after the chain (`server/server_config_impl.rs` `ServerConfig::for_estate`, `refresh_sqlite_manifest`), writing only when the manifest differs (GeniusLocusKit `rust/schema-migrations/src/estate_manifest_refresh/refresh.rs:16-39`) | R-287 item 2; SPEC §6 items 3-4 (divergence) |
| Frozen, PostgreSQL | refused, exit 1, before the PostgreSQL storage is built (`AriaMCPMain+Run.swift:139-142`), so no connection is attempted; the frozen catalog open before it writes nothing | refused, exit 1, before the store is built (AriaMcpKit `estate_registry/open_postgres_estate.rs`: the frozen guard in `open_postgres_estate`, and the same guard in `open_additional_postgres` (`estate_registry/estate_registry_register_postgres.rs`), reached from `register_postgres`), with the same line as Swift. The Rust half is AriaMcpKit's | BUG-3 (closed) |
| Stats store over HTTP | registered estates only | every estate except a transient SQLite record | BUG-4 |
| PostgreSQL open failure | exit 1 with a fatal line | exit 1: the error is printed as returned (`runtime/run_mounted_with.rs` `run_mounted_with`, the `Err` arm that prints and exits); no `.expect` on the failure path | BUG-5 (closed) |
| Registered estate created plaintext (declared in its manifest) | stderr `ARIA_MCP: creating estate UNENCRYPTED — …`, with `estate.manifestURL.path`, only when registered and `.newPlaintextDeclared` on SQLite (`AriaMCPMain+Run.swift:176-182`, call `:181`) | the same line, byte-identical, with `record.manifest_path()`, only when registered and `NewPlaintextDeclared` on SQLite (`main.rs:160-162`, helper `report_plaintext_creation.rs:6-19`); transient opens and other postures get none of this line in either port | BUG-6 (closed); §6.2, S-17 |
| Encryption pending | `ARIA_MCP warning: encryption pending: run mootx01 upgrade` | the same line, byte-identical | §6.2, S-16 |
| Encryption-pending check fails (Keychain probe throws) | `ARIA_MCP warning: encryption pending check unavailable: <error>`; the open goes ahead | no such case: the flag is decided inside `EstateOpenPosture::resolve_with_key_origin`, whose failure is the exit-1 posture line | §6.2 |
| Default encoder provisioning | every non-frozen open, every backend | SQLite first run only; PostgreSQL and in-memory every open | R-3 |
| `serverInfo` | `{name: "ARIA_MCP", version: "0.1.0"}` | `{name: "mootx01", version: "0.1.0"}` | R-1 |
| Server identity on filed rows | `aria-mcp-server` | `mootx01` | R-1 |
| Usage-error text | §2.3 Swift column | §2.3 Rust column | R-2 |
| AriaMcpKit features | n/a | default features | R-4 |
| Recall settings | none installed | none installed (`install_recall_settings = false`); the recall-settings set tools refuse with `recall_settings_unavailable` | — |

## 7. Symbol surface

The program exports no library API. These are its own symbols.

### 7.1 Swift (`Sources/aria-mcp/AriaMCPMain.swift` and `AriaMCPMain+*.swift`)

| Symbol | Shape |
|---|---|
| `struct AriaMCPMain` | `@main`; `static func main() async` calls `run()` |
| `AriaMCPMain.Arguments` | `struct`, `Equatable`; `var db: String?`, `var inMemory = false`, `var help = false`; `init(_ arguments: [String]) throws` |
| `Arguments.usage` | `static let`, the usage line |
| `Arguments.usageExitCode` | `static let: Int32 = 1` |
| `Arguments.UsageError` | `struct`, `Error`, `Equatable`, `CustomStringConvertible`; `let reason: String`; `description` is `"<reason>. <usage>"` |
| `AriaMCPMain.run()` | `static func run() async`; the sequence in §5.1 |
| `AriaMCPMain.seedChartersIfRegistered(kit:handle:registered:frozen:redactedSecret:now:warn:)` | `static func … (kit: GeniusLocusKit, handle: EstateHandle, registered: Bool, frozen: Bool, redactedSecret: String?, now: Date, warn: (String) -> Void) async`; passes `{ try await kit.seedDefaultWings(for: handle, now: now) }` as `seed` to `seedChartersIfRegistered(registered:frozen:redactedSecret:warn:seed:)` (next row), so the kit seeds only when `registered && !frozen`; a failure is not fatal: the line `charterSeedingWarning(for:redactedSecret:)` builds is passed to `warn` once. `run()` passes `Logging.stderr.log`; `warn` is a parameter so a test can read the emitted line (`AriaMCPMain+SeedChartersIfRegistered.swift:20-32`) |
| `AriaMCPMain.seedChartersIfRegistered(registered:frozen:redactedSecret:warn:seed:)` | `static func … (registered: Bool, frozen: Bool, redactedSecret: String?, warn: (String) -> Void, seed: () async throws -> Void) async`; the gate and the warning: returns without calling `seed` unless `registered && !frozen`; otherwise calls `seed` once, and when it throws passes `charterSeedingWarning(for:redactedSecret:)` of the error to `warn` once (`AriaMCPMain+SeedChartersIfRegistered.swift:38-52`). `seed` is a parameter so a test can drive a successful seed without opening an estate |
| `AriaMCPMain.charterSeedingWarning(for:redactedSecret:)` | `static func … (for error: any Error, redactedSecret: String?) -> String`; `ARIA_MCP warning: default wing seeding failed: <redacted error> — continuing`, using PersistenceKit's `redactPostgresSecrets(_:connectionString:)` |
| `AriaMCPMain.reportPlaintextCreation(_:manifestPath:warn:)` | `static func … (_ posture: EstateOpenPosture.Posture, manifestPath: String, warn: (String) -> Void)`; `.newPlaintextDeclared`: passes the exact §5.1 plaintext-creation line to `warn` once, with `manifestPath`; every other posture: nothing (`AriaMCPMain+ReportPlaintextCreation.swift:8-15`). `run()` supplies `estate.manifestURL.path` and `Logging.stderr.log` only for registered SQLite opens, inside the `else` at `AriaMCPMain+Run.swift:176-182` (call `:181`), before `reportEncryptionPending` (`:185`). The helper itself does not decide whether the estate is registered |
| `AriaMCPMain.reportEncryptionPending(_:warn:)` | `static func … (_ pending: () throws -> Bool, warn: (String) -> Void)`; `pending` true: passes `ARIA_MCP warning: <EstateOpenPosture.encryptionPendingNotice>` (`ARIA_MCP warning: encryption pending: run mootx01 upgrade`) to `warn` once; false: nothing; throws: passes `ARIA_MCP warning: encryption pending check unavailable: <error>` once and returns. Never refuses. `run()` passes `{ try EstateOpenPosture.encryptionPending(for: estate) }` and `Logging.stderr.log` |
| `AriaMCPMain.isRegisteredOpening(kind:inMemory:)` | `static func … -> Bool`; `kind == .registered && !inMemory` |
| `AriaMCPMain.frozenInMemoryOrHTTPRefusal(frozen:inMemory:httpPort:)` | `static func … (frozen: Bool, inMemory: Bool, httpPort: String?) -> String?`; returns the §5.1 step 2 line when `frozen` is true and either `inMemory` is true or `httpPort` is non-empty, otherwise `nil`. `run()` writes the line to stderr and exits 1 before the catalog open. `httpPort` is the `MOOTX01_HTTP_PORT` value, empty when unset (`AriaMCPMain+FrozenInMemoryOrHTTPRefusal.swift:6-9`) |
| `AriaMCPMain.frozenPostgreSQLRefusal(frozen:backend:)` | `static func … (frozen: Bool, backend: EstateBackend) -> String?`; the §5.1 step 5b refusal text when `frozen` is true and `backend` is `.postgresql`, otherwise `nil`. `run()` writes it to stderr and exits 1. The text never carries the connection string |
| `AriaMCPMain.postgreSQLStorage(connectionString:)` | `static func … -> PostgreSQLStorage`; the lazy-pool construction `run()` uses for a PostgreSQL record. The `estateID` it mints is not the estate's identity (one database is one estate, R-10); its readers are GeniusLocusKit's transient signal and dreaming queue store IDs |
| `AriaMCPMain.holdsEstate(at:)` | `static func … (at databaseURL: URL) -> Bool`; true when the SQLite path exists, `stat` (links followed) reports a regular file, and the entry is not zero-length. An absent path and a zero-length file hold no estate; an entry that is not a regular file (a directory, a link to one, a FIFO, a device) holds none either, whatever its size. The size is the entry's own (`attributesOfItem`, which does not follow a link), so a link counts by its own length, not its target's. A failed `stat` skips the type check, and an attribute read that fails counts as holding an estate, so the open that follows decides an unreadable file (`AriaMCPMain+HoldsEstate.swift:18-25`, doc `:4-17`). `run()` uses it only for the frozen existence refusal (`AriaMCPMain+Run.swift:163-166`); whether a live serve creates an estate is decided by `checkedSQLiteStorage` |
| `AriaMCPMain.checkedSQLiteStorage(databaseURL:encryption:frozen:)` | `static func … (databaseURL: URL, encryption: EstateEncryptionConfig, frozen: Bool) async throws -> (storage: SQLiteStorage, newDatabase: NewEstateDatabase?)`; creates a missing parent directory (the token's identity is the parent resolved through links), then calls `EstateDatabaseClassifier.sqliteFile(at: databaseURL)` before the storage is built: an absent or zero-length file gives a `NewEstateDatabase` token minted on the same URL the storage then opens, an existing file gives nil. A path the classifier refuses (a directory, a symbolic link, another non-regular entry, or one it cannot inspect) throws `SQLitePathError`. With a token it builds `SQLiteStorage(configuration:)`, which creates the file. With nil it opens the file with `SQLiteStorage.admit(configuration:)`, which writes no byte of its own to the main file or `-wal`, classifies it with `EstateDatabaseClassifier.classifyExistingSQLite(storage:)`; a stamp goes through `admitEstateStamp(_:)`, and for a current stamp a live serve calls `activate()` (including the switch to WAL) and a frozen serve `activateFrozen()` (the connection pragmas only); no ledger throws `CreationRefusal.notAnEstate`, or `PreLedgerRefusal` when `auditTableExists()` finds the `_storagekit_audit` base table (read from `sqlite_master` through the admitted storage, no write; a failed read throws `EstateFormatError.storage`), a ledger without a stamp `EstateFormatError.migrationRequired` (cause `unstamped`) and a non-current stamp the `EstateFormatError` from `admitEstateStamp`, each after closing the admitted storage, the main file and `-wal` byte-identical. A file gone before admission throws `SQLitePathError` (`AriaMCPMain+CheckedSQLiteStorage.swift`). The caller (`AriaMCPMain+ResolveSQLiteStorage.swift`) uses the token for the `.create` format step and the manifest refresh (§5.1 step 8), prints every `EstateFormatError.migrationRequired` (a missing or older stamp) whole as `MigrationRequiredRefusal` with no prefix, a `PostureMismatch` whole as `PostureMismatchRefusal`, another format refusal as `ARIA_MCP fatal: <error>`, a `PreLedgerRefusal` whole with no prefix, and any other error, `SQLitePathError` and `CreationRefusal` included, as `ARIA_MCP fatal: cannot open SQLite at '<path>': <error>`; each exits 1 |
| `AriaMCPMain.openEstate(kit:storage:owner:identityKeyStore:registered:frozen:now:)` | `static func … async throws -> EstateHandle`; not frozen: `LocusKit.Estate.create` (with `run()`'s one start instant `now`), then `kit.open` (with the same `now`), then `kit.provisionDefaultEncoderIfAbsent`; frozen: `kit.open` only (with `now`). It performs no format conversion and no `estate.json` refresh; `Estate.create` re-stamps `owner_identifier` and `kit.provisionDefaultEncoderIfAbsent` may write the default embedding-provider key, both in the estate database (`AriaMCPMain+OpenEstate.swift:20-43`). `run()` calls it at `AriaMCPMain+Run.swift:237-239`; the format step and, for a new SQLite estate, the manifest refresh follow it in `run()` (§5.1 step 8), not inside this helper |
| `AriaMCPMain.SQLitePathError` | `struct`, `Error`, `CustomStringConvertible`; `let underlying: EstateFormatError`, the classifier's refusal; `description` is `underlying.description`. A distinct type so the path refusal misses `run()`'s `EstateFormatError` catch (`AriaMCPMain+SQLitePathError.swift:10-13`; catch-all `AriaMCPMain+Run.swift:215-219`) |
| `AriaMCPMain.FormatStep` | `enum`, `Equatable`: `case none` (an existing SQLite estate, already stamp-checked, or a frozen serve), `case create(NewEstateDatabase)` (`GLKMigrationCatalog.createCurrentLayout` with this token), `case prepare` (a current-stamped database: `GLKMigrationCatalog.prepare`) (`AriaMCPMain+FormatStep.swift:6-14`) |
| `AriaMCPMain.CreationRefusal` | `enum`, `Error`, `Equatable`, `CustomStringConvertible`; `case notAnEstate`, a PostgreSQL or in-memory database that holds tables, or an existing SQLite file with no PersistenceKit schema ledger and no `_storagekit_audit` table, other tables or not; `description` is `the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it` (`AriaMCPMain+CreationRefusal.swift`) |
| `AriaMCPMain.PreLedgerRefusal` | `struct`, `Error`, `Equatable`, `CustomStringConvertible`; `let path: String`; an existing SQLite file with no PersistenceKit schema ledger that holds the `_storagekit_audit` base table, a pre-ledger estate (S-714); `description` is `aria-mcp: cannot open SQLite estate at "<path>": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped`, with `<path>` the database file's path. `run()` prints it whole, with no `ARIA_MCP fatal:` prefix, and exits 1 (`AriaMCPMain+PreLedgerRefusal.swift`; catch `AriaMCPMain+Run.swift:210-214`) |
| `AriaMCPMain.formatStep(for:)` | `static func … (for state: EstateDatabaseState) throws -> FormatStep`; `.new(token)` gives `.create(token)`, `.stamped(.current)` gives `.prepare`, any other stamp throws the `EstateFormatError` from `admitEstateStamp(_:)`; `.migrationRequired` throws `EstateFormatError.migrationRequired(current: .current, cause: .unstamped)`, `.notAnEstate` throws `CreationRefusal.notAnEstate` (`AriaMCPMain+EstateFormatStep.swift:5-13`) |
| `AriaMCPMain.admitEstateStamp(_:)` | `static func … (_ found: EstateFormatVersion) throws`; GeniusLocusKit's `admitStamp` with the online path (`offlineUpgrade` false), its verdict thrown as `EstateFormatError`: an older stamp `migrationRequired(current:cause:)` with cause `formatStamp(stored:required:)`, a stamp below the compiled floor `belowCompiledFloor(found:floor:)`, a newer one `unsupported(found:current:)`, through `EstateFormatError(catalogRefusal:)` (GENIUSLOCUSKIT_SPEC, the entry gate). `formatStep(for:)` and `checkedSQLiteStorage` call it for every stamp; a current stamp returns (`AriaMCPMain+AdmitEstateStamp.swift`) |
| `AriaMCPMain.formatStep(classifying:)` | `static func … (classifying storage: any Storage) async throws -> FormatStep`; `EstateDatabaseClassifier.classify(storage:)` on a storage no store has opened, then `formatStep(for:)`. A `.create` token is bound to `storage`, so the estate must open on that same storage; a failed read throws `EstateFormatError.storage` (`AriaMCPMain+EstateFormatStep.swift:20-22`). `run()` calls it for `--in-memory` and PostgreSQL (§5.1 steps 5a, 5b) |
| `AriaMCPMain.listenStdio(dispatcher:input:output:log:)` | logs `ARIA_MCP ready (<n> tools, stdio transport)`, runs `StdioServer.run(input:output:)`, then logs `ARIA_MCP exiting (stdin closed)`. It takes no kit or handle, installs no telemetry and starts no rebuild |
| `AriaMCPMain.listenHTTP(port:dispatcher:kit:handle:registered:now:connectionSecret:log:)` | builds `AriaResident.ResidentConfig` with a stats store only for a registered estate, logs readiness and calls `runResidentDaemon` with `now` and `connectionSecret`, without a `serve` override. A bind failure prints `ARIA_MCP fatal: cannot bind HTTP transport on 127.0.0.1:<port>: <error>` and exits 1 |

### 7.2 Rust (`rust/src/*.rs`)

| Symbol | Shape |
|---|---|
| `const USAGE: &str` | the usage line |
| `const USAGE_EXIT: i32 = 1` | |
| `pub struct Arguments` | `Debug, Clone, PartialEq, Eq, Default`; `db: Option<String>`, `in_memory: bool`, `help: bool` |
| `pub struct UsageError(pub String)` | the full stderr text, reason and usage line |
| `pub fn parse_arguments<I: IntoIterator<Item = String>>(args: I) -> Result<Arguments, UsageError>` | argv without argv[0] |
| `fn main()` | §5.2 |
| `pub(crate) fn is_registered_opening(kind: &EstateRecordKind, in_memory: bool) -> bool` | `*kind == EstateRecordKind::Registered && !in_memory` |
| `pub(crate) fn frozen_in_memory_or_http_refusal(posture: EstatePosture, in_memory: bool, http_port: Option<&str>) -> Option<&'static str>` (`frozen_in_memory_or_http_refusal.rs:5-15`) | `Some("ARIA_MCP fatal: frozen mode requires an existing estate over stdio.")` only when `posture.is_frozen()` and either `in_memory` or `http_port` is a non-empty value; otherwise `None`. `main` prints the line and exits 1 before the catalog open |
| `pub(crate) fn frozen_missing_estate_refusal(posture: EstatePosture, database: &Path) -> Option<&'static str>` (`frozen_missing_estate_refusal.rs:28-36`, doc `:5-27`) | `Some(FROZEN_SQLITE_FIRST_RUN_REFUSED)` (AriaMcpKit `estate_registry/frozen_open_refusals.rs`, `"frozen SQLite open requires an existing estate"`) only when `posture.is_frozen()` and the path at `database` is not a regular file of at least one byte: absent, unreadable, zero bytes, a directory or another non-file (`std::fs::metadata`, links followed, must be readable, `is_file()` and length greater than zero to count as existing); otherwise `None`. AriaMcpKit's own frozen refusal is narrower: `sqlite_estate_absent` (`estate_registry/classify_sqlite_estate.rs`, by `lstat`: nothing at the path or a zero-length regular file), called first in `classify_sqlite_estate`, so a directory or link is not absent there and fails later at GeniusLocusKit's `sqlite_file`; the encryption posture probe (`detect_estate_file_state`) reads a directory as `Absent`, a new estate whose first key a registered record would mint, so this test refuses it. `main` calls it on `record.database_path()` in the SQLite arm, after the catalog open and before `EstateOpenPosture::resolve_with_key_origin`, prints the line bare and exits 1 (`main.rs:136-139`, §5.2 step 4c) |
| `pub(crate) fn report_encryption_pending(posture: &EstateOpenPosture, warn: impl FnMut(&str))` | `posture.encryption_pending_notice()` is `Some(notice)`: passes `ARIA_MCP warning: <notice>` (`ARIA_MCP warning: encryption pending: run mootx01 upgrade`) to `warn` once; `None`: nothing. `main` passes a sink that `eprintln!`s the line |
| `pub(crate) fn report_plaintext_creation(posture: &EstateOpenPosture, manifest_path: &std::path::Path, warn: impl FnMut(&str))` | `posture.kind == EstateOpenPostureKind::NewPlaintextDeclared`: passes the exact §5.2 plaintext-creation line to `warn` once, with `manifest_path.display()`; every other kind: nothing (`report_plaintext_creation.rs:6-19`). `main` supplies `record.manifest_path()` and a sink that `eprintln!`s the line only for registered SQLite opens, before `report_encryption_pending` (`main.rs:160-165`). The helper itself does not decide whether the estate is registered. The transient half of the S-17 call-site gate is pinned through the binary in both ports; the registered half is not pinned |

### 7.3 Kit symbols the program calls

Swift: `EstateCatalog.open()`, `EstateCatalog.open(selecting:)`,
`EstateCatalog.openFrozen()`, `EstateCatalog.openFrozen(selecting:)`,
`EstateCatalog.configurationDirectory`, `EstateRecordKind`, `EstatePosture.resolve(frozenFlag:environment:)`,
`EstateOpenPosture.resolveWithKeyOrigin(for:)`, `InMemoryEstateIdentityKeyStore`,
`InMemoryStorage`, `SQLiteStorage`, `PostgreSQLStorage`,
`LocusKit.Estate.create(storage:owner:now:)`, `GeniusLocusKit.open(storage:owner:identityKeyStore:federate:frozen:now:)`,
`provisionDefaultEncoderIfAbsent(for:)`, `setModelDirectoryResolver(_:)`,
`EstateDatabaseClassifier.classifyExistingSQLite(storage:)`, `EstateFormatError`,
`EstateDatabaseClassifier.sqliteFile(at:)`, `EstateDatabaseClassifier.classify(storage:)`, `EstateDatabaseState`, `NewEstateDatabase`,
`GLKMigrationCatalog.createCurrentLayout(kit:handle:newDatabase:now:)`, `GLKMigrationCatalog.prepare(kit:handle:now:)`, `EstateManifestRefresh.refreshCurrent(estate:encryption:declaration:admission:now:)`,
`wireGLKSubstores(for:backingStorage:frozen:now:)`,
`seedDefaultWings(for:now:)`,
`ToolDispatcher`, `ARIA_MCPDispatcher`, `StdioServer`,
`AriaResident.ResidentConfig`, `AriaResident.runResidentDaemon(dispatcher:kit:handle:config:now:connectionSecret:)`,
`AriaResident.statsStorePath(useDefault:)`, `AriaResident.parseHTTPPort(banner:raw:)`,
PersistenceKit `redactPostgresSecrets(_:connectionString:)`, `Logging.stderr`.

Rust: `genius_locus_kit::{EstateCatalog, EstateBackend, EstateOpenPosture, EstateRecordKind}`,
`EstateCatalog::{open, open_selecting, open_frozen, open_frozen_selecting, active}`,
`EstateOpenPosture::resolve_with_key_origin`,
`genius_locus_kit::EstateRecord::{manifest_path, database_path}`,
`genius_locus_kit::estate_open_posture::EstateOpenPostureKind::NewPlaintextDeclared`,
`aria_mcp::estate_posture::EstatePosture::{resolve, ENVIRONMENT_KEY, is_frozen}`,
`aria_mcp::estate_registry::EstateOpening::{REGISTERED, TRANSIENT}`,
`aria_mcp::estate_registry::FROZEN_SQLITE_FIRST_RUN_REFUSED`,
`aria_mcp::server::RuntimeEstate::{Sqlite, Postgresql, InMemory}`,
`aria_mcp::runtime::parse_http_port`, `aria_mcp::runtime::run(banner, version_skew, update_advisory, estate, install_recall_settings, now_ms)`.

## 8. Swift and Rust mapping

| Swift | Rust | Notes |
|---|---|---|
| `AriaMCPMain.Arguments.init(_:)` | `parse_arguments` | same accepted and refused shapes, same order |
| `Arguments.usage` | `USAGE` | identical text |
| `Arguments.usageExitCode` | `USAGE_EXIT` | both 1 |
| `Arguments.UsageError` | `UsageError(String)` | Swift holds the reason; Rust holds the full text. Text differs (§2.3) |
| `isRegisteredOpening(kind:inMemory:)` | `is_registered_opening` | identical rule |
| `run()` steps 1-4 | `main` | |
| `run()` steps 5-12 | `ServerConfig::for_estate`, `EstateRegistry::new_*_with`, `runtime::run` | Rust delegates the open and the transport to AriaMcpKit |
| frozen refusal (`run()` step 2), `frozenInMemoryOrHTTPRefusal(frozen:inMemory:httpPort:)` (`AriaMCPMain+FrozenInMemoryOrHTTPRefusal.swift:6-9`, called at `AriaMCPMain+Run.swift:34-39`) | `frozen_in_memory_or_http_refusal` for `--in-memory` and HTTP (`frozen_in_memory_or_http_refusal.rs:5-15`, called at `main.rs:77` before the catalog open); the kit's `runtime::frozen_http_refused` and `frozen_http_refusal_message` (`runtime/run_mounted_with.rs`, called in `run_mounted_with` after the catalog open) are not reached for this case | BUG-1 closed for `aria-mcp`; the kit guard is kept per S-58 (§5.2 step 6a) |
| catalog open (`run()` step 3): frozen `EstateCatalog.openFrozen(selecting:)` / `openFrozen()`, live `open(selecting:)` / `open()` (`AriaMCPMain+Run.swift:64-68`) | §5.2 step 2: frozen `EstateCatalog::open_frozen_selecting` / `open_frozen`, live `open_selecting` / `open` (`main.rs:95-100`) | the frozen open writes nothing in either port (S-215; SPEC BUG-7, closed). The live open creates a missing catalog in both; only the Swift live open runs the flat-layout adoption (SPEC §6 item 3) |
| frozen existing-estate refusal: `holdsEstate(at:)` in `run()` (`AriaMCPMain+Run.swift:163-166`) | `frozen_missing_estate_refusal` (`frozen_missing_estate_refusal.rs:28-36`, called at `main.rs:136-139`), before the posture resolve | both refuse an absent path, a zero-length file and a path that is not a regular file (a directory, a link to a directory, a FIFO, a device) before any estate write, exit 1. Text per port: Swift `ARIA_MCP fatal: frozen mode requires an existing estate.`, Rust `frozen SQLite open requires an existing estate`. The predicates are not identical. A file that exists but whose attributes cannot be read: Swift's `holdsEstate` counts it as an estate and admits it past the frozen refusal to the later checks, which decide it; the Rust file test counts it absent and refuses it, exit 1. A symbolic link to a zero-length regular file: Swift's type check follows the link but its size read is the link's own, nonzero, so `holdsEstate` admits it past the frozen refusal; Rust's `metadata` follows the link, reads length zero and refuses it here. The Swift serve still refuses that link one stage later, in the posture resolve (`run()` `AriaMCPMain+Run.swift:169-173`), before any key resolution or mint and before the format check: GeniusLocusKit's `EstateOpenPosture.manifestEncryption` (`EstateOpenPosture+resolveWithKeyOrigin.swift:70-80`) reaches `EstateCatalog.verifyFilesStayInside` (`EstateCatalog+verifyFilesStayInside.swift:13-35`) on both arms, directly when the manifest is absent (`EstateOpenPosture+resolveWithKeyOrigin.swift:75`) and through `readManifest` when it is present (`EstateCatalog+readManifest.swift:58`), and that check refuses an owned file that is a symbolic link (`EstateCatalog+verifyFilesStayInside.swift:23-27`), surfaced as `manifestRefused`; the serve prints `ARIA_MCP fatal: estate encryption posture unavailable: …` and exits 1. Both ports refuse the link, exit 1, at different stages with different text |
| format-stamp check (`checkedSQLiteStorage`, `admitEstateStamp` and the `EstateFormatError` it throws, `EstateFormatError.migrationRequired` for a missing stamp; R-287 item 3) | live and frozen: `estate_registry/classify_sqlite_estate.rs` `classify_sqlite_estate` (helper `admit_existing_sqlite_estate` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`), before normalization and the store open; the refusal text is per port (SPEC §7 item 1, S-189; see the SQLite open paragraph in §5.2 step 7) | both ports check; the Rust steps after the check are SPEC §6 item 3 |
| new-estate stamping (`run()` steps 5 and 8): the path or storage classified before any store opens (`checkedSQLiteStorage`'s `sqliteFile(at:)` token, `formatStep(classifying:)`), then `GLKMigrationCatalog.createCurrentLayout` for a new database and `prepare` for a current-stamped PostgreSQL one | inside AriaMcpKit's open (§5.2 step 7): the path or storage is classified before the store is built (`classify_sqlite_estate` through GeniusLocusKit's `sqlite_file`, `classify_postgres_estate`, `new_inmemory_store`), then `create_current_layout` stamps a new database in place of the migration chain; an existing estate goes through the chain | a new estate is stamped current at creation in both ports, each classifying the database before the store opens; a PostgreSQL database that is not an estate is refused before the store is built in both; one with a ledger but no stamp, or an older or newer stamp, is refused before `Estate.create` in Swift and by the Rust chain after the store, admission and encoder write (SPEC §6 items 3-4) |
| `frozenPostgreSQLRefusal(frozen:backend:)` | none in this binary; AriaMcpKit's `EstateRegistry::new_postgres_with` returns `FROZEN_POSTGRES_OPEN_REFUSED` | same refusal, same text (SPEC BUG-3, closed) |
| `postgreSQLStorage(connectionString:)` | the `EstateRegistry::new_postgres_with` constructor | Rust carries no minted ID |
| `reportEncryptionPending(_:warn:)` | `report_encryption_pending` | same line; Swift alone has the failed-check line (§6) |
| `reportPlaintextCreation(_:manifestPath:warn:)` (`AriaMCPMain+ReportPlaintextCreation.swift:8-15`), called at `AriaMCPMain+Run.swift:181` inside the registered-only `else` in `run()` (`:176-182`) | `report_plaintext_creation` (`report_plaintext_creation.rs:6-19`), called only when `registered` in the SQLite arm (`main.rs:160-162`) | same line, byte-identical, with the estate's manifest path; only `NewPlaintextDeclared` on a registered SQLite open (§6.2, S-17). The transient half of the registered-only call-site gate is pinned through the binary in both ports; the registered half is not pinned |
| `seedChartersIfRegistered` | the `seed_charters && !frozen` gate in the module-level `open_sqlite_estate` (`estate_registry/open_sqlite_estate.rs`), the `seed_charters` gate in the PostgreSQL and in-memory constructors | |

## 9. Tests

| Swift (`Tests/aria-mcpTests/`; a row marked (target `aria-mcpIntegrationTests`) is in `Tests/Integration/aria-mcpIntegrationTests/`) | Rust | SPEC |
|---|---|---|
| `ArgumentsTests` (suite "aria-mcp arguments"), 13 tests | `parse_arguments.rs` `mod tests`, 12 tests | S-1, S-2, S-3 |
| `noArgumentsSelectsTheActiveEstate` | `no_arguments_selects_the_active_estate` | S-1 |
| `dbTakesARegisteredName` | `db_takes_a_registered_name` | S-1 |
| `dbTakesADirectoryAndName` | `db_takes_a_directory_and_name` | S-1 |
| `inMemoryComposesWithDB` | `in_memory_composes_with_db` | S-1 |
| `helpIsAcceptedInBothSpellings` | `help_is_accepted_in_both_spellings` | S-1 |
| `dbWithoutAValueIsRefused` | `db_without_a_value_is_refused` | S-2 |
| `dbFollowedByAFlagIsRefused` | `db_followed_by_a_flag_is_refused` | S-2 |
| `repeatedDBIsRefused` | `repeated_db_is_refused` | S-2 |
| `anUnknownArgumentIsRefused` | `an_unknown_argument_is_refused` | S-2 |
| `usageExitCodeIsOne` | none | S-3 |
| `helpDoesNotShortCircuitAnUnknownArgument` | `help_does_not_short_circuit_an_unknown_argument` | S-2 |
| `repeatedDBIsCheckedBeforeTheMissingValue` | `repeated_db_is_checked_before_the_missing_value` | S-2 |
| `inMemoryComposesWithDBInEitherOrder` | `in_memory_composes_with_db_in_either_order` | S-1 |
| `BinaryCommandLineTests` (suite "aria-mcp binary command line"), 7 test functions, all in target `aria-mcpIntegrationTests` | `rust/tests/integration/main.rs` module `command_line` (`rust/tests/integration/command_line.rs`), 6 tests | S-1, S-3, S-13, S-14, S-17 |
| `helpPrintsTheUsageLineOnStdoutAndOpensNothing` | `help_prints_the_usage_line_on_stdout_and_opens_nothing` | S-1, S-13 |
| `liveUnknownDbIsRefusedWithExitOne` | `live_unknown_db_is_refused_with_exit_one` | S-14 |
| `refusedCommandLineExitsOneFromTheBinary` | `refused_command_line_exits_one_from_the_binary` | S-3 |
| `transientOpeningPrintsNoPlaintextCreationLine` | `transient_opening_prints_no_plaintext_creation_line` | S-17; transient half of the registered-only gate |
| `invalidHTTPPortIsAStartupFailure` (target `aria-mcpIntegrationTests`) | `invalid_http_port_is_a_startup_failure` | S-14 |
| `leadingZeroHTTPPortPassesThePortCheck` | `leading_zero_http_port_passes_the_port_check` | `080` reaches the unknown-estate refusal |
| `stdioToolsListNamesFileMemoryAndMemorySearchAndExitsOnStdinClose` (target `aria-mcpIntegrationTests`) | `stdio_tools_list::stdio_tools_list_names_file_memory_and_memory_search_and_exits_on_stdin_close` (`rust/tests/integration/stdio_tools_list.rs`) | S-18 |
| `EstateSelectionTests` (serialized), 3 tests | `is_registered_opening.rs` `mod estate_selection_tests`, 3 tests | S-5, S-6 |
| `inMemoryAlwaysTransientWhateverTheRecordKind` | `in_memory_always_transient_whatever_the_record_kind` | S-5 |
| `registeredRecordWithoutInMemoryIsRegistered` | `registered_record_without_in_memory_is_registered` | S-6 |
| `transientRecordIsAlwaysTransient` | `transient_record_is_always_transient` | S-6 |
| `CharterSeedingTests`, 8 tests | none in this lane | S-7, S-8, S-10 |
| `registeredOpeningSeedsSevenCharterDrawers` | none in this lane; AriaMcpKit pins the gate in `packages/kits/AriaMcpKit/rust/tests/transient_charter_gate_tests.rs` | S-7 |
| `transientOpeningSeedsNoCharterDrawers` | none in this lane; AriaMcpKit pins the gate in `packages/kits/AriaMcpKit/rust/tests/transient_charter_gate_tests.rs` | S-7 |
| `frozenRegisteredOpeningSeedsNoCharterDrawers` | none | S-8 |
| `seedingWarningRedactsTheConnectionString` | none | S-10 |
| `seedingWarningWithoutASecretIsUnchanged` | none | S-10 |
| `seedingWarningRedactsEveryOccurrence` | none | S-10 |
| `seedingFailureWarningRedactsThePassword` | none | S-10 |
| `successfulSeedingEmitsNoWarning` | none | S-10 |
| `EncryptionPendingNoticeTests` (suite "aria-mcp encryption pending notice"), 3 tests | `report_encryption_pending.rs` `mod encryption_pending_tests`, 2 tests | S-16 |
| `pendingEstateEmitsTheLibraryNotice` | `pending_estate_emits_the_library_notice` | S-16 |
| `estateNotPendingEmitsNothing` | `estate_not_pending_emits_nothing` | S-16 |
| `failedProbeEmitsOneWarningAndDoesNotThrow` | none (no failure case in Rust) | S-16 |
| `PlaintextCreationNoticeTests` (`PlaintextCreationNoticeTests.swift`, suite "aria-mcp plaintext creation notice"), 2 tests | `report_plaintext_creation.rs` `mod plaintext_creation_tests`, 2 tests | S-17; helper sinks pin the notice text and posture selection; the transient half of the registered-only call-site gate is pinned through the binary in both ports, while the registered half is not pinned |
| `newPlaintextDeclaredEmitsTheExactSwiftNotice` | `new_plaintext_declared_emits_the_exact_swift_notice` | S-17; exact full creation line with ASCII and Unicode/space-containing manifest paths |
| `otherPosturesEmitNoPlaintextCreationNotice` (new encrypted, existing encrypted, existing plaintext) | `other_postures_emit_no_plaintext_creation_notice` (existing encrypted, existing plaintext with and without pending encryption, new encrypted) | S-17; Swift supplies pending state through a separate probe rather than a posture flag |
| `PostgreSQLEstateReopenTests.reopenWithNewEstateIDFindsFiledMemory` (target `aria-mcpIntegrationTests`; live: needs `POSTGRES_TEST_URL`, `make pg-up`; without it fails when `POSTGRES_TEST_REQUIRED` is exactly `1`, skipped otherwise) | none in this lane | S-15 |
| `FrozenPostgreSQLTests` (suite "aria-mcp frozen PostgreSQL refusal"), 2 tests | none in this lane (the Rust refusal is AriaMcpKit's) | S-11 |
| `frozenPostgreSQLRecordIsRefusedWithTheExactText` | none | S-11 |
| `otherCombinationsAreNotRefused` | none | S-11 |
| `FrozenInMemoryRefusalTests` (suite "aria-mcp frozen in-memory and HTTP refusal"), 8 tests (5 unit, 3 integration); rows below | `frozen_in_memory_or_http_refusal.rs` `mod frozen_in_memory_tests`, 5 tests | S-11 |
| `frozenInMemoryIsRefusedWithTheExactLine` | `frozen_in_memory_is_refused_with_the_exact_line` | S-11 |
| `liveInMemoryIsNotRefused` | `live_in_memory_is_not_refused` | S-11 |
| `frozenWithHTTPPortIsRefused` | `frozen_with_http_port_is_refused` | S-11 |
| `frozenWithEmptyHTTPPortIsNotRefused` | `frozen_with_empty_http_port_is_not_refused` | S-11 |
| `liveWithHTTPPortIsNotRefused` | `live_with_http_port_is_not_refused` | S-11 |
| the three rows below | `rust/tests/integration/main.rs` module `frozen_in_memory_refusal` (`rust/tests/integration/frozen_in_memory_refusal.rs`), 3 tests | S-11 |
| `frozenInMemoryExitsBeforeCatalogWrites` | `frozen_in_memory_exits_before_catalog_writes` | S-11 |
| `frozenInMemoryRefusalPrecedesUnknownDb` | `frozen_in_memory_refusal_precedes_unknown_db` | S-11 |
| `frozenWithHTTPPortExitsBeforeCatalogWrites` | `frozen_with_http_port_exits_before_catalog_writes` | S-11 |
| `FrozenCatalogOpenTests` (`Tests/Integration/aria-mcpIntegrationTests/FrozenCatalogOpenTests.swift`, suite "aria-mcp frozen catalog open"), five integration tests through the built binary; rows below | `rust/tests/integration/main.rs` module `frozen_catalog_open` (`rust/tests/integration/frozen_catalog_open.rs`), 4 tests through the built binary | S-11; SPEC BUG-7 (closed) |
| `frozenWithPresentCatalogWritesNothing` | `frozen_with_present_catalog_writes_nothing` | S-11: a frozen open against a present catalog changes no path or byte, excluding `-wal`, `-shm` and `-journal` from the snapshot |
| `frozenWithNoCatalogRefusesAndWritesNothing` | `frozen_with_no_catalog_refuses_and_leaves_nothing` | S-11: frozen, no arguments, no catalog: exit 1 with the port's existing-estate refusal and nothing written (Rust also asserts no `db.key` and no `.mootx01-key-backup`) |
| `frozenTransientDbSelectsTheExistingEstate` | `frozen_transient_db_selects_the_existing_estate` | S-11, S-139: frozen `--db <dir>/<name>` of an existing transient estate is selected and served, exit 0 at stdin close, and no catalog is written |
| `frozenFlatLayoutStaysInPlace` | none: the Rust catalog open runs no flat-layout adoption | S-11: a zero-length flat `estate.sqlite` in the configuration directory stays where it is; exit 1 with the existing-estate refusal; no `databases/` and no catalog |
| `frozenDirectoryAtDatabasePathIsRefusedBeforePosture` (a transient `--db <dir>/<name>` record whose database path is an empty directory; transient on purpose, so an unfixed binary cannot mint a Keychain key) | `frozen_with_directory_at_estate_path_refuses_and_writes_nothing` (the registered default record, its database path an empty directory, no manifest and no key) | S-11: frozen, the catalog accepts the selection and the existence check refuses the directory before the posture resolve: exit 1 with the port's existing-estate line, nothing written (Rust: scratch tree and catalog bytes unchanged, no `db.key`, no `.mootx01-key-backup`). Swift also pins the live outcome: `checkedSQLiteStorage` refuses the directory (`SQLitePathError`) with `ARIA_MCP fatal: cannot open SQLite at '<path>'`, exit 1, and the directory stays empty |
| `HoldsEstateCountsOnlyRegularFilesTests.holdsEstateCountsOnlyRegularFiles` (suite "aria-mcp holdsEstate regular files", in process) | none: the Rust predicate's inline tests are `mod frozen_missing_estate_tests` (next row) and the directory case is pinned through the binary | S-11: `holdsEstate(at:)` is false for a directory (its size checked nonzero), a link to a directory, a zero-length file and an absent path; true for a non-empty regular file and a link to one |
| none: Swift's frozen existence check is `holdsEstate`, pinned through the binary by `binaryStartupFrozenNewSQLiteIsRefusedWithoutWrites(zeroLength:)` | `frozen_missing_estate_refusal.rs` `mod frozen_missing_estate_tests`, 4 tests: `frozen_with_absent_estate_is_refused`, `frozen_with_zero_length_estate_is_refused`, `frozen_with_non_empty_estate_is_not_refused`, `live_with_absent_estate_is_not_refused` | S-11: `frozen_missing_estate_refusal` returns `FROZEN_SQLITE_FIRST_RUN_REFUSED` for frozen with an absent or zero-length file, and `None` for a non-empty file or a live posture |
| `EstateFormatStampCheckTests` (suite "aria-mcp estate format stamp check"), 12 test functions running as 14 cases (`zeroLength` is parameterized over `[false, true]` on two of them): 9 functions, 10 cases in `aria-mcpTests`; 3 functions, 4 cases in target `aria-mcpIntegrationTests`; rows below | none in this lane; AriaMcpKit pins the Rust refusal in `packages/kits/AriaMcpKit/rust/tests/integration/estate_mount_format_stamp_tests.rs` | S-11 (R-287 item 3); the PostgreSQL order is not pinned (no PostgreSQL run in this lane) |
| `olderStampIsRefusedAndTheFilesAreUnchanged` | none | S-11 |
| `newerStampIsRefusedAndTheFilesAreUnchanged` | none | S-11 |
| `unstampedInitializedEstateIsRefusedAsMigrationRequired` | none | S-11 |
| `currentStampComposesAndReturnsAHandle` (target `aria-mcpIntegrationTests`) | none | S-11 |
| `absentDatabaseFileIsNotCheckedAndIsCreated` | none | S-11: no check runs, the storage creates the file, and the returned token equals `EstateDatabaseClassifier.sqliteFile(at:)` minted on the same path before the call |
| `zeroLengthDatabaseFileIsNotCheckedAsAnEstate` | none | S-11: no check runs, and the returned token equals `sqliteFile(at:)` minted on the same path |
| `absentParentDirectoryIsCreatedBeforeMintingToken` | none | SPEC §6 item 4: a database path under a parent that does not exist returns a token, and the parent is created as a directory |
| `directoryAtDatabasePathThrowsSQLitePathError` | none | SPEC §7 item 1: a directory at the database path throws `AriaMCPMain.SQLitePathError`, not an `EstateFormatError` |
| `currentStampedEstateHasNoNewDatabaseToken` | none | SPEC §6 item 4: an existing current-stamped estate returns no token |
| `binaryRefusesAnOlderStampWithExitOneAndWritesNothing` (target `aria-mcpIntegrationTests`) (the built binary with `--db <dir>/<name>`) | none | S-11 |
| `binaryStartupCreatesFreshSQLiteAtEOF(zeroLength:)` (target `aria-mcpIntegrationTests`) (the built binary on an absent or zero-length `--db <dir>/<name>` file, stdin at EOF) | none | S-11 (creating is not opening, S-125 item 2): the fresh estate starts, serves until EOF, is stamped current and is not refused |
| `binaryStartupFrozenNewSQLiteIsRefusedWithoutWrites(zeroLength:)` (the built binary, `MOOTX01_FROZEN=1`, absent or zero-length file) | none | S-11: exit 1, the exact line `ARIA_MCP fatal: frozen mode requires an existing estate.`, and no byte or sidecar change |
| `CheckedSQLiteStorageRefusalTests.refusedNonEstateKeepsBytes(name:journalMode:header:)` (target `aria-mcpIntegrationTests`), rows rollback-journal and WAL with a retained `-wal`, in process | none in this lane: the Rust check is AriaMcpKit's (`admit_existing_sqlite_estate`, §6), pinned by AriaMcpKit's `refused_non_estate_keeps_bytes` (`packages/kits/AriaMcpKit/rust/tests/integration/refused_non_estate_keeps_bytes_tests.rs`): the serve open and mount refuse a no-ledger file, rollback-journal and WAL with committed `-wal` frames, with the not-an-estate line, and its main file and `-wal` bytes stay unchanged | S-125 item 3, S-234 R-1: a plain SQLite file with one table and no PersistenceKit ledger (rollback-journal: header bytes 18-19 `01 01`; WAL: committed frames left in its `-wal`) is refused by `checkedSQLiteStorage` with `CreationRefusal.notAnEstate`, and its main file and `-wal` stay byte-identical |
| `CheckedSQLiteStorageRefusalTests.binaryRefusesAPreLedgerEstateWithItsLineAndWritesNothing` (target `aria-mcpIntegrationTests`) (the built binary with `--db <dir>/<name>` over a scratch copy of PersistenceKit's `Tests/Conformance/historical_reserve12.flat.sqlite`) | none in this lane: the Rust check is AriaMcpKit's, which refuses this file with the same pre-ledger line (`PRE_LEDGER_REASON`, chosen in `admit_existing_sqlite_estate` in `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`; S-714) | S-11, S-714, S-125 item 3: a pre-ledger estate is refused, exit 1, with the exact pre-ledger line on stderr and no not-an-estate text, and its main file and `-wal` stay byte-identical |
| `EstateFormatStepTests` (suite "aria-mcp estate format step"), 9 test functions running as 12 cases (`nonCurrentStampIsRefused` runs four rows), in process; rows below | none in this lane | SPEC §6 item 4; no PostgreSQL run in this lane, so the PostgreSQL classification is pinned only through the shared mapping |
| `newStateCreatesWithTheSameToken` | none | `formatStep(for: .new(token))` is `.create(token)` |
| `currentStampSelectsPrepare` | none | `.stamped(.current)` gives `.prepare` |
| `nonCurrentStampIsRefused(row:)` (rows 0.9, 1.0, 1.18, 1.20) | none | through `formatStep(for:)`: 0.9 throws `belowCompiledFloor`, 1.0 and 1.18 throw `migrationRequired` with cause `formatStamp`, 1.20 throws `unsupported`, each the `EstateFormatError` from `admitEstateStamp`, with its description |
| `migrationRequiredStateThrowsTypedRefusal` | none | `.migrationRequired` throws `EstateFormatError.migrationRequired(current: .current)` |
| `notAnEstateStateThrowsCreationRefusal` | none | `.notAnEstate` throws `CreationRefusal.notAnEstate`, with its exact description |
| `freshInMemoryTokenIsBoundToItsStorage` | none | `formatStep(classifying:)` on a fresh in-memory storage is `.create` with the token that storage's own classification gives, not another storage's |
| `initializedUnstampedInMemoryRequiresMigration` | none | an in-memory storage with a ledger and no stamp throws `migrationRequired` |
| `currentStampedInMemorySelectsPrepare` | none | a current-stamped in-memory storage gives `.prepare` |
| `olderStampedInMemoryIsRefusedAndLeftUnchanged` | none | an older-stamped in-memory storage throws `migrationRequired` with cause `formatStamp`, and its stamp, schema version, audit count and format rows are unchanged |
| `CheckedStorage` integration `belowFloorStampIsRefusedAndTheFilesAreUnchanged` (`Tests/Integration/aria-mcpIntegrationTests/…+CheckedStorage.swift:37`) | none in this lane | a SQLite estate stamped below the compiled floor is refused with `belowCompiledFloor` before any write; the main file and its `-wal` are byte-identical afterwards |
| `ListenStdioTests.listenStdio` (`Tests/Integration/aria-mcpIntegrationTests/ListenStdioTests.swift`), in process | none | stdio answers `tools/list` and logs exactly the ready and exiting lines. A rebuild message in that log fails the test |

`BinaryCommandLineTests` (targets `aria-mcpTests` and `aria-mcpIntegrationTests`) runs the test build's `aria-mcp` with a fresh scratch
working directory and `HOME`, `CFFIXED_USER_HOME` and `XDG_DATA_HOME` set there.
It strips every ambient `MOOTX01_*` variable, then merges the test's extra
environment (integration target only), uses the null device for stdin except in the piped stdio test (integration target only), and
captures stdout and stderr to files outside scratch. The runner kills and reaps
a hung child at ten seconds, except the port checks, which allow sixty seconds,
and the stdio tools/list test, which allows thirty seconds. The tests assert
usage output without writes, unknown-estate and argument refusals, no plaintext-creation line for a transient
SQLite open, and the port checks below.

Rust `tests/integration/command_line.rs` runs `CARGO_BIN_EXE_aria-mcp` with a fresh scratch
working directory and `HOME` and `XDG_DATA_HOME` set there. It strips every
ambient `MOOTX01_*` variable, closes stdin, captures stdout and stderr through
pipes drained by reader threads, and kills and reaps the child at a ten-second ceiling. Its six tests
pin help output without writes, a live unknown `--db` with and without
`--in-memory`, the exact command-line refusal, no plaintext-creation line
for a transient SQLite open, and the port checks below.

Both binaries reject `bogus` with no arguments and with `--in-memory`, and
`+80`, `65536` and ` 80` with `--db nosuch`. Each prints exactly
`ARIA_MCP fatal: MOOTX01_HTTP_PORT='<v>' is not a valid TCP port (0–65535).` to stderr,
leaves stdout empty, exits 1 and creates nothing. With `080`, both pass the
port check and report the unknown estate `nosuch`.

The Swift and Rust stdio tools/list tests run the built binary with `--in-memory`
under a scratch home, write `initialize`, `notifications/initialized` and
`tools/list` as newline-delimited JSON, then close stdin and wait for the child.
Swift reads the capture files after the wait; Rust starts reader threads before
the write and joins them after the wait. Both assert that the list names `moot_file_memory` and
`moot_memory_search`, stderr carries the port's in-memory startup line (Swift
step 5a; Rust step 4a, each matched without the estate name), the child exits 0
within 30 seconds, its pid is gone after
the wait (Swift `kill(pid, 0)` fails with `ESRCH`; Rust `/bin/kill -0 <pid>`
fails with `No such process`), and the scratch directory removes without error.

The binary refusal tests spawn `CARGO_BIN_EXE_aria-mcp` with `MOOTX01_FROZEN=1`
and `--in-memory`, with and without `--db nosuch`, and with no arguments and
`MOOTX01_HTTP_PORT` set to `8080`. Each uses a fresh scratch home and working
directory, sets both `HOME` and `XDG_DATA_HOME` to it, sets `MOOTX01_HTTP_PORT`
to the test's value when one is given and removes it otherwise, closes stdin, and kills and reaps the child at a ten-second
safety ceiling. They assert exit 1, that stderr is exactly the refusal line and its newline, that stdout is empty, and that the
scratch directory is empty after the exit.

The format-stamp binary tests in `EstateFormatStampCheckTests` (target `aria-mcpIntegrationTests`) use the same runner (`BinaryRunning`). `binaryStartupCreatesFreshSQLiteAtEOF` and both launches of `currentStampComposesAndReturnsAHandle` allow 180 seconds, because a first startup constructs the estate and its encoder defaults and can run past sixty seconds while other live-estate startups run beside it; the ceiling only bounds a broken startup. The refusal tests keep the ten-second ceiling. The frozen new-file refusal test in target `aria-mcpTests` has its own runner: stdin and stdout on the null device, stderr captured, a ten-second ceiling. Each fixture closes its storage and checkpoints its WAL before the byte snapshot; no test in these files holds an estate with a retained `-wal`.

The Swift tests `frozenInMemoryExitsBeforeCatalogWrites`,
`frozenInMemoryRefusalPrecedesUnknownDb` and `frozenWithHTTPPortExitsBeforeCatalogWrites`
run the same binary refusal through `Process`: the test build's `aria-mcp`
executable, with `MOOTX01_FROZEN=1`, `HOME`, `CFFIXED_USER_HOME` and
`XDG_DATA_HOME` set to a fresh scratch directory, every other `MOOTX01_*`
variable removed, the test's own `extraEnvironment` merged after that removal
(so `MOOTX01_HTTP_PORT` reaches the child in the HTTP case), stdin on the
null device, stdout captured to a file outside scratch, and a ten-second ceiling
that kills and reaps a hung child. They assert the same exit status, exact stderr
line, empty stdout and empty scratch directory.

The frozen catalog-open tests use the same isolation. Swift
`FrozenCatalogOpenTests` points `HOME`, `CFFIXED_USER_HOME` and
`XDG_DATA_HOME` at a fresh scratch directory, so the child's configuration
directory is `<scratch>/Library/Application Support/<EstateCatalog.productIdentifier>`;
no test writes the catalog in process. Its runner sends stdout to the null device.
`frozenTransientDbSelectsTheExistingEstate` first provisions the transient
estate with a live run of the binary and removes everything else from scratch;
it needs two real binary startups that each open a SQLite estate, so it
carries a `// slow:` reason (end-to-end product validation); its two 180-second
ceilings only bound a broken startup. `frozenDirectoryAtDatabasePathIsRefusedBeforePosture`
runs the binary twice on one scratch, frozen then live, each at the ten-second
ceiling. Rust `tests/integration/frozen_catalog_open.rs` points `HOME` and `XDG_DATA_HOME`
at scratch, so the configuration directory is `<scratch>/mootx01` and the key
backup would land at `<scratch>/.mootx01-key-backup`, removes
`MOOTX01_HTTP_PORT`, closes stdin, and kills and reaps the child at a
ten-second ceiling. Its directory case writes the catalog in process
through `EstateCatalog::set_configuration_directory_override`, cleared before
the child runs, and its transient case provisions the estate with a live run
first, as the Swift test does. Both ports assert that stderr contains the
refusal or startup line, not that it is exactly that line.

The PostgreSQL reopen test runs on a throwaway database that the
`.freshPostgreSQLDatabase` trait creates from `POSTGRES_TEST_URL` and drops at
the end. It opens that database twice through `postgreSQLStorage(connectionString:)`
with a fresh `GeniusLocusKit` each time, files a memory through `ToolDispatcher`
on the first open and reads it back on the second. Its gate is PersistenceKit's
required switch: `.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped,
PostgreSQLTestDatabase.skippedMessage)` with the trait. With `POSTGRES_TEST_URL`
unset or empty the test fails when `POSTGRES_TEST_REQUIRED` is exactly `1` (which
`make pg-up` exports) and is reported as skipped otherwise; it never passes
without having run.

The Swift charter tests call `seedChartersIfRegistered` directly. Only
`registeredOpeningSeedsSevenCharterDrawers` opens an estate: it opens an
in-memory estate, seeds it, counts the drawers whose parent room is
`AI_Charter_Hint` and expects 7; it carries a `// slow:` reason. The transient,
frozen and failure tests pass a fresh `GeniusLocusKit` and a handle whose
estate that kit never opened, so an attempted seed fails with
`estate <UUID> is not open in this kit` and passes exactly one warning line to
`warn`; a transient or frozen opening passes none.
`seedingFailureWarningRedactsThePassword` passes a connection string as
`redactedSecret` that carries that UUID as its password, and reads the line
passed to `warn`. `successfulSeedingEmitsNoWarning` drives the `seed:`
overload with a seed that succeeds: it is called once and `warn` receives
nothing. The `run()` call
site's `redactedSecret:` argument is not under test. There are no Rust charter
tests in this lane; AriaMcpKit pins the gate in
`packages/kits/AriaMcpKit/rust/tests/transient_charter_gate_tests.rs`.
