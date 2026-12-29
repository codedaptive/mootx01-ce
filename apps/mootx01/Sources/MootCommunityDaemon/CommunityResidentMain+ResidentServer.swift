// CommunityResidentMain+ResidentServer.swift
// The resident HTTPServer over a host roster and the serve closure the runner calls.

import Foundation
import AriaResident
import AriaMCP
import MootDaemonProvider
import MootProductIdentity
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
#if canImport(Security)
import Security
#endif

extension CommunityResidentMain {
    /// Build the resident's HTTPServer over a host roster.
    ///
    /// The resident's dispatcher is community-only, so it has no tooling. The
    /// first-party `mootx01/host/hosted-estates` method therefore answers from
    /// `estateHosts` and `estateKit`. With an empty roster that method answers its
    /// sealed "Hosted estates unavailable" error, never an empty listing.
    ///
    /// The production resident reaches this through `residentServe`, inside the
    /// serve closure that `AriaResident.runResidentDaemon` calls with the roster.
    /// mootx01-daemon-contract-host calls it directly with an empty roster, because it
    /// never runs `AriaResident.runResidentDaemon` and so has no host roster. It is
    /// public because that host is a separate module.
    ///
    /// - Parameters:
    ///   - dispatcher: The community-only dispatcher the server routes calls to.
    ///   - port: The configured listen port. `bind()` uses it; `serve(withFD:)`
    ///     serves the descriptor it is given and does not read it.
    ///   - firstPartyAuth: The authenticated first-party lane's auth server.
    ///   - applicationService: The first-party application service, or nil when none is configured.
    ///   - estateHosts: One status per host, the default host first.
    ///   - estateKit: The kit the rostered estates are open in.
    ///   - managerSetupWindowOpener: What the first-party
    ///     `mootx01/manager/open-setup-window` method calls, or nil for no manager lane.
    public static func makeResidentServer(
        dispatcher: ARIA_MCPDispatcher,
        port: UInt16,
        firstPartyAuth: FirstPartyAuthServer,
        applicationService: (any FirstPartyApplicationService)?,
        estateHosts: [EstateHostStatus],
        estateKit: GeniusLocusKit?,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil
    ) -> HTTPServer {
        HTTPServer(
            dispatcher: dispatcher,
            port: port,
            firstPartyAuth: firstPartyAuth,
            applicationService: applicationService,
            estateHosts: estateHosts,
            estateKit: estateKit,
            managerSetupWindowOpener: managerSetupWindowOpener
        )
    }

    /// The serve closure the production resident hands `AriaResident.runResidentDaemon`.
    ///
    /// The runner calls the closure with the host roster once its estate hosts have
    /// started. The closure builds the HTTPServer over that roster with
    /// `makeResidentServer` and serves the listener that `runProduction` step 1
    /// pre-bound. Building the server here, not before the runner starts, is what
    /// lets the hosted-estates method answer the roster the runner started.
    ///
    /// The closure first installs the gate liveness exit, so it runs once per resident
    /// run, before serving. With a gate, it then starts the manager lane listener over
    /// the same roster and stops it once serve returns; the gate is also the server's
    /// manager setup window opener.
    ///
    /// - Parameters:
    ///   - dispatcher: The community-only dispatcher the server routes calls to.
    ///   - port: The configured listen port, passed through to `makeResidentServer`.
    ///   - firstPartyAuth: The authenticated first-party lane's auth server.
    ///   - applicationService: The first-party application service, or nil when none is configured.
    ///   - estateKit: The kit the rostered estates are open in.
    ///   - listenFD: The bound, listening descriptor from the pre-bind step.
    ///   - managerLaneGate: The manager lane's password gate, or nil for no manager lane.
    static func residentServe(
        dispatcher: ARIA_MCPDispatcher,
        port: UInt16,
        firstPartyAuth: FirstPartyAuthServer,
        applicationService: (any FirstPartyApplicationService)?,
        estateKit: GeniusLocusKit,
        listenFD: Int32,
        managerLaneGate: ManagerLaneGate? = nil
    ) -> @Sendable ([EstateHostStatus]) async throws -> Void {
        { roster in
            CommunityResidentMain.installGateLivenessExit()
            var managerLane: ManagerLaneListener?
            if let managerLaneGate {
                managerLane = await startManagerLane(
                    gate: managerLaneGate, dispatcher: dispatcher, firstPartyAuth: firstPartyAuth,
                    estateKit: estateKit, roster: roster)
            }
            let server = CommunityResidentMain.makeResidentServer(
                dispatcher: dispatcher,
                port: port,
                firstPartyAuth: firstPartyAuth,
                applicationService: applicationService,
                estateHosts: roster,
                estateKit: estateKit,
                managerSetupWindowOpener: managerLaneGate
            )
            await server.serve(withFD: listenFD)
            await managerLane?.stop()
        }
    }
}
