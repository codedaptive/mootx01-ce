import Testing
@testable import VaultKit

@Suite("nonEmpty")
struct NonEmptyTests {

    @Test("nil and empty give nil; any other string, whitespace included, is returned as is",
          arguments: [
            (String?.none, String?.none),
            (String?.some(""), String?.none),
            (String?.some("a"), String?.some("a")),
            (String?.some(" "), String?.some(" ")),
          ])
    func nonEmptyRows(input: String?, expected: String?) {
        #expect(nonEmpty(input) == expected)
    }
}
