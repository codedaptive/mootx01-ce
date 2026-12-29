import LocusKit

extension JsonImportBridge {
    // MARK: Phase 4 — pure frame build (file order)

    /// Build one `CaptureFrame` per record of `records`, in the order given
    /// (FILE ORDER for a whole seed), with explicit
    /// lineage (from the record id) and explicit `eventTime` (validated at
    /// parse). Pure: no estate access, no clock — same input, same frames,
    /// every time, both ports.
    ///
    /// - Parameter defaultWing: fills records that omit `wing`; nil leaves
    ///   the frame wing nil so the estate default wing applies at capture.
    static func buildFrames(records: [JsonSeedRecord], defaultWing: String?) -> [CaptureFrame] {
        records.map { record in
            CaptureFrame(
                content: record.content,
                channel: .importedFile,
                room: record.room,
                // Sentinel UDC anchor exactly as buildChromaFrame does.
                latticeAnchor: LatticeAnchor(udcCode: fallbackUDC),
                addedBy: addedBy,
                embeddingModelID: embeddingModelID,
                sensitivity: record.sensitivity,
                kind: record.kind,
                // Provenance: imported from a file (same stamps as
                // DrawerMapping.makeCaptureFrame's vault import path).
                provenanceChannel: .fileImport,
                sourceType: .imported,
                lineageID: DrawerMapping.lineageID(forStableSourceKey: record.id),
                eventTime: record.eventTime,
                exportability: record.exportability,
                wing: record.wing ?? defaultWing,
                // Schema v1.2: per-record capture timestamp. When non-nil,
                // captureBatch uses this as filedAt and HLC physical time
                // for this specific drawer rather than the caller's batch instant.
                // Nil → caller-supplied now.
                captureDate: record.captureDate
            )
        }
    }
}
