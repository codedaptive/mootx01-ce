import Foundation
@testable import AriaResident

package func makeHostConfig(
    _ ownership: EstateHostOwnership,
    marker: EstatePIDMarker? = nil,
    dutyCadenceSeconds: Int = 3600,
    launchNow: Date = Date(timeIntervalSince1970: 0),
    connectionSecret: String? = nil,
    governorClock: @escaping @Sendable () -> Date = { Date() }
) -> EstateHostConfig {
    EstateHostConfig(
        ownership: ownership,
        marker: marker,
        brainTickMs: 60_000,
        dutyCadenceSeconds: dutyCadenceSeconds,
        fastCadenceSeconds: 3600,
        launchesDerivedAccelerators: false,
        frozen: false,
        launchNow: launchNow,
        connectionSecret: connectionSecret,
        poolDirectory: nil,
        poolTableArtifactURL: nil,
        governorClock: governorClock)
}
