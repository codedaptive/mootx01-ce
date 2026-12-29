// ObserverTests.swift
//
// Tests for the resident observer program's enable decision, at the
// AriaResident composition layer: env ARIA_MCP_OBSERVER OR store flag. The
// decision is pure and touches no global state.
//
// The window and gate proofs (enabled → recorded, disabled → explicit off,
// bounded window, forward to the store) install the process-wide Intellectus
// global, so they live in the integration target's
// ObserverWindowTests.swift and ObserverForwardTests.swift.
//
// The "sample emitted → sink receives" and "topology worker consumes →
// visible output updated" proofs live at their own layers: the StatsSink
// receive path is force-tested in ObserverSinkConformanceTests; the topology
// worker's snapshot write + /api/graph read is force-tested in the governor
// and HTTPServer suites.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
@testable import AriaResident

// MARK: - shouldEnable / env decision (pure, no global state)

@Suite("Observer.shouldEnable — enable decision")
struct ObserverShouldEnableTests {

    @Test("store flag on enables (env absent)")
    func storeFlagOnEnables() {
        #expect(Observer.shouldEnable(env: [:], storeFlag: true) == true)
    }

    @Test("store flag off + env absent disables")
    func bothOffDisables() {
        #expect(Observer.shouldEnable(env: [:], storeFlag: false) == false)
    }

    @Test("ARIA_MCP_OBSERVER truthy forces enable even when store flag is off")
    func envOptInForcesEnable() {
        for truthy in ["1", "true", "TRUE", "yes", "On"] {
            let env = ["ARIA_MCP_OBSERVER": truthy]
            #expect(Observer.shouldEnable(env: env, storeFlag: false) == true,
                    "ARIA_MCP_OBSERVER=\(truthy) must enable")
        }
    }

    @Test("ARIA_MCP_OBSERVER falsey/garbage does not enable on its own")
    func envFalseyDoesNotEnable() {
        for falsey in ["0", "false", "no", "off", "", "banana"] {
            let env = ["ARIA_MCP_OBSERVER": falsey]
            #expect(Observer.shouldEnable(env: env, storeFlag: false) == false,
                    "ARIA_MCP_OBSERVER=\(falsey) must not enable on its own")
        }
    }
}
