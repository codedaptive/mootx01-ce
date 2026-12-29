import Foundation
import Synchronization

/// The notes one resident export rendered, the paths it skipped because their file
/// changed after the service read it, and whether the whole vault write returned.
/// Shared by the export adapter and the service for a single export call.
final class ResidentExportRecord: Sendable {

    private struct State {
        var notes: [ResidentExportedNote] = []
        var drawerIDByLineage: [UUID: String] = [:]
        var skipped: Set<String> = []
        var written = false
    }

    private let state = Mutex(State())

    /// Keep the projection's row id for each exported lineage, which its stamp names.
    func projected(_ drawerIDByLineage: [UUID: String]) {
        state.withLock { $0.drawerIDByLineage = drawerIDByLineage }
    }

    /// Add `paths` to the paths this export skipped: their file changed after the service read it.
    func skip(_ paths: Set<String>) {
        state.withLock { $0.skipped.formUnion(paths) }
    }

    /// Keep the notes rendered for this export, before any of them is written.
    func rendered(_ notes: [ResidentExportedNote]) {
        state.withLock { $0.notes = notes }
    }

    /// Mark the whole vault write, every note and folder index, as returned.
    func markWritten() {
        state.withLock { $0.written = true }
    }

    /// The rendered notes, their lineages' row ids, the skipped paths, and whether
    /// the whole vault write returned.
    func snapshot() -> (
        notes: [ResidentExportedNote], drawerIDByLineage: [UUID: String], skipped: Set<String>, written: Bool
    ) {
        state.withLock { ($0.notes, $0.drawerIDByLineage, $0.skipped, $0.written) }
    }
}
