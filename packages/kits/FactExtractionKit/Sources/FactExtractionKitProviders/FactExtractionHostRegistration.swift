#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

/// This kit's loader for the mootai child's `ModelHost`
/// (FACTEXTRACTIONKIT_SPEC § Models in the mootai child): the judge, the
/// finder members and the standalone Arctic selector
/// (`CoreAIHostedClassifier.hosts`), each built by
/// `CoreAIHostedClassifier.admitted` after the loader hashes its files, with
/// the placement its load recorded. An engine refusal passes as ModelRuntimeKit's
/// `ModelEngineRefusal`, so the host reports the model waiting.
public enum FactExtractionHostRegistration {
    public static let registration = ModelBackendRegistration(
        name: "fact-extraction-coreai", matches: CoreAIHostedClassifier.hosts,
        load: MootAIWire.backendLoader { descriptor, judge in
            try await CoreAIHostedClassifier.admitted(descriptor, judgeTemplateSHA256: judge)
        })
}
#endif
