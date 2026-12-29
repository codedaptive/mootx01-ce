import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    static var factWorkStream: StreamID { StreamID(rawValue: "fact-extraction-checkpoints") }
    static func factWorkID(_ sourceID: String) -> JobID {
        JobID(rawValue: String(factSourceDigest("fact-work-v1|" + sourceID).prefix(32)))
    }
}
