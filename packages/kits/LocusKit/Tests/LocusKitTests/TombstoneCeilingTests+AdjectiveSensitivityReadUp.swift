// TombstoneCeilingTests+AdjectiveSensitivityReadUp.swift
// Tests for Drawer.adjectiveSensitivityReadUp: off-tier raws read up to the next tier.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension TombstoneCeilingTests {

    /// The read-up accessor: 0 is normal, 1-16 elevated, 17-32 restricted, 33
    /// and above secret. The downward decode fails closed the same way for an
    /// undeclared raw: it reads every undeclared raw as secret.
    @Test("Drawer.adjectiveSensitivityReadUp reads off-tier raws up")
    func readUpAccessor() {
        for (raw, tier) in [(0, AdjectiveSensitivity.normal), (16, .elevated), (17, .restricted),
                            (32, .restricted), (40, .secret), (48, .secret), (63, .secret)] as [(Int64, AdjectiveSensitivity)] {
            #expect(drawer("accessor", adjective: raw << 6).adjectiveSensitivityReadUp == tier, "raw \(raw)")
        }
        let offTier = drawer("accessor", adjective: 40 << 6)
        #expect(offTier.adjectiveSensitivity == .secret,
                "the downward decode fails closed: undeclared 40 reads as secret, not normal")
    }
}
