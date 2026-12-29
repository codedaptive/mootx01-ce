import Foundation

// VaultBridge.DrawerState, the existing-drawer snapshot every import entry point needs.
extension VaultBridge {

    // MARK: - Snapshot helpers

    /// The existing-drawer snapshot every import entry point needs. Named so a
    /// caller that must consult it BEFORE deciding which notes to read can hold
    /// it and hand it back to `importNotes` instead of scanning twice.
    typealias DrawerState = (
        lineageIDs: Set<UUID>,
        wings: Set<String>,
        contentByLineage: [UUID: String],
        stableSourceKeyByLineage: [UUID: String]
    )
}
