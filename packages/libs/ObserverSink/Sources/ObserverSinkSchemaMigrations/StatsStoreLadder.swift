import ObserverSink
import PersistenceKit

enum StatsStoreLadder {
    static let declaration = SchemaDeclaration(
        kitID: StatsStore.schema.kitID,
        version: StatsStore.schemaVersion,
        tables: StatsStore.schema.tables,
        indices: StatsStore.schema.indices,
        migrations: [
            Migration(
                fromVersion: 1,
                toVersion: 2,
                operations: [
                    .createTable(TableDeclaration(
                        name: StatsStoreSchema.topologySnapshotsTable,
                        columns: [
                            .text(StatsStoreSchema.estateColumn),
                            .timestamp(StatsStoreSchema.generatedAtColumn),
                            .text(StatsStoreSchema.payloadColumn),
                        ],
                        primaryKey: [StatsStoreSchema.estateColumn]
                    )),
                ]
            ),
            Migration(
                fromVersion: 2,
                toVersion: 3,
                operations: [
                    .addColumn(
                        table: StatsStoreSchema.topologySnapshotsTable,
                        column: .text(StatsStoreSchema.topologyFingerprintColumn, nullable: true)
                    ),
                ]
            ),
            Migration(
                fromVersion: 3,
                toVersion: 4,
                operations: [
                    .addIndex(IndexDeclaration(
                        name: "idx_metric_samples_dropbox_id",
                        table: StatsStoreSchema.metricSamplesTable,
                        columns: [StatsStoreSchema.dropboxIDColumn]
                    )),
                ]
            ),
            Migration(
                fromVersion: 4,
                toVersion: 5,
                operations: [
                    .dropIndex(name: "idx_metric_samples_dropbox_id"),
                    .addIndex(IndexDeclaration(
                        name: "idx_metric_samples_dropbox_name_ts",
                        table: StatsStoreSchema.metricSamplesTable,
                        columns: [StatsStoreSchema.dropboxIDColumn, StatsStoreSchema.nameColumn, StatsStoreSchema.tsColumn]
                    )),
                ]
            ),
            Migration(
                fromVersion: 5,
                toVersion: 6,
                operations: [
                    .addIndex(IndexDeclaration(
                        name: "idx_metric_samples_name_ts",
                        table: StatsStoreSchema.metricSamplesTable,
                        columns: [StatsStoreSchema.nameColumn, StatsStoreSchema.tsColumn]
                    )),
                ]
            ),
            Migration(fromVersion: 6, toVersion: 7, operations: []),
        ]
    )
}
