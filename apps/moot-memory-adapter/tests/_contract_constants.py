"""
Shared constants for the daemon-free client-contract tests.

The helper files beside the tests carry a leading underscore and no test_ prefix, so
their names do not match pytest's test-file patterns and pytest does not collect them.
"""

# A valid path (SPEC I-1), so a refusal in a test comes from the argument under test.
_VIEW_PATH = "/memories/a.md"

# The text returned for content over the size cap of 102400 UTF-8 bytes. Spelled out here,
# not built from the module constant, so the tests pin the exact text the caller sees.
_CAP_TEXT = "Error: File content exceeds maximum size of 102400 bytes"
