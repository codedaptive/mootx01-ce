// ReleaseDownloader+Replace.swift
//
// Places a downloaded binary at the installed path.

import Foundation

extension ReleaseDownloader {
    /// Places the downloaded binary at the installed path via `Installer.placeBinary`.
    ///
    /// Passes `force: true` so the freshly-downloaded binary always replaces the
    /// installed one, regardless of whether it is currently running.
    ///
    /// - Returns: absolute path of the placed binary.
    @discardableResult
    public func replace(newBinary: URL, homeDirectory: URL) throws -> String {
        try Installer.placeBinary(
            sourcePath: newBinary.path,
            homeDirectory: homeDirectory,
            force: true)
    }
}
