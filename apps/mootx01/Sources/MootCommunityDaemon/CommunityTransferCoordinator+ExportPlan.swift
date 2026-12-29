// CommunityTransferCoordinator+ExportPlan.swift
// The export_plan endpoint: read-only export planning.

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
    // MARK: - moot_community_transfer_export_plan

    /// Plan an export without writing the final output.
    ///
    /// READ-ONLY: queries the estate for the count of drawers matching the
    /// requested scope. Applies the privacy-tier rules to compute
    /// policyExclusionCount (secret + private-tier exclusions). No file is
    /// written; no estate mutation occurs.
    ///
    /// Plan invariant: estimatedTransferCount + policyExclusionCount <= candidateCount
    ///
    /// Returns:
    ///   planned{plan} — planning complete.
    ///   denied{reason} — fileName rejected: "input-malformed" or "destination-forbidden";
    ///     or "destination-exists" when an entry is already at the directory and name.
    ///   failed{reason} — scope unknown, bookmark invalid, or estate error.
    ///
    /// - Parameter now: the dispatch's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   estate recall runs at it.
    public func exportPlan(bookmark: Data, fileName: String, scopeToken: String, now: Date) async -> JSONValue {
        do {
            let dirURL = try resolveBookmarkToURL(bookmark)

            // Validate fileName before any use. A caller-supplied fileName used in
            // appendingPathComponent can escape the bookmark-granted directory via '../..'
            // components. Reject empty names, path separators, and '.'/'..', and verify
            // the resolved parent equals the granted directory after standardization.
            if let deniedReason = validateFileName(fileName, relativeTo: dirURL) {
                log.error("exportPlan: fileName validation failed — \(deniedReason, privacy: .public)")
                return TransferPlanOutcome.denied(reason: deniedReason).toJSONValue()
            }
            if exportEntryExists(at: dirURL.appendingPathComponent(fileName)) {
                log.error("exportPlan: denied — destination-exists")
                return TransferPlanOutcome.denied(reason: "destination-exists").toJSONValue()
            }

            // Resolve scope token to VaultExportScope.
            guard let exportScope = resolveScope(token: scopeToken) else {
                log.error("exportPlan: unknown scopeToken '\(scopeToken, privacy: .public)'")
                return TransferPlanOutcome.failed(reason: "policy-refused").toJSONValue()
            }

            // Count drawers that match the scope filter (with privacy-tier rules).
            let allInScope = try await kit.recall(
                handle,
                RecallFrame(
                    filterChain: exportScope.filterChain + [.sensitivityAtMost(.secret)],
                    hydrationLevel: .structured,
                    limit: 10_000_000
                ),
                now: now
            )

            // Apply privacy-tier exclusions (same logic as DrawerMapping.export):
            //   secret tier: never exports (excluded above by .sensitivityAtMost(.secret))
            //   private tier: excluded unless scope is .believedIncludingPrivate
            let privateExcluded = exportScope.includesPrivateTier ? 0 :
                allInScope.filter { $0.sensitivity == .restricted }.count
            let candidateCount = allInScope.count
            let policyExclusionCount = privateExcluded
            let estimatedTransfer = candidateCount - policyExclusionCount

            // Compute estate fingerprint (count-based for export).
            let occupied = try await occupiedLineageSet(now: now)
            let fingerprint = estateFingerprint(occupied: occupied)
            let planUUID = UUID().uuidString.lowercased()
            let planToken = "\(planUUID):\(fingerprint)"

            let plan = TransferPlan(
                format: TransferFormat(name: "MOOT JSON", recognized: true),
                candidateCount: candidateCount,
                conflictCount: 0,
                invalidCount: 0,
                policyExclusionCount: policyExclusionCount,
                estimatedTransferCount: max(0, estimatedTransfer),
                executionPermitted: estimatedTransfer > 0,
                planToken: planToken
            )

            // Store plan in memory.
            plans[planUUID] = TransferPlanRecord(
                kind: .export,
                estateFingerprint: fingerprint,
                executionPermitted: plan.executionPermitted,
                sourceURL: nil,
                destDirURL: dirURL,
                destFileName: fileName,
                scopeToken: scopeToken,
                estimatedTransferCount: max(0, estimatedTransfer),
                policyExclusionCount: policyExclusionCount,
                candidateCount: candidateCount
            )

            let exportSummary = "candidates=\(candidateCount) excluded=\(policyExclusionCount) estimated=\(max(0, estimatedTransfer))"
            log.info("\(exportSummary, privacy: .public)")
            return TransferPlanOutcome.planned(plan: plan).toJSONValue()

        } catch {
            log.error("exportPlan: failed: \(error, privacy: .public)")
            return TransferPlanOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }
    }
}
