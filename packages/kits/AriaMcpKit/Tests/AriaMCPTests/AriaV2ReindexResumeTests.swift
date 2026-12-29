// AriaV2ReindexResumeTests.swift
//
// The reindex lane selection (`AriaV2GeniusLocusDataMobilityAuthority.reindexKitLanes`)
// for the "all" and "dense" lanes, with wing LSA on and off.

import Testing
@testable import AriaMCP

@Suite("ARIA v2 reindex lanes with wing LSA")
struct AriaV2ReindexResumeTests {
    @Test("the reindex lanes drop wing LSA while it is disabled")
    func reindexLanesDropWingLSAWhileDisabled() {
        #expect(AriaV2GeniusLocusDataMobilityAuthority.reindexKitLanes("all", wingLSAEnabled: false) == ["lexicon"])
        #expect(AriaV2GeniusLocusDataMobilityAuthority.reindexKitLanes("dense", wingLSAEnabled: false).isEmpty)
        #expect(AriaV2GeniusLocusDataMobilityAuthority.reindexKitLanes("all", wingLSAEnabled: true) == ["lsa", "lexicon"])
        #expect(AriaV2GeniusLocusDataMobilityAuthority.reindexKitLanes("dense", wingLSAEnabled: true) == ["lsa"])
    }
}
