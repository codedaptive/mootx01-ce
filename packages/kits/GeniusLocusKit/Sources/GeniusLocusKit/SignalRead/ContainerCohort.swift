import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

internal struct ContainerCohort {
    /// Labels the Arctic token set's revision (`SourceSetDigest.revision(label:)`).
    static let arcticRevisionLabel = "arctic"
    var sum: [Float] = []
    var spanCount = 0
    var sourceIDs: [String] = []
    /// Today's Arctic tokens, `"<id>:<parent>:<content version>:<spans>"`, the
    /// same strings the fold digests into `LaneCentroidCheckpoint.arctic`.
    var identities = SourceSetDigest()
    var revision: String { identities.revision(label: Self.arcticRevisionLabel) }
}
