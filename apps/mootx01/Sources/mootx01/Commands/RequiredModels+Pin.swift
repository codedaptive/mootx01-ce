// RequiredModels+Pin.swift
//
// One pin of a required-model package: a file or directory and its digest.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    /// One pin of a package: a regular file and its sha256, or a directory
    /// and its mootx01-directory-sha256-v1 digest.
    struct Pin: Equatable, Sendable {
        let path: String
        let sha256: String
        let isDirectory: Bool
    }
}
