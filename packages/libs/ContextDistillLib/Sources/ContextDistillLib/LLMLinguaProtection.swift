// The protected LLMLingua source-surface forms.

import Foundation

/// The protected Microsoft recipe's source-surface forms, in first-occurrence order.
/// Aliases must be resolved by the model tokenizer before inference, never after scoring.
public enum LLMLinguaProtection {
    public static let concepts = ["not","no","never","neither","nor","without","cannot","can't","don't","doesn't","didn't","isn't","aren't","wasn't","weren't","won't","wouldn't","shouldn't","couldn't","hasn't","haven't","hadn't","may","might","can","could","would","should","must","need","required","perhaps","probably","possibly","maybe","likely","unlikely","seem","seems","seemed","apparently","hope","hopes","hoped","usually","sometimes","often","rarely","unless","except","only","if","otherwise","however","approximately","about","almost","at least","at most","more than","less than","up to","before","after","until","since","according to","prefer","preferred","prefers","+","−","<",">","≤","≥","="]
    public static func forceTokens(_ source: String) throws -> [String] {
        let alternatives = concepts.enumerated().sorted { a, b in
            a.element.count == b.element.count ? a.offset < b.offset : a.element.count > b.element.count
        }.map { NSRegularExpression.escapedPattern(for: $0.element).replacingOccurrences(of: "'", with: "['’]") }
        // NSRegularExpression, not the hand-written intent scanners. The matching
        // technique is not contractual (SPEC § 5.1, docs/reference/CONTEXTDISTILLLIB_SPEC.md).
        let regex = try NSRegularExpression(pattern: "(?<!\\w)(?:" + alternatives.joined(separator: "|") + ")(?!\\w)", options: .caseInsensitive)
        var forms = ["\n", "?"]
        for match in regex.matches(in: source, range: NSRange(source.startIndex..., in: source)) {
            guard let range = Range(match.range, in: source) else { continue }
            let form = String(source[range])
            if !forms.contains(form) { forms.append(form) }
        }
        guard forms.count <= 100 else { throw LLMLinguaSelection.Error.invalid("protection exceeds 100 aliases") }
        return forms
    }
}
