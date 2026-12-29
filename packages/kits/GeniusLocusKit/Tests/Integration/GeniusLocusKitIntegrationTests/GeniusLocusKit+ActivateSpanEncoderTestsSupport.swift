import Foundation
import CorpusKit
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// ActivateSpanEncoderTests support: the model directory and the encoder environment activation reads, and the
// stubbed active encoder_models row.

struct ActivationDirectory: ModelDirectoryResolving {
    func encoderModelDirectory(for modelID: String) -> URL? { URL(fileURLWithPath: "/test-model") }
}

extension GeniusLocusKit {
    func setEncoderEnvironmentForActivationTest() {
        setTestEncoderEnvironment([:])
        modelDirectoryResolver = ActivationDirectory()
    }

    /// The active `encoder_models` row activation reads, as `spec`, without the registry.
    func stubActiveEncoderForActivationTest(_ spec: EncoderModelSpec) {
        let row = EncoderModelRow.active(spec)
        testActiveEncoderModelRecord = { _ in row }
    }
}
