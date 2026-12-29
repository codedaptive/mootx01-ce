// DrawerStore+getDrawer.swift
//
// `getDrawer`: Look up a drawer through the shared spellings.

import Foundation

extension DrawerStore {
    /// Look up a drawer through the shared spellings. Returns its stored id,
    /// preferring exact caller text, then uppercase UUID, then lowercase UUID;
    /// returns nil on miss.
    public func getDrawer(id: String) async throws -> Drawer? {
        try await preferredDrawers(ids: [id])[Data(id.utf8)]?.get()
    }
}
