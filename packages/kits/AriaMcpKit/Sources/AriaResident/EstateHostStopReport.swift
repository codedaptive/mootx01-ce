// EstateHostStopReport.swift
import Foundation

/// What one `EstateHost.stop()` did.
public struct EstateHostStopReport: Sendable, Equatable {
    /// Worker loops joined, the governor excluded.
    public let workersJoined: Int
    /// Worker loops still live when the close was about to run. The order of
    /// stop makes this 0; the field exists so a regression shows in a report
    /// rather than as a hang.
    public let liveWorkersAtClose: Int
    /// True only when the host closed the estate and the close succeeded. False
    /// for a caller-owned estate (no close is attempted), for an estate that
    /// was already not open, and when the close failed (see `closeError`).
    public let closed: Bool
    /// The close failure, as text, when the host tried to close and the close
    /// threw anything but "already not open"; nil otherwise.
    public let closeError: String?

    /// Creates a report.
    public init(workersJoined: Int, liveWorkersAtClose: Int, closed: Bool, closeError: String?) {
        self.workersJoined = workersJoined
        self.liveWorkersAtClose = liveWorkersAtClose
        self.closed = closed
        self.closeError = closeError
    }
}
