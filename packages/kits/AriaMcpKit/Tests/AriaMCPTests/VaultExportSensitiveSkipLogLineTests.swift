// The public part of the skip line must not expose the private note path.
// Unified-log privacy markers themselves cannot be observed from a test.

import Testing
@testable import AriaMCP

@Suite("Vault export sensitive skip log line")
struct VaultExportSensitiveSkipLogLineTests {
    static let cases: [(path: String, sensitivity: String?, expected: String)] = [
        ("datasets/payroll.md", "secret", "secret"),
        ("/Users/alice/vault/datasets/q3.md", "restricted", "restricted"),
        ("datasets/hr/salaries.md", nil, "restricted"),
    ]

    @Test(arguments: cases)
    func publicPartDoesNotExposePath(row: (path: String, sensitivity: String?, expected: String)) {
        let line = VaultExportSensitiveSkipLogLine(notePath: row.path, frontmatterSensitivity: row.sensitivity)

        #expect(line.publicSensitivity == row.expected)
        #expect(!line.publicSensitivity.contains(row.path))
        #expect(!line.publicSensitivity.contains("/"))
        #expect(line.privatePath == row.path)
    }
}
