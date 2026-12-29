import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import Testing

@Suite struct FactJudgeStartChipTests {
    @Test(arguments: [
        (#"{}"#, FactComputeUnit.neuralEngine),
        (#"{"start_chip":"gpu"}"#, .gpu),
        (#"{"start_chip":"neural_engine"}"#, .neuralEngine),
        (#"{"start_chip":"cpu"}"#, .cpu),
        (#"{"architecture":"cross-encoder-judge-v2","start_chip":"gpu","other":42}"#, .gpu)
    ])
    func preferredUnitForValidManifest(json: String, expected: FactComputeUnit) throws {
        #expect(try FactJudgeStartChip.preferredUnit(manifest: Data(json.utf8)) == expected)
    }

    @Test(arguments: [
        #"{"start_chip":"tpu"}"#,
        #"{"start_chip":"neural-engine"}"#,
        #"{"start_chip":"GPU"}"#,
        #"{"start_chip":""}"#,
        #"{"start_chip":"ane"}"#,
        #"{"start_chip":null}"#,
        #"{"start_chip":0}"#,
        #"{"start_chip":1.5}"#,
        #"{"start_chip":true}"#,
        #"{"start_chip":false}"#,
        #"{"start_chip":[]}"#,
        #"{"start_chip":{}}"#
    ])
    func rejectsInvalidChip(json: String) {
        #expect(throws: FactExtractionError.invalidRequest("judge manifest start_chip must be gpu, neural_engine or cpu")) {
            try FactJudgeStartChip.preferredUnit(manifest: Data(json.utf8))
        }
    }

    @Test(arguments: [
        "", #"{"#, #"[]"#, #"null"#, #"true"#, #"42"#, #""text""#
    ])
    func rejectsNonObjectManifest(json: String) {
        #expect(throws: FactExtractionError.invalidRequest("judge manifest is invalid")) {
            try FactJudgeStartChip.preferredUnit(manifest: Data(json.utf8))
        }
    }

    @Test func rejectsNonUTF8Manifest() {
        #expect(throws: FactExtractionError.invalidRequest("judge manifest is invalid")) {
            try FactJudgeStartChip.preferredUnit(manifest: Data([0xff]))
        }
    }
}
