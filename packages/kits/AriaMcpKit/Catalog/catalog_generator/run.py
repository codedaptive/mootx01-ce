from .build_catalog import build_catalog


def run(kit_dir, check):
    outputs, errors = build_catalog(_load_sources(kit_dir / "Catalog"))
    if errors:
        return 2, errors
    stale = {path: data for path, data in outputs.items() if _on_disk(kit_dir / path) != data}
    if check:
        return (1 if stale else 0), [f"{path}: {'stale' if (kit_dir / path).is_file() else 'missing'}" for path in stale]
    for path, data in stale.items():
        (kit_dir / path).parent.mkdir(parents=True, exist_ok=True)
        (kit_dir / path).write_bytes(data)
    return 0, [f"{path}: written" for path in stale]


def _load_sources(catalog_dir):
    paths = [
        catalog_dir / "catalog.json",
        *sorted((catalog_dir / "operations").glob("*.json")),
        *sorted((catalog_dir / "fragments").glob("*.json")),
    ]
    return {f"Catalog/{path.relative_to(catalog_dir).as_posix()}": path.read_bytes() for path in paths if path.is_file()}


def _on_disk(path):
    return path.read_bytes() if path.is_file() else None
