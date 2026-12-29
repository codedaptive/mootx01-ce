// StatsStoreAdmissionGateTests.swift
//
// StatsStoreAdmissionGate's admission by lifecycle state, and close() waiting
// for an admitted call. No store, no SQLite, no sleeps.

import Testing
@testable import ObserverSink

@Suite("StatsStore admission gate")
struct StatsStoreAdmissionGateTests {

    @Test func admitsByLifecycleState() async {
        let gate = StatsStoreAdmissionGate()
        // Created: I/O refused, open admitted.
        #expect(!gate.admitIO())
        #expect(gate.admitOpen())
        gate.release()

        // Opened: I/O admitted.
        gate.markOpened()
        #expect(gate.admitIO())
        gate.release()

        // Closed with nothing in flight: close returns; everything refused,
        // and markOpened does not reopen.
        await gate.close()
        #expect(!gate.admitIO())
        #expect(!gate.admitOpen())
        gate.markOpened()
        #expect(!gate.admitIO())
    }

    @Test func closeWaitsForAdmittedCall() async {
        let gate = StatsStoreAdmissionGate()
        gate.markOpened()
        #expect(gate.admitIO())

        let closeReturned = ReturnFlag()
        let closing = Task {
            await gate.close()
            closeReturned.set()
        }
        // A refused admitIO shows close() has started and marked the gate closed.
        while gate.admitIO() {
            gate.release()
            await Task.yield()
        }
        // Yield so a close() that wrongly returned while a call is admitted would finish.
        for _ in 0..<100 { await Task.yield() }
        #expect(!closeReturned.isSet, "close() returned while a call was still admitted")

        // The last release resumes close(); a lost wake-up hangs here.
        gate.release()
        await closing.value
    }
}
