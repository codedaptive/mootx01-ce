// CommunityEstateLifecycleCoordinator+Sidecar.swift
// The lifecycle sidecar files: estate-metadata.json and operation-state.json, and the migrating state built from the latter.

import Foundation
import AriaMCP
import ServingLib

extension CommunityEstateLifecycleCoordinator {

    // MARK: - Operation state from persisted record

    func migratingStateFromPersisted(_ op: PersistedOperationState) -> [String: JSONValue] {
        let plan = MigrationPlanData(
            id: op.planID,
            estate: EstateSummaryData(
                id: op.estateID,
                name: op.estateName,
                schemaVersion: op.sourceVersion
            ),
            sourceVersion: op.sourceVersion,
            targetVersion: op.targetVersion,
            expectedEffect: "Preserves canonical records while adding Community 1.1 policy metadata."
        )
        return LifecycleStateBuilder.migrating(
            operationID: op.operationID,
            plan: plan,
            completedUnits: op.completedUnits,
            totalUnits: op.totalUnits
        )
    }

    // MARK: - Sidecar I/O

    /// Read estate-metadata.json; returns nil on absence or decode failure.
    func readMetadata() -> EstateMetadata? {
        guard let data = try? Data(contentsOf: metadataURL) else { return nil }
        return try? JSONDecoder().decode(EstateMetadata.self, from: data)
    }

    /// Write estate-metadata.json atomically.
    func writeMetadata(_ metadata: EstateMetadata) {
        guard let data = try? JSONEncoder().encode(metadata) else { return }
        try? data.write(to: metadataURL, options: .atomic)
    }

    /// Read operation-state.json; returns nil on absence or decode failure.
    func readOperationState() -> PersistedOperationState? {
        guard let data = try? Data(contentsOf: operationStateURL) else { return nil }
        return try? JSONDecoder().decode(PersistedOperationState.self, from: data)
    }

    /// Write operation-state.json atomically.
    func writeOperationState(_ state: PersistedOperationState) {
        guard let data = try? JSONEncoder().encode(state) else { return }
        try? data.write(to: operationStateURL, options: .atomic)
    }
}
