// SubjectSurfaceTests+SetSubject.swift: moot_update_memory set_subject trimming, length and whitespace refusals, and a subject-bearing filing.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SubjectSurfaceTests {

    // MARK: - 2. setSubject round-trip

    private func liveUpdateSubjectReply(
        tooling: ToolDispatcher, memoryID: String, subject: String
    ) async throws -> JSONRPCResponse {
        let server = ARIA_MCPDispatcher(
            info: .init(name: "subject-surface-tests", version: "test"), tooling: tooling)
        return try #require(await server.handle(JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: .object([
                "name": .string("moot_update_memory"),
                "arguments": .object([
                    "memory_id": .string(memoryID), "mutation": .string("set_subject"),
                    "subject": .string(subject),
                ]),
            ]))))
    }

    @Test func setSubjectTrimsPaddingBeforeAccepting120Clusters() async throws {
        let subject = String(repeating: "e\u{0301}", count: 120)
        #expect(subject.count == 120)
        #expect(subject.unicodeScalars.count == 240)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-trim-120"))
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        let id = try await captureWithoutSubject(
            kit: kit, handle: handle, content: "needs a trimmed subject", room: "subject-tests")
        let reply = try await liveUpdateSubjectReply(
            tooling: tooling, memoryID: id, subject: " \t\n" + subject + "\r\n ")
        guard case .result(let updated) = reply.payload else {
            Issue.record("120 clusters with padding must be accepted; got: \(reply)")
            return
        }
        #expect(!isError(updated))
        let fetched = try await tooling.dispatch(
            name: "moot_memory_get", arguments: .object(["memory_id": .string(id)]))
        #expect(!isError(fetched))
        let rows = try #require(fetched.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["memories"]?.arrayValue)
        #expect(rows.count == 1)
        #expect(rows.first?.objectValue?["subject"]?.stringValue == subject)
    }

    @Test func setSubjectRefuses121ClustersAfterTrimming() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-trim-121"))
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        let id = try await captureWithoutSubject(
            kit: kit, handle: handle, content: "needs a subject", room: "subject-tests")
        let reply = try await liveUpdateSubjectReply(
            tooling: tooling, memoryID: id,
            subject: " \t\n" + String(repeating: "e\u{0301}", count: 121) + "\r\n ")
        guard case .error(let error) = reply.payload else {
            Issue.record("121 trimmed clusters must be a JSON-RPC error")
            return
        }
        #expect(error.code == -32602)
        #expect(error.data?.objectValue?["path"]?.stringValue == "$.subject")
        #expect(error.message == "Argument 'subject' exceeds the subject length contract.")
    }

    @Test func setSubjectRefusesWhitespaceOnly() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-trim-empty"))
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        let id = try await captureWithoutSubject(
            kit: kit, handle: handle, content: "needs a subject", room: "subject-tests")
        let reply = try await liveUpdateSubjectReply(
            tooling: tooling, memoryID: id, subject: " \t\r\n ")
        guard case .error(let error) = reply.payload else {
            Issue.record("whitespace-only subject must be a JSON-RPC error")
            return
        }
        #expect(error.code == -32602)
        #expect(error.data?.objectValue?["path"]?.stringValue == "$.subject")
        #expect(error.message == "Argument 'subject' must not be empty.")
    }

    /// setSubject oversize: arg names are memory_id and set_subject.
    /// The decoder validates subject length and throws JSONRPCError before dispatch.
    @Test func setSubjectOversizeReturnsContractError() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-setsubject-oversize"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let id = try await captureWithoutSubject(
            kit: kit, handle: handle, content: "needs a subject", room: "subject-tests")
        let oversize = String(repeating: "y", count: DrawerStore.subjectLengthContract + 1)
        // Arg names: memory_id, mutation set_subject.
        // The decoder validates subject length and throws JSONRPCError before dispatch.
        do {
            let result = try await dispatcher.dispatch(
                name: "moot_update_memory",
                arguments: .object([
                    "memory_id": .string(id),
                    "mutation": .string("set_subject"),
                    "subject": .string(oversize),
                ]))
            guard case let .object(obj) = result,
                  obj["isError"]?.boolValue == true,
                  case let .array(content)? = obj["content"],
                  case let .object(first)? = content.first,
                  case let .string(errorText)? = first["text"]
            else {
                Issue.record("oversize setSubject must return isError:true result, got: \(result)")
                return
            }
            #expect(errorText.contains("subject"), "error must mention subject; got: \(errorText)")
        } catch let error as JSONRPCError {
            // v2 decoder caught this before dispatch — still a subject-contract error.
            #expect(error.message.contains("subject"),
                "error must mention subject contract; got: \(error.message)")
        }
    }

    @Test func fileMemoryWithSubjectSucceeds() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-happy"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("The quarterly planning meeting moved to Thursday."),
                "subject": .string("Quarterly planning moved to Thursday."),
                "location": .string("subject-tests"),
            ]))
        #expect(text(of: result).contains("filed memory"))
    }
}
