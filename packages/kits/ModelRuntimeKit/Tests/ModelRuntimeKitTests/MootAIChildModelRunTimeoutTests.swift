#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("MootAIChild model run timeout")
struct MootAIChildModelRunTimeoutTests {
    @Test("prediction count sets the bounded timeout", arguments: [
        (0, TimeInterval(40)), (1, 40), (2, 70), (8, 250), (3000, 86_410),
    ])
    func modelRunTimeout(_ predictions: Int, _ expected: TimeInterval) {
        #expect(MootAIChild.modelRunTimeout(predictions: predictions) == expected)
    }
}
#endif
