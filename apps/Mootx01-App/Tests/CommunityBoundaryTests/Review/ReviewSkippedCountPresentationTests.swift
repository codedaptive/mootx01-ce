import Testing
@testable import MootCommunityUI

@Suite("Review skipped-count presentation")
struct ReviewSkippedCountPresentationTests {
    @Test("zero and negative counts have no presentation", arguments: [0, -1])
    func nonpositiveCountIsHidden(count: Int) {
        if let presentation = ReviewSkippedCountPresentation(skippedCount: count) {
            Issue.record("Unexpected presentation for count \(count): \(presentation.text)")
        }
    }

    // The unit bundle has no Community table, so the key is pinned here and the English
    // one/other forms are pinned by CommunityLocalizationTableTests.
    @Test("a count of 2 uses the skipped-count keys with the count")
    func countOfTwoIsPresented() throws {
        let presentation = try #require(ReviewSkippedCountPresentation(skippedCount: 2))
        #expect(presentation.text == "review.skipped.count 2")
        #expect(presentation.accessibilityLabel == "review.skipped.count.a11y 2")
    }

    @Test("a count of 1 uses the skipped-count keys with the count")
    func countOfOneIsPresented() throws {
        let presentation = try #require(ReviewSkippedCountPresentation(skippedCount: 1))
        #expect(presentation.text == "review.skipped.count 1")
        #expect(presentation.accessibilityLabel == "review.skipped.count.a11y 1")
    }
}
