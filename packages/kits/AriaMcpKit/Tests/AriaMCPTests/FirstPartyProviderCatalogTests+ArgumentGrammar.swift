// FirstPartyProviderCatalogTests+ArgumentGrammar.swift: argument admission per contract version, review operations, and the fact-search review filter.
import Foundation
import ServingLib
import Testing
@testable import AriaMCP

extension FirstPartyProviderCatalogTests {
    @Test(arguments: [
        ("67e5504410b1426f9247bb680e5fe0c8", false),
        ("{67e55044-10b1-426f-9247-bb680e5fe0c8}", false),
        ("urn:uuid:67e55044-10b1-426f-9247-bb680e5fe0c8", false),
        ("67e55044-10b1-426f-9247-bb680e5fe0c\u{FF18}", false),
        ("67e55044-10b1-426f-9247-bb680e5fe0c8\u{0}trailing", false),
        ("67E55044-10B1-426F-9247-BB680E5FE0C8", true),
    ])
    func firstPartyCatalogRefusesNonHyphenatedUUIDSpellings(testCase: (String, Bool)) throws {
        let (input, accepted) = testCase
        if accepted {
            #expect(throws: Never.self, "UUID input: \(input.debugDescription)") {
                try FirstPartyProviderCatalog.validateArguments(
                    name: "moot_withdraw_memory", arguments: ["memory_id": .string(input)], contractVersion: "1.3.0")
            }
        } else {
            do {
                try FirstPartyProviderCatalog.validateArguments(
                    name: "moot_withdraw_memory", arguments: ["memory_id": .string(input)], contractVersion: "1.3.0")
                Issue.record("Expected UUID refusal for \(input.debugDescription)")
            } catch let error as JSONRPCError {
                #expect(error.code == -32602, "UUID input: \(input.debugDescription)")
                #expect(error.data?.objectValue == [
                    "code": .string("invalid_argument"), "path": .string("$.memory_id"),
                    "message": .string("Argument 'memory_id' must be a UUID string."),
                    "correction": .string("Provide a valid UUID; accepted input casing is normalized on output."),
                ], "UUID input: \(input.debugDescription)")
            }
        }
    }

    @Test func fixedSchemaAdmissionMatchesRecallAndKeystoneContracts() throws {
        try FirstPartyProviderCatalog.validateArguments(name: "moot_recall_precise", arguments: [
            "query": .string("lake path"), "limit": .integer(3), "filter": .string("exportable"),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_memory_search", arguments: [
            "query": .string("lake path"), "filter": .string("exportable"),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_fact_search", arguments: [
            "source_id_exact": .string(""), "subject_exact": .string("lake path"),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_lens_keystones", arguments: [
            "wing": .string("main"), "topK": .integer(3), "keystoneOnly": .bool(true),
        ])
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(name: "moot_file_memory", arguments: [
                "content": .string("x"), "subject": .string("x"), "location": .string("x"),
                "undeclared": .string("must fail before capture"),
            ])
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(name: "moot_recall_precise", arguments: [
                "query": .string("lake path"), "answer": .string("auto"),
            ])
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_recall_precise",
                arguments: ["query": .string("lake path"), "filter": .string("exportable")],
                contractVersion: FirstPartyProviderCatalog.legacyContractVersion)
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(name: "moot_memory_search", arguments: [
                "query": .string("lake path"), "filter": .string("currentlyBelieve"),
            ])
        }
        #expect(FirstPartyProviderCatalog.admittedContractVersion([
            "contract_version": .string(FirstPartyProviderCatalog.legacyContractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string(FirstPartyProviderCatalog.legacyCapabilityDigest),
        ]) == FirstPartyProviderCatalog.legacyContractVersion)
    }

    @Test func providerOnlyFactSelectorsDoNotWidenPublicV2Grammar() throws {
        try FirstPartyProviderCatalog.validateArguments(name: "moot_fact_search", arguments: [
            "source_id_exact": .string(""), "subject_exact": .string("lake path"),
        ])
        #expect(throws: JSONRPCError.self) {
            try AriaV2FactSearchRequest(arguments: .object([
                "source_id_exact": .string(""), "subject_exact": .string("lake path"),
            ]))
        }
    }

    @Test func nativeMutationGrammarIsAdvertisedWithoutLosingLegacyAliases() throws {
        let id = JSONValue.string("11111111-2222-3333-4444-555555555555")
        try FirstPartyProviderCatalog.validateArguments(name: "moot_update_memory", arguments: [
            "id": id, "mutation": .string("confirm"),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_withdraw_memory", arguments: ["id": id])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_erase_memory", arguments: [
            "id": id, "confirmed": .bool(true),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_confirm_memory", arguments: ["id": id])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_move_memory", arguments: [
            "id": id, "location": .string("new room"),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_review_tunnel", arguments: [
            "tunnel_id": id, "verdict": .string("accept"),
        ])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_retire_fact", arguments: ["id": id])

        // The exact 1.0 tuple keeps its original spellings and move requirement.
        try FirstPartyProviderCatalog.validateArguments(
            name: "moot_move_memory",
            arguments: ["memory_id": id, "wing": .string("main"), "room": .string("new room")],
            contractVersion: FirstPartyProviderCatalog.legacyContractVersion)
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_move_memory",
                arguments: ["id": id, "location": .string("new room")],
                contractVersion: FirstPartyProviderCatalog.legacyContractVersion)
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(name: "moot_update_memory", arguments: [
                "id": id, "memory_id": id, "mutation": .string("confirm"),
            ])
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(name: "moot_erase_memory", arguments: [
                "id": id, "confirmed": .bool(false),
            ])
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(name: "moot_review_tunnel", arguments: [
                "tunnel_id": id, "verdict": .string("accept"), "decision": .string("accept"),
            ])
        }
    }

    @Test func legacyTuplesAreAdmittedAndCannotSendTheExportableSelector() throws {
        #expect(FirstPartyProviderCatalog.contractVersion == "1.3.0")
        #expect(FirstPartyProviderCatalog.admittedContractVersion([
            "contract_version": .string("1.2.0"),
            "aria_supported_version": .string("v2"),
            "capability_digest": .string("7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06"),
        ]) == "1.2.0")
        let prior: [String: JSONValue] = [
            "contract_version": .string("1.1.0"),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string("3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e"),
        ]
        #expect(FirstPartyProviderCatalog.admittedContractVersion(prior) == "1.1.0")
        let legacy: [String: JSONValue] = [
            "contract_version": .string(FirstPartyProviderCatalog.legacyContractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string(FirstPartyProviderCatalog.legacyCapabilityDigest),
        ]
        #expect(FirstPartyProviderCatalog.admittedContractVersion(legacy) == FirstPartyProviderCatalog.legacyContractVersion)

        let unfiltered: [String: JSONValue] = ["wing": .string("main")]
        try FirstPartyProviderCatalog.validateArguments(
            name: "moot_memory_list", arguments: unfiltered, contractVersion: "1.1.0")
        let exportable: [String: JSONValue] = ["wing": .string("main"), "filter": .string("exportable")]
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_memory_list", arguments: exportable, contractVersion: "1.1.0")
        }
        #expect(throws: JSONRPCError.self) {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_memory_list", arguments: exportable,
                contractVersion: FirstPartyProviderCatalog.legacyContractVersion)
        }
        try FirstPartyProviderCatalog.validateArguments(
            name: "moot_memory_list", arguments: exportable, contractVersion: "1.2.0")
    }

    @Test func providerReviewCapabilitiesAndSchemas() throws {
        #expect(FirstPartyProviderCatalog.capabilities == [
            "memory.capture", "memory.read", "memory.mutate", "memory.connect", "connection.read",
            "fact.capture", "fact.read", "fact.review", "fact.retire", "journal.read", "recall.precise",
            "cognition.review", "estate.inspect",
        ])
        let review = try #require(FirstPartyProviderCatalog.registry.operation(named: "moot_review_fact"))
        #expect(review.identity.rawValue == "first_party_fact_review")
        #expect(review.effect.rawValue == "write")
        let reviewSchema = try #require(review.inputSchema.objectValue)
        let properties = try #require(reviewSchema["properties"]?.objectValue)
        #expect(Set(properties.keys) == Set(["fact_id", "decision", "note"]))
        #expect(Set((reviewSchema["required"]?.arrayValue ?? []).compactMap(\.stringValue)) == Set(["fact_id", "decision"]))
        #expect(properties["fact_id"]?.objectValue?["format"] == .string("uuid"))
        #expect(properties["decision"]?.objectValue?["enum"] == .array([.string("accept"), .string("decline")]))
        #expect(properties["note"]?.objectValue?["type"] == .string("string"))
        #expect(reviewSchema["additionalProperties"] == .bool(false))
        let proposals = try #require(FirstPartyProviderCatalog.registry.operation(named: "moot_connection_proposals"))
        #expect(proposals.identity.rawValue == "first_party_connection_proposals")
        #expect(proposals.effect.rawValue == "read")
        let schema = try #require(proposals.inputSchema.objectValue)
        let proposalProperties = try #require(schema["properties"]?.objectValue)
        #expect(Set(proposalProperties.keys) == Set(["limit"]))
        #expect(proposalProperties["limit"]?.objectValue?["type"] == .string("integer"))
        #expect(proposalProperties["limit"]?.objectValue?["minimum"] == .integer(1))
        #expect((schema["required"]?.arrayValue ?? []).isEmpty)
        #expect(schema["additionalProperties"] == .bool(false))
    }

    @Test func providerReviewArgumentsEnforceDeclaredGrammar() throws {
        let id = JSONValue.string("11111111-2222-3333-4444-555555555555")
        try FirstPartyProviderCatalog.validateArguments(name: "moot_review_fact", arguments: ["fact_id": id, "decision": .string("accept")])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_review_fact", arguments: ["fact_id": id, "decision": .string("decline"), "note": .string("wrong")])
        let invalid: [[String: JSONValue]] = [
            ["decision": .string("accept")], ["fact_id": id],
            ["fact_id": id, "decision": .string("reject")],
            ["id": id, "decision": .string("accept")],
            ["fact_id": id, "verdict": .string("accept")],
            ["fact_id": id, "decision": .string("accept"), "estate_id": id],
        ]
        for arguments in invalid {
            #expect(throws: JSONRPCError.self) {
                try FirstPartyProviderCatalog.validateArguments(name: "moot_review_fact", arguments: arguments)
            }
        }
        try FirstPartyProviderCatalog.validateArguments(name: "moot_connection_proposals", arguments: [:])
        try FirstPartyProviderCatalog.validateArguments(name: "moot_connection_proposals", arguments: ["limit": .integer(1)])
        let invalidProposals: [[String: JSONValue]] = [["limit": .integer(0)], ["estate_id": id], ["limit": .string("1")]]
        for arguments in invalidProposals {
            #expect(throws: JSONRPCError.self) {
                try FirstPartyProviderCatalog.validateArguments(name: "moot_connection_proposals", arguments: arguments)
            }
        }
    }

    @Test func olderVersionsRefuseNewOperationsBeforeSchemaValidation() throws {
        for version in ["1.0.0", "1.1.0", "1.2.0"] {
            for name in ["moot_review_fact", "moot_connection_proposals"] {
                do {
                    try FirstPartyProviderCatalog.validateArguments(name: name, arguments: [:], contractVersion: version)
                    Issue.record("\(version) must refuse \(name)")
                } catch let error as JSONRPCError {
                    let message = "\(name) requires FirstPartyProvider 1.3.0"
                    #expect(error.code == -32602)
                    #expect(error.message == message)
                    #expect(error.data?.objectValue == [
                        "code": .string("invalid_argument"), "path": .string("$"),
                        "message": .string(message),
                        "correction": .string("Send contract_version 1.3.0 to call \(name)."),
                    ])
                }
            }
        }
    }

    @Test func factSearchReviewFilterIsAdvertisedAsOptionalEnum() throws {
        let operation = try #require(FirstPartyProviderCatalog.registry.operation(named: "moot_fact_search"))
        let schema = try #require(operation.inputSchema.objectValue)
        let filter = schema["properties"]?.objectValue?["filter"]?.objectValue
        #expect(filter?["type"] == .string("string"))
        #expect(Set((filter?["enum"]?.arrayValue ?? []).compactMap(\.stringValue)) == Set(["provisional", "accepted"]))
        #expect(filter?["enum"]?.arrayValue?.count == 2)
        #expect((schema["required"]?.arrayValue ?? []).contains(.string("filter")) == false)
    }

    @Test(arguments: ["provisional", "accepted"])
    func currentTupleAdmitsFactSearchReviewFilter(filter: String) {
        #expect(throws: Never.self) {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_fact_search", arguments: ["filter": .string(filter)], contractVersion: "1.3.0")
        }
    }

    @Test func currentTupleRefusesUnknownFactSearchReviewFilter() throws {
        do {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_fact_search", arguments: ["filter": .string("pending")], contractVersion: "1.3.0")
            Issue.record("pending is not a review-state filter")
        } catch let error as JSONRPCError {
            #expect(error.code == -32602)
            #expect(error.data?.objectValue?["code"] == .string("invalid_argument"))
            #expect(error.data?.objectValue?["path"] == .string("$.filter"))
            #expect(error.data?.objectValue?["allowed"] == .array([.string("accepted"), .string("provisional")]))
        }
    }

    @Test(arguments: ["1.2.0", "1.1.0", "1.0.0"])
    func olderTupleRefusesFactSearchReviewFilter(version: String) throws {
        do {
            try FirstPartyProviderCatalog.validateArguments(
                name: "moot_fact_search", arguments: ["filter": .string("provisional")], contractVersion: version)
            Issue.record("\(version) must refuse the review-state filter")
        } catch let error as JSONRPCError {
            #expect(error.code == -32602)
            #expect(error.data?.objectValue == [
                "code": .string("invalid_argument"), "path": .string("$.filter"),
                "message": .string("filter on moot_fact_search requires FirstPartyProvider 1.3.0"),
                "correction": .string("Send contract_version 1.3.0 to use the review-state filter."),
            ])
        }
    }
}
