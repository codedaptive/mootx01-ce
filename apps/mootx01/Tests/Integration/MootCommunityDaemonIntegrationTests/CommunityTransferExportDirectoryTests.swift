// Pins revocation when an export directory is removed or replaced after planning.
// Integration: the coordinator and destination filesystem are real.
import AriaMCP
import Foundation
import GeniusLocusKit
import LocusKit
import MootCommunityDaemon
import Mootx01TestSupport
import Testing
import ServingLib

@Suite("CommunityTransfer export directory")
struct CommunityTransferExportDirectoryTests {
    @Test("Export rechecks its granted directory", arguments: ["removed", "symlinked", "file"])
    func exportRejectsChangedDirectory(change: String) async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(
                content: "Exportable directory recheck record",
                channel: .typed, room: "inbox",
                latticeAnchor: .udc("001"),
                addedBy: "test", embeddingModelID: "test",
                exportability: .public_
            ),
            now: transferDrawerCaptureInstant
        )

        let result = await coord.exportPlan(
            bookmark: Data(scratch.destDirURL.absoluteString.utf8),
            fileName: "export.json", scopeToken: "eligible-all",
            now: transferDrawerCaptureInstant
        )
        let planContent = try #require(extractSC(result))
        #expect(planContent["outcome"] == .string("planned"))
        guard case .object(let plan) = planContent["plan"],
              case .string(let planToken) = plan["planToken"] else {
            Issue.record("Missing export plan or token for \(change)")
            return
        }
        try #require(plan["executionPermitted"] == .bool(true))

        let target = scratch.layoutURL.appendingPathComponent("symlink-target", isDirectory: true)
        let fileBytes = Data("unchanged destination file".utf8)
        try FileManager.default.removeItem(at: scratch.destDirURL)
        if change == "symlinked" {
            try FileManager.default.createDirectory(at: target, withIntermediateDirectories: false)
            try FileManager.default.createSymbolicLink(at: scratch.destDirURL, withDestinationURL: target)
        } else if change == "file" {
            try fileBytes.write(to: scratch.destDirURL)
        }

        let execution = try #require(extractSC(await coord.exportExecute(planToken: planToken, now: transferDrawerCaptureInstant)))
        #expect(execution["outcome"] == .string("submitted"))
        guard case .string(let jobID) = execution["jobID"] else {
            Issue.record("Missing export job ID for \(change)")
            return
        }

        let deadline = ContinuousClock.now.advanced(by: .seconds(10))
        var jobState: [String: JSONValue]?
        while ContinuousClock.now < deadline {
            let status = extractSC(await coord.jobStatus(jobID: jobID))
            if case .object(let state) = status?["jobState"],
               case .string(let name) = state["state"],
               name == "completed" || name == "failed" || name == "cancelled" {
                jobState = state
                break
            }
            await Task.yield()
        }
        let terminal = try #require(jobState, "Export job timed out for \(change)")
        #expect(terminal["state"] == .string("failed"), "\(change)")
        #expect(terminal["reason"] == .string("permission-revoked"), "\(change)")
        if change == "removed" {
            #expect(!FileManager.default.fileExists(atPath: scratch.destDirURL.path), "removed")
        } else if change == "symlinked" {
            #expect(try FileManager.default.contentsOfDirectory(atPath: target.path).isEmpty, "symlinked")
        } else {
            #expect(try Data(contentsOf: scratch.destDirURL) == fileBytes, "file")
        }
    }
}
