"""The size-cap refusal shared by create, str_replace and insert."""

from typing import Optional

from .constants import MAX_FILE_SIZE


def _size_refusal(text: str) -> Optional[str]:
    """Return the size-cap refusal for added text over MAX_FILE_SIZE UTF-8 bytes, else None."""
    # Strict encoding also refuses lone surrogates. UnicodeEncodeError is a
    # ValueError, so MootMemoryHandler.execute returns its codec error without sending a request.
    if len(text.encode("utf-8")) > MAX_FILE_SIZE:
        return f"Error: File content exceeds maximum size of {MAX_FILE_SIZE} bytes"
    return None
