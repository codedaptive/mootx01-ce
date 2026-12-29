#if os(macOS)
import Foundation
import Testing
@testable import mootx01

struct UnencryptedCreationTests {
    @Test(arguments: [
        (UnencryptedCreation.plaintext, "mootx01 preference: created estate 'work' UNENCRYPTED at /tmp/e/work. Run `mootx01 upgrade` at any time to encrypt it."),
        (.off, "mootx01 preference: created estate 'work' UNENCRYPTED at /tmp/e/work.")
    ])
    func notice(creation: UnencryptedCreation, expected: String) {
        #expect(creation.notice(command: "preference", name: "work",
                                directory: URL(fileURLWithPath: "/tmp/e/work")) == expected)
    }
}
#endif
