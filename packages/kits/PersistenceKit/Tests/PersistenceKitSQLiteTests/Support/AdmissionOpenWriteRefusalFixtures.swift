// AdmissionOpenWriteRefusalFixtures.swift
// AdmissionOpenTests setup: the estates and checks of the write-refusal cases (B-35).

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

// MARK: - Write-refusal fixtures (S-228 / S-285, B-35)

/// The one-column dataset the write-refusal cases create and append to.
let admissionOpenDatasetSchema = DatasetSchema(columns: [.text("v")])

/// An audit event at a fixed HLC, for the audit-append refusals; a batch passes
/// a distinct `logicalCount` and `rowId` per event.
func fixtureAuditEvent(logicalCount: Int32 = 0, rowId: UUID = UUID()) -> AuditEvent {
    AuditEvent(estateUuid: UUID(), rowId: rowId,
        hlc: HLC(physicalTime: 1_700_000_000_000, logicalCount: logicalCount, nodeID: 7),
        verb: "store", beforeBitmaps: nil, afterBitmaps: (1, 2, 3),
        beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 1, qidPointer: 2), actor: "admission")
}

/// An estate written by an ordinary open, then closed: `markerSchema` migrated
/// (so the internal audit and blob tables exist) and, when `datasetID` is given,
/// that dataset created. The file is in WAL mode (header 02 02).
func ordinaryEstate(at url: URL, keyed: Bool = false, datasetID: UUID? = nil) async throws {
    let storage = try SQLiteStorage(configuration: admissionOpenConfiguration(url, keyed: keyed))
    try await storage.open(schema: markerSchema)
    if let datasetID {
        try await storage.datasetStore.createDataset(id: datasetID, schema: admissionOpenDatasetSchema, indexes: [])
    }
    await storage.close()
}

/// `ordinaryEstate`, then one marker row committed by a raw writer that leaves
/// its frames in `-wal` (SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE), as a crashed
/// writer's would. A write that reached the file, or a close that checkpointed,
/// would change the main file or the `-wal`.
func ordinaryEstateWithWALFrames(at url: URL, keyed: Bool, datasetID: UUID) async throws {
    try await ordinaryEstate(at: url, keyed: keyed, datasetID: datasetID)
    try rawFixture(at: url, keyHex: keyed ? fullDatabaseKeyHex : nil, keepWALFramesOnClose: true, [
        "PRAGMA wal_autocheckpoint = 0",
        "INSERT INTO markers VALUES ('m0', 'fixture')",
    ])
    // 32 bytes is the WAL header alone; more means at least one frame.
    try #require((fileSize(url.path + "-wal") ?? 0) > 32, "precondition: the -wal holds the writer's frames")
}

/// The hashes of the main file and of the `-wal` beside `url` (nil when absent).
func mainAndWALHashes(_ url: URL) throws -> (main: String?, wal: String?) {
    (try sha256(url.path), try sha256(url.path + "-wal"))
}

/// Admits the WAL-frames estate at `url`, runs each write in `writes` before
/// `activate()` and expects the not-activated refusal from each, closes, and
/// expects the main file and the `-wal` byte-identical.
func writesBeforeActivateLeaveMainAndWALUnchanged(
    url: URL, keyed: Bool, writes: [(String, @Sendable (SQLiteStorage) async throws -> Void)]
) async throws {
    let before = try mainAndWALHashes(url)
    let admitted = try #require(try SQLiteStorage.admit(configuration: admissionOpenConfiguration(url, keyed: keyed)))
    #expect(admitted.admittedFileState == (keyed ? .ciphertext : .plaintext(journal: .wal)))
    for (label, write) in writes {
        #expect(await throwsNotActivated("\(label) before activate") { try await write(admitted) })
    }
    await admitted.close()
    let after = try mainAndWALHashes(url)
    #expect(after.main == before.main, "the refused writes must leave the main file byte-identical")
    #expect(after.wal == before.wal, "the refused writes must leave the -wal byte-identical")
}
