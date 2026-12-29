// Shared fixture loading, validation and daemon prerequisites for contract tests.
import Foundation
import Mootx01TestSupport

// MARK: - Suite-level fixture loading

/// Resolved once at process start to avoid repeated file I/O.
struct ContractFixtures {

    /// Absolute URL of the apps/mootx01/Contracts/community-1.1 directory.
    static let contractRoot: URL = {
        if let envPath = ProcessInfo.processInfo.environment["MOOT_CONTRACT_ROOT"] {
            return URL(fileURLWithPath: envPath)
        }
        // Then the repository found as an ancestor of the test products, which
        // `make` builds under <repo>/DerivedData; then the root five levels
        // above this file. Library targets are prefix-mapped under `make`, so
        // the walk is what `make` runs use; #filePath is only right unmapped.
        let fixtures = "apps/mootx01/Contracts/community-1.1"
        if let repo = firstTestProductAncestor(where: {
            FileManager.default.fileExists(atPath: $0.appendingPathComponent(fixtures + "/contract.json").path)
        }) {
            return repo.appendingPathComponent(fixtures)
        }
        let repoRoot = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        return repoRoot.appendingPathComponent("apps/mootx01/Contracts/community-1.1")
    }()

    /// Parsed contract.json (cached).  Initialized once; read-only thereafter.
    nonisolated(unsafe) static let contract: [String: Any] = {
        let url = contractRoot.appendingPathComponent("contract.json")
        guard let data = try? Data(contentsOf: url),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else { return [:] }
        return obj
    }()

    /// The verified fixture-bundle digest (computed from actual files).
    static let digest: String = {
        (try? computeFixtureBundleDigest(contractRoot: contractRoot)) ?? ""
    }()

    /// ShapeValidator built from the live contract.json.  Initialized once; read-only thereafter.
    nonisolated(unsafe) static let validator = ShapeValidator(contract: ContractFixtures.contract, digest: ContractFixtures.digest)

    /// Return the parsed fixture JSON for a given family file.
    static func fixtureFamily(_ name: String) -> [[String: Any]] {
        let url = contractRoot.appendingPathComponent("fixtures/\(name).json")
        guard let data = try? Data(contentsOf: url),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let cases = obj["cases"] as? [[String: Any]]
        else { return [] }
        return cases
    }
}

// MARK: - Test infrastructure helpers

/// Look up the `result` type shape for a given method from contract.json.
///
/// `endpoints` in contract.json is an array of objects (not a dictionary), so
/// we scan by `name` field rather than keying directly.
func resultShape(for method: String) -> String? {
    guard let endpoints = ContractFixtures.contract["endpoints"] as? [[String: Any]] else {
        return nil
    }
    return endpoints.first(where: { $0["name"] as? String == method })?["result"] as? String
}

/// Validate response shape + semantic checks.
///
/// - Parameters:
///   - method: the tool name
///   - args: the arguments sent to the daemon
///   - response: the daemon's response dictionary
/// - Returns: nil on success, error description on failure
func validate(method: String, args: [String: Any], response: [String: Any]) -> String? {
    guard let shape = resultShape(for: method) else {
        return "no result shape in contract.json for \(method)"
    }
    do {
        try ContractFixtures.validator.validate(response, shape: shape, path: "result")
        try semanticChecks(
            method: method,
            args: args,
            response: response,
            digest: ContractFixtures.digest
        )
    } catch {
        return "\(error)"
    }
    return nil // success
}

protocol ContractTestContext {}

extension ContractTestContext {
    // ── Shared binary ──────────────────────────────────────────────────────────

    /// Locates the daemon binary on each access; throws if it is absent.
    ///
    /// The harness spawns mootx01-daemon-contract-host, not mootx01-daemon,
    /// because the production binary has no env-var bypass that skips
    /// DaemonProvider.activate(), the provider lock, or Keychain custody. The
    /// contract host takes the headless path and calls the same
    /// CommunityResidentMain.makeCommunityDispatch function as production.
    var binary: URL {
        get throws {
            guard let b = contractHostBinary() else {
                throw HarnessError.daemonBinaryNotFound
            }
            return b
        }
    }

    // ── Fixture-bundle digest guard ────────────────────────────────────────────

    /// Verify the fixture bundle before running any daemon-dependent test.
    ///
    /// If the digest is wrong the fixtures diverged from the frozen contract;
    /// all downstream shape checks would be meaningless.
    func requireValidDigest() throws {
        let computed = try computeFixtureBundleDigest(contractRoot: ContractFixtures.contractRoot)
        let stored = try String(
            contentsOf: ContractFixtures.contractRoot.appendingPathComponent("fixture-bundle.sha256"),
            encoding: .utf8
        ).trimmingCharacters(in: .whitespacesAndNewlines)
        guard computed == stored else {
            throw SkipError.digestMismatch(computed: computed, stored: stored)
        }
    }
}

// MARK: - Skip error

enum SkipError: Error, CustomStringConvertible {
    case digestMismatch(computed: String, stored: String)

    var description: String {
        switch self {
        case .digestMismatch(let c, let s):
            return "fixture bundle digest mismatch: computed \(c), stored \(s)"
        }
    }
}
