// VaultTools+ReconcileSnapshot.swift
// Vault drift detection and the reconcile review gate.
//
// One function of ~153 lines with its doc comment; splitting it would change its
// logic, so this file stays over the 150-line limit.

import Foundation
import GeniusLocusKit
import VaultKit

extension VaultTools {

    /// Re-hash the vault, report drift against the export manifest, and
    /// surface the FULL import set — the review gate.
    ///
    /// Both modes compute and list the same import set: the changed /
    /// needs-review candidates union the notes the estate does not hold
    /// ("missing"), derived by one body of VaultBridge code
    /// (`reconcileSelection` / `importVaultReconciling`). The MCP surface is
    /// stateless across calls, so the gate is a deterministic recompute:
    /// apply re-derives the selection rather than trusting a caller-supplied
    /// one, and can never import a note the dry-run would not have listed.
    ///
    /// Dry-run mode (`apply=false`, the default): lists the import set and
    /// writes nothing. Each candidate is reported with its stableSourceKey
    /// and new SHA-256. Deletions are always reported only; no drawer is
    /// ever expunged here.
    ///
    /// Apply mode (`apply=true`): imports exactly the surfaced set
    /// synchronously (idempotent per note's `stableSourceKey` — a
    /// re-reconcile after a partial run is safe), then re-stamps a manifest
    /// that has a `version` for the imported paths, certifying them. A legacy
    /// manifest (no `version`) is left unchanged and `restampedCount` is nil,
    /// so its surfaced notes surface again on the next reconcile. Deletions
    /// are reported only, never actioned. A manifest newer than
    /// `VaultExportManifest.schemaVersion` is refused before the import, so
    /// a refused apply writes nothing.
    ///
    /// `now` is the operation instant, supplied by the caller (determinism
    /// rule — this method never reads the wall clock).
    static func reconcileSnapshot(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        vaultURL: URL,
        apply: Bool,
        now: Date
    ) async throws -> VaultReconcileSnapshot? {
        guard let manifest = try VaultExportManifest.read(vaultURL: vaultURL) else {
            return nil
        }
        let current = try hashAllNotes(vaultURL: vaultURL)

        // A manifest entry is only trustworthy as a certification of
        // vault↔estate agreement on schema v2+ (stamped from the export's
        // written-paths receipt, or re-stamped by a reconcile apply). A
        // legacy manifest was built by hashing every `.md` on disk — after
        // such a "manifest reset" its prior hashes are unavailable and a
        // hash match proves nothing about the estate's record.
        let manifestCertifies = (manifest.version ?? 0) >= VaultExportManifest.schemaVersion

        // Drift = exact hash compare of the current note set against the
        // export stamp. A path present now but absent from the manifest is
        // added; a path whose SHA-256 differs is modified; a path in the
        // manifest but gone from disk is deleted.
        var added: [String] = []
        var modified: [String] = []
        for (path, hash) in current {
            if let stamped = manifest.files[path] {
                if stamped.sha256 != hash { modified.append(path) }
            } else {
                added.append(path)
            }
        }
        let deleted = manifest.files.keys.filter { current[$0] == nil }
        added.sort(); modified.sort()
        let deletedSorted = deleted.sorted()

        // Candidate paths: the notes classified changed / needs-review.
        // Certified (v2) manifest: the added and modified notes — what the
        // manifest diff can establish. Legacy manifest: EVERY note currently
        // on disk. A note whose content differs from the estate's record must
        // be reported as changed, and with prior hashes unavailable the safe
        // classification is "changed / needs review", never "unchanged" —
        // fail toward surfacing, not toward silence. The import's
        // content-idempotent check absorbs the over-selection without a
        // write.
        let candidatePaths = manifestCertifies ? Set(added + modified) : Set(current.keys)
        // The review gate: the FULL import set — candidates
        // union the notes the estate does not hold ("missing") — is computed
        // by one body of VaultBridge code and surfaced in BOTH modes. The
        // dry-run lists exactly what an apply over the same vault + estate
        // state imports, so apply can never import a note the review step
        // would not have listed. Deterministic recompute IS the gate: the MCP
        // surface is stateless across calls, so apply re-derives the same
        // selection rather than trusting a caller-supplied one.
        let bridge = VaultBridge(kit: kit)
        let selected: Set<String>
        let report: ImportReport?
        if apply {
            // A manifest newer than this build can merge stops the apply
            // here, before the import writes to the estate.
            try requireMergeableManifest(manifest)
            // Single estate snapshot: importVaultReconciling computes the
            // selection and imports it in one pass, then returns both.
            let outcome = try await bridge.importVaultReconciling(
                at: vaultURL,
                allPaths: Set(current.keys),
                candidatePaths: candidatePaths,
                into: handle,
                now: now,
                mode: .foreground)
            selected = outcome.selectedPaths
            report = outcome.report
        } else {
            // Dry-run: same selection, computed without importing (one estate
            // snapshot, no note read, nothing written).
            selected = try await bridge.reconcileSelection(
                allPaths: Set(current.keys),
                candidatePaths: candidatePaths,
                into: handle,
                now: now)
            report = nil
        }
        let missingSorted = selected.subtracting(candidatePaths).sorted()

        let restamps = report != nil && manifest.version != nil
        if restamps {
            // Re-stamp: the import above made the estate agree with the disk
            // content hashed at reconcile start, so each imported path's stamp
            // becomes a true certification (schema v2). Without this, a
            // surfaced note (foreign or scope-excluded) would re-surface on
            // every reconcile. Stamps reuse the hashes captured in `current`
            // above: if a file changed mid-apply, the stale stamp fails toward
            // surfacing on the next reconcile. VaultKit's merge keeps the
            // entries other writers stamped on a v2 manifest, including paths
            // gone from disk, so deletions keep reporting. A legacy manifest
            // (no `version`) is not re-stamped and stays as it is. The dry-run
            // branch writes nothing.
            var stamps: [String: VaultExportManifestEntry] = [:]
            for path in selected {
                if let hash = current[path] {
                    stamps[path] = VaultExportManifestEntry(sha256: hash, drawerID: nil)
                }
            }
            try VaultExportManifest.merge(stamps, stampedAt: now, vaultURL: vaultURL)
        }
        let candidates = candidatePaths.sorted().map { path in
            VaultReconcileCandidate(
                stableSourceKey: path.hasSuffix(".md") ? String(path.dropLast(3)) : path,
                vaultPath: path,
                sha256: current[path] ?? "")
        }
        return .init(
            added: added,
            modified: modified,
            deleted: deletedSorted,
            candidates: candidates,
            missing: missingSorted,
            importSetCount: selected.count,
            candidateCount: candidatePaths.count,
            applied: apply,
            importReport: report,
            manifestWasLegacy: !manifestCertifies,
            restampedCount: restamps ? selected.count : nil)
    }
}
