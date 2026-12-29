import Testing
import ModelRuntimeKit

@Test("the GPU is barred only under the wait rule after an engine refusal in this process", arguments: [
    (ModelProcessPolicy.EngineRefusalRule.wait, ModelComputeUnit.gpu, true, true),
    (.wait, .gpu, false, false),
    (.wait, .neuralEngine, true, false),
    (.wait, .cpu, true, false),
    (.fallBack, .gpu, true, false),
])
func theGPUIsBarredUnderTheWaitRule(_ rule: ModelProcessPolicy.EngineRefusalRule, _ unit: ModelComputeUnit,
                                    _ refused: Bool, _ barred: Bool) {
    #expect(ModelProcessPolicy.gpuBarred(rule: rule, unit: unit, refusedInProcess: refused) == barred)
}

@Test("a refusal is noted only under the wait rule", arguments: [
    (ModelProcessPolicy.EngineRefusalRule.wait, true, 1),
    (.fallBack, false, 0),
])
func aRefusalIsNotedUnderTheWaitRule(_ rule: ModelProcessPolicy.EngineRefusalRule, _ waits: Bool, _ notes: Int) {
    var noted = 0
    #expect(ModelProcessPolicy.noteIfWaiting(rule: rule) { noted += 1 } == waits)
    #expect(noted == notes)
}
