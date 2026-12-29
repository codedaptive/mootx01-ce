// Literal legacy declarations are compared with the live corpus layout,
// including BundleStore's packed and full-width stamp columns.

import Testing
import Foundation
import PersistenceKit
import SynapseKit

@testable import CorpusKit
import CorpusKitTestSupport

@Suite("LegacyCorpusFixture", .serialized, .scratchDirectory)
struct LegacyCorpusFixtureTests {

    @Test func legacyLayoutIsDistinguishableFromCurrentLayout() {
        let legacy = LegacyCorpusFixtures.legacyCorpusLaneDeclaration.layoutSignatureText()
        let current = LegacyCorpusFixtures.currentCorpusLaneDeclaration.layoutSignatureText()
        #expect(legacy != current)

        // The live layout includes content hashes, corpus metadata and the
        // vectors filed-at index; the literal v7-era layout has none of them.
        #expect(!legacy.contains("col=content_hash"))
        #expect(current.contains("col=content_hash"))
        #expect(!legacy.contains("table=corpus_metadata"))
        #expect(current.contains("table=corpus_metadata"))
        #expect(!legacy.contains("index=idx_vectors_filed_at_item"))
        #expect(current.contains("index=idx_vectors_filed_at_item"))
    }

    @Test func legacyV3LiteralKeepsThePackedLayoutAndLiveDeclarationHasFullWidthStamps() {
        let legacy = LegacyBundleFixture.legacyBundleStoreV3Declaration.layoutSignatureText()
        #expect(legacy.contains("col=content_hash"))
        #expect(!legacy.contains("col=physical_time"))
        #expect(!legacy.contains("col=logical_count"))
        #expect(!legacy.contains("col=node_id"))
        #expect(legacy.contains("table=corpus_metadata"))
        #expect(legacy.contains("index=idx_chunks_hlc table=chunks cols=hlc unique=0"))

        let live = BundleStore.schemaDeclaration.layoutSignatureText()
        #expect(live.contains("col=physical_time type=int null=0"))
        #expect(live.contains("col=logical_count type=int null=0"))
        #expect(live.contains("col=node_id type=int null=0"))
        #expect(live.contains("index=idx_chunks_hlc table=chunks cols=physical_time,logical_count,node_id,id unique=0"))
    }

}
