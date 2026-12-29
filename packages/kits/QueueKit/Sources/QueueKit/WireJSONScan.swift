// WireJSONScan.swift
// Kept whole past 150 lines: scan(_:) is one function, and it uses the private Frame and refuse(_:at:).
//
// The strict reading of a queue file's bytes before Foundation's JSONDecoder
// sees them (QUEUEKIT_SPEC C-9). Three jobs, one linear pass:
//
// 1. Refuse forms Foundation accepts but strict JSON does not: a trailing
//    comma (`{"k":1,}`, `[1,]`), a UTF-8 byte-order mark, and UTF-16 or
//    UTF-32 input (a byte-order mark that is not UTF-8, or the NUL bytes of
//    unmarked UTF-16, are not JSON). The scan is a full RFC 8259 grammar
//    check, so any other form that is not JSON is refused here too. What
//    JSONDecoder refuses on its own (NaN, a lone surrogate in a string that is
//    read, nesting past the coding-path bound) it still refuses after the scan.
//    Values that no reader decodes keep a syntax check only: a lone surrogate
//    escape or a 5000-digit integer passes the scan.
// 2. Record which numbers were written as integers (no fraction, no
//    exponent), by their position in the document, so `CodableValue` reads a
//    number as `.int` only when it was written as one: `1.0` and `1e-400` read
//    as Doubles. JSONDecoder does not
//    expose a number's text, and its Int64 decode accepts any number that is
//    exactly integral as a Double, so the text has to come from here.
// 3. Refuse an object holding two keys that are canonically equivalent (equal
//    under Unicode NFC) but written differently, such as NFC `é` and NFD `e` +
//    U+0301, in every object of the file, read or not. Swift's String compares
//    keys by canonical equivalence, so JSONDecoder would merge them; the file
//    is refused instead (SPEC C-9). Two keys with the same scalars are a
//    duplicate, the first kept.
//
// Why a position map and not the text alone: JSONDecoder decodes an object's
// members in hash order, not document order, so the only stable handle on a
// value is its coding path. Paths are resolved against the first occurrence
// of each key, the member JSONDecoder reads when keys repeat (C-9).
//
// Linearity on hostile input (a 1 MB file is the timed bound in the tests):
// the scan touches each byte once, hashes each object key into its object's
// key set and at most once more for the slot map, and keeps no
// per-number copy of its path. A lookup (`WireNumberForms.slot(at:)`) walks
// the coding path from the root but reuses the prefix it resolved for the
// previous lookup, so the keys of an enclosing container are hashed once per
// container, not once per number inside it.

import Foundation

/// The strict pre-scan (see the file header).
enum WireJSONScan {
    /// The nesting JSONDecoder refuses beyond (C-9: a file nested deeper than
    /// 512 is refused anywhere). Refusing at the same depth here keeps the
    /// scan's own stack bounded on a hostile file.
    static let maxDepth = 512

    private struct Frame {
        let node: Int
        let isArray: Bool
        var index: Int
        var key: String
        /// An object's keys so far, as String (whose `==` and hash are
        /// canonical equivalence), each with the UTF-8 it was first written
        /// as, after unescaping.
        var keys: [String: [UInt8]] = [:]
    }

    private static func refuse(_ what: String, at offset: Int) -> DecodingError {
        // The description names the position only, never the file's text.
        DecodingError.dataCorrupted(.init(codingPath: [], debugDescription: "\(what) at byte \(offset)"))
    }

    /// Scan `data`, refusing any form that is not strict JSON in UTF-8, and
    /// return the number forms of the values JSONDecoder will read.
    static func scan(_ data: Data) throws -> WireNumberForms {
        let b = [UInt8](data)
        let n = b.count
        if n >= 3, b[0] == 0xEF, b[1] == 0xBB, b[2] == 0xBF { throw refuse("a UTF-8 byte-order mark", at: 0) }
        var i = 0
        var frames: [Frame] = []
        var isArray: [Bool] = []
        var slots: [WireNumberForms.Edge: WireNumberForms.Slot] = [:]
        var root: Int?
        var rootNumber: WireNumberForms.Slot?

        func skipWhitespace() {
            while i < n, b[i] == 0x20 || b[i] == 0x09 || b[i] == 0x0A || b[i] == 0x0D { i += 1 }
        }
        func record(_ slot: WireNumberForms.Slot) {
            guard let top = frames.last else {
                switch slot {
                case .container(let id): root = id
                case .number: rootNumber = slot
                case .other: break
                }
                return
            }
            let edge = WireNumberForms.Edge(parent: top.node, member: top.isArray ? .index(top.index) : .key(top.key))
            if slots[edge] == nil { slots[edge] = slot }
        }
        func hex(_ k: Int) throws -> UInt32 {
            guard k + 4 <= n else { throw refuse("a short \\u escape", at: k) }
            var v: UInt32 = 0
            for p in k..<k + 4 {
                let c = b[p]
                let d: UInt8
                switch c {
                case 0x30...0x39: d = c - 0x30
                case 0x41...0x46: d = c - 0x41 + 10
                case 0x61...0x66: d = c - 0x61 + 10
                default: throw refuse("a bad \\u escape", at: p)
                }
                v = v << 4 | UInt32(d)
            }
            return v
        }
        /// A string at `i` (the opening quote): validated, and unescaped into
        /// `into` when given (keys only).
        func string(into key: inout [UInt8]?) throws {
            let start = i
            i += 1
            while true {
                guard i < n else { throw refuse("an unterminated string", at: start) }
                let c = b[i]
                if c == 0x22 { i += 1; return }
                if c < 0x20 { throw refuse("a control character in a string", at: i) }
                if c == 0x5C {
                    guard i + 1 < n else { throw refuse("an unterminated escape", at: i) }
                    let e = b[i + 1]
                    let plain: UInt8?
                    switch e {
                    case 0x22, 0x5C, 0x2F: plain = e
                    case 0x62: plain = 0x08
                    case 0x66: plain = 0x0C
                    case 0x6E: plain = 0x0A
                    case 0x72: plain = 0x0D
                    case 0x74: plain = 0x09
                    case 0x75: plain = nil
                    default: throw refuse("a bad escape", at: i)
                    }
                    if let plain { key?.append(plain); i += 2; continue }
                    var scalar = try hex(i + 2)
                    i += 6
                    if (0xD800...0xDBFF).contains(scalar), i + 1 < n, b[i] == 0x5C, b[i + 1] == 0x75,
                       case let low = try hex(i + 2), (0xDC00...0xDFFF).contains(low) {
                        scalar = 0x10000 + ((scalar - 0xD800) << 10) + (low - 0xDC00)
                        i += 6
                    }
                    // A lone surrogate is syntax JSON allows; JSONDecoder refuses
                    // it where it reads the string. In a key it stands as U+FFFD.
                    if key != nil {
                        let u = Unicode.Scalar(scalar) ?? "\u{FFFD}"
                        key!.append(contentsOf: Array(String(Character(u)).utf8))
                    }
                    continue
                }
                if c < 0x80 { key?.append(c); i += 1; continue }
                // One UTF-8 sequence: no overlong form, no surrogate, at most U+10FFFF.
                let length: Int, low: UInt8, high: UInt8
                switch c {
                case 0xC2...0xDF: length = 2; low = 0x80; high = 0xBF
                case 0xE0: length = 3; low = 0xA0; high = 0xBF
                case 0xE1...0xEC, 0xEE...0xEF: length = 3; low = 0x80; high = 0xBF
                case 0xED: length = 3; low = 0x80; high = 0x9F
                case 0xF0: length = 4; low = 0x90; high = 0xBF
                case 0xF1...0xF3: length = 4; low = 0x80; high = 0xBF
                case 0xF4: length = 4; low = 0x80; high = 0x8F
                default: throw refuse("bytes that are not UTF-8", at: i)
                }
                guard i + length <= n, (low...high).contains(b[i + 1]),
                      (i + 2..<i + length).allSatisfy({ (0x80...0xBF).contains(b[$0]) })
                else { throw refuse("bytes that are not UTF-8", at: i) }
                key?.append(contentsOf: b[i..<i + length])
                i += length
            }
        }
        func objectKey() throws {
            skipWhitespace()
            guard i < n, b[i] == 0x22 else { throw refuse("an object key that is not a string", at: i) }
            let start = i
            var key: [UInt8]? = []
            try string(into: &key)
            let written = key!
            let text = String(decoding: written, as: UTF8.self)
            let top = frames.count - 1
            if let first = frames[top].keys[text] {
                // Canonically equal: the same scalars are a duplicate, other
                // scalars are refused (file header, item 3).
                guard first == written else {
                    throw refuse("two keys equal under Unicode normalisation", at: start)
                }
            } else {
                frames[top].keys[text] = written
            }
            frames[top].key = text
            skipWhitespace()
            guard i < n, b[i] == 0x3A else { throw refuse("a missing colon", at: i) }
            i += 1
        }
        func digits() -> Int {
            let s = i
            while i < n, (0x30...0x39).contains(b[i]) { i += 1 }
            return i - s
        }

        var needValue = true
        while true {
            skipWhitespace()
            if needValue {
                guard i < n else { throw refuse("a missing value", at: i) }
                let c = b[i]
                switch c {
                case 0x7B, 0x5B:  // { [
                    guard frames.count < maxDepth else { throw refuse("nesting deeper than \(maxDepth)", at: i) }
                    let id = isArray.count
                    isArray.append(c == 0x5B)
                    record(.container(id))
                    i += 1
                    skipWhitespace()
                    if i < n, b[i] == (c == 0x7B ? 0x7D : 0x5D) { i += 1; needValue = false; continue }
                    frames.append(Frame(node: id, isArray: c == 0x5B, index: 0, key: ""))
                    if c == 0x7B { try objectKey() }
                    continue
                case 0x22:
                    var none: [UInt8]? = nil
                    try string(into: &none)
                    if frames.last?.isArray != true { record(.other) }
                case 0x74, 0x66, 0x6E:
                    let word: [UInt8] = c == 0x74 ? Array("true".utf8) : c == 0x66 ? Array("false".utf8) : Array("null".utf8)
                    guard i + word.count <= n, Array(b[i..<i + word.count]) == word else { throw refuse("an unknown literal", at: i) }
                    i += word.count
                    if frames.last?.isArray != true { record(.other) }
                case 0x2D, 0x30...0x39:
                    let start = i
                    if b[i] == 0x2D { i += 1 }
                    guard i < n, (0x30...0x39).contains(b[i]) else { throw refuse("a malformed number", at: start) }
                    if b[i] == 0x30 { i += 1 } else { _ = digits() }
                    var integral = true
                    if i < n, b[i] == 0x2E {
                        i += 1; integral = false
                        guard digits() > 0 else { throw refuse("a malformed number", at: start) }
                    }
                    if i < n, b[i] == 0x65 || b[i] == 0x45 {
                        i += 1; integral = false
                        if i < n, b[i] == 0x2B || b[i] == 0x2D { i += 1 }
                        guard digits() > 0 else { throw refuse("a malformed number", at: start) }
                    }
                    if !integral || frames.last?.isArray != true {
                        record(.number(text: String(decoding: b[start..<i], as: UTF8.self)))
                    }
                default:
                    throw refuse("a byte that does not start a value", at: i)
                }
                needValue = false
                continue
            }
            guard let top = frames.last else {
                guard i == n else { throw refuse("content after the value", at: i) }
                return WireNumberForms(root: root, rootNumber: rootNumber, isArray: isArray, slots: slots)
            }
            guard i < n else { throw refuse("an unclosed container", at: i) }
            let closer: UInt8 = top.isArray ? 0x5D : 0x7D
            if b[i] == 0x2C {
                i += 1
                skipWhitespace()
                if i < n, b[i] == closer { throw refuse("a trailing comma", at: i) }
                if top.isArray { frames[frames.count - 1].index += 1 } else { try objectKey() }
                needValue = true
            } else if b[i] == closer {
                i += 1
                frames.removeLast()
            } else {
                throw refuse("a missing comma or closing bracket", at: i)
            }
        }
    }
}
