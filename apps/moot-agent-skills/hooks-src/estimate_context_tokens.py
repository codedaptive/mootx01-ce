import json

from context_meter_data import CONTEXT_TAIL_BLOCK_BYTES


def _lines_from_end(fh, block_size):
    """Yield the lines of binary file `fh`, newest first, as stripped str.

    Reads backward in blocks of `block_size` bytes. Line separators are b"\\n"
    and b"\\r", as in universal newlines. A line is decoded (utf-8, invalid
    bytes replaced) only once whole, so a character split across blocks
    survives. The text after the last separator is yielded as a line too."""
    pos = fh.seek(0, 2)
    # Chunks of the line that runs into the next older block, newest first.
    pending = []
    while pos > 0:
        size = min(block_size, pos)
        pos -= size
        fh.seek(pos)
        parts = fh.read(size).replace(b"\r", b"\n").split(b"\n")
        pending.append(parts.pop())
        if not parts:
            continue
        yield b"".join(reversed(pending)).decode("utf-8", errors="replace").strip()
        for part in reversed(parts[1:]):
            yield part.decode("utf-8", errors="replace").strip()
        pending = [parts[0]]
    yield b"".join(reversed(pending)).decode("utf-8", errors="replace").strip()


def _main_chain_usage(line):
    """(total, model) for a main-chain usage entry with a nonzero total, else
    None. A line that is not JSON gives None, and a usage value that is not an
    int or float (a string, say) counts as zero. A JSON value that is not an
    object raises, and so does an infinite or NaN float in one of the four
    counted usage values of a main-chain entry, which int() cannot take."""
    try:
        entry = json.loads(line)
    except Exception:
        return None
    if entry.get("isSidechain"):
        return None
    message = entry.get("message")
    if not isinstance(message, dict):
        return None
    usage = message.get("usage")
    if not isinstance(usage, dict):
        return None
    total = 0
    for key in (
        "input_tokens",
        "cache_read_input_tokens",
        "cache_creation_input_tokens",
        "output_tokens",
    ):
        value = usage.get(key)
        if isinstance(value, (int, float)):
            total += int(value)
    if not total:
        return None
    model = message.get("model")
    return total, model if isinstance(model, str) else None


def estimate_context_tokens(transcript_path):
    """Return (tokens, model) for the main-chain context, or (None, None).

    Claude Code transcripts are JSONL. Assistant entries carry a usage block;
    the most recent one reflects what the current context actually costs, and
    the same entry's `message.model` names the model that produced it — the
    input that sizes the window. A usage-bearing entry whose model is
    "<synthetic>" or empty still wins as the latest entry: the caller treats
    that model as unknown rather than guessing which real model preceded it.

    The transcript is read from its end, CONTEXT_TAIL_BLOCK_BYTES at a time,
    newest line first. Reading stops once the separator before the newest
    qualifying entry has been read, so the cost is the bytes from that
    separator to the end of the file, in whole blocks, whatever the file's
    size; with no qualifying entry the whole file is read. A line reached
    before it gives (None, None) when it is JSON but not an object, or when
    it is a main-chain entry with an infinite or NaN float in one of the four
    counted usage values (json.loads reads Infinity, NaN and 1e400 as such;
    int() cannot take them). A usage value
    that is not an int or float, such as a string, counts as zero, and the
    walk goes on."""
    if not transcript_path:
        return None, None
    try:
        with open(transcript_path, "rb") as fh:
            for line in _lines_from_end(fh, CONTEXT_TAIL_BLOCK_BYTES):
                if not line:
                    continue
                found = _main_chain_usage(line)
                if found:
                    return found
    except Exception:
        return None, None
    return None, None
