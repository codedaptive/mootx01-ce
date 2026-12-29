// Checks that every public static let in the identity sources is in the fixture-list table,
// every name in that table is declared, and no let name is declared twice. It reads the real
// Sources and unit test files on disk, which is why it is an integration test.
import Foundation
import MootProductIdentityTestSupport
import Testing

@Suite("Fixture parity list")
struct FixtureParityListIntegrationTests {
    @Test
    func everyDeclaredConstantIsListedAndEveryListedNameIsDeclared() throws {
        let package = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        let sourceFiles = FixtureParityListScan.swiftFiles(
            under: package.appendingPathComponent("Sources/MootProductIdentity")
        )
        let testFiles = FixtureParityListScan.swiftFiles(
            under: package.appendingPathComponent("Tests/MootProductIdentityTests")
        ).filter { $0.lastPathComponent != "FixtureParityListTests.swift" }
        let sources = try sourceFiles.map { try String(contentsOf: $0, encoding: .utf8) }
        let testSources = try testFiles.map { try String(contentsOf: $0, encoding: .utf8) }
        let lets = FixtureParityListScan.declaredLets(in: sources)
        let funcs = FixtureParityListScan.declaredFuncs(in: sources)
        let listed = FixtureParityListScan.listedNames(in: testSources)
        let gaps = FixtureParityListScan.gaps(declaredLets: lets, declaredFuncs: funcs, listed: listed)

        #expect(!lets.isEmpty, "No declared constants found")
        #expect(!listed.isEmpty, "No fixture-list names found")
        #expect(gaps.unlisted.isEmpty, "Unlisted constants: \(gaps.unlisted.sorted().joined(separator: ", "))")
        #expect(gaps.undeclared.isEmpty, "Undeclared list names: \(gaps.undeclared.sorted().joined(separator: ", "))")
        let duplicates = FixtureParityListScan.duplicateLets(in: sources)
        #expect(duplicates.isEmpty, "Constants declared more than once: \(duplicates.joined(separator: ", "))")
    }
}
