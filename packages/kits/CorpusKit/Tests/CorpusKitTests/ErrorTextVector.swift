// One row of the shared CorpusKitError description table (SharedVectors/corpus_kit_error_text_vectors.json).

import Foundation

struct ErrorTextVector: Decodable {
    let caseName: String
    let message: String?
    let pending: Int?
    let inFlight: Int?
    let reason: String?
    let actual: Int?
    let limit: Int?
    let text: String

    enum CodingKeys: String, CodingKey {
        case caseName = "case", message, pending, reason, actual, limit, text
        case inFlight = "in_flight"
    }
}
