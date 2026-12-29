// InboundSyncSiteTests+SourceReading.swift
// InboundSyncSiteTests: source reading, comment and string blanking, bracket matching and argument splitting.

import Foundation
import Testing

extension InboundSyncSiteTests {
    // MARK: Source reading

    /// Comments and string literals blanked to spaces (newlines kept).
    static func strip(_ source: String) -> [UInt8] {
        var b = Array(source.utf8)
        func blank(_ from: Int, _ to: Int) { for k in from..<min(to, b.count) where b[k] != 10 { b[k] = 32 } }
        func at(_ i: Int, _ u: [UInt8]) -> Bool {
            guard i + u.count <= b.count else { return false }
            for k in 0..<u.count where b[i + k] != u[k] { return false }
            return true
        }
        let lineComment: [UInt8] = [47, 47], open: [UInt8] = [47, 42], close: [UInt8] = [42, 47]
        let triple: [UInt8] = [34, 34, 34]
        var i = 0
        while i < b.count {
            if at(i, lineComment) {
                var j = i; while j < b.count && b[j] != 10 { j += 1 }
                blank(i, j); i = j
            } else if at(i, open) {
                var depth = 0, j = i
                while j < b.count {
                    if at(j, open) { depth += 1; j += 2 } else if at(j, close) { depth -= 1; j += 2; if depth == 0 { break } } else { j += 1 }
                }
                blank(i, j); i = j
            } else if at(i, triple) {
                var j = i + 3
                while j < b.count && !at(j, triple) { j += b[j] == 92 ? 2 : 1 }
                blank(i, j + 3); i = j + 3
            } else if b[i] == 34 {
                var j = i + 1
                while j < b.count && b[j] != 34 && b[j] != 10 { j += b[j] == 92 ? 2 : 1 }
                blank(i, j + 1); i = j + 1
            } else {
                i += 1
            }
        }
        return b
    }

    /// The index of the bracket that closes the one opening at `open`.
    static func closing(_ b: [UInt8], _ open: Int) -> Int? {
        var depth = 0
        for k in open..<b.count {
            switch b[k] {
            case 40, 91, 123: depth += 1
            case 41, 93, 125: depth -= 1; if depth == 0 { return k }
            default: break
            }
        }
        return nil
    }

    /// `text` split at top-level commas.
    static func arguments(_ text: String) -> [String] {
        var out: [String] = [], depth = 0, current = ""
        for c in text {
            switch c {
            case "(", "[", "{": depth += 1
            case ")", "]", "}": depth -= 1
            case "," where depth == 0: out.append(current.trimmingCharacters(in: .whitespacesAndNewlines)); current = ""; continue
            default: break
            }
            current.append(c)
        }
        let last = current.trimmingCharacters(in: .whitespacesAndNewlines)
        if !last.isEmpty { out.append(last) }
        return out
    }

    static func labelled(_ args: [String], _ label: String) -> String? {
        args.first { $0.hasPrefix(label + ":") }.map { String($0.dropFirst(label.count + 1)).trimmingCharacters(in: .whitespaces) }
    }

    static func isIdentifier(_ s: String) -> Bool {
        !s.isEmpty && s.allSatisfy { $0.isLetter || $0.isNumber || $0 == "_" } && !(s.first!.isNumber)
    }
}
