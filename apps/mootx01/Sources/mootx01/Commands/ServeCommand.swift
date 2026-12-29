// ServeCommand.swift
// Over 150 lines on purpose: source-text tests (ServeFrozenGateTests, ServeInMemoryPostureTests, ServeInMemoryGateTests, ServePortHuntTests, ServeResidencyTests, EncryptionPendingNoticeTests, EstatePostureCallSiteTests, ServeFormatStampSourceTests) read run, resolveAtRestPosture, openSQLiteStorage, openAndWire, wire and resolveResidentPort in this file by path; they stay here.
//
// Start the ARIA MCP server over stdio. This is the default behaviour
// when `mootx01` is invoked with stdin as a pipe and no explicit
// subcommand — so existing client configs that use `"command": "mootx01"`
// continue to work without modification.
//
// The serve path is macOS-only: AriaMCP, GeniusLocusKit, and the SQLite
// backend all declare `.macOS(.v15)`. Linux builds include all other
// subcommands (install, uninstall, db, status, query) but omit serve.
// On Linux, MootMain.swift excludes ServeCommand from the subcommand
// list, so this file is only compiled on macOS.

#if os(macOS)
import Foundation
import Security
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import AriaResident
import FactExtractionKit
import FactExtractionKitProviders
import MootFactExtractorActivation
import Darwin


struct ServeCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "serve",
        abstract: "Start the ARIA MCP server (stdio, or resident HTTP when --http / MOOTX01_HTTP_PORT is set)."
    )

    /// MOOTX01_CLI_SPEC § 5.4 requires an existing estate for a frozen serve.
    /// Refuse before the catalog open because a frozen serve must write nothing
    /// (ARIA_MCP_SERVER_SPEC § 7.1 item 3).
    private static let frozenInMemoryRefusal = "mootx01 serve fatal: --in-memory cannot be combined with --frozen / MOOTX01_FROZEN=1 — a frozen serve requires an existing estate."

    @Option(name: .long, help: "Estate to serve: a registered name, or <dir>/<name> for a transient estate. Default: the active estate.")
    var db: String?

    /// Either a decimal port number (exact — fails if busy) or the literal
    /// string "auto" (hunts upward from the default port).
    /// Also readable from MOOTX01_HTTP_PORT (numeric only from the environment).
    @Option(name: .long, help: "Resident HTTP port on 127.0.0.1, or 'auto' to hunt from \(MootPaths.defaultResidentPort) upward (also MOOTX01_HTTP_PORT). When set, runs the resident daemon (HTTP + autonomic governor + telemetry) instead of stdio.")
    var http: String?

    @Flag(name: .long, help: "Serve the estate as a read-only snapshot (also MOOTX01_FROZEN=1): no background workers, no recall traces or reward marks, mutating tools refused. stdio only — refused with --http.")
    var frozen = false

    /// Benchmark harness posture: the estate is served from the InMemory
    /// backend and exists only for this process. An explicit flag, never an
    /// environment value; a durable estate never selects it.
    @Flag(name: .customLong("in-memory"), help: "Serve the estate from the in-memory backend: same protocol and algorithms, no filesystem, the estate lives and dies with this process. Accuracy sweeps only.")
    var inMemory = false

    /// Registered estates to serve beside the one this serve opens, by name. Repeatable.
    /// A `--mount` value is a registered name of the install catalog, never a
    /// `<dir>/<name>` selector. Resident (HTTP) only; each value is checked before any
    /// estate opens. The serve never writes the catalog: `db mount` records a mount for
    /// good, this flag mounts for this process only.
    @Option(name: .long, help: "Mount a registered estate beside the served one, by name. Repeatable. Resident only (--http / MOOTX01_HTTP_PORT), for this process only; `db mount` records one for good. Refused with --frozen.")
    var mount: [String] = []

    func run() async throws {
        let environment = Mootx01Environment.current
        let now = Date()

        if let flag = http, flag != "auto", UInt16(flag) == nil {
            Logging.stderr.log("Error: '--http' expects a port number or 'auto', got '\(flag)'.")
            throw ExitCode(64)
        }

        // Frozen posture: `--frozen` wins, else MOOTX01_FROZEN=1. Resolve it before
        // catalog access or port selection: a frozen serve refuses `--mount` first,
        // then `--in-memory`.
        let posture = EstatePosture.resolve(frozenFlag: frozen, environment: environment)
        if posture == .frozen, !mount.isEmpty {
            Logging.stderr.log(ServeMounts.frozenRefusal)
            throw ExitCode.failure
        }
        if posture == .frozen && inMemory {
            Logging.stderr.log(Self.frozenInMemoryRefusal)
            throw ExitCode.failure
        }

        let residentRequested = Self.requestsResidentTransport(flag: http, environment: environment)
        if !mount.isEmpty {
            guard residentRequested else {
                Logging.stderr.log(ServeMounts.stdioRefusal)
                throw ExitCode.failure
            }
            // Refusal 3 reads the install catalog whatever `--db` selects, so it is read here,
            // before the selected catalog: an unregistered name is named before a `--db` error.
            let install: EstateCatalog
            do {
                install = try EstateOpen.catalog(selecting: nil)
            } catch {
                Logging.stderr.log("mootx01 serve fatal: \(error)")
                throw ExitCode.failure
            }
            for value in mount {
                if let refusal = ServeMounts.checkName(install: install, value: value) {
                    Logging.stderr.log(refusal)
                    throw ExitCode.failure
                }
            }
        }

        // The catalog is the one place that knows which estates exist and
        // where. `--db` selects a registered estate by name or attaches a
        // transient one by path; absent, the active estate serves. Nothing
        // here computes a path.
        let catalog: EstateCatalog
        do {
            catalog = try EstateOpen.catalog(selecting: db)
        } catch {
            Logging.stderr.log("mootx01 serve fatal: \(error)")
            throw ExitCode.failure
        }
        let estate = catalog.active
        let estateName = estate.name
        // Install-wide files (resident port, bundled models) live in the
        // configuration directory; estate files live with the estate.
        let dataDir = EstateCatalog.configurationDirectory

        let mounts = try ServeMounts.plan(
            selected: catalog, db: db, flagged: mount, inMemory: inMemory,
            http: residentRequested, frozen: posture == .frozen)

        let servedPosture: (encryption: EstateEncryptionConfig, posture: EstateOpenPosture.Posture, declaration: EstateManifest.Encryption?)?
        if residentRequested, posture != .frozen, !inMemory {
            servedPosture = try Self.resolveServedPosture(for: estate)
        } else {
            servedPosture = nil
        }
        let mountPostures = ServeMounts.preparePostures(mounts)

        let residentPort = try Self.resolveResidentPort(flag: http, environment: environment)

        Logging.stderr.log("mootx01 serve starting (estate: \(estateName) [\(estate.kind.rawValue)] at \(estate.directory.path), transport: \(residentPort.map { "HTTP :\($0)" } ?? "stdio"))")

        // A frozen serve is a read-only snapshot of the estate: no detached dreamer or
        // drainer, no periodic dreamer, `moot_memory_search` with internal
        // origin (no trace rows, no dreaming enqueue), no reward mark on
        // dereference, every mutating tool refused. It is not entirely side-effect free: the
        // catalog open above creates a missing catalog (MOOTX01_CLI_SPEC § 10.1 D-20), and a
        // frozen stdio serve of a current estate creates `queue.sqlite` beside it
        // (`mountDreamingQueue` below; § 10.1 D-21). The resident daemon's
        // autonomic governor is a background worker by definition, so the
        // combination with HTTP is refused rather than served half-frozen.
        if posture == .frozen {
            if residentPort != nil {
                Logging.stderr.log(EstatePosture.frozenHTTPRefusalLine(host: "mootx01 serve"))
                throw ExitCode.failure
            }
            Logging.stderr.log("mootx01 serve: \(EstatePosture.frozenLogLine)")
        }

        // The resident's PID marker lives with the estate it serves (resident-only,
        // written below). "Is this estate served" is a fact about the estate.
        let pidURL = estate.pidURL
        // PID writes, the forward probe, and the dreamer apply only when the
        // estate lives on disk as SQLite. An in-memory estate is ephemeral: the
        // estate directory never holds a pid file, no dreamer persists its output,
        // and forwarding is irrelevant — there is no resident to forward to.
        let onDisk = !inMemory && estate.backend == .sqlite

        // forward, don't collide. If a LIVE resident already serves THIS
        // estate, an stdio `serve` must not open the same estate as a second
        // direct writer (that would desync the resident's in-RAM derived state).
        // Instead it forwards its stdin JSON-RPC to the resident over loopback
        // HTTP — the same bridge `mootx01 proxy` uses — so all traffic funnels
        // through the one resident writer. "Same estate" = the marker in THIS
        // estate's directory naming a live resident (its pid AND its start
        // token, so a recycled pid never counts), and the forward goes to the
        // port that resident recorded, never to whichever daemon holds the
        // install's port. If no live resident serves this estate, fall
        // through and open it directly (joining the WAL pool; the drain lease
        // keeps multiple direct stdio writers from double-draining).
        #if os(macOS)
        if residentPort == nil, onDisk,
           let resident = Self.liveResident(pidURL: pidURL) {
            let port = resident.port.map(Int.init) ?? MootPaths.resolvedResidentPort(dataDir: dataDir)
            if await Self.residentReachable(port: port) {
                // A frozen serve never forwards: the resident is a live, mutating
                // server and forwarding would hand the client exactly what the
                // flag promised it would not get.
                if posture == .frozen {
                    Logging.stderr.log("mootx01 serve fatal: a live resident already serves this estate on 127.0.0.1:\(port); a frozen serve cannot forward to a live daemon. Stop the resident or freeze a clone.")
                    throw ExitCode.failure
                }
                Logging.stderr.log("mootx01 serve: a live resident already serves this estate — forwarding stdio to the daemon on 127.0.0.1:\(port) instead of opening a second writer (T4)")
                var proxy = ProxyCommand()
                proxy.http = "http://127.0.0.1:\(port)"
                try await proxy.run()
                return
            }
            // A live PID marker but nothing answering on the port: the resident is
            // between states or wedged. Open the estate directly.
            Logging.stderr.log("mootx01 serve: a live resident PID is recorded for this estate but none is reachable on 127.0.0.1:\(port) — opening the estate directly")
        }
        #endif
        // HTTP resolved the at-rest posture before the port hunt above; a direct stdio
        // serve resolves it below, after the new-estate test. Both read the file state before
        // opening raw SQLite storage, then check an existing estate's format stamp before
        // PID-marker removal or writing and before Estate.create / kit.open. Connection setup
        // (directories, file attributes, WAL pragma) is outside the no-estate-write guarantee.
        // A refused stamp leaves the contents, stamp, manifest and any PID marker unchanged.
        //
        // The new-estate test reads the database file's state BEFORE the storage open,
        // because the SQLite backend creates the parent directories and the file when it
        // opens. The product's file-state classifier says `.absent` (which includes a
        // directory at the path) or `.empty` (zero length) for a new estate (first run:
        // `openAndWire` creates it, the migration catalog gives it the current layout and
        // stamp, and the manifest is written). Any other file is an existing estate, which a
        // serve only checks. A live in-memory estate is always first-run: nothing persists
        // between processes, so it is create-then-open every time. Frozen in-memory serves
        // have already been refused before the catalog open.
        //
        // A first run reads the database a second time right before its raw open:
        // GeniusLocusKit's classifier mints the `NewEstateDatabase` token from the same path
        // (`mintNewEstateDatabase`; for an in-memory serve, from the new storage), and only
        // that token lets the catalog create the layout. A file filled between this test and
        // the token read mints no token, and the serve is refused before the open. Each mount
        // is classified and minted right before its own raw open (`ServeMounts.open`).
        let isFirstRun = inMemory || Self.isNewEstate(estate)
        if isFirstRun && posture == .frozen {
            throw EstateError.substrateUnavailable("frozen serve requires an existing estate")
        }

        // Estate key-material lifetime.
        // The catalog decided what kind of estate this is, and the kind decides
        // every Keychain question. A REGISTERED estate is owned by this machine:
        // its Ed25519 identity lives in the Keychain and it may be encrypted with
        // a Keychain-held key. A TRANSIENT estate (`--db <dir>/<name>`) never
        // touches the Keychain: identity store in memory, no federation, opened
        // plaintext (or with the harness key file beside it in harness builds),
        // and no charter drawers seeded into it.
        //
        // `--in-memory` is served as a transient estate whatever the record
        // says (R8). Nothing survives the process, so there is no
        // identity for a peer to address later and no charter map to outlive
        // the run — and a benchmark RAM arm measures the pool it imported and
        // nothing else. The record is still resolved first, so a `--db` naming
        // no estate is refused before the backend is chosen.
        let registered = estate.kind == .registered && !inMemory
        let identityKeyStore: (any EstateIdentityKeyStore)? =
            registered ? nil : InMemoryEstateIdentityKeyStore()

        // MOOTX01_RESIDENCY sets the residency hint and the ceiling on the
        // process-wide resident index ledger. The value is parsed here, once; the
        // grammar and the refusal text live in ServeResidency. Admission charges the
        // ledger, not the estate configuration, so the ceiling is applied to
        // ResidentMemoryLedger.shared once, before any backend opens a store that
        // could charge it. Default: ram-resident with a 25% ceiling on physical RAM.
        let residency = ServeResidency.parse(
            rawValue: environment["MOOTX01_RESIDENCY"] ?? ""
        )
        if let warning = residency.warning {
            Logging.stderr.log(warning)
        }
        residency.apply(to: .shared, physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory)

        // Backend selection and at-rest posture. The in-memory branch is entered
        // before the posture block so that --in-memory never contacts the Keychain.
        let encryption: EstateEncryptionConfig?
        let declaration: EstateManifest.Encryption?
        let storage: any Storage
        // The new-database token of a first run, nil for an existing estate.
        let newDatabase: NewEstateDatabase?
        if inMemory {
            // --in-memory serves the
            // estate from PersistenceKit's InMemory backend — same protocol, same
            // algorithms, no filesystem in the measurement path. The estate lives
            // and dies with this process (accuracy sweeps only; timing always
            // measures the real disk path). No Keychain contact: the .inMemory
            // backend resolves the in-memory identity key store, and no db key
            // exists to mint. Intended for the benchmark harness; a durable estate
            // never selects it, and no environment value turns it on.
            // No on-disk posture: nothing is loaded and nothing is written back.
            encryption = nil
            declaration = nil
            let configuration = EstateConfiguration(
                estateID: UUID(),
                backend: .inMemory,
                residencyHint: residency.hint
            )
            storage = InMemoryStorage(configuration: configuration)
            // Nothing has opened the new storage, so the classifier reads it as new.
            guard case let .new(token) = try await EstateDatabaseClassifier.classify(storage: storage) else {
                throw FirstRunDatabaseNotNew(database: "in memory")
            }
            newDatabase = token
            Logging.stderr.log(
                "mootx01 serve: IN-MEMORY backend (--in-memory) — "
                + "estate exists only for this process; accuracy-measurement posture "
                + "(transient: identity in memory, no federation, no charters, no Keychain writes).")
        } else {
            // At-rest posture (resolve, encryption-pending notice, posture lines) and the SQLite open
            // are the per-estate steps every mounted estate goes through as well, so they
            // live in `resolveAtRestPosture` and `openSQLiteStorage`. serve runs under
            // launchd with NO TTY, so the posture must never prompt and never migrate:
            // migration is `mootx01 upgrade`.
            // An HTTP serve already resolved the served estate's posture before the port hunt.
            // A stdio serve resolves it here, after the forward check and before any SQLite
            // file is created or opened.
            let resolved: (encryption: EstateEncryptionConfig, posture: EstateOpenPosture.Posture, declaration: EstateManifest.Encryption?)
            if let servedPosture {
                resolved = servedPosture
            } else {
                resolved = try Self.resolveServedPosture(for: estate)
            }
            encryption = resolved.encryption
            declaration = resolved.declaration
            do {
                newDatabase = try isFirstRun ? Self.mintNewEstateDatabase(for: estate) : nil
            } catch {
                Logging.stderr.log("mootx01 serve fatal: \(error)")
                throw ExitCode.failure
            }
            do {
                storage = try Self.openSQLiteStorage(
                    for: estate, encryption: resolved.encryption, residency: residency)
            } catch {
                Logging.stderr.log("mootx01 serve fatal: SQLite open failed: \(error)")
                throw ExitCode.failure
            }
            // After raw storage setup, an existing estate is checked, never prepared: its
            // stamp must be current (frozen or live). Refusal precedes PID-marker removal or
            // writing, Estate.create, kit.open and all other estate writes. A new estate has
            // no stamp to require; the catalog's current layout stamps it on its first run.
            if !isFirstRun {
                do {
                    try await Self.requireCurrentEstateFormat(storage: storage, estate: estate)
                } catch {
                    await storage.close()
                    Logging.stderr.log("mootx01 serve fatal: \(error)")
                    throw ExitCode.failure
                }
            }
        }

        // Single-writer guard (resident only): the estate has exactly one writer —
        // the resident AutonomicGovernor (see bounded loopback HTTP). Refuse to start the resident
        // daemon if another LIVE process already holds this estate's PID file.
        // stdio is not guarded here: when a resident is live it FORWARDS to it
        // rather than opening a second writer, and when none is live it
        // opens the estate directly and the drain lease prevents double-drain.
        //
        // Liveness is IDENTITY-VERIFIED (ProcessIdentity), not a bare
        // kill(pid, 0): PIDs recycle across reboots, so a stale PID file
        // left by a crash can point at an unrelated live process, and a
        // bare existence check then refuses to start forever — under
        // launchd that is a crash loop. A recycled PID fails the identity
        // check and its stale file is deleted here so status stops
        // reporting a phantom "running" server.
        if residentPort != nil, onDisk,
           let existing = ResidentMarker.read(at: pidURL),
           existing.pid != ProcessInfo.processInfo.processIdentifier {
            if existing.namesLiveResident {
                Logging.stderr.log("mootx01 serve fatal: estate '\(estateName)' is already served by a live process (PID \(existing.pid)). One resident writer per estate — stop it first.")
                throw ExitCode.failure
            }
            Logging.stderr.log("mootx01 serve: stale PID file (PID \(existing.pid) is not the live mootx01 process that wrote it) — clearing the writer lock and starting")
            try? FileManager.default.removeItem(at: pidURL)
        }
        // The PID marker is RESIDENT-only: it is the signal a stdio `serve` reads
        // to decide it should forward to the live resident for THIS estate
        // instead of opening a second writer. stdio writes nothing — it is either
        // forwarding or an ephemeral direct opener. In-memory estates never write
        // a PID marker: the estate directory may not exist and there is no
        // on-disk resident to forward to.
        // The marker carries the pid, its start token and the bound port
        // (ResidentMarker), so a reader can tell this process from a later
        // holder of the same pid and forward to this port.
        if let residentPort, onDisk {
            try? ResidentMarker.current(port: residentPort).write(to: pidURL)
        }
        defer {
            if residentPort != nil, onDisk {
                try? FileManager.default.removeItem(at: pidURL)
            }
        }

        let owner = OwnerCredentials(
            ownerIdentifier: MootPaths.defaultOwnerIdentifier
        )
        let kit = GeniusLocusKit()
        // Production model-directory resolver, installed before the estate is
        // opened and wired: `wireGLKSubstores` acts on the manifest's
        // `embedding_provider = "encoder"` by building the span encoder from
        // the active registry row, and it can only find the bundled model
        // through this resolver (the kit's default answers nil for every id,
        // which leaves recall lexical-only).
        await ProductRuntimeAccounting.install(on: kit)
        await EncoderSettings.install(on: kit, settingsDirectory: EncoderSettings.settingsDirectory(of: estate))
        await kit.setModelDirectoryResolver(BundledModelDirectoryResolver(dataDirectory: dataDir))
        let handle: EstateHandle
        do {
            // The per-estate open is `openAndWire`, which every mounted estate also goes through.
            // Order: create (first run only), kit.open, afterOpen; on a first run the default encoder,
            // the current layout and manifest refresh; then substores, placement lines, subject rider,
            // default wings.
            // An existing estate was format-checked above and is opened as it is. A step
            // that fails after kit.open closes the estate in the kit before rethrowing. The
            // recall settings are process-wide, rows of the SERVED estate's preferences
            // table, so they are installed here by the served open alone, once the
            // estate is open.
            handle = try await Self.openAndWire(
                kit: kit, estate: estate, storage: storage, owner: owner,
                identityKeyStore: identityKeyStore, registered: registered,
                newDatabase: newDatabase, posture: posture, encryption: encryption,
                declaration: declaration, now: now,
                afterOpen: { opened in await RecallSettingsHost.install(on: kit, handle: opened) })
        } catch {
            Logging.stderr.log("mootx01 serve fatal: estate open/wiring failed: \(error)")
            throw ExitCode.failure
        }

        let info = ARIA_MCPDispatcher.ServerInfo(
            name: "mootx01",
            version: "1.0.0"
        )
        // computed once at startup (not per-call) and threaded
        // into every tool response via ToolDispatcher.versionSkewAdvisory.
        // nil whenever no plugin is detected or its version matches this
        // binary — the common case, which leaves ping/status unchanged.
        let versionSkewAdvisory = VersionSkewAdvisory.compute(
            pluginID: "mootx01@mootx01",
            binaryVersion: Mootx01.currentVersion,
            homeDirectory: FileManager.default.homeDirectoryForCurrentUser
        )
        // Upstream-release advisory (`update_available` in ping/status):
        // resident daemons only. A resident outlives releases, so this must
        // be evaluated lazily at ping/status time — UpdateAdvisor rate-limits
        // the release-feed probe to once per 24h and collapses failures to
        // silence. stdio one-shots stay network-free on purpose: ping is
        // documented as returning immediately, and an offline probe timeout
        // there would break that; every plugin-capable host talks to the
        // resident over HTTP anyway. Repo slug honors the same
        // MOOTX01_REPO override as `mootx01 upgrade`.
        let updateAdvisoryProvider: (@Sendable () async -> String?)?
        if residentPort != nil {
            let advisor = UpdateAdvisor(installedVersion: Mootx01.currentVersion) {
                try await ReleaseDownloader(
                    repo: UpgradeCommand.repoSlug(),
                    currentVersion: Mootx01.currentVersion
                ).latestTag()
            }
            updateAdvisoryProvider = { await advisor.advisory() }
        } else {
            updateAdvisoryProvider = nil
        }

        // Server identity injected so facts/memories filed via this host are
        // stamped "mootx01" — the product binary running mootx01 serve.
        let tooling = ToolDispatcher(
            kit: kit, handle: handle, serverIdentity: "mootx01",
            versionSkewAdvisory: versionSkewAdvisory,
            updateAdvisoryProvider: updateAdvisoryProvider,
            posture: posture
        )
        let dispatcher = ARIA_MCPDispatcher(info: info, tooling: tooling)

        #if MOOTX01_DEVELOPER
        // DEVELOPER MODE: the recall signal log (config.json `signal_log`),
        // configured for both transports and whatever the posture, since it
        // mutates nothing in the estate. EncoderSettings.settingsDirectory(of:)
        // selects one settings directory for the whole serve run. Absent from a
        // shipping build (trait `Developer`).
        if let target = SignalLogBuilder.target(settingsDirectory: EncoderSettings.settingsDirectory(of: estate)) {
            await kit.configureSignalLog(target.path, runID: target.runID, for: handle)
            Logging.stderr.log("mootx01 serve: signal log → \(target.path) (run \(target.runID ?? "-"))")
        }
        #endif

        if let port = residentPort {
            // FIRST-PARTY LANE: DELIBERATELY DARK HERE.
            //
            // This command is the raw CLI/resident host. It is NOT an eligible
            // first-party provider and must never present itself as one: a raw,
            // unsigned, Homebrew-built, or self-built executable cannot claim the
            // team Keychain access group, so it cannot hold the installation root
            // that the authenticated lane's whole argument rests on.
            //
            // It therefore passes NO first-party root, NO provider, and NO
            // descriptor. The lane stays closed structurally rather than by
            // convention: `AriaResident.runResidentDaemon` builds its `HTTPServer`
            // with `firstPartyAuth` defaulted to nil, and its dispatcher with
            // `firstPartyIdentity` defaulted to nil. With those nil the entire
            // `/mcp/first-party` subtree 404s and `initialize` never claims the
            // `authenticated-first-party` capability — there is no flag to
            // misconfigure and no branch to take by accident.
            //
            // This host remains fully eligible for the existing third-party MCP
            // lane, whose behaviour is unchanged.
            //
            // The signed, provisioned daemon bundle is the eligible provider, with the
            // provider lock and descriptor publication. Enabling this lane in the raw
            // resident host is not authorized.
            //
            // Resident daemon: HTTP transport + autonomic governor + telemetry/monitoring
            // gate via the shared AriaResident runner (identical wiring to
            // aria-mcp). The estate is the durable SQLite opened above, so dreaming
            // persists. A registered estate's telemetry store is the canonical
            // path computed by MootPaths.daemonStatsStorePath — the same location
            // moot-mgr reads, so the launchd plist carries no path in its env (R6).
            // A transient estate (a `--db` benchmark or scratch estate) gets no store
            // at all: it is not the operator's daemon, and its snapshots must not reach
            // the operator's dashboard. Nil is "telemetry off", and off is free.
            // The master switch and selected provider are estate-owned. A
            // transient benchmark estate reads only its own optional config;
            // registered estates read the product configuration directory.
            // `provisionedPreference` returns the key's default for an absent
            // value, so the only error it can raise is a storage error; that
            // error is fatal here and never substituted with a default, because
            // a daemon running on defaults it was never configured with would
            // silently misreport what the estate asked for.
            let factSettingsDirectory = estate.kind == .registered
                ? EstateCatalog.configurationDirectory : estate.directory
        try await PreferredWorkerBuilder.configure(kit: kit, handle: handle, settingsDirectory: factSettingsDirectory)
            // Resolved first: fact extraction looks for an installed NuExtract in its install directory's share, and
            // recall compression, the lattice scorer and fact extraction install the `mootai` child beside it.
            guard let executableURL = Self.resolvedCurrentExecutableURL() else {
                Logging.stderr.log("mootx01 serve fatal: could not resolve current executable path for the bundled model share (fact extraction)")
                throw ExitCode.failure
            }
            try await Self.activateResidentScorers(kit: kit, handle: handle,
                settingsDirectory: factSettingsDirectory, executableURL: executableURL, posture: posture)
            // A factory, not a built value — a value captured HERE (at
            // daemon start) stays nil forever once the operator turns
            // fact_extraction on later, or stages a model asset after launch,
            // because a resident daemon never restarts on a preference edit.
            // The factory re-reads both preferences and re-runs
            // FactExtractorBuilder.build fresh every time AriaResident calls
            // it — at daemon start and again at each off→on edge the
            // preference-reconciliation loop detects.
            let factExtractorFactory: @Sendable () async -> (any FactExtractor)? = {
                do {
                    let factExtractionSetting = try await kit.provisionedPreference(
                        .factExtraction, for: handle)
                    let factExtractorSetting = try await kit.provisionedPreference(
                        .factExtractor, for: handle)
                    // The judge and threshold-mode rows of the estate's
                    // preferences table, re-read with the two preferences above.
                    let chainPreferences = try await FactChainPreferences.read(from: try await kit.preferenceTable(for: handle))
                    return FactExtractorBuilder.build(
                        masterSetting: factExtractionSetting,
                        extractorSetting: factExtractorSetting,
                        settingsDirectory: factSettingsDirectory,
                        preferences: chainPreferences,
                        executableURL: executableURL,
                        jevKeySource: FactChainPreferences.liveJevKey(try await kit.preferenceTable(for: handle)))
                } catch {
                    Logging.stderr.log("mootx01 serve: fact-extraction preference read failed (\(error)); extractor stays inert this cycle")
                    return nil
                }
            }
            // Batch limits and the Signal 14 cadence come from the same settings
            // directory (§ DUTY_LIFECYCLE). This block runs for the resident (HTTP)
            // serve only: it installs the limits on the kit here and hands them to the
            // daemon config below. The stdio branch installs no duty limits.
            let dutySettings = MootProductIdentity.Settings.load(configurationDirectory: factSettingsDirectory)
            await kit.configureDutyLimits(DutyLimits(settings: dutySettings), for: handle)

            let config = AriaResident.ResidentConfig(
                port: port,
                maxBodyBytes: AriaResident.httpMaxBodyBytes(env: environment),
                brainTickMs: AriaResident.brainTickMs(env: environment),
                monitoringPollMs: AriaResident.monitoringPollMs(env: environment),
                statsStorePath: estate.kind == .registered
                    ? MootPaths.daemonStatsStorePath(dataDir: dataDir) : nil,
                vaultPath: AriaResident.vaultPath(env: environment),
                vaultEstatePollSeconds: AriaResident.vaultEstatePollSeconds(env: environment),
                factExtractorFactory: factExtractorFactory,
                factExtractionCadenceSeconds: TimeInterval(dutySettings.dutyFactExtractionCadenceSeconds),
                dutyLimits: DutyLimits(settings: dutySettings)
            )
            // The mounts open after the served estate, one by one, into the same kit, through
            // the same per-estate steps. `ServeMounts.open` classifies each mount right before
            // its own raw open and checks an existing mount's format stamp right after it. A
            // mount that repeats the served estate's or an earlier mount's directory or
            // database file is skipped before its open; the kit refuses a byte copy (a served
            // estate's UUID in other files) at its open. A mount that fails to open is skipped
            // and reported, and the serve carries on with the served estate and the mounts
            // that opened; the exit status does not change. Each opened mount's pid marker and
            // rebuild belong to its mount host.
            let openedMounts = await ServeMounts.openAll(
                mountPostures, kit: kit, owner: owner, residency: residency, port: port,
                served: onDisk ? estate : nil,
                servedEstateUUID: handle.estateUUID, now: now, rawArguments: mount)
            Logging.stderr.log("mootx01 serve ready (\(dispatcher.tools.count) tools, resident HTTP on 127.0.0.1:\(port))")
            do {
                // This process is the resident: an import tail queues the
                // basis retrain for the daemon's duty worker instead of
                // leaving it to a caller (a stdio serve does only what it is
                // asked).
                await kit.setServeTransport(handle, .resident)
                Self.installGateLivenessExit(servedMarker: onDisk ? pidURL : nil, mounts: openedMounts)
                try await AriaResident.runResidentDaemon(
                    dispatcher: dispatcher, kit: kit, handle: handle, config: config,
                    now: now, connectionSecret: Self.connectionSecret(for: estate.backend, inMemory: inMemory),
                    mounts: openedMounts, serve: Self.residentServeOverride,
                    mountSkipReporter: { [privatePaths = mounts.flatMap { ServeMounts.privatePaths(of: $0.record) }] line in
                        ServeMounts.reportRuntimeSkipped(line, privatePaths: privatePaths)
                    }
                )
            } catch {
                Logging.stderr.log("mootx01 serve fatal: cannot bind HTTP transport on 127.0.0.1:\(port): \(error)")
                throw ExitCode.failure
            }
            Logging.stderr.log("mootx01 serve exiting (HTTP transport stopped)")
        } else {
            // A stdio serve spawns no background process (§ DUTY_LIFECYCLE):
            // no startup, exit, or periodic dreamer, no exit drainer. A caller
            // that wants debt paid runs `mootx01 drain` or `mootx01 dream`.
            // `mountDreamingQueue` mounts the persisted queue so the drain
            // report's dreaming lane reads the real backlog. Idempotent.
            if onDisk { await kit.mountDreamingQueue(for: handle) }

            let server = StdioServer(dispatcher: dispatcher)
            Logging.stderr.log("mootx01 serve ready (\(dispatcher.tools.count) tools, stdio)")
            await server.run()

            Logging.stderr.log("mootx01 serve exiting (stdin closed)")
        }
    }

    static func resolveAtRestPosture(
        for estate: EstateRecord
    ) throws -> (encryption: EstateEncryptionConfig, posture: EstateOpenPosture.Posture, declaration: EstateManifest.Encryption?) {
        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: estate)
        if let declaration = resolved.declaration {
            _ = try EstateOpenPosture.requireRequestedPosture(
                declared: declaration, for: estate, custody: KeychainEstateKeyCustody())
        }
        for line in EncryptionPendingNotice.commandLines(command: "serve", for: estate) {
            Logging.stderr.log(line)
        }
        if estate.kind != .registered {
            Logging.stderr.log("mootx01 serve: transient estate — identity in memory, no federation, no Keychain writes")
        } else if let line = Self.creationNotice(for: estate, posture: resolved.posture) {
            Logging.stderr.log(line)
        }
        return (encryption: resolved.encryption, posture: resolved.posture, declaration: resolved.declaration)
    }

    /// Open an on-disk estate's SQLite storage with the posture `resolveAtRestPosture` chose.
    ///
    /// - Parameters:
    ///   - estate: The estate to open.
    ///   - encryption: The resolved at-rest encryption.
    ///   - residency: The residency resolved from `MOOTX01_RESIDENCY`; its hint goes into the configuration.
    /// - Throws: The storage's own open error.
    static func openSQLiteStorage(
        for estate: EstateRecord,
        encryption: EstateEncryptionConfig,
        residency: ServeResidency
    ) throws -> any Storage {
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: estate.databaseURL, busyTimeout: 5.0),
            encryptionConfig: encryption,
            residencyHint: residency.hint
        )
        return try SQLiteStorage(configuration: configuration)
    }

    /// Open an estate into `kit` and wire it, the per-estate half of a serve open.
    ///
    /// Creates the estate on a first run, opens it, provisions the default encoder for a
    /// fresh estate, gives it the catalog's current layout and stamp and refreshes its
    /// manifest (first run only), wires the GLK substores, logs where each encoder runs, registers
    /// the subject rider, and seeds the default wings of a registered estate. An existing
    /// estate is opened as it is: the caller has already checked its format stamp
    /// (`requireCurrentEstateFormat`), and no conversion or manifest rewrite runs. The
    /// process-wide installs (encoder settings, model directory resolver, runtime
    /// accounting) are the caller's.
    ///
    /// - Parameters:
    ///   - kit: The kit to open the estate in.
    ///   - estate: The catalog record being opened.
    ///   - storage: The opened storage for `estate`.
    ///   - owner: The owner credentials.
    ///   - identityKeyStore: nil for a registered estate (resolved per storage backend,
    ///     the Keychain for SQLite); in memory for a transient one, so its Ed25519 key
    ///     never touches the Keychain and it never federates.
    ///   - registered: True for a registered estate: it federates and gets default wings.
    ///   - newDatabase: The classifier's new-database token for a first run, minted before
    ///     `storage` opened (`mintNewEstateDatabase`, or the in-memory classification): the
    ///     estate is created, given the current layout by `createCurrentLayout` and has its
    ///     manifest written. nil for an existing estate, whose format stamp the caller has
    ///     checked: none of those run.
    ///   - posture: The serve posture; frozen skips the wing seeding.
    ///   - encryption: The resolved on-disk posture, nil for an in-memory serve, which
    ///     writes nothing into the estate directory.
    ///   - now: The serve's one instant, read once at its start: a first run's
    ///     `LocusKit.Estate.create` stamps it, `kit.open` opens the estate at it, and the wiring
    ///     after the open (layout, manifest, substores, default wings) uses it.
    ///   - afterCreate: Runs right after `LocusKit.Estate.create` returns, on a first run only;
    ///     a mount reads which file its create left there (`ServeMounts.open`).
    ///   - afterOpen: Runs right after `kit.open`, before the substores are wired.
    /// - Returns: The open estate.
    /// - Throws: Whatever the kit's create, open, layout creation or wiring throws; the caller names
    ///   the estate it belongs to. A failure after `kit.open` closes the estate in the kit
    ///   (and with it `storage`) before it is rethrown; a failure of that close is printed on
    ///   stderr, naming the estate, and does not replace the error thrown.
    static func openAndWire(
        kit: GeniusLocusKit,
        estate: EstateRecord,
        storage: any Storage,
        owner: OwnerCredentials,
        identityKeyStore: (any EstateIdentityKeyStore)?,
        registered: Bool,
        newDatabase: NewEstateDatabase?,
        posture: EstatePosture,
        encryption: EstateEncryptionConfig?,
        declaration: EstateManifest.Encryption?,
        now: Date,
        afterCreate: () -> Void = {},
        afterOpen: (EstateHandle) async -> Void = { _ in }
    ) async throws -> EstateHandle {
        if newDatabase != nil {
            Logging.stderr.log("first-run: creating estate '\(estate.name)' at \(estate.databaseURL.path)")
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
            afterCreate()
        }
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: identityKeyStore, federate: registered, frozen: posture == .frozen, now: now)
        do {
            try await wire(
                kit: kit, handle: handle, estate: estate, storage: storage, registered: registered,
                newDatabase: newDatabase, posture: posture, encryption: encryption,
                declaration: declaration, now: now, afterOpen: afterOpen)
        } catch {
            // The kit admitted the estate, so a failed step after the open leaves it held. A
            // mount that fails here is skipped while the serve carries on, so the estate is
            // closed in the kit (which closes its storage) before the error is rethrown. A
            // close that fails too is printed, one line naming the estate, and the open's own
            // error is still the one thrown, so the caller's skip or fatal report is unchanged.
            do {
                try await kit.close(handle)
            } catch let closeError {
                Logging.stderr.log(
                    "mootx01 serve: estate '\(estate.name)' did not close after its open failed: \(closeError)")
            }
            throw error
        }
        return handle
    }

    /// The steps of `openAndWire` after `kit.open`, in order: `afterOpen`; on a first run the
    /// default encoder, the migration catalog's current layout and the manifest refresh; then
    /// the substores, the encoder placement lines, the cross-encoder lane line, the subject rider
    /// and the default wings of a registered estate. `now` is the serve's one instant: the
    /// layout's stamp, the manifest, the substore wiring and the wing seeding all use it.
    private static func wire(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        estate: EstateRecord,
        storage: any Storage,
        registered: Bool,
        newDatabase: NewEstateDatabase?,
        posture: EstatePosture,
        encryption: EstateEncryptionConfig?,
        declaration: EstateManifest.Encryption?,
        now: Date,
        afterOpen: (EstateHandle) async -> Void
    ) async throws {
        await afterOpen(handle)
        // A fresh estate is born with the span encoder as its default recall
        // stage; existing estates get the key from `mootx01 upgrade`, never
        // from a serve open (an operator who cleared it stays lexical-only).
        if let newDatabase {
            try await kit.provisionDefaultEncoderIfAbsent(for: handle)
            let preparation = try await GLKMigrationCatalog.createCurrentLayout(
                kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            if let encryption, try EstateManifestRefresh.refreshCurrent(
                estate: estate, encryption: EstateOpenPosture.declaredEncryption(for: encryption),
                declaration: declaration, admission: nil, now: now) == .written {
                Logging.stderr.log("mootx01 serve: estate manifest refreshed (format \(preparation.format), schema \(GeniusLocusKitSchema.version))")
            }
        }
        // `open` admits a BARE estate — it does not register a Corpus or
        // VectorStore, so dense vector recall and distillation are dark. Wire
        // the GLK semantic layer (Corpus + VectorStore + encode queue) here so
        // a served estate is fully live. Idempotent on reopen; does not
        // re-stamp the manifest (which is why we wire rather than `provision`).
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, frozen: posture == .frozen, now: now)
        // Where each encoder runs, one line per encoder, so a model off
        // the Neural Engine is visible in the serve log (the unified log
        // carries the same unit).
        for report in await kit.encoderPlacements(for: handle) {
            let line = report.serveLine(estateUUID: handle.estateUUID) + "\n"
            Mootx01Output.standardError(line) { FileHandle.standardError.write(Data(line.utf8)); return true }
        }
        // The cross encoder's lane state (checked at open, loaded at its
        // first rerank): on or off.
        if let lane = await kit.crossEncoderLaneLine(for: handle) {
            let line = lane + "\n"
            Mootx01Output.standardError(line) { FileHandle.standardError.write(Data(line.utf8)); return true }
        }
        // Subject rider — ON BY DEFAULT:
        // register the Apple miniLLM subject producer
        // unless the operator disabled it at install
        // (MOOTX01_SUBJECT_RIDER=0 → --subject-rider-off). Model
        // unavailability (no Apple Intelligence, model not
        // downloaded, pre-26 OS) logs and continues — a served
        // estate must never fail to start over an optional rider.
        // Dreaming dispatches the actual backfill sweeps.
        if ToolProjection.subjectRiderEnabled(environment: Mootx01Environment.current) {
            do {
                try await kit.enableAppleSubjectRider(for: handle)
                let line = "mootx01 serve: subject rider enabled (minillm-v1)\n"
                Mootx01Output.standardError(line) { FileHandle.standardError.write(Data(line.utf8)); return true }
            } catch {
                let line = "mootx01 serve: subject rider unavailable — continuing without it (\(error))\n"
                Mootx01Output.standardError(line) { FileHandle.standardError.write(Data(line.utf8)); return true }
            }
        }
        // Charters seed only into a registered estate. A transient estate
        // holds exactly what was imported into it. `seedDefaultWings` is
        // idempotent: it reads existing charter drawers and skips wings that are
        // already seeded, so calling it on every open is safe for both fresh
        // estates (wings missing) and estates already served (wings present).
        // The seeded charters carry the serve's one instant.
        if registered && posture != .frozen {
            do {
                try await kit.seedDefaultWings(for: handle, now: now)
            } catch {
                // Seeding failure is non-fatal for a running serve: the estate is
                // open and functional; worst case a fresh agent sees no charter map.
                // Log the failure and continue. (Provision failure IS fatal because
                // a provision that produces a wing-less estate is malformed; a serve
                // open of an existing estate is not.)
                Logging.stderr.log("mootx01 serve warning: default wing seeding failed: \(error) — continuing")
            }
        }
    }

    static func resolveResidentPort(flag: String?, environment: [String: String]) throws -> UInt16? {
        if let flag {
            if flag == "auto" {
                let base = MootPaths.defaultResidentPort
                if let port = ServePortHunt.hunt(from: UInt16(base)) {
                    if port != UInt16(base) {
                        Logging.stderr.log("mootx01 serve: port \(base) busy; hunted to \(port)")
                    }
                    return port
                }
                Logging.stderr.log("mootx01: no free port in \(base)–\(Int(base) + Int(ServePortHunt.huntRange))")
                throw ExitCode.failure
            }
            return UInt16(flag)
        }
        switch AriaResident.parseHTTPPort(banner: "mootx01", raw: environment["MOOTX01_HTTP_PORT"]) {
        case .unset:
            return nil
        case .port(let port):
            return port
        case .refused(let refusal):
            Logging.stderr.log(refusal.message)
            throw ExitCode.failure
        }
    }
}

#endif
