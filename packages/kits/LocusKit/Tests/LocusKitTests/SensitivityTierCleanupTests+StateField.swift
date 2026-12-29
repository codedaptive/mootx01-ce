// SensitivityTierCleanupTests+StateField.swift
//
// The state field (adjective bits 0-5), part of SensitivityTierCleanupTests.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension SensitivityTierCleanupTests {

    // MARK: - The state field (adjective bits 0-5)

    /// The declared `RowState` raws (SubstrateTypes): active, pending, contested,
    /// accepted; superseded, decayed, withdrawn, expired; rejected, tombstoned.
    /// Hard-coded on purpose: the expectation must not move when the enum does.
    /// Every other raw in 0..<64 is undeclared (the gaps 4-15, 20-31, 34-63).
    private static let declaredStateRaws: Set<Int64> = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33]

    @Test("declaredState returns the RowState for each declared raw and nil for every undeclared raw in 0..<64, reading only bits 0-5")
    func declaredStateReadsOnlyDeclaredRaws() {
        for raw in Int64(0)..<Int64(64) {
            let expected: RowState? = Self.declaredStateRaws.contains(raw) ? RowState(rawValue: UInt8(raw)) : nil
            #expect(FactSourceRegrade.declaredState(raw) == expected, "state raw \(raw)")
            // Bits above 5 are not part of the state field: the same raw with bit 40 set reads the same.
            #expect(FactSourceRegrade.declaredState(raw | (1 << 40)) == expected, "state raw \(raw) with bit 40 set")
        }
    }

    @Test("fileable refuses every undeclared state raw in the gaps 4-15, 20-31 and 34-63, including 4, 15 and 63")
    func fileableRefusesUndeclaredStateRaws() {
        let undeclaredGaps: [ClosedRange<Int64>] = [4...15, 20...31, 34...63]
        let undeclared = undeclaredGaps.flatMap { Array($0) }
        // The gaps and the declared set partition 0..<64: no raw is missed or tested twice.
        #expect(undeclared.count == 54 && Set(undeclared).isDisjoint(with: Self.declaredStateRaws))
        for raw in undeclared {
            #expect(!AccessFieldRepair.fileable(raw, operational: 0, provenance: 0), "undeclared state raw \(raw)")
        }
        // The range ends of the gaps, asserted by name so a failure reads plainly.
        for raw: Int64 in [4, 15, 63] {
            #expect(!AccessFieldRepair.fileable(raw, operational: 0, provenance: 0), "undeclared state raw \(raw), named")
        }
    }

    @Test("fileable of each declared state raw with no access bits keeps the value the current source returns: accepted with trust 0 fails S-1, every other declared state is admitted")
    func fileablePinsDeclaredStates() {
        let expected: [(Int64, Bool)] = [
            (0, true), (1, true), (2, true), (3, false),
            (16, true), (17, true), (18, true), (19, true), (32, true), (33, true),
        ]
        #expect(Set(expected.map { $0.0 }) == Self.declaredStateRaws)
        for (raw, admitted) in expected {
            #expect(AccessFieldRepair.fileable(raw, operational: 0, provenance: 0) == admitted, "declared state raw \(raw)")
        }
    }
}
