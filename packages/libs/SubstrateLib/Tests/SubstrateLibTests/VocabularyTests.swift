// VocabularyTests.swift
//
// `AuditGateTests` cases for `VocabularyValidator.freeze` and `Vocabulary.basis`.

import Foundation
import Testing
@testable import SubstrateLib
import SubstrateML
import SubstrateKernel
import SubstrateTypes

extension AuditGateTests {
    @Test func testFreezeRejectsOverlap() {
        let a = FieldSlot(column: .operational, shift: 0, width: 4, label: "a")
        let b = FieldSlot(column: .operational, shift: 2, width: 4, label: "b") // overlaps a at bits 2-3
        guard case .failure(.overlap) = VocabularyValidator.freeze(union: [a, b]) else {
            Issue.record("expected overlap"); return
        }
    }

    @Test func testFreezeRejectsBasisCollision() {
        // Adjective bits 0-5 are the basis state field.
        let collide = FieldSlot(column: .adjective, shift: 0, width: 6, label: "myState")
        guard case .failure(.basisCollision) = VocabularyValidator.freeze(union: [collide]) else {
            Issue.record("expected basisCollision"); return
        }
    }

    @Test func testFreezeRejectsMalformedWidth() {
        let bad = FieldSlot(column: .operational, shift: 60, width: 8, label: "runsPast64")
        guard case .failure(.malformedWidth) = VocabularyValidator.freeze(union: [bad]) else {
            Issue.record("expected malformedWidth"); return
        }
    }

    @Test func testFreezeRejectsValueExceedingWidth() {
        let bad = FieldSlot(column: .operational, shift: 0, width: 2, label: "small", legalValues: [0,1,9])
        guard case .failure(.valueExceedsWidth) = VocabularyValidator.freeze(union: [bad]) else {
            Issue.record("expected valueExceedsWidth"); return
        }
    }

    // Basis legalValues are derived from the SubstrateLib-local adjective
    // enums, not from hardcoded integer arrays. Verify each slot's set
    // equals the corresponding enum's allCases raw values.
    @Test func testBasisLegalValuesDerivedFromAuditEnums() {
        let state = Vocabulary.basis.first(where: { $0.label == "state" })
        let sens  = Vocabulary.basis.first(where: { $0.label == "sensitivity" })
        let exp   = Vocabulary.basis.first(where: { $0.label == "exportability" })
        let trust = Vocabulary.basis.first(where: { $0.label == "trust" })
        #expect(state?.legalValues == Set(AuditState.allCases.map { Int64($0.rawValue) }),
            "state slot legalValues must equal AuditState.allCases raws")
        #expect(sens?.legalValues == Set(AuditSensitivity.allCases.map { Int64($0.rawValue) }),
            "sensitivity slot legalValues must equal AuditSensitivity.allCases raws")
        #expect(exp?.legalValues == Set(AuditExportability.allCases.map { Int64($0.rawValue) }),
            "exportability slot legalValues must equal AuditExportability.allCases raws")
        #expect(trust?.legalValues == Set(AuditTrust.allCases.map { Int64($0.rawValue) }),
            "trust slot legalValues must equal AuditTrust.allCases raws")
    }

    // I-22: a secret row cannot be exportable. The substrate basis check
}
