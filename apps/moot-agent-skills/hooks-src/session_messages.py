NO_HANDOFF_MESSAGE = (
    "[MOOTx01] Compaction is starting and no post-compact handoff was filed "
    "this session (`session/{session_id}/handoff`). Whatever this session "
    "knew and did not write down is about to be summarized away."
)

ORIENT_MESSAGE = (
    "[MOOTx01] This project uses MOOTx01 as its memory substrate. If this "
    "task may depend on prior context, orient before answering: "
    "moot_estate_ping, moot_estate_status, moot_read_journal. Recall before "
    "relying on memory; write back durable knowledge before finishing."
)

COMPETING_ENTRY_MESSAGE = (
    "[MOOTx01] MCP entry \"{name}\" in {path} reaches the same MOOTx01 estate "
    "under a key other than `mootx01`, and may open a second connection. To "
    "fix it, keep one entry and remove the other by hand."
)

# The endpoint the resident daemon answers on, as the installer writes it
# (MootPaths.defaultResidentPort is 4242). Matched exactly: a loopback URL on
# another port may belong to a separately scoped daemon, so it is not ours.
DAEMON_URLS = ("http://127.0.0.1:4242", "http://localhost:4242")

RECOVERY_MESSAGE = (
    "[MOOTx01] Context was just compacted. Your post-compact handoff for "
    "this session is at `session/{session_id}/handoff`. Read it first "
    "(moot_memory_search for the session id {session_id}, then "
    "moot_memory_get). Earlier checkpoints are reachable from it by "
    "derivesFrom tunnels if you need more than the handoff carries — walk "
    "back only if the handoff leaves you short. A handoff filed restricted or "
    "secret is read back under the same ceiling: the matching grant "
    "(`mootx01 unlock private` or `mootx01 unlock secret`) must be live "
    "before search can find it."
)
