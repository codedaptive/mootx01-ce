import PersistenceKit

public extension SyncManifest {
    func authorizeOutboundChange(_ change: TableChange) async throws -> TableChange? {
        guard change.event != .delete, let authorizer = outboundAuthorizer else { return change }
        if let values = change.values,
           try await authorizer.permitsOutbound(table: change.table, values: values) { return change }
        guard change.event == .update else { return nil }
        return TableChange(table: change.table, event: .delete, rowKey: change.rowKey,
            values: nil, origin: change.origin)
    }
    /// Revalidate the cached outbox payload immediately before transport encoding.
    /// Denial retracts an earlier exported row using only its identity and clock.
    func authorizeOutbound(_ record: SyncRecord) async throws -> SyncRecord {
        guard record.event != .delete, record.syncDeleted != true,
              let authorizer = outboundAuthorizer else { return record }
        if let values = record.values,
           try await authorizer.permitsOutbound(table: record.table, values: values.asTypedValues) {
            return record
        }
        return SyncRecord(table: record.table, event: .delete, rowKey: record.rowKey,
            values: nil, hlc: record.hlc, schemaVersion: record.schemaVersion,
            kitID: record.kitID, syncDeleted: true)
    }
}
