// EstateCatalog+lexicalDirectoryPath.swift
//
// Dot-segment removal by text alone, for `removeManifest`.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// `path` with its dot segments removed by text alone, for `removeManifest`.
    /// Empty and `.` segments are dropped. A `..` cancels the normal segment
    /// before it; directly under the root it is dropped, since `/..` names `/`;
    /// at the start of a relative path or after another `..` it stays. An
    /// absolute path gives a `/`-prefixed result (`/` alone for the root), and a
    /// relative path that cancels fully gives "". The filesystem is not
    /// consulted, so a symbolic link is not followed, and each kept segment
    /// keeps its UTF-8 bytes: no Unicode normalisation.
    static func lexicalDirectoryPath(_ path: String) -> String {
        let isAbsolute = path.utf8.first == UInt8(ascii: "/")
        var kept: [Substring] = []
        // Split on the "/" scalar, not on Characters: a combining mark after a
        // "/" forms one Character with it and would hide the separator.
        for scalars in path.unicodeScalars.split(separator: "/") {
            let segment = Substring(scalars)
            if segment.utf8.elementsEqual(".".utf8) { continue }
            guard segment.utf8.elementsEqual("..".utf8) else {
                kept.append(segment)
                continue
            }
            if let last = kept.last, !last.utf8.elementsEqual("..".utf8) {
                kept.removeLast()
            } else if !isAbsolute {
                kept.append(segment)
            }
        }
        let joined = kept.joined(separator: "/")
        return isAbsolute ? "/" + joined : joined
    }
}
