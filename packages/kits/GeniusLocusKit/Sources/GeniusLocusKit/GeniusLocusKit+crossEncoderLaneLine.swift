// GeniusLocusKit+crossEncoderLaneLine.swift — GeniusLocusKit
//
// The cross encoder lane-state line (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

extension GeniusLocusKit {

    /// The text of the lane-state line printed when the check ran: lane on or
    /// off with the reason, or nil when no check has run.
    public func crossEncoderLaneLine(for handle: EstateHandle) -> String? {
        let model = CrossEncoderProfile.minilmL6.modelID
        let uuid = handle.estateUUID.uuidString.lowercased()
        switch pairScorers[handle] {
        case .off(let reason)?:
            return "mootx01 cross encoder: estate \(uuid) lane off (\(model) \(reason); off until the model is installed)"
        case .idle?, .loading?, .resident?, .retrying?:
            return "mootx01 cross encoder: estate \(uuid) lane on (\(model) checked, loads on first rerank)"
        case nil:
            return nil
        }
    }
}
