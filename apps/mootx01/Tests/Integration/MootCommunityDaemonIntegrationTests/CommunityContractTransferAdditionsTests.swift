import Foundation
import Mootx01TestSupport
import Testing

@Suite
struct CommunityContractTransferAdditionsTests {
    private func contract() throws -> [String: Any] {
        let root: URL
        if let path = ProcessInfo.processInfo.environment["MOOT_CONTRACT_ROOT"] {
            root = URL(fileURLWithPath: path)
        } else {
            root = URL(fileURLWithPath: #filePath)
                .deletingLastPathComponent()
                .deletingLastPathComponent()
                .deletingLastPathComponent()
                .deletingLastPathComponent()
                .appendingPathComponent("Contracts/community-1.1")
        }
        let data = try Data(contentsOf: root.appendingPathComponent("contract.json"))
        return try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
    }

    private func validate(_ result: [String: Any], method: String) throws {
        let document = try contract()
        let endpoints = try #require(document["endpoints"] as? [[String: Any]])
        let endpoint = try #require(endpoints.first { $0["name"] as? String == method })
        let shape = try #require(endpoint["result"] as? String)
        try ShapeValidator(contract: document, digest: "").validate(result, shape: shape, path: "result")
    }

    @Test func exportPlanAcceptsDestinationExists() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "denied", "reason": "destination-exists"],
                         method: "moot_community_transfer_export_plan")
        }
    }

    @Test func exportDestinationAcceptsDestinationExists() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "denied", "reason": "destination-exists"],
                         method: "moot_community_transfer_export_destination")
        }
    }

    @Test func jobStatusAcceptsDestinationExists() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "status", "jobID": "export-job-001",
                          "jobState": ["state": "failed", "reason": "destination-exists"]],
                         method: "moot_community_transfer_job_status")
        }
    }

    @Test func contractVersionIsOnePointFour() throws {
        #expect(try contract()["contractVersion"] as? String == "1.4.0")
    }
}
