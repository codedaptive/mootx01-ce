import Synchronization

/// Shared with transaction closures so each durable write moves the install
/// fence without an actor hop between the write's return and its revision bump.
final class VectorResidentRevision: Sendable {
    private let state = Mutex<UInt64>(0)

    var value: UInt64 { state.withLock { $0 } }

    func bump() {
        state.withLock { $0 &+= 1 }
    }
}
