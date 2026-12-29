// SensitivityTierCleanupTests+UpgradeRepairMapping.swift
//
// The upgrade repair's mapping, part of SensitivityTierCleanupTests.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension SensitivityTierCleanupTests {

    // MARK: - The upgrade repair's mapping

    @Test("declared maps each undeclared value up to the next stricter declared one, makes a secret and public row private, and leaves a declared bitmap alone")
    func declaredMapsUp() {
        for (raw, tier) in [(Int64(1), Int64(16)), (8, 16), (15, 16), (17, 32), (31, 32), (33, 48), (47, 48), (50, 48), (63, 48)] {
            #expect(AccessFieldRepair.declared(raw << 6) >> 6 & 63 == tier, "sensitivity raw \(raw)")
        }
        for tier: Int64 in [0, 16, 32, 48] {
            #expect(AccessFieldRepair.declared(tier << 6 | 5 << 18 | 3) == tier << 6 | 5 << 18 | 3)
        }
        #expect(AccessFieldRepair.declared(9 << 18) >> 18 & 63 == 6, "trust above ambient becomes ambient")
        #expect(AccessFieldRepair.declared(63 << 18) >> 18 & 63 == 6)
        let mapped = AccessFieldRepair.declared(40 << 6 | 32 << 12)
        #expect(mapped >> 6 & 63 == 48 && mapped >> 12 & 63 == 0, "40 and public: secret and private")
        #expect(AccessFieldRepair.declared(48 << 6 | 32 << 12) == 48 << 6, "declared but secret and public: private")
        #expect(AccessFieldRepair.declared(32 << 6 | 32 << 12) == 32 << 6 | 32 << 12, "restricted and public is left")
        // The event reason names the cause and the table, never the value, and is
        // the same text in both ports.
        #expect(AccessFieldRepair.reason(prior: 8 << 6, table: "drawers")
                == "undeclared access value mapped to the next declared value (drawers)")
        #expect(AccessFieldRepair.reason(prior: 48 << 6 | 32 << 12, table: "kg_facts")
                == "secret with public exportability written private, I-22 (kg_facts)")
    }

    @Test("fileable refuses an accepted row above elevated and admits it at elevated (the forbidden-combination count)")
    func fileableChecksForbiddenCombinations() {
        let accepted = Int64(State.accepted.rawValue)
        // Trust 3 (canonical) satisfies S-1, so only S-4 decides.
        #expect(!AccessFieldRepair.fileable(accepted | 32 << 6 | 3 << 18, operational: 0, provenance: 0),
                "accepted and restricted: S-4")
        #expect(AccessFieldRepair.fileable(accepted | 16 << 6 | 3 << 18, operational: 0, provenance: 0),
                "accepted and elevated")
        #expect(AccessFieldRepair.fileable(32 << 6, operational: 0, provenance: 0), "active and restricted")
    }
}
