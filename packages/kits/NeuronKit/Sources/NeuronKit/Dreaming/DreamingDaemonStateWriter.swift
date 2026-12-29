/// Writes the daemon's cycle state through a `DreamingPolicyStore`, skipping a
/// write when the state equals the last one the store accepted.
///
/// Saves run one at a time, in the order they started: a save that arrives
/// while another is in flight waits for it, then compares against the state
/// that save left. Without this, actor reentrancy at the store `await` would
/// let two writes overlap and could leave `lastSaved` naming a state the
/// store does not hold.
actor DreamingDaemonStateWriter {
    private let store: any DreamingPolicyStore
    /// The state the store last accepted (or the state it was loaded from).
    private var lastSaved: DreamingDaemonState?
    /// True while a save holds the write turn.
    private var writing = false
    /// Saves waiting for the write turn, first come first served.
    private var waiting: [CheckedContinuation<Void, Never>] = []

    init(store: any DreamingPolicyStore) {
        self.store = store
    }

    /// Record `state` as what the store already holds, so saving the same
    /// state again writes nothing.
    func restored(_ state: DreamingDaemonState) {
        lastSaved = state
    }

    /// Number of saves waiting for the write turn. Exposed to `@testable`
    /// tests so they can prove a second save queues behind one in flight.
    func queuedSaveCount_testOnly() -> Int {
        waiting.count
    }

    /// Persist `state` unless it equals the last saved state. `lastSaved`
    /// advances only after the store returns without throwing; a store error
    /// propagates unchanged and the next save of the same state tries again.
    func save(_ state: DreamingDaemonState) async throws {
        if writing {
            await withCheckedContinuation { waiting.append($0) }
        } else {
            writing = true
        }
        // Hand the turn straight to the next waiter so no later arrival can
        // slip in between.
        defer {
            if waiting.isEmpty {
                writing = false
            } else {
                waiting.removeFirst().resume()
            }
        }
        guard state != lastSaved else { return }
        try await store.saveDaemonState(state)
        lastSaved = state
    }
}
