import QueueKit

enum DrainClaimGate {
    static let retryPause: Duration = .milliseconds(200)

    static func refusedPass(_ input: DrainLoopState, lease: DrainLease?) -> (state: DrainLoopState, pause: Duration) {
        var state = input
        if let lease, state.heldLeaseAt != nil {
            lease.release()
            state.heldLeaseAt = nil
        }
        return (state, retryPause)
    }

    static func refuses(_ gate: (any QueueClaimGate)?) async -> Bool {
        guard let gate else { return false }
        return !(await gate.mayClaim())
    }
}
