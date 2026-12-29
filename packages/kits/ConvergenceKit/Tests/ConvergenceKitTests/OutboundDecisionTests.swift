// OutboundDecisionTests.swift
//
// The observe-time verdict on a local change under an outbound authorizer:
// a denial retracts an update (delete for every peer) or withholds an insert;
// an authorizer ERROR withholds and is reported, never retracted.

import Testing
import Foundation
import PersistenceKit
import ConvergenceKit

private struct FixedAuthorizer: OutboundSyncAuthorizing {
    let permit: Bool
    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool { permit }
}

private struct FailingAuthorizer: OutboundSyncAuthorizing {
    struct Boom: Error {}
    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool { throw Boom() }
}

@Suite("Outbound decision under an authorizer")
struct OutboundDecisionTests {

    private func manifest(_ authorizer: any OutboundSyncAuthorizing) -> SyncManifest {
        var manifest = SyncManifest(
            kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "zone",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id")])
        manifest.outboundAuthorizer = authorizer
        return manifest
    }

    private func change(_ event: StorageEvent) -> TableChange {
        TableChange(table: "items", event: event, rowKey: nil, values: ["id": .text("r1")], origin: .local)
    }

    @Test("a permitted change is sent as it is")
    func permittedIsSent() async {
        guard case .send(let sent) = await manifest(FixedAuthorizer(permit: true)).outboundDecision(for: change(.update)) else {
            Issue.record("expected send"); return
        }
        #expect(sent.event == .update)
        #expect(sent.values?["id"] == .text("r1"))
    }

    @Test("a denied update is retracted: sent as a delete; a denied insert is withheld")
    func deniedRetractsOrWithholds() async {
        guard case .send(let retracted) = await manifest(FixedAuthorizer(permit: false)).outboundDecision(for: change(.update)) else {
            Issue.record("expected the retraction"); return
        }
        #expect(retracted.event == .delete)
        #expect(retracted.values == nil)
        guard case .withhold = await manifest(FixedAuthorizer(permit: false)).outboundDecision(for: change(.insert)) else {
            Issue.record("expected withhold"); return
        }
    }

    @Test("an authorizer error withholds the change and reports it; it is never a retraction")
    func errorWithholdsNeverRetracts() async {
        for event in [StorageEvent.update, .insert] {
            guard case .withholdAfterError(let error) = await manifest(FailingAuthorizer()).outboundDecision(for: change(event)) else {
                Issue.record("expected withholdAfterError for \(event)"); return
            }
            #expect(error is FailingAuthorizer.Boom)
        }
    }

    @Test("a delete passes through untouched and an absent authorizer sends everything")
    func deleteAndNoAuthorizerPassThrough() async {
        guard case .send(let deleted) = await manifest(FailingAuthorizer()).outboundDecision(for: change(.delete)) else {
            Issue.record("a delete never consults the authorizer"); return
        }
        #expect(deleted.event == .delete)
        var open = manifest(FixedAuthorizer(permit: false)); open.outboundAuthorizer = nil
        guard case .send = await open.outboundDecision(for: change(.update)) else {
            Issue.record("no authorizer: send"); return
        }
    }
}
