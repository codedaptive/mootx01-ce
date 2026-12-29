import Testing
@testable import MootProductIdentity

extension MootProductIdentityTests {
    @Test(arguments: [
        ("/a/\u{0301}b", "/a/", true),
        ("/a/b", "/a/b", true),
        ("/b/a/", "/a/", false),
    ])
    func hasUnicodeScalarPrefix(text: String, prefix: String, expected: Bool) {
        #expect(MootProductIdentity.hasUnicodeScalarPrefix(text, prefix) == expected)
    }
}
