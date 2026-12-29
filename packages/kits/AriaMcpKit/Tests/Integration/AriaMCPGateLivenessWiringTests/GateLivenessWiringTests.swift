import Testing
import AriaMCP
import ServingLib

@Suite struct GateLivenessWiringTests {
    @Test func installGateLivenessReporterInstallsOneMonitorOnTheGlobalGate() {
        #expect(installGateLivenessReporter { _ in } == true)
        #expect(installGateLivenessReporter { _ in } == false)
        let second = GateLivenessMonitor(clock: SystemServingClock(), report: { _ in })
        #expect(globalConcurrencyGate.installLivenessMonitor(second) == false)
        #expect(ConcurrencyGate().installLivenessMonitor(second) == true)
    }
}
