// CommunityTransferTests+Execute.swift
//
// importExecute and exportExecute commit and write what the plan promised (CORE-07 transfer).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import Mootx01TestSupport
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

extension CommunityTransferTests {

    // MARK: - importExecute commits exactly estimatedTransferCount records

    @Test("D1-T6: importExecute commits exactly estimatedTransferCount records")
    func importExecuteCommitsExactCount() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        let seedURL = try scratch.writeSeedFile(recordCount: 4, prefix: "import-t6")
        let planResult = await coord.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: testNow)
        #expect(structuredField(planResult, "outcome") == "planned")
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing"); return
        }

        let countBefore = try await estateDrawerCount(scratch.kit, scratch.handle)

        let execResult = await coord.importExecute(planToken: planToken, now: testNow)
        #expect(structuredField(execResult, "outcome") == "submitted")
        guard let jobID = extractJobID(execResult) else {
            Issue.record("jobID missing from submitted response"); return
        }

        guard let finalState = await pollJobToCompletion(coord: coord, jobID: jobID) else {
            Issue.record("Import job timed out"); return
        }
        #expect(finalState == "completed", "Import job ended in \(finalState)")

        let countAfter = try await estateDrawerCount(scratch.kit, scratch.handle)
        #expect(countAfter - countBefore == 4,
                "Expected +4 records, got +\(countAfter - countBefore)")
    }

    // MARK: - exportExecute writes MOOT JSON output file

    @Test("D1-T9: exportExecute writes a parseable MOOT JSON output file")
    func exportExecuteWritesFile() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Exportable content for export test",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )

        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)
        let fileName = "estate-export-\(UUID().uuidString).json"

        let planResult = await coord.exportPlan(
            bookmark: dirBookmark, fileName: fileName, scopeToken: "eligible-all",
            now: transferDrawerCaptureInstant
        )
        #expect(structuredField(planResult, "outcome") == "planned")
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing"); return
        }

        let execResult = await coord.exportExecute(planToken: planToken, now: transferDrawerCaptureInstant)
        #expect(structuredField(execResult, "outcome") == "submitted")
        guard let jobID = extractJobID(execResult) else {
            Issue.record("jobID missing"); return
        }

        guard let finalState = await pollJobToCompletion(coord: coord, jobID: jobID) else {
            Issue.record("Export job timed out"); return
        }
        #expect(finalState == "completed", "Export ended in \(finalState)")

        let outputURL = scratch.destDirURL.appendingPathComponent(fileName)
        #expect(FileManager.default.fileExists(atPath: outputURL.path),
                "Output file not found at \(outputURL.path)")
        let data = try Data(contentsOf: outputURL)
        let parsed = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        #expect(parsed != nil, "Output is not valid JSON")
        let hasStructure = parsed?["entries"] != nil
            || parsed?["records"] != nil
            || parsed?["format_version"] != nil
        #expect(hasStructure, "Output JSON missing expected MOOT JSON keys")
    }
}
