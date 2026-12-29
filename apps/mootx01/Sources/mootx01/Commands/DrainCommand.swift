// DrainCommand.swift
// Over 150 lines on purpose: source-text tests (EncryptionPendingNoticeTests, EstatePostureCallSiteTests) read run and drain in this file by path; they stay here.
//
// macOS-only for the same reason as ServeCommand (AriaMCP / GeniusLocusKit / SQLite are `.macOS(.v15)`).

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import FactExtractionKit
import MootFactExtractorActivation
import Darwin

struct DrainCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "drain",
        abstract: "Finish draining an estate's encode queue, then exit (detached background finisher)."
    )

    @Option(name: .long, help: "Estate to drain: a registered name, or <dir>/<name> for a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        // Own session: a process-group kill aimed at the script that ran this
        // finisher does not reach it mid-batch.
        setsid()
        try await Self.drain(db: db)
    }

    /// The finisher's whole body, apart from the session detach, so a test
    /// can drive it on a temporary estate in-process. `db` is the `--db`
    /// value. Returns once the estate is closed.
    ///
    /// - Parameter settled: Called with the estate record at the instant the
    ///   last line ("duties settled for …") is written. A script stops the
    ///   finisher on that line rather than waiting for the process to exit,
    ///   so the estate must already be closed then; a test observes the
    ///   estate directory at that same instant. `run` passes nil.
    /// - Parameter opened: Called once with the kit right after the estate opens; `run` passes nil.
    static func drain(
        db: String?, settled: (@Sendable (EstateRecord) -> Void)? = nil,
        refreshManifest: (EstateRecord, EstateManifest.Encryption, EstateManifest.Encryption?, Date) throws -> Bool = Self.refreshManifest,
        opened: (@Sendable (GeniusLocusKit) -> Void)? = nil
    ) async throws {
        let now = Date()
        // The catalog resolves `--db` exactly as serve did when it launched us:
        // a registered name, or a transient estate by its directory.
        let estate: EstateRecord
        do {
            estate = try EstateOpen.catalog(selecting: db).active
        } catch {
            Logging.stderr.log("mootx01 drain fatal: \(error)")
            throw ExitCode.failure
        }
        let estateURL = estate.databaseURL
        // Nothing to drain if the estate file does not exist.
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }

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
                command: "drain", error, otherwise: "mootx01 drain fatal: estate encryption key unavailable: \(error)"))
            throw ExitCode.failure
        }
        // Encryption-pending notice (MOOTX01_CLI_SPEC § 5.9): a key exists for this plaintext estate, and it is named before the open.
        for line in EncryptionPendingNotice.commandLines(command: "drain", for: estate) {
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
            Logging.stderr.log("mootx01 drain fatal: \(error)")
            throw ExitCode.failure
        }
        let storage: SQLiteStorage
        do {
            storage = try SQLiteStorage(configuration: configuration)
        } catch {
            Logging.stderr.log("mootx01 drain fatal: SQLite open failed: \(error)")
            throw ExitCode.failure
        }

        let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
        let kit = GeniusLocusKit()
        // The production model-directory resolver, installed before the estate
        // is opened and wired, exactly as `serve` does: `wireGLKSubstores` acts
        // on the manifest's `embedding_provider = "encoder"` by building the
        // span encoder from the active registry row, and it can only find the
        // bundled model through this resolver. Without it the kit's default
        // answers nil for every model id, no span encoder activates, and the
        // span-encode duty below settles at zero paid with its whole debt
        // still owed.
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
        } catch {
            Logging.stderr.log("mootx01 drain fatal: estate open failed: \(error)")
            await storage.close()
            throw ExitCode.failure
        }
        opened?(kit)
        let rootsOwed: Bool
        do {
            try await settle(
                kit: kit, handle: handle, storage: storage, newDatabase: newDatabase,
                estate: estate, encryption: EstateOpenPosture.declaredEncryption(for: encryption),
                declaration: declaration, now: now, refreshManifest: refreshManifest)
            rootsOwed = await DrainRootsCheck.stillOwed(
                kit: kit, handle: handle, clock: { Date() }, log: { Logging.stderr.log($0) })
        } catch {
            await closeEstate(kit: kit, handle: handle, estate: estate)
            throw error
        }
        await closeEstate(kit: kit, handle: handle, estate: estate)
        if rootsOwed {
            Logging.stderr.log("mootx01 drain: roots still owed for \(estate.name)")
            throw ExitCode.failure
        }
        Logging.stderr.log("mootx01 drain: duties settled for estate '\(estate.name)' — estate closed, exiting")
        settled?(estate)
    }
}
#endif
