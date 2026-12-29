import ConvergenceKit
import Foundation

/// Transport declarations are shared by the app manifest and the two-estate
/// fixture. Acceptance pointers and local checkpoints never leave this device.
public enum DerivationTransferTables {
    public static let sourceAndArtifactTables: [SyncedTable] = [
        SyncedTable(name: "drawers", primaryKeyColumn: "id"),
        SyncedTable(name: "nodes", primaryKeyColumn: "id"),
        SyncedTable(name: "kg_facts", primaryKeyColumn: "id", conflictPolicy: .appendOnly, allowsTombstones: true),
    ] + tables
    public static let kitID = "MootEstateDerivedV1"
    public static func manifest(zoneIdentifier: String = "moot.estate",
        hook: (@Sendable (AppliedBatch) async throws -> Void)? = nil) -> SyncManifest {
        SyncManifest(kitID: kitID, schemaVersion: GeniusLocusKitSchema.version,
            zoneIdentifier: zoneIdentifier,
            tables: sourceAndArtifactTables + [
                SyncedTable(name: "tunnels", primaryKeyColumn: "id"),
                SyncedTable(name: "diary", primaryKeyColumn: "id", conflictPolicy: .appendOnly)],
            encryptedContentColumns: [
                "drawers": ["content"],
                "kg_facts": ["subject", "predicate", "object", "evidenceQuote", "searchProjection"],
                "derivation_results": ["envelope"],
                "derivation_result_parts": ["payload"],
                "kg_fact_canonical_values": ["canonical_payload", "normalized_value"],
                "model_provider_registrations": ["payload"],
                "derivation_work_claims": ["payload"]],
            hlcWireRepresentation: .fullWidthV2, tableScopedRecordIDs: true,
            postApplyIntegrityHook: hook)
    }
    public static let tables: [SyncedTable] = [
        SyncedTable(name: "model_provider_registrations", primaryKeyColumn: "id"),
        SyncedTable(name: "derivation_work_claims", primaryKeyColumn: "id"),
        // `quality_rank` is this device's own acceptance rank, never a peer's
        // (`DerivationStore.schemaDeclaration`), so it does not sync.
        SyncedTable(name: "derivation_results", primaryKeyColumn: "id", conflictPolicy: .appendOnly,
                    excludedColumns: ["quality_rank"], allowsTombstones: true),
        SyncedTable(name: "derivation_result_parts", primaryKeyColumn: "id", conflictPolicy: .appendOnly, allowsTombstones: true),
        SyncedTable(name: "fact_derivation_bindings", primaryKeyColumn: "id", conflictPolicy: .appendOnly, allowsTombstones: true),
        SyncedTable(name: "kg_fact_canonical_values", primaryKeyColumn: "fact_id", conflictPolicy: .appendOnly, allowsTombstones: true),
    ]
}
