// EstateAdminCacheTests.swift
//
// Admin storage uses the hot cache ON by default. This file holds the
// environment-driven resolver's default, which hosts no estate. The tests that
// provision estates and inspect their backing storage are in the integration
// target's EstateAdminCacheTests.swift.

import Testing
import Foundation
@testable import MootManager

@Suite("EstateAdmin — hot cache")
struct EstateAdminCacheTests {

    // MARK: - Default resolver is cache-ON

    @Test("resolveCacheConfig default (no env override) is enabled")
    func resolverDefaultIsEnabled() {
        // In a normal test process MOOTX01_ESTATE_CACHE is unset → cache ON.
        // (If a CI runner sets it to 0 the assertion below would flip; the
        // resident host ships with it unset, which is the contract we encode.)
        if ProcessInfo.processInfo.environment["MOOTX01_ESTATE_CACHE"] == nil {
            let cfg = EstateAdmin.resolveCacheConfig()
            #expect(cfg.enabled)
            #expect(cfg.ceilingBytes > 0)
            // Secret-exclusion clamp holds: threshold never exceeds 2.
            #expect(cfg.sensitivityThreshold <= 2)
        }
    }
}
