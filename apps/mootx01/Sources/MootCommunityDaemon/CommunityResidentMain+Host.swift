// CommunityResidentMain+Host.swift
//
// The one place the resident daemon's host name is written, so the lines that
// name it (`FrozenResidentRefusal` and the gate liveness exit) always agree.

extension CommunityResidentMain {
    /// The name the resident daemon gives itself as host in the lines it
    /// prints: the frozen-posture refusal and the gate liveness exit.
    static let host = "mootx01-daemon resident"
}
