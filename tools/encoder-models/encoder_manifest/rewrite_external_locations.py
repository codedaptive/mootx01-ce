"""Point every external-data initializer of an ONNX graph at one weights file name."""

from __future__ import annotations

from typing import Any

from .manifest_error import ManifestError

_EXTERNAL = 1


def rewrite_external_locations(graph: Any, location: str) -> dict[str, int]:
    """Set the location external_data entry of every external initializer to location.

    graph is an onnx GraphProto, or any object with the same attribute shape:
    initializer items carry name, data_location and external_data entries
    with key and value. Inline initializers are left as they are. Returns how
    many tensors pointed at each previous location. Raises ManifestError for
    an external tensor with no location entry.
    """
    previous: dict[str, int] = {}
    for tensor in graph.initializer:
        if tensor.data_location != _EXTERNAL:
            continue
        entry = next((item for item in tensor.external_data if item.key == "location"), None)
        if entry is None:
            raise ManifestError(f"external tensor {tensor.name!r} has no location entry")
        previous[entry.value] = previous.get(entry.value, 0) + 1
        entry.value = location
    return previous
