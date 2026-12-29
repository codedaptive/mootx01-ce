// CommunityEstateLifecycleCoordinator+OpenReport.swift
// Opening the estate and classifying open errors into bounded diagnoses (CORE-03 diagnosis boundary).

import Foundation
import MootDaemonProvider
import GeniusLocusKit
import LocusKit
import AriaMCP
import ServingLib
import GeniusLocusKitSchemaMigrations

extension CommunityEstateLifecycleCoordinator {

    // MARK: - Open estate and report state

    func tryOpenAndReport() async -> JSONValue {
        let proof: EstateReadyProof
        do {
            proof = try await host.openEstate()
        } catch {
            return LifecycleMCPResponse.wrap(
                refusalState(for: error, estateID: "00000000-0000-0000-0000-000000000000")
                    ?? corruptStateFromError(error))
        }

        let metadata = readMetadata()
        let estateSummary = EstateSummaryData(
            id: proof.estateIdentifier.uuidString.lowercased(),
            name: metadata?.name ?? "Community Estate",
            schemaVersion: metadata?.schemaVersion ?? "1.1"
        )
        let receiptID = metadata?.receiptID ?? UUID().uuidString.lowercased()
        return LifecycleMCPResponse.wrap(LifecycleStateBuilder.ready(
            estate: estateSummary,
            receiptID: receiptID
        ))
    }

    func refusalState(for error: Error, estateID: String) -> [String: JSONValue]? {
        if let refusal = Self.postureRefusal(for: error) { return refusal }
        switch error {
        case is CommunityAppEstatePending:
            return LifecycleStateBuilder.appEstatePending(
                planID: UUID().uuidString.lowercased(),
                estateID: estateID,
                estateName: readMetadata()?.name ?? "Unknown"
            )
        case let refusal as CommunityEstateUpgradeRequired:
            return LifecycleStateBuilder.upgradeRequired(
                planID: UUID().uuidString.lowercased(),
                estateID: estateID,
                estateName: readMetadata()?.name ?? "Unknown",
                found: refusal.found
            )
        case EstateCatalogError.migrationRequired:
            return LifecycleStateBuilder.upgradeRequired(
                planID: UUID().uuidString.lowercased(),
                estateID: estateID,
                estateName: readMetadata()?.name ?? "Unknown",
                found: nil
            )
        case GLKMigrationCatalogError.unsupportedFuture, GLKMigrationCatalogError.belowCompiledFloor:
            return LifecycleStateBuilder.blocked(reason: "format-unsupported")
        default:
            return nil
        }
    }

    // MARK: - Error classification (CORE-03 diagnosis boundary)

    func classifyOpenError(_ error: Error) -> String {
        if let daemonError = error as? CommunityDaemonError {
            switch daemonError {
            case .corruptManifest:
                return "The canonical store failed its integrity check; no replacement estate was created."
            case .keyMismatch:
                return "The estate encryption key does not match; key custody verification failed."
            case .estateLocked:
                return "The estate is locked by another process."
            case .alreadyOpen:
                return "The estate connection is already open."
            case .walNotEmpty:
                return "The WAL is non-empty after a truncating checkpoint."
            default:
                return "An unexpected daemon error prevented the estate from opening."
            }
        }
        let typeName = String(describing: type(of: error))
        if typeName.contains("EstateError") {
            return "The canonical store failed its integrity check; no replacement estate was created."
        }
        if typeName.contains("StorageError") || typeName.contains("backendError") {
            return "The estate storage backend reported an error during open."
        }
        return "An unexpected error prevented the estate from opening."
    }

    /// Build a `corrupt` state dict from an open error, synthesising an estate
    /// summary from whatever identity information is available.
    private func corruptStateFromError(_ error: Error) -> [String: JSONValue] {
        let metadata = readMetadata()
        // Use a placeholder UUID since the corrupt file cannot be read for its UUID.
        let fakeEstate = EstateSummaryData(
            id: "00000000-0000-0000-0000-000000000000",
            name: metadata?.name ?? "Unknown",
            schemaVersion: metadata?.schemaVersion ?? "1.1"
        )
        return LifecycleStateBuilder.corrupt(
            estate: fakeEstate,
            diagnosis: classifyOpenError(error),
            choices: defaultRecoveryChoices()
        )
    }

    /// The standard recovery choice offered for corrupt estates.
    func defaultRecoveryChoices() -> [RecoveryChoiceData] {
        [RecoveryChoiceData(
            id: "restore-last-good",
            title: "Restore last verified snapshot",
            consequence: "Replaces damaged canonical state with the last verified snapshot.",
            isDestructive: true
        )]
    }
}
