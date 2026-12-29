// ModelInstallOutcome.swift
//
// One model package's install result and the line printed for it.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

/// One package's result.
enum ModelInstallOutcome: Equatable {
    case installed(id: String, directory: URL, weightsID: String)
    case unchanged(id: String)
    case skipped(id: String, reason: String)
    case refused(id: String, reason: String)

    /// The line `models install` and `upgrade` print for it.
    var line: String {
        switch self {
        case .installed(let id, let directory, let weightsID): "✓ \(id): installed at \(directory.path) (weights \(weightsID))"
        case .unchanged(let id): "✓ \(id): already installed from the same tarball"
        case .skipped(let id, let reason): "- \(id): skipped, \(reason)"
        case .refused(let id, let reason): "✗ \(id): refused, \(reason)"
        }
    }

    var succeeded: Bool { if case .refused = self { return false }; return true }
}
