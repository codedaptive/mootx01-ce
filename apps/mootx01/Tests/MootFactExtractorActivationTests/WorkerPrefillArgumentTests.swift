#if os(macOS) && canImport(CoreAI)
import Testing
@testable import MootAIProgram

@Test("mootai takes the Tiny receipt's shape as a required --prefill-tokens")
func mootaiTakesThePrefillShape() throws {
    let base = ["--asset", "/a.aimodel", "--tokenizer", "/t.json", "--model-version", "v"]
    let options = try MootAICommand.NuExtract.parse(base + ["--prefill-tokens", "1024"])
    #expect(options.prefillTokens == 1024)
    #expect(throws: (any Error).self) { try MootAICommand.NuExtract.parse(base) }
}
#endif
