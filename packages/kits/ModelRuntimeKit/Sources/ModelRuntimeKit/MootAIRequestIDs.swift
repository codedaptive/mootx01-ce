#if os(macOS)
import Synchronization

final class MootAIRequestIDs: Sendable {
    private let following = Mutex<UInt64>(1)

    func next() -> UInt64 {
        following.withLock { value in
            defer { value &+= 1 }
            return value
        }
    }
}
#endif
