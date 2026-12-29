import Foundation
import SubstrateTypes

// PalacePumpError.swift: the errors `PalacePump` raises that halt a pump run.

/// Errors the pump raises that halt the run.
public enum PalacePumpError: Error, Sendable {
    /// `tools/list` showed the live MemPalace surface no longer matches the
    /// pump's expected manifest. Carries the precise findings so the operator
    /// sees exactly what moved. The pump writes NOTHING when this is raised
    /// (the drift check runs before the first write).
    case driftDetected([PalaceDriftFinding])
    /// The HLC generator stamping the pump's checkpoint jobs had no
    /// representable successor (`HLCError.counterExhausted`). The enqueue
    /// stops at that item: jobs enqueued before it stay in the queue, and
    /// nothing from it onward is enqueued.
    case counterExhausted(HLCError)
}
