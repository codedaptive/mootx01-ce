import Testing
import PersistenceKit
import GeniusLocusKit

/// Every schema declaration this target ships has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration.ladderEndsAtDeclaredVersion`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. The historical estate declarations are listed in both forms
/// the capsules migrate to. A new declaration joins this list. Rust twin:
/// `every_ladder_ends_at_its_declared_version (genius-locus-kit)`.
@Suite("Schema ladders end at their declared versions")
struct SchemaLadderEndTests {

    @Test func everyLadderEndsAtItsDeclaredVersion() {
        let declarations: [(String, SchemaDeclaration)] = [
            ("DerivationStore", DerivationStore.schemaDeclaration),
            ("PreferredWorkerStore", PreferredWorkerStore.schemaDeclaration),
            ("EstateFormatStore", EstateFormatStore.schemaDeclaration),
            ("MatrixRecordStore", MatrixRecordStore.schemaDeclaration),
            ("estate", GeniusLocusKitSchema.estateSchemaDeclaration),
            ("preQualityRank", GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration),
            ("preQualityRank historical", GeniusLocusKitSchema.historicalMigrationDeclaration(GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration)),
            ("preTemplateMask", GeniusLocusKitSchema.preTemplateMaskEstateSchemaDeclaration),
            ("preP14", GeniusLocusKitSchema.preP14EstateSchemaDeclaration),
            ("preP14 historical", GeniusLocusKitSchema.historicalMigrationDeclaration(GeniusLocusKitSchema.preP14EstateSchemaDeclaration)),
            ("preP11", GeniusLocusKitSchema.preP11EstateSchemaDeclaration),
            ("preP11 historical", GeniusLocusKitSchema.historicalMigrationDeclaration(GeniusLocusKitSchema.preP11EstateSchemaDeclaration)),
            ("preP06", GeniusLocusKitSchema.preP06EstateSchemaDeclaration),
            ("preP06 historical", GeniusLocusKitSchema.historicalMigrationDeclaration(GeniusLocusKitSchema.preP06EstateSchemaDeclaration)),
            ("preP03", GeniusLocusKitSchema.preP03EstateSchemaDeclaration),
        ]
        for (name, declaration) in declarations {
            let end = declaration.migrations.map(\.toVersion).max()
            #expect(declaration.ladderEndsAtDeclaredVersion,
                    "\(name): declared \(declaration.version), ladder ends at \(end.map(String.init) ?? "none")")
        }
    }
}
