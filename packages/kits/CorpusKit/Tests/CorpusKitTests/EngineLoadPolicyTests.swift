import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Neural Engine load policy", .scratchDirectory)
struct EngineLoadPolicyTests {

    @Test("deadline and dead errors cannot be classified by their payload text")
    func deadlineAndDeadAreNotRefusals() {
        for error in [EncoderError.deadlineExceeded("transient KernelError"), .modelDead("transient KernelError")] {
            #expect(!EngineLoadPolicy.isTransient(error))
            #expect(!EngineLoadPolicy.isRefusal(error))
        }
    }

    @Test("a refusal is the guard's, a transient or KernelError text, or a ModelEngineRefusal; a broken asset is not")
    func refusalMatch() {
        #expect(EngineLoadPolicy.isRefusal(EncoderError.engineRefused("x")) && EngineLoadPolicy.isRefusal(TransientRefusal()))
        #expect(EngineLoadPolicy.isRefusal(KernelRefusal()))
        #expect(!EngineLoadPolicy.isRefusal(BrokenAsset()))
        #expect(ModelProcessPolicy.isEngineRefusal(ModelEngineRefusal(model: "m", reason: "busy")))
        // Both the process default and the live policy use the fallBack refusal rule.
        #expect(ModelProcessPolicy.engineRefusalRule == .fallBack && EngineLoadPolicy.live.refusalRule == .fallBack)
    }

    @Test("transient is matched on the word, in the description or the NSError text")
    func transientMatch() {
        #expect(EngineLoadPolicy.isTransient(TransientRefusal()))
        #expect(EngineLoadPolicy.isTransient(
            NSError(domain: "x", code: 1, userInfo: [NSLocalizedDescriptionKey: "busy (Transient)"])))
        #expect(!EngineLoadPolicy.isTransient(BrokenAsset()))
    }

    @Test("the placement prints neural-engine, gpu or cpu, with the reason after a fallback")
    func placementText() {
        #expect(ComputePlacement.neuralEngine.description == "neural-engine")
        #expect(ComputePlacement.fallback(.gpu, reason: "busy").description == "gpu (fallback: busy)")
        #expect(ComputePlacement.on(.cpu).description == "cpu")
        #expect(ComputePlacement.fallback(.cpu, reason: "no GPU").description == "cpu (fallback: no GPU)")
        // The setting's spelling is the wire vocabulary.
        #expect(ComputePlacement.Unit(rawValue: "neural-engine") == .neuralEngine)
        #expect(ComputePlacement.Unit(rawValue: "neural_engine") == nil)
    }
}
