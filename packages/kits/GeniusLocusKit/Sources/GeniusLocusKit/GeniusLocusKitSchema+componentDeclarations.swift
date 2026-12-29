import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SynapseKit

extension GeniusLocusKitSchema {
    /// The declarations a GLK estate opens, each under its own kit ID, in open order.
    /// Each owns its tables, except CorpusKit's attached profile: it owns none and
    /// records the profile version after the components that own the profile's tables.
    package static var componentDeclarations: [SchemaDeclaration] {
        [LocusKitSchema.schema, VectorStore.schemaDeclaration, VectorRepresentationClaims.schemaDeclaration]
        + CorpusSchemaProfile.attachedComponentDeclarations
        + [CorpusSchemaProfile.attachedDeclaration, EstateFormatStore.schemaDeclaration, GrantStore.schemaDeclaration,
         MatrixRecordStore.schemaDeclaration, DerivationStore.schemaDeclaration,
         FactDerivationBindingStore.schemaDeclaration, WingLexiconStore.payloadSchemaDeclaration,
         FactCanonicalValueStore.schemaDeclaration, PreferredWorkerStore.schemaDeclaration]
    }
}
