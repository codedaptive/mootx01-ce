use super::{LineageID, RecallTier, StateCluster, WikidataQID};
use crate::adjectives::{AdjectiveSensitivity, State, Trust};
use crate::drawer_operational::{CaptureChannel, ContentKind};
use crate::estate_types::LatticeAnchor;
use crate::provenance::{Channel, Confidence, SourceType};

/// Named recall filter algebra. Per spec § 7.9.1.
///
/// `Filter` is recursive (`All` / `Any` / `Not` carry child filters).
/// `Not` boxes its child so the type has a finite size; `All` and `Any`
/// take a `Vec<Filter>` for their n-ary composition.
///
/// A `RecallFrame.filter_chain` is `Vec<Filter>` interpreted as
/// implicit AND — equivalent to `Filter::All(filter_chain)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    // ---------- State queries ----------
    /// Rows whose state raw is a declared Cluster A raw: 0 (Active), 1 (Pending),
    /// 2 (Contested) or 3 (Accepted). An undeclared raw matches none.
    /// Prepended as the default when no state filter is present.
    CurrentlyBelieve,
    /// Rows whose state raw is a declared Cluster B raw: 16 (Superseded),
    /// 17 (Decayed), 18 (Withdrawn) or 19 (Expired). An undeclared raw matches none.
    UsedToBelieve,
    /// Rows whose state raw is the declared Cluster C raw 32 (Rejected). Tombstone
    /// 33 never matches: the tombstone guard excludes it before any filter runs.
    /// An undeclared raw matches none.
    KnewOnceAndErased,
    /// Rows with exactly this state value.
    State(State),
    /// Rows in this state cluster.
    StateInCluster(StateCluster),

    // ---------- Trust queries ----------
    /// Rows with trust below the action threshold (trust < 4).
    /// Prepended as the default when no trust filter is present.
    Trustworthy,
    /// Rows with trust at or above the action threshold (trust ≥ 4).
    RequiresConfirmation,
    /// Rows with exactly this trust value.
    Trust(Trust),
    /// Rows with trust ≤ this value.
    TrustAtMost(Trust),

    // ---------- Sensitivity queries ----------
    /// Rows with exactly this adjective-sensitivity tier.
    Sensitivity(AdjectiveSensitivity),
    /// Rows with adjective-sensitivity ≤ this tier. A declared tier (0, 16,
    /// 32, 48) compares as itself. An undeclared raw reads as Secret (48), so
    /// it is admitted only by a `Secret` ceiling. Primary use is access-gate
    /// filtering when a caller's clearance is bounded.
    SensitivityAtMost(AdjectiveSensitivity),

    // ---------- Exportability queries ----------
    /// Rows marked as exportable (exportability == Public).
    Exportable,
    /// Rows marked as contained (exportability == Private).
    Contained,

    // ---------- Provenance queries ----------
    /// Rows where confirmation ≥ UserConfirmed. This is explicit; ordinary
    /// recall does not add a confirmation gate.
    UserConfirmed,
    /// Rows where confirmation == AutomatedConfirmed only (not user/peer/actuator).
    AutomatedConfirmedOnly,
    /// Rows that are unconfirmed.
    Unconfirmed,
    /// Rows with this source type.
    SourceType(SourceType),
    /// Rows captured via this provenance channel.
    Channel(Channel),
    /// Rows with confidence at least this level.
    ConfidenceAtLeast(Confidence),

    // ---------- Operational queries ----------
    /// Rows captured via this channel (operational bitmap bits 0–5).
    CaptureChannel(CaptureChannel),
    /// Rows with this content kind.
    ContentKind(ContentKind),
    /// Rows where any of the specified feature-flag bits are set.
    /// `flags` is an `i64` bitset already positioned in the
    /// operational bitmap's feature-flag region (bits 12–23) — pass any
    /// of the `DrawerFeatureFlags::*` constants or a bitwise-OR
    /// composition.
    HasFeatureFlag(i64),

    // ---------- Recall tier queries (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2) ----------
    /// Fast Recall tier filter. Controls whether absorbed constituents and/or
    /// vague items appear in recall results. The evaluator injects
    /// `RecallTier(RecallTier::CurrentAndVague)` when no tier filter is
    /// present (the fourth `insert_defaults` axis).
    RecallTier(RecallTier),

    // ---------- Structural queries ----------
    /// Rows filed in this room.
    InRoom(String),
    /// Rows filed in this wing.
    InWing(String),
    /// Rows with this lineage identifier.
    LineageID(LineageID),
    /// Rows captured strictly after this timestamp (epoch milliseconds,
    /// the drawer time unit).
    CreatedAfter(i64),
    /// Rows captured strictly before this timestamp (epoch milliseconds).
    CreatedBefore(i64),
    /// Rows whose EVENT time (the two-clock effective capture instant)
    /// is at or after this timestamp (epoch milliseconds). Distinct from
    /// `CreatedAfter`, which reads `filed_at`. Inclusive, so a [start, end]
    /// window is `All(vec![EventAfter(start), EventBefore(end)])`.
    EventAfter(i64),
    /// Rows whose EVENT time is at or before this timestamp (epoch
    /// milliseconds). Inclusive; see `EventAfter`.
    EventBefore(i64),
    /// Rows with a matching lattice anchor.
    LatticeAnchor(LatticeAnchor),
    /// Rows whose UDC code begins with this prefix (depth-axis subtree).
    LatticeUnder(String),
    /// Rows whose drawer id is in this set: an explicit scope named by
    /// identity rather than by placement. Ids compare case-insensitively,
    /// because stored UUID spellings vary by writer (uppercase or lowercase).
    /// A chain that names an id scope loads exactly those rows as its
    /// candidates (spec B-11b), the way an `InWing` chain loads the wing's
    /// rows; the rest of the chain then runs over them. The scoped-recall
    /// recipe (`cognition_kit::scoped_recall`) builds the set from a cue
    /// search plus the tunnels out of its hits and searches the question
    /// inside it.
    IdIn(Vec<String>),
    /// Rows associated with this Wikidata Q-ID (primary or secondary).
    WikidataConcept(WikidataQID),

    // ---------- Content queries ----------
    /// Rows whose verbatim content contains this string.
    ContentMatches(String),

    // ---------- Composition ----------
    /// All child filters must match (AND).
    All(Vec<Filter>),
    /// At least one child filter must match (OR).
    Any(Vec<Filter>),
    /// Child filter must not match (NOT).
    Not(Box<Filter>),
}
