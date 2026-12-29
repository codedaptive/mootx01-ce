import Testing
import FactExtractionKitTestSupport

@Suite struct ResidentOutputObjectRefusalTests {
    @Test(arguments: [
        ("{\"a\":1}", nil as String?),
        ("[1]", "output is not a JSON object: 3 scalars, top-level array"),
        ("\"e\u{301}\"", "output is not a JSON object: 4 scalars, top-level string"),
        ("12", "output is not a JSON object: 2 scalars, top-level number"),
        ("true", "output is not a JSON object: 4 scalars, top-level boolean"),
        ("null", "output is not a JSON object: 4 scalars, top-level null"),
        ("{\"a\":", "output is not a JSON object: 5 scalars, invalid JSON at line 1 column 5"),
        ("", "output is not a JSON object: 0 scalars, invalid JSON at line 1 column 0"),
    ])
    func residentOutputObjectRefusal(_ row: (input: String, expected: String?)) {
        let result = FactExtractionKitTestSupport.residentOutputObjectRefusal(row.input)
        #expect(result == row.expected)
    }
}
