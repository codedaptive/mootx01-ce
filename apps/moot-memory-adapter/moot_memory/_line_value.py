"""The type check for integer line arguments."""


def _line_value(input_: dict, key: str) -> int:
    """Return input_[key], which must be an int that is not a bool. Raise ValueError otherwise."""
    value = input_[key]
    # bool is a subclass of int, so isinstance(value, int) alone also accepts True and False.
    # The explicit bool refusal keeps them out of the line index. The JSON value is not
    # converted to 1; the guard raises before any line index is produced.
    if isinstance(value, bool) or not isinstance(value, int):
        raise ValueError(f"{key} must be an integer")
    return value
