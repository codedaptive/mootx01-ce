#if os(macOS) && canImport(CoreAI)
import Synchronization

final class CoreAITinyClaimRelease: Sendable {
    private let claim: CoreAITinyLoadClaim
    private let fired = Mutex(false)

    init(claim: CoreAITinyLoadClaim) {
        self.claim = claim
    }

    func callAsFunction() {
        let first = fired.withLock { done in
            defer { done = true }
            return !done
        }
        if first { claim.release() }
    }
}
#endif
