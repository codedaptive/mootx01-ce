#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation

func tinyGenerate(encoded: [Int32], budget: FactWorkBudget?, capacity: Int, prefillTokens: Int,
                  maximumNewTokens: Int, stopIDs: Set<Int32>, decoder: TinyGreedyDecoder,
                  steps: any TinyKeyValueSteps, decode: ([Int32]) -> String) async throws -> String {
    let promptCapacity = capacity - maximumNewTokens - 1
    guard !encoded.isEmpty, encoded.count <= promptCapacity else {
        throw FactExtractionError.needsSubdivision("prompt exceeds token context including output reserve")
    }
    guard encoded.count <= prefillTokens else {
        throw FactExtractionError.needsSubdivision("prompt exceeds the fixed prefill shape")
    }
    if let budget {
        guard budget.maximumInputTokens > 0, encoded.count <= budget.maximumInputTokens else {
            throw FactExtractionError.needsSubdivision("prompt exceeds shaped input-token budget")
        }
        if let deadline = budget.deadlineUnixMilliseconds,
           UnixMilliseconds.from(Date()) >= deadline {
            throw FactExtractionError.timedOut("shaped generation deadline elapsed before inference")
        }
    }

    await CoreAIExecutionGate.shared.acquire()
    defer { CoreAIExecutionGate.shared.release() }
    do {
        return try await decoder.generate(prompt: encoded, steps: steps, maximumNewTokens: maximumNewTokens,
            stopIDs: stopIDs, beforeEachToken: {
                try Task.checkCancellation()
                if let budget, let deadline = budget.deadlineUnixMilliseconds,
                   UnixMilliseconds.from(Date()) >= deadline {
                    throw FactExtractionError.timedOut("shaped generation deadline elapsed")
                }
            },
            complete: { NuExtractFactCodec.firstJSONObject(in: decode($0)) })
    } catch let exit as TinyDecoderExit {
        throw exit.refusal(scalars: decode(decoder.lastGenerated).unicodeScalars.count)
    }
}
#endif
