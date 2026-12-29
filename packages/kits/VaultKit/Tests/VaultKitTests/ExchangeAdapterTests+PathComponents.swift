import Testing
import Foundation
@testable import VaultKit

extension ExchangeAdapterTests {

    // MARK: - Vault containment (pathComponents validation)

    /// Builds a minimal JSON payload whose single entry has the given
    /// pathComponents array. Used to test the ExchangeAdapter decode gate.
    private func jsonWithPathComponents(_ components: [String]) -> Data {
        // Escape both backslashes and double-quotes so the produced JSON is
        // valid and the decoded string retains the original character.
        let encoded = components
            .map { component -> String in
                let escaped = component.unicodeScalars
                    .map { $0 == "\\" ? "\\\\" : String($0) }
                    .joined()
                    .replacingOccurrences(of: "\"", with: "\\\"")
                return "\"\(escaped)\""
            }
            .joined(separator: ",")
        let raw = #"{"name":"n","entries":[{"id":"a","content":"c","pathComponents":[\#(encoded)]}]}"#
        return Data(raw.utf8)
    }

    @Test("decode rejects '..' traversal in pathComponents")
    func decodeRejectsDotDotInPathComponents() {
        // A '..' component is the classic directory traversal attack.
        #expect(throws: VaultKitError.self) {
            _ = try ExchangeAdapter().decode(jsonWithPathComponents([".."])
            )
        }
    }

    @Test("decode rejects embedded '/' separator in a pathComponents entry", arguments: ["a/b", "a/\u{301}b"])
    func decodeRejectsSlashInPathComponents(component: String) {
        // 'a/b' as a single component is path injection: it would open a
        // sub-directory the label string should not be allowed to name.
        #expect(throws: VaultKitError.self) {
            _ = try ExchangeAdapter().decode(jsonWithPathComponents([component]))
        }
    }

    @Test("decode rejects embedded '\\' in a pathComponents entry", arguments: ["a\\b", "a\\\u{301}b"])
    func decodeRejectsBackslashInPathComponents(component: String) {
        #expect(throws: VaultKitError.self) {
            _ = try ExchangeAdapter().decode(jsonWithPathComponents([component]))
        }
    }

    @Test("decode rejects '.' (current-directory reference) in pathComponents")
    func decodeRejectsDotInPathComponents() {
        #expect(throws: VaultKitError.self) {
            _ = try ExchangeAdapter().decode(jsonWithPathComponents(["."])
            )
        }
    }

    @Test("decode rejects empty string component in pathComponents")
    func decodeRejectsEmptyComponentInPathComponents() {
        #expect(throws: VaultKitError.self) {
            _ = try ExchangeAdapter().decode(jsonWithPathComponents([""])
            )
        }
    }

    @Test("decode rejects a leading '~' in pathComponents", arguments: [
        "~home", "~\u{301}home",
    ])
    func decodeRejectsLeadingTildeInPathComponents(component: String) {
        do {
            _ = try ExchangeAdapter().decode(jsonWithPathComponents([component]))
            Issue.record("'\(component)' must be rejected with adapterError")
        } catch VaultKitError.adapterError {
            // Expected.
        } catch {
            Issue.record("'\(component)' must be rejected with adapterError, got \(error)")
        }
    }

    @Test("decode accepts legitimate multi-level pathComponents")
    func decodeAcceptsLegitimatePathComponents() throws {
        let export = try ExchangeAdapter().decode(
            jsonWithPathComponents(["projects", "alpha"]))
        #expect(export.notes[0].pathComponents == ["projects", "alpha"])
    }
}
