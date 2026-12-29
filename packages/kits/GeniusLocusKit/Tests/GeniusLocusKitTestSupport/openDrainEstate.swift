// openDrainEstate.swift
//
// The SQLite GLK estate the duty-drain suites open: captured drawers, the
// span encoder provisioned and a `DrainStubEncoder` registered. Shared by
// the integration suites `DrainCheckpointTests`, `FinisherWALBoundTests` and
// `DutyStreamReclaimTests` and the validation suite `FinisherWALPeakTests`.

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKit

public func openDrainEstate(_ root: URL, drawers: Int, rooms: Int = 10,
                            embeddingModels: [EmbeddingModel] = [.deterministic],
                            now: Date) async throws -> (GeniusLocusKit, EstateHandle) {
    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    let url = root.appendingPathComponent("estate.sqlite")
    let newDatabase = try newEstateDatabase(at: url)
    let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
        backend: .sqlite(url: url), encryptionConfig: .plaintext))
    let kit = GeniusLocusKit()
    let handle = try await kit.provision(newDatabase: newDatabase, storage: storage, owner: OwnerCredentials(ownerIdentifier: "drain-checkpoint"),
        params: EstateProvisionParams(estateName: "Drain checkpoint", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral), embeddingModels: embeddingModels, now: now)
    for start in stride(from: 0, to: drawers, by: 512) {
        _ = try await kit.captureBatch(handle, (start..<min(start + 512, drawers)).map { drainDrawerFrame($0, rooms: rooms) },
                                       now: now.addingTimeInterval(TimeInterval(start)))
    }
    try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(120))
    try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
    await kit.registerSpanEncoder(DrainStubEncoder(), for: handle)
    return (kit, handle)
}
