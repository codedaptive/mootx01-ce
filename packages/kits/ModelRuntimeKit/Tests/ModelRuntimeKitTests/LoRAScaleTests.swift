import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA scale")
struct LoRAScaleTests {
    private struct Vector: Decodable {
        struct Row: Decodable {
            let `case`: String
            let alpha: Double
            let rank: Int
            let input: [UInt16]
            let expected: [UInt16]
        }
        let schema: String
        let rows: [Row]
    }

    @Test("every row of the shared vector matches bit for bit")
    func matchesTheSharedVector() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/lora_scale_v1.json")
        let vector = try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
        #expect(vector.schema == "lora-scale-v1")
        #expect(vector.rows.count == 10)
        for row in vector.rows {
            #expect(LoRAScale.scaled(row.input, alpha: row.alpha, rank: row.rank) == row.expected, "\(row.case)")
        }
    }
}
