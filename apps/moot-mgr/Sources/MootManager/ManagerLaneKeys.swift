// ManagerLaneKeys.swift: the keys moot-mgr derives from one SaltedPassword on the manager lane.

import Foundation

/// The keys derived from one SaltedPassword. moot-mgr holds these, never the
/// password (S-527 item 1). Every textual form is redacted.
struct ManagerLaneKeys: Equatable, Sendable, CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    let clientKey: Data
    let storedKey: Data
    let serverKey: Data

    var description: String { "ManagerLaneKeys(<redacted>)" }
    var debugDescription: String { description }
    var customMirror: Mirror { Mirror(self, children: [:]) }
}
