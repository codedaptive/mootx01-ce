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
    /// Stamp the one FDC estate-wide recalculation floor. The key is fixed at
    /// this typed boundary: callers cannot turn GLK into a general metadata
    /// broker.
    func stampFDCRecalculationFloor(
        _ handle: EstateHandle,
        value: String
    ) async throws {
        try requireMounted(handle, verb: "stampFDCRecalculationFloor")
        let estate = try estate(for: handle)
        do {
            try await estate.setMeta(key: "aria.fdc.recalced_data_version", value: value)
        } catch {
            throw remap(verb: "stampFDCRecalculationFloor", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
