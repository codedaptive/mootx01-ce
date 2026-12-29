# Checkpoint rungs, as percentages of the context window. Each rung fires once
# until re-armed by compaction, /clear, or fill falling more than 10 points
# below the highest rung fired. Notes are requested at 30, 50 and 70 percent.
# The 85 rung asks for the post-compact handoff. The rung values are this hook's
# choice; nothing here measures when compaction actually fires.
THRESHOLDS = (30, 50, 70, 85)
# Context window sizes in tokens: the standard window and the 1M-token window
# that window_for_model can return. MOOTX01_CONTEXT_WINDOW overrides both.
DEFAULT_WINDOW = 200_000
LARGE_WINDOW = 1_000_000
# Bytes per backward read of the transcript: large enough that one read usually
# holds the newest usage entry, small enough that reading whole blocks past it
# costs little.
CONTEXT_TAIL_BLOCK_BYTES = 1024 * 1024

# Model-id fragments mapped to context windows. Each fragment is matched as a
# case-insensitive substring of the transcript's assistant `message.model`.
# The mapping is this hook's own assumption; it is not verified against a
# published source here. Add a fragment only once its window is confirmed.
# Two lists, on purpose: a model that matches neither gets no percentage (see
# UNKNOWN_WINDOW_MESSAGE), because an assumed window can only be wrong in the
# alarming direction. "[1m]" is checked first because it marks the 1M-token
# variant of a model family that otherwise uses the standard window.
MILLION_WINDOW_MODEL_FRAGMENTS = ("[1m]", "fable", "mythos", "sonnet-5", "opus-5")
STANDARD_WINDOW_MODEL_FRAGMENTS = ("sonnet-4-", "opus-4-6", "haiku-4-5")

# Every note is filed to a session-scoped location so the next rung can find
# its predecessor, and every note body
# repeats the session id so the chain is findable by search even when a
# tunnel fails.
# The hook keeps only a small per-session state file (fired thresholds,
# compaction and plan flags); it stores no estate content.
# SECURITY: every rung tells the model to keep credentials out of the note and
# to file it at the highest sensitivity of anything it recalled under a
# grant, naming that sensitivity in the moot_file_memory call. The server
# files an omitted sensitivity as normal, whatever grant is live, so the tier
# the model names is the only floor; the request asks it to name the highest
# tier it recalled under a grant.
MESSAGES = {
    30: (
        "[MOOTx01 context meter] Context is about {pct}% full. File a "
        "checkpoint note now with moot_file_memory to "
        "`session/{session_id}/checkpoint-30`: what this session is doing, "
        "what has been decided, what is open. Include the session id "
        "{session_id} in the body. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call."
    ),
    50: (
        "[MOOTx01 context meter] Context is about {pct}% full. File "
        "`session/{session_id}/checkpoint-50` with moot_file_memory (include "
        "the session id {session_id} in the body). Then find your "
        "checkpoint-30 note for this session and link the new note to it "
        "with moot_link_memories kind derivesFrom. If the link fails, say so "
        "and continue. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call."
    ),
    70: (
        "[MOOTx01 context meter] Context is about {pct}% full. File "
        "`session/{session_id}/checkpoint-70` with moot_file_memory (include "
        "the session id {session_id} in the body) and link it derivesFrom "
        "your checkpoint-50 note. If the link fails, say so and continue. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call."
    ),
    85: (
        "[MOOTx01 context meter] Context is about {pct}% full. Write a "
        "POST-COMPACT HANDOFF for a colleague picking this up cold: what we "
        "are building and why, where things stand, decisions and the "
        "thinking behind them, what failed and how, exact strings quoted "
        "verbatim, what is still open, where you would pick up. Give "
        "context, not commands. File it with moot_file_memory to "
        "`session/{session_id}/handoff` (include the session id "
        "{session_id} in the body) and link it derivesFrom your "
        "checkpoint-70 note. If the link fails, say so and continue. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call. Then compact."
    ),
}

UNKNOWN_WINDOW_MESSAGE = (
    "[MOOTx01 context meter] Context usage is UNKNOWN for this session: the "
    "transcript names the model {model} and this hook does not know its "
    "context window, so it will not report a percentage. Run /context for "
    "the real figure, and set MOOTX01_CONTEXT_WINDOW to the window size in "
    "tokens if you want the checkpoint reminders."
)
