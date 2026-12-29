// UpgradeCommand+ManifestRefreshOutcome.swift
//
// The outcome of a manifest refresh.

import Foundation
import GeniusLocusKit

extension UpgradeCommand {
    enum ManifestRefreshOutcome {
        case refreshed
        case unchanged
        /// GLK reported pending and wrote nothing; the encrypt migration later in upgrade encrypts the file.
        case pending
        case declarationRepairFailed(String)
        case declarationRemovalFailed(any Error)
        case insideInstallTree(EstateCatalogError)
        case keyProvisionFailed(any Error)
        case writeFailed(any Error)
    }
}
