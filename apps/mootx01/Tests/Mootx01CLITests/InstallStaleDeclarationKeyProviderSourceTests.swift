#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

@Suite("install stale declaration key provider source pin")
struct InstallStaleDeclarationKeyProviderSourceTests {
    private static func section(of source: String, from start: String, to end: String) throws -> String {
        let opening = try #require(source.range(of: start), "\(start) is not in the source")
        let closing = try #require(
            source.range(of: end, range: opening.upperBound..<source.endIndex),
            "\(end) does not follow \(start)")
        return String(source[opening.lowerBound..<closing.lowerBound])
    }

    @Test("install wires the macOS key provider into the stale-declaration clear, never nil (F-2)")
    func theMacOSKeyProviderIsWiredIntoTheStaleDeclarationClear() throws {
        let source = try String(
            contentsOf: commandsDirectoryURL.appendingPathComponent("InstallCommand.swift"),
            encoding: .utf8)
        let stale = try Self.section(
            of: source,
            from: "Self.estateFileCanBeRead(active.databaseURL)",
            to: "Self.defaultEstatePosture(")
        let macOSBranch = try Self.section(of: stale, from: "#if os(macOS)", to: "#else")
        let providerClosure = /let\s+provider\b[^=]*=\s*\{[^}]*provideKeyWithOrigin\(for:/
        #expect(macOSBranch.contains(providerClosure),
                "the #if os(macOS) branch must assign provider a closure that calls EstateOpenPosture.provideKeyWithOrigin(for:), not nil")
        let postureCall = try Self.section(of: source, from: "Self.defaultEstatePosture(", to: "{")
        #expect(postureCall.contains("provideKey: provider"),
                "the defaultEstatePosture call must pass provideKey: provider")
        let posture = try String(
            contentsOf: commandsDirectoryURL.appendingPathComponent("InstallCommand+defaultEstatePosture.swift"),
            encoding: .utf8)
        let clearCall = try Self.section(of: posture, from: "clearStalePlaintextDeclaration(", to: "\n")
        #expect(clearCall.contains("provideKey: provideKey"),
                "the clearStalePlaintextDeclaration call must pass on provideKey: provideKey")
    }
}
#endif
