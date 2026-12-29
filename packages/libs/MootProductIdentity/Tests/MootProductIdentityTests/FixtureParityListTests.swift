// Pins the fixture-parity scanner on fixed vectors. The completeness check over the real
// source tree is in
// Tests/Integration/MootProductIdentityIntegrationTests/FixtureParityListIntegrationTests.swift.
import Foundation
import MootProductIdentityTestSupport
import Testing

@Suite("Fixture parity list")
struct FixtureParityListTests {
    @Test
    func parityListScanReportsEachGap() {
        let sources = [
            """
            public enum MootProductIdentity {
                public static let listedConstant = "one"
                public static let missingConstant = "two"
                // public static let commentedConstant = "ignored"
                static let privateConstant = "ignored"
                public static var variable: String { "ignored" }
                public static func syncTierService(_ tier: String) -> String { tier }
                public static func unlistedFunction() -> String { "allowed" }
                public enum Nested {
                    public static let nestedConstant = "three"
                }
                public enum Other {
                    public static let twice = "five"
                }
            }
            """,
            """
            extension MootProductIdentity.Nested {
                public static let extensionConstant = "four"
                public static let twice = "six"
            }
            """,
        ]
        let testSources = [
            """
            ([\"one\"], MootProductIdentity.listedConstant),
            ([\"nested\"], MootProductIdentity.Nested.nestedConstant),
            ([\"extension\"], MootProductIdentity.Nested.extensionConstant),
            ([\"function\"], MootProductIdentity.Keychain.syncTierService(\"\")),
            ([\"missing\"], MootProductIdentity.undeclaredName),
            ([\"twice\"], MootProductIdentity.Other.twice),
            """,
        ]
        let lets = FixtureParityListScan.declaredLets(in: sources)
        let funcs = FixtureParityListScan.declaredFuncs(in: sources)
        let listed = FixtureParityListScan.listedNames(in: testSources)
        let gaps = FixtureParityListScan.gaps(declaredLets: lets, declaredFuncs: funcs, listed: listed)

        #expect(lets == Set(["listedConstant", "missingConstant", "nestedConstant", "extensionConstant", "twice"]))
        #expect(funcs == Set(["syncTierService", "unlistedFunction"]))
        #expect(listed == Set(["listedConstant", "nestedConstant", "extensionConstant", "syncTierService", "undeclaredName", "twice"]))
        #expect(gaps.unlisted == ["missingConstant"])
        #expect(gaps.undeclared == ["undeclaredName"])
        #expect(FixtureParityListScan.duplicateLets(in: sources) == ["twice"])
    }
}
