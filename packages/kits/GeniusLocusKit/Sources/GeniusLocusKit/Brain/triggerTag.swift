import Foundation
import LocusKit

/// Stable string for a trigger's kind, surfaced in `SignalReport.triggerTag`
/// so reports stay Codable without leaking the closure-bearing
/// `SignalTrigger` shape itself.
internal func triggerTag(_ trigger: SignalTrigger) -> String {
    switch trigger {
    case .event: return "event"
    case .interval: return "interval"
    case .condition: return "condition"
    }
}
