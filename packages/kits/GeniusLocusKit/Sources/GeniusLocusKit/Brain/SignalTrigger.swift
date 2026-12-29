import Foundation
import LocusKit

/// How a signal becomes due. Architecture spec §11.3 enumerates the
/// three trigger families: event-driven, interval-driven, and
/// condition-driven.
///
/// `event` and `condition` are accepted by the schedule layer but only
/// `interval` fires automatically from the scheduler's
/// tick. Event and condition triggers are surfaced through
/// `requestFire(_:in:now:)` so the application or a sibling daemon
/// can notify the scheduler; this keeps the scheduler deterministic
/// for the conformance gate without committing to a specific event
/// bus.
public enum SignalTrigger: Sendable {
    /// External event by name. The application notifies the scheduler
    /// when the event occurs.
    case event(name: String)
    /// Periodic, fires every `seconds` interval starting from the
    /// signal's registration time.
    case interval(seconds: TimeInterval)
    /// Condition predicate evaluated on every tick.
    case condition(ConditionPredicate)
}
