// DrawerStore+countMissingSubject.swift
//
// `countMissingSubject`: Producer-contract regeneration count for live, non-empty-content drawers.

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
    public func countMissingSubject(pipelineVersion: String) async throws -> Int {
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .and([
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
                .neq(Column(table: "drawers", name: "content"), .text("")),
                .or([
                    .isNull(Column(table: "drawers", name: "subject")),
                    .isNull(Column(table: "drawers", name: "subject_pipeline_version")),
                    .neq(Column(table: "drawers", name: "subject_pipeline_version"),
                         .text(pipelineVersion)),
                ]),
                .bitmaskNone(Column(table: "drawers", name: "operationalBitmap"),
                             mask: DrawerFeatureFlags.subjectNotSubject.rawValue),
            ]),
            orderBy: [], limit: nil, offset: nil, columns: ["id"]
        )
        return rows.count
    }
}
