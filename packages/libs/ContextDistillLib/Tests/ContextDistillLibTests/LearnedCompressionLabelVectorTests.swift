import Foundation
import Testing
import ContextDistillLib

// Shared speaker-label and score-tie vectors for learned-evidence compression, read from
// Vectors/learned-compression-labels.json. The rules these expectations encode: on the generic-scorer
// path, a kept word inside a speaker turn also keeps that turn's speaker-label words, and the label
// words count against the budget together with the word; a candidate whose total cost exceeds the
// target is rolled back with its labels. Candidates whose keep scores compare equal, including -0.0
// and 0.0, are taken in source order.
// The vector file is hand-written, because no learned-compression Python oracle exists.

@Suite("Learned compression label vectors")
struct LearnedCompressionLabelVectorTests {
    @Test func labelVectorFileLoadsWithOneEntryPerCase() throws {
        let file = try loadLabelVectors()
        #expect(file.spanLayout == "[startScalar, endScalar, startUTF8Byte, endUTF8Byte]")
        #expect(file.request.strategy == "learnedRequired")
        #expect(!speakerLabelCaseNames.isEmpty)
        #expect(!scoreTieCaseNames.isEmpty)
        #expect(file.cases.count == speakerLabelCaseNames.count + scoreTieCaseNames.count)
        #expect(Set(file.cases.map(\.name)).count == file.cases.count)
    }

    @Test(arguments: speakerLabelCaseNames)
    func compressionLabelMatchesVector(_ name: String) async throws {
        try await checkLabelVector(named: name)
    }

    @Test(arguments: scoreTieCaseNames)
    func compressionTieMatchesVector(_ name: String) async throws {
        // A tie exists only if the file keeps the sign of -0.0. A reader that drops the sign would
        // see both scores as +0.0, and the case would pass for the wrong reason, so the sign is
        // asserted before the compression runs.
        let file = try loadLabelVectors()
        let vector = try #require(file.cases.first { $0.name == name })
        #expect(vector.scores.contains { $0.keepScore == 0 && $0.keepScore.sign == .minus },
            "\(name): the file must hold a -0.0 keep score")
        #expect(vector.scores.contains { $0.keepScore == 0 && $0.keepScore.sign == .plus },
            "\(name): the file must hold a +0.0 keep score")
        try await checkLabelVector(named: name)
    }
}
