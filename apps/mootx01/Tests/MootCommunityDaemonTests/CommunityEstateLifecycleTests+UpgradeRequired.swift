import Testing
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import ServingLib
@testable import MootCommunityDaemon

@Test(
    "An estate that needs mootx01 upgrade reports migrationRequired with the upgrade plan",
    arguments: [
        (EstateFormatVersion?.none, "none"),
        (EstateFormatVersion(major: 1, minor: 18), "1.18"),
    ]
)
func migrationRequiredReportsTheUpgradePlan(found: EstateFormatVersion?, source: String) {
    let planID = "6f1c2b9e-0d4a-4c1e-9b7a-2f3e4d5c6b7a"
    let estateID = "00000000-0000-0000-0000-000000000000"
    let state = LifecycleStateBuilder.upgradeRequired(
        planID: planID, estateID: estateID, estateName: "Home Estate", found: found)

    let expected: [String: JSONValue] = [
        "state": .string("migrationRequired"),
        "plan": .object([
            "id": .string(planID),
            "estate": .object([
                "id": .string(estateID),
                "name": .string("Home Estate"),
                "schemaVersion": .string(source),
            ]),
            "sourceVersion": .string(source),
            "targetVersion": .string(EstateFormatVersion.current.description),
            "expectedEffect": .string(
                "Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format."),
        ]),
    ]
    #expect(state == expected)
    #expect(state["choices"] == nil)
    #expect(state["diagnosis"] == nil)
    assertValidEstateLifecycleShape(state)
}

@Test
func pendingAppEstateReportsNoAvailableAdoption() {
    let state = LifecycleStateBuilder.appEstatePending(
        planID: "plan", estateID: "estate", estateName: "Home Estate")
    let expected: [String: JSONValue] = [
        "state": .string("migrationRequired"),
        "plan": .object([
            "id": .string("plan"),
            "estate": .object([
                "id": .string("estate"),
                "name": .string("Home Estate"),
                "schemaVersion": .string("none"),
            ]),
            "sourceVersion": .string("none"),
            "targetVersion": .string(EstateFormatVersion.current.description),
            "expectedEffect": .string(
                "The app's estate is not in the catalog yet; run `mootx01 upgrade` to adopt it. The estate is unchanged."),
        ]),
    ]
    #expect(state == expected)
}

@Test(
    "The upgrade refusal prints GLK's text naming mootx01 upgrade",
    arguments: [
        (GLKMigrationCatalogError.migrationRequired(cause: .unstamped),
         "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"),
        (GLKMigrationCatalogError.migrationRequired(cause: .formatStamp(stored: .v1_18, required: .current)),
         "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped"),
    ]
)
func upgradeRequiredDescribesTheRefusal(refusal: GLKMigrationCatalogError, text: String) {
    let error = CommunityEstateUpgradeRequired(found: nil, refusal: refusal)
    #expect(error.description == text)
    #expect("\(error)" == text)
}
