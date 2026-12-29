// InboundSyncSiteTests+Tracing.swift
// InboundSyncSiteTests: tracing, finding each engine.enable site and following its storage argument.
// Over 150 lines: the tracer's one behaviour (sites, declarations, failure, tuple and closure tracing) kept together.

import Foundation
import Testing

extension InboundSyncSiteTests {
    // MARK: Tracing

    struct Site: CustomStringConvertible {
        let file: String
        let line: Int
        let storage: String
        var description: String { "\(file):\(line) storage: \(storage)" }
    }

    /// A source file. `text` (comments and strings blanked) is built only for
    /// files whose raw text mentions what a scan looks for.
    struct Source {
        let file: String
        let raw: String
        var text: [UInt8] { InboundSyncSiteTests.strip(raw) }
    }

    /// The `.enable(manifest:storage:)` sites in `source`, with the stripped
    /// text before each (its function's text) for tracing.
    static func sites(in source: Source) -> [(site: Site, scope: String)] {
        guard source.raw.contains(".enable(") else { return [] }
        let b = source.text
        let needle = Array(".enable(".utf8)
        var out: [(Site, String)] = []
        var i = 0
        while i + needle.count <= b.count {
            guard b[i] == needle[0], (1..<needle.count).allSatisfy({ b[i + $0] == needle[$0] }) else { i += 1; continue }
            var r = i - 1
            while r >= 0, b[r] == 95 || (b[r] >= 48 && b[r] <= 57) || (b[r] | 32 >= 97 && b[r] | 32 <= 122) { r -= 1 }
            let receiver = String(decoding: b[(r + 1)..<i], as: UTF8.self)
            let open = i + needle.count - 1
            guard let close = closing(b, open) else { break }
            let args = arguments(String(decoding: b[(open + 1)..<close], as: UTF8.self))
            if receiver != "stateActor", labelled(args, "manifest") != nil, let storage = labelled(args, "storage") {
                let line = b[..<i].filter { $0 == 10 }.count + 1
                out.append((Site(file: source.file, line: line, storage: storage), functionText(b, before: i)))
            }
            i = close
        }
        return out
    }

    /// The stripped text from the nearest function or initializer declaration
    /// (`func name`, or `init(` not written as `.init(`) before `position` up
    /// to `position`.
    static func functionText(_ b: [UInt8], before position: Int) -> String {
        let text = String(decoding: b[..<position], as: UTF8.self)
        let declarations = try! NSRegularExpression(pattern: #"(\bfunc\s|(^|[^.\w])init\()"#)
        let all = declarations.matches(in: text, range: NSRange(text.startIndex..., in: text))
        guard let last = all.last, let start = Range(last.range, in: text) else { return text }
        return String(text[start.lowerBound...])
    }

    /// The right-hand side declared for `name` in `scope` (its last `let` or
    /// `var`), and the element index when the declaration is a tuple pattern.
    static func declaration(of name: String, in scope: String) -> (rhs: String, index: Int?)? {
        let lines = scope.components(separatedBy: "\n")
        for (n, raw) in lines.enumerated().reversed() {
            let line = raw.trimmingCharacters(in: .whitespaces)
            for keyword in ["let ", "var "] where line.hasPrefix(keyword) {
                let rest = line.dropFirst(keyword.count)
                guard let eq = rest.range(of: " = ") else { continue }
                let pattern = rest[..<eq.lowerBound].split(separator: ":").first.map { $0.trimmingCharacters(in: .whitespaces) } ?? ""
                var rhs = String(rest[eq.upperBound...])
                // An expression continues while its brackets are open.
                var k = n + 1
                while rhs.filter({ "([{".contains($0) }).count > rhs.filter({ ")]}".contains($0) }).count, k < lines.count {
                    rhs += " " + lines[k].trimmingCharacters(in: .whitespaces); k += 1
                }
                if pattern == name { return (rhs, nil) }
                if pattern.hasPrefix("("), pattern.hasSuffix(")") {
                    let names = arguments(String(pattern.dropFirst().dropLast()))
                    if let index = names.firstIndex(of: name) { return (rhs, index) }
                }
            }
        }
        return nil
    }

    /// Nil when `expression`, read in `scope`, is storage carrying the
    /// inbound rules; otherwise why it is not (or cannot be shown to be).
    static func failure(_ expression: String, scope: String, trusted: Set<String>,
                        sources: [Source], file: String = "", depth: Int = 0) -> String? {
        let expr = expression.trimmingCharacters(in: .whitespacesAndNewlines)
        guard depth < 8 else { return "trace too deep at `\(expr)`" }
        if isIdentifier(expr) {
            if trusted.contains(expr) { return nil }
            guard let (rhs, index) = declaration(of: expr, in: scope) else {
                return "`\(expr)` is not declared in its function (a parameter or property cannot be traced)"
            }
            if let index {
                return tupleFailure(rhs, index: index, scope: scope, trusted: trusted, sources: sources, file: file, depth: depth + 1)
            }
            return failure(rhs, scope: scope, trusted: trusted, sources: sources, file: file, depth: depth + 1)
        }
        guard let paren = expr.firstIndex(of: "("), expr.hasSuffix(")") else { return "`\(expr)` is not a constructor call" }
        let head = String(expr[..<paren])
        if head == ceilingWrapper { return nil }
        if head == "InboundSyncStorage" {
            return bareInboundAllowedFiles.contains(where: { file.hasSuffix($0) }) ? nil
                : "a bare `InboundSyncStorage(...)` has no sensitivity ceiling (security amendment 1); pass `SensitivityFilteredStorage`"
        }
        if passThroughWrappers.contains(head) {
            let args = arguments(String(expr[expr.index(after: paren)..<expr.index(before: expr.endIndex)]))
            guard let inner = labelled(args, "wrapping") else { return "`\(head)` without `wrapping:`" }
            return failure(inner, scope: scope, trusted: trusted, sources: sources, file: file, depth: depth + 1)
        }
        return "`\(head)(...)` is not a known inbound-rule wrapper"
    }

    /// A tuple element: `name?(args) ?? (fallback)` reads element `index` of
    /// the fallback and of every closure literal passed for `name`; a plain
    /// tuple literal reads its element.
    static func tupleFailure(_ rhs: String, index: Int, scope: String, trusted: Set<String>,
                             sources: [Source], file: String, depth: Int) -> String? {
        let parts = rhs.components(separatedBy: " ?? ")
        var problems: [String] = []
        for part in parts {
            let p = part.trimmingCharacters(in: .whitespaces)
            if p.hasPrefix("(") {
                let elements = arguments(String(p.dropFirst().dropLast()))
                guard index < elements.count else { problems.append("tuple `\(p)` has no element \(index)"); continue }
                if let f = failure(elements[index], scope: scope, trusted: trusted, sources: sources, file: file, depth: depth) { problems.append(f) }
            } else if let q = p.firstIndex(where: { $0 == "?" || $0 == "(" }), isIdentifier(String(p[..<q])) {
                let name = String(p[..<q])
                let open = p.firstIndex(of: "(")!
                let args = arguments(String(p[p.index(after: open)..<p.index(before: p.endIndex)]))
                guard let first = args.first else { problems.append("`\(name)` called without arguments"); continue }
                if let f = failure(first, scope: scope, trusted: trusted, sources: sources, file: file, depth: depth) { problems.append(f) }
                problems += closureFailures(property: name, index: index, sources: sources, depth: depth)
            } else {
                problems.append("cannot read `\(p)`")
            }
        }
        return problems.isEmpty ? nil : problems.joined(separator: "; ")
    }

    /// Every closure literal passed as `property: { a, b in ... return (x, y) }`
    /// must return element `index` built from its first parameter.
    static func closureFailures(property: String, index: Int, sources: [Source], depth: Int) -> [String] {
        var problems: [String] = []
        var found = 0
        for source in sources where source.raw.contains(property + ": {") {
            let text = String(decoding: source.text, as: UTF8.self)
            var from = text.startIndex
            while let r = text.range(of: property + ": {", range: from..<text.endIndex) {
                found += 1
                let bytes = Array(text.utf8)
                let open = text.utf8.distance(from: text.startIndex, to: text.index(before: r.upperBound))
                guard let close = closing(bytes, open) else { problems.append("\(source.file): unclosed closure"); break }
                let body = String(decoding: bytes[(open + 1)..<close], as: UTF8.self)
                from = r.upperBound
                guard let inRange = body.range(of: #" in\s"#, options: .regularExpression) else { problems.append("\(source.file): closure without parameters"); continue }
                let params = body[..<inRange.lowerBound].split(separator: ",").map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
                guard let ret = body.range(of: "return (", options: .backwards) else {
                    problems.append("\(source.file): `\(property)` closure returns no tuple"); continue
                }
                let tuple = String(body[body.index(before: ret.upperBound)...]).trimmingCharacters(in: .whitespacesAndNewlines)
                guard let end = closing(Array(tuple.utf8), 0) else { problems.append("\(source.file): unreadable return"); continue }
                let elements = arguments(String(decoding: Array(tuple.utf8)[1..<end], as: UTF8.self))
                guard index < elements.count else { problems.append("\(source.file): return has no element \(index)"); continue }
                if let f = failure(elements[index], scope: String(body[inRange.upperBound...]),
                                   trusted: Set(params.prefix(1)), sources: sources, file: source.file, depth: depth + 1) {
                    problems.append("\(source.file) `\(property)` closure: \(f)")
                }
            }
        }
        if found == 0 { problems.append("no closure literal found for `\(property)`") }
        return problems
    }

    /// Each discovered site that fails the trace, with the reason.
    static func failures(_ sites: [(site: Site, scope: String)], sources: [Source]) -> [String] {
        sites.compactMap { site, scope in
            failure(site.storage, scope: scope, trusted: [], sources: sources, file: site.file).map { "\(site): \($0)" }
        }
    }
}
