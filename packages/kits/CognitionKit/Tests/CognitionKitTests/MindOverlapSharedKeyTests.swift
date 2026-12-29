import Foundation
import Testing
@testable import CognitionKit

/// The mind-overlap shared key, pinned to the bytes the Rust twin
/// (`mind_overlap_recipe::tests::shared_key_is_the_uppercase_pair_swift_builds`)
/// pins, with hex letters in both UUIDs, in either argument order (p2 ruling
/// R-FP-CASE A): the key seeds the fingerprint families and the DP noise.
@Suite("Mind overlap shared key")
struct MindOverlapSharedKeyTests {
    @Test("the shared key is both uppercase uuidStrings, the lesser first")
    func sharedKeyIsTheUppercasePair() throws {
        let a = try #require(UUID(uuidString: "9f8e7d6c-5b4a-4321-8fed-cba987654321"))
        let b = try #require(UUID(uuidString: "1a2b3c4d-5e6f-4a1b-9c2d-3e4f5a6b7c8d"))
        let expected = "1A2B3C4D-5E6F-4A1B-9C2D-3E4F5A6B7C8D|9F8E7D6C-5B4A-4321-8FED-CBA987654321"
        #expect(MindOverlapLens.sharedKey(a, b) == expected)
        #expect(MindOverlapLens.sharedKey(b, a) == expected)
    }
}
