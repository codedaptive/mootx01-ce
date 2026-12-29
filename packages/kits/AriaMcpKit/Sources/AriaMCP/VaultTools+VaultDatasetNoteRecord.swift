// VaultTools+VaultDatasetNoteRecord.swift
// The dataset handle note record the vault dataset round trip passes between steps.

import Foundation

extension VaultTools {

    // MARK: - Dataset round-trip helpers
    //
    // These helpers power the export companion CSV write and the import direct
    // estate path that bypasses DrawerMapping (which does not re-honour contentKind).

    /// A dataset handle note record from a vault scan.
    ///
    /// Declared as a `Sendable` struct (rather than a named tuple) so it can be
/// captured safely in the unstructured `Task` inside `launchImport`.
    struct VaultDatasetNoteRecord: Sendable {
        let path: String
        let frontmatter: [String: String]
        let body: String
    }
}
