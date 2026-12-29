import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

extension CaptureTunnelTests {
    @Test("empty source wing is rejected")
    func rejectsEmptySourceWing() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(); frame.sourceWing = ""
        await #expect(throws: LocusKitError.self) { _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000)) }
    }

    @Test("empty source room is rejected")
    func rejectsEmptySourceRoom() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(); frame.sourceRoom = ""
        await #expect(throws: LocusKitError.self) { _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000)) }
    }

    @Test("empty target wing is rejected")
    func rejectsEmptyTargetWing() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(); frame.targetWing = ""
        await #expect(throws: LocusKitError.self) { _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000)) }
    }

    @Test("empty target room is rejected")
    func rejectsEmptyTargetRoom() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(); frame.targetRoom = ""
        await #expect(throws: LocusKitError.self) { _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000)) }
    }

    @Test("empty label is rejected")
    func rejectsEmptyLabel() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(); frame.label = ""
        await #expect(throws: LocusKitError.self) { _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000)) }
    }

    @Test("empty addedBy is rejected")
    func rejectsEmptyAddedBy() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(); frame.addedBy = ""
        await #expect(throws: LocusKitError.self) { _ = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000)) }
    }
}
