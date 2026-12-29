import Foundation
import LocusKit

/// Diagnostic emission. Architecture spec §11.1 specifies this class
/// is "not a verb call; surfaced via `signal_status()`." The
/// scheduler retains the report on the signal's record and exposes it
/// through `SignalReport.recentDiagnostics`.
public struct DiagnosticReport: Sendable, Equatable, Codable {
    public let title: String
    public let detail: String
    public let observedAt: Date

    public init(title: String, detail: String, observedAt: Date) {
        self.title = title
        self.detail = detail
        self.observedAt = observedAt
    }
}
