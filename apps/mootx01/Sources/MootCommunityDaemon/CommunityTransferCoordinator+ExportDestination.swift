// CommunityTransferCoordinator+ExportDestination.swift
// The export_destination and export_scopes endpoints.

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
    // MARK: - moot_community_transfer_export_destination

    /// Validate an export destination bookmark.
    ///
    /// Read-only: resolves the bookmark to a URL, verifies the directory is
    /// accessible and that no entry already sits at the directory and
    /// `fileName`. Does not write anything to disk. A `fileName` that fails
    /// validation is not judged here; exportPlan denies it.
    ///
    /// Returns:
    ///   selected — destination is writable.
    ///   denied{reason} — "permission-revoked" (bookmark unresolvable or
    ///     destination inaccessible) or "destination-exists" (an entry of any
    ///     kind is already at the directory and name).
    public func exportDestination(bookmark: Data, fileName: String) async -> JSONValue {
        do {
            let dirURL = try resolveBookmarkToURL(bookmark)
            // Verify directory accessibility.
            var isDir: ObjCBool = false
            guard FileManager.default.fileExists(atPath: dirURL.path, isDirectory: &isDir),
                  isDir.boolValue else {
                return ExportDestinationOutcome.denied(reason: "permission-revoked").toJSONValue()
            }
            if validateFileName(fileName, relativeTo: dirURL) == nil,
               exportEntryExists(at: dirURL.appendingPathComponent(fileName)) {
                return ExportDestinationOutcome.denied(reason: "destination-exists").toJSONValue()
            }
            return ExportDestinationOutcome.selected.toJSONValue()
        } catch {
            log.error("exportDestination: \(error, privacy: .public)")
            return ExportDestinationOutcome.denied(reason: "permission-revoked").toJSONValue()
        }
    }

    // MARK: - moot_community_transfer_export_scopes

    /// Return the available export scopes with real candidate counts from
    /// the current estate + capture-ledger effective policy.
    ///
    /// Read-only: calls kit.recall to count exportable drawers per scope.
    /// Currently exposes a single "eligible-all" scope backed by
    /// VaultExportScope.exportable (drawers with exportability == .public_,
    /// currently-believed, any confirmation state).
    ///
    /// Returns: ExportScopes{scopes: [ExportScope]}
    ///
    /// - Parameter now: the dispatch's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   estate recall runs at it.
    public func exportScopes(now: Date) async -> JSONValue {
        do {
            // Count drawers that pass the .exportable scope filter.
            // Uses the same recall frame DrawerMapping.export uses for
            // VaultExportScope.exportable — currentlyBelieve + exportable +
            // any confirmation — to give an honest candidate count.
            let exportable = try await kit.recall(
                handle,
                RecallFrame(
                    filterChain: VaultExportScope.exportable.filterChain
                        + [.sensitivityAtMost(.secret)],
                    hydrationLevel: .structured,
                    limit: 10_000_000
                ),
                now: now
            )
            let scope = ExportScope(
                scopeToken: "eligible-all",
                candidateCount: exportable.count,
                description: "All currently export-eligible records"
            )
            return ExportScopesResult(scopes: [scope]).toJSONValue()
        } catch {
            log.error("exportScopes: recall failed: \(error, privacy: .public)")
            return ExportScopesResult(scopes: []).toJSONValue()
        }
    }
}
