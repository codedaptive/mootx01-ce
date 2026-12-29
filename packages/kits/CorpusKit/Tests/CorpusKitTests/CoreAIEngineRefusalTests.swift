#if os(macOS) && canImport(CoreAI)
import Testing
import ModelRuntimeKitProviders
import CorpusKitProviders

private let aneLine = "/AppleInternal/.../MPSGraphANEUtils.mm:1157: ANE load failed! Error = <private>"
private let gpuFallbackLine =
    "/AppleInternal/.../MPSGraphExecutable.mm:5429: Full compile with ANE as preferred device failed. Falling back to full compile on GPU."

@Suite("Core AI engine refusal")
struct CoreAIEngineRefusalTests {

@Test("a Core AI engine refusal is a ModelRuntimeKit marked refusal carrying its markers")
func aRefusalIsAMarkedRefusalCarryingItsMarkers() {
    let marked: any CoreAIMarkedRefusal = CoreAIEngineRefusal(
        asset: "encoder.aimodel", evidence: aneLine, markers: [aneLine, gpuFallbackLine], removedEntries: 1)
    #expect(marked.markers == [aneLine, gpuFallbackLine])
}
}
#endif
