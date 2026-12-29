// Installer+CopyResourceBundles.swift
//
// Carries the SPM resource bundles beside a placed binary.

import Foundation

extension Installer {
    /// Copy every SPM resource bundle (`*.bundle`) that sits beside `source`
    /// into `destDir`, replacing any prior copy. SwiftPM emits a
    /// `<Target>_<Target>.bundle` next to the executable for each linked target
    /// that declares resources; a binary built with `Bundle.module` resolves
    /// these relative to its own location at static-init time and fatalErrors if
    /// they are missing. Placement copies the executable alone by default, so
    /// this must run after every binary copy to keep the bundles co-located.
    ///
    /// Kept general on purpose: it copies ALL `.bundle` siblings, not a hardcoded
    /// list, so a future target adding resources is carried automatically without
    /// another installer change.
    ///
    /// - Parameters:
    ///   - source: the resolved source binary; its parent directory is scanned.
    ///   - destDir: the install bin directory the bundles are copied into.
    /// - Throws: filesystem errors (copy or remove failure).
    static func copyResourceBundles(besideSource source: URL, toDir destDir: URL) throws {
        let fm = FileManager.default
        let sourceDir = source.deletingLastPathComponent()
        // Already co-located — e.g. the macOS .pkg placed the binary AND its
        // bundles into the install dir, and we're "placing" onto that same dir.
        // A per-bundle remove-then-copy would delete the bundle and then fail to
        // copy it from itself ("no such file"), which would abort the moot-mgr install.
        if sourceDir.standardizedFileURL.path == destDir.standardizedFileURL.path {
            return
        }
        guard let siblings = try? fm.contentsOfDirectory(
            at: sourceDir,
            includingPropertiesForKeys: nil,
            options: [.skipsHiddenFiles]
        ) else { return }

        for sibling in siblings where sibling.pathExtension == "bundle" {
            let destBundle = destDir.appendingPathComponent(sibling.lastPathComponent)
            // Replace any stale copy so a re-install/upgrade refreshes bundle
            // contents (the JSON data files inside can change between builds).
            if fm.fileExists(atPath: destBundle.path) {
                try fm.removeItem(at: destBundle)
            }
            try fm.copyItem(at: sibling, to: destBundle)
        }
    }
}
