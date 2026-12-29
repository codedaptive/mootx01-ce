// CommunityTransferCoordinator+ImportPlan.swift
// The import_source and import_plan endpoints: read-only source checks and planning.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Transfer")

extension CommunityTransferCoordinator {
    // MARK: - moot_community_transfer_import_source

    /// Validate a source bookmark and detect its transfer format.
    ///
    /// Read-only: resolves the bookmark to a URL and inspects the file header
    /// to detect the format. No estate reads or writes occur here.
    ///
    /// Returns:
    ///   selected{format} — format recognized (MOOT JSON) or not (Unknown).
    ///   denied{reason}   — bookmark cannot be resolved or file is inaccessible.
    public func importSource(bookmark: Data, displayName: String) async -> JSONValue {
        do {
            let url = try resolveBookmarkToURL(bookmark)
            let format = detectFormat(at: url)
            return SourceSelectionOutcome.selected(format: format).toJSONValue()
        } catch {
            log.error("importSource: bookmark resolution failed: \(error, privacy: .public)")
            return SourceSelectionOutcome.denied(reason: "permission-revoked").toJSONValue()
        }
    }

    // MARK: - moot_community_transfer_import_plan

    /// Plan an import without mutating the estate.
    ///
    /// READ-ONLY: classifies each record in the seed file as recognized,
    /// duplicate, invalid, or conflicting. Queries the estate's occupied
    /// lineage set (active + withdrawn + erased) to detect duplicates.
    /// Zero estate mutations — no capture, no write.
    ///
    /// The returned planToken embeds an estate state fingerprint. If the
    /// estate changes between plan and execute, the fingerprint comparison
    /// in importExecute will report plan-stale.
    ///
    /// Returns:
    ///   planned{plan} — classification complete; executionPermitted reflects
    ///                   whether any records can be imported.
    ///   failed{reason} — file is inaccessible or plan computation failed.
    ///
    /// - Parameter now: the dispatch's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   estate recall and the record classification run at it.
    public func importPlan(bookmark: Data, now: Date) async -> JSONValue {
        do {
            let url = try resolveBookmarkToURL(bookmark)

            // ── 1. Detect format ──────────────────────────────────────────────
            let format = detectFormat(at: url)

            // ── 2. Compute estate fingerprint (occupied lineages) ─────────────
            let occupied = try await occupiedLineageSet(now: now)
            let fingerprint = estateFingerprint(occupied: occupied)

            // ── 3. Classify seed file records (READ-ONLY, no estate writes) ───
            let classification = try classifyImportFile(at: url, occupied: occupied, now: now)

            // ── 4. Build plan ─────────────────────────────────────────────────
            let planUUID = UUID().uuidString.lowercased()
            let planToken = "\(planUUID):\(fingerprint)"

            let estimatedTransfer = max(
                0,
                classification.recognizedCount - classification.policyExclusionCount
            )
            // executionPermitted: true only when the seed file can be passed
            // directly to JsonImportBridge.importSeed, which skips records the
            // estate already holds exactly and refuses a lineage held with
            // anything different (zero writes). A file
            // with duplicates, invalids, or intra-file conflicts cannot be
            // imported — the client must supply a "clean" file. The plan
            // tells the client exactly what's wrong.
            let executionPermitted = format.recognized
                && estimatedTransfer > 0
                && classification.formatValid
                && classification.duplicateCount == 0
                && classification.invalidCount == 0
                && classification.conflictCount == 0

            let plan = TransferPlan(
                format: format,
                candidateCount: classification.candidateCount,
                conflictCount: classification.conflictCount,
                invalidCount: classification.invalidCount,
                policyExclusionCount: classification.policyExclusionCount,
                estimatedTransferCount: estimatedTransfer,
                executionPermitted: executionPermitted,
                planToken: planToken
            )

            // Store plan in memory so execute can look it up.
            plans[planUUID] = TransferPlanRecord(
                kind: .import,
                estateFingerprint: fingerprint,
                executionPermitted: executionPermitted,
                sourceURL: url,
                destDirURL: nil,
                destFileName: nil,
                scopeToken: nil,
                estimatedTransferCount: estimatedTransfer,
                policyExclusionCount: classification.policyExclusionCount,
                candidateCount: classification.candidateCount
            )

            let planSummary = "candidates=\(classification.candidateCount) recognized=\(classification.recognizedCount) dups=\(classification.duplicateCount) invalid=\(classification.invalidCount)"
            log.info("\(planSummary, privacy: .public)")
            return TransferPlanOutcome.planned(plan: plan).toJSONValue()

        } catch {
            log.error("importPlan: failed: \(error, privacy: .public)")
            return TransferPlanOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }
    }
}
