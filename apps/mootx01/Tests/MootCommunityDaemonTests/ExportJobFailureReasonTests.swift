// ExportJobFailureReasonTests.swift
//
// Pins the export job's failure reason for each kind of write error.
// Unit: the mapping is pure (errors are values; no disk or estate).

import Foundation
import Testing
import VaultKit
@testable import MootCommunityDaemon

@Suite("ExportJobFailureReason")
struct ExportJobFailureReasonTests {

    private struct OtherError: Error {}

    @Test(arguments: [
        (VaultKitError.exportTargetExists("/x/export.json") as Error, "destination-exists"),
        (VaultKitError.adapterError("refused") as Error, "unexpected-failure"),
        (OtherError() as Error, "unexpected-failure"),
    ])
    func reasonForError(error: Error, expected: String) {
        #expect(exportJobFailureReason(for: error) == expected)
    }
}
