// ManagerLaneCredential.swift
//
// The in-memory manager-lane credential: the verifier's salt and count and the
// derived keys, never the password (S-527 item 1).

import Foundation

/// What moot-mgr holds: the verifier's salt and count and the derived keys; never
/// the password (S-527 item 1). The session token is not part of it: the client
/// holds that beside it (S-573). Memory only; redacted.
struct ManagerLaneCredential: Equatable, Sendable, CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    let salt: Data
    let iterations: Int
    let keys: ManagerLaneKeys

    var description: String { "ManagerLaneCredential(<redacted>)" }
    var debugDescription: String { description }
    var customMirror: Mirror { Mirror(self, children: [:]) }
}
