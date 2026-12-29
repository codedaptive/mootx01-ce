import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite struct CommunityResidentMainGateLivenessTests {
    @Test func configurationNamesHostAndScopedPortMarker() {
        let root = URL(fileURLWithPath: "/fixture/resident", isDirectory: true)
        let configuration = CommunityResidentMain.gateLivenessExitConfiguration(portFileDirectory: root)
        #expect(configuration.host == "mootx01-daemon resident")
        #expect(configuration.markers == [root.appendingPathComponent("manager-lane.port")])
    }
}
