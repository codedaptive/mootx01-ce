import CorpusKit

extension GeniusLocusKitSchema {
    /// CorpusKitAttached hops after v15, the version every composite up to
    /// format 1.15 shipped with. Every frozen composite subtracts them; a later
    /// hop raises the count by itself.
    static var corpusHopsAfterV15: Int { CorpusSchemaProfile.attachedDeclaration.version - 15 }
}
