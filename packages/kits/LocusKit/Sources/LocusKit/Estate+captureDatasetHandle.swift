// Over 150 lines: one function (`captureDatasetHandle`) with its doc comment (lines 12-160); it stays whole, with no logic edit.

import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

public extension Estate {

    // MARK: captureDatasetHandle

    /// Create a dataset handle drawer — the only authorised path for
    /// `contentKind == .dataset` drawers.
    ///
    /// ## Why a dedicated creation seam
    ///
    /// The FDC classifier (`moot_n_fdc` / `runReclassifyFDC`) is explicitly
    /// barred from emitting `contentKind .dataset` and skips dataset-kind
    /// drawers during reclassification. The ordinary `capture(_:CaptureFrame)`
    /// verb cannot set `contentKind` to `.dataset`: `CaptureFrame` has no
    /// `contentKind` parameter. This seam assembles the correct operational
    /// bitmap and structures the `DatasetHandleContent` JSON payload.
    ///
    /// ## Sensitivity floor invariant
    ///
    /// Rows appended to the backing dataset table are expected to carry
    /// sensitivity at or below the handle's `sensitivity` tier. This is
    /// an operator convention; this seam does not check row sensitivity.
    ///
    /// ## Parameters
    ///
    /// - datasetId: UUID of the already-created dataset in `DatasetStore`.
    ///   The handle does NOT create the table; it records a reference to
    ///   an existing one. Callers create the dataset via
    ///   `DatasetStore.createDataset` first, then file the handle here.
    /// - columns: Column schema summary at creation time. Informational.
    /// - rowCount: Row count at creation time. May drift after appends.
    /// - sourceDescription: Human-readable provenance (CSV name, endpoint, etc.).
    /// - wing: Wing name. Nil resolves to the estate default wing.
    /// - room: Room name. Must be non-empty.
    /// - addedBy: Actor identifier. Must be non-empty.
    /// - sensitivity: Adjective sensitivity tier for the handle and its rows.
    /// - latticeAnchor: UDC classification anchor. `udcCode` must be
    ///   non-empty (invariant I-5).
    /// - now: The instant the verb stamps as `filedAt`, `eventTime` and on the
    ///   wing and room nodes it creates.
    ///
    /// - Returns: The stored `Drawer` with generated id and all bitmap
    ///   fields populated.
    func captureDatasetHandle(
        datasetId: UUID,
        columns: [DatasetColumnSummary],
        rowCount: Int,
        sourceDescription: String,
        wing: String? = nil,
        room: String,
        addedBy: String,
        sensitivity: AdjectiveSensitivity = .normal,
        latticeAnchor: LatticeAnchor,
        now: Date
    ) async throws -> Drawer {
        guard !room.isEmpty else {
            throw LocusKitError.invalidContent(
                "captureDatasetHandle: room must not be empty"
            )
        }
        guard !addedBy.isEmpty else {
            throw LocusKitError.invalidContent(
                "captureDatasetHandle: addedBy must not be empty"
            )
        }
        guard !latticeAnchor.udcCode.isEmpty else {
            throw LocusKitError.invalidContent(
                "captureDatasetHandle: latticeAnchor.udcCode must not be empty (spec I-5)"
            )
        }

        // Encode the handle payload as JSON for Drawer.content.
        // Keys are camelCase (the Swift Codable default).
        let handleContent = DatasetHandleContent(
            datasetId: datasetId,
            columns: columns,
            rowCount: rowCount,
            sourceDescription: sourceDescription
        )
        let contentJSON = try handleContent.encode()

        // Operational bitmap assembly (cookbook §2.4):
        //   bits 0–5   capture_channel — .typed (raw 0, default)
        //   bits 6–11  content_kind    — .dataset (raw 7)
        //   bits 12–23 feature_flags   — none for dataset handles
        let opBitmap = BitField.writeField(
            Int64(ContentKind.dataset.rawValue),
            into: BitField.writeField(
                Int64(CaptureChannel.typed.rawValue),
                into: 0, shift: 0, width: 6
            ),
            shift: 6, width: 6
        )

        // Adjective bitmap assembly (cookbook §2.3):
        //   bits 0–5   state            — .active (raw 0, default)
        //   bits 6–11  sensitivity      — caller-supplied, scale-gapped raw
        //   bits 12–17 exportability    — .private_ (raw 0, default)
        //   bits 18–23 trust            — .verbatim (raw 0, default)
        let adjBitmap = BitField.writeField(
            Int64(sensitivity.rawValue),
            into: 0, shift: 6, width: 6
        )

        // Provenance bitmap assembly (cookbook §2.5):
        //   bits 0–5   source_type — .user (raw 0, operator/agent actor)
        //   all other fields default to 0
        let provenanceBitmap = BitField.writeField(
            Int64(SourceType.user.rawValue),
            into: 0, shift: 0, width: 6
        )

        // Use the caller-supplied wing or the estate default.
        // `defaultWingName` is a module-level public constant (defaultWingName.swift);
        // `defaultWing()` in Estate+Internals.swift returns the same value.
        let wingName = wing ?? defaultWingName
        guard let root = try await nodeStore.rootNode() else {
            throw LocusKitError.databaseUnavailable(
                "captureDatasetHandle: estate root node not found — estate not provisioned"
            )
        }
        let wingNode = try await nodeStore.createNode(
            displayName: wingName, parentId: root.id, now: now)
        let roomNode = try await nodeStore.createNode(
            displayName: room, parentId: wingNode.id, now: now)
        // Chest placement (ADR-026, spec § 12): a dataset handle is a drawer
        // like any other and is placed by its content key.
        let parentNodeId = try await nodeStore.placementParent(
            roomId: roomNode.id, content: contentJSON, hidden: false)

        let drawer = Drawer(
            id: DrawerIDMint.mintDrawerID(),
            content: contentJSON,
            parentNodeId: parentNodeId.uuidString,
            addedBy: addedBy,
            filedAt: now,
            eventTime: now,
            // Dataset handles carry no vector embedding. The sentinel
            // satisfies DrawerStore's non-empty validation; the SynapseKit
            // encode pipeline skips drawers whose model ID is unregistered.
            embeddingModelID: datasetHandleEmbeddingModelID,
            provenance: provenanceBitmap,
            adjectiveBitmap: adjBitmap,
            operationalBitmap: opBitmap,
            lineageID: UUID(),
            udcCode: latticeAnchor.udcCode,
            udcFacets: latticeAnchor.udcFacets,
            wikidataQID: latticeAnchor.wikidataQID,
            wikidataQidsSecondary: latticeAnchor.wikidataQidsSecondary
        )
        try await addDrawerCovered(drawer, now: now)
        return drawer
    }
}
