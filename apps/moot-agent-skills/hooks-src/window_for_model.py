from context_meter_data import (
    DEFAULT_WINDOW,
    LARGE_WINDOW,
    MILLION_WINDOW_MODEL_FRAGMENTS,
    STANDARD_WINDOW_MODEL_FRAGMENTS,
)


def window_for_model(model):
    """Context window in tokens for `model`, or None when this hook does not
    know it (absent, empty, "<synthetic>", or a model id outside both
    fragment lists). None means: report unknown, never a percentage."""
    if not isinstance(model, str) or not model.strip():
        return None
    lowered = model.lower()
    for fragment in MILLION_WINDOW_MODEL_FRAGMENTS:
        if fragment in lowered:
            return LARGE_WINDOW
    for fragment in STANDARD_WINDOW_MODEL_FRAGMENTS:
        if fragment in lowered:
            return DEFAULT_WINDOW
    return None
