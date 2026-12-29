// HLCTests.swift
//
// Per-type suite for HLC (Hybrid Logical Clock). HLCGeneratorTests.swift
// and HLC+SerializationTests.swift hold the generator and wire tests.
// Mirrors the Rust `hlc/tests.rs` set:
//   monotonic_within_same_millisecond, physical_advance_resets_logical,
//   receive_advances_past_remote, total_order_uses_node_id_as_tiebreaker,
//   order_ranks_physical_then_logical_then_node, wire_round_trip, causality_preserved_across_replicas, hlc_wire_keys,
//   diagnosis_vector_carries_counter, send_carries_at_counter_max,
//   receive_both_at_max_carries, receive_both_at_max_takes_larger_counter,
//   receive_local_at_max_carries,
//   receive_remote_at_max_carries, send_refuses_at_top_of_range,
//   receive_refuses_at_top_of_range, advanced_carries_at_counter_max,
//   advanced_refuses_at_top_of_range.
// Adds the packed 8-byte round-trip. The Rust packed() and from_packed
// (hlc/hlc_impl.rs) carry no test, so this round-trip is covered here only.

import Foundation
import Testing
@testable import SubstrateTypes

@Suite("HLC — clock + generator")
struct HLCTests {

    /// Twin of `hlc_wire_keys` in the Rust hlc/tests.rs.
    @Test func hlcWireKeys() throws {
        let hlc = HLC(physicalTime: 1000, logicalCount: 2, nodeID: 3)
        let wire = try #require(
            try JSONSerialization.jsonObject(with: JSONEncoder().encode(hlc)) as? [String: Int])
        #expect(wire == ["physicalTime": 1000, "logicalCount": 2, "nodeID": 3])
        let json = Data(#"{"physicalTime":1000,"logicalCount":2,"nodeID":3}"#.utf8)
        #expect(try JSONDecoder().decode(HLC.self, from: json) == hlc)
    }

    @Test("total order uses nodeID as the final tiebreaker")
    func totalOrderUsesNodeIDAsTiebreaker() {
        let a = HLC(physicalTime: 1000, logicalCount: 5, nodeID: 1)
        let b = HLC(physicalTime: 1000, logicalCount: 5, nodeID: 2)
        #expect(a < b)
    }

    @Test("order ranks physical time, then logical count, then node ID")
    func orderRanksPhysicalThenLogicalThenNode() {
        let a = HLC(physicalTime: 1000, logicalCount: 9, nodeID: 9)
        let b = HLC(physicalTime: 1001, logicalCount: 0, nodeID: 0)
        let c = HLC(physicalTime: 1000, logicalCount: 0, nodeID: 9)
        let d = HLC(physicalTime: 1000, logicalCount: 1, nodeID: 0)
        #expect(a < b)
        #expect(!(b < a))
        #expect(c < d)
        #expect(!(d < c))
        #expect(d < b)
        #expect(!(b < d))
    }

    @Test("packed 8-byte form round-trips (low bits, federation surface)")
    func packedRoundTrip() {
        // packed is lossy: nodeID low 8 bits, logical low 16, physical low 40.
        let t = HLC(physicalTime: 0x12_3456_789A, logicalCount: 0x0042, nodeID: 0x7F)
        let back = HLC(packed: t.packed)
        #expect(back.physicalTime == 0x12_3456_789A)
        #expect(back.logicalCount == 0x0042)
        #expect(back.nodeID == 0x7F)
    }

    @Test func advancedCarriesAtCounterMax() throws {
        let previous = HLC(physicalTime: 100, logicalCount: Int32.max, nodeID: 7)
        let stamp = try previous.advanced()
        #expect(stamp == HLC(physicalTime: 101, logicalCount: 0, nodeID: 7))
        #expect(stamp > previous)
        #expect(try HLC(physicalTime: 100, logicalCount: 5, nodeID: 7).advanced()
                == HLC(physicalTime: 100, logicalCount: 6, nodeID: 7))
    }

    @Test func advancedRefusesAtTopOfRange() {
        let top = HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 7)
        #expect(throws: HLCError.counterExhausted) {
            _ = try top.advanced()
        }
    }

    @Test("advanced() bumps logical and preserves physical + node")
    func advancedBumpsLogical() throws {
        let t = HLC(physicalTime: 1000, logicalCount: 4, nodeID: 3)
        let n = try t.advanced()
        #expect(n.physicalTime == 1000)
        #expect(n.logicalCount == 5)
        #expect(n.nodeID == 3)
    }
}
