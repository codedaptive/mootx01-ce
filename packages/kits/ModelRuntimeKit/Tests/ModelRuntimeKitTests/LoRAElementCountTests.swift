// codechi:test zut
import ModelRuntimeKit
import Testing

struct LoRAElementCountTests {
    private static let cases: [([Int], Int?)] = [
        ([], 1), ([2, 3, 4], 24), ([2, 0, 5], 0), ([0, -1], nil), ([Int.max, 1], Int.max), ([Int.max, 2], nil),
    ]

    @Test(arguments: cases)
    func of(shape: [Int], expected: Int?) {
        #expect(LoRAElementCount.of(shape) == expected)
    }
}
