// EstateOpenPosture+directoryDeclaresOff.swift
//
// Whether the `estate.json` beside a database file declares encryption off.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import Foundation

extension EstateOpenPosture {

    /// The off test for a URL form given a declaration: true only when the directory's
    /// manifest is readable and declares off.
    ///
    /// A refused read is not off, because the caller supplied the declaration: a renamed
    /// record passes its own, and its manifest is refused under the directory's name. A
    /// URL form given no declaration uses the throwing `directoryManifestEncryption`.
    static func directoryDeclaresOff(_ databaseURL: URL) -> Bool {
        (try? directoryManifestEncryption(databaseURL)) == .off
    }
}
