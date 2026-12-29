import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

/// Wire shape for `mutateCandidate` emissions. `MutationKind` is not
/// Codable (associated values for sensitivity and trust
/// corrections); this struct carries the case tag and any associated
/// payload so the drainer can rebuild the kind.
internal struct MutateCandidatePayload: Sendable, Codable {
    let rowID: RowID
    let kind: MutationKindPayload
}
