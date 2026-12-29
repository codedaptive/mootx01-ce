import CorpusKitSchemaMigrations
import PersistenceKit
import Testing

@Suite("Legacy profile ladders")
struct LegacyProfileLadderEndTests {
#if CORPUSKIT_STANDALONE_PASSAGES
    @Test(arguments: [
        (CorpusSchemaLegacyProfiles.attached, [15, 16], [16, 17], 17),
        (CorpusSchemaLegacyProfiles.standalone(passageIndexing: false), [18, 19, 20], [19, 20, 21], 21),
        (CorpusSchemaLegacyProfiles.standalone(passageIndexing: true), [18, 19, 20], [19, 20, 21], 21),
    ])
#else
    @Test(arguments: [
        (CorpusSchemaLegacyProfiles.attached, [15, 16], [16, 17], 17),
        (CorpusSchemaLegacyProfiles.standalone(passageIndexing: false), [17, 18, 19], [18, 19, 20], 20),
    ])
#endif
    func legacyProfileLaddersEndAtTheirVersion(
        _ declaration: SchemaDeclaration, _ starts: [Int], _ ends: [Int], _ version: Int
    ) {
        #expect(declaration.version == version)
        #expect(declaration.migrations.map(\.fromVersion) == starts)
        #expect(declaration.migrations.map(\.toVersion) == ends)
    }
}
