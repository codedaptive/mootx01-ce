import Foundation

protocol GitHubAccess: Sendable {
    func ghAuthToken() async -> String?
    func environmentValue(_ name: String) -> String?
    func send(_ url: URL, accept: String, token: String) async throws -> GitHubAPIResponse
}
