// PreEncryptionOrphanGuardFixtures.swift
// PreEncryptionOrphanGuardTests setup: planting orphans, opening estates and the refusal checks.

import Testing
import Foundation
import EstateEncryption
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

extension PreEncryptionOrphanGuardTests {

    // MARK: - Fixtures

    func configuration(_ url: URL, _ encryption: EstateEncryptionConfig = .plaintext) -> EstateConfiguration {
        EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), encryptionConfig: encryption)
    }

    func openEstate(_ url: URL, _ encryption: EstateEncryptionConfig = .plaintext) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: configuration(url, encryption))
        try await storage.open(schema: Self.schema)
        return storage
    }

    /// Plants the orphan for `url`: the estate's own name with the migration's
    /// `.pre-encryption` suffix. The caller must have left nothing at `url`.
    func plantAside(of url: URL) throws -> URL {
        let aside = URL(fileURLWithPath: url.path + ".pre-encryption")
        try Self.orphanBytes.write(to: aside)
        return aside
    }

    /// Plants the R-123 state for `url`: a zero-length regular file with one link
    /// at the canonical path, and the aside beside it. The caller must have left
    /// nothing else at `url`.
    func plantZeroLengthCanonicalAndAside(at url: URL) throws -> URL {
        try Data().write(to: url)
        return try plantAside(of: url)
    }

    /// The link count the filesystem reports for the entry at `url`. The R-123
    /// vectors assert it is 1, because the guard covers a zero-length file with one link.
    func linkCount(_ url: URL) throws -> Int? {
        try FileManager.default.attributesOfItem(atPath: url.path)[.referenceCount] as? Int
    }

    /// Asserts that a refused entry point left the planted zero-length state as it
    /// was: the canonical file still has no bytes, and the aside still holds what
    /// was planted.
    func expectZeroLengthCanonicalAndAsideUnchanged(_ url: URL, aside: URL, _ vector: String) throws {
        #expect(try Data(contentsOf: url).isEmpty, "\(vector): the canonical file is still zero bytes")
        #expect(try Data(contentsOf: aside) == Self.orphanBytes, "\(vector): the aside is unchanged")
    }

    /// The guard's refusal text for `url`, from calling the published guard on
    /// the same path. Throws when the guard does not refuse, so a fixture that
    /// is not an orphan fails here, before any assertion about the entry point.
    private func guardText(at url: URL) throws -> String {
        do {
            try EstateEncryptionMigrator.checkPreEncryptionOrphan(at: url)
        } catch {
            return String(describing: error)
        }
        throw FixtureError.guardDidNotRefuse(path: url.path)
    }

    private enum FixtureError: Error {
        case guardDidNotRefuse(path: String)
    }

    /// Runs `body`, which must refuse with `StorageError.backendError` whose
    /// payload contains the guard's own text for `url` and the aside's path. The
    /// payload is read directly: `String(describing:)` on the enum escapes the
    /// apostrophe in the guard's message, so it would never match the raw text.
    /// If `body` does not throw, the entry point let the orphan through and that
    /// is recorded as an issue.
    func expectRefusal(at url: URL, aside: URL, _ vector: String,
                               _ body: () async throws -> Void) async throws {
        let expected = try guardText(at: url)
        do {
            try await body()
            Issue.record("\(vector): the entry point must refuse the orphaned estate, and it did not")
        } catch {
            guard case StorageError.backendError(let text)? = error as? StorageError else {
                Issue.record("\(vector): the refusal must be StorageError.backendError. Got: \(error)")
                return
            }
            #expect(text.contains(expected),
                    "\(vector): the refusal must carry the guard's text. Expected to contain: \(expected). Got: \(text)")
            #expect(text.contains(aside.standardizedFileURL.path),
                    "\(vector): the refusal must name the aside. Got: \(text)")
        }
    }

    /// Runs `body`, which must refuse with `StorageError.backendUnavailable` whose
    /// reason says the estate is not a plaintext SQLite file. Used where no aside is
    /// planted, so the orphan guard does not apply and the plaintext classifier is the
    /// refusal under test. A refusal of any other type, or no refusal, is recorded as an issue.
    func expectNotPlaintextRefusal(_ vector: String,
                                           _ body: () async throws -> Void) async throws {
        do {
            try await body()
            Issue.record("\(vector): the entry point must refuse the zero-length estate with a -wal sibling, and it did not")
        } catch {
            guard case StorageError.backendUnavailable(let reason)? = error as? StorageError else {
                Issue.record("\(vector): the refusal must be StorageError.backendUnavailable. Got: \(error)")
                return
            }
            #expect(reason.contains("is not a plaintext SQLite file"),
                    "\(vector): the refusal must say the estate is not a plaintext SQLite file. Got: \(reason)")
        }
    }

    /// The names in `dir`, without their paths.
    func listing(_ dir: URL) throws -> Set<String> {
        Set(try FileManager.default.contentsOfDirectory(atPath: dir.path))
    }

    func exists(_ url: URL) -> Bool {
        FileManager.default.fileExists(atPath: url.path)
    }

    /// Removes the estate file and its WAL and shared-memory sidecars. The
    /// main file must exist; a sidecar may already be gone after a clean close.
    func removeEstateFiles(_ url: URL) throws {
        try FileManager.default.removeItem(atPath: url.path)
        for suffix in ["-wal", "-shm"] {
            try? FileManager.default.removeItem(atPath: url.path + suffix)
        }
    }

    func val(_ storage: any Storage, _ id: String) async throws -> String? {
        let rows = try await storage.rowStore.query(table: "items",
            where: .eq(Column(table: "items", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil)
        guard case .text(let s)? = rows.first?["val"] else { return nil }
        return s
    }
}
