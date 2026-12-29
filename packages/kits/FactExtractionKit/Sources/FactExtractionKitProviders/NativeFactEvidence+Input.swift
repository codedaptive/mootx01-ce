import FactExtractionKit
import Foundation

extension NativeFactEvidence {
    private struct Binding {
        let alias: String
        let value: String
        let line: Int
        let speaker: String?
    }

    static func input(subject: String, predicate: String, object: String,
                      request: ShapedFactRequest, allowGenericFullClause: Bool = false) -> CanonicalFactInput? {
        guard !subject.isEmpty, !object.isEmpty,
              request.sourceContext?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty != false,
              !hasScopeMarker(subject), !hasScopeMarker(object), !words(object).contains("not"),
              FactShapeCatalog.datePredicates.contains(predicate) || !words(object).contains("may") else { return nil }
        let source = request.request.sourceText
        guard !words(source).contains(where: { ["fictional", "hypothetical", "imagine", "pretend", "suppose"].contains($0) }),
              !source.components(separatedBy: .newlines).contains(where: { $0.trimmingCharacters(in: .whitespaces).hasSuffix(":") }) else { return nil }
        let lines = sourceLines(source)
        if allowGenericFullClause, predicate == "other_fact", verbBearing(object) {
            return genericFullClause(subject: subject, object: object, request: request, lines: lines)
        }
        let bindings: [Binding] = lines.enumerated().flatMap { index, line in
            guard safeBody(line.body) else { return [Binding]() }
            return statements(line.body).compactMap { clause -> Binding? in
                for separator in ["'s name is ", "’s name is ", " is named "] {
                    if let range = clause.range(of: separator) {
                        let alias = String(clause[..<range.lowerBound])
                        let value = String(clause[range.upperBound...])
                        if aliasName(alias), name(value), !words(value).contains("not"), !["I", "My"].contains(value) {
                            return Binding(alias: alias, value: value, line: index, speaker: line.speaker)
                        }
                    }
                }
                return nil
            }
        }
        let joins = predicate == "has_constraint" && object.hasPrefix("allergic to ")
            ? [(" is ", CanonicalFactPolarity.positive), (" am ", .positive), ("'m ", .positive)]
            : phrases(predicate)
        guard !joins.isEmpty else { return nil }
        let sourceBytes = Array(source.utf8)
        for (lineIndex, line) in lines.enumerated() where safeBody(line.body) {
            if let speaker = line.speaker, let requested = request.attribution?.trimmingCharacters(in: .whitespacesAndNewlines),
               !requested.isEmpty, requested != speaker { continue }
            // Literal subject, resolved subject, and optional independently proved binding.
            var variants: [(String, String, Int?)] = []
            let direct = ["I", "My"].contains(subject) ? line.speaker : subject
            if let direct, name(direct) || (["event_on", "due_on"].contains(predicate) && direct.split(separator: " ").first.map { name(String($0)) } == true) {
                variants.append((direct, direct, nil))
                if line.speaker == direct { variants += [("I", direct, nil), ("My", direct, nil)] }
            }
            for binding in bindings where binding.speaker == line.speaker && (binding.value == subject || binding.alias == subject) {
                let competing = bindings.filter { $0.alias == binding.alias && $0.speaker == binding.speaker }
                guard Set(competing.map(\.value)).count == 1 else { continue }
                let lower = min(binding.line, lineIndex), upper = max(binding.line, lineIndex)
                guard lines[lower...upper].allSatisfy({ $0.body.isEmpty || ($0.speaker == line.speaker && safeBody($0.body)) }) else { continue }
                variants.append((binding.alias, binding.value, binding.line))
                variants.append((binding.alias + " " + binding.value, binding.value, binding.line))
            }
            for clause in statements(line.body) {
                for (literalSubject, actualSubject, bindingLine) in variants {
                    for (join, polarity) in joins {
                        let stem: String
                        if literalSubject == "My", predicate == "birthday_on" {
                            stem = "My" + join.replacingOccurrences(of: "'s", with: "").replacingOccurrences(of: "’s", with: "")
                        } else if literalSubject == "My" { continue }
                        else { stem = literalSubject + join }
                        for determiner in ["", "the ", "a ", "an ", "this "] {
                            guard matches(clause, expected: stem + determiner + object) else { continue }
                            let lower = min(bindingLine ?? lineIndex, lineIndex), upper = max(bindingLine ?? lineIndex, lineIndex)
                            let evidence = String(decoding: sourceBytes[lines[lower].start..<lines[upper].end], as: UTF8.self)
                            guard evidence.unicodeScalars.count <= FactGroundingValidator.maximumEvidenceCharacters,
                                  evidence.contains(actualSubject), evidence.contains(object) else { continue }
                            let attribution = line.speaker ?? request.attribution?.trimmingCharacters(in: .whitespacesAndNewlines)
                            // A speaker label identifies the source of a direct assertion;
                            // it does not turn that assertion into a nested quotation.
                            // Only a supplied attribution with no speaker label is quoted.
                            let modality: CanonicalFactModality =
                                line.speaker == nil && attribution?.isEmpty == false ? .quoted : .factual
                            let candidate = FactCandidate(subject: actualSubject, predicate: predicate, object: object,
                                evidenceQuote: evidence, confidence: 0.5, assertionKind: .asserted)
                            return CanonicalFactInput(candidate: candidate, polarity: polarity,
                                modality: modality, attribution: attribution)
                        }
                    }
                }
            }
        }
        return nil
    }

    /// Tiny may copy a complete predicate phrase rather than a bare value.
    /// Accept it only as one literal named-subject clause, never by adding a verb.
    private static func verbBearing(_ value: String) -> Bool {
        ["is ", "has ", "was ", "had ", "works ", "worked ", "studies ", "studied ",
         "holds ", "held ", "lives ", "lived ", "owns ", "owned "].contains { value.hasPrefix($0) }
    }

    private static func statements(_ body: String) -> [String] {
        var fragments: [String] = [], fragment = ""
        for character in body {
            if ".!?".contains(character) {
                if character != "?" { fragments.append(fragment) }
                fragment = ""
            } else { fragment.append(character) }
        }
        fragments.append(fragment)
        return fragments.compactMap { text in
            var clause = text.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !clause.isEmpty, !hasScopeMarker(clause) else { return nil }
            if let comma = clause.firstIndex(of: ",") {
                let greeting = String(clause[..<comma])
                if (greeting.hasPrefix("Hey ") && name(String(greeting.dropFirst(4)))) ||
                   (greeting.hasPrefix("Hi ") && name(String(greeting.dropFirst(3)))) {
                    clause = String(clause[clause.index(after: comma)...]).trimmingCharacters(in: .whitespaces)
                }
            }
            return clause
        }
    }

    private static func aliasName(_ alias: String) -> Bool {
        let parts = alias.split(separator: " ", omittingEmptySubsequences: false)
        return !parts.isEmpty && parts.count <= 6 && parts.first?.first?.isUppercase == true &&
            !hasScopeMarker(alias) && Set(words(alias)).isDisjoint(with: ["not", "he", "she", "they", "we", "you", "it", "his", "her", "their", "our", "your"]) &&
            parts.allSatisfy { !$0.isEmpty && $0.allSatisfy { $0.isLetter || $0 == "-" || $0 == "'" || $0 == "’" } }
    }

    private static func matches(_ sentence: String, expected: String) -> Bool {
        if sentence == expected { return true }
        // Preserve the full source line as evidence; these delimiters introduce
        // elaboration rather than silently dropping an unmatched argument.
        return [" - ", " — ", " because "].contains { sentence.hasPrefix(expected + $0) }
    }
}
