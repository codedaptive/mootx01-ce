// EideticLibTests.swift
//
// The module-surface suite and its version test. The suite's lookup tests
// are in EideticLib+LookupTests.swift and its Anchor test in
// AnchorTests.swift, as extensions of this suite.

import Testing
import EideticLib

@Suite("EideticLib module surface")
struct EideticLibTests {

    @Test("module version")
    func moduleVersion() {
        #expect(EideticLib.version == "0.1.0")
    }
}
