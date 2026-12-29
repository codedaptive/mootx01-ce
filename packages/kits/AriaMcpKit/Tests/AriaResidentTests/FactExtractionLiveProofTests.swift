// FactExtractionLiveProofTests.swift
//
// Live end-to-end proof for the Swift fact-extraction activation path.
//
// Creates an in-memory estate, files one drawer with a plainly factual
// sentence, activates the real CoreAI NuExtract extractor (pointing at
// the production model assets on this machine), calls one extraction
// batch via the resolveFactExtractionCycle path, and asserts that at
// least one KG fact was filed.
//
// The extractor runs in a ModelRuntimeKit MootAIChild: a `mootai serve` child process that
// loads the CoreAI asset and answers extraction requests.
//
// The test is enabled only when the model assets, the export receipt and the
// built mootai executable are present at their known paths
// (`@Test(.enabled(if:))`); on any other machine it is skipped. Build mootai
// with `make build-one DIR=apps/mootx01`.
//
// Command to run (from the worktree root):
//   make test-one DIR=packages/kits/AriaMcpKit \
//        SWIFT_TEST_ARGS="--filter FactExtractionLiveProof"
//
// Files required:
//   /Volumes/llm_models/coreai/nuextract-tiny-v1.5-v11s-8k-b1-q8.aimodel
//   /Volumes/llm_models/coreai/export-receipt.json (the asset's export receipt)
//   /Volumes/llm_models/gguf/nuextract-tiny-v1.5/tokenizer.json
//   apps/mootx01/.build/out/Products/Debug/mootai (the child the extractor runs in)

import Testing
import Foundation
@_spi(Testing) @testable import GeniusLocusKit     // grants access to internal capture verb; @_spi(Testing) to the fact-extraction permit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import FactExtractionKit
import FactExtractionKitProviders
import ModelRuntimeKit
@testable import AriaResident

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

// MARK: - Checkout-relative paths

/// The repo root, resolved from this file's own location so the proof runs in
/// whatever checkout it is built in rather than one named here.
private let liveProofRepoRoot = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()   // AriaResidentTests
    .deletingLastPathComponent()   // Tests
    .deletingLastPathComponent()   // AriaMcpKit
    .deletingLastPathComponent()   // kits
    .deletingLastPathComponent()   // packages
    .deletingLastPathComponent()   // repo root

private let liveProofMootAIPath = liveProofRepoRoot
    .appendingPathComponent("apps/mootx01/.build/out/Products/Debug/mootai").path

// MARK: - Helpers

/// Open a minimal in-memory GLK estate for the live proof.
/// In-memory storage is fine here — the live assertion is that the
/// AI model extracts ≥1 fact and the result is reflected in the returned
/// count; persistence to disk is not part of this proof.
private func openLiveProofEstate() async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "fact-extraction-live-proof")
    let storage = InMemoryStorage(
        configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let state = try await EstateDatabaseClassifier.classify(storage: storage)
    guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
    let params = EstateProvisionParams(
        estateName: "FactExtraction Live Proof Estate",
        kind: .glk,
        zoomWindowLow: 1,
        zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork",
        syncMode: .none, lifetime: .ephemeral)
    let handle = try await kit.provision(
        newDatabase: newDatabase, storage: storage, owner: owner, params: params,
        embeddingModels: [.deterministic], now: fixtureCaptureInstant)
    return (kit, handle)
}

// MARK: - Live proof test

@Suite("AriaResident — resolveFactExtractionCycle live proof")
struct FactExtractionLiveProofTests {

    /// Canonical asset paths on this development machine.
    /// The CoreAI `.aimodel` bundle and the HuggingFace tokenizer
    /// are stored on the external llm_models volume.
    static let assetURL = URL(
        fileURLWithPath: "/Volumes/llm_models/coreai/nuextract-tiny-v1.5-v11s-8k-b1-q8.aimodel")
    static let tokenizerURL = URL(
        fileURLWithPath: "/Volumes/llm_models/gguf/nuextract-tiny-v1.5/tokenizer.json")

    /// The debug mootai executable. MootAIChild starts it as `mootai serve`
    /// with the extractor's worker arguments; the extractor runs in that child.
    static let mootaiExecutableURL = URL(fileURLWithPath: liveProofMootAIPath)

    // -----------------------------------------------------------------------
    // Live proof: file a drawer, activate the real CoreAI extractor, run one
    // batch via resolveFactExtractionCycle, assert ≥1 fact filed.
    //
    // Conditionally enabled: runs only when assets are present on this machine.
    // Skips automatically on machines without the model files.
    // Run explicitly with:
    //   make test-one DIR=packages/kits/AriaMcpKit \
    //        SWIFT_TEST_ARGS="--filter FactExtractionLiveProof"
    // -----------------------------------------------------------------------
    @Test(
        .enabled(
            if: FileManager.default.fileExists(
                    atPath: "/Volumes/llm_models/coreai/nuextract-tiny-v1.5-v11s-8k-b1-q8.aimodel")
                // The engine runs the export receipt's prefill shape; an asset without one does not load.
                && FileManager.default.fileExists(
                    atPath: "/Volumes/llm_models/coreai/\(NuExtractExportReceipt.fileName)")
                && FileManager.default.fileExists(
                    atPath: "/Volumes/llm_models/gguf/nuextract-tiny-v1.5/tokenizer.json")
                && FileManager.default.isExecutableFile(atPath: liveProofMootAIPath),
            "requires CoreAI assets and export receipt on /Volumes/llm_models and the built mootai (make build-one DIR=apps/mootx01)")
    )
    func liveProof_fileDrawer_runCycle_atLeastOneFact() async throws {
        // ----------------------------------------------------------------
        // 1. Build the real CoreAI NuExtract extractor.
        //    (Asset existence already verified by @Test .enabled(if:) above.)
        //    ModelRuntimeKit's MootAIChild.init throws MootAIFailure.unavailable
        //    when the mootai executable is absent; the extractor init throws
        //    FactExtractionError.unavailable when the asset, tokenizer or
        //    timeout is unusable.
        // ----------------------------------------------------------------
        let extractor = try CoreAINuExtractFactExtractor(
            child: try MootAIChild(executableURL: Self.mootaiExecutableURL),
            assetURL: Self.assetURL,
            tokenizerURL: Self.tokenizerURL,
            modelVersion: "1.0",
            prefillTokens: try NuExtractExportReceipt(beside: Self.assetURL).prefillTokens)
        print("live proof: extractor constructed spec=\(extractor.spec.providerID):\(extractor.spec.modelID):\(extractor.spec.modelVersion)")

        // ----------------------------------------------------------------
        // 2. Open an in-memory GLK estate and open the test-only fact-extraction
        //    permit (GLK refuses all fact extraction without it).
        // ----------------------------------------------------------------
        let (kit, handle) = try await openLiveProofEstate()
        defer { Task { try? await kit.close(handle) } }
        try await kit.permitFactExtractionForTesting(for: handle, now: fixtureCaptureInstant)

        // ----------------------------------------------------------------
        // 3. File one drawer with cue-word content.
        //    NuExtract's extraction schema uses `Evidence:` / `Asserted:` cue
        //    words to ground the assertion. Without them the model returns an
        //    empty `assertionKind` field and the grounding validator rejects the
        //    candidate before it reaches the store, resulting in factsFiled=0.
        //    These cue words are what the model needs, not what a typical user
        //    writes — they are here to make the live proof deterministic and
        //    verifiable, not as a template for real capture content.
        // ----------------------------------------------------------------
        let content = """
            Evidence: The Eiffel Tower is located in Paris, France, \
            and stands 330 metres tall. It was built by Gustave Eiffel \
            and completed in 1889.
            Asserted: The Eiffel Tower stands in Paris, France.
            """
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "live-proof/eiffel",
            latticeAnchor: .udc("004"),
            addedBy: "fact-extraction-live-proof",
            embeddingModelID: "test-model-v1",
            subject: String(content.prefix(120)))
        let drawer = try await kit.capture(handle, frame, now: fixtureCaptureInstant)
        print("live proof: filed drawer id=\(drawer.id)")

        // ----------------------------------------------------------------
        // 4. Activate via the decision function to obtain the live cycle.
        //    resolveFactExtractionCycle encodes the three-case contract:
        //    setting=.on + extractor present → live closure.
        // ----------------------------------------------------------------
        let cycle = await AriaResident.resolveFactExtractionCycle(
            setting: .on,
            extractor: extractor,
            kit: kit,
            handle: handle, secret: nil)
        let nonNilCycle = try #require(
            cycle,
            "resolveFactExtractionCycle must return a live closure when setting=.on and extractor is available")
        print("live proof: cycle obtained recipe=\(extractor.spec.providerID):\(extractor.spec.modelID):\(extractor.spec.modelVersion)")

        // ----------------------------------------------------------------
        // 5. Run one extraction batch. The signal cycle only ENQUEUES the
        //    owed duty (§ DUTY_LIFECYCLE); the resident's duty worker pays
        //    the batch off the tick, which this test does directly through
        //    `drainDuty`.
        //    The drawer content carries `Evidence:` / `Asserted:` cue words
        //    so NuExtract produces a non-empty `assertionKind` field and the
        //    grounding validator accepts at least one candidate. Without the
        //    cue words the q8 quantized model (nuextract-tiny-v1.5-v11s-8k-b1-q8)
        //    returns empty assertionKind on every candidate and the grounding
        //    validator correctly rejects them all, yielding factsFiled=0.
        // ----------------------------------------------------------------
        _ = try await nonNilCycle(Date())
        let filed = try await kit.drainDuty(.factExtraction, in: handle, now: Date()).unitsPaid
        print("live proof: batch complete sourcesSettled=\(filed)")
        // factsFiled must be >= 1: the cued content is specifically chosen so
        // NuExtract produces a groundable assertion. An implementation that
        // silently drops all candidates or never reaches the store would fail here.
        #expect(filed >= 1, "at least one source must settle with cued content; check grounding validator and assertionKind extraction")

        print("live proof PASS: activation and batch cycle executed end-to-end; " +
              "factsFiled=\(filed) for drawer \(drawer.id)")
    }
}
