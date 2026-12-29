// AriaV2ArgumentErrorParityTests.swift
//
// Argument and unknown-tool errors through the live v2 dispatcher, against the
// shared fixture Tests/Conformance/aria_v2_argument_error_parity.json. Each
// case names a tools/call (tool, arguments) and what a client receives: the
// JSON-RPC error (code, top-level message, and the structured data: code,
// path, message, allowed, correction), or for an argument rejected after
// decode, the refusal's structuredContent.error. The fixture covers a bad,
// null or missing value on the set tools and moot_monitoring_set, unknown keys
// on other tools, UUID spellings (hyphenated either case accepted; simple,
// braced and urn refused), a malformed event-window bound, and an unknown
// tool name. The Rust port asserts the same file value for value.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 argument error parity fixture", .serialized)
struct AriaV2ArgumentErrorParityTests {

    private func makeDispatcher() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-argument-error-parity")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_VAULT": "1"])
    }

    private func fixtureCases() throws -> [JSONValue] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/aria_v2_argument_error_parity.json")
            .standardizedFileURL
        return try JSONValue.parse(Data(contentsOf: url)).objectValue?["cases"]?.arrayValue ?? []
    }

    @Test("every fixture call is answered with the fixture's JSON-RPC error")
    func fixtureErrorsMatch() async throws {
        let dispatcher = try await makeDispatcher()
        let cases = try fixtureCases()
        #expect(cases.count >= 22)
        for entry in cases {
            let object = entry.objectValue ?? [:]
            let label = object["label"]?.stringValue ?? "?"
            let tool = object["tool"]?.stringValue ?? ""
            let expected = object["error"]?.objectValue ?? [:]
            do {
                let result = try await dispatcher.dispatch(name: tool, arguments: object["arguments"] ?? .object([:]))
                guard let refusal = object["refusal"] else {
                    Issue.record("\(label) (\(tool)) must be refused with a JSON-RPC error; got \(result)")
                    continue
                }
                #expect(result.objectValue?["isError"] == .bool(true), "\(label): isError")
                #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == refusal, "\(label): refusal \(result)")
            } catch let error as JSONRPCError {
                #expect(object["refusal"] == nil, "\(label): expected a refusal, got a JSON-RPC error")
                #expect(Int64(error.code) == expected["code"]?.integerValue, "\(label): code")
                #expect(error.message == expected["message"]?.stringValue, "\(label): message \(error.message)")
                #expect(error.data == expected["data"], "\(label): data \(String(describing: error.data))")
            }
        }
    }

    /// The decoder's own unknown-tool error (`AriaSurfaceDecoder.decode`'s
    /// default arm), which the fixture cannot reach through the dispatcher
    /// (`ToolProjection.admitsDispatch` refuses an unknown name first): the
    /// name is capped at 64 scalars plus an ellipsis.
    @Test("the surface decoder's unknown-tool error caps the echoed name")
    func decoderUnknownToolIsCapped() {
        let name = String(repeating: "t", count: 100)
        do {
            _ = try AriaSurfaceDecoder.decode(name: name, arguments: [:])
            Issue.record("an unknown tool must not decode")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.methodNotFound)
            #expect(error.message == "Unknown tool: " + String(repeating: "t", count: 64) + "…")
        } catch {
            Issue.record("unexpected error \(error)")
        }
    }
}
