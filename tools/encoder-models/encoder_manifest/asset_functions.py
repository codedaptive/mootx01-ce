from __future__ import annotations

from pathlib import Path

from .manifest_error import ManifestError


def asset_functions(path: Path) -> dict[str, tuple[list[tuple[str, str]], list[tuple[str, str]]]]:
    """Return each function of a Core AI asset folder with its signature.

    Reads the asset through Core AI's AIModelAsset summary without
    statistics, which populates only the function signatures, and maps each
    function name, in the summary's order, to (inputs, outputs): lists of
    (name, type) pairs as Core AI renders them, such as
    ("input_hi", "NDArray (Float16, 16 × 128)"). Raises ManifestError when
    Core AI is not importable (run pack-two-asset with COREAI_PYTHON, the
    Core AI PyTorch environment's python), cannot summarize the asset, or
    gives no summary.
    """
    # Core AI lives in its own Python environment, so it is imported here and
    # the rest of manifest_tools stays stdlib-only for every other subcommand.
    try:
        from coreai.authoring import AIModelAsset
    except ImportError as error:
        raise ManifestError(
            f"cannot read the functions of {path}: Core AI is not importable ({error}); "
            "run pack-two-asset with COREAI_PYTHON, the Core AI PyTorch environment's python"
        ) from error
    try:
        summary = AIModelAsset.load(path).summary(include_statistics=False)
    except RuntimeError as error:
        raise ManifestError(f"Core AI cannot summarize asset {path}: {error}") from error
    if summary is None:
        raise ManifestError(f"Core AI gives no summary for asset {path}")
    return {
        name: (list(map(tuple, summary.function_inputs(name))), list(map(tuple, summary.function_outputs(name))))
        for name in summary.function_names
    }
