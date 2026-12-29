import Foundation
import QueueKit

public final class StandInClaimGate: QueueClaimGate, @unchecked Sendable {
    private let lock = NSLock()
    private var answer: Bool
    private var count = 0

    public init(open: Bool) { answer = open }

    public var asks: Int { lock.withLock { count } }

    public func setOpen(_ open: Bool) { lock.withLock { answer = open } }

    public func mayClaim() async -> Bool {
        lock.withLock {
            count += 1
            return answer
        }
    }
}
