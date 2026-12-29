// UpgradeCommandSourceTests+SchemaAndMigration.swift
//
// The schema step, the matrix-records step and the flat-layout migration flag.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    @Test("the schema repair refusal line matches Rust")
    func schemaStepRepairRefusalLineMatchesRust() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let body = Self.functionBody(in: source, header: "private func runSchemaUpgrade(")
        #expect(body.contains { $0.contains("print(") && $0.contains("✗ schema upgrade audit chronology repair refused: ") })
        #expect(!body.contains { $0.contains("schema upgrade: audit") })
    }

    /// Regression guard, green on the base. Inside `runMatrixRecordsUpgrade` the file-exists guard returns before
    /// `matrixRecordsUpgrade` is called, and that call is the function's only step that opens storage, so this
    /// function creates no SQLite file for an absent estate.
    @Test("runMatrixRecordsUpgrade checks the estate file before it calls the matrix step")
    func absentEstateIsSkippedBeforeTheMatrixCall() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let body = Self.functionBody(in: source, header: "private func runMatrixRecordsUpgrade(")
        let guardLine = body.firstIndex { $0.contains("fileExists(atPath: estate.databaseURL.path)") }
        let call = body.firstIndex { $0.contains("Self.matrixRecordsUpgrade(") }
        #expect(guardLine != nil, "runMatrixRecordsUpgrade has no estate file-exists guard")
        #expect(call != nil, "runMatrixRecordsUpgrade no longer calls matrixRecordsUpgrade")
        if let guardLine, let call {
            #expect(guardLine < call, "the file-exists guard must precede the matrix call")
        }
    }

    @Test("both product manifests compile the legacy flat-layout migration call sites")
    func productManifestsEnableFlatLayoutMigration() throws {
        for manifest in ["Package.swift", "Package.community.swift"] {
            let source = try String(
                contentsOf: Self.packageRootURL.appendingPathComponent(manifest),
                encoding: .utf8)
            #expect(source.contains(".define(\"GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG\")"),
                    "\(manifest) must compile the 1.0.x flat-layout migration call sites")
        }
    }

    @Test("runSchemaUpgrade reads the ledger raw, decides with upgradePath, and refuses by version before any open")
    func schemaUpgradeRefusesBeforeOpening() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let funcStart = try #require(
            source.range(of: "private func runSchemaUpgrade")?.lowerBound)
        let funcEnd = try #require(
            source.range(of: "private func runDensePoolingConvergence", range: funcStart..<source.endIndex)?.lowerBound)
        let body = source[funcStart..<funcEnd]
        let steps = [
            "storage.currentSchemaVersion(for: LocusKitSchema.kitID)",
            "LocusKitSchema.upgradePath(storedVersion: stored)",
            "case .unsupported(let found):",
            "✗ schema upgrade \\(UpgradeCommand.unsupportedSchemaRefusal(found: found))",
            "throw StepRefusal.unsupportedSchema(found)",
            "Self.repairAuditChronologyBeforeSchemaOpen(",
            "upgradeStorageLayout(of: storage, admission: admission)",
            "case .upgrade(let from):",
            "upgradeLocusKitSchema(storage: storage, admission: admission",
            "upgraded.identityBackfill",
            "Self.kgFactIdentityBackfillLine(report)",
            "LocusKitSchema.openCurrent(storage)",
        ]
        var cursor = body.startIndex
        for step in steps {
            let found = try #require(body.range(of: step, range: cursor..<body.endIndex),
                                     "missing or out of order: \(step)")
            cursor = found.upperBound
        }
        let refusalStart = try #require(
            source.range(of: "static func unsupportedSchemaRefusal(found: Int) -> String {")?.upperBound)
        let refusal = source[refusalStart...].prefix(while: { $0 != "}" })
        #expect(refusal.contains("refused: this estate is at LocusKit schema \\(found)."))
        #expect(refusal.contains("nothing was changed"))
        let current = try #require(body.range(of: "case .current:")?.lowerBound)
        let currentOpen = try #require(body.range(
            of: "LocusKitSchema.openCurrent(storage)", range: current..<body.endIndex)?.lowerBound)
        #expect(current < currentOpen,
                "a current estate must open its declared schema so upgrade converges the ledger")
        #expect(!body.contains("Migration(fromVersion"))
    }

    @Test("the grant re-issue report prints from the matrix records upgrade, after the success line and before completion")
    func matrixRecordsUpgradePrintsTheGrantReissueReport() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let start = try #require(source.range(of: "private func runMatrixRecordsUpgrade("))
        let end = try #require(source.range(of: "static func matrixRecordsUpgrade(", range: start.upperBound..<source.endIndex))
        let body = source[start.upperBound..<end.lowerBound]
        let binding = body.range(of: "let preparation = try await Self.matrixRecordsUpgrade(")
        #expect(binding != nil, "the step must bind the chain's preparation")
        let reissue = body.range(of: "Self.grantReissueLines(preparation.grantUnreadableIDs)")
        #expect(reissue != nil, "the step must print the ids through grantReissueLines")
        if let reissue {
            // The print shares the line that calls grantReissueLines.
            let lineStart = body[..<reissue.lowerBound].lastIndex(of: "\n").map { body.index(after: $0) } ?? body.startIndex
            let lineEnd = body[reissue.upperBound...].firstIndex(of: "\n") ?? body.endIndex
            #expect(body[lineStart..<lineEnd].contains("print("), "the grantReissueLines result must be printed")
            let prepared = try #require(body.range(of: "✓ matrix records prepared"))
            let returned = try #require(body.range(of: "return", range: reissue.upperBound..<body.endIndex))
            #expect(prepared.upperBound <= reissue.lowerBound, "the re-issue report must follow the success print")
            #expect(reissue.upperBound <= returned.lowerBound, "the re-issue report must precede successful completion")
        }
    }
}
