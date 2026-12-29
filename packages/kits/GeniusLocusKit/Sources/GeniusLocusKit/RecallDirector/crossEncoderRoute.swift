import CorpusKit

/// Route 1 — cross-encoder conversation routing.
///
/// - Preference: `cross_encoder_routing` estate setting (a preferences-table row), absent = on.
/// - Predicate: `isConversationQuestion` — the question carries a quoted
///   phrase, a speaker cue or a conversation reference.
/// - Transform: set `rerankDirective = .apply(reason: crossEncoderRouteReason)`
///   — the degradable directive, never the transcript operation's fail-closed
///   `.strictTranscript()`.
///
/// The degradable directive reranks the head when the stage can run and, when
/// it cannot, reports the degrade reason and leaves the ordinary lane order
/// standing. `.strictTranscript()` fails closed (an empty strict pool returns
/// zero rows) and belongs to the `moot_memory_recall_transcript` operation
/// alone: a routed ordinary question — one that merely trips a cue such as
/// "meeting" — must never lose results to it.
let crossEncoderRoute = RecallRoute(
    preferenceKey: "cross_encoder_routing",
    predicate: isConversationQuestion,
    transform: { $0.replacing(rerankDirective: .apply(reason: crossEncoderRouteReason)) }
)

/// Diagnostic code Route 1 writes into its directive; the stage echoes it in
/// the recall report so a reader can tell a routed rerank from one an operation
/// asked for.
let crossEncoderRouteReason = "route:cross_encoder_routing"

/// Route 1 predicate: the question is about a conversation. It fires on
/// quoted speech, a speaker cue ("said", "told", "asked", "replied",
/// "mentioned"), the "what did X say" form, or a reference to a session,
/// conversation, chat, call, meeting or transcript. Ordinary questions about
/// documents or facts do not fire. Case-insensitive. The cue list is a
/// fixed contract: a change alters which questions take the route.
@Sendable
func isConversationQuestion(_ queryText: String) -> Bool {
    let text = queryText.lowercased()
    if text.contains("\"") || text.contains("\u{201C}") || text.contains("\u{201D}") { return true }
    return conversationCues.contains { text.contains($0) }
}

/// Cue substrings, kept as one list. Leading spaces on the verb cues keep
/// "unsaid" and "unasked" from matching.
let conversationCues: [String] = [
    " said", " says", " told", " asked", " replied", " mentioned",
    "what did", "who said", "conversation", "transcript", "chat",
    "session", "meeting", "call with", "discussed",
]
