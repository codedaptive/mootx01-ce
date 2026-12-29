import AriaMCPWire
import Foundation

// MARK: - Control Signals

/// Deviation-only capability signals that trail S1 rows in a fixed absolute
/// order (§11.3): discrimination → temporal|walk → degradation → tie note → hint.
/// Every field is absent (nil/false) at the nominal happy path; the composer
/// emits lines only for non-default states.
public struct ControlSignals: Sendable {
    /// Discrimination level: "low" or "medium". Nil = absent (high separation
    /// or single result — no line rendered).
    public let discrimination: String?

    /// Full temporal narration text for the `temporal:` line.
    /// Includes the `temporal: ` prefix. Nil = line absent.
    public let temporalNarration: String?

    /// Structured capabilities data for the `capabilities.temporal` key.
    /// Nil = absent from structuredContent even when temporalNarration present
    /// (e.g. loose date-seeking variant has no parseable structure).
    public let temporalCapability: TemporalCapability?

    /// Walk stage name (e.g. "expansion"). Nil = line absent.
    public let walkStage: String?

    /// Walk early-stop flag. Only consulted when walkStage is non-nil.
    public let walkStoppedEarly: Bool?

    /// Names of the ranking stages that were unavailable or cut short during
    /// recall (`GLKRecallResult.degradedStages`, e.g. "unionBest.mmrBudget",
    /// "corpus.embed"). Empty = no degradation line. The names are printed on
    /// the line so the reader learns WHICH stage degraded, never just that one did.
    public let degradedStages: [String]

    /// True = emit the non-deterministic tie note line.
    public let tieNote: Bool

    /// Coaching hint text (without the `hint: ` prefix). Nil = line absent.
    public let hint: String?

    public init(
        discrimination: String? = nil,
        temporalNarration: String? = nil,
        temporalCapability: TemporalCapability? = nil,
        walkStage: String? = nil,
        walkStoppedEarly: Bool? = nil,
        degradedStages: [String] = [],
        tieNote: Bool = false,
        hint: String? = nil
    ) {
        self.discrimination = discrimination
        self.temporalNarration = temporalNarration
        self.temporalCapability = temporalCapability
        self.walkStage = walkStage
        self.walkStoppedEarly = walkStoppedEarly
        self.degradedStages = degradedStages
        self.tieNote = tieNote
        self.hint = hint
    }
}
