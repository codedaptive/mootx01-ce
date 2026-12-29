// SnapshotSchema.swift
//
// The schema declarations of the snapshot registry and attestation tables.

import Foundation

/// Schema declarations for snapshot registry and attestations tables.
/// Kits include these in their SchemaDeclaration.tables array.
public enum SnapshotSchema {
    /// `snapshot_registry` table: (snapshot_id TEXT PK, hlc HLC NOT NULL,
    /// physical_time INT NOT NULL DEFAULT 0, logical_count INT NOT NULL
    /// DEFAULT 0, node_id INT NOT NULL DEFAULT 0, label TEXT NULLABLE,
    /// created_at TIMESTAMP NOT NULL).
    ///
    /// `physical_time`, `logical_count` and `node_id` are the full-precision
    /// HLC components, the same B-10 columns the audit table carries. The
    /// registry reads its HLC from them and orders on them. `hlc` is the
    /// packed form: it is written but never read back or ordered on.
    public static let registryTable = TableDeclaration(
        name: SnapshotTables.registry,
        columns: [
            .text("snapshot_id"),
            .hlc("hlc"),
            ColumnDeclaration(name: "physical_time", type: .int, nullable: false, defaultValue: .int(0)),
            ColumnDeclaration(name: "logical_count", type: .int, nullable: false, defaultValue: .int(0)),
            ColumnDeclaration(name: "node_id", type: .int, nullable: false, defaultValue: .int(0)),
            .text("label", nullable: true),
            .timestamp("created_at"),
        ],
        primaryKey: ["snapshot_id"]
    )

    /// `snapshot_attestations` table: (snapshot_id TEXT NOT NULL FK,
    /// subject_kind TEXT NOT NULL, subject_id TEXT NOT NULL,
    /// merkle_root TEXT NOT NULL, key_version INT NULLABLE,
    /// PK(snapshot_id, subject_kind, subject_id)).
    public static let attestationsTable = TableDeclaration(
        name: SnapshotTables.attestations,
        columns: [
            .text("snapshot_id"),
            .text("subject_kind"),
            .text("subject_id"),
            .text("merkle_root"),
            .int("key_version", nullable: true),
        ],
        primaryKey: ["snapshot_id", "subject_kind", "subject_id"]
    )
}
