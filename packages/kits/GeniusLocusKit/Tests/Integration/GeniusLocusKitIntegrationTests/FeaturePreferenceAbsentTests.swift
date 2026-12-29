import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Test(.scratchDirectory, arguments: [
    (task: "fact-extraction", enabled: false),
    (task: "lattice-score", enabled: true),
])
func featurePreferenceAbsentDefaults(_ row: (task: String, enabled: Bool)) async throws {
    let (kit, handle) = try await openDrainEstate(TestScratch.directory, drawers: 0, now: Date())
    #expect(try await kit.featurePreference(taskID: row.task, for: handle).enabled == row.enabled)
    try await kit.close(handle)
}

@Test(.scratchDirectory, arguments: [
    (task: "fact-extraction", enabled: false),
    (task: "lattice-score", enabled: true),
])
func workerPreferencesAbsentDefaults(_ row: (task: String, enabled: Bool)) async throws {
    let (kit, handle) = try await openDrainEstate(TestScratch.directory, drawers: 0, now: Date())
    let preferences = try await kit.workerPreferences(for: handle)
    let json = try #require(preferences["feature_preference." + row.task])
    let preference = try JSONDecoder().decode(FeaturePreference.self, from: Data(json.utf8))
    #expect(preference.enabled == row.enabled)
    try await kit.close(handle)
}
