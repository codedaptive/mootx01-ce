// is_conversation_question: Route 1's predicate.

use super::CONVERSATION_CUES;

/// Route 1 predicate: the question is about a conversation. It fires on
/// quoted speech, a speaker cue ("said", "told", "asked", "replied",
/// "mentioned"), the "what did X say" form, or a reference to a session,
/// conversation, chat, call, meeting or transcript. Ordinary questions about
/// documents or facts do not fire. Case-insensitive.
pub fn is_conversation_question(query: &str) -> bool {
    let text = query.to_lowercase();
    if text.contains('"') || text.contains('\u{201C}') || text.contains('\u{201D}') {
        return true;
    }
    CONVERSATION_CUES.iter().any(|cue| text.contains(cue))
}
