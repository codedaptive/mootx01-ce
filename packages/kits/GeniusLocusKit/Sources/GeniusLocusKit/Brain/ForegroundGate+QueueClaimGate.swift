import QueueKit

extension ForegroundGate: QueueClaimGate {
    public func mayClaim() async -> Bool { !isBusy }
}
