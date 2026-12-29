import Foundation
import Testing
@testable import mootx01

@Suite("required-model credentialed fetch")
struct RequiredModelsCredentialedFetchTests {
    static let package = RequiredModels.Package(
        id: "demo-model", platform: "apple", releaseTag: "models-demo", asset: "demo-model.tar.gz",
        sha256: String(repeating: "0", count: 64), pins: [])
    static let browserURL = "https://github.com/example/private/releases/download/models-demo/demo-model.tar.gz"
    static let tagURL = "https://api.github.com/repos/example/private/releases/tags/models-demo"
    static let assetURL = "https://api.github.com/repos/example/private/releases/assets/42"
    static let storageURL = "https://objects.githubusercontent.com/release-asset/42?sig=abc"
    static let releaseJSON = Data(#"{"assets":[{"id":7,"name":"other.tar.gz"},{"id":42,"name":"demo-model.tar.gz"}]}"#.utf8)
    static let unauthorizedLine = "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) unauthorized or missing in "
        + "example/private (private repo? log in with gh or set GH_TOKEN); no other repository is tried"
    static let notFoundLine = "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) not found in "
        + "example/private; no other repository is tried (MOOTX01_REPO names another)"

    static func temporaryModels() -> URL {
        FileManager.default.temporaryDirectory.appendingPathComponent("required-models-\(UUID().uuidString)", isDirectory: true)
    }

    @Test("an anonymous 404 with no credentials prints the unauthorized-or-missing line")
    func anonymousNotFoundWithoutCredentials() async throws {
        let models = Self.temporaryModels()
        defer { try? FileManager.default.removeItem(at: models) }
        let installer = RequiredModels(modelsDirectory: models, payloadDirectories: [], repo: "example/private",
                                       github: GitHubAccessStandIn()) { _, _, _ in
            throw ModelInstallError("the tarball could not be fetched: the server answered 404", httpStatus: 404)
        }
        #expect(await installer.ensure(Self.package).line
            == "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) unauthorized or missing in "
            + "example/private (private repo? log in with gh or set GH_TOKEN); no other repository is tried")
    }

    struct EnsureRow: Sendable {
        let anonymousStatus: Int
        let ghToken: String?
        let answers: [String: GitHubAPIResponse]
        let line: String
        let sent: [String]
    }

    static let ensureRows: [EnsureRow] = [
        EnsureRow(anonymousStatus: 401, ghToken: nil, answers: [:], line: unauthorizedLine, sent: []),
        EnsureRow(anonymousStatus: 404, ghToken: "gh-token",
                  answers: [tagURL: GitHubAPIResponse(status: 404, location: nil, body: Data())],
                  line: notFoundLine, sent: [tagURL]),
        EnsureRow(anonymousStatus: 404, ghToken: "gh-token",
                  answers: [tagURL: GitHubAPIResponse(status: 200, location: nil,
                                                      body: Data(#"{"assets":[{"id":7,"name":"other.tar.gz"}]}"#.utf8))],
                  line: notFoundLine, sent: [tagURL]),
        EnsureRow(anonymousStatus: 404, ghToken: "gh-token",
                  answers: [tagURL: GitHubAPIResponse(status: 200, location: nil, body: releaseJSON),
                            assetURL: GitHubAPIResponse(status: 404, location: nil, body: Data())],
                  line: notFoundLine, sent: [tagURL, assetURL]),
        EnsureRow(anonymousStatus: 404, ghToken: "gh-token",
                  answers: [tagURL: GitHubAPIResponse(status: 401, location: nil, body: Data())],
                  line: "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) unauthorized or missing in "
                      + "example/private (credentials were refused); no other repository is tried",
                  sent: [tagURL]),
        EnsureRow(anonymousStatus: 500, ghToken: "gh-token", answers: [:],
                  line: "✗ demo-model: refused, the tarball could not be fetched: the server answered 500", sent: []),
    ]

    @Test("ensure maps the anonymous status and the credentialed retry to its line", arguments: ensureRows)
    func ensureLine(row: EnsureRow) async throws {
        let models = Self.temporaryModels()
        defer { try? FileManager.default.removeItem(at: models) }
        let github = GitHubAccessStandIn(ghToken: row.ghToken, answers: row.answers)
        let outcome = await github.installer(models: models, anonymousStatus: row.anonymousStatus).ensure(Self.package)
        #expect(outcome.line == row.line)
        #expect(!outcome.succeeded)
        #expect(github.log.sent.map(\.url) == row.sent)
        #expect(github.log.fetched == [Self.browserURL])
    }

    struct CredentialRow: Sendable {
        let ghToken: String?
        let environment: [String: String]
        let token: String?
    }

    static let credentialRows: [CredentialRow] = [
        CredentialRow(ghToken: "gh-token", environment: ["GH_TOKEN": "env-token"], token: "gh-token"),
        CredentialRow(ghToken: " \n\t", environment: ["GH_TOKEN": "env-token"], token: "env-token"),
        CredentialRow(ghToken: nil, environment: ["GH_TOKEN": " env-token\n"], token: "env-token"),
        CredentialRow(ghToken: nil, environment: ["GH_TOKEN": "  "], token: nil),
        CredentialRow(ghToken: "", environment: [:], token: nil),
    ]

    @Test("the token comes from gh, else GH_TOKEN, else no request is sent", arguments: credentialRows)
    func credentialChoice(row: CredentialRow) async throws {
        let github = GitHubAccessStandIn(ghToken: row.ghToken, environment: row.environment,
                                         answers: [Self.tagURL: GitHubAPIResponse(status: 404, location: nil, body: Data())])
        let result = try await github.installer(models: Self.temporaryModels(), anonymousStatus: 404)
            .fetchWithCredentials(Self.package, to: Self.temporaryModels())
        #expect(result == (row.token == nil ? .noCredentials : .missing))
        #expect(github.log.sent.map(\.token) == (row.token.map { [$0] } ?? []))
    }

    @Test("the tag and asset requests go to api.github.com with the token; the Location goes to the anonymous fetch")
    func assetThroughTheAPI() async throws {
        let github = GitHubAccessStandIn(ghToken: "gh-token", answers: [
            Self.tagURL: GitHubAPIResponse(status: 200, location: nil, body: Self.releaseJSON),
            Self.assetURL: GitHubAPIResponse(status: 302, location: Self.storageURL, body: Data()),
        ])
        let result = try await github.installer(models: Self.temporaryModels(), anonymousStatus: 404)
            .fetchWithCredentials(Self.package, to: Self.temporaryModels())
        #expect(result == .fetched)
        #expect(github.log.sent == [
            .init(url: Self.tagURL, accept: "application/vnd.github+json", token: "gh-token"),
            .init(url: Self.assetURL, accept: "application/octet-stream", token: "gh-token"),
        ])
        #expect(github.log.fetched == [Self.storageURL])
    }

    @Test("only https://api.github.com on port 443 with no user or password is a GitHub URL", arguments: [
        ("https://api.github.com/repos/o/r/releases/tags/t", true),
        ("https://api.github.com:443/repos/o/r/releases/assets/1", true),
        ("http://api.github.com/repos/o/r", false),
        ("https://objects.githubusercontent.com/x", false),
        ("https://evil.example/x", false),
        ("https://github.com/o/r", false),
        ("https://user@api.github.com/x", false),
        ("https://user:pw@api.github.com/x", false),
        ("https://api.github.com:8443/x", false),
        ("https://api.github.com:0443/x", false),
        ("https://api.github.com:/x", false),
        ("https://@api.github.com/x", false),
        ("https://api.github.com.evil.example/x", false),
        ("https://api.github.com/\u{0301}", true),
        ("https://api.github.com:\u{0301}443/x", false),
        ("https://api.github.com#\u{0301}", true),
    ])
    func gitHubURL(url: String, accepted: Bool) {
        #expect(SystemGitHubAccess.isGitHubURL(url) == accepted)
    }
}
