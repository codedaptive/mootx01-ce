// The GeniusLocusKit memory backend's get (`moot_memory_get`).

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

extension AriaV2GeniusLocusMemoryBackend {
    public func get(_ request: AriaV2MemoryGetRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2MemoryRecord] {
        try validateEstate(request.estateID, context: context)
        // Swift-authored drawers use UUID.uuidString while Rust-authored
        // portable estates use canonical lowercase. Public v2 references are
        // lowercase, so look up every storage spelling (LocusID.spellings)
        // without changing the typed UUID identity or exposing which spelling
        // exists.
        let ids = request.memoryIDs.flatMap { LocusID.spellings($0) }
        var filters: [Filter] = [.sensitivityAtMost(context.maximumSensitivity)]
        if context.exportableOnly { filters.append(.exportable) }
        let frame = RecallFrame(filterChain: filters, hydrationLevel: .full)
        let loaded = try await kit.getDrawers(in: handle, ids: ids, matchingFrame: frame, hydrationLevel: .full)
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now())
        var records: [AriaV2MemoryRecord] = []
        for drawer in await servedInRequestOrder(
            loaded.admissible, requested: request.memoryIDs, gate: &gate, writer: writer) {
            let authorized = [.normal, .elevated].contains(Sensitivity.failClosed(provenance: drawer.provenance))
            // Tunnel rows are only included for depth:full. depth:subject and
            // depth:distilled carry no tunnels.
            let tunnels: [AriaV2TunnelRow]
            if request.depth == .full {
                tunnels = try await loadTunnels(
                    for: drawer, ceiling: context.maximumSensitivity, gate: &gate, writer: writer)
            } else {
                tunnels = []
            }
            records.append(try await record(for: drawer, authorized: authorized, tunnels: tunnels))
        }
        return records
    }
}
