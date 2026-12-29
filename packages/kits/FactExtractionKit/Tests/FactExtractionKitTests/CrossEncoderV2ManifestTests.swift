@testable import FactExtractionKitProviders
import Foundation
import Testing

@Suite struct CrossEncoderV2ManifestTests {
    /// The fingerprint covers only the pins under the asset directory (not
    /// a sibling whose name merely starts the same), lines sorted by the UTF-8
    /// bytes of the relative path ("Z" < "a.x" < "a/y" < "b"). The expected
    /// digest is the lab rule computed by hand in Python over
    /// `b'Z\x0044\na.x\x0011\na/y\x0033\nb\x0022\n'`.
    @Test func assetFingerprintSortsRelativePathsByBytes() {
        let pins = ["m.aimodel/b": "22", "m.aimodel/a.x": "11", "m.aimodel/a/y": "33", "m.aimodel/Z": "44",
                    "m.aimodelx/q": "55", "other": "66"]
        #expect(CrossEncoderV2Manifest.assetFingerprint(asset: "m.aimodel", filesSHA256: pins)
                == "63c08f74f53c9b9a2a824d8598f2c9aefe326a19a4fb1763201c73daf8f36ecf")
    }

    /// The smallest accepted fields: one score column, one label, support
    /// index 0, a single rung equal to max_tokens. The asset digest is
    /// sha256 of `b'x\x0011\n'`, computed in Python.
    @Test func acceptsOneColumnOneLabelOneRung() throws {
        let json = #"{"scores_columns": 1, "labels": 1, "support_index": 0, "rungs": [8], "#
            + #""asset_sha256": "338d5d8d9cf66eb6d0b3ca92ffe6ee8530d1f6b1dbba631bea76366047a5febe"}"#
        let fields = try CrossEncoderV2Manifest(Data(json.utf8), maxTokens: 8, files: ["model": "m.aimodel"],
                                                filesSHA256: ["m.aimodel/x": "11"])
        #expect(fields.scoresColumns == 1)
        #expect(fields.labels == 1)
        #expect(fields.supportIndex == 0)
        #expect(fields.rungs == [8])
    }
}
