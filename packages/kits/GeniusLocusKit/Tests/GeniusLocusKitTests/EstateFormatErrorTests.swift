import Testing
import GeniusLocusKit

@Suite("EstateFormatErrorTests")
struct EstateFormatErrorTests {
    @Test(arguments: [
        (MigrationRequiredCause.unstamped,
         "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"),
        (MigrationRequiredCause.storageLayout(stored: 0, required: 1),
         "estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped"),
        (MigrationRequiredCause.formatStamp(stored: .v1_18, required: .current),
         "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped"),
        (MigrationRequiredCause.kitSchema(kit: "LocusKit", stored: 21, required: 22),
         "LocusKit schema 21 requires migration to 22; run mootx01 upgrade with the estate stopped"),
    ])
    func migrationRequiredDescription(cause: MigrationRequiredCause, expected: String) {
        #expect(EstateFormatError.migrationRequired(current: .current, cause: cause).description == expected)
    }
}
