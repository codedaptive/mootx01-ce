import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Adjective bitmap value types per the engineering cookbook
/// `docs/engineering/GENIUSLOCUS_ENGINEERING_COOKBOOK.md`
/// §2.3 (layout) and §2.8 (verification table).
///
/// Each field is 6 bits wide, per cookbook §2.3 and I-15. Raw values use
/// the scale-gapped layout that makes the cluster predicate a single
/// shift-mask: `cluster(state) = (state >> 4) & 0x3`.
///
/// ```
/// bits 0–5   State            (gradient, 10 cases per §2.3 / §2.8)
/// bits 6–11  Sensitivity      (scale-gapped, raw 0/16/32/48)
/// bits 12–17 Exportability    (scale-gapped, raw 0/32)
/// bits 18–23 Trust            (gradient, 7 cases at raw 0…6)
/// bit  24    State-extension flag (cookbook §2.9 issue C2)
/// bit  25    Lineage-clustering flag
/// bit  26    Dreaming-recalc-required flag (obligation)
/// bit  27    Sealed flag (custody trust hint; 1 = sealed)
/// bits 28–63 reserved
/// ```
///
/// `Trust` (`Trust.swift`), `AdjectiveSensitivity`
/// (`AdjectiveSensitivity.swift`) and `AdjectiveExportability`
/// (`AdjectiveExportability.swift`) are the single source of truth for the three adjective
/// level axes (trust, sensitivity, exportability) across all kits —
/// NeuronKit, GeniusLocusKit, and every other LocusKit consumer reads
/// these enums rather than declaring its own. Layers *below* LocusKit
/// (SubstrateLib, SubstrateTypes, PersistenceKit) cannot import these
/// enums — the dependency graph points the other way — so they carry
/// the raw-integer encoding as the cross-layer contract: the numeric
/// encoding is the contract; the enum names are documentation (the
/// same stance `ForbiddenCombinationValidator.swift` documents about
/// itself). Any new representation of these axes must either import
/// these enums or carry a one-line citation back to their files.
///
/// Each named-enum accessor (`Drawer+AdjectiveAccessors.swift`) decodes one
/// axis from a single Int64 column.
/// An unrecognised raw value (which can happen when a future-version row
/// encodes a case that does not exist in this build) falls back to a
/// declared case chosen fail-closed for its axis: state to `.rejected`
/// (cluster C, outside the currently-believed set), sensitivity to
/// `.secret`, trust to `.ambient`. Exportability keeps `.private_`, which
/// is non-exportable. The rule for each axis is stated on its accessor.

// ──────────────────────────────────────────────────────────────────────
// Quis custodiet ipsos custodes? Who watches the watchmen's bitmaps?
// The SwiftSyntax Guardian does — maintainer tooling.
//
// The four enums (`State` below; `Trust`, `AdjectiveSensitivity` and
// `AdjectiveExportability` in their own files) are the canonical source
// of truth for the adjective-level axes. SubstrateLib carries duplicate raw-integer
// encodings of the legal value sets (it cannot import LocusKit: the
// dependency graph points the other way). Touch one side and the
// Guardian warns at your desk, before it ships.
//
// Ten pairs total: seven set-equality pairs (legalValues ↔ allCases)
// and three singleton-raw pairs (single comparison literal ↔ single
// case rawValue). The singleton-raw pairs cover the I-22/S-1 threshold
// constants at RowStateAutomaton.swift.
//
// Test backstop: GuardianPairParityTests (CI-level pin for all ten).
// ──────────────────────────────────────────────────────────────────────

// @guardian-pair: state-basis State.allCases <-> AuditGate.basis[state].legalValues (raw set equality)
// @guardian-pair: drawerstore-mutate-state State.allCases <-> DrawerStore.mutateState.stateSlot.legalValues (raw set equality)
// @guardian-pair: drawerstore-expunge-state State.allCases <-> DrawerStore.expungeGated.stateSlot.legalValues (raw set equality)
// @guardian-pair: drawerstore-withdraw-kgfact State.allCases <-> DrawerStore.withdrawKGFact.stateSlot.legalValues (raw set equality)
/// State axis — where the row sits in the AI's epistemic timeline.
/// Lives in bits 0–5 of `Drawer.adjectiveBitmap` (6 bits, 64 values;
/// 10 used at scale-gapped raws, 54 reserved). Per cookbook §2.3 /
/// §2.8.
///
/// The 10 cases partition into three mathematical clusters per
/// cookbook §2.3, with boundaries at raws 0 / 16 / 32 so the cluster
/// predicate is a single shift-mask `(state >> 4) & 0x3`:
///
///   Cluster A (active / becoming):       active, pending, contested, accepted
///   Cluster B (superseded / historical): superseded, decayed, withdrawn, expired
///   Cluster C (terminal):                rejected, tombstoned
///
/// The cluster boundaries are exposed as the `isCurrentlyBelieved`,
/// `isKnewPast`, and `isTerminal` predicates on `Drawer`. `accepted` is in
/// cluster A (`isCurrentlyBelieved`), not terminal. Cookbook semantics:
/// accepted is audit-grade becoming-true belief. It is not an endpoint: it
/// can still be contested, superseded, withdrawn or decayed (cookbook §9.3),
/// never tombstoned directly (S-3) or rejected.
public enum State: Int, Sendable, Codable {
    // Cluster A — active / becoming.
    case active = 0
    case pending = 1
    case contested = 2
    case accepted = 3
    // Cluster B — superseded / historical (boundary at 16).
    case superseded = 16
    case decayed = 17
    case withdrawn = 18
    case expired = 19
    // Cluster C — terminal (boundary at 32).
    case rejected = 32
    // Only the expunge writes tombstoned. The inbound sync seam reads a drawer
    // row sent in this state as a peer's erase and refuses it for a drawer
    // that was ever accepted (LOCUSKIT_SPEC § S-3), so a new writer of this
    // state is guarded there too.
    case tombstoned = 33

    /// `true` if this state is in Cluster A (currently believed) per
    /// cookbook §2.3: active, pending, contested, accepted. Used by
    /// Bundle A materialization (§11.5 active centroid) and by recall
    /// paths that want the "currently believed" set. Implemented as an
    /// explicit case list, not the shift-mask `(rawValue >> 4) & 0x3` on
    /// the top two bits of the state field, so a reader can check it
    /// against the case list directly.
    public var isClusterA: Bool {
        switch self {
        case .active, .pending, .contested, .accepted: return true
        default: return false
        }
    }
}
