// impl QueueKitSchema: kit id, version and the jobs table declaration.

use persistence_kit::{
    ColumnDeclaration, ColumnType, IndexDeclaration, SchemaDeclaration, TableDeclaration,
    TypedValue,
};

use super::{QueueKitSchema, QUEUE_KIT_TABLE_NAME};

impl QueueKitSchema {
    /// Kit identifier used in schema versioning.
    pub const KIT_ID: &'static str = "QueueKit";

    /// Schema version. Bumped when a migration is added.
    pub const VERSION: i32 = 1;

    /// Build the full schema declaration for this kit.
    pub fn declaration() -> SchemaDeclaration {
        let table = TableDeclaration::new(
            QUEUE_KIT_TABLE_NAME,
            vec![
                ColumnDeclaration::new("id", ColumnType::Text),
                ColumnDeclaration::new("stream_id", ColumnType::Text),
                // HLC stored as three INT columns (physical_time ms, logical count, node_id).
                ColumnDeclaration::new("physical_time", ColumnType::Int),
                ColumnDeclaration::new("logical_count", ColumnType::Int),
                ColumnDeclaration::new("node_id", ColumnType::Int),
                // Job priority (lower = higher priority; QUEUEKIT_INTERFACE
                // § 2 `Job`). Default 50. Stored, not used for claim order:
                // the claim runs in HLC order (B-2, I-4).
                ColumnDeclaration::new("priority", ColumnType::Int)
                    .with_default(TypedValue::Int(50)),
                // Lifecycle status: "new" → "cur" → "done".
                ColumnDeclaration::new("status", ColumnType::Text),
                // Payload is opaque binary; stored as BLOB.
                ColumnDeclaration::new("payload", ColumnType::Blob),
                // Extensions JSON text. Round-trips verbatim per SPEC I-6.
                ColumnDeclaration::new("extensions", ColumnType::Text),
                // Set at complete() time: the ObservationStatus raw value.
                ColumnDeclaration::new("signal_status", ColumnType::Text).nullable(),
                // JSON array of ArtifactRef objects; set at complete().
                ColumnDeclaration::new("artifacts", ColumnType::Text).nullable(),
                // Session ID assigned at claim time by `drain_available`.
                ColumnDeclaration::new("session_id", ColumnType::Text).nullable(),
            ],
            // "id" is the primary key.
            vec!["id".to_string()],
        );
        // append_only defaults to false — MUST NOT be set true: rows are updated in place.

        let indices = vec![
            // Fast lookup of jobs by lifecycle status.
            IndexDeclaration::new(
                "idx_queuekit_status",
                QUEUE_KIT_TABLE_NAME,
                vec!["status".to_string()],
            ),
            // Ordered claim scan: status filter + HLC order in one index.
            IndexDeclaration::new(
                "idx_queuekit_claim_order",
                QUEUE_KIT_TABLE_NAME,
                vec![
                    "status".to_string(),
                    "physical_time".to_string(),
                    "logical_count".to_string(),
                    "node_id".to_string(),
                ],
            ),
            // Per-stream status queries (stream-scoped claim and count paths).
            IndexDeclaration::new(
                "idx_queuekit_stream",
                QUEUE_KIT_TABLE_NAME,
                vec!["stream_id".to_string(), "status".to_string()],
            ),
        ];

        SchemaDeclaration::new(QueueKitSchema::KIT_ID, QueueKitSchema::VERSION, vec![table])
            .with_indices(indices)
    }
}
