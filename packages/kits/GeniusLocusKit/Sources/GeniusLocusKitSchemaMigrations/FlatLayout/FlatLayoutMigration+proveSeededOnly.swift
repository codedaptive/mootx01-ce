#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite

extension FlatLayoutMigration {

    /// Prove whether a catalog candidate holds only the product's seeded charters.
    ///
    /// Refuses non-SQLite records, applies the read-only manifest gate, and
    /// refuses any rollback-journal entry before opening. An absent or empty
    /// database is unreadable, not initialized. An off declaration passes no key
    /// to admission, even for ciphertext. Otherwise plaintext needs no key and
    /// ciphertext uses only its existing custody key, never minting one.
    ///
    /// Opens through SQLite admission without activation, attaches LocusKit
    /// frozen with private in-memory fingerprint storage, checks the seeded
    /// set, and closes. Every drawer must be a default wing's charter hint by
    /// fixed id, every fact and tunnel must have a charter source id, the diary must
    /// be empty, and only default wings' hint rooms may exist.
    ///
    /// Under S-228 Q1, unchanged means the main file and any existing -wal
    /// stay byte-identical; an empty -wal or -shm may appear. A hot-journal
    /// rollback after the journal check is SQLite crash recovery, not a
    /// change by the proof. No catalog file is retired and no key is disposed.
    ///
    /// - Parameters:
    ///   - record: the catalog candidate to inspect; only SQLite is supported.
    ///   - ownerIdentifier: the owner credential for the frozen LocusKit attach.
    ///   - now: the instant the frozen LocusKit attach opens at; it seeds the
    ///     estate clock.
    /// - Returns: `.seededOnly` on proof, or `.refused` with the first foreign
    ///   item or an `.unreadable` reason. Estate-close failures are logged;
    ///   admitted storage is closed on every path.
    package static func proveSeededOnly(record: EstateRecord, ownerIdentifier: String,
                                       now: Date) async -> CandidateProof {
        guard case .sqlite = record.backend else {
            return .refused(.unreadable("the catalog candidate is not a SQLite estate"))
        }
        let storage: SQLiteStorage
        do {
            let manifest = try EstateOpenPosture.manifestEncryption(record)
            // SQLite rolls a hot journal back on the first read. Refuse any
            // entry, including a link or directory, before opening. A journal
            // appearing after this check is SQLite crash recovery under S-228
            // Q1, not a change by the proof.
            var journal = stat()
            if lstat(record.databaseURL.path + "-journal", &journal) == 0 {
                return .refused(.unreadable("a rollback journal sits beside the catalog estate at \(record.databaseURL.path)"))
            }
            let encryption: EstateEncryptionConfig
            switch EstateOpenPosture.fileState(at: record.databaseURL) {
            case .plaintext where manifest == .off, .ciphertext where manifest == .off:
                encryption = .off
            case .plaintext:
                encryption = .plaintext
            case .ciphertext:
                encryption = .fullDatabase(key: try EstateOpenPosture.keychainExistingKey(databaseURL: record.databaseURL))
            case .absent, .empty:
                return .refused(.unreadable("the catalog estate at \(record.databaseURL.path) is absent or empty"))
            }
            guard let admitted = try SQLiteStorage.admit(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: record.databaseURL, busyTimeout: 5),
                encryptionConfig: encryption)) else {
                return .refused(.unreadable("the catalog estate at \(record.databaseURL.path) is absent"))
            }
            storage = admitted
        } catch {
            return .refused(.unreadable(errorText(error)))
        }
        let estate: LocusKit.Estate
        do {
            estate = try await LocusKit.Estate.open(
                storage: storage, owner: OwnerCredentials(ownerIdentifier: ownerIdentifier),
                frozen: true,
                fingerprintStorage: InMemoryStorage(configuration: EstateConfiguration(
                    estateID: UUID(), backend: .inMemory)),
                now: now)
        } catch {
            await storage.close()
            return .refused(.unreadable(errorText(error)))
        }
        await estate.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        let verdict: ReclaimRefusal?
        do {
            verdict = try await seededOnlyVerdict(estate)
        } catch {
            verdict = .unreadable(errorText(error))
        }
        do {
            try await estate.close()
        } catch {
            GLKLog.kit.error("closing the catalog estate after the check: \(errorText(error), privacy: .public)")
        }
        await storage.close()
        return verdict.map { .refused($0) } ?? .seededOnly
    }

    private static func seededOnlyVerdict(_ estate: LocusKit.Estate) async throws -> ReclaimRefusal? {
        let wingNames = Set(LocusKit.defaultWings.map(\.name))
        let charterIDs = Set(LocusKit.defaultWings.indices.map { LocusKit.charterDrawerID(forWingIndex: $0) })
        for room in try await estate.listRooms(in: nil)
        where !wingNames.contains(room.wing) || room.name != LocusKit.hintRoom {
            return .userContent("a room '\(room.wing)/\(room.name)' outside the seeded charter rooms")
        }
        for drawer in try await estate.allDrawers() where !charterIDs.contains(drawer.id) {
            return .userContent("a drawer (\(drawer.id)) that is not a charter hint")
        }
        for fact in try await estate.allKGFacts() where !charterIDs.contains(fact.sourceDrawerID) {
            return .userContent("a fact (\(fact.id)) not derived from a charter hint")
        }
        for tunnel in try await estate.allTunnels()
        where tunnel.sourceDrawerId.map({ !charterIDs.contains($0) }) ?? true {
            return .userContent("a tunnel (\(tunnel.id)) not derived from a charter hint")
        }
        if let entry = try await estate.allDiaryEntries().first {
            return .userContent("a diary entry (\(entry.id))")
        }
        return nil
    }
}

#endif
