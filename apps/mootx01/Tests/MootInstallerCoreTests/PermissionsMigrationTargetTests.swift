import Testing
@testable import MootInstallerCore

@Suite("Permission migration target")
struct PermissionsMigrationTargetTests {
    @Test func onlyAskMoves() {
        let cases: [(PermissionsWriter.Tier, PermissionsWriter.Tier, PermissionsWriter.Tier?)] = [
            (.allow, .ask, nil), (.allow, .deny, nil), (.allow, .allow, nil),
            (.deny, .allow, nil), (.deny, .ask, nil), (.deny, .deny, nil),
            (.ask, .allow, .allow), (.ask, .deny, .deny), (.ask, .ask, nil),
        ]
        for (current, classified, expected) in cases {
            #expect(PermissionsWriter.migrationTarget(current: current, classified: classified) == expected)
        }
    }
}
