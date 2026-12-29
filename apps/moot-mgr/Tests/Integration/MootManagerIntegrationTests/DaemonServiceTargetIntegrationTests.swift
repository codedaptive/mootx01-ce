import Darwin
import MootProductIdentity
import Testing
@testable import MootManager

/// `current()` reads the running process's uid and the user's home from the
/// password database, so it is integration, not unit (rule 11).
@Suite struct DaemonServiceTargetIntegrationTests {
    @Test func currentIdentity() {
        let target = DaemonServiceTarget.current()
        #expect(target.uid == getuid())
        #expect(target.label == MootProductIdentity.Services.daemonProviderLaunchAgentLabel)
    }
}
