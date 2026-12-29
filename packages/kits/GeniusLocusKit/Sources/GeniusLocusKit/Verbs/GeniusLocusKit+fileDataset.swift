import Foundation
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// File a backend dataset and its typed handle as one coordinated GLK
    /// operation. A failed append or handle capture drops the newly-created
    /// table, so filing is all-or-nothing.
    ///
    /// - Parameter now: the caller's instant (SPEC I-8), passed to LocusKit
    ///   as the capture instant.
    @discardableResult
    func fileDataset(
        _ handle: EstateHandle, _ frame: DatasetFilingFrame, now: Date
    ) async throws -> Drawer {
        try requireMounted(handle, verb: "fileDataset")
        let store: any DatasetStore
        do {
            store = try datasetStore(for: handle)
        } catch {
            throw DatasetFilingError.storageUnavailable(error.localizedDescription)
        }

        do {
            try await store.createDataset(id: frame.datasetID, schema: frame.schema, indexes: [])
        } catch {
            throw DatasetFilingError.createFailed(error.localizedDescription)
        }

        if !frame.rows.isEmpty {
            do {
                try await store.appendRows(id: frame.datasetID, rows: frame.rows)
            } catch {
                try? await store.dropDataset(id: frame.datasetID)
                throw DatasetFilingError.appendFailed(error.localizedDescription)
            }
        }

        do {
            return try await captureDatasetHandle(
                handle,
                datasetId: frame.datasetID,
                columns: frame.columns,
                rowCount: frame.rows.count,
                sourceDescription: frame.sourceDescription,
                wing: frame.wing,
                room: frame.room,
                addedBy: frame.addedBy,
                sensitivity: frame.sensitivity,
                udcCode: frame.udcCode,
                now: now)
        } catch {
            try? await store.dropDataset(id: frame.datasetID)
            throw DatasetFilingError.handleFailed(error.localizedDescription)
        }
    }
}
