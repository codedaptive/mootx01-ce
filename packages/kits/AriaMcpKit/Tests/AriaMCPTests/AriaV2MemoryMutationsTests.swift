// AriaV2MemoryMutationsTests.swift: the suite, strict request decoding, update
// mutation payloads, and the mutation lookup's UUID spellings.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

// Estate setup includes shared lower-kit initialization; serialize these fixtures
// so concurrent opens do not dominate each mutation test's runtime.
@Suite("ARIA v2 typed memory mutations", .serialized)
struct AriaV2MemoryMutationsTests {
    // Match the typed mutation service fixture clock.
    let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    @Test("strict requests reject unknown keys, self-links, and unsupported lower mutations")
    func rejectsInvalidRequests() throws {
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2WithdrawMemoryRequest(arguments: .object(["memory_id": .string(UUID().uuidString), "extra": .bool(true)]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2LinkMemoriesRequest(arguments: .object([
                "from_id": .string(UUID().uuidString), "to_id": .string(UUID().uuidString), "relationship": .string("unknown"),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2ReviewTunnelRequest(arguments: .object([
                "tunnel_id": .string(UUID().uuidString), "decision": .string("unknown"),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2ReviewTunnelRequest(arguments: .object([
                "tunnel_id": .string(UUID().uuidString), "decision": .string("endorse"),
                "reviewed_by": .string("forged-reviewer"),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2UpdateMemoryRequest(arguments: .object([
                "memory_id": .string(UUID().uuidString), "mutation": .string("confirm"), "content": .string("unsupported"),
            ]))
        }
    }

    @Test("update mutation payloads are finite, applicable, and lower-faithful")
    func updateMutationPayloadsMapOnlyToSupportedLowerKinds() throws {
        let memoryID = UUID().uuidString
        let cases: [([String: JSONValue], String)] = [
            (["memory_id": .string(memoryID), "mutation": .string("confirm")], "confirm"),
            (["memory_id": .string(memoryID), "mutation": .string("reject")], "reject"),
            (["memory_id": .string(memoryID), "mutation": .string("contest"), "note": .string("audit note")], "contest"),
            (["memory_id": .string(memoryID), "mutation": .string("resolve")], "resolve"),
            (["memory_id": .string(memoryID), "mutation": .string("supersede")], "supersede"),
            (["memory_id": .string(memoryID), "mutation": .string("revive")], "revive"),
            (["memory_id": .string(memoryID), "mutation": .string("accept")], "accept"),
            (["memory_id": .string(memoryID), "mutation": .string("set_subject"), "subject": .string("  Typed subject  ")], "set_subject"),
            (["memory_id": .string(memoryID), "mutation": .string("set_subject"), "subject": .string(" " + String(repeating: "x", count: 120))], "set_subject"),
            (["memory_id": .string(memoryID), "mutation": .string("correct_sensitivity"), "sensitivity": .string("restricted")], "correct_sensitivity"),
            (["memory_id": .string(memoryID), "mutation": .string("correct_exportability"), "exportability": .string("public")], "correct_exportability"),
        ]

        for (arguments, expectedLowerKind) in cases {
            let request = try AriaV2UpdateMemoryRequest(arguments: .object(arguments))
            #expect(lowerName(try request.lowerKind()) == expectedLowerKind)
            if case .setSubject(let subject) = try request.lowerKind() {
                #expect(subject == arguments["subject"]?.stringValue?.trimmingCharacters(in: .whitespacesAndNewlines))
            }
        }

        let note = try AriaV2UpdateMemoryRequest(arguments: .object([
            "memory_id": .string(memoryID), "mutation": .string("contest"), "note": .string("audit note"),
        ]))
        #expect(note.note == "audit note")

        let invalidArguments: [[String: JSONValue]] = [
            ["memory_id": .string(memoryID), "mutation": .string(" confirm ")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "subject": .string("inapplicable")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "sensitivity": .string("normal")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "exportability": .string("private")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "note": .string("ignored")],
            ["memory_id": .string(memoryID), "mutation": .string("set_subject")],
            ["memory_id": .string(memoryID), "mutation": .string("set_subject"), "subject": .string(String(repeating: "x", count: DrawerStore.subjectLengthContract + 1))],
            // 121 grapheme clusters (each e + combining accent = one cluster) is over the limit.
            ["memory_id": .string(memoryID), "mutation": .string("set_subject"), "subject": .string(String(repeating: "e\u{301}", count: 121))],
            ["memory_id": .string(memoryID), "mutation": .string("correct_sensitivity")],
            ["memory_id": .string(memoryID), "mutation": .string("correct_exportability")],
            ["memory_id": .string(memoryID), "mutation": .string("set_sensitivity"), "sensitivity": .string("normal")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "content": .string("unsupported")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "location": .string("unsupported")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "wing": .string("unsupported")],
            ["memory_id": .string(memoryID), "mutation": .string("confirm"), "event_time": .string("2026-09-08T00:00:00Z")],
        ]
        for arguments in invalidArguments {
            #expect(throws: JSONRPCError.self) {
                _ = try AriaV2UpdateMemoryRequest(arguments: .object(arguments))
            }
        }
    }

    @Test("mutation lookup preserves either physical UUID spelling")
    func mutationLookupAcceptsSwiftAndRustStorageSpellings() {
        // The mutation lookup reads every LocusID spelling and keeps the row whose
        // stored id has the target's LocusID.key, in the spelling it was stored.
        let memoryID = UUID(uuidString: "a0b1c2d3-e4f5-4678-9012-3456789abcde")!
        let key = LocusID.key(memoryID.uuidString)
        let spellings = LocusID.spellings(memoryID)
        #expect(spellings.contains(memoryID.uuidString))
        #expect(spellings.contains(memoryID.uuidString.lowercased()))
        #expect([memoryID.uuidString].first { LocusID.key($0) == key } == memoryID.uuidString)
        #expect([memoryID.uuidString.lowercased()].first { LocusID.key($0) == key } == memoryID.uuidString.lowercased())
    }

    private func lowerName(_ kind: MutationKind) -> String {
        switch kind {
        case .confirm: "confirm"
        case .reject: "reject"
        case .contest: "contest"
        case .resolve: "resolve"
        case .supersede: "supersede"
        case .revive: "revive"
        case .accept: "accept"
        case .setSubject: "set_subject"
        case .correctSensitivity: "correct_sensitivity"
        case .correctExportability: "correct_exportability"
        case .correctTrust: "correct_trust"
        }
    }
}
