// UpgradeGrantWireFormStepTests.swift
//
// The grant re-issue report and upgrade command name owned by mootx01.

#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Upgrade grant wire-form step (R-42)")
struct UpgradeGrantWireFormStepTests {

    /// The shared conformance vector's refusal texts.
    struct Vectors: Decodable {
        let fix_it: [String: String]
    }

    /// Reads the shared vectors relative to this source file, not the working directory.
    static func vectors() throws -> Vectors {
        let root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // Mootx01CLITests
            .deletingLastPathComponent()   // Tests
            .deletingLastPathComponent()   // mootx01
            .deletingLastPathComponent()   // apps
            .deletingLastPathComponent()   // repository root
        let url = root.appendingPathComponent(
            "packages/kits/GeniusLocusKit/Tests/Conformance/grant_wire_form_vectors.json")
        return try JSONDecoder().decode(Vectors.self, from: Data(contentsOf: url))
    }

    /// Twin of the Rust `grant_wire_form_tests::reissue_lines_for_reported_ids`
    /// (`apps/mootx01/rust/src/commands/upgrade_grant_wire_form_tests.rs`).
    @Test("the re-issue lines are none for no ids, and one line per id in order followed by one instruction")
    func reissueLinesForReportedIDs() {
        #expect(UpgradeCommand.grantReissueLines([]).isEmpty)
        #expect(UpgradeCommand.grantReissueLines(["first", "second"]) == [
            "  ⚠ grant first was not converted to the 1.17 grant format and is refused until re-issued",
            "  ⚠ grant second was not converted to the 1.17 grant format and is refused until re-issued",
            "  ⚠ re-issue each grant listed above: issue a new grant with the same scope and lifetime to the same holder",
        ])
    }

    @Test("each column's fix-it names `mootx01 upgrade` and is the text the kit refuses a legacy column with")
    func fixItNamesTheUpgradeCommand() throws {
        let fixIts = try Self.vectors().fix_it
        // ArgumentParser declares `commandName` optional, so it is unwrapped here;
        // interpolating the optional would print `Optional("upgrade")`.
        let commandName = try #require(UpgradeCommand.configuration.commandName)
        for column in ["scope_json", "lifetime_json"] {
            let fixIt = try #require(fixIts[column], "the vectors carry a fix-it for \(column)")
            #expect(fixIt.contains("`mootx01 \(commandName)`"), "\(column) fix-it names the upgrade command")
            #expect(GrantError.legacyWireForm(column: column).errorDescription == fixIt,
                    "\(column) fix-it is the kit's own text")
        }
    }
}
#endif
