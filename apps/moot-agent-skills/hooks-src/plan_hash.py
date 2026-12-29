import hashlib


def plan_hash(plan_text):
    """First 12 hex digits of SHA-256 over the plan text: enough to tell two
    plans apart within a session, short enough to quote in a message."""
    return hashlib.sha256(plan_text.encode("utf-8")).hexdigest()[:12]
