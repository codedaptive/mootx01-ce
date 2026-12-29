// RequiredModels+Outcome.swift
//
// What one required package's step did, and the line it prints.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    enum Outcome: Equatable, Sendable {
        case unchanged(id: String)
        case installed(id: String, source: String)
        case refused(id: String, reason: String)
        case releaseMissing(id: String, tag: String, asset: String, repository: String)
        case releaseUnauthorized(id: String, tag: String, asset: String, repository: String)
        case releaseCredentialsRefused(id: String, tag: String, asset: String, repository: String)

        var line: String {
            switch self {
            case .unchanged(let id): "✓ \(id): already installed and verified"
            case .installed(let id, let source): "✓ \(id): installed from \(source)"
            case .refused(let id, let reason): "✗ \(id): refused, \(reason)"
            case .releaseMissing(let id, let tag, let asset, let repository):
                "✗ \(id): refused, release tag \(tag) (asset \(asset)) not found in \(repository); "
                    + "no other repository is tried (MOOTX01_REPO names another)"
            case .releaseUnauthorized(let id, let tag, let asset, let repository):
                "✗ \(id): refused, release tag \(tag) (asset \(asset)) unauthorized or missing in \(repository) "
                    + "(private repo? log in with gh or set GH_TOKEN); no other repository is tried"
            case .releaseCredentialsRefused(let id, let tag, let asset, let repository):
                "✗ \(id): refused, release tag \(tag) (asset \(asset)) unauthorized or missing in \(repository) "
                    + "(credentials were refused); no other repository is tried"
            }
        }

        var succeeded: Bool {
            switch self {
            case .unchanged, .installed: true
            case .refused, .releaseMissing, .releaseUnauthorized, .releaseCredentialsRefused: false
            }
        }
    }
}
