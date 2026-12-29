import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite support: the capturing sink the sections install, the Intellectus reset, storage,
// owner and provision params the sections share (static members, so the nested section suites reach them
// unqualified), and the §3 provision helpers.

// MARK: - Capturing sink

/// A StatsSink that records every received StatSample, for the GLKTelemetrySuite
/// sections (GeniusLocusKitTelemetryTests.swift's suite and its +<Section> pieces)
/// and for DegradationCounterGateTests.swift.
/// Thread-safe via NSLock.
final class CapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        _samples.append(sample)
    }

    var count: Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.count
    }

    /// All metric samples with the given name.
    func metrics(named name: String) -> [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(n, _, _, _) = $0 { return n == name }
            return false
        }
    }

    /// Number of metric samples with the given name.
    func count(name: String) -> Int {
        metrics(named: name).count
    }

    /// Metric samples with the given name tagged with `estateID`. The sink
    /// is process-global, so other estates' metrics can land in it.
    func metrics(named name: String, estateID: UUID) -> [StatSample] {
        metrics(named: name).filter { Self.isTagged($0, estateID) }
    }

    /// Number of metric samples tagged with `estateID`. Event samples carry
    /// no estate_id tag, so only metrics are counted.
    func metricCount(estateID: UUID) -> Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter { Self.isTagged($0, estateID) }.count
    }

    private static func isTagged(_ sample: StatSample, _ estateID: UUID) -> Bool {
        if case let .metric(_, _, tags, _) = sample { return tags["estate_id"] == estateID.uuidString }
        return false
    }

    /// Value of the first metric with the given name, or nil.
    func firstValue(named name: String) -> Double? {
        lock.lock(); defer { lock.unlock() }
        for sample in _samples {
            if case let .metric(n, v, _, _) = sample, n == name { return v }
        }
        return nil
    }

    /// Tags of the first metric with the given name, or nil.
    func firstTags(named name: String) -> [String: String]? {
        lock.lock(); defer { lock.unlock() }
        for sample in _samples {
            if case let .metric(n, _, t, _) = sample, n == name { return t }
        }
        return nil
    }
}

// MARK: - Shared helpers

extension GLKTelemetrySuite {
    /// Restore global Intellectus state to (disabled, NoOpSink).
    /// Called from every test via defer so a throwing test still cleans up.
    static func resetIntellectus() {
        Intellectus.setEnabled(false)
        Intellectus.install(sink: NoOpSink.shared)
    }

    /// Build an isolated in-memory storage instance (each call produces a distinct store).
    static func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
    }

    static let testOwner = OwnerCredentials(ownerIdentifier: "glk-telemetry-tests")

    static func locusOnlyParams(name: String = "TelemetryTest") -> EstateProvisionParams {
        EstateProvisionParams(
            estateName: name,
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "TestProfile",
            syncMode: .none
        )
    }
}

extension GLKTelemetrySuite.ProvisionTests {
    func glkParams(name: String = "TelemetryGLK") -> EstateProvisionParams {
        EstateProvisionParams(
            estateName: name,
            kind: .glk,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none
        )
    }

    /// Provision metrics tagged with `handle`'s estate UUID. The
    /// Intellectus facade is process-global and `withIntellectusLock`
    /// only covers suites that take it — concurrent tests in OTHER
    /// suites also provision estates while the spy sink is installed,
    /// so unfiltered counts race. Filtering by estate_id pins each
    /// assertion to the estate this test provisioned.
    func provisionMetrics(
        in sink: CapturingSink, for handle: EstateHandle
    ) -> [StatSample] {
        sink.metrics(named: "geniuslocus.estate.provision", estateID: handle.estateUUID)
    }
}
