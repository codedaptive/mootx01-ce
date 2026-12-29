// Visible repeated-line references and their reconstruction.

import Foundation

extension CompleteText {
    static let visibleDefine = #"^\[\[TSREF:(\d+) DEFINE\]\] - \[\[([0-9]+)-[^\]\n]+\]\]"#
    static func expandVisible(_ text: String, limits: ReferenceExpansionLimits) throws -> ExpansionResult {
        guard text.hasPrefix(notice + refLegend) else { return ExpansionResult(text: text, error: nil) }
        var definitions: [String: String] = [:]; var output = ""
        for line in lines(String(text.dropFirst((notice + refLegend).count))) {
            if let m = match(visibleDefine, line) { definitions[m[1]] = m[2] }
            if let m = match(#"^entry ([0-9]+): (\[\[TSREF:(\d+) REPEAT\]\]\n)\z"#, line) {
                guard definitions[m[3]] == m[1] else { throw CompleteContentError.invalidRepresentation("Visible identity mismatch") }
                output += m[2]
            } else { output += line }
        }
        let expanded = try expandRefs(refLegend + output, limits: limits, ratioBaseBytes: text.utf8.count)
        return expanded.error == nil ? expanded : ExpansionResult(text: text, error: expanded.error)
    }
    static func visible(_ source: String, count: (String) -> Int, limits: ReferenceExpansionLimits) throws -> ExpansionResult {
        guard !source.contains(notice) else { return ExpansionResult(text: source, error: nil) }
        let prior = try references(source, count: count, limits: limits)
        if prior.error != nil { return prior }
        guard prior.text != source else { return ExpansionResult(text: source, error: nil) }
        var definitions: [String: String] = [:]; var output = ""; var cues = 0
        for var line in lines(String(prior.text.dropFirst(refLegend.count))) {
            if let m = match(visibleDefine, line) { definitions[m[1]] = m[2] }
            if let m = match(#"^\[\[TSREF:(\d+) REPEAT\]\]\n\z"#, line), let identifier = definitions[m[1]] {
                line = "entry \(identifier): " + line; cues += 1
            }
            output += line
        }
        let candidate = notice + refLegend + output
        guard cues > 0, count(candidate) < count(source) else { return ExpansionResult(text: source, error: nil) }
        guard try expandVisible(candidate, limits: limits).text == source else { throw CompleteContentError.invalidRepresentation("Reconstruction mismatch") }
        return ExpansionResult(text: candidate, error: nil)
    }
}
