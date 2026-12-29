import os

from context_meter_data import MESSAGES, THRESHOLDS, UNKNOWN_WINDOW_MESSAGE
from estimate_context_tokens import estimate_context_tokens
from load_state import load_state
from save_state import save_state
from session_messages import RECOVERY_MESSAGE
from window_for_model import window_for_model


def mode_context(data):
    session_id = data.get("session_id", "default")
    tokens, model = estimate_context_tokens(data.get("transcript_path"))
    if tokens is None:
        return
    try:
        window = int(os.environ.get("MOOTX01_CONTEXT_WINDOW", 0))
    except ValueError:
        window = 0
    if window <= 0:
        window = window_for_model(model)
    state = load_state(session_id)
    if window is None:
        # Unknown model: compute nothing; report once until compaction recovery
        # clears unknown_reported.
        if not state.get("unknown_reported"):
            state["unknown_reported"] = True
            save_state(session_id, state)
            print(UNKNOWN_WINDOW_MESSAGE.format(model=repr(model or "")))
        return
    pct = min(100, int(round(tokens * 100.0 / window)))

    # Each rung fires once until re-armed by compaction, /clear, or fill falling
    # more than 10 points below the highest rung fired. `fired` records the rungs
    # announced; crossing several at once announces only the highest.
    fired = set(state.get("fired") or [])

    # A fill drop can re-arm rungs even when SessionStart missed the reset.
    # The ten-point margin avoids re-arming on small fill fluctuations.
    # If PreCompact set `compacted` and the SessionStart(compact) hook never ran,
    # this heal is the only place the compaction is noticed: it does what
    # mode_session does for a compaction (reset unknown_reported, print
    # RECOVERY_MESSAGE) before clearing the flag. Clearing the flag silently
    # would lose the pointer to the handoff, because mode_session's own fallback
    # trigger reads that same flag.
    if fired and pct + 10 < max(fired):
        fired = {t for t in fired if t <= pct}
        state["fired"] = sorted(fired)
        compaction_missed = bool(state.get("compacted"))
        state["compacted"] = False
        if compaction_missed:
            state["unknown_reported"] = False
        # Save before the no-crossing return so a silent heal persists too.
        save_state(session_id, state)
        if compaction_missed:
            print(RECOVERY_MESSAGE.format(session_id=session_id))

    crossed = [t for t in THRESHOLDS if pct >= t and t not in fired]
    if not crossed:
        return
    top = max(crossed)
    fired.update(t for t in THRESHOLDS if t <= top)
    state["fired"] = sorted(fired)
    save_state(session_id, state)
    print(MESSAGES[top].format(pct=pct, session_id=session_id))
