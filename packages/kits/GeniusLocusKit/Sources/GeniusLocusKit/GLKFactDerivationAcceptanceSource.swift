import LocusKit
import PersistenceKit

/// GeniusLocusKit's answer to LocusKit's fact-derivation acceptance questions
/// (R-305): whether the estate's registered format carries the binding
/// protocol, and the raw acceptance pointer for a work key. Both tables it
/// reads (`glk_estate_format`, `derivation_acceptance`) are GLK's, so GLK
/// answers for them and LocusKit reads neither. Install it over the same
/// storage the estate or store uses, before any fact read.
public struct GLKFactDerivationAcceptanceSource: FactDerivationAcceptanceSource {
    private let storage: any Storage

    /// Reads through `storage`, which must be the storage the estate or store
    /// this source is installed on uses.
    public init(storage: any Storage) {
        self.storage = storage
    }

    /// True iff the `GLKEstateFormat` ledger is above 0 and the registered
    /// format is 1.11 or later. The ledger is checked first, not
    /// `EstateFormatStore.readIfPresent`, because a composite estate can hold
    /// the format table without registering it, and such a format must not
    /// count. A registered format whose row is missing or malformed throws.
    public func carriesBindingProtocolByEstateFormat() async throws -> Bool {
        guard try await storage.currentSchemaVersion(for: "GLKEstateFormat") > 0 else { return false }
        let rows = try await storage.rowStore.query(table: "glk_estate_format",
            where: .eq(Column(table: "glk_estate_format", name: "id"), .text("estate-format")),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first, case let .int(major)? = row["major"],
              case let .int(minor)? = row["minor"] else {
            throw StorageError.invalidQuery(detail: "registered estate format is missing or malformed")
        }
        return major > 1 || (major == 1 && minor >= 11)
    }

    /// The `derivation_acceptance` row's `result_id` and `source_revision_digest`
    /// for this work key, nil when there is no row or either column is not
    /// text. The row is returned as stored, with no check that its result is
    /// staged: the protocol asks for the raw pointer, and LocusKit compares it
    /// with the fact's binding itself.
    public func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        let rows = try await storage.rowStore.query(table: "derivation_acceptance",
            where: .eq(Column(table: "derivation_acceptance", name: "work_key_digest"), .text(workKeyDigest)),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first, case let .text(resultID)? = row["result_id"],
              case let .text(sourceRevisionDigest)? = row["source_revision_digest"] else { return nil }
        return FactDerivationAcceptancePointer(resultID: resultID, sourceRevisionDigest: sourceRevisionDigest)
    }
}
