import GeniusLocusKit
import MootEstateOpen

extension UpgradeCommand {
    static func clearPlaintextDeclarationBeforeKey(estate: EstateRecord) throws -> Bool {
        let catalog = try EstateOpen.catalog(selecting: nil)
        return try EstateOpenPosture.clearPlaintextDeclaration(of: estate, in: catalog)
    }
}
