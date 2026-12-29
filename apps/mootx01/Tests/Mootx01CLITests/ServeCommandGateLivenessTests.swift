#if os(macOS)
import Foundation
import Testing
@testable import mootx01

@Suite struct ServeCommandGateLivenessTests {
    @Test func servedMarkerPrecedesNonNilMountMarkers() {
        let served = URL(fileURLWithPath: "/markers/served")
        let a = URL(fileURLWithPath: "/markers/a")
        let b = URL(fileURLWithPath: "/markers/b")
        #expect(ServeCommand.gateLivenessExitMarkers(servedMarker: served, mountMarkers: [a, nil, b]) == [served, a, b])
    }

    @Test func absentServedMarkerKeepsMountMarker() {
        let a = URL(fileURLWithPath: "/markers/a")
        #expect(ServeCommand.gateLivenessExitMarkers(servedMarker: nil, mountMarkers: [a]) == [a])
    }

    @Test func servedMarkerWithoutMounts() {
        let served = URL(fileURLWithPath: "/markers/served")
        #expect(ServeCommand.gateLivenessExitMarkers(servedMarker: served, mountMarkers: []) == [served])
    }

    @Test func noMarkersProducesEmptyList() {
        #expect(ServeCommand.gateLivenessExitMarkers(servedMarker: nil, mountMarkers: [nil]) == [])
    }
}
#endif
