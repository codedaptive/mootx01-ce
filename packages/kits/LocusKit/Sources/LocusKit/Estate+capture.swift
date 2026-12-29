// One function of 161 lines (`capture`, 193 with its doc comment): it stays
// whole under the small-files conversion's no-logic-change rule.
import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Estate verbs — `capture`, `recall`, `mutate`, `withdraw`,
/// `expunge`, `reanchor`, `learn`, `propose`, `associate`.
/// Per spec § 7.8.1.
///
/// All nine verbs are implemented. `recall`
/// returns a paged `RecallStream` over non-tombstoned drawers with
/// `frame.limit` driving page size and `frame.hydrationLevel`
/// controlling content stripping (spec § 7.8.4 / § 7.3 / § 7.4);
/// `filterChain`, `ordering`, and `asOf` are applied by
/// `BitmapEvaluator.evaluate` per spec § 7.9 (default insertion,
/// bitmap-tier predicates, structured-tier filters, content-tier
/// filters, ordering, historical reconstruction).
/// `expunge` is implemented (cookbook §10.5, via
/// `DrawerStore.expungeGated`). `mutate` and `reanchor` are live
/// mutation verbs; `learn` derives a `LearnedReference` from a
/// `SourceCatalogEntry` (spec § 7.8.1).
///
/// Declared as `extension Estate` blocks in the `Estate+*.swift` files, one
/// file per verb or helper group, rather than inline in `Estate.swift`. The
/// extensions reach `Estate.store` (declared `internal` in Estate.swift for
/// these call sites).
///
/// The extension supplies `public` as the default access for its members.
/// Repeating `public` on a member is redundant and triggers a Swift 6 warning.
public extension Estate {

    // MARK: - capture

    /// File a new drawer into the estate.
    ///
    /// Translates `CaptureFrame` slots into a storage `Drawer` and writes it
    /// through the covered capture chokepoint. Implicit lineage selection
    /// matches a live predecessor (state < 3: active, pending or contested):
    /// active and contested supersede, pending refuses with nothing written,
    /// and accepted is skipped. `frame.priorID` instead names the exact
    /// predecessor, admitting active, contested or accepted. The successor
    /// inherits its lineage; a different explicit `frame.lineageID` refuses.
    /// Successor, genesis audit, `supersedes` tunnel, predecessor flip and sealed
    /// flip audit share ONE source transaction (spec § 6.2 / § 6.3). Without
    /// either lineage or predecessor, a fresh `UUID()` is stamped (§ 5.10).
    /// On-demand wing/room creation precedes that transaction; coverage follows
    /// its commit.
    ///
    /// Per LOCUSKIT_SPEC § B-1, the caller supplies `now` for node creation, drawer
    /// clocks, audit seeding, coverage and telemetry. An explicit event time
    /// remains the authorship clock.
    ///
    /// - Parameter frame: capture slots. `frame.content`, `frame.room`,
    ///   `frame.latticeAnchor.udcCode`, `frame.addedBy`, and
    ///   `frame.embeddingModelID` must all be non-empty; throws
    ///   `LocusKitError.invalidContent` if any are empty. The UDC
    ///   requirement is invariant I-5.
    /// - Parameter now: Required capture instant for drawer and node stamps,
    ///   coverage, telemetry and observer writes. Seeds audit HLC ticks without
    ///   rewinding an already advanced HLC; an explicit `eventTime` is kept.
    /// - Returns: the stored `Drawer` with its generated id and all
    ///   bitmap fields populated, including any inherited lineage.
    /// - Throws: `LocusKitError.drawerNotFound` for a missing named predecessor;
    ///   `invalidContent` for a lineage mismatch or state-gate refusal. Original
    ///   gate/storage errors propagate without a generic wrapper.
    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer {
        guard !frame.content.isEmpty else {
            throw LocusKitError.invalidContent("content must not be empty")
        }
        guard !frame.room.isEmpty else {
            throw LocusKitError.invalidContent("room must not be empty")
        }
        guard !frame.latticeAnchor.udcCode.isEmpty else {
            throw LocusKitError.invalidContent(
                "latticeAnchor.udcCode must not be empty (spec I-5)"
            )
        }
        guard !frame.addedBy.isEmpty else {
            throw LocusKitError.invalidContent("addedBy must not be empty")
        }
        guard !frame.embeddingModelID.isEmpty else {
            throw LocusKitError.invalidContent("embeddingModelID must not be empty")
        }
        // Subject length contract (SPEC B-18) checked at the frame boundary
        // so the error surfaces before any row exists. Empty-string subjects
        // are rejected the same way — a caller that has no subject passes nil
        // (subject debt, B-21), never "".
        if let subject = frame.subject {
            guard !subject.isEmpty, subject.count <= DrawerStore.subjectLengthContract else {
                throw LocusKitError.invalidContent(
                    "subject must be 1–\(DrawerStore.subjectLengthContract) characters "
                    + "(got \(subject.count)); omit it entirely to file as subject debt"
                )
            }
        }

        // Operational bitmap assembly:
        //   bits 0–5   capture_channel (contiguous raw 0…5)
        //   bits 6–11  content_kind    (contiguous raw 0…7)
        //   bits 12–23 feature_flags   (OptionSet bitset, cookbook §2.4)
        // Per DrawerOperational.swift / spec § 5.6.
        // Composed via BitField.writeField rather than open-coded shift placement.
        //
        // DrawerFeatureFlags rawValues are pre-shifted (e.g. `hasLinks` is
        // `1 << 15`), so merging them is a direct bitwise OR masked to
        // `DrawerFeatureFlags.captureMask`: the 12-bit feature region 0xFFF000
        // plus the vault-class bit 30. The derived bits 26-29 never come from
        // a frame.
        let opBitmap = BitField.writeField(
            Int64(frame.kind.rawValue),
            into: BitField.writeField(Int64(frame.channel.rawValue),
                                      into: 0, shift: 0, width: 6),
            shift: 6, width: 6
        ) | (frame.featureFlags.rawValue & DrawerFeatureFlags.captureMask)

        // Adjective bitmap assembly:
        //   bits 0–5   state             (default 0 = .active)
        //   bits 6–11  adjective_sensitivity (scale-gapped raw 0/16/32/48)
        //   bits 12–17 exportability     (scale-gapped raw 0 = .private_, 32 = .public_)
        //   bits 18–23 trust             (default 0 = .verbatim)
        // Both sensitivity and exportability use scale-gapped raw values; each
        // is written into its 6-bit window via BitField.writeField, which masks
        // the value to the window width before placing it. Per Adjectives.swift /
        // cookbook §2.3.
        let adjBitmap = BitField.writeField(
            Int64(frame.exportability.rawValue),
            into: BitField.writeField(
                Int64(frame.sensitivity.rawValue),
                into: 0, shift: 6, width: 6),
            shift: 12, width: 6)

        // Provenance bitmap assembly (cookbook §2.5 layout):
        //   bits 0–5   sourceType            (SourceType raw)
        //   bits 6–11  channel               (provenance Channel raw)
        //   bits 18–23 confirmation          (Confirmation raw)
        //   bits 24–29 confidence            (Confidence raw, scale-gapped)
        //   bits 30–35 sensitivity           (provenance Sensitivity raw)
        // confirmation and confidence default to raw 0 (.unconfirmed / .null),
        // so a caller that omits them produces the same bytes as before these
        // slots existed; a daemon capturing with known review status or a known
        // confidence band records it at birth. The remaining provenance slots
        // (captureChannel mirror, enrichmentStatus) are populated by downstream
        // daemons or held at zero by default.
        let provenanceBitmap = BitField.writeField(
            Int64(frame.provenanceSensitivity.rawValue),
            into: BitField.writeField(
                Int64(frame.confidence.rawValue),
                into: BitField.writeField(
                    Int64(frame.confirmation.rawValue),
                    into: BitField.writeField(
                        Int64(frame.provenanceChannel.rawValue),
                        into: BitField.writeField(
                            Int64(frame.sourceType.rawValue),
                            into: 0, shift: 0, width: 6),
                        shift: 6, width: 6),
                    shift: 18, width: 6),
                shift: 24, width: 6),
            shift: 30, width: 6
        )

        // resolve wing/room display names to node IDs via
        // NodeStore's create-on-demand resolution. The root must exist
        // (seeded at provision time); wing and room nodes are created
        // if absent, returned if already present.
        let wingName = frame.wing ?? defaultWing()
        let roomName = frame.room
        guard let root = try await nodeStore.rootNode() else {
            throw LocusKitError.databaseUnavailable(
                "capture: estate root node not found — estate not provisioned")
        }
        let wingNode = try await nodeStore.createNode(
            displayName: wingName, parentId: root.id, now: now)
        let roomNode = try await nodeStore.createNode(
            displayName: roomName, parentId: wingNode.id, now: now)
        // Chest placement (ADR-026, spec § 12): the room itself until it has
        // been re-binned, then the chest the content key selects.
        let parentNodeId = try await nodeStore.placementParent(
            roomId: roomNode.id, content: frame.content,
            hidden: Self.isHiddenForPlacement(frame.sensitivity))

        let preparedDrawer = Drawer(
            id: DrawerIDMint.mintDrawerID(),
            content: frame.content,
            parentNodeId: parentNodeId.uuidString,
            addedBy: frame.addedBy,
            filedAt: now,
            // Two-clock ingest (ING-01): a caller doing bulk historical
            // ingestion supplies frame.eventTime (the original authorship
            // date); streaming capture leaves it nil, so event time and
            // ingest time coincide at `now`.
            eventTime: frame.eventTime ?? now,
            embeddingModelID: frame.embeddingModelID,
            provenance: provenanceBitmap,
            adjectiveBitmap: adjBitmap,
            // New captures start with bit 27 clear: the span-encode duty picks
            // them up through spanIndexDebtBatch.
            operationalBitmap: opBitmap,
            lineageID: frame.lineageID ?? UUID(),
            udcCode: frame.latticeAnchor.udcCode,
            udcFacets: frame.latticeAnchor.udcFacets,
            wikidataQID: frame.latticeAnchor.wikidataQID,
            wikidataQidsSecondary: frame.latticeAnchor.wikidataQidsSecondary,
            // Subject trio at birth (SPEC § 14). The producer at the capture
            // boundary is the calling AI, so the pipeline version is ai-v1;
            // a nil frame subject leaves the whole trio NULL (debt, B-21).
            subject: frame.subject,
            subjectPipelineVersion: frame.subject == nil ? nil : DrawerStore.subjectPipelineAIV1,
            subjectAt: frame.subject == nil ? nil : now
        )
        // Retain named-predecessor metadata until the source transaction can
        // resolve the inherited lineage. Coverage follows the source commit
        // through the same chokepoint as ordinary covered adds (§ 11.5).
        let drawer = try await captureDrawerCovered(
            DrawerStore.CaptureInput(drawer: preparedDrawer, priorID: frame.priorID,
                                     lineageID: frame.lineageID), now: now)
        // Notify the topology worker that a drawer was captured in this estate.
        // NounType.drawer.rawValue = 0 (wire-stable per SubstrateTypes/NounType.swift).
        Intellectus.report(.event(
            kind: .capture,
            nounType: Int(NounType.drawer.rawValue),
            rowID: drawer.id,
            estate: estateUUID.uuidString,
            ts: now.timeIntervalSince1970
        ))
        return drawer
    }
}
