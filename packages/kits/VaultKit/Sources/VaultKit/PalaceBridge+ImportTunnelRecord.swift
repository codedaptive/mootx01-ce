import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge.importTunnelRecord, the signature-deduplicated import of one tunnels.json record.
extension PalaceBridge {

    // MARK: - Tunnel record import

    /// Import one tunnel record from tunnels.json, respecting signature dedup.
    /// - Parameter now: The import operation’s filing instant for the tunnel.
    func importTunnelRecord(
        _ record: MemPalaceChromaAdapter.TunnelRecord,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        existingSignatures: inout Set<[UInt8]>,
        now: Date,
        report: inout ImportReport
    ) async throws {
        let rawLabel = record.label ?? ""
        // Use a meaningful label even for unlabeled tunnels (I-5: non-empty body).
        // The resolved label is computed BEFORE the signature so the signature
        // matches what gets stored — empty raw labels are filled in here, and
        // the stored tunnel uses the same filled-in value.
        let resolvedLabel = rawLabel.isEmpty
            ? "\(record.source.wing)/\(record.source.room) -> \(record.target.wing)/\(record.target.room)"
            : rawLabel

        // Guard 4: tunnel signature dedup — skip already-present tunnels.
        // Signature uses resolvedLabel (the label that was actually stored) so
        // lookups on re-import match what a prior import wrote.
        let sig = Array(DrawerMapping.tunnelSignature(
            sourceWing: record.source.wing,
            sourceRoom: record.source.room,
            targetRoom: record.target.room,
            label: resolvedLabel,
            kind: .references
        ).utf8)
        guard !existingSignatures.contains(sig) else { return }
        existingSignatures.insert(sig)

        let tunnelFrame = TunnelCaptureFrame(
            sourceWing: record.source.wing,
            sourceRoom: record.source.room,
            targetWing: record.target.wing,
            targetRoom: record.target.room,
            label: resolvedLabel,
            addedBy: Self.addedBy,
            kind: .references,
            originClass: .userExplicit
        )
        _ = try await kit.captureTunnel(handle, tunnelFrame, now: now)
        report.tunnelsCreated += 1
    }
}
