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
    /// The first wing a filter chain names (`.inWing`, at any depth), or nil.
    static func wingScope(_ chain: [LocusKit.Filter]) -> String? {
        for filter in chain {
            switch filter {
            case .inWing(let wing): return wing
            case .all(let inner), .any(let inner):
                if let wing = wingScope(inner) { return wing }
            default: continue
            }
        }
        return nil
    }
}
