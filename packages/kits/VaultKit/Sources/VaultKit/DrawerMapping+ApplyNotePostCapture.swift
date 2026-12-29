import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.applyNotePostCapture, the KG facts and tunnels filed after a batch capture.
extension DrawerMapping {

    /// Apply post-capture work (KG facts + tunnels) for a note whose drawer
    /// was already inserted by `kit.captureBatch`. Called per-note AFTER the
    /// batch transaction commits so `drawer.id` is available.
    func applyNotePostCapture(
        note: NoteIR,
        frame: CaptureFrame,
        drawer: Drawer,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        existingTunnelSignatures: inout Set<[UInt8]>,
        now: Date
    ) async throws -> Int {
        for fact in note.facts {
            _ = try await kit.captureKGFact(
                handle,
                subject: fact.subject, predicate: fact.predicate, object: fact.object,
                sourceDrawerID: drawer.id, now: now)
        }
        for (key, value) in note.scope {
            _ = try await kit.captureKGFact(
                handle,
                subject: "scope:\(key)", predicate: "has_value", object: value,
                sourceDrawerID: drawer.id, now: now)
        }
        for tag in note.tags {
            _ = try await kit.captureKGFact(
                handle,
                subject: "tag:\(tag)", predicate: "tagged", object: drawer.id,
                sourceDrawerID: drawer.id, now: now)
        }
        if note.kind != "note" {
            _ = try await kit.captureKGFact(
                handle,
                subject: "record:kind", predicate: "is", object: note.kind,
                sourceDrawerID: drawer.id, now: now)
        }
        let drawerNodeNames = try await kit.resolveNodeNames(
            handle, parentNodeIds: [drawer.parentNodeId])
        let drawerWing = drawerNodeNames[drawer.parentNodeId]?.wing ?? ""
        let drawerRoom = drawerNodeNames[drawer.parentNodeId]?.room ?? ""
        var tunnelsCreated = 0
        // Each link whose signature is not already present becomes a `.references` tunnel
        // labelled with its raw text. A `distilled_from_sources` key in an old export is ignored.
        for link in note.links {
            let targetRoom = link.target.isEmpty ? "unresolved" : link.target
            let signature = Array(Self.tunnelSignature(
                sourceWing: drawerWing, sourceRoom: drawerRoom,
                targetRoom: targetRoom, label: link.raw, kind: .references).utf8)
            guard !existingTunnelSignatures.contains(signature) else { continue }
            let tunnelFrame = TunnelCaptureFrame(
                sourceWing: drawerWing, sourceRoom: drawerRoom,
                targetWing: drawerWing, targetRoom: targetRoom,
                label: link.raw, addedBy: frame.addedBy,
                sourceDrawerId: drawer.id, targetDrawerId: nil,
                kind: .references, originClass: .imported)
            _ = try await kit.captureTunnel(handle, tunnelFrame, now: now)
            existingTunnelSignatures.insert(signature)
            tunnelsCreated += 1
        }
        return tunnelsCreated
    }
}
