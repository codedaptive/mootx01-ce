// CommunityTransferCoordinator+BookmarkFormat.swift
// Bookmark resolution, format detection and export scope lookup.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Transfer")

extension CommunityTransferCoordinator {
    // MARK: - Bookmark + format helpers

    /// Resolve the bookmark bytes to a file URL through
    /// CommunityBookmarkResolution, as CommunityObsidianCoordinator does.
    /// Throws bookmarkResolutionFailed when they name no file URL.
    func resolveBookmarkToURL(_ bookmark: Data) throws -> URL {
        guard case let (url, isStale)? = CommunityBookmarkResolution.resolve(bookmark) else {
            throw TransferError.bookmarkResolutionFailed
        }
        if isStale {
            log.info("transfer: bookmark is stale; using its resolved location")
        }
        return url
    }

    /// Detect the MOOT JSON transfer format by trying to parse the file header.
    ///
    /// Inspects only format_version from the JSON; does not validate records.
    /// Returns "MOOT JSON"{recognized:true} or "Unknown"{recognized:false}.
    func detectFormat(at url: URL) -> TransferFormat {
        guard FileManager.default.fileExists(atPath: url.path),
              let data = try? Data(contentsOf: url),
              let parsed = try? JSONSerialization.jsonObject(with: data),
              let root = parsed as? [String: Any],
              let fv = root["format_version"] as? Int,
              fv == 1 else {
            return TransferFormat(name: "Unknown", recognized: false)
        }
        return TransferFormat(name: "MOOT JSON", recognized: true)
    }

    /// Map a scope token to VaultExportScope. Returns nil for unknown tokens.
    func resolveScope(token: String) -> VaultExportScope? {
        switch token {
        case "eligible-all": return .exportable
        default:             return nil
        }
    }
}
