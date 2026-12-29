// Pins existing export destinations and entries appearing after planning.
// Integration: the coordinator, estate and destination filesystem are real.
import AriaMCP
import Foundation
import GeniusLocusKit
import LocusKit
import MootCommunityDaemon
import Mootx01TestSupport
import Testing
import ServingLib

@Suite("CommunityTransfer destination exists")
struct CommunityTransferDestinationExistsTests {
    private let fileBytes = Data("existing destination contents".utf8)
    private let linkDestination = "missing-target"

    private func createEntry(_ kind: String, at url: URL) throws {
        switch kind {
        case "file": try fileBytes.write(to: url)
        case "directory": try FileManager.default.createDirectory(at: url, withIntermediateDirectories: false)
        case "danglingSymlink":
            try FileManager.default.createSymbolicLink(atPath: url.path, withDestinationPath: linkDestination)
        default: Issue.record("Unknown entry kind: \(kind)")
        }
    }

    private func checkEntry(_ kind: String, at url: URL) throws {
        let type = try FileManager.default.attributesOfItem(atPath: url.path)[.type] as? FileAttributeType
        switch kind {
        case "file":
            #expect(type == .typeRegular)
            #expect(try Data(contentsOf: url) == fileBytes)
        case "directory": #expect(type == .typeDirectory)
        case "danglingSymlink":
            #expect(type == .typeSymbolicLink)
            #expect(try FileManager.default.destinationOfSymbolicLink(atPath: url.path) == linkDestination)
        default: Issue.record("Unknown entry kind: \(kind)")
        }
    }

    // The "unknown" row: an existing entry is denied before the scope token is judged.
    @Test(arguments: [
        ("file", "eligible-all"), ("directory", "eligible-all"), ("danglingSymlink", "eligible-all"),
        ("directory", "unknown"),
    ])
    func exportPlanDeniesExistingEntry(kind: String, scopeToken: String) async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let target = scratch.destDirURL.appendingPathComponent("export.json")
        try createEntry(kind, at: target)
        let result = try #require(extractSC(await scratch.makeCoordinator().exportPlan(
            bookmark: Data(scratch.destDirURL.absoluteString.utf8),
            fileName: "export.json", scopeToken: scopeToken,
            now: testNow
        )))
        #expect(result == ["outcome": .string("denied"), "reason": .string("destination-exists")])
        try checkEntry(kind, at: target)
    }

    @Test(arguments: ["file", "directory", "danglingSymlink"])
    func exportDestinationDeniesExistingEntry(kind: String) async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let target = scratch.destDirURL.appendingPathComponent("export.json")
        try createEntry(kind, at: target)
        let coordinator = scratch.makeCoordinator()
        let bookmark = Data(scratch.destDirURL.absoluteString.utf8)
        let result = try #require(extractSC(await coordinator.exportDestination(bookmark: bookmark, fileName: "export.json")))
        #expect(result == ["outcome": .string("denied"), "reason": .string("destination-exists")])
        try checkEntry(kind, at: target)
        let free = try #require(extractSC(await coordinator.exportDestination(bookmark: bookmark, fileName: "free.json")))
        #expect(free == ["outcome": .string("selected")])
        let invalid = try #require(extractSC(await coordinator.exportDestination(bookmark: bookmark, fileName: ".")))
        #expect(invalid == ["outcome": .string("selected")])
    }

    @Test(arguments: ["file", "danglingSymlink"])
    func exportJobFailsWhenEntryAppearsAfterPlan(kind: String) async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coordinator = scratch.makeCoordinator()
        _ = try await scratch.kit.capture(
            scratch.handle,
            CaptureFrame(content: "Exportable destination recheck record", channel: .typed, room: "inbox",
                         latticeAnchor: .udc("001"), addedBy: "test", embeddingModelID: "test",
                         exportability: .public_),
            now: transferDrawerCaptureInstant
        )
        let result = try #require(extractSC(await coordinator.exportPlan(
            bookmark: Data(scratch.destDirURL.absoluteString.utf8),
            fileName: "export.json", scopeToken: "eligible-all",
            now: transferDrawerCaptureInstant
        )))
        #expect(result["outcome"] == .string("planned"))
        guard case .object(let plan) = result["plan"], case .string(let token) = plan["planToken"] else {
            Issue.record("Missing export plan or token for \(kind)")
            return
        }
        try #require(plan["executionPermitted"] == .bool(true))
        let target = scratch.destDirURL.appendingPathComponent("export.json")
        try createEntry(kind, at: target)
        let execution = try #require(extractSC(await coordinator.exportExecute(planToken: token, now: transferDrawerCaptureInstant)))
        #expect(execution["outcome"] == .string("submitted"))
        guard case .string(let jobID) = execution["jobID"] else {
            Issue.record("Missing export job ID for \(kind)")
            return
        }
        let deadline = ContinuousClock.now.advanced(by: .seconds(10))
        var jobState: [String: JSONValue]?
        while ContinuousClock.now < deadline {
            let status = extractSC(await coordinator.jobStatus(jobID: jobID))
            if case .object(let state) = status?["jobState"], case .string(let name) = state["state"],
               name == "completed" || name == "failed" || name == "cancelled" {
                jobState = state
                break
            }
            await Task.yield()
        }
        let terminal = try #require(jobState, "Export job timed out for \(kind)")
        #expect(terminal == ["state": .string("failed"), "reason": .string("destination-exists")])
        try checkEntry(kind, at: target)
    }
}
