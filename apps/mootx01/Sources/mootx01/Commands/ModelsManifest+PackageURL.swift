// ModelsManifest+PackageURL.swift
//
// The package-URL rule a manifest entry and a manifest location both pass.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelsManifest {
    /// A package URL: `https://<host>/...`, or a
    /// `file://` URL with no host or `localhost`, no query or fragment, and
    /// complete `%XX` escapes. The scheme is lower case.
    static func packageURL(_ text: String) -> URL? {
        if text.hasPrefix("https://") {
            guard let url = URL(string: text), url.host?.isEmpty == false else { return nil }
            return url
        }
        guard text.hasPrefix("file://"), !text.contains("?"), !text.contains("#"), hasCompleteEscapes(text),
              let url = URL(string: text), [nil, "", "localhost"].contains(url.host), url.path.hasPrefix("/") else { return nil }
        return url
    }

    /// Every `%` begins a two-hex-digit escape.
    private static func hasCompleteEscapes(_ text: String) -> Bool {
        let bytes = Array(text.utf8)
        var index = 0
        while index < bytes.count {
            if bytes[index] == UInt8(ascii: "%") {
                guard index + 2 < bytes.count,
                      bytes[(index + 1)...(index + 2)].allSatisfy({ (48...57).contains($0) || (65...70).contains($0) || (97...102).contains($0) })
                else { return false }
                index += 3
            } else { index += 1 }
        }
        return true
    }
}
