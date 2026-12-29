// DrawerStore+RoomReadOrder.swift
//
// The room read order: `rowPrecedesInRoomReadOrder` and its folded id key.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// The room read's order: `eventTime` then `content` ascending, as SQLite
    /// orders them (NULL first, text by its UTF-8 bytes), then `id`
    /// case-insensitively (ASCII lower case, then UTF-8 bytes), and last the
    /// stored id bytes, so two spellings of one id still have a fixed order.
    /// Text is compared and tested for equality by its UTF-8 bytes, never by
    /// `String ==`, which treats Unicode-equivalent spellings (NFC and NFD) as
    /// equal where SQLite and Rust see different bytes.
    static func rowPrecedesInRoomReadOrder(_ a: StorageRow, _ b: StorageRow) -> Bool {
        for name in ["eventTime", "content"] {
            switch (a[name] ?? .null, b[name] ?? .null) {
            case (.null, .null): continue
            case (.null, _): return true
            case (_, .null): return false
            case (.timestamp(let x), .timestamp(let y)): if x != y { return x < y }
            case (.text(let x), .text(let y)):
                if !x.utf8.elementsEqual(y.utf8) { return x.utf8.lexicographicallyPrecedes(y.utf8) }
            default: continue
            }
        }
        return idPrecedesFolded(idText(a["id"]), idText(b["id"]))
    }

    /// A row's id as text: a backend may return the column as a UUID, whose
    /// `uuidString` is the spelling Swift stores.
    private static func idText(_ value: TypedValue?) -> String {
        switch value {
        case .text(let s): return s
        case .uuid(let u): return u.uuidString
        default: return ""
        }
    }

    /// The room read's id key on bare ids: the UTF-8 bytes with ASCII
    /// letters folded to lower case, then the stored bytes unfolded. Shared by
    /// `rowPrecedesInRoomReadOrder` and `foldTiedIDRuns`.
    static func idPrecedesFolded(_ x: String, _ y: String) -> Bool {
        let fx = x.utf8.lazy.map(Self.asciiLower), fy = y.utf8.lazy.map(Self.asciiLower)
        if !fx.elementsEqual(fy) { return fx.lexicographicallyPrecedes(fy) }
        return x.utf8.lexicographicallyPrecedes(y.utf8)
    }

    /// ASCII-only lower case of one byte, the fold Rust's
    /// `to_ascii_lowercase` applies, so both ports fold an id identically
    /// whatever characters it holds. Applied lazily: no string is built.
    private static func asciiLower(_ byte: UInt8) -> UInt8 {
        (0x41...0x5A).contains(byte) ? byte + 0x20 : byte
    }
}
