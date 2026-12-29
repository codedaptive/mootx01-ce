import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.importVault, the whole-vault and path-filtered vault imports.
extension VaultBridge {

    // MARK: - Import

    /// Import a Markdown vault into an estate via the capture seam.
    ///
    /// Idempotent on each note's `stableSourceKey`: a re-import supersedes
    /// the existing drawer (no duplicate) and creates no duplicate
    /// tunnels. Every captured drawer satisfies invariant I-5.
    ///
    /// Import is ungated (data-movement privacy tiers: arrival is free), but each note's
    /// sensitivity tier is preserved from the IR when the adapter supplies
    /// it (`sensitivity` frontmatter → `CaptureFrame.sensitivity`). A
    /// successful run writes one audit receipt to the estate's diary (see
    /// `writeImportReceipt`).
    ///
    /// An import into an estate waits while another import into that estate holds it.
    ///
    /// - Parameters:
    ///   - vaultURL: the vault root directory to read.
    ///   - handle: the estate to import into.
    ///   - now: the operation instant, supplied by the caller (determinism
    ///     rule — the bridge never reads the wall clock) and stamped on the
    ///     audit receipt.
    /// - Returns: an `ImportReport` with written/updated/tunnel/skipped
    ///   and FDC-classified counts.
    /// - Parameter mode: encode SPEED for the import's background encoding —
    ///   `.foreground` (default) drains hard, `.background` yields for very large
    ///   imports. SPEED only; the WRITE strategy (one bulk `captureBatch`
    ///   transaction vs per-item streaming) is chosen automatically by source
    ///   size (`ImportPolicy.streamThreshold`). PalaceBridge always writes bulk,
    ///   in `ImportPolicy.bulkWindow` windows.
    /// - Throws: `CancellationError` when the task is cancelled while it waits for another
    ///   import into the same estate, before anything is written.
    public func importVault(
        at vaultURL: URL,
        into handle: EstateHandle,
        now: Date,
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> ImportReport {
        let notes = try adapter.toIR(vaultURL: vaultURL)
        return try await importNotes(notes, into: handle, source: vaultURL.path, now: now, mode: mode)
    }

    /// Import a filtered subset of a Markdown vault into an estate.
    ///
    /// Identical to `importVault(at:into:now:)` but restricts the import
    /// to notes whose vault-relative path is in `includingPaths`. Used by
    /// `moot_vault_reconcile` apply mode so only the added/modified
    /// candidates land in the estate and `drawersUpdated` reports the
    /// candidate count (M), not the full vault size (N).
    ///
    /// The selection is pushed into the adapter, so a note outside
    /// `includingPaths` is never read from disk and never parsed — the import
    /// costs the candidate count, not the vault size. Idempotence per
    /// `stableSourceKey` is preserved: a candidate already present in the
    /// estate is updated, not duplicated.
    ///
    /// An import into an estate waits while another import into that estate holds it.
    ///
    /// - Parameters:
    ///   - vaultURL: the vault root directory to read.
    ///   - includingPaths: vault-relative paths (e.g. `"Chem/Benzene.md"`)
    ///     of the notes to process. Paths not present on disk are silently
    ///     ignored (forward-slash, same format as the manifest keys).
    ///   - handle: the estate to import into.
    ///   - now: the operation instant, supplied by the caller (determinism
    ///     rule — the bridge never reads the wall clock) and stamped on the
    ///     audit receipt.
    ///   - mode: encode SPEED (`.foreground` default / `.background`). The write
    ///     strategy is size-gated automatically (`ImportPolicy`) — a small
    ///     reconcile candidate set writes in one bulk transaction, a huge one
    ///     streams per-item.
    /// - Returns: an `ImportReport` reflecting only the candidate set.
    /// - Throws: `CancellationError` when the task is cancelled while it waits for another
    ///   import into the same estate, before anything is written.
    public func importVault(
        at vaultURL: URL,
        includingPaths candidatePaths: Set<String>,
        into handle: EstateHandle,
        now: Date,
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> ImportReport {
        let notes = try adapter.toIR(vaultURL: vaultURL, includingPaths: candidatePaths)
        return try await importNotes(notes, into: handle, source: vaultURL.path, now: now, mode: mode)
    }
}
