// brain/scheduler/api/proposal_kind.rs — the typed proposal vocabulary and its wire strings.

/// Typed proposal vocabulary.
///
/// Wire representation: `raw_value()` returns the stable string that
/// is written to the SQLite kind column and compared in conformance
/// vectors. `from_raw()` is the total inverse: unrecognised labels map
/// to `Other(s)`.
///
/// This type derives no serde traits, so the round-trip contract is
/// expressed through `raw_value` / `from_raw` instead of derive macros.
///
/// Case decisions (NK-1b Known Ambiguity 1):
///
/// Production labels:
///   `ByReferenceDrift`    ↔ "by_reference_drift"
///   `TournamentUpdate`    ↔ "tournament_update"
///   `MiningPattern`       ↔ "mining_pattern"
///   `DisciplineViolation` ↔ "discipline_violation"
///   `MutateCandidate`     ↔ "mutate_candidate"
///   `Enrichment`          ↔ "enrichment"
///
/// Test labels promoted to named cases:
///   `Amend`               ↔ "amend"
///   `TestPropose`         ↔ "test_propose"
///
/// `Other(String)` for stub placeholders (e.g. the single-char "k"
/// in class_tag_per_emission_matches_swift_strings).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProposalKind {
    ByReferenceDrift,
    TournamentUpdate,
    MiningPattern,
    DisciplineViolation,
    MutateCandidate,
    /// Enrichment / Q-ID-assignment proposal. Filed by the maintenance
    /// daemon when deterministic re-inference cannot resolve a drawer's
    /// Wikidata Q-ID (cookbook §2.5; Q-ID-completion terminal workflow).
    Enrichment,
    Amend,
    TestPropose,
    Other(String),
}

impl ProposalKind {
    /// The stable wire string written to the SQLite kind column and
    /// used in conformance vectors.
    pub fn raw_value(&self) -> &str {
        match self {
            ProposalKind::ByReferenceDrift => "by_reference_drift",
            ProposalKind::TournamentUpdate => "tournament_update",
            ProposalKind::MiningPattern => "mining_pattern",
            ProposalKind::DisciplineViolation => "discipline_violation",
            ProposalKind::MutateCandidate => "mutate_candidate",
            ProposalKind::Enrichment => "enrichment",
            ProposalKind::Amend => "amend",
            ProposalKind::TestPropose => "test_propose",
            ProposalKind::Other(s) => s.as_str(),
        }
    }

    /// Decode from the stable wire string. Unrecognised strings map
    /// to `Other(s)`, so decoding is total. The round-trip is exact:
    /// `from_raw(k.raw_value()) == k` for every non-`Other` variant.
    pub fn from_raw(s: &str) -> Self {
        match s {
            "by_reference_drift" => ProposalKind::ByReferenceDrift,
            "tournament_update" => ProposalKind::TournamentUpdate,
            "mining_pattern" => ProposalKind::MiningPattern,
            "discipline_violation" => ProposalKind::DisciplineViolation,
            "mutate_candidate" => ProposalKind::MutateCandidate,
            "enrichment" => ProposalKind::Enrichment,
            "amend" => ProposalKind::Amend,
            "test_propose" => ProposalKind::TestPropose,
            other => ProposalKind::Other(other.to_string()),
        }
    }
}
