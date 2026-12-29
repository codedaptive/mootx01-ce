import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.export, the estate-to-vault projection (public and withholding overloads).
extension VaultBridge {

    // MARK: - Export

    /// Project an estate to a Markdown vault — drawers → notes,
    /// `.references` tunnels → wikilinks, room → folders,
    /// provenance/anchors → frontmatter. One vault per MOOT.
    ///
    /// Enforces the data-movement privacy tiers on this bulk
    /// channel: secret-tier drawers never export, private-tier drawers
    /// export only under `.believedIncludingPrivate`, and every tier
    /// drawer exclusion is counted in the returned `ExportReport` — visible,
    /// never silent. A successful run writes one audit receipt to the
    /// estate's diary (see `writeExportReceipt`).
    ///
    /// - Parameters:
    ///   - handle: the estate to project.
    ///   - vaultURL: the vault root directory to write under.
    ///   - scope: which drawers to include. Defaults to `.exportable`: only
    ///     drawers explicitly marked exportable, so a default disk export never
    ///     writes non-exportable or private rows. Broader scopes
    ///     (`.believed`, `.believedIncludingPrivate`) are explicit opt-ins.
    ///   - now: the operation instant, supplied by the caller (determinism
    ///     rule — the bridge never reads the wall clock) and stamped on the
    ///     audit receipt.
    /// - Returns: an `ExportReport` with the exported-note count and the
    ///   per-tier exclusion counts.
    @discardableResult
    public func export(
        estate handle: EstateHandle,
        to vaultURL: URL,
        scope: VaultExportScope = .exportable,
        now: Date,
        progress: VaultProgress? = nil
    ) async throws -> ExportReport {
        try await export(
            estate: handle, to: vaultURL, scope: scope, now: now,
            progress: progress, withholdingPaths: []
        )
    }

    /// Export without writing or receipting withheld paths: `withholdingPaths` (the
    /// resident inbound screen's holds) and the paths `onProjection` returns.
    /// `onProjection`, when given, is called once with the mapping's projection
    /// right after it is built and before the adapter writes anything.
    /// A `WithholdingVaultAdapter` receives the full projection and the withheld set,
    /// so links and indexes stay stable while withheld paths are left untouched;
    /// they are not counted in `notesExported` nor listed in `notePaths`. Any other
    /// adapter exports only with an empty withheld set; a non-empty
    /// `withholdingPaths` throws `VaultKitError.adapterError` before the projection,
    /// and a non-empty set returned by `onProjection` throws it after the callback,
    /// in both cases before anything is written or receipted.
    @discardableResult
    func export(
        estate handle: EstateHandle,
        to vaultURL: URL,
        scope: VaultExportScope,
        now: Date,
        progress: VaultProgress?,
        withholdingPaths: Set<String>,
        onProjection: (@Sendable (DrawerMapping.ExportProjection) -> Set<String>)? = nil
    ) async throws -> ExportReport {
        let withholdingAdapter = adapter as? any WithholdingVaultAdapter
        let refusal = VaultKitError.adapterError("This vault adapter cannot withhold paths, so the export is refused")
        guard withholdingAdapter != nil || withholdingPaths.isEmpty else { throw refusal }
        let projection = try await mapping.export(kit: kit, handle: handle, now: now, scope: scope)
        let withheld = withholdingPaths.union(onProjection?(projection) ?? [])
        guard withholdingAdapter != nil || withheld.isEmpty else { throw refusal }
        if let withholdingAdapter {
            try withholdingAdapter.fromIR(
                projection.notes, to: vaultURL, progress: progress, withholding: withheld
            )
        } else {
            try adapter.fromIR(projection.notes, to: vaultURL, progress: progress)
        }
        let writtenPaths = projection.notes.map { $0.stableSourceKey + ".md" }
            .filter { !withheld.contains($0) }
        let report = ExportReport(
            notesExported: writtenPaths.count,
            excludedSecretTier: projection.excludedSecretTier,
            excludedPrivateTier: projection.excludedPrivateTier,
            scope: scope,
            // Only actual note writes certify agreement. Withheld paths and the
            // separately emitted index.md navigation files never enter
            // this receipt; the adapter still sees every note for link resolution.
            notePaths: writtenPaths
        )
        try await writeExportReceipt(report, destination: vaultURL.path, handle: handle, now: now)
        Self.log.info("exported \(report.notesExported, privacy: .public) notes to vault (scope: \(scope.rawValue, privacy: .public), excluded secret: \(report.excludedSecretTier, privacy: .public), excluded private: \(report.excludedPrivateTier, privacy: .public))")
        return report
    }
}
