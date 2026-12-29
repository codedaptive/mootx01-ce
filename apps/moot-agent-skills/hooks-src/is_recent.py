import math

from update_check_constants import THROTTLE_SECONDS


def is_recent(checked_at, now):
    """True when the finite age (now - checked_at) is below the throttle
    interval. A future timestamp has a negative age and counts as recent.

    Anything else counts as stale, so the release fetch runs: a non-number
    (string, list, object, null), NaN, Infinity, or an integer too large to
    convert to float. Infinity needs its own check, because now - inf is -inf,
    which a bare `<` comparison reads as fresh. Booleans are rejected explicitly
    because Python treats them as ints.
    """
    if isinstance(checked_at, bool) or not isinstance(checked_at, (int, float)):
        return False
    try:
        age = now - checked_at
    except OverflowError:
        return False
    return math.isfinite(age) and age < THROTTLE_SECONDS
