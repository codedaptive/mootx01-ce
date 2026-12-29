import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryRestoreTests {

    @Test("restoreTarget refuses a slug or name that is not one plain path segment on every OS", arguments: [
        #"harness/x/C:\Users\Alice\Startup\evil.cmd"#,
        #"harness/x/\\server\share\evil.cmd"#,
        #"harness/x/subdir\evil.cmd"#,
        "harness/x/C:evil.cmd",
        #"harness/a\b/f.md"#,
        "harness/C:/f.md",
        "harness/x/x.md:stream",
        "harness/a:b/f.md",
    ])
    func restoreTargetRefuses(location: String) {
        #expect(HarnessMemoryRestore.restoreTarget(location: location) == nil)
    }

    @Test("restoreTarget accepts a one-segment slug and name")
    func restoreTargetAccepts() {
        let target = HarnessMemoryRestore.restoreTarget(location: "harness/x/MEMORY.md")
        #expect(target?.slug == "x")
        #expect(target?.fileName == "MEMORY.md")
    }
}
