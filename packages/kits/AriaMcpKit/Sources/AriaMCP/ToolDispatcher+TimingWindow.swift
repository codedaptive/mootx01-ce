import GeniusLocusKit

// Timing derivation: scoped imports, because a blanket `import SubstrateTypes`
// collides with LocusKit on `LatticeAnchor`; the tool needs only the pure
// engine and its input tuple, plus the HLC cursor type for audit paging.
import struct SubstrateTypes.HLC
import struct NeuronKit.TimingAuditEvent
import func NeuronKit.deriveTimings

extension ToolDispatcher {
    /// Shared bounded audit reader retained for the timing-window conformance
    /// test; it is a lower utility.
    func collectTimingWindow(
        handle: EstateHandle,
        sinceMs: Int64,
        maxEvents: Int
    ) async throws -> (events: [NeuronKit.TimingAuditEvent], truncated: Bool) {
        var events: [NeuronKit.TimingAuditEvent] = []
        var truncated = false
        var cursor: HLC? = sinceMs > 0
            ? HLC(physicalTime: sinceMs, logicalCount: 0, nodeID: 0)
            : nil
        let pageSize = 4096
        while true {
            let remaining = maxEvents - events.count
            guard remaining > 0 else {
                truncated = true
                break
            }
            let page = try await kit.auditEvents(handle, after: cursor, limit: pageSize)
            let keep = page.prefix(remaining)
            events.append(contentsOf: keep.map {
                NeuronKit.TimingAuditEvent(
                    verb: $0.verb,
                    physicalTimeMs: $0.hlc.physicalTime,
                    rowID: $0.rowId,
                    reason: $0.reason)
            })
            if page.count > remaining {
                truncated = true
                break
            }
            guard page.count == pageSize, let last = page.last else { break }
            cursor = last.hlc
        }
        return (events, truncated)
    }
}
