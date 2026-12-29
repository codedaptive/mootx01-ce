#if os(macOS) && canImport(CoreAI)
import Testing
@testable import MootFactExtractorActivation

/// `ProcessModelRuntime.manager(over:)`: the process slot keeps the one
/// process manager; any other slot gets a manager of its own.
@Suite("manager over a mootai slot")
struct ProcessModelRuntimeManagerOverSlotTests {
    @Test("the process slot gives the process manager, another slot its own")
    func managerOverSlot() {
        #expect(ProcessModelRuntime.manager(over: ProcessModelRuntime.mootaiChild) === ProcessModelRuntime.manager)
        #expect(ProcessModelRuntime.manager(over: ProcessModelRuntime.MootAIChildSlot()) !== ProcessModelRuntime.manager)
    }
}
#endif
