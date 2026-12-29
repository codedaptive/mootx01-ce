import Foundation

public enum FactTemplateProjection {
    public static func normalized(_ text: String) -> String { text.lowercased().split(whereSeparator: \.isWhitespace).joined(separator:" ") }
    /// The stored searchable triple of `payload` under `library`: its
    /// template's projection block (`FactTemplateProjectionRule.project`), then
    /// subject and object through `CanonicalFactNormalizer.normalizedText`.
    /// Empty strings when the template is not in `library` or nothing
    /// qualifies. The library is a parameter because the payload records only
    /// its library's digest; the re-projection passes the installed library.
    /// The Rust twin is `template_projection`.
    public static func project(_ payload: FactTemplatePayload, library: FactTemplateLibrary) -> (subject:String,predicate:String,object:String) {
        guard let rule = library.templates[payload.template]?.projection else { return ("", "", "") }
        let raw = rule.project(payload.fields)
        return (CanonicalFactNormalizer.normalizedText(raw.subject), raw.predicate, CanonicalFactNormalizer.normalizedText(raw.object))
    }
    /// The canonical value of `payload` under `library`, nil when the
    /// projection yields no subject, no object or a predicate outside
    /// `FactShapeCatalog`. The Rust twin is `template_canonical`.
    public static func canonical(payload: FactTemplatePayload, library: FactTemplateLibrary) -> CanonicalFactValue? {
        let p=project(payload, library: library)
        guard !p.subject.isEmpty, !p.object.isEmpty, let shape = FactShapeCatalog.shape(forPredicate:p.predicate) else { return nil }
        return .init(shapeID:shape.id,predicateID:p.predicate,valueType:.text,
                     normalizedValue:p.object,temporalPrecision:nil,assertionKind:.asserted,polarity:.positive,modality:.factual,
                     attribution:payload.speaker,payloadVersion:3,templatePayload:payload)
    }
    /// The birthday variants, each an observed precision.
    private static let birthdayVariants = ["full_date", "month_day", "month_only", "relative"]
    /// Birthday variants describe observed precision, never a guessed calendar date.
    /// The date is the birthday factoid's `value` slot. A birthday without a
    /// variant (a selector that names templates only, over a library with
    /// variants removed) is valid when its date has the precision of any
    /// birthday variant. The Rust twin is `valid_template_variant`.
    public static func validVariant(_ payload: FactTemplatePayload) -> Bool {
        guard payload.template == "birthday" else { return true }
        let raw = normalized(payload.fields["value"] ?? "")
        guard let variant = payload.variant else {
            return birthdayVariants.contains { birthdayPrecisionHolds(raw, variant: $0) }
        }
        return birthdayPrecisionHolds(raw, variant: variant)
    }
    /// Whether the normalized `raw` date has the precision `variant` names.
    private static func birthdayPrecisionHolds(_ raw: String, variant: String) -> Bool {
        let precision = CanonicalFactNormalizer.explicitDatePrecision(raw)
        switch variant {
        case "full_date": return precision == .day
        case "month_day": return precision == .monthDay
        case "month_only":
            return raw.split(separator:" ").count == 1 && precision == nil
                && CanonicalFactNormalizer.explicitDatePrecision(raw + " 1") == .monthDay
        case "relative":
            let words = raw.split(separator:" ").map(String.init)
            let days = ["monday","tuesday","wednesday","thursday","friday","saturday","sunday"]
            let units = ["day","days","week","weeks","month","months","year","years"]
            let numbers = ["one","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve"]
            func count(_ value:String) -> Bool { numbers.contains(value) || Int(value).map { $0 > 0 } == true }
            if words.count == 1 { return ["today","tomorrow","yesterday"].contains(raw) || days.contains(raw) }
            if words.count == 2 { return ["next","last","this","coming","following","previous"].contains(words[0]) && (units.contains(words[1]) || days.contains(words[1])) }
            if words.count == 3 {
                return (words[0] == "in" && count(words[1]) && units.contains(words[2]))
                    || (count(words[0]) && units.contains(words[1]) && words[2] == "ago")
            }
            return false
        default: return false
        }
    }

    /// A storage guard, independent of model selection. It never infers or
    /// repairs fields. The payload must come from `library` (same digest), carry
    /// each of its template's `fixed` words exactly, and have every other
    /// non-empty field in the source (a fixed word need not appear in the
    /// text); the candidate must carry exactly its projection. The Rust twin is
    /// `validate_template_candidate`.
    public static func validate(candidate: FactCandidate, value: CanonicalFactValue, source: String, library: FactTemplateLibrary) -> Bool {
        guard let payload=value.templatePayload, !payload.libraryDigest.isEmpty, payload.libraryDigest == library.digest, !payload.parent.isEmpty,
              !payload.sourceRowID.isEmpty, !payload.fields.isEmpty,
              payload.bit.map({ (0...FactTemplateLibrary.maximumBit).contains($0) }) ?? true else { return false }
        let fixed = library.templates[payload.template]?.fixed ?? [:]
        let p=project(payload, library: library), normalizedSource=normalized(source)
        return validVariant(payload) && fixed.allSatisfy({ payload.fields[$0.key] == $0.value }) && !p.subject.isEmpty && !p.object.isEmpty && candidate.subject==p.subject && candidate.predicate==p.predicate
            && candidate.object==p.object && candidate.assertionKind == .asserted
            && !candidate.evidenceQuote.isEmpty && normalizedSource.contains(normalized(candidate.evidenceQuote))
            && payload.fields.allSatisfy { fixed[$0.key] != nil || $0.value.isEmpty || normalizedSource.contains(normalized($0.value)) }
            && value == canonical(payload:payload, library: library)
    }
}
