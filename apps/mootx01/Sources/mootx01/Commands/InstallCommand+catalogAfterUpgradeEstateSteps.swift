import Foundation
import GeniusLocusKit
import MootEstateOpen

extension InstallCommand {
    /// Open the estate catalog after `mootx01 upgrade`'s pre-catalog estate steps have run.
    static func catalogAfterUpgradeEstateSteps(home: URL, now: Date) async throws -> EstateCatalog {
        try await UpgradeCommand.runPreCatalogEstateSteps(home: home, now: now)
        return try EstateOpen.catalog(selecting: nil)
    }
}
