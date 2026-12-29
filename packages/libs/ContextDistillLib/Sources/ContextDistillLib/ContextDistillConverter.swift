/// Converter variants and their identity strings.
///
/// Mirrors CONVERTER_VERSION and schema_version in distill_plus_converter.py.
/// Each variant's ruleset is carried in ``id``.
public enum ContextDistillConverter: String, Sendable, Equatable, CaseIterable {

    /// Complete-content format compaction. No passage selection or ordering.
    case completeFormV6

    /// The intent-span@v23.2 attributed peer-dialogue converter.
    ///
    /// Keeps the v22 authority-closure selection and adds strict named-peer
    /// transcript detection. Selected peer turns render as attributed prose.
    /// Selection details carry a `rendering` key with value
    /// `"inline-attributed-prose"` when peer mode fires, `"source-exact"` otherwise.
    case intentSpanV23Attributed

    /// Stable identifier, ``<candidate>@<ruleset>``, written to converter_id in output rows.
    public var id: String {
        switch self {
        case .completeFormV6:
            "complete-form@complete-form-visible-v6"
        case .intentSpanV23Attributed:
            "intent-span-v23-attributed@intent-span-v23.2-attributed-prose"
        }
    }

    /// Version string for the converter ruleset. Mirrors CONVERTER_VERSION in distill_plus_converter.py.
    public var converterVersion: String { "distill-plus-v1" }

    /// Schema version written to each output row as schema_version.
    public var schemaVersion: Int { 1 }
}
