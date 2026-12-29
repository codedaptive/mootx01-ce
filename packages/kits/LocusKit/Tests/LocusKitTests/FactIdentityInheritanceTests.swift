import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// The assignment rule behind `DrawerStore.inheritStoredFactIdentities`
/// (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh).
@Suite("Fact identity inheritance", .scratchDirectory)
struct FactIdentityInheritanceTests {
    private let filed = Date(timeIntervalSince1970: 1_600_000_000)
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func stored(_ id: String, state: Int64 = 0, schema: String = "v1",
                        digest: String = "digest", start: Int64 = 0, end: Int64 = 10,
                        template: Int64 = 0, subject: String = "Jack") -> StorageRow {
        StorageRow(values: [
            "id": .text(id), "subject": .text(subject), "predicate": .text("birthday"), "object": .text("June 20th"),
            "sourceDrawerID": .text("source"), "addedBy": .text("first-pass"), "foreignSourceKey": .text(""),
            "foreignRecordID": .text(""), "evidenceQuote": .text("quote"), "evidenceStart": .int(start),
            "evidenceEnd": .int(end), "evidenceStartUTF8Byte": .int(start), "evidenceEndUTF8Byte": .int(end),
            "sourceDigest": .text(digest), "extractorProviderID": .text("p"), "extractorModelID": .text("first"),
            "extractorModelVersion": .text("1"), "extractionSchemaVersion": .text(schema),
            "searchProjection": .text(""), "searchProjectionVersion": .text(""),
            "adjectiveBitmap": .bitmap(state), "operationalBitmap": .bitmap(0), "provenanceBitmap": .bitmap(0),
            "template_bitmap": .bitmap(template), "filedAt": .timestamp(filed),
            "derivation_result_id": .text("result-1"),
        ])
    }

    private func candidate(_ id: String, start: Int = 0, end: Int = 10, digest: String = "digest",
                           subject: String = "Jack") -> KGFact {
        KGFact(id: id, subject: subject, predicate: "birthday", object: "June 20th", sourceDrawerID: "source",
            addedBy: "distilled-fact-duty", evidenceQuote: "quote", evidenceStart: start, evidenceEnd: end,
            evidenceStartUTF8Byte: start, evidenceEndUTF8Byte: end, sourceDigest: digest,
            extractorModelID: "second", extractionSchemaVersion: "v2", filedAt: now)
    }

    @Test("a matching active row lends its id and history fields; the candidate keeps its own values")
    func activeMatchInherits() {
        let result = DrawerStore.assignStoredFactIdentities([candidate("minted")], storedRows: [stored("stored")], boundIDs: ["stored"])
        #expect(result[0].id == "stored")
        #expect(result[0].filedAt == filed && result[0].addedBy == "first-pass")
        #expect(result[0].extractorModelID == "second" && result[0].extractionSchemaVersion == "v2")
    }

    @Test("assignment is one to one: active before withdrawn, then the same span")
    func oneToOnePreference() {
        let rows = [stored("withdrawn", state: 18), stored("active-other-span", start: 20, end: 30), stored("active")]
        let result = DrawerStore.assignStoredFactIdentities(
            [candidate("b-minted"), candidate("a-minted"), candidate("c-minted")], storedRows: rows,
            boundIDs: ["withdrawn", "active-other-span", "active"])
        // Minted-id order: a, b, c. `a` takes the active row on its span, `b`
        // the other active row, `c` the withdrawn row (id only).
        #expect(result.map(\.id) == ["active-other-span", "active", "withdrawn"])
        #expect(result[2].filedAt == now, "a withdrawn match lends only its id")
    }

    /// Compares UTF-8 bytes, because `String ==` calls an NFD and an NFC
    /// spelling equal. A candidate whose subject is the stored one with a
    /// decomposed accent is another claim.
    @Test("a subject spelled NFD does not match the NFC stored subject")
    func decomposedSubjectDoesNotMatch() {
        #expect("Jos\u{E9}" == "Jose\u{301}")
        let rows = [stored("stored", subject: "Jos\u{E9}")]
        #expect(DrawerStore.assignStoredFactIdentities([candidate("minted", subject: "Jos\u{E9}")], storedRows: rows,
            boundIDs: ["stored"])[0].id == "stored")
        #expect(DrawerStore.assignStoredFactIdentities([candidate("minted", subject: "Jose\u{301}")], storedRows: rows,
            boundIDs: ["stored"])[0].id == "minted")
        #expect(!DrawerStore.sameText("Jos\u{E9}", "Jose\u{301}"))
    }

    /// The publication paths compare the claim and the refreshed columns as
    /// UTF-8 bytes: the stored-claim guard,
    /// the retirement match, the refresh's text-column diff and the canonical
    /// value comparison each tell an NFD spelling from the NFC one that
    /// `String ==` calls equal.
    @Test("claim, retirement, refresh columns and canonical value compare as UTF-8 bytes")
    func publicationPathsCompareBytes() {
        let nfc = "Jos\u{E9}", nfd = "Jose\u{301}"
        let row = stored("stored", subject: nfc)
        #expect(DrawerStore.sameStoredClaim(row, candidate("stored", subject: nfc)))
        #expect(!DrawerStore.sameStoredClaim(row, candidate("stored", subject: nfd)))
        #expect(DrawerStore.replacesClaim(candidate("minted", subject: nfc), row))
        #expect(!DrawerStore.replacesClaim(candidate("minted", subject: nfd), row))
        // The stored row's projection is "": a fact projecting `nfc` writes it,
        // and a row holding `nfc` takes an `nfd` projection as a change.
        func projecting(_ text: String) -> KGFact {
            KGFact(id: "stored", subject: nfc, predicate: "birthday", object: "June 20th", sourceDrawerID: "source",
                addedBy: "distilled-fact-duty", evidenceQuote: "quote", evidenceStart: 0, evidenceEnd: 10,
                evidenceStartUTF8Byte: 0, evidenceEndUTF8Byte: 10, sourceDigest: "digest",
                extractorProviderID: "p", extractorModelID: "first", extractorModelVersion: "1",
                extractionSchemaVersion: "v1", searchProjection: text, filedAt: now)
        }
        let projected = StorageRow(values: row.values.merging(["searchProjection": .text(nfc)]) { $1 })
        #expect(DrawerStore.refreshedTextColumns(projected, with: projecting(nfc)).isEmpty)
        #expect(DrawerStore.refreshedTextColumns(projected, with: projecting(nfd)) == ["searchProjection": .text(nfd)])
        func value(_ normalized: String) -> KGFactCanonicalValue {
            KGFactCanonicalValue(catalogID: "catalog", catalogDigest: "digest", shapeID: "shape", predicateID: "birthday",
                valueType: .text, normalizedValue: normalized, temporalPrecision: nil, assertionKind: .asserted,
                polarity: .positive, modality: .factual, attribution: nil, payloadVersion: 1)
        }
        #expect(value(nfc) == value(nfd))
        #expect(DrawerStore.sameValue(value(nfc), value(nfc)))
        #expect(!DrawerStore.sameValue(value(nfc), value(nfd)))
    }

    @Test("a fact whose own id is stored keeps it and reserves that row")
    func ownIDKept() {
        let result = DrawerStore.assignStoredFactIdentities([candidate("other"), candidate("stored")],
            storedRows: [stored("stored")], boundIDs: ["stored"])
        #expect(result.map(\.id) == ["other", "stored"])
    }

    @Test("rows bound to another work key, unbound, manual, retired-other-state and other-digest rows are not matched")
    func excludedRows() {
        // "unbound" has no binding at all, "other-work-key" one of another key:
        // neither is in `boundIDs`.
        let rows = [stored("other-work-key"), stored("unbound"), stored("manual", schema: ""),
                    stored("expired", state: 19), stored("old-digest", digest: "other")]
        let result = DrawerStore.assignStoredFactIdentities([candidate("minted")], storedRows: rows,
            boundIDs: ["manual", "expired", "old-digest"])
        #expect(result[0].id == "minted")
    }
}
