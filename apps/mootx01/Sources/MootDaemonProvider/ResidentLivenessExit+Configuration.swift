// ResidentLivenessExit+Configuration.swift
//
// What one resident host does when its request gate dies: the name its fatal
// line carries and the marker files it removes before exit.

import Foundation

extension ResidentLivenessExit {
    /// One host's liveness exit: its name in the fatal line and the markers it
    /// removes.
    public struct Configuration: Sendable {
        /// The host's name, the fatal line's prefix.
        public let host: String
        /// The marker files the host holds (the serve's estate.pid and each
        /// opened mount's marker; the daemon's manager-lane.port, S-684),
        /// removed before exit, in order. `exit` skips the hosts' own cleanup,
        /// so a file left here would name a dead resident. The daemon's
        /// first-party descriptor is not listed: only `provider.shutdown`
        /// removes it, the exit skips that, and the restarted provider
        /// republishes it.
        public let markers: [URL]

        public init(host: String, markers: [URL]) {
            self.host = host
            self.markers = markers
        }
    }
}
