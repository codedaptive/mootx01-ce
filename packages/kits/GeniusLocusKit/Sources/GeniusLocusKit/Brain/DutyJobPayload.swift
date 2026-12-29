import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

/// The job payload: the estate and the duty, so a job read from the queue
/// alone names the work.
struct DutyJobPayload: Codable, Sendable {
    let estateUUID: UUID
    let duty: DutyKind
}
