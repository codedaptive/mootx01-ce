#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

@Suite struct LatticeClassifierFactoryTests {
    @Test("descriptor checks precede the load seam", arguments: 0..<5)
    func descriptorCheck(_ row: Int) async throws {
        let model = LatticeProvidersTestSupport.conformance.appendingPathComponent("gliclass_prompt_ids_v1.json")
        let tokenizer = LatticeProvidersTestSupport.conformance.appendingPathComponent("gliclass_tokenizer_v1.json")
        let architecture = row == 0 ? "gliclass-coreai" : "fdc-lattice-gliclass-fgz-coreai"
        let preferred: ModelComputeUnit = row == 4 ? .cpu : .neuralEngine
        let recorder = LoadRecorder()
        let factory = LatticeClassifierFactory(modelURL: model, tokenizerURL: tokenizer,
            computeUnit: row == 4 ? .cpu : nil) { url, unit, name in
                await recorder.record(url, unit, name)
                throw LoadSentinel.stopped
            }
        let descriptor = LatticeProvidersTestSupport.descriptor(
            architecture: architecture,
            tasks: row == 1 ? [] : ["classification"], assets: row == 2 ? [tokenizer] : [model, tokenizer])
        if row < 2 {
            await #expect(throws: RuntimeFailure.unsupportedPackage) { try await factory.load(descriptor: descriptor) }
        } else if row == 2 {
            await #expect(throws: RuntimeFailure.assetMismatch) { try await factory.load(descriptor: descriptor) }
        } else {
            await #expect(throws: LoadSentinel.stopped) { try await factory.load(descriptor: descriptor) }
        }
        let calls = await recorder.calls
        if row < 3 {
            #expect(calls.isEmpty)
        } else {
            #expect(calls == [.init(url: model, unit: preferred, name: "gliclass classifier")])
        }
    }
}
#endif
