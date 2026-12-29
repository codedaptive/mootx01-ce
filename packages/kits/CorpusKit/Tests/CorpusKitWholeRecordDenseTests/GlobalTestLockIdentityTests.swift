// Gate for the single shared GlobalTestLock.
//
// Every test target must resolve the one lock definition in CorpusKitTestSupport.
// A copy of the actor compiled into a test target reports that target's module name
// instead, and two copies do not exclude each other.

import CorpusKitTestSupport
import Testing

@Suite("GlobalTestLock identity")
struct GlobalTestLockIdentityTests {
    /// Proves this test target resolves the one shared lock definition in CorpusKitTestSupport.
    @Test("the shared lock is the CorpusKitTestSupport definition")
    func sharedLockIsSupportModuleDefinition() {
        #expect(String(reflecting: type(of: GlobalTestLock.shared)) == "CorpusKitTestSupport.GlobalTestLock")
    }
}
