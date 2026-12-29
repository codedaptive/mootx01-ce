import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit
import ServingLib

/// Direct adapter for the three vault paths whose lifecycle is already owned
/// by `VaultJobRegistry`: launch export, launch import, and poll a locally
/// minted job UUID.  It calls the typed launch and snapshot functions directly;
/// no text response is parsed back into v2 data.
struct AriaV2VaultLifecycleAuthority: AriaV2DataMobilityAuthority {
    private let kit: GeniusLocusKit?
    private let handle: EstateHandle?
    private let selectedEstateID: UUID?
    private let jobs: VaultJobRegistry

    init(
        jobRegistry: VaultJobRegistry,
        kit: GeniusLocusKit? = nil,
        handle: EstateHandle? = nil,
        selectedEstateID: UUID? = nil
    ) {
        self.jobs = jobRegistry
        self.kit = kit
        self.handle = handle
        self.selectedEstateID = selectedEstateID
    }

    func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome {
        try validateSelectedEstate(request.estateID)
        switch request {
        case .vaultExport(let path, let scope, _):
            let launch = try await VaultTools.launchExport(
                kit: try requiredKit(), handle: try requiredHandle(),
                vaultURL: URL(fileURLWithPath: path, isDirectory: true),
                scopeName: scope, jobRegistry: jobs)
            return launchOutcome(launch)
        case .vaultImport(let path, let mode, _):
            let launch = try await VaultTools.launchImport(
                kit: try requiredKit(), handle: try requiredHandle(),
                vaultURL: URL(fileURLWithPath: path, isDirectory: true),
                modeName: mode, jobRegistry: jobs)
            return launchOutcome(launch)
        case .vaultJob(let jobID):
            guard let snapshot = await jobs.snapshot(for: jobID) else {
                throw AriaV2VaultLifecycleError.unknownJob
            }
            return snapshotOutcome(snapshot)
        default:
            throw AriaV2VaultLifecycleError.unsupportedOperation
        }
    }

    private func validateSelectedEstate(_ requested: UUID?) throws {
        guard requested == nil || selectedEstateID == nil || requested == selectedEstateID else {
            throw AriaV2VaultLifecycleError.estateUnavailable
        }
    }

    private func requiredKit() throws -> GeniusLocusKit {
        guard let kit else { throw AriaV2VaultLifecycleError.unsupportedOperation }
        return kit
    }

    private func requiredHandle() throws -> EstateHandle {
        guard let handle else { throw AriaV2VaultLifecycleError.unsupportedOperation }
        return handle
    }

    private func launchOutcome(_ launch: VaultJobLaunch) -> AriaV2DataMobilityOutcome {
        var data: [String: JSONValue] = [
            "job_id": .string(AriaV2ArgumentDecoder.canonicalUUID(launch.jobID)),
            "kind": .string(launch.kind.rawValue),
            "vault_path": .string(launch.vaultPath),
            "status": .string("running"),
        ]
        if let noteCount = launch.noteCount { data["note_count"] = .integer(Int64(noteCount)) }
        if let scope = launch.scope { data["scope"] = .string(scope) }
        return .init(data: .object(data))
    }

    private func snapshotOutcome(_ snapshot: VaultJobSnapshot) -> AriaV2DataMobilityOutcome {
        var data: [String: JSONValue] = [
            "job_id": .string(AriaV2ArgumentDecoder.canonicalUUID(snapshot.jobID)),
            "kind": .string(snapshot.kind.rawValue),
            "vault_path": .string(snapshot.vaultPath),
            "elapsed_ms": .integer(Int64(max(0, snapshot.elapsedSeconds * 1_000))),
        ]
        switch snapshot.state {
        case .running(let progress):
            data["status"] = .string("running")
            if let progress {
                data["progress"] = .object([
                    "processed": .integer(Int64(progress.processed)),
                    "total": .integer(Int64(progress.total)),
                ])
            }
        case .imported(let result):
            data["status"] = .string("complete")
            data["import"] = .object([
                "drawers_written": .integer(Int64(result.drawersWritten)),
                "drawers_updated": .integer(Int64(result.drawersUpdated)),
                "items_skipped": .integer(Int64(result.itemsSkipped)),
                "tunnels_created": .integer(Int64(result.tunnelsCreated)),
                "fdc_classified": .integer(Int64(result.fdcClassified)),
                "fdc_unclassified": .integer(Int64(result.fdcUnclassified)),
                "drawers_skipped_unchanged": .integer(Int64(result.drawersSkippedUnchanged)),
                "drawers_skipped_tombstoned": .integer(Int64(result.drawersSkippedTombstoned)),
            ])
        case .exported(let result):
            data["status"] = .string("complete")
            data["export"] = .object([
                "note_count": .integer(Int64(result.noteCount)),
                "exported_at": .string(result.exportedAt),
            ])
        case .failed(let message):
            data["status"] = .string("failed")
            data["error"] = .string(message)
        }
        return .init(data: .object(data), compactText: "Vault job \(snapshot.jobID.uuidString.lowercased()) status is available.")
    }
}

private enum AriaV2VaultLifecycleError: Error {
    case estateUnavailable
    case unknownJob
    case unsupportedOperation
}
