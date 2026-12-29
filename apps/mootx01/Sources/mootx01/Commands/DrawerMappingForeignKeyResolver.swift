import Foundation
import LocusKitSchemaMigrations
import VaultKit

struct DrawerMappingForeignKeyResolver: KGFactForeignKeyResolver {
    func lineageID(forStableSourceKey key: String) -> UUID {
        DrawerMapping.lineageID(forStableSourceKey: key)
    }
}
