// DutyLimitsTests.swift
// DutyLimits: settings-derived reference expansion bounds.

import Testing
import struct ContextDistillLib.ReferenceExpansionLimits
import MootProductIdentity
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

@Suite("DutyLimits settings-derived rendering bounds")
struct DutyLimitsTests {
    @Test func referenceExpansionLimitsCopySettingsAndDefault() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data(#"{"context_distill":{"reference_expansion_max_bytes":1234,"reference_expansion_max_ratio":7}}"#.utf8)
            .write(to: directory.appendingPathComponent("config.json"))
        let settings = MootProductIdentity.Settings.load(configurationDirectory: directory)
        #expect(DutyLimits(settings: settings).referenceExpansionLimits ==
            ReferenceExpansionLimits(maxBytes: 1234, maxRatio: 7))
        #expect(DutyLimits().referenceExpansionLimits ==
            ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
        // Explicit values are already the caller's policy; DutyLimits must not clamp them.
        let explicit = ReferenceExpansionLimits(maxBytes: 0, maxRatio: 0)
        #expect(DutyLimits(referenceExpansionLimits: explicit).referenceExpansionLimits == explicit)
    }
}
