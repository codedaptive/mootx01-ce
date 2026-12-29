// UpgradeCommand+quiesceEstate.swift
//
// The estate steps' daemon quiesce: a throwing operation carried through
// the shared nonthrowing quiesce API.

import Foundation
import MootInstallerCore

extension UpgradeCommand {
    /// Carry a throwing operation through the generic nonthrowing quiesce API.
    /// Result is unwrapped only after its restore/cleanup has completed.
    static func quiesceEstate(
        estatePIDURL: URL, step: String, daemon: EstateEncryptionMigrator.DaemonControl,
        work: () async throws -> Void
    ) async throws {
        let result: Result<Void, any Error>? = await ResidentDaemonQuiesce.run(
            estatePIDURL: estatePIDURL, step: step, daemon: daemon
        ) {
            do { return .success(try await work()) }
            catch { return .failure(error) }
        }
        guard let result else { throw StepRefusal.daemonWouldNotStop }
        return try result.get()
    }
}
