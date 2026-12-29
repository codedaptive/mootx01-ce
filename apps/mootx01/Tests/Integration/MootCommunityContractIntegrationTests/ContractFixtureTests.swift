// Static fixture and digest checks, without launching the contract daemon.
import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

struct MootCommunityContractIntegrationTests {
    @Test func fixturesCoverRequiredScenariosAndEveryEndpoint() throws {
        let endpoints = try #require(ContractFixtures.contract["endpoints"] as? [[String: Any]])
        let required = try #require(
            ContractFixtures.contract["requiredScenarioCoverage"] as? [String: [String]])
        let names = Set(try endpoints.map { try #require($0["name"] as? String) })
        let families = Set(try endpoints.map { try #require($0["family"] as? String) })
        #expect(names.count == 35)
        #expect(endpoints.count == names.count)
        #expect(families == Set(required.keys))

        var exercised: Set<String> = []
        for (family, scenarios) in required {
            let cases = ContractFixtures.fixtureFamily(family)
            try #require(!cases.isEmpty, "missing fixture family: \(family)")
            let familyNames = Set(try endpoints.filter { $0["family"] as? String == family }
                .map { try #require($0["name"] as? String) })
            var covered: Set<String> = []
            for fixture in cases {
                covered.formUnion(try #require(fixture["covers"] as? [String]))
                let method = try #require(fixture["method"] as? String)
                #expect(familyNames.contains(method), "\(method) is not an endpoint in \(family)")
                exercised.insert(method)
            }
            #expect(Set(scenarios).isSubset(of: covered),
                    "\(family) lacks scenarios: \(Set(scenarios).subtracting(covered).sorted())")
        }
        #expect(exercised == names, "endpoints without a fixture: \(names.subtracting(exercised).sorted())")
    }

    // MARK: - Fixture-bundle digest verification (standalone)

    /// Verify the fixture bundle without spawning a daemon.
    ///
    /// This test can run even when the daemon binary is absent and provides an
    /// early-warning signal if the contracts directory was modified.
    @Test func fixtureBundleDigest() throws {
        let computed = try computeFixtureBundleDigest(contractRoot: ContractFixtures.contractRoot)
        let storedPath = ContractFixtures.contractRoot.appendingPathComponent("fixture-bundle.sha256")
        let stored = try String(contentsOf: storedPath, encoding: .utf8)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        #expect(computed == stored, "Fixture bundle digest mismatch: computed \(computed) stored \(stored)")
        #expect(computed == "698a528364a17ba98e5376ac194704a500d4520cbc03958de9532a6291d9e27b")
    }
}
