import Foundation

struct GitHubAPIResponse: Equatable, Sendable {
    let status: Int
    let location: String?
    let body: Data
}
