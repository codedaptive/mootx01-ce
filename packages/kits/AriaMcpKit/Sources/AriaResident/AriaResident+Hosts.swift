// AriaResident+Hosts.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

extension AriaResident {
    /// Whole seconds for a host period given as a `TimeInterval`: rounded up,
    /// at least 1, at most one year. The clamp keeps the `Int` conversion from
    /// trapping on a non-finite or enormous caller value; NaN counts as 1.
    static func wholeSeconds(_ interval: TimeInterval) -> Int {
        guard !interval.isNaN else { return 1 }
        return Int(min(max(interval.rounded(.up), 1), 31_536_000))
    }

    /// Stops every mount host, concurrently, then the default host. Mounts go
    /// first because the default host is the last to hold the shared pieces
    /// (the stats store, the kit) that a mount's workers also use.
    static func stopHosts(mounts: [EstateHost], default defaultHost: EstateHost) async {
        await withTaskGroup(of: Void.self) { group in
            for host in mounts {
                group.addTask { _ = await host.stop() }
            }
        }
        _ = await defaultHost.stop()
    }

    /// The roster the serve's admin listing reads: the default host first, then
    /// each mount host in the order the mounts were given.
    ///
    /// Built here, not inline in `runResidentDaemon`, so a test can pin the
    /// composition without starting a daemon. The default stays first because the
    /// listing puts the default estate first, and each status is a live reader of
    /// its host's duty state, so the roster needs no refresh after the starts.
    ///
    /// - Parameters:
    ///   - defaultHost: The host for the default estate.
    ///   - mountHosts: One host per mount, in mount order. Empty when no mounts run.
    /// - Returns: One status per host, the default first.
    static func residentRoster(
        defaultHost: EstateHost, mountHosts: [EstateHost]
    ) -> [EstateHostStatus] {
        [defaultHost.status] + mountHosts.map(\.status)
    }
}
