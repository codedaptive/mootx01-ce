"""The type check for string arguments."""


def _str_value(input_: dict, key: str) -> str:
    """Return input_[key], which must be a str. Raise ValueError naming the key otherwise.

    The caller checks that the key is present. No default is supplied here.
    """
    value = input_[key]
    if not isinstance(value, str):
        raise ValueError(f"{key} must be a string")
    return value
