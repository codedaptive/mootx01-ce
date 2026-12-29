// InboundLedgerPresenceTests+LedgeredID.swift
// InboundLedgerPresenceTests: G3, a present ledger that holds the id refuses through the probe.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundLedgerPresenceTests {
    // MARK: G3: a present ledger that holds the id refuses through the probe

    @Test("G3: erasure_ledger present and holding the id: R-7 refuses, after the presence probe",
          arguments: Entry.allCases)
    func ledgeredIDIsRefusedThroughTheProbe(entry: Entry) async throws {
        let base = try await ProbeStorage(schema: schema(ledger: true))
        _ = try await base.base.rowStore.insert(table: Self.ledger, values: [
            "drawer_id": .text("erased"), "erased_hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))])
        await expectThrows(.constraintViolation(detail: Self.refusal), "\(entry)") {
            try await upsertSync(base, entry, drawer("erased", "a pre-erase copy"))
        }
        #expect(try await count(base) == 0, "\(entry): nothing written")
        #expect(base.log.calls.first == "tableExists \(Self.ledger)", "\(entry): the presence was probed first")
    }
}
