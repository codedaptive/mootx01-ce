// HonestStatusTests.swift
//
// Observed status vocabulary for the daemon bundle (MACD-2c2): registration,
// PID, or an answering port is NEVER reported as a running/ready server; only
// the provider's own authenticated report carries its state.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Observed status vocabulary (MACD-2c2, P-c2-10)")
struct HonestStatusTests {

    @Test("an answering port alone is an unverified holder, never a running server")
    func portAloneNeverRunning() {
        let line = LaunchAgent.observedServerStatus(
            registration: .none, port: .answering, providerReportedState: nil
        )
        #expect(!line.lowercased().contains("running"))
        #expect(line.contains("unverified"))
    }

    @Test("registration alone is registered-not-started, never running")
    func registrationAloneNeverRunning() {
        let line = LaunchAgent.observedServerStatus(
            registration: .registered, port: .unbound, providerReportedState: nil
        )
        #expect(!line.lowercased().contains("running"))
        #expect(line.contains("registered"))
    }

    @Test("registration plus an answering port is still not readiness")
    func registrationPlusPortNeverRunning() {
        let line = LaunchAgent.observedServerStatus(
            registration: .registered, port: .answering, providerReportedState: nil
        )
        #expect(!line.lowercased().contains("running"))
    }

    @Test("only the provider's OWN authenticated report carries its state, verbatim")
    func providerReportVerbatim() {
        let line = LaunchAgent.observedServerStatus(
            registration: .registered, port: .answering, providerReportedState: "ready"
        )
        #expect(line.contains("ready"))
        // The provider's spelling is passed through, not re-derived — the
        // status surface owns no second copy of the arbiter vocabulary.
        let conflicted = LaunchAgent.observedServerStatus(
            registration: .none, port: .unbound, providerReportedState: "conflicted"
        )
        #expect(conflicted.contains("conflicted"))
    }

    @Test("nothing observed reports not installed")
    func nothingObserved() {
        let line = LaunchAgent.observedServerStatus(
            registration: .none, port: .unbound, providerReportedState: nil
        )
        #expect(line.contains("not installed"))
    }
}
