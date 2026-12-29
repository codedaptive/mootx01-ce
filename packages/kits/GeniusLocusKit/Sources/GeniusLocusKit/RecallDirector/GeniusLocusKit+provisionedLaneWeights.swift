import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Read the provisioned estate-default lane weights, or `[:]` when the
    /// manifest carries none. Malformed JSON fails quiet to `[:]` — a bad
    /// provision must degrade to today's neutral fusion, never break recall.
    /// The manifest row store is RAM-resident, so the per-recall read is a
    /// dictionary hit, not disk I/O.
    func provisionedLaneWeights(estate: LocusKit.Estate) async -> [String: Float] {
        guard let json = try? await estate.meta(key: Self.laneWeightsMetaKey),
              let data = json.data(using: .utf8),
              let map = try? JSONDecoder().decode([String: Float].self, from: data)
        else { return [:] }
        return map
    }
}
