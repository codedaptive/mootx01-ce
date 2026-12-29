import Foundation

extension RequiredModels {
    enum CredentialedFetch: Equatable, Sendable {
        case fetched, noCredentials, missing, credentialsRefused
    }

    private struct Release: Decodable {
        struct Asset: Decodable {
            let id: Int
            let name: String
        }
        let assets: [Asset]
    }

    static let redirectStatuses: Set<Int> = [301, 302, 303, 307, 308]

    func fetchWithCredentials(_ package: Package, to destination: URL) async throws -> CredentialedFetch {
        guard let token = await credential() else { return .noCredentials }
        let tag = try await github.send(try apiURL("tags/\(package.releaseTag)"),
                                        accept: "application/vnd.github+json", token: token)
        if tag.status == 404 { return .missing }
        if tag.status == 401 { return .credentialsRefused }
        guard tag.status == 200 else {
            throw ModelInstallError("the release could not be read through the GitHub API: the server answered \(tag.status)",
                                    httpStatus: tag.status)
        }
        let release: Release
        do { release = try JSONDecoder().decode(Release.self, from: tag.body) } catch {
            throw ModelInstallError("the release's JSON from the GitHub API could not be read")
        }
        guard let asset = release.assets.first(where: { $0.name == package.asset }) else { return .missing }
        let answer = try await github.send(try apiURL("assets/\(asset.id)"), accept: "application/octet-stream", token: token)
        if answer.status == 404 { return .missing }
        guard Self.redirectStatuses.contains(answer.status), let location = answer.location.flatMap(URL.init(string:)) else {
            throw ModelInstallError(
                "the release asset could not be fetched through the GitHub API: the server answered \(answer.status)",
                httpStatus: answer.status)
        }
        try await fetch(location, destination, Self.maximumArchiveBytes)
        return .fetched
    }

    private func credential() async -> String? {
        let candidates = [await github.ghAuthToken(), github.environmentValue("GH_TOKEN")]
        return candidates.lazy
            .compactMap { $0?.trimmingCharacters(in: .whitespacesAndNewlines) }
            .first { !$0.isEmpty }
    }

    private func apiURL(_ path: String) throws -> URL {
        guard let url = URL(string: "https://api.github.com/repos/\(repo)/releases/\(path)") else {
            throw ModelInstallError("no release asset URL could be formed for \(repo)")
        }
        return url
    }
}
