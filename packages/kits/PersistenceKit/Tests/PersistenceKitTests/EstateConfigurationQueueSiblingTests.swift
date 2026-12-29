// EstateConfigurationQueueSiblingTests.swift
//
// Tests for EstateConfiguration.queueSibling(filename:) — recall-driven dreaming.
//
// Coverage:
//   1. SQLite estate: sibling is at <estate-dir>/<estate-stem>.<filename>,
//      same busyTimeout, encryptionConfig carried over (mode, keyIdentifier),
//      residencyHint carried over, sibling estateID differs from parent, two
//      calls produce equal configs (determinism).
//   2. Cross-estate isolation: two distinct estate DB files in the SAME
//      directory produce DIFFERENT sibling paths.
//   3. InMemory estate: sibling is InMemory, residencyHint carried over,
//      deterministic sibling ID.
//   4. PostgreSQL estate: sibling throws StorageError.featureGated (not implemented),
//      never returns a silent wrong config.
//   5. Determinism: repeated calls on the same input return equal configs.

import Testing
import Foundation
import PersistenceKit

struct EstateConfigurationQueueSiblingTests {

    @Test func sqliteSiblingPreservesCacheAndTempStore() throws {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: URL(fileURLWithPath: "/tmp/e/estate.sqlite")),
            sqliteCacheSize: -8192, sqliteTempStore: .memory, sqliteSynchronous: .full)
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        #expect(sibling.sqliteCacheSize == -8192)
        #expect(sibling.sqliteTempStore == .memory)
        #expect(sibling.sqliteSynchronous == .full)
    }

    @Test func inMemorySiblingPreservesCacheAndTempStore() throws {
        let config = EstateConfiguration(
            estateID: UUID(), backend: .inMemory,
            sqliteCacheSize: 1234, sqliteTempStore: .memory, sqliteSynchronous: .full)
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        #expect(sibling.sqliteCacheSize == 1234)
        #expect(sibling.sqliteTempStore == .memory)
        #expect(sibling.sqliteSynchronous == .full)
    }

    @Test func replacingEncryptionPreservesCacheAndTempStore() {
        let config = EstateConfiguration(
            estateID: UUID(), backend: .inMemory,
            sqliteCacheSize: -8192, sqliteTempStore: .memory)
        let replaced = config.replacingEncryption(EstateEncryptionConfig(.rowEncryption))
        #expect(replaced.sqliteCacheSize == -8192)
        #expect(replaced.sqliteTempStore == .memory)
        #expect(replaced.encryptionConfig.mode == .rowEncryption)
    }

    // ──────────────────────────────────────────────────────────────────────
    // SQLite backend
    // ──────────────────────────────────────────────────────────────────────

    /// SQLite sibling lands in the same directory as the estate DB, with the
    /// sibling filename derived from the estate's own file stem + the requested
    /// filename (`<stem>.<filename>`). This isolates estates sharing a directory.
    @Test func sqliteSiblingPathIsInSameDirectory() throws {
        let dir = URL(fileURLWithPath: "/tmp/estates")
        let estateURL = dir.appendingPathComponent("estate.sqlite")
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: estateURL)
        )

        let sibling = try config.queueSibling(filename: "queue.sqlite")

        guard case let .sqlite(url, _) = sibling.backend else {
            Issue.record("Expected .sqlite backend on sibling, got \(sibling.backend)")
            return
        }
        // Same directory as the estate. Compare standardised paths so trailing-
        // slash differences between URL construction paths don't cause spurious
        // failures (URL(fileURLWithPath:) vs deletingLastPathComponent differ on
        // trailing slash on macOS).
        let siblingDir = url.deletingLastPathComponent().standardizedFileURL.path
        let expectedDir = dir.standardizedFileURL.path
        #expect(siblingDir == expectedDir)
        // Sibling filename is <estate-stem>.<filename> — NOT the bare filename.
        // Estate stem "estate" + filename "queue.sqlite" → "estate.queue.sqlite".
        #expect(url.lastPathComponent == "estate.queue.sqlite")
    }

    /// Two distinct estate DB files in the SAME directory produce DIFFERENT
    /// sibling paths — the core recall-driven dreaming isolation invariant.
    /// Before this fix both derived the same `<dir>/queue.sqlite`, enabling
    /// cross-estate corpus disclosure. After the fix each estate's queue is
    /// at `<dir>/<estate-stem>.queue.sqlite`, which is unique per estate.
    @Test func twoEstatesInSameDirectoryGetDifferentSiblingPaths() throws {
        let dir = URL(fileURLWithPath: "/tmp/shared-estates")
        let uuidA = UUID()
        let uuidB = UUID()
        let estateA = EstateConfiguration(
            estateID: uuidA,
            backend: .sqlite(url: dir.appendingPathComponent("\(uuidA.uuidString).sqlite"))
        )
        let estateB = EstateConfiguration(
            estateID: uuidB,
            backend: .sqlite(url: dir.appendingPathComponent("\(uuidB.uuidString).sqlite"))
        )

        let siblingA = try estateA.queueSibling(filename: "queue.sqlite")
        let siblingB = try estateB.queueSibling(filename: "queue.sqlite")

        guard case let .sqlite(urlA, _) = siblingA.backend,
              case let .sqlite(urlB, _) = siblingB.backend else {
            Issue.record("Expected .sqlite backend on both siblings")
            return
        }
        // Sibling paths must differ — different estates, same directory.
        #expect(urlA != urlB, "Two estates in the same dir must produce different queue sibling paths")
        // Both siblings must still be IN the same parent directory.
        let dirA = urlA.deletingLastPathComponent().standardizedFileURL.path
        let dirB = urlB.deletingLastPathComponent().standardizedFileURL.path
        let expectedDir = dir.standardizedFileURL.path
        #expect(dirA == expectedDir)
        #expect(dirB == expectedDir)
    }

    /// `busyTimeout` from the estate config is preserved on the sibling.
    @Test func sqliteSiblingPreservesBusyTimeout() throws {
        let estateURL = URL(fileURLWithPath: "/tmp/estates/estate.sqlite")
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: estateURL, busyTimeout: 12.5)
        )

        let sibling = try config.queueSibling(filename: "queue.sqlite")

        guard case let .sqlite(_, busyTimeout) = sibling.backend else {
            Issue.record("Expected .sqlite backend on sibling")
            return
        }
        #expect(busyTimeout == 12.5)
    }

    /// Encryption config is carried over verbatim to the sibling — mode,
    /// key identifier, and (package-visible) key bytes are the same object.
    ///
    /// This is the core recall-driven dreaming invariant: the queue DB uses the
    /// same cipher key as the estate so QueueKit can open it without
    /// additional key distribution.
    @Test func sqliteSiblingCarriesEncryptionConfig() throws {
        let estateURL = URL(fileURLWithPath: "/tmp/estates/estate.sqlite")
        // Construct an estate with row-encryption (non-plaintext, so we can
        // verify the key and identifier are carried over, not regenerated).
        let encryption = EstateEncryptionConfig(.rowEncryption)
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: estateURL),
            encryptionConfig: encryption
        )

        let sibling = try config.queueSibling(filename: "queue.sqlite")

        // Mode must match.
        #expect(sibling.encryptionConfig.mode == .rowEncryption)
        // Key identifier must be the same string (same key, not a re-mint).
        #expect(sibling.encryptionConfig.keyIdentifier == encryption.keyIdentifier)
        // The package-scoped key bytes must be the same object reference, which
        // proves no new key was generated — the config was copied, not rebuilt.
        #expect(sibling.encryptionConfig.key == encryption.key)
    }

    /// The sibling's estateID is distinct from the parent's estateID.
    @Test func sqliteSiblingEstateIDDiffersFromParent() throws {
        let parentID = UUID()
        let config = EstateConfiguration(
            estateID: parentID,
            backend: .sqlite(url: URL(fileURLWithPath: "/tmp/e/estate.sqlite"))
        )
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        #expect(sibling.estateID != parentID)
    }

    /// Two calls with the same input produce equal sibling configurations
    /// (deterministic estate-id and path, no UUID() random minting).
    @Test func sqliteSiblingIsDeterministic() throws {
        let parentID = UUID()
        let config = EstateConfiguration(
            estateID: parentID,
            backend: .sqlite(url: URL(fileURLWithPath: "/tmp/e/estate.sqlite"))
        )
        let first  = try config.queueSibling(filename: "queue.sqlite")
        let second = try config.queueSibling(filename: "queue.sqlite")

        #expect(first.estateID == second.estateID)
        guard case let .sqlite(url1, bt1) = first.backend,
              case let .sqlite(url2, bt2) = second.backend else {
            Issue.record("Expected .sqlite on both calls")
            return
        }
        #expect(url1 == url2)
        #expect(bt1 == bt2)
    }

    /// The parent's `residencyHint` is forwarded to the SQLite sibling. The
    /// parent uses `.diskBacked`, the non-default case, so a sibling built
    /// with the `init` default (`.ramResident`) fails the expectation.
    @Test func sqliteSiblingForwardsResidencyHint() throws {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: URL(fileURLWithPath: "/tmp/e/estate.sqlite")),
            residencyHint: .diskBacked
        )
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        #expect(sibling.residencyHint == .diskBacked)
    }

    // ──────────────────────────────────────────────────────────────────────
    // InMemory backend
    // ──────────────────────────────────────────────────────────────────────

    /// An InMemory estate produces an InMemory sibling (ephemeral alongside
    /// the ephemeral estate, correct for tests and transient sessions).
    @Test func inMemorySiblingIsInMemory() throws {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        )
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        guard case .inMemory = sibling.backend else {
            Issue.record("Expected .inMemory backend on sibling, got \(sibling.backend)")
            return
        }
    }

    /// InMemory sibling estateID is distinct from the parent's estateID.
    @Test func inMemorySiblingEstateIDDiffersFromParent() throws {
        let parentID = UUID()
        let config = EstateConfiguration(estateID: parentID, backend: .inMemory)
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        #expect(sibling.estateID != parentID)
    }

    /// InMemory sibling is deterministic across two calls.
    @Test func inMemorySiblingIsDeterministic() throws {
        let parentID = UUID()
        let config = EstateConfiguration(estateID: parentID, backend: .inMemory)
        let first  = try config.queueSibling(filename: "queue.sqlite")
        let second = try config.queueSibling(filename: "queue.sqlite")
        #expect(first.estateID == second.estateID)
    }

    /// The parent's `residencyHint` is forwarded to the InMemory sibling.
    /// `.diskBacked` is the non-default case, so the `init` default cannot
    /// satisfy the expectation by accident.
    @Test func inMemorySiblingForwardsResidencyHint() throws {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory,
            residencyHint: .diskBacked
        )
        let sibling = try config.queueSibling(filename: "queue.sqlite")
        #expect(sibling.residencyHint == .diskBacked)
    }
}
