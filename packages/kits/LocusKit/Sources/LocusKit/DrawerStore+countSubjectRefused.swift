// DrawerStore+countSubjectRefused.swift
//
// `countSubjectRefused`: Rows one producer has refused: NULL subject with that producer's refusal
// marker in `subject_pipeline_version`.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Rows one producer has refused: NULL subject with that producer's
    /// refusal marker in `subject_pipeline_version`.
    public func countSubjectRefused(pipelineVersion: String) async throws -> Int {
        try await storage.rowStore.count(
            table: "drawers",
            where: .and([
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
                .isNull(Column(table: "drawers", name: "subject")),
                .eq(Column(table: "drawers", name: "subject_pipeline_version"),
                    .text(Self.subjectRefusedMarker(for: pipelineVersion))),
            ]))
    }
}
