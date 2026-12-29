// HLCGenerator.swift

import Foundation

/// Per-replica HLC generator. A value type with no internal
/// synchronization: the holder must serialize calls to `send` and
/// `receive`, for example by placing the generator behind an actor or a
/// lock. SPEC I-28 requires one generator per HLC-ordered sequence:
/// two generators stamping the same sequence would not see each other's
/// state and could emit equal or out-of-order stamps.
///
/// Three operations follow the HLC paper (Kulkarni et al., 2014):
///
///   send(now):              "I'm emitting an event at wall time `now`."
///   receive(remote, now):   "I'm consuming an event; advance local."
///   currentTime():          read-only snapshot.
public struct HLCGenerator: Sendable {
    /// Replica identifier stamped on every emitted timestamp.
    public let nodeID: Int32
    private var lastPhysical: Int64
    private var lastLogical: Int32

    /// Creates a generator. Both state fields default to zero.
    public init(nodeID: Int32, lastPhysical: Int64 = 0,
                lastLogical: Int32 = 0) {
        self.nodeID = nodeID
        self.lastPhysical = lastPhysical
        self.lastLogical = lastLogical
    }

    /// Generate a timestamp for a locally-originated event. `now`
    /// is the current wall-clock time in milliseconds.
    ///
    /// The result is strictly greater than every stamp this generator has
    /// emitted. When the counter is exhausted within a millisecond the
    /// stamp carries into the next one, so the physical part may run ahead
    /// of the wall clock.
    ///
    /// Throws `HLCError.counterExhausted` only when the generator's last
    /// stamp has no representable successor (physical Int64.max, counter
    /// Int32.max). On a throw no stamp is emitted and the generator state
    /// is unchanged.
    public mutating func send(now: Int64) throws -> HLC {
        let next: HLC
        if now > lastPhysical {
            // Wall clock moved forward: restart the counter at 0.
            next = HLC(physicalTime: now, logicalCount: 0, nodeID: nodeID)
        } else {
            // Physical clock didn't advance: take the successor stamp,
            // which carries into the next millisecond at counter max.
            next = try HLC(physicalTime: lastPhysical,
                           logicalCount: lastLogical,
                           nodeID: nodeID).advanced()
        }
        // State is assigned only after the successor was computed, so a
        // refusal above leaves it untouched.
        lastPhysical = next.physicalTime
        lastLogical = next.logicalCount
        return next
    }

    /// Update local state from a remote timestamp received over
    /// the network (e.g. CloudKit sync), then generate the local
    /// timestamp at which we processed the receive. `now` is our
    /// current wall-clock.
    ///
    /// The result is strictly greater than every stamp this generator has
    /// emitted and strictly greater than `remote`. When the counter is
    /// exhausted the stamp carries into the next millisecond, so the
    /// physical part may run ahead of the wall clock.
    ///
    /// Throws `HLCError.counterExhausted` only when the stamp to advance
    /// from has no representable successor (physical Int64.max, counter
    /// Int32.max). On a throw no stamp is emitted and the generator state
    /// is unchanged.
    public mutating func receive(remote: HLC, now: Int64) throws -> HLC {
        let maxPhysical = max(max(lastPhysical, remote.physicalTime), now)
        let next: HLC
        if maxPhysical == lastPhysical && maxPhysical == remote.physicalTime {
            // Both ours and theirs are at maxPhysical; advance from the
            // larger counter.
            next = try HLC(physicalTime: maxPhysical,
                           logicalCount: max(lastLogical, remote.logicalCount),
                           nodeID: nodeID).advanced()
        } else if maxPhysical == lastPhysical {
            // Only our state is at maxPhysical.
            next = try HLC(physicalTime: lastPhysical,
                           logicalCount: lastLogical,
                           nodeID: nodeID).advanced()
        } else if maxPhysical == remote.physicalTime {
            // Only the remote is at maxPhysical.
            next = try HLC(physicalTime: remote.physicalTime,
                           logicalCount: remote.logicalCount,
                           nodeID: nodeID).advanced()
        } else {
            // maxPhysical == now: physical advanced.
            next = HLC(physicalTime: now, logicalCount: 0, nodeID: nodeID)
        }
        // Both fields come from `next`, not from maxPhysical: a carry
        // moves physical to maxPhysical + 1. Assigned only after the
        // refusal point above, so a throw leaves the state untouched.
        lastPhysical = next.physicalTime
        lastLogical = next.logicalCount
        return next
    }

    /// Read-only snapshot of the current generator state.
    public func currentTime() -> HLC {
        return HLC(physicalTime: lastPhysical,
                   logicalCount: lastLogical,
                   nodeID: nodeID)
    }
}

// MARK: - Properties
//
//   monotonic per replica: every send() returns an HLC > previous.
//   causality preserved:    if A → B (send before receive),
//                           then HLC(A) < HLC(B).
//   total order:            any two HLCs compare unambiguously
//                           via Comparable.
//   skew tolerance:         not bounded by the type. The logical
//                           counter is Int32; at Int32.max the stamp
//                           carries into the next millisecond (physical
//                           + 1, counter 0), so strict order holds and
//                           the physical part may run ahead of the wall
//                           clock. Only a stamp at physical Int64.max
//                           with counter Int32.max has no successor;
//                           send, receive and advanced() throw
//                           HLCError.counterExhausted there.
//
// The deployment assumption (NTP-synchronized clocks, skew of seconds)
// is not enforced in this file.
