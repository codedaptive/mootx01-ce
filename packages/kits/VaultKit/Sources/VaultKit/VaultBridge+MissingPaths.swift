import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.missingPaths, the vault paths the estate holds under neither import identity.
extension VaultBridge {

    /// The missing set: vault paths the estate does not hold under either
    /// identity a note could have been imported under (the path's lineage for
    /// foreign notes; the export path for round-tripped notes). Shared by
    /// `reconcileSelection` (dry-run) and `importVaultReconciling` (apply) so
    /// the surfaced set and the imported set are computed by one body of code.
    func missingPaths(
        allPaths: Set<String>,
        candidatePaths: Set<String>,
        drawerState: DrawerState
    ) -> Set<String> {
        let exportPaths = Set(drawerState.stableSourceKeyByLineage.values)
        var missing: Set<String> = []
        for path in allPaths where !candidatePaths.contains(path) {
            let stableKey = ObsidianAdapter.dropMarkdownExtension(path)
            let pathLineage = DrawerMapping.lineageID(forStableSourceKey: stableKey)
            if !drawerState.lineageIDs.contains(pathLineage), !exportPaths.contains(stableKey) {
                missing.insert(path)
            }
        }
        return missing
    }
}
