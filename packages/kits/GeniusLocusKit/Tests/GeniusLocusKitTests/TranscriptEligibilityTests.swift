// TranscriptEligibilityTests.swift
//
// Transcript eligibility: declared and multiline legacy role turns qualify, prose and
// quoted dialogue do not.

import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Transcript eligibility")
struct TranscriptEligibilityTests {
    private func drawer(_ content: String) -> Drawer {
        Drawer(content: content, parentNodeId: "room", addedBy: "test",
               filedAt: .distantPast, embeddingModelID: "test")
    }

    @Test("declared and multiline legacy turns qualify; prose and quoted dialogue do not")
    func legacyRoleTurns() {
        #expect(TranscriptEligibility.classify(drawer("\nUser:\nThe LME summary is attached.\nIt includes the evidence receipt.\n\nAssistant: I will preserve the receipt\nand keep the original query bytes.")) == .legacyRoleTurns)
        #expect(TranscriptEligibility.classify(drawer("The report begins with an editorial note.\nUser: where is the file?\nAssistant: it is in the cabinet")) == .notTranscript)
        #expect(TranscriptEligibility.classify(drawer("> User: where is the file?\n> Assistant: it is in the cabinet")) == .notTranscript)
        #expect(TranscriptEligibility.classify(Drawer(
            content: "ordinary prose remains authoritative when declared transcript", parentNodeId: "room",
            addedBy: "test", filedAt: .distantPast, embeddingModelID: "test",
            operationalBitmap: Int64(ContentKind.transcript.rawValue) << 6
        )) == .declaredTranscript)
    }
}
