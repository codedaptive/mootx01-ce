// ExportScopePayload.swift
//
// One export scope (`ExportScope` in the Community contract) of
// `GET /api/lane/transfer/export-scopes`: the token an export plan takes and
// how many records it covers. The description is daemon text, so it is kept
// only when it is the one literal today's daemon writes (mootx01
// CommunityTransferCoordinator.swift, `exportScopes`); any other is dropped
// (MOOT_MGR_SPEC §17.2).

/// A scope's token, its candidate count (at least zero) and, when it is the
/// daemon's literal, its description; a nil description is not written.
struct ExportScopePayload: Codable, Equatable, Sendable {
    let scopeToken: String
    let candidateCount: Int
    let description: String?

    /// The only description that reaches the page.
    private static let knownDescription = "All currently export-eligible records"

    private enum CodingKeys: String, CodingKey {
        case scopeToken, candidateCount, description
    }

    /// Fails unless the token is a non-empty string and the count an integer at
    /// least zero.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        scopeToken = try container.decode(String.self, forKey: .scopeToken)
        candidateCount = try container.decode(Int.self, forKey: .candidateCount)
        guard !scopeToken.isEmpty, candidateCount >= 0 else {
            throw DecodingError.dataCorruptedError(forKey: .candidateCount, in: container, debugDescription: "bad scope")
        }
        let description = try? container.decodeIfPresent(String.self, forKey: .description)
        self.description = description == Self.knownDescription ? description : nil
    }
}
