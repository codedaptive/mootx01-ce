// SensitivityFilteredStorage+Storage.swift
//
// The `Storage` surfaces the ceiling filters: the row store gates inbound
// sync writes and the observer filters outbound events; the other handles
// forward to `base` unchanged.

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

extension SensitivityFilteredStorage {

    // MARK: Storage protocol — filtered surfaces

    public var configuration: EstateConfiguration { base.configuration }

    /// Filtered row store — gates inbound sync writes above syncCeiling.
    ///
    /// Created on each call; captures ceiling via closure for dynamic updates.
    public var rowStore: any RowStore {
        SensitivityFilteredRowStore(
            base: base.rowStore,
            ceilingGetter: { [self] in self.syncCeiling })
    }

    public var blobStore: any BlobStore { base.blobStore }
    public var auditLog: any AuditLog { base.auditLog }

    /// Filters outbound events, reading base rows for values-less updates on the
    /// six ceiling-scoped tables. Each drawers output also receives the hub's
    /// ceiling-lowering tombstones, independent of its event set (S-290).
    public var observer: any StorageObserver {
        SensitivityFilteredObserver(
            base: base.observer,
            rows: base.rowStore,
            ceilingGetter: { [self] in self.syncCeiling },
            retractions: retractions)
    }

    public var datasetStore: any DatasetStore {
        get throws { try base.datasetStore }
    }
}
