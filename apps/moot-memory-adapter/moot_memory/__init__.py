"""moot-memory — governed /memories backend for the Anthropic memory tool."""
from . import moot_memory as _leaf
from .moot_memory import MootMemoryHandler

__all__ = ["MootMemoryHandler"]

# MootMemoryTool is defined on the leaf module only when the anthropic SDK imported
# (SPEC I-5, B-8). The package does not swallow a failed SDK import itself, so an SDK
# that is present but broken raises here. The name is exported only when it exists,
# so `from moot_memory import *` cannot name an attribute that is not defined.
if hasattr(_leaf, "MootMemoryTool"):
    from .moot_memory import MootMemoryTool

    __all__.append("MootMemoryTool")
