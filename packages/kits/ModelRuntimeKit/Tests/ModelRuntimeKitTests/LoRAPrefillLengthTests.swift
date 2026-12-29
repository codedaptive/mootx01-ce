import ModelRuntimeKit
import Testing

@Suite("LoRA prefill length")
struct LoRAPrefillLengthTests {
    private static let cases: [([Int], Int?)] = [
        ([1, 1024], 1024),
        ([-1, 1024], 1024),
        ([], nil),
        ([1, -1], nil),
        ([1, 0], nil),
    ]

    @Test(arguments: cases)
    func read(inputShape: [Int], expected: Int?) {
        do {
            let length = try LoRAPrefillLength.read(inputShape: inputShape)
            #expect(length == expected)
        } catch {
            #expect(expected == nil)
            guard case .malformedBaseManifest(let reason) = error else {
                Issue.record("Unexpected refusal: \(error)")
                return
            }
            #expect(reason.hasPrefix("prefill length "))
        }
    }
}
