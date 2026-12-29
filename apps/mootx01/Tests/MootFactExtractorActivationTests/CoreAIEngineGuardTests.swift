#if os(macOS) && canImport(CoreAI) && canImport(MootAIProgram)
import FactExtractionKitProviders
import ModelRuntimeKitProviders
import Testing
@testable import MootAIProgram

/// `mootai` sets its Core AI engine compile guard to
/// `CorpusEngineCompileGuard` at start, before its first load. Serialized:
/// the test writes the process-wide guard.
@Suite("Core AI engine guard", .serialized)
struct CoreAIEngineGuardTests {
    @Test("mootai adopts the corpus engine compile guard")
    func mootaiAdoptsTheGuard() {
        CoreAIModelLoad.engineGuard = nil
        MootAICommand.adoptEngineGuard()
        #expect(CoreAIModelLoad.engineGuard is CorpusEngineCompileGuard)
    }
}
#endif
