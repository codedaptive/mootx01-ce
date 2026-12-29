import Foundation
import Synchronization

/// Process-wide model loading rules, set once by the process that hosts the
/// models before its first load. mootx01 sets none and keeps the defaults;
/// `mootai`, the model worker program (MODELRUNTIMEKIT_SPEC § The model worker
/// program), sets `engineRefusalRule` to `.wait`. The kits' load ladders read it:
/// CorpusKit's encoders (`EngineLoadPolicy`) and the fact chain
/// (`CoreAIModelLoad`, LLMLingua's loader among them).
public enum ModelProcessPolicy {
    /// What a load does when the Neural Engine refuses a model in this
    /// process.
    public enum EngineRefusalRule: String, Sendable, Equatable {
        /// Walk on to the GPU, then the CPU, in this process (the compute
        /// ladder; the default).
        case fallBack = "fall-back"
        case wait
    }

    private static let refusalRule = Mutex<EngineRefusalRule>(.fallBack)

    /// The rule every engine load in this process follows.
    public static var engineRefusalRule: EngineRefusalRule {
        get { refusalRule.withLock { $0 } }
        set { refusalRule.withLock { $0 = newValue } }
    }

    /// Whether `error` is the Neural Engine refusing a model: a
    /// `ModelEngineRefusal`; Core AI's resource refusal, which calls itself
    /// transient (`Code=54 "no ANE resources"`; the engine guard's refusal
    /// says "transient" too); or a `KernelError` from the engine rung's load,
    /// which is how Core AI fails a load while another process holds the
    /// engine. Any other engine failure, such as an asset exported without the
    /// ladder's entrypoints, is not a refusal.
    public static func isEngineRefusal(_ error: any Error) -> Bool {
        if error is ModelEngineRefusal { return true }
        let text = String(describing: error) + " " + (error as NSError).localizedDescription
        return text.localizedCaseInsensitiveContains("transient") || text.contains("KernelError")
    }

    private static let refusedInProcess = Mutex(false)

    /// Note that the Neural Engine refused a model in this process (a ladder
    /// under `.wait` calls this as it stops).
    public static func noteEngineRefusal() { refusedInProcess.withLock { $0 = true } }

    /// Whether the Neural Engine has refused a model in this process; under
    /// `.wait` a ladder then refuses every GPU rung (`gpuLoadBarredReason`).
    public static var engineRefusedInProcess: Bool { refusedInProcess.withLock { $0 } }

    /// The refusal a ladder gives a GPU rung after an engine refusal in this
    /// process under `.wait`.
    public static let gpuLoadBarredReason =
        "the Neural Engine refused a model earlier in this process, which loads nothing on the GPU after that; a fresh process runs it"

    private static let gpuFirst = Mutex<Set<String>>([])

    /// Models that start at the GPU in this process instead of the engine, by
    /// name: a fact-chain model by its load label (`CoreAIModelLoad`'s
    /// `name`), an encoder or scorer by model id (`ModelHost.startingUnit`).
    /// `mootai` is restarted with a model named here after the engine refused
    /// it (`--gpu-first`). Empty unless set.
    public static var gpuFirstModels: Set<String> {
        get { gpuFirst.withLock { $0 } }
        set { gpuFirst.withLock { $0 = newValue } }
    }
}

/// A model the Neural Engine refused in a process under the `.wait` rule: it
/// is `waiting` (`ModelHost`) until a fresh process starts it GPU-first.
public struct ModelEngineRefusal: Error, Equatable, Sendable, CustomStringConvertible {
    /// The refused model: its model id, or a fact-chain model's load label.
    public let model: String
    /// The refusal, one line.
    public let reason: String

    /// The refusal of `model`, for `reason`.
    public init(model: String, reason: String) {
        self.model = model
        self.reason = reason
    }

    public var description: String { "\(model): the Neural Engine refused it: \(reason)" }
}
