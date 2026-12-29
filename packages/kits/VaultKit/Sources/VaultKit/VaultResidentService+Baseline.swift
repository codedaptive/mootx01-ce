import Foundation
import LocusKit

extension VaultResidentService {

    /// The believed drawer of `lineage` among `drawers`, if there is one.
    static func believedDrawer(of lineage: UUID, in drawers: [Drawer]) -> Drawer? {
        drawers.first { $0.lineageID == lineage && $0.isCurrentlyBelieved }
    }

    /// Record a lineage's agreed state. Only an export moves a lineage to another
    /// path; the old path then keeps its last agreed text, so the unchanged old file
    /// is no conflict and an edit there is a stale-path conflict.
    func setBaseline(_ synced: SyncedNote, for lineage: UUID) {
        if let previous = syncedNotes[lineage], previous.vaultPath != synced.vaultPath {
            stalePathTexts[previous.vaultPath] = previous.vaultText
        }
        stalePathTexts[synced.vaultPath] = nil
        syncedNotes[lineage] = synced
    }
}
