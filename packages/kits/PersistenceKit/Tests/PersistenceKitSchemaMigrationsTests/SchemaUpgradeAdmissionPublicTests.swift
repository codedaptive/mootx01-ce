import PersistenceKitSchemaMigrations
import Testing

@Test(arguments: [true, false])
func requireSchemaUpgradeAdmissionPublicCases(admitted: Bool) throws {
    let admission = admitted ? mintSchemaUpgradeAdmission() : nil
    if admitted {
        #expect(try requireSchemaUpgradeAdmission(admission) == mintSchemaUpgradeAdmission())
    } else {
        #expect(throws: SchemaUpgradeNotAdmitted()) {
            try requireSchemaUpgradeAdmission(admission)
        }
    }
}
