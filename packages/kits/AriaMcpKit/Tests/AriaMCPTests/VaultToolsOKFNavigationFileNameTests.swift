import Testing
@testable import AriaMCP

@Suite struct VaultToolsOKFNavigationFileNameTests {
    @Test(arguments: [
        ("index.md", true),
        ("log.md", true),
        ("index.md.md", true),
        ("log.md.md.md", true),
        ("notes.md.md", false),
        ("real_note.md", false),
        ("indexes.md", false),
        ("index.txt.md", false),
    ])
    func isOKFNavigationFileName_strips_every_trailing_md(name: String, expected: Bool) {
        #expect(VaultTools.isOKFNavigationFileName(name) == expected)
    }
}
