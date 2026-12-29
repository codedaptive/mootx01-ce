import Foundation

/// Deterministic catalog and value normalization; it never repairs an absent
/// year or invents a date to make a candidate fit a typed field.
public enum CanonicalFactNormalizer {
    public static func normalize(_ input: CanonicalFactInput) -> CanonicalFactNormalizationResult {
        let predicate = normalizedText(input.candidate.predicate)
        let raw = normalizedText(input.candidate.object)
        guard !raw.isEmpty else { return .rejected(.emptyValue) }
        guard let shape = FactShapeCatalog.shape(forPredicate: predicate) else {
            return .rejected(.unsupportedPredicate)
        }

        let valueType: CanonicalFactValueType
        let normalizedValue: String
        let precision: CanonicalTemporalPrecision?
        if FactShapeCatalog.datePredicates.contains(predicate) {
            guard let date = normalizeDate(raw) else { return .rejected(.invalidCalendarValue) }
            valueType = .date
            normalizedValue = date.value
            precision = date.precision
        } else {
            valueType = .text
            normalizedValue = raw
            precision = nil
        }

        return .accepted(CanonicalFactValue(
            shapeID: shape.id, predicateID: predicate, valueType: valueType,
            normalizedValue: normalizedValue, temporalPrecision: precision,
            assertionKind: input.candidate.assertionKind, polarity: input.polarity,
            modality: input.modality, attribution: input.attribution,
            payloadVersion: input.candidate.sourceAttributionProof == nil ? 1 : 2,
            sourceAttributionProof: input.candidate.sourceAttributionProof))
    }

    static func normalizedText(_ value: String) -> String {
        String(String.UnicodeScalarView(value.precomposedStringWithCanonicalMapping.unicodeScalars
            .filter { $0.properties.generalCategory != .control || $0.properties.isWhitespace }))
            .split(whereSeparator: { $0.isWhitespace })
            .joined(separator: " ")
    }

    // Reads precision only; the stored source text is not rewritten.
    static func explicitDatePrecision(_ text: String) -> CanonicalTemporalPrecision? {
        normalizeDate(normalizedText(text))?.precision
    }
}
