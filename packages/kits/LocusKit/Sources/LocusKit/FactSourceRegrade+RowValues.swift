import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    package static func estateIdentity(rows: any RowStore) async throws -> (uuid: UUID, raw: String) {
        let row = try await rows.query(table: "manifest",
            where: .eq(Column(table: "manifest", name: "key"), .text("estate_uuid")),
            orderBy: [], limit: 1, offset: nil).first
        guard case .text(let raw)? = row?["value"], let uuid = UUID(uuidString: raw) else {
            throw LocusKitError.invalidContent("inbound re-grade: the estate has no readable estate_uuid")
        }
        return (uuid, raw)
    }

    package static func int64(_ value: TypedValue?) -> Int64 {
        switch value {
        case .bitmap(let v)?, .int(let v)?: return v
        default: return 0
        }
    }

    package static func string(_ value: TypedValue?) -> String {
        if case .text(let s)? = value { return s }
        return ""
    }
}
