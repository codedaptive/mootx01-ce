import Testing
@testable import MootInstallerCore

extension InstallerTests {
    static let tomlBasicStringRows: [(name: String, text: String, expected: String)] = [
        ("plain posix path", "/usr/local/bin/mootx01", "\"/usr/local/bin/mootx01\""),
        ("windows backslash path", #"C:\Users\bob\.mootx01\bin\mootx01.exe"#,
         #""C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
        ("a quote", #"/home/o"x/mootx01"#, #""/home/o\"x/mootx01""#),
        ("a newline", "/tmp/a\nb", #""/tmp/a\u000Ab""#),
    ]

    @Test("tomlBasicString quotes and escapes a TOML basic string")
    func tomlBasicStringCases() {
        for row in Self.tomlBasicStringRows {
            #expect(Installer.tomlBasicString(row.text) == row.expected, "\(row.name)")
        }
    }
}
