// CommunityResidentMain+GateLiveness.swift
//
// What `mootx01-daemon resident` does when its request gate dies (S-617 item 2,
// S-628): `ResidentLivenessExit` writes the fatal line to stderr and the unified
// log, writes one last-exit report line to stdout (launchd sends it to the
// provider log, where `ProviderLastExit.parse` reads it), removes the daemon's
// manager-lane.port, and exits 75 so launchd restarts the daemon.

import Foundation
import GeniusLocusKit
import MootDaemonProvider

extension CommunityResidentMain {
    /// The daemon's liveness-exit configuration. The exit removes the marker
    /// files listed: this host holds no estate.pid, and it holds
    /// manager-lane.port in `portFileDirectory`, the directory the manager
    /// lane publishes into. Removing a file that is not there is silent, so a
    /// lane that never started is fine. The daemon's first-party descriptor is
    /// not removed by the exit (only `provider.shutdown` removes it); the
    /// restarted provider republishes it.
    static func gateLivenessExitConfiguration(portFileDirectory: URL) -> ResidentLivenessExit.Configuration {
        ResidentLivenessExit.Configuration(
            host: host,
            markers: [portFileDirectory.appendingPathComponent(ManagerLaneListener.portFileName)])
    }

    /// Installs the daemon's gate liveness exit over the configuration
    /// directory read now, so a task-local
    /// `EstateCatalog.$scopedConfigurationDirectory` applies, as it does to
    /// `startManagerLane`. Returns AriaMcpKit's answer: false when a reporter
    /// was already installed.
    @discardableResult
    static func installGateLivenessExit() -> Bool {
        ResidentLivenessExit.install(
            gateLivenessExitConfiguration(portFileDirectory: EstateCatalog.configurationDirectory))
    }
}
