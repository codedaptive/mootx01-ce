import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// The S-241 digest contract, pure: no storage. The digest cases are the shared file's
/// (`Conformance/conflict_proposal_v1.json`); the Rust twin reads the same cases. The
/// expected digests there are fixed literals in the shared file, not computed by
/// production code.
@Suite("ProposalDigestConformanceTests")
struct ProposalDigestConformanceTests {

    /// A drawer with the digest's material set and everything else at its default. Times
    /// are epoch milliseconds, as the shared file states them.
    static func drawer(
        id: String = "d-ref-source", content: String = "The flag is on.", parent: String = "parent-ref",
        subject: String? = nil, addedBy: String = "vector",
        eventMs: Int64 = 1_700_000_000_000, filedMs: Int64 = 1_700_000_000_001,
        adj: Int64 = 0, op: Int64 = 0, tomb: Int64? = nil,
        embedding: String = "m", provenance: Int64 = 0,
        lineage: UUID = UUID(uuidString: "00000000-0000-4000-8000-00000000d0d0")!,
        udcCode: String = "", udcFacets: String? = nil, wikidataQID: String? = nil,
        sourceFile: String? = nil, chunkIndex: Int? = nil, removedByBatch: String? = nil,
        sscFacts: String? = nil, subjectPipelineVersion: String? = nil, subjectAt: Date? = nil
    ) -> Drawer {
        Drawer(
            id: id, content: content, parentNodeId: parent, sourceFile: sourceFile, chunkIndex: chunkIndex,
            addedBy: addedBy, filedAt: ISO8601.date(epochMilliseconds: filedMs),
            eventTime: ISO8601.date(epochMilliseconds: eventMs), embeddingModelID: embedding,
            tombstonedAt: tomb.map { ISO8601.date(epochMilliseconds: $0) }, removedByBatch: removedByBatch,
            provenance: provenance, adjectiveBitmap: adj, operationalBitmap: op, lineageID: lineage,
            udcCode: udcCode, udcFacets: udcFacets, wikidataQID: wikidataQID, sscFacts: sscFacts,
            subject: subject, subjectPipelineVersion: subjectPipelineVersion, subjectAt: subjectAt)
    }

    static let target = drawer(id: "bbbbbbbb-0000-4000-8000-000000000002", content: "The flag is not on.",
                               subject: "")

    static func digests(_ source: Drawer) throws -> (sourceDigest: String, evidenceDigest: String) {
        try AtomicConflictProposalRequest.digests(
            source: source, target: target, tier: 2, renewalIdentity: "tier2:negation_asymmetry@1")
    }

    @Test("every digest case in conflict_proposal_v1.json computes its expected source and evidence digest")
    func digest_vectors_match_shared_file() throws {
        let vectors = try S241Fixture.vectors()
        #expect(vectors.version == 1)
        #expect(!vectors.digestCases.isEmpty)
        for c in vectors.digestCases {
            let source = try S241Fixture.drawer(c.source)
            let target = try S241Fixture.drawer(c.target)
            let computed = try AtomicConflictProposalRequest.digests(
                source: source, target: target, tier: c.tier, renewalIdentity: c.renewalIdentity)
            #expect(computed.sourceDigest == c.sourceDigest, "\(c.name): source digest")
            #expect(computed.evidenceDigest == c.evidenceDigest, "\(c.name): evidence digest")
        }
    }

    @Test("both digests are 64 lowercase hex characters")
    func digest_is_lowercase_hex_sha256() throws {
        let computed = try Self.digests(Self.drawer())
        let hex = Set("0123456789abcdef")
        for value in [computed.sourceDigest, computed.evidenceDigest] {
            #expect(value.count == 64, "a SHA-256 digest is 64 characters")
            #expect(value.allSatisfy { hex.contains($0) }, "the digest is lowercase hex")
        }
    }

    /// Every field in the digest's material changes the source digest and the evidence
    /// digest. The id is covered with its case kept.
    @Test("the source digest changes when any covered field changes")
    func digest_changes_when_a_covered_field_changes() throws {
        let baseline = try Self.digests(Self.drawer())
        let variants: [(field: String, drawer: Drawer)] = [
            ("id case", Self.drawer(id: "D-REF-SOURCE")),
            ("content", Self.drawer(content: "The flag is off.")),
            ("parent_node_id", Self.drawer(parent: "parent-other")),
            ("subject", Self.drawer(subject: "a subject")),
            ("added_by", Self.drawer(addedBy: "someone")),
            ("event_time", Self.drawer(eventMs: 1_700_000_000_002)),
            ("filed_at", Self.drawer(filedMs: 1_700_000_000_002)),
            ("adjective_bitmap", Self.drawer(adj: 1 << 48)),
            ("operational_bitmap", Self.drawer(op: 1 << 50)),
            ("tombstoned_at", Self.drawer(tomb: 1_700_000_000_005)),
        ]
        for v in variants {
            let computed = try Self.digests(v.drawer)
            #expect(computed.sourceDigest != baseline.sourceDigest, "\(v.field) is in the material")
            #expect(computed.evidenceDigest != baseline.evidenceDigest, "\(v.field) reaches the evidence digest")
        }
    }

    /// Fields outside the enumerated material leave both digests as they were. The
    /// provenance, lineage, metadata, lattice, facts, subject pipeline and embedding fields
    /// are not covered, and the SPEC states it.
    @Test("the source digest ignores fields outside the enumerated material")
    func digest_ignores_fields_outside_the_material() throws {
        let baseline = try Self.digests(Self.drawer())
        let variants: [(field: String, drawer: Drawer)] = [
            ("embedding_model_id", Self.drawer(embedding: "other-model")),
            ("provenance", Self.drawer(provenance: 1 << 4)),
            ("lineage_id", Self.drawer(lineage: UUID())),
            ("udc_code", Self.drawer(udcCode: "999")),
            ("udc_facets", Self.drawer(udcFacets: "facet")),
            ("wikidata_qid", Self.drawer(wikidataQID: "Q42")),
            ("source_file", Self.drawer(sourceFile: "notes.md")),
            ("chunk_index", Self.drawer(chunkIndex: 4)),
            ("removed_by_batch", Self.drawer(removedByBatch: "batch-7")),
            ("ssc_facts", Self.drawer(sscFacts: "{}")),
            ("subject_pipeline_version", Self.drawer(subjectPipelineVersion: "pipeline-2")),
            ("subject_at", Self.drawer(subjectAt: ISO8601.date(epochMilliseconds: 1_700_000_000_003))),
        ]
        for v in variants {
            let computed = try Self.digests(v.drawer)
            #expect(computed.sourceDigest == baseline.sourceDigest, "\(v.field) is not covered")
            #expect(computed.evidenceDigest == baseline.evidenceDigest, "\(v.field) does not reach the evidence digest")
        }
    }

    /// A nil subject and an empty subject are the same material.
    @Test("a nil subject digests as the empty subject")
    func digest_treats_nil_subject_as_empty() throws {
        let asNil = try Self.digests(Self.drawer(subject: nil))
        let asEmpty = try Self.digests(Self.drawer(subject: ""))
        #expect(asNil.sourceDigest == asEmpty.sourceDigest)
        #expect(asNil.evidenceDigest == asEmpty.evidenceDigest)
    }

    /// A timestamp the ISO8601 round trip cannot carry is invalidContent, never a digest
    /// built from a clamped value.
    /// no twin: the Rust digest helper (`conflict_proposal_digests`, rust/src/drawer_store/conflict_proposal_digests.rs:5) is infallible and hashes integer timestamps, so NaN is not representable there; the invalidContent check is in the filer. Covered by packages/kits/LocusKit/rust/tests/s241_legacy_regression_tests/validation.rs:87 `legacy_unsupported_timestamp_is_invalid_content`.
    @Test("an unsupported timestamp in either drawer throws invalidContent")
    func digest_throws_invalid_content_for_unsupported_timestamp() throws {
        let beyondYear9999 = Self.drawer(filedMs: 300_000_000_000_000)
        let nanEventTime = Drawer(
            id: "d-nan", content: "nan", parentNodeId: "parent-ref", addedBy: "vector",
            filedAt: ISO8601.date(epochMilliseconds: 1_700_000_000_001),
            eventTime: Date(timeIntervalSince1970: .nan), embeddingModelID: "m")
        let sources = [beyondYear9999, nanEventTime]
        for source in sources {
            do {
                _ = try Self.digests(source)
                Issue.record("an unsupported source timestamp must throw invalidContent")
            } catch LocusKitError.invalidContent(_) {
                // Expected.
            } catch {
                Issue.record("expected invalidContent, got \(error)")
            }
        }
        do {
            _ = try AtomicConflictProposalRequest.digests(
                source: Self.drawer(), target: beyondYear9999, tier: 2, renewalIdentity: "tier2:negation_asymmetry@1")
            Issue.record("an unsupported target timestamp must throw invalidContent")
        } catch LocusKitError.invalidContent(_) {
            // Expected.
        } catch {
            Issue.record("expected invalidContent for the target, got \(error)")
        }
    }
}
