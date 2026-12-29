// MootProductIdentity+StorageTests.swift — the Storage path rules: the Application Support spelling and the sandbox fact.

import Foundation
import Testing
@testable import MootProductIdentity

extension MootProductIdentityTests {
    @Test func applicationSupportDirectoryIsSpelledFromTheFolder() {
        let home = URL(fileURLWithPath: "/home/moot", isDirectory: true)
        let dir = MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory: home)
        #expect(dir.path == "/home/moot/Library/Application Support/com.mootx01.ce")
    }

    @Test func processHomeFollowsTheSandboxFact() {
        let own = URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
        let group = URL(fileURLWithPath: "/home/moot/Library/Group Containers/TEAM.group.com.codedaptive.mootx01", isDirectory: true)
        let entitled = ["TEAM.\(MootProductIdentity.Apple.appGroup)", "TEAM.group.other"]
        // Unsandboxed: the user's home, whatever the entitlements say.
        #expect(MootProductIdentity.Storage.processHome(environment: [:], entitledGroups: entitled, groupContainer: { _ in group }) == own)
        // Sandboxed with the product's group: the group container the signature named.
        var seen: [String] = []
        let sandboxed = ["APP_SANDBOX_CONTAINER_ID": "com.codedaptive.mootx01.macos"]
        #expect(MootProductIdentity.Storage.processHome(environment: sandboxed, entitledGroups: entitled, groupContainer: { seen.append($0); return group }) == group)
        #expect(seen == ["TEAM.\(MootProductIdentity.Apple.appGroup)"], "the expanded entitlement string is what is resolved, never a composed prefix")
        // Sandboxed without the group, or with a group the system cannot resolve: the process's own container.
        #expect(MootProductIdentity.Storage.processHome(environment: sandboxed, entitledGroups: ["TEAM.group.other"], groupContainer: { _ in group }) == own)
        #expect(MootProductIdentity.Storage.processHome(environment: sandboxed, entitledGroups: entitled, groupContainer: { _ in nil }) == own)
        // The configuration directory hangs off that home.
        #expect(MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory: group).path
                == group.path + "/Library/Application Support/com.mootx01.ce")
    }
}
