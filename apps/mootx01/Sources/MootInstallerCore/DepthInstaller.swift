// DepthInstaller.swift
//
// Resolves and applies install depth per client.

import Foundation
import MootProductIdentity

/// Resolves and applies install depth per client. Filesystem writes go through
/// the same back-up-first discipline as the MCP merge.
public enum DepthInstaller {

    public static func expandTilde(_ path: String, homeDirectory: URL) -> URL {
        if path == "~" { return homeDirectory }
        if MootProductIdentity.hasUnicodeScalarPrefix(path, "~/") {
            return homeDirectory.appendingPathComponent(String(path.unicodeScalars.dropFirst(2)))
        }
        return URL(fileURLWithPath: path)
    }
}
