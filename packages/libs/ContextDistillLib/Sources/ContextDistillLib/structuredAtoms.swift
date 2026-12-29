// Intent-atom layer (distill_plus_converter.py): structured atoms; mirrors _structured_atoms.
// Over the line limit: structuredAtoms is one function walking every line kind in order; it is kept whole.

import Foundation

// MARK: - structuredAtoms

/// Builds non-overlapping, exact, indivisible document atoms.
///
/// Mirrors Python's ``_structured_atoms``.
/// Returns `(atoms, unsupportedKinds)`.
public func structuredAtoms(
    _ scalars: [Unicode.Scalar],
    start: Int = 0,
    stop: Int? = nil
) -> ([IntentAtom], [String]) {
    let stopIdx = stop ?? scalars.count
    let lines = physicalLines(scalars, start: start, stop: stopIdx)
    var atoms: [IntentAtom] = []
    var unsupported: Set<String> = []
    var index = 0

    while index < lines.count {
        let (lineStart, lineEnd, visible) = lines[index]

        if visible.unicodeScalars.allSatisfy(isPythonWhitespace) {
            index += 1
            continue
        }

        let visScalars = Array(visible.unicodeScalars)

        // --- date-entry or field-entry ---
        let adjacentField: Bool = {
            for neighbor in [index - 1, index + 1] {
                guard neighbor >= 0 && neighbor < lines.count else { continue }
                let sc = Array(lines[neighbor].2.unicodeScalars)
                if !fieldLineREFinditer(sc).isEmpty { return true }
            }
            return false
        }()
        let dateEntry: Bool = {
            guard matchDateLeadAtom(visible) else { return false }
            return dateREFinditer(visScalars).count <= 1
        }()
        let fieldEntry = !fieldLineREFinditer(visScalars).isEmpty && adjacentField

        if dateEntry || fieldEntry {
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: lineEnd,
                            kind: dateEntry ? "timeline-entry" : "field-entry")
            index += 1
            continue
        }

        // --- fenced code ---
        let fenceMatches = fenceOpenREFinditer(visScalars)
        if !fenceMatches.isEmpty, let token = fenceMatches[0].groups[0] {
            let fenceChar = token.unicodeScalars.first!.value
            var finish = index + 1
            var closed = false
            while finish < lines.count {
                if matchFenceClose(lines[finish].2, char: fenceChar) {
                    finish += 1
                    closed = true
                    break
                }
                finish += 1
            }
            let atomEnd = lines[finish > index ? finish - 1 : index].1
            if !closed { unsupported.insert("unclosed-fence") }
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: atomEnd,
                            kind: closed ? "fenced-code" : "unsupported-unclosed-fence")
            index = finish
            continue
        }

        // --- indented code ---
        if visible.hasPrefix("    ") || visible.hasPrefix("\t") {
            var finish = index + 1
            while finish < lines.count {
                let c = lines[finish].2
                if c.unicodeScalars.allSatisfy(isPythonWhitespace)
                    || c.hasPrefix("    ") || c.hasPrefix("\t") {
                    finish += 1
                } else { break }
            }
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: lines[finish - 1].1,
                            kind: "indented-code")
            index = finish
            continue
        }

        // --- heading ---
        if headingLevel(visible) != nil {
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: lineEnd, kind: "heading")
            index += 1
            continue
        }

        // --- table ---
        if index + 1 < lines.count && visible.contains("|") {
            let nextSc = Array(lines[index + 1].2.unicodeScalars)
            if !tableSeparatorREFinditer(nextSc).isEmpty {
                var finish = index + 2
                while finish < lines.count && lines[finish].2.contains("|") { finish += 1 }
                appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: lines[finish - 1].1,
                                kind: "table")
                index = finish
                continue
            }
        }

        // --- diagram ---
        if !diagramREFinditer(visScalars).isEmpty {
            var finish = index + 1
            while finish < lines.count {
                let c = lines[finish].2
                let cSc = Array(c.unicodeScalars)
                if !diagramREFinditer(cSc).isEmpty || c.unicodeScalars.allSatisfy(isPythonWhitespace) {
                    finish += 1
                } else { break }
            }
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: lines[finish - 1].1,
                            kind: "diagram")
            index = finish
            continue
        }

        // --- list item ---
        if isListLine(visible) {
            let parentIndent = indentWidth(visible)
            var finish = index + 1
            while finish < lines.count {
                let c = lines[finish].2
                if isListLine(c) {
                    if indentWidth(c) <= parentIndent { break }
                    finish += 1
                } else if c.unicodeScalars.allSatisfy(isPythonWhitespace)
                    || c.hasPrefix("  ") || c.hasPrefix("\t") {
                    finish += 1
                } else { break }
            }
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: lines[finish - 1].1,
                            kind: "list-item")
            index = finish
            continue
        }

        // --- paragraph (with possible sentence/pipe subdivision) ---
        var finish = index + 1
        while finish < lines.count {
            let c = lines[finish].2
            if c.unicodeScalars.allSatisfy(isPythonWhitespace) { break }
            let cSc = Array(c.unicodeScalars)
            if !fenceOpenREFinditer(cSc).isEmpty { break }
            if c.hasPrefix("    ") || c.hasPrefix("\t") { break }
            if headingLevel(c) != nil { break }
            if isListLine(c) { break }
            if !diagramREFinditer(cSc).isEmpty { break }
            if finish + 1 < lines.count && c.contains("|") {
                if !tableSeparatorREFinditer(Array(lines[finish + 1].2.unicodeScalars)).isEmpty { break }
            }
            finish += 1
        }
        let atomEnd = lines[finish - 1].1
        let para = Array(scalars[lineStart ..< atomEnd])
        let sSpans = sentenceSpans(para, base: lineStart)
        let pSpans = pipeSpans(para, base: lineStart)
        let subdivisions: [(Int, Int, String)] = sSpans.count > 1 ? sSpans : pSpans.count > 1 ? pSpans : []
        if !subdivisions.isEmpty {
            for (subStart, subEnd, _) in subdivisions {
                appendExactAtom(&atoms, scalars: scalars, start: subStart, end: subEnd,
                                kind: "sentence-or-entry")
            }
        } else {
            let paraStr = scalarsToString(para)
            let kind: String
            if paraStr.utf8.count > 4096 {
                unsupported.insert("oversized-unstructured-paragraph")
                kind = "unsupported-oversized-unstructured"
            } else {
                kind = "paragraph"
            }
            appendExactAtom(&atoms, scalars: scalars, start: lineStart, end: atomEnd, kind: kind)
        }
        index = finish
    }

    // Heading dependency links: content atoms depend on their nearest section heading.
    var linked: [IntentAtom] = []
    var headingStack: [(level: Int, atomID: Int)] = []

    for atom in atoms {
        var deps = atom.dependencies
        if atom.kind == "heading" {
            let level = headingLevel(atom.text) ?? 7
            while !headingStack.isEmpty && headingStack.last!.level >= level {
                headingStack.removeLast()
            }
            if let parent = headingStack.last, !deps.contains(parent.atomID) {
                deps.append(parent.atomID)
            }
            headingStack.append((level, atom.atomID))
        } else if let parent = headingStack.last, !deps.contains(parent.atomID) {
            deps.append(parent.atomID)
        }
        // Preserve first-occurrence order (dict.fromkeys in Python)
        let dedup = deps.reduce(into: [Int]()) { acc, id in
            if !acc.contains(id) { acc.append(id) }
        }
        linked.append(IntentAtom(
            atomID: atom.atomID, start: atom.start, end: atom.end,
            text: atom.text, kind: atom.kind, speaker: atom.speaker,
            dependencies: dedup, hardRequired: atom.hardRequired
        ))
    }

    return (linked, unsupported.sorted())
}

/// Convenience: build structured atoms from a `String`.
public func structuredAtoms(_ source: String) -> ([IntentAtom], [String]) {
    structuredAtoms(Array(source.unicodeScalars))
}
