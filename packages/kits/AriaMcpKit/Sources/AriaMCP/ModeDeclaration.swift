import Foundation

// MARK: - ModeDeclaration

/// A parsed `mode` argument value: an optional variant on top of a mode name.
///
/// Parse rules:
///   "Recall=Auto"  → ModeDeclaration(modeName: "Recall", variant: "Auto")
///   "Recall"       → ModeDeclaration(modeName: "Recall", variant: nil)
///   "UnknownMode"  → ModeDeclaration(modeName: "UnknownMode", variant: nil) — unknown, accepted
///
/// Unknown mode names and unknown variant names are both accepted but ignored
/// (fail-open), with a hint returned to the caller explaining what is available.
public struct ModeDeclaration: Sendable, Equatable {
    public let modeName: String
    public let variant: String?

    public init(modeName: String, variant: String?) {
        self.modeName = modeName
        self.variant = variant
    }

    /// Parse a raw `mode` argument string into a `ModeDeclaration`.
    public static func parse(_ raw: String) -> ModeDeclaration {
        let trimmed = raw.trimmingCharacters(in: .whitespaces)
        if let eqIdx = trimmed.firstIndex(of: "=") {
            let name = String(trimmed[..<eqIdx])
            let after = trimmed[trimmed.index(after: eqIdx)...]
            let variant = after.trimmingCharacters(in: .whitespaces)
            return ModeDeclaration(modeName: name, variant: variant.isEmpty ? nil : variant)
        }
        return ModeDeclaration(modeName: trimmed, variant: nil)
    }

    /// The recognized MootMode for this declaration, or nil when the name is unknown.
    public var recognizedMode: MootMode? {
        MootMode(rawValue: modeName)
    }

    /// The recognized RecallVariant for this declaration (Recall mode only), or nil.
    ///
    /// Returns nil when:
    ///   - The mode is not Recall
    ///   - No variant is declared (bare "Recall")
    ///   - The variant name is unknown
    public var recognizedRecallVariant: RecallVariant? {
        guard recognizedMode == .recall, let v = variant else { return nil }
        return RecallVariant(rawValue: v)
    }

    /// A hint string to append when the mode name or variant is unknown.
    /// Returns nil when both mode name and variant are recognized (or when there
    /// is no variant to check).
    ///
    /// ## Why hint, not invalidParams
    ///
    /// Unknown mode values are fail-open by spec design. The AI may be
    /// running ahead of the server's mode registry (e.g. a variant declared
    /// in a newer spec version). Refusing with invalidParams would break the
    /// AI's session; a hint lets it continue while informing it of the issue.
    /// This is the OPPOSITE of the `answer` arg's fail-closed discipline.
    public var unknownHint: String? {
        let modeNames = MootMode.allCases.map(\.rawValue).joined(separator: ", ")
        if recognizedMode == nil {
            return "unknown mode '\(modeName)' ignored; available: \(modeNames)"
        }
        // Mode is known but variant is unknown (only Recall has variants).
        if let v = variant, recognizedMode == .recall,
           RecallVariant(rawValue: v) == nil {
            let variantNames = RecallVariant.allCases.map(\.rawValue).joined(separator: ", ")
            return "unknown Recall variant '\(v)' ignored; available: \(variantNames)"
        }
        if let v = variant, let mode = recognizedMode, mode != .recall {
            return "mode '\(modeName)' has no variants; '\(v)' ignored"
        }
        return nil
    }
}
