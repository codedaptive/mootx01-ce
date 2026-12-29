import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// The `scoring` argument on moot_memory_search fails CLOSED on an unknown
/// non-empty value: a client typo must not silently run the matrix-aware
/// pipeline. Absent keeps the documented default (matrixAware); an unknown
/// non-empty string throws invalidParams, matching the strict `ordering` decode.
///
/// ## What these tests prove
///   A. Unknown scoring throws invalidParams (fail-closed).
///   B. A known scoring value (raw) still succeeds; rrf and matrixAware are not separately covered.
///   C. Absent scoring keeps the documented default and succeeds.
@Suite("Scoring dispatch (P0-4 fail-closed)", .serialized)
struct ScoringDispatchTests {

    /// Build a ToolDispatcher wired to a fresh in-memory estate.
    private func makeDispatcher() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scoring-dispatch-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle)
    }

    @discardableResult
    private func fileMemory(
        content: String,
        location: String,
        dispatcher: ToolDispatcher
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string(location),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        return text.components(separatedBy: "\n").first?
            .replacingOccurrences(of: "filed memory ", with: "") ?? ""
    }

    // MARK: - A. Unknown scoring fails closed

    /// An unknown non-empty scoring value must throw invalidParams,
    /// not silently run matrixAware.
    @Test func unknownScoringThrowsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "scoring": .string("magicScore"),
                ])
            )
            Issue.record("Unknown scoring must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Unknown scoring must throw invalidParams; got code \(error.code)"
            )
        }
    }

    @Test func nullScoringThrowsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "scoring": .null,
                ])
            )
            Issue.record("scoring:null must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }

    @Test func nullFilterThrowsInvalidParams() async throws {
        let dispatcher = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "filter": .null,
                ])
            )
            Issue.record("filter:null must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }

    // MARK: - B. Known scoring still succeeds

    /// `scoring=raw` must be accepted as a known value and succeed end-to-end.
    @Test func knownScoringRawSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "scoring-raw-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("scoring-raw-test"),
                "scoring": .string("raw"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "scoring=raw must succeed")
    }

    /// `scoring=discriminative` must be accepted as a known value and
    /// succeed end-to-end through ToolDispatch → RecallDirector.
    @Test func knownScoringDiscriminativeSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "scoring-discriminative-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("scoring-discriminative-test"),
                "scoring": .string("discriminative"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "scoring=discriminative must succeed end-to-end")
    }

    // MARK: - C. Absent scoring defaults

    /// Omitting `scoring` (and `door`) routes through the A1 per-corpus
    /// DoorManifest and falls back to matrixAware when none is provisioned.
    /// Must succeed — only an unknown NON-EMPTY string errors.
    /// Full precedence: explicit door > explicit scoring > A1 manifest > matrixAware.
    @Test func absentScoringDefaultsAndSucceeds() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "absent-scoring-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("absent-scoring-test")])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "absent scoring must default to matrixAware and succeed")
    }

    /// Omitting `filter` finds unconfirmed memories — the default recall path
    /// must return freshly-filed drawers (confirmation state = unconfirmed).
    /// Regression guard: an explicit filter:unconfirmed is NOT needed; absent filter
    /// spans all confirmation states so new memories are always visible.
    @Test func omittedFilterFindsFreshUnconfirmedMemory() async throws {
        let dispatcher = try await makeDispatcher()
        try await fileMemory(content: "omitted-filter-unconfirmed-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("omitted-filter-unconfirmed-test")])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        // ARIA_MCP_INTERFACE.md §11.1: S1 header is "found N candidate memory/memories"
        #expect(text.contains("found 1 candidate memory"), "omitted filter must find fresh captures; got: \(text)")
    }
}
