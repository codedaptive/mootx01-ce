// FdcCaptureTests+ErrorsAndAliases.swift: MCP-boundary error messages are actionable English, and reviewed computing aliases survive the capture seam.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension FdcCaptureTests {

    // MARK: - error messages are actionable English, not Swift type names

    /// Filing a memory with an empty `location` string must produce a tool-level
    /// error whose message contains the failing reason ("room must not be empty")
    /// and does NOT contain internal Swift or LocusKit type-chain names.
    /// The Swift port surfaces the error via `LocusKitError.localizedDescription`
    /// or a structured catch — verify neither form leaks type names.
    @Test func emptyLocationProducesActionableError() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()

        // In v2 the decoder validates location before dispatch and throws JSONRPCError
        // for an empty value. The message must be actionable without leaking type-chains.
        do {
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content":  .string("some content"),
                    "subject":  .string("some content"),
                    "location": .string(""),  // empty room — validator rejects this
                ])
            )
            #expect(isError(result), "empty location must produce a tool-level error; got: \(result)")
            let msg = text(of: result)
            #expect(!msg.contains("UnderlyingEstateFailure"),
                "error message must not leak 'UnderlyingEstateFailure'; got: \(msg)")
            #expect(!msg.contains("VerbDispatchError"),
                "error message must not leak 'VerbDispatchError'; got: \(msg)")
            #expect(!msg.contains("LocusKitError"),
                "error message must not leak 'LocusKitError'; got: \(msg)")
            #expect(msg.contains("must not be empty") || msg.contains("empty"),
                "error message must describe the failing condition; got: \(msg)")
        } catch let error as JSONRPCError {
            // v2 decoder threw before dispatch — still actionable English.
            let msg = error.message
            #expect(!msg.contains("UnderlyingEstateFailure"),
                "thrown error must not leak 'UnderlyingEstateFailure'; got: \(msg)")
            #expect(!msg.contains("VerbDispatchError"),
                "thrown error must not leak 'VerbDispatchError'; got: \(msg)")
            #expect(!msg.contains("LocusKitError"),
                "thrown error must not leak 'LocusKitError'; got: \(msg)")
            #expect(msg.contains("must not be empty") || msg.contains("empty"),
                "thrown error must describe the failing condition; got: \(msg)")
        }
    }

    // MARK: - Reviewed relative-index aliases

    /// Reviewed computing aliases must survive the capture seam instead of
    /// allowing historical article terms to select an unrelated code.
    ///
    /// Examples of the failure this guards against (raw-scoring tie-break accidents):
    ///   "computer software programming" → UDC 235 (angels/devotional) WRONG
    ///   "network protocol internet"     → UDC 621.2 (hydraulic engineering) WRONG
    ///
    /// The shared FDC fixture pins both phrases to code 004.
    @Test func reviewedComputingAliasesSurviveCapture() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        let highFrequencyItems = [
            ("computer software programming and information science",
             "cs-room"),
            ("internet network protocol server client communication system",
             "net-room"),
        ]

        for (content, location) in highFrequencyItems {
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content":  .string(content),
                    "subject":  .string(String(content.prefix(120))),
                    "location": .string(location),
                ])
            )
            #expect(!isError(result), "file_memory must succeed for high-frequency content; got: \(result)")
        }

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [], hydrationLevel: .structured, limit: nil, ordering: .byEventTimeDesc),
            now: now
        )

        #expect(drawers.count == highFrequencyItems.count, "one drawer per filed item")

        for drawer in drawers {
            let udc = drawer.udcCode
            #expect(
                udc == "004",
                "reviewed computing aliases must survive capture; got: '\(udc)'"
            )
        }
    }
}
