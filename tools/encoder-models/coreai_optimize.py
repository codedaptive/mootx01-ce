"""coreai_optimize: run AIProgram.optimize only on a coreai-core that still has it, and say which coreai-core it was.

coreai-core 1.0.0b3 has no AIProgram.optimize. Under 1.0.0b3, coreai_torch 0.4.3's
TorchConverter.to_coreai() returns an already optimized program: the module's clean exit runs the same
pre-compilation rewrite that AIProgram.optimize ran on earlier releases. So before 1.0.0b3 the converter's program
is optimized here, and from 1.0.0b3 on it is used as to_coreai() returned it.

The gate is the coreai-core version check below.
The version is parsed by hand (N.N[.N] with an optional aN, bN or rcN) so the helper does not need `packaging`.
"""
import importlib.metadata
import re

# The first coreai-core release without AIProgram.optimize, whose to_coreai() already optimizes the program.
_FIRST_SELF_OPTIMIZING = (1, 0, 0, 1, 3)

_VERSION = re.compile(r"(\d+)\.(\d+)(?:\.(\d+))?(?:(a|b|rc)(\d+))?")
_PRE_RANK = {"a": 0, "b": 1, "rc": 2}
_FINAL_RANK = 3  # a final release sorts after every pre-release of the same release numbers


def _version_key(version: str) -> tuple:
    match = _VERSION.fullmatch(version)
    if not match:
        raise ValueError(f"coreai-core version {version!r} is not N.N[.N] with an optional aN, bN or rcN")
    major, minor, patch, pre, pre_number = match.groups()
    rank = _PRE_RANK[pre] if pre else _FINAL_RANK
    return int(major), int(minor), int(patch or 0), rank, int(pre_number or 0)


def coreai_optimize(program) -> str:
    """Optimize program (AIProgram.optimize, once) when the installed coreai-core is before 1.0.0b3; from 1.0.0b3 on
    leave program as it is. Reads the installed coreai-core version on every call and returns it. Raises ValueError
    naming the version when it does not parse, before touching program."""
    version = importlib.metadata.version("coreai-core")
    if _version_key(version) < _FIRST_SELF_OPTIMIZING:
        program.optimize()
    return version
