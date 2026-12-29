import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit

/// The authority entry point: checks the selected estate, then routes each
/// request to its lower seam.
extension AriaV2GeniusLocusDataMobilityAuthority {
    public func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome {
        guard request.estateID == nil || request.estateID == selectedEstateID,
              handle.estateUUID == selectedEstateID else {
            throw AriaV2DataMobilityLower.Failure.refusal(.init(
                code: "estate_unavailable",
                message: "The requested estate is not available to this caller.",
                retryable: false
            ))
        }

        switch request {
        case .reindex(_, let sentScope, let wingID, let sentLanes):
            let scope = sentScope ?? "estate", lanes = sentLanes ?? "all"
            guard ["estate", "wing"].contains(scope), ["all", "dense"].contains(lanes),
                  (scope == "wing") == (wingID != nil) else {
                throw AriaV2DataMobilityLower.unavailable(request.tool)
            }
            // The estate-wide encode-missing sweep starts BEFORE the derived-signal
            // rebuild and runs beside it on its own detached task: a resumed estate
            // whose rows are complete but whose encode is short must not wait for
            // the lexicon pass to begin encoding. A wing-scoped reindex is a
            // derived-signal request only and starts no sweep.
            if scope == "estate" { _ = await ToolDispatcher.startReindex(kit: kit, handle: handle, now: now) }
            // While wing LSA is off the reindex builds no wing LSA: `all` is the
            // lexicon pass alone and `dense` has nothing to build, so it reports
            // completed without touching a wing. The receipt says the lane is
            // disabled (`lsa_lane`).
            let kitLanes = Self.reindexKitLanes(lanes, wingLSAEnabled: GeniusLocusKit.wingLSAEnabled)
            var report = DerivedSignalRebuildReport()
            if !kitLanes.isEmpty {
                let ids = try await maintenanceSources().map(\.id)
                report = try await kit.rebuildDerivedSignals(handle: handle, sourceIDs: ids,
                    wingID: wingID?.uuidString.lowercased(), lanes: kitLanes, topicsNow: false, now: now)
            }
            await recordMaintenance(report, scope: scope, lanes: lanes, topics: "cycle")
            return .init(data: .object([
                "state": .string(report.completed ? "completed" : "incomplete"),
                "maintenance": maintenanceData(report, scope: scope, lanes: lanes, topics: "cycle")
            ]))

        case .reclassifyFDC(_, let apply, let mode, let limit):
            return try await reclassifyFDC(apply: apply, mode: mode ?? "suspectOnly", limit: limit)
        case .reclassifyFDCScorer(_, let apply, let limit, let selections):
            return try await reclassifyScoredFDC(apply: apply, limit: limit, selections: selections)

        case .fileDataset, .datasetQuery, .datasetStats:
            return try await datasetOutcome(request)

        case .palaceImport(let path, let mode, _, let sentTopics):
            let topics = sentTopics ?? "cycle"
            guard ["cycle", "now"].contains(topics) else { throw AriaV2DataMobilityLower.unavailable(request.tool) }
            let before = Dictionary(uniqueKeysWithValues: try await maintenanceSources().map { ($0.id, maintenanceRevision($0)) })
            let report = try await PalaceBridge(kit: kit).importPalace(
                at: URL(fileURLWithPath: path, isDirectory: true),
                into: handle,
                now: now,
                mode: encodeSpeed(mode)
            )
            let (maintenance, failure) = await importTail(topics: topics) { [self] in
                try await maintenanceSources().filter { before[$0.id] != maintenanceRevision($0) }.map(\.id)
            }
            return palaceOutcome(report, maintenance: maintenance, failure: failure, topics: topics)

        case .jsonImport(let path, _, _, let sentTopics):
            let topics = sentTopics ?? "cycle"
            guard ["cycle", "now"].contains(topics) else { throw AriaV2DataMobilityLower.unavailable(request.tool) }
            let report = try await JsonImportBridge(kit: kit).importSeed(
                at: URL(fileURLWithPath: path),
                into: handle,
                now: now,
                mode: .foreground
            )
            // Everything below runs after the rows are written: the derived-signal
            // tail reports into the receipt and never turns the call into a refusal.
            let imported = Set(report.drawerIDByRecordID.values)
            let (maintenance, failure) = await importTail(topics: topics) { [self] in
                try await maintenanceSources().filter { imported.contains($0.id) }.map(\.id)
            }
            return jsonOutcome(report, maintenance: maintenance, failure: failure, topics: topics)

        case .vaultStatus(let path):
            return vaultStatusOutcome(try VaultTools.statusSnapshot(
                vaultURL: URL(fileURLWithPath: path, isDirectory: true)))

        case .vaultReconcile(let path, let apply, _):
            guard let snapshot = try await VaultTools.reconcileSnapshot(
                kit: kit,
                handle: handle,
                vaultURL: URL(fileURLWithPath: path, isDirectory: true),
                apply: apply,
                now: now
            ) else {
                throw AriaV2DataMobilityLower.Failure.refusal(.init(
                    code: "vault_manifest_missing",
                    message: "No export manifest is available; run moot_vault_export first.",
                    retryable: false
                ))
            }
            return vaultReconcileOutcome(snapshot)

        default:
            throw AriaV2DataMobilityLower.unavailable(request.tool)
        }
    }
}
