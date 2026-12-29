// CaptureFrame's stored properties and designated init alone pass 150 lines; the type stays whole under the small-files conversion's no-logic-change rule.
import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - CaptureFrame

/// Slots for the `capture` verb. Per spec § 7.1 and § 7.8.3.
///
/// Every slot is named; no raw bitmap value crosses this boundary.
/// The `capture` verb (in Estate+capture.swift) translates these slots
/// into a storage `Drawer` and commits it via `DrawerStore.captureDrawer`.
public struct CaptureFrame: Sendable {
    /// Verbatim content to store (rung 1 — exact bytes preserved).
    public var content: String
    /// How this content was captured. Lives in bits 0–5 of the
    /// resulting drawer's `operationalBitmap`.
    public var channel: CaptureChannel
    /// Adjective sensitivity tier. Defaults to `.normal`.
    public var sensitivity: AdjectiveSensitivity
    /// Content kind. Defaults to `.prose`.
    public var kind: ContentKind
    /// Provenance Channel (cookbook §2.5, provenance bitmap bits 6–11).
    /// The capture-time origin axis — UI vs MCP agent vs file import vs
    /// federation inbound, etc. Distinct from the operational `CaptureChannel`
    /// above; defaults to `.uiTyped` (raw 0), so a caller that omits it writes
    /// a zero-provenance drawer.
    public var provenanceChannel: Channel
    /// Provenance SourceType (cookbook §2.5, provenance bitmap bits 0–5).
    /// Who/what produced this content — user, agent, system,
    /// derivedAggregate, importedExternal, federationReplica, ambient.
    /// Defaults to `.user` (raw 0).
    public var sourceType: SourceType
    /// Provenance Sensitivity (cookbook §2.5, provenance bitmap bits
    /// 30–35). The estate-level access posture at capture time, distinct
    /// from the access-control `sensitivity` adjective above (which is
    /// mutable post-capture). Defaults to `.normal` (raw 0).
    public var provenanceSensitivity: Sensitivity
    /// Provenance Confirmation (cookbook §2.5, provenance bitmap bits
    /// 18–23). Review status at capture time — a daemon or agent that
    /// captures already-confirmed content (e.g. `.userConfirmed`,
    /// `.automatedConfirmed`) records it here rather than relying on a
    /// later `confirm` mutation. Defaults to `.unconfirmed` (raw 0), so a
    /// caller that omits it writes a zero-confirmation drawer.
    public var confirmation: Confirmation
    /// Provenance Confidence (cookbook §2.5, provenance bitmap bits
    /// 24–29). System posterior at capture time — a daemon capturing
    /// with a known confidence band (e.g. `.high`, `.verified`) records
    /// it at birth rather than leaving the field at `.null` for a later
    /// enrichment pass. Defaults to `.null` (raw 0), so a caller that omits
    /// it writes a null confidence.
    public var confidence: Confidence
    /// Lineage identifier shared with prior versions of this content.
    /// Without `priorID`, capture selects a live predecessor (state < 3:
    /// active, pending or contested) of this lineage. Active and contested
    /// supersede; pending refuses without writing a source mutation. Accepted
    /// is skipped. With `priorID`, an explicit lineage must match that
    /// predecessor's lineage; nil inherits it. Without either slot, the verb
    /// stamps a fresh `UUID()` (spec § 5.10).
    public var lineageID: LineageID?
    /// Exact predecessor for an atomic supersession capture, overriding the
    /// implicit lineage lookup. Active, contested and accepted may supersede;
    /// all other states refuse through the state gate. A missing predecessor
    /// throws `drawerNotFound`; an explicit lineage mismatch throws
    /// `invalidContent`. Defaults to nil (implicit lineage selection).
    public var priorID: String?
    /// Room within the estate the drawer is filed under.
    public var room: RoomID
    /// Lattice anchor — `udcCode` required per invariant I-5.
    public var latticeAnchor: LatticeAnchor
    /// Actor identifier written into the drawer's `addedBy` field
    /// and into any `AuditEvent` rows this capture produces in `audit_log`.
    public var addedBy: String
    /// Embedding model ID for the modelID-tagging contract (I-4).
    /// Required even before vectors are generated so a future
    /// model bump cannot accidentally compare across versions.
    public var embeddingModelID: String
    /// Optional event time for historical ingestion. When nil, the `capture`
    /// verb uses the capture instant — the streaming-capture semantic where
    /// event time and ingest time coincide. Bulk importers supply the original
    /// authorship date.
    public var eventTime: Date?
    /// Feature flags to set on the resulting drawer at capture time.
    /// Encodes directly into bits 12–23 of the drawer's
    /// `operationalBitmap` (cookbook §2.4 feature_flags field) and the
    /// vault-class bit 30. Because `DrawerFeatureFlags` rawValues are
    /// pre-shifted (e.g. `hasLinks` is `1 << 15`), the merge is a direct
    /// bitwise OR masked to `DrawerFeatureFlags.captureMask` (0xFFF000 plus
    /// `isVaultClass`); any other bit a caller sets is dropped. Defaults to
    /// `[]` (no flags set), so a caller that omits it sets no feature-flag bits.
    public var featureFlags: DrawerFeatureFlags
    /// Exportability of the resulting drawer at capture time.
    /// Encodes into bits 12–17 of the drawer's `adjectiveBitmap`
    /// (cookbook §2.3, 6-bit scale-gapped field; raw 0 = private_,
    /// raw 32 = public_). Defaults to `.private_` (non-exportable), so a
    /// caller that omits it writes a private drawer: the privacy-preserving
    /// default. Supply `.public_` to birth a drawer that is immediately
    /// visible to `filter:exportable` recall.
    public var exportability: AdjectiveExportability
    /// Wing to file the drawer into. When `nil` the capture
    /// verb uses `defaultWing()` — "Agentic Memory". Supply a
    /// non-nil value to route a drawer into a specific wing at capture
    /// time (e.g. "User Canon", "Personal") without a post-capture
    /// reanchor step.
    public var wing: String?
    /// One-sentence AI-facing subject for the progressive-recall dense
    /// row (SPEC § 14). Optional at the frame level: intake/import paths
    /// deliberately leave it nil so the row is born as subject debt
    /// (B-21); the ARIA `moot_file_memory` boundary REQUIRES it. When
    /// present, the capture verb writes the trio at insert with pipeline
    /// version `ai-v1` and `subject_at = filedAt`, enforcing the 120-char
    /// contract (B-18) before the row exists.
    public var subject: String?
    /// Per-record capture timestamp (import seam). `captureBatch` uses
    /// `captureDate ?? now` for `filedAt`, the `eventTime` fallback,
    /// `subjectAt` when a subject is present, audit HLC seeds and gate-count
    /// timestamps, enabling records to simulate distinct filing instants.
    /// HLC physical time never rewinds. Nodes, coverage, capture events and
    /// observer writes keep the batch `now`; single `capture` ignores this field.
    public var captureDate: Date?

    public init(
        content: String,
        channel: CaptureChannel,
        room: RoomID,
        latticeAnchor: LatticeAnchor,
        addedBy: String,
        embeddingModelID: String,
        sensitivity: AdjectiveSensitivity = .normal,
        kind: ContentKind = .prose,
        provenanceChannel: Channel = .uiTyped,
        sourceType: SourceType = .user,
        provenanceSensitivity: Sensitivity = .normal,
        confirmation: Confirmation = .unconfirmed,
        confidence: Confidence = .null,
        lineageID: LineageID? = nil,
        eventTime: Date? = nil,
        featureFlags: DrawerFeatureFlags = [],
        exportability: AdjectiveExportability = .private_,
        wing: String? = nil,
        subject: String? = nil,
        captureDate: Date? = nil,
        priorID: String? = nil
    ) {
        self.content = content
        self.channel = channel
        self.room = room
        self.latticeAnchor = latticeAnchor
        self.addedBy = addedBy
        self.embeddingModelID = embeddingModelID
        self.sensitivity = sensitivity
        self.kind = kind
        self.provenanceChannel = provenanceChannel
        self.sourceType = sourceType
        self.provenanceSensitivity = provenanceSensitivity
        self.confirmation = confirmation
        self.confidence = confidence
        self.lineageID = lineageID
        self.priorID = priorID
        self.eventTime = eventTime
        self.featureFlags = featureFlags
        self.exportability = exportability
        self.wing = wing
        self.subject = subject
        self.captureDate = captureDate
    }
}
