import Foundation
import MootDaemonProvider
import Testing

@Suite struct ResidentLivenessExitConfigurationTests {
    @Test func configurationRetainsHostAndMarkerOrder() {
        let first = URL(fileURLWithPath: "/markers/first")
        let second = URL(fileURLWithPath: "/markers/second")
        let configuration = ResidentLivenessExit.Configuration(host: "resident", markers: [first, second])
        #expect(configuration.host == "resident")
        #expect(configuration.markers == [first, second])
    }

    @Test func configurationRetainsEmptyMarkers() {
        let configuration = ResidentLivenessExit.Configuration(host: "empty", markers: [])
        #expect(configuration.host == "empty")
        #expect(configuration.markers.isEmpty)
    }
}
