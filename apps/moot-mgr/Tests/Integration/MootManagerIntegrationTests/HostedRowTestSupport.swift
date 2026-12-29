import Foundation
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
@testable import MootManager

/// Mint a handle for a hosted test row without opening an estate.
func testEstateHandle(name: String, zoomLow: Int = 1, zoomHigh: Int = 10) throws -> EstateHandle {
    try EstateHandle(manifest: ManifestValues(
        manifestVersion: "v1",
        schemaVersion: "v1",
        estateUUID: UUID().uuidString,
        estateName: name,
        ownerIdentifier: "tests",
        latticeCitation: "udc",
        frameworkProfile: "KnowledgeWork",
        frameworkProfileDefinition: "{}",
        zoomWindowLow: zoomLow,
        zoomWindowHigh: zoomHigh,
        accessPosture: 0,
        provenanceDefaults: 0,
        activeStorageMode: 0,
        tablesPresent: "",
        createdAt: Date(timeIntervalSince1970: 0),
        lastModified: Date(timeIntervalSince1970: 0),
        bitmapLayoutVersion: LocusKit.Estate.expectedBitmapLayoutVersion,
        provenanceBitmapVersion: "v1.0",
        federationGroupID: nil,
        miningPatternsHash: nil,
        tinyModelID: nil,
        tinyModelTrainingCorpusSize: nil,
        operationalBitmapLayouts: nil
    ))
}

/// Record a hosted test row, using in-memory storage when none is supplied.
func hostTestRow(
    _ admin: EstateAdmin, name: String, kind: EstateKind, backend: EstateBackendKind,
    storage: (any Storage)? = nil
) async throws -> String {
    let backing: any Storage
    if let storage {
        backing = storage
    } else {
        backing = try await admin.makeStorage(backend: .inMemory).storage
    }
    return await admin.hostRowForTest(
        handle: try testEstateHandle(name: name), storage: backing, kind: kind, backend: backend)
}
