@testable import FactExtractionKitProviders
import Foundation
import Testing

struct NuExtractPrefillShapeTests {
    @Test("the prefill shape is the receipt's, else the asset's static [1, P] input, else 1024", arguments: [
        (Int?.some(64), [Int]?.some([1, 128]), 64), (nil, [1, 128], 128), (nil, nil, 1024),
        (nil, [2, 128], 1024), (nil, [1, 0], 1024), (nil, [128], 1024),
    ])
    func resolveTakesTheReceiptThenTheAssetThenTheDefault(receipt: Int?, inputShape: [Int]?, expected: Int) {
        #expect(NuExtractPrefillShape.resolve(receipt: receipt, inputShape: inputShape) == expected)
    }

    @Test("the prefill_b input's fixed width is read from its type name; a dynamic or other shape has none", arguments: [
        ("NDArray (Int32, 1 × 128)", Int?.some(128)), ("NDArray (Int32, 1 × 1024)", 1024), ("NDArray (Int32, 1 × ?)", nil),
        ("NDArray (Int32, 2 × 128)", nil), ("NDArray (Int32, 1)", nil), ("NDArray (Int32, 1 × 0)", nil), ("tensor", nil),
    ])
    func widthIsReadFromTheInputTypeName(typeName: String, expected: Int?) {
        #expect(NuExtractPrefillShape.width(typeName: typeName) == expected)
    }

    @Test("a folder that is not a Core AI asset has no fixed prefill width")
    func aFolderThatIsNotAnAssetHasNoFixedWidth() throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        _ = try tinyFixture(at: root)
        #expect(NuExtractPrefillShape.fixedWidth(assetURL: root.appendingPathComponent("tiny.aimodel")) == nil)
    }
}
