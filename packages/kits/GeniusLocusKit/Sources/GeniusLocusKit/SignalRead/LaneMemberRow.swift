import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

/// One member source of one lane, in the `p05-container-members` stream under
/// `"<sourceID>|<lane key>"`. Source ids come first so every lane a source
/// sits in is one prefix read (`"<sourceID>|"`), which is how a moved or
/// removed drawer finds the containers its current ancestry no longer names.
internal struct LaneMemberRow: Codable {
    let incarnation: Int64
    let contribution: IncrementalCentroid.Contribution
    let arcticToken: String?
    static func id(sourceID: String, laneKey: String) -> String { sourceID + "|" + laneKey }
    static func prefix(sourceID: String) -> String { sourceID + "|" }
}
