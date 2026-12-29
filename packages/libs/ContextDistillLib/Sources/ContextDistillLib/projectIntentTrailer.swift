// Intent-span selection layer (distill_plus_converter.py): projection of the enrichment trailer onto the source.

import Foundation

// Supported trailer label types (mirrors project_intent_trailer).
private let supportedFieldLabels: Set<String> = ["entity", "place", "country", "date", "quantity"]

private let opaqueLabels: Set<String> = ["kind", "fdc"]

// MARK: - projectIntentTrailer

/// Projects only source-anchored, type-context-safe trailer fields.
///
/// Mirrors Python's ``project_intent_trailer``.
/// Returns `(projectedTrailer, projection)` where projection is the metadata dict.
/// `scalars` is the projection source (may differ from original when derived-answer
/// spans have been blanked for document-exchange mode).
public func projectIntentTrailer(
    scalars: [Unicode.Scalar],
    trailer: String
) -> (projected: String, projection: [String: Any]) {
    var accepted: [[String: Any]] = []
    var rejected: [[String: Any]] = []

    guard !trailer.isEmpty else {
        return ("", ["accepted": accepted, "rejected": rejected])
    }

    // Mirror Python: re.fullmatch(r"\(\*\[\s*(.*?)\s*\]\*\)", trailer, re.DOTALL)
    let trailerSc = Array(trailer.unicodeScalars)
    guard let innerRange = matchTrailerGrammar(trailerSc) else {
        return ("", ["accepted": accepted, "rejected": [
            ["raw": trailer, "reason": "invalid-trailer-grammar"]
        ]])
    }

    let innerStr = scalarsToString(pyStrip(Array(trailerSc[innerRange])))

    // Mirror Python: re.split(r",\s*(?=[A-Za-z][A-Za-z0-9_-]*\s*:)", inner)
    let rawFields = splitTrailerFields(innerStr)

    for raw in rawFields {
        let field = scalarsToString(pyStrip(Array(raw.unicodeScalars)))
        guard !field.isEmpty else { continue }
        guard let colonIdx = field.firstIndex(of: ":") else {
            rejected.append(["raw": field, "reason": "invalid-field"])
            continue
        }
        let label = scalarsToString(pyCasefold(pyStrip(Array(field[..<colonIdx].unicodeScalars))))
        let value = scalarsToString(pyStrip(Array(field[field.index(after: colonIdx)...].unicodeScalars)))

        let occurrences = sourceOccurrences(scalars: scalars, value: value)
        var reason: String? = nil

        if opaqueLabels.contains(label) {
            reason = "opaque-taxonomy"
        } else if !supportedFieldLabels.contains(label) {
            reason = "unsupported-field-type"
        } else if occurrences.isEmpty {
            reason = "not-source-anchored"
        } else if label == "entity" {
            reason = checkEntityContext(scalars: scalars, value: value,
                                        occurrences: occurrences)
        } else if label == "place" || label == "country" {
            reason = checkLocativeContext(scalars: scalars, value: value,
                                          label: label, occurrences: occurrences)
        } else if label == "date" {
            // Mirror Python: not DATE_RE.fullmatch(value) → "unsafe-date-context"
            if !dateREFullmatch(value) { reason = "unsafe-date-context" }
        } else if label == "quantity" {
            // Mirror Python: not QUANTITY_VALUE_RE.fullmatch(value)
            if !quantityValueREFullmatch(value) { reason = "unsafe-quantity-context" }
        }

        var item: [String: Any] = ["field": label, "value": value, "raw": field]
        if let r = reason {
            item["reason"] = r
            rejected.append(item)
        } else {
            accepted.append(item)
        }
    }

    var projected = ""
    if !accepted.isEmpty {
        let body = accepted.map { item -> String in
            let f = item["field"] as? String ?? ""
            let v = item["value"] as? String ?? ""
            return "\(f): \(v)"
        }.joined(separator: ", ")
        projected = "(*[ \(body) ]*)"
    }

    return (projected, ["accepted": accepted, "rejected": rejected])
}
