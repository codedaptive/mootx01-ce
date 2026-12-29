// defaultReducedVocabCap.swift — the default cap `selectReducedVocabulary`
// applies (see selectReducedVocabulary.swift).

import Foundation

/// Default reduced-vocabulary cap. Dense Jacobi SVD cost scales as
/// ~K²·numDocs, so K trades reindex latency against how many terms feed the
/// latent factors. 512 keeps a large-corpus reindex in the seconds range while
/// still giving far more input columns than the provider's rank (LSA 64).
/// Parameterized so the quality optimizer can tune it.
public let defaultReducedVocabCap: Int = 512
