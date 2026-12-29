import Testing
@testable import ObserverSinkSchemaMigrations

@Suite("Monitoring migration arm")
struct MonitoringMigrationArmTests {

    @Test(arguments: [
        (monitoring: "0", source: "default", arm: MonitoringMigrationArm.flipOn),
        (monitoring: "0", source: nil, arm: .markUnknown),
        (monitoring: "1", source: nil, arm: .markDefault),
        (monitoring: nil, source: nil, arm: .markDefault),
        (monitoring: "0", source: "user", arm: nil),
        (monitoring: "0", source: "unknown", arm: nil),
        (monitoring: "1", source: "default", arm: nil),
        (monitoring: "1", source: "user", arm: nil),
    ] as [(monitoring: String?, source: String?, arm: MonitoringMigrationArm?)])
    func select(row: (monitoring: String?, source: String?, arm: MonitoringMigrationArm?)) {
        #expect(MonitoringMigrationArm.select(monitoring: row.monitoring, source: row.source) == row.arm,
                "monitoring \(String(describing: row.monitoring)), source \(String(describing: row.source))")
    }
}
