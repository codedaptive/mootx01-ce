import LocusKit

/// Recall frame that matches every active row in the test estate.
///
/// Uses `.unconfirmed` because the evaluator's default insertion (GENIUSLOCUS_ARCHITECTURE_SPEC
/// §7.9.5) prepends trust and state defaults but no confirmation filter, so a
/// confirmation-axis filter alone is the simplest one-row-class match. Ordering is
/// event time descending (`.byEventTimeDesc`), so the row with the newest event time
/// comes first.
public func recallAllActive() -> RecallFrame {
    RecallFrame(
        filterChain: [.unconfirmed],
        hydrationLevel: .structured,
        ordering: .byEventTimeDesc
    )
}
