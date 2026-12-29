import Testing
import PersistenceKit
@testable import GeniusLocusKitSchemaMigrations

/// Every schema declaration this target ships has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration.ladderEndsAtDeclaredVersion`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. A new declaration joins this list. Rust twin:
/// `shared_content_migration::ladder_end_tests::every_ladder_ends_at_its_declared_version`.
@Suite("Schema ladders end at their declared versions")
struct SchemaLadderEndTests {

    @Test func everyLadderEndsAtItsDeclaredVersion() {
        let declarations: [(String, SchemaDeclaration)] = [
            ("SharedContentMigrationStore", SharedContentMigrationStore.schemaDeclaration),
            ("SharedContentRetirement", SharedContentRetirement.declaration),
        ]
        for (name, declaration) in declarations {
            let end = declaration.migrations.map(\.toVersion).max()
            #expect(declaration.ladderEndsAtDeclaredVersion,
                    "\(name): declared \(declaration.version), ladder ends at \(end.map(String.init) ?? "none")")
        }
    }
}
