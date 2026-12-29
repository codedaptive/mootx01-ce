import Foundation

struct TopologySnapshotDutyOutcome: Sendable, Equatable {
    let token: TopologyInputsToken
    let inputsReadAt: Date?
}
