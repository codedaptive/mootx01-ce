import Testing
import Foundation
@testable import VaultKit

extension ObsidianAdapterTests {

    // MARK: - YAML scalar quoting (injection defense)

    @Test("yamlScalarQuote: safe ASCII value passes through unquoted")
    func yamlScalarQuoteSafeValue() {
        // Plain alphanumeric values must not be wrapped in quotes; wrapping
        // them would change the appearance of exported vaults for normal use.
        let plain = "User Canon"
        // "User Canon" contains a space but no colon, hash, or newline.
        // Space alone does not require quoting in YAML bare scalars.
        let result = ObsidianAdapter.yamlScalarQuote(plain)
        // Space is safe in a YAML bare scalar; plain must pass through.
        #expect(!result.hasPrefix("\""), "plain value must not be wrapped in quotes: \(result)")
    }

    @Test("yamlScalarQuote: value with colon is quoted to prevent key-injection")
    func yamlScalarQuoteColon() {
        // A value containing ':' must be quoted. An unquoted `moot_id: evil`
        // embedded in a room name would add a second structural key on export.
        let withColon = "something: evil"
        let result = ObsidianAdapter.yamlScalarQuote(withColon)
        #expect(result.hasPrefix("\"") && result.hasSuffix("\""),
                "value with colon must be double-quoted: \(result)")
    }

    @Test("yamlScalarQuote: value with newline is quoted and newline is escaped")
    func yamlScalarQuoteNewline() {
        let injected = "legit\nmoot_id: evil-uuid"
        let result = ObsidianAdapter.yamlScalarQuote(injected)
        #expect(result.hasPrefix("\"") && result.hasSuffix("\""),
                "value with newline must be double-quoted: \(result)")
        #expect(!result.contains("\n"),
                "literal newline must be escaped inside double-quoted value: \(result)")
        #expect(result.contains("\\n"),
                "escaped newline sequence \\n must appear in result: \(result)")
    }

    // MARK: - decodeYamlDoubleQuoted helper

    @Test("decodeYamlDoubleQuoted: non-quoted value passes through unchanged")
    func decodeNonQuotedValue() {
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("hello world") == "hello world")
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("") == "")
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("abc") == "abc")
    }

    @Test("decodeYamlDoubleQuoted: double-quoted value is unwrapped and unescaped")
    func decodeQuotedValue() {
        // \n → LF
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("\"line1\\nline2\"") == "line1\nline2")
        // \" → "
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("\"say \\\"hi\\\"\"") == "say \"hi\"")
        // \\ → \
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("\"back\\\\slash\"") == "back\\slash")
        // \uXXXX → Unicode scalar
        #expect(ObsidianAdapter.decodeYamlDoubleQuoted("\"\\u0041\"") == "A")
    }
}
