import Foundation
import MootInstallerCore
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    /// Run the estate steps that must finish before the estate catalog opens: the adoption of a
    /// 1.0.x flat estate, on macOS. Does nothing when no flat estate is present.
    static func runPreCatalogEstateSteps(home: URL, now: Date) async throws {
        #if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG && os(macOS)
        guard FlatLayoutStep.pending() else { return }
        try await runEstateSteps([.flatLayoutAdoption]) { _ in
            let result: Result<Void, any Error>? = await ResidentDaemonQuiesce.run(
                residentServes: true, step: "estate layout migration",
                daemon: .launchd(homeDirectory: home)
            ) {
                do { return .success(try await FlatLayoutStep.adopt(admission: mintSchemaUpgradeAdmission(), now: now)) }
                catch { return .failure(error) }
            }
            guard let result else { throw StepRefusal.daemonWouldNotStop }
            try result.get()
        }
        #endif
    }
}
