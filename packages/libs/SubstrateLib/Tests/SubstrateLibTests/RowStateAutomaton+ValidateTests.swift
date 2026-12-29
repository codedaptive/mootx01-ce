// RowStateAutomaton+ValidateTests.swift
//
// `RowStateAutomatonTests` cases for `RowStateAutomaton.validate`
// (RowStateAutomaton+Validate.swift).

import Testing
@testable import SubstrateLib
import SubstrateML
import SubstrateKernel
import SubstrateTypes

extension RowStateAutomatonTests {
    @Test("the accepted → contested edge still runs the forbidden-combination check on the next state (I-22)")
    func acceptedToContestedStillChecksI22() {
        // sensitivity=secret(48) bits 6-11, exportability=public(32) bits 12-17.
        let secretPublic = BitmapFields(adjective: UInt64(RowState.contested.rawValue) | (48 << 6) | (32 << 12),
                                        operational: 0, provenance: 0)
        do {
            _ = try RowStateAutomaton.validate(from: .accepted, on: .contest, targetingFields: secretPublic)
            Issue.record("expected I-22 violation")
        } catch RowStateError.violatesInvariant {
            // expected: the edge is legal, the combination is not
        } catch {
            Issue.record("expected violatesInvariant, got \(error)")
        }
    }
}
