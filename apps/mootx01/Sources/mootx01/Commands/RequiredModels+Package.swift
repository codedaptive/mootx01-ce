// RequiredModels+Package.swift
//
// One line of the required-model list.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    /// One line of the list.
    struct Package: Equatable, Sendable {
        let id: String
        /// `apple` (macOS) or `linux`.
        let platform: String
        let releaseTag: String
        let asset: String
        /// The release asset's sha256.
        let sha256: String
        let pins: [Pin]
    }
}
