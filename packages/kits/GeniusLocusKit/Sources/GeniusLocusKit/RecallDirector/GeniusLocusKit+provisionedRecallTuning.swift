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
    /// Read the provisioned recall-tuning envelope, or `.default` when the
    /// manifest carries none. Malformed JSON fails quiet to `.default` so
    /// a bad provision degrades to spec constants rather than breaking recall.
    /// Partial JSON (e.g. only `rrf_k` present) is handled by
    /// `RecallTuningManifest`'s custom `Decodable` which fills every absent
    /// key with its spec default.
    /// The manifest row store is RAM-resident, so the per-call read is cheap.
    func provisionedRecallTuning(estate: LocusKit.Estate) async -> RecallTuningManifest {
        guard let json = try? await estate.meta(key: Self.recallTuningMetaKey),
              let data = json.data(using: .utf8),
              let tuning = try? JSONDecoder().decode(RecallTuningManifest.self, from: data)
        else { return .default }
        return tuning
    }
}
