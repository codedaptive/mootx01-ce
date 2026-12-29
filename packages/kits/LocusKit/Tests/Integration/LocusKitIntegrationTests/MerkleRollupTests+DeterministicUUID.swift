// codechi:test zit
// MerkleRollupTests+DeterministicUUID.swift
// The deterministicUUID tests and the RowKeyDerivation vector cross-check of MerkleRollupTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Helpers: deterministicUUID

    @Test("deterministicUUID parses valid UUID strings")
    func deterministicUUIDParsesUUID() {
        let uuidStr = "550e8400-e29b-41d4-a716-446655440000"
        let result = Estate.deterministicUUID(from: uuidStr)
        #expect(result == UUID(uuidString: uuidStr))
    }

    @Test("deterministicUUID derives stable UUID from non-UUID string")
    func deterministicUUIDDerives() {
        let result1 = Estate.deterministicUUID(from: "supersedes:abc:def")
        let result2 = Estate.deterministicUUID(from: "supersedes:abc:def")
        #expect(result1 == result2)
        #expect(result1 != Estate.deterministicUUID(from: "different-string"))
    }

    /// The lockstep parse rule (LOCUSKIT_SPEC B-7c): only the 36-byte
    /// hyphenated form passes through; the simple, braced and urn forms and a
    /// NUL-tailed UUID derive, as `RowKeyDerivation.deterministicRowKey` does.
    @Test("deterministicUUID takes only hyphenated UUID text")
    func deterministicUUIDTakesOnlyHyphenatedUUIDText() throws {
        let hyphenated = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D"
        let id = try #require(UUID(uuidString: hyphenated))
        #expect(Estate.deterministicUUID(from: hyphenated.lowercased()) == id)
        for text in [
            "a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d",
            "{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}",
            "urn:uuid:a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d",
            "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x",
        ] {
            #expect(Estate.deterministicUUID(from: text) != id, "\(text.debugDescription)")
            #expect(Estate.deterministicUUID(from: text) == RowKeyDerivation.deterministicRowKey(from: text))
        }
    }

    // MARK: - Cross-check: Estate.deterministicUUID vs RowKeyDerivation
    //
    // PersistenceKit's `RowKeyDerivation.deterministicRowKey(from:)` duplicates
    // this algorithm rather than sharing it, because PersistenceKit cannot
    // depend on LocusKit. `RowKeyDerivation` is public, so
    // `RowKeyDerivationAgreementTests` in the unit target calls it directly. This
    // suite is a vector cross-check: each implementation is asserted against
    // the same hardcoded vectors in its own package, so a divergence fails the
    // test on the side that moved:
    //   - here (`Estate.deterministicUUID`, LocusKit)
    //   - `RowKeyDerivationConformanceTests.swift::sharedVectorWidgetAlpha` and
    //     `sharedVectorSupersedesSlug` (PersistenceKit)
    //   - `shared_vector_*` in `row_key_derivation/tests.rs` (PersistenceKit, Rust)
    @Test("gap 5 shared vector: 'widget-alpha' matches PersistenceKit's RowKeyDerivation and Rust's deterministic_row_key")
    func gap5SharedVectorWidgetAlpha() {
        #expect(Estate.deterministicUUID(from: "widget-alpha").uuidString == "5653F1D5-D5DE-5B4F-A820-E6BA150A14E2")
    }

    @Test("gap 5 shared vector: 'supersedes:abc:def' matches PersistenceKit's RowKeyDerivation and Rust's deterministic_row_key")
    func gap5SharedVectorSupersedesSlug() {
        #expect(Estate.deterministicUUID(from: "supersedes:abc:def").uuidString == "6EF50667-202D-5EAD-B435-0F49A7C45C0C")
    }
}
