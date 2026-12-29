from version_re import VERSION_RE


def parse_version(text):
    """Return ((numeric core tuple), is_prerelease) or None."""
    if not text:
        return None
    match = VERSION_RE.search(text.strip())
    if not match:
        return None
    core = tuple(int(part) for part in match.group(1).split("."))
    prerelease = bool(match.group(2))
    return core, prerelease
