import CorpusKit
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import QueueKit
import SynapseKit

private let retiredBundleLayoutVersion = 4

/// Bring every CorpusKit schema the store records to its declared version.
///
/// A pre-split store, whose tables are recorded under a profile's kit ID alone,
/// first takes that profile's legacy ladder, then gains a ledger row for each
/// component. Every kit recorded below current then takes its own steps. A kit
/// the store does not record is left for the first open to create.
public func upgradeCorpusSchema(
    storage: any Storage, admission: SchemaUpgradeAdmission?, queue: QueueKit,
    models: [EmbeddingModel], now: Date
) async throws {
    guard let admission else { throw SchemaUpgradeNotAdmitted() }
    guard !models.isEmpty else {
        throw CorpusKitError.invalidConfiguration("Corpus requires at least one embedding model")
    }
    let attached = try await CorpusSchemaGate.ledgerVersion(storage, CorpusSchemaProfile.attachedDeclaration.kitID) > 0
    let bundleVersion = try await attached
        ? 0 : CorpusSchemaGate.ledgerVersion(storage, BundleStore.schemaDeclaration.kitID)
    let ownsBundle = !attached && bundleVersion != retiredBundleLayoutVersion
    try await CorpusSchemaGate.refusePostgresCorpusUpgrade(
        storage: storage,
        declarations: CorpusSchemaGate.upgradeDeclarations + (ownsBundle ? [BundleStore.schemaDeclaration] : []),
        formerKitIDs: CorpusSchemaGate.vectorFormerKitIDs)
    try await splitLegacyProfile(
        storage, profile: CorpusSchemaProfile.attachedDeclaration,
        components: CorpusSchemaProfile.attachedComponentDeclarations, admission: admission,
        legacy: { (CorpusSchemaLegacyProfiles.attached, []) })
    try await splitLegacyProfile(
        storage, profile: CorpusSchemaProfile.standaloneDeclaration(),
        components: CorpusSchemaProfile.standaloneComponentDeclarations, admission: admission,
        legacy: { try await legacyStandaloneProfile(storage) })
    // The bundle follows the split, so a split that refuses leaves the bundle's row as it was.
    if ownsBundle {
        try await CorpusSchemaGate.storeUnavailable("corpus migrate CorpusKit") {
            try await BundleStore.migrateCorpusBundle(storage, version: bundleVersion, admission: admission, now: now)
        }
    }
    for declaration in CorpusSchemaGate.upgradeDeclarations {
        try await upgradeRecordedSchema(storage, declaration, admission: admission, queue: queue, now: now)
    }
}

/// Move the tables recorded under `profile`'s kit ID to their owners' ledger rows.
///
/// A store whose profile and components are all recorded is judged from the ledger
/// alone and left untouched; `legacy` is asked only for a store that has work. It
/// gives the profile's legacy declaration and the kits outside the profile whose
/// tables that declaration carries.
///
/// The rows are written only once the legacy ladder is at its end. A component whose
/// tables all exist is stamped, one with none is created, and one with only some
/// refuses the upgrade before any component row is written. A run that stops between
/// rows is finished by the next.
///
/// A component is checked and stamped as its frozen split copy, the layout the legacy
/// ladder ends at; its own ladder then takes it from there to its live version. One
/// the split does not have is checked and stamped as its live declaration.
private func splitLegacyProfile(
    _ storage: any Storage, profile: SchemaDeclaration, components: [SchemaDeclaration],
    admission: SchemaUpgradeAdmission,
    legacy: () async throws -> (declaration: SchemaDeclaration, optionalKits: [SchemaDeclaration])
) async throws {
    let stored = try await CorpusSchemaGate.ledgerVersion(storage, profile.kitID)
    guard stored > 0 else { return }
    let absent = try await absentFromLedger(storage, components)
    guard !absent.isEmpty || stored < profile.version else { return }
    let (declaration, optionalKits) = try await legacy()
    // Above the legacy ladder's end the profile row was written by a build this
    // ladder does not describe, so nothing here may vouch for its tables.
    guard stored <= declaration.version else { return }
    let step = "corpus migrate \(profile.kitID)"
    if stored < declaration.version {
        try await migrateBasisMeta(storage, to: declaration, admission: admission, step: step)
    }
    // Every component is checked before the first row is written, so a refusal leaves
    // the ledger as it was: a ladder that ran has created every declared table, so
    // only a store already at its end can be refused here.
    // The optional kits come first: once every component has a row the store reads
    // as split, so a run that stopped before an optional kit would not return to it.
    var checked: [(kit: SchemaDeclaration, split: SchemaDeclaration, tablesExist: Bool)] = []
    for kit in try await absentFromLedger(storage, optionalKits) + absent {
        let split = CorpusSplitComponents.frozen(kitID: kit.kitID) ?? kit
        checked.append((kit, split, try await componentTablesExist(storage, split)))
    }
    for (kit, split, tablesExist) in checked {
        try await CorpusSchemaGate.storeUnavailable("corpus migrate \(kit.kitID)") {
            if tablesExist {
                try await bootstrapComponentLedger(storage, split, admission: admission)
            }
            try await migrateSchema(of: storage, to: kit, admission: admission)
        }
    }
    try await CorpusSchemaGate.storeUnavailable(step) {
        try await migrateSchema(of: storage, to: profile, admission: admission)
    }
}

private func absentFromLedger(
    _ storage: any Storage, _ kits: [SchemaDeclaration]
) async throws -> [SchemaDeclaration] {
    var absent: [SchemaDeclaration] = []
    for kit in kits where try await CorpusSchemaGate.ledgerVersion(storage, kit.kitID) == 0 {
        absent.append(kit)
    }
    return absent
}

private func legacyStandaloneProfile(
    _ storage: any Storage
) async throws -> (declaration: SchemaDeclaration, optionalKits: [SchemaDeclaration]) {
#if CORPUSKIT_STANDALONE_PASSAGES
    if try await isBoundToTokenWindows(storage) {
        return (CorpusSchemaLegacyProfiles.standalone(passageIndexing: true), [CorpusPassagesStore.schemaDeclaration])
    }
#endif
    return (CorpusSchemaLegacyProfiles.standalone(passageIndexing: false), [])
}

#if CORPUSKIT_STANDALONE_PASSAGES
private func isBoundToTokenWindows(_ storage: any Storage) async throws -> Bool {
    try await CorpusSchemaGate.storeUnavailable("corpus migrate: standalone passages") {
        guard try await storage.tableExists("corpus_index_configuration"),
              let fingerprint = try await CorpusIndexConfigurationStore(storage: storage).fingerprint()
        else { return false }
        return CorpusIndexUnitPolicy.isTokenWindowsFingerprint(fingerprint)
    }
}
#endif
