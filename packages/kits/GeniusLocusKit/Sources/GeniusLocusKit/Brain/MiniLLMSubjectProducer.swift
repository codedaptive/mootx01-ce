// MiniLLMSubjectProducer.swift
//
// The Apple miniLLM subject rider — the sanctioned miniLLM feature,
// single-function by doctrine: it produces SUBJECTS ONLY (no distillation,
// no answering). Built on the
// first-party on-device Foundation Models surface per the Apple-first
// ruling (migrate-when-able posture if the API tier shifts); zero
// vendor SDKs — the BYOAI posture holds.
//
// Apple-only: the kit registers nothing itself. A host enables it with
// `enableAppleSubjectRider(for:)`; the mootx01 host does so by default when
// the on-device model is available. Each respond is bounded by a deadline,
// so a model that never answers makes the sweep wait instead of hanging it.
//
// Trust ladder: ai-v1 rows are NEVER overwritten — the
// filing AI outranks the fallback model, enforced structurally by the
// regeneration list (only the deterministic tiers consolidation-v1 and
// seed-v1, plus NULL rows, ever enumerate for this producer).
//
// Length: an over-length answer is re-asked once with the limit stated;
// the sweep cuts what still overruns at its last word boundary within
// the contract. Safety net: the sweep's SubjectRegister gate remains the
// final arbiter — inadmissible model output is marked refused, never
// stored, so a misbehaving model degrades to a refusal, not damage.

import Foundation
import LocusKit

#if canImport(FoundationModels)
import FoundationModels

/// On-device subject producer over Apple's Foundation Models.
@available(macOS 26.0, iOS 26.0, *)
public struct MiniLLMSubjectProducer: SubjectProducer {

    /// Provenance tier for every subject this producer writes.
    public let pipelineVersion = DrawerStore.subjectPipelineMiniLLMV1

    /// Regenerates the deterministic tiers only — never ai-v1 (the
    /// filing AI outranks this fallback model), never its own tier
    /// (settled work).
    public let regeneratesPipelines = ["consolidation-v1", "seed-v1"]

    /// Instruction block implementing the register contract.
    /// Subjects are AI-facing by design ruling (not UI-visible text),
    /// so no target-locale parameter applies here.
    static let registerInstructions = """
        You write one-line subjects for a memory system. For the text \
        the user provides, reply with EXACTLY ONE sentence of at most \
        120 characters stating what the text asserts. Telegraphic \
        register: entities and claims first, no narrative framing, no \
        preamble like "This is" or "Note:", no quotation marks around \
        the whole line, no trailing ellipsis. Reply with the sentence \
        only.
        """

    /// True when the on-device model is present and ready. The
    /// enablement API refuses when this is false so the setting surface
    /// can explain WHY the rider cannot turn on.
    public static var isModelAvailable: Bool {
        SystemLanguageModel.default.availability == .available
    }

    /// How long one respond may take: past it, the first answer is
    /// `.unavailable` and the re-ask falls back to the first answer.
    let deadline: Duration
    let makeSession: @Sendable () -> any SubjectModelSession
    let schedule: SubjectDeadlineSchedule

    /// A producer over the on-device model, each respond bounded by `deadline`.
    public init(deadline: Duration = .seconds(60)) {
        self.init(
            deadline: deadline,
            makeSession: {
                FoundationSubjectModelSession(
                    session: LanguageModelSession(instructions: Self.registerInstructions))
            },
            schedule: SubjectRespondDeadline.dispatchSchedule)
    }

    public func subject(forContent content: String) async throws -> String {
        // Bound the prompt: subjects summarise the assertion, and the
        // opening of a drawer carries it in practice; a full 100KB blob
        // would waste the on-device budget.
        let prompt = String(content.prefix(2000))
        let session = makeSession()
        do {
            let first = Self.postProcess(try await respond(session, to: prompt))
            return try await Self.compressed(first) { length in
                Self.postProcess(try await respond(session, to: Self.compressionPrompt(length: length)))
            }
        } catch {
            throw Self.classify(error)
        }
    }

    /// The re-ask after an over-length answer. It states the contract's
    /// limit and the answer's own length, so the model knows by how much to
    /// cut; dense technical text (identifiers, formulas, DDL) still overshoots
    /// it, which the sweep's word-boundary cut settles.
    static func compressionPrompt(length: Int) -> String {
        "That is \(length) characters, over the limit. Restate it in at most "
            + "\(DrawerStore.subjectLengthContract) characters: one sentence, the same claim, fewer identifiers."
    }

    /// `first`, or, when it overruns `DrawerStore.subjectLengthContract`, the
    /// answer to ONE re-ask (`recompress`, given `first`'s length). The re-ask
    /// answer is returned even when it still overruns: the sweep cuts an
    /// over-length subject at its last word boundary within the contract
    /// (`GeniusLocusKit.subjectCutToContract`), so length never refuses a
    /// drawer. A re-ask that fails (a refusal, a context it overflows, a rate
    /// limit, its deadline passing) or answers empty falls back to `first`, so
    /// a model that gave text never leaves the subject empty. Only
    /// cancellation propagates.
    static func compressed(_ first: String,
                           recompress: (Int) async throws -> String) async throws -> String {
        guard first.count > DrawerStore.subjectLengthContract else { return first }
        let second: String
        do { second = try await recompress(first.count) }
        catch is CancellationError { throw CancellationError() }
        catch { return first }
        return second.isEmpty ? first : second
    }

    /// Deterministic post-pass: collapse to a single trimmed line and
    /// strip symmetric wrapping quotes the model sometimes adds. Never
    /// truncates: the sweep's word-boundary cut owns length.
    static func postProcess(_ raw: String) -> String {
        var line = raw
            .replacingOccurrences(of: "\r", with: " ")
            .replacingOccurrences(of: "\n", with: " ")
            .trimmingCharacters(in: .whitespacesAndNewlines)
        if line.hasPrefix("\""), line.hasSuffix("\""), line.count >= 2 {
            line = String(line.dropFirst().dropLast())
                .trimmingCharacters(in: .whitespacesAndNewlines)
        }
        return line
    }
}
#endif
