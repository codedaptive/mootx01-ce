import Testing
import CorpusKit
@testable import CorpusKitProviders

@Suite("Core AI call bounds")
struct CoreAICallBoundsTests {
    @Test("the live prediction bound is 30 seconds")
    func liveBounds() {
        #expect(CoreAICallBounds.live.run == .seconds(30))
    }
}
