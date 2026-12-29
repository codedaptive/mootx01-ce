// Installer+ProxyBinaryPath.swift
//
// The `mootx01-proxy` symlink path beside the installed binary.

import Foundation

extension Installer {
    /// Derives the proxy symlink path from the installed binary path.
    ///
    /// The proxy symlink lives in the same directory as the binary and is
    /// always named `mootx01-proxy`. Given `/path/to/.mootx01/bin/mootx01`,
    /// returns `/path/to/.mootx01/bin/mootx01-proxy`.
    ///
    /// This computation is purely path arithmetic — it does NOT check whether
    /// the symlink currently exists on disk (callers that write the entry
    /// first and create the symlink later follow the same contract as the
    /// `placeBinary` step).
    static func proxyBinaryPath(from binaryPath: String) -> String {
        URL(fileURLWithPath: binaryPath)
            .deletingLastPathComponent()
            .appendingPathComponent("mootx01-proxy", isDirectory: false)
            .path
    }
}
