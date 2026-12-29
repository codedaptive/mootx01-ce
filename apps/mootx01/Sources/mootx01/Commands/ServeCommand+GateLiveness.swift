// ServeCommand+GateLiveness.swift
//
// What a resident `mootx01 serve` does when its request gate dies (S-617 item 2,
// S-628): `ResidentLivenessExit` writes the fatal line to stderr and the unified
// log and one last-exit report line to stdout, removes the served estate's pid marker and each opened
// mount's marker, then exits 75 so launchd restarts the serve.

#if os(macOS)
import AriaResident
import Foundation
import MootDaemonProvider

extension ServeCommand {
    /// Installs the serve's gate liveness exit, once, before the transport
    /// starts. Lives here so ServeCommand.swift needs no MootDaemonProvider import.
    @discardableResult
    static func installGateLivenessExit(servedMarker: URL?, mounts: [EstateMount]) -> Bool {
        ResidentLivenessExit.install(gateLivenessExitConfiguration(servedMarker: servedMarker, mounts: mounts))
    }

    /// The serve's liveness-exit configuration: its host name and the markers
    /// `gateLivenessExitMarkers` lists from the served estate and the mounts.
    static func gateLivenessExitConfiguration(
        servedMarker: URL?, mounts: [EstateMount]
    ) -> ResidentLivenessExit.Configuration {
        ResidentLivenessExit.Configuration(
            host: "mootx01 serve",
            markers: gateLivenessExitMarkers(servedMarker: servedMarker, mountMarkers: mounts.map { $0.marker?.url }))
    }

    /// The markers the exit removes: the served estate's (nil when the serve
    /// wrote none), then each mount's that has one, in mount order.
    static func gateLivenessExitMarkers(servedMarker: URL?, mountMarkers: [URL?]) -> [URL] {
        ([servedMarker] + mountMarkers).compactMap { $0 }
    }
}
#endif
