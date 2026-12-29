import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit

/// A room drawer admitted to the topic cohort, before its text is read.
struct RoomTopicCandidate: Sendable {
    let id: String
    let chestID: String
    let state: Int64
    let tier: Int64
}
