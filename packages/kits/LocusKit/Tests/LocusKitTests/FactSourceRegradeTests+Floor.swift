import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    // MARK: The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

    @Test("the floor's operational bits: bit 17 marks it recorded, bits 18-35 hold the per-field floor, bit 36 marks it per field; an unfloored field holds its laxest value; nothing below bit 17 or above bit 36")
    func accessFloorBits() {
        #expect(KGFact.accessFloorRecordedMask == 1 << 17)
        #expect(KGFact.accessFloorMask == ((1 << 37) - (1 << 17)), "bits 17-36")
        #expect(KGFact.accessFloorPerFieldMask == 1 << 36)
        #expect(KGFact.accessFloorMask & KGFact.extractionAxesMask == 0)
        #expect(KGFact.accessFloorMask & (KGFact.factVectorsIndexedFlag | KGFact.provisionalMask | (1 << 13)) == 0)
        let plain = KGFact(subject: "s", predicate: "p", object: "o", sourceDrawerID: "d", filedAt: filedAt)
        #expect(plain.accessFloor == nil, "no floor recorded by default")
        let access = with(0, sensitivity: 48, exportability: 0, trust: 4)
        let recorded = FactSourceRegrade.recordingFloor(KGFact.provisionalMask, access: access | 2)
        #expect(recorded & ~KGFact.accessFloorMask == KGFact.provisionalMask, "every other bit kept")
        #expect(recorded & KGFact.accessFloorPerFieldMask != 0, "every floor this build records is marked per field")
        let fact = KGFact(subject: "s", predicate: "p", object: "o", sourceDrawerID: "d",
                          operationalBitmap: recorded, filedAt: filedAt)
        #expect(fact.accessFloor == access, "the access fields only, in adjective layout")
        #expect(FactSourceRegrade.floor(operational: recorded, adjective: 0, source: 0) == access, "a recorded floor is read as it is")
        #expect(recorded & Int64.min == 0, "never the sign bit")
        // The laxest value of each field: sensitivity normal, exportability
        // public (raw 32, not 0), trust raw 0.
        #expect(FactSourceRegrade.laxestAccess == with(0, sensitivity: 0, exportability: 32, trust: 0))
        // An unrecorded floor: the fields the fact holds stricter than its source.
        let source = with(0, sensitivity: 16, exportability: 32, trust: 4)
        #expect(FactSourceRegrade.floor(operational: 0, adjective: access | (1 << 40) | 2, source: source)
                == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "secret over elevated and private over public are floored; an equal trust is not")
        #expect(FactSourceRegrade.floor(operational: 0, adjective: source, source: source) == FactSourceRegrade.laxestAccess,
                "a fact filed under its source's own access has no floor")
        #expect(FactSourceRegrade.floor(operational: 0, adjective: with(0, trust: 5), source: with(0, exportability: 32, trust: 3))
                == with(0, sensitivity: 0, exportability: 0, trust: 5), "a less trusted fact floors its trust")
        #expect(FactSourceRegrade.floor(operational: 0, adjective: access | 2, source: nil) == access,
                "with no source to compare against, every field is floored")
        // A floor never holds secret and public (I-22): it is recorded private.
        let forbidden = with(0, sensitivity: 48, exportability: 32, trust: 0)
        #expect(FactSourceRegrade.floor(operational: 0, adjective: forbidden, source: nil)
                == with(0, sensitivity: 48, exportability: 0, trust: 0))
        #expect(FactSourceRegrade.floor(operational: 0, adjective: with(0, sensitivity: 48), source: with(0, exportability: 32))
                == with(0, sensitivity: 48, exportability: 0, trust: 0), "a floored secret floors exportability private")
        #expect(KGFact.accessFloor(operational: FactSourceRegrade.recordingFloor(0, access: forbidden))
                == with(0, sensitivity: 48, exportability: 0, trust: 0))
    }

    @Test("a fact filed here under a private source becomes public when its source is made public, and follows its source's trust both ways, locally and from a peer",
          arguments: ["local", "peer"])
    func aLocallyFiledFactFollowsItsSource(_ path: String) async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        #expect(!FactSourceRegrade.isPublic(source), "capture files the source private")
        let filed = bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap")
        // Made public: the fact is public.
        try await regradeSource(f, path, to: with(source, exportability: 32))
        #expect(FactSourceRegrade.isPublic(bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap")),
                "\(path): public, as its source")
        // Trust lowered to derived (raw 4), then raised to canonical (raw 3) and
        // to observed (raw 1): the fact's trust follows each step.
        for trust in [Trust.derived, .canonical, .observed] {
            try await regradeSource(f, path, to: with(source, exportability: 32, trust: Int64(trust.rawValue)))
            #expect((bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap") >> 18) & 63
                    == Int64(trust.rawValue), "\(path): the source's trust \(trust)")
        }
        // Back to private and the filed trust: the fact is back where it was filed.
        try await regradeSource(f, path, to: source)
        let fact = try await row(f.storage, "kg_facts", Self.active)
        #expect(bits(fact, "adjectiveBitmap") == filed, "\(path): back to its filed access")
        #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == FactSourceRegrade.laxestAccess,
                "\(path): no field floored")
    }

    @Test("a fact filed secret under a normal source stays secret through a sensitivity, a trust and an exportability-only re-grade, locally and from a peer; a fact filed under the source's access follows it",
          arguments: ["local", "peer"])
    func aFactFiledSecretStaysSecret(_ path: String) async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        #expect((source >> 6) & 63 == 0, "the source is normal")
        let filed = with(source & ~63, sensitivity: 48)
        try await file(f, Self.secretID, adjective: filed)
        // A sensitivity re-grade, a trust re-grade and an exportability-only re-grade.
        let steps = [with(source, sensitivity: 16), with(source, sensitivity: 16, trust: 4),
                     with(source, sensitivity: 16, exportability: 32, trust: 4)]
        for step in steps {
            try await regradeSource(f, path, to: step)
            let fact = bits(try await row(f.storage, "kg_facts", Self.secretID), "adjectiveBitmap")
            #expect((fact >> 6) & 63 == 48, "\(path): still secret")
            #expect(!FactSourceRegrade.isPublic(fact), "\(path): never public (a floored secret floors exportability, I-22)")
            #expect((fact >> 18) & 63 == (step >> 18) & 63, "\(path): its trust, filed as the source's, follows the source")
            // A fact filed under the source's own access follows it on every field.
            let active = bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap")
            #expect(active & FactSourceRegrade.accessMask == step & FactSourceRegrade.accessMask, "\(path): the source's access")
        }
        // Back to where it started: the secret fact keeps its filed access.
        try await regradeSource(f, path, to: source)
        let fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect(bits(fact, "adjectiveBitmap") == filed, "\(path): back to its filed access, never below it")
        #expect(KGFact.accessFloorRecordedMask & bits(fact, "operationalBitmap") != 0, "\(path): floor recorded")
        #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "\(path): the recorded floor holds only the fields filed stricter than the source")
    }
}
