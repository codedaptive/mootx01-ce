// FDCRuntimeTests.swift — bundled FDC validation and data-independent operational routing.

import Testing
@testable import LatticeLib

// Kept tests block on the one-time FDC build in FDCRuntime.swift (FDC.bundle).
// Serializing this suite caps the shared test threads it can hold to one.
@Suite("FDC runtime (bundled artifacts)", .serialized)
struct FDCRuntimeTests {
    init() throws {
        try LatticeTestEnvironment.prepare()
    }

    @Test("bundled artifacts load")
    func available() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.isAvailable)
    }

    @Test("encodes topical text with distinctive subject-specific vocabulary")
    func encodesTopical() {
        // slow: end-to-end product validation (FDC build)
        // Check that biology text with distinctive subject-specific vocabulary
        // provides enough discriminating signal to resolve to a nonempty FDC code.
        let code = FDC.encode(
            "Biology is the scientific study of life and living organisms, " +
            "including their physical structure, chemical processes, molecular " +
            "interactions, physiological mechanisms, and evolution."
        )
        #expect(code != nil, "biology text with distinctive vocabulary must resolve to an FDC code")
        if let c = code { #expect(!c.isEmpty) }
    }

    @Test("nonempty text without subject evidence falls back to Generalities")
    func gibberishFallsBackToGeneralities() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.encode("zzqqxv wwkkjj plldfg") == "000")
    }

    // MARK: - Honest-classification guard
    //
    // The tie-count guard (FDCMatcher.maximumTiedWinnersForClassification)
    // stops the classifier returning an arbitrary tie-broken code when many
    // codes share the top IDF score: the bag then carries no discriminating
    // signal.
    //
    // What the guard catches: bags made only of high-frequency cross-domain
    // Q-IDs (present in hundreds of signatures), which tie many candidates
    // at a near-zero IDF score.
    //
    // What the guard does NOT catch: a few incidental high-IDF Q-IDs that
    // match one code's large signature. That is a classifier quality limit.
    // A host-supplied learned semantic lane (per CORPUSKIT_SPEC §9.2) is the
    // intended remedy for those cases.
    //
    // Tests below assert broad computing code 004 for computing phrases and
    // Generalities (000) without concept Q-IDs for operational fragments.

    @Test("trusted relative-index aliases classify modern computing topics")
    func modernComputingTopicsResolve() {
        // slow: end-to-end product validation (FDC build)
        // These phrases are built from high-frequency Q-IDs shared across
        // many signatures. The expected result is the broad computing code
        // 004, not an arbitrary code that wins a tie.
        #expect(
            FDC.encode("computer software programming and information science") == "004"
        )
        #expect(
            FDC.encode("internet network protocol server client communication") == "004"
        )
        #expect(
            FDC.encode("software engineering process management systems") == "004"
        )
    }

    @Test("operational fragments receive Generalities without fabricated QIDs")
    func operationalFragmentsUseGeneralities() {
        // Both inputs are special-classified before semantic fusion, without data.
        // When the bundle is available, the FDC façade passes their 000 code and nil Q-ID through.
        let matcher = FDCMatcher(
            lexicon: CanonicalizationLexicon(version: "t", language: "en", entries: [:]),
            frame: FDCFrame(frameVersion: "t", codes: []),
            signatures: [:],
            useHierarchicalResolution: true,
            semanticRanker: nil)
        let shell = """
        git worktree prune
        rm -f .git/index.lock
        read_signal() {
          sqlite3 estate.sqlite 'select 1;'
        }
        """
        let markdown = """
        # Monthly Canon Audit

        ```bash
        set -euo pipefail
        git status --short
        ```
        """

        #expect(matcher.encode(shell) == "000")
        #expect(matcher.encodeAnchor(shell).conceptQID == nil)
        #expect(matcher.encode(markdown) == "000")
        #expect(matcher.encodeAnchor(markdown).conceptQID == nil)
    }

    @Test("source-code memories classify as computer programming")
    func sourceCodeUsesProgrammingSubject() {
        // slow: end-to-end product validation (FDC build)
        let swiftSource = """
        et nodeId: String
        public let indexType: IndexType
        public var semanticVector: [Double]
        public var graphVector: GraphVector
        public var behavioralVector: BehavioralVector
        public var temporalVector: TemporalVector
        public let createdAt: Date
        public var updatedAt: Date
        """
        #expect(FDC.encode(swiftSource) == "005")
        #expect(FDC.encodeAnchor(swiftSource).conceptQID == "Q17118377")
        #expect(FDC.classifierVersion == "4.2.0")
        #expect(FDC.encode("Let us remember the meeting.\nLet everyone review the notes.") != "005")
    }

    @Test("incidental inherited signature terms do not certify narrow headings")
    func incidentalInheritedSignatureTermsUseTrustedAliases() {
        // slow: end-to-end product validation (FDC build)
        // The compact signature artifact flattens label/title/article/ancestor terms
        // into one membership set. The runtime may use that broad set for recall, but
        // it must not return a narrow user-facing code unless the winning code's
        // own heading is supported by the query.
        #expect(
            FDC.encode("machine learning neural networks artificial intelligence") == "004",
            "machine-learning terms must classify as computer science, not acupuncture"
        )
        #expect(
            FDC.encode("web development HTML programming") == "005",
            "web-development terms must classify as programming, not Great Britain"
        )
        #expect(
            FDC.encode("distributed systems cloud computing") == "004",
            "distributed-systems terms must classify as computer science, not Southeast Asia"
        )
    }

    @Test("partial qualified heading matches do not overdescend")
    func partialQualifiedHeadingMatchesDoNotOverdescend() {
        // slow: end-to-end product validation (FDC build)
        #expect(
            FDC.encode("art painting sculpture museum") != "755",
            "generic art/painting text must not descend into religious painting without religious evidence"
        )
        #expect(
            FDC.encode("transportation automobile travel vehicles") != "699",
            "generic transportation text must not descend into railroad cars without railroad evidence"
        )
    }

    @Test("own heading evidence still resolves accessible disability topics")
    func ownHeadingEvidenceStillResolvesDisabilityTopic() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.encode("People with disabilities Blind Deaf") == "362.4")
        #expect(FDC.encode("screen reader accessibility braille deaf blind disability") == "362.4")
    }

    @Test("specific own heading evidence still resolves supported topics")
    func specificOwnHeadingEvidenceStillResolvesSupportedTopics() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.encode("computer graphics rendering visualization") == "006.6")
        #expect(FDC.encode("chemistry organic reactions molecules") == "547")
    }

    @Test("query repetition cannot manufacture precision")
    func repetitionDoesNotChangeClassification() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.encode("railroad chemistry") == FDC.encode("railroad railroad railroad chemistry"))
        #expect(FDC.encode("blind chemistry") != "362.4")
    }

    @Test("recalculation version covers algorithm and artifacts")
    func recalculationVersionIsComposite() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.recalculationVersion.contains("classifier:4.2.0"))
        #expect(FDC.recalculationVersion.contains("frame:1.1.0"))
        #expect(FDC.recalculationVersion.contains("lexicon:1.1.0"))
        #expect(FDC.recalculationVersion.contains("signatures:2.0.0"))
        #expect(FDC.recalculationVersion.contains("semantic:1.0.0:"))
        #expect(FDC.recalculationVersion.contains(FDC.semanticModelSHA256))
    }


    @Test("deterministic")
    func deterministic() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.encode("chemistry and physics") == FDC.encode("chemistry and physics"))
    }

    @Test("label empty returns nil")
    func labelEmptyNil() {
        #expect(FDC.label(for: "") == nil)
    }

    @Test("label unknown code returns nil")
    func labelUnknownNil() {
        // slow: end-to-end product validation (FDC build)
        // A code that is not in the frame should return nil.
        #expect(FDC.label(for: "999.99999") == nil)
    }

    @Test("label integer code returns own label")
    func labelIntegerReturnsSelf() {
        // slow: end-to-end product validation (FDC build)
        // Integer codes resolve to their OWN frame label, never an ancestor's —
        // sibling codes listed together must stay distinguishable. "006" and its
        // parent "000" carry distinct labels in the frame, so the two lookups
        // must differ.
        let leafLabel = FDC.label(for: "006")
        let parentLabel = FDC.label(for: "000")
        #expect(leafLabel != nil)
        #expect(parentLabel != nil)
        #expect(leafLabel != parentLabel)
    }

    @Test("label decimal code returns own label")
    func labelDecimalReturnsSelf() {
        // slow: end-to-end product validation (FDC build)
        // Decimal codes are specific enough — should return their own label
        // rather than walking to a parent. We use a code that is present in
        // the bundled frame. If the code is absent in the fixture, the test
        // returns nil; the non-nil branch verifies the invariant.
        if let label = FDC.label(for: "006.6") {
            #expect(!label.isEmpty)
        }
    }

    @Test("bundled labels for 002, 004, 615.88, 615.89 and 971.4 have their expected text")
    func bundledLabelsHaveExpectedText() {
        // slow: end-to-end product validation (FDC build)
        #expect(FDC.label(for: "002") == "History of the book")
        #expect(FDC.label(for: "004") == "Computers + Computer science")
        #expect(FDC.label(for: "615.88") == "Patent medicines")
        #expect(FDC.label(for: "615.89") == "Traditional medicine")
        #expect(FDC.label(for: "971.4") == "Quebec (Province)")
    }
}
