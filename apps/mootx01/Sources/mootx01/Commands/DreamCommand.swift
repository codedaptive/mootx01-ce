// DreamCommand.swift
// Over 150 lines on purpose: source-text tests (EncryptionPendingNoticeTests, EstatePostureCallSiteTests) read run in this file by path; the pass itself is runDreamPass.
//
// `mootx01 dream` — the one-shot dreaming COORDINATOR (GENIUSLOCUSKIT_SPEC
// § DUTY_LIFECYCLE). Launched by an operator, a script, or the `drain`
// finisher; a stdio `serve` spawns nothing.
//
// Lifecycle:
//   - `setsid` so a process-group kill aimed at a script does not reach it.
//   - Takes the per-stream "dreaming" DrainLease and HEARTBEATS it for the
//     whole run: a pass that pays a model-bound batch outlives the 15 s TTL,
//     and a stale lease would let a second dreamer start on the same estate.
//     If another dreamer holds a fresh lease it exits at once.
//   - Runs the due REM cycles (ALPHA when the dreaming queue holds jobs,
//     THETA, BETA and OMEGA on their cadences), then one bounded batch of
//     each model and Class B duty, span encode last (runDreamPass).
//   - Never loops until settled. `mootx01 drain` is the settle loop.
//
// macOS-only for the same reason as ServeCommand.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import NeuronKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import MootInstallerCore
import MootEstateOpen
import FactExtractionKit
import MootFactExtractorActivation
import MootProductIdentity
import Darwin

struct DreamCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "dream",
        abstract: "Run the due REM dreaming cycles, then one batch of each dreaming duty, for an estate; then exit (detached background finisher)."
    )

    @Option(name: .long, help: "Estate to dream on: a registered name, or <dir>/<name> for a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        // Detach into our own session (mirrors DrainCommand). A spawned child
        // already survives the parent's death; setsid hardens against group signals
        // so a SIGKILL aimed at the spawning stdio serve does not reach us.
        setsid()

        // The catalog resolves `--db` exactly as serve did when it launched us:
        // a registered name, or a transient estate by its directory.
        let estate: EstateRecord
        do {
            estate = try EstateOpen.catalog(selecting: db).active
        } catch {
            Logging.stderr.log("mootx01 dream fatal: \(error)")
            throw ExitCode.failure
        }
        let estateName = estate.name
        let estateURL = estate.databaseURL
        // No estate file → nothing to dream on.
        guard FileManager.default.fileExists(atPath: estateURL.path) else {
            Logging.stderr.log("mootx01 dream: estate file does not exist — exiting")
            return
        }

        let encryption: EstateEncryptionConfig
        let declaration: EstateManifest.Encryption?
        do {
            let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: estate)
            if let declaration = resolved.declaration {
                _ = try EstateOpenPosture.requireRequestedPosture(
                    declared: declaration, for: estate, custody: KeychainEstateKeyCustody())
            }
            encryption = resolved.encryption
            declaration = resolved.declaration
        } catch {
            Logging.stderr.log(RequestedPosture.failureLine(
                command: "dream", error, otherwise: "mootx01 dream fatal: estate encryption key unavailable: \(error)"))
            throw ExitCode.failure
        }

        // The dreaming lease file lives in the estate directory, keyed by stream
        // name "dreaming". This is independent of the encode ("encode.drain.lease")
        // lease — both can be held simultaneously (recall-driven dreaming:
        // per-(estate, stream) leases).
        let leaseDir = estate.directory
        let instanceToken = UUID().uuidString
        let lease = DrainLease(
            directory: leaseDir,
            stream: "dreaming",
            instanceToken: instanceToken
        )

        // The command clock and the dream session id, each read or minted ONCE
        // here at the access surface (R-139): the lease acquire, estate open, migration,
        // duty and cycle calls below take `now`, and the cycle takes `sessionID`, as
        // parameters, so the kits never read a clock or mint an id themselves. The
        // heartbeat is a liveness clock and reads its own `Date()`.
        let now = Date()
        let sessionID = Self.mintDreamSessionID()
        // Acquire the dreaming lease. If another dreamer holds a fresh lease,
        // exit immediately — stampede prevention; the other dreamer will process
        // the queue. We do not wait; a single concurrent dreamer is sufficient.
        guard lease.tryAcquire(now: now) else {
            Logging.stderr.log("mootx01 dream: dreaming lease held by another process — exiting (another dreamer is running)")
            return
        }
        // Registered cleanup: release the lease on any exit path so the next
        // dreamer can take over immediately rather than waiting out the TTL.
        defer { lease.release() }
        // The coordinator holds the lease for its whole life and heartbeats it
        // (§ DUTY_LIFECYCLE): a model-bound batch outlives the 15 s TTL, and a
        // stale lease would let a second dreamer start on this estate.
        let heartbeat = Task.detached {
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(DrainLease.heartbeatInterval))
                if Task.isCancelled { return }
                // A liveness clock, not the command clock: each beat stamps real time.
                lease.heartbeat(now: Date())
            }
        }
        defer { heartbeat.cancel() }

        // Open the estate and wire the GLK semantic layer (corpus + vector store
        // + encode queue), exactly as DrainCommand does. wireGLKSubstores is
        // idempotent on reopen.
        // Encryption-pending notice (MOOTX01_CLI_SPEC § 5.9): a key exists for this plaintext estate, and it is named before the open.
        for line in EncryptionPendingNotice.commandLines(command: "dream", for: estate) {
            Logging.stderr.log(line)
        }

        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: estateURL, busyTimeout: 5.0),
            encryptionConfig: encryption
        )
        // Read before anything opens the file: a zero-length file is a new
        // database, and the token minted for it is what lets the catalog give it
        // the current layout. A non-empty file mints nil and is prepared.
        let newDatabase: NewEstateDatabase?
        do {
            newDatabase = try EstateDatabaseClassifier.sqliteFile(at: estateURL)
        } catch {
            Logging.stderr.log("mootx01 dream fatal: \(error)")
            throw ExitCode.failure
        }
        let storage: SQLiteStorage
        do {
            storage = try SQLiteStorage(configuration: configuration)
        } catch {
            Logging.stderr.log("mootx01 dream fatal: SQLite open failed: \(error)")
            throw ExitCode.failure
        }

        let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
        let kit = GeniusLocusKit()
        // The production model-directory resolver, as `serve` and `drain`
        // install it: this command drives the span-encode duty below, and
        // the span encoder can only find the bundled model through this
        // resolver (the kit's default answers nil for every model id).
        await ProductRuntimeAccounting.install(on: kit)
        await EncoderSettings.install(on: kit, settingsDirectory: EncoderSettings.settingsDirectory(of: estate))
        await kit.setModelDirectoryResolver(
            BundledModelDirectoryResolver(dataDirectory: EstateCatalog.configurationDirectory))
        let handle: EstateHandle
        do {
            // A transient estate never touches the Keychain: identity in memory,
            // no federation. A registered one resolves its store per backend.
            handle = try await kit.open(
                storage: storage, owner: owner,
                identityKeyStore: estate.kind == .registered ? nil : InMemoryEstateIdentityKeyStore(),
                federate: estate.kind == .registered, now: now)
            if let newDatabase {
                try await kit.provisionDefaultEncoderIfAbsent(for: handle)
                _ = try await GLKMigrationCatalog.createCurrentLayout(
                    kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            } else {
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
            }
            if try EstateManifestRefresh.refreshCurrent(
                estate: estate, encryption: EstateOpenPosture.declaredEncryption(for: encryption),
                declaration: declaration, admission: nil, now: now) == .written {
                Logging.stderr.log("mootx01 dream: estate manifest refreshed (format \(EstateFormatVersion.current), schema \(GeniusLocusKitSchema.version))")
            }
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        } catch {
            Logging.stderr.log("mootx01 dream fatal: estate open/wiring failed: \(error)")
            throw ExitCode.failure
        }

        // The estate's preferred-worker configuration is set before the dream
        // pass, whose model batches read it.
        let factSettingsDirectory = estate.kind == .registered
            ? EstateCatalog.configurationDirectory : estate.directory
        do {
            try await PreferredWorkerBuilder.configure(kit: kit, handle: handle, settingsDirectory: factSettingsDirectory)
        } catch {
            try Self.stopIfEstateClosed(error, step: "preferred worker setup", log: { Logging.stderr.log($0) })
            throw error
        }
        // Fact extraction looks for an installed NuExtract in the share of this
        // executable's install directory, and fact extraction, recall compression and the
        // lattice scorer install the process's `mootai` child from the
        // `mootai` beside it.
        guard let executableURL = ServeCommand.resolvedCurrentExecutableURL() else {
            Logging.stderr.log("mootx01 dream fatal: could not resolve current executable path for the bundled model share (fact extraction)")
            throw ExitCode.failure
        }
        // The pass: the due REM cycles, then the model batches, then the duties,
        // span encode last. A refused duty stamp (`DreamDutyRefusal`) passes up
        // out of `run()` and the command exits 1; an estate that closes under a
        // step prints the closed-estate line and the command exits 1, running no
        // later step.
        try await Self.runDreamPass(kit: kit, handle: handle, estateName: estateName,
            settingsDirectory: factSettingsDirectory, executableURL: executableURL,
            now: now, sessionID: sessionID)

        // Release the lease explicitly (the defer also does this, but being
        // explicit here makes the lifecycle contract clear in code review).
        lease.release()
        Logging.stderr.log("mootx01 dream: dream pass finished for estate '\(estateName)' — exiting")
    }
}
#endif
