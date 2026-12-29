// SignalOnlyAriaProductTests+Authorization.swift: a missing selected provider, and server authorization that a request cannot bypass.

import AriaMCPWire
import ContextDistillLib
import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import Testing
@testable import AriaMCP

extension SignalOnlyAriaProductTests {
    @Test("missing selected provider returns the zero-result summary without fallback")
    func missingSelectedProviderSummary() async throws {
        let seed = try await seed(registerCorpus: false)
        let response = try await service(seed, authorization: .inWing("Engineering")).execute(
            tool: "moot_recall_shaped", arguments: arguments(seed))
        let selectedData = try data(response)
        #expect(selectedData["items"] == .array([]))
        let receipt = try #require(selectedData["readReceipt"]?.objectValue)
        #expect(receipt["availability"] == .string("missing"))
        #expect(receipt["fallback"] == .string("none"))
        #expect(try compactText(response) == "Returned 0 selected signal result(s).")
        try await seed.kit.close(seed.handle)
    }

    @Test("server authorization excludes a private wing and a denied source within an allowed wing")
    func authorityFilterCannotBeBypassed() async throws {
        let seed = try await seed()
        let privateSource = try #require(seed.fixture.sources.first { $0.key == "out-of-scope" })
        let deniedSource = try #require(seed.fixture.sources.first { $0.key == "lexical-decoy" })
        let privateID = try #require(seed.ids[privateSource.key])
        let deniedID = try #require(seed.ids[deniedSource.key])
        let eligibleID = try #require(seed.ids["semantic-only"])

        // Positive control proves denied rows are present in the native index;
        // a missing or disconnected corpus cannot satisfy this access test.
        let unrestricted = try await service(seed, authorization: nil).execute(
            tool: "moot_recall_shaped", arguments: arguments(seed, query: privateSource.text))
        let unscopedData = try data(unrestricted)
        let unscopedIDs = try #require(unscopedData["items"]?.arrayValue)
            .compactMap { $0.objectValue?["id"]?.stringValue }
        #expect(unscopedIDs.contains(privateID))
        #expect(unscopedIDs.contains(deniedID))
        #expect(unscopedIDs.contains(eligibleID),
                "the exact native query must also return an eligible source before authorization narrows it")

        let authorization = LocusKit.Filter.all([
            .inWing("Engineering"), .not(.contentMatches(deniedSource.text)),
        ])
        let response = try await service(seed, authorization: authorization).execute(
            tool: "moot_recall_shaped", arguments: arguments(seed, query: privateSource.text))
        let authorizedData = try data(response)
        let authorizedIDs = try #require(authorizedData["items"]?.arrayValue)
            .compactMap { $0.objectValue?["id"]?.stringValue }
        #expect(!authorizedIDs.isEmpty, "authorization must preserve other eligible source evidence")
        #expect(!authorizedIDs.contains(privateID))
        #expect(!authorizedIDs.contains(deniedID))
        let encoded = String(decoding: try response.encoded(), as: UTF8.self)
        for withheld in [privateID, deniedID, privateSource.text, deniedSource.text] {
            #expect(!encoded.contains(withheld), "denied source identifiers and bodies must not leak through another response field")
        }

        let broadened = try await service(seed, authorization: authorization).execute(
            tool: "moot_recall_shaped", arguments: arguments(seed, query: privateSource.text, wing: "Private"))
        let broadenedData = try data(broadened)
        #expect(broadenedData["items"] == .array([]), "request wing must intersect the server authorization")
        #expect(try compactText(broadened) == "Returned 0 selected signal result(s).")
        try await seed.kit.close(seed.handle)
    }
}
