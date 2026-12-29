import Foundation
import LocusKit
import ServingLib

/// One dispatch's event-time window. `start_date` and
/// `end_date` are universal front-door arguments: the chain registry strips
/// them before the strict decoder sees any operation's arguments and parks
/// the parsed window here. Task-local ownership prevents session bleed and
/// keeps concurrently suspended Swift calls independent, the same shape as
/// `AriaV2ChestDiversity`.
///
/// The window is a FILTER, never a weight: the row-returning operations
/// (search, the recall verbs, the list verb, fact search and fact timeline,
/// and the row-returning lenses) AND it into their frame as
/// `.eventAfter` / `.eventBefore` before the fetch, so a row whose event
/// time falls outside the window is never a candidate. Writes, status,
/// help, dreaming, reindex and the synthesis lenses ignore it.
///
/// A malformed or inverted bound is NOT fail-open: a silently dropped date
/// filter would hand the AI rows it asked to exclude. The door cannot refuse
/// (a transform hook's error is contained by the chain), so the parse
/// outcome is parked here and the first row-returning seam that reads it
/// throws `invalid_argument`. An operation that never reads the window
/// (a write, status, help) is unaffected by a malformed value, which is the
/// documented "applied to row-returning verbs only" contract.
actor AriaV2EventWindowCall {
    var state: AriaV2EventWindow.State = .absent
    func configure(start: JSONValue?, end: JSONValue?) {
        state = AriaV2EventWindow.parse(start: start, end: end)
    }
}
