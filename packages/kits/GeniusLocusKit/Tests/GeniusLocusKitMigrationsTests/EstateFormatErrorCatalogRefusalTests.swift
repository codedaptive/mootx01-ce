import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import Testing

@Suite struct EstateFormatErrorCatalogRefusalTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let refusal: GLKMigrationCatalogError
        let expected: EstateFormatError?
        let description: String?

        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "below compiled floor",
            refusal: .belowCompiledFloor(found: .v1_0, floor: .v1_5),
            expected: .belowCompiledFloor(found: .v1_0, floor: .v1_5),
            description: "estate format 1.0 is below this build's compiled migration floor 1.5"),
        Row(name: "unsupported future",
            refusal: .unsupportedFuture(found: EstateFormatVersion(major: 9, minor: 9), current: .current),
            expected: .unsupported(found: EstateFormatVersion(major: 9, minor: 9), current: .current),
            description: "estate format 9.9 is not directly supported by GLK 1.19"),
        Row(name: "migration required",
            refusal: .migrationRequired(cause: .unstamped),
            expected: .migrationRequired(current: .current, cause: .unstamped),
            description: "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"),
        Row(name: "no historical migrations compiled",
            refusal: .noHistoricalMigrationsCompiled(current: .current), expected: nil, description: nil),
        Row(name: "not a new database",
            refusal: .notNewDatabase(found: .v1_0), expected: nil, description: nil),
        Row(name: "token for another database",
            refusal: .tokenForAnotherDatabase, expected: nil, description: nil),
    ])
    func catalogRefusalMapsEachArm(_ row: Row) {
        let actual = EstateFormatError(catalogRefusal: row.refusal)
        #expect(actual == row.expected)
        #expect(actual?.description == row.description)
    }
}
