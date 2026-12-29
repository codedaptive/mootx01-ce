// Loads the shared CorpusKitError description table (SharedVectors/corpus_kit_error_text_vectors.json).

import Foundation
import Testing

func loadErrorTextVectors() throws -> [ErrorTextVector] {
    let url = try #require(Bundle.module.url(
        forResource: "corpus_kit_error_text_vectors", withExtension: "json", subdirectory: "SharedVectors"))
    return try JSONDecoder().decode([ErrorTextVector].self, from: Data(contentsOf: url))
}
