// ModelPackageInstaller+Fetch.swift
//
// The installer's system fetch: https through CappedDownload, file URLs by capped copy.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelPackageInstaller {
    /// Fetch over https (`CappedDownload`: a redirect off https is refused
    /// before it is followed, and a transfer past `cap` stops), or by copy
    /// for a `file` URL (`copyFileCapped`). Either way the cap is counted on
    /// the bytes moved; a stated or checked size is only an early refusal.
    static let systemFetch: Fetch = { source, destination, cap in
        if source.isFileURL {
            try copyFileCapped(source, to: destination, cap: cap)
            return
        }
        try await httpsFetch(source, destination, cap)
    }

    /// `systemFetch`'s https path: `CappedDownload`, its refusal rewrapped as
    /// `the tarball could not be fetched: <reason>` with the HTTP status kept,
    /// so the required-model step can read a 404 as a missing release.
    /// `protocolClasses` as for `CappedDownload.fetch` (empty but in tests).
    static func httpsFetch(_ source: URL, _ destination: URL, _ cap: Int64, protocolClasses: [AnyClass] = []) async throws {
        do { try await CappedDownload.fetch(source, to: destination, cap: cap, protocolClasses: protocolClasses) }
        catch let error as ModelInstallError {
            throw ModelInstallError("the tarball could not be fetched: \(error.reason)", httpStatus: error.httpStatus)
        }
    }
}
