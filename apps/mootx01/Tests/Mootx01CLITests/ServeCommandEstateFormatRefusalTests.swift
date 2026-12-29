#if os(macOS)
import Testing
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
@testable import mootx01

struct ServeCommandEstateFormatRefusalTests {
    @Test(arguments: [
        (
            EstateFormatError.migrationRequired(current: .v1_19, cause: .unstamped),
            #"cannot open SQLite estate at "/tmp/e/estate.sqlite": estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"#
        ),
        (
            EstateFormatError.unsupported(found: EstateFormatVersion(major: 0, minor: 9), current: .v1_19),
            #"cannot open SQLite estate at "/tmp/e/estate.sqlite": estate format 0.9 is below this build's compiled migration floor 1.0"#
        ),
        (
            EstateFormatError.unsupported(found: .v1_16, current: .v1_19),
            #"cannot open SQLite estate at "/tmp/e/estate.sqlite": estate format 1.16 requires migration to 1.19; run mootx01 upgrade with the estate stopped"#
        ),
        (
            EstateFormatError.unsupported(found: EstateFormatVersion(major: 2, minor: 0), current: .v1_19),
            #"cannot open SQLite estate at "/tmp/e/estate.sqlite": estate format 2.0 is newer than this GLK 1.19 runtime"#
        ),
        (
            EstateFormatError.belowCompiledFloor(found: EstateFormatVersion(major: 0, minor: 9), floor: .v1_0),
            #"cannot open SQLite estate at "/tmp/e/estate.sqlite": estate format 0.9 is below this build's compiled migration floor 1.0"#
        ),
        (
            EstateFormatError.storage(reason: "stamp read failed"),
            #"cannot open SQLite estate at "/tmp/e/estate.sqlite": estate-format store: estate format storage failure: stamp read failed"#
        ),
    ])
    func descriptionPrintsTheCatalogText(error: EstateFormatError, expected: String) {
        let refusal = ServeCommand.EstateFormatRefusal(databasePath: "/tmp/e/estate.sqlite", error: error)
        #expect(refusal.description == expected)
    }
}
#endif
