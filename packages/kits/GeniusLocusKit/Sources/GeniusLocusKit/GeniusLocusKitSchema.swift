import Foundation
import LocusKit
import SynapseKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit

public enum GeniusLocusKitSchema {

    /// The kit identifier recorded in PersistenceKit's migrations table for
    /// the composite GLK estate schema. Distinct from "LocusKit", "SynapseKit",
    /// and "CorpusKit" so the schema gate distinguishes a GLK-level open from
    /// a single-kit open against the same database.
    public static let kitID = "GeniusLocusKit"

    /// Composite schema version. Defined as the sum of the LIVE component
    /// declaration versions plus the GLK-owned addends — deliberately not
    /// restated as a number here (a copied literal goes stale; the live sum
    /// cannot). Component declarations are live references so a component
    /// bump self-corrects the composite without a hand-edited constant.
    /// CorpusKit's attached components are not added one by one: the attached
    /// profile's version is already their sum. Migration detection keys on
    /// schema declarations plus layout signatures, never on one magic
    /// version number.
    public static let version =
        LocusKitSchema.version
        + VectorStore.schemaDeclaration.version
        + VectorRepresentationClaims.schemaDeclaration.version
        + CorpusSchemaProfile.attachedDeclaration.version
        + EstateFormatStore.schemaDeclaration.version
        + grantsSchemaVersion
        + matrixRecordsSchemaVersion
        + DerivationStore.schemaDeclaration.version
        + FactDerivationBindingStore.schemaDeclaration.version
        + WingLexiconStore.payloadSchemaDeclaration.version
        + FactCanonicalValueStore.schemaDeclaration.version
        + PreferredWorkerStore.schemaDeclaration.version

    /// The composite declaration opened on a GeniusLocus estate. It owns no
    /// tables: each table belongs to the component declaration that lists it
    /// (`componentDeclarations`). Opening it records only the composite
    /// version, the replication schema gate (GENIUSLOCUSKIT_SPEC I-16).
    public static var estateSchemaDeclaration: SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: version, tables: [])
    }
}
