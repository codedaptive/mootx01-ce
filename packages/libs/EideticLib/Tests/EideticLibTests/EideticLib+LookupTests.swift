// EideticLib+LookupTests.swift

import Testing
@testable import EideticLib

extension EideticLibTests {

    @Test("empty string yields empty anchor")
    func lookupEmptyStringYieldsEmptyAnchor() {
        // Checks the mapping without loading FDC; the empty_input lookup
        // vector checks the resulting empty code through the public lookup.
        let anchor = EideticLib.anchorFromEncoded(
            (code: nil, conceptQID: nil), dataVersion: "fixture")
        #expect(anchor.code == "")
        #expect(anchor.confidence == 0)
    }

    @Test("lookup carries data version")
    func lookupCarriesDataVersion() {
        // Every anchor carries the version given, whatever its code. Production
        // defaults to FDC.dataVersion; allVectorsMatchCode checks real lookups
        // carry FDC.dataVersion.
        let resolved = EideticLib.anchorFromEncoded(
            (code: "540", conceptQID: "Q2329"), dataVersion: "fixture-1.2.3")
        let empty = EideticLib.anchorFromEncoded(
            (code: nil, conceptQID: nil), dataVersion: "fixture-1.2.3")
        #expect(resolved.dataVersion == "fixture-1.2.3")
        #expect(!resolved.dataVersion.isEmpty)
        #expect(empty.dataVersion == "fixture-1.2.3")
        #expect(!empty.dataVersion.isEmpty)
    }

    // slow: end-to-end product validation (FDC build)
    @Test("lookup is deterministic")
    func lookupIsDeterministic() {
        let a = EideticLib.lookup("philosophy")
        let b = EideticLib.lookup("philosophy")
        #expect(a == b)
    }

    // slow: end-to-end product validation (FDC build)
    @Test("content-kind lookup anchors code at 005 and text on the base path")
    func contentKindLookupAnchorsCodeAndText() {
        let text = "Biology is the scientific study of life and living organisms."
        #expect(
            EideticLib.lookup("let x = 1", contentKind: .code).code == "005",
            "code content anchors at 005"
        )
        #expect(
            EideticLib.lookup(text, contentKind: .text) == EideticLib.lookup(text),
            "text content takes the base lookup path"
        )
        #expect(
            EideticLib.lookup("", contentKind: .code).code == "",
            "empty input stays the empty anchor"
        )
    }
}
