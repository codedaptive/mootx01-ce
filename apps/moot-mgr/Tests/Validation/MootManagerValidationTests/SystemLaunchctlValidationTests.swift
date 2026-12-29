// SystemLaunchctlValidationTests.swift
//
// SystemLaunchctl's time bound: a runner with a 0.3 s timeout over `/bin/sleep 30`
// must answer `timedOut`, and well inside 10 s.
//
// This is a validation test (rule 11): besides the outcome it asserts a measured
// elapsed time against a bound, so its result is a timing measurement. The runner's
// other bounds, which assert outcomes only, are in the integration target's
// SystemLaunchctlIntegrationTests.swift.

import Foundation
import Testing
@testable import MootManager

@Suite struct SystemLaunchctlValidationTests {
    @Test func timeoutTerminatesSleep() async {
        let runner = SystemLaunchctl(executablePath: "/bin/sleep", timeout: 0.3, outputCap: 1024)
        let clock = ContinuousClock()
        let start = clock.now
        #expect(await runner.run(["30"]) == .timedOut)
        #expect(start.duration(to: clock.now) < .seconds(10))
    }
}
