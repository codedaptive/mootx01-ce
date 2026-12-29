// makeTestHandle.swift
//
// An estate handle over a fixed test manifest; no estate is opened.

import Foundation
@testable import GeniusLocusKit
import LocusKit
import SubstrateTypes
@testable import CognitionKit

func makeTestHandle(
    estateUUID: UUID = UUID(uuidString: "00000000-0000-0000-0000-0000000000A1")!,
    name: String = "test"
) -> EstateHandle {
    let instant = Date(timeIntervalSince1970: 0)
    let manifest = ManifestValues(
        manifestVersion: "v1", schemaVersion: "v1", estateUUID: estateUUID.uuidString,
        estateName: name, ownerIdentifier: "test", latticeCitation: "udc",
        frameworkProfile: "test", frameworkProfileDefinition: "{}", zoomWindowLow: 0,
        zoomWindowHigh: 0, accessPosture: 0, provenanceDefaults: 0, activeStorageMode: 0,
        tablesPresent: "", createdAt: instant, lastModified: instant,
        bitmapLayoutVersion: "v1", provenanceBitmapVersion: "v1",
        federationGroupID: nil, miningPatternsHash: nil, tinyModelID: nil,
        tinyModelTrainingCorpusSize: nil, operationalBitmapLayouts: nil)
    do {
        return try EstateHandle(manifest: manifest)
    } catch {
        preconditionFailure("invalid test manifest: \(error)")
    }
}
