import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Capture a typed dataset handle through the mounted estate addressed by
    /// `handle`. The contract takes only a UDC code; facets and QIDs are not
    /// carried. LocusKit owns dataset payload, bitmap, and capture timestamp construction.
    ///
    /// - Parameter now: the caller's instant (SPEC I-8), passed to LocusKit
    ///   as the capture instant.
    @discardableResult
    func captureDatasetHandle(
        _ handle: EstateHandle,
        datasetId: UUID,
        columns: [DatasetColumnSummary],
        rowCount: Int,
        sourceDescription: String,
        wing: String? = nil,
        room: String,
        addedBy: String,
        sensitivity: AdjectiveSensitivity = .normal,
        udcCode: String,
        now: Date
    ) async throws -> Drawer {
        try requireMounted(handle, verb: "captureDatasetHandle")
        let estate = try estate(for: handle)
        do {
            return try await estate.captureDatasetHandle(
                datasetId: datasetId, columns: columns, rowCount: rowCount,
                sourceDescription: sourceDescription, wing: wing, room: room,
                addedBy: addedBy, sensitivity: sensitivity, latticeAnchor: .udc(udcCode), now: now)
        } catch {
            throw remap(verb: "captureDatasetHandle", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
