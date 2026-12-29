// A content record whose verbatim text and SSC facts differ, for the dense-text suites
// (unit DenseTextExcludesFactsTests, integration DenseTextDrainTests).
import Foundation
import CorpusKit

public func denseTestRecord(_ id: String, denseText: String? = nil) -> CorpusContentRecord {
    CorpusContentRecord(
        id: id, revision: 1, digest: CorpusContentDigest.digest("plain words"),
        text: "plain words", filedAt: Date(timeIntervalSince1970: 1_000),
        denseCompositionText: denseText, sscFacts: "entity: louvre, place: paris")
}
