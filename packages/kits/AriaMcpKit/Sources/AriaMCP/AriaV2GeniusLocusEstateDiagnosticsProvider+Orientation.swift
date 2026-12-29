import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

extension AriaV2GeniusLocusEstateDiagnosticsProvider {
    public func ping(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2EstatePingResult {
        try validate(context)
        // Evaluate the upstream-release provider here (async, orientation-only).
        // Not evaluated for other operations — the host rate-limits its network
        // probe and this is the sole call point for the two orientation tools.
        let updateAdvisory = await context.updateAdvisoryProvider?()
        switch await kit.mountState(for: handle) {
        case .mounted:
            // The LSA retrain backstop is a hardcoded absurd size; an estate
            // that reaches it says so on every ping.
            let rows = try await kit.countDrawerRows(in: handle)
            let backstop = GeniusLocusKit.lsaRetrainingDocumentBackstop
            let degraded = rows >= backstop
                ? "LSA retraining DEGRADED due to size: \(rows) drawers reach the \(backstop) document backstop; the dense basis no longer retrains"
                : nil
            return .mounted(AriaV2EstatePingData(
                estateID: handle.estateUUID,
                estateName: handle.estateName,
                state: "mounted",
                buildSerial: context.buildSerial,
                versionSkewAdvisory: context.versionSkewAdvisory,
                updateAdvisory: updateAdvisory,
                lsaRetrainingDegraded: degraded))
        case .quiesced, .draining:
            return .refusal(.init(
                code: "estate_unavailable",
                message: "The selected estate is quiesced and not accepting new work.",
                retryable: false))
        case .unmounted, .none:
            return .refusal(.init(
                code: "estate_unavailable",
                message: "The selected estate is not mounted; re-open or re-provision it.",
                retryable: true))
        }
    }

    public func status(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2EstateStatusData {
        try validate(context)
        // Evaluate the upstream-release provider here (async, orientation-only).
        // Not evaluated for other operations — identical rationale as ping above.
        let updateAdvisory = await context.updateAdvisoryProvider?()
        // Counted by the store, never by loading rows: the visible
        // (untombstoned, bulk-exportable) drawers in Cluster A, the visible
        // drawers with content (subject-eligible) and those carrying a
        // subject, and the active facts that pass derivation acceptance,
        // provisional or accepted.
        let drawerCounts = try await kit.countStatusDrawers(in: handle)
        let factCounts = try await kit.countStatusKGFacts(in: handle)
        let drains = try await typedDrains(now: context.now())
        // FDC recalculation state: compare the stored floor meta key against
        // the current recalculation version. See contract §5.
        let fdcFloor = try await kit.meta(in: handle, key: AriaV2GeniusLocusDataMobilityAuthority.fdcRecalcedDataVersionMetaKey)
        let fdcRecalculation: String
        if fdcFloor == FDC.recalculationVersion {
            fdcRecalculation = "current"
        } else if fdcFloor == nil {
            fdcRecalculation = "missing"
        } else {
            fdcRecalculation = "stale"
        }
        // Every one of these is best-effort: a diagnostics read must not fail
        // because one of its fields could not be gathered.
        let recallTraceCount = try? await kit.countRecallTraces(handle)
        let syncState = (try? await kit.syncStateToken(for: handle)) ?? "local-only"
        // Subject debt over the sensitivity-visible set. Empty content is not
        // eligible for a subject, so it is excluded from both sides rather
        // than counted as permanently missing (`drawerCounts`).
        var migration: AriaV2SharedContentMigration?
        if let reclaim = try? await kit.sharedContentReclaimStatus(handle: handle),
           let state = reclaim.state {
            migration = AriaV2SharedContentMigration(
                state: state.rawValue,
                estimatedReclaimableBytes: reclaim.estimatedReclaimableBytes.map { Int64($0) },
                reclaimedBytes: reclaim.reclaimedBytes.map { Int64($0) })
        }
        return AriaV2EstateStatusData(
            estateID: handle.estateUUID,
            estateName: handle.estateName,
            memoryCount: drawerCounts.active,
            factCount: factCounts.active,
            drains: drains,
            fdcRecalculation: fdcRecalculation,
            recallTraceCount: recallTraceCount,
            syncState: syncState,
            subjectsBearing: drawerCounts.subjectBearing,
            subjectsEligible: drawerCounts.subjectEligible,
            sharedContentMigration: migration,
            versionSkewAdvisory: context.versionSkewAdvisory,
            updateAdvisory: updateAdvisory,
            signals: try await kit.signalCapabilities(handle),
            factConfidenceFloor: try await kit.provisionedFactConfidenceFloor(for: handle),
            encoders: await kit.encoderPlacements(for: handle).map(AriaV2EncoderPlacementEntry.init),
            factModels: ModelPlacements.shared.all().map(AriaV2FactModelPlacementEntry.init))
    }
}
