import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// Subject trio on the drawer row.
///
/// The subject is the one-sentence AI-facing summary of a drawer's content,
/// stored as three nullable columns (`subject`, `subject_pipeline_version`,
/// `subject_at`) written or cleared together. NULL `subject` is the
/// backfill-eligibility predicate. There is no presence bit: the operational
/// feature-flag region is full, and no Bool stored property is allowed. Every
/// content-touching write NULLs the trio in the same statement, exactly as
/// it NULLs `ssc_facts`: derived text must not outlive the content it
/// summarizes.
@Suite("SubjectRepresentationTests", .scratchDirectory)
struct SubjectRepresentationTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-subject-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func sampleDrawer(id: String = "s1") -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "The quarterly planning meeting moved to Thursday. "
                + "Sarah sends updated invites Monday. Update travel plans.",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6"
        )
    }

    /// An AI-facing register sample, within the 120-character contract.
    let sampleSubject =
        "Quarterly planning moved to Thursday; Sarah sends invites Monday; travel plans need updating."

    // MARK: - Entity defaults and Codable

    @Test("Drawer subject fields default to nil")
    func drawerSubjectFieldsDefaultNil() {
        let d = sampleDrawer()
        #expect(d.subject == nil)
        #expect(d.subjectPipelineVersion == nil)
        #expect(d.subjectAt == nil)
    }

    @Test("Drawer Codable round-trips the three subject fields")
    func drawerCodableRoundTripsSubject() throws {
        let d = Drawer(
            id: TestStorage.tid("scodable"),
            content: "content",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            subject: "Meeting moved Thursday; invites Monday.",
            subjectPipelineVersion: "ai-v1",
            subjectAt: t(1_700_000_100)
        )
        let decoded = try JSONDecoder().decode(
            Drawer.self, from: JSONEncoder().encode(d))
        #expect(decoded.subject == d.subject)
        #expect(decoded.subjectPipelineVersion == "ai-v1")
        #expect(decoded.subjectAt == d.subjectAt)
        #expect(decoded == d)
    }

    @Test("payloads encoded before the trio existed decode with nil subjects")
    func preTrioPayloadDecodesNilSubject() throws {
        // Decoding must accept payloads without subject keys, from writers that
        // predate the trio: strip the keys from a fresh encoding.
        let old = sampleDrawer()
        let data = try JSONEncoder().encode(old)
        var dict = try JSONSerialization.jsonObject(with: data) as! [String: Any]
        dict.removeValue(forKey: "subject")
        dict.removeValue(forKey: "subjectPipelineVersion")
        dict.removeValue(forKey: "subjectAt")
        let stripped = try JSONSerialization.data(withJSONObject: dict)
        let decoded = try JSONDecoder().decode(Drawer.self, from: stripped)
        #expect(decoded.subject == nil)
        #expect(decoded.subjectPipelineVersion == nil)
        #expect(decoded.subjectAt == nil)
    }
}
