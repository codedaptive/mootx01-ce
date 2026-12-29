import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

/// The reads and audit append GLK's `GeniusLocusKit.expunge` uses for the
/// dataset-erase cascade of a `.dataset`-kind handle.
public extension Estate {

    // MARK: drawerById

    /// Return the drawer for `rowID`, or nil when no row exists.
    ///
    /// Tombstoned and content-zeroed rows are returned unfiltered so the
    /// caller can inspect state after an expunge. Used by GLK's
    /// `GeniusLocusKit.expunge` to read the drawer content BEFORE the storage
    /// expunge zeroes the blob, enabling the dataset-erase cascade to
    /// extract `datasetId` from a `.dataset`-kind handle.
    func drawerById(rowID: String) async throws -> Drawer? {
        try await store.getDrawer(id: rowID)
    }

    // MARK: appendAuditEvent

    /// Append an arbitrary audit event to this estate's audit log.
    ///
    /// The underlying storage operation is identical to `sealExpungeAudit` —
    /// both call `storage.auditLog.append`. The distinct name signals the
    /// different semantic intent at the call site: `sealExpungeAudit` closes
    /// a deferred expunge event; `appendAuditEvent` records supplementary
    /// events such as the dataset table-drop that accompanies an erase
    /// of a `.dataset`-kind handle.
    func appendAuditEvent(_ event: AuditEvent) async throws {
        // Delegates to DrawerStore.appendAuditEvent, which appends to
        // storage.auditLog. The semantic distinction from sealExpungeAudit
        // lives in the verb string inside the AuditEvent, not in the storage path.
        try await store.appendAuditEvent(event)
    }
}
