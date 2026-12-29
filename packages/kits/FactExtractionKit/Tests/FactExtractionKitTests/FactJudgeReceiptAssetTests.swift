@testable import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import Testing

struct FactJudgeReceiptAssetTests {
    // Rust twin: fact_judge_runtime::tests::a_pinned_receipt_that_cannot_be_stat_is_listed_at_size_zero.
    @Test(arguments: [
        (nil, "pin", nil, ModelAsset(name: "judge/export-receipt.json", path: "/judge/export-receipt.json", sha256: "pin", bytes: 0)),
        (12, "pin", nil, ModelAsset(name: "judge/export-receipt.json", path: "/judge/export-receipt.json", sha256: "pin", bytes: 12)),
        (5, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", Data("hello".utf8),
         ModelAsset(name: "judge/export-receipt.json", path: "/judge/export-receipt.json",
                    sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", bytes: 5)),
        (3, nil, Data("abc".utf8), ModelAsset(name: "judge/export-receipt.json", path: "/judge/export-receipt.json", sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", bytes: 3)),
        (nil, nil, nil, nil),
    ] as [(Int64?, String?, Data?, ModelAsset?)])
    func receiptAsset(size: Int64?, pin: String?, bytes: Data?, expected: ModelAsset?) {
        let url = URL(fileURLWithPath: "/judge/export-receipt.json")
        #expect(FactJudgeRuntime.receiptAsset(at: url, size: size, pin: pin, bytes: bytes) == expected)
    }
}
