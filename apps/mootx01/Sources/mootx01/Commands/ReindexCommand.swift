// ReindexCommand.swift
//
// `mootx01 reindex --lane keyword`: rebuild an estate's keyword (BM25) index
// in place, then exit (GENIUSLOCUSKIT_SPEC § Keyword-only reindex). Every
// indexed drawer's keyword document is re-tokenised from its verbatim text
// plus its ssc_facts supplement (`GeniusLocusKit.reindexKeywords`); no drawer
// is re-imported and no vector is re-encoded, and a second run writes the same
// documents. It is the repair for an estate whose keyword documents were built
// without the supplement.
//
// The estate opens the way `mootx01 upgrade` opens it for a maintenance step
// (the migration chain prepares an existing estate and refuses an unstamped
// one; a zero-length file gets the current layout; corpus wired, nothing
// seeded), inside the same
// resident quiesce: a resident serving this estate keeps the keyword index's
// RAM mirror, which must not go stale under an outside rewrite, so the
// resident is stopped for the pass and restarted after it.
//
// macOS-only for the same reason as DrainCommand (GeniusLocusKit / SQLite are `.macOS(.v15)`).

#if os(macOS)
import Foundation
import ArgumentParser
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import AriaMCP

struct ReindexCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "reindex",
        abstract: "Rebuild an estate's keyword (BM25) index in place, then exit.",
        discussion: """
        Each indexed drawer's keyword document is re-tokenised from its verbatim \
        text plus its ssc_facts supplement; no drawer is re-imported and no vector \
        is re-encoded. Idempotent. The repair for an estate whose keyword documents \
        were built without the supplement.
        """
    )

    /// The lanes `--lane` accepts. `keyword` is the only one: the full derived
    /// rebuild runs through `moot_reindex` and `mootx01 upgrade`.
    static let lanes = ["keyword"]

    @Option(name: .long, help: "The lane to rebuild. keyword is the only lane; the full derived rebuild runs through moot_reindex and mootx01 upgrade.")
    var lane: String

    @Option(name: .long, help: "Estate to reindex: a registered name, or <dir>/<name> for a transient estate. Default: the active estate.")
    var db: String?

    func validate() throws {
        guard Self.lanes.contains(lane) else {
            throw ValidationError("'--lane' must be keyword, got '\(lane)'.")
        }
    }

    func run() async throws {
        let estate: EstateRecord
        do {
            estate = try EstateOpen.catalog(selecting: db).active
        } catch {
            Logging.stderr.log("mootx01 reindex: \(error)")
            throw ExitCode.failure
        }
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else {
            Logging.stderr.log("mootx01 reindex: no estate database at \(estateURL.path)")
            throw ExitCode.failure
        }
        let encryption: EstateEncryptionConfig
        do {
            let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: estate)
            if let declaration = resolved.declaration {
                _ = try EstateOpenPosture.requireRequestedPosture(
                    declared: declaration, for: estate, custody: KeychainEstateKeyCustody())
            }
            encryption = resolved.encryption
        } catch {
            Logging.stderr.log(RequestedPosture.failureLine(
                command: "reindex", error, otherwise: "mootx01 reindex: estate encryption key unavailable: \(error)"))
            throw ExitCode.failure
        }
        let home = FileManager.default.homeDirectoryForCurrentUser
        let now = Date()
        let outcome: Result<(reindexed: Int, missing: Int)?, Error>? = await ResidentDaemonQuiesce.run(
            estatePIDURL: estate.pidURL,
            step: "keyword reindex",
            daemon: .launchd(homeDirectory: home)
        ) { () async -> Result<(reindexed: Int, missing: Int)?, Error> in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption)
                // Read before the storage opens the file: only a zero-length file
                // mints the token that lets the catalog create the current layout.
                let newDatabase = try EstateDatabaseClassifier.sqliteFile(at: estateURL)
                let storage = try SQLiteStorage(configuration: configuration)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier),
                    identityKeyStore: estate.kind == .registered ? nil : InMemoryEstateIdentityKeyStore(),
                    now: now)
                if let newDatabase {
                    try await kit.provisionDefaultEncoderIfAbsent(for: handle)
                    _ = try await GLKMigrationCatalog.createCurrentLayout(
                        kit: kit, handle: handle, newDatabase: newDatabase, now: now)
                } else {
                    _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                }
                // The corpus must be wired for the pass; the wire is idempotent.
                try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
                let report = try await kit.reindexKeywords(handle: handle)
                try await kit.close(handle)
                await storage.close()
                return .success(report.map { (reindexed: $0.reindexed, missing: $0.missing) })
            } catch {
                return .failure(error)
            }
        }
        switch outcome {
        case .none:
            Logging.stderr.log("mootx01 reindex: the resident daemon serving this estate would not stop; nothing was changed")
            throw ExitCode.failure
        case .some(.failure(let error)):
            Logging.stderr.log("mootx01 reindex: keyword reindex failed: \(error)")
            throw ExitCode.failure
        case .some(.success(.none)):
            Logging.stderr.log("mootx01 reindex: estate '\(estate.name)' has no corpus — no keyword index to rebuild")
        case .some(.success(.some(let report))):
            print("mootx01 reindex: keyword index rebuilt for \(report.reindexed) drawer(s); \(report.missing) indexed id(s) without a source record left as they are")
        }
    }
}
#endif
