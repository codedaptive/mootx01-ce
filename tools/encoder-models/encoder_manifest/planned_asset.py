from dataclasses import dataclass


@dataclass(frozen=True)
class PlannedAsset:
    tag: str
    asset: str
    sha256: str
    size_bytes: int
