// UpgradeCommand+runEstatePhase.swift
//
// The estate route phase the CLI and the behavioral gates both call.

import Foundation
import MootInstallerCore

extension UpgradeCommand {
    /// The same route phase is called by the CLI and the injected behavioral gates.
    /// `finding` explains a not-serving decision in the line the hold prints.
    static func runEstatePhase(
        route: EstateRoute, residentServes: Bool, finding: ResidentFinding? = nil,
        daemon: EstateEncryptionMigrator.DaemonControl,
        perform: (EstateStep) async throws -> Void
    ) async throws {
        let result: Result<Void, any Error>? = await ResidentDaemonQuiesce.hold(
            residentServes: residentServes, finding: finding, daemon: daemon
        ) {
            do { return .success(try await runEstateSteps(route.order, perform: perform)) }
            catch { return .failure(error) }
        }
        guard let result else {
            throw UpgradeFailure.estateStep(.estateQuiesce, cause: .refused(.daemonWouldNotStop))
        }
        try result.get()
    }
}
