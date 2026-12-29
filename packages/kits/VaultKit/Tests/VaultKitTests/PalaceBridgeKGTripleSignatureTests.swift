import Testing
@testable import VaultKit

@Suite("PalaceBridge KG triple signature")
struct PalaceBridgeKGTripleSignatureTests {
    @Test(arguments: [
        ("s", "p", "o", "", "1:s1:p1:o0:"),
        ("fleet", "works_with", "skippy", "drawer_alpha_0001", "5:fleet10:works_with6:skippy17:drawer_alpha_0001"),
    ])
    func kgTripleSignatureIsTheFourPartKey(subject: String, predicate: String, object: String, anchor: String, expected: String) {
        #expect(PalaceBridge.kgTripleSignature(subject: subject, predicate: predicate, object: object, anchor: anchor) == expected)
    }

    @Test func kgTripleCollisionPairDiffers() {
        let a = PalaceBridge.kgTripleSignature(subject: "a\u{1F}b", predicate: "c", object: "d", anchor: "e")
        let b = PalaceBridge.kgTripleSignature(subject: "a", predicate: "b\u{1F}c", object: "d", anchor: "e")
        #expect(a != b)
    }

    @Test(arguments: [
        ("other", "p", "o", "a", false),
        ("s", "other", "o", "a", false),
        ("s", "p", "other", "a", false),
        ("s", "p", "o", "other", false),
        ("s", "p", "o", "a", true),
    ])
    func kgTripleEachPartMatters(subject: String, predicate: String, object: String, anchor: String, equal: Bool) {
        let base = PalaceBridge.kgTripleSignature(subject: "s", predicate: "p", object: "o", anchor: "a")
        let actual = PalaceBridge.kgTripleSignature(subject: subject, predicate: predicate, object: object, anchor: anchor)
        #expect((base == actual) == equal)
    }
}
