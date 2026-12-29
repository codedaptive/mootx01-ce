// UpgradeCommand+repoSlug.swift
//
// The GitHub repo slug the upgrade queries and downloads from.

import Foundation

extension UpgradeCommand {
    /// GitHub repo slug the upgrade queries and downloads from.
    ///
    /// Defaults to the public CE repo; MOOTX01_REPO overrides it — the same
    /// env override install.sh honors — so internal (ee) builds can point at
    /// their private repo.
    static func repoSlug() -> String {
        // An empty override is no override, never a malformed slug.
        ProcessInfo.processInfo.environment["MOOTX01_REPO"].flatMap { $0.isEmpty ? nil : $0 } ?? "codedaptive/mootx01-ce"
    }
}
