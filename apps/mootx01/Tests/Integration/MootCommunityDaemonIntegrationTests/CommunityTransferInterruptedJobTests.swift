// Pins the transfer fixture's interrupted-job status on load and on another restart.
// Integration: a real sidecar and coordinator share an in-memory GLK estate.
import AriaMCP
import Foundation
import Mootx01TestSupport
import Testing
import ServingLib

@Suite("CommunityTransfer interrupted jobs")
struct CommunityTransferInterruptedJobTests {
    private let jobID = "export-job-001"

    private func writeRunningJob(to scratch: TransferScratch) throws {
        let sidecar: [String: Any] = [
            "jobs": [jobID: [
                "kind": "export",
                "planToken": "00000000-0000-4000-8000-000000000001:0123456789abcdef",
                "stateKind": "running",
                "created": "2026-01-01T00:00:00Z",
                "destURL": scratch.destDirURL.absoluteString,
                "destFileName": "community-export.json",
                "scopeToken": "eligible-all",
                "processed": 3,
                "total": 8,
            ]],
        ]
        let data = try JSONSerialization.data(withJSONObject: sidecar)
        try data.write(to: scratch.layoutURL.appendingPathComponent("transfer-jobs.json"))
    }

    private func interruptedFixture() throws -> [String: JSONValue]? {
        let root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Contracts/community-1.1/fixtures/transfer.json")
        let fixture = try JSONValue.parse(Data(contentsOf: root))
        guard case .object(let document) = fixture,
              case .array(let cases) = document["cases"],
              let match = cases.first(where: { value in
                  guard case .object(let entry) = value else { return false }
                  return entry["id"] == .string("transfer-interrupted-waiting-stable-job")
              }),
              case .object(let entry) = match,
              case .object(let result) = entry["result"] else {
            Issue.record("Interrupted transfer fixture or its result is missing")
            return nil
        }
        return result
    }

    @Test("Running job is restored as interrupted waiting")
    func runningJobRestoresAsInterruptedWaiting() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        try writeRunningJob(to: scratch)
        guard let expected = try interruptedFixture() else { return }

        let coordinator = scratch.makeCoordinator()
        let actual = extractSC(await coordinator.jobStatus(jobID: jobID))
        #expect(actual == expected)
    }

    @Test("Interrupted waiting status survives another restart")
    func interruptedWaitingSurvivesAnotherRestart() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        try writeRunningJob(to: scratch)
        guard let expected = try interruptedFixture() else { return }

        let first = scratch.makeCoordinator()
        _ = await first.jobStatus(jobID: jobID)
        let second = scratch.makeCoordinator()
        let actual = extractSC(await second.jobStatus(jobID: jobID))
        #expect(actual == expected)
    }

    @Test("Saved waiting jobs require a reason and preserve it")
    func savedWaitingJobsRequireAndPreserveReason() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }

        let base: [String: Any] = [
            "kind": "export",
            "planToken": "00000000-0000-4000-8000-000000000001:0123456789abcdef",
            "created": "2026-01-01T00:00:00Z",
            "destURL": scratch.destDirURL.absoluteString,
            "destFileName": "community-export.json",
            "scopeToken": "eligible-all",
        ]
        var reasonless = base
        reasonless["stateKind"] = "waiting"
        var savedWaiting = reasonless
        savedWaiting["waitingReason"] = "job-interrupted"
        var unknown = base
        unknown["stateKind"] = "unrecognized"
        let sidecar = ["jobs": ["reasonless": reasonless, "saved": savedWaiting, "unknown": unknown]]
        let data = try JSONSerialization.data(withJSONObject: sidecar)
        try data.write(to: scratch.layoutURL.appendingPathComponent("transfer-jobs.json"))

        let coordinator = scratch.makeCoordinator()
        let reasonlessStatus = extractSC(await coordinator.jobStatus(jobID: "reasonless"))
        let savedStatus = extractSC(await coordinator.jobStatus(jobID: "saved"))
        let unknownStatus = extractSC(await coordinator.jobStatus(jobID: "unknown"))
        let expectedReasonless: [String: JSONValue] = [
            "outcome": .string("status"), "jobID": .string("reasonless"),
            "jobState": .object(["state": .string("failed"), "reason": .string("unexpected-failure")]),
        ]
        let expectedSaved: [String: JSONValue] = [
            "outcome": .string("status"), "jobID": .string("saved"),
            "jobState": .object(["state": .string("waiting"), "reason": .string("job-interrupted")]),
        ]
        let expectedUnknown: [String: JSONValue] = [
            "outcome": .string("status"), "jobID": .string("unknown"),
            "jobState": .object(["state": .string("failed"), "reason": .string("unexpected-failure")]),
        ]
        #expect(reasonlessStatus == expectedReasonless)
        #expect(savedStatus == expectedSaved)
        #expect(unknownStatus == expectedUnknown)
    }
}
