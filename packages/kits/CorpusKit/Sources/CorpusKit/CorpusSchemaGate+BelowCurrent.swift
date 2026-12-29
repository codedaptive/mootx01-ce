import PersistenceKit

extension CorpusSchemaGate {
    /// The first reason the store may not open at `declarations`, or nil when it may.
    ///
    /// Checked in order: a kit recorded only under a former ID, a profile store
    /// that lacks a component's row, and a kit recorded below its declared version.
    /// A kit with no row passes the last check; the open creates it.
    package static func belowCurrent(
        declarations: [SchemaDeclaration], formerKitIDs: [FormerKitID],
        version: (String) async throws -> Int
    ) async throws -> BelowCurrentSchema? {
        for (former, current) in formerKitIDs {
            guard let declaration = declarations.first(where: { $0.kitID == current }) else { continue }
            let stored = try await version(former)
            guard stored > 0, try await version(current) == 0 else { continue }
            return BelowCurrentSchema(
                reason: "corpus schema \(current) is recorded under its former id \(former) at version \(stored)",
                stored: 0, required: declaration.version)
        }
        if let absent = try await absentComponent(declarations: declarations, version: version) { return absent }
        for declaration in declarations {
            let stored = try await version(declaration.kitID)
            guard stored == 0 || stored >= declaration.version else {
                return BelowCurrentSchema(
                    reason: "corpus schema \(declaration.kitID) is at version \(stored), current is \(declaration.version)",
                    stored: stored, required: declaration.version)
            }
        }
        return nil
    }

    /// A store whose profile row exists while a component of that profile has no
    /// row holds the component's tables under the profile's kit ID. Only the
    /// upgrade records the component, so an open refuses the store.
    private static func absentComponent(
        declarations: [SchemaDeclaration], version: (String) async throws -> Int
    ) async throws -> BelowCurrentSchema? {
        let profiles = [
            (CorpusSchemaProfile.attachedDeclaration.kitID, CorpusSchemaProfile.attachedComponentDeclarations),
            (CorpusSchemaProfile.standaloneDeclaration().kitID, CorpusSchemaProfile.standaloneComponentDeclarations),
        ]
        for (profile, components) in profiles {
            guard try await version(profile) > 0 else { continue }
            let componentIDs = Set(components.map(\.kitID))
            for declaration in declarations where componentIDs.contains(declaration.kitID) {
                guard try await version(declaration.kitID) == 0 else { continue }
                return BelowCurrentSchema(
                    reason: "corpus schema \(declaration.kitID) is absent from a pre-split \(profile) store",
                    stored: 0, required: declaration.version)
            }
        }
        return nil
    }
}
