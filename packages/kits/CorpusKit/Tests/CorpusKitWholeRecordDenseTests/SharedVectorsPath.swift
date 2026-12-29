// Test-target copy of the shared-vectors locator (the CorpusKitTests helper
// is not visible from this target). Both resolve Tests/SharedVectors relative
// to this source file.

import Foundation

/// Resolve a file in Tests/SharedVectors relative to this source file.
/// The fixture folder is a sibling of this file's folder, Tests/CorpusKitWholeRecordDenseTests.
func sharedVectorsURL(for name: String) -> URL {
    // #filePath → .../Tests/CorpusKitWholeRecordDenseTests/SharedVectorsPath.swift
    let thisFile = URL(fileURLWithPath: #filePath)
    return thisFile
        .deletingLastPathComponent()          // CorpusKitWholeRecordDenseTests/
        .deletingLastPathComponent()          // Tests/
        .appendingPathComponent("SharedVectors")
        .appendingPathComponent(name)
}
