import Foundation
import PersistenceKit

extension GeniusLocusKitSchema {

    /// The historical composite for the stored ledger version, or nil for current and newer versions.
    static func frozenEstateSchemaDeclaration(storedVersion stored: Int) -> SchemaDeclaration? {
        guard stored < version else { return nil }
        let preTemplateMask = preTemplateMaskEstateSchemaDeclaration
        let preQualityRank = preQualityRankEstateSchemaDeclaration
        if stored < preP06EstateSchemaDeclaration.version { return preP03EstateSchemaDeclaration }
        if stored < preP11EstateSchemaDeclaration.version { return preP06EstateSchemaDeclaration }
        if stored < preP14EstateSchemaDeclaration.version { return preP11EstateSchemaDeclaration }
        if stored < preTemplateMask.version { return preP14EstateSchemaDeclaration }
        if stored < preQualityRank.version { return preTemplateMask }
        return preQualityRank
    }
}
