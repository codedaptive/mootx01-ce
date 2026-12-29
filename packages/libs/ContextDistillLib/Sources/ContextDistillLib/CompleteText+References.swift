// Repeated-line references and their bounded expansion.

import Foundation

extension CompleteText {
    static func references(_ source: String, count: (String) -> Int, limits: ReferenceExpansionLimits) throws -> ExpansionResult {
        guard !source.contains("[[TSREF:") else { return ExpansionResult(text: source, error: nil) }
        let input = lines(source); var state: String?; var eligible: [[UInt8]: [Int]] = [:]; var order: [String] = []
        for (i, line) in input.enumerated() {
            if fence(line, state: &state) { continue }
            if state != nil || line.unicodeScalars.count < 100 || line.unicodeScalars.last != "\n" ||
                match(#"^\s*(?:#|>|\||\{|\[|\d+[.)])"#, line) != nil || line.hasPrefix("    ") || line.hasPrefix("\t") { continue }
            let key = Array(line.utf8)
            if eligible[key] == nil { order.append(line) }
            eligible[key, default: []].append(i)
        }
        var output = input; var n = 0
        for line in order {
            let indexes = eligible[Array(line.utf8)]!
            guard indexes.count >= 2 else { continue }
            let define = "[[TSREF:\(n + 1) DEFINE]] " + line
            let repeated = "[[TSREF:\(n + 1) REPEAT]]\n"
            guard count(define) + (indexes.count - 1) * count(repeated) < indexes.count * count(line) else { continue }
            n += 1; output[indexes[0]] = define
            for i in indexes.dropFirst() { output[i] = repeated }
        }
        let candidate = refLegend + output.joined()
        guard n > 0, count(candidate) < count(source) else { return ExpansionResult(text: source, error: nil) }
        let expanded = try expandRefs(candidate, limits: limits)
        if let error = expanded.error { return ExpansionResult(text: source, error: error) }
        guard expanded.text == source else { throw CompleteContentError.invalidRepresentation("Repeated-text reconstruction failed") }
        return ExpansionResult(text: candidate, error: nil)
    }
    static func expandRefs(_ text: String, limits: ReferenceExpansionLimits, ratioBaseBytes: Int? = nil) throws -> ExpansionResult {
        guard text.hasPrefix(refLegend) else { return ExpansionResult(text: text, error: nil) }
        var definitions: [String: String] = [:]; var output = ""; var outputBytes = 0
        let ratioLimit = (ratioBaseBytes ?? text.utf8.count).multipliedReportingOverflow(by: limits.maxRatio)
        for line in lines(String(text.dropFirst(refLegend.count))) {
            let value: String
            if let m = match(#"^\[\[TSREF:(\d+) DEFINE\]\] "#, line) {
                guard definitions[m[1]] == nil else { throw CompleteContentError.invalidRepresentation("Duplicate definition") }
                value = String(line[m.end...]); definitions[m[1]] = value
            } else if let m = match(#"^\[\[TSREF:(\d+) REPEAT\]\]\n\z"#, line) {
                guard let defined = definitions[m[1]] else { throw CompleteContentError.invalidRepresentation("Forward or unknown reference") }
                value = defined
            } else { value = line }
            let attempted = outputBytes.addingReportingOverflow(value.utf8.count)
            let exceedsRatio = ratioLimit.overflow ? false : attempted.partialValue > ratioLimit.partialValue
            if attempted.overflow || attempted.partialValue > limits.maxBytes || exceedsRatio {
                return ExpansionResult(text: text, error: ReferenceExpansionError(
                    code: "reference_expansion_limit_exceeded",
                    message: "Reference expansion limit exceeded",
                    attemptedBytes: attempted.overflow ? Int.max : attempted.partialValue,
                    maxBytes: limits.maxBytes,
                    maxRatio: limits.maxRatio))
            }
            output += value
            outputBytes = attempted.partialValue
        }
        return ExpansionResult(text: output, error: nil)
    }
}
