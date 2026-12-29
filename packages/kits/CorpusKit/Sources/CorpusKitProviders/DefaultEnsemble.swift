// The estate-wide default is Random Indexing. GLK owns the wing LSA bases.
import CorpusKit

/// Default estate provider set. Scoped LSA is maintained through GLK.
public enum CorpusEnsemble {

    public static func defaultEnsemble() -> [EmbeddingModel] {
        [
            .randomIndexing(provider: RandomIndexingProvider()),
        ]
    }
}
