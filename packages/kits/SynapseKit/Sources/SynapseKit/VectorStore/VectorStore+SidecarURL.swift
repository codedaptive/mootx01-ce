// VectorStore+SidecarURL.swift
// The conventional resident-array sidecar path for an estate.

import Foundation
import PersistenceKit

extension VectorStore {

    // MARK: - Sidecar path convention

    /// Derive the conventional resident-array sidecar URL for an estate's
    /// storage: a `.vec` file beside the SQLite database
    /// (`<estate>.sqlite` → `<estate>.vectors.vec`).
    ///
    /// Returns nil for non-file backends (in-memory, PostgreSQL) where a local
    /// sidecar does not apply — those rebuild the resident array from the table
    /// on each open, which is correct for ephemeral / server-hosted backends.
    /// The `.vec` filename convention lives here in SynapseKit (the kit that owns
    /// the sidecar format) so every caller derives the same stable path.
    public static func defaultSidecarURL(for storage: any Storage) -> URL? {
        guard case let .sqlite(url, _) = storage.configuration.backend else { return nil }
        return url.deletingPathExtension().appendingPathExtension("vectors.vec")
    }
}
