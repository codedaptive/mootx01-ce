"""The models-manifest refusal rules both ports' readers apply, as the tests' reference."""

from __future__ import annotations

import re

_ID = re.compile(r"[a-z0-9][a-z0-9._-]{0,127}")
_HEX = re.compile(r"[0-9a-f]{64}")
_WEIGHTS = re.compile(r"[A-Za-z0-9._/+-]{1,200}@[0-9a-f]{64}")
_PORTS = (("coreai",), ("onnx", "candle"))


def _is_integer(value) -> bool:
    return type(value) is int and -(1 << 63) <= value < (1 << 63)


def _is_package_url(url: str) -> bool:
    if url.startswith("https://"):
        return re.split(r"[/?#]", url[len("https://"):])[0] != ""
    path = url[len("file://"):] if url.startswith("file://") else None
    path = path[len("localhost"):] if path and path.startswith("localhost") else path
    return bool(path) and path.startswith("/") and not re.search(r"[?#]|%(?![0-9A-Fa-f]{2})", path)


def _is_package_path(path) -> bool:
    return (isinstance(path, str) and path != "" and "\\" not in path and "\0" not in path
            and all(part not in ("", ".", "..") for part in path.split("/")))


def _entry_refusal(entry: dict) -> str | None:
    pid = entry.get("id")
    if not isinstance(pid, str) or not _ID.fullmatch(pid):
        return "models manifest entry id is invalid"
    checks = [
        (entry.get("kind") in ("finder", "extractor", "judge", "base", "adapter"),
         "kind is not finder, extractor, judge, base or adapter"),
        (entry.get("shape") is None or (entry["kind"] == "finder" and entry["shape"] in ("fact", "factoid")),
         "shape is fact or factoid, on a finder only"),
        (entry.get("runtime") in ("coreai", "candle", "onnx"), "runtime is not coreai, candle or onnx"),
        (isinstance(entry.get("url"), str) and _is_package_url(entry["url"]), "url is not an https or file URL"),
        (isinstance(entry.get("sha256"), str) and _HEX.fullmatch(entry["sha256"]),
         "sha256 is not 64 lowercase hex characters"),
        (isinstance(entry.get("weights_id"), str) and _WEIGHTS.fullmatch(entry["weights_id"]),
         "weights_id is not <name>@<sha256>"),
        (isinstance(entry.get("files"), list) and entry["files"], "files lists nothing"),
    ]
    for passed, reason in checks:
        if not passed:
            return f"models manifest entry {pid}: {reason}"
    seen = set()
    for file in entry["files"]:
        if not (isinstance(file, dict) and isinstance(file.get("sha256"), str) and _is_integer(file.get("bytes"))):
            return f"models manifest entry {pid}: files holds an invalid entry"
        if not _is_package_path(file.get("path")) or file["path"] == "model-package.json":
            return f"models manifest entry {pid}: model package lists an invalid path"
        if not _HEX.fullmatch(file["sha256"]) or file["bytes"] < 0:
            return f"models manifest entry {pid}: model package pins an invalid sha256 or size for {file['path']}"
        if file["path"] in seen:
            return f"models manifest entry {pid}: model package lists {file['path']} twice"
        seen.add(file["path"])
    if entry.get("default") not in (None, True, False):
        return f"models manifest entry {pid}: default is not a boolean"
    return None


def _refusal(manifest: dict) -> str | None:
    """The first reason either port's reader refuses `manifest` for, or None."""
    if not _is_integer(manifest.get("schema_version")) or manifest["schema_version"] != 1:
        return "models manifest schema_version is unsupported"
    entries = manifest.get("packages")
    if not isinstance(entries, list):
        return "models manifest has no packages"
    for entry in entries:
        reason = _entry_refusal(entry) if isinstance(entry, dict) else "models manifest has an invalid package entry"
        if reason:
            return reason
    if len({entry["id"] for entry in entries}) != len(entries):
        return "models manifest lists a package id twice"
    for runtimes in _PORTS:
        for kind in ("finder", "extractor", "judge", "base"):
            if sum(1 for e in entries if e.get("default") is True and e["kind"] == kind and e["runtime"] in runtimes) > 1:
                return f"models manifest names more than one default {kind} for this port, which takes {' or '.join(runtimes)}"
    return None
