// ObserverSinkConformanceUnitTests.swift
//
// The ObserverSink conformance test that opens no store: the declared schema
// version. The conformance tests that open a real store are in the
// integration target's ObserverSinkConformanceTests.swift.

import Testing
import ObserverSink

struct ObserverSinkConformanceTests {

    @Test("StatsStore schema is version 7")
    func schemaVersionIsSeven() {
        #expect(StatsStore.schemaVersion == 7)
        #expect(StatsStore.schema.version == 7)
    }
}
