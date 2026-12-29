import Foundation
import PersistenceKit

/// How a receiver compares received text: as UTF-8 bytes. `String ==`
/// treats canonically equivalent spellings as equal (a precomposed and a
/// decomposed `é`, `K` and the Kelvin sign), so a check on received text
/// written with `==` would accept spellings a byte comparison refuses. Every
/// comparison that takes a received text value (a fact's subject, predicate,
/// object, evidence quote, search projection; a canonical value's text; a
/// proof's speaker) goes through here. LocusKit holds its own copy for the
/// stored-row checks in `DrawerStore` (`DrawerStore.sameText` / `sameValue`).
enum ReceivedText {
    /// Whether `a` and `b` hold the same UTF-8 bytes.
    static func equal(_ a: String, _ b: String) -> Bool {
        a.utf8.elementsEqual(b.utf8)
    }

    /// `text` split at every `separator` byte, empty pieces kept. A received reason
    /// body is parsed with this, never `split(separator:)` on `Character`s, which
    /// matches canonically equivalent characters (U+037E GREEK QUESTION MARK is `;`
    /// under `Character ==`) and, by default, drops empty pieces.
    static func split(_ text: String, on separator: Unicode.Scalar) -> [String] {
        precondition(separator.isASCII, "an ASCII separator splits UTF-8 on byte boundaries")
        return text.utf8.split(separator: UInt8(separator.value), omittingEmptySubsequences: false)
            .map { String(decoding: $0, as: UTF8.self) }
    }

    /// `text` split at its first `separator` byte, or nil when there is none.
    static func splitOnce(_ text: String, on separator: Unicode.Scalar) -> (String, String)? {
        precondition(separator.isASCII, "an ASCII separator splits UTF-8 on byte boundaries")
        let bytes = Array(text.utf8)
        guard let at = bytes.firstIndex(of: UInt8(separator.value)) else { return nil }
        return (String(decoding: bytes[..<at], as: UTF8.self), String(decoding: bytes[(at + 1)...], as: UTF8.self))
    }

    /// `text` after `prefix` when it starts with `prefix`'s bytes, else nil.
    static func stripPrefix(_ text: String, _ prefix: String) -> String? {
        guard text.utf8.starts(with: prefix.utf8) else { return nil }
        return String(decoding: text.utf8.dropFirst(prefix.utf8.count), as: UTF8.self)
    }

    /// Whether a stored column holds text with the same UTF-8 bytes as `text`.
    static func equal(_ value: TypedValue?, _ text: String) -> Bool {
        if case let .text(stored)? = value { return equal(stored, text) }
        return false
    }

    /// Whether two values are equal with every string compared as UTF-8
    /// bytes: `==` (which keeps the type's own semantics for every other
    /// field, real numbers included) and then the bytes of every string the
    /// values hold, in the same order.
    static func equal<T: Equatable>(value a: T, _ b: T) -> Bool {
        a == b && utf8Strings(a) == utf8Strings(b)
    }

    /// Every string `value` holds, as UTF-8, depth first in declaration
    /// order: struct, enum payload, optional and array children in order, and
    /// a dictionary's entries sorted by their key's bytes (a dictionary's own
    /// order is not stable between two equal values), each key before its
    /// value. Two values that are `==` have the same shape, so their lists
    /// line up string for string. Limit: a `Set` field (unstable order) or a
    /// `Character` field would need a case of its own; `CanonicalFactValue`
    /// and `KGFactCanonicalValue` hold neither.
    private static func utf8Strings(_ value: Any) -> [[UInt8]] {
        if let string = value as? String { return [Array(string.utf8)] }
        let mirror = Mirror(reflecting: value)
        if mirror.displayStyle == .dictionary {
            let entries = mirror.children.map { entry -> (key: [[UInt8]], value: [[UInt8]]) in
                let pair = Array(Mirror(reflecting: entry.value).children)
                return (pair.count == 2 ? utf8Strings(pair[0].value) : [], pair.count == 2 ? utf8Strings(pair[1].value) : [])
            }
            return entries.sorted { $0.key.lexicographicallyPrecedes($1.key) { $0.lexicographicallyPrecedes($1) } }
                .flatMap { $0.key + $0.value }
        }
        return mirror.children.flatMap { utf8Strings($0.value) }
    }
}
