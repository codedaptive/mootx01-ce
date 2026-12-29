import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    @Test("expandTilde expands a tilde path whose first field starts with a combining mark")
    func expandsTildeUnderHome() {
        let home = URL(fileURLWithPath: "/tmp/mootx01-home", isDirectory: true)
        let got = DepthInstaller.expandTilde("~/\u{0301}x", homeDirectory: home)
        #expect(got.path.unicodeScalars.elementsEqual("/tmp/mootx01-home/\u{0301}x".unicodeScalars))
    }
}
