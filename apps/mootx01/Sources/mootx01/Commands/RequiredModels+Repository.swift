// RequiredModels+Repository.swift
//
// Which repository the release assets come from, and an asset's URL.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    /// The repository slug the required-model release assets come from:
    /// `MOOTX01_REPO` in `environment` (the override install.sh honors) when set
    /// and non-empty, else `edition`'s model repository.
    /// Only the required-model fetch reads it; the binary self-upgrade keeps
    /// `UpgradeCommand.repoSlug()`. The list's sha256 pins decide what is
    /// accepted from either repository.
    static func repository(environment: [String: String] = ProcessInfo.processInfo.environment,
                           edition: Edition = .current) -> String {
        environment["MOOTX01_REPO"].flatMap { $0.isEmpty ? nil : $0 } ?? edition.modelsRepository
    }

    /// The release asset's URL: `https://github.com/<repo>/releases/download/<tag>/<asset>`.
    static func assetURL(_ package: Package, repo: String) -> URL? {
        URL(string: "https://github.com/\(repo)/releases/download/\(package.releaseTag)/\(package.asset)")
    }
}
