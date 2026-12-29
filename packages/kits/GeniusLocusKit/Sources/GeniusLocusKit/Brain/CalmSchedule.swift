import Foundation

enum CalmSchedule {
    static let quietSeconds: TimeInterval = 30
    static let maxWaitSeconds: TimeInterval = 600
    static let backoffBaseSeconds: TimeInterval = 30
    static let backoffCapSeconds: TimeInterval = 3600
    static let factChangeCounterKey = "geniuslocuskit.duty.fact_change_counter"

    static func backoffWait(passes: Int) -> TimeInterval {
        let exponent = min(max(passes, 0), 7)
        return min(backoffBaseSeconds * Double(1 << exponent), backoffCapSeconds)
    }

    static func idleStartAllows(lastLeftAt: Date?, queuedAt: Date?, now: Date) -> Bool {
        guard let lastLeftAt else { return true }
        if now.timeIntervalSince(lastLeftAt) >= quietSeconds { return true }
        guard let queuedAt else { return false }
        return now.timeIntervalSince(queuedAt) >= maxWaitSeconds
    }
}
