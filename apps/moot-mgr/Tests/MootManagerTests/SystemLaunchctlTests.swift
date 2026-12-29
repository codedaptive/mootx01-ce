import Foundation
import Testing
@testable import MootManager

/// The production runner's fixed values (MOOT_MGR_SPEC §17.4). No test here
/// calls `run`: a unit test starts no process.
@Suite struct SystemLaunchctlTests {
    @Test func productionValues() {
        #expect(SystemLaunchctl.executablePath == "/bin/launchctl")
        #expect(SystemLaunchctl.productionTimeout == 10)
        #expect(SystemLaunchctl.productionOutputCap == 65_536)
    }
}
