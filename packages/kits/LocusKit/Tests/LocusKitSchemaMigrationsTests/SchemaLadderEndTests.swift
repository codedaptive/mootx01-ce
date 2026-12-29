import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Testing
import PersistenceKit
@testable import LocusKit

@Suite("Schema ladders end at their declared versions")
struct SchemaLadderEndTests {

    @Test func everyLadderEndsAtItsDeclaredVersion() {
        #expect(locusKitSchemaLadder.map(\.fromVersion) == [10, 19, 20, 21, 22, 23, 24])
        #expect(locusKitSchemaLadder.map(\.toVersion) == [19, 20, 21, 22, 23, 24, 25])
        #expect(locusKitSchemaLadder.last?.toVersion == LocusKitSchema.version)
        let declarations: [(String, SchemaDeclaration)] = [

            ("FactDerivationBindingStore", FactDerivationBindingStore.schemaDeclaration),
            ("FactCanonicalValueStore", FactCanonicalValueStore.schemaDeclaration),
            ("RecallRating", RecallRating.schema),
        ]
        for (name, declaration) in declarations {
            let end = declaration.migrations.map(\.toVersion).max()
            #expect(declaration.ladderEndsAtDeclaredVersion,
                    "\(name): declared \(declaration.version), ladder ends at \(end.map(String.init) ?? "none")")
        }
    }
}
