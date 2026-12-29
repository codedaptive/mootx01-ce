import LocusKit

/// Controls which drawers are included in an export.
///
/// The scope maps to a `Filter` chain applied by `DrawerMapping.export`.
/// The recall evaluator supplies per-axis defaults for any axis not addressed
/// by the chain; each scope below addresses only the non-sensitivity axes it
/// cares about, letting the evaluator's defaults fill the rest.
///
/// ## Privacy-tier enforcement
///
/// Sensitivity is NOT part of `filterChain` — the bulk channel enforces the
/// tier rules itself so drawer exclusions are counted, never silent:
///
/// - **Secret tier** (`.secret`) NEVER rides bulk export, under every scope.
/// - **Private tier** (`.restricted`) is excluded by default; only the
///   explicit `.believedIncludingPrivate` scope includes it
///   (`includesPrivateTier`). Selecting that scope is ungated. VAULTKIT_SPEC
///   invariant I-4 names the owner-key ceremony, access-surface work outside
///   VaultKit, as its gate.
/// - **Normal tier** (`.normal` + `.elevated`) exports freely.
///
/// `DrawerMapping.export` recalls with an explicit `.sensitivityAtMost(.secret)`
/// filter, which suppresses the evaluator's implicit `.elevated` ceiling so every
/// tier is visible. It then partitions by the tier predicates and reports per-tier
/// exclusion counts.
///
/// ## Scope semantics
///
/// - `believed`: currently-believed drawers regardless of confirmation state,
///   the projection-of-my-estate selection.
///
/// - `believedIncludingPrivate`: same selection as `believed`, plus
///   Private-tier (`.restricted`) drawers. The explicit opt-in for
///   private-tier bulk export. Secret is still excluded.
///
/// - `exportable` (default): only drawers explicitly marked exportable
///   (exportability == .public_), with any confirmation state. A curated
///   "safe to share" subset. The default, so a disk export never writes
///   non-exportable or private rows; broader scopes are explicit opt-ins.
///
/// - `confirmed`: only user-confirmed currently-believed drawers.
///
/// - `unconfirmed`: the capture inbox, unconfirmed currently-believed drawers.
public enum VaultExportScope: String, Sendable, CaseIterable {

    /// Currently-believed drawers with any confirmation state and any trust
    /// level. Normal tier only (tier rules above).
    ///
    /// Filter chain:
    ///   `.currentlyBelieve, .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
    ///    .any([.trustworthy, .requiresConfirmation])`
    case believed

    /// `believed` selection plus Private-tier (`.restricted`) drawers, the explicit
    /// scope option that data-movement privacy tiers require for private-tier bulk
    /// export. Secret tier is still never included.
    ///
    /// Filter chain: identical to `believed`; the tier widening happens in
    /// the bulk channel's partition (`includesPrivateTier`), not the chain.
    case believedIncludingPrivate = "believed-including-private"

    /// Currently-believed drawers that are marked exportable
    /// (exportability == .public_), with any confirmation state.
    ///
    /// Filter chain:
    ///   `.exportable, .currentlyBelieve,
    ///    .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly])`
    case exportable

    /// Currently-believed drawers that are user-confirmed.
    ///
    /// Filter chain: `.userConfirmed, .currentlyBelieve`
    case confirmed

    /// Currently-believed drawers that are unconfirmed (the capture inbox).
    ///
    /// Filter chain: `.unconfirmed, .currentlyBelieve`
    case unconfirmed

    // MARK: - Privacy tier

    /// Whether this scope includes Private-tier (`.restricted`) drawers in
    /// bulk export. True only for the explicit `.believedIncludingPrivate`
    /// opt-in (data-movement privacy tiers: Private tier is excluded from bulk
    /// channels by default). Secret tier is excluded regardless of scope.
    public var includesPrivateTier: Bool {
        self == .believedIncludingPrivate
    }

    // MARK: - Filter chain

    /// The `Filter` chain this scope maps to, as documented in each case.
    ///
    /// The chain is passed to `RecallFrame.filterChain` by
    /// `DrawerMapping.export` with `.sensitivityAtMost(.secret)` appended;
    /// the recall evaluator interprets the chain as an implicit AND.
    /// Per-axis defaults (trust, provenance) are supplied by the evaluator
    /// when the chain does not address an axis. Sensitivity is deliberately
    /// unaddressed here. The bulk channel enforces the tier rules after recall, so
    /// per-tier exclusion counts are reported, never silent.
    public var filterChain: [Filter] {
        switch self {
        case .believed, .believedIncludingPrivate:
            // currently-believed ∧ ANY confirmation state ∧ ANY trust.
            // The two scopes differ only in the tier partition
            // (`includesPrivateTier`), not in the chain.
            return [
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                .any([.trustworthy, .requiresConfirmation]),
            ]
        case .exportable:
            // exportability==public ∧ currently-believed ∧ ANY confirmation.
            // Trust from evaluator default.
            return [
                .exportable,
                .currentlyBelieve,
                .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
            ]
        case .confirmed:
            // user-confirmed ∧ currently-believed.
            // Trust from evaluator default.
            return [.userConfirmed, .currentlyBelieve]
        case .unconfirmed:
            // unconfirmed ∧ currently-believed (the capture inbox).
            // Trust from evaluator default.
            return [.unconfirmed, .currentlyBelieve]
        }
    }
}
