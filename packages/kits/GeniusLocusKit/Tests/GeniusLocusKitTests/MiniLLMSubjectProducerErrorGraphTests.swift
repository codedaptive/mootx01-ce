// MiniLLMSubjectProducerErrorGraphTests.swift
// S-620: error graphs are traversed by distinct object, with a conservative budget.
// Bridged service moments found nested in a graph are `.unavailable` too.

import Foundation
import Testing
@testable import GeniusLocusKit

#if canImport(FoundationModels)
import FoundationModels

private var errorGraphRuntimeAvailable: Bool {
    if #available(macOS 26.0, iOS 26.0, *) { return true }
    return false
}

// A weak back-edge makes cyclic fixtures without retaining them after the test.
private final class GraphError: NSError, @unchecked Sendable {
    var underlying: NSError?
    weak var backEdge: GraphError?
    var children: [NSError] = []

    init() {
        super.init(domain: "test.graph", code: 1, userInfo: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("not used by these fixtures")
    }

    override var description: String { "graph root" }

    override var userInfo: [String: Any] {
        var info: [String: Any] = [:]
        if let next = underlying ?? backEdge { info[NSUnderlyingErrorKey] = next }
        if !children.isEmpty { info[NSMultipleUnderlyingErrorsKey] = children }
        return info
    }
}

private final class EndlessError: NSError, @unchecked Sendable {
    init() {
        super.init(domain: "test.endless", code: 1, userInfo: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("not used by these fixtures")
    }

    override var description: String { "endless root" }
    override var userInfo: [String: Any] { [NSUnderlyingErrorKey: EndlessError()] }
}

@Suite("MiniLLMSubjectProducer error graph budget")
struct MiniLLMSubjectProducerErrorGraphTests {
    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"), arguments: [
        (1, true),
        (8, false),
    ])
    func nestedBridgedServiceMomentsAreUnavailable(code: Int, underUnderlyingKey: Bool) throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let service = NSError(domain: "FoundationModels.LanguageModelError", code: code)
        let info: [String: Any] = underUnderlyingKey
            ? [NSUnderlyingErrorKey: NSError(domain: "test.wrapper", code: 0,
                                             userInfo: [NSUnderlyingErrorKey: service])]
            : [NSMultipleUnderlyingErrorsKey: [service]]
        let root = NSError(domain: "FoundationModels.LanguageModelError", code: -1, userInfo: info)
        #expect(MiniLLMSubjectProducer.classify(root) == .unavailable(reason: "\(root)"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func wideGraphFindsANEAfterSixteenSiblings() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let root = GraphError()
        root.children = (0..<16).map { NSError(domain: "test.harmless", code: $0) }
            + [NSError(domain: "com.apple.appleneuralengine", code: 54)]
        #expect(MiniLLMSubjectProducer.classify(root) == .unavailable(reason: "graph root"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func sharedSubgraphDoesNotHideANE() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let shared = GraphError()
        shared.underlying = NSError(domain: "test.harmless", code: 0)
        let parents = (0..<8).map { _ in
            let parent = GraphError()
            parent.underlying = shared
            return parent
        }
        let path = GraphError()
        let next = GraphError()
        next.underlying = NSError(domain: "com.apple.appleneuralengine", code: 54)
        path.underlying = next
        let root = GraphError()
        root.children = parents + [path]
        // Root, eight parents and `path` are ten distinct errors; the shared
        // node is queued eight times but visited once, so the ANE error
        // behind `path` is reached.
        #expect(MiniLLMSubjectProducer.classify(root) == .unavailable(reason: "graph root"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func cycleWithoutANEIsRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let root = GraphError()
        let second = GraphError()
        root.underlying = second
        second.backEdge = root
        #expect(MiniLLMSubjectProducer.classify(root) == .refused(reason: "graph root"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func cycleDoesNotHideANEOnAnotherPath() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let root = GraphError()
        let second = GraphError()
        root.underlying = second
        second.backEdge = root
        var path: NSError = NSError(domain: "com.apple.appleneuralengine", code: 54)
        for _ in 0..<10 {
            let node = GraphError()
            node.underlying = path
            path = node
        }
        second.children = [path]
        #expect(MiniLLMSubjectProducer.classify(root) == .unavailable(reason: "graph root"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func exactlyTwoHundredFiftySixDistinctErrorsWithoutANEAreRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        // The root and 255 children make 256 distinct errors.
        let root = NSError(domain: "test.root", code: 1, userInfo: [
            NSMultipleUnderlyingErrorsKey: (0..<255).map { NSError(domain: "test.harmless", code: $0) }
        ])
        #expect(MiniLLMSubjectProducer.classify(root) == .refused(reason: "\(root)"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func twoHundredFiftySevenDistinctErrorsWithoutANEAreUnavailable() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        // The root and 256 children make 257 distinct errors.
        let root = NSError(domain: "test.root", code: 1, userInfo: [
            NSMultipleUnderlyingErrorsKey: (0..<256).map { NSError(domain: "test.harmless", code: $0) }
        ])
        #expect(MiniLLMSubjectProducer.classify(root) == .unavailable(reason: "\(root)"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func endlessDistinctErrorsAreUnavailable() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        #expect(MiniLLMSubjectProducer.classify(EndlessError()) == .unavailable(reason: "endless root"))
    }

    @Test(.enabled(if: errorGraphRuntimeAvailable, "requires FoundationModels"))
    func wideHarmlessGraphWithSharedSubgraphIsRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        var shared: NSError = NSError(domain: "com.apple.appleneuralengine", code: 53)
        for _ in 0..<8 {
            let node = GraphError()
            node.underlying = shared
            shared = node
        }
        let root = GraphError()
        root.children = (0..<40).map { index in
            NSError(domain: "test.harmless", code: index, userInfo: [NSUnderlyingErrorKey: shared])
        }
        #expect(MiniLLMSubjectProducer.classify(root) == .refused(reason: "graph root"))
    }
}
#endif
