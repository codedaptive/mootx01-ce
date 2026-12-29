// Shared local ingest-accounting metadata. Callers own schema registration and
// transaction boundaries; these readers never initialize or mutate authority.

import Foundation
import PersistenceKit
import SubstrateTypes

enum CorpusIngestAccountingSchema {
    static let checkpoints = "corpus_ingest_checkpoints"

    // ASSIGNED v1 BITS — all other bits are reserved and rejected.
    // Work requirements: 0 keyword, 1 per-model. Lifecycle: 0 held-live, 1 retired-erased.
    // Model requirements: 0 counts payment, 1 resident installation.
    // Representation and derived: 0 binary/index-0, 1 dense/index-1.
    // Payment: 0 counts applied, 1 resident installed.
    static let v1Bits: Int64 = 0b11
    static let countsBit: Int64 = 1 << 0

    static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitIngestWork", version: 1,
        tables: [
            TableDeclaration(name: "corpus_ingest_work", columns: [
                .text("chunk_id", nullable: false),
                .text("source_id", nullable: false),
                .blob("stamp", nullable: false),
                .timestamp("original_write_instant", nullable: false),
                .int("admission_epoch", nullable: false),
                .int("admission_sequence", nullable: false),
                .int("requirements_bitmap", nullable: false),
                .int("keyword_epoch", nullable: false),
                .int("keyword_admission_sequence", nullable: false),
                .int("lifecycle_bitmap", nullable: false),
            ], primaryKey: ["chunk_id"]),
            TableDeclaration(name: "corpus_ingest_model_work", columns: [
                .text("chunk_id", nullable: false),
                .text("model_id", nullable: false),
                .text("model_version", nullable: false),
                .int("accounting_epoch", nullable: false),
                .int("admission_sequence", nullable: false),
                .int("requirements_bitmap", nullable: false),
                .int("representation_bitmap", nullable: false),
                .int("basis_generation", nullable: false),
                .text("basis_digest", nullable: true),
                .blob("codec_identity", nullable: true),
                .int("derived_bitmap", nullable: false),
                .int("derived_admission_sequence", nullable: false),
                .int("payment_bitmap", nullable: false),
                .int("paid_admission_sequence", nullable: false),
                .int("payment_revision", nullable: false),
            ], primaryKey: ["chunk_id", "model_id", "model_version", "accounting_epoch"]),
            TableDeclaration(name: checkpoints, columns: [
                .text("scope_kind", nullable: false),
                .text("resource_id", nullable: false),
                .int("bootstrap_version", nullable: false),
                .int("accounting_epoch", nullable: false),
                .int("revision", nullable: false),
                .int("last_admission_sequence", nullable: false),
                .text("maintenance_state", nullable: false),
                .blob("model_versions", nullable: false),
                .blob("snapshot", nullable: false),
                .timestamp("updated_at", nullable: false),
            ], primaryKey: ["scope_kind", "resource_id"]),
        ], indices: [], migrations: [])
}
