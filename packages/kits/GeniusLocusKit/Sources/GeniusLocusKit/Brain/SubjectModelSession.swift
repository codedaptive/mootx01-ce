// SubjectModelSession.swift
//
// The one model call the Apple subject rider makes: a prompt in, the answer's
// text out. `MiniLLMSubjectProducer` makes one session per subject and bounds
// each respond by its deadline.

#if canImport(FoundationModels)

/// A model session that answers a prompt with text.
package protocol SubjectModelSession: Sendable {
    func respond(to prompt: String) async throws -> String
}
#endif
