import PersistenceKit

extension StatsStore {
    /// The current stats store layout, without upgrade steps.
    public static let schema = SchemaDeclaration(
        kitID: "ObserverSink",
        version: schemaVersion,
        tables: [
            TableDeclaration(
                name: StatsStoreSchema.metricSamplesTable,
                columns: [
                    .uuid("row_id"),
                    .text(StatsStoreSchema.nameColumn),
                    .float(StatsStoreSchema.valueColumn),
                    .text(StatsStoreSchema.tagsColumn),
                    .timestamp(StatsStoreSchema.tsColumn),
                    .text(StatsStoreSchema.dropboxIDColumn),
                ],
                primaryKey: ["row_id"]
            ),

            TableDeclaration(
                name: StatsStoreSchema.eventSamplesTable,
                columns: [
                    .uuid("row_id"),
                    .text(StatsStoreSchema.kindColumn),
                    .int(StatsStoreSchema.nounTypeColumn),
                    .text(StatsStoreSchema.rowIDColumn),
                    .text(StatsStoreSchema.estateColumn),
                    .timestamp(StatsStoreSchema.tsColumn),
                    .text(StatsStoreSchema.dropboxIDColumn),
                ],
                primaryKey: ["row_id"]
            ),

            TableDeclaration(
                name: StatsStoreSchema.controlTable,
                columns: [
                    .text(StatsStoreSchema.keyColumn),
                    .text(StatsStoreSchema.controlValueColumn),
                ],
                primaryKey: [StatsStoreSchema.keyColumn]
            ),

            TableDeclaration(
                name: StatsStoreSchema.topologySnapshotsTable,
                columns: [
                    .text(StatsStoreSchema.estateColumn),
                    .timestamp(StatsStoreSchema.generatedAtColumn),
                    .text(StatsStoreSchema.payloadColumn),
                    .text(StatsStoreSchema.topologyFingerprintColumn, nullable: true),
                ],
                primaryKey: [StatsStoreSchema.estateColumn]
            ),
        ],
        indices: [
            IndexDeclaration(
                name: "idx_metric_samples_ts",
                table: StatsStoreSchema.metricSamplesTable,
                columns: [StatsStoreSchema.tsColumn]
            ),
            IndexDeclaration(
                name: "idx_event_samples_ts",
                table: StatsStoreSchema.eventSamplesTable,
                columns: [StatsStoreSchema.tsColumn]
            ),
            IndexDeclaration(
                name: "idx_metric_samples_dropbox_name_ts",
                table: StatsStoreSchema.metricSamplesTable,
                columns: [StatsStoreSchema.dropboxIDColumn, StatsStoreSchema.nameColumn, StatsStoreSchema.tsColumn]
            ),
            IndexDeclaration(
                name: "idx_metric_samples_name_ts",
                table: StatsStoreSchema.metricSamplesTable,
                columns: [StatsStoreSchema.nameColumn, StatsStoreSchema.tsColumn]
            ),
        ],
        migrations: []
    )
}
