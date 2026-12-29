import Foundation

/// Identity distinguishes a current retry from a superseded attempt for the same source.
final class PendingRetraction: Sendable {
    let sourceID: String
    let attempt: Int
    let delay: Duration
    let deadline: ContinuousClock.Instant

    init(sourceID: String, attempt: Int, delay: Duration) {
        self.sourceID = sourceID
        self.attempt = attempt
        self.delay = delay
        self.deadline = ContinuousClock.now + delay
    }
}
