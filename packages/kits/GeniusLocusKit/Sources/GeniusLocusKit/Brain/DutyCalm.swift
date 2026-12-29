import Foundation
import SubstrateTypes

struct DutyCalm: Sendable, Equatable {
    var settledCursor: HLC?
    var settledCounter: Int64
    var noProgressPasses: Int
    var nextAttemptAt: Date?
}
