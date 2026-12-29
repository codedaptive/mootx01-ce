import Foundation
import LocusKit

extension VaultResidentService {

    /// What `survivors` with no baseline are decided against by
    /// `ResidentRestartDecision`: every previewed lineage under `classify`,
    /// otherwise only those of survivors at a path an export skipped (that export
    /// gave them no baseline, so their stamp decides them as at a restart). Empty,
    /// with no manifest read, when neither applies.
    func restartInputs(
        for survivors: [NoteIR], in existingDrawers: [Drawer], classify: Bool
    ) async throws -> (lineages: [String: UUID], manifest: VaultExportManifest?) {
        let skippedPaths = Set(survivors.map { $0.stableSourceKey + ".md" }.filter { readTexts.isSkipped($0) })
        guard classify || !skippedPaths.isEmpty else { return ([:], nil) }
        let lineages = try await startupMappedLineages(for: survivors, in: existingDrawers)
        return (
            classify ? lineages : lineages.filter { skippedPaths.contains($0.key + ".md") },
            ResidentManifestStamps.readForRestart(from: files)
        )
    }
}
