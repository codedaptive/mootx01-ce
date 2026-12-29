// WarmTests.swift
//
// Tests for EideticLib.warm(), the call that loads LatticeLib's FDC
// artifacts and word-class table ahead of the first lookup.
//
// No timing assertions: the FDC bundle and the word-class table are
// process-wide, so whichever test first touches them pays the load, and a
// test cannot tell whether warm() or an earlier lookup did it.

import Testing
import Foundation
@testable import EideticLib
import LatticeLib

@Suite("EideticLib.warm")
struct WarmTests {

    /// After warm() returns, the FDC engine reports itself ready.
    // slow: end-to-end product validation (FDC build)
    @Test func warmMakesFdcAvailable() {
        EideticLib.warm()
        #expect(FDC.isAvailable)
    }

    /// Calling warm() repeatedly is safe and leaves the engine ready and
    /// on the same data version.
    // slow: end-to-end product validation (FDC build)
    @Test func warmIsIdempotent() {
        EideticLib.warm()
        let firstVersion = FDC.dataVersion
        EideticLib.warm()
        EideticLib.warm()
        #expect(FDC.isAvailable)
        #expect(FDC.dataVersion == firstVersion)
    }

    /// warm() changes no lookup answer: the anchor for a term is the same
    /// whether it is computed before or after warm().
    // slow: end-to-end product validation (FDC build)
    @Test func lookupAfterWarmMatchesLookupWithoutWarm() {
        let terms = ["photosynthesis in plants", "", "!!!???"]
        let before = terms.map { EideticLib.lookup($0, contentKind: .text) }
        EideticLib.warm()
        let after = terms.map { EideticLib.lookup($0, contentKind: .text) }
        #expect(before == after)
    }

    /// warm() loads the word-class table without publishing a new one: the
    /// table's live-swap version is the same before and after. A warm-up
    /// that swapped or reloaded the table would bump it.
    // slow: end-to-end product validation (FDC build)
    @Test func warmLeavesWordClassTableVersionUnchanged() {
        let before = WordClassTableCache.version
        EideticLib.warm()
        EideticLib.warm()
        #expect(WordClassTableCache.version == before)
    }
}
