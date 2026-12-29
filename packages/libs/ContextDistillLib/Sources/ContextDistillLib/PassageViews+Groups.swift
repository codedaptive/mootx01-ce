// Dependency-group detection over the frozen input.

import Foundation

extension PassageViews {
    private static func trim(_ s: [S]) -> [S] {
        Array(s.drop(while: isPythonWhitespace).reversed().drop(while: isPythonWhitespace).reversed())
    }
    private static func unnewline(_ s: [S]) -> [S] {
        Array(s.reversed().drop(while: { $0 == "\r" || $0 == "\n" }).reversed())
    }

    private static func lines(_ s: [S]) -> [(Int, Int)] {
        var result: [(Int, Int)] = []; var a = 0; var i = 0
        while i < s.count {
            if [10, 13, 11, 12, 28, 29, 30, 133, 8232, 8233].contains(s[i].value) {
                if s[i] == "\r" && i+1 < s.count && s[i+1] == "\n" { i += 1 }
                result.append((a, i+1)); a = i+1
            }
            i += 1
        }
        if a < s.count { result.append((a, s.count)) }; return result
    }
    private static func indent3(_ s: [S]) -> [S]? {
        let n = s.prefix(while: { $0 == " " }).count
        return n > 3 ? nil : Array(s.dropFirst(n))
    }
    private static func marker(_ input: [S]) -> (S, Int, [S])? {
        guard let s = indent3(input), let c = s.first, c == "`" || c == "~" else { return nil }
        let n = s.prefix(while: { $0 == c }).count
        return n < 3 ? nil : (c, n, Array(s.dropFirst(n)))
    }
    private static func heading(_ input: [S]) -> Int? {
        guard let s = indent3(input) else { return nil }
        let n = s.prefix(while: { $0 == "#" }).count
        return (1...6).contains(n) && n < s.count && isPythonWhitespace(s[n]) ? n : nil
    }
    private static func isList(_ input: [S]) -> Bool {
        let s = Array(input.drop(while: isPythonWhitespace)); guard let c = s.first else { return false }
        var n = 1
        if c != "-" && c != "+" && c != "*" {
            n = s.prefix(while: decimal).count
            guard n > 0, n < s.count, s[n] == "." || s[n] == ")" else { return false }; n += 1
        }
        return n < s.count && isPythonWhitespace(s[n])
    }

    private static func phraseAt(_ s: [S], _ at: Int, _ phrase: String) -> Int? {
        var i = at
        for c in phrase.unicodeScalars {
            if c == " " {
                let start = i; while i < s.count && isPythonWhitespace(s[i]) { i += 1 }; if i == start { return nil }
            } else {
                guard i < s.count else { return nil }
                guard pyIgnoreCaseEqual(s[i], c) else { return nil }; i += 1
            }
        }
        return i < s.count && word(s[i]) ? nil : i
    }
    static func groups(_ s: [S]) -> [[Int]] {
        if s.isEmpty { return [] }; let whole = [[0, s.count]]
        let positional = ["above", "below", "aforementioned", "latter", "former", "preceding", "following", "previous section", "previous paragraph", "previous item", "next section", "next paragraph", "next item"]
        if s.indices.contains(where: { i in (i == 0 || !word(s[i-1])) && positional.contains(where: { phraseAt(s, i, $0) != nil }) }) { return whole }
        var blocks: [[Int]] = []; var start: Int?; var end = 0; var fence: (S, Int)?
        for (a, b) in lines(s) {
            let content = unnewline(Array(s[a..<b]))
            if start == nil && !trim(content).isEmpty { start = a }
            if let (ch, minimum) = fence {
                if let (c, n, suffix) = marker(content), c == ch, n >= minimum,
                   suffix.allSatisfy({ $0 == " " || $0 == "\t" }) { fence = nil }
            } else if let (c, n, suffix) = marker(content) {
                if c == "`" && suffix.contains("`") { return whole }; fence = (c, n)
            }
            if !trim(content).isEmpty || fence != nil { end = b }
            else if let a = start { blocks.append([a, end]); start = nil }
        }
        if fence != nil { return whole }
        if let a = start { blocks.append([a, end]) }; if blocks.isEmpty { return whole }
        var result: [[Int]] = []; var section: Int?; var attach = false; var priorList = false
        for block in blocks {
            let a = block[0]; let text = unnewline(Array(s[a..<block[1]])); let b = a + text.count
            let first = Array(text.prefix(while: { ![10, 13, 11, 12, 28, 29, 30, 133, 8232, 8233].contains($0.value) })); let stripped = trim(first)
            if ["unless", "however", "except", "only if", "this", "it", "they", "according to", "quoted from", "source", "attribution"].contains(where: { phraseAt(stripped, 0, $0) != nil }) { return whole }
            if ["user", "assistant", "system", "human", "agent", "question", "answer", "q", "a"].contains(where: { p in
                guard let i = phraseAt(stripped, 0, p) else { return false }
                return trim(Array(stripped[i...])).first == ":"
            }) { return whole }
            if text.split(separator: "\n", omittingEmptySubsequences: false).contains(where: { line in
                guard let line = indent3(Array(line)), let c = line.first, c == "=" || c == "-" else { return false }
                let n = line.prefix(while: { $0 == c }).count
                return n >= 3 && line.dropFirst(n).allSatisfy(isPythonWhitespace)
            }) { return whole }
            let level = heading(first); let list = isList(first)
            let inSection = section.map { sl in level.map { $0 > sl } ?? true } ?? false
            let indented = first.starts(with: [" ", " ", " ", " "]) || first.first == "\t"
            if !result.isEmpty && (attach || inSection || indented || (priorList && list)) { result[result.count-1][1] = b }
            else { result.append([a, b]) }
            if level != nil && !inSection { section = level }
            let t = trim(text)
            let label = trim(Array(t.reversed().drop(while: { $0 == "*" || $0 == "_" }).reversed()))
            let bold = t.count >= 5 && ((t.starts(with: ["*", "*"]) && t.suffix(2).elementsEqual(["*", "*"])) || (t.starts(with: ["_", "_"]) && t.suffix(2).elementsEqual(["_", "_"])))
            attach = label.last == ":" || (!text.contains("\n") && bold); priorList = list
        }
        return result
    }
}
