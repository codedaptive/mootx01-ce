import Foundation
import Testing
import AriaResidentTestSupport
@testable import AriaMCP
@testable import GeniusLocusKit
@testable import AriaResident

private final class AcceleratorLogLines: @unchecked Sendable {
    private let lock = NSLock()
    private var storage: [String] = []

    func append(_ line: String) {
        lock.lock()
        defer { lock.unlock() }
        storage.append(line)
    }

    var lines: [String] {
        lock.lock()
        defer { lock.unlock() }
        return storage
    }
}

extension EstateHostTests {
    @Test(.timeLimit(.minutes(1)))
    func acceleratorFailureLineRedactsKeywordPassword() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        try await kit.close(handle)
        let password = handle.estateUUID.uuidString
        var config = makeHostConfig(.caller)
        config.launchesDerivedAccelerators = true
        config.connectionSecret = "host=h password=\(password) dbname=x"
        let host = EstateHost(kit: kit, handle: handle, config: config)
        let captured = AcceleratorLogLines()
        try await StderrLogger.$lineObserver.withValue({ line in
            if line.contains("warning: matrix refresh failed") { captured.append(line) }
        }) {
            try await host.start()
            await host.acceleratorTask?.value
            _ = await host.stop()
        }
        #expect(captured.lines.contains { $0.contains("[REDACTED]") })
        #expect(!captured.lines.contains { $0.contains(password) })
    }

    @Test(.timeLimit(.minutes(1)), arguments: [true, false])
    func callerOwnedAcceleratorLaunch(launches: Bool) async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        var config = makeHostConfig(.caller)
        config.launchesDerivedAccelerators = launches
        let host = EstateHost(kit: kit, handle: handle, config: config)

        try await host.start()
        let task = await host.acceleratorTask
        #expect((task != nil) == launches)
        await task?.value
        _ = await host.stop()
        _ = try await kit.preferenceTable(for: handle)
    }

    @Test(.timeLimit(.minutes(1)))
    func callerOwnedAcceleratorLaunchUsesConfiguredInstant() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        var config = makeHostConfig(.caller)
        config.launchesDerivedAccelerators = true
        config.launchNow = Date(timeIntervalSince1970: 1_234_567)
        let host = EstateHost(kit: kit, handle: handle, config: config)

        try await host.start()
        await host.acceleratorTask?.value
        let tier = await kit.matrixTiers[handle]
        #expect(tier?.decayedAsOfMs == 1_234_567_000)
        _ = await host.stop()
    }
}
