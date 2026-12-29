// PreEncryptionOrphanGuardTests+ZeroLength.swift
// PreEncryptionOrphanGuardTests: the zero-length canonical file vectors V11-V21 (R-123).

import Testing
import Foundation
import EstateEncryption
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

extension PreEncryptionOrphanGuardTests {

    // MARK: - Zero-length canonical estate file (R-123)

    /// V11 (R-123): a plaintext open of a zero-length estate file with the aside
    /// beside it is refused with the guard's text. SQLite would open the zero-length
    /// file as a new, empty estate, which strands the aside's data at the canonical
    /// path. The refusal leaves the zero-length file and the aside unchanged and
    /// creates nothing else.
    @Test func v11OpenZeroLengthEstatePlaintextIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v11")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: url)

        try await expectRefusal(at: url, aside: aside, "V11") {
            _ = try SQLiteStorage(configuration: configuration(url))
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V11")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, aside.lastPathComponent], "the directory is unchanged")
    }

    /// V12 (R-123): the same zero-length estate and aside under a full-database
    /// key. The file classifies as empty, so the keyed open would otherwise write
    /// the key into a new estate at the canonical path. The refusal comes first,
    /// and nothing is keyed or written.
    @Test func v12OpenZeroLengthEstateFullDatabaseIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v12")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: url)

        try await expectRefusal(at: url, aside: aside, "V12") {
            _ = try SQLiteStorage(configuration: configuration(url, .fullDatabase(key: Self.key)))
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V12")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, aside.lastPathComponent], "the directory is unchanged")
    }

    /// V13 (R-123): the same zero-length estate and aside under row encryption.
    /// The row-encryption config has no whole-file key, so the refusal comes from
    /// the connection open, as in V2. The zero-length file and the aside are unchanged.
    @Test func v13OpenZeroLengthEstateRowEncryptionIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v13")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: url)

        try await expectRefusal(at: url, aside: aside, "V13") {
            _ = try SQLiteStorage(configuration: configuration(url, EstateEncryptionConfig(.rowEncryption)))
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V13")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, aside.lastPathComponent], "the directory is unchanged")
    }

    /// V14 (R-123): an estate that was open is closed, its files are removed, and
    /// a zero-length file with the aside beside it is left at the canonical path.
    /// The reopen (the post-VACUUM path) is refused with the guard's text. The
    /// zero-length file is not opened as a new database.
    @Test func v14ReopenZeroLengthEstateAfterCloseIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v14")
        let url = dir.appendingPathComponent("estate.sqlite")
        let storage = try await openEstate(url)
        await storage.close()
        // The backend actor owns the connection; reading the `let` takes an actor hop.
        let connection = await storage.backend.connection
        defer { connection.close() }

        try removeEstateFiles(url)
        let aside = try plantZeroLengthCanonicalAndAside(at: url)

        try await expectRefusal(at: url, aside: aside, "V14") {
            try connection.reopen()
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V14")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, aside.lastPathComponent], "the directory is unchanged")
    }

    /// V15 (R-123): the V14 setup through the geometry-normalization reopen, which
    /// has its own SQLiteOpen.sqliteOpenV2 call. The guard runs before that call, so the
    /// zero-length file is not opened, and the aside is unchanged.
    @Test func v15GeometryReopenZeroLengthEstateAfterCloseIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v15")
        let url = dir.appendingPathComponent("estate.sqlite")
        let storage = try await openEstate(url)
        await storage.close()
        // The backend actor owns the connection; reading the `let` takes an actor hop.
        let connection = await storage.backend.connection
        defer { connection.close() }

        try removeEstateFiles(url)
        let aside = try plantZeroLengthCanonicalAndAside(at: url)

        try await expectRefusal(at: url, aside: aside, "V15") {
            try connection.reopenAfterGeometrySwap()
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V15")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, aside.lastPathComponent], "the directory is unchanged")
    }

    /// V16 (R-123): a zero-length shard file with the aside beside it. The shard's
    /// exclusive create would also fail on this name, because the file exists, but
    /// that failure is a bare file-exists error. The guard runs first and refuses
    /// with its own text, which `expectRefusal` requires. The shard file and the
    /// aside are unchanged.
    @Test func v16ShardCreateOverZeroLengthOrphanIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v16")
        let shardURL = dir.appendingPathComponent("shard.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: shardURL)
        let estateConfig = configuration(dir.appendingPathComponent("estate.sqlite"))

        try await expectRefusal(at: shardURL, aside: aside, "V16") {
            _ = try SQLiteShard(url: shardURL, configuration: estateConfig)
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(shardURL, aside: aside, "V16")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [shardURL.lastPathComponent, aside.lastPathComponent], "the directory is unchanged")
    }

    /// V17 (R-123): a merge of a zero-length shard path with the aside beside it is
    /// refused before the ATTACH. Without the guard the ATTACH would open the
    /// zero-length file as an empty shard, and the copy would then fail on a missing
    /// table with a different error. The shard file and the aside are unchanged, and
    /// no other shard file was created.
    @Test func v17MergeZeroLengthOrphanShardIsRefusedAndNotAttached() async throws {
        let dir = try PersistenceScratchDirectory.directory("v17")
        let estate = try await openEstate(dir.appendingPathComponent("estate.sqlite"))
        let shardURL = dir.appendingPathComponent("estate.shard.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: shardURL)

        try await expectRefusal(at: shardURL, aside: aside, "V17") {
            try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(shardURL, aside: aside, "V17")
        let shardNames = try listing(dir).filter { $0.hasPrefix("estate.shard") }
        #expect(shardNames == [shardURL.lastPathComponent, aside.lastPathComponent],
                "no shard file was created beside the aside")
        await estate.close()
    }

    /// V18 (R-123): a keyed open of a zero-length canonical file with one link and
    /// a non-empty `-wal` sibling, with the aside beside it. The classifier reads the
    /// sibling as holding data, so the keyed open reaches the connection, where the
    /// guard refuses. The guard ignores `-wal` (R-92), so the sibling is never read
    /// for the decision, and its bytes must be unchanged afterwards.
    @Test func v18KeyedOpenZeroLengthEstateWithWalSiblingIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v18")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: url)
        let wal = URL(fileURLWithPath: url.path + "-wal")
        let walBytes = Data("wal frames".utf8)
        try walBytes.write(to: wal)
        // The precondition for the case R-123 covers: the canonical file has one link.
        #expect(try linkCount(url) == 1, "the canonical file has one link")

        try await expectRefusal(at: url, aside: aside, "V18") {
            _ = try SQLiteStorage(configuration: configuration(url, .fullDatabase(key: Self.key)))
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V18")
        #expect(try Data(contentsOf: wal) == walBytes, "the -wal sibling is unchanged")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, wal.lastPathComponent, aside.lastPathComponent],
                "the directory is unchanged")
    }

    // MARK: - Control: zero-length estate with no aside (R-123)

    /// V19 (control, R-123): a zero-length estate file with no aside beside it is
    /// an empty estate, not an orphan. The guard does not refuse it, the open
    /// creates a new estate there, and the row written to it reads back.
    @Test func v19ControlZeroLengthEstateWithoutAsideOpens() async throws {
        let dir = try PersistenceScratchDirectory.directory("v19")
        let url = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: url)

        // The published guard must not refuse with no aside. A refusal throws here
        // and fails the test with the guard's own error.
        try EstateEncryptionMigrator.checkPreEncryptionOrphan(at: url)

        let storage = try await openEstate(url)
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("z"), "val": .text("fresh")])
        #expect(try await val(storage, "z") == "fresh", "the zero-length estate opens as a new estate")
        await storage.close()
    }

    // MARK: - Zero-length canonical estate with a non-empty -wal sibling (R-123)

    /// V20 (R-93, R-123): a plaintext open of a zero-length canonical estate with one
    /// link, a non-empty `-wal` sibling, and the aside beside it. The classifier reads
    /// the sibling as holding data, so the file classes as ciphertext rather than empty.
    /// A plaintext open has no key to apply, so the guard is the only thing standing
    /// between this input and a new estate beside the aside. The guard must refuse
    /// before the not-a-plaintext-file refusal in `SQLiteStorage.init` (after the R-55 check), with its own text naming the
    /// aside, because the aside holds the only copy of the estate. The guard ignores
    /// `-wal` (R-92). The canonical file, the `-wal` bytes, and the aside are unchanged,
    /// and nothing else is created.
    /// Parity pin: the Rust port must refuse this same input (plaintext config,
    /// zero-length canonical, non-empty `-wal`, aside) with the same guard text and
    /// leave the same bytes. The Rust vector of the same input is V19 in
    /// `preencryption_orphan_guard_tests/empty_open.rs`.
    @Test func v20PlaintextOpenZeroLengthEstateWithWalSiblingIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v20")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantZeroLengthCanonicalAndAside(at: url)
        let wal = URL(fileURLWithPath: url.path + "-wal")
        let walBytes = Data("wal frames".utf8)
        try walBytes.write(to: wal)
        // The precondition for the case R-123 covers: the canonical file has one link.
        #expect(try linkCount(url) == 1, "the canonical file has one link")

        try await expectRefusal(at: url, aside: aside, "V20") {
            _ = try SQLiteStorage(configuration: configuration(url))
        }
        try expectZeroLengthCanonicalAndAsideUnchanged(url, aside: aside, "V20")
        #expect(try Data(contentsOf: wal) == walBytes, "the -wal sibling is unchanged")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, wal.lastPathComponent, aside.lastPathComponent],
                "the directory is unchanged")
    }

    /// V21 (control, R-123): the V20 input without the aside. The orphan guard does not
    /// apply, so the refusal comes from the plaintext classifier in `SQLiteStorage.init`:
    /// the zero-length canonical file with a non-empty `-wal` sibling classes as
    /// ciphertext, and a plaintext open with no key is refused as not a plaintext SQLite
    /// file. The refusal is `backendUnavailable`, not a guard refusal. Nothing is created
    /// or altered: the canonical file, the `-wal` bytes, and the directory listing are as planted.
    @Test func v21ControlPlaintextZeroLengthEstateWithWalSiblingNoAsideIsRefusedAsNotPlaintext() async throws {
        let dir = try PersistenceScratchDirectory.directory("v21")
        let url = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: url)
        let wal = URL(fileURLWithPath: url.path + "-wal")
        let walBytes = Data("wal frames".utf8)
        try walBytes.write(to: wal)
        // The precondition for the case R-123 covers: the canonical file has one link.
        #expect(try linkCount(url) == 1, "the canonical file has one link")

        try await expectNotPlaintextRefusal("V21") {
            _ = try SQLiteStorage(configuration: configuration(url))
        }
        #expect(try Data(contentsOf: url).isEmpty, "V21: the canonical file is still zero bytes")
        #expect(try Data(contentsOf: wal) == walBytes, "V21: the -wal sibling is unchanged")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [url.lastPathComponent, wal.lastPathComponent], "the directory is unchanged")
    }
}
