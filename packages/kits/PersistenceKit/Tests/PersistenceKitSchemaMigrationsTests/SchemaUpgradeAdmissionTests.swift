import Foundation
import Testing
@testable import PersistenceKitSchemaMigrations

@Test(arguments: [false, true])
func requireSchemaUpgradeAdmissionCases(admitted: Bool) throws {
    let admission = admitted ? mintSchemaUpgradeAdmission() : nil
    if admitted {
        #expect(try requireSchemaUpgradeAdmission(admission) == mintSchemaUpgradeAdmission())
    } else {
        do {
            _ = try requireSchemaUpgradeAdmission(admission)
            Issue.record("Expected schema upgrade admission to be refused")
        } catch {
            #expect((error as? SchemaUpgradeNotAdmitted) == SchemaUpgradeNotAdmitted())
            #expect(String(describing: error).contains("run mootx01 upgrade"))
            #expect(String(describing: error) == "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")
        }
    }
}

@Test func mintSchemaUpgradeAdmissionIsStateless() {
    #expect(mintSchemaUpgradeAdmission() == mintSchemaUpgradeAdmission())
}
