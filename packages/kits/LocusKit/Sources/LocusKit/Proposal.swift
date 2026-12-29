import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// A proposed change to the substrate, awaiting confirmation.
///
/// `Proposal` is the row-shaped noun behind the `proposal` lexicon
/// entry (`AriaLexiconLib/Acceptance.swift` — proposal accepts mutate,
/// withdraw, expunge, recall). A proposal records an intended write —
/// "create this tunnel", "mutate this drawer", "promote this
/// association" — that a confirmation step (human, agent, or automated
/// threshold) later accepts or rejects. The propose path is the
/// substrate's only autonomous write surface per cookbook §10.7; this
/// type is the durable record it produces.
///
/// `Estate.propose` (`Estate+propose.swift`) constructs `Proposal` rows and persists them
/// via `DrawerStore.addProposal`. Reads go through `DrawerStore.getProposal`,
/// `proposals(forTargetRowID:)` and `allProposals`. LocusKit has no proposal
/// accept, reject, withdraw or expunge verb.
///
/// `Proposal` mirrors `KGFact` structurally: an identity, three Int64
/// bitmap columns, and content fields, with one addition — a required
/// `latticeAnchor`, which `KGFact` does not carry. Cookbook §2.7 (I-16)
/// requires a lattice anchor on every row; proposals are anchored to their
/// target's anchor.
///
/// Conformance note: `Proposal` is `Equatable, Codable, Sendable` but
/// deliberately **not** `Hashable`, where `KGFact` is. The difference
/// is the embedded `LatticeAnchor`, which is `Equatable, Codable,
/// Sendable` but not `Hashable` (see `LatticeAnchor.swift`). Synthesised
/// `Hashable` would require every stored property to be `Hashable`, so
/// `Proposal` cannot be `Hashable` without a hand-written conformance
/// or widening `LatticeAnchor` — neither warranted here, since nothing
/// keys a `Set`/dictionary on `Proposal`.
///
/// Three Int64 bitmap columns carry the operational axes:
///
/// - `adjectiveBitmap` — the proposal's own lifecycle state, trust,
///   sensitivity, exportability per cookbook §2.3. Shares the encoding
///   with `Drawer`'s adjective bitmap (accessors in `Drawer+AdjectiveAccessors.swift`).
///   The `state` accessor in `Proposal+AdjectiveAccessors.swift` decodes the
///   lifecycle axis a proposal moves through (`pending` → `accepted` /
///   `rejected` / `withdrawn`).
/// - `operationalBitmap` — proposal kind, target object type,
///   confirmation source, generated-by class, and confidence bucket
///   per cookbook §2.4 ("Proposal operational"). See
///   `ProposalOperational.swift` for the computed accessors; the five
///   enums each have their own file (`ProposalKind.swift` and siblings).
/// - `provenanceBitmap` — source type, confirmation, confidence,
///   channel, sensitivity per `the packed provenance layout`.
///
/// All three bitmaps default to `0` so callers constructing a bare
/// proposal get the safe baseline (kind `.newTunnel`, target `.drawer`,
/// confirmation `.human`, generated-by `.dreamingDaemon`, confidence
/// `.null`; state `.active`) without threading every axis through the
/// call site. `Estate.propose` stamps the `pending` lifecycle
/// state before persisting; this value type itself carries `0` as
/// the default.
public struct Proposal: Equatable, Codable, Sendable {

    /// Stable identifier for this proposal. Defaults to a fresh UUID
    /// string when omitted; callers replaying or importing proposals
    /// supply a deterministic id. Row identity is a UUID per cookbook
    /// I-29.
    public let id: String

    /// Identifier of the row this proposal acts on — the
    /// `RowReference` of cookbook §10.7's `propose(target:…)`. Empty
    /// for a brand-new-object proposal (target object type
    /// `.noneBrandNew`), where the proposal creates a row that does
    /// not yet exist; non-empty for proposals that mutate, withdraw,
    /// or promote an existing row.
    public let targetRowID: String

    /// Free-form explanation of why this proposal was generated — the
    /// `justification` of cookbook §10.7. Optional: automated-threshold
    /// proposals may carry none. The substrate enforces no vocabulary.
    public let justification: String?

    /// The adjective set this proposal would apply to its target if
    /// accepted — the `candidate_state` of cookbook §10.7. Encoded in
    /// the same adjective bitmap layout as `Drawer.adjectiveBitmap`
    /// (cookbook §2.3). Defaults to `0` (the target's adjectives
    /// unchanged from the safe baseline). No LocusKit verb reads it; it is
    /// the value an accept would apply.
    public let candidateState: Int64

    /// The proposal's lattice anchor — required on every row per
    /// cookbook §2.7 (I-16). Proposals are anchored to their target's
    /// anchor. `udcCode` must be non-empty at storage; `addProposal`
    /// rejects an empty anchor with `LocusKitError.invalidContent`,
    /// mirroring the capture-path guard in `Estate+capture.swift`.
    public let latticeAnchor: LatticeAnchor

    /// Adjective bitmap encoding the proposal's own lifecycle state,
    /// trust, sensitivity, and exportability per cookbook §2.3. The
    /// `state` accessor decodes the lifecycle axis. Defaults to `0`
    /// (state `.active`); the propose verb stamps `.pending`.
    public let adjectiveBitmap: Int64

    /// Operational bitmap encoding proposal kind, target object type,
    /// confirmation source, generated-by class, and confidence bucket
    /// per cookbook §2.4. See `ProposalOperational.swift`. Defaults to
    /// `0` (kind `.newTunnel`, target `.drawer`, confirmation `.human`,
    /// generated-by `.dreamingDaemon`, confidence `.null`).
    public let operationalBitmap: Int64

    /// Provenance bitmap per `the packed provenance layout`.
    /// Defaults to `0` (all axes unknown / sensitivity normal).
    public let provenanceBitmap: Int64

    /// When this proposal was filed. Stored as TEXT ISO8601 in SQLite
    /// per the MOOTx01 fleet rule.
    public let filedAt: Date

    /// Designated initializer.
    public init(
        id: String = UUID().uuidString,
        targetRowID: String,
        justification: String? = nil,
        candidateState: Int64 = 0,
        latticeAnchor: LatticeAnchor,
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        filedAt: Date
    ) {
        self.id = id
        self.targetRowID = targetRowID
        self.justification = justification
        self.candidateState = candidateState
        self.latticeAnchor = latticeAnchor
        self.adjectiveBitmap = adjectiveBitmap
        self.operationalBitmap = operationalBitmap
        self.provenanceBitmap = provenanceBitmap
        self.filedAt = filedAt
    }
}
