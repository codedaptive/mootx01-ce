// The bounded complete-form-visible-v6 reducer chain.

import Foundation

/// Runs the bounded complete-form-visible-v6 chain. The default counter is an
/// estimate; callers can supply their authoritative tokenizer for every savings gate.
public enum CompleteContentReducer {
    public static let version = "complete-form-visible-v6"

    /// Compacts source text with caller-supplied expansion bounds and a savings counter, without I/O.
    public static func distill(_ source: String, limits: ReferenceExpansionLimits, count: (String) -> Int = estimateTokens) throws -> CompleteContentResult {
        var text = source
        var exposed = false
        var expansionError: ReferenceExpansionError?
        if source.hasPrefix(CompleteText.notice + CompleteText.refLegend) {
            let expanded = try CompleteText.expandVisible(source, limits: limits)
            expansionError = expanded.error
            exposed = expanded.error == nil
        } else if !source.hasPrefix(CompleteText.timestampIntro) {
            text = CompleteText.clocks(text, count: count)
            text = CompleteJSON.tables(text, count: count)
            if !CompleteText.lines(source).contains(CompleteJSON.legend) {
                let referenced = try CompleteText.references(text, count: count, limits: limits)
                text = referenced.text
                expansionError = referenced.error
            }
            text = CompleteJSON.blocks(text, count: count)
            text = CompleteJSON.declarations(text, count: count)
            text = CompleteText.timestamps(text, count: count)
            if text.hasPrefix(CompleteText.refLegend) {
                let expanded = try CompleteText.expandRefs(text, limits: limits)
                if let error = expanded.error {
                    text = source
                    expansionError = error
                } else {
                    let intermediate = expanded.text
                    let rendered = try CompleteText.visible(intermediate, count: count, limits: limits)
                    if let error = rendered.error {
                        text = source
                        expansionError = error
                    } else if rendered.text != intermediate && count(rendered.text) < count(source) {
                        let candidate = rendered.text
                        guard try CompleteText.expandVisible(candidate, limits: limits).text == intermediate else {
                            throw CompleteContentError.invalidRepresentation("Visible-reference reconstruction failed")
                        }
                        text = candidate
                        exposed = true
                    }
                }
            }
        }
        return CompleteContentResult(version: version, text: text,
            sourceSHA256: sourceDigest(source), representationSHA256: sourceDigest(text),
            visibleRefs: exposed, originalTokens: count(source), outputTokens: count(text),
            referenceExpansionError: expansionError)
    }
}
