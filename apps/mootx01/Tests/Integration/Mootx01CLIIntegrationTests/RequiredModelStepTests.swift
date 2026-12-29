#if os(macOS)
import CoreFoundation
import Foundation
import Testing
@testable import mootx01

@Suite("required-model step", .serialized, .quietOutput)
struct RequiredModelStepTests {
    @Test("the directory digest equals manifest_tools.py directory_sha256, and refuses a symlink")
    func directoryDigestMatchesTheToolingTwin() throws {
        let root = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let package = root.appendingPathComponent("pkg", isDirectory: true)
        try Self.write(["a.txt": "alpha", "sub/b.bin": "beta\n", "Z.txt": "z"], into: package)
        // python3 -c 'manifest_tools.directory_sha256(...)' over the same three files.
        #expect(try RequiredModels.directoryDigest(package) == "610018e9ef501d8cfb706b2abcd3f3ca46a22ec7ed0631276b3d98c8d713f55f")
        try FileManager.default.createSymbolicLink(atPath: package.appendingPathComponent("link").path, withDestinationPath: "a.txt")
        #expect(throws: ModelInstallError.self) { try RequiredModels.directoryDigest(package) }
    }

    @Test("install and upgrade fetch, verify and place a required package; a matching copy is not fetched again; a sha256 mismatch is refused")
    func requiredModelFetchVerifyAndReuse() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        let installer = fixture.installer(payloads: [])
        let first = await installer.ensure(fixture.package)
        #expect(first == .installed(id: "demo-model", source: "demo-model.tar.gz"))
        #expect(fixture.fetches.count == 1)
        #expect(RequiredModels.verify(fixture.package, at: fixture.models.appendingPathComponent("demo-model")) == nil)

        let second = await installer.ensure(fixture.package)
        #expect(second == .unchanged(id: "demo-model"))
        #expect(fixture.fetches.count == 1, "a matching installed copy must not be fetched again")

        // A changed installed file fails verification, so the package is fetched afresh.
        try Data("tampered".utf8).write(to: fixture.models.appendingPathComponent("demo-model/vocab.txt"))
        #expect(await installer.ensure(fixture.package) == .installed(id: "demo-model", source: "demo-model.tar.gz"))
        #expect(fixture.fetches.count == 2)

        let wrong = RequiredModels.Package(id: "other-model", platform: "apple", releaseTag: "models-other",
                                           asset: "other.tar.gz", sha256: String(repeating: "0", count: 64), pins: fixture.package.pins)
        guard case .refused(let id, let reason) = await installer.ensure(wrong) else {
            Issue.record("a sha256 mismatch must be refused"); return
        }
        #expect(id == "other-model")
        #expect(reason.contains("differs from the list's"))
        #expect(!FileManager.default.fileExists(atPath: fixture.models.appendingPathComponent("other-model").path))
        let leftovers = try FileManager.default.contentsOfDirectory(atPath: fixture.models.path).filter { $0.hasPrefix(".") }
        #expect(leftovers.isEmpty, "temporaries left: \(leftovers)")
    }

    /// An Enterprise build fetches a missing required
    /// model from the EE repository, as its install scripts do; `MOOTX01_REPO`
    /// overrides it; a Community build defaults to CE. The fetch is the stub
    /// (no network); the sha256 pin still decides acceptance.
    @Test("the required-model fetch defaults to the build edition's repository; MOOTX01_REPO overrides")
    func requiredModelRepositoryFollowsTheEdition() async throws {
        // This file is shared by both editions. The expected edition comes from
        // the tree (the Enterprise-only package's presence), not from the production
        // `#if`, so an Enterprise
        // manifest that stops linking MootFoundationModelsKit fails here.
        let enterpriseTree = FileManager.default.fileExists(atPath: URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("packages/apple/MootFoundationModelsKit/Package.swift").path)
        let built: RequiredModels.Edition = enterpriseTree ? .enterprise : .community
        let builtRepository = enterpriseTree ? "codedaptive/mootx01-ee" : "codedaptive/mootx01-ce"
        #expect(RequiredModels.Edition.current == built)
        #expect(RequiredModels.repository(environment: [:]) == builtRepository)
        let cases: [([String: String], RequiredModels.Edition, String)] = [
            ([:], .enterprise, "codedaptive/mootx01-ee"),
            ([:], .community, "codedaptive/mootx01-ce"),
            (["MOOTX01_REPO": "example/fork"], .enterprise, "example/fork"),
            (["MOOTX01_REPO": "example/fork"], .community, "example/fork"),
            (["MOOTX01_REPO": ""], .enterprise, "codedaptive/mootx01-ee"),
        ]
        for (environment, edition, expected) in cases {
            let fixture = try Fixture()
            defer { fixture.remove() }
            let repo = RequiredModels.repository(environment: environment, edition: edition)
            #expect(repo == expected)
            let outcome = await fixture.installer(payloads: [], repo: repo).ensure(fixture.package)
            #expect(outcome == .installed(id: "demo-model", source: "demo-model.tar.gz"))
            #expect(fixture.fetches.map(\.absoluteString)
                == ["https://github.com/\(expected)/releases/download/models-demo/demo-model.tar.gz"])
        }
    }

    /// A required model whose release tag
    /// (or its asset) is missing from the repository the build fetches from
    /// fails with the typed `releaseMissing` outcome naming the tag and the
    /// repository, and nothing else is requested: an Enterprise build never
    /// falls back to the Community repository. `MOOTX01_REPO` naming CE is
    /// honoured, and a Community build is unchanged. The fetch is the stub (no
    /// network).
    @Test("a missing release tag fails naming the tag and repository; no other repository is tried")
    func missingReleaseTagFailsNamingTheTagAndRepository() async throws {
        let ee = "codedaptive/mootx01-ee", ce = "codedaptive/mootx01-ce"
        let missing = { (repository: String) in
            RequiredModels.Outcome.releaseMissing(id: "demo-model", tag: "models-demo", asset: "demo-model.tar.gz", repository: repository)
        }
        let installed = RequiredModels.Outcome.installed(id: "demo-model", source: "demo-model.tar.gz")
        // (environment, edition, repositories lacking the tag, outcome, the one repository requested)
        let cases: [([String: String], RequiredModels.Edition, Set<String>, RequiredModels.Outcome, String)] = [
            ([:], .enterprise, [ee], missing(ee), ee),                          // EE lacks it: fails, CE never asked
            (["MOOTX01_REPO": ce], .enterprise, [ee], installed, ce),           // the explicit override is honoured
            ([:], .community, [], installed, ce),                               // a CE build is unchanged
            ([:], .community, [ce], missing(ce), ce),                           // and fails the same way, EE never asked
        ]
        for (environment, edition, lacking, expected, requested) in cases {
            let fixture = try Fixture()
            defer { fixture.remove() }
            let repo = RequiredModels.repository(environment: environment, edition: edition)
            let outcome = await fixture.installer(payloads: [], repo: repo, lacking: lacking).ensure(fixture.package)
            #expect(outcome == expected)
            #expect(fixture.fetches.map(\.absoluteString)
                == ["https://github.com/\(requested)/releases/download/models-demo/demo-model.tar.gz"])
            if case .releaseMissing = outcome {
                #expect(!fixture.fetches.contains { $0.absoluteString.contains(requested == ee ? ce : ee) })
                #expect(!outcome.succeeded)
                #expect(!FileManager.default.fileExists(atPath: fixture.models.appendingPathComponent("demo-model").path))
                let leftovers = try FileManager.default.contentsOfDirectory(atPath: fixture.models.path).filter { $0.hasPrefix(".") }
                #expect(leftovers.isEmpty, "temporaries left: \(leftovers)")
            }
        }
        #expect(missing(ee).line == "✗ demo-model: refused, release tag models-demo (asset demo-model.tar.gz) not found in "
            + "codedaptive/mootx01-ee; no other repository is tried (MOOTX01_REPO names another)")
        // Any other failed fetch stays an ordinary refusal with its reason.
        let fixture = try Fixture()
        defer { fixture.remove() }
        let failing = RequiredModels(modelsDirectory: fixture.models, payloadDirectories: [], repo: ee,
                                     github: Fixture.GitHub()) { _, _, _ in
            throw ModelInstallError("the tarball could not be fetched: the server answered 500", httpStatus: 500)
        }
        #expect(await failing.ensure(fixture.package)
            == .refused(id: "demo-model", reason: "the tarball could not be fetched: the server answered 500"))
    }

    @Test("a release payload's verified copy is placed without a fetch; an unverified one falls back to the fetch")
    func requiredModelFromTheReleasePayload() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        let payload = fixture.root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        try Self.write(Fixture.files, into: payload.appendingPathComponent("demo-model", isDirectory: true))
        let outcome = await fixture.installer(payloads: [payload]).ensure(fixture.package)
        #expect(outcome == .installed(id: "demo-model", source: "the release payload"))
        #expect(fixture.fetches.isEmpty)

        let other = try Fixture()
        defer { other.remove() }
        let bad = other.root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        try Self.write(Fixture.files.merging(["vocab.txt": "stale"]) { $1 }, into: bad.appendingPathComponent("demo-model", isDirectory: true))
        #expect(await other.installer(payloads: [bad]).ensure(other.package) == .installed(id: "demo-model", source: "demo-model.tar.gz"))
        #expect(other.fetches.count == 1)
    }

    @Test("a release payload holding a symlink, even at an unpinned path, is refused and nothing is placed")
    func requiredModelPayloadWithASymlinkIsRefused() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        let payload = fixture.root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        let package = payload.appendingPathComponent("demo-model", isDirectory: true)
        try Self.write(Fixture.files, into: package)
        try FileManager.default.createSymbolicLink(atPath: package.appendingPathComponent("extra.json").path,
                                                   withDestinationPath: "/etc/hosts")
        guard case .refused(_, let reason) = await fixture.installer(payloads: [payload]).ensure(fixture.package) else {
            Issue.record("a payload with a symlink must be refused"); return
        }
        #expect(reason.contains("symlink"))
        #expect(fixture.fetches.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: fixture.models.appendingPathComponent("demo-model").path))
    }

    @Test("the required-model step places the package, then the notices file once a payload carries it")
    func requiredModelStepPlacesTheNotices() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        let payload = fixture.root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        try Self.write(Fixture.files, into: payload.appendingPathComponent("demo-model", isDirectory: true))
        let notices = fixture.models.appendingPathComponent("THIRD_PARTY_MODEL_NOTICES.txt")
        let vocab = fixture.models.appendingPathComponent("demo-model/vocab.txt")

        #expect(await InstallConvergence.installRequiredModels(installer: fixture.installer(payloads: [payload]), packages: [fixture.package],
                                                               settingsDirectory: fixture.root.appendingPathComponent("settings", isDirectory: true)))
        #expect(try Data(contentsOf: vocab) == Data("[PAD]\n[UNK]\n".utf8))
        #expect(!FileManager.default.fileExists(atPath: notices.path))

        try Self.write(["THIRD_PARTY_MODEL_NOTICES.txt": "model notices v1\n"], into: payload)
        #expect(await InstallConvergence.installRequiredModels(installer: fixture.installer(payloads: [payload]), packages: [fixture.package],
                                                               settingsDirectory: fixture.root.appendingPathComponent("settings", isDirectory: true)))
        #expect(try Data(contentsOf: notices) == Data("model notices v1\n".utf8))
        #expect(try Data(contentsOf: vocab) == Data("[PAD]\n[UNK]\n".utf8))
    }

    @Test("the required-model step writes recall compression settings", arguments: [
        RecallCase(name: "no config", initial: nil, expected: #"""
        {"recall_compression":{"enabled":true,"model":"mbert","version":"models-llmlingua2-mbert-v1","precision":"fp16","coreai_asset":"__P__/model.aimodel","tokenizer_json":"__P__/tokenizer.json","budget_tokenizer":"__P__/cl100k_base.tiktoken"}}
        """#, checkBoolean: true),
        RecallCase(name: "top-level false", initial: #"{"recall_compression":{"enabled":false}}"#, expected: #"""
        {"recall_compression":{"enabled":false,"model":"mbert","version":"models-llmlingua2-mbert-v1","precision":"fp16","coreai_asset":"__P__/model.aimodel","tokenizer_json":"__P__/tokenizer.json","budget_tokenizer":"__P__/cl100k_base.tiktoken"}}
        """#, checkBoolean: false),
        RecallCase(name: "top-level string", initial: #"{"recall_compression":{"enabled":"true"}}"#, expected: #"""
        {"recall_compression":{"enabled":"true","model":"mbert","version":"models-llmlingua2-mbert-v1","precision":"fp16","coreai_asset":"__P__/model.aimodel","tokenizer_json":"__P__/tokenizer.json","budget_tokenizer":"__P__/cl100k_base.tiktoken"}}
        """#, checkBoolean: false),
        RecallCase(name: "profile-only enabled", initial: #"{"recall_compression":{"profiles":{"mbert":{"enabled":false}}}}"#, expected: #"""
        {"recall_compression":{"enabled":true,"model":"mbert","version":"models-llmlingua2-mbert-v1","precision":"fp16","coreai_asset":"__P__/model.aimodel","tokenizer_json":"__P__/tokenizer.json","budget_tokenizer":"__P__/cl100k_base.tiktoken","profiles":{"mbert":{"enabled":false}}}}
        """#, checkBoolean: true),
        RecallCase(name: "other keys set", initial: #"{"other":"keep","recall_compression":{"model":"xlmr","profiles":{"mbert":{"tokenizer_json":"/custom/tokenizer.json"}}}}"#, expected: #"""
        {"other":"keep","recall_compression":{"enabled":true,"model":"xlmr","version":"models-llmlingua2-mbert-v1","precision":"fp16","coreai_asset":"__P__/model.aimodel","budget_tokenizer":"__P__/cl100k_base.tiktoken","profiles":{"mbert":{"tokenizer_json":"/custom/tokenizer.json"}}}}
        """#, checkBoolean: false),
        RecallCase(name: "all keys already set",
                   initial: #"{"recall_compression":{"enabled":true,"model":"a","version":"b","precision":"c","coreai_asset":"d","tokenizer_json":"e","budget_tokenizer":"f"}}"#,
                   expected: #"{"recall_compression":{"enabled":true,"model":"a","version":"b","precision":"c","coreai_asset":"d","tokenizer_json":"e","budget_tokenizer":"f"}}"#,
                   checkBoolean: false, expectedOutput: """
                     recall_compression.enabled already set; left as is
                     recall_compression.model already set; left as is
                     recall_compression.version already set; left as is
                     recall_compression.precision already set; left as is
                     recall_compression.coreai_asset already set; left as is
                     recall_compression.tokenizer_json already set; left as is
                     recall_compression.budget_tokenizer already set; left as is
                   """, unchanged: true),
        RecallCase(name: "recall_compression is not an object", initial: #"{"recall_compression":7}"#,
                   expected: #"{"recall_compression":7}"#, checkBoolean: false,
                   expectedOutput: "  ✗ recall_compression: the settings could not be written: config.json recall_compression is not a JSON object",
                   unchanged: true),
    ])
    func installRequiredModelsWritesRecallCompression(_ row: RecallCase) async throws {
        let files = ["model.aimodel/main.mlirb": "weights", "model.aimodel/metadata.json": "{}",
                     "tokenizer.json": "{}", "cl100k_base.tiktoken": "tokens"]
        let fixture = try Fixture(id: "llmlingua2-mbert-v1", platform: "apple", releaseTag: "models-llmlingua2-mbert-v1",
                                  asset: "llmlingua2-mbert-v1-apple.tar.gz", files: files,
                                  pins: [("model.aimodel", true), ("tokenizer.json", false), ("cl100k_base.tiktoken", false)])
        defer { fixture.remove() }
        let payload = fixture.root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        try Self.write(files, into: payload.appendingPathComponent("llmlingua2-mbert-v1", isDirectory: true))
        let settings = fixture.root.appendingPathComponent("settings", isDirectory: true)
        if let initial = row.initial { try Self.write(["config.json": initial], into: settings) }

        let (succeeded, stdout, _) = await MultiEstateMountCLI.capturingOutput {
            await InstallConvergence.installRequiredModels(installer: fixture.installer(payloads: [payload]),
                                                          packages: [fixture.package], settingsDirectory: settings)
        }
        #expect(succeeded)
        #expect(fixture.fetches.isEmpty)
        if let expectedOutput = row.expectedOutput { #expect(stdout.contains(expectedOutput + "\n")) }
        let data = try Data(contentsOf: settings.appendingPathComponent("config.json"))
        if row.unchanged { #expect(data == Data(try #require(row.initial).utf8)) }
        let actual = try #require(JSONSerialization.jsonObject(with: data) as? NSDictionary)
        let path = fixture.models.appendingPathComponent("llmlingua2-mbert-v1", isDirectory: true).path
        let expected = try #require(JSONSerialization.jsonObject(with: Data(row.expected.replacingOccurrences(of: "__P__", with: path).utf8)) as? NSDictionary)
        #expect(actual == expected)
        if row.checkBoolean {
            let section = try #require(actual["recall_compression"] as? NSDictionary)
            let enabled = try #require(section["enabled"] as? NSNumber)
            #expect(CFGetTypeID(enabled) == CFBooleanGetTypeID())
        }
    }
}
#endif
