/// Adapter seam for public lower-kit APIs such as GLK deferred reindex,
/// VaultBridge import/export/reconcile, JsonImportBridge, and DatasetStore.
/// A selected surface injects one authority for its opened estate.
public protocol AriaV2DataMobilityAuthority: Sendable {
    func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome
}
