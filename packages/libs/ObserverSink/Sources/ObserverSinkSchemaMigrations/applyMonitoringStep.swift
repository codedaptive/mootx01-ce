import ObserverSink
import PersistenceKit

func applyMonitoringStep(_ tx: any StorageTransaction) async throws {
    let rows = try await tx.rowStore.query(
        table: StatsStoreSchema.controlTable,
        where: .in(
            Column(table: StatsStoreSchema.controlTable, name: StatsStoreSchema.keyColumn),
            [.text(StatsStoreSchema.monitoringKey), .text(StatsStoreSchema.monitoringSourceKey)]
        )
    )
    var values: [String: String] = [:]
    for row in rows {
        if case .text(let key)? = row[StatsStoreSchema.keyColumn],
           case .text(let value)? = row[StatsStoreSchema.controlValueColumn] {
            values[key] = value
        }
    }
    let arm = MonitoringMigrationArm.select(
        monitoring: values[StatsStoreSchema.monitoringKey],
        source: values[StatsStoreSchema.monitoringSourceKey]
    )
    let write: (key: String, value: String)
    switch arm {
    case .flipOn: write = (StatsStoreSchema.monitoringKey, "1")
    case .markUnknown: write = (StatsStoreSchema.monitoringSourceKey, "unknown")
    case .markDefault: write = (StatsStoreSchema.monitoringSourceKey, "default")
    case nil: return
    }
    _ = try await tx.rowStore.upsert(
        table: StatsStoreSchema.controlTable,
        values: [
            StatsStoreSchema.keyColumn: .text(write.key),
            StatsStoreSchema.controlValueColumn: .text(write.value),
        ],
        conflictColumns: [StatsStoreSchema.keyColumn]
    )
}
