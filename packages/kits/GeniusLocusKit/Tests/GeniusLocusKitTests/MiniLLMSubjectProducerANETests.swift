// MiniLLMSubjectProducerANETests.swift
//
// Verification for S-620: the underlying error walk covers both
// NSUnderlyingErrorKey and NSMultipleUnderlyingErrorsKey. An ANE no-resources
// code (domain com.apple.appleneuralengine, code 54) classifies as
// `.unavailable` with the top-level error's text; the other NSError examples
// here remain `.refused`.

import Foundation
import Testing
@testable import GeniusLocusKit

#if canImport(FoundationModels)
import FoundationModels

private var aneClassificationRuntimeAvailable: Bool {
    if #available(macOS 26.0, iOS 26.0, *) { return true }
    return false
}

@Suite("MiniLLMSubjectProducer ANE no-resources moment")
struct MiniLLMSubjectProducerANETests {
    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func nestedANENoResourcesIsUnavailableWithTopLevelText() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "FoundationModels.LanguageModelError", code: -1, userInfo: [
            NSUnderlyingErrorKey: NSError(domain: "com.apple.SensitiveContentAnalysisML", code: 15, userInfo: [
                NSUnderlyingErrorKey: NSError(domain: "com.apple.appleneuralengine", code: 54, userInfo: [
                    NSLocalizedDescriptionKey: "Program load failed — no ANE resources (transient; retry)"
                ])
            ])
        ])
        #expect(MiniLLMSubjectProducer.classify(error) == .unavailable(reason: "\(error)"))
    }

    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func topLevelANENoResourcesIsUnavailableWithTopLevelText() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "com.apple.appleneuralengine", code: 54)
        #expect(MiniLLMSubjectProducer.classify(error) == .unavailable(reason: "\(error)"))
    }

    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func topLevelANEOtherCodeIsRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "com.apple.appleneuralengine", code: 53)
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }

    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func nestedANEOtherCodeIsRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "FoundationModels.LanguageModelError", code: -1, userInfo: [
            NSUnderlyingErrorKey: NSError(domain: "com.apple.SensitiveContentAnalysisML", code: 15, userInfo: [
                NSUnderlyingErrorKey: NSError(domain: "com.apple.appleneuralengine", code: 53, userInfo: [
                    NSLocalizedDescriptionKey: "Program load failed — no ANE resources (transient; retry)"
                ])
            ])
        ])
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }

    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func gateHLiveChainWithANENoResourcesIsUnavailable() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "FoundationModels.LanguageModelError", code: -1, userInfo: [
            NSMultipleUnderlyingErrorsKey: [NSError(domain: "com.apple.SensitiveContentAnalysisML", code: 15, userInfo: [
                NSUnderlyingErrorKey: NSError(
                    domain: "SensitiveContentAnalysisML.CombinedTextSanitizerBackend.BackendError", code: 1,
                    userInfo: [NSUnderlyingErrorKey: NSError(domain: "ModelManagerServices.ModelManagerError", code: 1001,
                        userInfo: [NSUnderlyingErrorKey: NSError(domain: "ModelManagerServices.InferenceError", code: 2007,
                            userInfo: [NSUnderlyingErrorKey: NSError(domain: "com.apple.appleneuralengine", code: 54)])])]
                )
            ])]
        ])
        #expect(MiniLLMSubjectProducer.classify(error) == .unavailable(reason: "\(error)"))
    }

    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func multipleUnderlyingWithoutANEIsRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "FoundationModels.LanguageModelError", code: -1, userInfo: [
            NSMultipleUnderlyingErrorsKey: [
                NSError(domain: "com.apple.SensitiveContentAnalysisML", code: 15),
                NSError(domain: "com.apple.appleneuralengine", code: 53)
            ]
        ])
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }

    @Test(.enabled(if: aneClassificationRuntimeAvailable, "requires FoundationModels"))
    func code54InAnotherDomainIsRefused() throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let error: any Error = NSError(domain: "com.apple.SensitiveContentAnalysisML", code: 54)
        #expect(MiniLLMSubjectProducer.classify(error) == .refused(reason: "\(error)"))
    }
}
#endif
