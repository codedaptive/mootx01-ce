// FoundationSubjectModelSession.swift
//
// The Apple subject rider's model session over Foundation Models.

#if canImport(FoundationModels)
import FoundationModels

/// `SubjectModelSession` over a Foundation Models session: the response's
/// content.
@available(macOS 26.0, iOS 26.0, *)
struct FoundationSubjectModelSession: SubjectModelSession {
    let session: LanguageModelSession

    func respond(to prompt: String) async throws -> String {
        try await session.respond(to: prompt).content
    }
}
#endif
