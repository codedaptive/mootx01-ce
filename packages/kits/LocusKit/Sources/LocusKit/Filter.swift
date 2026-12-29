// Over 150 lines: one enum, `Filter`, whose doc comment and cases are 150 lines; a Swift enum's cases
// cannot move to an extension. Its argument enums, `StateCluster` and `RecallTier`, have their own files.

import Foundation
import SubstrateTypes

// Note on `Sensitivity`: the spec uses the bare name `Sensitivity` in
// the Filter case shapes (e.g. `Filter.sensitivityAtMost(Sensitivity)`).
// `Sensitivity.swift` declares a `public enum Sensitivity` for provenance
// sensitivity (scale-gapped rawValues: normal=0, elevated=16,
// restricted=32, secret=48; stored in the provenance bitmap's 6-bit
// sensitivity field). The adjective-axis `AdjectiveSensitivity` is a
// separate type. Declaring a typealias here would shadow the provenance
// enum and break the `Drawer.sensitivity` accessor (which returns
// provenance Sensitivity). We therefore use the fully-qualified
// `AdjectiveSensitivity` type in the adjective-axis filter cases below
// and rely on the type system to make the choice unambiguous at call sites.

// MARK: - Filter

/// Named recall filter algebra. Per spec § 7.9.1.
///
/// No case takes a raw bit position, mask, or threshold integer.
/// Every case is either a named enum value or a domain-meaningful
/// argument. The evaluator translates Filter cases into the bitmap
/// primitives in § 7.9.2 internally; callers never write a raw field
/// comparison such as `trust < 4`.
///
/// A `RecallFrame.filterChain` is `[Filter]` interpreted as implicit
/// AND — equivalent to `Filter.all(filterChain)`.
public indirect enum Filter: Sendable {

    // MARK: State queries

    /// Rows whose state raw is a declared know-now raw: 0 (active), 1 (pending),
    /// 2 (contested) or 3 (accepted). An undeclared raw matches none. The
    /// evaluator prepends this filter when no state filter is present, so "no
    /// state filter" defaults to currently-believed content.
    case currentlyBelieve
    /// Rows whose state raw is a declared knew-past raw: 16 (superseded),
    /// 17 (decayed), 18 (withdrawn) or 19 (expired). An undeclared raw matches none.
    case usedToBelieve
    /// Rows whose state raw is the declared terminal raw 32 (rejected). Tombstone
    /// 33 never matches: the tombstone guard excludes it before any filter runs.
    /// An undeclared raw matches none.
    case knewOnceAndErased
    /// Rows with exactly this state value.
    case state(State)
    /// Rows in this state cluster.
    case stateInCluster(StateCluster)

    // MARK: Trust queries

    /// Rows with trust below the action threshold (trust < 4). The
    /// evaluator prepends this filter when no trust filter is present.
    case trustworthy
    /// Rows with trust at or above the action threshold (trust ≥ 4).
    case requiresConfirmation
    /// Rows with exactly this trust value.
    case trust(Trust)
    /// Rows with trust ≤ this value.
    case trustAtMost(Trust)

    // MARK: Sensitivity queries

    /// Rows with exactly this sensitivity tier.
    case sensitivity(AdjectiveSensitivity)
    /// Rows with sensitivity ≤ this tier. A declared tier (0, 16, 32, 48)
    /// compares as itself. An undeclared raw reads as `.secret` (48), so it is
    /// admitted only by a `.secret` ceiling. Primary use is access-gate
    /// filtering when a caller's clearance is bounded.
    case sensitivityAtMost(AdjectiveSensitivity)

    // MARK: Exportability queries

    /// Rows marked as exportable (exportability == .public_).
    case exportable
    /// Rows marked as contained (exportability == .private_).
    case contained

    // MARK: Provenance queries

    /// Rows where confirmation ≥ user_confirmed. This is explicit; ordinary
    /// recall does not add a confirmation gate.
    case userConfirmed
    /// Rows where confirmation == automated_confirmed only (not
    /// user/peer/actuator), cookbook §2.5 vocabulary.
    case automatedConfirmedOnly
    /// Rows that are unconfirmed.
    case unconfirmed
    /// Rows with this source type.
    case sourceType(SourceType)
    /// Rows captured via this provenance channel.
    case channel(ProvenanceChannel)
    /// Rows with confidence at least this level.
    case confidenceAtLeast(Confidence)

    // MARK: Recall tier queries (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2)

    /// Fast Recall tier filter. Controls whether absorbed constituents and/or
    /// vague items appear in recall results. The evaluator injects
    /// `.recallTier(.currentAndVague)` when no tier filter is present (the
    /// fourth `insertDefaults` axis).
    ///
    /// - `.currentAndVague` (default) — ordinary drawers + vague items;
    ///   excludes `represented_by_vague = 1` rows.
    /// - `.all` — no bitmap gate; includes everything.
    /// - `.vagueOnly` — only `is_vague = 1` rows (hop-1 of `vagueRecall`).
    /// - `.currentOnly` — only ordinary episodic rows (bit 20 = 0, bit 21 = 0).
    case recallTier(RecallTier)

    // MARK: Operational queries

    /// Rows captured via this channel (operational bitmap bits 0–5).
    case captureChannel(CaptureChannel)
    /// Rows with this content kind.
    case contentKind(ContentKind)
    /// Rows where any of the specified feature flags are set.
    case hasFeatureFlag(FeatureFlag)

    // MARK: Structural queries

    /// Rows filed in this room.
    case inRoom(RoomID)
    /// Rows filed in this wing.
    case inWing(WingID)
    /// Rows with this lineage identifier.
    case lineageID(LineageID)
    /// Rows captured strictly after this timestamp.
    case createdAfter(Date)
    /// Rows captured strictly before this timestamp.
    case createdBefore(Date)
    /// Rows whose EVENT time (the two-clock effective capture instant,
    /// ING-01) is at or after this timestamp. Distinct from `createdAfter`,
    /// which reads `filedAt` (when the row was written). Inclusive, so a
    /// [start, end] window is `.all([.eventAfter(start), .eventBefore(end)])`.
    case eventAfter(Date)
    /// Rows whose EVENT time is at or before this timestamp. Inclusive;
    /// see `eventAfter`.
    case eventBefore(Date)
    /// Rows with a matching lattice anchor.
    case latticeAnchor(LatticeAnchor)
    /// Rows whose UDC code begins with this prefix (depth-axis subtree).
    case latticeUnder(udcPrefix: String)
    /// Rows associated with this Wikidata Q-ID (primary or secondary).
    case wikidataConcept(WikidataQID)
    /// Rows whose drawer id is in this set: an explicit scope named by
    /// identity rather than by placement. Ids compare case-insensitively,
    /// since estates store UUID text in either case. A chain that names an id
    /// scope loads exactly those rows as its candidates (spec B-11b), the way
    /// an `inWing` chain loads the wing's rows; the rest of the chain then runs
    /// over them. The scoped-recall recipe (CognitionKit `ScopedRecall`) builds
    /// the set from a cue search plus the tunnels out of its hits and searches
    /// the question inside it.
    case idIn(Set<String>)

    // MARK: Content queries

    /// Rows whose verbatim content contains this string.
    case contentMatches(String)

    // MARK: Composition

    /// All child filters must match (AND).
    case all([Filter])
    /// At least one child filter must match (OR).
    case any([Filter])
    /// Child filter must not match (NOT).
    case not(Filter)
}
