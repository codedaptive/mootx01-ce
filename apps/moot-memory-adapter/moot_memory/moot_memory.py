"""
MOOTx01 Memory Adapter — Anthropic memory_20250818 Python SDK handler.

Subclasses the Anthropic SDK's BetaAbstractMemoryTool (or works standalone)
to back the memory_20250818 tool contract with a governed MOOTx01 estate
via its MCP HTTP transport.

This module re-exports the package surface from the modules that define each symbol.

Usage with the SDK runner:
    from moot_memory import MootMemoryTool

    client = anthropic.Anthropic()
    memory = MootMemoryTool(base_url="http://127.0.0.1:4242")
    runner = client.beta.messages.tool_runner(
        model="claude-opus-4-8",
        max_tokens=1024,
        messages=[{"role": "user", "content": "Remember that..."}],
        tools=[memory],
    )
    final = runner.until_done()

Standalone usage (manual tool loop):
    handler = MootMemoryHandler(base_url="http://127.0.0.1:4242")
    result = handler.execute({"command": "view", "path": "/memories"})
"""

from .constants import MAX_FILE_SIZE, MEMORIES_ROOT
from .moot_memory_handler import MootMemoryHandler


# ── SDK integration ──────────────────────────────────────────────────

# The SDK is optional (SPEC I-5). The import is two steps so that only an absent SDK
# degrades to the standalone handler. An SDK that imports but cannot supply
# anthropic.tools, or that fails inside its own imports, raises instead of being
# mistaken for a missing one.
try:
    import anthropic  # presence probe only; the name is not used here
except ModuleNotFoundError as e:
    if e.name != "anthropic":
        raise
    # anthropic SDK not installed — standalone handler still works
else:
    from .moot_memory_tool import MootMemoryTool
