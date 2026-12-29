---
title: ARIA MCP Server Specification
version: 5.0.6
status: active
date: 2026-12-28
description: Behavioural contract of the aria-mcp server program (apps/aria-mcp-server), the standalone reference MCP server in Swift and Rust. Covers launch, the command line, estate selection and posture, backend selection, the frozen posture, transport selection, telemetry, stdout and stderr discipline, exit codes and the invariants each port must hold.
spec_type: app
package: aria-mcp-server
languages: [swift, rust]
authors: MOOTx01 maintainers
relates_to:
  - ARIA_MCP_SERVER_INTERFACE.md   # the command line, environment, exit codes, stderr lines and symbol surface this spec contracts
  - ARIA_MCP_SPEC.md               # the ARIA tool surface the server hosts; §6.2-§6.3 transports, §6.6 estate selection
  - ARIA_MCP_INTERFACE.md          # §2.8 reference-server command line, §15.1 package map
  - GENIUSLOCUSKIT_SPEC.md         # § ESTATE_CATALOG: records, kinds, the open posture
---

# ARIA MCP Server Specification

This document carries the server program's documentation version: one number
shared by this SPEC and the companion `ARIA_MCP_SERVER_INTERFACE.md`, which
change together. The package manifests do not carry it: `Package.swift` has no
version, and `rust/Cargo.toml` has its own crate version (`0.1.0`).

## 1. Purpose and scope

`apps/aria-mcp-server` builds the `aria-mcp` executable in two ports: Swift
(`Sources/aria-mcp/AriaMCPMain.swift`) and Rust (`rust/src/main.rs`). It is the
standalone reference MCP server. It parses a small command line, resolves one
estate through the estate catalog, opens it on the backend the catalog record
names, and serves the ARIA tool surface over stdio or loopback HTTP.

This specification covers the PROGRAM: launch, flags, estate selection and
posture, backend selection, the frozen posture, transport selection,
telemetry, stdout and stderr, exit codes. It does not cover the tools.

## 2. Boundary

| Concern | Owner | Document |
|---|---|---|
| Launch, command line, estate selection, posture, backend choice, transport choice, exit codes (this document) | `apps/aria-mcp-server` | this SPEC and `ARIA_MCP_SERVER_INTERFACE.md` |
| Tools, schemas, the dispatcher, the stdio and HTTP transports, the resident governor, frozen refusal of mutating tools | AriaMcpKit (`packages/kits/AriaMcpKit`) | `ARIA_MCP_SPEC.md`, `ARIA_MCP_INTERFACE.md` |
| Estate catalog, records, record kinds, at-rest open posture, migrations | GeniusLocusKit | `GENIUSLOCUSKIT_SPEC.md` § ESTATE_CATALOG |
| The shipped server (`mootx01 serve`) | `apps/mootx01` | its own command documents |

The two ports divide the work differently. The Swift entry point performs the
whole launch sequence itself, calling AriaMcpKit (`AriaMCP`, `AriaResident`)
and GeniusLocusKit. The Rust entry point resolves the estate and its posture
and hands a `RuntimeEstate` to `aria_mcp::runtime::run`, which opens the
estate (`ServerConfig::for_estate`, `EstateRegistry::new_sqlite_with` and its
siblings) and runs the transport. The contract below binds the program as a
whole, whichever lane holds the code. Where a Rust defect sits in AriaMcpKit,
§12 names the kit file.

`mootx01 serve` links the same libraries. The posture rules in §5 are shared
with it (ARIA_MCP_SPEC.md §6.6). `aria-mcp` is the dev and reference server,
not the shipped one.

## 3. Command line

The command line takes `--db <value>`, `--in-memory`, and `--help` (or `-h`).
`--db` and `--in-memory` compose. Nothing else is accepted.

1. `--help` / `-h` writes the usage line to stdout and exits 0. It opens no
   catalog and no estate.
2. These four shapes are refused, before anything is opened: an unrecognised
   argument (including `--frozen` and `--http`, which only `mootx01 serve`
   takes), `--db` with no value, `--db` followed by a value beginning with
   `--`, and a repeated `--db`.
3. A refusal writes a reason and the usage line to stderr and exits **1**, the
   same code in both ports. The exact text is per port (INTERFACE §2.3). It
   is not contracted byte for byte; see Ruling needed R-2.

## 4. Estate selection

1. Exactly one estate is resolved from the estate catalog before any frame is
   read: the catalog's active record with no `--db`; the registered record of
   that name with `--db <name>`. With `--db <dir>/<name>` the registered
   record whose directory is the canonical `<dir>/<name>/` is selected and
   opens under its registered posture (S-139); only a path that no registered
   record owns attaches a transient record at that directory, for this
   process only.
2. No environment value names an estate, and no MCP client can select one on
   the wire.
3. For a live serve, the catalog is opened and the record resolved even under
   `--in-memory`, so a `--db` that names no estate is refused before the backend
   is chosen. Frozen with `--in-memory` is refused before the catalog opens,
   even when `--db` names no estate (§7.1).
4. A catalog that cannot be opened, or a `--db` that resolves to nothing, is a
   startup failure (§10).

## 5. Posture: registered, transient, in-memory

1. The record's kind decides the posture. **Registered**: the open
   establishes the estate's Ed25519 federation identity, keeps it in the
   platform key store, and seeds the seven default wings and their charter
   hint drawers. **Transient**: none of the three. The identity stays in
   memory, the estate does not federate, and it holds exactly what was
   imported into it.
2. `--in-memory` is always served transient, whatever the record says. It
   serves a fresh empty estate on the in-memory backend; the record's content
   is not loaded.
3. The rule is the same in both ports and in both ports of `mootx01 serve`.

## 6. Backend selection

1. With `--in-memory`, the in-memory backend. Nothing survives the process.
2. Otherwise the record's backend.
   - **SQLite**: the record's `estate.sqlite`, opened under the at-rest
     posture the file requires (`EstateOpenPosture`). An existing encrypted
     estate loads its existing key and fails closed when the key is missing;
     the server never opens an encrypted estate as plaintext. A new registered
     estate is created encrypted. A transient estate is plaintext. A
     registered SQLite open that resolves to `NewPlaintextDeclared` (Swift
     `.newPlaintextDeclared`) creates the estate unencrypted because its
     manifest declares plaintext. Only that posture on a registered SQLite
     open gets this stderr line, byte-identical in both ports:
     ``ARIA_MCP: creating estate UNENCRYPTED — its manifest <manifest path> declares plaintext. Run `mootx01 upgrade` to encrypt.``
     The path names the estate's `estate.json`, not its database file. Other
     postures and transient opens get none of this line. It precedes the
     separate encryption-pending check; a new declared-plaintext estate is
     not encryption-pending. A registered estate
     whose file is still plaintext while a key waits for it is in
     GeniusLocusKit's encryption-pending posture (R-32): it opens plaintext
     as before, and both ports write one line to stderr, byte-identical,
     GeniusLocusKit's notice behind `ARIA_MCP warning: `:
     `ARIA_MCP warning: encryption pending: run mootx01 upgrade`. The notice never refuses or fails the open.
     An existing SQLite file's posture is observed, not requested (S-207). The
     file header and the estate's own manifest declaration must agree, and a
     contradiction is refused, never resolved by the header (ADR 0315). For an
     absent or zero-length file, the declaration and its custody decide the
     posture. No caller supplies a requested posture: `aria-mcp`'s arguments
     carry no encryption value. The cases, as the Swift entry point decides
     them:
     - a transient estate (unregistered `--db`) whose file is ciphertext is
       refused, exit 1, with nothing written;
     - a transient estate whose manifest declares encryption is refused with
       GeniusLocusKit `PostureMismatch.encryptedDeclaredOnTransientEstate`,
       exit 1. No directory, database, key or manifest is written;
     - a registered estate whose manifest declares encryption, with its file
       absent and no key, is refused with `encryptedManifestWithoutKey`
       (GeniusLocusKit `EstateOpenPosture`), exit 1, with no estate file or
       `estate.json` written;
     - a registered estate whose manifest declares encryption over a plaintext
       file, with no key held, is refused with
       `PostureMismatch.encryptedRequestedOnPlaintextFile`, exit 1, with
       nothing written. An encrypted declaration is never cleared to fit the
       file;
     - a plaintext file with a key waiting for it, under a declaration that is
       encrypted or absent, opens plaintext with the encryption-pending notice
       (R-32; S-208). An off declaration over a plaintext file is not pending,
       even when a key is held: it opens plaintext with no notice;
     - a registered estate whose manifest declares plaintext or off over a
       ciphertext file is refused, exit 1, with nothing written (GeniusLocusKit
       `declarationContradictsEncryptedFile`).
     Each `PostureMismatch` refusal prints
     `aria-mcp: cannot open SQLite estate at "<path>": <description>`, with
     GeniusLocusKit's description, and exits 1. It happens before the parent
     directory is created or the file is classified, so a refused open leaves
     the disk as it found it. Status: the plaintext-or-off-over-ciphertext
     refusal is thrown inside GeniusLocusKit's resolve and prints
     `estate encryption posture unavailable` instead of the `PostureMismatch`
     line (exit 1, nothing written); the Rust port does not yet refuse a
     transient encrypted declaration. A plaintext declaration over a
     Keychain-held key on an absent path is GeniusLocusKit's open-posture rule,
     not this entry point's.
   - **PostgreSQL**: the record's connection string. The string can carry
     credentials, so only its host is ever logged, and the whole string, and
     its password on its own (percent-encoded as written, or decoded), are
     replaced with `[REDACTED]` in any error text that would echo them. An
     unreachable server is a startup failure, before any tool is dispatched.
     One database is one estate (ruling R-10): the backend keeps the estate's
     tables in a fixed schema and never reads `EstateConfiguration.estateID`,
     so the Swift port's freshly minted ID on every launch does not select
     or split an estate. The estate's identity is the manifest `estate_uuid`
     row, stable across launches. In Swift the first real I/O is the format
     classification read of item 4, so an unreachable server fails there,
     before the estate is opened. PersistenceKit never reads
     the minted ID on this backend. In GeniusLocusKit it becomes the store ID of
     the transient in-memory signal and dreaming queues a PostgreSQL estate
     gets, and the fallback audit ID of the preference table, which this path
     does not take.
     Every error line a served estate host prints (its duty, anomaly and
     fact workers, its preference reconcile step, launch, start, stop and
     matrix refresh, and the serve's per-estate start and stop lines) passes
     the error text through the redactor with that estate's PostgreSQL
     connection string: Rust `redact_estate_secret` over
     `redact_postgres_secrets`, Swift PersistenceKit `redactPostgresSecrets(_:connectionString:)`.
     The redactor is PersistenceKit's (PERSISTENCEKIT_SPEC, the
     connection-string redaction bullet); the host calls it. An estate with no
     connection string (SQLite, InMemory, every Swift mount) prints the text
     unchanged. Errors from the process-local stats store and the estate
     marker file are printed as raised. `EstateHostStopReport.close_error` /
     `closeError` and the Rust `start` error carry the redacted text. Status:
     AriaMcpKit's change is saved and not yet joined, and the redactor still
     sits in AriaMcpKit until PersistenceKit's change lands.
3. Reopening an existing estate is idempotent. The server does not call
   `kit.provision`, the create-from-scratch provisioning path. The Swift port
   calls `LocusKit.Estate.create` on every non-frozen open
   (`AriaMCPMain+OpenEstate.swift:34`, in `openEstate`, `:20-43`); on an existing estate that
   call is an idempotent re-stamp, not a provisioning. After the format check
   of §7 item 1, it opens, wires the corpus, vector store and encode queue,
   and seeds charters when §5 calls for it. The derived-accelerator
   (matrix-tier) rebuild then runs as a background task started just before
   the listener: nothing awaits it, and a rebuild failure is a warning, not
   fatal. Only the HTTP (resident) host runs it; a stdio serve runs no
   rebuild and loads no matrix tier, since it starts no estate host
   (ARIA_MCP_SPEC § 11.7). Opening an existing SQLite estate is check-only in Swift (R-287 item 2; S-125):
   its format stamp is checked before `Estate.create` and `kit.open` (§7 item 1), and the open runs
   no format step (neither `GLKMigrationCatalog.createCurrentLayout` nor
   `prepare`), so it converts nothing and no geometry normalization runs from
   it. The Rust open is check-only too: it refuses a non-current stamp before any write and runs no geometry
   normalization and no migration chain. Status: not built; the Rust live open still runs both after the check. Every format conversion runs only from
   `mootx01 upgrade`. The community (resident) daemon's estate lifecycle reports an estate whose stamp is
   missing or older than this build's format as `migrationRequired` (community-1.1
   `EstateLifecycleState`), with a plan naming the stamp found (none when missing), this build's format,
   and `mootx01 upgrade` as the effect, and reports a stamp newer than this build, or below the oldest format this build upgrades, as `blocked` with reason
   `format-unsupported`, in both ports. It never reports any of these `corrupt` and never offers a restore choice.
   Creating a new estate is not opening; item 4 says how a
   new estate is stamped. That sentence does not reach the catalog open
   itself, which precedes the format check. A frozen serve opens the catalog
   through GeniusLocusKit's read-only frozen entries (Swift
   `EstateCatalog.openFrozen()` / `openFrozen(selecting:)`, Rust
   `EstateCatalog::open_frozen` / `open_frozen_selecting`; S-215), which write
   nothing: no catalog file, no configuration directory, no flat-layout
   adoption (§7 items 1 and 3). A non-frozen serve opens it through
   `EstateCatalog.open()` / `open(selecting:)` (Rust `open` / `open_selecting`),
   which creates a missing catalog file, and the configuration directory, on a
   first run in both ports. In the Swift build the non-frozen `open()` also
   runs `FlatLayoutMigration`'s adoption of a pre-catalog flat estate, and it
   still does so until GeniusLocusKit moves that adoption off `open()`; the
   Rust `open()` runs no adoption. That adoption is a layout move, not a
   format conversion, and it is a write that a live Swift open makes before
   its format check; this SPEC records it as the live open's one exception and
   does not relax the no-conversion rule. A
   reopen drops no stored content and rewrites none of it. It may re-stamp
   manifest keys in the estate database (the LocusKit manifest, which is not
   `estate.json`): the Swift port re-stamps `owner_identifier` on every
   non-frozen open, and writes the default embedding-provider key when the
   estate names none. The Rust port writes the same default key on every
   PostgreSQL open that is not frozen (`packages/kits/AriaMcpKit/rust/src/estate_registry/open_postgres_estate.rs`
   `open_postgres_estate`, the `provision_default_encoder_if_absent` call and
   the comment above it), and on SQLite only on a first run, when the file was absent or
   zero-length before the open (`estate_registry/open_sqlite_estate.rs` `open_sqlite_estate`, the `first_run` block and
   the comment above it; Ruling needed R-3). The Rust SQLite open diverges from the
   Swift open on R-287 items 2 and 3. Its live open (`estate_registry/open_sqlite_estate.rs`
   `open_sqlite_estate`) checks an existing file before any stamp,
   normalization, chain or parked-error write: its `classify_sqlite_estate`
   call runs `admit_existing_sqlite_estate` (the call in
   `classify_sqlite_estate`), before geometry normalization
   (`run_geometry_normalization` under `if !frozen` in `open_sqlite_estate`) and the store open
   (`open_sqlite_store`, called from `open_sqlite_estate`: `SqliteDrawerStore::from_path_with_config` for a live
   open; under the frozen posture `SqliteStorage::admit`, `activate_frozen` and `SqliteDrawerStore::from_storage`
   over that storage, so a frozen open never switches the journal to WAL). The frozen open runs the same check. The check opens the
   file with PersistenceKit's `SqliteStorage::admit`, which makes no
   journal-mode change, and classifies it through that storage with
   GeniusLocusKit's `classify_existing_sqlite`; the admitted storage is dropped
   unactivated and its close does not checkpoint, so a refused file keeps its
   main file and `-wal` bytes (`admit_existing_sqlite_estate` in
   `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`). A
   file with no PersistenceKit ledger is refused as not an estate, with
   `aria-mcp: cannot open SQLite estate at "<path>": ` and
   `NOT_AN_ESTATE_REASON` (in `admit_existing_sqlite_estate/not_an_estate_reason.rs`), the text
   of Swift's `CreationRefusal.notAnEstate`. A pre-ledger estate (§7 item 1)
   is refused with the pre-ledger line, which S-714 sets for both ports
   (`PRE_LEDGER_REASON` in `admit_existing_sqlite_estate_fn.rs`, chosen in `admit_existing_sqlite_estate` when
   the storage's `audit_table_exists` answers `true`). A missing, older or
   newer stamp is refused there with `aria-mcp: cannot open SQLite estate at
   "<path>": <chain error>` (INTERFACE §6). The check underneath is typed;
   the refusal crosses AriaMcpKit's `String` open boundary as the Display of
   the chain's `MigrationChainError`: `estate_format_refusal`
   (in `admit_existing_sqlite_estate_fn.rs`) formats that message into the string, and
   `admit_existing_sqlite_estate` returns `Result<(), String>`.
   S-189 settles this shape: no caller branches on the open error, so S-147
   item 2 ("by type, not by text") does not bind these opens. The refusal text
   is per port under §7 item 1, so the wording that differs from the Swift line
   is not a divergence.
   After a passing check the live open writes nothing for format reasons: no geometry normalization and no
   migration chain run from it; both run only from `mootx01 upgrade`. An existing estate goes straight to
   `wire_glk` (`estate_registry/wire_sqlite_semantic_recall.rs`); only a new one takes `create_current_layout`.
   A frozen open runs no chain (the `preserve_v2_frozen_configuration` branch
   of `wire_sqlite_semantic_recall`). A new SQLite
   estate skips the check: `classify_sqlite_estate` reads the path
   first, through GeniusLocusKit's `sqlite_file` (the `sqlite_file` call in
   `classify_sqlite_estate`), which refuses a
   symbolic link, a directory and a new database at a bare file name with
   nothing written; the store creates the file (`SqliteDrawerStore::from_path_with_config`
   in `open_sqlite_store`, called from `open_sqlite_estate`) and
   `create_current_layout` stamps it current in place of the chain
   (`create_current_layout` in `wire_sqlite_semantic_recall`).
   The Rust PostgreSQL open classifies the database before the store is built,
   on the identical connection string (`classify_postgres_estate` in
   `estate_registry/classify_postgres_estate.rs`, called in `open_postgres_estate`), and the classification writes nothing: a database with no
   tables is new and takes `create_current_layout` (`create_current_layout`
   in `wire_postgres_lanes`); one with tables
   and no estate ledger is not an estate and is refused before the store is
   built; one with an estate ledger, stamped or not, passes as an existing
   estate. It still has no early stamp check and writes before it refuses a
   stamp. The store is built, the estate admitted and the default encoder key
   written (`open_postgres_estate`); then `wire_postgres_lanes`
   (called from `wire_postgres_semantic_recall`) runs no chain on an existing estate, and
   GeniusLocusKit's wiring refuses a non-current stamp through `require_current`
   (`coordinator/wire_substores_mode.rs`): an older or unstamped estate with `MigrationRequired`
   (cause `FormatStamp` or `Unstamped`), a newer one with `Unsupported`. An older or newer
   PostgreSQL estate can therefore be written before it is refused, as §7 records for an older
   one in Swift (S-163), since the refusal comes after the store, the admission and the encoder
   provisioning. The Rust divergence from item 3 that remains is the PostgreSQL
   write-before-refusal. The `estate.json` divergence is in item 4.
4. Creating a new estate stamps it and writes its manifest; opening an
   existing one does not. S-125 item 2 and GeniusLocusKit SPEC §12.1.3 settle
   that creating is not opening. The Swift open tells a new database from an
   existing one before any store opens on it (S-195, GeniusLocusKit
   `EstateDatabaseClassifier`), because opening a store creates the file or
   the tables: a SQLite path is classified with `sqliteFile(at:)` before the
   storage is built, and an in-memory or PostgreSQL storage with
   `classify(storage:)` before `Estate.create`. A NEW database (a SQLite file
   absent or zero-length, an `--in-memory` estate, a PostgreSQL database that
   holds no table) gets a `NewEstateDatabase` token minted from the same path
   or storage the estate then opens on. A non-frozen open then runs
   `GLKMigrationCatalog.createCurrentLayout(kit:handle:newDatabase:now:)`
   after `kit.open`: it gives the database the current layout and stamps it
   current, records no migration, and refuses a token minted for another
   database. For a new SQLite estate,
   `EstateManifestRefresh.refreshCurrent` (admission `nil`, an install) then
   writes the catalog-side `estate.json` once, and when it returns `.written` the
   run logs `ARIA_MCP: estate manifest refreshed (format <f>, schema <v>)`
   (`AriaMCPMain+WireSemanticRecall.swift`). No manifest
   refresh runs for in-memory or PostgreSQL, which have no SQLite file
   posture. An existing SQLite estate is check-only (§7 item 1). An existing
   PostgreSQL estate is check-only the same way (MOOTX01_CLI_SPEC D-24): its
   stamp is read, read-only, before `Estate.create`, before `kit.open` and
   before any write. A stamp that is not current is refused (an older one
   with `EstateFormatError.migrationRequired`, a newer one as SQLite refuses
   it), and the current stamp opens with no `GLKMigrationCatalog.prepare` and
   no geometry normalization, which runs only at `mootx01 upgrade`'s matrix
   step. Status: the Swift open still runs `Estate.create` and `kit.open`
   before the refusal and is being moved. A PostgreSQL
   database that holds tables but no PersistenceKit schema ledger is not an
   estate and is refused (`CreationRefusal.notAnEstate`), and one with a
   ledger but no stamp is refused with `EstateFormatError.migrationRequired`;
   both refusals, and a classification read that fails, exit 1 before
   `Estate.create`. A frozen serve takes no format step and no refresh. An existing estate's open never rewrites
   `estate.json`; that rewrite runs only from `mootx01 upgrade` (R-287 item
   2). The manifest keys that item 3 says the Swift open still writes live in
   the estate database; they are not an `estate.json` refresh and not a format
   conversion. The Rust
   port refreshes `estate.json` on every live SQLite open, after its migration
   chain (`packages/kits/AriaMcpKit/rust/src/server/server_config_impl.rs` `ServerConfig::for_estate`,
   `refresh_sqlite_manifest`). The refresh first rechecks the posture against the file as it
   is after the store opened (the first `require_requested_posture` call in
   `refresh_sqlite_manifest`) and returns a
   refusal without writing; a frozen open then returns (the `if frozen` return
   in `refresh_sqlite_manifest`). A live
   refresh calls `refresh_after_chain`, which writes the file only when the
   manifest differs from what it should say
   (`packages/kits/GeniusLocusKit/rust/schema-migrations/src/estate_manifest_refresh/refresh.rs:16-39`;
   the comparison is `:34-36`). An estate whose manifest is current is not
   rewritten. A manifest that differs, for example one recording an older schema
   version, is rewritten by the live open that finds it. The posture written is
   the requested one: `require_requested_posture` (its call in `server/server_config_impl.rs`
   `ServerConfig::for_estate`, before the open) refuses a request that contradicts the file, names encryption over an absent
   or empty file with no key beside it, or names plaintext over an absent or
   empty file with an install key (`db.key`) beside it (S-206). A plaintext
   file with an install key beside it is R-32's encryption-pending state and is
   admitted under either request (S-208); the refresh then keeps the encryption
   the manifest already declares and writes no manifest when there is none. A
   Rust refresh
   that does write is a divergence from the rule above, and this item is where it
   is stated.

## 7. Frozen posture

`MOOTX01_FROZEN=1` selects the frozen posture. Exactly the value `1` freezes;
any other value, or absence, leaves the estate live. `aria-mcp` takes no
`--frozen` flag.

A frozen serve is a read-only, side-effect-free snapshot:

1. It requires an existing estate. An existing SQLite estate is a regular
   file of at least one byte at the estate's database path. A path that does
   not exist, a zero-length file, and a path that is not a regular file (a
   directory, for example, whatever size it reports) are refused before any
   estate file or directory is written and before the encryption posture is
   resolved, which would read a directory as a new estate and, for a
   registered record, mint its first key.
   Under item 3 the refusal also precedes every other write, and the catalog
   open that comes before it writes nothing: both ports open the catalog
   through GeniusLocusKit's read-only frozen entries (S-215), Swift
   `EstateCatalog.openFrozen(selecting:)` / `openFrozen()`
   (`AriaMCPMain+Run.swift:65`) and Rust
   `EstateCatalog::open_frozen_selecting` / `open_frozen` (`main.rs:96-97`).
   They create no catalog file and no configuration directory, and the Swift
   one runs no flat-layout adoption; with no catalog file they return the
   default catalog in memory, and the `--db` selection they make writes
   nothing either. Swift then refuses an absent path, a zero-length file and
   a non-regular entry with
   `ARIA_MCP fatal: frozen mode requires an existing estate.`
   (`AriaMCPMain.holdsEstate(at:)`, `AriaMCPMain+HoldsEstate.swift:18-25`, which checks
   the file type by `stat`, links followed; refusal at `AriaMCPMain+Run.swift:163-166`).
   Rust refuses it in `main`, after the catalog open and before
   `EstateOpenPosture::resolve_with_key_origin` (`main.rs:147`), which for a
   registered estate with no file would create the estate directory and mint
   its key and the install key backup (GeniusLocusKit
   `estate_open_posture/resolve_file.rs:135-138`): `frozen_missing_estate_refusal`
   (call `main.rs:136-139`, function `frozen_missing_estate_refusal.rs:28-36`, doc `:5-27`) prints AriaMcpKit's
   `FROZEN_SQLITE_FIRST_RUN_REFUSED` line, `frozen SQLite open requires an
   existing estate`, bare and exits 1. Its file test requires `metadata`
   (links followed) to report a regular file of at least one byte, so an
   absent path, a zero-length file and a directory are all refused. AriaMcpKit's
   own frozen refusal is `sqlite_estate_absent` (in `estate_registry/classify_sqlite_estate.rs`, by
   `lstat`: nothing at the path or a zero-length regular file), called first in
   `classify_sqlite_estate`; a directory or link is not absent there
   and fails later at GeniusLocusKit's `sqlite_file` (the `sqlite_file` call in
   `classify_sqlite_estate`). No other stderr line
   precedes it in that case. The refusal text is per port, as it was when the
   kit's own refusal printed it. The two ports' predicates agree on absent,
   zero-length and non-file paths, not on every path: they differ on unreadable
   metadata and on a link to a zero-length file (INTERFACE §8). AriaMcpKit keeps its frozen first-run refusal
   (the `FROZEN_SQLITE_FIRST_RUN_REFUSED` return at the top of
   `classify_sqlite_estate`); `aria-mcp` does not reach it for an
   absent, zero-length or non-file path. Swift's refusal of frozen with HTTP or
   `--in-memory` (`AriaMCPMain+Run.swift:34-39`) comes before the catalog open. Rust does the same in `main`: it refuses
   frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT` before the
   catalog open (`main.rs:77-84`, helper `frozen_in_memory_or_http_refusal`),
   including with an unknown `--db` name. AriaMcpKit keeps its own frozen HTTP
   guard after the catalog open (the frozen guard at the top of `runtime/run_mounted_with.rs`
   `run_mounted_with`). It is
   kept per S-58, and `aria-mcp` never reaches it for a frozen HTTP serve. A
   frozen stdio serve reaches the catalog open in both ports, and that open
   writes nothing. Attaching a transient `<dir>/<name>` record writes
   nothing. An
   `--in-memory` estate never exists before the open, so frozen together
   with `--in-memory` is refused. On
   SQLite, an estate whose format stamp is not current is refused before
   `Estate.create`, `kit.open` and any schema initialization or write, live or
   frozen (R-287 item 3, S-125, S-147): an existing non-empty file whose stamp
   is older, newer, or absent on an initialized estate is refused, exit 1,
   before anything is written, and the file is unchanged: the main file and its
   `-wal` stay byte-identical (the `-shm` is not compared). The refusal text is per port
   (S-189; S-147 item 2 does not bind these opens, because every caller treats
   any open error as fatal). Swift decides an older, below-floor or newer
   stamp with GeniusLocusKit's `admitStamp` through `AriaMCPMain.admitEstateStamp`
   (GENIUSLOCUSKIT_SPEC, the entry gate), which throws `EstateFormatError`. An older
   stamp (`migrationRequired`, cause `formatStamp`) prints the whole line
   `aria-mcp: cannot open SQLite estate at "<path>": estate format <f> requires
   migration to <c>; run mootx01 upgrade with the estate stopped`
   (`AriaMCPMain.MigrationRequiredRefusal`); a below-floor or newer stamp prints
   `ARIA_MCP fatal: <EstateFormatError description>`
   (`AriaMCPMain+ResolveSQLiteStorage.swift`). A missing stamp on an
   initialized estate prints the whole line `aria-mcp: cannot open SQLite
   estate at "<path>": estate is initialized but carries no format stamp; run
   mootx01 upgrade with the estate stopped`, with no prefix (`:196-200`), in
   both ports; its reason text is GLK rust/schema-migrations
   `MigrationChainError::MigrationRequired`. For an older or newer stamp Rust
   prints `aria-mcp: cannot open SQLite estate at "<path>":
   <MigrationChainError message>`, a `String` carrying the typed check's
   Display (§6 item 3). For an older or newer stamp the wording differs by
   port and that is not a divergence. Whether the file is an existing estate is decided before
   any connection: `checkedSQLiteStorage` creates a missing parent directory
   and classifies the path with GeniusLocusKit's
   `EstateDatabaseClassifier.sqliteFile(at:)` (S-195), which gives an absent
   or zero-length file a `NewEstateDatabase` token and an existing file none,
   and refuses a path that is a directory, a symbolic link or another
   non-regular entry; that refusal is `SQLitePathError`, reported as
   `ARIA_MCP fatal: cannot open SQLite at '<path>': <error>`, exit 1, and is
   not a format refusal. A symbolic link at the database path never reaches
   it: the encryption posture resolve, which runs first, refuses an estate
   file that is a link. The stamp read needs a SQLite
   connection, so `checkedSQLiteStorage` then builds the `SQLiteStorage` and
   reads the stamp through it (`AriaMCPMain+CheckedSQLiteStorage.swift:31-61`, the `classifyExistingSQLite` call at `:39`). That
   connection is the one open that precedes the check, and the byte-identical
   requirement covers it. SQLite may checkpoint a retained `-wal` on the last
   connection close even after a refusal; that is PersistenceKit and SQLite
   connection behaviour, not a conversion (S-125 item 3), so no test holds a
   retained-WAL estate to byte identity. For an absent or zero-length file the same construction creates
   the new estate and no check runs. An existing SQLite file with no
   PersistenceKit schema ledger is refused as not an estate
   (`CreationRefusal.notAnEstate`), unless it holds the `_storagekit_audit`
   table: that file is a pre-ledger estate (S-714), refused, live and
   frozen, exit 1, with the line `aria-mcp: cannot open SQLite estate at
   "<path>": the estate predates the PersistenceKit schema ledger; run
   mootx01 upgrade with the estate stopped`. The table is read from the
   catalog (`sqlite_master`) through the admitted connection, never from
   the page geometry, and the file's bytes stay untouched. Both ports print the
   line with no `ARIA_MCP fatal:` prefix; Rust chooses it in
   `admit_existing_sqlite_estate`, after `audit_table_exists`, from
   `PRE_LEDGER_REASON` (§6 item 3).
   A frozen serve gets the same check and never
   takes a format step or the manifest refresh (§6 item 4). After the catalog open, the
   Swift open of an existing estate performs no format conversion, frozen or
   live (R-287 item 2); §6 item 3 states the non-frozen Swift catalog open's
   flat-layout adoption, a layout move that precedes this check and that the
   frozen catalog open never runs, and the Rust SQLite divergence (§6 item 3). A PostgreSQL record has no early stamp check in Swift.
   It is classified before `Estate.create` (§6 item 4): a database that is not
   an estate, or holds a ledger but no stamp, is refused there, before
   `Estate.create`, but a stamped one is checked by `prepare` only after
   `Estate.create` and `kit.open` have run,
   so an older PostgreSQL estate can be written before it is refused (S-163). The Rust PostgreSQL open writes before it refuses too, for an older stamp
   and for a newer one (§6 item 3; chain refusals at GeniusLocusKit `rust/schema-migrations/src/migration_chain_ext_for_coordinator.rs:17-18` and `:54-59`, after the store, the admission and the encoder provisioning, the `provision_default_encoder_if_absent` call in `estate_registry/open_postgres_estate.rs` `open_postgres_estate`).
   A PostgreSQL record is refused
   under frozen (ruling R-9): opening a PostgreSQL estate writes its schema
   on the first pool connection, stamps manifest defaults and runs the recall
   migrations before it serves, so no frozen PostgreSQL open can meet item 3.
   Swift refuses it before the PostgreSQL storage is built, so no connection
   is attempted (`AriaMCPMain+Run.swift:139-142`), and exits 1 with
   `ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never
   writes, and this open writes the estate's schema, manifest defaults and
   recall migrations before it serves` (one line). That refusal runs after
   the catalog open, which under frozen writes nothing. Rust refuses it in
   AriaMcpKit, before the store is built, with the same line
   (BUG-3, closed).
   A frozen open observes an existing file's posture the same way a live open
   does (§6 item 2; S-207): no caller supplies one.
2. It is served over stdio only. Frozen together with `MOOTX01_HTTP_PORT` is
   refused at startup, before the catalog open, because the resident HTTP
   daemon runs background workers.
3. It writes nothing at open, the catalog open included (item 1): no catalog
   file, no configuration directory, no flat-layout adoption, no directory or
   file create, no key or key backup mint, no estate create
   or re-stamp, no migration, no manifest refresh, no default encoder
   provisioning, no charter seeding. No format step runs (§6 item 4). The format check that item 1 requires is
   a read, so a frozen SQLite serve runs the same check as a live one, before
   `Estate.create` and `kit.open` and before any estate write; the storage
   connection the check reads through is the only open that precedes it.
4. The dispatcher refuses every mutating tool (ARIA_MCP_SPEC.md; the posture
   is read by AriaMcpKit's `EstatePosture`).

## 8. Transport selection and telemetry

1. `MOOTX01_HTTP_PORT` non-empty: serve the resident loopback HTTP transport
   on `127.0.0.1:<port>`, with the autonomic governor (ARIA_MCP_SPEC.md §6.2).
   AriaMcpKit's one port parse reads the value in both ports: ASCII digits
   only, at most 65535, leading zeros allowed. Any other value (a sign,
   whitespace, a letter, a number above 65535) is a startup failure, and the
   program prints `ARIA_MCP fatal: MOOTX01_HTTP_PORT='<value>' is not a valid
   TCP port (0–65535).` and exits 1, with the same bytes in both ports.
   The server refuses it before opening the catalog and creates nothing.
   Status: the parse (Swift `AriaResident.parseHTTPPort(banner:raw:)`, Rust
   `aria_mcp::runtime::parse_http_port`) is in AriaMcpKit's change, not yet
   on develop; `aria-mcp` still parses with `UInt16` / `u16`, which also
   accepts a leading `+`, and Rust `aria-mcp` prints its own line. A bind
   failure is a startup failure. This program supplies no authenticator in
   either port, so it serves only the plain loopback lane: any local process
   that can reach the port can call every tool the estate posture allows
   (ARIA_MCP_SPEC.md §6.2, the plain-lane boundary). The port is never exposed
   beyond loopback.
2. `MOOTX01_HTTP_PORT` empty or unset: serve newline-delimited JSON-RPC over
   stdin and stdout (ARIA_MCP_SPEC.md §6.3). The process exits when stdin
   closes. stdio runs no governor and starts no background matrix rebuild: in
   both ports only the resident HTTP host starts the derived-accelerator
   rebuild (ARIA_MCP_SPEC.md §11.7, Accelerator refresh).
3. Both transports drive the same dispatcher; the tool surface is identical.
4. **Telemetry.** The durable stats store is wired only for a REGISTERED
   estate served over HTTP. A transient estate, which includes every
   `--in-memory` estate, gets no store, so a scratch or benchmark estate never
   appears on the operator's dashboard. stdio wires no store.
5. The remaining resident settings (body cap, governor tick, monitoring poll,
   vault path and poll, stats store location) are read by AriaMcpKit, not by
   this program. INTERFACE §3 names them.

## 9. stdout and stderr

1. stdout carries JSON-RPC frames only. The one exception is the usage line
   that `--help` prints, after which the process exits without serving.
2. Every diagnostic, startup line and fatal message goes to stderr.

## 10. Exit codes

| Code | When |
|---|---|
| 0 | `--help`; stdio after stdin closes; HTTP after the transport stops |
| 1 | a refused command line, and every startup failure: catalog open or `--db` resolution, encryption posture, backend open, a database path or class the format classification refuses (§6 item 4), estate open, a format-stamp refusal (§7 item 1), the format step or recall wiring, a frozen refusal, an invalid `MOOTX01_HTTP_PORT`, an HTTP bind failure |

A startup failure writes one line naming the cause to stderr before it exits.
No startup failure ends in a crash or a panic exit code.

## 11. Invariants

| ID | Invariant | Pinned by (Swift) | Pinned by (Rust) |
|---|---|---|---|
| S-1 | The command line accepts exactly `--db <value>`, `--in-memory`, `--help`/`-h`, composing freely | `ArgumentsTests`: `noArgumentsSelectsTheActiveEstate`, `dbTakesARegisteredName`, `dbTakesADirectoryAndName`, `inMemoryComposesWithDB`, `helpIsAcceptedInBothSpellings`, `inMemoryComposesWithDBInEitherOrder`, `BinaryCommandLineTests.helpPrintsTheUsageLineOnStdoutAndOpensNothing` | `parse_arguments.rs` `mod tests`: `no_arguments_selects_the_active_estate`, `db_takes_a_registered_name`, `db_takes_a_directory_and_name`, `in_memory_composes_with_db`, `help_is_accepted_in_both_spellings`, `in_memory_composes_with_db_in_either_order`; `command_line::help_prints_the_usage_line_on_stdout_and_opens_nothing` |
| S-2 | The four refused shapes are refused | `dbWithoutAValueIsRefused`, `dbFollowedByAFlagIsRefused`, `repeatedDBIsRefused`, `anUnknownArgumentIsRefused`, `helpDoesNotShortCircuitAnUnknownArgument`, `repeatedDBIsCheckedBeforeTheMissingValue` | `db_without_a_value_is_refused`, `db_followed_by_a_flag_is_refused`, `repeated_db_is_refused`, `an_unknown_argument_is_refused`, `help_does_not_short_circuit_an_unknown_argument`, `repeated_db_is_checked_before_the_missing_value` |
| S-3 | A refused command line exits 1 in both ports | `usageExitCodeIsOne`, `BinaryCommandLineTests.refusedCommandLineExitsOneFromTheBinary` | `command_line::refused_command_line_exits_one_from_the_binary` |
| S-4 | No environment value or wire argument names an estate | none | none |
| S-5 | `--in-memory` is always transient whatever the record kind | `EstateSelectionTests.inMemoryAlwaysTransientWhateverTheRecordKind` | `estate_selection_tests::in_memory_always_transient_whatever_the_record_kind` |
| S-6 | A registered record without `--in-memory` opens registered; a transient record always opens transient | `registeredRecordWithoutInMemoryIsRegistered`, `transientRecordIsAlwaysTransient` | `registered_record_without_in_memory_is_registered`, `transient_record_is_always_transient` |
| S-7 | Charters seed into a registered estate only | `CharterSeedingTests.registeredOpeningSeedsSevenCharterDrawers`, `transientOpeningSeedsNoCharterDrawers` | none in this lane (AriaMcpKit pins the gate in `packages/kits/AriaMcpKit/rust/tests/transient_charter_gate_tests.rs`) |
| S-8 | A frozen open seeds no charters | `frozenRegisteredOpeningSeedsNoCharterDrawers` | none in this lane |
| S-9 | Encryption fails closed; no plaintext open of an encrypted estate | none in this lane (GeniusLocusKit `EstateOpenPosture`) | none in this lane |
| S-10 | A PostgreSQL connection string is never logged in full; errors redact it and its password, percent-encoded or decoded | `CharterSeedingTests`: `seedingWarningRedactsTheConnectionString`, `seedingWarningWithoutASecretIsUnchanged`, `seedingWarningRedactsEveryOccurrence`, `seedingFailureWarningRedactsThePassword`, `successfulSeedingEmitsNoWarning` (the seeding warning, and the warning line `seedChartersIfRegistered` emits on a real seeding failure; the host-only startup line and the `run()` call site's `redactedSecret:` argument are not pinned). The redaction itself, the password percent-encoded and decoded, is PersistenceKit's `redactPostgresSecrets`, pinned there by the shared vectors `redact_postgres_secrets_vectors.json` in both ports | none in this lane (PersistenceKit `redact_postgres_secrets_shared_vectors`) |
| S-11 | Frozen requires an existing, current-format estate (never `--in-memory`, never a PostgreSQL record), writes nothing at open, the catalog open included (the estate's main file, `-wal` and any rollback journal stay byte for byte; the `-shm` index is excluded, as any reader updates it; "unchanged" is PERSISTENCEKIT_SPEC's, S-228 Q1: an empty `-wal` may appear only on a WAL-mode estate that had no sidecars, and a rollback-journal estate keeps its journal mode, header bytes 18-19 unchanged, and gains no `-wal`), changes no file mode or protection class (no `0600` change, no Data Protection class, no read-only refusal: PersistenceKit's frozen activation, Swift `activateFrozen` / Rust `activate_frozen`, skips them in both ports; Status: that activation and its PERSISTENCEKIT_SPEC B-35 text are in PersistenceKit's change, not yet on develop), and is stdio-only (§7) | the format-stamp refusal: `EstateFormatStampCheckTests` (suite "aria-mcp estate format stamp check"): `olderStampIsRefusedAndTheFilesAreUnchanged`, `newerStampIsRefusedAndTheFilesAreUnchanged`, `unstampedInitializedEstateIsRefusedAsMigrationRequired`, `currentStampComposesAndReturnsAHandle`, `absentDatabaseFileIsNotCheckedAndIsCreated`, `zeroLengthDatabaseFileIsNotCheckedAsAnEstate` (both also assert the `NewEstateDatabase` token `sqliteFile(at:)` gives the same path), `absentParentDirectoryIsCreatedBeforeMintingToken`, `directoryAtDatabasePathThrowsSQLitePathError`, `currentStampedEstateHasNoNewDatabaseToken`, and through the built binary with `--db <dir>/<name>`, `binaryRefusesAnOlderStampWithExitOneAndWritesNothing`, and `CheckedSQLiteStorageRefusalTests.binaryRefusesAPreLedgerEstateWithItsLineAndWritesNothing` (a pre-ledger estate, S-714: exit 1, the exact pre-ledger line, main file and `-wal` unchanged); the frozen absent and zero-length refusal (`frozen mode requires an existing estate.`) is pinned by `binaryStartupFrozenNewSQLiteIsRefusedWithoutWrites(zeroLength:)`, and a fresh absent or zero-length estate is created and stamped current by `binaryStartupCreatesFreshSQLiteAtEOF(zeroLength:)`; no test pins the PostgreSQL order (no PostgreSQL run in this lane). The PostgreSQL refusal: `FrozenPostgreSQLTests` (`frozenPostgreSQLRecordIsRefusedWithTheExactText`, `otherCombinationsAreNotRefused`); the `--in-memory` and HTTP refusal: `FrozenInMemoryRefusalTests` (suite "aria-mcp frozen in-memory and HTTP refusal"): `frozenInMemoryIsRefusedWithTheExactLine`, `liveInMemoryIsNotRefused`, `frozenWithHTTPPortIsRefused`, `frozenWithEmptyHTTPPortIsNotRefused`, `liveWithHTTPPortIsNotRefused`, `frozenInMemoryExitsBeforeCatalogWrites`, `frozenInMemoryRefusalPrecedesUnknownDb`, `frozenWithHTTPPortExitsBeforeCatalogWrites`; the first five exercise `AriaMCPMain.frozenInMemoryOrHTTPRefusal` in process, and the last three run the binary; the frozen catalog open, through the built binary: `FrozenCatalogOpenTests` (suite "aria-mcp frozen catalog open"): `frozenWithNoCatalogRefusesAndWritesNothing` (no catalog: exit 1, the existing-estate refusal, scratch left empty), `frozenTransientDbSelectsTheExistingEstate` (frozen `--db <dir>/<name>` of an existing transient estate serves and writes no catalog), `frozenFlatLayoutStaysInPlace` (a flat `estate.sqlite` is not adopted), `frozenDirectoryAtDatabasePathIsRefusedBeforePosture` (a directory at the database path is refused before the posture resolve, nothing written; live, `checkedSQLiteStorage` refuses it with `cannot open SQLite at '<path>'`), `frozenWithPresentCatalogWritesNothing` (a frozen open with a catalog present writes nothing), and in process `holdsEstateCountsOnlyRegularFiles` (the existence predicate on directories, links, zero-length and absent paths); other frozen checks have no pin in this lane | `frozen_in_memory_or_http_refusal.rs` `mod frozen_in_memory_tests`: `frozen_in_memory_is_refused_with_the_exact_line`, `live_in_memory_is_not_refused`, `frozen_with_http_port_is_refused`, `frozen_with_empty_http_port_is_not_refused`, `live_with_http_port_is_not_refused`; `tests/integration/frozen_in_memory_refusal.rs`: `frozen_in_memory_exits_before_catalog_writes`, `frozen_in_memory_refusal_precedes_unknown_db`, `frozen_with_http_port_exits_before_catalog_writes` (exit 1, exact stderr line, no catalog writes); the frozen catalog open and the missing-estate refusal: `tests/integration/frozen_catalog_open.rs`, through the built binary: `frozen_with_no_catalog_refuses_and_leaves_nothing` (exit 1, the bare `frozen SQLite open requires an existing estate` line, no catalog, `databases/`, `db.key` or `.mootx01-key-backup`), `frozen_transient_db_selects_the_existing_estate`, `frozen_with_present_catalog_writes_nothing`, `frozen_with_directory_at_estate_path_refuses_and_writes_nothing` (a directory at the registered default record's database path: exit 1, the bare refusal line, no `db.key` or `.mootx01-key-backup`, the scratch tree and catalog bytes unchanged); `frozen_missing_estate_refusal.rs` `mod frozen_missing_estate_tests`: `frozen_with_absent_estate_is_refused`, `frozen_with_zero_length_estate_is_refused`, `frozen_with_non_empty_estate_is_not_refused`, `live_with_absent_estate_is_not_refused`; other frozen checks have no pin in this lane; the Rust format-stamp refusal is not pinned in this lane, and AriaMcpKit pins it in `packages/kits/AriaMcpKit/rust/tests/estate_mount_format_stamp_tests.rs` (the serve open and mount refusals, the frozen zero-length refusal, and the encrypted and posture cases), and the not-an-estate refusal of a no-ledger file, rollback-journal and WAL, with its main file and `-wal` bytes unchanged, in `packages/kits/AriaMcpKit/rust/tests/integration/refused_non_estate_keeps_bytes_tests.rs` (`refused_non_estate_keeps_bytes`) |
| S-18 | The stdio server lists `moot_file_memory` and `moot_memory_search` and exits 0 when stdin closes | `BinaryCommandLineTests.stdioToolsListNamesFileMemoryAndMemorySearchAndExitsOnStdinClose` | `stdio_tools_list::stdio_tools_list_names_file_memory_and_memory_search_and_exits_on_stdin_close` |
| S-12 | The stats store is wired only for a registered estate over HTTP | none | none |
| S-13 | stdout carries JSON-RPC frames only, except the help usage line | `BinaryCommandLineTests.helpPrintsTheUsageLineOnStdoutAndOpensNothing`; `FrozenInMemoryRefusalTests` binary refusal tests assert empty stdout | `command_line::help_prints_the_usage_line_on_stdout_and_opens_nothing`; `frozen_in_memory_refusal` binary refusal tests assert empty stdout |
| S-14 | Every startup failure exits 1 with a stderr line | `BinaryCommandLineTests.liveUnknownDbIsRefusedWithExitOne`, `invalidHTTPPortIsAStartupFailure` | `command_line::live_unknown_db_is_refused_with_exit_one`, `command_line::invalid_http_port_is_a_startup_failure` |
| S-16 | An encryption-pending SQLite estate gets exactly one stderr line, `ARIA_MCP warning: ` and GeniusLocusKit's notice, byte-identical in both ports; an estate not pending gets none; the open goes ahead either way (§6.2, R-32) | `EncryptionPendingNoticeTests`: `pendingEstateEmitsTheLibraryNotice`, `estateNotPendingEmitsNothing`, `failedProbeEmitsOneWarningAndDoesNotThrow` (through the `warn` sink of `reportEncryptionPending`; the `run()` call site is not pinned) | `report_encryption_pending.rs` `mod encryption_pending_tests`: `pending_estate_emits_the_library_notice`, `estate_not_pending_emits_nothing` (through the sink of `report_encryption_pending`; the `main` call site is not pinned) |
| S-15 | Reopening a PostgreSQL estate with a new minted `estateID` reaches the same estate: a memory filed on the first open is found on the second, and both report the same manifest `estate_uuid` (live: runs only when `POSTGRES_TEST_URL` is set; with the URL unset or empty it fails when `POSTGRES_TEST_REQUIRED` is exactly `1` and is a recorded skip otherwise, never a silent pass) | `PostgreSQLEstateReopenTests.reopenWithNewEstateIDFindsFiledMemory` | none in this lane (AriaMcpKit reads the manifest on every PostgreSQL open) |
| S-17 | Only a registered SQLite open with `NewPlaintextDeclared` gets the §6.2 plaintext-creation stderr line, with the estate's manifest path, byte-identical in both ports; other postures and transient opens get none of this line. A new declared-plaintext estate gets no encryption-pending notice | `PlaintextCreationNoticeTests`: `newPlaintextDeclaredEmitsTheExactSwiftNotice`, `otherPosturesEmitNoPlaintextCreationNotice` (through the `warn` sink of `reportPlaintextCreation`); `BinaryCommandLineTests.transientOpeningPrintsNoPlaintextCreationLine` pins the transient half of the call-site gate through the binary; the registered half is unpinned | `report_plaintext_creation.rs` `mod plaintext_creation_tests`: `new_plaintext_declared_emits_the_exact_swift_notice`, `other_postures_emit_no_plaintext_creation_notice` (through the helper sinks); `command_line::transient_opening_prints_no_plaintext_creation_line` pins the transient half of the call-site gate through the binary; the registered half is unpinned |
| S-19 | A requested-posture refusal prints `aria-mcp: cannot open SQLite estate at "<path>": ` and GeniusLocusKit's `PostureMismatch` description, exits 1 and writes nothing; a transient encrypted declaration is refused before the directory exists (§6.2, ADR 0315) | `PostureMismatchRefusalTests` (six cases); `PostureMismatchSiteTests` (the registered row and `transientEncryptedDeclarationOnAbsentEstateIsRefusedWithoutWrites`) | none in this lane yet (the Rust transient encrypted refusal is AriaMcpKit's, not yet built) |

The `none` cells are coverage gaps, not exemptions. The contract holds
whether or not a test pins it.

## 12. Known defects

Each is a place where a port does not meet the contract above. The contract
stands; the code is what is wrong.

- **BUG-1 (closed in every port and host): frozen
  with `--in-memory`.** §7.1 requires that refusal. Rust `aria-mcp` resolves
  `EstatePosture` and calls `frozen_in_memory_or_http_refusal` after the
  posture resolve (`apps/aria-mcp-server/rust/src/main.rs:77-84`), before any
  catalog open, even with an unknown `--db` name. It prints
  `ARIA_MCP fatal: frozen mode requires an existing estate over stdio.` and
  exits 1. The five `frozen_in_memory_tests` and the three binary tests in
  `tests/integration/frozen_in_memory_refusal.rs` pin the condition, environment values,
  exact line, exit code, refusal order and empty scratch directory. The HTTP
  half is also closed in Rust `aria-mcp`: the same helper refuses frozen with a
  non-empty `MOOTX01_HTTP_PORT`, with the same line, before the catalog open.
  AriaMcpKit keeps its own frozen HTTP guard (the frozen guard at the top of
  `runtime/run_mounted_with.rs` `run_mounted_with`), which runs after the catalog open and before the transport
  and the governor start. `aria-mcp` does not reach it for this case, and it is
  kept per S-58. Swift `aria-mcp` refuses both
  (`AriaMCPMain+Run.swift:34-39`, helper `AriaMCPMain.frozenInMemoryOrHTTPRefusal` at `AriaMCPMain+FrozenInMemoryOrHTTPRefusal.swift:6-9`); `FrozenInMemoryRefusalTests` pins the condition, the exact line, the HTTP half, and, through three spawned binary runs, the exit and the refusal order. Swift `mootx01 serve` refuses both
  (`apps/mootx01/Sources/mootx01/Commands/ServeCommand.swift:92-95` frozen with
  `--in-memory`; `:201-205` frozen with HTTP). Rust `mootx01 serve` refuses both
  too (`apps/mootx01/rust/src/commands/serve.rs:298-300` frozen with
  `--in-memory`, before any catalog open; `:601-612` frozen with HTTP), since
  `serve-frozen-in-memory` (S-61). The serve hosts print their own `mootx01 serve
  fatal:` texts, not the `aria-mcp` line. The entry
  stays so the ID is not reused.
- **BUG-2 (closed): Rust frozen SQLite open wrote at open.** Closed in
  AriaMcpKit 5.47.0. §7.1 and §7.3 require the missing-file refusal before any
  write, and no manifest refresh. The frozen open creates no directory
  (`packages/kits/AriaMcpKit/rust/src/server/server_config_impl.rs` `ServerConfig::for_estate`, through
  `sqlite_estate_path`, whose `create_dir_all` is under `if !frozen`), so the
  frozen first-run refusal (file absent or zero-length), the
  `FROZEN_SQLITE_FIRST_RUN_REFUSED` return at the top of `estate_registry/classify_sqlite_estate.rs`
  `classify_sqlite_estate`, leaves no estate directory behind. Rust `aria-mcp` refuses an absent,
  zero-length or non-file path earlier, in `main`, before the posture resolve (BUG-7), so
  it does not reach that kit refusal for this case. The manifest refresh is skipped under
  frozen (the `if frozen` return in `server/refresh_sqlite_manifest.rs` `refresh_sqlite_manifest`). Swift checks the file before anything is created
  (`AriaMCPMain+Run.swift:163-166`, `holdsEstate`), and an existing estate's open
  runs no `EstateManifestRefresh.refreshCurrent` (R-287 item 2); the refresh
  runs only when a new SQLite estate is created (§6 item 4).
- **BUG-3 (closed): frozen PostgreSQL open.** §7.1 refuses a frozen
  PostgreSQL open (R-9), because §7.3 forbids the writes that open makes.
  Both ports now refuse it before the store is built, so no connection is
  attempted. Swift: `run()` at `AriaMCPMain+Run.swift:139-142`, through
  `frozenPostgreSQLRefusal(frozen:backend:)` (`AriaMCPMain+FrozenPostgreSQLRefusal.swift:11-14`).
  Rust: AriaMcpKit's `EstateRegistry::new_postgres_with`, through
  `open_postgres_estate`, whose frozen guard is in
  `packages/kits/AriaMcpKit/rust/src/estate_registry/open_postgres_estate.rs`; the same
  guard sits in `open_additional_postgres`, which `register_postgres`
  calls. Both return
  `FROZEN_POSTGRES_OPEN_REFUSED` (in `estate_registry/frozen_open_refusals.rs`). The Rust half is AriaMcpKit's
  code, not this lane's. Both ports print the same line and exit 1:
  `ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never
  writes, and this open writes the estate's schema, manifest defaults and
  recall migrations before it serves`. Rust prints its banner
  (the starting line of `runtime/run_mounted_with.rs` `run_mounted_with`) and `aria-mcp: opening PostgreSQL estate at <host>`
  (the opening line of `server/server_config_impl.rs` `ServerConfig::for_estate`) first. The entry stays so the ID is not reused.
- **BUG-4: Rust wires the stats store for transient estates other than
  transient SQLite.** §8.4. `packages/kits/AriaMcpKit/rust/src/runtime/run_mounted_with.rs` `run_mounted_with`
  sets `is_transient` only for `RuntimeEstate::Sqlite` with a transient
  record, and its `stats_store_path` call wires the store for everything else in HTTP mode. So an
  `--in-memory` estate, and a transient PostgreSQL record, get the
  operator's stats store. Swift keys on `registered`
  (`AriaMCPMain+ListenHTTP.swift:12`).
- **BUG-5 (closed): Rust panics on a PostgreSQL open failure.** §10 requires exit 1
  with a stderr line. Closed on the current AriaMcpKit source, for an ordinary
  PostgreSQL-open failure: it returns `Err(String)` and exits 1, and no
  `.expect` sits on that path. The doc comment of `new_postgres` in
  `packages/kits/AriaMcpKit/rust/src/estate_registry/estate_registry_postgres.rs` documents those
  `Err(String)` returns, and the `.expect` calls are in-memory constructors
  (`new_inmemory_with`, `new_inmemory_bare`; `register_inmemory_with`). A failed PostgreSQL open
  (for example `open_with_federation` in `open_postgres_estate`) returns its error through
  `open_postgres_estate`, `new_postgres_with` and
  `ServerConfig::for_estate`
  (`packages/kits/AriaMcpKit/rust/src/server/server_config_impl.rs`, the `map_err` after
  `new_postgres_with`), and the `Err` arm in
  `packages/kits/AriaMcpKit/rust/src/runtime/run_mounted_with.rs` `run_mounted_with` prints it and exits 1.
  This does not say the Rust code has no panic anywhere: coordinator
  `lock().unwrap()` calls (for example in `open_postgres` and `open_sqlite`)
  would panic on a poisoned mutex, not on an open
  failure. The `open_postgres` calls run on the mutex `open_postgres` creates,
  which no earlier panic can have poisoned; the open's own locking in
  `open_postgres_estate` goes through `lock_coordinator` (in `estate_registry/lock_coordinator.rs`), which
  returns an error on a poisoned lock. Swift exits 1 with
  `ARIA_MCP fatal: <redacted error>` when the format classification read
  fails, an unreachable server included (`AriaMCPMain+Run.swift:151-156`), and
  with `ARIA_MCP fatal: failed to open estate: …` when the open after it
  fails (`AriaMCPMain+Run.swift:240-243`).
- **BUG-6 (closed): missing plaintext-creation notice in Rust `aria-mcp`.**
  The SQLite arm calls `report_plaintext_creation` only when `registered`,
  with `record.manifest_path()`, before `report_encryption_pending`
  (`apps/aria-mcp-server/rust/src/main.rs:160-165`). The pure helper
  (`report_plaintext_creation.rs:6-19`) passes the exact §6.2 line to its stderr sink only for
  `EstateOpenPostureKind::NewPlaintextDeclared`. It names the estate's
  `estate.json`, matching Swift's `estate.manifestURL.path`. Swift calls
  `reportPlaintextCreation(_:manifestPath:warn:)` in the registered-only
  `else` (`AriaMCPMain+Run.swift:176-182`, call `:181`; helper `AriaMCPMain+ReportPlaintextCreation.swift:8-15`), before
  `reportEncryptionPending` (`:185-187`). Both ports write the same bytes followed
  by a newline (AriaMcpKit `StderrLogger.swift:18-23`). Transient opens skip the
  creation helper, and other postures emit none of this line. S-17 names the
  two Swift sink tests and their Rust twins; binary tests in both ports pin
  the transient half of the call-site gate, while the registered half is unpinned.
  The entry stays so the ID is not reused.
- **BUG-7 (closed): the frozen catalog open wrote before the frozen refusal,
  both ports.** §7.3 requires a frozen serve to write nothing at open. Both
  ports opened the catalog through `EstateCatalog.open()` /
  `open(selecting:)` (Rust `open` / `open_selecting`) before the frozen
  refusal of an absent or zero-length estate, and that open created a missing
  catalog file and configuration directory and, in Swift, could run the
  `FlatLayoutMigration` flat-layout adoption. The Rust `main` also resolved
  the encryption posture before its frozen refusal, which for a registered
  estate with no file created the estate directory and minted its key and
  the install key backup. Closed in both ports:
  - A frozen serve opens the catalog through GeniusLocusKit's read-only frozen
    entries (S-215). Swift `EstateCatalog.openFrozen(selecting:)` /
    `openFrozen()` (`AriaMCPMain+Run.swift:65`; GeniusLocusKit
    `packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/EstateCatalog+open.swift:73-78`
    and `:86-88`); Rust `EstateCatalog::open_frozen_selecting` /
    `open_frozen` (`apps/aria-mcp-server/rust/src/main.rs:96-97`;
    `packages/kits/GeniusLocusKit/rust/src/estate_catalog/open.rs:46-52` and
    `:60-62`). They load a present catalog file, return the default catalog
    in memory when there is none, and never write: no catalog file, no
    configuration directory, no flat-layout adoption.
  - Rust `main` refuses a frozen SQLite record whose estate path is not a
    regular file of at least one byte (absent, zero-length, or a directory)
    before `EstateOpenPosture::resolve_with_key_origin`
    (`frozen_missing_estate_refusal`, call `main.rs:136-139`, function
    `frozen_missing_estate_refusal.rs:28-36`; the posture's directory create and key mint are GeniusLocusKit
    `estate_open_posture/resolve_file.rs:135-138`). It prints AriaMcpKit's
    `FROZEN_SQLITE_FIRST_RUN_REFUSED` line bare and exits 1 (§7 item 1).
  - Both ports' existence checks refuse a directory or another non-file at the
    database path, which the posture probe reads as a new estate: Swift
    `holdsEstate(at:)` by `stat`'s file type, Rust by `metadata.is_file()`.
  The pins are the S-11 frozen catalog-open tests: Swift
  `FrozenCatalogOpenTests` (with `frozenDirectoryAtDatabasePathIsRefusedBeforePosture`
  and `holdsEstateCountsOnlyRegularFiles`), Rust `tests/integration/frozen_catalog_open.rs`
  (with `frozen_with_directory_at_estate_path_refuses_and_writes_nothing`) and
  `frozen_missing_estate_refusal.rs` `mod frozen_missing_estate_tests`.
  The non-frozen open is unchanged and outside this defect: `open()` creates
  a missing catalog file (`EstateCatalog+open.swift:27-42`, `create()` at
  `:32`; `estate_catalog/open.rs:16-22`, `create()` at `:20`) and its save
  creates the configuration directory (`EstateCatalog+CatalogFile.swift:48`,
  `createDirectory` at `:65`; `estate_catalog/save.rs:22`, `create_dir_all`
  at `:47`). In Swift it also runs the flat-layout adoption
  (`EstateCatalog+open.swift:34-40`), compiled in because `aria-mcp` selects the
  GeniusLocusKit trait `MigrationFloor1_0` (`apps/aria-mcp-server/Package.swift:45`),
  which enables `MigrationFlatLayoutToCatalog`
  (`packages/kits/GeniusLocusKit/Package.swift:158`, the `MigrationFloor1_0`
  trait's `enabledTraits`; the trait is declared at `:137-140`), until
  GeniusLocusKit moves the adoption off `open()`. §6 item 3 records that
  adoption as the live open's exception. The entry stays so the ID is not
  reused.
- **BUG K-746 (closed): a refused open of a rollback-journal file switched it to WAL.**
  §7 item 1 requires a refused file to stay unchanged. On the serve opens,
  live and frozen, both ports check an
  existing file through an admitted storage that makes no journal-mode change
  and does not checkpoint on close: Swift `checkedSQLiteStorage` through
  `SQLiteStorage.admit(configuration:)` (`AriaMCPMain+CheckedSQLiteStorage.swift:105-132`,
  admission `:108`), Rust AriaMcpKit `admit_existing_sqlite_estate` on
  `SqliteStorage::admit` (`admit_existing_sqlite_estate` in
  `admit_existing_sqlite_estate/admit_existing_sqlite_estate_fn.rs`). The Rust
  offline maintenance open (`mootx01 upgrade`) runs no admission
  (the `offline_upgrade` condition on the `admit_existing_sqlite_estate` call in
  `estate_registry/classify_sqlite_estate.rs` `classify_sqlite_estate`). Swift
  `CheckedSQLiteStorageRefusalTests.refusedNonEstateKeepsBytes` and AriaMcpKit's
  `refused_non_estate_keeps_bytes` pin a refused rollback-journal file's bytes.
  The entry stays so the ID is not reused.

Owners. BUG-1 is closed in every port and host: `aria-mcp` (both ports, both
`--in-memory` and HTTP) and `mootx01 serve` (both ports, S-61).
BUG-6 is closed in this lane's Rust `main.rs`. BUG-4 sits
in AriaMcpKit code that `mootx01 serve` also runs, so its fix belongs to that kit's owner. BUG-2, BUG-3
and BUG-5 are closed in that code. BUG-7 is closed in both ports of
`aria-mcp`: GeniusLocusKit supplies the read-only frozen catalog entries
(S-215), and this lane's entry points call them under frozen; the Rust
missing-estate refusal before the posture resolve is this lane's `main.rs`.
K-746 is closed in both ports; its Rust half is AriaMcpKit's.
Moving the flat-layout adoption off the non-frozen `open()` (§6 item 3) is
the GeniusLocusKit owner's work.

## 13. Rulings needed

Open contract questions. Each port's behaviour is in INTERFACE §6. None is
filed as a defect, because no contract decides it yet.

- **R-1: server identity on the wire.** Swift reports `serverInfo`
  `{name: "ARIA_MCP", version: "0.1.0"}` and stamps filed rows with server
  identity `aria-mcp-server` (`AriaMCPMain+Run.swift:308`, `:311`). Rust passes
  the banner `"mootx01"` to `aria_mcp::runtime::run` (`main.rs:175`), which
  sets both `server_name` and `server_identity` from it
  (`runtime/run_mounted_with.rs` `run_mounted_with`), so Rust reports `{name: "mootx01", version:
  "0.1.0"}` (`server/server_config_impl.rs` `ServerConfig::for_estate` holds the default `ARIA_MCP_Rust` that the banner replaces) and stamps `mootx01`. Needed: one name and one
  identity, or a stated reason for two.
- **R-2: usage-error text.** Exit code and content agree; the text does not
  (INTERFACE §2.3). Needed: whether a supervisor may parse it, which would
  make it byte-identical contract.
- **R-3: default encoder provisioning on an existing estate, both backends.**
  Swift calls `provisionDefaultEncoderIfAbsent` on every non-frozen open,
  SQLite and PostgreSQL alike (`AriaMCPMain+OpenEstate.swift:41`), so an existing
  estate that names no embedding provider gets the span encoder. Rust splits
  by backend. PostgreSQL arm: it provisions on every open
  (`packages/kits/AriaMcpKit/rust/src/estate_registry/open_postgres_estate.rs` `open_postgres_estate`,
  the `provision_default_encoder_if_absent` call; the
  comment above that call says the default runs on every open, not only a new
  database's, and leaves alone an estate that already names a provider), so it
  matches Swift. SQLite arm: it provisions only on a first run, when the file
  was absent or zero-length before the open (`open_sqlite_estate`, the
  `first_run` block), and
  leaves existing estates to `mootx01 upgrade`. The Rust comment above the
  `first_run` block
  states the serve rule as first-run only, which is Swift `mootx01 serve`'s
  `isFirstRun` rule (`ServeCommand.swift:276`) and makes Swift `aria-mcp` the
  outlier on SQLite. Needed: which rule the reference server follows on each backend,
  and whether the PostgreSQL every-open rule stands or needs a first-run
  signal of its own.
- **R-4: the Rust build's AriaMcpKit features.** The Rust `aria-mcp` builds
  AriaMcpKit with default features (`rust/Cargo.toml`), while the Rust
  `mootx01 serve` enables `native-classifier`, `native-recall-compression`
  and `arctic-selector` (`apps/mootx01/rust/Cargo.toml:242`). The Swift build
  has no equivalent switch. A recall measurement against Rust `aria-mcp`
  therefore does not measure the product's Rust serve. Needed: whether the
  reference server must match the product's feature set.
