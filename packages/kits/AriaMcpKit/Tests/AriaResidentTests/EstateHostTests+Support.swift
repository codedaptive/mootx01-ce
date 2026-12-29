// EstateHostTests+Support.swift: the harness the EstateHost suite's pieces share
// (see EstateHostTests.swift).

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaResident

extension EstateHostTests {

    // MARK: - Harness

    /// Whether the kit still answers for `handle`. A closed estate makes the
    /// public preference lookup throw `estateNotOpen`; an open estate answers.
    /// Any other error is not swallowed.
    func isOpen(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Bool {
        do {
            _ = try await kit.preferenceTable(for: handle)
            return true
        } catch GeniusLocusKitError.estateNotOpen {
            return false
        }
    }

    /// A dispatcher over `kit`, with `handle` as the default estate. `posture`
    /// is the serve posture; nil takes the environment twin, which is live.
    func makeDispatcher(
        _ kit: GeniusLocusKit,
        _ handle: EstateHandle,
        posture: EstatePosture? = nil
    ) -> ARIA_MCPDispatcher {
        ARIA_MCPDispatcher(
            info: .init(name: "estate-host-tests", version: "test"),
            tooling: ToolDispatcher(
                kit: kit, handle: handle, buildSerial: "test",
                serverIdentity: "estate-host-tests", environment: [:], posture: posture))
    }

    /// The resident configuration for composition tests. Port 0 and long
    /// cadences keep anything that is not refused from doing real work.
    func residentConfig() -> AriaResident.ResidentConfig {
        var config = AriaResident.ResidentConfig(
            port: 0, maxBodyBytes: 1 << 20, brainTickMs: 60_000,
            monitoringPollMs: 60_000, statsStorePath: nil)
        // Nil pool locations skip the pool reduce, so no host reads the platform pool.
        config.poolDirectory = nil
        config.poolTableArtifactURL = nil
        return config
    }

    /// Runs `body` and expects it to throw `expected`. Any other outcome fails.
    func expectRefused(_ expected: EstateHostError, _ body: () throws -> Void) {
        do {
            try body()
            Issue.record("expected \(expected) to be thrown")
        } catch let error as EstateHostError {
            #expect(error == expected)
        } catch {
            Issue.record("expected \(expected), got \(error)")
        }
    }

    /// The asynchronous form of `expectRefused`.
    func expectRefusedAsync(
        _ expected: EstateHostError,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("expected \(expected) to be thrown")
        } catch let error as EstateHostError {
            #expect(error == expected)
        } catch {
            Issue.record("expected \(expected), got \(error)")
        }
    }

    /// The sorted names in `directory`, used to show that a host wrote no file.
    func entries(in directory: URL) throws -> [String] {
        try FileManager.default.contentsOfDirectory(atPath: directory.path).sorted()
    }

    /// A `tools/call` reply reduced to what the contract compares. A JSON-RPC
    /// error carries a code and a message. A tool result carries its `isError`
    /// flag and the text of its first content block.
    struct Reply: Equatable {
        var errorCode: Int?
        var errorMessage: String?
        var isError: Bool
        var text: String?

        /// A reply is a refusal when it is a JSON-RPC error or a tool error result.
        var isRefusal: Bool { errorCode != nil || isError }
    }

    /// Sends `moot_memory_search` with `estate_id` through the v2 `tools/call`
    /// path and reduces the reply to a `Reply`.
    func searchReply(
        _ dispatcher: ARIA_MCPDispatcher,
        estateID: UUID
    ) async throws -> Reply {
        let request = JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: .object([
                "name": .string("moot_memory_search"),
                "arguments": .object([
                    "query": .string("anything"),
                    "estate_id": .string(estateID.uuidString),
                ]),
            ]))
        let reply = await dispatcher.handle(request)
        let response = try #require(reply)
        switch response.payload {
        case .error(let error):
            return Reply(errorCode: error.code, errorMessage: error.message,
                         isError: false, text: nil)
        case .result(let result):
            let object = result.objectValue
            return Reply(
                errorCode: nil, errorMessage: nil,
                isError: object?["isError"]?.boolValue ?? false,
                text: object?["content"]?.arrayValue?.first?
                    .objectValue?["text"]?.stringValue)
        }
    }

    /// A marker whose directory does not exist, so the marker write fails.
    func missingDirectoryMarkerURL() -> URL {
        ScratchDirectory.active
            .appendingPathComponent("no-such-directory", isDirectory: true)
            .appendingPathComponent("estate.pid")
    }

    /// The shared refusal text for an estate already served, both reasons.
    func servedOnce(_ uuid: UUID) -> String {
        "estate \(uuid.uuidString.lowercased()) is already served; an estate is served once"
    }
}
